#![allow(
    clippy::cast_lossless,
    clippy::cast_possible_truncation,
    clippy::case_sensitive_file_extension_comparisons,
    clippy::items_after_statements,
    clippy::match_same_arms,
    clippy::missing_errors_doc,
    clippy::module_name_repetitions,
    clippy::redundant_closure_for_method_calls,
    clippy::too_many_lines
)]

use serde::Deserialize;
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

mod cursor;
mod error;
mod helpers;
mod internal_types;
mod layout_parser;
mod path;
mod payload_validator;
mod types;

use layout_parser::parse_layout;
use path::resolve_path;
use payload_validator::{validate_native_payload, validate_payload};

use cursor::Cursor;
pub use error::{HbpFormatErrorCode, HbpParseError};
use helpers::{
    crc32c, decode_zlib_block, expected_dims, expected_state_schema, format_violation,
    key_in_year_table, map_cursor_err, scaled_i64_to_f64, u64_to_usize, validate_year_table,
};
use internal_types::{DirectoryEntry, EntryPayload, Layout, PayloadBlockEntry, YearEntry};
pub use types::{
    GroundwaterReservoir, HbpDayRecord, HbpDirectoryEntry, HbpLatestEventPayload,
    HbpLatestEventState, HbpNativeDay, HbpNativeHistory, HbpNativeRefusalReceipt, HbpNoEventKind,
    HbpNoEventPayload, HbpParseOptions, HbpParseResult, HbpPathResolution, HbpPayloadBlock,
    HbpPayloadLocator, HbpSchemaProfile, HbpWarning, HbpWarningCode, HbpYearEntry, NativeBinding,
    NativeContext, NativeExpectedDay, NativeHeaderProvenance, NativeLaneContext, NativeReceiver,
    NativeSource, NativeStateSnapshot, ValidatedNativeHbpPrefix,
};

#[allow(clippy::float_cmp)] // Native context geometry and common width are exact custody values.
pub(super) fn parse_native_context(value: &str) -> Result<NativeContext, HbpParseError> {
    let mut context: NativeContext = serde_json::from_str(value)
        .map_err(|_| format_violation(HbpFormatErrorCode::HbpE017, "native context"))?;
    // serde_json without its global `float_roundtrip` feature may parse a
    // shortest f64 to its neighbour.  Native context has exactly these six
    // scientific f64 fields; reparse their raw JSON tokens with Rust's exact
    // f64 parser locally so this does not alter unrelated JSON consumers.
    let raw: RawNativeContext = serde_json::from_str(value)
        .map_err(|_| format_violation(HbpFormatErrorCode::HbpE017, "native context f64 fields"))?;
    for (index, lane) in raw.lanes.iter().enumerate() {
        context.lanes[index].binding.area_m2 = native_raw_f64(&lane.binding.area_m2)?;
        context.lanes[index].length_m = native_raw_f64(&lane.length_m)?;
        context.lanes[index].width_m = native_raw_f64(&lane.width_m)?;
    }
    let canonical = serde_json::to_string(&context)
        .map_err(|_| format_violation(HbpFormatErrorCode::HbpE017, "native context"))?;
    if canonical != value {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE017,
            "native context byte order",
        ));
    }
    if context.schema != "openwepp.hbp.native-context" || context.version != 1 {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE017,
            "native context schema",
        ));
    }
    if context.groundwater_reservoir != "disabled" {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE017,
            "native context groundwater",
        ));
    }
    if context.lanes[0].lane_id != 0
        || context.lanes[1].lane_id != 1
        || context.terminal_lane_id != 1
    {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE017,
            "native context lanes",
        ));
    }
    if context.terminal_receiver.runfile_key != "native_watershed_receiver_profile" {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE017,
            "native context receiver",
        ));
    }
    if context.expected_days.is_empty() {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE017,
            "native context chronology",
        ));
    }
    let bounded = |field: &str| field.len() <= 4096;
    let hexes = std::iter::once(&context.descriptor_sha256)
        .chain(std::iter::once(&context.supplied_v4_sha256))
        .chain(std::iter::once(&context.runfile_sha256))
        .chain(std::iter::once(&context.producer_binary_sha256))
        .chain(std::iter::once(
            &context.terminal_receiver.receiver_profile_sha256,
        ))
        .chain(context.lanes.iter().flat_map(|lane| {
            [
                &lane.soil.sha256,
                &lane.slope.sha256,
                &lane.management.sha256,
            ]
        }));
    for digest in hexes {
        let _ = native_hex_digest(digest)?;
    }
    let all_strings_bounded = [
        &context.schema,
        &context.descriptor_sha256,
        &context.supplied_v4_sha256,
        &context.runfile_sha256,
        &context.producer_binary_sha256,
        &context.created_utc,
        &context.groundwater_reservoir,
        &context.terminal_receiver.runfile_key,
        &context.terminal_receiver.source_uri,
        &context.terminal_receiver.receiver_profile_sha256,
    ]
    .into_iter()
    .all(|field| bounded(field))
        && context.lanes.iter().all(|lane| {
            [
                &lane.binding.source_id,
                &lane.binding.provider_id,
                &lane.binding.tile_id,
                &lane.binding.area_id,
                &lane.binding.calendar,
                &lane.binding.epoch_utc,
                &lane.soil.source_uri,
                &lane.soil.sha256,
                &lane.slope.source_uri,
                &lane.slope.sha256,
                &lane.management.source_uri,
                &lane.management.sha256,
            ]
            .into_iter()
            .all(|field| bounded(field))
        })
        && context.expected_days.iter().all(|day| {
            [
                &day.upper.source_id,
                &day.upper.provider_id,
                &day.upper.tile_id,
                &day.upper.area_id,
                &day.upper.utc_date,
                &day.lower.source_id,
                &day.lower.provider_id,
                &day.lower.tile_id,
                &day.lower.area_id,
                &day.lower.utc_date,
            ]
            .into_iter()
            .all(|field| bounded(field))
        });
    if !all_strings_bounded
        || !bounded(&context.created_utc)
        || !native_utc_timestamp(&context.created_utc)
        || context.terminal_receiver.source_uri.starts_with('/')
        || context.lanes.iter().enumerate().any(|(index, lane)| {
            lane.binding.run_id != context.run_id
                || !native_utc_timestamp(&lane.binding.epoch_utc)
                || lane.management.source_uri != format!("/lanes/{index}/vegetated/management_utf8")
                || lane.layer_count == 0
                || !lane.length_m.is_finite()
                || lane.length_m <= 0.0
                || !lane.width_m.is_finite()
                || lane.width_m <= 0.0
                || !lane.binding.area_m2.is_finite()
                || lane.binding.area_m2 <= 0.0
                // Exact geometry equality is part of the canonical native
                // context representation; tolerance would accept altered
                // custody bytes.
                || lane.length_m * lane.width_m != lane.binding.area_m2
        })
        // The paired lanes carry one authenticated common width exactly.
        || context.lanes[0].width_m != context.lanes[1].width_m
        || context.lanes[0].layer_count != context.lanes[1].layer_count
    {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE017,
            "native context domains",
        ));
    }
    let mut prior: Option<&NativeExpectedDay> = None;
    for expected in &context.expected_days {
        for (lane, identity) in context.lanes.iter().zip([&expected.upper, &expected.lower]) {
            if lane.binding.source_id != identity.source_id
                || lane.binding.provider_id != identity.provider_id
                || lane.binding.tile_id != identity.tile_id
                || lane.binding.area_id != identity.area_id
                || identity.start_epoch_s >= identity.end_epoch_s
                || !bounded(&identity.utc_date)
                || native_calendar_day(&identity.utc_date).is_err()
            {
                return Err(format_violation(
                    HbpFormatErrorCode::HbpE022,
                    "native expected identity binding",
                ));
            }
        }
        if expected.upper.day_ordinal != expected.lower.day_ordinal
            || expected.upper.utc_date != expected.lower.utc_date
            || expected.upper.start_epoch_s != expected.lower.start_epoch_s
            || expected.upper.end_epoch_s != expected.lower.end_epoch_s
            || expected.upper.day_interval_id != expected.lower.day_interval_id
        {
            return Err(format_violation(
                HbpFormatErrorCode::HbpE022,
                "native paired expected chronology",
            ));
        }
        if let Some(previous) = prior
            && (Some(expected.upper.day_ordinal) != previous.upper.day_ordinal.checked_add(1)
                || Some(expected.lower.day_ordinal) != previous.lower.day_ordinal.checked_add(1)
                || expected.upper.start_epoch_s != previous.upper.end_epoch_s
                || expected.lower.start_epoch_s != previous.lower.end_epoch_s
                || Some(expected.upper.day_interval_id)
                    != previous.upper.day_interval_id.checked_add(1)
                || Some(expected.lower.day_interval_id)
                    != previous.lower.day_interval_id.checked_add(1)
                || !native_next_calendar_day(&previous.upper.utc_date, &expected.upper.utc_date)?)
        {
            return Err(format_violation(
                HbpFormatErrorCode::HbpE022,
                "native expected chronology order",
            ));
        }
        prior = Some(expected);
    }
    Ok(context)
}

#[derive(Deserialize)]
struct RawNativeContext {
    lanes: [RawNativeLane; 2],
}

#[derive(Deserialize)]
struct RawNativeLane {
    binding: RawNativeBinding,
    length_m: Box<RawValue>,
    width_m: Box<RawValue>,
}

#[derive(Deserialize)]
struct RawNativeBinding {
    area_m2: Box<RawValue>,
}

fn native_raw_f64(value: &RawValue) -> Result<f64, HbpParseError> {
    let token = value.get();
    if token.starts_with('"') {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE017,
            "native context f64 token",
        ));
    }
    token
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
        .ok_or_else(|| format_violation(HbpFormatErrorCode::HbpE017, "native context f64 token"))
}

pub(super) fn native_calendar_day(value: &str) -> Result<(i32, u16), HbpParseError> {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE022,
            "native UTC date",
        ));
    }
    if !bytes[0..4].iter().all(u8::is_ascii_digit)
        || !bytes[5..7].iter().all(u8::is_ascii_digit)
        || !bytes[8..10].iter().all(u8::is_ascii_digit)
    {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE022,
            "native UTC date",
        ));
    }
    let year = value[0..4]
        .parse::<i32>()
        .map_err(|_| format_violation(HbpFormatErrorCode::HbpE022, "native UTC date"))?;
    let month = value[5..7]
        .parse::<usize>()
        .map_err(|_| format_violation(HbpFormatErrorCode::HbpE022, "native UTC date"))?;
    let day = value[8..10]
        .parse::<u16>()
        .map_err(|_| format_violation(HbpFormatErrorCode::HbpE022, "native UTC date"))?;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let lengths = [
        31_u16,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if month == 0 || month > lengths.len() || day == 0 || day > lengths[month - 1] {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE022,
            "native UTC date",
        ));
    }
    Ok((year, lengths[..month - 1].iter().sum::<u16>() + day))
}

fn native_utc_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes[19] != b'Z'
        || ![0..4, 5..7, 8..10, 11..13, 14..16, 17..19]
            .into_iter()
            .flatten()
            .all(|index| bytes[index].is_ascii_digit())
        || native_calendar_day(&value[..10]).is_err()
    {
        return false;
    }
    value[11..13]
        .parse::<u8>()
        .ok()
        .is_some_and(|hour| hour < 24)
        && value[14..16]
            .parse::<u8>()
            .ok()
            .is_some_and(|minute| minute < 60)
        && value[17..19]
            .parse::<u8>()
            .ok()
            .is_some_and(|second| second < 60)
}

fn native_next_calendar_day(previous: &str, next: &str) -> Result<bool, HbpParseError> {
    let (previous_year, previous_julian) = native_calendar_day(previous)?;
    let (next_year, next_julian) = native_calendar_day(next)?;
    let previous_days =
        if previous_year % 4 == 0 && (previous_year % 100 != 0 || previous_year % 400 == 0) {
            366
        } else {
            365
        };
    Ok(
        (next_year == previous_year && next_julian == previous_julian + 1)
            || (next_year == previous_year + 1
                && previous_julian == previous_days
                && next_julian == 1),
    )
}

fn native_hex_digest(value: &str) -> Result<[u8; 32], HbpParseError> {
    if value.len() != 64
        || !value.bytes().all(|byte| {
            byte.is_ascii_digit() || (byte.is_ascii_lowercase() && byte.is_ascii_hexdigit())
        })
    {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE017,
            "native lowercase hex digest",
        ));
    }
    let mut output = [0; 32];
    for (index, slot) in output.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&value[index * 2..index * 2 + 2], 16)
            .map_err(|_| format_violation(HbpFormatErrorCode::HbpE017, "native hex digest"))?;
    }
    Ok(output)
}

pub(super) const MAGIC: &[u8; 8] = b"WFPHBP01";
pub(super) const FOOTER_MAGIC: &[u8; 8] = b"ENDHBP01";
pub(super) const SUPPORTED_MAJOR_V1: u16 = 1;
// SC-INFILE-HBP-001 v0.2.0 / ADR-0036: minor 1 adds the paired hourly
// EVENT surfaces (`hourly_runoff_volume_m3[24]` + `hourly_sediment_mass_kg[24]`).
pub(super) const SUPPORTED_MINOR_V1: u16 = 2;
pub(super) const SUPPORTED_MAJOR_V2: u16 = 2;
pub(super) const SUPPORTED_MINOR_V2: u16 = 1;
pub(super) const PAYLOAD_CODEC_ZLIB: u8 = 1;
pub(super) const DIM_SCALAR: u8 = 0;
pub(super) const DIM_NOFE: u8 = 1;
pub(super) const DIM_NOFE_LAYERS: u8 = 2;
pub(super) const SCALE_I64: f64 = 1e-9;

pub(super) const REQUIRED_STATE_IDS: &[u16] = &[
    1, 2, 3, 4, 5, 6, 7, 100, 101, 102, 103, 104, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209,
    210, 300, 900, 901,
];

pub(super) fn parse_hbp_from_bytes_internal(
    bytes: &[u8],
    source_path: &Path,
    options: HbpParseOptions,
) -> Result<(HbpParseResult, Option<HbpLatestEventState>), HbpParseError> {
    let (resolved_path, path_resolution, warnings) = resolve_path(source_path)?;

    let layout = parse_layout(bytes)?;

    if layout.schema_major == SUPPORTED_MAJOR_V1 && layout.schema_minor == 2 {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE021,
            "native HBP requires complete-history API",
        ));
    }

    if let Some(expected_id) = options.expected_hillslope_id
        && layout.hillslope_id != expected_id
    {
        return Err(HbpParseError::HillslopeIdMismatch {
            expected: expected_id,
            found: layout.hillslope_id,
        });
    }

    let mut latest_event_state = None;
    for entry in &layout.entries {
        let payload_validation = validate_payload(bytes, &layout, entry)?;
        latest_event_state = Some(payload_validation.latest_event_state);
    }

    let year_entries = layout
        .years
        .iter()
        .map(|entry| HbpYearEntry {
            sim_year_index: entry.sim_year_index,
            calendar_year: entry.calendar_year,
            days_in_year: entry.days_in_year,
            first_julian_day: entry.first_julian_day,
            last_julian_day: entry.last_julian_day,
            single_storm_flag: entry.single_storm_flag,
        })
        .collect::<Vec<_>>();

    let directory_entries = layout
        .entries
        .iter()
        .map(|entry| {
            let payload = match entry.payload {
                EntryPayload::SchemaV1 {
                    payload_offset,
                    payload_length,
                    payload_crc32c,
                } => HbpPayloadLocator::Schema1 {
                    payload_offset_bytes: payload_offset as u64,
                    payload_length_bytes: payload_length as u32,
                    payload_crc32c,
                },
                EntryPayload::SchemaV2 {
                    payload_block_id,
                    day_in_block_index,
                    raw_payload_offset,
                    raw_payload_length,
                    raw_payload_crc32c,
                } => HbpPayloadLocator::Schema2 {
                    payload_block_id: payload_block_id as u32,
                    day_in_block_index,
                    raw_payload_offset_in_block_bytes: raw_payload_offset as u32,
                    raw_payload_length_bytes: raw_payload_length as u32,
                    raw_payload_crc32c,
                },
            };

            HbpDirectoryEntry {
                sim_year_index: entry.sim_year_index,
                calendar_year: entry.calendar_year,
                julian_day: entry.julian_day,
                event_kind: entry.event_kind,
                payload,
            }
        })
        .collect::<Vec<_>>();

    let payload_blocks = layout
        .payload_blocks
        .iter()
        .map(|entry| HbpPayloadBlock {
            payload_block_id: entry.payload_block_id,
            sim_year_index: entry.sim_year_index,
            block_day_slot_count: entry.block_day_slot_count,
            represented_day_count: entry.represented_day_count,
            stored_block_offset_bytes: entry.stored_block_offset as u64,
            stored_block_length_bytes: entry.stored_block_length as u32,
            raw_block_length_bytes: entry.raw_block_length as u32,
            payload_codec: entry.payload_codec,
            stored_block_crc32c: entry.stored_block_crc32c,
            raw_block_crc32c: entry.raw_block_crc32c,
        })
        .collect::<Vec<_>>();

    let schema_profile = if layout.schema_major == SUPPORTED_MAJOR_V2 {
        HbpSchemaProfile::Schema2x
    } else if layout.schema_minor == 2 {
        HbpSchemaProfile::NativeWatershed12
    } else {
        HbpSchemaProfile::Schema1x
    };

    Ok((
        HbpParseResult {
            resolved_path,
            path_resolution,
            schema_profile,
            schema_major: layout.schema_major,
            schema_minor: layout.schema_minor,
            hillslope_id: layout.hillslope_id,
            nyear: layout.nyear,
            begin_year: layout.begin_year,
            npart: layout.npart,
            particle_diameter_m: layout.particle_diameter_m.clone(),
            nofe: layout.nofe,
            max_layers: layout.max_layers,
            simulation_mode: layout.simulation_mode,
            native_context: layout.native_context.clone(),
            record_count: layout.entries.len() as u32,
            block_count: layout.payload_blocks.len() as u32,
            year_entries,
            directory_entries,
            payload_blocks,
            warnings,
        },
        latest_event_state,
    ))
}

pub fn parse_hbp_from_bytes(
    bytes: &[u8],
    source_path: &Path,
    options: HbpParseOptions,
) -> Result<HbpParseResult, HbpParseError> {
    let (parsed, _) = parse_hbp_from_bytes_internal(bytes, source_path, options)?;
    Ok(parsed)
}

/// Read the complete ordered HBP1.2 native history.  Legacy latest-event APIs
/// intentionally do not use this surface because they cannot retain terminal
/// lateral flow or disabled-groundwater semantics.
pub fn parse_native_hbp_history_from_bytes(
    bytes: &[u8],
    source_path: &Path,
    options: HbpParseOptions,
) -> Result<HbpNativeHistory, HbpParseError> {
    parse_native_hbp_from_bytes(bytes, source_path, options, false).map(|value| value.history)
}

/// Strict checkpoint-only parser for a nonempty leading native HBP prefix.
/// It shares all structural, provenance, payload and physical validation with
/// complete history admission, changing only the final cardinality rule.
pub fn parse_native_hbp_prefix_from_bytes(
    bytes: &[u8],
    source_path: &Path,
    options: HbpParseOptions,
) -> Result<ValidatedNativeHbpPrefix, HbpParseError> {
    parse_native_hbp_from_bytes(bytes, source_path, options, true)
}

fn parse_native_hbp_from_bytes(
    bytes: &[u8],
    source_path: &Path,
    options: HbpParseOptions,
    allow_prefix: bool,
) -> Result<ValidatedNativeHbpPrefix, HbpParseError> {
    let _ = resolve_path(source_path)?;
    let layout = parse_layout(bytes)?;
    if layout.schema_major != SUPPORTED_MAJOR_V1 || layout.schema_minor != 2 {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE016,
            "native history profile",
        ));
    }
    if let Some(expected_id) = options.expected_hillslope_id
        && layout.hillslope_id != expected_id
    {
        return Err(HbpParseError::HillslopeIdMismatch {
            expected: expected_id,
            found: layout.hillslope_id,
        });
    }
    let context = layout
        .native_context_typed
        .as_ref()
        .ok_or_else(|| format_violation(HbpFormatErrorCode::HbpE017, "native context missing"))?;
    let provenance = layout
        .header_provenance
        .as_ref()
        .ok_or_else(|| format_violation(HbpFormatErrorCode::HbpE016, "native header provenance"))?;
    let context_digest: [u8; 32] = Sha256::digest(
        layout
            .native_context
            .as_ref()
            .ok_or_else(|| format_violation(HbpFormatErrorCode::HbpE017, "native context missing"))?
            .as_bytes(),
    )
    .into();
    if provenance.profile_label != "openwepp-native-watershed-hbp/1"
        || provenance.units_label != "SI-native-v1"
        || provenance.producer_label != format!("sha256:{}", context.producer_binary_sha256)
        || provenance.created_utc != context.created_utc
        || provenance.descriptor_sha256 != native_hex_digest(&context.descriptor_sha256)?
        || provenance.context_sha256 != context_digest
    {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE018,
            "native header/context provenance",
        ));
    }
    let days = layout
        .entries
        .iter()
        .map(|entry| validate_native_payload(bytes, &layout, entry))
        .collect::<Result<Vec<_>, _>>()?;
    let cardinality_ok = if allow_prefix {
        !days.is_empty() && days.len() <= context.expected_days.len()
    } else {
        days.len() == context.expected_days.len()
    };
    if !cardinality_ok {
        return Err(format_violation(
            HbpFormatErrorCode::HbpE022,
            "native history cardinality",
        ));
    }
    let canonical_context = layout
        .native_context
        .clone()
        .ok_or_else(|| format_violation(HbpFormatErrorCode::HbpE017, "native context missing"))?;
    Ok(ValidatedNativeHbpPrefix {
        packet: bytes.to_vec(),
        packet_sha256: Sha256::digest(bytes).into(),
        canonical_context,
        history: HbpNativeHistory {
            hillslope_id: layout.hillslope_id,
            particle_diameter_m: layout.particle_diameter_m.clone(),
            nofe: layout.nofe,
            max_layers: layout.max_layers,
            context: context.clone(),
            provenance: provenance.clone(),
            days,
        },
    })
}

pub fn parse_hbp_from_bytes_with_latest_event_payload(
    bytes: &[u8],
    source_path: &Path,
    options: HbpParseOptions,
) -> Result<(HbpParseResult, Option<HbpLatestEventPayload>), HbpParseError> {
    let (parsed, latest_event_state) =
        parse_hbp_from_bytes_with_latest_event_state(bytes, source_path, options)?;
    Ok((parsed, latest_payload_from_state(latest_event_state)))
}

fn latest_payload_from_state(
    latest_event_state: Option<HbpLatestEventState>,
) -> Option<HbpLatestEventPayload> {
    match latest_event_state {
        Some(HbpLatestEventState::EventPayload(payload)) => Some(payload),
        Some(HbpLatestEventState::NoEvent(_)) | None => None,
    }
}

pub fn parse_hbp_from_bytes_with_latest_event_state(
    bytes: &[u8],
    source_path: &Path,
    options: HbpParseOptions,
) -> Result<(HbpParseResult, Option<HbpLatestEventState>), HbpParseError> {
    parse_hbp_from_bytes_internal(bytes, source_path, options)
}

pub fn parse_hbp_from_path(
    path: impl AsRef<Path>,
    options: HbpParseOptions,
) -> Result<HbpParseResult, HbpParseError> {
    let (resolved_path, _path_resolution, _warnings) = resolve_path(path.as_ref())?;
    let bytes = fs::read(&resolved_path).map_err(|source| HbpParseError::InputOpenError {
        path: resolved_path.clone(),
        source,
    })?;
    parse_hbp_from_bytes(&bytes, path.as_ref(), options)
}

pub fn parse_hbp_from_path_with_latest_event_payload(
    path: impl AsRef<Path>,
    options: HbpParseOptions,
) -> Result<(HbpParseResult, Option<HbpLatestEventPayload>), HbpParseError> {
    let (parsed, latest_event_state) = parse_hbp_from_path_with_latest_event_state(path, options)?;
    Ok((parsed, latest_payload_from_state(latest_event_state)))
}

pub fn parse_hbp_from_path_with_latest_event_state(
    path: impl AsRef<Path>,
    options: HbpParseOptions,
) -> Result<(HbpParseResult, Option<HbpLatestEventState>), HbpParseError> {
    let (resolved_path, _path_resolution, _warnings) = resolve_path(path.as_ref())?;
    let bytes = fs::read(&resolved_path).map_err(|source| HbpParseError::InputOpenError {
        path: resolved_path.clone(),
        source,
    })?;
    parse_hbp_from_bytes_with_latest_event_state(&bytes, path.as_ref(), options)
}

#[cfg(test)]
mod native_context_tests {
    use super::types::NativeDayIdentity;
    use super::*;

    fn context(number: f64) -> NativeContext {
        let digest = "a".repeat(64);
        let binding = |area_m2| NativeBinding {
            run_id: 7,
            source_id: "source".into(),
            provider_id: "provider".into(),
            tile_id: "tile".into(),
            area_id: "area".into(),
            area_m2,
            calendar: "gregorian".into(),
            epoch_utc: "1990-05-09T00:00:00Z".into(),
        };
        let source = |uri: String| NativeSource {
            source_uri: uri,
            sha256: digest.clone(),
        };
        let lane = |id, area| NativeLaneContext {
            lane_id: id,
            binding: binding(area),
            soil: source("soil".into()),
            slope: source("slope".into()),
            management: source(format!("/lanes/{id}/vegetated/management_utf8")),
            length_m: number,
            width_m: number,
            layer_count: 1,
        };
        let identity = NativeDayIdentity {
            source_id: "source".into(),
            provider_id: "provider".into(),
            tile_id: "tile".into(),
            area_id: "area".into(),
            day_ordinal: 1,
            utc_date: "1990-05-09".into(),
            start_epoch_s: 1,
            end_epoch_s: 2,
            day_interval_id: 1,
        };
        NativeContext {
            schema: "openwepp.hbp.native-context".into(),
            version: 1,
            run_id: 7,
            hillslope_id: 1,
            descriptor_sha256: digest.clone(),
            supplied_v4_sha256: digest.clone(),
            runfile_sha256: digest.clone(),
            producer_binary_sha256: digest.clone(),
            created_utc: "1990-05-09T00:00:00Z".into(),
            lanes: [lane(0, number * number), lane(1, number * number)],
            terminal_lane_id: 1,
            terminal_receiver: NativeReceiver {
                runfile_key: "native_watershed_receiver_profile".into(),
                source_uri: "../receiver/receiver.json".into(),
                receiver_profile_sha256: digest,
                watershed_element_id: 2,
                channel_id: 1,
            },
            expected_days: vec![NativeExpectedDay {
                upper: identity.clone(),
                lower: identity,
            }],
            groundwater_reservoir: "disabled".into(),
        }
    }

    #[test]
    fn native_context_local_f64_decode_preserves_shortest_roundtrip() {
        let value = 51.248_178_375_505_404_f64;
        let bytes = serde_json::to_string(&context(value)).expect("context JSON");
        let parsed = parse_native_context(&bytes).expect("local context parse");
        assert_eq!(parsed.lanes[0].length_m.to_bits(), value.to_bits());
        assert_eq!(
            serde_json::to_string(&parsed).expect("canonical JSON"),
            bytes
        );
    }

    #[test]
    fn native_context_raw_number_decode_is_structural_not_string_scanning() {
        let value = 51.248_178_375_505_404_f64;
        let mut context = context(value);
        context.lanes[0].binding.source_id = r#"literal \"length_m\":1e999"#.into();
        context.expected_days[0].upper.source_id = context.lanes[0].binding.source_id.clone();
        let bytes = serde_json::to_string(&context).expect("context JSON");
        let parsed = parse_native_context(&bytes).expect("quoted key-like text is not a number");
        assert_eq!(parsed.lanes[0].length_m.to_bits(), value.to_bits());
    }

    #[test]
    fn native_context_accepts_canonical_exponent_geometry_tokens() {
        let mut context = context(10.0);
        for lane in &mut context.lanes {
            lane.binding.area_m2 = 1.0;
            lane.length_m = 1.0e-20;
            lane.width_m = 1.0e20;
        }
        let bytes = serde_json::to_string(&context).expect("context JSON");
        assert!(bytes.contains("1e-20") || bytes.contains("1e-20"));
        let parsed = parse_native_context(&bytes).expect("exponent geometry must parse");
        assert_eq!(parsed.lanes[0].length_m.to_bits(), 1.0e-20_f64.to_bits());
    }

    #[test]
    fn native_context_rejects_invalid_timestamp_and_paired_day_identity() {
        let mut invalid_timestamp = context(10.0);
        invalid_timestamp.created_utc = "1990-05-09T24:00:00Z".into();
        let bytes = serde_json::to_string(&invalid_timestamp).expect("context JSON");
        assert_eq!(
            parse_native_context(&bytes)
                .expect_err("hour 24 must be rejected")
                .contract_error_id(),
            "HBP-E-017"
        );

        let mut mismatched = context(10.0);
        mismatched.expected_days[0].lower.day_ordinal = 2;
        let bytes = serde_json::to_string(&mismatched).expect("context JSON");
        assert_eq!(
            parse_native_context(&bytes)
                .expect_err("paired ordinal mismatch must be rejected")
                .contract_error_id(),
            "HBP-E-022"
        );

        let mut invalid_epoch = context(10.0);
        invalid_epoch.lanes[0].binding.epoch_utc = "1990-05-09T00:60:00Z".into();
        let bytes = serde_json::to_string(&invalid_epoch).expect("context JSON");
        assert_eq!(
            parse_native_context(&bytes)
                .expect_err("minute 60 must be rejected")
                .contract_error_id(),
            "HBP-E-017"
        );
    }

    #[test]
    fn native_context_rejects_noncontiguous_calendar_and_epoch_history() {
        let mut context = context(10.0);
        let mut day_two = context.expected_days[0].clone();
        for identity in [&mut day_two.upper, &mut day_two.lower] {
            identity.day_ordinal = 2;
            identity.utc_date = "1990-05-11".into();
            identity.start_epoch_s = 2;
            identity.end_epoch_s = 3;
            identity.day_interval_id = 2;
        }
        context.expected_days.push(day_two);
        let bytes = serde_json::to_string(&context).expect("context JSON");
        assert_eq!(
            parse_native_context(&bytes)
                .expect_err("skipped calendar date must be rejected")
                .contract_error_id(),
            "HBP-E-022"
        );
    }

    #[test]
    fn native_context_rejects_overlong_strings_and_ordinal_overflow() {
        let mut overlong = context(10.0);
        overlong.lanes[0].soil.source_uri = "x".repeat(4097);
        let bytes = serde_json::to_string(&overlong).expect("context JSON");
        assert_eq!(
            parse_native_context(&bytes)
                .expect_err("overlong member string must be rejected")
                .contract_error_id(),
            "HBP-E-017"
        );

        let mut overflow = context(10.0);
        let mut day_two = overflow.expected_days[0].clone();
        overflow.expected_days[0].upper.day_ordinal = u64::MAX;
        overflow.expected_days[0].upper.day_interval_id = u64::MAX;
        overflow.expected_days[0].lower.day_ordinal = u64::MAX;
        overflow.expected_days[0].lower.day_interval_id = u64::MAX;
        for identity in [&mut day_two.upper, &mut day_two.lower] {
            identity.day_ordinal = 0;
            identity.day_interval_id = 0;
            identity.utc_date = "1990-05-10".into();
            identity.start_epoch_s = 2;
            identity.end_epoch_s = 3;
        }
        overflow.expected_days.push(day_two);
        let bytes = serde_json::to_string(&overflow).expect("context JSON");
        assert_eq!(
            parse_native_context(&bytes)
                .expect_err("ordinal overflow must be rejected")
                .contract_error_id(),
            "HBP-E-022"
        );
    }

    #[test]
    fn native_calendar_day_requires_unsigned_four_digit_year() {
        assert!(native_calendar_day("+990-05-09").is_err());
        assert!(native_calendar_day("1990-5-09").is_err());
        assert!(native_calendar_day("1990-05-09").is_ok());
    }
}
