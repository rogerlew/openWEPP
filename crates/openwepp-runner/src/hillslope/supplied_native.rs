//! Versioned ordinary supplied-native-ground wire admission (SC-NATIVEPARAM-001 rev. 15).
//!
//! This module intentionally owns only lossless syntax admission.  The Direct
//! transaction converts this DTO to its typed native/WB14/PMET operands.

use openwepp_hillslope_orchestrator::supplied_native_contract::{
    ColdSnowDayV1, ColdSnowRawSupportV1, SuppliedNativeDayEnvelope, SuppliedNativeEnvelopeBoundary,
    SuppliedNativeEnvelopeDayIdentity, SuppliedNativeEnvelopeForcing,
    SuppliedNativeEnvelopeRainReceipt, SuppliedNativeEnvelopeRequest,
};
use openwepp_hillslope_orchestrator::{
    DirectLaneConstructorInputs, DirectNativeGroundDayIdentity, DirectNativeGroundDemandWitness,
    DirectNativeGroundHourlyDayInput, DirectNativeGroundInitialColumn,
    DirectNativeGroundRootDemandWitness, DirectNativeGroundWb14Witness, DirectPercolationInputs,
    DirectPublicationCalendarDay, DirectPublicationDayInput, DirectRunConstructorInputs,
    DirectRunFrame, DirectRunIdentity, DirectRuntimeError, DirectSubsurfaceComputeInputs,
    DirectSubsurfaceLayerState, DirectWaterBalanceCadence, NativeGroundBoundary, NativeGroundError,
    NativeGroundForcing, NativeGroundHourlyRainReceipt, NativeGroundInterval,
    NativeGroundMassTemperatureSeed, NativeGroundParameters, NativeGroundRunRequest,
    project_native_ground_mass_temperature_seed, project_native_ground_soil_phases,
};
use openwepp_unit_boundary::{
    AreaEnergy, AreaMass, ElapsedTimeSeconds, FiniteDimensionless, LinearRateMetersPerSecond,
    SignedDailyDepthMillimeters, TemperatureKelvin, WaterDepthMeters,
};
use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;

use crate::errors::SuppliedNativeGroundAdmissionError;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SuppliedNativeConversionError {
    Invalid(&'static str),
    Native(NativeGroundError),
    Direct(DirectRuntimeError),
}

/// Classifies contract field locations into the closed V1 admission taxonomy.
pub(crate) fn admission(field: &'static str) -> SuppliedNativeGroundAdmissionError {
    use SuppliedNativeGroundAdmissionError as E;
    if field.contains("sink_commit") {
        E::SinkCommit {
            field,
            detail: None,
        }
    } else if field.contains("unknown") {
        E::UnknownField { field }
    } else if field.contains("lane") {
        E::LaneTopology { field }
    } else if field.contains("interval_overflow") {
        E::IntervalOverflow { field }
    } else if field.contains("unsupported_snow") {
        E::UnsupportedSnow { field }
    } else if field.contains("plant_free") {
        E::PlantFree { field }
    } else if field.contains("receipt") {
        E::ReceiptIdentity { field }
    } else if field.contains("rain") || field.contains("caloric") {
        E::RainConsistency { field }
    } else if field.contains("request") || field.contains("boundary") || field.contains("forcing") {
        E::RequestIdentity { field }
    } else if field.contains("grid") || field.contains("hydraulic") || field.contains("layer") {
        E::GridHydraulic { field }
    } else if field.contains("seed") || field.contains("initial_state") || field.contains("initial")
    {
        E::InitialState { field }
    } else if field.contains("clock") || field.contains("utc_date") || field.contains("epoch") {
        E::Clock { field }
    } else if field.contains("chronology") || field.contains("day_identity") {
        E::Chronology { field }
    } else if field.contains("binding") {
        E::Binding { field }
    } else {
        E::Schema { field }
    }
}

/// Retains bounded operational context without extending the closed admission
/// taxonomy exposed by supplied-native V1.
pub(crate) fn sink_commit_error(
    field: &'static str,
    error: impl std::fmt::Display,
) -> SuppliedNativeGroundAdmissionError {
    const MAX_DETAIL_CHARS: usize = 512;
    let rendered = error.to_string();
    let detail = if rendered.chars().count() > MAX_DETAIL_CHARS {
        let prefix: String = rendered.chars().take(MAX_DETAIL_CHARS).collect();
        format!("{prefix}…")
    } else {
        rendered
    };
    SuppliedNativeGroundAdmissionError::SinkCommit {
        field,
        detail: Some(detail),
    }
}

pub(crate) fn initial_column(
    input: &SuppliedNativeGroundRunV1,
) -> Result<DirectNativeGroundInitialColumn, SuppliedNativeConversionError> {
    validate_header(input).map_err(SuppliedNativeConversionError::Invalid)?;
    let p = &input.initial.native_parameters;
    let seed = &input.initial.mass_temperature_seed;
    let n = p.soil_depth_m.len();
    if n == 0
        || p.soil_porosity.len() != n
        || p.soil_solid_heat_capacity_j_m3_k.len() != n
        || p.soil_suction_m.len() != n
        || p.soil_b.len() != n
        || p.soil_solid_k_w_m_k.len() != n
        || p.soil_dry_k_w_m_k.len() != n
        || seed.soil_total_water_kg_m2.len() != n
        || seed.soil_temperature_k.len() != n
        || input.hydraulics.layers.len() != n
    {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v1.parameters",
        ));
    }
    let parameters = NativeGroundParameters {
        litter_depth_m: p.litter_depth_m,
        litter_dry_density_kg_m3: p.litter_dry_density_kg_m3,
        litter_specific_heat_j_kg_k: p.litter_specific_heat_j_kg_k,
        soil_depth_m: p.soil_depth_m.clone(),
        soil_porosity: p.soil_porosity.clone(),
        soil_solid_heat_capacity_j_m3_k: p.soil_solid_heat_capacity_j_m3_k.clone(),
        soil_suction_m: p.soil_suction_m.clone(),
        soil_b: p.soil_b.clone(),
        soil_solid_k_w_m_k: p.soil_solid_k_w_m_k.clone(),
        soil_dry_k_w_m_k: p.soil_dry_k_w_m_k.clone(),
    };
    let mass = |x| {
        AreaMass::try_new(x)
            .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.seed"))
    };
    let temp = |x| {
        TemperatureKelvin::try_new(x)
            .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.seed"))
    };
    let native_seed = NativeGroundMassTemperatureSeed {
        litter_total_water: mass(seed.litter_total_water_kg_m2)?,
        litter_temperature: temp(seed.litter_temperature_k)?,
        litter_liquid_fraction_at_freezing: seed.litter_liquid_fraction_at_freezing,
        soil_total_water: seed
            .soil_total_water_kg_m2
            .iter()
            .copied()
            .map(mass)
            .collect::<Result<_, _>>()?,
        soil_temperature: seed
            .soil_temperature_k
            .iter()
            .copied()
            .map(temp)
            .collect::<Result<_, _>>()?,
    };
    let state = project_native_ground_mass_temperature_seed(&parameters, &native_seed)
        .map_err(SuppliedNativeConversionError::Native)?;
    let phases = project_native_ground_soil_phases(&state, &parameters)
        .map_err(SuppliedNativeConversionError::Native)?;
    if state.litter.ice.as_kg_m2() != 0.0 || phases.iter().any(|x| x.ice.as_kg_m2() != 0.0) {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v1.initial_state",
        ));
    }
    Ok(DirectNativeGroundInitialColumn {
        source_id: input.run_binding.source_id.clone(),
        provider_id: input.run_binding.provider_id.clone(),
        tile_id: input.run_binding.tile_id.clone(),
        area_id: input.run_binding.area_id.clone(),
        parameters,
        state,
    })
}

/// Projects one source-owned UTC day packet.  Only day zero carries the
/// supplied hydraulic seed; successors deliberately retain the committed lane.
pub(crate) fn day_packet(
    input: &SuppliedNativeGroundRunV1,
    day_index: usize,
) -> Result<DirectPublicationDayInput, SuppliedNativeConversionError> {
    validate_header(input).map_err(SuppliedNativeConversionError::Invalid)?;
    let day = input
        .days
        .get(day_index)
        .ok_or(SuppliedNativeConversionError::Invalid(
            "supplied_native_v1.day_index",
        ))?;
    validate_day(input, day, day_index)?;
    let identity = native_identity(&day.identity, day_index)?;
    let requests: [NativeGroundRunRequest; 24] = day
        .requests
        .iter()
        .map(request)
        .collect::<Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.requests"))?;
    let rain_receipts: [NativeGroundHourlyRainReceipt; 24] = day
        .rain_receipts
        .iter()
        .map(receipt)
        .collect::<Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.rain_receipts"))?;
    let mut packet = DirectPublicationDayInput::calendar_only(calendar(&day.identity.utc_date)?);
    packet.precipitation_m = rain_receipts.iter().map(|x| x.mass.as_kg_m2()).sum::<f64>() / 1000.0;
    if day_index == 0 {
        let layers = input
            .hydraulics
            .layers
            .iter()
            .map(layer_state)
            .collect::<Vec<_>>();
        let percolation = &input.hydraulics.percolation;
        packet.initial_soil_water_m = Some(percolation.soil_water_initial_m);
        packet.percolation_inputs = Some(DirectPercolationInputs {
            water_balance_cadence: match percolation.water_balance_cadence.as_str() {
                "hourly" => DirectWaterBalanceCadence::Hourly,
                "daily" => DirectWaterBalanceCadence::Daily,
                _ => {
                    return Err(SuppliedNativeConversionError::Invalid(
                        "supplied_native_v1.percolation.cadence",
                    ));
                }
            },
            soil_water_initial_m: percolation.soil_water_initial_m,
            reconcile_legacy_soil_water_from_layers: percolation
                .reconcile_legacy_soil_water_from_layers,
            same_pass_infiltration_m: percolation.same_pass_infiltration_m,
            same_pass_infiltration_lineage: percolation.same_pass_infiltration_lineage,
            tillage_depth_m: percolation.tillage_depth_m,
            lane_substeps: usize::try_from(percolation.lane_substeps).map_err(|_| {
                SuppliedNativeConversionError::Invalid(
                    "supplied_native_v1.percolation.lane_substeps",
                )
            })?,
            restrictive_layer_enabled: percolation.restrictive_layer_enabled,
            restrictive_layer_conductivity_m_s: percolation.restrictive_layer_conductivity_m_s,
            restrictive_layer_thickness_m: percolation.restrictive_layer_thickness_m,
            layers: layers.clone(),
        });
        let sub = &input.hydraulics.subsurface;
        packet.subsurface_compute_inputs = Some(DirectSubsurfaceComputeInputs {
            avg_slope: sub.avg_slope_1,
            slope_length_m: sub.slope_length_m,
            lateral_anisotropy_ratio: sub.lateral_anisotropy_ratio_1,
            soil_depth_m: sub.soil_depth_m,
            solwpv_mode: sub.solwpv_mode,
            mofe_hourly_carry_arrays_enabled: sub.mofe_hourly_carry_arrays_enabled,
            lane_substeps: usize::try_from(sub.lane_substeps).map_err(|_| {
                SuppliedNativeConversionError::Invalid(
                    "supplied_native_v1.subsurface.lane_substeps",
                )
            })?,
            drainage_capacity_m: sub.drainage_capacity_m,
            drain_enabled: sub.drain_enabled,
            drain_depth_m: sub.drain_depth_m,
            drain_spacing_m: sub.drain_spacing_m,
            drain_diameter_m: sub.drain_diameter_m,
            layers: layers.into_iter().map(Into::into).collect(),
        });
    }
    packet.native_ground_day_input = Some(Box::new(DirectNativeGroundHourlyDayInput {
        identity: identity.clone(),
        source_id: input.run_binding.source_id.clone(),
        provider_id: input.run_binding.provider_id.clone(),
        area_id: input.run_binding.area_id.clone(),
        requests,
        rain_receipts,
        wb14: DirectNativeGroundWb14Witness {
            identity: identity.clone(),
            tile_id: day.wb14.tile_id.clone(),
            receiver_lineage: day.wb14.receiver_lineage.clone(),
            effective_conductivity: rate(day.wb14.effective_conductivity_m_s)?,
            matric_potential: depth(day.wb14.matric_potential_m)?,
            storage_capacity: depth(day.wb14.storage_capacity_m)?,
            depression_storage_capacity: depth(day.wb14.depression_storage_capacity_m)?,
        },
        root_demand: root_demand(day, identity)?,
    }));
    Ok(packet)
}

/// Retains the exact wire-level V15 source fields needed by the native daily
/// sink.  Typed Direct operands are built separately; this conversion never
/// serializes and reparses the document.
pub(crate) fn day_envelope(
    input: &SuppliedNativeGroundRunV1,
    day_index: usize,
) -> Result<SuppliedNativeDayEnvelope, SuppliedNativeConversionError> {
    validate_header(input).map_err(SuppliedNativeConversionError::Invalid)?;
    let day = input
        .days
        .get(day_index)
        .ok_or(SuppliedNativeConversionError::Invalid(
            "supplied_native_v1.day_index",
        ))?;
    validate_day(input, day, day_index)?;
    let provenance = |value: &Provenance| {
        openwepp_hillslope_orchestrator::supplied_native_contract::Provenance {
            producer_id: value.producer_id.clone(),
            source_uri: value.source_uri.clone(),
            method: value.method.clone(),
            assumptions: value.assumptions.clone(),
        }
    };
    let request = |value: &Request| SuppliedNativeEnvelopeRequest {
        interval_id: value.interval_id,
        provider_id: value.provider_id.clone(),
        area_id: value.area_id.clone(),
        start_epoch_s: value.start_epoch_s,
        duration_s: value.duration_s,
        trace: value.trace,
        forcing: SuppliedNativeEnvelopeForcing {
            boundary_temperature_k: value.forcing.boundary_temperature_k,
            specific_humidity_kg_kg: value.forcing.specific_humidity_kg_kg,
            sw_direct_vis_w_m2: value.forcing.sw_direct_vis_w_m2,
            sw_diffuse_vis_w_m2: value.forcing.sw_diffuse_vis_w_m2,
            sw_direct_nir_w_m2: value.forcing.sw_direct_nir_w_m2,
            sw_diffuse_nir_w_m2: value.forcing.sw_diffuse_nir_w_m2,
            lw_down_w_m2: value.forcing.lw_down_w_m2,
            rain_kg_m2_s: value.forcing.rain_kg_m2_s,
            ground_snow_kg_m2: value.forcing.ground_snow_kg_m2,
            terminal_packet: value.forcing.terminal_packet,
        },
        boundary: SuppliedNativeEnvelopeBoundary {
            provider_id: value.boundary.provider_id.clone(),
            area_id: value.boundary.area_id.clone(),
            pai_1: value.boundary.pai_1,
            canopy_provider_id: value.boundary.canopy_provider_id.clone(),
            pressure_pa: value.boundary.pressure_pa,
            wind_m_s: value.boundary.wind_m_s,
            reference_height_m: value.boundary.reference_height_m,
            displacement_m: value.boundary.displacement_m,
            momentum_roughness_m: value.boundary.momentum_roughness_m,
            ground_roughness_m: value.boundary.ground_roughness_m,
            vis_albedo_1: value.boundary.vis_albedo_1,
            nir_albedo_1: value.boundary.nir_albedo_1,
            emissivity_1: value.boundary.emissivity_1,
            neutral: value.boundary.neutral,
        },
        provenance: provenance(&value.provenance),
    };
    let receipt = |value: &Receipt| SuppliedNativeEnvelopeRainReceipt {
        receipt_id: value.receipt_id.clone(),
        run_id: value.run_id,
        source_id: value.source_id.clone(),
        provider_id: value.provider_id.clone(),
        tile_id: value.tile_id.clone(),
        area_id: value.area_id.clone(),
        utc_date: value.utc_date.clone(),
        day_ordinal: value.day_ordinal,
        hour_ordinal: value.hour_ordinal,
        interval_id: value.interval_id,
        start_epoch_s: value.start_epoch_s,
        end_epoch_s: value.end_epoch_s,
        phase: value.phase.clone(),
        caloric_profile: value.caloric_profile.clone(),
        rain_rate_kg_m2_s: value.rain_rate_kg_m2_s,
        mass_kg_m2: value.mass_kg_m2,
        enthalpy_j_m2: value.enthalpy_j_m2,
        temperature_k: value.temperature_k,
        receiver_lineage: value.receiver_lineage.clone(),
        provenance: provenance(&value.provenance),
    };
    SuppliedNativeDayEnvelope::try_new(
        qualified_binding(&input.run_binding),
        SuppliedNativeEnvelopeDayIdentity {
            source_id: day.identity.source_id.clone(),
            provider_id: day.identity.provider_id.clone(),
            tile_id: day.identity.tile_id.clone(),
            area_id: day.identity.area_id.clone(),
            day_ordinal: day.identity.day_ordinal,
            utc_date: day.identity.utc_date.clone(),
            start_epoch_s: day.identity.start_epoch_s,
            end_epoch_s: day.identity.end_epoch_s,
            day_interval_id: day.identity.day_interval_id,
        },
        provenance(&day.forcing_source),
        day.requests.iter().map(request).collect(),
        day.rain_receipts.iter().map(receipt).collect(),
    )
    .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.envelope"))
}

// The admitted canonical source carries integral-second custody values; retain
// its existing f64 projection at the typed Direct boundary.
#[allow(clippy::cast_precision_loss)]
fn request(value: &Request) -> Result<NativeGroundRunRequest, SuppliedNativeConversionError> {
    Ok(NativeGroundRunRequest {
        interval: NativeGroundInterval {
            interval_id: value.interval_id,
            provider_id: value.provider_id.clone(),
            area_id: value.area_id.clone(),
        },
        start_time_s: value.start_epoch_s as f64,
        duration_s: value.duration_s as f64,
        forcing: NativeGroundForcing {
            boundary_temperature: kelvin(value.forcing.boundary_temperature_k)?,
            specific_humidity_kg_kg: finite(value.forcing.specific_humidity_kg_kg)?,
            sw_direct_vis_w_m2: finite(value.forcing.sw_direct_vis_w_m2)?,
            sw_diffuse_vis_w_m2: finite(value.forcing.sw_diffuse_vis_w_m2)?,
            sw_direct_nir_w_m2: finite(value.forcing.sw_direct_nir_w_m2)?,
            sw_diffuse_nir_w_m2: finite(value.forcing.sw_diffuse_nir_w_m2)?,
            lw_down_w_m2: finite(value.forcing.lw_down_w_m2)?,
            rain_kg_m2_s: finite(value.forcing.rain_kg_m2_s)?,
            ground_snow_kg_m2: finite(value.forcing.ground_snow_kg_m2)?,
            terminal_packet: value.forcing.terminal_packet,
        },
        boundary: NativeGroundBoundary {
            provider_id: value.boundary.provider_id.clone(),
            area_id: value.boundary.area_id.clone(),
            pai: finite(value.boundary.pai_1)?,
            canopy_provider_id: value.boundary.canopy_provider_id.clone(),
            pressure_pa: finite(value.boundary.pressure_pa)?,
            wind_m_s: finite(value.boundary.wind_m_s)?,
            reference_height_m: finite(value.boundary.reference_height_m)?,
            displacement_m: finite(value.boundary.displacement_m)?,
            momentum_roughness_m: finite(value.boundary.momentum_roughness_m)?,
            ground_roughness_m: finite(value.boundary.ground_roughness_m)?,
            vis_albedo: finite(value.boundary.vis_albedo_1)?,
            nir_albedo: finite(value.boundary.nir_albedo_1)?,
            emissivity: finite(value.boundary.emissivity_1)?,
            neutral: value.boundary.neutral,
        },
        trace: value.trace,
    })
}
fn receipt(
    value: &Receipt,
) -> Result<NativeGroundHourlyRainReceipt, SuppliedNativeConversionError> {
    Ok(NativeGroundHourlyRainReceipt {
        mass: mass(value.mass_kg_m2)?,
        enthalpy: energy(value.enthalpy_j_m2)?,
        temperature: kelvin(value.temperature_k)?,
        receiver_lineage: value.receiver_lineage.clone(),
    })
}
fn layer_state(x: &Layer) -> DirectSubsurfaceLayerState {
    DirectSubsurfaceLayerState {
        theta_m: x.theta_m,
        field_capacity_m: x.field_capacity_m,
        upper_limit_m: x.upper_limit_m,
        conductivity_m_s: x.conductivity_m_s,
        depth_m: x.depth_m,
        residual_theta: x.residual_theta_1,
        frozen_depth_m: x.frozen_depth_m,
        frozen_water_m: x.frozen_water_m,
        porosity: x.porosity_1,
        field_capacity_theta: x.field_capacity_theta_1,
        coca: x.coca_1,
        lateral_conductivity_m_s: x.lateral_conductivity_m_s,
    }
}
fn root_demand(
    day: &Day,
    identity: DirectNativeGroundDayIdentity,
) -> Result<DirectNativeGroundRootDemandWitness, SuppliedNativeConversionError> {
    let d = &day.root_demand;
    Ok(DirectNativeGroundRootDemandWitness {
        identity,
        source_lineage: d.source_lineage.clone(),
        root_depth_m: depth(d.root_depth_m)?,
        lai: dimensionless(d.lai_1)?,
        management_pltol: d.management_pltol.map(dimensionless).transpose()?,
        demand: match d.demand {
            Demand::Pmet {
                eto_mm_day,
                kcb_adjusted_1,
                rawp_1,
            } => DirectNativeGroundDemandWitness::Pmet {
                eto_mm_day: SignedDailyDepthMillimeters::try_new(eto_mm_day).map_err(|_| {
                    SuppliedNativeConversionError::Invalid("supplied_native_v1.root_demand")
                })?,
                kcb_adjusted: dimensionless(kcb_adjusted_1)?,
                rawp: dimensionless(rawp_1)?,
            },
            Demand::Pt { eu_m } => DirectNativeGroundDemandWitness::Pt { eu_m: depth(eu_m)? },
        },
    })
}
fn native_identity(
    x: &DayIdentity,
    index: usize,
) -> Result<DirectNativeGroundDayIdentity, SuppliedNativeConversionError> {
    Ok(DirectNativeGroundDayIdentity {
        source_id: x.source_id.clone(),
        provider_id: x.provider_id.clone(),
        tile_id: x.tile_id.clone(),
        area_id: x.area_id.clone(),
        day_index: index,
        start: time(x.start_epoch_s)?,
        end: time(x.end_epoch_s)?,
    })
}
fn validate_day(
    input: &SuppliedNativeGroundRunV1,
    day: &Day,
    index: usize,
) -> Result<(), SuppliedNativeConversionError> {
    let id = &day.identity;
    if id.day_ordinal != index as u64
        || id.start_epoch_s.checked_add(86_400) != Some(id.end_epoch_s)
        || id.day_interval_id != index as u64 + 1
        || id.source_id != input.run_binding.source_id
        || id.provider_id != input.run_binding.provider_id
        || id.tile_id != input.run_binding.tile_id
        || id.area_id != input.run_binding.area_id
        || !same_identity(&day.wb14.identity, id)
        || !same_identity(&day.root_demand.identity, id)
    {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v1.day_identity",
        ));
    }
    let witness = &day.plant_free_day.demand_witness;
    if day.plant_free_day.utc_date != id.utc_date
        || day.plant_free_day.day_ordinal != id.day_ordinal
        || day.plant_free_day.support_start_epoch_s != id.start_epoch_s
        || day.plant_free_day.support_end_epoch_s != id.end_epoch_s
        || witness.root_depth_m.to_bits() != day.root_demand.root_depth_m.to_bits()
        || witness.lai_1.to_bits() != day.root_demand.lai_1.to_bits()
        || witness.ep_m.to_bits() != day.root_demand.ep_m.to_bits()
        || witness.transpiration_m.to_bits() != day.root_demand.transpiration_m.to_bits()
        || witness.withdrawal_m.to_bits() != day.root_demand.withdrawal_m.to_bits()
    {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v1.plant_free_witness",
        ));
    }
    if !plant_free_zero(&day.plant_free_day) {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v1.plant_free_zero",
        ));
    }
    if index == 0 {
        let sum = input
            .hydraulics
            .layers
            .iter()
            .map(|x| x.theta_m)
            .sum::<f64>();
        if sum.to_bits() != input.hydraulics.percolation.soil_water_initial_m.to_bits() {
            return Err(SuppliedNativeConversionError::Invalid(
                "supplied_native_v1.initial_hydraulics",
            ));
        }
    }
    Ok(())
}
fn plant_free_zero(day: &PlantFreeDay) -> bool {
    let state = &day.state;
    let operations = &day.operations;
    let tissues = &day.tissues;
    let demand = &day.demand_witness;
    [
        state.pai_1,
        state.lai_1,
        state.root_depth_m,
        state.root_biomass_kg_m2,
        state.live_biomass_kg_m2,
        state.standing_biomass_kg_m2,
        state.flat_biomass_kg_m2,
        state.pending_leaf_kg_m2,
        state.pending_needle_kg_m2,
        state.pending_fine_woody_kg_m2,
        state.growth_state_projection_1,
        operations.allocation_kg_m2,
        operations.gross_senescence_kg_m2,
        operations.decomposition_kg_m2,
        operations.harvest_kg_m2,
        operations.cut_kg_m2,
        operations.graze_kg_m2,
        operations.burn_kg_m2,
        operations.removal_kg_m2,
        tissues.incoming_leaf_kg_m2,
        tissues.outgoing_leaf_kg_m2,
        tissues.incoming_needle_kg_m2,
        tissues.outgoing_needle_kg_m2,
        tissues.incoming_fine_woody_kg_m2,
        tissues.outgoing_fine_woody_kg_m2,
        demand.root_depth_m,
        demand.lai_1,
        demand.ep_m,
        demand.transpiration_m,
        demand.withdrawal_m,
    ]
    .iter()
    .all(|value| *value == 0.0)
        && day.carried_ws_1.to_bits() == 1.0_f64.to_bits()
        && !operations.management_transition
        && tissues.status == "complete_zero"
}

pub(crate) fn qualified_plant_free(
    day: &PlantFreeDay,
) -> Result<
    openwepp_hillslope_orchestrator::supplied_native_contract::QualifiedPlantFreeDay,
    SuppliedNativeConversionError,
> {
    use openwepp_hillslope_orchestrator::supplied_native_contract as core;
    let binding = |x: &Binding| core::Binding {
        run_id: x.run_id,
        source_id: x.source_id.clone(),
        provider_id: x.provider_id.clone(),
        tile_id: x.tile_id.clone(),
        area_id: x.area_id.clone(),
        area_m2: x.area_m2,
        calendar: x.calendar.clone(),
        epoch_utc: x.epoch_utc.clone(),
    };
    let provenance = |x: &Provenance| core::Provenance {
        producer_id: x.producer_id.clone(),
        source_uri: x.source_uri.clone(),
        method: x.method.clone(),
        assumptions: x.assumptions.clone(),
    };
    core::QualifiedPlantFreeDay::try_new(core::PlantFreeDay {
        binding: binding(&day.binding),
        utc_date: day.utc_date.clone(),
        day_ordinal: day.day_ordinal,
        support_start_epoch_s: day.support_start_epoch_s,
        support_end_epoch_s: day.support_end_epoch_s,
        state: core::PlantState {
            pai_1: day.state.pai_1,
            lai_1: day.state.lai_1,
            root_depth_m: day.state.root_depth_m,
            root_biomass_kg_m2: day.state.root_biomass_kg_m2,
            live_biomass_kg_m2: day.state.live_biomass_kg_m2,
            standing_biomass_kg_m2: day.state.standing_biomass_kg_m2,
            flat_biomass_kg_m2: day.state.flat_biomass_kg_m2,
            pending_leaf_kg_m2: day.state.pending_leaf_kg_m2,
            pending_needle_kg_m2: day.state.pending_needle_kg_m2,
            pending_fine_woody_kg_m2: day.state.pending_fine_woody_kg_m2,
            growth_state_projection_1: day.state.growth_state_projection_1,
        },
        operations: core::PlantOperations {
            allocation_kg_m2: day.operations.allocation_kg_m2,
            gross_senescence_kg_m2: day.operations.gross_senescence_kg_m2,
            decomposition_kg_m2: day.operations.decomposition_kg_m2,
            harvest_kg_m2: day.operations.harvest_kg_m2,
            cut_kg_m2: day.operations.cut_kg_m2,
            graze_kg_m2: day.operations.graze_kg_m2,
            burn_kg_m2: day.operations.burn_kg_m2,
            removal_kg_m2: day.operations.removal_kg_m2,
            management_transition: day.operations.management_transition,
        },
        tissues: core::PlantTissues {
            incoming_leaf_kg_m2: day.tissues.incoming_leaf_kg_m2,
            outgoing_leaf_kg_m2: day.tissues.outgoing_leaf_kg_m2,
            incoming_needle_kg_m2: day.tissues.incoming_needle_kg_m2,
            outgoing_needle_kg_m2: day.tissues.outgoing_needle_kg_m2,
            incoming_fine_woody_kg_m2: day.tissues.incoming_fine_woody_kg_m2,
            outgoing_fine_woody_kg_m2: day.tissues.outgoing_fine_woody_kg_m2,
            status: day.tissues.status.clone(),
        },
        demand_witness: core::PlantDemandWitness {
            root_depth_m: day.demand_witness.root_depth_m,
            lai_1: day.demand_witness.lai_1,
            ep_m: day.demand_witness.ep_m,
            transpiration_m: day.demand_witness.transpiration_m,
            withdrawal_m: day.demand_witness.withdrawal_m,
            atmospheric_kind: day.demand_witness.atmospheric_kind.clone(),
            provenance: provenance(&day.demand_witness.provenance),
        },
        carried_ws_1: day.carried_ws_1,
        litter: core::PlantLitter {
            material_source_id: day.litter.material_source_id.clone(),
            geometry_source_id: day.litter.geometry_source_id.clone(),
            dry_capacity_source_id: day.litter.dry_capacity_source_id.clone(),
            unchanged: day.litter.unchanged,
            provenance: provenance(&day.litter.provenance),
        },
        provenance: provenance(&day.provenance),
    })
    .map_err(|error| SuppliedNativeConversionError::Invalid(error.field()))
}
fn same_identity(left: &DayIdentity, right: &DayIdentity) -> bool {
    left.source_id == right.source_id
        && left.provider_id == right.provider_id
        && left.tile_id == right.tile_id
        && left.area_id == right.area_id
        && left.day_ordinal == right.day_ordinal
        && left.utc_date == right.utc_date
        && left.start_epoch_s == right.start_epoch_s
        && left.end_epoch_s == right.end_epoch_s
        && left.day_interval_id == right.day_interval_id
}
fn finite(x: f64) -> Result<f64, SuppliedNativeConversionError> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v1.nonfinite",
        ))
    }
}
fn mass(x: f64) -> Result<AreaMass, SuppliedNativeConversionError> {
    AreaMass::try_new(x)
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.mass"))
}
fn energy(x: f64) -> Result<AreaEnergy, SuppliedNativeConversionError> {
    AreaEnergy::try_new(x)
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.energy"))
}
fn kelvin(x: f64) -> Result<TemperatureKelvin, SuppliedNativeConversionError> {
    TemperatureKelvin::try_new(x)
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.temperature"))
}
fn depth(x: f64) -> Result<WaterDepthMeters, SuppliedNativeConversionError> {
    WaterDepthMeters::try_new(x)
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.depth"))
}
fn rate(x: f64) -> Result<LinearRateMetersPerSecond, SuppliedNativeConversionError> {
    LinearRateMetersPerSecond::try_new(x)
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.rate"))
}
fn dimensionless(x: f64) -> Result<FiniteDimensionless, SuppliedNativeConversionError> {
    FiniteDimensionless::try_new(x)
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.dimensionless"))
}
#[allow(clippy::cast_precision_loss)]
fn time(x: u64) -> Result<ElapsedTimeSeconds, SuppliedNativeConversionError> {
    ElapsedTimeSeconds::try_new(x as f64)
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.time"))
}
fn calendar(text: &str) -> Result<DirectPublicationCalendarDay, SuppliedNativeConversionError> {
    let mut p = text.split('-');
    let year = p.next().and_then(|x| x.parse::<i32>().ok()).ok_or(
        SuppliedNativeConversionError::Invalid("supplied_native_v1.utc_date"),
    )?;
    let month = p.next().and_then(|x| x.parse::<u8>().ok()).ok_or(
        SuppliedNativeConversionError::Invalid("supplied_native_v1.utc_date"),
    )?;
    let day = p.next().and_then(|x| x.parse::<u8>().ok()).ok_or(
        SuppliedNativeConversionError::Invalid("supplied_native_v1.utc_date"),
    )?;
    if p.next().is_some() || month == 0 || month > 12 {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v1.utc_date",
        ));
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = [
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
    let limit = u8::try_from(days[usize::from(month - 1)])
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.utc_date"))?;
    if day == 0 || day > limit {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v1.utc_date",
        ));
    }
    let julian = days[..usize::from(month - 1)].iter().sum::<u16>() + u16::from(day);
    Ok(DirectPublicationCalendarDay {
        year,
        julian_day: julian,
        month: i8::try_from(month)
            .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.utc_date"))?,
        day_of_month: i8::try_from(day)
            .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.utc_date"))?,
        water_year: i16::try_from(if month >= 10 { year + 1 } else { year })
            .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v1.utc_date"))?,
    })
}

pub(crate) fn initial_frame(
    input: &SuppliedNativeGroundRunV1,
) -> Result<DirectRunFrame, SuppliedNativeConversionError> {
    let column = initial_column(input)?;
    let mut lane = DirectLaneConstructorInputs::from_topology(0, 1, input.days.len())
        .map_err(SuppliedNativeConversionError::Direct)?;
    lane.area_m2 = input.run_binding.area_m2;
    lane.subsurface_layers = input
        .hydraulics
        .layers
        .iter()
        .map(|x| DirectSubsurfaceLayerState {
            theta_m: x.theta_m,
            field_capacity_m: x.field_capacity_m,
            upper_limit_m: x.upper_limit_m,
            conductivity_m_s: x.conductivity_m_s,
            depth_m: x.depth_m,
            residual_theta: x.residual_theta_1,
            frozen_depth_m: x.frozen_depth_m,
            frozen_water_m: x.frozen_water_m,
            porosity: x.porosity_1,
            field_capacity_theta: x.field_capacity_theta_1,
            coca: x.coca_1,
            lateral_conductivity_m_s: x.lateral_conductivity_m_s,
        })
        .collect();
    lane.water.soil_water_m = input.hydraulics.layers.iter().map(|x| x.theta_m).sum();
    let identity = DirectRunIdentity::new(input.run_binding.run_id, 1, 1, input.days.len())
        .map_err(SuppliedNativeConversionError::Direct)?;
    let proof = qualified_plant_free(&input.days[0].plant_free_day)?;
    DirectRunFrame::from_typed_inputs_with_supplied_native(
        DirectRunConstructorInputs::new(identity, vec![lane]),
        vec![Some(Box::new(column))],
        &proof,
    )
    .map_err(SuppliedNativeConversionError::Direct)
}

fn qualified_binding(
    value: &Binding,
) -> openwepp_hillslope_orchestrator::supplied_native_contract::Binding {
    openwepp_hillslope_orchestrator::supplied_native_contract::Binding {
        run_id: value.run_id,
        source_id: value.source_id.clone(),
        provider_id: value.provider_id.clone(),
        tile_id: value.tile_id.clone(),
        area_id: value.area_id.clone(),
        area_m2: value.area_m2,
        calendar: value.calendar.clone(),
        epoch_utc: value.epoch_utc.clone(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SuppliedNativeGroundRunV1 {
    pub schema: String,
    pub version: u32,
    pub run_binding: Binding,
    pub lane: Lane,
    pub initial: Initial,
    pub hydraulics: Hydraulics,
    pub plant_free: PlantFree,
    pub days: Vec<Day>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SuppliedNativeGroundRunV2 {
    pub schema: String,
    pub version: u32,
    pub run_binding: Binding,
    pub lane: Lane,
    pub initial: Initial,
    pub hydraulics: Hydraulics,
    pub plant_free: PlantFree,
    pub cold_support: ColdSnowRawSupportV1,
    pub days: Vec<DayV2>,
}

/// Lossless mechanical projection of the common V2 wire into the retained V1
/// admission surfaces.  This is deliberately a move, not JSON
/// serialization/reparsing: V2 shares every non-cold source operand with V1,
/// while the cold envelope remains separately typed for the actual owner.
pub(crate) struct SuppliedNativeV2Projection {
    pub(crate) common: SuppliedNativeGroundRunV1,
    pub(crate) cold_support: ColdSnowRawSupportV1,
    pub(crate) cold_days: Vec<ColdSnowDayV1>,
}

impl SuppliedNativeGroundRunV2 {
    pub(crate) fn into_v1_projection(self) -> SuppliedNativeV2Projection {
        let Self {
            schema: _,
            version: _,
            run_binding,
            lane,
            initial,
            hydraulics,
            plant_free,
            cold_support,
            days,
        } = self;
        let (days, cold_days) = days
            .into_iter()
            .map(|day| {
                let DayV2 {
                    identity,
                    forcing_source,
                    requests,
                    rain_receipts,
                    wb14,
                    root_demand,
                    plant_free_day,
                    cold_snow,
                } = day;
                (
                    Day {
                        identity,
                        forcing_source,
                        requests,
                        rain_receipts,
                        wb14,
                        root_demand,
                        plant_free_day,
                    },
                    cold_snow,
                )
            })
            .unzip();
        SuppliedNativeV2Projection {
            common: SuppliedNativeGroundRunV1 {
                schema: "openwepp.supplied-native-ground".into(),
                version: 1,
                run_binding,
                lane,
                initial,
                hydraulics,
                plant_free,
                days,
            },
            cold_support,
            cold_days,
        }
    }
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Binding {
    pub run_id: u64,
    pub source_id: String,
    pub provider_id: String,
    pub tile_id: String,
    pub area_id: String,
    pub area_m2: f64,
    pub calendar: String,
    pub epoch_utc: String,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Lane {
    pub lane_id: u32,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Provenance {
    pub producer_id: String,
    pub source_uri: String,
    pub method: String,
    pub assumptions: Vec<String>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NativeParameters {
    pub litter_depth_m: f64,
    pub litter_dry_density_kg_m3: f64,
    pub litter_specific_heat_j_kg_k: f64,
    pub soil_depth_m: Vec<f64>,
    pub soil_porosity: Vec<f64>,
    pub soil_solid_heat_capacity_j_m3_k: Vec<f64>,
    pub soil_suction_m: Vec<f64>,
    pub soil_b: Vec<f64>,
    pub soil_solid_k_w_m_k: Vec<f64>,
    pub soil_dry_k_w_m_k: Vec<f64>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Seed {
    pub litter_total_water_kg_m2: f64,
    pub litter_temperature_k: f64,
    pub litter_liquid_fraction_at_freezing: Option<f64>,
    pub soil_total_water_kg_m2: Vec<f64>,
    pub soil_temperature_k: Vec<f64>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Initial {
    pub binding: Binding,
    pub native_parameters: NativeParameters,
    pub mass_temperature_seed: Seed,
    pub provenance: Provenance,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Layer {
    pub depth_m: f64,
    pub porosity_1: f64,
    pub residual_theta_1: f64,
    pub field_capacity_m: f64,
    pub upper_limit_m: f64,
    pub conductivity_m_s: f64,
    pub field_capacity_theta_1: f64,
    pub coca_1: f64,
    pub lateral_conductivity_m_s: f64,
    pub theta_m: f64,
    pub frozen_depth_m: f64,
    pub frozen_water_m: f64,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Percolation {
    pub water_balance_cadence: String,
    pub soil_water_initial_m: f64,
    pub reconcile_legacy_soil_water_from_layers: bool,
    pub same_pass_infiltration_m: f64,
    pub same_pass_infiltration_lineage: bool,
    pub tillage_depth_m: f64,
    pub lane_substeps: u32,
    pub restrictive_layer_enabled: bool,
    pub restrictive_layer_conductivity_m_s: f64,
    pub restrictive_layer_thickness_m: f64,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Subsurface {
    pub avg_slope_1: f64,
    pub slope_length_m: f64,
    pub lateral_anisotropy_ratio_1: f64,
    pub soil_depth_m: f64,
    pub solwpv_mode: i32,
    pub mofe_hourly_carry_arrays_enabled: bool,
    pub lane_substeps: u32,
    pub drainage_capacity_m: f64,
    pub drain_enabled: bool,
    pub drain_depth_m: f64,
    pub drain_spacing_m: f64,
    pub drain_diameter_m: f64,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Hydraulics {
    pub percolation: Percolation,
    pub subsurface: Subsurface,
    pub layers: Vec<Layer>,
    pub provenance: Provenance,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DayIdentity {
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
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Forcing {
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
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Boundary {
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
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    pub interval_id: u64,
    pub provider_id: String,
    pub area_id: String,
    pub start_epoch_s: u64,
    pub duration_s: u64,
    pub trace: bool,
    pub forcing: Forcing,
    pub boundary: Boundary,
    pub provenance: Provenance,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
// These names are the versioned supplied-native wire schema.
#[allow(clippy::struct_field_names)]
pub(crate) struct Receipt {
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
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Wb14 {
    pub identity: DayIdentity,
    pub tile_id: String,
    pub receiver_lineage: String,
    pub effective_conductivity_m_s: f64,
    pub matric_potential_m: f64,
    pub storage_capacity_m: f64,
    pub depression_storage_capacity_m: f64,
    pub provenance: Provenance,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RootDemand {
    pub identity: DayIdentity,
    pub source_lineage: String,
    pub root_depth_m: f64,
    pub lai_1: f64,
    pub management_pltol: Option<f64>,
    pub demand: Demand,
    pub ep_m: f64,
    pub transpiration_m: f64,
    pub withdrawal_m: f64,
    pub provenance: Provenance,
}
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Demand {
    Pmet {
        eto_mm_day: f64,
        kcb_adjusted_1: f64,
        rawp_1: f64,
    },
    Pt {
        eu_m: f64,
    },
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
// This name is the versioned supplied-native wire schema.
#[allow(clippy::struct_field_names)]
pub(crate) struct Day {
    pub identity: DayIdentity,
    pub forcing_source: Provenance,
    pub requests: Vec<Request>,
    pub rain_receipts: Vec<Receipt>,
    pub wb14: Wb14,
    pub root_demand: RootDemand,
    pub plant_free_day: PlantFreeDay,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DayV2 {
    pub identity: DayIdentity,
    pub forcing_source: Provenance,
    pub requests: Vec<Request>,
    pub rain_receipts: Vec<Receipt>,
    pub wb14: Wb14,
    pub root_demand: RootDemand,
    pub plant_free_day: PlantFreeDay,
    pub cold_snow: ColdSnowDayV1,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlantFree {
    pub initial: PlantFreeDay,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlantFreeDay {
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
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlantState {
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
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlantOperations {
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
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlantTissues {
    pub incoming_leaf_kg_m2: f64,
    pub outgoing_leaf_kg_m2: f64,
    pub incoming_needle_kg_m2: f64,
    pub outgoing_needle_kg_m2: f64,
    pub incoming_fine_woody_kg_m2: f64,
    pub outgoing_fine_woody_kg_m2: f64,
    pub status: String,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlantDemandWitness {
    pub root_depth_m: f64,
    pub lai_1: f64,
    pub ep_m: f64,
    pub transpiration_m: f64,
    pub withdrawal_m: f64,
    pub atmospheric_kind: String,
    pub provenance: Provenance,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlantLitter {
    pub material_source_id: String,
    pub geometry_source_id: String,
    pub dry_capacity_source_id: String,
    pub unchanged: bool,
    pub provenance: Provenance,
}

pub(crate) fn decode(bytes: &[u8]) -> Result<SuppliedNativeGroundRunV1, serde_json::Error> {
    serde_json::from_slice(bytes)
}

pub(crate) fn decode_v2(bytes: &[u8]) -> Result<SuppliedNativeGroundRunV2, serde_json::Error> {
    serde_json::from_slice(bytes)
}

pub(crate) fn validate_v2_header(input: &SuppliedNativeGroundRunV2) -> Result<(), &'static str> {
    if input.schema != "openwepp.supplied-native-ground"
        || input.version != 2
        || input.lane.lane_id != 0
        || input.days.is_empty()
        || input.hydraulics.layers.len() != 10
        || input.plant_free.initial.binding.run_id != input.run_binding.run_id
        || input.initial.native_parameters.soil_depth_m.len() != 10
        || input
            .initial
            .mass_temperature_seed
            .soil_total_water_kg_m2
            .len()
            != 10
        || input.initial.mass_temperature_seed.soil_temperature_k.len() != 10
    {
        return Err("supplied_native_v2.preflight");
    }
    Ok(())
}

pub(crate) fn validate_v2_required_nullable_presence(bytes: &[u8]) -> Result<(), &'static str> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| "supplied_native_v2.schema")?;
    for day in value
        .get("days")
        .and_then(serde_json::Value::as_array)
        .ok_or("supplied_native_v2.cold_day")?
    {
        for clock in day
            .get("cold_snow")
            .and_then(|value| value.get("clocks"))
            .and_then(serde_json::Value::as_array)
            .ok_or("supplied_native_v2.cold_day")?
        {
            if clock.get("right_endpoint_dry_snow").is_none() {
                return Err("supplied_native_v2.required_nullable");
            }
        }
    }
    Ok(())
}

/// `Option` is needed to carry explicit JSON null, but serde otherwise also
/// accepts a missing key. These contract-nullable fields must be present.
pub(crate) fn validate_required_nullable_presence(bytes: &[u8]) -> Result<(), &'static str> {
    let root: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| "supplied_native_v1.schema")?;
    let top = json_object(&root)?;
    let seed = json_object(top.get("initial").ok_or("supplied_native_v1.schema")?)?
        .get("mass_temperature_seed")
        .ok_or("supplied_native_v1.schema")?;
    if !json_object(seed)?.contains_key("litter_liquid_fraction_at_freezing") {
        return Err("supplied_native_v1.seed.litter_liquid_fraction_at_freezing");
    }
    for day in json_object(&root)?
        .get("days")
        .and_then(serde_json::Value::as_array)
        .ok_or("supplied_native_v1.schema")?
    {
        let day = json_object(day)?;
        if !json_object(day.get("root_demand").ok_or("supplied_native_v1.schema")?)?
            .contains_key("management_pltol")
        {
            return Err("supplied_native_v1.root_demand.management_pltol");
        }
        for request in day
            .get("requests")
            .and_then(serde_json::Value::as_array)
            .ok_or("supplied_native_v1.schema")?
        {
            if !json_object(request)?
                .get("boundary")
                .and_then(serde_json::Value::as_object)
                .ok_or("supplied_native_v1.schema")?
                .contains_key("canopy_provider_id")
            {
                return Err("supplied_native_v1.boundary.canopy_provider_id");
            }
        }
    }
    Ok(())
}
fn json_object(
    value: &serde_json::Value,
) -> Result<&serde_json::Map<String, serde_json::Value>, &'static str> {
    value.as_object().ok_or("supplied_native_v1.schema")
}

/// Structural predicates that must hold before a DTO can be projected into a
/// Direct owner.  Cross-day and numerical projection checks remain at that
/// projection boundary, where typed units are available.
// Keep the source-admission predicate order co-located and fail-closed.
#[allow(clippy::too_many_lines)]
pub(crate) fn validate_header(input: &SuppliedNativeGroundRunV1) -> Result<(), &'static str> {
    let valid_text =
        |text: &str| !text.is_empty() && text.is_ascii() && text.chars().all(|c| !c.is_control());
    if input.schema != "openwepp.supplied-native-ground" || input.version != 1 {
        return Err("supplied_native_v1.schema");
    }
    if input.lane.lane_id != 0 {
        return Err("supplied_native_v1.lane_topology");
    }
    if input.days.is_empty()
        || input.run_binding.area_m2 <= 0.0
        || !input.run_binding.area_m2.is_finite()
    {
        return Err("supplied_native_v1.binding");
    }
    if !valid_text(&input.run_binding.source_id)
        || !valid_text(&input.run_binding.provider_id)
        || !valid_text(&input.run_binding.tile_id)
        || !valid_text(&input.run_binding.area_id)
    {
        return Err("supplied_native_v1.binding");
    }
    if input.run_binding.calendar != "proleptic_gregorian_utc"
        || !input.run_binding.epoch_utc.ends_with("T00:00:00Z")
    {
        return Err("supplied_native_v1.clock");
    }
    let initial = &input.initial.binding;
    let run = &input.run_binding;
    if initial.run_id != run.run_id
        || initial.source_id != run.source_id
        || initial.provider_id != run.provider_id
        || initial.tile_id != run.tile_id
        || initial.area_id != run.area_id
        || initial.area_m2.to_bits() != run.area_m2.to_bits()
        || initial.calendar != run.calendar
        || initial.epoch_utc != run.epoch_utc
    {
        return Err("supplied_native_v1.binding");
    }
    if input.initial.native_parameters.soil_depth_m.is_empty()
        || input.initial.native_parameters.soil_depth_m.len()
            != input
                .initial
                .mass_temperature_seed
                .soil_total_water_kg_m2
                .len()
        || input.initial.native_parameters.soil_depth_m.len()
            != input.initial.mass_temperature_seed.soil_temperature_k.len()
        || input.initial.native_parameters.soil_depth_m.len() != input.hydraulics.layers.len()
        || input.initial.native_parameters.soil_depth_m.len()
            != input.initial.native_parameters.soil_porosity.len()
        || input.initial.native_parameters.soil_depth_m.len()
            != input
                .initial
                .native_parameters
                .soil_solid_heat_capacity_j_m3_k
                .len()
        || input.initial.native_parameters.soil_depth_m.len()
            != input.initial.native_parameters.soil_suction_m.len()
        || input.initial.native_parameters.soil_depth_m.len()
            != input.initial.native_parameters.soil_b.len()
        || input.initial.native_parameters.soil_depth_m.len()
            != input.initial.native_parameters.soil_solid_k_w_m_k.len()
        || input.initial.native_parameters.soil_depth_m.len()
            != input.initial.native_parameters.soil_dry_k_w_m_k.len()
    {
        return Err("supplied_native_v1.grid");
    }
    let mut receipt_ids = std::collections::BTreeSet::new();
    let mut receipt_intervals = std::collections::BTreeSet::new();
    for (index, day) in input.days.iter().enumerate() {
        let expected = u64::try_from(index).map_err(|_| "supplied_native_v1.interval_overflow")?;
        if day.identity.day_ordinal != expected
            || day.requests.len() != 24
            || day.rain_receipts.len() != 24
        {
            return Err("supplied_native_v1.chronology");
        }
        for (hour, request) in day.requests.iter().enumerate() {
            let hour = u64::try_from(hour).map_err(|_| "supplied_native_v1.interval_overflow")?;
            if request.duration_s != 3600
                || request.interval_id
                    != expected
                        .checked_mul(24)
                        .and_then(|v| v.checked_add(hour))
                        .and_then(|v| v.checked_add(1))
                        .ok_or("supplied_native_v1.interval_overflow")?
            {
                return Err("supplied_native_v1.request_identity");
            }
        }
        for receipt in &day.rain_receipts {
            if !receipt_ids.insert(&receipt.receipt_id)
                || !receipt_intervals.insert(receipt.interval_id)
                || !valid_text(&receipt.receipt_id)
                || receipt.run_id != run.run_id
                || receipt.source_id != run.source_id
                || receipt.provider_id != run.provider_id
                || receipt.tile_id != run.tile_id
                || receipt.area_id != run.area_id
                || receipt.utc_date != day.identity.utc_date
                || receipt.day_ordinal != day.identity.day_ordinal
            {
                return Err("supplied_native_v1.receipt_identity");
            }
        }
    }
    Ok(())
}

pub(crate) fn validate_warm_bare_semantics(
    input: &SuppliedNativeGroundRunV1,
) -> Result<(), &'static str> {
    validate_header(input)?;
    validate_complete_semantics(input)?;
    let p = &input.initial.native_parameters;
    let s = &input.initial.mass_temperature_seed;
    for i in 0..p.soil_depth_m.len() {
        let layer = &input.hydraulics.layers[i];
        if !p.soil_depth_m[i].is_finite()
            || p.soil_depth_m[i] <= 0.0
            || s.soil_total_water_kg_m2[i] < 0.0
        {
            return Err("supplied_native_v1.initial_state");
        }
        if layer.depth_m.to_bits() != p.soil_depth_m[i].to_bits()
            || layer.upper_limit_m.to_bits()
                != (layer.porosity_1 * layer.depth_m - layer.residual_theta_1 * layer.depth_m)
                    .to_bits()
            || layer.theta_m.to_bits()
                != (s.soil_total_water_kg_m2[i] / 1000.0 - layer.residual_theta_1 * layer.depth_m)
                    .to_bits()
            || layer.frozen_depth_m != 0.0
            || layer.frozen_water_m != 0.0
        {
            return Err("supplied_native_v1.grid_hydraulic");
        }
    }
    for day in &input.days {
        for (request, receipt) in day.requests.iter().zip(&day.rain_receipts) {
            let f = &request.forcing;
            let expected_mass = receipt.rain_rate_kg_m2_s * 3600.0;
            if !(250.0..=320.0).contains(&f.boundary_temperature_k)
                || !(0.0..1.0).contains(&f.specific_humidity_kg_kg)
                || f.rain_kg_m2_s != 0.0
                || f.ground_snow_kg_m2 != 0.0
                || f.terminal_packet
                || receipt.mass_kg_m2.to_bits() != expected_mass.to_bits()
                || receipt.interval_id != request.interval_id
            {
                return Err("supplied_native_v1.rain_consistency");
            }
        }
    }
    Ok(())
}

/// Invokes the core's single caloric receipt validator for every source day
/// before any owner/frame can exist. The exact source rate-to-mass relation is
/// intentionally checked separately by `validate_warm_bare_semantics`.
pub(crate) fn validate_canonical_receipts(
    input: &SuppliedNativeGroundRunV1,
) -> Result<(), SuppliedNativeConversionError> {
    for day in &input.days {
        for receipt_value in &day.rain_receipts {
            receipt(receipt_value)?
                .validate_for_duration(3600.0)
                .map_err(SuppliedNativeConversionError::Native)?;
        }
    }
    Ok(())
}

pub(crate) fn validate_canonical_requests(
    input: &SuppliedNativeGroundRunV1,
) -> Result<(), SuppliedNativeConversionError> {
    for day in &input.days {
        for value in &day.requests {
            let typed = request(value)?;
            openwepp_hillslope_orchestrator::validate_boundary_forcing_domain(
                &typed.boundary,
                &typed.forcing,
            )
            .map_err(SuppliedNativeConversionError::Native)?;
        }
    }
    Ok(())
}

fn valid_text(text: &str) -> bool {
    !text.is_empty() && text.is_ascii() && text.chars().all(|c| !c.is_control())
}
fn valid_provenance(value: &Provenance) -> bool {
    valid_text(&value.producer_id)
        && !value.source_uri.is_empty()
        && value.source_uri.chars().eq(value.source_uri.nfc())
        && !value.method.is_empty()
        && value.method.chars().eq(value.method.nfc())
        && !value.assumptions.is_empty()
        && value
            .assumptions
            .iter()
            .all(|x| !x.is_empty() && x.chars().eq(x.nfc()))
}
fn same_binding(left: &Binding, right: &Binding) -> bool {
    left.run_id == right.run_id
        && left.source_id == right.source_id
        && left.provider_id == right.provider_id
        && left.tile_id == right.tile_id
        && left.area_id == right.area_id
        && left.area_m2.to_bits() == right.area_m2.to_bits()
        && left.calendar == right.calendar
        && left.epoch_utc == right.epoch_utc
}
fn strict_date(value: &str) -> bool {
    if value.len() != 10
        || !value.is_ascii()
        || !value[0..4].bytes().all(|x| x.is_ascii_digit())
        || !value[5..7].bytes().all(|x| x.is_ascii_digit())
        || !value[8..10].bytes().all(|x| x.is_ascii_digit())
        || &value[4..5] != "-"
        || &value[7..8] != "-"
    {
        return false;
    }
    calendar(value).is_ok()
}
fn next_date(value: &str) -> Option<String> {
    if !strict_date(value) {
        return None;
    }
    let year = value[0..4].parse::<i32>().ok()?;
    let month = value[5..7].parse::<u8>().ok()?;
    let day = value[8..10].parse::<u8>().ok()?;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let max = [
        31,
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
    ][usize::from(month - 1)];
    if day < max {
        Some(format!("{year:04}-{month:02}-{:02}", day + 1))
    } else if month < 12 {
        Some(format!("{year:04}-{:02}-01", month + 1))
    } else {
        Some(format!("{:04}-01-01", year.checked_add(1)?))
    }
}
fn all_finite(values: impl IntoIterator<Item = f64>) -> bool {
    values.into_iter().all(f64::is_finite)
}

/// Full V1 semantic preflight. This executes before a frame/owner exists so an
/// invalid later day cannot publish an earlier day.
// Complete admission deliberately retains ordered, field-specific guards.
#[allow(clippy::nonminimal_bool, clippy::too_many_lines)]
fn validate_complete_semantics(input: &SuppliedNativeGroundRunV1) -> Result<(), &'static str> {
    let run = &input.run_binding;
    if run.epoch_utc.len() != 20
        || !run.epoch_utc.ends_with("T00:00:00Z")
        || !strict_date(&run.epoch_utc[..10])
    {
        return Err("supplied_native_v1.clock");
    }
    if !valid_provenance(&input.initial.provenance)
        || !valid_provenance(&input.hydraulics.provenance)
    {
        return Err("supplied_native_v1.provenance");
    }
    let p = &input.initial.native_parameters;
    let seed = &input.initial.mass_temperature_seed;
    if !all_finite([
        p.litter_depth_m,
        p.litter_dry_density_kg_m3,
        p.litter_specific_heat_j_kg_k,
        seed.litter_total_water_kg_m2,
        seed.litter_temperature_k,
    ]) || p.litter_depth_m <= 0.0
        || p.litter_dry_density_kg_m3 <= 0.0
        || p.litter_specific_heat_j_kg_k <= 0.0
        || seed.litter_total_water_kg_m2 < 0.0
        || !all_finite(
            p.soil_depth_m
                .iter()
                .copied()
                .chain(p.soil_porosity.iter().copied())
                .chain(p.soil_solid_heat_capacity_j_m3_k.iter().copied())
                .chain(p.soil_suction_m.iter().copied())
                .chain(p.soil_b.iter().copied())
                .chain(p.soil_solid_k_w_m_k.iter().copied())
                .chain(p.soil_dry_k_w_m_k.iter().copied())
                .chain(seed.soil_total_water_kg_m2.iter().copied())
                .chain(seed.soil_temperature_k.iter().copied()),
        )
        || p.soil_depth_m.iter().any(|x| *x <= 0.0)
        || p.soil_porosity.iter().any(|x| !(0.0 < *x && *x < 1.0))
        || p.soil_solid_heat_capacity_j_m3_k.iter().any(|x| *x <= 0.0)
        || p.soil_suction_m.iter().any(|x| *x <= 0.0)
        || p.soil_b.iter().any(|x| *x <= 0.0)
        || p.soil_solid_k_w_m_k.iter().any(|x| *x <= 0.0)
        || p.soil_dry_k_w_m_k.iter().any(|x| *x <= 0.0)
        || seed.soil_total_water_kg_m2.iter().any(|x| *x < 0.0)
        || (seed.litter_temperature_k.to_bits() == 273.15_f64.to_bits())
            != seed.litter_liquid_fraction_at_freezing.is_some()
        || seed
            .litter_liquid_fraction_at_freezing
            .is_some_and(|x| !x.is_finite() || !(0.0..=1.0).contains(&x))
    {
        return Err("supplied_native_v1.initial_state");
    }
    let h = &input.hydraulics;
    if h.percolation.water_balance_cadence != "hourly"
        || h.percolation.lane_substeps != 24
        || h.subsurface.lane_substeps != 24
        || h.subsurface.soil_depth_m.to_bits() != p.soil_depth_m.iter().sum::<f64>().to_bits()
        || !all_finite([
            h.percolation.soil_water_initial_m,
            h.percolation.same_pass_infiltration_m,
            h.percolation.tillage_depth_m,
            h.percolation.restrictive_layer_conductivity_m_s,
            h.percolation.restrictive_layer_thickness_m,
            h.subsurface.avg_slope_1,
            h.subsurface.slope_length_m,
            h.subsurface.lateral_anisotropy_ratio_1,
            h.subsurface.soil_depth_m,
            h.subsurface.drainage_capacity_m,
            h.subsurface.drain_depth_m,
            h.subsurface.drain_spacing_m,
            h.subsurface.drain_diameter_m,
        ])
        || h.percolation.soil_water_initial_m < 0.0
        || h.percolation.same_pass_infiltration_m < 0.0
        || h.percolation.tillage_depth_m < 0.0
        || h.percolation.restrictive_layer_conductivity_m_s < 0.0
        || h.percolation.restrictive_layer_thickness_m < 0.0
        || (h.percolation.restrictive_layer_enabled
            && h.percolation.restrictive_layer_thickness_m <= 1e-12)
        || h.subsurface.avg_slope_1 < 0.0
        || h.subsurface.slope_length_m <= 1e-12
        || h.subsurface.lateral_anisotropy_ratio_1 <= 1e-12
        || h.subsurface.soil_depth_m <= 1e-12
        || h.subsurface.solwpv_mode < 0
        || h.subsurface.drainage_capacity_m < 0.0
        || h.subsurface.drain_depth_m <= 1e-12
        || h.subsurface.drain_spacing_m <= 1e-12
        || h.subsurface.drain_diameter_m <= 1e-12
    {
        return Err("supplied_native_v1.grid_hydraulic");
    }
    for (i, layer) in h.layers.iter().enumerate() {
        if !all_finite([
            layer.depth_m,
            layer.porosity_1,
            layer.residual_theta_1,
            layer.field_capacity_m,
            layer.upper_limit_m,
            layer.conductivity_m_s,
            layer.field_capacity_theta_1,
            layer.coca_1,
            layer.lateral_conductivity_m_s,
            layer.theta_m,
            layer.frozen_depth_m,
            layer.frozen_water_m,
        ]) || layer.depth_m <= 1e-12
            || !(1e-12 < layer.porosity_1 && layer.porosity_1 < 1.0)
            || !(0.0..1.0).contains(&layer.residual_theta_1)
            || layer.field_capacity_m < 0.0
            || layer.upper_limit_m <= 1e-12
            || layer.conductivity_m_s <= 1e-12
            || !(1e-12 < layer.field_capacity_theta_1 && layer.field_capacity_theta_1 <= 1.0)
            || !(1e-12 < layer.coca_1 && layer.coca_1 <= 1.0)
            || layer.lateral_conductivity_m_s <= 1e-12
            || layer.theta_m < 0.0
            || layer.porosity_1.to_bits() != p.soil_porosity[i].to_bits()
            || layer.field_capacity_m.to_bits()
                != ((layer.field_capacity_theta_1 - layer.residual_theta_1) * layer.depth_m)
                    .to_bits()
        {
            return Err("supplied_native_v1.grid_hydraulic");
        }
    }
    if !same_binding(&input.plant_free.initial.binding, run)
        || !plant_free_zero(&input.plant_free.initial)
        || !valid_provenance(&input.plant_free.initial.provenance)
        || !valid_provenance(&input.plant_free.initial.demand_witness.provenance)
        || !valid_provenance(&input.plant_free.initial.litter.provenance)
        || !input.plant_free.initial.litter.unchanged
        || !valid_text(&input.plant_free.initial.litter.material_source_id)
        || !valid_text(&input.plant_free.initial.litter.geometry_source_id)
        || !valid_text(&input.plant_free.initial.litter.dry_capacity_source_id)
    {
        return Err("supplied_native_v1.plant_free");
    }
    if qualified_plant_free(&input.plant_free.initial).is_err() {
        return Err("supplied_native_v1.plant_free");
    }
    let first_day = input.days.first().ok_or("supplied_native_v1.chronology")?;
    let initial_plant = &input.plant_free.initial;
    let day_zero_plant = &first_day.plant_free_day;
    if initial_plant.utc_date != first_day.identity.utc_date
        || initial_plant.day_ordinal != first_day.identity.day_ordinal
        || initial_plant.support_start_epoch_s != first_day.identity.start_epoch_s
        || initial_plant.support_end_epoch_s != first_day.identity.end_epoch_s
        || initial_plant.litter.material_source_id != day_zero_plant.litter.material_source_id
        || initial_plant.litter.geometry_source_id != day_zero_plant.litter.geometry_source_id
        || initial_plant.litter.dry_capacity_source_id
            != day_zero_plant.litter.dry_capacity_source_id
    {
        return Err("supplied_native_v1.plant_free");
    }
    let mut expected_date = run.epoch_utc[..10].to_owned();
    for (d, day) in input.days.iter().enumerate() {
        let d = u64::try_from(d).map_err(|_| "supplied_native_v1.interval_overflow")?;
        let start = d
            .checked_mul(86_400)
            .ok_or("supplied_native_v1.interval_overflow")?;
        let end = start
            .checked_add(86_400)
            .ok_or("supplied_native_v1.interval_overflow")?;
        if day.identity.utc_date != expected_date
            || !strict_date(&day.identity.utc_date)
            || day.identity.start_epoch_s != start
            || day.identity.end_epoch_s != end
            || day.identity.day_interval_id
                != d.checked_add(1)
                    .ok_or("supplied_native_v1.interval_overflow")?
            || !valid_provenance(&day.forcing_source)
        {
            return Err("supplied_native_v1.chronology");
        }
        if !same_binding(&day.plant_free_day.binding, run)
            || !plant_free_zero(&day.plant_free_day)
            || !valid_provenance(&day.plant_free_day.provenance)
            || !valid_provenance(&day.plant_free_day.demand_witness.provenance)
            || !valid_provenance(&day.plant_free_day.litter.provenance)
            || !day.plant_free_day.litter.unchanged
            || !valid_text(&day.plant_free_day.litter.material_source_id)
            || !valid_text(&day.plant_free_day.litter.geometry_source_id)
            || !valid_text(&day.plant_free_day.litter.dry_capacity_source_id)
        {
            return Err("supplied_native_v1.plant_free");
        }
        if day.identity.source_id != run.source_id
            || day.identity.provider_id != run.provider_id
            || day.identity.tile_id != run.tile_id
            || day.identity.area_id != run.area_id
            || !same_identity(&day.wb14.identity, &day.identity)
            || day.wb14.tile_id != run.tile_id
            || !valid_text(&day.wb14.receiver_lineage)
            || !valid_provenance(&day.wb14.provenance)
            || !all_finite([
                day.wb14.effective_conductivity_m_s,
                day.wb14.matric_potential_m,
                day.wb14.storage_capacity_m,
                day.wb14.depression_storage_capacity_m,
            ])
            || day.wb14.effective_conductivity_m_s < 0.0
            || day.wb14.matric_potential_m < 0.0
            || day.wb14.storage_capacity_m < 0.0
            || day.wb14.depression_storage_capacity_m < 0.0
        {
            return Err("supplied_native_v1.grid_hydraulic");
        }
        if !same_identity(&day.root_demand.identity, &day.identity)
            || !valid_text(&day.root_demand.source_lineage)
            || !valid_provenance(&day.root_demand.provenance)
            || day.root_demand.root_depth_m != 0.0
            || day.root_demand.lai_1 != 0.0
            || day.root_demand.management_pltol.is_some()
            || day.root_demand.ep_m != 0.0
            || day.root_demand.transpiration_m != 0.0
            || day.root_demand.withdrawal_m != 0.0
        {
            return Err("supplied_native_v1.plant_free");
        }
        expected_date = next_date(&expected_date).ok_or("supplied_native_v1.clock")?;
        for (hour, (request, receipt)) in day.requests.iter().zip(&day.rain_receipts).enumerate() {
            let hour = u64::try_from(hour).map_err(|_| "supplied_native_v1.interval_overflow")?;
            let interval = d
                .checked_mul(24)
                .and_then(|x| x.checked_add(hour))
                .and_then(|x| x.checked_add(1))
                .ok_or("supplied_native_v1.interval_overflow")?;
            let hs = start
                .checked_add(
                    hour.checked_mul(3600)
                        .ok_or("supplied_native_v1.interval_overflow")?,
                )
                .ok_or("supplied_native_v1.interval_overflow")?;
            if request.interval_id != interval
                || request.start_epoch_s != hs
                || request.provider_id != run.provider_id
                || request.area_id != run.area_id
                || request.trace
                || !valid_provenance(&request.provenance)
                || request.boundary.provider_id != run.provider_id
                || request.boundary.area_id != run.area_id
                || request.boundary.pai_1 != 0.0
                || request.boundary.canopy_provider_id.is_some()
                || !request.boundary.neutral
                || !all_finite([
                    request.boundary.pressure_pa,
                    request.boundary.wind_m_s,
                    request.boundary.reference_height_m,
                    request.boundary.displacement_m,
                    request.boundary.momentum_roughness_m,
                    request.boundary.ground_roughness_m,
                    request.boundary.vis_albedo_1,
                    request.boundary.nir_albedo_1,
                    request.boundary.emissivity_1,
                ])
                || request.boundary.pressure_pa <= 0.0
                || request.boundary.wind_m_s <= 0.0
                || request.boundary.reference_height_m <= request.boundary.displacement_m
                || request.boundary.reference_height_m - request.boundary.displacement_m
                    <= request.boundary.momentum_roughness_m
                || request.boundary.displacement_m < 0.0
                || request.boundary.momentum_roughness_m <= 0.0
                || request.boundary.ground_roughness_m <= 0.0
                || !(0.0..=1.0).contains(&request.boundary.vis_albedo_1)
                || !(0.0..=1.0).contains(&request.boundary.nir_albedo_1)
                || !(0.0 < request.boundary.emissivity_1 && request.boundary.emissivity_1 <= 1.0)
                || !all_finite([
                    request.forcing.boundary_temperature_k,
                    request.forcing.specific_humidity_kg_kg,
                    request.forcing.sw_direct_vis_w_m2,
                    request.forcing.sw_diffuse_vis_w_m2,
                    request.forcing.sw_direct_nir_w_m2,
                    request.forcing.sw_diffuse_nir_w_m2,
                    request.forcing.lw_down_w_m2,
                    request.forcing.rain_kg_m2_s,
                    request.forcing.ground_snow_kg_m2,
                ])
                || !(250.0..=320.0).contains(&request.forcing.boundary_temperature_k)
                || !(0.0..1.0).contains(&request.forcing.specific_humidity_kg_kg)
                || request.forcing.sw_direct_vis_w_m2 < 0.0
                || request.forcing.sw_diffuse_vis_w_m2 < 0.0
                || request.forcing.sw_direct_nir_w_m2 < 0.0
                || request.forcing.sw_diffuse_nir_w_m2 < 0.0
                || request.forcing.lw_down_w_m2 < 0.0
            {
                return Err("supplied_native_v1.request_identity");
            }
            if request.forcing.ground_snow_kg_m2 != 0.0 {
                return Err("supplied_native_v1.unsupported_snow");
            }
            if receipt.hour_ordinal != hour
                || receipt.interval_id != interval
                || receipt.start_epoch_s != hs
                || receipt.end_epoch_s
                    != hs
                        .checked_add(3600)
                        .ok_or("supplied_native_v1.interval_overflow")?
                || receipt.phase != "liquid_v1"
                || receipt.caloric_profile != "liquid_v1"
                || !valid_text(&receipt.receiver_lineage)
                || !valid_provenance(&receipt.provenance)
                || !all_finite([
                    receipt.rain_rate_kg_m2_s,
                    receipt.mass_kg_m2,
                    receipt.enthalpy_j_m2,
                    receipt.temperature_k,
                ])
                || receipt.rain_rate_kg_m2_s < 0.0
                || receipt.temperature_k <= 0.0
            {
                return Err("supplied_native_v1.receipt_identity");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::validate_required_nullable_presence;
    use super::{
        admission, day_envelope, day_packet, decode, decode_v2, initial_column, initial_frame,
        qualified_plant_free, validate_canonical_receipts, validate_canonical_requests,
        validate_header, validate_warm_bare_semantics,
    };
    use crate::errors::SuppliedNativeGroundAdmissionError;
    use openwepp_hillslope_orchestrator::supplied_native_contract::{
        ColdSnowClock, ColdSnowCover, ColdSnowDayV1, ColdSnowMaterial, ColdSnowRawBasis,
        ColdSnowRawSupportV1, ColdSnowSite, DirectGenericColdRunInput, DrySnowProvenance,
        DrySnowReceipt, DrySnowSolverWitness, Provenance,
    };

    fn admission_cold_fixture(
        input: &super::SuppliedNativeGroundRunV1,
    ) -> (
        ColdSnowRawSupportV1,
        Vec<ColdSnowDayV1>,
        Vec<openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeDayEnvelope>,
    ) {
        let envelopes = input
            .days
            .iter()
            .enumerate()
            .map(|(index, _)| day_envelope(input, index).expect("valid common envelope"))
            .collect::<Vec<_>>();
        let support = ColdSnowRawSupportV1 {
            support_id: "cold-support".into(),
            material: ColdSnowMaterial {
                density_kg_m3: 100.,
                grain_radius_um: 100.,
            },
            site: ColdSnowSite {
                area_id: "area".into(),
                provider_id: "provider".into(),
                latitude_deg: 43.,
                longitude_deg: 243.,
                elevation_m: 1.,
                timezone: "UTC".into(),
            },
            cover: ColdSnowCover {
                sigma_topo_m: 25.,
                provenance: Provenance {
                    producer_id: "test".into(),
                    source_uri: "test".into(),
                    method: "test".into(),
                    assumptions: vec!["test".into()],
                },
            },
            raw_basis: ColdSnowRawBasis {
                basis_id: "OPENWEPP_COLD_RAW_BASIS_V1".into(),
                sha256: "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7".into(),
                length_bytes: 9_227_603,
            },
        };
        let days = envelopes
            .iter()
            .map(|envelope| ColdSnowDayV1 {
                control: "ASSUMED_FOR_EXECUTION".into(),
                support_id: "cold-support".into(),
                clocks: (0_u64..48)
                    .map(|slot| {
                        let ordinal = envelope.identity.day_ordinal * 48 + slot;
                        let start = envelope.identity.start_epoch_s + slot * 1800;
                        ColdSnowClock {
                            clock_ordinal: ordinal,
                            start_epoch_s: start,
                            end_epoch_s: start + 1800,
                            thermal_interval_id: 1_000_000 + ordinal * 2,
                            cover_proposal_id: 1_000_001 + ordinal * 2,
                            right_endpoint_dry_snow: None,
                        }
                    })
                    .collect(),
            })
            .collect();
        (support, days, envelopes)
    }

    pub(crate) fn warm_null_v2_value() -> serde_json::Value {
        let mut value: serde_json::Value = serde_json::from_slice(include_bytes!(
            "../../../../tests/fixtures/native_supplied/two_days.json"
        ))
        .expect("fixture JSON");
        let repeat = |array: &mut serde_json::Value| {
            let source = array.as_array().expect("array").clone();
            *array = (0..10)
                .map(|i| source[i % source.len()].clone())
                .collect::<Vec<_>>()
                .into();
        };
        for field in [
            "soil_depth_m",
            "soil_porosity",
            "soil_solid_heat_capacity_j_m3_k",
            "soil_suction_m",
            "soil_b",
            "soil_solid_k_w_m_k",
            "soil_dry_k_w_m_k",
        ] {
            repeat(&mut value["initial"]["native_parameters"][field]);
        }
        for field in ["soil_total_water_kg_m2", "soil_temperature_k"] {
            repeat(&mut value["initial"]["mass_temperature_seed"][field]);
        }
        repeat(&mut value["hydraulics"]["layers"]);
        value["hydraulics"]["percolation"]["soil_water_initial_m"] = value["hydraulics"]["layers"]
            .as_array()
            .expect("layers")
            .iter()
            .map(|x| x["theta_m"].as_f64().expect("theta"))
            .sum::<f64>()
            .into();
        value["hydraulics"]["subsurface"]["soil_depth_m"] =
            value["initial"]["native_parameters"]["soil_depth_m"]
                .as_array()
                .expect("depth")
                .iter()
                .map(|x| x.as_f64().expect("depth"))
                .sum::<f64>()
                .into();
        value["version"] = 2.into();
        value["cold_support"] = serde_json::json!({"support_id":"cold-support","material":{"density_kg_m3":100.0,"grain_radius_um":100.0},"site":{"area_id":"area","provider_id":"provider","latitude_deg":43.0,"longitude_deg":243.0,"elevation_m":1.0,"timezone":"UTC"},"cover":{"sigma_topo_m":25.0,"provenance":{"producer_id":"test","source_uri":"test","method":"test","assumptions":["test"]}},"raw_basis":{"basis_id":"OPENWEPP_COLD_RAW_BASIS_V1","sha256":"183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7","length_bytes":9_227_603}});
        value["days"] = value["days"].as_array().expect("days").iter().enumerate().map(|(day, item)| {
            let mut item = item.clone();
            item["cold_snow"] = serde_json::json!({"control":"ASSUMED_FOR_EXECUTION","support_id":"cold-support","clocks":(0..48_u64).map(|slot| { let ordinal = day as u64 * 48 + slot; serde_json::json!({"clock_ordinal":ordinal,"start_epoch_s":day as u64 * 86400 + slot * 1800,"end_epoch_s":day as u64 * 86400 + (slot + 1) * 1800,"thermal_interval_id":1_000_000 + ordinal * 2,"cover_proposal_id":1_000_001 + ordinal * 2,"right_endpoint_dry_snow":null}) }).collect::<Vec<_>>()});
            item
        }).collect::<Vec<_>>().into();
        value
    }

    #[test]
    #[ignore = "writes the prospectively frozen NG40 mixed-day supplied input"]
    fn write_ng40_late_arrival_control() {
        use openwepp_meteorology::precipitation_caloric::{
            ActualVaporPressurePascals, HumidityConvention, PrecipitationCaloricInput,
            PrecipitationCaloricResult, PrescribedPrecipitationPhase, VaporPressureProvenance,
            produce,
        };
        use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};

        const RUN_ID: u64 = 2_026_121_701;
        const DAY: usize = 1;
        const CLOCK: usize = 46;
        const PRESSURE_PA: f64 = 90_000.;
        const AIR_TEMPERATURE_K: f64 = 274.;
        const VAPOR_PRESSURE_PA: f64 = 550.;
        const Q: f64 = 0.622 * VAPOR_PRESSURE_PA / (PRESSURE_PA - 0.378 * VAPOR_PRESSURE_PA);
        const RECEIPT_ID: &str = "ng40-late-arrival-94";
        const SUPPORT: &str = "tile:0:provider:0:clock:94:end:171000:event:95:kg_m2_tile";

        let mut value = ng40_late_arrival_value(RUN_ID, AIR_TEMPERATURE_K, Q);
        let start = value["days"][DAY]["cold_snow"]["clocks"][CLOCK]["start_epoch_s"]
            .as_u64()
            .expect("clock start");
        let end = value["days"][DAY]["cold_snow"]["clocks"][CLOCK]["end_epoch_s"]
            .as_u64()
            .expect("clock end");
        let ordinal = value["days"][DAY]["cold_snow"]["clocks"][CLOCK]["clock_ordinal"]
            .as_u64()
            .expect("clock ordinal");
        assert_eq!((ordinal, end), (94, 171_000));
        let provenance = VaporPressureProvenance::try_new(
            HumidityConvention::DirectVaporPressure,
            "canonical_direct_vapor_pressure",
            "ASSUMED_FOR_EXECUTION: NG40 late-arrival control",
            RECEIPT_ID,
            SUPPORT,
            "Pa",
        )
        .expect("provenance");
        let PrecipitationCaloricResult::Receipt(receipt) = produce(PrecipitationCaloricInput {
            phase: PrescribedPrecipitationPhase::DrySnow,
            mass: AreaMass::try_new(0.160).expect("positive mass"),
            air_temperature: TemperatureKelvin::try_new(AIR_TEMPERATURE_K).expect("air"),
            actual_vapor_pressure: ActualVaporPressurePascals::try_new(VAPOR_PRESSURE_PA)
                .expect("vapor pressure"),
            vapor_pressure_provenance: provenance,
        })
        .expect("canonical caloric receipt") else {
            panic!("positive dry-snow receipt")
        };
        value["days"][DAY]["cold_snow"]["clocks"][CLOCK]["right_endpoint_dry_snow"] = serde_json::json!({
            "receipt_id":RECEIPT_ID,"run_id":RUN_ID,"source_id":"source","provider_id":"provider","tile_id":"tile","area_id":"area",
            "utc_date":value["days"][DAY]["identity"]["utc_date"],"day_ordinal":DAY,"clock_ordinal":ordinal,"start_epoch_s":start,"end_epoch_s":end,
            "phase":"dry_snow_v1","producer_profile":"EXTERNAL_HP_CALORIC_V1","caloric_model_id":"EXTERNAL_DRY_SNOW_V1",
            "mass_kg_m2":receipt.mass().as_kg_m2(),"enthalpy_j_m2":receipt.enthalpy().as_j_m2(),"temperature_k":receipt.temperature().as_kelvin(),"receiver_lineage":"ng40-late-arrival-litter",
            "provenance":{"humidity_convention":"DirectVaporPressure","conversion_method":"canonical_direct_vapor_pressure","conversion_reference":"ASSUMED_FOR_EXECUTION: NG40 late-arrival control","source_identity":RECEIPT_ID,"support":SUPPORT,"units":"Pa"},
            "solver_witness":{"air_temperature_k":AIR_TEMPERATURE_K,"actual_vapor_pressure_pa":VAPOR_PRESSURE_PA,"evaluations":receipt.convergence().evaluations,"midpoint_evaluations":receipt.convergence().midpoint_evaluations,"half_width_k":receipt.convergence().half_width_k,"absolute_residual_kg_m3":receipt.convergence().absolute_residual_kg_m3}
        });
        let path = std::env::var_os("OPENWEPP_PHASE_CONTROL_PATH")
            .map(std::path::PathBuf::from)
            .expect("OPENWEPP_PHASE_CONTROL_PATH");
        let bytes = serde_json::to_vec_pretty(&value).expect("JSON");
        let input = decode_v2(&bytes).expect("V2 schema");
        super::validate_v2_header(&input).expect("V2 preflight");
        let projection = input.into_v1_projection();
        validate_header(&projection.common).expect("V1 projection header");
        validate_warm_bare_semantics(&projection.common).expect("warm/bare semantics");
        validate_canonical_requests(&projection.common).expect("request semantics");
        validate_canonical_receipts(&projection.common).expect("receipt semantics");
        let envelopes = projection
            .common
            .days
            .iter()
            .enumerate()
            .map(|(index, _)| day_envelope(&projection.common, index).expect("envelope"))
            .collect::<Vec<_>>();
        DirectGenericColdRunInput::try_new(
            &projection.cold_support,
            &projection.cold_days,
            &envelopes,
        )
        .expect("generic cold admission");
        std::fs::write(&path, bytes).expect("write control");
    }

    fn ng40_late_arrival_value(
        run_id: u64,
        air_temperature_k: f64,
        humidity: f64,
    ) -> serde_json::Value {
        let mut value = warm_null_v2_value();
        value["run_binding"]["run_id"] = run_id.into();
        value["initial"]["binding"]["run_id"] = run_id.into();
        value["plant_free"]["initial"]["binding"]["run_id"] = run_id.into();
        for (day_index, day) in value["days"]
            .as_array_mut()
            .expect("two days")
            .iter_mut()
            .enumerate()
        {
            day["identity"]["source_id"] = "source".into();
            day["identity"]["day_ordinal"] = day_index.into();
            day["identity"]["day_interval_id"] = (day_index + 1).into();
            day["plant_free_day"]["binding"]["run_id"] = run_id.into();
            for request in day["requests"].as_array_mut().expect("requests") {
                request["forcing"]["boundary_temperature_k"] = air_temperature_k.into();
                request["forcing"]["specific_humidity_kg_kg"] = humidity.into();
                request["forcing"]["sw_direct_vis_w_m2"] = 0.into();
                request["forcing"]["sw_diffuse_vis_w_m2"] = 0.into();
                request["forcing"]["sw_direct_nir_w_m2"] = 0.into();
                request["forcing"]["sw_diffuse_nir_w_m2"] = 0.into();
                request["forcing"]["lw_down_w_m2"] = 330.into();
                request["forcing"]["rain_kg_m2_s"] = 0.into();
                request["forcing"]["ground_snow_kg_m2"] = 0.into();
                request["boundary"]["wind_m_s"] = 0.2.into();
                request["boundary"]["nir_albedo_1"] = 0.18.into();
            }
            for receipt in day["rain_receipts"].as_array_mut().expect("rain") {
                receipt["run_id"] = run_id.into();
            }
        }
        value
    }

    #[test]
    #[allow(clippy::too_many_lines)] // The fixture retains a complete late-arrival publication transaction.
    fn ng40_late_arrival_r3_executes_day_two_and_admits_v3_publication() {
        const CONTROL: &[u8] = include_bytes!(
            "../../../../docs/work-packages/20261217-native-phase-publication-001/artifacts/mixed-control/ng40-late-arrival-v2-r3.json"
        );
        assert_eq!(
            format!("{:x}", sha2::Sha256::digest(CONTROL)),
            "6f4dba2c6ad268f11626f3d203f709aa31c7b6ee8a911917647ac4074877ab47",
            "the regression must exercise the prospectively frozen r3 control"
        );
        let input = decode_v2(CONTROL).expect("r3 V2 input");
        super::validate_v2_header(&input).expect("r3 V2 preflight");
        let projection = input.into_v1_projection();
        validate_header(&projection.common).expect("r3 V1 projection header");
        validate_warm_bare_semantics(&projection.common).expect("r3 warm/bare semantics");
        validate_canonical_requests(&projection.common).expect("r3 request semantics");
        validate_canonical_receipts(&projection.common).expect("r3 receipt semantics");
        let envelopes = projection
            .common
            .days
            .iter()
            .enumerate()
            .map(|(index, _)| day_envelope(&projection.common, index).expect("r3 envelope"))
            .collect::<Vec<_>>();
        let cold = DirectGenericColdRunInput::try_new(
            &projection.cold_support,
            &projection.cold_days,
            &envelopes,
        )
        .expect("r3 generic-cold admission");
        let packets = (0..2)
            .map(|index| day_packet(&projection.common, index).expect("r3 packet"))
            .collect::<Vec<_>>();
        let proofs = projection
            .common
            .days
            .iter()
            .map(|day| qualified_plant_free(&day.plant_free_day).expect("r3 plant proof"))
            .collect::<Vec<_>>();
        let executor = openwepp_hillslope_orchestrator::DirectFrameExecutor::new(
            openwepp_hillslope_orchestrator::DirectExecutorMode::ProductionDirect,
        );
        let mut frame = initial_frame(&projection.common).expect("r3 frame");
        let first = executor
            .run_supplied_native_v2_daily_packet(
                &mut frame,
                &packets[0],
                &proofs[0],
                &envelopes[0],
                &cold.days()[0],
            )
            .expect("r3 bare day zero");
        assert!(!first.has_phase_continuation());
        let before_day_two = frame.clone();
        let second = executor.run_supplied_native_v2_daily_packet(
            &mut frame,
            &packets[1],
            &proofs[1],
            &envelopes[1],
            &cold.days()[1],
        );
        let second = match second {
            Ok(result) => result,
            Err(error) => {
                assert_eq!(frame, before_day_two, "rejected day two must be atomic");
                panic!("r3 late-arrival day two must close independently: {error:?}");
            }
        };
        assert!(second.has_phase_continuation());
        let sink =
            openwepp_hillslope_output::native_daily_sink::render_native_daily_sink_v3(&second)
                .expect("r3 V3 renderer");
        if let Some(dir) = std::env::var_os("OPENWEPP_NG40_V3_UNCOMMITTED_EVIDENCE_DIR") {
            std::fs::create_dir_all(&dir).expect("create requested V3 evidence directory");
            let path = std::path::Path::new(&dir).join("r3-day-two-v3-uncommitted.json");
            std::fs::write(&path, &sink).expect("write uncommitted V3 evidence");
            std::fs::write(
                std::path::Path::new(&dir).join("r3-day-two-v3-uncommitted.sha256"),
                format!("{:x}\n", sha2::Sha256::digest(&sink)),
            )
            .expect("write uncommitted V3 digest");
        }
        let root = std::env::temp_dir().join(format!(
            "openwepp-ng40-v3-publication-{}",
            std::process::id()
        ));
        std::fs::create_dir(&root).expect("fresh V3 publication root");
        let identity = &projection.common.days[1].identity;
        let publication = crate::hillslope::supplied_native_publication::NativeDayPublication {
            native_daily: &root,
            run_id: projection.common.run_binding.run_id,
            day_ordinal: identity.day_ordinal,
            day_interval_id: identity.day_interval_id,
            utc_date: &identity.utc_date,
            supplied_json_sha256: "6f4dba2c6ad268f11626f3d203f709aa31c7b6ee8a911917647ac4074877ab47",
            runfile_sha256: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            supplied_pointer: "ng40-late-arrival-v2-r3.json",
            sink_bytes: &sink,
            v4_parameters: None,
        };
        crate::hillslope::supplied_native_publication::publish_native_day(&publication)
            .expect("r3 reader/publication admission");
        std::fs::remove_dir_all(root).expect("remove V3 publication root");
    }

    #[test]
    fn late_optical_timing_direct_day_two_reaches_phase_publication_path() {
        const CONTROL: &[u8] = include_bytes!(
            "../../../../docs/work-packages/20261217-native-phase-publication-001/artifacts/physical-matrix-execution/late-optical-timing.json"
        );
        assert_eq!(
            format!("{:x}", sha2::Sha256::digest(CONTROL)),
            "e051813217f5fc952cb7c7f07b5a6794c7a203bdda7fb4ce66b89c5a95366e68",
            "the rollback witness must retain the frozen timing input"
        );
        let input = decode_v2(CONTROL).expect("timing V2 input");
        super::validate_v2_header(&input).expect("timing V2 preflight");
        let projection = input.into_v1_projection();
        validate_header(&projection.common).expect("timing V1 projection header");
        validate_warm_bare_semantics(&projection.common).expect("timing warm/bare semantics");
        validate_canonical_requests(&projection.common).expect("timing request semantics");
        validate_canonical_receipts(&projection.common).expect("timing receipt semantics");
        let envelopes = projection
            .common
            .days
            .iter()
            .enumerate()
            .map(|(index, _)| day_envelope(&projection.common, index).expect("timing envelope"))
            .collect::<Vec<_>>();
        let cold = DirectGenericColdRunInput::try_new(
            &projection.cold_support,
            &projection.cold_days,
            &envelopes,
        )
        .expect("timing generic-cold admission");
        let packets = (0..2)
            .map(|index| day_packet(&projection.common, index).expect("timing packet"))
            .collect::<Vec<_>>();
        let proofs = projection
            .common
            .days
            .iter()
            .map(|day| qualified_plant_free(&day.plant_free_day).expect("timing plant proof"))
            .collect::<Vec<_>>();
        let executor = openwepp_hillslope_orchestrator::DirectFrameExecutor::new(
            openwepp_hillslope_orchestrator::DirectExecutorMode::ProductionDirect,
        );
        let mut frame = initial_frame(&projection.common).expect("timing frame");
        executor
            .run_supplied_native_v2_daily_packet(
                &mut frame,
                &packets[0],
                &proofs[0],
                &envelopes[0],
                &cold.days()[0],
            )
            .expect("timing day zero commits");
        executor
            .run_supplied_native_v2_daily_packet(
                &mut frame,
                &packets[1],
                &proofs[1],
                &envelopes[1],
                &cold.days()[1],
            )
            .expect("the bounded-cover late optical control now completes");
        assert!(
            frame.lanes[0].native_ground_owner.is_some(),
            "the phase-capable day commits its native owner"
        );
    }

    #[test]
    fn ordinal94_p2_postmix_late_cover_exit_rejects_day_atomically() {
        const CONTROL: &[u8] = include_bytes!(
            "../../../../docs/work-packages/20261217-native-snow-depletion-001/artifacts/late-cover-negative/ordinal94-p2.json"
        );
        assert_eq!(
            format!("{:x}", sha2::Sha256::digest(CONTROL)),
            "59c088eb17247548e853da8f6332127feb32032e1735c30e78836e621c4c01e9"
        );
        // Receipt 94 is admitted and raises the next cover state by at least
        // tanh(P / 10) = tanh(0.2), beyond the f_q = 0.1 numerical envelope.
        // The next thermal clock—not the sealed endpoint receipt—is therefore
        // the expected ordinary typed rejection boundary.
        assert!(2.0_f64.tanh() > 0.1);
        let input = decode_v2(CONTROL).expect("P2 V2 input");
        super::validate_v2_header(&input).expect("P2 V2 preflight");
        let projection = input.into_v1_projection();
        validate_header(&projection.common).expect("P2 V1 projection header");
        validate_warm_bare_semantics(&projection.common).expect("P2 warm/bare semantics");
        validate_canonical_requests(&projection.common).expect("P2 request semantics");
        validate_canonical_receipts(&projection.common).expect("P2 receipt semantics");
        let envelopes = projection
            .common
            .days
            .iter()
            .enumerate()
            .map(|(index, _)| day_envelope(&projection.common, index).expect("P2 envelope"))
            .collect::<Vec<_>>();
        let cold = DirectGenericColdRunInput::try_new(
            &projection.cold_support,
            &projection.cold_days,
            &envelopes,
        )
        .expect("P2 generic-cold admission");
        let packets = (0..2)
            .map(|index| day_packet(&projection.common, index).expect("P2 packet"))
            .collect::<Vec<_>>();
        let proofs = projection
            .common
            .days
            .iter()
            .map(|day| qualified_plant_free(&day.plant_free_day).expect("P2 plant proof"))
            .collect::<Vec<_>>();
        let executor = openwepp_hillslope_orchestrator::DirectFrameExecutor::new(
            openwepp_hillslope_orchestrator::DirectExecutorMode::ProductionDirect,
        );
        let mut frame = initial_frame(&projection.common).expect("P2 frame");
        executor
            .run_supplied_native_v2_daily_packet(
                &mut frame,
                &packets[0],
                &proofs[0],
                &envelopes[0],
                &cold.days()[0],
            )
            .expect("P2 day zero commits");
        let before_day_two = frame.clone();
        let error = executor
            .run_supplied_native_v2_daily_packet(
                &mut frame,
                &packets[1],
                &proofs[1],
                &envelopes[1],
                &cold.days()[1],
            )
            .expect_err("P2 late cover exit must reject");
        assert!(matches!(
            error,
            openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDayExecutionFailure {
                lane_index: 0,
                day_index: 1,
                ..
            }
        ));
        assert_eq!(frame, before_day_two, "late P2 failure is atomic");
    }

    fn assert_control_publication(
        input: &super::SuppliedNativeGroundRunV1,
        sink: &[u8],
        input_sha256: &str,
        label: &str,
        pointer: &str,
    ) {
        let root = std::env::temp_dir().join(format!(
            "openwepp-ng40-{label}-publication-{}",
            std::process::id()
        ));
        std::fs::create_dir(&root).expect("fresh publication root");
        let identity = &input.days[1].identity;
        let request = crate::hillslope::supplied_native_publication::NativeDayPublication {
            native_daily: &root,
            run_id: input.run_binding.run_id,
            day_ordinal: identity.day_ordinal,
            day_interval_id: identity.day_interval_id,
            utc_date: &identity.utc_date,
            supplied_json_sha256: input_sha256,
            runfile_sha256: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            supplied_pointer: pointer,
            sink_bytes: sink,
            v4_parameters: None,
        };
        crate::hillslope::supplied_native_publication::publish_native_day(&request)
            .expect("reader/publication admission");
        std::fs::remove_dir_all(root).expect("remove publication root");
    }

    fn assert_phase_receipt_summation(body: &serde_json::Value) {
        let phases = body["cold_snow"]["clocks"]
            .as_array()
            .expect("r7 clocks")
            .iter()
            .filter_map(|clock| clock.get("phase"))
            .collect::<Vec<_>>();
        assert_eq!(
            phases.len(),
            2,
            "the frozen control must reach two phase clocks"
        );
        let drainage = phases
            .iter()
            .map(|phase| phase["integrals"]["drainage_kg_m2"].as_f64().expect("D"))
            .collect::<Vec<_>>();
        let enthalpy = phases
            .iter()
            .map(|phase| {
                phase["integrals"]["drainage_enthalpy_j_m2"]
                    .as_f64()
                    .expect("HD")
            })
            .collect::<Vec<_>>();
        assert!(
            drainage
                .iter()
                .zip(&enthalpy)
                .all(|(d, hd)| hd.to_bits() == (333_600. * d).to_bits()),
            "each phase receipt remains canonical before aggregation"
        );
        let ordered_mass = drainage.iter().sum::<f64>();
        let ordered_enthalpy = enthalpy.iter().sum::<f64>();
        assert_ne!(
            ordered_enthalpy.to_bits(),
            (333_600. * ordered_mass).to_bits(),
            "this fixture discriminates receipt-preserving summation from non-associative recomputation"
        );
    }

    #[test]
    fn ng40_late_arrival_r7_preserves_two_phase_receipt_enthalpies_through_publication() {
        const CONTROL: &[u8] = include_bytes!(
            "../../../../docs/work-packages/20261217-native-phase-publication-001/artifacts/physical-matrix-execution/late-optical.json"
        );
        const CONTROL_SHA256: &str =
            "eb663c769a27664d8ff6304dfaaea9c098c35e2fabe848aa79879b0468feb3e4";
        assert_eq!(
            format!("{:x}", sha2::Sha256::digest(CONTROL)),
            CONTROL_SHA256,
            "the regression must exercise the prospectively frozen two-phase control"
        );
        let input = decode_v2(CONTROL).expect("r7 V2 input");
        super::validate_v2_header(&input).expect("r7 V2 preflight");
        let projection = input.into_v1_projection();
        validate_header(&projection.common).expect("r7 V1 projection header");
        validate_warm_bare_semantics(&projection.common).expect("r7 warm/bare semantics");
        validate_canonical_requests(&projection.common).expect("r7 request semantics");
        validate_canonical_receipts(&projection.common).expect("r7 receipt semantics");
        let envelopes = projection
            .common
            .days
            .iter()
            .enumerate()
            .map(|(index, _)| day_envelope(&projection.common, index).expect("r7 envelope"))
            .collect::<Vec<_>>();
        let cold = DirectGenericColdRunInput::try_new(
            &projection.cold_support,
            &projection.cold_days,
            &envelopes,
        )
        .expect("r7 generic-cold admission");
        let packets = (0..2)
            .map(|index| day_packet(&projection.common, index).expect("r7 packet"))
            .collect::<Vec<_>>();
        let proofs = projection
            .common
            .days
            .iter()
            .map(|day| qualified_plant_free(&day.plant_free_day).expect("r7 plant proof"))
            .collect::<Vec<_>>();
        let executor = openwepp_hillslope_orchestrator::DirectFrameExecutor::new(
            openwepp_hillslope_orchestrator::DirectExecutorMode::ProductionDirect,
        );
        let mut frame = initial_frame(&projection.common).expect("r7 frame");
        let first = executor
            .run_supplied_native_v2_daily_packet(
                &mut frame,
                &packets[0],
                &proofs[0],
                &envelopes[0],
                &cold.days()[0],
            )
            .expect("r7 bare day zero");
        assert!(!first.has_phase_continuation());
        let second = executor
            .run_supplied_native_v2_daily_packet(
                &mut frame,
                &packets[1],
                &proofs[1],
                &envelopes[1],
                &cold.days()[1],
            )
            .expect("r7 two-phase day");
        let sink =
            openwepp_hillslope_output::native_daily_sink::render_native_daily_sink_v3(&second)
                .expect("r7 V3 renderer preserves ordered hourly receipts");
        let body: serde_json::Value = serde_json::from_slice(&sink).expect("r7 V3 JSON");
        assert_phase_receipt_summation(&body);
        assert_control_publication(
            &projection.common,
            &sink,
            CONTROL_SHA256,
            "r7",
            "late-optical.json",
        );
    }

    #[test]
    fn ng40_recooling_direct_renderer_reader_publication_regression() {
        const CONTROL: &[u8] = include_bytes!(
            "../../../../docs/work-packages/20261217-native-phase-publication-001/artifacts/physical-matrix-execution/recooling-timing.json"
        );
        const SHA: &str = "05e93a2a891f0fbc8abb75ca65331d893c387d5b8f215e952bbe265cb92a2a5f";
        assert_eq!(format!("{:x}", sha2::Sha256::digest(CONTROL)), SHA);
        let input = decode_v2(CONTROL).expect("recooling V2 input");
        let projection = input.into_v1_projection();
        validate_header(&projection.common).expect("recooling V1 header");
        validate_warm_bare_semantics(&projection.common).expect("recooling bare semantics");
        validate_canonical_requests(&projection.common).expect("recooling requests");
        validate_canonical_receipts(&projection.common).expect("recooling receipts");
        let envelopes = projection
            .common
            .days
            .iter()
            .enumerate()
            .map(|(i, _)| day_envelope(&projection.common, i).expect("recooling envelope"))
            .collect::<Vec<_>>();
        let cold = DirectGenericColdRunInput::try_new(
            &projection.cold_support,
            &projection.cold_days,
            &envelopes,
        )
        .expect("recooling cold admission");
        let packets = (0..2)
            .map(|i| day_packet(&projection.common, i).expect("recooling packet"))
            .collect::<Vec<_>>();
        let proofs = projection
            .common
            .days
            .iter()
            .map(|day| qualified_plant_free(&day.plant_free_day).expect("recooling plant proof"))
            .collect::<Vec<_>>();
        let executor = openwepp_hillslope_orchestrator::DirectFrameExecutor::new(
            openwepp_hillslope_orchestrator::DirectExecutorMode::ProductionDirect,
        );
        let mut frame = initial_frame(&projection.common).expect("recooling frame");
        executor
            .run_supplied_native_v2_daily_packet(
                &mut frame,
                &packets[0],
                &proofs[0],
                &envelopes[0],
                &cold.days()[0],
            )
            .expect("recooling day one");
        let second = executor
            .run_supplied_native_v2_daily_packet(
                &mut frame,
                &packets[1],
                &proofs[1],
                &envelopes[1],
                &cold.days()[1],
            )
            .expect("recooling day two");
        let sink =
            openwepp_hillslope_output::native_daily_sink::render_native_daily_sink_v3(&second)
                .expect("recooling V3 renderer");
        assert_eq!(
            format!("{:x}", sha2::Sha256::digest(&sink)),
            "a5e3fa6ae6764ab5cb8287a7493906c44167c473869f5d60699508cbe271c06d",
            "publication bytes are a frozen public witness"
        );
        let body: serde_json::Value = serde_json::from_slice(&sink).expect("recooling JSON");
        let phases = body["cold_snow"]["clocks"]
            .as_array()
            .expect("recooling clocks")
            .iter()
            .filter_map(|clock| clock.get("phase"))
            .collect::<Vec<_>>();
        assert_eq!(phases.len(), 2);
        assert!(
            phases[0]["post_snow"]["enthalpy_j_m2"]
                .as_f64()
                .expect("phase94 H")
                < 0.
        );
        assert!(
            phases[1]["phase_onset_elapsed_s"]
                .as_f64()
                .expect("phase95 onset")
                > 0.
        );
        assert_control_publication(
            &projection.common,
            &sink,
            SHA,
            "recooling",
            "recooling-timing.json",
        );
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        clippy::unreadable_literal,
        reason = "The two-day V2 fixture retains literal wire values and complete global-ID negatives."
    )]
    fn shared_cold_run_qualifier_admits_two_days_and_rejects_global_aliases() {
        let input = decode(include_bytes!(
            "../../../../tests/fixtures/native_supplied/two_days.json"
        ))
        .expect("common fixture");
        let (support, days, envelopes) = admission_cold_fixture(&input);
        assert_eq!(
            DirectGenericColdRunInput::try_new(&support, &days, &envelopes)
                .expect("qualified")
                .days()
                .len(),
            2
        );
        let mut empty_support = support.clone();
        empty_support.support_id.clear();
        assert!(DirectGenericColdRunInput::try_new(&empty_support, &days, &envelopes).is_err());
        let mut nonprintable_support = support.clone();
        nonprintable_support.site.provider_id = "bad\nprovider".into();
        assert!(
            DirectGenericColdRunInput::try_new(&nonprintable_support, &days, &envelopes).is_err()
        );
        let mut malformed_provenance = support.clone();
        malformed_provenance.cover.provenance.assumptions.clear();
        assert!(
            DirectGenericColdRunInput::try_new(&malformed_provenance, &days, &envelopes).is_err()
        );
        let mut positive = days.clone();
        let clock = &positive[1].clocks[0];
        positive[1].clocks[0].right_endpoint_dry_snow = Some(DrySnowReceipt {
            receipt_id: "day-two-positive".into(),
            run_id: 42,
            source_id: "source".into(),
            provider_id: "provider".into(),
            tile_id: "tile".into(),
            area_id: "area".into(),
            utc_date: envelopes[1].identity.utc_date.clone(),
            day_ordinal: 1,
            clock_ordinal: clock.clock_ordinal,
            start_epoch_s: clock.start_epoch_s,
            end_epoch_s: clock.end_epoch_s,
            phase: "dry_snow_v1".into(),
            producer_profile: "EXTERNAL_HP_CALORIC_V1".into(),
            caloric_model_id: "EXTERNAL_DRY_SNOW_V1".into(),
            mass_kg_m2: 0.0036,
            enthalpy_j_m2: -17.540609330314524,
            temperature_k: Some(270.83642379836516),
            receiver_lineage: "test".into(),
            provenance: DrySnowProvenance {
                humidity_convention: "DirectVaporPressure".into(),
                conversion_method: "direct".into(),
                conversion_reference: "test".into(),
                source_identity: "day-two-positive".into(),
                support: "test-clock".into(),
                units: "Pa".into(),
            },
            solver_witness: Some(DrySnowSolverWitness {
                air_temperature_k: 273.7,
                actual_vapor_pressure_pa: 361.63320359603375,
                evaluations: 35,
                midpoint_evaluations: 33,
                half_width_k: 1.3475016658048844e-09,
                absolute_residual_kg_m3: 3.279117428978129e-13,
            }),
        });
        assert!(DirectGenericColdRunInput::try_new(&support, &positive, &envelopes).is_ok());
        let mut local_positive = positive.clone();
        local_positive[1].clocks[0]
            .right_endpoint_dry_snow
            .as_mut()
            .expect("endpoint")
            .clock_ordinal = 0;
        assert!(DirectGenericColdRunInput::try_new(&support, &local_positive, &envelopes).is_err());
        let mut foreign = positive.clone();
        foreign[1].clocks[0]
            .right_endpoint_dry_snow
            .as_mut()
            .expect("endpoint")
            .provider_id = "foreign".into();
        assert!(DirectGenericColdRunInput::try_new(&support, &foreign, &envelopes).is_err());
        let mut foreign_run = positive.clone();
        foreign_run[1].clocks[0]
            .right_endpoint_dry_snow
            .as_mut()
            .expect("endpoint")
            .run_id = 99;
        assert!(DirectGenericColdRunInput::try_new(&support, &foreign_run, &envelopes).is_err());
        let mut provenance = positive.clone();
        provenance[1].clocks[0]
            .right_endpoint_dry_snow
            .as_mut()
            .expect("endpoint")
            .provenance
            .source_identity = "foreign".into();
        assert!(DirectGenericColdRunInput::try_new(&support, &provenance, &envelopes).is_err());
        let mut crossed = positive.clone();
        crossed[1].clocks[0]
            .right_endpoint_dry_snow
            .as_mut()
            .expect("endpoint")
            .start_epoch_s += 1800;
        assert!(DirectGenericColdRunInput::try_new(&support, &crossed, &envelopes).is_err());
        let mut duplicate_endpoint = positive.clone();
        let first = duplicate_endpoint[1].clocks[0]
            .right_endpoint_dry_snow
            .clone()
            .expect("endpoint");
        let second_clock = &duplicate_endpoint[1].clocks[1];
        duplicate_endpoint[1].clocks[1].right_endpoint_dry_snow = Some(DrySnowReceipt {
            clock_ordinal: second_clock.clock_ordinal,
            start_epoch_s: second_clock.start_epoch_s,
            end_epoch_s: second_clock.end_epoch_s,
            ..first
        });
        assert!(
            DirectGenericColdRunInput::try_new(&support, &duplicate_endpoint, &envelopes).is_err()
        );
        let mut cross_family = positive.clone();
        cross_family[1].clocks[0].thermal_interval_id = cross_family[1].clocks[0].cover_proposal_id;
        assert!(DirectGenericColdRunInput::try_new(&support, &cross_family, &envelopes).is_err());
        let mut zero = days.clone();
        let zero_clock = &zero[1].clocks[0];
        zero[1].clocks[0].right_endpoint_dry_snow = Some(DrySnowReceipt {
            receipt_id: "day-two-zero".into(),
            run_id: 42,
            source_id: "source".into(),
            provider_id: "provider".into(),
            tile_id: "tile".into(),
            area_id: "area".into(),
            utc_date: envelopes[1].identity.utc_date.clone(),
            day_ordinal: 1,
            clock_ordinal: zero_clock.clock_ordinal,
            start_epoch_s: zero_clock.start_epoch_s,
            end_epoch_s: zero_clock.end_epoch_s,
            phase: "dry_snow_v1".into(),
            producer_profile: "EXTERNAL_HP_CALORIC_V1".into(),
            caloric_model_id: "EXTERNAL_DRY_SNOW_V1".into(),
            mass_kg_m2: 0.,
            enthalpy_j_m2: 0.,
            temperature_k: None,
            receiver_lineage: "test".into(),
            provenance: DrySnowProvenance {
                humidity_convention: "DirectVaporPressure".into(),
                conversion_method: "direct".into(),
                conversion_reference: "test".into(),
                source_identity: "day-two-zero".into(),
                support: "test-clock".into(),
                units: "Pa".into(),
            },
            solver_witness: None,
        });
        assert!(DirectGenericColdRunInput::try_new(&support, &zero, &envelopes).is_ok());
        let mut local = days.clone();
        local[1].clocks[0].clock_ordinal = 0;
        assert!(DirectGenericColdRunInput::try_new(&support, &local, &envelopes).is_err());
        let mut duplicate = days.clone();
        duplicate[1].clocks[0].thermal_interval_id = days[0].clocks[0].thermal_interval_id;
        assert!(DirectGenericColdRunInput::try_new(&support, &duplicate, &envelopes).is_err());
        let mut future = days.clone();
        future[0].clocks[0].thermal_interval_id = envelopes[1].requests()[0].interval_id;
        assert!(DirectGenericColdRunInput::try_new(&support, &future, &envelopes).is_err());
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "This full V2 publication/rollback fixture retains its complete custody assertions."
    )]
    fn executes_valid_ten_layer_warm_null_v2_day_zero() {
        use openwepp_meteorology::precipitation_caloric::{
            ActualVaporPressurePascals, PrecipitationCaloricInput, PrecipitationCaloricResult,
            PrescribedPrecipitationPhase, VaporPressureProvenance, produce,
        };
        use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};
        let mut value: serde_json::Value = serde_json::from_slice(include_bytes!(
            "../../../../tests/fixtures/native_supplied/two_days.json"
        ))
        .expect("fixture JSON");
        let repeat_to_ten = |array: &mut serde_json::Value| {
            let source = array.as_array().expect("array").clone();
            *array = serde_json::Value::Array(
                (0..10)
                    .map(|index| source[index % source.len()].clone())
                    .collect(),
            );
        };
        for field in [
            "soil_depth_m",
            "soil_porosity",
            "soil_solid_heat_capacity_j_m3_k",
            "soil_suction_m",
            "soil_b",
            "soil_solid_k_w_m_k",
            "soil_dry_k_w_m_k",
        ] {
            repeat_to_ten(&mut value["initial"]["native_parameters"][field]);
        }
        for field in ["soil_total_water_kg_m2", "soil_temperature_k"] {
            repeat_to_ten(&mut value["initial"]["mass_temperature_seed"][field]);
        }
        repeat_to_ten(&mut value["hydraulics"]["layers"]);
        value["hydraulics"]["percolation"]["soil_water_initial_m"] = value["hydraulics"]["layers"]
            .as_array()
            .expect("layers")
            .iter()
            .map(|layer| layer["theta_m"].as_f64().expect("theta"))
            .sum::<f64>()
            .into();
        value["hydraulics"]["subsurface"]["soil_depth_m"] =
            value["initial"]["native_parameters"]["soil_depth_m"]
                .as_array()
                .expect("soil depth")
                .iter()
                .map(|depth| depth.as_f64().expect("depth"))
                .sum::<f64>()
                .into();

        let common_value = value.clone();
        value["version"] = 2.into();
        let common = decode(&serde_json::to_vec(&common_value).expect("common JSON"))
            .expect("version-one common projection");
        let (support, cold_days, envelopes) = admission_cold_fixture(&common);
        value["cold_support"] = serde_json::json!({
            "support_id": "cold-support",
            "material": {"density_kg_m3": 100.0, "grain_radius_um": 100.0},
            "site": {"area_id": "area", "provider_id": "provider", "latitude_deg": 43.0,
                "longitude_deg": 243.0, "elevation_m": 1.0, "timezone": "UTC"},
            "cover": {"sigma_topo_m": 25.0, "provenance": {"producer_id": "test", "source_uri": "test",
                "method": "test", "assumptions": ["test"]}},
            "raw_basis": {"basis_id": "OPENWEPP_COLD_RAW_BASIS_V1",
                "sha256": "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7",
                "length_bytes": 9_227_603}
        });
        value["days"] = value["days"]
            .as_array()
            .expect("days")
            .iter()
            .enumerate()
            .map(|(day_index, common_day)| {
                let mut day = common_day.clone();
                day["cold_snow"] = serde_json::json!({
                    "control": "ASSUMED_FOR_EXECUTION",
                    "support_id": "cold-support",
                    "clocks": (0..48_u64).map(|slot| {
                        let ordinal = day_index as u64 * 48 + slot;
                        serde_json::json!({"clock_ordinal": ordinal, "start_epoch_s": day["identity"]["start_epoch_s"].as_u64().expect("start") + slot * 1800,
                         "end_epoch_s": day["identity"]["start_epoch_s"].as_u64().expect("start") + (slot + 1) * 1800,
                         "thermal_interval_id": 1_000_000 + ordinal * 2,
                         "cover_proposal_id": 1_000_001 + ordinal * 2,
                         "right_endpoint_dry_snow": null})
                    }).collect::<Vec<_>>()
                });
                day
            })
            .collect::<Vec<_>>().into();
        let v2_bytes = serde_json::to_vec(&value).expect("V2 JSON");
        let v2 = decode_v2(&v2_bytes).expect("V2 decode");
        super::validate_v2_header(&v2).expect("V2 header");
        let mut frame = initial_frame(&common).expect("ten-layer frame");
        let packet = day_packet(&common, 0).expect("day packet");
        let envelope = day_envelope(&common, 0).expect("day envelope");
        let proof = qualified_plant_free(&common.days[0].plant_free_day).expect("plant-free");
        let cold = DirectGenericColdRunInput::try_new(&support, &cold_days, &envelopes)
            .expect("qualified cold run");
        let executor = openwepp_hillslope_orchestrator::DirectFrameExecutor::new(
            openwepp_hillslope_orchestrator::DirectExecutorMode::ProductionDirect,
        );
        let result = executor
            .run_supplied_native_v2_daily_packet(
                &mut frame,
                &packet,
                &proof,
                &envelope,
                &cold.days()[0],
            )
            .expect("warm/null V2 day zero");
        assert_eq!(result.clocks().len(), 48);
        let v2_sink =
            openwepp_hillslope_output::native_daily_sink::render_native_daily_sink_v2(&result)
                .expect("public V2 sink render");
        assert!(matches!(
            openwepp_hillslope_output::native_daily_sink::render_native_daily_sink(result.result()),
            Err(
                openwepp_hillslope_output::native_daily_sink::NativeDailySinkError::Invalid {
                    field: "native_daily.v2_origin"
                }
            )
        ));
        let v2_json: serde_json::Value = serde_json::from_slice(&v2_sink).expect("V2 sink JSON");
        let top = v2_json.as_object().expect("V2 sink object");
        assert_eq!(top.len(), 14);
        for key in [
            "schema",
            "version",
            "sink_id",
            "binding",
            "identity",
            "requests",
            "rain_receipts",
            "initial_state",
            "final_state",
            "authoritative",
            "diagnostics",
            "residuals",
            "plant_free",
            "cold_snow",
        ] {
            assert!(top.contains_key(key), "V2 top-level key {key}");
        }
        assert_eq!(v2_json["version"], 2);
        let hourly = v2_json["diagnostics"]["hourly"]
            .as_array()
            .expect("V2 hourly");
        let clocks = v2_json["cold_snow"]["clocks"]
            .as_array()
            .expect("V2 clocks");
        assert_eq!(hourly.len(), 24);
        assert_eq!(clocks.len(), 48);
        for hour in 0..24 {
            let aggregate = clocks[2 * hour]["ground"]["snow_contact_out_j_m2"]
                .as_f64()
                .expect("first contact")
                + clocks[2 * hour + 1]["ground"]["snow_contact_out_j_m2"]
                    .as_f64()
                    .expect("second contact");
            assert_eq!(
                hourly[hour]["snow_contact_out_j_m2"]
                    .as_f64()
                    .expect("hourly contact")
                    .to_bits(),
                aggregate.to_bits(),
                "hour {hour} contact aggregate"
            );
        }
        let cold_snow = v2_json["cold_snow"].as_object().expect("cold snow object");
        assert_eq!(cold_snow.len(), 9);
        for key in [
            "control",
            "raw_basis_sha256",
            "initial_snow",
            "final_snow",
            "initial_cover",
            "final_cover",
            "clocks",
            "snow_residuals",
            "combined_residuals",
        ] {
            assert!(cold_snow.contains_key(key), "cold_snow key {key}");
        }

        let mut v1_frame = initial_frame(&common).expect("V1 control frame");
        let v1_result = executor
            .run_supplied_native_daily_packet(&mut v1_frame, &packet, &proof, &envelope)
            .expect("V1 control day zero");
        let v1_sink =
            openwepp_hillslope_output::native_daily_sink::render_native_daily_sink(&v1_result)
                .expect("public V1 sink render");
        let v1_json: serde_json::Value = serde_json::from_slice(&v1_sink).expect("V1 sink JSON");
        assert_eq!(v1_json["version"], 1);
        assert!(v1_json.get("cold_snow").is_none());
        assert!(
            v1_json["diagnostics"]["hourly"]
                .as_array()
                .expect("V1 hourly")
                .iter()
                .all(|hour| hour["snow_contact_out_j_m2"] == serde_json::json!(0.0))
        );

        // A separately admitted complete batch has an opaque qualification
        // identity even when the public binding and chronology match. Give it
        // a different immutable support/site and disjoint clock IDs, then
        // prove it cannot replace A's retained run mid-run.
        let mut foreign_support = support.clone();
        foreign_support.support_id = "cold-support-foreign".into();
        foreign_support.site.latitude_deg = 44.0;
        let mut foreign_days = cold_days.clone();
        for day in &mut foreign_days {
            day.support_id = foreign_support.support_id.clone();
            for clock in &mut day.clocks {
                clock.thermal_interval_id += 2_000_000;
                clock.cover_proposal_id += 2_000_000;
            }
        }
        let foreign =
            DirectGenericColdRunInput::try_new(&foreign_support, &foreign_days, &envelopes)
                .expect("separately qualified foreign cold run");
        let before_foreign = frame.clone();
        let foreign_result = executor.run_supplied_native_v2_daily_packet(
            &mut frame,
            &day_packet(&common, 1).expect("foreign day-one packet"),
            &qualified_plant_free(&common.days[1].plant_free_day).expect("foreign plant-free"),
            &day_envelope(&common, 1).expect("foreign day-one envelope"),
            &foreign.days()[1],
        );
        assert!(matches!(
            foreign_result,
            Err(
                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v2.run_seal"
                }
            )
        ));
        assert_eq!(
            frame, before_foreign,
            "foreign batch rejection is pre-mutation"
        );

        let continuation = executor
            .run_supplied_native_v2_daily_packet(
                &mut frame,
                &day_packet(&common, 1).expect("same-run day-one packet"),
                &qualified_plant_free(&common.days[1].plant_free_day).expect("same-run plant-free"),
                &day_envelope(&common, 1).expect("same-run day-one envelope"),
                &cold.days()[1],
            )
            .expect("same qualified warm/null V2 day one");
        assert_eq!(continuation.clocks().len(), 48);

        let caloric_provenance = VaporPressureProvenance::try_new(
            openwepp_meteorology::precipitation_caloric::HumidityConvention::DirectVaporPressure,
            "direct",
            "test",
            "cold-bad-0",
            "test-clock",
            "Pa",
        )
        .expect("caloric provenance");
        let PrecipitationCaloricResult::Receipt(caloric) = produce(PrecipitationCaloricInput {
            phase: PrescribedPrecipitationPhase::DrySnow,
            mass: AreaMass::try_new(100.0).expect("snow mass"),
            air_temperature: TemperatureKelvin::try_new(273.7).expect("air temperature"),
            actual_vapor_pressure: ActualVaporPressurePascals::try_new(361.633_203_596_033_75)
                .expect("vapor pressure"),
            vapor_pressure_provenance: caloric_provenance,
        })
        .expect("canonical dry snow producer") else {
            panic!("positive dry snow producer");
        };
        let endpoint = |clock: u64| {
            let receipt_id = format!("cold-bad-{clock}");
            ColdSnowClock {
                clock_ordinal: clock,
                start_epoch_s: clock * 1800,
                end_epoch_s: (clock + 1) * 1800,
                thermal_interval_id: 1_000_000 + clock * 2,
                cover_proposal_id: 1_000_001 + clock * 2,
                right_endpoint_dry_snow: Some(DrySnowReceipt {
                    receipt_id: receipt_id.clone(),
                    run_id: common.run_binding.run_id,
                    source_id: common.run_binding.source_id.clone(),
                    provider_id: common.run_binding.provider_id.clone(),
                    tile_id: common.run_binding.tile_id.clone(),
                    area_id: common.run_binding.area_id.clone(),
                    utc_date: common.days[0].identity.utc_date.clone(),
                    day_ordinal: 0,
                    clock_ordinal: clock,
                    start_epoch_s: clock * 1800,
                    end_epoch_s: (clock + 1) * 1800,
                    phase: "dry_snow_v1".into(),
                    producer_profile: "EXTERNAL_HP_CALORIC_V1".into(),
                    caloric_model_id: "EXTERNAL_DRY_SNOW_V1".into(),
                    mass_kg_m2: caloric.mass().as_kg_m2(),
                    enthalpy_j_m2: caloric.enthalpy().as_j_m2(),
                    temperature_k: Some(caloric.temperature().as_kelvin()),
                    receiver_lineage: "test-clock".into(),
                    provenance: DrySnowProvenance {
                        humidity_convention: "DirectVaporPressure".into(),
                        conversion_method: "direct".into(),
                        conversion_reference: "test".into(),
                        source_identity: receipt_id,
                        support: "test-clock".into(),
                        units: "Pa".into(),
                    },
                    solver_witness: Some(DrySnowSolverWitness {
                        air_temperature_k: 273.7,
                        actual_vapor_pressure_pa: 361.633_203_596_033_75,
                        evaluations: caloric.convergence().evaluations as u64,
                        midpoint_evaluations: caloric.convergence().midpoint_evaluations as u64,
                        half_width_k: caloric.convergence().half_width_k,
                        absolute_residual_kg_m3: caloric.convergence().absolute_residual_kg_m3,
                    }),
                }),
            }
        };
        let mut bad_days = cold_days.clone();
        bad_days[0].clocks[0] = endpoint(0);
        let bad_run = DirectGenericColdRunInput::try_new(&support, &bad_days, &envelopes)
            .expect("bad run remains qualified");
        let mut retry_frame = initial_frame(&common).expect("retry frame");
        let before_bad = retry_frame.clone();
        let bad = executor.run_supplied_native_v2_daily_packet(
            &mut retry_frame,
            &packet,
            &proof,
            &envelope,
            &bad_run.days()[0],
        );
        assert!(matches!(
            bad,
            Err(openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDayExecutionFailure {
                lane_index: 0,
                day_index: 0,
                detail,
            }) if detail == "native-ground initial-column admission failed: NG-E-001 generic cold clock custody"
        ));
        assert_eq!(retry_frame, before_bad, "failed occupied clock rolls back");

        let retry = executor
            .run_supplied_native_v2_daily_packet(
                &mut retry_frame,
                &packet,
                &proof,
                &envelope,
                &cold.days()[0],
            )
            .expect("good warm/null retry");
        let mut control_frame = initial_frame(&common).expect("control frame");
        let control = executor
            .run_supplied_native_v2_daily_packet(
                &mut control_frame,
                &packet,
                &proof,
                &envelope,
                &cold.days()[0],
            )
            .expect("uninterrupted warm/null control");
        assert_eq!(retry_frame, control_frame);
        let retry_sink =
            openwepp_hillslope_output::native_daily_sink::render_native_daily_sink_v2(&retry)
                .expect("retry sink");
        let control_sink =
            openwepp_hillslope_output::native_daily_sink::render_native_daily_sink_v2(&control)
                .expect("control sink");
        assert_eq!(retry_sink, control_sink);
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        clippy::float_cmp,
        clippy::unreadable_literal,
        reason = "The occupied bridge independently reconstructs exact binary64 clock, phase, and edge custody."
    )]
    fn executes_v2_ten_layer_occupied_hydraulic_bridge_with_edges() {
        use openwepp_meteorology::precipitation_caloric::{
            ActualVaporPressurePascals, PrecipitationCaloricInput, PrecipitationCaloricResult,
            PrescribedPrecipitationPhase, VaporPressureProvenance, produce,
        };
        use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};
        let mut value = warm_null_v2_value();
        value["days"].as_array_mut().expect("days").truncate(1);
        for request in value["days"][0]["requests"]
            .as_array_mut()
            .expect("requests")
        {
            request["forcing"]["boundary_temperature_k"] = 270.into();
            request["forcing"]["specific_humidity_kg_kg"] = 0.0028.into();
            request["forcing"]["lw_down_w_m2"] = 260.into();
            request["boundary"]["nir_albedo_1"] = 0.18.into();
        }
        value["initial"]["mass_temperature_seed"]["soil_total_water_kg_m2"][0] = 60.into();
        value["hydraulics"]["layers"][0]["theta_m"] = 0.06.into();
        value["hydraulics"]["percolation"]["soil_water_initial_m"] = value["hydraulics"]["layers"]
            .as_array()
            .expect("layers")
            .iter()
            .map(|x| x["theta_m"].as_f64().expect("theta"))
            .sum::<f64>()
            .into();
        let receipt_id = "occupied-pc5-clock-0";
        let provenance = VaporPressureProvenance::try_new(
            openwepp_meteorology::precipitation_caloric::HumidityConvention::DirectVaporPressure,
            "direct",
            "test",
            receipt_id,
            "test-clock",
            "Pa",
        )
        .expect("provenance");
        let PrecipitationCaloricResult::Receipt(receipt) = produce(PrecipitationCaloricInput {
            phase: PrescribedPrecipitationPhase::DrySnow,
            mass: AreaMass::try_new(0.1).expect("mass"),
            air_temperature: TemperatureKelvin::try_new(273.7).expect("air"),
            actual_vapor_pressure: ActualVaporPressurePascals::try_new(361.63320359603375)
                .expect("vapor"),
            vapor_pressure_provenance: provenance,
        })
        .expect("PC5 producer") else {
            panic!("positive receipt")
        };
        let witness = serde_json::json!({
            "air_temperature_k":273.7,"actual_vapor_pressure_pa":361.63320359603375,
            "evaluations":receipt.convergence().evaluations,"midpoint_evaluations":receipt.convergence().midpoint_evaluations,
            "half_width_k":receipt.convergence().half_width_k,"absolute_residual_kg_m3":receipt.convergence().absolute_residual_kg_m3
        });
        value["days"][0]["cold_snow"]["clocks"][0]["right_endpoint_dry_snow"] = serde_json::json!({
            "receipt_id":receipt_id,"run_id":42,"source_id":"source","provider_id":"provider","tile_id":"tile","area_id":"area","utc_date":"2026-01-01","day_ordinal":0,"clock_ordinal":0,"start_epoch_s":0,"end_epoch_s":1800,"phase":"dry_snow_v1","producer_profile":"EXTERNAL_HP_CALORIC_V1","caloric_model_id":"EXTERNAL_DRY_SNOW_V1","mass_kg_m2":receipt.mass().as_kg_m2(),"enthalpy_j_m2":receipt.enthalpy().as_j_m2(),"temperature_k":receipt.temperature().as_kelvin(),"receiver_lineage":"test-clock","provenance":{"humidity_convention":"DirectVaporPressure","conversion_method":"direct","conversion_reference":"test","source_identity":receipt_id,"support":"test-clock","units":"Pa"},"solver_witness":witness
        });
        let bytes = serde_json::to_vec(&value).expect("V2 bytes");
        let projection = decode_v2(&bytes).expect("V2 decode").into_v1_projection();
        let mut envelopes = vec![day_envelope(&projection.common, 0).expect("envelope")];
        let cold = DirectGenericColdRunInput::try_new(
            &projection.cold_support,
            &projection.cold_days,
            &envelopes,
        )
        .expect("cold qualification");
        let mut frame = initial_frame(&projection.common).expect("frame");
        let packet = day_packet(&projection.common, 0).expect("packet");
        let proof = qualified_plant_free(&projection.common.days[0].plant_free_day).expect("plant");
        let result = openwepp_hillslope_orchestrator::DirectFrameExecutor::new(
            openwepp_hillslope_orchestrator::DirectExecutorMode::ProductionDirect,
        )
        .run_supplied_native_v2_daily_packet(
            &mut frame,
            &packet,
            &proof,
            &envelopes.pop().expect("envelope"),
            &cold.days()[0],
        )
        .expect("occupied V2 bridge");
        let receipts = result.result().receipt_snapshots().collect::<Vec<_>>();
        assert_eq!(receipts.len(), 24);
        assert_eq!(
            receipts[0].transport_poststate(),
            receipts[1].thermal_prestate()
        );
        assert_eq!(
            receipts[1].transport_poststate(),
            receipts[2].thermal_prestate()
        );
        assert!(receipts[1].thermal_poststate() != receipts[1].thermal_prestate());
        assert!(
            receipts
                .iter()
                .any(|receipt| receipt.transport_edges().next().is_some())
        );
        assert!(result.clocks()[1].post_snow().is_some());

        // Independently reconstruct the sealed two-clock thermal transaction
        // and the following hydraulic postings.  Do not derive caloric edge
        // enthalpy from a fixed donor temperature: each retained edge owns it.
        let clocks = result.clocks();
        let mut nonzero_covered_transfer = false;
        let mut hydraulic_liquid_movement = false;
        let mut nonzero_thermal_energy = false;
        let mut nonzero_hydraulic_transfer = false;
        for hour in 0..24 {
            let receipt = &receipts[hour];
            let c0 = &clocks[2 * hour];
            let c1 = &clocks[2 * hour + 1];
            assert_eq!(c0.request(), receipt.request());
            assert_eq!(c1.request(), receipt.request());
            assert_eq!(c0.pre_ground(), receipt.thermal_prestate());
            assert_eq!(c0.post_ground(), c1.pre_ground());
            assert_eq!(c1.post_ground(), receipt.thermal_poststate());
            assert_eq!(
                (c0.ground_receipt().snow_contact_out + c1.ground_receipt().snow_contact_out)
                    .to_bits(),
                receipt.thermal_receipt().snow_contact_out.to_bits()
            );
            if hour + 1 < 24 {
                assert_eq!(
                    receipt.transport_poststate(),
                    clocks[2 * hour + 2].pre_ground()
                );
            }
            for (state, phases) in [
                (c0.pre_ground(), c0.pre_ground_phases()),
                (c0.post_ground(), c0.post_ground_phases()),
                (c1.pre_ground(), c1.pre_ground_phases()),
                (c1.post_ground(), c1.post_ground_phases()),
            ] {
                for (layer, phase) in state.soil.iter().zip(phases) {
                    assert!(layer.temperature.as_kelvin() > 273.15);
                    assert_eq!(
                        phase.liquid.as_kg_m2().to_bits(),
                        layer.total_water.as_kg_m2().to_bits()
                    );
                    assert_eq!(phase.ice.as_kg_m2().to_bits(), 0.0_f64.to_bits());
                }
            }
            nonzero_thermal_energy |= c0.pre_ground().litter.enthalpy.as_j_m2()
                != c0.post_ground().litter.enthalpy.as_j_m2()
                || c1.pre_ground().litter.enthalpy.as_j_m2()
                    != c1.post_ground().litter.enthalpy.as_j_m2()
                || c0
                    .pre_ground()
                    .soil
                    .iter()
                    .zip(&c0.post_ground().soil)
                    .any(|(pre, post)| pre.enthalpy.as_j_m2() != post.enthalpy.as_j_m2())
                || c1
                    .pre_ground()
                    .soil
                    .iter()
                    .zip(&c1.post_ground().soil)
                    .any(|(pre, post)| pre.enthalpy.as_j_m2() != post.enthalpy.as_j_m2());
            let transport_phase = receipt
                .transport_post_soil_phases()
                .expect("transport phase");
            let thermal_phase = receipt.thermal_post_soil_phases().expect("thermal phase");
            for (layer, phase) in receipt
                .transport_poststate()
                .soil
                .iter()
                .zip(&transport_phase)
            {
                assert!(layer.temperature.as_kelvin() > 273.15);
                assert_eq!(
                    phase.liquid.as_kg_m2().to_bits(),
                    layer.total_water.as_kg_m2().to_bits()
                );
                assert_eq!(phase.ice.as_kg_m2().to_bits(), 0.0_f64.to_bits());
            }
            hydraulic_liquid_movement |= thermal_phase
                .iter()
                .zip(&transport_phase)
                .any(|(pre, post)| pre.liquid.as_kg_m2() != post.liquid.as_kg_m2());

            let mut mass: Vec<_> = receipt
                .thermal_poststate()
                .soil
                .iter()
                .map(|layer| layer.total_water.as_kg_m2())
                .collect();
            let mut energy: Vec<_> = receipt
                .thermal_poststate()
                .soil
                .iter()
                .map(|layer| layer.enthalpy.as_j_m2())
                .collect();
            let gross = receipt.gross_edges().collect::<Vec<_>>();
            let edges = receipt.transport_edges().collect::<Vec<_>>();
            assert_eq!(gross.len(), edges.len());
            for (gross, edge) in gross.iter().zip(edges) {
                let edge_mass = edge.mass().as_kg_m2();
                let edge_energy = edge.enthalpy().as_j_m2();
                nonzero_hydraulic_transfer |= edge_mass > 0.0;
                nonzero_covered_transfer |=
                    edge_mass > 0.0 && (c0.pre_snow().is_some() || c1.pre_snow().is_some());
                match (gross, edge.transfer()) {
                    (
                        openwepp_hillslope_orchestrator::DirectNativeGrossEdgeSnapshot::ExternalIngress { receiver_layer, amount_m },
                        openwepp_hillslope_orchestrator::NativeGroundLiquidTransfer::ExternalIngress { receiver_layer: target, .. },
                    ) => {
                        assert_eq!(receiver_layer, target);
                        assert_eq!(edge_mass.to_bits(), (amount_m * 1000.0).to_bits());
                        assert!(edge.donor_debit_mass().is_none() && edge.donor_debit_enthalpy().is_none());
                        assert_eq!(edge.receiver_credit_mass().expect("ingress M").as_kg_m2().to_bits(), edge_mass.to_bits());
                        assert_eq!(edge.receiver_credit_enthalpy().expect("ingress H").as_j_m2().to_bits(), edge_energy.to_bits());
                        mass[*target] += edge_mass;
                        energy[*target] += edge_energy;
                    }
                    (
                        openwepp_hillslope_orchestrator::DirectNativeGrossEdgeSnapshot::Internal { donor_layer, receiver_layer, amount_m, .. },
                        openwepp_hillslope_orchestrator::NativeGroundLiquidTransfer::Internal { donor_layer: donor, receiver_layer: target, .. },
                    ) => {
                        assert_eq!((donor_layer, receiver_layer), (donor, target));
                        assert_eq!(edge_mass.to_bits(), (amount_m * 1000.0).to_bits());
                        for value in [edge.donor_debit_mass(), edge.receiver_credit_mass()] {
                            assert_eq!(value.expect("internal M").as_kg_m2().to_bits(), edge_mass.to_bits());
                        }
                        for value in [edge.donor_debit_enthalpy(), edge.receiver_credit_enthalpy()] {
                            assert_eq!(value.expect("internal H").as_j_m2().to_bits(), edge_energy.to_bits());
                        }
                        mass[*donor] -= edge_mass; mass[*target] += edge_mass;
                        energy[*donor] -= edge_energy; energy[*target] += edge_energy;
                    }
                    (
                        openwepp_hillslope_orchestrator::DirectNativeGrossEdgeSnapshot::ExternalEgress { donor_layer, amount_m, .. },
                        openwepp_hillslope_orchestrator::NativeGroundLiquidTransfer::ExternalEgress { donor_layer: donor, .. },
                    ) => {
                        assert_eq!(donor_layer, donor);
                        assert_eq!(edge_mass.to_bits(), (amount_m * 1000.0).to_bits());
                        assert_eq!(edge.donor_debit_mass().expect("egress M").as_kg_m2().to_bits(), edge_mass.to_bits());
                        assert_eq!(edge.donor_debit_enthalpy().expect("egress H").as_j_m2().to_bits(), edge_energy.to_bits());
                        assert!(edge.receiver_credit_mass().is_none() && edge.receiver_credit_enthalpy().is_none());
                        mass[*donor] -= edge_mass; energy[*donor] -= edge_energy;
                    }
                    _ => panic!("gross and caloric transport topology diverged"),
                }
            }
            for (index, layer) in receipt.transport_poststate().soil.iter().enumerate() {
                assert!((mass[index] - layer.total_water.as_kg_m2()).abs() <= 1e-9);
                assert!((energy[index] - layer.enthalpy.as_j_m2()).abs() <= 1e-6);
            }
        }
        assert!(
            nonzero_covered_transfer,
            "occupied case has a covered ground transfer"
        );
        assert!(
            nonzero_hydraulic_transfer,
            "occupied case has nonzero hydraulic mass or enthalpy transfer"
        );
        assert!(
            hydraulic_liquid_movement,
            "occupied case has hydraulic liquid movement between thermal and transport states"
        );
        assert!(
            nonzero_thermal_energy,
            "occupied case has nonzero thermal energy"
        );
    }

    #[test]
    fn shared_cold_dto_requires_nullable_keys_but_accepts_explicit_null() {
        let receipt = || serde_json::json!({"receipt_id":"zero","run_id":42,"source_id":"source","provider_id":"provider","tile_id":"tile","area_id":"area","utc_date":"2026-01-02","day_ordinal":1,"clock_ordinal":48,"start_epoch_s":86400,"end_epoch_s":88200,"phase":"dry_snow_v1","producer_profile":"EXTERNAL_HP_CALORIC_V1","caloric_model_id":"EXTERNAL_DRY_SNOW_V1","mass_kg_m2":0.0,"enthalpy_j_m2":0.0,"temperature_k":null,"receiver_lineage":"test","provenance":{"humidity_convention":"DirectVaporPressure","conversion_method":"direct","conversion_reference":"test","source_identity":"zero","support":"test-clock","units":"Pa"},"solver_witness":null});
        assert!(serde_json::from_value::<DrySnowReceipt>(receipt()).is_ok());
        for key in ["temperature_k", "solver_witness", "receipt_id"] {
            let mut value = receipt();
            value.as_object_mut().expect("receipt").remove(key);
            assert!(
                serde_json::from_value::<DrySnowReceipt>(value).is_err(),
                "{key}"
            );
        }
        let clock = || serde_json::json!({"clock_ordinal":48,"start_epoch_s":86400,"end_epoch_s":88200,"thermal_interval_id":1000,"cover_proposal_id":1001,"right_endpoint_dry_snow":null});
        assert!(serde_json::from_value::<ColdSnowClock>(clock()).is_ok());
        let mut missing = clock();
        missing
            .as_object_mut()
            .expect("clock")
            .remove("right_endpoint_dry_snow");
        assert!(serde_json::from_value::<ColdSnowClock>(missing).is_err());
    }

    #[test]
    fn common_nullable_fields_remain_required_for_v2_wire() {
        let base: serde_json::Value = serde_json::from_slice(include_bytes!(
            "../../../../tests/fixtures/native_supplied/two_days.json"
        ))
        .expect("fixture");
        let paths = [
            (
                "initial.mass_temperature_seed.litter_liquid_fraction_at_freezing",
                0_usize,
            ),
            ("days.0.root_demand.management_pltol", 1_usize),
            ("days.0.requests.0.boundary.canopy_provider_id", 2_usize),
        ];
        for (label, kind) in paths {
            let mut value = base.clone();
            match kind {
                0 => {
                    value["initial"]["mass_temperature_seed"]
                        .as_object_mut()
                        .expect(label)
                        .remove("litter_liquid_fraction_at_freezing");
                }
                1 => {
                    value["days"][0]["root_demand"]
                        .as_object_mut()
                        .expect(label)
                        .remove("management_pltol");
                }
                _ => {
                    value["days"][0]["requests"][0]["boundary"]
                        .as_object_mut()
                        .expect(label)
                        .remove("canopy_provider_id");
                }
            }
            assert!(
                validate_required_nullable_presence(&serde_json::to_vec(&value).expect(label))
                    .is_err(),
                "{label}"
            );
        }
    }

    use sha2::Digest;

    #[test]
    fn admission_classes_are_closed_and_field_stable() {
        use SuppliedNativeGroundAdmissionError as E;
        assert!(matches!(
            admission("supplied_native_v1.schema"),
            E::Schema { .. }
        ));
        assert!(matches!(
            admission("supplied_native_v1.unknown_field"),
            E::UnknownField { .. }
        ));
        assert!(matches!(
            admission("supplied_native_v1.lane"),
            E::LaneTopology { .. }
        ));
        assert!(matches!(
            admission("supplied_native_v1.binding"),
            E::Binding { .. }
        ));
        assert!(matches!(
            admission("supplied_native_v1.clock"),
            E::Clock { .. }
        ));
        assert!(matches!(
            admission("supplied_native_v1.chronology"),
            E::Chronology { .. }
        ));
        assert!(matches!(
            admission("supplied_native_v1.interval_overflow"),
            E::IntervalOverflow { .. }
        ));
        assert!(matches!(
            admission("supplied_native_v1.grid_hydraulic"),
            E::GridHydraulic { .. }
        ));
        assert!(matches!(
            admission("supplied_native_v1.initial_state"),
            E::InitialState { .. }
        ));
        assert!(matches!(
            admission("supplied_native_v1.request_identity"),
            E::RequestIdentity { .. }
        ));
        assert!(matches!(
            admission("supplied_native_v1.receipt_identity"),
            E::ReceiptIdentity { .. }
        ));
        assert!(matches!(
            admission("supplied_native_v1.rain_consistency"),
            E::RainConsistency { .. }
        ));
        assert!(matches!(
            admission("supplied_native_v1.plant_free"),
            E::PlantFree { .. }
        ));
        assert!(matches!(
            admission("supplied_native_v1.unsupported_snow"),
            E::UnsupportedSnow { .. }
        ));
        assert!(matches!(
            admission("supplied_native_v1.sink_commit"),
            E::SinkCommit { .. }
        ));
    }
    #[test]
    fn rejects_unknown_top_level_field() {
        let error =
            decode(br#"{"schema":"openwepp.supplied-native-ground","version":1,"extra":0}"#)
                .expect_err("unknown field");
        assert!(error.to_string().contains("unknown field"));
    }

    #[test]
    #[allow(
        clippy::float_cmp,
        reason = "The fixture's declared binary64 forcing value is part of the wire-contract readback."
    )]
    fn decodes_complete_two_day_fixture() {
        let input = decode(include_bytes!(
            "../../../../tests/fixtures/native_supplied/two_days.json"
        ))
        .expect("complete supplied native fixture decodes");
        validate_header(&input).expect("canonical two-day header");
        validate_warm_bare_semantics(&input).expect("canonical warm bare semantics");
        let column = initial_column(&input).expect("canonical seed conversion");
        assert_eq!(column.state.soil.len(), 2);
        let frame = initial_frame(&input).expect("native direct frame");
        assert!(frame.lanes[0].native_ground_owner.is_some());
        assert_eq!(input.days.len(), 2);
        assert_eq!(input.days[1].requests[0].forcing.lw_down_w_m2, 310.0);
    }

    #[test]
    fn complete_preflight_rejects_reviewed_later_day_and_initial_guards() {
        let base = || {
            decode(include_bytes!(
                "../../../../tests/fixtures/native_supplied/two_days.json"
            ))
            .expect("fixture")
        };
        let mut input = base();
        input.initial.native_parameters.soil_porosity.pop();
        assert!(validate_header(&input).is_err());
        let mut input = base();
        input.plant_free.initial.demand_witness.atmospheric_kind = "invalid".into();
        assert!(validate_warm_bare_semantics(&input).is_err());
        let mut input = base();
        input.initial.provenance.source_uri = "café".into();
        input.initial.provenance.method = "méthode".into();
        assert!(validate_warm_bare_semantics(&input).is_ok());
        input.initial.provenance.method = "me\u{301}thode".into();
        assert!(validate_warm_bare_semantics(&input).is_err());
        let mut input = base();
        input.days[1].rain_receipts[0].temperature_k = 200.0;
        assert!(validate_canonical_receipts(&input).is_err());
        let mut input = base();
        let boundary = &mut input.days[1].requests[0].boundary;
        boundary.reference_height_m = boundary.displacement_m + boundary.momentum_roughness_m;
        assert!(validate_canonical_requests(&input).is_err());
    }

    #[test]
    fn complete_preflight_keeps_plant_clock_and_vector_classes_distinct() {
        let base = || {
            decode(include_bytes!(
                "../../../../tests/fixtures/native_supplied/two_days.json"
            ))
            .expect("fixture")
        };
        let mut input = base();
        input.run_binding.epoch_utc = "2026-01-01T01:00:00Z".into();
        assert_eq!(validate_header(&input), Err("supplied_native_v1.clock"));

        let mut input = base();
        input.lane.lane_id = 1;
        assert_eq!(
            validate_header(&input),
            Err("supplied_native_v1.lane_topology")
        );

        let mut input = base();
        input.days[1].plant_free_day.binding.area_id = "foreign".into();
        assert_eq!(
            validate_warm_bare_semantics(&input),
            Err("supplied_native_v1.plant_free")
        );
        let mut input = base();
        input.days[1].plant_free_day.provenance.assumptions.clear();
        assert_eq!(
            validate_warm_bare_semantics(&input),
            Err("supplied_native_v1.plant_free")
        );
        let mut input = base();
        input.days[1]
            .plant_free_day
            .litter
            .geometry_source_id
            .clear();
        assert_eq!(
            validate_warm_bare_semantics(&input),
            Err("supplied_native_v1.plant_free")
        );
        let mut input = base();
        input
            .plant_free
            .initial
            .demand_witness
            .provenance
            .assumptions
            .clear();
        assert_eq!(
            validate_warm_bare_semantics(&input),
            Err("supplied_native_v1.plant_free")
        );

        let mut input = base();
        input.initial.native_parameters.soil_depth_m.pop();
        assert!(validate_warm_bare_semantics(&input).is_err());
        let mut input = base();
        input.initial.native_parameters.soil_porosity.pop();
        assert!(validate_warm_bare_semantics(&input).is_err());
        let mut input = base();
        input
            .initial
            .native_parameters
            .soil_solid_heat_capacity_j_m3_k
            .pop();
        assert!(validate_warm_bare_semantics(&input).is_err());
        let mut input = base();
        input.initial.native_parameters.soil_suction_m.pop();
        assert!(validate_warm_bare_semantics(&input).is_err());
        let mut input = base();
        input.initial.native_parameters.soil_b.pop();
        assert!(validate_warm_bare_semantics(&input).is_err());
        let mut input = base();
        input.initial.native_parameters.soil_solid_k_w_m_k.pop();
        assert!(validate_warm_bare_semantics(&input).is_err());
        let mut input = base();
        input.initial.native_parameters.soil_dry_k_w_m_k.pop();
        assert!(validate_warm_bare_semantics(&input).is_err());
        let mut input = base();
        input
            .initial
            .mass_temperature_seed
            .soil_total_water_kg_m2
            .pop();
        assert!(validate_warm_bare_semantics(&input).is_err());
        let mut input = base();
        input.initial.mass_temperature_seed.soil_temperature_k.pop();
        assert!(validate_warm_bare_semantics(&input).is_err());
        let mut input = base();
        input.hydraulics.layers.pop();
        assert!(validate_warm_bare_semantics(&input).is_err());
    }

    #[test]
    fn canonical_caloric_receipt_tolerance_is_delegated_to_native_validator() {
        let base = || {
            decode(include_bytes!(
                "../../../../tests/fixtures/native_supplied/two_days.json"
            ))
            .expect("fixture")
        };
        let mut accepted = base();
        let receipt = &mut accepted.days[0].rain_receipts[0];
        receipt.rain_rate_kg_m2_s = 0.0001;
        receipt.mass_kg_m2 = receipt.rain_rate_kg_m2_s * 3600.0;
        receipt.temperature_k = 280.0;
        receipt.enthalpy_j_m2 = 130_497.588 + 0.001;
        assert!(validate_canonical_receipts(&accepted).is_ok());

        let mut rejected = accepted;
        rejected.days[0].rain_receipts[0].enthalpy_j_m2 += 0.01;
        assert!(validate_canonical_receipts(&rejected).is_err());
    }

    #[test]
    #[allow(
        clippy::float_cmp,
        reason = "These asserted zero and changed values verify exact declared supplied fields."
    )]
    fn projects_two_supplied_days_without_reseeding_hydraulics() {
        let input = decode(include_bytes!(
            "../../../../tests/fixtures/native_supplied/two_days.json"
        ))
        .expect("fixture decodes");
        let first = day_packet(&input, 0).expect("first packet");
        let second = day_packet(&input, 1).expect("second packet");
        assert_eq!(
            (
                first.calendar.year,
                first.calendar.month,
                first.calendar.day_of_month
            ),
            (2026, 1, 1)
        );
        assert_eq!(
            (
                second.calendar.year,
                second.calendar.month,
                second.calendar.day_of_month
            ),
            (2026, 1, 2)
        );
        let first_native = first.native_ground_day_input.expect("native first");
        let second_native = second.native_ground_day_input.expect("native second");
        assert_eq!(first_native.requests.len(), 24);
        assert_eq!(first_native.rain_receipts.len(), 24);
        assert_ne!(
            first_native.requests[0].forcing.lw_down_w_m2,
            second_native.requests[0].forcing.lw_down_w_m2
        );
        assert!(first.percolation_inputs.is_some());
        assert!(first.subsurface_compute_inputs.is_some());
        assert!(second.percolation_inputs.is_none());
        assert!(second.subsurface_compute_inputs.is_none());
        assert_eq!(first_native.root_demand.root_depth_m.as_meters(), 0.0);
        assert_eq!(first_native.root_demand.lai.as_f64(), 0.0);
    }

    #[test]
    fn rejects_hydraulic_seed_mismatch_and_nonfinite_forcing() {
        let mut input = decode(include_bytes!(
            "../../../../tests/fixtures/native_supplied/two_days.json"
        ))
        .expect("fixture decodes");
        input.hydraulics.layers[0].theta_m = 0.041;
        assert!(day_packet(&input, 0).is_err());
        input.hydraulics.layers[0].theta_m = 0.04;
        input.days[0].requests[0].forcing.lw_down_w_m2 = f64::NAN;
        assert!(day_packet(&input, 0).is_err());
    }

    #[test]
    fn rejects_nonzero_plant_free_declarations() {
        let mut input = decode(include_bytes!(
            "../../../../tests/fixtures/native_supplied/two_days.json"
        ))
        .expect("fixture");
        input.days[0].plant_free_day.state.lai_1 = 0.1;
        assert!(qualified_plant_free(&input.days[0].plant_free_day).is_err());
        input.days[0].plant_free_day.state.lai_1 = 0.0;
        input.days[0].plant_free_day.demand_witness.withdrawal_m = 0.1;
        assert!(qualified_plant_free(&input.days[0].plant_free_day).is_err());
        input.days[0].plant_free_day.demand_witness.withdrawal_m = 0.0;
        input.days[0].plant_free_day.carried_ws_1 = 0.9;
        assert!(qualified_plant_free(&input.days[0].plant_free_day).is_err());
        input.days[0].plant_free_day.carried_ws_1 = 1.0;
        input.days[0].plant_free_day.litter.unchanged = false;
        assert!(qualified_plant_free(&input.days[0].plant_free_day).is_err());
        input.days[0].plant_free_day.litter.unchanged = true;
        input.days[0].plant_free_day.demand_witness.atmospheric_kind = "bogus".into();
        assert!(qualified_plant_free(&input.days[0].plant_free_day).is_err());
        input.days[0].plant_free_day.demand_witness.atmospheric_kind = "pt".into();
        input.days[0].plant_free_day.provenance.assumptions[0] = "e\u{301}".into();
        assert!(qualified_plant_free(&input.days[0].plant_free_day).is_err());
        let valid = decode(include_bytes!(
            "../../../../tests/fixtures/native_supplied/two_days.json"
        ))
        .expect("valid");
        let base = qualified_plant_free(&valid.days[0].plant_free_day)
            .expect("proof")
            .declaration()
            .clone();
        let mut state = base.clone();
        state.state.root_biomass_kg_m2 = 0.1;
        assert!(openwepp_hillslope_orchestrator::supplied_native_contract::QualifiedPlantFreeDay::try_new(state).is_err());
        let mut operation = base.clone();
        operation.operations.harvest_kg_m2 = 0.1;
        assert!(openwepp_hillslope_orchestrator::supplied_native_contract::QualifiedPlantFreeDay::try_new(operation).is_err());
        let mut tissue = base.clone();
        tissue.tissues.outgoing_leaf_kg_m2 = 0.1;
        assert!(openwepp_hillslope_orchestrator::supplied_native_contract::QualifiedPlantFreeDay::try_new(tissue).is_err());
        let mut demand = base.clone();
        demand.demand_witness.transpiration_m = 0.1;
        assert!(openwepp_hillslope_orchestrator::supplied_native_contract::QualifiedPlantFreeDay::try_new(demand).is_err());
    }

    #[test]
    fn qualified_plant_free_rejects_every_zero_numeric_field() {
        let document: serde_json::Value = serde_json::from_slice(include_bytes!(
            "../../../../tests/fixtures/native_supplied/two_days.json"
        ))
        .expect("json");
        let base = document
            .pointer("/days/0/plant_free_day")
            .expect("plant")
            .clone();
        for path in [
            "/state/pai_1",
            "/state/lai_1",
            "/state/root_depth_m",
            "/state/root_biomass_kg_m2",
            "/state/live_biomass_kg_m2",
            "/state/standing_biomass_kg_m2",
            "/state/flat_biomass_kg_m2",
            "/state/pending_leaf_kg_m2",
            "/state/pending_needle_kg_m2",
            "/state/pending_fine_woody_kg_m2",
            "/state/growth_state_projection_1",
            "/operations/allocation_kg_m2",
            "/operations/gross_senescence_kg_m2",
            "/operations/decomposition_kg_m2",
            "/operations/harvest_kg_m2",
            "/operations/cut_kg_m2",
            "/operations/graze_kg_m2",
            "/operations/burn_kg_m2",
            "/operations/removal_kg_m2",
            "/tissues/incoming_leaf_kg_m2",
            "/tissues/outgoing_leaf_kg_m2",
            "/tissues/incoming_needle_kg_m2",
            "/tissues/outgoing_needle_kg_m2",
            "/tissues/incoming_fine_woody_kg_m2",
            "/tissues/outgoing_fine_woody_kg_m2",
            "/demand_witness/root_depth_m",
            "/demand_witness/lai_1",
            "/demand_witness/ep_m",
            "/demand_witness/transpiration_m",
            "/demand_witness/withdrawal_m",
        ] {
            let mut candidate = base.clone();
            *candidate.pointer_mut(path).expect("field") = serde_json::json!(1.0);
            let raw: openwepp_hillslope_orchestrator::supplied_native_contract::PlantFreeDay =
                serde_json::from_value(candidate).expect("core raw");
            assert!(matches!(openwepp_hillslope_orchestrator::supplied_native_contract::QualifiedPlantFreeDay::try_new(raw), Err(openwepp_hillslope_orchestrator::supplied_native_contract::QualifiedPlantFreeDayError::Invalid { field: "supplied_native_v1.plant_free" })));
        }
    }

    #[test]
    fn qualified_plant_free_accepts_and_preserves_negative_zero() {
        let mut declaration = qualified_plant_free(
            &decode(include_bytes!(
                "../../../../tests/fixtures/native_supplied/two_days.json"
            ))
            .expect("fixture")
            .days[0]
                .plant_free_day,
        )
        .expect("base proof")
        .declaration()
        .clone();
        declaration.state.pai_1 = -0.0;
        declaration.demand_witness.ep_m = -0.0;
        let qualified = openwepp_hillslope_orchestrator::supplied_native_contract::QualifiedPlantFreeDay::try_new(declaration)
            .expect("numeric zero accepts signed zero");
        assert_eq!(
            qualified.declaration().state.pai_1.to_bits(),
            (-0.0_f64).to_bits()
        );
        assert_eq!(
            qualified.declaration().demand_witness.ep_m.to_bits(),
            (-0.0_f64).to_bits()
        );
    }

    #[test]
    fn qualified_plant_free_constructor_rejects_all_contract_guards() {
        use openwepp_hillslope_orchestrator::supplied_native_contract::{
            QualifiedPlantFreeDay, QualifiedPlantFreeDayError,
        };

        let base = qualified_plant_free(
            &decode(include_bytes!(
                "../../../../tests/fixtures/native_supplied/two_days.json"
            ))
            .expect("fixture")
            .days[0]
                .plant_free_day,
        )
        .expect("base proof")
        .declaration()
        .clone();
        let rejects = |candidate| {
            assert!(matches!(
                QualifiedPlantFreeDay::try_new(candidate),
                Err(QualifiedPlantFreeDayError::Invalid {
                    field: "supplied_native_v1.plant_free"
                })
            ));
        };
        let mutators: [fn(
            &mut openwepp_hillslope_orchestrator::supplied_native_contract::PlantFreeDay,
        ); 27] = [
            |d: &mut openwepp_hillslope_orchestrator::supplied_native_contract::PlantFreeDay| {
                d.litter.material_source_id.clear();
            },
            |d| d.litter.geometry_source_id.clear(),
            |d| d.litter.dry_capacity_source_id.clear(),
            |d| d.litter.unchanged = false,
            |d| d.demand_witness.atmospheric_kind = "invalid".into(),
            |d| d.binding.source_id.clear(),
            |d| d.binding.provider_id.clear(),
            |d| d.binding.tile_id.clear(),
            |d| d.binding.area_id.clear(),
            |d| d.provenance.producer_id.clear(),
            |d| d.provenance.source_uri.clear(),
            |d| d.provenance.method.clear(),
            |d| d.provenance.assumptions.clear(),
            |d| d.litter.provenance.producer_id.clear(),
            |d| d.litter.provenance.source_uri.clear(),
            |d| d.litter.provenance.method.clear(),
            |d| d.litter.provenance.assumptions.clear(),
            |d| d.demand_witness.provenance.producer_id.clear(),
            |d| d.demand_witness.provenance.source_uri.clear(),
            |d| d.demand_witness.provenance.method.clear(),
            |d| d.demand_witness.provenance.assumptions.clear(),
            |d| d.binding.calendar = "invalid".into(),
            |d| d.binding.epoch_utc = "2026-01-01T01:00:00Z".into(),
            |d| d.utc_date = "not-a-date".into(),
            |d| d.utc_date = "2026-01-02".into(),
            |d| d.support_end_epoch_s -= 1,
            |d| d.support_start_epoch_s = 1,
        ];
        for mutate in mutators {
            let mut candidate = base.clone();
            mutate(&mut candidate);
            rejects(candidate);
        }
        let mut overflow = base.clone();
        overflow.support_start_epoch_s = u64::MAX;
        overflow.support_end_epoch_s = u64::MAX;
        rejects(overflow);

        let mut empty_item = base.clone();
        empty_item.provenance.assumptions[0].clear();
        rejects(empty_item);
        let mut litter_empty_item = base.clone();
        litter_empty_item.litter.provenance.assumptions[0].clear();
        rejects(litter_empty_item);
        let mut demand_empty_item = base.clone();
        demand_empty_item.demand_witness.provenance.assumptions[0].clear();
        rejects(demand_empty_item);
        let mut malformed_epoch = base.clone();
        malformed_epoch.binding.epoch_utc = "not-an-epoch".into();
        rejects(malformed_epoch);
        let mut nonfinite = base.clone();
        nonfinite.state.pai_1 = f64::NAN;
        rejects(nonfinite);

        let mut prose = base;
        prose.provenance.source_uri = "https://example.invalid/caf\u{e9}".into();
        prose.provenance.method = "m\u{e9}thode".into();
        prose.provenance.assumptions = vec!["r\u{e9}sum\u{e9}".into()];
        assert!(QualifiedPlantFreeDay::try_new(prose).is_ok());
    }

    #[test]
    #[allow(
        clippy::float_cmp,
        clippy::too_many_lines,
        reason = "This atomic transaction witness intentionally retains exact binary64 custody checks in one ordered scenario."
    )]
    fn executes_two_supplied_packets_through_the_native_owner() {
        let mut input = decode(include_bytes!(
            "../../../../docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/positive-rain-input.json"
        ))
        .expect("fixture decodes");
        // Mechanical owner/cursor custody only: preserve this test's unique
        // supplied identities and provenance while using the prospectively
        // selected continuous positive-ingress thermal regime.
        for day in &mut input.days {
            day.wb14.storage_capacity_m = 0.0001;
            day.wb14.provenance.assumptions.push(
                "test-only continuous positive ingress: 0.0001 m daily WB14 storage cap; historical JSON unchanged"
                    .to_string(),
            );
            for request in &mut day.requests {
                request.forcing.boundary_temperature_k = 280.0;
                request.forcing.specific_humidity_kg_kg = 0.001;
                request.forcing.sw_direct_vis_w_m2 = 0.0;
                request.forcing.sw_diffuse_vis_w_m2 = 0.0;
                request.forcing.sw_direct_nir_w_m2 = 0.0;
                request.forcing.sw_diffuse_nir_w_m2 = 0.0;
                request.forcing.lw_down_w_m2 = 348.532_965_888;
                request.forcing.rain_kg_m2_s = 0.0;
            }
            for receipt in &mut day.rain_receipts {
                receipt.rain_rate_kg_m2_s = 10.0 / 3600.0;
                receipt.mass_kg_m2 = 10.0;
                receipt.enthalpy_j_m2 = 10.0 * 333_600.0;
                receipt.temperature_k = 273.15;
            }
        }
        let canonical_parameters = initial_column(&input).expect("canonical column").parameters;
        let mut frame = initial_frame(&input).expect("frame");
        let packets = (0..2)
            .map(|day| day_packet(&input, day).expect("packet"))
            .collect::<Vec<_>>();
        let envelopes = (0..2)
            .map(|day| day_envelope(&input, day).expect("envelope"))
            .collect::<Vec<_>>();
        let proofs = input
            .days
            .iter()
            .map(|day| qualified_plant_free(&day.plant_free_day).expect("qualified plant free"))
            .collect::<Vec<_>>();
        let mut no_owner = frame.clone();
        no_owner.lanes[0].native_ground_owner = None;
        let executor = openwepp_hillslope_orchestrator::DirectFrameExecutor::new(
            openwepp_hillslope_orchestrator::DirectExecutorMode::ProductionDirect,
        );
        let mut bad_ws = frame.clone();
        bad_ws.lanes[0].plant_water_stress = 0.5;
        let bad_ws_before = bad_ws.clone();
        assert!(matches!(
            executor.run_supplied_native_daily_packet(
                &mut bad_ws,
                &packets[0],
                &proofs[0],
                &envelopes[0]
            ),
            Err(
                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.prior_ws"
                }
            )
        ));
        assert_eq!(bad_ws, bad_ws_before);
        let mut late_packet = packets[0].clone();
        late_packet
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .requests[23]
            .forcing
            .lw_down_w_m2 = f64::NAN;
        let mut late_wire = serde_json::to_value(&envelopes[0]).expect("valid envelope wire");
        late_wire["requests"][23]["forcing"]["lw_down_w_m2"] = 123.0.into();
        let late_envelope: openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeDayEnvelope =
            serde_json::from_value(late_wire).expect("unchecked typed wire mutation");
        let late_before = frame.clone();
        assert!(
            executor
                .run_supplied_native_daily_packet(
                    &mut frame,
                    &late_packet,
                    &proofs[0],
                    &late_envelope
                )
                .is_err()
        );
        assert_eq!(frame, late_before);
        let mut nonzero_root = packets[0].clone();
        nonzero_root
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .root_demand
            .root_depth_m = openwepp_unit_boundary::WaterDepthMeters::try_new(0.1).expect("depth");
        let nonzero_root_before = frame.clone();
        assert!(matches!(
            executor.run_supplied_native_daily_packet(
                &mut frame,
                &nonzero_root,
                &proofs[0],
                &envelopes[0]
            ),
            Err(
                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.plant_free_binding"
                }
            )
        ));
        assert_eq!(frame, nonzero_root_before);
        let mut nonzero_lai = packets[0].clone();
        nonzero_lai
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .root_demand
            .lai = openwepp_unit_boundary::FiniteDimensionless::try_new(0.1).expect("lai");
        let nonzero_lai_before = frame.clone();
        assert!(matches!(
            executor.run_supplied_native_daily_packet(
                &mut frame,
                &nonzero_lai,
                &proofs[0],
                &envelopes[0]
            ),
            Err(
                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.plant_free_binding"
                }
            )
        ));
        assert_eq!(frame, nonzero_lai_before);
        let mut partial = initial_frame(&input).expect("partial frame");
        let request = packets[0]
            .native_ground_day_input
            .as_ref()
            .expect("packet")
            .requests[0]
            .clone();
        partial.lanes[0]
            .native_ground_owner
            .as_mut()
            .expect("owner")
            .consumer
            .consume(&request)
            .expect("one consumed hour");
        let partial_before = partial.clone();
        assert!(matches!(
            executor.run_supplied_native_daily_packet(
                &mut partial,
                &packets[0],
                &proofs[0],
                &envelopes[0]
            ),
            Err(
                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.partial_cursor"
                }
            )
        ));
        assert_eq!(partial, partial_before);
        let no_owner_before = no_owner.clone();
        assert!(matches!(
            executor.run_supplied_native_daily_packet(
                &mut no_owner,
                &packets[0],
                &proofs[0],
                &envelopes[0]
            ),
            Err(
                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.owner"
                }
            )
        ));
        assert_eq!(no_owner, no_owner_before);
        let mut source_for_first = envelopes[0].clone();
        let first = executor
            .run_supplied_native_daily_packet(
                &mut frame,
                &packets[0],
                &proofs[0],
                &source_for_first,
            )
            .expect("first native packet");
        let retained_first_envelope = first.envelope().clone();
        source_for_first.identity.utc_date = "2026-01-03".into();
        assert_eq!(first.envelope(), &retained_first_envelope);
        let replay_before = frame.clone();
        assert!(matches!(
            executor.run_supplied_native_daily_packet(
                &mut frame,
                &packets[0],
                &proofs[0],
                &envelopes[0]
            ),
            Err(
                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.day_cursor" | "supplied_native_v1.receipt_identity"
                }
            )
        ));
        assert_eq!(frame, replay_before);
        let foreign_before = frame.clone();
        assert!(matches!(
            executor.run_supplied_native_daily_packet(
                &mut frame,
                &packets[1],
                &proofs[1],
                &envelopes[0]
            ),
            Err(
                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.envelope_packet"
                }
            )
        ));
        assert_eq!(frame, foreign_before);
        let mut recycled_receipts = envelopes[1].rain_receipts().to_vec();
        recycled_receipts[0].receipt_id = envelopes[0].rain_receipts()[0].receipt_id.clone();
        let recycled_envelope = openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeDayEnvelope::try_new(
            envelopes[1].binding.clone(), envelopes[1].identity.clone(), envelopes[1].forcing_source.clone(),
            envelopes[1].requests().to_vec(), recycled_receipts,
        ).expect("cross-day recycled envelope");
        let recycled_before = frame.clone();
        assert!(matches!(
            executor.run_supplied_native_daily_packet(
                &mut frame,
                &packets[1],
                &proofs[1],
                &recycled_envelope
            ),
            Err(
                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.receipt_identity"
                }
            )
        ));
        assert_eq!(frame, recycled_before);
        let mut mutable_source_copy = envelopes[1].clone();
        mutable_source_copy.identity.utc_date = "2026-01-03".into();
        let source_copy_before = frame.clone();
        assert!(
            executor
                .run_supplied_native_daily_packet(
                    &mut frame,
                    &packets[1],
                    &proofs[1],
                    &mutable_source_copy
                )
                .is_err()
        );
        assert_eq!(frame, source_copy_before);
        assert_eq!(
            frame.lanes[0]
                .native_ground_owner
                .as_ref()
                .expect("owner")
                .consumer
                .last_identity()
                .expect("cursor")
                .interval_id,
            24
        );
        assert_eq!(
            frame.lanes[0]
                .native_ground_owner
                .as_ref()
                .expect("owner")
                .consumer
                .last_end_time_s(),
            Some(86_400.0)
        );
        let mut mutated_run = frame.clone();
        mutated_run.identity.run_id = 43;
        let mutated_run_before = mutated_run.clone();
        assert!(matches!(
            executor.run_supplied_native_daily_packet(
                &mut mutated_run,
                &packets[1],
                &proofs[1],
                &envelopes[1]
            ),
            Err(
                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.binding_anchor"
                        | "supplied_native_v1.envelope_packet"
                        | "supplied_native_v1.plant_free_binding"
                }
            )
        ));
        assert_eq!(mutated_run, mutated_run_before);
        let mut mutated_area = frame.clone();
        mutated_area.lanes[0].area_m2 = 9.0;
        let mutated_area_before = mutated_area.clone();
        assert!(matches!(
            executor.run_supplied_native_daily_packet(
                &mut mutated_area,
                &packets[1],
                &proofs[1],
                &envelopes[1]
            ),
            Err(
                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.plant_free_binding"
                        | "supplied_native_v1.binding_anchor"
                }
            )
        ));
        assert_eq!(mutated_area, mutated_area_before);
        let mut shifted_raw = proofs[1].declaration().clone();
        shifted_raw.binding.epoch_utc = "2026-01-02T00:00:00Z".into();
        shifted_raw.utc_date = "2026-01-03".into();
        let shifted_proof = openwepp_hillslope_orchestrator::supplied_native_contract::QualifiedPlantFreeDay::try_new(shifted_raw).expect("shifted proof");
        let mut shifted_packet = packets[1].clone();
        shifted_packet.calendar.day_of_month = 3;
        shifted_packet.calendar.julian_day = 3;
        let shifted_before = frame.clone();
        assert!(matches!(
            executor.run_supplied_native_daily_packet(
                &mut frame,
                &shifted_packet,
                &shifted_proof,
                &envelopes[1]
            ),
            Err(
                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.binding_anchor"
                        | "supplied_native_v1.envelope_packet"
                }
            )
        ));
        assert_eq!(frame, shifted_before);
        let mut changed_litter_raw = proofs[1].declaration().clone();
        changed_litter_raw.litter.geometry_source_id = "other-litter-geometry".into();
        let changed_litter = openwepp_hillslope_orchestrator::supplied_native_contract::QualifiedPlantFreeDay::try_new(changed_litter_raw)
            .expect("individually valid changed litter declaration");
        let changed_litter_before = frame.clone();
        assert!(matches!(
            executor.run_supplied_native_daily_packet(
                &mut frame,
                &packets[1],
                &changed_litter,
                &envelopes[1]
            ),
            Err(
                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.litter_anchor"
                }
            )
        ));
        assert_eq!(frame, changed_litter_before);
        let second = executor
            .run_supplied_native_daily_packet(&mut frame, &packets[1], &proofs[1], &envelopes[1])
            .expect("second native packet");
        assert_eq!(first.day_index(), 0);
        assert_eq!(second.day_index(), 1);
        assert_eq!(first.lane_id(), 0);
        assert_eq!(first.run_id(), 42);
        assert_eq!(first.area_m2().to_bits(), 123.5_f64.to_bits());
        assert_eq!(frame.lanes[0].area_m2, input.run_binding.area_m2);
        assert_eq!(first.receipt_count(), 24);
        assert_eq!(first.receipt_snapshots().len(), 24);
        assert_eq!(
            first.initial_state().soil.len(),
            first.initial_soil_phases().len()
        );
        assert_eq!(
            first.final_state().soil.len(),
            first.final_soil_phases().len()
        );
        assert_eq!(
            second.final_state(),
            frame.lanes[0]
                .native_ground_owner
                .as_ref()
                .expect("committed owner")
                .consumer
                .state()
        );
        for receipt in first.receipt_snapshots() {
            assert!(receipt.request().duration_s.is_finite());
            assert!(receipt.thermal_receipt().q_lw.is_finite());
            assert_eq!(
                receipt.thermal_prestate().soil.len(),
                receipt
                    .thermal_pre_soil_phases()
                    .expect("sealed pre phases")
                    .len()
            );
            assert_eq!(
                receipt
                    .thermal_pre_soil_phases()
                    .expect("sealed pre phases"),
                openwepp_hillslope_orchestrator::project_native_ground_soil_phases(
                    receipt.thermal_prestate(),
                    &canonical_parameters,
                )
                .expect("canonical pre projection")
            );
            assert_eq!(
                receipt.thermal_poststate().soil.len(),
                receipt
                    .thermal_post_soil_phases()
                    .expect("sealed post phases")
                    .len()
            );
            assert_eq!(
                receipt
                    .thermal_post_soil_phases()
                    .expect("sealed post phases"),
                openwepp_hillslope_orchestrator::project_native_ground_soil_phases(
                    receipt.thermal_poststate(),
                    &canonical_parameters,
                )
                .expect("canonical post projection")
            );
            assert_eq!(receipt.transport_edges().len(), receipt.gross_edge_count());
            assert_eq!(receipt.gross_edges().len(), receipt.gross_edge_count());
            let wb14 = receipt.wb14_partition();
            assert!(wb14.ingress_mass.as_kg_m2().is_finite());
            assert!(wb14.infiltration_mass.as_kg_m2().is_finite());
            assert!(wb14.retention_mass.as_kg_m2().is_finite());
            assert!(wb14.runoff_mass.as_kg_m2().is_finite());
            assert!(wb14.ingress_energy.as_j_m2().is_finite());
            assert!(wb14.infiltration_energy.as_j_m2().is_finite());
            assert!(wb14.retention_energy.as_j_m2().is_finite());
            assert!(wb14.runoff_energy.as_j_m2().is_finite());
        }
        let hourly = first.receipt_snapshots().collect::<Vec<_>>();
        assert!(
            packets[0]
                .native_ground_day_input
                .as_ref()
                .expect("packet")
                .rain_receipts
                .iter()
                .all(|rain| rain.mass.as_kg_m2() > 0.0)
        );
        let daily_infiltration = hourly
            .iter()
            .map(|receipt| receipt.wb14_partition().infiltration_mass.as_kg_m2())
            .sum::<f64>();
        assert!(daily_infiltration > 0.0 && daily_infiltration <= 0.1 + 1e-12);
        assert!(
            hourly
                .iter()
                .any(|receipt| receipt.wb14_partition().runoff_mass.as_kg_m2() > 0.0)
        );
        assert!(
            hourly
                .iter()
                .any(|receipt| receipt.transport_poststate() != receipt.thermal_poststate())
        );
        for pair in hourly.windows(2) {
            assert_eq!(pair[0].transport_poststate(), pair[1].thermal_prestate());
            assert_eq!(
                pair[0]
                    .transport_post_soil_phases()
                    .expect("transport phases"),
                openwepp_hillslope_orchestrator::project_native_ground_soil_phases(
                    pair[0].transport_poststate(),
                    &canonical_parameters,
                )
                .expect("canonical transport phases")
            );
        }
        assert_eq!(hourly[23].transport_poststate(), first.final_state());
        assert_eq!(second.receipt_count(), 24);
        assert_eq!(
            frame.lanes[0]
                .native_ground_owner
                .as_ref()
                .expect("owner")
                .consumer
                .last_identity()
                .expect("cursor")
                .interval_id,
            48
        );
        assert_eq!(
            frame.lanes[0]
                .native_ground_owner
                .as_ref()
                .expect("owner")
                .consumer
                .last_end_time_s(),
            Some(172_800.0)
        );
        assert!(
            second
                .inventory()
                .accepted_piece_counts()
                .iter()
                .all(|count| *count > 0)
        );
        let first_sink =
            openwepp_hillslope_output::native_daily_sink::render_native_daily_sink(&first)
                .expect("first sealed result renders as native sink");
        assert_eq!(
            first_sink,
            openwepp_hillslope_output::native_daily_sink::render_native_daily_sink(&first)
                .expect("same sealed result is deterministic")
        );
        assert!(!String::from_utf8_lossy(&first_sink).contains("accepted_steps"));
        let second_sink =
            openwepp_hillslope_output::native_daily_sink::render_native_daily_sink(&second)
                .expect("second sealed result renders as native sink");
        let first_json: serde_json::Value =
            serde_json::from_slice(&first_sink).expect("first sink json");
        assert_eq!(first_json["schema"], "openwepp.native-daily-sink");
        assert_eq!(
            first_json["diagnostics"]["hourly"]
                .as_array()
                .expect("hours")
                .len(),
            24
        );
        assert_eq!(
            first_json["diagnostics"]["hourly"][23]["post_state"],
            first_json["final_state"]
        );
        if let Some(dir) = std::env::var_os("OPENWEPP_NATIVE_SINK_EVIDENCE_DIR") {
            std::fs::create_dir_all(&dir).expect("create requested evidence directory");
            std::fs::write(
                std::path::Path::new(&dir).join("two-days-day-0.json"),
                &first_sink,
            )
            .expect("write requested day zero sink evidence");
            std::fs::write(
                std::path::Path::new(&dir).join("two-days-day-1.json"),
                &second_sink,
            )
            .expect("write requested day one sink evidence");
            let raw_counts = serde_json::json!({"sinks":[
                {"sink_id": first_json["sink_id"].clone(), "sink_sha256": format!("{:x}", sha2::Sha256::digest(&first_sink)), "accepted_steps": first.inventory().accepted_piece_counts()},
                {"sink_id": serde_json::from_slice::<serde_json::Value>(&second_sink).expect("second sink json")["sink_id"].clone(), "sink_sha256": format!("{:x}", sha2::Sha256::digest(&second_sink)), "accepted_steps": second.inventory().accepted_piece_counts()}
            ]});
            std::fs::write(
                std::path::Path::new(&dir).join("two-days-accepted-steps-raw.json"),
                serde_json::to_vec(&raw_counts).expect("serialize sealed accepted counts"),
            )
            .expect("write requested accepted-count evidence");
        }
        let mut changed_frame = initial_frame(&input).expect("changed frame");
        let _ = executor
            .run_supplied_native_daily_packet(
                &mut changed_frame,
                &packets[0],
                &proofs[0],
                &envelopes[0],
            )
            .expect("changed day one");
        let mut changed_input = decode(include_bytes!(
            "../../../../tests/fixtures/native_supplied/two_days.json"
        ))
        .expect("changed fixture");
        for day in &mut changed_input.days {
            day.wb14.storage_capacity_m = 0.0001;
            for request in &mut day.requests {
                request.forcing.boundary_temperature_k = 280.0;
                request.forcing.specific_humidity_kg_kg = 0.001;
                request.forcing.sw_direct_vis_w_m2 = 0.0;
                request.forcing.sw_diffuse_vis_w_m2 = 0.0;
                request.forcing.sw_direct_nir_w_m2 = 0.0;
                request.forcing.sw_diffuse_nir_w_m2 = 0.0;
                request.forcing.lw_down_w_m2 = 348.532_965_888;
                request.forcing.rain_kg_m2_s = 0.0;
            }
            for receipt in &mut day.rain_receipts {
                receipt.rain_rate_kg_m2_s = 10.0 / 3600.0;
                receipt.mass_kg_m2 = 10.0;
                receipt.enthalpy_j_m2 = 10.0 * 333_600.0;
                receipt.temperature_k = 273.15;
            }
        }
        changed_input.days[1].requests[0].forcing.lw_down_w_m2 += 10.0;
        let changed_packet = day_packet(&changed_input, 1).expect("changed packet");
        let changed_envelope = day_envelope(&changed_input, 1).expect("changed envelope");
        let changed = executor
            .run_supplied_native_daily_packet(
                &mut changed_frame,
                &changed_packet,
                &proofs[1],
                &changed_envelope,
            )
            .expect("changed day two");
        assert_ne!(
            second.inventory().final_enthalpy_j_m2(),
            changed.inventory().final_enthalpy_j_m2()
        );
    }

    #[test]
    fn dry_two_day_control_still_executes_and_renders_native_sinks() {
        let input = decode(include_bytes!(
            "../../../../tests/fixtures/native_supplied/two_days.json"
        ))
        .expect("dry control fixture");
        let mut frame = initial_frame(&input).expect("dry control frame");
        let packets = (0..2)
            .map(|day| day_packet(&input, day).expect("dry packet"))
            .collect::<Vec<_>>();
        let envelopes = (0..2)
            .map(|day| day_envelope(&input, day).expect("dry envelope"))
            .collect::<Vec<_>>();
        let proofs = input
            .days
            .iter()
            .map(|day| qualified_plant_free(&day.plant_free_day).expect("dry proof"))
            .collect::<Vec<_>>();
        let executor = openwepp_hillslope_orchestrator::DirectFrameExecutor::new(
            openwepp_hillslope_orchestrator::DirectExecutorMode::ProductionDirect,
        );
        let first = executor
            .run_supplied_native_daily_packet(&mut frame, &packets[0], &proofs[0], &envelopes[0])
            .expect("dry first");
        let second = executor
            .run_supplied_native_daily_packet(&mut frame, &packets[1], &proofs[1], &envelopes[1])
            .expect("dry second");
        let first_sink =
            openwepp_hillslope_output::native_daily_sink::render_native_daily_sink(&first)
                .expect("dry first sink");
        let second_sink =
            openwepp_hillslope_output::native_daily_sink::render_native_daily_sink(&second)
                .expect("dry second sink");
        if let Some(dir) = std::env::var_os("OPENWEPP_NATIVE_SINK_EVIDENCE_DIR") {
            std::fs::write(
                std::path::Path::new(&dir).join("dry-two-days-day-0.json"),
                first_sink,
            )
            .expect("write dry day zero");
            std::fs::write(
                std::path::Path::new(&dir).join("dry-two-days-day-1.json"),
                second_sink,
            )
            .expect("write dry day one");
        }
    }

    #[test]
    fn supplied_native_plant_free_preproposal_guards_reject_and_rollback() {
        for mutation in 0..4 {
            let mut input = decode(include_bytes!(
                "../../../../tests/fixtures/native_supplied/two_days.json"
            ))
            .expect("base");
            let envelope = day_envelope(&input, 0).expect("valid pre-mutation envelope");
            match mutation {
                0 => input.days[0].requests[0].boundary.pai_1 = 1.0,
                1 => {
                    input.days[0].requests[0].boundary.canopy_provider_id =
                        Some("foreign-canopy".into());
                }
                2 => input.days[0].root_demand.management_pltol = Some(0.5),
                3 => input.days[0].requests[0].boundary.neutral = false,
                _ => unreachable!(),
            }
            if matches!(mutation, 0 | 1 | 3) {
                assert!(
                    day_envelope(&input, 0).is_err(),
                    "semantic constructor guard"
                );
                continue;
            }
            let packet = day_packet(&input, 0).expect("typed candidate");
            let proof = qualified_plant_free(&input.days[0].plant_free_day).expect("proof");
            let mut frame = initial_frame(&input).expect("candidate frame");
            let before = frame.clone();
            let executor = openwepp_hillslope_orchestrator::DirectFrameExecutor::new(
                openwepp_hillslope_orchestrator::DirectExecutorMode::ProductionDirect,
            );
            assert!(matches!(
                executor.run_supplied_native_daily_packet(&mut frame, &packet, &proof, &envelope),
                Err(
                    openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                        field: "supplied_native_v1.plant_free_binding"
                    }
                )
            ));
            assert_eq!(frame, before);
        }
    }
}
