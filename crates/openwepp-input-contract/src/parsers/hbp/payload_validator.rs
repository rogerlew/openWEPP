#![allow(clippy::wildcard_imports)]

use std::collections::HashSet;

use super::*;

pub(super) struct PayloadValidationResult {
    pub(super) latest_event_state: HbpLatestEventState,
}

struct PayloadHeader {
    sim_year_index: u32,
    calendar_year: i32,
    julian_day: u16,
    event_kind: u8,
    payload_schema_minor: u16,
    state_snapshot_count: usize,
}

struct StateEnvelope {
    state_id: u16,
    entry_end: usize,
}

struct StateSchemaFields {
    required_flag: u8,
    representation_class: u8,
    unit_class: u16,
    rank: usize,
    dims: Vec<u32>,
}

pub(super) fn validate_payload(
    data: &[u8],
    layout: &Layout,
    entry: &DirectoryEntry,
) -> Result<PayloadValidationResult, HbpParseError> {
    let payload = extract_payload(data, layout, entry)?;
    let mut cursor = Cursor::new(&payload, 0);

    let header = read_payload_header(&mut cursor)?;
    validate_payload_key(&header, entry)?;
    validate_payload_minor(
        layout.schema_major,
        layout.schema_minor,
        header.payload_schema_minor,
    )?;

    let latest_event_state = parse_latest_event_state(&mut cursor, layout, &header)?;
    let state_ids_seen =
        validate_state_snapshots(&payload, &mut cursor, layout, header.state_snapshot_count)?;

    validate_payload_consumed(&cursor, payload.len())?;
    validate_required_state_ids(&state_ids_seen)?;

    Ok(PayloadValidationResult { latest_event_state })
}

pub(super) fn validate_native_payload(
    data: &[u8],
    layout: &Layout,
    entry: &DirectoryEntry,
) -> Result<HbpNativeDay, HbpParseError> {
    let payload = extract_payload(data, layout, entry)?;
    let mut cursor = Cursor::new(&payload, 0);
    let header = read_payload_header(&mut cursor)?;
    validate_payload_key(&header, entry)?;
    if header.payload_schema_minor != 2 || header.state_snapshot_count != 8 {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE016,
            "native payload profile",
        ));
    }
    let expected_day_identity = cursor
        .string()
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE017, "native identity", msg))?;
    let expected_day: NativeExpectedDay =
        serde_json::from_str(&expected_day_identity).map_err(|_| {
            format_violation(HbpFormatErrorCode::HbpE018, "native expected day identity")
        })?;
    if serde_json::to_string(&expected_day).map_err(|_| {
        format_violation(HbpFormatErrorCode::HbpE018, "native expected day identity")
    })? != expected_day_identity
    {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE018,
            "native expected day canonical order",
        ));
    }
    let context = layout
        .native_context_typed
        .as_ref()
        .ok_or_else(|| format_violation(HbpFormatErrorCode::HbpE017, "native context missing"))?;
    let ordinal = layout
        .entries
        .iter()
        .position(|candidate| {
            candidate.sim_year_index == entry.sim_year_index
                && candidate.calendar_year == entry.calendar_year
                && candidate.julian_day == entry.julian_day
        })
        .ok_or_else(|| format_violation(HbpFormatErrorCode::HbpE022, "native day directory"))?;
    if context.expected_days.get(ordinal) != Some(&expected_day)
        || expected_day.upper.utc_date != expected_day.lower.utc_date
        || expected_day.upper.start_epoch_s != expected_day.lower.start_epoch_s
        || expected_day.upper.end_epoch_s != expected_day.lower.end_epoch_s
        || expected_day.upper.day_interval_id != expected_day.lower.day_interval_id
    {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE022,
            "native expected chronology",
        ));
    }
    let (calendar_year, julian_day) = native_calendar_day(&expected_day.upper.utc_date)?;
    if (calendar_year, julian_day) != (entry.calendar_year, entry.julian_day) {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE022,
            "native directory calendar identity",
        ));
    }
    let native_pair_sha256: [u8; 32] = cursor
        .raw(32)
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE018, "native pair digest", msg))?
        .try_into()
        .map_err(|_| format_violation(HbpFormatErrorCode::HbpE018, "native pair digest"))?;
    let erosion_day_sha256: [u8; 32] = cursor
        .raw(32)
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE018, "erosion day digest", msg))?
        .try_into()
        .map_err(|_| format_violation(HbpFormatErrorCode::HbpE018, "erosion day digest"))?;
    let terminal_surface_volume_m3 = native_nonnegative(read_payload_f64(&mut cursor)?, "surface")?;
    let terminal_lateral_volume_m3 = native_nonnegative(read_payload_f64(&mut cursor)?, "lateral")?;
    let duration_seconds = native_nonnegative(read_payload_f64(&mut cursor)?, "duration")?;
    let peak_surface_runoff_m3_s = native_nonnegative(read_payload_f64(&mut cursor)?, "peak")?;
    let total_detachment_kg = native_nonnegative(read_payload_f64(&mut cursor)?, "detachment")?;
    let total_deposition_kg = native_nonnegative(read_payload_f64(&mut cursor)?, "deposition")?;
    let sediment_concentration_kg_m3 =
        read_counted_payload_f64_values(&mut cursor, 5, "native concentration count")?;
    let particle_flow_fraction =
        read_counted_payload_f64_values(&mut cursor, 5, "native fraction count")?;
    let hourly_surface_volume_m3 =
        read_counted_payload_f64_values(&mut cursor, 24, "native surface hour count")?;
    let hourly_sediment_mass_kg =
        read_counted_payload_f64_values(&mut cursor, 24, "native sediment hour count")?;
    let hourly_lateral_volume_m3 =
        read_counted_payload_f64_values(&mut cursor, 24, "native lateral hour count")?;
    let refusal_receipts = read_native_refusal_receipts(&mut cursor, &hourly_sediment_mass_kg)?;
    for values in [
        &sediment_concentration_kg_m3,
        &particle_flow_fraction,
        &hourly_surface_volume_m3,
        &hourly_sediment_mass_kg,
        &hourly_lateral_volume_m3,
    ] {
        if values
            .iter()
            .any(|value| !value.is_finite() || *value < 0.0)
        {
            return Err(format_violation(
                HbpFormatErrorCode::HbpE019,
                "native finite nonnegative vector",
            ));
        }
    }
    validate_native_event_kind(
        header.event_kind,
        terminal_surface_volume_m3,
        terminal_lateral_volume_m3,
    )?;
    validate_native_physical_closure(
        layout,
        &NativePhysicalClosure {
            surface: terminal_surface_volume_m3,
            lateral: terminal_lateral_volume_m3,
            duration: duration_seconds,
            peak: peak_surface_runoff_m3_s,
            detachment: total_detachment_kg,
            deposition: total_deposition_kg,
            concentration: &sediment_concentration_kg_m3,
            fractions: &particle_flow_fraction,
            hourly_surface: &hourly_surface_volume_m3,
            hourly_sediment: &hourly_sediment_mass_kg,
            hourly_lateral: &hourly_lateral_volume_m3,
        },
    )?;
    let state_values = validate_native_state_snapshots(&payload, &mut cursor, layout)?;
    let pair = |index: usize| -> Result<[f64; 2], HbpParseError> {
        state_values[index]
            .clone()
            .try_into()
            .map_err(|_| format_violation(HbpFormatErrorCode::HbpE020, "native state cardinality"))
    };
    let state = NativeStateSnapshot {
        litter_water_kg_m2: pair(0)?,
        litter_enthalpy_j_m2: pair(1)?,
        soil_water_kg_m2: state_values[2].clone(),
        soil_enthalpy_j_m2: state_values[3].clone(),
        rfcum_m: pair(4)?,
        daydis_day: pair(5)?,
        rill_width_m: pair(6)?,
        ifrost: pair(7)?,
    };
    validate_payload_consumed(&cursor, payload.len())?;
    Ok(HbpNativeDay {
        sim_year_index: header.sim_year_index,
        calendar_year: header.calendar_year,
        julian_day: header.julian_day,
        event_kind: header.event_kind,
        expected_day_identity,
        expected_day,
        native_pair_sha256,
        erosion_day_sha256,
        terminal_surface_volume_m3,
        terminal_lateral_volume_m3,
        duration_seconds,
        peak_surface_runoff_m3_s,
        total_detachment_kg,
        total_deposition_kg,
        sediment_concentration_kg_m3,
        particle_flow_fraction,
        hourly_surface_volume_m3,
        hourly_sediment_mass_kg,
        hourly_lateral_volume_m3,
        refusal_receipts,
        state,
        groundwater_reservoir: GroundwaterReservoir::Disabled,
    })
}

fn read_native_refusal_receipts(
    cursor: &mut Cursor<'_>,
    hourly_sediment: &[f64],
) -> Result<Vec<HbpNativeRefusalReceipt>, HbpParseError> {
    let count = cursor
        .u8()
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "native refusal count", msg))?;
    if count > 24 {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE019,
            "native refusal count",
        ));
    }
    let mut receipts = Vec::with_capacity(usize::from(count));
    let mut prior = None;
    for _ in 0..count {
        if cursor.u16().map_err(|msg| {
            map_cursor_err(HbpFormatErrorCode::HbpE013, "native refusal length", msg)
        })? != 202
        {
            return Err(format_violation(
                HbpFormatErrorCode::HbpE019,
                "native refusal length",
            ));
        }
        let tags = (0..10)
            .map(|_| cursor.u8())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|msg| {
                map_cursor_err(HbpFormatErrorCode::HbpE013, "native refusal tags", msg)
            })?;
        let hour = tags[1];
        if tags[0] != 1
            || hour > 23
            || prior.is_some_and(|old| hour <= old)
            || tags[2..8] != [0, 1, 1, 1, 2, 1]
            || tags[8] > 1
            || tags[9] != 0
            || hourly_sediment[usize::from(hour)].to_bits() != 0.0_f64.to_bits()
        {
            return Err(format_violation(
                HbpFormatErrorCode::HbpE019,
                "native refusal tags",
            ));
        }
        let mut values = [0.0; 24];
        for value in &mut values {
            *value = read_payload_f64(cursor)?;
        }
        if values.iter().any(|value| !value.is_finite())
            || values[0..8].iter().any(|value| *value < 0.0)
            || values[19..24].iter().any(|value| *value < 0.0)
        {
            return Err(format_violation(
                HbpFormatErrorCode::HbpE019,
                "native refusal operands",
            ));
        }
        let fractions = &values[14..19];
        let fraction_sum: f64 = fractions.iter().sum();
        if fractions.iter().any(|value| !(0.0..=1.0).contains(value))
            || (values[4] > 0.0 && (fraction_sum - 1.0).abs() > 1.0e-9)
            || (values[4] == 0.0
                && fractions
                    .iter()
                    .any(|value| value.to_bits() != 0.0_f64.to_bits()))
        {
            return Err(format_violation(
                HbpFormatErrorCode::HbpE019,
                "native refusal fractions",
            ));
        }
        receipts.push(HbpNativeRefusalReceipt {
            hour,
            upper_active: tags[8] == 1,
            widths_m: values[0..4].try_into().map_err(|_| {
                format_violation(HbpFormatErrorCode::HbpE019, "native refusal widths")
            })?,
            attempted_lower_inflow: values[4..19].try_into().map_err(|_| {
                format_violation(HbpFormatErrorCode::HbpE019, "native refusal inflow")
            })?,
            upper_totals: values[19..24].try_into().map_err(|_| {
                format_violation(HbpFormatErrorCode::HbpE019, "native refusal upper")
            })?,
        });
        prior = Some(hour);
    }
    Ok(receipts)
}

fn native_nonnegative(value: f64, field: &'static str) -> Result<f64, HbpParseError> {
    if !value.is_finite() || value < 0.0 || (value == 0.0 && value.to_bits() != 0.0_f64.to_bits()) {
        return Err(format_violation(HbpFormatErrorCode::HbpE019, field));
    }
    Ok(value)
}

fn native_zero(value: f64) -> bool {
    value.to_bits() == 0.0_f64.to_bits()
}

struct NativePhysicalClosure<'a> {
    surface: f64,
    lateral: f64,
    duration: f64,
    peak: f64,
    detachment: f64,
    deposition: f64,
    concentration: &'a [f64],
    fractions: &'a [f64],
    hourly_surface: &'a [f64],
    hourly_sediment: &'a [f64],
    hourly_lateral: &'a [f64],
}

#[allow(clippy::float_cmp)] // Wire closure is intentionally exact; writer and parser use the prescribed fold.
fn validate_native_physical_closure(
    layout: &Layout,
    values: &NativePhysicalClosure<'_>,
) -> Result<(), HbpParseError> {
    let invalid = |detail| format_violation(HbpFormatErrorCode::HbpE019, detail);
    let sum_surface: f64 = values.hourly_surface.iter().sum();
    let sum_lateral: f64 = values.hourly_lateral.iter().sum();
    let sediment: f64 = values.hourly_sediment.iter().sum();
    if sum_surface != values.surface || sum_lateral != values.lateral {
        return Err(invalid("native hourly volume sums"));
    }
    let expected_peak = values
        .hourly_surface
        .iter()
        .copied()
        .fold(0.0_f64, f64::max)
        / 3600.0;
    if expected_peak != values.peak
        || (values.peak > 0.0 && (values.duration - values.surface / values.peak).abs() > 1.001e-9)
        || (values.peak == 0.0 && (!native_zero(values.peak) || !native_zero(values.duration)))
    {
        return Err(invalid("native peak or duration"));
    }
    let width = layout
        .native_context_typed
        .as_ref()
        .map(|context| context.lanes[1].width_m)
        .filter(|value| value.is_finite() && *value > 0.0)
        .ok_or_else(|| invalid("native terminal width"))?;
    let sediment_scale = (sediment / width)
        .abs()
        .max((values.detachment / width).abs())
        .max((values.deposition / width).abs())
        .max(1e-9);
    if ((sediment - (values.detachment - values.deposition)) / width).abs() > 1e-9 * sediment_scale
    {
        return Err(invalid("native sediment closure"));
    }
    if sediment == 0.0 {
        if values.fractions.iter().any(|value| !native_zero(*value))
            || values
                .concentration
                .iter()
                .any(|value| !native_zero(*value))
        {
            return Err(invalid("native zero sediment classes"));
        }
    } else {
        let fraction_sum: f64 = values.fractions.iter().sum();
        if (fraction_sum - 1.0).abs() > 1e-9 {
            return Err(invalid("native fraction closure"));
        }
        if values.surface == 0.0 {
            if !native_zero(values.surface)
                || values
                    .concentration
                    .iter()
                    .any(|value| !native_zero(*value))
            {
                return Err(invalid("native zero surface concentrations"));
            }
        } else if values
            .concentration
            .iter()
            .zip(values.fractions)
            .any(|(c, f)| (c * values.surface - f * sediment).abs() > 1e-9)
        {
            return Err(invalid("native class concentration closure"));
        }
    }
    if values.lateral == 0.0 && !native_zero(values.lateral) {
        return Err(invalid("native positive-zero lateral"));
    }
    Ok(())
}

fn validate_native_event_kind(kind: u8, surface: f64, lateral: f64) -> Result<(), HbpParseError> {
    let valid = match kind {
        2 => surface > 0.0,
        1 => surface == 0.0 && lateral > 0.0,
        0 => surface == 0.0 && lateral == 0.0,
        _ => false,
    };
    if !valid {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE019,
            "native event kind",
        ));
    }
    Ok(())
}

fn validate_native_state_snapshots(
    payload: &[u8],
    cursor: &mut Cursor<'_>,
    layout: &Layout,
) -> Result<Vec<Vec<f64>>, HbpParseError> {
    const IDS: [u16; 8] = [1000, 1001, 1002, 1003, 1004, 1005, 1006, 1007];
    let mut snapshots = Vec::with_capacity(IDS.len());
    for id in IDS {
        let envelope = read_state_envelope(payload, cursor)?;
        if envelope.state_id != id {
            return Err(format_violation(
                HbpFormatErrorCode::HbpE020,
                "native state order",
            ));
        }
        let mut state_cursor = Cursor::new(payload, cursor.pos);
        let fields = read_state_schema_fields(&mut state_cursor)?;
        let expected_dims = if id == 1002 || id == 1003 {
            vec![2, u32::from(layout.max_layers)]
        } else {
            vec![2]
        };
        let expected_unit = match id {
            1000 | 1002 => 1000,
            1001 | 1003 => 1001,
            1004 | 1006 => 1002,
            1005 => 1003,
            _ => 1004,
        };
        if fields.required_flag != 1
            || fields.representation_class != 2
            || fields.unit_class != expected_unit
            || fields.dims != expected_dims
        {
            return Err(format_violation(
                HbpFormatErrorCode::HbpE020,
                "native state schema",
            ));
        }
        let count = state_value_count(&fields.dims);
        let mut values = Vec::with_capacity(count);
        for _ in 0..count {
            let value = state_cursor
                .f64()
                .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE020, "native state", msg))?;
            if !value.is_finite()
                || ((id != 1001 && id != 1003) && value < 0.0)
                || (id == 1007 && value.to_bits() != 0.0_f64.to_bits())
            {
                return Err(format_violation(
                    HbpFormatErrorCode::HbpE020,
                    "native state value",
                ));
            }
            values.push(value);
        }
        validate_state_cursor_end(&state_cursor, envelope.entry_end)?;
        cursor.pos = envelope.entry_end;
        snapshots.push(values);
    }
    Ok(snapshots)
}

fn extract_payload(
    data: &[u8],
    layout: &Layout,
    entry: &DirectoryEntry,
) -> Result<Vec<u8>, HbpParseError> {
    match entry.payload {
        EntryPayload::SchemaV1 {
            payload_offset,
            payload_length,
            payload_crc32c,
        } => extract_schema1_payload(data, payload_offset, payload_length, payload_crc32c),
        EntryPayload::SchemaV2 {
            payload_block_id,
            raw_payload_offset,
            raw_payload_length,
            raw_payload_crc32c,
            ..
        } => extract_schema2_payload(
            layout,
            payload_block_id,
            raw_payload_offset,
            raw_payload_length,
            raw_payload_crc32c,
        ),
    }
}

fn extract_schema1_payload(
    data: &[u8],
    payload_offset: usize,
    payload_length: usize,
    payload_crc32c: u32,
) -> Result<Vec<u8>, HbpParseError> {
    let payload_end = payload_offset
        .checked_add(payload_length)
        .ok_or_else(|| format_violation(HbpFormatErrorCode::HbpE013, "truncated payload"))?;
    if payload_end > data.len() {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            "truncated payload",
        ));
    }
    let payload = &data[payload_offset..payload_end];
    if crc32c(payload) != payload_crc32c {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE012,
            "payload crc mismatch",
        ));
    }
    Ok(payload.to_vec())
}

fn extract_schema2_payload(
    layout: &Layout,
    payload_block_id: usize,
    raw_payload_offset: usize,
    raw_payload_length: usize,
    raw_payload_crc32c: u32,
) -> Result<Vec<u8>, HbpParseError> {
    if payload_block_id >= layout.raw_payload_blocks.len() {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE011,
            "schema 2.x directory block id is out of range",
        ));
    }
    let raw_block = &layout.raw_payload_blocks[payload_block_id];
    let payload_end = raw_payload_offset
        .checked_add(raw_payload_length)
        .ok_or_else(|| {
            format_violation(
                HbpFormatErrorCode::HbpE011,
                "schema 2.x day slice exceeds raw block bounds",
            )
        })?;
    if payload_end > raw_block.len() {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE011,
            "schema 2.x day slice exceeds raw block bounds",
        ));
    }
    let payload = &raw_block[raw_payload_offset..payload_end];
    if crc32c(payload) != raw_payload_crc32c {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE012,
            "raw payload crc mismatch",
        ));
    }
    Ok(payload.to_vec())
}

fn read_payload_header(cursor: &mut Cursor<'_>) -> Result<PayloadHeader, HbpParseError> {
    let sim_year_index = cursor
        .u32()
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "payload", msg))?;
    let calendar_year = cursor
        .i32()
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "payload", msg))?;
    let julian_day = cursor
        .u16()
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "payload", msg))?;
    let event_kind = cursor
        .u8()
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "payload", msg))?;
    let payload_schema_minor = cursor
        .u16()
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "payload", msg))?;
    let state_snapshot_count = cursor
        .u16()
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "payload", msg))?
        as usize;

    Ok(PayloadHeader {
        sim_year_index,
        calendar_year,
        julian_day,
        event_kind,
        payload_schema_minor,
        state_snapshot_count,
    })
}

fn validate_payload_key(
    header: &PayloadHeader,
    entry: &DirectoryEntry,
) -> Result<(), HbpParseError> {
    if (
        header.sim_year_index,
        header.calendar_year,
        header.julian_day,
        header.event_kind,
    ) != (
        entry.sim_year_index,
        entry.calendar_year,
        entry.julian_day,
        entry.event_kind,
    ) {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE010,
            "payload and directory key mismatch",
        ));
    }
    Ok(())
}

fn supported_payload_minor(schema_major: u16) -> Result<u16, HbpParseError> {
    match schema_major {
        SUPPORTED_MAJOR_V1 => Ok(SUPPORTED_MINOR_V1),
        SUPPORTED_MAJOR_V2 => Ok(SUPPORTED_MINOR_V2),
        _ => Err(format_violation(
            HbpFormatErrorCode::HbpE003,
            "unsupported schema major",
        )),
    }
}

fn validate_payload_minor(
    schema_major: u16,
    file_schema_minor: u16,
    payload_schema_minor: u16,
) -> Result<(), HbpParseError> {
    let supported_payload_minor = supported_payload_minor(schema_major)?;
    if payload_schema_minor > supported_payload_minor
        || payload_schema_minor > file_schema_minor
        || payload_schema_minor == 2
    {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE004,
            "unsupported payload minor",
        ));
    }
    Ok(())
}

fn parse_latest_event_state(
    cursor: &mut Cursor<'_>,
    layout: &Layout,
    header: &PayloadHeader,
) -> Result<HbpLatestEventState, HbpParseError> {
    match header.event_kind {
        0 => parse_no_event_payload(cursor, header),
        1 => parse_non_runoff_event_payload(cursor, header),
        2 => parse_runoff_event_payload(cursor, layout, header),
        _ => Err(format_violation(
            HbpFormatErrorCode::HbpE010,
            "unsupported event kind",
        )),
    }
}

fn parse_no_event_payload(
    cursor: &mut Cursor<'_>,
    header: &PayloadHeader,
) -> Result<HbpLatestEventState, HbpParseError> {
    let baseflow_volume_m3 =
        scaled_i64_to_nonnegative(read_payload_i64(cursor)?, "baseflow_volume_m3")?;
    let deep_seepage_volume_m3 =
        scaled_i64_to_nonnegative(read_payload_i64(cursor)?, "deep_seepage_volume_m3")?;
    Ok(HbpLatestEventState::NoEvent(HbpNoEventPayload {
        sim_year_index: header.sim_year_index,
        calendar_year: header.calendar_year,
        julian_day: header.julian_day,
        source_event_kind: HbpNoEventKind::NoEvent,
        subsurface_flow_depth_m: None,
        subsurface_flow_volume_m3: None,
        tile_drainage_depth_m: None,
        tile_drainage_volume_m3: None,
        baseflow_volume_m3,
        deep_seepage_volume_m3,
    }))
}

fn parse_non_runoff_event_payload(
    cursor: &mut Cursor<'_>,
    header: &PayloadHeader,
) -> Result<HbpLatestEventState, HbpParseError> {
    let subsurface_flow_depth_m =
        scaled_i64_to_nonnegative(read_payload_i64(cursor)?, "subsurface_flow_depth_m")?;
    let subsurface_flow_volume_m3 =
        scaled_i64_to_nonnegative(read_payload_i64(cursor)?, "subsurface_flow_volume_m3")?;
    let tile_drainage_depth_m =
        scaled_i64_to_nonnegative(read_payload_i64(cursor)?, "tile_drainage_depth_m")?;
    let tile_drainage_volume_m3 =
        scaled_i64_to_nonnegative(read_payload_i64(cursor)?, "tile_drainage_volume_m3")?;
    let baseflow_volume_m3 =
        scaled_i64_to_nonnegative(read_payload_i64(cursor)?, "baseflow_volume_m3")?;
    let deep_seepage_volume_m3 =
        scaled_i64_to_nonnegative(read_payload_i64(cursor)?, "deep_seepage_volume_m3")?;
    Ok(HbpLatestEventState::NoEvent(HbpNoEventPayload {
        sim_year_index: header.sim_year_index,
        calendar_year: header.calendar_year,
        julian_day: header.julian_day,
        source_event_kind: HbpNoEventKind::Subevent,
        subsurface_flow_depth_m: Some(subsurface_flow_depth_m),
        subsurface_flow_volume_m3: Some(subsurface_flow_volume_m3),
        tile_drainage_depth_m: Some(tile_drainage_depth_m),
        tile_drainage_volume_m3: Some(tile_drainage_volume_m3),
        baseflow_volume_m3,
        deep_seepage_volume_m3,
    }))
}

fn parse_runoff_event_payload(
    cursor: &mut Cursor<'_>,
    layout: &Layout,
    header: &PayloadHeader,
) -> Result<HbpLatestEventState, HbpParseError> {
    let duration_seconds = read_payload_f64(cursor)?;
    let _time_of_concentration_hours = read_payload_f64(cursor)?;
    let _overland_flow_alpha = read_payload_f64(cursor)?;
    read_payload_i64_values(cursor, 6)?;
    let peak_runoff_m3_s = read_payload_f64(cursor)?;
    let total_detachment_scaled = read_payload_i64(cursor)?;
    let total_deposition_scaled = read_payload_i64(cursor)?;

    let sediment_concentration_kg_m3 = read_counted_payload_f64_values(
        cursor,
        usize::from(layout.npart),
        "event sediment count mismatch",
    )?;
    let particle_flow_fraction = read_counted_payload_f64_values(
        cursor,
        usize::from(layout.npart),
        "event particle fraction count mismatch",
    )?;

    // SC-INFILE-HBP-001 §3a (ADR-0036): payload minor >= 1 carries the
    // paired hourly surfaces BEFORE the reserved trailing i64s. Strict
    // consumption makes any writer/parser placement divergence a typed
    // failure, never a silent shift.
    let (hourly_runoff_volume_m3, hourly_sediment_mass_kg) = if header.payload_schema_minor >= 1 {
        let volumes = read_counted_payload_f64_values(
            cursor,
            HOURLY_SURFACE_SLOT_COUNT,
            "event hourly runoff-volume count mismatch",
        )?;
        let sediment = read_counted_payload_f64_values(
            cursor,
            HOURLY_SURFACE_SLOT_COUNT,
            "event hourly sediment-mass count mismatch",
        )?;
        validate_hourly_surface(&volumes, "hourly_runoff_volume_m3")?;
        validate_hourly_surface(&sediment, "hourly_sediment_mass_kg")?;
        (volumes, sediment)
    } else {
        (Vec::new(), Vec::new())
    };

    let baseflow_volume_m3 = scaled_i64_to_nonnegative_volume(read_payload_i64(cursor)?)?;
    let deep_seepage_volume_m3 = scaled_i64_to_nonnegative_volume(read_payload_i64(cursor)?)?;

    Ok(HbpLatestEventState::EventPayload(HbpLatestEventPayload {
        sim_year_index: header.sim_year_index,
        calendar_year: header.calendar_year,
        julian_day: header.julian_day,
        duration_seconds,
        peak_runoff_m3_s,
        total_detachment_kg: scaled_i64_to_f64(total_detachment_scaled)? * SCALE_I64,
        total_deposition_kg: scaled_i64_to_f64(total_deposition_scaled)? * SCALE_I64,
        baseflow_volume_m3,
        deep_seepage_volume_m3,
        particle_diameter_m: layout.particle_diameter_m.clone(),
        sediment_concentration_kg_m3,
        particle_flow_fraction,
        hourly_runoff_volume_m3,
        hourly_sediment_mass_kg,
    }))
}

fn scaled_i64_to_nonnegative_volume(value: i64) -> Result<f64, HbpParseError> {
    scaled_i64_to_nonnegative(value, "groundwater/baseflow payload volumes")
}

fn scaled_i64_to_nonnegative(value: i64, field_name: &str) -> Result<f64, HbpParseError> {
    let volume = scaled_i64_to_f64(value)? * SCALE_I64;
    if !volume.is_finite() || volume < 0.0 {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            format!("{field_name} must be finite and non-negative"),
        ));
    }
    Ok(volume)
}

/// SC-INFILE-HBP-001 §3a hourly-surface time base (24 × 1 h).
const HOURLY_SURFACE_SLOT_COUNT: usize = 24;

/// `G-HBP-011`: minor-1 hourly-surface structural closure — every element
/// finite and non-negative (`HBP-E-015`).
fn validate_hourly_surface(values: &[f64], surface: &str) -> Result<(), HbpParseError> {
    for value in values {
        if !value.is_finite() || *value < 0.0 {
            return Err(format_violation(
                HbpFormatErrorCode::HbpE015,
                format!("{surface} elements must be finite and non-negative"),
            ));
        }
    }
    Ok(())
}

fn read_payload_i64(cursor: &mut Cursor<'_>) -> Result<i64, HbpParseError> {
    cursor
        .i64()
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "payload", msg))
}

fn read_payload_f64(cursor: &mut Cursor<'_>) -> Result<f64, HbpParseError> {
    cursor
        .f64()
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "payload", msg))
}

fn read_payload_i64_values(cursor: &mut Cursor<'_>, count: usize) -> Result<(), HbpParseError> {
    for _ in 0..count {
        let _ = read_payload_i64(cursor)?;
    }
    Ok(())
}

fn read_counted_payload_f64_values(
    cursor: &mut Cursor<'_>,
    expected_count: usize,
    mismatch_detail: &'static str,
) -> Result<Vec<f64>, HbpParseError> {
    let count = cursor
        .u32()
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "payload", msg))?
        as usize;
    validate_payload_value_count(count, expected_count, mismatch_detail)?;
    read_payload_f64_values(cursor, count)
}

fn validate_payload_value_count(
    count: usize,
    expected_count: usize,
    mismatch_detail: &'static str,
) -> Result<(), HbpParseError> {
    if count != expected_count {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            mismatch_detail,
        ));
    }
    Ok(())
}

fn read_payload_f64_values(
    cursor: &mut Cursor<'_>,
    count: usize,
) -> Result<Vec<f64>, HbpParseError> {
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        values.push(read_payload_f64(cursor)?);
    }
    Ok(values)
}

fn validate_state_snapshots(
    payload: &[u8],
    cursor: &mut Cursor<'_>,
    layout: &Layout,
    state_snapshot_count: usize,
) -> Result<HashSet<u16>, HbpParseError> {
    let mut state_ids_seen: HashSet<u16> = HashSet::new();
    for _ in 0..state_snapshot_count {
        validate_state_snapshot(payload, cursor, layout, &mut state_ids_seen)?;
    }
    Ok(state_ids_seen)
}

fn validate_state_snapshot(
    payload: &[u8],
    cursor: &mut Cursor<'_>,
    layout: &Layout,
    state_ids_seen: &mut HashSet<u16>,
) -> Result<(), HbpParseError> {
    let envelope = read_state_envelope(payload, cursor)?;
    validate_unique_state_id(state_ids_seen, envelope.state_id)?;

    let mut state_cursor = Cursor::new(payload, cursor.pos);
    let fields = read_state_schema_fields(&mut state_cursor)?;
    validate_state_schema(envelope.state_id, &fields, layout)?;
    read_state_values(
        &mut state_cursor,
        fields.representation_class,
        state_value_count(&fields.dims),
    )?;
    validate_state_cursor_end(&state_cursor, envelope.entry_end)?;
    validate_required_state_flag(fields.required_flag)?;

    cursor.pos = envelope.entry_end;
    Ok(())
}

fn read_state_envelope(
    payload: &[u8],
    cursor: &mut Cursor<'_>,
) -> Result<StateEnvelope, HbpParseError> {
    let state_id = read_state_u16(cursor)?;
    let entry_length = read_state_u32(cursor)? as usize;
    let entry_end = cursor
        .pos
        .checked_add(entry_length)
        .ok_or_else(|| format_violation(HbpFormatErrorCode::HbpE013, "truncated state entry"))?;
    validate_state_entry_bounds(entry_end, payload.len())?;
    Ok(StateEnvelope {
        state_id,
        entry_end,
    })
}

fn validate_state_entry_bounds(entry_end: usize, payload_len: usize) -> Result<(), HbpParseError> {
    if entry_end > payload_len {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            "truncated state entry",
        ));
    }
    Ok(())
}

fn validate_unique_state_id(
    state_ids_seen: &mut HashSet<u16>,
    state_id: u16,
) -> Result<(), HbpParseError> {
    if !state_ids_seen.insert(state_id) {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            "duplicate state id",
        ));
    }
    Ok(())
}

fn read_state_schema_fields(cursor: &mut Cursor<'_>) -> Result<StateSchemaFields, HbpParseError> {
    let required_flag = read_state_u8(cursor)?;
    let representation_class = read_state_u8(cursor)?;
    let unit_class = read_state_u16(cursor)?;
    let rank = read_state_u8(cursor)? as usize;
    let dims = read_state_dims(cursor, rank)?;

    Ok(StateSchemaFields {
        required_flag,
        representation_class,
        unit_class,
        rank,
        dims,
    })
}

fn read_state_dims(cursor: &mut Cursor<'_>, rank: usize) -> Result<Vec<u32>, HbpParseError> {
    let mut dims = Vec::with_capacity(rank);
    for _ in 0..rank {
        dims.push(read_state_u32(cursor)?);
    }
    Ok(dims)
}

fn validate_state_schema(
    state_id: u16,
    fields: &StateSchemaFields,
    layout: &Layout,
) -> Result<(), HbpParseError> {
    if let Some(expected) = expected_state_schema(state_id) {
        validate_expected_state_schema(fields, expected, layout)?;
    }
    Ok(())
}

fn validate_expected_state_schema(
    fields: &StateSchemaFields,
    expected: (u8, u8, u16, u8, u8),
    layout: &Layout,
) -> Result<(), HbpParseError> {
    validate_expected_required_flag(fields.required_flag, expected.0)?;
    validate_expected_representation(fields.representation_class, expected.1)?;
    validate_expected_unit_class(fields.unit_class, expected.2)?;
    validate_expected_rank(fields.rank, expected.3)?;
    validate_expected_dims(&fields.dims, expected.4, layout)
}

fn validate_expected_required_flag(actual: u8, expected: u8) -> Result<(), HbpParseError> {
    if actual != expected {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            "state required flag does not match registry",
        ));
    }
    Ok(())
}

fn validate_expected_representation(actual: u8, expected: u8) -> Result<(), HbpParseError> {
    if actual != expected {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            "state representation does not match registry",
        ));
    }
    Ok(())
}

fn validate_expected_unit_class(actual: u16, expected: u16) -> Result<(), HbpParseError> {
    if actual != expected {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            "state unit class does not match registry",
        ));
    }
    Ok(())
}

fn validate_expected_rank(actual: usize, expected: u8) -> Result<(), HbpParseError> {
    if actual as u8 != expected {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            "state rank does not match registry",
        ));
    }
    Ok(())
}

fn validate_expected_dims(
    actual: &[u32],
    expected_kind: u8,
    layout: &Layout,
) -> Result<(), HbpParseError> {
    let expected_dims = expected_dims(expected_kind, layout)?;
    if actual != expected_dims {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            "state dimensions do not match registry",
        ));
    }
    Ok(())
}

fn state_value_count(dims: &[u32]) -> usize {
    let mut value_count: usize = 1;
    for dim in dims {
        value_count = value_count.saturating_mul(*dim as usize);
    }
    value_count
}

fn read_state_values(
    cursor: &mut Cursor<'_>,
    representation_class: u8,
    value_count: usize,
) -> Result<(), HbpParseError> {
    match representation_class {
        1 => read_state_i64_values(cursor, value_count),
        2 => read_state_f64_values(cursor, value_count),
        _ => Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            "unsupported state representation",
        )),
    }
}

fn read_state_i64_values(cursor: &mut Cursor<'_>, count: usize) -> Result<(), HbpParseError> {
    for _ in 0..count {
        let _ = cursor
            .i64()
            .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "state entry", msg))?;
    }
    Ok(())
}

fn read_state_f64_values(cursor: &mut Cursor<'_>, count: usize) -> Result<(), HbpParseError> {
    for _ in 0..count {
        let _ = cursor
            .f64()
            .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "state entry", msg))?;
    }
    Ok(())
}

fn validate_state_cursor_end(
    state_cursor: &Cursor<'_>,
    entry_end: usize,
) -> Result<(), HbpParseError> {
    if state_cursor.pos != entry_end {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            "state entry length mismatch",
        ));
    }
    Ok(())
}

fn validate_required_state_flag(required_flag: u8) -> Result<(), HbpParseError> {
    if required_flag != 1 {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            "required state marked optional",
        ));
    }
    Ok(())
}

fn read_state_u8(cursor: &mut Cursor<'_>) -> Result<u8, HbpParseError> {
    cursor
        .u8()
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "state entry", msg))
}

fn read_state_u16(cursor: &mut Cursor<'_>) -> Result<u16, HbpParseError> {
    cursor
        .u16()
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "state entry", msg))
}

fn read_state_u32(cursor: &mut Cursor<'_>) -> Result<u32, HbpParseError> {
    cursor
        .u32()
        .map_err(|msg| map_cursor_err(HbpFormatErrorCode::HbpE013, "state entry", msg))
}

fn validate_payload_consumed(cursor: &Cursor<'_>, payload_len: usize) -> Result<(), HbpParseError> {
    if cursor.pos != payload_len {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            "payload has trailing bytes",
        ));
    }
    Ok(())
}

fn validate_required_state_ids(state_ids_seen: &HashSet<u16>) -> Result<(), HbpParseError> {
    if let Some(missing) = REQUIRED_STATE_IDS
        .iter()
        .find(|state_id| !state_ids_seen.contains(state_id))
    {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE013,
            format!("required state id missing: {missing}"),
        ));
    }
    Ok(())
}
