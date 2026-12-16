use serde::Deserialize;
use time::{Date, Month};
use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone, PartialEq, serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub run_id: u64,
    pub source_id: String,
    pub provider_id: String,
    pub tile_id: String,
    pub area_id: String,
    pub area_m2: f64,
    pub calendar: String,
    pub epoch_utc: String,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    pub producer_id: String,
    pub source_uri: String,
    pub method: String,
    pub assumptions: Vec<String>,
}

/// Lossless source custody retained for every supplied native day.  This is a
/// source envelope, not a replay codec: Direct validates it against its typed
/// packet before any proposal and retains it beside the committed result.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuppliedNativeDayEnvelope {
    pub binding: Binding,
    pub identity: SuppliedNativeEnvelopeDayIdentity,
    pub forcing_source: Provenance,
    requests: [SuppliedNativeEnvelopeRequest; 24],
    rain_receipts: [SuppliedNativeEnvelopeRainReceipt; 24],
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuppliedNativeEnvelopeDayIdentity {
    pub source_id: String,
    pub provider_id: String,
    pub tile_id: String,
    pub area_id: String,
    pub day_ordinal: u64,
    pub utc_date: String,
    pub start_epoch_s: u64,
    pub end_epoch_s: u64,
    pub day_interval_id: u64,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuppliedNativeEnvelopeForcing {
    pub boundary_temperature_k: f64,
    pub specific_humidity_kg_kg: f64,
    pub sw_direct_vis_w_m2: f64,
    pub sw_diffuse_vis_w_m2: f64,
    pub sw_direct_nir_w_m2: f64,
    pub sw_diffuse_nir_w_m2: f64,
    pub lw_down_w_m2: f64,
    pub rain_kg_m2_s: f64,
    pub ground_snow_kg_m2: f64,
    pub terminal_packet: bool,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuppliedNativeEnvelopeBoundary {
    pub provider_id: String,
    pub area_id: String,
    pub pai_1: f64,
    pub canopy_provider_id: Option<String>,
    pub pressure_pa: f64,
    pub wind_m_s: f64,
    pub reference_height_m: f64,
    pub displacement_m: f64,
    pub momentum_roughness_m: f64,
    pub ground_roughness_m: f64,
    pub vis_albedo_1: f64,
    pub nir_albedo_1: f64,
    pub emissivity_1: f64,
    pub neutral: bool,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuppliedNativeEnvelopeRequest {
    pub interval_id: u64,
    pub provider_id: String,
    pub area_id: String,
    pub start_epoch_s: u64,
    pub duration_s: u64,
    pub trace: bool,
    pub forcing: SuppliedNativeEnvelopeForcing,
    pub boundary: SuppliedNativeEnvelopeBoundary,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuppliedNativeEnvelopeRainReceipt {
    pub receipt_id: String,
    pub run_id: u64,
    pub source_id: String,
    pub provider_id: String,
    pub tile_id: String,
    pub area_id: String,
    pub utc_date: String,
    pub day_ordinal: u64,
    pub hour_ordinal: u64,
    pub interval_id: u64,
    pub start_epoch_s: u64,
    pub end_epoch_s: u64,
    pub phase: String,
    pub caloric_profile: String,
    pub rain_rate_kg_m2_s: f64,
    pub mass_kg_m2: f64,
    pub enthalpy_j_m2: f64,
    pub temperature_k: f64,
    pub receiver_lineage: String,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SuppliedNativeDayEnvelopeError {
    Invalid { field: &'static str },
}

impl SuppliedNativeDayEnvelope {
    pub fn try_new(
        binding: Binding,
        identity: SuppliedNativeEnvelopeDayIdentity,
        forcing_source: Provenance,
        requests: Vec<SuppliedNativeEnvelopeRequest>,
        rain_receipts: Vec<SuppliedNativeEnvelopeRainReceipt>,
    ) -> Result<Self, SuppliedNativeDayEnvelopeError> {
        let requests =
            requests
                .try_into()
                .map_err(|_| SuppliedNativeDayEnvelopeError::Invalid {
                    field: "supplied_native_v1.requests",
                })?;
        let rain_receipts =
            rain_receipts
                .try_into()
                .map_err(|_| SuppliedNativeDayEnvelopeError::Invalid {
                    field: "supplied_native_v1.rain_receipts",
                })?;
        let envelope = Self {
            binding,
            identity,
            forcing_source,
            requests,
            rain_receipts,
        };
        envelope.validate_shape()?;
        Ok(envelope)
    }

    #[must_use]
    pub fn requests(&self) -> &[SuppliedNativeEnvelopeRequest; 24] {
        &self.requests
    }

    #[must_use]
    pub fn rain_receipts(&self) -> &[SuppliedNativeEnvelopeRainReceipt; 24] {
        &self.rain_receipts
    }

    // Ordered canonical admission predicates intentionally remain co-located.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn validate_shape(&self) -> Result<(), SuppliedNativeDayEnvelopeError> {
        if !identifier(&self.binding.source_id)
            || !identifier(&self.binding.provider_id)
            || !identifier(&self.binding.tile_id)
            || !identifier(&self.binding.area_id)
            || !self.binding.area_m2.is_finite()
            || self.binding.area_m2 <= 0.0
            || !provenance(&self.forcing_source)
            || self.identity.source_id != self.binding.source_id
            || self.identity.provider_id != self.binding.provider_id
            || self.identity.tile_id != self.binding.tile_id
            || self.identity.area_id != self.binding.area_id
            || self.identity.day_interval_id
                != self.identity.day_ordinal.checked_add(1).ok_or(
                    SuppliedNativeDayEnvelopeError::Invalid {
                        field: "supplied_native_v1.interval_overflow",
                    },
                )?
            || self
                .identity
                .end_epoch_s
                .checked_sub(self.identity.start_epoch_s)
                != Some(86_400)
            || !utc_date(
                &self.identity.utc_date,
                &self.binding.epoch_utc,
                self.identity.day_ordinal,
            )
        {
            return Err(SuppliedNativeDayEnvelopeError::Invalid {
                field: "supplied_native_v1.envelope",
            });
        }
        for (hour, (request, receipt)) in self.requests.iter().zip(&self.rain_receipts).enumerate()
        {
            let hour =
                u64::try_from(hour).map_err(|_| SuppliedNativeDayEnvelopeError::Invalid {
                    field: "supplied_native_v1.interval_overflow",
                })?;
            let expected_interval = self
                .identity
                .day_ordinal
                .checked_mul(24)
                .and_then(|v| v.checked_add(hour))
                .and_then(|v| v.checked_add(1));
            let expected_start = hour
                .checked_mul(3600)
                .and_then(|seconds| self.identity.start_epoch_s.checked_add(seconds));
            if expected_interval != Some(request.interval_id)
                || expected_start != Some(request.start_epoch_s)
                || request.duration_s != 3600
                || request.trace
                || request.provider_id != self.binding.provider_id
                || request.area_id != self.binding.area_id
                || request.forcing.rain_kg_m2_s != 0.0
                || request.forcing.ground_snow_kg_m2 != 0.0
                || request.forcing.terminal_packet
                || !provenance(&request.provenance)
                || receipt.interval_id != request.interval_id
                || receipt.start_epoch_s != request.start_epoch_s
                || receipt.end_epoch_s
                    != request.start_epoch_s.checked_add(3600).ok_or(
                        SuppliedNativeDayEnvelopeError::Invalid {
                            field: "supplied_native_v1.interval_overflow",
                        },
                    )?
                || receipt.run_id != self.binding.run_id
                || receipt.source_id != self.binding.source_id
                || receipt.provider_id != self.binding.provider_id
                || receipt.tile_id != self.binding.tile_id
                || receipt.area_id != self.binding.area_id
                || receipt.utc_date != self.identity.utc_date
                || receipt.day_ordinal != self.identity.day_ordinal
                || receipt.hour_ordinal != hour
                || receipt.phase != "liquid_v1"
                || receipt.caloric_profile != "liquid_v1"
                || !receipt.rain_rate_kg_m2_s.is_finite()
                || receipt.rain_rate_kg_m2_s < 0.0
                || !receipt.mass_kg_m2.is_finite()
                || receipt.mass_kg_m2 < 0.0
                || !receipt.enthalpy_j_m2.is_finite()
                || !receipt.temperature_k.is_finite()
                || receipt.mass_kg_m2.to_bits() != (receipt.rain_rate_kg_m2_s * 3600.0).to_bits()
                || !identifier(&receipt.receipt_id)
                || !identifier(&receipt.receiver_lineage)
                || !provenance(&receipt.provenance)
            {
                return Err(SuppliedNativeDayEnvelopeError::Invalid {
                    field: "supplied_native_v1.envelope",
                });
            }
        }
        for (left_index, left) in self.rain_receipts.iter().enumerate() {
            if self
                .rain_receipts
                .iter()
                .skip(left_index + 1)
                .any(|right| right.receipt_id == left.receipt_id)
            {
                return Err(SuppliedNativeDayEnvelopeError::Invalid {
                    field: "supplied_native_v1.receipt_identity",
                });
            }
        }
        Ok(())
    }

    // Exact epochs are a discrete custody identity. The source admission path
    // bounds them to integral seconds before this typed projection.
    #[allow(clippy::cast_precision_loss, clippy::float_cmp)]
    pub(crate) fn validates_typed_packet(
        &self,
        packet: &crate::direct_runtime::DirectPublicationDayInput,
        plant_free: &QualifiedPlantFreeDay,
    ) -> bool {
        let Some(native) = packet.native_ground_day_input.as_ref() else {
            return false;
        };
        let proof = plant_free.declaration();
        if self.binding != proof.binding
            || self.identity.source_id != native.identity.source_id
            || self.identity.provider_id != native.identity.provider_id
            || self.identity.tile_id != native.identity.tile_id
            || self.identity.area_id != native.identity.area_id
            || usize::try_from(self.identity.day_ordinal).ok() != Some(native.identity.day_index)
            || self.identity.start_epoch_s as f64 != native.identity.start.as_seconds()
            || self.identity.end_epoch_s as f64 != native.identity.end.as_seconds()
            || !plant_free.matches_calendar(
                packet.calendar.year,
                packet.calendar.month,
                packet.calendar.day_of_month,
            )
        {
            return false;
        }
        self.requests
            .iter()
            .zip(&native.requests)
            .zip(&self.rain_receipts)
            .enumerate()
            .all(|(hour, ((raw, typed), receipt))| {
                raw.interval_id == typed.interval.interval_id
                    && raw.provider_id == typed.interval.provider_id
                    && raw.area_id == typed.interval.area_id
                    && (raw.start_epoch_s as f64).to_bits() == typed.start_time_s.to_bits()
                    && (raw.duration_s as f64).to_bits() == typed.duration_s.to_bits()
                    && raw.trace == typed.trace
                    && same_forcing(&raw.forcing, &typed.forcing)
                    && same_boundary(&raw.boundary, &typed.boundary)
                    && receipt.interval_id == typed.interval.interval_id
                    && receipt.hour_ordinal == hour as u64
                    && f64_bits(
                        receipt.mass_kg_m2,
                        native.rain_receipts[hour].mass.as_kg_m2(),
                    )
                    && f64_bits(
                        receipt.enthalpy_j_m2,
                        native.rain_receipts[hour].enthalpy.as_j_m2(),
                    )
                    && f64_bits(
                        receipt.temperature_k,
                        native.rain_receipts[hour].temperature.as_kelvin(),
                    )
                    && receipt.receiver_lineage == native.rain_receipts[hour].receiver_lineage
            })
    }
}

fn f64_bits(left: f64, right: f64) -> bool {
    left.to_bits() == right.to_bits()
}

fn same_forcing(
    raw: &SuppliedNativeEnvelopeForcing,
    typed: &crate::native_ground::NativeGroundForcing,
) -> bool {
    f64_bits(
        raw.boundary_temperature_k,
        typed.boundary_temperature.as_kelvin(),
    ) && f64_bits(raw.specific_humidity_kg_kg, typed.specific_humidity_kg_kg)
        && f64_bits(raw.sw_direct_vis_w_m2, typed.sw_direct_vis_w_m2)
        && f64_bits(raw.sw_diffuse_vis_w_m2, typed.sw_diffuse_vis_w_m2)
        && f64_bits(raw.sw_direct_nir_w_m2, typed.sw_direct_nir_w_m2)
        && f64_bits(raw.sw_diffuse_nir_w_m2, typed.sw_diffuse_nir_w_m2)
        && f64_bits(raw.lw_down_w_m2, typed.lw_down_w_m2)
        && f64_bits(raw.rain_kg_m2_s, typed.rain_kg_m2_s)
        && f64_bits(raw.ground_snow_kg_m2, typed.ground_snow_kg_m2)
        && raw.terminal_packet == typed.terminal_packet
}

fn same_boundary(
    raw: &SuppliedNativeEnvelopeBoundary,
    typed: &crate::native_ground::NativeGroundBoundary,
) -> bool {
    raw.provider_id == typed.provider_id
        && raw.area_id == typed.area_id
        && f64_bits(raw.pai_1, typed.pai)
        && raw.canopy_provider_id == typed.canopy_provider_id
        && f64_bits(raw.pressure_pa, typed.pressure_pa)
        && f64_bits(raw.wind_m_s, typed.wind_m_s)
        && f64_bits(raw.reference_height_m, typed.reference_height_m)
        && f64_bits(raw.displacement_m, typed.displacement_m)
        && f64_bits(raw.momentum_roughness_m, typed.momentum_roughness_m)
        && f64_bits(raw.ground_roughness_m, typed.ground_roughness_m)
        && f64_bits(raw.vis_albedo_1, typed.vis_albedo)
        && f64_bits(raw.nir_albedo_1, typed.nir_albedo)
        && f64_bits(raw.emissivity_1, typed.emissivity)
        && raw.neutral == typed.neutral
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlantState {
    pub pai_1: f64,
    pub lai_1: f64,
    pub root_depth_m: f64,
    pub root_biomass_kg_m2: f64,
    pub live_biomass_kg_m2: f64,
    pub standing_biomass_kg_m2: f64,
    pub flat_biomass_kg_m2: f64,
    pub pending_leaf_kg_m2: f64,
    pub pending_needle_kg_m2: f64,
    pub pending_fine_woody_kg_m2: f64,
    pub growth_state_projection_1: f64,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlantOperations {
    pub allocation_kg_m2: f64,
    pub gross_senescence_kg_m2: f64,
    pub decomposition_kg_m2: f64,
    pub harvest_kg_m2: f64,
    pub cut_kg_m2: f64,
    pub graze_kg_m2: f64,
    pub burn_kg_m2: f64,
    pub removal_kg_m2: f64,
    pub management_transition: bool,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlantTissues {
    pub incoming_leaf_kg_m2: f64,
    pub outgoing_leaf_kg_m2: f64,
    pub incoming_needle_kg_m2: f64,
    pub outgoing_needle_kg_m2: f64,
    pub incoming_fine_woody_kg_m2: f64,
    pub outgoing_fine_woody_kg_m2: f64,
    pub status: String,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlantDemandWitness {
    pub root_depth_m: f64,
    pub lai_1: f64,
    pub ep_m: f64,
    pub transpiration_m: f64,
    pub withdrawal_m: f64,
    pub atmospheric_kind: String,
    pub provenance: Provenance,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlantLitter {
    pub material_source_id: String,
    pub geometry_source_id: String,
    pub dry_capacity_source_id: String,
    pub unchanged: bool,
    pub provenance: Provenance,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlantFreeDay {
    pub binding: Binding,
    pub utc_date: String,
    pub day_ordinal: u64,
    pub support_start_epoch_s: u64,
    pub support_end_epoch_s: u64,
    pub state: PlantState,
    pub operations: PlantOperations,
    pub tissues: PlantTissues,
    pub demand_witness: PlantDemandWitness,
    pub carried_ws_1: f64,
    pub litter: PlantLitter,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, PartialEq)]
pub struct QualifiedPlantFreeDay {
    declaration: PlantFreeDay,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QualifiedPlantFreeDayError {
    Invalid { field: &'static str },
}
impl QualifiedPlantFreeDayError {
    #[must_use]
    pub const fn field(&self) -> &'static str {
        match self {
            Self::Invalid { field } => field,
        }
    }
}
impl QualifiedPlantFreeDay {
    pub fn try_new(declaration: PlantFreeDay) -> Result<Self, QualifiedPlantFreeDayError> {
        let s = &declaration.state;
        let o = &declaration.operations;
        let t = &declaration.tissues;
        let d = &declaration.demand_witness;
        let zeros = [
            s.pai_1,
            s.lai_1,
            s.root_depth_m,
            s.root_biomass_kg_m2,
            s.live_biomass_kg_m2,
            s.standing_biomass_kg_m2,
            s.flat_biomass_kg_m2,
            s.pending_leaf_kg_m2,
            s.pending_needle_kg_m2,
            s.pending_fine_woody_kg_m2,
            s.growth_state_projection_1,
            o.allocation_kg_m2,
            o.gross_senescence_kg_m2,
            o.decomposition_kg_m2,
            o.harvest_kg_m2,
            o.cut_kg_m2,
            o.graze_kg_m2,
            o.burn_kg_m2,
            o.removal_kg_m2,
            t.incoming_leaf_kg_m2,
            t.outgoing_leaf_kg_m2,
            t.incoming_needle_kg_m2,
            t.outgoing_needle_kg_m2,
            t.incoming_fine_woody_kg_m2,
            t.outgoing_fine_woody_kg_m2,
            d.root_depth_m,
            d.lai_1,
            d.ep_m,
            d.transpiration_m,
            d.withdrawal_m,
        ];
        if zeros.iter().any(|x| *x != 0.0)
            || declaration.carried_ws_1.to_bits() != 1.0f64.to_bits()
            || o.management_transition
            || t.status != "complete_zero"
            || !identifier(&declaration.binding.source_id)
            || !identifier(&declaration.binding.provider_id)
            || !identifier(&declaration.binding.tile_id)
            || !identifier(&declaration.binding.area_id)
            || !declaration.binding.area_m2.is_finite()
            || declaration.binding.area_m2 <= 0.0
            || !utc_date(
                &declaration.utc_date,
                &declaration.binding.epoch_utc,
                declaration.day_ordinal,
            )
            || declaration.binding.calendar != "proleptic_gregorian_utc"
            || !declaration.binding.epoch_utc.ends_with("T00:00:00Z")
            || !provenance(&declaration.provenance)
            || !provenance(&declaration.litter.provenance)
            || !provenance(&d.provenance)
            || !declaration.litter.unchanged
            || !identifier(&declaration.litter.material_source_id)
            || !identifier(&declaration.litter.geometry_source_id)
            || !identifier(&declaration.litter.dry_capacity_source_id)
            || !matches!(d.atmospheric_kind.as_str(), "pmet" | "pt")
            || declaration
                .support_end_epoch_s
                .checked_sub(declaration.support_start_epoch_s)
                != Some(86_400)
            || declaration
                .day_ordinal
                .checked_mul(86_400)
                .is_none_or(|expected| declaration.support_start_epoch_s != expected)
        {
            return Err(QualifiedPlantFreeDayError::Invalid {
                field: "supplied_native_v1.plant_free",
            });
        }
        Ok(Self { declaration })
    }
    #[must_use]
    pub fn declaration(&self) -> &PlantFreeDay {
        &self.declaration
    }
    #[must_use]
    pub fn matches_calendar(&self, year: i32, month: i8, day: i8) -> bool {
        self.declaration.utc_date == format!("{year:04}-{month:02}-{day:02}")
    }
}
fn identifier(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| (0x20..=0x7e).contains(&byte))
}
fn provenance(value: &Provenance) -> bool {
    identifier(&value.producer_id)
        && nfc_nonempty(&value.source_uri)
        && nfc_nonempty(&value.method)
        && !value.assumptions.is_empty()
        && value
            .assumptions
            .iter()
            .all(|assumption| nfc_nonempty(assumption))
}
fn nfc_nonempty(value: &str) -> bool {
    !value.is_empty() && value.nfc().eq(value.chars())
}
fn utc_date(value: &str, epoch: &str, ordinal: u64) -> bool {
    let date_shape = |text: &str| {
        text.len() == 10
            && text.as_bytes().iter().enumerate().all(|(index, byte)| {
                (matches!(index, 4 | 7) && *byte == b'-')
                    || (!matches!(index, 4 | 7) && byte.is_ascii_digit())
            })
    };
    if !date_shape(value) {
        return false;
    }
    let Some((year, month, day)) = value.split_once('-').and_then(|(year, tail)| {
        tail.split_once('-').and_then(|(month, day)| {
            Some((
                year.parse::<i32>().ok()?,
                month.parse::<u8>().ok()?,
                day.parse::<u8>().ok()?,
            ))
        })
    }) else {
        return false;
    };
    let Ok(month) = Month::try_from(month) else {
        return false;
    };
    let Ok(date) = Date::from_calendar_date(year, month, day) else {
        return false;
    };
    let Some(epoch_date) = epoch.strip_suffix("T00:00:00Z") else {
        return false;
    };
    if !date_shape(epoch_date) {
        return false;
    }
    let Some((epoch_year, epoch_month, epoch_day)) =
        epoch_date.split_once('-').and_then(|(year, tail)| {
            tail.split_once('-').and_then(|(month, day)| {
                Some((
                    year.parse::<i32>().ok()?,
                    month.parse::<u8>().ok()?,
                    day.parse::<u8>().ok()?,
                ))
            })
        })
    else {
        return false;
    };
    let Ok(epoch_month) = Month::try_from(epoch_month) else {
        return false;
    };
    let Ok(epoch) = Date::from_calendar_date(epoch_year, epoch_month, epoch_day) else {
        return false;
    };
    i64::from(date.to_julian_day())
        .checked_sub(i64::from(epoch.to_julian_day()))
        .is_some_and(|days| days >= 0 && u64::try_from(days).ok() == Some(ordinal))
}
