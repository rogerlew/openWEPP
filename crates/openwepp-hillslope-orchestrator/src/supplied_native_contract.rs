use crate::snow_cover::{
    SnowCoverClockIdentity, SnowCoverSiteIdentity, SnowCoverSourceRegime, SnowCoverState,
    SnowFraction, SnowMassKgM2, SnowReceiptIdentity,
};
use crate::{
    DirectGenericColdDayInput, DirectGenericColdPublicationCustody, DirectRuntimeError,
    NativeGroundGenericColdClockIdentity, NativeGroundGenericColdEndpoint,
    NativeGroundGenericColdEndpointSeal,
};
use openwepp_meteorology::precipitation_caloric::{
    ActualVaporPressurePascals, ExternalDryReceiptInput, ExternalDryReceiptWitness,
    HumidityConvention, PrecipitationCaloricReceipt, PrecipitationCaloricResult,
    VaporPressureProvenance, admit_external_dry_receipt,
};
use openwepp_unit_boundary::{AreaEnergy, AreaMass, TemperatureKelvin};
use serde::Deserialize;
use serde::de::Deserializer;
use time::{Date, Month};
use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrySnowAdmissionError {
    Invalid,
}

pub fn admit_dry_snow_receipt(
    value: &DrySnowReceipt,
) -> Result<Option<PrecipitationCaloricReceipt>, DrySnowAdmissionError> {
    let convention = match value.provenance.humidity_convention.as_str() {
        "DirectVaporPressure" => HumidityConvention::DirectVaporPressure,
        "RelativeHumidityWater" => HumidityConvention::RelativeHumidityWater,
        "RelativeHumidityIce" => HumidityConvention::RelativeHumidityIce,
        _ => return Err(DrySnowAdmissionError::Invalid),
    };
    let provenance = VaporPressureProvenance::try_new(
        convention,
        value.provenance.conversion_method.clone(),
        value.provenance.conversion_reference.clone(),
        value.provenance.source_identity.clone(),
        value.provenance.support.clone(),
        value.provenance.units.clone(),
    )
    .map_err(|_| DrySnowAdmissionError::Invalid)?;
    let witness = value
        .solver_witness
        .as_ref()
        .map(|w| {
            Ok(ExternalDryReceiptWitness {
                air_temperature: TemperatureKelvin::try_new(w.air_temperature_k)
                    .map_err(|_| DrySnowAdmissionError::Invalid)?,
                actual_vapor_pressure: ActualVaporPressurePascals::try_new(
                    w.actual_vapor_pressure_pa,
                )
                .map_err(|_| DrySnowAdmissionError::Invalid)?,
                evaluations: w.evaluations,
                midpoint_evaluations: w.midpoint_evaluations,
                half_width_k: w.half_width_k,
                absolute_residual_kg_m3: w.absolute_residual_kg_m3,
            })
        })
        .transpose()?;
    match admit_external_dry_receipt(ExternalDryReceiptInput {
        mass: AreaMass::try_new(value.mass_kg_m2).map_err(|_| DrySnowAdmissionError::Invalid)?,
        enthalpy: AreaEnergy::try_new(value.enthalpy_j_m2)
            .map_err(|_| DrySnowAdmissionError::Invalid)?,
        temperature: value
            .temperature_k
            .map(TemperatureKelvin::try_new)
            .transpose()
            .map_err(|_| DrySnowAdmissionError::Invalid)?,
        vapor_pressure_provenance: provenance,
        witness,
    })
    .map_err(|_| DrySnowAdmissionError::Invalid)?
    {
        PrecipitationCaloricResult::Receipt(receipt) => Ok(Some(receipt)),
        PrecipitationCaloricResult::ZeroMass(_) => Ok(None),
    }
}

/// Lossless NP18 wire custody.  Physical caloric admission remains in the
/// runner's canonical meteorology adapter; this contract owns the wire shape.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DrySnowReceipt {
    pub receipt_id: String,
    pub run_id: u64,
    pub source_id: String,
    pub provider_id: String,
    pub tile_id: String,
    pub area_id: String,
    pub utc_date: String,
    pub day_ordinal: u64,
    pub clock_ordinal: u64,
    pub start_epoch_s: u64,
    pub end_epoch_s: u64,
    pub phase: String,
    pub producer_profile: String,
    pub caloric_model_id: String,
    pub mass_kg_m2: f64,
    pub enthalpy_j_m2: f64,
    #[serde(deserialize_with = "required_nullable")]
    pub temperature_k: Option<f64>,
    pub receiver_lineage: String,
    pub provenance: DrySnowProvenance,
    #[serde(deserialize_with = "required_nullable")]
    pub solver_witness: Option<DrySnowSolverWitness>,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DrySnowSolverWitness {
    pub air_temperature_k: f64,
    pub actual_vapor_pressure_pa: f64,
    pub evaluations: u64,
    pub midpoint_evaluations: u64,
    pub half_width_k: f64,
    pub absolute_residual_kg_m3: f64,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DrySnowProvenance {
    pub humidity_convention: String,
    pub conversion_method: String,
    pub conversion_reference: String,
    pub source_identity: String,
    pub support: String,
    pub units: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColdSnowDayV1 {
    pub control: String,
    pub support_id: String,
    pub clocks: Vec<ColdSnowClock>,
}
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColdSnowClock {
    pub clock_ordinal: u64,
    pub start_epoch_s: u64,
    pub end_epoch_s: u64,
    pub thermal_interval_id: u64,
    pub cover_proposal_id: u64,
    #[serde(deserialize_with = "required_nullable")]
    pub right_endpoint_dry_snow: Option<DrySnowReceipt>,
}

fn required_nullable<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColdSnowRawSupportV1 {
    pub support_id: String,
    pub material: ColdSnowMaterial,
    pub site: ColdSnowSite,
    pub cover: ColdSnowCover,
    pub raw_basis: ColdSnowRawBasis,
}
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColdSnowCover {
    pub sigma_topo_m: f64,
    pub provenance: Provenance,
}
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColdSnowMaterial {
    pub density_kg_m3: f64,
    pub grain_radius_um: f64,
}
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColdSnowSite {
    pub area_id: String,
    pub provider_id: String,
    pub latitude_deg: f64,
    pub longitude_deg: f64,
    pub elevation_m: f64,
    pub timezone: String,
}
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColdSnowRawBasis {
    pub basis_id: String,
    pub sha256: String,
    pub length_bytes: u64,
}

/// Run-wide, non-forgeable cold admission.  A day can only be obtained from
/// this complete all-days qualification, never from a public raw-day input.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectGenericColdRunInput {
    binding: Binding,
    days: Box<[DirectGenericColdDayInput]>,
}

/// Opaque proof that a private day came from one complete cold qualification.
#[derive(Debug, Clone)]
pub(crate) struct DirectGenericColdRunSeal(std::sync::Arc<()>);

impl DirectGenericColdRunSeal {
    pub(crate) fn same_qualification(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &other.0)
    }
}

impl PartialEq for DirectGenericColdRunSeal {
    fn eq(&self, other: &Self) -> bool {
        self.same_qualification(other)
    }
}

impl DirectGenericColdRunInput {
    #[allow(
        clippy::too_many_lines,
        reason = "The cold-run admission is one ordered fail-closed wire-custody transaction."
    )]
    pub fn try_new(
        support: &ColdSnowRawSupportV1,
        cold_days: &[ColdSnowDayV1],
        envelopes: &[SuppliedNativeDayEnvelope],
    ) -> Result<Self, DirectRuntimeError> {
        let invalid = || DirectRuntimeError::DirectDomainViolation {
            field: "supplied_native_v2.cold_run",
        };
        if cold_days.is_empty()
            || cold_days.len() != envelopes.len()
            || !identifier(&support.support_id)
            || support.material.density_kg_m3.to_bits() != 100.0_f64.to_bits()
            || support.material.grain_radius_um.to_bits() != 100.0_f64.to_bits()
            || support.raw_basis.basis_id != "OPENWEPP_COLD_RAW_BASIS_V1"
            || support.raw_basis.sha256
                != "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7"
            || support.raw_basis.length_bytes != 9_227_603
            || support.site.timezone != "UTC"
            || !support.site.latitude_deg.is_finite()
            || !support.site.longitude_deg.is_finite()
            || !support.site.elevation_m.is_finite()
            || !(-90.0..=90.0).contains(&support.site.latitude_deg)
            || !(0.0..360.0).contains(&support.site.longitude_deg)
            || !support.cover.sigma_topo_m.is_finite()
            || support.cover.sigma_topo_m.to_bits() != 25.0_f64.to_bits()
            || !identifier(&support.site.area_id)
            || !identifier(&support.site.provider_id)
            || !identifier(&support.site.timezone)
            || !identifier(&support.raw_basis.basis_id)
            || !identifier(&support.raw_basis.sha256)
            || !provenance(&support.cover.provenance)
        {
            return Err(invalid());
        }
        let binding = envelopes.first().ok_or_else(invalid)?.binding.clone();
        if binding.calendar != "proleptic_gregorian_utc"
            || support.site.provider_id != binding.provider_id
            || support.site.area_id != binding.area_id
        {
            return Err(invalid());
        }
        let request_ids = envelopes
            .iter()
            .flat_map(|day| day.requests().iter().map(|request| request.interval_id))
            .collect::<std::collections::BTreeSet<_>>();
        if request_ids.len() != cold_days.len() * 24 {
            return Err(invalid());
        }
        let mut auxiliary_ids = std::collections::BTreeSet::new();
        let mut receipt_ids = std::collections::BTreeSet::new();
        let mut days = Vec::with_capacity(cold_days.len());
        let seal = DirectGenericColdRunSeal(std::sync::Arc::new(()));
        for (index, (cold, envelope)) in cold_days.iter().zip(envelopes).enumerate() {
            envelope.validate_shape().map_err(|_| invalid())?;
            let index = u64::try_from(index).map_err(|_| invalid())?;
            if envelope.binding != binding
                || envelope.identity.day_ordinal != index
                || envelope.identity.start_epoch_s
                    != index.checked_mul(86_400).ok_or_else(invalid)?
                || cold.control != "ASSUMED_FOR_EXECUTION"
                || cold.support_id != support.support_id
                || cold.clocks.len() != 48
            {
                return Err(invalid());
            }
            let (utc_year, utc_day_of_year) =
                cold_utc_date(&envelope.identity.utc_date).ok_or_else(invalid)?;
            let mut clocks = Vec::with_capacity(48);
            for (slot, clock) in cold.clocks.iter().enumerate() {
                let slot = u64::try_from(slot).map_err(|_| invalid())?;
                let ordinal = index
                    .checked_mul(48)
                    .and_then(|base| base.checked_add(slot))
                    .ok_or_else(invalid)?;
                let start = envelope
                    .identity
                    .start_epoch_s
                    .checked_add(slot.checked_mul(1800).ok_or_else(invalid)?)
                    .ok_or_else(invalid)?;
                if clock.clock_ordinal != ordinal
                    || clock.start_epoch_s != start
                    || Some(clock.end_epoch_s) != start.checked_add(1800)
                    || clock.thermal_interval_id == 0
                    || clock.cover_proposal_id == 0
                    || request_ids.contains(&clock.thermal_interval_id)
                    || request_ids.contains(&clock.cover_proposal_id)
                    || !auxiliary_ids.insert(clock.thermal_interval_id)
                    || !auxiliary_ids.insert(clock.cover_proposal_id)
                {
                    return Err(invalid());
                }
                let identity = SnowCoverClockIdentity {
                    tile: 0,
                    provider: 0,
                    ordinal,
                    exact_start_seconds: start,
                    exact_end_seconds: clock.end_epoch_s,
                };
                let event_id = ordinal.checked_add(1).ok_or_else(invalid)?;
                let endpoint = match &clock.right_endpoint_dry_snow {
                    None => NativeGroundGenericColdEndpointSeal::Null,
                    Some(receipt) => {
                        validate_cold_receipt(
                            receipt,
                            &binding,
                            &envelope.identity,
                            clock,
                            event_id,
                            &mut receipt_ids,
                        )
                        .map_err(|()| invalid())?;
                        let source = SnowReceiptIdentity {
                            clock: identity.clone(),
                            receipt_id: receipt.receipt_id.clone(),
                        };
                        match admit_dry_snow_receipt(receipt).map_err(|_| invalid())? {
                            Some(receipt) => NativeGroundGenericColdEndpointSeal::Positive(
                                Box::new(NativeGroundGenericColdEndpoint {
                                    event_id,
                                    source,
                                    receipt,
                                }),
                            ),
                            None => NativeGroundGenericColdEndpointSeal::Zero { event_id, source },
                        }
                    }
                };
                clocks.push(NativeGroundGenericColdClockIdentity {
                    run_id: binding.run_id,
                    thermal_interval_id: clock.thermal_interval_id,
                    cover_proposal_id: clock.cover_proposal_id,
                    clock: identity,
                    endpoint,
                });
            }
            let first = clocks.first().ok_or_else(invalid)?.clock.clone();
            let cover = SnowCoverState::new(
                SnowFraction::new(0.0).map_err(|_| invalid())?,
                SnowMassKgM2::new(0.0).map_err(|_| invalid())?,
                SnowMassKgM2::new(0.0).map_err(|_| invalid())?,
                SnowCoverSiteIdentity {
                    tile: 0,
                    provider: 0,
                    sigma_topo_m: support.cover.sigma_topo_m,
                },
                first,
                SnowCoverSourceRegime::SelectedNonlakeNonurban,
            )
            .map_err(|_| invalid())?;
            let publication = DirectGenericColdPublicationCustody {
                run_id: binding.run_id,
                day_ordinal: envelope.identity.day_ordinal,
                raw_basis_sha256: support.raw_basis.sha256.clone(),
                latitude_deg: support.site.latitude_deg,
                longitude_deg: support.site.longitude_deg,
                utc_date: envelope.identity.utc_date.clone(),
                utc_year,
                utc_day_of_year,
                utc_hours: cold
                    .clocks
                    .iter()
                    .map(|clock| {
                        u8::try_from((clock.start_epoch_s % 86_400) / 3600).map_err(|_| invalid())
                    })
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
                endpoint_receipts_json: cold
                    .clocks
                    .iter()
                    .map(|clock| {
                        clock
                            .right_endpoint_dry_snow
                            .as_ref()
                            .map(serde_json::to_string)
                            .transpose()
                            .map_err(|_| invalid())
                    })
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            };
            days.push(DirectGenericColdDayInput::new_qualified(
                cover,
                clocks.into_boxed_slice(),
                publication,
                binding.clone(),
                envelope.identity.clone(),
                cold_days.len(),
                seal.clone(),
            ));
        }
        Ok(Self {
            binding,
            days: days.into_boxed_slice(),
        })
    }
    #[must_use]
    pub fn days(&self) -> &[DirectGenericColdDayInput] {
        &self.days
    }
    #[must_use]
    pub fn binding(&self) -> &Binding {
        &self.binding
    }

    /// Exact non-null endpoint lineage for an already committed cold prefix.
    pub(crate) fn restart_endpoint_ids(
        &self,
        committed_day_ordinal: u64,
    ) -> Option<std::collections::BTreeSet<String>> {
        let count = usize::try_from(committed_day_ordinal.checked_add(1)?).ok()?;
        self.days.get(..count).map(|days| {
            days.iter()
                .flat_map(DirectGenericColdDayInput::restart_endpoint_ids)
                .flat_map(|(event_id, source)| {
                    [
                        format!("event:{event_id}"),
                        format!("receipt:{}", source.receipt_id),
                    ]
                })
                .collect()
        })
    }

    pub(crate) fn restart_auxiliary_interval_ids(
        &self,
        committed_day_ordinal: u64,
    ) -> Option<std::collections::BTreeSet<u64>> {
        let count = usize::try_from(committed_day_ordinal.checked_add(1)?).ok()?;
        self.days.get(..count).map(|days| {
            days.iter()
                .flat_map(DirectGenericColdDayInput::restart_auxiliary_interval_ids)
                .collect()
        })
    }

    /// Fresh private seal minted only by complete all-days requalification.
    pub(crate) fn restart_seal(&self) -> Option<DirectGenericColdRunSeal> {
        self.days
            .first()
            .map(DirectGenericColdDayInput::restart_seal)
    }
}

fn validate_cold_receipt(
    receipt: &DrySnowReceipt,
    binding: &Binding,
    day: &SuppliedNativeEnvelopeDayIdentity,
    clock: &ColdSnowClock,
    event_id: u64,
    receipt_ids: &mut std::collections::BTreeSet<String>,
) -> Result<(), ()> {
    if receipt.receipt_id.is_empty()
        || !receipt_ids.insert(receipt.receipt_id.clone())
        || clock.clock_ordinal.checked_add(1) != Some(event_id)
        || receipt.run_id != binding.run_id
        || receipt.source_id != binding.source_id
        || receipt.provider_id != binding.provider_id
        || receipt.tile_id != binding.tile_id
        || receipt.area_id != binding.area_id
        || receipt.utc_date != day.utc_date
        || receipt.day_ordinal != day.day_ordinal
        || receipt.clock_ordinal != clock.clock_ordinal
        || receipt.start_epoch_s != clock.start_epoch_s
        || receipt.end_epoch_s != clock.end_epoch_s
        || receipt.phase != "dry_snow_v1"
        || receipt.producer_profile != "EXTERNAL_HP_CALORIC_V1"
        || receipt.caloric_model_id != "EXTERNAL_DRY_SNOW_V1"
        || receipt.receiver_lineage.is_empty()
        || receipt.provenance.source_identity != receipt.receipt_id
        || receipt.provenance.units != "Pa"
    {
        return Err(());
    }
    Ok(())
}

fn cold_utc_date(value: &str) -> Option<(i32, u16)> {
    let mut part = value.split('-');
    let year = part.next()?.parse().ok()?;
    let month: u8 = part.next()?.parse().ok()?;
    let day: u8 = part.next()?.parse().ok()?;
    if part.next().is_some() {
        return None;
    }
    let month = time::Month::try_from(month).ok()?;
    let date = time::Date::from_calendar_date(year, month, day).ok()?;
    Some((year, date.ordinal()))
}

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

    /// V3 keeps the complete common envelope but has an authenticated
    /// positive canopy rather than a fabricated plant-free declaration.
    pub fn try_new_vegetated(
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
                    field: "supplied_native_v3.requests",
                })?;
        let rain_receipts =
            rain_receipts
                .try_into()
                .map_err(|_| SuppliedNativeDayEnvelopeError::Invalid {
                    field: "supplied_native_v3.rain_receipts",
                })?;
        let envelope = Self {
            binding,
            identity,
            forcing_source,
            requests,
            rain_receipts,
        };
        envelope.validate_shape_vegetated()?;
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

    fn published_forcing_domain(f: &SuppliedNativeEnvelopeForcing) -> bool {
        [
            f.boundary_temperature_k,
            f.specific_humidity_kg_kg,
            f.sw_direct_vis_w_m2,
            f.sw_diffuse_vis_w_m2,
            f.sw_direct_nir_w_m2,
            f.sw_diffuse_nir_w_m2,
            f.lw_down_w_m2,
            f.rain_kg_m2_s,
            f.ground_snow_kg_m2,
        ]
        .iter()
        .all(|x| x.is_finite())
            && (250.0..=320.0).contains(&f.boundary_temperature_k)
            && (0.0..1.0).contains(&f.specific_humidity_kg_kg)
            && [
                f.sw_direct_vis_w_m2,
                f.sw_diffuse_vis_w_m2,
                f.sw_direct_nir_w_m2,
                f.sw_diffuse_nir_w_m2,
                f.lw_down_w_m2,
            ]
            .iter()
            .all(|x| *x >= 0.)
    }

    fn published_boundary_domain(
        b: &SuppliedNativeEnvelopeBoundary,
        binding: &Binding,
        vegetated: bool,
    ) -> bool {
        [
            b.pai_1,
            b.pressure_pa,
            b.wind_m_s,
            b.reference_height_m,
            b.displacement_m,
            b.momentum_roughness_m,
            b.ground_roughness_m,
            b.vis_albedo_1,
            b.nir_albedo_1,
            b.emissivity_1,
        ]
        .iter()
        .all(|x| x.is_finite())
            && if vegetated {
                b.pai_1 > 0.
                    && b.canopy_provider_id
                        .as_ref()
                        .is_some_and(|id| identifier(id))
            } else {
                b.pai_1 == 0. && b.neutral && b.canopy_provider_id.is_none()
            }
            // Revision 25 changes only PAI and canopy-provider identity for
            // BoundaryV3.  The inherited common boundary remains neutral.
            && b.neutral
            && b.provider_id == binding.provider_id
            && b.area_id == binding.area_id
            && b.pressure_pa > 0.
            && b.wind_m_s > 0.
            && b.reference_height_m > 0.
            && b.displacement_m >= 0.
            && b.momentum_roughness_m > 0.
            && b.ground_roughness_m > 0.
            && b.reference_height_m - b.displacement_m > b.momentum_roughness_m
            && (0.0..=1.0).contains(&b.vis_albedo_1)
            && (0.0..=1.0).contains(&b.nir_albedo_1)
            && (0.0..=1.0).contains(&b.emissivity_1)
            && b.emissivity_1 > 0.
    }

    fn receipt_ids_unique(receipts: &[SuppliedNativeEnvelopeRainReceipt]) -> bool {
        !receipts.iter().enumerate().any(|(i, left)| {
            receipts
                .iter()
                .skip(i + 1)
                .any(|right| right.receipt_id == left.receipt_id)
        })
    }

    /// Canonical published-wire admission for callers which do not retain the
    /// input-only `forcing_source` declaration.
    pub fn validate_published_parts(
        binding: &Binding,
        identity: &SuppliedNativeEnvelopeDayIdentity,
        requests: &[SuppliedNativeEnvelopeRequest],
        rain_receipts: &[SuppliedNativeEnvelopeRainReceipt],
    ) -> Result<(), SuppliedNativeDayEnvelopeError> {
        Self::validate_published_parts_mode(binding, identity, requests, rain_receipts, false)
    }

    pub fn validate_published_vegetated_parts(
        binding: &Binding,
        identity: &SuppliedNativeEnvelopeDayIdentity,
        requests: &[SuppliedNativeEnvelopeRequest],
        rain_receipts: &[SuppliedNativeEnvelopeRainReceipt],
    ) -> Result<(), SuppliedNativeDayEnvelopeError> {
        Self::validate_published_parts_mode(binding, identity, requests, rain_receipts, true)
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the closed envelope grammar and ordered identity checks in one admission transaction."
    )]
    fn validate_published_parts_mode(
        binding: &Binding,
        identity: &SuppliedNativeEnvelopeDayIdentity,
        requests: &[SuppliedNativeEnvelopeRequest],
        rain_receipts: &[SuppliedNativeEnvelopeRainReceipt],
        vegetated: bool,
    ) -> Result<(), SuppliedNativeDayEnvelopeError> {
        let invalid = || SuppliedNativeDayEnvelopeError::Invalid {
            field: if vegetated {
                "supplied_native_v3.envelope"
            } else {
                "supplied_native_v1.envelope"
            },
        };
        if requests.len() != 24
            || rain_receipts.len() != 24
            || !identifier(&binding.source_id)
            || !identifier(&binding.provider_id)
            || !identifier(&binding.tile_id)
            || !identifier(&binding.area_id)
            || !binding.area_m2.is_finite()
            || binding.area_m2 <= 0.
            || binding.calendar != "proleptic_gregorian_utc"
            || identity.source_id != binding.source_id
            || identity.provider_id != binding.provider_id
            || identity.tile_id != binding.tile_id
            || identity.area_id != binding.area_id
            || identity.day_interval_id
                != identity.day_ordinal.checked_add(1).ok_or_else(invalid)?
            || identity.end_epoch_s.checked_sub(identity.start_epoch_s) != Some(86_400)
            || !utc_date(&identity.utc_date, &binding.epoch_utc, identity.day_ordinal)
        {
            return Err(invalid());
        }
        for (hour, (request, receipt)) in requests.iter().zip(rain_receipts).enumerate() {
            let hour = u64::try_from(hour).map_err(|_| invalid())?;
            let interval = identity
                .day_ordinal
                .checked_mul(24)
                .and_then(|v| v.checked_add(hour))
                .and_then(|v| v.checked_add(1));
            let start = hour
                .checked_mul(3600)
                .and_then(|v| identity.start_epoch_s.checked_add(v));
            let f = &request.forcing;
            let b = &request.boundary;
            let canonical_rain = crate::native_ground::NativeGroundHourlyRainReceipt {
                mass: AreaMass::try_new(receipt.mass_kg_m2).map_err(|_| invalid())?,
                enthalpy: AreaEnergy::try_new(receipt.enthalpy_j_m2).map_err(|_| invalid())?,
                temperature: TemperatureKelvin::try_new(receipt.temperature_k)
                    .map_err(|_| invalid())?,
                receiver_lineage: receipt.receiver_lineage.clone(),
            }
            .validate_for_duration(3600.0)
            .is_ok();
            let forcing_domain = Self::published_forcing_domain(f);
            let boundary_domain = Self::published_boundary_domain(b, binding, vegetated);
            if interval != Some(request.interval_id)
                || start != Some(request.start_epoch_s)
                || request.duration_s != 3600
                || request.trace
                || request.provider_id != binding.provider_id
                || request.area_id != binding.area_id
                || f.rain_kg_m2_s != 0.
                || f.ground_snow_kg_m2 != 0.
                || f.terminal_packet
                || !forcing_domain
                || !boundary_domain
                || !provenance(&request.provenance)
                || receipt.interval_id != request.interval_id
                || receipt.start_epoch_s != request.start_epoch_s
                || receipt.end_epoch_s
                    != request
                        .start_epoch_s
                        .checked_add(3600)
                        .ok_or_else(invalid)?
                || receipt.run_id != binding.run_id
                || receipt.source_id != binding.source_id
                || receipt.provider_id != binding.provider_id
                || receipt.tile_id != binding.tile_id
                || receipt.area_id != binding.area_id
                || receipt.utc_date != identity.utc_date
                || receipt.day_ordinal != identity.day_ordinal
                || receipt.hour_ordinal != hour
                || receipt.phase != "liquid_v1"
                || receipt.caloric_profile != "liquid_v1"
                || !receipt.rain_rate_kg_m2_s.is_finite()
                || receipt.rain_rate_kg_m2_s < 0.
                || !receipt.mass_kg_m2.is_finite()
                || receipt.mass_kg_m2 < 0.
                || !receipt.enthalpy_j_m2.is_finite()
                || !receipt.temperature_k.is_finite()
                || !canonical_rain
                || receipt.mass_kg_m2.to_bits() != (receipt.rain_rate_kg_m2_s * 3600.).to_bits()
                || !identifier(&receipt.receipt_id)
                || !identifier(&receipt.receiver_lineage)
                || !provenance(&receipt.provenance)
            {
                return Err(invalid());
            }
        }
        if !Self::receipt_ids_unique(rain_receipts) {
            return Err(SuppliedNativeDayEnvelopeError::Invalid {
                field: if vegetated {
                    "supplied_native_v3.receipt_identity"
                } else {
                    "supplied_native_v1.receipt_identity"
                },
            });
        }
        Ok(())
    }

    pub(crate) fn validate_shape(&self) -> Result<(), SuppliedNativeDayEnvelopeError> {
        if !provenance(&self.forcing_source) {
            return Err(SuppliedNativeDayEnvelopeError::Invalid {
                field: "supplied_native_v1.envelope",
            });
        }
        Self::validate_published_parts(
            &self.binding,
            &self.identity,
            &self.requests,
            &self.rain_receipts,
        )
    }

    pub(crate) fn validate_shape_vegetated(&self) -> Result<(), SuppliedNativeDayEnvelopeError> {
        if !provenance(&self.forcing_source) {
            return Err(SuppliedNativeDayEnvelopeError::Invalid {
                field: "supplied_native_v3.envelope",
            });
        }
        Self::validate_published_vegetated_parts(
            &self.binding,
            &self.identity,
            &self.requests,
            &self.rain_receipts,
        )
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
