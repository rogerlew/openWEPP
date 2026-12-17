//! Custody transactions for resolved snow evolution and collapse.

mod coefficients;
mod raw_optics;
mod solver;

pub use raw_optics::{
    ColdRawBasis, ColdRawOpticsError, ColdThermalForcing, ColdThermalOptics, ColdThermalPrepared,
    prepare_cold_thermal_optics,
};

use super::{
    AreaEnergy, AreaMass, DirectSnowLayerState, LF, NativeGroundBinding, NativeGroundConsumer,
    NativeGroundDirectSourceIdentity, NativeGroundDrySnow, NativeGroundError,
    NativeGroundHourlyRainReceipt, NativeGroundIdentity, NativeGroundPendingHourly,
    NativeGroundReceipt, NativeGroundResolvedRequest, NativeGroundRunReport,
    NativeGroundRunRequest, NativeGroundState, OccupiedSnowStage, SnowContactEquilibrium,
    SnowCoverMaterialObservation, SnowCoverStartObservation, SnowCoverState, SnowHistoryKind,
    SnowHistoryReceipt, SnowMassKgM2, SnowReceiptIdentity, SnowRepresentation, begin_cover_clock,
    complete_cover_clock, energy, mass, snow_litter_contact_equilibrium, validate_pretrial,
};
use openwepp_meteorology::precipitation_caloric::{
    PrecipitationCaloricReceipt, PrescribedPrecipitationPhase,
};
use std::sync::Arc;

/// Separate signed integrated receipts from the selected resolved-volume clock.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundResolvedReport {
    pub warming_s: f64,
    pub final_ice: AreaMass,
    pub frost: AreaMass,
    pub condensation: AreaMass,
    pub melted: AreaMass,
    pub drainage: AreaMass,
    pub snow_sw: AreaEnergy,
    pub snow_lw: AreaEnergy,
    pub snow_sensible: AreaEnergy,
    pub snow_vapor: AreaEnergy,
    pub litter_sw: AreaEnergy,
    pub litter_lw: AreaEnergy,
    pub litter_sensible: AreaEnergy,
    pub litter_vapor: AreaEnergy,
    pub litter_condensation: AreaMass,
    pub litter_evaporation: AreaMass,
    pub litter_to_snow: AreaEnergy,
    pub soil_faces: Vec<AreaEnergy>,
    pub accepted_pairs: usize,
    pub rejected_pairs: usize,
    /// Present only for the selected revision-25 two-volume remap.
    pub remap: Option<NativeGroundRemapReport>,
}

/// Zero-duration conservative conversion from two resolved volumes to one.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundRemapReport {
    pub elapsed_s: f64,
    pub upper_mass: AreaMass,
    pub lower_mass: AreaMass,
    pub drainage: AreaMass,
    pub condensation: AreaMass,
    pub heat: AreaEnergy,
}

/// The bounded resolved prefix, common-node exhaustion, and bare remainder of
/// the third selected June clock.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundCollapseReport {
    pub prefix: NativeGroundResolvedReport,
    pub elapsed_s: f64,
    pub before_contact: NativeGroundState,
    pub intermediate: NativeGroundState,
    pub terminal_mass: AreaMass,
    pub paired_internal_heat: AreaEnergy,
    pub bare: NativeGroundRunReport,
    pub fraction: f64,
}

/// Signed receipts for the sealed cold May half-hour (SC-NATIVEGROUND-001 r30–34).
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundNightReport {
    pub snow_sw: AreaEnergy,
    pub litter_sw: AreaEnergy,
    pub sublimation: AreaMass,
    pub frost: AreaMass,
    pub vapor_in: AreaEnergy,
    pub vapor_out: AreaEnergy,
    pub age_days: f64,
    pub reversal_s: Option<f64>,
    pub snow_lw: AreaEnergy,
    pub snow_sensible: AreaEnergy,
    pub snow_vapor: AreaEnergy,
    pub litter_lw: AreaEnergy,
    pub litter_sensible: AreaEnergy,
    pub litter_to_snow: AreaEnergy,
    pub soil_faces: Vec<AreaEnergy>,
    pub accepted_pairs: usize,
    pub rejected_pairs: usize,
}

#[allow(
    clippy::float_cmp,
    reason = "Reproduce the exact sealed arrival and partition."
)]
pub(super) fn eligible_material(snow: &NativeGroundDrySnow, fraction: f64) -> bool {
    let layer = snow.layer();
    let h0 = snow.receipt().enthalpy().as_j_m2();
    let s0 = snow.receipt().mass().as_kg_m2();
    let single = layer.density_kg_m3 == 150.0
        && layer.mass_swe_m * 1000.0 == s0
        && layer.thickness_m == s0 / 150.0
        && snow.lower_mass().is_none()
        && snow.lower_enthalpy().is_none()
        && snow.upper_mass().as_kg_m2() == s0
        && (265.0..273.15).contains(&(273.15 + h0 / (2100.0 * s0)));
    // Reproduce the same volume fractions as dry_snow_arrival_store.
    // Subtracting the rounded upper mass from s0 loses a bit in the lower store.
    let cut = 0.25 * fraction;
    let split_upper = s0 * (cut / layer.thickness_m);
    let split_lower = s0 * ((layer.thickness_m - cut) / layer.thickness_m);
    let split = h0 == 0.
        && layer.density_kg_m3 == 25.
        && layer.mass_swe_m * 1000.0 == s0
        && layer.thickness_m == s0 / 25.
        && layer.temperature_c == 0.
        && layer.cold_content_j_m2 == 0.
        && snow.upper_mass().as_kg_m2() == split_upper
        && snow.upper_enthalpy().as_j_m2() == 0.
        && snow
            .lower_mass()
            .is_some_and(|m| m.as_kg_m2() == split_lower)
        && snow.lower_enthalpy().is_some_and(|h| h.as_j_m2() == 0.);
    s0 == 0.125 && h0.is_finite() && (single || split)
}

#[allow(
    clippy::float_cmp,
    reason = "The prescribed June clock and sealed arrival require exact matches."
)]
fn resolved_lineage(
    owner: &NativeGroundConsumer,
    cover: &SnowCoverState,
    snow: &NativeGroundDrySnow,
    request: &NativeGroundResolvedRequest,
) -> Result<(), NativeGroundError> {
    let witness = owner
        .occupied_snow_event
        .as_deref()
        .ok_or(NativeGroundError::Invalid("resolved snow custody"))?;
    let clock = cover.next_clock();
    let expected_provider = format!("provider:{}", clock.provider);
    let expected_area = format!("tile:{}", clock.tile);
    if !matches!(witness.stage, OccupiedSnowStage::Arrival { eligible: true })
        || witness.cover != *cover
        || witness.snow != *snow
        || request.event_id == 0
        || request.interval.interval.interval_id == 0
        || request.event_id == request.interval.interval.interval_id
        || owner.consumed_interval_ids.contains(&request.event_id)
        || owner
            .consumed_interval_ids
            .contains(&request.interval.interval.interval_id)
        || request.source.clock != *clock
        || request.source.receipt_id.trim().is_empty()
        || request.interval.interval.provider_id != expected_provider
        || request.interval.interval.area_id != expected_area
        || request.interval.boundary.provider_id != expected_provider
        || request.interval.boundary.area_id != expected_area
        || request.interval.start_time_s != 1800.0
        || request.interval.duration_s != 1800.0
        || request.interval.forcing.rain_kg_m2_s != 0.0
        || request.interval.forcing.ground_snow_kg_m2 != 0.0
        || request.interval.forcing.terminal_packet
        || request.interval.boundary.pai != 0.0
        || !request.interval.boundary.neutral
        || clock.ordinal != 1
        || clock.exact_start_seconds != 1800
        || clock.exact_end_seconds != 3600
        || cover.fraction().get() != (0.0125_f64).tanh()
        || cover.site().tile != 1
        || cover.site().provider != 2
        || cover.site().sigma_topo_m != 25.0
        || cover.history().get() == 0.0
        || cover.prior_drainage().get() != 0.0
        || snow.event_id() == 0
        || !eligible_material(snow, cover.fraction().get())
        || owner.last_end_time_s != Some(1800.0)
        || owner.binding.as_ref().is_none_or(|binding| {
            binding.provider_id != expected_provider || binding.area_id != expected_area
        })
    {
        return Err(NativeGroundError::Invalid("resolved snow lineage"));
    }
    super::melt::validate_june_melt_forcing(&owner.state, &owner.parameters, &request.interval)?;
    Ok(())
}

#[allow(
    clippy::float_cmp,
    reason = "Revision 24 binds the selected archive packet exactly."
)]
fn collapse_lineage(
    owner: &NativeGroundConsumer,
    cover: &SnowCoverState,
    snow: &NativeGroundDrySnow,
    request: &NativeGroundResolvedRequest,
) -> Result<(), NativeGroundError> {
    let witness = owner
        .occupied_snow_event
        .as_deref()
        .ok_or(NativeGroundError::Invalid("resolved collapse custody"))?;
    let clock = cover.next_clock();
    let provider = format!("provider:{}", clock.provider);
    let area = format!("tile:{}", clock.tile);
    let b = &request.interval.boundary;
    let f = &request.interval.forcing;
    if witness.stage != OccupiedSnowStage::ResolvedClockOne
        || witness.cover != *cover
        || witness.snow != *snow
        || request.event_id == 0
        || request.interval.interval.interval_id == 0
        || request.event_id == request.interval.interval.interval_id
        || owner.consumed_interval_ids.contains(&request.event_id)
        || owner
            .consumed_interval_ids
            .contains(&request.interval.interval.interval_id)
        || request.source.clock != *clock
        || request.source.receipt_id.trim().is_empty()
        || clock.ordinal != 2
        || clock.exact_start_seconds != 3600
        || clock.exact_end_seconds != 5400
        || cover.site().tile != 1
        || cover.site().provider != 2
        || cover.site().sigma_topo_m != 25.
        || cover.prior_drainage().get() <= 0.
        || snow.event_id() == 0
        || snow.lower_mass().is_some()
        || snow.lower_enthalpy().is_some()
        || snow.upper_enthalpy().as_j_m2() != 0.
        || ![25., 150.].contains(&snow.layer().density_kg_m3)
        || snow.layer().temperature_c != 0.
        || snow.layer().cold_content_j_m2 != 0.
        || snow.layer().liquid_water_m != 0.
        || snow.layer().refrozen_liquid_m != 0.
        || snow.layer().settle_day_count != 1800. / 86_400.
        || (snow.layer().mass_swe_m * 1000. - snow.upper_mass().as_kg_m2()).abs() > 1e-9
        || snow.layer().thickness_m != snow.upper_mass().as_kg_m2() / snow.layer().density_kg_m3
        || owner.last_end_time_s != Some(3600.)
        || owner
            .binding
            .as_ref()
            .is_none_or(|x| x.provider_id != provider || x.area_id != area)
        || request.interval.interval.provider_id != provider
        || request.interval.interval.area_id != area
        || b.provider_id != provider
        || b.area_id != area
        || request.interval.start_time_s != 3600.
        || request.interval.duration_s != 1800.
        || f.rain_kg_m2_s != 0.
        || f.ground_snow_kg_m2 != 0.
        || f.terminal_packet
        || b.pai != 0.
        || !b.neutral
        || b.canopy_provider_id.is_some()
        || b.pressure_pa != 82_054.193_75
        || b.wind_m_s != (-2.300_000_000_000_000_3_f64).hypot(-1.98)
        || b.reference_height_m != 10.
        || b.displacement_m != 0.
        || b.momentum_roughness_m != 0.01
        || b.ground_roughness_m != 0.01
        || [b.vis_albedo, b.nir_albedo, b.emissivity] != [0.10, 0.18, 0.96]
        || f.boundary_temperature.as_kelvin() != 297.8
        || f.specific_humidity_kg_kg != 0.005_398_735_068_664_551_5
        || [
            f.sw_direct_vis_w_m2,
            f.sw_diffuse_vis_w_m2,
            f.sw_direct_nir_w_m2,
            f.sw_diffuse_nir_w_m2,
            f.lw_down_w_m2,
        ] != [81.416, 55.016, 118.192, 27.024, 327.4]
    {
        return Err(NativeGroundError::Invalid("resolved collapse lineage"));
    }
    validate_pretrial(&owner.state, &owner.parameters, b, f)?;
    Ok(())
}

fn melting_store(
    deposit: &NativeGroundDrySnow,
    final_ice: f64,
) -> Result<NativeGroundDrySnow, NativeGroundError> {
    let density = deposit.layer().density_kg_m3;
    let layer = DirectSnowLayerState::new(
        final_ice / 1000.0,
        final_ice / density,
        density,
        1800.0 / 86_400.0,
    )
    .with_stage3_thermal_liquid_state(0.0, 0.0, 0.0, 0.0);
    let readback = layer.mass_swe_m * 1000.0;
    if !density.is_finite()
        || density <= 0.
        || !final_ice.is_finite()
        || final_ice <= 0.0
        || (readback - final_ice).abs() > 1e-9
    {
        return Err(NativeGroundError::Conservation("resolved snow partition"));
    }
    let refreshed = NativeGroundDrySnow {
        event_id: deposit.event_id,
        source: deposit.source.clone(),
        receipt: deposit.receipt.clone(),
        layer,
        upper_mass: mass(final_ice)?,
        upper_enthalpy: energy(0.0)?,
        lower_mass: None,
        lower_enthalpy: None,
    };
    Ok(refreshed)
}

// Compare the live column endpoints against only external transfers. Snow
// conduction, resolved drainage and terminal melt are internal to this column.
fn close_collapse(
    pre: &NativeGroundState,
    initial_ice: f64,
    prefix: &NativeGroundResolvedReport,
    bare: &NativeGroundRunReport,
) -> Result<(), NativeGroundError> {
    let post = &bare.poststate;
    let r = &bare.receipt;
    let l = &r.ledger;
    let mut dh = post.litter.enthalpy.as_j_m2() - pre.litter.enthalpy.as_j_m2();
    let mut dm = post.litter.total_water.as_kg_m2() - pre.litter.total_water.as_kg_m2();
    for (after, before) in post.soil.iter().zip(&pre.soil) {
        dh += after.enthalpy.as_j_m2() - before.enthalpy.as_j_m2();
        dm += after.total_water.as_kg_m2() - before.total_water.as_kg_m2();
    }
    let heat = prefix.snow_sw.as_j_m2()
        + prefix.snow_lw.as_j_m2()
        + prefix.snow_sensible.as_j_m2()
        + prefix.snow_vapor.as_j_m2()
        + prefix.litter_sw.as_j_m2()
        + prefix.litter_lw.as_j_m2()
        + prefix.litter_sensible.as_j_m2()
        + prefix.litter_vapor.as_j_m2()
        + r.q_sw
        + r.q_lw
        - r.sensible
        + l.vapor_energy_in
        - l.vapor_energy_out
        - l.drain_energy_out;
    let water =
        initial_ice + prefix.condensation.as_kg_m2() + prefix.litter_condensation.as_kg_m2()
            - prefix.litter_evaporation.as_kg_m2()
            + l.liquid_in
            - l.liquid_out
            + l.ice_in
            - l.ice_out
            - l.drain_mass_out;
    if !((dh - heat).abs() <= 1e-6 && (dm - water).abs() <= 1e-9) {
        return Err(NativeGroundError::Conservation("resolved collapse column"));
    }
    Ok(())
}

fn begin_resolved(
    cover: &SnowCoverState,
    deposit: &NativeGroundDrySnow,
    input: &NativeGroundResolvedRequest,
) -> Result<super::SnowCoverProposal, NativeGroundError> {
    begin_cover_clock(
        cover,
        SnowCoverStartObservation {
            representation: SnowRepresentation::ResolvedIceLiquid,
            snow: SnowMassKgM2::new(
                deposit.upper_mass().as_kg_m2()
                    + deposit.lower_mass().map_or(0., AreaMass::as_kg_m2),
            )
            .map_err(|_| NativeGroundError::Invalid("resolved snow mass"))?,
            snowfall: SnowMassKgM2::new(0.0)
                .map_err(|_| NativeGroundError::Invalid("resolved snow snowfall"))?,
            snowfall_id: input.source.clone(),
        },
        input.event_id,
    )
    .map_err(|_| NativeGroundError::Invalid("resolved snow cover"))
}

fn finish_resolved(
    proposal: &super::SnowCoverProposal,
    input: &NativeGroundResolvedRequest,
    report: &NativeGroundResolvedReport,
    final_ice: f64,
) -> Result<super::SnowCoverCandidate, NativeGroundError> {
    let final_snow = SnowMassKgM2::new(final_ice)
        .map_err(|_| NativeGroundError::Invalid("resolved snow final mass"))?;
    let frost = SnowMassKgM2::new(report.frost.as_kg_m2())
        .map_err(|_| NativeGroundError::Invalid("resolved snow frost"))?;
    let condensation = SnowMassKgM2::new(report.condensation.as_kg_m2())
        .map_err(|_| NativeGroundError::Invalid("resolved snow condensation"))?;
    let drainage = SnowMassKgM2::new(report.drainage.as_kg_m2())
        .map_err(|_| NativeGroundError::Invalid("resolved snow drainage"))?;
    complete_cover_clock(
        proposal,
        SnowCoverMaterialObservation {
            proposal_id: input.event_id,
            end_representation: if final_ice == 0. {
                SnowRepresentation::Absent
            } else {
                SnowRepresentation::ResolvedIceLiquid
            },
            end_snow: final_snow,
            current_drainage: drainage,
            snowfall_id: input.source.clone(),
            snowfall: SnowMassKgM2::new(0.0)
                .map_err(|_| NativeGroundError::Invalid("resolved snow snowfall"))?,
            history_receipts: vec![
                SnowHistoryReceipt {
                    kind: SnowHistoryKind::Frost,
                    amount: frost,
                    process_representation: SnowRepresentation::ResolvedIceLiquid,
                    identity: super::SnowReceiptIdentity {
                        clock: input.source.clock.clone(),
                        receipt_id: format!("{}:frost", input.source.receipt_id),
                    },
                },
                SnowHistoryReceipt {
                    kind: SnowHistoryKind::Condensation,
                    amount: condensation,
                    process_representation: SnowRepresentation::ResolvedIceLiquid,
                    identity: super::SnowReceiptIdentity {
                        clock: input.source.clock.clone(),
                        receipt_id: format!("{}:condensation", input.source.receipt_id),
                    },
                },
            ],
        },
    )
    .map_err(|_| NativeGroundError::Invalid("resolved snow cover"))
}

/// One sealed May half-hour before the enclosing hydraulic transaction.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMayClock {
    pub ordinal: u64,
    pub report: NativeGroundNightReport,
    pub snow: NativeGroundDrySnow,
    pub cover: SnowCoverState,
    pub state: NativeGroundState,
}

impl NativeGroundConsumer {
    /// Called only from the validated Direct point packet, after hour six.
    pub(crate) fn propose_may_dark_hour(
        &self,
        request: &NativeGroundRunRequest,
        rain: &NativeGroundHourlyRainReceipt,
        source: NativeGroundDirectSourceIdentity,
    ) -> Result<(NativeGroundPendingHourly, [NativeGroundMayClock; 2]), NativeGroundError> {
        self.propose_may_cold_hour(request, rain, source, None)
    }

    pub(crate) fn propose_may_daylight_hour(
        &self,
        request: &NativeGroundRunRequest,
        rain: &NativeGroundHourlyRainReceipt,
        source: NativeGroundDirectSourceIdentity,
        deposit: &PrecipitationCaloricReceipt,
    ) -> Result<(NativeGroundPendingHourly, [NativeGroundMayClock; 2]), NativeGroundError> {
        use openwepp_meteorology::precipitation_caloric::{
            ActualVaporPressurePascals, HumidityConvention, PrecipitationCaloricInput,
            PrecipitationCaloricResult, VaporPressureProvenance, produce,
        };
        let hour = request.interval.interval_id;
        let invalid = NativeGroundError::Invalid(if hour == 13 {
            "May sunrise endpoint"
        } else {
            "May daylight endpoint"
        });
        let rate = match hour {
            13..=15 => 4e-7,
            16 => 2e-6,
            _ => return Err(invalid),
        };
        let clock = 2 * hour - 1;
        let end = hour * 3600;
        let event = 31 + 2 * (clock - 12);
        // Reconstruct the expected receipt at the public Direct trust boundary.
        // Matching provenance alone cannot authenticate the caloric operands.
        let q = request.forcing.specific_humidity_kg_kg;
        let expected = produce(PrecipitationCaloricInput {
            phase: PrescribedPrecipitationPhase::DrySnow,
            mass: mass(rate * 3600.)?,
            air_temperature: request.forcing.boundary_temperature,
            actual_vapor_pressure: ActualVaporPressurePascals::try_new(
                request.boundary.pressure_pa * q / (0.622 + 0.378 * q),
            )
            .map_err(|_| invalid.clone())?,
            vapor_pressure_provenance: VaporPressureProvenance::try_new(
                HumidityConvention::DirectVaporPressure,
                "External e=PS*q/(0.622+0.378*q)",
                "NOAA flux handbook PSD-311v3 specific humidity",
                format!("GFS-sflux-20240501T00Z-f{hour:03}-RME-dry-endpoint"),
                format!("tile:1:provider:2:clock:{clock}:end:{end}:event:{event}:kg_m2_tile"),
                "Pa",
            )
            .map_err(|_| invalid.clone())?,
        })
        .map_err(|_| invalid.clone())?;
        if !matches!(expected, PrecipitationCaloricResult::Receipt(ref value) if value == deposit) {
            return Err(invalid);
        }
        self.propose_may_cold_hour(request, rain, source, Some(deposit))
    }

    fn propose_may_cold_hour(
        &self,
        request: &NativeGroundRunRequest,
        rain: &NativeGroundHourlyRainReceipt,
        source: NativeGroundDirectSourceIdentity,
        deposit: Option<&PrecipitationCaloricReceipt>,
    ) -> Result<(NativeGroundPendingHourly, [NativeGroundMayClock; 2]), NativeGroundError> {
        let id = request.interval.interval_id;
        let invalid = NativeGroundError::Invalid("May cold hour custody");
        let hour = u32::try_from(id).map_err(|_| invalid.clone())?;
        let binding = self.binding.as_ref().ok_or_else(|| invalid.clone())?;
        if !(7..=16).contains(&hour)
            || (hour >= 13) != deposit.is_some()
            || self.last.as_ref().is_none_or(|last| {
                last.interval_id != id - 1
                    || last.provider_id != request.interval.provider_id
                    || last.area_id != request.interval.area_id
            })
            || binding.provider_id != request.interval.provider_id
            || binding.area_id != request.interval.area_id
            || request.boundary.provider_id != binding.provider_id
            || request.boundary.area_id != binding.area_id
            || self.consumed_interval_ids.contains(&id)
            || self.last_end_time_s != Some(request.start_time_s)
            || request.start_time_s.to_bits() != (3600. * f64::from(hour - 1)).to_bits()
            || request.duration_s.to_bits() != 3600_f64.to_bits()
            || request.forcing.rain_kg_m2_s != 0.
            || request.forcing.ground_snow_kg_m2 != 0.
            || request.forcing.terminal_packet
            || rain.mass.as_kg_m2() != 0.
            || rain.enthalpy.as_j_m2() != 0.
        {
            return Err(invalid);
        }
        let mut candidate = self.clone();
        let first = candidate.cold_clock(request, 2 * hour - 2, None)?;
        let second = candidate.cold_clock(request, 2 * hour - 1, deposit)?;
        let receipt = Self::occupied_receipt(&first.report, &second.report)?;
        super::thermal_closure(&self.state, &candidate.state, &self.parameters, &receipt)?;
        let identity = NativeGroundIdentity {
            interval_id: id,
            provider_id: request.interval.provider_id.clone(),
            area_id: request.interval.area_id.clone(),
        };
        candidate.last = Some(identity.clone());
        candidate.consumed_interval_ids.insert(id);
        candidate.last_end_time_s = Some(request.start_time_s + request.duration_s);
        let poststate = candidate.state.clone();
        Ok((
            NativeGroundPendingHourly {
                consumer: candidate,
                report: NativeGroundRunReport {
                    receipt,
                    poststate,
                    trace: Vec::new(),
                },
                identity,
                request: request.clone(),
                rain: rain.clone(),
                source,
                capability: Arc::new(()),
            },
            [first, second],
        ))
    }

    fn cold_interval(
        &self,
        request: &NativeGroundRunRequest,
        k: u32,
    ) -> Result<
        (
            &super::NativeGroundOccupiedSnowEvent,
            NativeGroundRunRequest,
        ),
        NativeGroundError,
    > {
        let invalid = NativeGroundError::Invalid("May cold interval");
        let event = self
            .occupied_snow_event
            .as_deref()
            .ok_or_else(|| invalid.clone())?;
        let clock = event.cover.next_clock();
        let ordinal = u64::from(k);
        let interval_id = 30 + 2 * (ordinal - 12);
        let proposal_id = interval_id + 1;
        let expected = if k == 12 {
            OccupiedSnowStage::MaySix
        } else {
            OccupiedSnowStage::MayDark
        };
        let preceding_event = match ordinal {
            12..=25 => 29,
            26..=31 => 57 + 4 * ((ordinal - 26) / 2),
            _ => return Err(invalid),
        };
        if event.stage != expected
            || event.snow.event_id() != preceding_event
            || clock.ordinal != ordinal
            || clock.exact_start_seconds != ordinal * 1800
            || clock.exact_end_seconds != (ordinal + 1) * 1800
            || !self.consumed_interval_ids.contains(&(interval_id - 1))
            || self.consumed_interval_ids.contains(&interval_id)
            || self.consumed_interval_ids.contains(&proposal_id)
        {
            return Err(invalid);
        }
        let mut interval = request.clone();
        interval.interval.interval_id = interval_id;
        interval.start_time_s = f64::from(k) * 1800.;
        interval.duration_s = 1800.;
        if matches!(k, 24 | 25) {
            // The authenticated hourly energy has daylight support only in clock 25.
            let factor = if k == 24 { 0. } else { 2. };
            let f = &mut interval.forcing;
            f.sw_direct_vis_w_m2 *= factor;
            f.sw_diffuse_vis_w_m2 *= factor;
            f.sw_direct_nir_w_m2 *= factor;
            f.sw_diffuse_nir_w_m2 *= factor;
        }
        Ok((event, interval))
    }

    fn cold_clock(
        &mut self,
        request: &NativeGroundRunRequest,
        k: u32,
        deposit: Option<&PrecipitationCaloricReceipt>,
    ) -> Result<NativeGroundMayClock, NativeGroundError> {
        let invalid = NativeGroundError::Invalid("May cold cover clock");
        let (event, interval) = self.cold_interval(request, k)?;
        let clock = event.cover.next_clock();
        let ordinal = clock.ordinal;
        let interval_id = interval.interval.interval_id;
        let proposal_id = interval_id + 1;
        if matches!(ordinal, 25 | 27 | 29 | 31) != deposit.is_some() {
            return Err(invalid);
        }
        let zero = SnowMassKgM2::new(0.).map_err(|_| invalid.clone())?;
        let (receipt_id, snowfall) = match deposit {
            None => (format!("May-clock-{ordinal}-no-snowfall"), zero),
            Some(d) => (
                d.vapor_pressure_provenance().source_identity().to_owned(),
                SnowMassKgM2::new(d.mass().as_kg_m2()).map_err(|_| invalid.clone())?,
            ),
        };
        let id = SnowReceiptIdentity {
            clock: clock.clone(),
            receipt_id,
        };
        let proposal = begin_cover_clock(
            &event.cover,
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: SnowMassKgM2::new(event.snow.upper_mass().as_kg_m2())
                    .map_err(|_| invalid.clone())?,
                snowfall,
                snowfall_id: id.clone(),
            },
            proposal_id,
        )
        .map_err(|_| invalid.clone())?;
        let (state, m, h, report) =
            solver::may_cold_clock(self, &interval, &event.snow, event.cover.fraction().get())?;
        let survivor = Self::cold_store(&event.snow, ordinal, m, h, &report)?;
        let snow = if let Some(d) = deposit {
            Self::mix_may_endpoint(
                &event.snow,
                d,
                id.clone(),
                &report,
                m,
                m + d.mass().as_kg_m2(),
                h + d.enthalpy().as_j_m2(),
            )?
        } else {
            survivor
        };
        let mut history_receipts = Vec::new();
        if report.frost.as_kg_m2() > 0. {
            history_receipts.push(SnowHistoryReceipt {
                kind: SnowHistoryKind::Frost,
                amount: SnowMassKgM2::new(report.frost.as_kg_m2()).map_err(|_| invalid.clone())?,
                process_representation: SnowRepresentation::ResolvedIceLiquid,
                identity: SnowReceiptIdentity {
                    clock: clock.clone(),
                    receipt_id: format!("May-clock-{ordinal}-frost"),
                },
            });
        }
        let cover = complete_cover_clock(
            &proposal,
            SnowCoverMaterialObservation {
                proposal_id,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: SnowMassKgM2::new(snow.upper_mass().as_kg_m2())
                    .map_err(|_| invalid.clone())?,
                current_drainage: zero,
                snowfall_id: id,
                snowfall,
                history_receipts,
            },
        )
        .map_err(|_| invalid)?
        .state;
        if !(4.0..=11.0).contains(&(snow.upper_mass().as_kg_m2() / cover.fraction().get())) {
            return Err(NativeGroundError::Unsupported("May covered mass"));
        }
        self.consumed_interval_ids
            .extend([interval_id, proposal_id]);
        self.occupied_snow_event = Some(Box::new(super::NativeGroundOccupiedSnowEvent {
            snow: snow.clone(),
            cover: cover.clone(),
            stage: OccupiedSnowStage::MayDark,
        }));
        self.state = state.clone();
        Ok(NativeGroundMayClock {
            ordinal,
            report,
            snow,
            cover,
            state,
        })
    }

    fn cold_store(
        initial: &NativeGroundDrySnow,
        k: u64,
        m: f64,
        h: f64,
        r: &NativeGroundNightReport,
    ) -> Result<NativeGroundDrySnow, NativeGroundError> {
        let gain = r.frost.as_kg_m2();
        let loss = r.sublimation.as_kg_m2();
        let incoming = r.vapor_in.as_j_m2();
        let outgoing = r.vapor_out.as_j_m2();
        if (gain > 0.) != (18..=25).contains(&k)
            || (loss > 0.) != (k <= 18 || k >= 26)
            || gain < 0.
            || loss < 0.
            || (incoming > 0.) != (gain > 0.)
            || (outgoing > 0.) != (loss > 0.)
            || incoming < 0.
            || outgoing < 0.
            || r.reversal_s.is_some() != (k == 18)
            || r.reversal_s.is_some_and(|t| !(0.0..1800.).contains(&t))
            || !r.age_days.is_finite()
            || r.age_days < 0.
        {
            return Err(NativeGroundError::Unsupported("May cold vapor trajectory"));
        }
        let density = initial.layer().density_kg_m3;
        let layer = DirectSnowLayerState::new(m / 1000., m / density, density, r.age_days)
            .with_stage3_thermal_liquid_state(h / (2100. * m), 0., -h, 0.);
        let stored = layer.mass_swe_m * 1000.;
        if (stored - initial.upper_mass().as_kg_m2() - gain + loss).abs() > 1e-9
            || (stored * 2100. * layer.temperature_c - h).abs() > 1e-6
            || (layer.cold_content_j_m2 + h).abs() > 1e-6
            || (incoming - outgoing - r.snow_vapor.as_j_m2()).abs() > 1e-6
        {
            return Err(NativeGroundError::Conservation("May cold snow readback"));
        }
        Ok(NativeGroundDrySnow {
            layer,
            upper_mass: mass(m)?,
            upper_enthalpy: energy(h)?,
            ..initial.clone()
        })
    }
}

impl NativeGroundConsumer {
    #[allow(clippy::float_cmp, reason = "The sealed sixth request is exact.")]
    fn validate_may_six(
        &self,
        cover: &SnowCoverState,
        snow: &NativeGroundDrySnow,
        interval: &NativeGroundRunRequest,
        deposit: &PrecipitationCaloricReceipt,
        rain: &NativeGroundHourlyRainReceipt,
    ) -> Result<(), NativeGroundError> {
        let witness = self
            .occupied_snow_event
            .as_deref()
            .ok_or(NativeGroundError::Invalid("May six custody"))?;
        let clock = cover.next_clock();
        let binding = self
            .binding
            .as_ref()
            .ok_or(NativeGroundError::Invalid("May six binding"))?;
        let provenance = deposit.vapor_pressure_provenance();
        if !matches!(witness.stage, OccupiedSnowStage::MayNight)
            || witness.cover != *cover
            || witness.snow != *snow
            || self.last.as_ref().is_none_or(|id| id.interval_id!=26)
            || ![5,25,26,27].iter().all(|id| self.consumed_interval_ids.contains(id))
            || clock.ordinal != 11
            || clock.exact_start_seconds != 19_800
            || clock.exact_end_seconds != 21_600
            || self.last_end_time_s != Some(19_800.)
            || interval.interval.interval_id != 6
            || interval.start_time_s != 18_000.
            || interval.duration_s != 3600.
            || interval.interval.provider_id != binding.provider_id
            || interval.interval.area_id != binding.area_id
            || interval.boundary.provider_id != binding.provider_id
            || interval.boundary.area_id != binding.area_id
            || self.consumed_interval_ids.contains(&6)
            || self.consumed_interval_ids.contains(&28)
            || self.consumed_interval_ids.contains(&29)
            || deposit.phase() != PrescribedPrecipitationPhase::DrySnow
            || deposit.mass().as_kg_m2().to_bits() != 0.000_719_999_999_999_999_9_f64.to_bits()
            || deposit.temperature().as_kelvin().to_bits() != 269.834_926_908_870_67_f64.to_bits()
            || deposit.enthalpy().as_j_m2().to_bits() != (-5.026_711_629_541_189_6_f64).to_bits()
            || provenance.convention() != openwepp_meteorology::precipitation_caloric::HumidityConvention::DirectVaporPressure
            || provenance.conversion_method() != "External e=PS*q/(0.622+0.378*q)"
            || provenance.conversion_reference() != "NOAA flux handbook PSD-311v3 specific humidity"
            || provenance.source_identity() != "GFS-sflux-20240501T00Z-f006-RME-dry-endpoint"
            || provenance.support() != "tile:1:provider:2:clock:11:end:21600:event:29:kg_m2_tile"
            || provenance.units() != "Pa"
            || rain.mass.as_kg_m2() != 0.
            || rain.enthalpy.as_j_m2() != 0.
        {
            return Err(NativeGroundError::Invalid("May six lineage"));
        }
        Ok(())
    }

    fn occupied_receipt(
        prior: &NativeGroundNightReport,
        report: &NativeGroundNightReport,
    ) -> Result<NativeGroundReceipt, NativeGroundError> {
        if prior.soil_faces.len() != 10 || report.soil_faces.len() != 10 {
            return Err(NativeGroundError::Conservation("May six face cardinality"));
        }
        let faces = prior
            .soil_faces
            .iter()
            .zip(&report.soil_faces)
            .map(|(a, b)| a.as_j_m2() + b.as_j_m2())
            .collect::<Vec<_>>();
        let top = faces[0];
        let internal = faces.into_iter().skip(1).collect::<Vec<_>>();
        let receipt = NativeGroundReceipt {
            q_sw: prior.litter_sw.as_j_m2() + report.litter_sw.as_j_m2(),
            q_lw: prior.litter_lw.as_j_m2() + report.litter_lw.as_j_m2(),
            sensible: -(prior.litter_sensible.as_j_m2() + report.litter_sensible.as_j_m2()),
            top_conduction: top,
            internal_conduction: internal.clone(),
            top_litter_debit: top,
            top_soil_credit: -top,
            internal_owner_debits: internal.clone(),
            internal_receiver_credits: internal.iter().map(|x| -x).collect(),
            soil_melt: vec![0.; 10],
            soil_freeze: vec![0.; 10],
            snow_contact_out: prior.litter_to_snow.as_j_m2() + report.litter_to_snow.as_j_m2(),
            ledger: super::NativeGroundLedger::default(),
            capacity_contacts: Vec::new(),
            accepted_steps: prior.accepted_pairs + report.accepted_pairs,
        };
        Ok(receipt)
    }

    fn mix_may_endpoint(
        snow: &NativeGroundDrySnow,
        deposit: &PrecipitationCaloricReceipt,
        source_receipt: SnowReceiptIdentity,
        report: &NativeGroundNightReport,
        survivor_mass: f64,
        final_mass: f64,
        final_heat: f64,
    ) -> Result<NativeGroundDrySnow, NativeGroundError> {
        let age = survivor_mass * report.age_days / final_mass;
        let event_id = match source_receipt.clock.ordinal {
            11 => 29,
            k @ (25 | 27 | 29 | 31) => 31 + 2 * (k - 12),
            _ => return Err(NativeGroundError::Invalid("May endpoint clock")),
        };
        let layer = DirectSnowLayerState::new(final_mass / 1000., final_mass / 100., 100., age)
            .with_stage3_thermal_liquid_state(
                final_heat / (2100. * final_mass),
                0.,
                -final_heat,
                0.,
            );
        let refreshed = NativeGroundDrySnow {
            event_id,
            source: source_receipt,
            receipt: deposit.clone(),
            layer,
            upper_mass: mass(final_mass)?,
            upper_enthalpy: energy(final_heat)?,
            lower_mass: None,
            lower_enthalpy: None,
        };
        let stored = 1000. * layer.mass_swe_m;
        if (stored - final_mass).abs() > 1e-9
            || (stored * 2100. * layer.temperature_c - final_heat).abs() > 1e-6
            || (layer.cold_content_j_m2 + final_heat).abs() > 1e-6
            || (stored + report.sublimation.as_kg_m2()
                - report.frost.as_kg_m2()
                - snow.upper_mass().as_kg_m2()
                - deposit.mass().as_kg_m2())
            .abs()
                > 1e-9
            || (final_heat
                - snow.upper_enthalpy().as_j_m2()
                - deposit.enthalpy().as_j_m2()
                - report.snow_sw.as_j_m2()
                - report.snow_lw.as_j_m2()
                - report.snow_sensible.as_j_m2()
                - report.snow_vapor.as_j_m2()
                - report.litter_to_snow.as_j_m2())
            .abs()
                > 1e-6
        {
            return Err(NativeGroundError::Conservation("May mixed ice closure"));
        }
        Ok(refreshed)
    }

    pub(crate) fn consume_may_six_direct_hourly(
        self,
        material: (&mut SnowCoverState, &mut NativeGroundDrySnow),
        hour: (&NativeGroundRunRequest, &NativeGroundState),
        deposit: &PrecipitationCaloricReceipt,
        prior: &NativeGroundNightReport,
        rain: &NativeGroundHourlyRainReceipt,
        source: NativeGroundDirectSourceIdentity,
    ) -> Result<(NativeGroundPendingHourly, NativeGroundNightReport), NativeGroundError> {
        let (request, pre) = hour;
        let (cover, snow) = material;
        self.validate_may_six(cover, snow, request, deposit, rain)?;
        let clock = cover.next_clock();
        let mut interval = request.clone();
        interval.interval.interval_id = 28;
        interval.start_time_s = 19_800.;
        interval.duration_s = 1800.;
        let source_receipt = SnowReceiptIdentity {
            clock: clock.clone(),
            receipt_id: "GFS-sflux-20240501T00Z-f006-RME-dry-endpoint".into(),
        };
        let proposal = begin_cover_clock(
            cover,
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: SnowMassKgM2::new(snow.upper_mass().as_kg_m2())
                    .map_err(|_| NativeGroundError::Invalid("May six snow"))?,
                snowfall: SnowMassKgM2::new(deposit.mass().as_kg_m2())
                    .map_err(|_| NativeGroundError::Invalid("May six deposit"))?,
                snowfall_id: source_receipt.clone(),
            },
            29,
        )
        .map_err(|_| NativeGroundError::Invalid("May six cover"))?;
        let (state, survivor_mass, survivor_heat, report) =
            solver::may_cold_clock(&self, &interval, snow, cover.fraction().get())?;
        let final_mass = survivor_mass + deposit.mass().as_kg_m2();
        let final_heat = survivor_heat + deposit.enthalpy().as_j_m2();
        let completion = complete_cover_clock(
            &proposal,
            SnowCoverMaterialObservation {
                proposal_id: 29,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: SnowMassKgM2::new(final_mass)
                    .map_err(|_| NativeGroundError::Invalid("May six final mass"))?,
                current_drainage: SnowMassKgM2::new(0.)
                    .map_err(|_| NativeGroundError::Invalid("May six drainage"))?,
                snowfall_id: source_receipt.clone(),
                snowfall: SnowMassKgM2::new(deposit.mass().as_kg_m2())
                    .map_err(|_| NativeGroundError::Invalid("May six deposit"))?,
                history_receipts: Vec::new(),
            },
        )
        .map_err(|_| NativeGroundError::Invalid("May six cover"))?;
        let fraction = completion.state.fraction().get();
        if !final_mass.is_finite()
            || !final_heat.is_finite()
            || !(4.0..=11.0).contains(&(final_mass / fraction))
        {
            return Err(NativeGroundError::Conservation("May six snow closure"));
        }
        let refreshed = Self::mix_may_endpoint(
            snow,
            deposit,
            source_receipt,
            &report,
            survivor_mass,
            final_mass,
            final_heat,
        )?;
        let receipt = Self::occupied_receipt(prior, &report)?;
        super::thermal_closure(pre, &state, &self.parameters, &receipt)?;
        let mut candidate = self;
        candidate.state = state;
        candidate.last_end_time_s = Some(21_600.);
        candidate.last = Some(NativeGroundIdentity {
            interval_id: 6,
            provider_id: interval.interval.provider_id.clone(),
            area_id: interval.interval.area_id.clone(),
        });
        candidate.consumed_interval_ids.extend([6, 28, 29]);
        candidate.occupied_snow_event = Some(Box::new(super::NativeGroundOccupiedSnowEvent {
            cover: completion.state.clone(),
            snow: refreshed.clone(),
            stage: OccupiedSnowStage::MaySix,
        }));
        let identity = candidate
            .last
            .clone()
            .ok_or(NativeGroundError::Invalid("May six identity"))?;
        let poststate = candidate.state.clone();
        *cover = completion.state;
        *snow = refreshed;
        Ok((
            NativeGroundPendingHourly {
                consumer: candidate,
                report: NativeGroundRunReport {
                    receipt,
                    poststate,
                    trace: Vec::new(),
                },
                identity,
                request: request.clone(),
                rain: rain.clone(),
                source,
                capability: Arc::new(()),
            },
            report,
        ))
    }

    #[allow(clippy::float_cmp)]
    fn validate_may_night(
        &self,
        cover: &SnowCoverState,
        snow: &NativeGroundDrySnow,
        interval: &NativeGroundRunRequest,
    ) -> Result<(), NativeGroundError> {
        let witness = self
            .occupied_snow_event
            .as_deref()
            .ok_or(NativeGroundError::Invalid("May night custody"))?;
        let clock = cover.next_clock();
        let binding = self
            .binding
            .as_ref()
            .ok_or(NativeGroundError::Invalid("May night binding"))?;
        let provider = binding.provider_id.as_str();
        let area = binding.area_id.as_str();
        let fraction = cover.fraction().get();
        if !matches!(witness.stage, OccupiedSnowStage::CompletedClockArrival)
            || witness.cover != *cover
            || witness.snow != *snow
            || snow.event_id() != 25
            || snow.lower_mass().is_some()
            || snow.lower_enthalpy().is_some()
            || snow.layer().density_kg_m3 != 100.
            || clock.ordinal != 10
            || clock.exact_start_seconds != 18_000
            || clock.exact_end_seconds != 19_800
            || cover.site().tile != 1
            || cover.site().provider != 2
            || cover.site().sigma_topo_m != 25.
            || fraction != (0.00036_f64).tanh()
            || !(4.0..=11.0).contains(&(snow.upper_mass().as_kg_m2() / fraction))
            || self.last_end_time_s != Some(18_000.)
            || self.last.as_ref().is_none_or(|x| {
                x.interval_id != 5 || x.provider_id != provider || x.area_id != area
            })
            || !self.consumed_interval_ids.contains(&25)
            || self.consumed_interval_ids.contains(&26)
            || self.consumed_interval_ids.contains(&27)
            || interval.interval.interval_id != 26
            || interval.interval.provider_id != provider
            || interval.interval.area_id != area
            || interval.boundary.provider_id != provider
            || interval.boundary.area_id != area
            || interval.start_time_s != 18_000.
            || interval.duration_s != 1800.
            || interval.forcing.boundary_temperature.as_kelvin() != 271.8
            || interval.forcing.specific_humidity_kg_kg != 0.002_776_960_001_000_000_6
            || interval.forcing.lw_down_w_m2 != 213.7
            || [
                interval.forcing.sw_direct_vis_w_m2,
                interval.forcing.sw_diffuse_vis_w_m2,
                interval.forcing.sw_direct_nir_w_m2,
                interval.forcing.sw_diffuse_nir_w_m2,
            ] != [0.; 4]
            || interval.forcing.rain_kg_m2_s != 0.
            || interval.forcing.ground_snow_kg_m2 != 0.
            || interval.forcing.terminal_packet
            || interval.boundary.pai != 0.
            || !interval.boundary.neutral
            || interval.boundary.canopy_provider_id.is_some()
            || interval.boundary.pressure_pa != 81_973.203_125
            || interval.boundary.wind_m_s != 4.41_f64.hypot(-0.27)
            || interval.boundary.reference_height_m != 10.
            || interval.boundary.displacement_m != 0.
            || interval.boundary.momentum_roughness_m != 0.01
            || interval.boundary.ground_roughness_m != 0.01
            || [
                interval.boundary.vis_albedo,
                interval.boundary.nir_albedo,
                interval.boundary.emissivity,
            ] != [0.10, 0.18, 0.96]
        {
            return Err(NativeGroundError::Invalid("May night lineage"));
        }
        Ok(())
    }

    /// Advances the one sealed occupied May arrival through its cold night clock.
    pub(crate) fn advance_may_night(
        &mut self,
        cover: &mut SnowCoverState,
        snow: &mut NativeGroundDrySnow,
        interval: &NativeGroundRunRequest,
    ) -> Result<NativeGroundNightReport, NativeGroundError> {
        self.validate_may_night(cover, snow, interval)?;
        let clock = cover.next_clock();
        let fraction = cover.fraction().get();
        let source = super::SnowReceiptIdentity {
            clock: clock.clone(),
            receipt_id: "GFS-sflux-20240501T00Z-f006-clock-10-no-snowfall".into(),
        };
        let proposal = begin_cover_clock(
            cover,
            SnowCoverStartObservation {
                representation: SnowRepresentation::ResolvedIceLiquid,
                snow: SnowMassKgM2::new(snow.upper_mass().as_kg_m2())
                    .map_err(|_| NativeGroundError::Invalid("May night snow mass"))?,
                snowfall: SnowMassKgM2::new(0.)
                    .map_err(|_| NativeGroundError::Invalid("May night snowfall"))?,
                snowfall_id: source.clone(),
            },
            27,
        )
        .map_err(|_| NativeGroundError::Invalid("May night cover"))?;
        let (state, final_mass, final_heat, report) =
            solver::may_cold_clock(self, interval, snow, fraction)?;
        let completion = complete_cover_clock(
            &proposal,
            SnowCoverMaterialObservation {
                proposal_id: 27,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: SnowMassKgM2::new(final_mass)
                    .map_err(|_| NativeGroundError::Invalid("May night final mass"))?,
                current_drainage: SnowMassKgM2::new(0.)
                    .map_err(|_| NativeGroundError::Invalid("May night drainage"))?,
                snowfall_id: source,
                snowfall: SnowMassKgM2::new(0.)
                    .map_err(|_| NativeGroundError::Invalid("May night snowfall"))?,
                history_receipts: Vec::new(),
            },
        )
        .map_err(|_| NativeGroundError::Invalid("May night cover"))?;
        let layer = DirectSnowLayerState::new(
            final_mass / 1000.,
            final_mass / snow.layer().density_kg_m3,
            snow.layer().density_kg_m3,
            snow.layer().settle_day_count + 1800. / 86_400.,
        )
        .with_stage3_thermal_liquid_state(
            final_heat / (2100. * final_mass),
            0.,
            -final_heat,
            0.,
        );
        let readback = layer.mass_swe_m * 1000.;
        if (readback - final_mass).abs() > 1e-9
            || (layer.cold_content_j_m2 + final_heat).abs() > 1e-6
            || (readback * 2100. * layer.temperature_c - final_heat).abs() > 1e-6
        {
            return Err(NativeGroundError::Conservation("May night snow readback"));
        }
        let refreshed = NativeGroundDrySnow {
            event_id: snow.event_id,
            source: snow.source.clone(),
            receipt: snow.receipt.clone(),
            layer,
            upper_mass: mass(final_mass)?,
            upper_enthalpy: energy(final_heat)?,
            lower_mass: None,
            lower_enthalpy: None,
        };
        let mut candidate = self.clone();
        candidate.state = state;
        candidate.last_end_time_s = Some(19_800.);
        candidate.last = Some(NativeGroundIdentity {
            interval_id: 26,
            provider_id: interval.interval.provider_id.clone(),
            area_id: interval.interval.area_id.clone(),
        });
        candidate.consumed_interval_ids.insert(26);
        candidate.consumed_interval_ids.insert(27);
        candidate.occupied_snow_event = Some(Box::new(super::NativeGroundOccupiedSnowEvent {
            cover: completion.state.clone(),
            snow: refreshed.clone(),
            stage: OccupiedSnowStage::MayNight,
        }));
        *self = candidate;
        *cover = completion.state;
        *snow = refreshed;
        Ok(report)
    }

    /// Advances only the live, sealed revision-20 arrival through its one
    /// authorized revision-23 or revision-25 resolved clock.
    #[allow(clippy::float_cmp)]
    pub fn consume_resolved_snow(
        &mut self,
        cover: &mut SnowCoverState,
        snow: &mut Option<NativeGroundDrySnow>,
        request: &mut Option<NativeGroundResolvedRequest>,
    ) -> Result<NativeGroundResolvedReport, NativeGroundError> {
        let input = request
            .as_ref()
            .ok_or(NativeGroundError::Invalid("resolved snow donor"))?;
        let deposit = snow
            .as_ref()
            .ok_or(NativeGroundError::Invalid("resolved snow custody"))?;
        resolved_lineage(self, cover, deposit, input)?;

        let proposal = begin_resolved(cover, deposit, input)?;
        if proposal.f_pre_flux().get() != cover.fraction().get() {
            return Err(NativeGroundError::Invalid("resolved snow fraction"));
        }

        let (state, report) =
            solver::advance(self, &input.interval, deposit, proposal.f_pre_flux().get())?;
        let final_ice = report.final_ice.as_kg_m2();
        let completion = finish_resolved(&proposal, input, &report, final_ice)?;
        let refreshed = melting_store(deposit, final_ice)?;
        let mut candidate = self.clone();
        candidate.state = state;
        candidate.binding = Some(NativeGroundBinding {
            provider_id: input.interval.interval.provider_id.clone(),
            area_id: input.interval.interval.area_id.clone(),
        });
        candidate.last_end_time_s = Some(3600.0);
        candidate.last = Some(NativeGroundIdentity {
            interval_id: input.interval.interval.interval_id,
            provider_id: input.interval.interval.provider_id.clone(),
            area_id: input.interval.interval.area_id.clone(),
        });
        candidate.consumed_interval_ids.insert(input.event_id);
        candidate
            .consumed_interval_ids
            .insert(input.interval.interval.interval_id);
        candidate.occupied_snow_event = Some(Box::new(super::NativeGroundOccupiedSnowEvent {
            cover: completion.state.clone(),
            snow: refreshed.clone(),
            stage: OccupiedSnowStage::ResolvedClockOne,
        }));
        *self = candidate;
        *cover = completion.state;
        *snow = Some(refreshed);
        *request = None;
        Ok(report)
    }

    /// Carry the selected revision-23 survivor through one source-bound
    /// clock, exhaust it at the common node, then advance the bare remainder.
    #[allow(
        clippy::float_cmp,
        reason = "One atomic cover, thermal contact and remainder transaction."
    )]
    pub fn consume_resolved_collapse(
        &mut self,
        cover: &mut SnowCoverState,
        snow: &mut Option<NativeGroundDrySnow>,
        request: &mut Option<NativeGroundResolvedRequest>,
    ) -> Result<NativeGroundCollapseReport, NativeGroundError> {
        let input = request
            .as_ref()
            .ok_or(NativeGroundError::Invalid("resolved collapse donor"))?;
        let deposit = snow
            .as_ref()
            .ok_or(NativeGroundError::Invalid("resolved collapse custody"))?;
        collapse_lineage(self, cover, deposit, input)?;
        let proposal = begin_resolved(cover, deposit, input)?;
        let fraction = proposal.f_pre_flux().get();
        let (before_contact, prefix, elapsed_s) =
            solver::collapse(self, &input.interval, deposit, fraction)?;
        let terminal = prefix.final_ice.as_kg_m2();
        if !(elapsed_s > 0. && elapsed_s < 1800.) || terminal != fraction {
            return Err(NativeGroundError::Conservation("resolved collapse prefix"));
        }
        if prefix.melted.as_kg_m2() <= 0.
            || prefix.drainage.as_kg_m2() <= prefix.condensation.as_kg_m2()
        {
            return Err(NativeGroundError::Conservation("resolved collapse prefix"));
        }
        let pre = &before_contact.litter;
        let joint_h = pre.enthalpy.as_j_m2();
        if joint_h >= LF * (pre.liquid.as_kg_m2() + terminal) {
            self.check_snow_litter_capacity(pre.total_water.as_kg_m2() + terminal, joint_h)?;
        }
        let SnowContactEquilibrium::Exhausted {
            litter_liquid,
            temperature,
        } = snow_litter_contact_equilibrium(
            terminal,
            pre.total_water.as_kg_m2(),
            pre.liquid.as_kg_m2(),
            joint_h,
            &self.parameters,
        )?
        else {
            return Err(NativeGroundError::Unsupported(
                "resolved collapse surviving ice",
            ));
        };
        let terminal_mass = mass(terminal)?;
        let paired_internal_heat = energy(LF * terminal)?;
        let mut candidate = self.clone();
        candidate.state = before_contact.clone();
        let intermediate_litter = candidate.receive_snow_liquid(
            terminal,
            paired_internal_heat.as_j_m2(),
            -paired_internal_heat.as_j_m2(),
            joint_h,
            (
                temperature,
                litter_liquid,
                pre.total_water.as_kg_m2() + terminal - litter_liquid,
            ),
        )?;
        let completion = finish_resolved(&proposal, input, &prefix, 0.)?;
        let mut remainder = input.interval.clone();
        remainder.start_time_s = 3600. + elapsed_s;
        remainder.duration_s = 5400. - remainder.start_time_s;
        candidate.last_end_time_s = Some(remainder.start_time_s);
        candidate.consumed_interval_ids.insert(input.event_id);
        candidate.occupied_snow_event = None;
        let intermediate = NativeGroundState {
            litter: intermediate_litter.clone(),
            soil: before_contact.soil.clone(),
        };
        let bare = candidate.consume_bare_from_intermediate(intermediate_litter, &remainder)?;
        if candidate.last_end_time_s != Some(5400.) {
            return Err(NativeGroundError::Conservation("resolved collapse clock"));
        }
        close_collapse(&self.state, deposit.upper_mass().as_kg_m2(), &prefix, &bare)?;
        *self = candidate;
        *cover = completion.state;
        *snow = None;
        *request = None;
        Ok(NativeGroundCollapseReport {
            prefix,
            elapsed_s,
            before_contact,
            intermediate,
            terminal_mass,
            paired_internal_heat,
            bare,
            fraction,
        })
    }
}
