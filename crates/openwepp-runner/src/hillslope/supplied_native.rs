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
    DirectDecompositionInputs, DirectLaneConstructorInputs, DirectNativeGroundDayIdentity,
    DirectNativeGroundDemandWitness, DirectNativeGroundHourlyDayInput,
    DirectNativeGroundInitialColumn, DirectNativeGroundRootDemandWitness,
    DirectNativeGroundWb14Witness, DirectPercolationInputs, DirectPublicationCalendarDay,
    DirectPublicationDayInput, DirectRunConstructorInputs, DirectRunFrame, DirectRunIdentity,
    DirectRuntimeError, DirectSubsurfaceComputeInputs, DirectSubsurfaceLayerState,
    DirectWaterBalanceCadence, NativeGroundBoundary, NativeGroundError, NativeGroundForcing,
    NativeGroundHourlyRainReceipt, NativeGroundInterval, NativeGroundMassTemperatureSeed,
    NativeGroundParameters, NativeGroundRunRequest, project_native_ground_mass_temperature_seed,
    project_native_ground_soil_phases,
};
use openwepp_unit_boundary::{
    AreaEnergy, AreaMass, ElapsedTimeSeconds, FiniteDimensionless, LinearRateMetersPerSecond,
    SignedDailyDepthMillimeters, TemperatureKelvin, WaterDepthMeters,
};
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::errors::SuppliedNativeGroundAdmissionError;
use crate::shared::sha256_bytes_hex;

#[cfg(test)]
thread_local! {
    static V4_UPPER_COMPLETIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static V4_FAIL_AFTER_UPPER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static V4_FACTORY_POISON: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}
#[cfg(test)]
pub(crate) fn set_test_v4_fail_after_upper(value: bool) {
    V4_FAIL_AFTER_UPPER.with(|fault| fault.set(value));
}
#[cfg(test)]
fn set_test_v4_factory_poison(value: u8) {
    V4_FACTORY_POISON.with(|fault| fault.set(value));
}
#[cfg(test)]
pub(crate) fn take_test_v4_upper_completions() -> usize {
    V4_UPPER_COMPLETIONS.with(|value| {
        let count = value.get();
        value.set(0);
        count
    })
}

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

pub(crate) fn initial_column_v3(
    input: &SuppliedNativeGroundRunV3,
    residue_seed: &openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeCroplandResidueSeed,
) -> Result<DirectNativeGroundInitialColumn, SuppliedNativeConversionError> {
    initial_column_v3_at_lane(input, residue_seed, 0)
}

pub(crate) fn initial_column_v3_at_lane(
    input: &SuppliedNativeGroundRunV3,
    residue_seed: &openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeCroplandResidueSeed,
    lane: u32,
) -> Result<DirectNativeGroundInitialColumn, SuppliedNativeConversionError> {
    validate_v3_header_at_lane(input, lane)?;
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
            "supplied_native_v3.parameters",
        ));
    }
    let physical_flat_mass = residue_seed.physical_flat_mass_kg_m2();
    // `res_dp.for` hollow factor .3 with the pinned `/factor * 100` source
    // conversion gives 30 kg m-3.  Geometry is source mass / rho, never a
    // caller-supplied litter-depth tuning parameter.
    let litter_dry_density_kg_m3 = 30.0;
    let derived_litter_depth_m = physical_flat_mass / litter_dry_density_kg_m3;
    // V3's common initial-column grammar still carries these legacy fields.
    // They are not caller controls on this route: reject a contradictory
    // declaration rather than silently accepting an ignored geometry.
    if p.litter_dry_density_kg_m3.to_bits() != litter_dry_density_kg_m3.to_bits()
        || p.litter_depth_m.to_bits() != derived_litter_depth_m.to_bits()
    {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v3.derived_litter_geometry",
        ));
    }
    let parameters = NativeGroundParameters {
        litter_depth_m: derived_litter_depth_m,
        litter_dry_density_kg_m3,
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
            .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v3.seed"))
    };
    let temp = |x| {
        TemperatureKelvin::try_new(x)
            .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v3.seed"))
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
            "supplied_native_v3.initial_state",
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

/// Reconstruct the immutable hydraulic references used by native material WCF
/// directly from the qualified runfile.  This has no frame or owner side effect.
#[allow(dead_code)] // Singleton V3 reader wrapper; connected readback selects the lane-aware helper.
pub(crate) fn material_hydraulic_references_v3(
    input: &SuppliedNativeGroundRunV3,
) -> Result<Vec<DirectSubsurfaceLayerState>, SuppliedNativeConversionError> {
    material_hydraulic_references_v3_at_lane(input, 0)
}

pub(crate) fn material_hydraulic_references_v3_at_lane(
    input: &SuppliedNativeGroundRunV3,
    lane: u32,
) -> Result<Vec<DirectSubsurfaceLayerState>, SuppliedNativeConversionError> {
    validate_v3_header_at_lane(input, lane)?;
    Ok(input.hydraulics.layers.iter().map(layer_state).collect())
}

/// Parse and bind the V3 management source without constructing a native
/// owner.  Readback uses this exact receipt path so a historical check cannot
/// install state or consume a day cursor.
pub(crate) fn initial_biology_receipt_v3(
    input: &SuppliedNativeGroundRunV3,
) -> Result<
    openwepp_hillslope_orchestrator::DirectNativeInitialBiologyReceipt,
    SuppliedNativeConversionError,
> {
    initial_biology_receipt_v3_at_lane(input, 0)
}

pub(crate) fn initial_biology_receipt_v3_at_lane(
    input: &SuppliedNativeGroundRunV3,
    lane: u32,
) -> Result<
    openwepp_hillslope_orchestrator::DirectNativeInitialBiologyReceipt,
    SuppliedNativeConversionError,
> {
    validate_v3_header_at_lane(input, lane)?;
    if sha256_bytes_hex(input.vegetated.management_utf8.as_bytes())
        != input.vegetated.management_sha256
    {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v3.management_sha256",
        ));
    }
    let management = openwepp_input_contract::parsers::management::parse_management_from_str(
        &input.vegetated.management_utf8,
        openwepp_input_contract::parsers::management::ParseMode::Strict,
    )
    .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v3.management"))?;
    let mut receipt =
        openwepp_hillslope_orchestrator::DirectNativeInitialBiologyReceipt::from_managed_inputs(
            &management,
            input.vegetated.management_ofe_index,
        )
        .map_err(SuppliedNativeConversionError::Direct)?;
    receipt
        .bind_v3_management_source(
            &input.vegetated.management_utf8,
            input.vegetated.management_sha256.clone(),
        )
        .map_err(SuppliedNativeConversionError::Direct)?;
    Ok(receipt)
}

/// Parse and bind the V3 management source before constructing a mutable
/// native owner.  The initial biology is source-derived; it is never accepted
/// from the supplied JSON state.
pub(crate) fn initial_frame_v3(
    input: &SuppliedNativeGroundRunV3,
) -> Result<
    (
        DirectRunFrame,
        openwepp_hillslope_orchestrator::runtime_inputs::HillslopePlRuntimeSurfaces,
    ),
    SuppliedNativeConversionError,
> {
    let receipt = initial_biology_receipt_v3(input)?;
    let management = openwepp_input_contract::parsers::management::parse_management_from_str(
        &input.vegetated.management_utf8,
        openwepp_input_contract::parsers::management::ParseMode::Strict,
    )
    .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v3.management"))?;
    let surfaces = openwepp_hillslope_orchestrator::runtime_inputs::build_hillslope_pl_runtime_surfaces_for_management_ofe(
        &management,
        input.vegetated.management_ofe_index,
    ).map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v3.management"))?;
    let residue_seed = surfaces.native_cropland_residue_seed.clone().ok_or(
        SuppliedNativeConversionError::Invalid("supplied_native_v3.cropland_residue_seed"),
    )?;
    let column = initial_column_v3(input, &residue_seed)?;
    let mut lane = DirectLaneConstructorInputs::from_topology(0, 1, input.days.len())
        .map_err(SuppliedNativeConversionError::Direct)?;
    lane.area_m2 = input.run_binding.area_m2;
    lane.plant_growth_state = Box::new(*receipt.state());
    lane.plant_water_stress = receipt.water_stress();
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
    let mut frame = DirectRunFrame::from_typed_inputs_with_native_initial_biology(
        DirectRunConstructorInputs::new(identity, vec![lane]),
        vec![Some(Box::new(column))],
        vec![Some(receipt)],
    )
    .map_err(SuppliedNativeConversionError::Direct)?;
    let first_date = &input.days[0].identity.utc_date;
    let qualified_weather = input
        .days
        .iter()
        .enumerate()
        .map(|(day_index, day)| {
            Ok(
                openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeAnnualGrowthWeather {
                    calendar_date: day.identity.utc_date.clone(),
                    day_index,
                    source_year: v3_source_year(first_date, &day.identity.utc_date)?,
                    runtime_day_of_year: calendar(&day.identity.utc_date)?.julian_day,
                    temperature_max_c: day.growth_weather.temperature_max_c,
                    temperature_min_c: day.growth_weather.temperature_min_c,
                    radiation_mj_m2: day.growth_weather.radiation_mj_m2,
                    monthly_temperature_max_c: day.growth_weather.monthly_temperature_max_c,
                    monthly_temperature_min_c: day.growth_weather.monthly_temperature_min_c,
                    soil_depth_m: input.hydraulics.subsurface.soil_depth_m,
                    pmet_source: Some(v3_pmet_source(&day.pmet_atmosphere)?),
                },
            )
        })
        .collect::<Result<Vec<_>, SuppliedNativeConversionError>>()?;
    frame
        .install_v3_qualified_weather_batch(qualified_weather)
        .map_err(SuppliedNativeConversionError::Direct)?;
    Ok((frame, surfaces))
}

/// Build the two independent native owners only after the closed V4 topology
/// and both complete per-lane V3 payloads have qualified.  The common weather
/// batch is installed once only because `validate_v4_header` has already
/// rejected unequal biological-weather/PMET source operands for every day.
#[allow(
    clippy::too_many_lines,
    reason = "V4 construction qualifies both lanes before frame creation."
)]
pub(crate) fn initial_frame_v4(
    input: &SuppliedNativeGroundRunV4,
) -> Result<
    (
        DirectRunFrame,
        Vec<openwepp_hillslope_orchestrator::runtime_inputs::HillslopePlRuntimeSurfaces>,
    ),
    SuppliedNativeConversionError,
> {
    validate_v4_header(input)?;
    let projections = input
        .lanes
        .iter()
        .map(SuppliedNativeGroundLaneV4::v3_projection)
        .collect::<Vec<_>>();
    let mut lanes = Vec::with_capacity(2);
    let mut columns = Vec::with_capacity(2);
    let mut biology = Vec::with_capacity(2);
    let mut surfaces = Vec::with_capacity(2);
    for (lane_index, lane_input) in projections.iter().enumerate() {
        let lane_id = u32::try_from(lane_index)
            .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v4.lane"))?;
        let receipt = initial_biology_receipt_v3_at_lane(lane_input, lane_id)?;
        let management = openwepp_input_contract::parsers::management::parse_management_from_str(
            &lane_input.vegetated.management_utf8,
            openwepp_input_contract::parsers::management::ParseMode::Strict,
        )
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v4.management"))?;
        let surface = openwepp_hillslope_orchestrator::runtime_inputs::build_hillslope_pl_runtime_surfaces_for_management_ofe(
            &management,
            lane_input.vegetated.management_ofe_index,
        )
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v4.management"))?;
        let residue = surface.native_cropland_residue_seed.clone().ok_or(
            SuppliedNativeConversionError::Invalid("supplied_native_v4.cropland_residue_seed"),
        )?;
        let column = initial_column_v3_at_lane(lane_input, &residue, lane_id)?;
        let mut lane =
            DirectLaneConstructorInputs::from_topology(lane_index, 2, lane_input.days.len())
                .map_err(SuppliedNativeConversionError::Direct)?;
        lane.area_m2 = lane_input.run_binding.area_m2;
        lane.plant_growth_state = Box::new(*receipt.state());
        lane.plant_water_stress = receipt.water_stress();
        lane.subsurface_layers = lane_input
            .hydraulics
            .layers
            .iter()
            .map(|value| DirectSubsurfaceLayerState {
                theta_m: value.theta_m,
                field_capacity_m: value.field_capacity_m,
                upper_limit_m: value.upper_limit_m,
                conductivity_m_s: value.conductivity_m_s,
                depth_m: value.depth_m,
                residual_theta: value.residual_theta_1,
                frozen_depth_m: value.frozen_depth_m,
                frozen_water_m: value.frozen_water_m,
                porosity: value.porosity_1,
                field_capacity_theta: value.field_capacity_theta_1,
                coca: value.coca_1,
                lateral_conductivity_m_s: value.lateral_conductivity_m_s,
            })
            .collect();
        lane.water.soil_water_m = lane_input
            .hydraulics
            .layers
            .iter()
            .map(|value| value.theta_m)
            .sum();
        lanes.push(lane);
        columns.push(Some(Box::new(column)));
        biology.push(Some(receipt));
        surfaces.push(surface);
    }
    let identity = DirectRunIdentity::new(
        projections[0].run_binding.run_id,
        1,
        2,
        projections[0].days.len(),
    )
    .map_err(SuppliedNativeConversionError::Direct)?;
    #[allow(unused_mut)]
    // Test-only factory poison mutates a prepared typed batch before factory admission.
    let mut weather = projections
        .iter()
        .map(|lane| {
            let first_date = &lane.days[0].identity.utc_date;
            lane.days.iter()
        .enumerate()
        .map(|(day_index, day)| {
            Ok(openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeAnnualGrowthWeather {
                calendar_date: day.identity.utc_date.clone(),
                day_index,
                source_year: v3_source_year(first_date, &day.identity.utc_date)?,
                runtime_day_of_year: calendar(&day.identity.utc_date)?.julian_day,
                temperature_max_c: day.growth_weather.temperature_max_c,
                temperature_min_c: day.growth_weather.temperature_min_c,
                radiation_mj_m2: day.growth_weather.radiation_mj_m2,
                monthly_temperature_max_c: day.growth_weather.monthly_temperature_max_c,
                monthly_temperature_min_c: day.growth_weather.monthly_temperature_min_c,
                soil_depth_m: lane.hydraulics.subsurface.soil_depth_m,
                pmet_source: Some(v3_pmet_source(&day.pmet_atmosphere)?),
            })
        })
        .collect::<Result<Vec<_>, SuppliedNativeConversionError>>()
        })
        .collect::<Result<Vec<_>, SuppliedNativeConversionError>>()?;
    #[allow(unused_mut)]
    // Test-only factory poison can alter the prepared closed constructor inputs.
    let mut inputs = DirectRunConstructorInputs::new(identity, lanes);
    #[cfg(test)]
    match V4_FACTORY_POISON.with(|fault| fault.replace(0)) {
        0 => {}
        1 => weather[1][1].radiation_mj_m2 = f64::NAN,
        2 => weather[1][1].calendar_date = "2099-12-31".to_string(),
        3 => {
            weather[1][1]
                .pmet_source
                .as_mut()
                .expect("prepared PMET")
                .kcb = f64::NAN;
        }
        4 => inputs.lanes[1].lane_id = 0,
        _ => unreachable!("test factory poison"),
    }
    let mut frame = DirectRunFrame::from_typed_inputs_with_native_initial_biology_v4(
        inputs, columns, biology, weather,
    )
    .map_err(SuppliedNativeConversionError::Direct)?;
    for (lane_index, surface) in surfaces.iter().enumerate() {
        let seed = surface.native_cropland_residue_seed.as_ref().ok_or(
            SuppliedNativeConversionError::Invalid("supplied_native_v4.cropland_residue_seed"),
        )?;
        frame
            .install_native_cropland_residue_seed_at_lane(seed, lane_index)
            .map_err(SuppliedNativeConversionError::Direct)?;
    }
    Ok((frame, surfaces))
}

/// Requalifies the immutable day-zero hydraulic source without constructing a
/// biological seal or executing any day-zero physics. Fresh V3 restart uses
/// this exact conversion before restoring its opaque Direct owner.
pub(crate) fn v3_hydraulic_inputs(
    input: &SuppliedNativeGroundRunV3,
) -> Result<(DirectPercolationInputs, DirectSubsurfaceComputeInputs), SuppliedNativeConversionError>
{
    v3_hydraulic_inputs_at_lane(input, 0)
}

pub(crate) fn v3_hydraulic_inputs_at_lane(
    input: &SuppliedNativeGroundRunV3,
    lane: u32,
) -> Result<(DirectPercolationInputs, DirectSubsurfaceComputeInputs), SuppliedNativeConversionError>
{
    validate_v3_header_at_lane(input, lane)?;
    let layers = input
        .hydraulics
        .layers
        .iter()
        .map(layer_state)
        .collect::<Vec<_>>();
    let percolation = &input.hydraulics.percolation;
    let percolation = DirectPercolationInputs {
        water_balance_cadence: match percolation.water_balance_cadence.as_str() {
            "hourly" => DirectWaterBalanceCadence::Hourly,
            "daily" => DirectWaterBalanceCadence::Daily,
            _ => {
                return Err(SuppliedNativeConversionError::Invalid(
                    "supplied_native_v3.percolation.cadence",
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
            SuppliedNativeConversionError::Invalid("supplied_native_v3.percolation.lane_substeps")
        })?,
        restrictive_layer_enabled: percolation.restrictive_layer_enabled,
        restrictive_layer_conductivity_m_s: percolation.restrictive_layer_conductivity_m_s,
        restrictive_layer_thickness_m: percolation.restrictive_layer_thickness_m,
        layers: layers.clone(),
    };
    let sub = &input.hydraulics.subsurface;
    let subsurface = DirectSubsurfaceComputeInputs {
        avg_slope: sub.avg_slope_1,
        slope_length_m: sub.slope_length_m,
        lateral_anisotropy_ratio: sub.lateral_anisotropy_ratio_1,
        soil_depth_m: sub.soil_depth_m,
        solwpv_mode: sub.solwpv_mode,
        mofe_hourly_carry_arrays_enabled: sub.mofe_hourly_carry_arrays_enabled,
        lane_substeps: usize::try_from(sub.lane_substeps).map_err(|_| {
            SuppliedNativeConversionError::Invalid("supplied_native_v3.subsurface.lane_substeps")
        })?,
        drainage_capacity_m: sub.drainage_capacity_m,
        drain_enabled: sub.drain_enabled,
        drain_depth_m: sub.drain_depth_m,
        drain_spacing_m: sub.drain_spacing_m,
        drain_diameter_m: sub.drain_diameter_m,
        layers: layers.into_iter().map(Into::into).collect(),
    };
    Ok((percolation, subsurface))
}

/// Projects a V3 daily packet only after the one shared biological result has
/// produced its immutable post-growth root/LAI demand witness.
#[allow(clippy::too_many_lines)] // One source-to-packet custody transaction.
pub(crate) fn v3_day_packet(
    input: &SuppliedNativeGroundRunV3,
    day_index: usize,
    biology_seal: &openwepp_hillslope_orchestrator::DirectSuppliedNativeAnnualBiology,
    residue: &openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeCroplandResidueSeed,
) -> Result<DirectPublicationDayInput, SuppliedNativeConversionError> {
    v3_day_packet_at_lane(input, day_index, biology_seal, residue, 0)
}

#[allow(clippy::too_many_lines)]
fn v3_day_packet_at_lane(
    input: &SuppliedNativeGroundRunV3,
    day_index: usize,
    biology_seal: &openwepp_hillslope_orchestrator::DirectSuppliedNativeAnnualBiology,
    residue: &openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeCroplandResidueSeed,
    lane: u32,
) -> Result<DirectPublicationDayInput, SuppliedNativeConversionError> {
    validate_v3_header_at_lane(input, lane)?;
    let day = input
        .days
        .get(day_index)
        .ok_or(SuppliedNativeConversionError::Invalid(
            "supplied_native_v3.day_index",
        ))?;
    // This is an input admission join, not a late packet convenience check:
    // all external canopy evidence must agree before frame construction or
    // any day-zero mutation.
    if !day.canopy_boundary.pai_1.is_finite()
        || day.canopy_boundary.pai_1 <= 0.0
        || !valid_text(&day.canopy_boundary.canopy_provider_id)
        || !day.requests.iter().all(|request| {
            request.boundary.pai_1.to_bits() == day.canopy_boundary.pai_1.to_bits()
                && request.boundary.canopy_provider_id.as_deref()
                    == Some(day.canopy_boundary.canopy_provider_id.as_str())
                && request.boundary.neutral
        })
    {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v3.canopy_boundary",
        ));
    }
    let identity = native_identity(&day.identity, day_index)?;
    let requests: [NativeGroundRunRequest; 24] = day
        .requests
        .iter()
        .map(request)
        .collect::<Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v3.requests"))?;
    if !day.canopy_boundary.pai_1.is_finite()
        || day.canopy_boundary.pai_1 <= 0.0
        || day.canopy_boundary.canopy_provider_id.is_empty()
        || !requests.iter().all(|request| {
            request.boundary.pai.to_bits() == day.canopy_boundary.pai_1.to_bits()
                && request.boundary.canopy_provider_id.as_deref()
                    == Some(day.canopy_boundary.canopy_provider_id.as_str())
        })
    {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v3.canopy_boundary",
        ));
    }
    let rain_receipts: [NativeGroundHourlyRainReceipt; 24] = day
        .rain_receipts
        .iter()
        .map(receipt)
        .collect::<Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v3.rain_receipts"))?;
    let mut packet = DirectPublicationDayInput::calendar_only(calendar(&day.identity.utc_date)?);
    let mut decomposition = DirectDecompositionInputs::zero();
    decomposition.temperature_max_c = day.growth_weather.temperature_max_c;
    decomposition.temperature_min_c = day.growth_weather.temperature_min_c;
    let (surface_rate, root_rate) = residue.decomposition_rates_per_day();
    decomposition.surface_decomposition_rate = surface_rate;
    decomposition.root_decomposition_rate = root_rate;
    decomposition.water_stress_fraction = 1.0;
    packet.decomposition_inputs = Some(decomposition);
    packet.precipitation_m = rain_receipts.iter().map(|x| x.mass.as_kg_m2()).sum::<f64>() / 1000.0;
    if day_index == 0 {
        let (percolation, subsurface) = v3_hydraulic_inputs_at_lane(input, lane)?;
        packet.initial_soil_water_m = Some(percolation.soil_water_initial_m);
        packet.percolation_inputs = Some(percolation);
        packet.subsurface_compute_inputs = Some(subsurface);
    }
    let state = biology_seal.biology().state_after();
    let (eto, kcb, rawp, pltol, source_lineage) =
        biology_seal
            .pmet_demand()
            .ok_or(SuppliedNativeConversionError::Invalid(
                "supplied_native_v3.pmet_custody",
            ))?;
    if source_lineage != format!("v3-sidecar:{}", day.pmet_atmosphere.sidecar_sha256) {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v3.pmet_custody",
        ));
    }
    packet.native_ground_day_input = Some(Box::new(DirectNativeGroundHourlyDayInput {
        identity: identity.clone(),
        source_id: input.run_binding.source_id.clone(),
        provider_id: input.run_binding.provider_id.clone(),
        area_id: input.run_binding.area_id.clone(),
        requests,
        rain_receipts,
        inter_ofe_liquid_receipts: std::array::from_fn(|_| Vec::new()),
        v4_transfer_capability: None,
        wb14: DirectNativeGroundWb14Witness {
            identity: identity.clone(),
            tile_id: day.wb14.tile_id.clone(),
            receiver_lineage: day.wb14.receiver_lineage.clone(),
            effective_conductivity: rate(day.wb14.effective_conductivity_m_s)?,
            matric_potential: depth(day.wb14.matric_potential_m)?,
            storage_capacity: depth(day.wb14.storage_capacity_m)?,
            depression_storage_capacity: depth(day.wb14.depression_storage_capacity_m)?,
        },
        root_demand: v3_root_demand_witness(input, day_index, state, pltol, eto, kcb, rawp)?,
        v3_weather_binding: Some(biology_seal.weather_binding()),
    }));
    Ok(packet)
}

/// Shared source-to-native root-demand mapping.  V6 public readback uses the
/// same pure conversion after independently reconstructing biology; it never
/// mints a biology seal or executes a day packet.
pub(crate) fn v3_root_demand_witness(
    input: &SuppliedNativeGroundRunV3,
    day_index: usize,
    state: openwepp_hillslope_orchestrator::DirectGrowthStateSurface,
    pltol: f64,
    eto: f64,
    kcb: f64,
    rawp: f64,
) -> Result<DirectNativeGroundRootDemandWitness, SuppliedNativeConversionError> {
    let day = input
        .days
        .get(day_index)
        .ok_or(SuppliedNativeConversionError::Invalid(
            "supplied_native_v3.day_index",
        ))?;
    let identity = native_identity(&day.identity, day_index)?;
    Ok(DirectNativeGroundRootDemandWitness {
        identity,
        source_lineage: format!("v3-sidecar:{}", day.pmet_atmosphere.sidecar_sha256),
        root_depth_m: depth(state.root_depth_m)?,
        lai: FiniteDimensionless::try_new(state.leaf_area_index).map_err(|_| {
            SuppliedNativeConversionError::Invalid("supplied_native_v3.post_growth_lai")
        })?,
        management_pltol: Some(
            FiniteDimensionless::try_new(pltol)
                .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v3.pltol"))?,
        ),
        demand: DirectNativeGroundDemandWitness::Pmet {
            eto_mm_day: SignedDailyDepthMillimeters::try_new(eto).map_err(|_| {
                SuppliedNativeConversionError::Invalid("supplied_native_v3.pmet_eto")
            })?,
            kcb_adjusted: FiniteDimensionless::try_new(kcb).map_err(|_| {
                SuppliedNativeConversionError::Invalid("supplied_native_v3.pmet_kcb")
            })?,
            rawp: FiniteDimensionless::try_new(rawp).map_err(|_| {
                SuppliedNativeConversionError::Invalid("supplied_native_v3.pmet_rawp")
            })?,
        },
    })
}

/// Projects one source-owned UTC day packet.  Only day zero carries the
/// supplied hydraulic seed; successors deliberately retain the committed lane.
#[allow(clippy::too_many_lines)] // Legacy closed packet grammar remains one transaction.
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
        inter_ofe_liquid_receipts: std::array::from_fn(|_| Vec::new()),
        v4_transfer_capability: None,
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
        v3_weather_binding: None,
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

/// V3's positive-canopy counterpart to `day_envelope`.  This shares the
/// exact common request/rain custody and deliberately has no plant-free view.
pub(crate) fn v3_day_envelope(
    input: &SuppliedNativeGroundRunV3,
    day_index: usize,
) -> Result<SuppliedNativeDayEnvelope, SuppliedNativeConversionError> {
    v3_day_envelope_at_lane(input, day_index, 0)
}

pub(crate) fn v3_day_envelope_at_lane(
    input: &SuppliedNativeGroundRunV3,
    day_index: usize,
    lane: u32,
) -> Result<SuppliedNativeDayEnvelope, SuppliedNativeConversionError> {
    validate_v3_header_at_lane(input, lane)?;
    let day = input
        .days
        .get(day_index)
        .ok_or(SuppliedNativeConversionError::Invalid(
            "supplied_native_v3.day_index",
        ))?;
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
    SuppliedNativeDayEnvelope::try_new_vegetated(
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
    .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v3.envelope"))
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

pub(crate) fn v3_pmet_source(
    source: &PmetAtmosphereV3,
) -> Result<
    openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeV3PmetSource,
    SuppliedNativeConversionError,
> {
    if sha256_bytes_hex(source.sidecar_utf8.as_bytes()) != source.sidecar_sha256 {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v3.pmet_source",
        ));
    }
    let mut canonical = openwepp_input_contract::parsers::pmetpara::parse_pmetpara_from_str(
        &source.sidecar_utf8,
        openwepp_input_contract::parsers::pmetpara::PmetparaParseOptions {
            mode: openwepp_input_contract::parsers::pmetpara::ParseMode::Strict,
            require_sidecar: false,
        },
    )
    .map_err(|_| {
        SuppliedNativeConversionError::Invalid("supplied_native_v3.pmet_sidecar_association")
    })?;
    let canonical_record = canonical
        .lookup_record(
            &source.sidecar_crop_key,
            openwepp_input_contract::parsers::pmetpara::ParseMode::Strict,
        )
        .map_err(|_| {
            SuppliedNativeConversionError::Invalid("supplied_native_v3.pmet_sidecar_association")
        })?
        .clone();
    // The strict PMET parser owns this grammar. A second line parser here
    // would diverge from its accepted blank-line and empty-label behavior.
    let kcb = canonical_record.kcb;
    let rawp = canonical_record.rawp;
    let line_index = u32::try_from(canonical_record.line_index).map_err(|_| {
        SuppliedNativeConversionError::Invalid("supplied_native_v3.pmet_sidecar_association")
    })?;
    let label = canonical_record.description;
    if !kcb.is_finite()
        || kcb < 0.0
        || !rawp.is_finite()
        || !(0.0..=1.0).contains(&rawp)
        || line_index == 0
    {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v3.pmet_sidecar_coefficients",
        ));
    }
    Ok(
        openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeV3PmetSource {
            sidecar_sha256: source.sidecar_sha256.clone(),
            sidecar_utf8: source.sidecar_utf8.clone(),
            management_crop_name: source.management_crop_name.clone(),
            sidecar_crop_key: source.sidecar_crop_key.clone(),
            latitude_degrees: source.latitude_degrees,
            elevation_m: source.elevation_m,
            dew_point_c: source.dew_point_c,
            wind10m_m_s: source.wind10m_m_s,
            kcb,
            rawp,
            line_index,
            source_label: label,
            provenance_producer_id: source.provenance.producer_id.clone(),
            provenance_source_uri: source.provenance.source_uri.clone(),
            provenance_method: source.provenance.method.clone(),
            provenance_assumptions: source.provenance.assumptions.clone(),
        },
    )
}
fn native_identity(
    x: &DayIdentity,
    index: usize,
) -> Result<DirectNativeGroundDayIdentity, SuppliedNativeConversionError> {
    if x.day_ordinal != index as u64 {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v1.day_ordinal",
        ));
    }
    Ok(DirectNativeGroundDayIdentity {
        source_id: x.source_id.clone(),
        provider_id: x.provider_id.clone(),
        tile_id: x.tile_id.clone(),
        area_id: x.area_id.clone(),
        calendar_date: x.utc_date.clone(),
        day_index: index,
        start: time(x.start_epoch_s)?,
        end: time(x.end_epoch_s)?,
    })
}

/// The management rotation year is a Gregorian calendar relation, not a
/// synthetic 365/366-day cursor.  Qualification has already proved that the
/// document's dates and epoch intervals are contiguous before this is used.
pub(crate) fn v3_source_year(
    first_date: &str,
    date: &str,
) -> Result<usize, SuppliedNativeConversionError> {
    let first = calendar(first_date)?;
    let current = calendar(date)?;
    let year =
        current
            .year
            .checked_sub(first.year)
            .ok_or(SuppliedNativeConversionError::Invalid(
                "supplied_native_v3.date_before_start",
            ))?;
    usize::try_from(year)
        .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v3.source_year"))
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
pub(crate) fn calendar(
    text: &str,
) -> Result<DirectPublicationCalendarDay, SuppliedNativeConversionError> {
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
        water_year: i16::try_from(if month >= 10 {
            year.checked_add(1)
                .ok_or(SuppliedNativeConversionError::Invalid(
                    "supplied_native_v1.utc_date",
                ))?
        } else {
            year
        })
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

/// Closed vegetated alternative.  It deliberately has no plant-free
/// declaration and no caller-owned root/LAI surface: those are constructed
/// only after the managed annual calculation has run.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SuppliedNativeGroundRunV3 {
    pub schema: String,
    pub version: u32,
    pub run_binding: Binding,
    pub lane: Lane,
    pub initial: Initial,
    pub hydraulics: Hydraulics,
    pub vegetated: VegetatedV3,
    pub days: Vec<DayV3>,
}

/// Closed two-OFE admission DTO.  The ordinary V3 route remains deliberately
/// singleton; V4 is the only wire shape permitted to express the package's
/// fixed directed connection.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SuppliedNativeGroundRunV4 {
    pub schema: String,
    pub version: u32,
    pub topology: SuppliedNativeTopologyV4,
    pub lanes: Vec<SuppliedNativeGroundLaneV4>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SuppliedNativeTopologyV4 {
    pub edges: Vec<SuppliedNativeTopologyEdgeV4>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SuppliedNativeTopologyEdgeV4 {
    pub from_lane: usize,
    pub to_lane: usize,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SuppliedNativeGroundLaneV4 {
    pub binding: Binding,
    pub lane: Lane,
    pub initial: Initial,
    pub hydraulics: Hydraulics,
    pub vegetated: VegetatedV3,
    pub days: Vec<DayV3>,
}

/// Immutable per-hour donor-basis custody extracted from accepted upstream
/// native receipts.  This deliberately mirrors the V3 sink's ordered
/// gross-edge/transport-edge join rather than reconstructing heat from an
/// endpoint temperature.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct NativeInterOfeTransferHourV4 {
    pub hour_ordinal: u8,
    pub interval_id: u64,
    pub wb14_runoff_depth_m: f64,
    pub wb14_runoff_mass_kg_m2: f64,
    pub wb14_runoff_enthalpy_j_m2: f64,
    pub top_saturation_mass_kg_m2: f64,
    pub top_saturation_enthalpy_j_m2: f64,
    pub lateral_mass_kg_m2: f64,
    pub lateral_enthalpy_j_m2: f64,
    pub top_saturation_depth_m: f64,
    pub lateral_depth_m: f64,
    pub wb14_runoff_mass_kg_m2_receiver: f64,
    pub wb14_runoff_enthalpy_j_m2_receiver: f64,
    pub top_saturation_mass_kg_m2_receiver: f64,
    pub top_saturation_enthalpy_j_m2_receiver: f64,
    pub lateral_mass_kg_m2_receiver: f64,
    pub lateral_enthalpy_j_m2_receiver: f64,
    pub wb14_runoff_depth_m_receiver: f64,
    pub top_saturation_depth_m_receiver: f64,
    pub lateral_depth_m_receiver: f64,
}

/// Execute one closed V4 two-OFE day on an all-frame candidate.  Only the
/// complete pair replaces the caller's frame.
#[allow(
    clippy::too_many_lines,
    reason = "The two-lane candidate transaction remains contiguous."
)]
pub(crate) fn run_v4_connected_day(
    executor: &openwepp_hillslope_orchestrator::DirectFrameExecutor,
    frame: &mut DirectRunFrame,
    surfaces: &[openwepp_hillslope_orchestrator::runtime_inputs::HillslopePlRuntimeSurfaces],
    input: &SuppliedNativeGroundRunV4,
    day_index: usize,
) -> Result<
    (
        openwepp_hillslope_orchestrator::DirectVegetatedNativeDailyResult,
        openwepp_hillslope_orchestrator::DirectVegetatedNativeDailyResult,
        [NativeInterOfeTransferHourV4; 24],
    ),
    SuppliedNativeConversionError,
> {
    validate_v4_header(input)?;
    if surfaces.len() != 2 || day_index >= input.lanes[0].days.len() {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v4.day_cursor",
        ));
    }
    let lanes = input
        .lanes
        .iter()
        .map(SuppliedNativeGroundLaneV4::v3_projection)
        .collect::<Vec<_>>();
    let weather = |lane: usize| -> Result<_, SuppliedNativeConversionError> {
        let day = &lanes[lane].days[day_index];
        Ok(
            openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeAnnualGrowthWeather {
                calendar_date: day.identity.utc_date.clone(),
                day_index,
                source_year: v3_source_year(
                    &lanes[lane].days[0].identity.utc_date,
                    &day.identity.utc_date,
                )?,
                runtime_day_of_year: calendar(&day.identity.utc_date)?.julian_day,
                temperature_max_c: day.growth_weather.temperature_max_c,
                temperature_min_c: day.growth_weather.temperature_min_c,
                radiation_mj_m2: day.growth_weather.radiation_mj_m2,
                monthly_temperature_max_c: day.growth_weather.monthly_temperature_max_c,
                monthly_temperature_min_c: day.growth_weather.monthly_temperature_min_c,
                soil_depth_m: lanes[lane].hydraulics.subsurface.soil_depth_m,
                pmet_source: Some(v3_pmet_source(&day.pmet_atmosphere)?),
            },
        )
    };
    let mut candidate = frame.clone();
    let upper_seal = openwepp_hillslope_orchestrator::DirectFrameExecutor::prepare_supplied_native_v4_annual_biology(&candidate, weather(0)?, 0).map_err(SuppliedNativeConversionError::Direct)?;
    let lower_seal = openwepp_hillslope_orchestrator::DirectFrameExecutor::prepare_supplied_native_v4_annual_biology(&candidate, weather(1)?, 1).map_err(SuppliedNativeConversionError::Direct)?;
    let residue = |lane: usize| {
        surfaces[lane].native_cropland_residue_seed.as_ref().ok_or(
            SuppliedNativeConversionError::Invalid("supplied_native_v4.cropland_residue_seed"),
        )
    };
    let upper_packet = v3_day_packet_at_lane(&lanes[0], day_index, &upper_seal, residue(0)?, 0)?;
    let upper_envelope = v3_day_envelope_at_lane(&lanes[0], day_index, 0)?;
    let upper = executor
        .run_supplied_native_v4_daily_packet(
            &mut candidate,
            &upper_packet,
            &upper_envelope,
            &upper_seal,
            0,
        )
        .map_err(SuppliedNativeConversionError::Direct)?;
    #[cfg(test)]
    {
        V4_UPPER_COMPLETIONS.with(|value| value.set(value.get().saturating_add(1)));
        if V4_FAIL_AFTER_UPPER.with(std::cell::Cell::get) {
            return Err(SuppliedNativeConversionError::Invalid(
                "supplied_native_v4.test_after_upper",
            ));
        }
    }
    let mut lower_packet =
        v3_day_packet_at_lane(&lanes[1], day_index, &lower_seal, residue(1)?, 1)?;
    let lower_input = lower_packet.native_ground_day_input.as_mut().ok_or(
        SuppliedNativeConversionError::Invalid("supplied_native_v4.downstream_packet"),
    )?;
    let capability =
        openwepp_hillslope_orchestrator::DirectFrameExecutor::mint_v4_transfer_capability(
            &upper,
            lower_input,
            lanes[1].run_binding.area_m2,
        )
        .map_err(SuppliedNativeConversionError::Direct)?;
    openwepp_hillslope_orchestrator::DirectFrameExecutor::materialize_v4_transfer_receipts(
        &capability,
        lower_input,
    )
    .map_err(SuppliedNativeConversionError::Direct)?;
    let ratio = lanes[0].run_binding.area_m2 / lanes[1].run_binding.area_m2;
    let transfer = capability
        .transfer_hour_views()
        .map(|hour| NativeInterOfeTransferHourV4 {
            hour_ordinal: hour.hour_ordinal,
            interval_id: hour.interval_id,
            wb14_runoff_depth_m: hour.wb14_depth_m,
            wb14_runoff_mass_kg_m2: hour.wb14_mass_kg_m2,
            wb14_runoff_enthalpy_j_m2: hour.wb14_enthalpy_j_m2,
            top_saturation_mass_kg_m2: hour.top_mass_kg_m2,
            top_saturation_enthalpy_j_m2: hour.top_enthalpy_j_m2,
            lateral_mass_kg_m2: hour.lateral_mass_kg_m2,
            lateral_enthalpy_j_m2: hour.lateral_enthalpy_j_m2,
            top_saturation_depth_m: hour.top_depth_m,
            lateral_depth_m: hour.lateral_depth_m,
            wb14_runoff_mass_kg_m2_receiver: hour.wb14_mass_kg_m2 * ratio,
            wb14_runoff_enthalpy_j_m2_receiver: hour.wb14_enthalpy_j_m2 * ratio,
            top_saturation_mass_kg_m2_receiver: hour.top_mass_kg_m2 * ratio,
            top_saturation_enthalpy_j_m2_receiver: hour.top_enthalpy_j_m2 * ratio,
            lateral_mass_kg_m2_receiver: hour.lateral_mass_kg_m2 * ratio,
            lateral_enthalpy_j_m2_receiver: hour.lateral_enthalpy_j_m2 * ratio,
            wb14_runoff_depth_m_receiver: hour.wb14_depth_m * ratio,
            top_saturation_depth_m_receiver: hour.top_depth_m * ratio,
            lateral_depth_m_receiver: hour.lateral_depth_m * ratio,
        });
    lower_input.v4_transfer_capability = Some(Box::new(capability));
    let lower_envelope = v3_day_envelope_at_lane(&lanes[1], day_index, 1)?;
    let lower = executor
        .run_supplied_native_v4_daily_packet(
            &mut candidate,
            &lower_packet,
            &lower_envelope,
            &lower_seal,
            1,
        )
        .map_err(SuppliedNativeConversionError::Direct)?;
    *frame = candidate;
    Ok((upper, lower, transfer))
}

impl SuppliedNativeGroundLaneV4 {
    /// Reuse the complete V3 per-lane qualification without widening its
    /// singleton wire grammar.  V4 owns only the outer topology and replaces
    /// the V3 root binding spelling.
    pub(crate) fn v3_projection(&self) -> SuppliedNativeGroundRunV3 {
        SuppliedNativeGroundRunV3 {
            schema: "openwepp.supplied-native-ground".to_string(),
            version: 3,
            run_binding: self.binding.clone(),
            lane: self.lane.clone(),
            initial: self.initial.clone(),
            hydraulics: self.hydraulics.clone(),
            vegetated: self.vegetated.clone(),
            days: self.days.clone(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct VegetatedV3 {
    pub management_utf8: String,
    pub management_sha256: String,
    pub management_ofe_index: usize,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DayV3 {
    pub identity: DayIdentity,
    pub forcing_source: Provenance,
    pub requests: Vec<Request>,
    pub rain_receipts: Vec<Receipt>,
    pub wb14: Wb14,
    pub growth_weather: GrowthWeatherV3,
    pub canopy_boundary: CanopyBoundaryV3,
    pub pmet_atmosphere: PmetAtmosphereV3,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GrowthWeatherV3 {
    pub temperature_max_c: f64,
    pub temperature_min_c: f64,
    pub radiation_mj_m2: f64,
    pub monthly_temperature_max_c: [f64; 12],
    pub monthly_temperature_min_c: [f64; 12],
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CanopyBoundaryV3 {
    pub canopy_provider_id: String,
    pub pai_1: f64,
    pub provenance: Provenance,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PmetAtmosphereV3 {
    pub sidecar_utf8: String,
    pub sidecar_sha256: String,
    pub management_crop_name: String,
    pub sidecar_crop_key: String,
    pub latitude_degrees: f64,
    pub elevation_m: f64,
    pub dew_point_c: f64,
    pub wind10m_m_s: f64,
    pub provenance: Provenance,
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
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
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
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Lane {
    pub lane_id: u32,
}
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Provenance {
    pub producer_id: String,
    pub source_uri: String,
    pub method: String,
    pub assumptions: Vec<String>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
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
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Seed {
    pub litter_total_water_kg_m2: f64,
    pub litter_temperature_k: f64,
    pub litter_liquid_fraction_at_freezing: Option<f64>,
    pub soil_total_water_kg_m2: Vec<f64>,
    pub soil_temperature_k: Vec<f64>,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Initial {
    pub binding: Binding,
    pub native_parameters: NativeParameters,
    pub mass_temperature_seed: Seed,
    pub provenance: Provenance,
}
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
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
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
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
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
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
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Hydraulics {
    pub percolation: Percolation,
    pub subsurface: Subsurface,
    pub layers: Vec<Layer>,
    pub provenance: Provenance,
}
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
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
#[derive(Debug, Clone, Deserialize)]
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
#[derive(Debug, Clone, Deserialize)]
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
#[derive(Debug, Clone, Deserialize)]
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
#[derive(Debug, Clone, Deserialize)]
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
#[derive(Debug, Clone, Deserialize)]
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

pub(crate) fn decode_v3(bytes: &[u8]) -> Result<SuppliedNativeGroundRunV3, serde_json::Error> {
    serde_json::from_slice(bytes)
}

pub(crate) fn decode_v4(bytes: &[u8]) -> Result<SuppliedNativeGroundRunV4, serde_json::Error> {
    serde_json::from_slice(bytes)
}

/// V4 topology admission runs before any owner can be constructed.  Detailed
/// V3 packet qualification is intentionally performed by the V4 executor for
/// each lane before it mutates either lane's candidate frame.
pub(crate) fn validate_v4_header(
    input: &SuppliedNativeGroundRunV4,
) -> Result<(), SuppliedNativeConversionError> {
    if input.schema != "openwepp.supplied-native-ground"
        || input.version != 4
        || input.lanes.len() != 2
        || input.topology.edges.len() != 1
        || input.topology.edges[0].from_lane != 0
        || input.topology.edges[0].to_lane != 1
    {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v4.topology",
        ));
    }
    let upstream = &input.lanes[0];
    let downstream = &input.lanes[1];
    if upstream.lane.lane_id != 0
        || downstream.lane.lane_id != 1
        || upstream.binding.run_id != downstream.binding.run_id
        || !upstream.binding.area_m2.is_finite()
        || !downstream.binding.area_m2.is_finite()
        || upstream.binding.area_m2 <= 0.0
        || downstream.binding.area_m2 <= 0.0
        || upstream.binding.area_id == downstream.binding.area_id
        || upstream.binding.tile_id == downstream.binding.tile_id
        || upstream.binding.provider_id == downstream.binding.provider_id
        || !same_binding(&upstream.binding, &upstream.initial.binding)
        || !same_binding(&downstream.binding, &downstream.initial.binding)
        || upstream.days.is_empty()
        || upstream.days.len() != downstream.days.len()
    {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v4.binding",
        ));
    }
    validate_v3_header_at_lane(&upstream.v3_projection(), 0).map_err(|_| {
        SuppliedNativeConversionError::Invalid("supplied_native_v4.upstream_packet")
    })?;
    validate_v3_header_at_lane(&downstream.v3_projection(), 1).map_err(|_| {
        SuppliedNativeConversionError::Invalid("supplied_native_v4.downstream_packet")
    })?;
    for (upstream_day, downstream_day) in upstream.days.iter().zip(&downstream.days) {
        if upstream_day.identity.utc_date != downstream_day.identity.utc_date
            || upstream_day.identity.start_epoch_s != downstream_day.identity.start_epoch_s
            || upstream_day.identity.end_epoch_s != downstream_day.identity.end_epoch_s
            || upstream_day.identity.day_ordinal != downstream_day.identity.day_ordinal
            || upstream_day.identity.day_interval_id != downstream_day.identity.day_interval_id
        {
            return Err(SuppliedNativeConversionError::Invalid(
                "supplied_native_v4.day_topology",
            ));
        }
        if !same_v4_biological_weather(upstream_day, downstream_day) {
            return Err(SuppliedNativeConversionError::Invalid(
                "supplied_native_v4.biological_weather",
            ));
        }
    }
    Ok(())
}

fn same_v4_biological_weather(left: &DayV3, right: &DayV3) -> bool {
    let left_weather = &left.growth_weather;
    let right_weather = &right.growth_weather;
    let left_pmet = &left.pmet_atmosphere;
    let right_pmet = &right.pmet_atmosphere;
    left_weather.temperature_max_c.to_bits() == right_weather.temperature_max_c.to_bits()
        && left_weather.temperature_min_c.to_bits() == right_weather.temperature_min_c.to_bits()
        && left_weather.radiation_mj_m2.to_bits() == right_weather.radiation_mj_m2.to_bits()
        && left_weather
            .monthly_temperature_max_c
            .iter()
            .zip(right_weather.monthly_temperature_max_c)
            .all(|(left, right)| left.to_bits() == right.to_bits())
        && left_weather
            .monthly_temperature_min_c
            .iter()
            .zip(right_weather.monthly_temperature_min_c)
            .all(|(left, right)| left.to_bits() == right.to_bits())
        && left_pmet.sidecar_utf8 == right_pmet.sidecar_utf8
        && left_pmet.sidecar_sha256 == right_pmet.sidecar_sha256
        && left_pmet.management_crop_name == right_pmet.management_crop_name
        && left_pmet.sidecar_crop_key == right_pmet.sidecar_crop_key
        && left_pmet.latitude_degrees.to_bits() == right_pmet.latitude_degrees.to_bits()
        && left_pmet.elevation_m.to_bits() == right_pmet.elevation_m.to_bits()
        && left_pmet.dew_point_c.to_bits() == right_pmet.dew_point_c.to_bits()
        && left_pmet.wind10m_m_s.to_bits() == right_pmet.wind10m_m_s.to_bits()
        && left_pmet.provenance == right_pmet.provenance
}

#[allow(clippy::too_many_lines)] // Closed V3 source-admission matrix.
pub(crate) fn validate_v3_header(
    input: &SuppliedNativeGroundRunV3,
) -> Result<(), SuppliedNativeConversionError> {
    validate_v3_header_at_lane(input, 0)
}

/// Per-lane V3 payload qualification reused by the closed V4 wrapper.  The
/// V3 public wire remains lane zero only; V4 supplies its prevalidated lane
/// position explicitly and never treats the management OFE index as lane ID.
#[allow(
    clippy::too_many_lines,
    reason = "All V3 header guards remain adjacent for source auditability."
)]
fn validate_v3_header_at_lane(
    input: &SuppliedNativeGroundRunV3,
    expected_lane_id: u32,
) -> Result<(), SuppliedNativeConversionError> {
    if input.schema != "openwepp.supplied-native-ground"
        || input.version != 3
        || input.vegetated.management_ofe_index != 1
        || input.vegetated.management_utf8.is_empty()
        || input.vegetated.management_sha256.len() != 64
        || !input.vegetated.management_sha256.bytes().all(|byte| {
            byte.is_ascii_digit() || (byte.is_ascii_lowercase() && byte.is_ascii_hexdigit())
        })
    {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v3.header",
        ));
    }
    if input.lane.lane_id != expected_lane_id
        || input.days.is_empty()
        || !same_binding(&input.run_binding, &input.initial.binding)
        || !valid_provenance(&input.initial.provenance)
        || !valid_provenance(&input.hydraulics.provenance)
        || !valid_provenance(&input.vegetated.provenance)
        || input.run_binding.calendar != "proleptic_gregorian_utc"
        || calendar(&input.days[0].identity.utc_date).is_err()
    {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v3.common_binding",
        ));
    }
    let management = openwepp_input_contract::parsers::management::parse_management_from_str(
        &input.vegetated.management_utf8,
        openwepp_input_contract::parsers::management::ParseMode::Strict,
    )
    .map_err(|_| SuppliedNativeConversionError::Invalid("supplied_native_v3.management"))?;
    let first_pmet = &input.days[0].pmet_atmosphere;
    let mut receipt_ids = std::collections::BTreeSet::new();
    let mut receipt_intervals = std::collections::BTreeSet::new();
    let required_epoch = format!("{}T00:00:00Z", input.days[0].identity.utc_date);
    if input.run_binding.epoch_utc != required_epoch
        || input.initial.binding.epoch_utc != required_epoch
    {
        return Err(SuppliedNativeConversionError::Invalid(
            "supplied_native_v3.epoch",
        ));
    }
    for (index, day) in input.days.iter().enumerate() {
        let id = &day.identity;
        let start = u64::try_from(index)
            .ok()
            .and_then(|x| x.checked_mul(86_400))
            .and_then(|offset| input.days[0].identity.start_epoch_s.checked_add(offset));
        if id.day_ordinal != index as u64
            || id.day_interval_id != index as u64 + 1
            || id.end_epoch_s
                != id.start_epoch_s.checked_add(86_400).ok_or(
                    SuppliedNativeConversionError::Invalid("supplied_native_v3.epoch"),
                )?
            || Some(id.start_epoch_s) != start
            || id.source_id != input.run_binding.source_id
            || id.provider_id != input.run_binding.provider_id
            || id.tile_id != input.run_binding.tile_id
            || id.area_id != input.run_binding.area_id
            || !strict_date(&id.utc_date)
            || calendar(&id.utc_date).is_err()
            // V3 always emits a sealed successor date.  Keep this boundary
            // local to V3 so V1/V2 historical end-date semantics do not move.
            || v3_next_date(&id.utc_date).is_none()
            || !valid_provenance(&day.forcing_source)
            || !valid_provenance(&day.canopy_boundary.provenance)
            || !valid_provenance(&day.pmet_atmosphere.provenance)
            || !v3_pmet_source_preflight(&day.pmet_atmosphere)
            || !day.growth_weather.temperature_max_c.is_finite()
            || !day.growth_weather.temperature_min_c.is_finite()
            || !day.growth_weather.radiation_mj_m2.is_finite()
            || day.growth_weather.radiation_mj_m2 < 0.0
            || day
                .growth_weather
                .monthly_temperature_max_c
                .iter()
                .any(|value| !value.is_finite())
            || day
                .growth_weather
                .monthly_temperature_min_c
                .iter()
                .any(|value| !value.is_finite())
        {
            return Err(SuppliedNativeConversionError::Invalid(
                "supplied_native_v3.day_binding",
            ));
        }
        if index == 0 && id.start_epoch_s != 0 {
            return Err(SuppliedNativeConversionError::Invalid(
                "supplied_native_v3.day_anchor",
            ));
        }
        if index > 0 {
            let prior = &input.days[index - 1].identity;
            let prior_calendar = calendar(&prior.utc_date)?;
            let current_calendar = calendar(&id.utc_date)?;
            let prior_year_days = if prior_calendar.year % 4 == 0
                && (prior_calendar.year % 100 != 0 || prior_calendar.year % 400 == 0)
            {
                366
            } else {
                365
            };
            let next_date = (current_calendar.year == prior_calendar.year
                && current_calendar.julian_day == prior_calendar.julian_day + 1)
                || (Some(current_calendar.year) == prior_calendar.year.checked_add(1)
                    && prior_calendar.julian_day == prior_year_days
                    && current_calendar.julian_day == 1);
            if id.start_epoch_s != prior.end_epoch_s || !next_date {
                return Err(SuppliedNativeConversionError::Invalid(
                    "supplied_native_v3.day_continuity",
                ));
            }
        }
        if day.pmet_atmosphere.sidecar_utf8 != first_pmet.sidecar_utf8
            || day.pmet_atmosphere.sidecar_sha256 != first_pmet.sidecar_sha256
            || day.pmet_atmosphere.management_crop_name != first_pmet.management_crop_name
            || day.pmet_atmosphere.sidecar_crop_key != first_pmet.sidecar_crop_key
        {
            return Err(SuppliedNativeConversionError::Invalid(
                "supplied_native_v3.pmet_batch",
            ));
        }
        if day.requests.len() != 24 || day.rain_receipts.len() != 24 {
            return Err(SuppliedNativeConversionError::Invalid(
                "supplied_native_v3.all_days_cardinality",
            ));
        }
        // WB14 is an immutable day-level hydraulic witness.  Admission must
        // bind its entire identity/provenance and numeric domain alongside the
        // hourly envelope, before any biological or native-owner mutation.
        if !same_identity(&day.wb14.identity, id)
            || day.wb14.tile_id != input.run_binding.tile_id
            || !valid_text(&day.wb14.receiver_lineage)
            || !valid_provenance(&day.wb14.provenance)
            || !all_finite([
                day.wb14.effective_conductivity_m_s,
                day.wb14.matric_potential_m,
                day.wb14.storage_capacity_m,
                day.wb14.depression_storage_capacity_m,
            ])
            || day.wb14.effective_conductivity_m_s < 0.
            || day.wb14.matric_potential_m < 0.
            || day.wb14.storage_capacity_m < 0.
            || day.wb14.depression_storage_capacity_m < 0.
        {
            return Err(SuppliedNativeConversionError::Invalid(
                "supplied_native_v3.wb14",
            ));
        }
        if !day.canopy_boundary.pai_1.is_finite()
            || day.canopy_boundary.pai_1 <= 0.
            || !valid_text(&day.canopy_boundary.canopy_provider_id)
            || !day.requests.iter().all(|request| {
                request.boundary.pai_1.to_bits() == day.canopy_boundary.pai_1.to_bits()
                    && request.boundary.canopy_provider_id.as_deref()
                        == Some(day.canopy_boundary.canopy_provider_id.as_str())
                    && request.boundary.neutral
            })
        {
            return Err(SuppliedNativeConversionError::Invalid(
                "supplied_native_v3.canopy_boundary",
            ));
        }
        for request_wire in &day.requests {
            let typed = request(request_wire)?;
            openwepp_hillslope_orchestrator::validate_boundary_forcing_domain(
                &typed.boundary,
                &typed.forcing,
            )
            .map_err(SuppliedNativeConversionError::Native)?;
        }
        for receipt_wire in &day.rain_receipts {
            let _ = receipt(receipt_wire)?;
            if !receipt_ids.insert(&receipt_wire.receipt_id)
                || !receipt_intervals.insert(receipt_wire.interval_id)
            {
                return Err(SuppliedNativeConversionError::Invalid(
                    "supplied_native_v3.receipt_identity",
                ));
            }
        }
        let source_year = v3_source_year(&input.days[0].identity.utc_date, &id.utc_date)?;
        let selected =
            openwepp_hillslope_orchestrator::runtime_inputs::select_v3_annual_source_day(
                &management,
                input.vegetated.management_ofe_index,
                source_year,
                calendar(&id.utc_date)?.julian_day,
            )
            .map_err(|_| {
                SuppliedNativeConversionError::Invalid("supplied_native_v3.management_day")
            })?;
        let yearly =
            selected
                .registries
                .yearlies
                .first()
                .ok_or(SuppliedNativeConversionError::Invalid(
                    "supplied_native_v3.management_day",
                ))?;
        let openwepp_input_contract::parsers::management::YearlyScenarioData::Cropland(crop) =
            &yearly.data
        else {
            return Err(SuppliedNativeConversionError::Invalid(
                "supplied_native_v3.management_crop",
            ));
        };
        let plant = selected
            .registries
            .plants
            .get(
                crop.itype
                    .checked_sub(1)
                    .ok_or(SuppliedNativeConversionError::Invalid(
                        "supplied_native_v3.management_crop",
                    ))?,
            )
            .ok_or(SuppliedNativeConversionError::Invalid(
                "supplied_native_v3.management_crop",
            ))?;
        if !matches!(
            &plant.data,
            openwepp_input_contract::parsers::management::PlantScenarioData::Cropland(_)
        ) {
            return Err(SuppliedNativeConversionError::Invalid(
                "supplied_native_v3.management_crop",
            ));
        }
        if day.pmet_atmosphere.management_crop_name != plant.meta.name {
            return Err(SuppliedNativeConversionError::Invalid(
                "supplied_native_v3.management_crop",
            ));
        }
    }
    Ok(())
}

fn v3_pmet_source_preflight(source: &PmetAtmosphereV3) -> bool {
    if sha256_bytes_hex(source.sidecar_utf8.as_bytes()) != source.sidecar_sha256
        || source.management_crop_name.is_empty()
        || source.sidecar_crop_key.is_empty()
        || !source.latitude_degrees.is_finite()
        || !(-90.0..=90.0).contains(&source.latitude_degrees)
        || !source.elevation_m.is_finite()
        || !source.dew_point_c.is_finite()
        || !source.wind10m_m_s.is_finite()
        || source.wind10m_m_s < 0.0
    {
        return false;
    }
    v3_pmet_source(source).is_ok()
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
pub(crate) fn v3_next_date(value: &str) -> Option<String> {
    next_date(value).filter(|successor| strict_date(successor))
}

pub(crate) fn next_date(value: &str) -> Option<String> {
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
        admission, day_envelope, day_packet, decode, decode_v2, decode_v3, decode_v4,
        initial_column, initial_frame, initial_frame_v3, initial_frame_v4, qualified_plant_free,
        run_v4_connected_day, v3_day_envelope, v3_day_packet, validate_canonical_receipts,
        validate_canonical_requests, validate_header, validate_v4_header,
        validate_warm_bare_semantics,
    };
    use crate::errors::SuppliedNativeGroundAdmissionError;
    use openwepp_hillslope_orchestrator::supplied_native_contract::{
        ColdSnowClock, ColdSnowCover, ColdSnowDayV1, ColdSnowMaterial, ColdSnowRawBasis,
        ColdSnowRawSupportV1, ColdSnowSite, DirectGenericColdRunInput, DrySnowProvenance,
        DrySnowReceipt, DrySnowSolverWitness, Provenance,
    };
    use openwepp_hillslope_orchestrator::{
        DirectExecutorMode, DirectFrameExecutor, DirectNativeGroundInterOfeLiquidComponent,
        DirectNativeGroundInterOfeLiquidReceipt, DirectRuntimeError,
        DirectSuppliedNativeV3RestartContext, DirectSuppliedNativeV3RestoreInputs,
    };

    fn v3_wheat_fixture() -> super::SuppliedNativeGroundRunV3 {
        let mut raw: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../tests/fixtures/native_supplied/v3_engineering_forcing.json"
        ))
        .expect("package-owned V3 fixture is JSON");
        raw["days"][0]["growth_weather"]["radiation_mj_m2"] = serde_json::json!(16.81968);
        decode_v3(&serde_json::to_vec(&raw).expect("fixture reserializes"))
            .expect("package-owned V3 fixture remains schema-valid")
    }

    #[test]
    fn v4_admits_only_the_closed_ordered_two_ofe_topology() {
        fn replace_exact_string(value: &mut serde_json::Value, from: &str, to: &str) {
            match value {
                serde_json::Value::String(text) if text == from => *text = to.to_string(),
                serde_json::Value::Array(values) => values
                    .iter_mut()
                    .for_each(|child| replace_exact_string(child, from, to)),
                serde_json::Value::Object(values) => values
                    .values_mut()
                    .for_each(|child| replace_exact_string(child, from, to)),
                _ => {}
            }
        }
        let mut upstream: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../tests/fixtures/native_supplied/v3_engineering_forcing.json"
        ))
        .expect("V3 fixture is JSON");
        upstream["days"][0]["growth_weather"]["radiation_mj_m2"] = serde_json::json!(16.81968);
        let binding = upstream
            .as_object_mut()
            .expect("V3 root object")
            .remove("run_binding")
            .expect("V3 binding");
        let upstream_object = upstream.as_object_mut().expect("V3 root object");
        upstream_object.remove("schema");
        upstream_object.remove("version");
        upstream
            .as_object_mut()
            .expect("V3 root object")
            .insert("binding".to_string(), binding.clone());
        let mut downstream = upstream.clone();
        for (from, to) in [
            ("ofe-1", "ofe-downstream"),
            ("v3-modeled-weather", "v4-downstream-weather"),
            (
                "preston-mn-p4-cli-1990",
                "preston-mn-p4-cli-1990-downstream",
            ),
        ] {
            replace_exact_string(&mut downstream, from, to);
        }
        let down_binding = downstream["binding"]
            .as_object_mut()
            .expect("binding object");
        down_binding.insert("area_id".to_string(), serde_json::json!("ofe-downstream"));
        down_binding.insert("tile_id".to_string(), serde_json::json!("ofe-downstream"));
        down_binding.insert(
            "provider_id".to_string(),
            serde_json::json!("v4-downstream-weather"),
        );
        down_binding.insert("area_m2".to_string(), serde_json::json!(750.0));
        downstream["lane"]["lane_id"] = serde_json::json!(1);
        downstream["initial"]["binding"] = downstream["binding"].clone();
        let input = serde_json::json!({
            "schema": "openwepp.supplied-native-ground",
            "version": 4,
            "topology": {"edges": [{"from_lane": 0, "to_lane": 1}]},
            "lanes": [upstream, downstream],
        });
        let input = decode_v4(&serde_json::to_vec(&input).expect("V4 fixture reserializes"))
            .expect("closed V4 decoder");
        validate_v4_header(&input).expect("ordered two-OFE V4 topology qualifies");
        let execution_input = decode_v4(include_bytes!(
            "../../../../docs/work-packages/20261220-native-connected-hillslope-001/inputs/connected/input.json"
        )).expect("frozen four-cell V4 input decodes");
        validate_v4_header(&execution_input).expect("frozen four-cell V4 qualifies");
        let (mut frame, surfaces) =
            initial_frame_v4(&execution_input).expect("V4 frame qualification");
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        let (upper, lower, transfer) =
            run_v4_connected_day(&executor, &mut frame, &surfaces, &execution_input, 0)
                .expect("two-OFE V4 candidate commits together");
        assert_eq!(upper.lane_id(), 0);
        assert_eq!(lower.lane_id(), 1);
        assert_eq!(lower.packet().inter_ofe_liquid_receipts[0].len(), 3);
        assert!(transfer.iter().all(|hour| {
            hour.wb14_runoff_mass_kg_m2 >= 0.0
                && hour.top_saturation_mass_kg_m2 >= 0.0
                && hour.lateral_mass_kg_m2 >= 0.0
        }));
    }

    #[test]
    fn v4_rejects_closed_constructor_and_future_lane_poisons() {
        let v3 = include_bytes!(
            "../../../../tests/fixtures/native_supplied/v3_engineering_forcing.json"
        );
        assert!(decode_v4(v3).is_err());
        let raw = include_bytes!(
            "../../../../docs/work-packages/20261220-native-connected-hillslope-001/inputs/connected/input.json"
        );
        let base: serde_json::Value = serde_json::from_slice(raw).expect("V4 fixture JSON");
        for (path, value) in [
            (
                "/lanes/1/days/1/identity/utc_date",
                serde_json::json!("1990-02-30"),
            ),
            (
                "/lanes/1/days/1/growth_weather/radiation_mj_m2",
                serde_json::json!(-1.0),
            ),
            (
                "/lanes/1/days/1/pmet_atmosphere/wind10m_m_s",
                serde_json::json!(-1.0),
            ),
        ] {
            let mut poisoned = base.clone();
            *poisoned.pointer_mut(path).expect("fixture path") = value;
            let input = decode_v4(&serde_json::to_vec(&poisoned).expect("poison bytes"))
                .expect("wire remains V4-shaped");
            assert!(
                initial_frame_v4(&input).is_err(),
                "{path} rejects before capable frame"
            );
        }
        for field in ["provider_id", "tile_id", "area_id"] {
            let mut poisoned = base.clone();
            let upstream = poisoned
                .pointer(&format!("/lanes/0/binding/{field}"))
                .expect("upstream binding")
                .clone();
            *poisoned
                .pointer_mut(&format!("/lanes/1/binding/{field}"))
                .expect("downstream binding") = upstream;
            let input = decode_v4(&serde_json::to_vec(&poisoned).expect("poison bytes"))
                .expect("wire remains V4-shaped");
            assert!(
                initial_frame_v4(&input).is_err(),
                "duplicate {field} rejects"
            );
        }
        for (poison, field) in [
            (1, "supplied_native_v4.weather_batch"),
            (2, "supplied_native_v4.weather_batch"),
            (3, "supplied_native_v4.weather_batch"),
            (4, "constructor topology"),
        ] {
            let input = decode_v4(raw).expect("typed V4 fixture");
            super::set_test_v4_factory_poison(poison);
            let error = initial_frame_v4(&input).expect_err("factory poison rejects");
            assert!(
                (poison < 4
                    && matches!(
                        error,
                        super::SuppliedNativeConversionError::Direct(DirectRuntimeError::DirectDomainViolation { field: actual }) if actual == field
                    ))
                    || (poison == 4
                        && matches!(
                            error,
                            super::SuppliedNativeConversionError::Direct(
                                DirectRuntimeError::InvalidLaneTopology { .. }
                            )
                        )),
                "prepared typed V4 poison {poison} reaches factory field {field}: {error:?}"
            );
        }
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "The real capability replay and custody vectors share one prepared connected execution."
    )]
    fn v4_transfer_receipt_vectors_reject_before_lower_mutation() {
        let input = decode_v4(include_bytes!(
            "../../../../docs/work-packages/20261220-native-connected-hillslope-001/inputs/connected/input.json"
        )).expect("frozen V4 input");
        let (mut frame, surfaces) = initial_frame_v4(&input).expect("V4 frame");
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        let (upper, lower, _) = run_v4_connected_day(&executor, &mut frame, &surfaces, &input, 0)
            .expect("completed source pair");
        let capability = lower
            .packet()
            .v4_transfer_capability
            .as_deref()
            .expect("real sealed transfer capability");
        let mut replay_input = lower.packet().clone();
        replay_input.inter_ofe_liquid_receipts = std::array::from_fn(|_| Vec::new());
        replay_input.v4_transfer_capability = None;
        DirectFrameExecutor::materialize_v4_transfer_receipts(capability, &mut replay_input)
            .expect("real capability materializes once");
        let replay_before = replay_input.clone();
        assert!(matches!(
            DirectFrameExecutor::materialize_v4_transfer_receipts(capability, &mut replay_input),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v4.transfer_capability"
            })
        ));
        assert_eq!(
            replay_input, replay_before,
            "replayed materialization leaves target unchanged"
        );
        let mut empty_lower = lower.packet().clone();
        empty_lower.inter_ofe_liquid_receipts = std::array::from_fn(|_| Vec::new());
        empty_lower.v4_transfer_capability = None;
        assert!(matches!(
            DirectFrameExecutor::mint_v4_transfer_capability(&upper, &empty_lower, f64::NAN),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v4.transfer_capability"
            })
        ));
        let overflow_capability = DirectFrameExecutor::mint_v4_transfer_capability(
            &upper,
            &empty_lower,
            f64::MIN_POSITIVE,
        )
        .expect("finite tiny receiver area mints a real capability");
        let overflow_before = empty_lower.clone();
        assert!(matches!(
            DirectFrameExecutor::materialize_v4_transfer_receipts(
                &overflow_capability,
                &mut empty_lower
            ),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v4.area_ratio"
            })
        ));
        assert_eq!(
            empty_lower, overflow_before,
            "overflow ratio leaves lower input unchanged"
        );
        let weather = |day_index: usize| {
            let day = &input.lanes[1].days[day_index];
            openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeAnnualGrowthWeather {
                calendar_date: day.identity.utc_date.clone(),
                day_index,
                source_year: super::v3_source_year(
                    &input.lanes[1].days[0].identity.utc_date,
                    &day.identity.utc_date,
                )
                .expect("year"),
                runtime_day_of_year: super::calendar(&day.identity.utc_date)
                    .expect("date")
                    .julian_day,
                temperature_max_c: day.growth_weather.temperature_max_c,
                temperature_min_c: day.growth_weather.temperature_min_c,
                radiation_mj_m2: day.growth_weather.radiation_mj_m2,
                monthly_temperature_max_c: day.growth_weather.monthly_temperature_max_c,
                monthly_temperature_min_c: day.growth_weather.monthly_temperature_min_c,
                soil_depth_m: input.lanes[1].hydraulics.subsurface.soil_depth_m,
                pmet_source: Some(super::v3_pmet_source(&day.pmet_atmosphere).expect("PMET")),
            }
        };
        let seal =
            DirectFrameExecutor::prepare_supplied_native_v4_annual_biology(&frame, weather(1), 1)
                .expect("next biology seal");
        for (vector, expected_field) in [
            ("stale", "supplied_native_v4.transfer_capability"),
            ("crossbound", "supplied_native_v4.transfer_capability"),
            ("missing", "supplied_native_v4.transfer_capability"),
            ("duplicate", "supplied_native_v4.transfer_capability"),
            ("lineage", "supplied_native_v4.transfer_receipt_custody"),
            ("source-swap", "supplied_native_v4.transfer_receipt_custody"),
            ("wrong-hour", "supplied_native_v4.transfer_receipt_custody"),
            ("ratio", "supplied_native_v4.transfer_receipt_custody"),
        ] {
            let mut packet =
                openwepp_hillslope_orchestrator::DirectPublicationDayInput::calendar_only(
                    openwepp_hillslope_orchestrator::DirectPublicationCalendarDay {
                        year: 1990,
                        month: 5,
                        day_of_month: 9,
                        julian_day: 129,
                        water_year: 1990,
                    },
                );
            packet.native_ground_day_input = Some(Box::new(lower.packet().clone()));
            let native = packet
                .native_ground_day_input
                .as_mut()
                .expect("native packet");
            match vector {
                "stale" => native.identity.day_index = native.identity.day_index.saturating_add(1),
                "crossbound" => native.source_id = "foreign-source".to_string(),
                "missing" => {
                    native.inter_ofe_liquid_receipts[0].pop();
                }
                "duplicate" => {
                    let extra = native.inter_ofe_liquid_receipts[0][0].clone();
                    native.inter_ofe_liquid_receipts[0].push(extra);
                }
                "lineage" => {
                    native.inter_ofe_liquid_receipts[0][0].receiver_lineage = "collision".into();
                }
                "source-swap" => native.inter_ofe_liquid_receipts[0].swap(0, 1),
                "wrong-hour" => {
                    native.requests[0].interval.interval_id =
                        native.requests[0].interval.interval_id.saturating_add(1);
                }
                "ratio" => {
                    native.inter_ofe_liquid_receipts[0][0].mass =
                        openwepp_unit_boundary::AreaMass::try_new(
                            native.inter_ofe_liquid_receipts[0][0].mass.as_kg_m2() + 1.0,
                        )
                        .expect("finite");
                }
                _ => unreachable!(),
            }
            let before = frame.clone();
            let error = executor
                .run_supplied_native_v4_daily_packet(
                    &mut frame,
                    &packet,
                    lower.envelope(),
                    &seal,
                    1,
                )
                .expect_err("tampered V4 transfer rejects");
            assert!(
                matches!(error, DirectRuntimeError::DirectDomainViolation { field } if field == expected_field)
            );
            assert_eq!(frame, before, "{vector} rejects before lower mutation");
        }
    }

    #[test]
    fn indexed_vegetated_candidate_rejects_foreign_lane_before_packet_mutation() {
        let input = v3_wheat_fixture();
        let (mut frame, surfaces) = initial_frame_v3(&input).expect("qualified V3 frame");
        let weather = v3_weather(&input);
        let seal = DirectFrameExecutor::prepare_supplied_native_annual_biology(&frame, weather)
            .expect("qualified biology");
        let residue = surfaces
            .native_cropland_residue_seed
            .as_ref()
            .expect("qualified residue");
        let packet = v3_day_packet(&input, 0, &seal, residue).expect("qualified packet");
        let envelope = v3_day_envelope(&input, 0).expect("qualified envelope");
        let error = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_supplied_native_v4_daily_packet(&mut frame, &packet, &envelope, &seal, 1)
            .expect_err("foreign lane must reject before indexing");
        assert!(matches!(
            error,
            DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v4.topology"
            }
        ));
    }

    #[test]
    fn v3_rejects_injected_inter_ofe_liquid_before_candidate_mutation() {
        let input = v3_wheat_fixture();
        let (mut frame, surfaces) = initial_frame_v3(&input).expect("qualified V3 frame");
        let seal =
            DirectFrameExecutor::prepare_supplied_native_annual_biology(&frame, v3_weather(&input))
                .expect("qualified biology");
        let residue = surfaces
            .native_cropland_residue_seed
            .as_ref()
            .expect("residue");
        let mut packet = v3_day_packet(&input, 0, &seal, residue).expect("qualified packet");
        packet
            .native_ground_day_input
            .as_mut()
            .expect("native packet")
            .inter_ofe_liquid_receipts[0]
            .push(DirectNativeGroundInterOfeLiquidReceipt {
                component: DirectNativeGroundInterOfeLiquidComponent::Wb14Runoff,
                mass: openwepp_unit_boundary::AreaMass::try_new(1.0).expect("mass"),
                enthalpy: openwepp_unit_boundary::AreaEnergy::try_new(1.0).expect("energy"),
                receiver_lineage: "forged".to_string(),
            });
        let envelope = v3_day_envelope(&input, 0).expect("qualified envelope");
        let error = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_supplied_native_v3_daily_packet(&mut frame, &packet, &envelope, &seal)
            .expect_err("V3 has no upstream liquid capability");
        assert!(matches!(
            error,
            DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.inter_ofe_receipt"
            }
        ));
    }

    fn v3_weather(
        input: &super::SuppliedNativeGroundRunV3,
    ) -> openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeAnnualGrowthWeather {
        let day = &input.days[0];
        openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeAnnualGrowthWeather {
            calendar_date: day.identity.utc_date.clone(),
            day_index: 0,
            source_year: 0,
            runtime_day_of_year: super::calendar(&day.identity.utc_date)
                .expect("fixture date")
                .julian_day,
            temperature_max_c: day.growth_weather.temperature_max_c,
            temperature_min_c: day.growth_weather.temperature_min_c,
            radiation_mj_m2: day.growth_weather.radiation_mj_m2,
            monthly_temperature_max_c: day.growth_weather.monthly_temperature_max_c,
            monthly_temperature_min_c: day.growth_weather.monthly_temperature_min_c,
            soil_depth_m: input.hydraulics.subsurface.soil_depth_m,
            pmet_source: Some(
                super::v3_pmet_source(&day.pmet_atmosphere).expect("fixture PMET source"),
            ),
        }
    }

    /// Changes one scalar in serializer-produced checkpoint bytes without
    /// changing object order, so restore reaches the semantic guard.
    fn replace_canonical_number_after(
        checkpoint: &[u8],
        start: &str,
        field: &str,
        replacement: &str,
    ) -> Vec<u8> {
        let text = std::str::from_utf8(checkpoint).expect("checkpoint is UTF-8 JSON");
        let start_at = text
            .find(start)
            .expect("checkpoint contains selected object");
        let field_at = start_at
            + text[start_at..]
                .find(field)
                .expect("selected object contains scalar field");
        let value_at = field_at + field.len();
        let value_end = text[value_at..]
            .find([',', '}'])
            .map(|offset| value_at + offset)
            .expect("scalar field ends canonically");
        let mut changed = String::with_capacity(text.len() + replacement.len());
        changed.push_str(&text[..value_at]);
        changed.push_str(replacement);
        changed.push_str(&text[value_end..]);
        changed.into_bytes()
    }

    fn replace_canonical_array<T: serde::Serialize>(
        checkpoint: &[u8],
        field: &str,
        original: &T,
        replacement: &T,
    ) -> Vec<u8> {
        let text = std::str::from_utf8(checkpoint).expect("canonical JSON");
        let key = serde_json::to_string(field).expect("field name");
        let old = format!(
            "{key}:{}",
            serde_json::to_string(original).expect("old array")
        );
        let new = format!(
            "{key}:{}",
            serde_json::to_string(replacement).expect("new array")
        );
        assert_eq!(text.matches(&old).count(), 1, "one exact canonical field");
        text.replacen(&old, &new, 1).into_bytes()
    }

    fn mutate_canonical_consumer_ids(
        checkpoint: &[u8],
        field: &str,
        mutation: impl FnOnce(&mut Vec<String>),
    ) -> Vec<u8> {
        let outer: serde_json::Value = serde_json::from_slice(checkpoint).expect("outer JSON");
        let original: Vec<u8> = serde_json::from_value(outer["consumer_checkpoint"].clone())
            .expect("native checkpoint bytes");
        let inner: serde_json::Value = serde_json::from_slice(&original).expect("native JSON");
        let old_ids: Vec<String> = serde_json::from_value(inner[field].clone()).expect("ID array");
        let mut new_ids = old_ids.clone();
        mutation(&mut new_ids);
        let changed = replace_canonical_array(&original, field, &old_ids, &new_ids);
        replace_canonical_array(checkpoint, "consumer_checkpoint", &original, &changed)
    }

    fn duplicate_first_canonical_string(checkpoint: &[u8], array: &str) -> Vec<u8> {
        let text = std::str::from_utf8(checkpoint).expect("checkpoint is UTF-8 JSON");
        let begin = text
            .find(array)
            .expect("checkpoint contains identity array")
            + array.len();
        let value_begin = begin + 1;
        let value_end = value_begin
            + text[value_begin..]
                .find('"')
                .expect("first identity closes");
        let value = &text[value_begin..value_end];
        let mut changed = String::with_capacity(text.len() + value.len() + 3);
        changed.push_str(&text[..=value_end]);
        changed.push(',');
        changed.push('"');
        changed.push_str(value);
        changed.push('"');
        changed.push_str(&text[value_end + 1..]);
        changed.into_bytes()
    }

    #[test]
    fn v3_source_selector_rejects_source_actions_and_unsupported_year_transition() {
        let input = v3_wheat_fixture();
        let management = openwepp_input_contract::parsers::management::parse_management_from_str(
            &input.vegetated.management_utf8,
            openwepp_input_contract::parsers::management::ParseMode::Strict,
        )
        .expect("fixture management parses");
        // The selected first source slot is winter wheat: its source planting
        // and harvest days are not admissible V3 no-action biology days.
        assert!(
            openwepp_hillslope_orchestrator::runtime_inputs::select_v3_annual_source_day(
                &management,
                1,
                0,
                274,
            )
            .is_err()
        );
        assert!(
            openwepp_hillslope_orchestrator::runtime_inputs::select_v3_annual_source_day(
                &management,
                1,
                0,
                227,
            )
            .is_err()
        );
        // A missing source-year slot is fail-closed instead of inferring one.
        assert!(
            openwepp_hillslope_orchestrator::runtime_inputs::select_v3_annual_source_day(
                &management,
                1,
                30,
                125,
            )
            .is_err()
        );
    }

    #[test]
    fn v3_header_rejects_forged_ordinal_date_and_epoch_before_frame_mutation() {
        let input = v3_wheat_fixture();
        assert!(super::validate_v3_header(&input).is_ok());

        let mut ordinal = v3_wheat_fixture();
        ordinal.days[0].identity.day_ordinal = 1;
        assert!(super::validate_v3_header(&ordinal).is_err());
        assert!(initial_frame_v3(&ordinal).is_err());

        let mut date = v3_wheat_fixture();
        date.days[0].identity.utc_date = "1990-02-30".to_owned();
        assert!(super::validate_v3_header(&date).is_err());
        assert!(initial_frame_v3(&date).is_err());

        let mut epoch = v3_wheat_fixture();
        epoch.run_binding.epoch_utc = "2026-01-01T00:00:00Z".to_owned();
        epoch.initial.binding.epoch_utc = "2026-01-01T00:00:00Z".to_owned();
        assert!(super::validate_v3_header(&epoch).is_err());
        assert!(initial_frame_v3(&epoch).is_err());

        let mut nonneutral = v3_wheat_fixture();
        nonneutral.days[0].requests[0].boundary.neutral = false;
        assert!(super::validate_v3_header(&nonneutral).is_err());

        let mut recycled_receipt = v3_wheat_fixture();
        recycled_receipt.days[1].rain_receipts[0].receipt_id =
            recycled_receipt.days[0].rain_receipts[0].receipt_id.clone();
        assert!(super::validate_v3_header(&recycled_receipt).is_err());

        let mut forged_wb14 = v3_wheat_fixture();
        forged_wb14.days[0].wb14.storage_capacity_m = f64::NAN;
        assert!(super::validate_v3_header(&forged_wb14).is_err());

        let mut later_radiation = v3_wheat_fixture();
        later_radiation.days[1].growth_weather.radiation_mj_m2 = -1.0;
        assert!(super::validate_v3_header(&later_radiation).is_err());
        assert!(initial_frame_v3(&later_radiation).is_err());
    }

    #[test]
    fn v3_pmet_sidecar_rejects_digest_duplicate_and_crop_substitution_before_frame() {
        let mut digest = v3_wheat_fixture();
        digest.days[0].pmet_atmosphere.sidecar_utf8.push('x');
        assert!(super::validate_v3_header(&digest).is_err());
        assert!(initial_frame_v3(&digest).is_err());

        let mut duplicate = v3_wheat_fixture();
        duplicate.days[0].pmet_atmosphere.sidecar_utf8 =
            "Whe_27068,0.8,0.5,wheat\nWhe_27068,0.8,0.5,wheat\n".to_owned();
        duplicate.days[0].pmet_atmosphere.sidecar_sha256 = crate::shared::sha256_bytes_hex(
            duplicate.days[0].pmet_atmosphere.sidecar_utf8.as_bytes(),
        );
        assert!(super::validate_v3_header(&duplicate).is_err());

        let mut crop = v3_wheat_fixture();
        crop.days[0].pmet_atmosphere.sidecar_crop_key = "Bar_9949".to_owned();
        assert!(super::validate_v3_header(&crop).is_err());

        let mut invalid_wind = v3_wheat_fixture();
        invalid_wind.days[0].pmet_atmosphere.wind10m_m_s = -0.1;
        assert!(super::validate_v3_header(&invalid_wind).is_err());

        let mut management_crop = v3_wheat_fixture();
        management_crop.days[0].pmet_atmosphere.management_crop_name = "Bar_9949".to_owned();
        assert!(super::validate_v3_header(&management_crop).is_err());
    }

    #[test]
    fn frozen_limited_and_sufficient_v3_headers_qualify_without_execution() {
        for bytes in [
            include_bytes!("../../../../docs/work-packages/20261218-native-vegetated-hillslope-001/inputs/limited/input.json").as_slice(),
            include_bytes!("../../../../docs/work-packages/20261218-native-vegetated-hillslope-001/inputs/sufficient/input.json").as_slice(),
        ] {
            let input = decode_v3(bytes).expect("frozen V3 input parses");
            super::validate_v3_header(&input).expect("frozen V3 header qualifies");
            for index in 0..input.days.len() {
                super::v3_day_envelope(&input, index)
                    .expect("every frozen V3 common day qualifies before mutation");
            }
            let _ = initial_frame_v3(&input).expect("frozen V3 initial frame qualifies");
        }
    }

    #[test]
    fn v3_successor_keeps_legacy_calendar_boundary() {
        assert_eq!(
            super::next_date("9999-12-31").as_deref(),
            Some("10000-01-01")
        );
        assert_eq!(super::v3_next_date("9999-12-31"), None);
        assert_eq!(
            super::v3_next_date("9999-01-01").as_deref(),
            Some("9999-01-02")
        );
        assert_eq!(
            super::v3_next_date("2000-02-28").as_deref(),
            Some("2000-02-29")
        );
        assert_eq!(
            super::v3_next_date("1900-02-28").as_deref(),
            Some("1900-03-01")
        );
    }

    #[test]
    fn frozen_non_dyadic_wet_v5_v6_roundtrip() {
        let bytes = include_bytes!(
            "../../../../docs/work-packages/20261220-native-connected-hillslope-001/artifacts/wet-upper-correction-01/input.json"
        );
        let input = decode_v3(bytes).expect("wet input");
        let (mut frame, surfaces) = initial_frame_v3(&input).expect("frame");
        let residue = surfaces
            .native_cropland_residue_seed
            .clone()
            .expect("residue");
        let day = &input.days[0];
        let weather =
            openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeAnnualGrowthWeather {
                calendar_date: day.identity.utc_date.clone(),
                day_index: 0,
                source_year: super::v3_source_year(&day.identity.utc_date, &day.identity.utc_date)
                    .expect("year"),
                runtime_day_of_year: super::calendar(&day.identity.utc_date)
                    .expect("date")
                    .julian_day,
                temperature_max_c: day.growth_weather.temperature_max_c,
                temperature_min_c: day.growth_weather.temperature_min_c,
                radiation_mj_m2: day.growth_weather.radiation_mj_m2,
                monthly_temperature_max_c: day.growth_weather.monthly_temperature_max_c,
                monthly_temperature_min_c: day.growth_weather.monthly_temperature_min_c,
                soil_depth_m: input.hydraulics.subsurface.soil_depth_m,
                pmet_source: Some(super::v3_pmet_source(&day.pmet_atmosphere).expect("pmet")),
            };
        let seal = DirectFrameExecutor::prepare_supplied_native_annual_biology(&frame, weather)
            .expect("biology");
        let packet = v3_day_packet(&input, 0, &seal, &residue).expect("packet");
        let envelope = super::v3_day_envelope(&input, 0).expect("envelope");
        let result = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_supplied_native_v3_daily_packet(&mut frame, &packet, &envelope, &seal)
            .expect("wet day");
        let v5 =
            openwepp_hillslope_output::native_daily_sink::render_native_vegetated_daily_sink_v5(
                &result,
            )
            .expect("v5");
        let v6 =
            openwepp_hillslope_output::native_daily_sink::render_native_vegetated_daily_sink_v6(
                &result,
            )
            .expect("v6");
        let root =
            std::env::temp_dir().join(format!("openwepp-wet-roundtrip-{}", std::process::id()));
        let digest = crate::shared::sha256_bytes_hex(bytes);
        let request = crate::hillslope::supplied_native_publication::NativeDayPublication {
            native_daily: &root,
            run_id: input.run_binding.run_id,
            day_ordinal: 0,
            day_interval_id: 1,
            utc_date: &day.identity.utc_date,
            supplied_json_sha256: &digest,
            runfile_sha256: &"a".repeat(64),
            supplied_pointer: "wet-test",
            sink_bytes: &v5,
            v4_parameters: None,
            v5_source: Some(&input),
            v2_source: None,
        };
        crate::hillslope::supplied_native_publication::publish_native_day(&request)
            .expect("v5 reader");
        let v6_request = crate::hillslope::supplied_native_publication::NativeDayPublication {
            native_daily: &root.join("v6"),
            sink_bytes: &v6,
            ..request.clone()
        };
        crate::hillslope::supplied_native_publication::publish_native_day(&v6_request)
            .expect("v6 reader");
        let wire: serde_json::Value = serde_json::from_slice(&v5).expect("wire");
        for (hour, receipt) in input.days[0].rain_receipts.iter().enumerate() {
            assert_eq!(
                wire["diagnostics"]["hourly"][hour]["ledger"]["rain_mass_in_kg_m2"]
                    .as_f64()
                    .expect("mass")
                    .to_bits(),
                receipt.mass_kg_m2.to_bits()
            );
            assert_eq!(
                wire["diagnostics"]["hourly"][hour]["ledger"]["rain_energy_in_j_m2"]
                    .as_f64()
                    .expect("heat")
                    .to_bits(),
                receipt.enthalpy_j_m2.to_bits()
            );
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)] // Both-arm restart/atomicity fixture is intentionally cohesive.
    fn v3_first_midnight_checkpoint_restores_fresh_owner_and_preserves_day_two_sink() {
        for bytes in [
            include_bytes!("../../../../docs/work-packages/20261218-native-vegetated-hillslope-001/inputs/limited/input.json").as_slice(),
            include_bytes!("../../../../docs/work-packages/20261218-native-vegetated-hillslope-001/inputs/sufficient/input.json").as_slice(),
        ] {
        let input = decode_v3(bytes).expect("frozen V3 input parses");
        let (mut frame, surfaces) = initial_frame_v3(&input).expect("qualified initial frame");
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        let residue = surfaces.native_cropland_residue_seed.clone().expect("residue seed");
        let source_column = super::initial_column_v3(&input, &residue).expect("qualified source column");
        assert!(openwepp_hillslope_orchestrator::project_native_cropland_material_genesis(
            &residue,
            "A".repeat(64),
            input.vegetated.management_ofe_index,
            source_column.parameters.litter_dry_density_kg_m3,
        ).is_err(), "public material genesis rejects noncanonical digest text");
        let weather = |index: usize| {
            let day = &input.days[index];
            openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeAnnualGrowthWeather { calendar_date: day.identity.utc_date.clone(), day_index: index, source_year: super::v3_source_year(&input.days[0].identity.utc_date, &day.identity.utc_date).expect("year"), runtime_day_of_year: super::calendar(&day.identity.utc_date).expect("date").julian_day, temperature_max_c: day.growth_weather.temperature_max_c, temperature_min_c: day.growth_weather.temperature_min_c, radiation_mj_m2: day.growth_weather.radiation_mj_m2, monthly_temperature_max_c: day.growth_weather.monthly_temperature_max_c, monthly_temperature_min_c: day.growth_weather.monthly_temperature_min_c, soil_depth_m: input.hydraulics.subsurface.soil_depth_m, pmet_source: Some(super::v3_pmet_source(&day.pmet_atmosphere).expect("pmet")) }
        };
        let seal0 = DirectFrameExecutor::prepare_supplied_native_annual_biology(&frame, weather(0)).expect("day zero biology");
        let packet0 = v3_day_packet(&input, 0, &seal0, &residue).expect("day zero packet");
        let percolation = packet0.percolation_inputs.clone().expect("first-day percolation");
        let subsurface = packet0.subsurface_compute_inputs.clone().expect("first-day subsurface");
        let envelope0 = super::v3_day_envelope(&input, 0).expect("day zero envelope");
        let result0 = executor.run_supplied_native_v3_daily_packet(&mut frame, &packet0, &envelope0, &seal0).expect("first committed day");
        let sink0 = openwepp_hillslope_output::native_daily_sink::render_native_vegetated_daily_sink_v5(&result0).expect("first sink");
        let context = DirectSuppliedNativeV3RestartContext { runfile_sha256: "a".repeat(64), supplied_sha256: crate::shared::sha256_bytes_hex(bytes), management_sha256: input.vegetated.management_sha256.clone(), sidecar_sha256: input.days[0].pmet_atmosphere.sidecar_sha256.clone(), committed_day_ordinal: 0, committed_day_interval_id: 1, committed_sink_sha256: crate::shared::sha256_bytes_hex(&sink0), committed_day_manifest_sha256: "b".repeat(64) };
        let checkpoint = frame.serialize_supplied_native_v3_checkpoint(0, &context).expect("checkpoint");
        let (mut restored, _) = initial_frame_v3(&input).expect("fresh qualified frame");
        let native_daily = std::env::temp_dir().join(format!(
            "openwepp-v5-biology-readback-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("clock").as_nanos(),
        ));
        let expected_v5_request = crate::hillslope::supplied_native_publication::NativeDayPublication { native_daily: &native_daily, run_id: input.run_binding.run_id, day_ordinal: 0, day_interval_id: 1, utc_date: &input.days[0].identity.utc_date, supplied_json_sha256: &context.supplied_sha256, runfile_sha256: &context.runfile_sha256, supplied_pointer: "test", sink_bytes: &sink0, v4_parameters: None, v5_source: Some(&input), v2_source: None };
        crate::hillslope::supplied_native_publication::publish_native_day(&expected_v5_request).expect("publish genuine day-zero V5");
        let expected_v5 = crate::hillslope::supplied_native_publication::authenticated_v5_checkpoint_witness(&sink0, &context.committed_sink_sha256, &expected_v5_request).expect("typed V5 terminal");
        // The V6 reader is exercised on exact renderer bytes, independently
        // of the private checkpoint carrier.  Mutations are rehashed so this
        // is semantic public readback, not a digest rejection.
        let sink0_v6 = openwepp_hillslope_output::native_daily_sink::render_native_vegetated_daily_sink_v6(&result0).expect("first V6 sink");
        let v6_daily = native_daily.join("v6");
        let v6_request = crate::hillslope::supplied_native_publication::NativeDayPublication { native_daily: &v6_daily, sink_bytes: &sink0_v6, ..expected_v5_request.clone() };
        crate::hillslope::supplied_native_publication::publish_native_day(&v6_request).expect("publish genuine day-zero V6");
        crate::hillslope::supplied_native_publication::authenticated_v5_checkpoint_witness(&sink0_v6, &crate::shared::sha256_bytes_hex(&sink0_v6), &v6_request).expect("public V6 reader accepts genuine day zero");
        let actual_v6: serde_json::Value = serde_json::from_slice(&sink0_v6).expect("actual V6");
        for (ordinal, snapshot) in result0.inventory().receipt_snapshots().enumerate() {
            let captured = &actual_v6["hydraulic_witness"]["hours"][ordinal];
            let thermal = captured["thermal_post_state"].as_object().expect("thermal endpoint");
            let litter = thermal["litter"].as_object().expect("thermal litter");
            let original = &snapshot.thermal_poststate().litter;
            assert_eq!(litter["total_water_kg_m2"].as_f64().expect("litter water").to_bits(), original.total_water.as_kg_m2().to_bits());
            assert_eq!(litter["liquid_kg_m2"].as_f64().expect("litter liquid").to_bits(), original.liquid.as_kg_m2().to_bits());
            assert_eq!(litter["ice_kg_m2"].as_f64().expect("litter ice").to_bits(), original.ice.as_kg_m2().to_bits());
            assert_eq!(litter["enthalpy_j_m2"].as_f64().expect("litter enthalpy").to_bits(), original.enthalpy.as_j_m2().to_bits());
            assert_eq!(litter["temperature_k"].as_f64().expect("litter temperature").to_bits(), original.temperature.as_kelvin().to_bits());
            assert_eq!(captured["tile_drainage_after_m"].as_f64().expect("tile carry").to_bits(), snapshot.v6_tile_drainage_after_m().to_bits());
            for (captured, original) in thermal["soil"].as_array().expect("thermal soil").iter().zip(&snapshot.thermal_poststate().soil) {
                assert_eq!(captured["total_water_kg_m2"].as_f64().expect("soil water").to_bits(), original.total_water.as_kg_m2().to_bits());
                assert_eq!(captured["enthalpy_j_m2"].as_f64().expect("soil enthalpy").to_bits(), original.enthalpy.as_j_m2().to_bits());
                assert_eq!(captured["temperature_k"].as_f64().expect("soil temperature").to_bits(), original.temperature.as_kelvin().to_bits());
            }
            if ordinal == 23 {
                for (captured, original) in actual_v6["hydraulic_witness"]["uptake"]["demand_scratch_m"].as_array().expect("demand scratch").iter().zip(snapshot.v6_demand_scratch_m().expect("original demand scratch")) {
                    assert_eq!(captured.as_f64().expect("captured demand").to_bits(), original.to_bits());
                }
                for (captured, original) in actual_v6["hydraulic_witness"]["uptake"]["pre_swu_scratch_m"].as_array().expect("pre SWU scratch").iter().zip(snapshot.v6_pre_swu_scratch_m().expect("original pre SWU scratch")) {
                    assert_eq!(captured.as_f64().expect("captured pre SWU").to_bits(), original.to_bits());
                }
            }
        }
        let demand = actual_v6["hydraulic_witness"]["uptake"]["demand_scratch_m"]
            .as_array()
            .expect("captured demand scratch");
        let pre_swu = actual_v6["hydraulic_witness"]["uptake"]["pre_swu_scratch_m"]
            .as_array()
            .expect("captured pre SWU scratch");
        let v5_uptake = actual_v6["vegetation"]["uptake"]
            .as_array()
            .expect("V5 uptake anchors");
        assert_eq!(demand.len(), pre_swu.len());
        assert_eq!(pre_swu.len(), v5_uptake.len());
        let mut demand_pre_swu_differences = 0_usize;
        let mut pre_swu_total_v5_bit_mismatches = 0_usize;
        let mut recovered_pre_swu_bit_mismatches = 0_usize;
        let mut demand_roundtrip_bit_mismatches = 0_usize;
        let mut pre_swu_roundtrip_bit_mismatches = 0_usize;
        for (layer, ((demand, pre_swu), anchor)) in demand.iter().zip(pre_swu).zip(v5_uptake).enumerate() {
            let demand = demand.as_f64().expect("finite demand scratch");
            let pre_swu = pre_swu.as_f64().expect("finite pre SWU scratch");
            let late_pre_liquid_m = anchor["pre_liquid_kg_m2"]
                .as_f64()
                .expect("V5 pre-liquid anchor")
                / 1000.0;
            let captured_thermal_liquid_m = actual_v6["hydraulic_witness"]["hours"][23]
                ["thermal_post_state"]["soil"][layer]["liquid_kg_m2"]
                .as_f64()
                .expect("captured thermal liquid")
                / 1000.0;
            let source_r0_m = percolation.layers[layer].residual_theta
                * percolation.layers[layer].depth_m;
            let canonical_anchor_m = captured_thermal_liquid_m.min(source_r0_m);
            let original_pre_swu_total_m = canonical_anchor_m + pre_swu;
            let recovered_pre_swu_m = late_pre_liquid_m - canonical_anchor_m;
            demand_pre_swu_differences += usize::from(demand.to_bits() != pre_swu.to_bits());
            pre_swu_total_v5_bit_mismatches += usize::from(
                original_pre_swu_total_m.to_bits() != late_pre_liquid_m.to_bits(),
            );
            recovered_pre_swu_bit_mismatches +=
                usize::from(recovered_pre_swu_m.to_bits() != pre_swu.to_bits());
            demand_roundtrip_bit_mismatches +=
                usize::from(demand.to_bits() != (demand * 1000.0 / 1000.0).to_bits());
            pre_swu_roundtrip_bit_mismatches +=
                usize::from(pre_swu.to_bits() != (pre_swu * 1000.0 / 1000.0).to_bits());
        }
        eprintln!(
            "V6 stage measurement: demand_vs_pre_swu={demand_pre_swu_differences}/{}, pre_swu_total_vs_V5={pre_swu_total_v5_bit_mismatches}/{}, recovered_pre_swu_vs_original={recovered_pre_swu_bit_mismatches}/{}, demand_roundtrip={demand_roundtrip_bit_mismatches}/{}, pre_swu_roundtrip={pre_swu_roundtrip_bit_mismatches}/{}",
            demand.len(), pre_swu.len(), pre_swu.len(), demand.len(), pre_swu.len()
        );
        let assert_v6_rejected = |value: serde_json::Value, expected_guard: &str| {
            let changed = serde_json::to_vec(&value).expect("mutated V6 JSON");
            let changed_request = crate::hillslope::supplied_native_publication::NativeDayPublication { sink_bytes: &changed, ..v6_request.clone() };
            let error = crate::hillslope::supplied_native_publication::authenticated_v5_checkpoint_witness(&changed, &crate::shared::sha256_bytes_hex(&changed), &changed_request).expect_err("rehashed V6 semantic mutation must reject");
            assert!(matches!(error, crate::hillslope::supplied_native_publication::NativeDayPublicationError::InvalidRequest(field) if field == expected_guard), "unexpected V6 guard: {error}");
        };
        let empty_hour = actual_v6["diagnostics"]["hourly"]
            .as_array()
            .expect("diagnostic hours")
            .iter()
            .position(|hour| hour["edges"].as_array().is_some_and(Vec::is_empty))
            .expect("genuine empty gross plan");
        assert!(actual_v6["diagnostics"]["hourly"][empty_hour]["edges"]
            .as_array()
            .expect("empty gross edges")
            .is_empty());
        let mut litter_copy = actual_v6.clone();
        let original_litter_h = litter_copy["hydraulic_witness"]["hours"][0]
            ["thermal_post_state"]["litter"]["enthalpy_j_m2"]
            .as_f64()
            .expect("litter enthalpy");
        litter_copy["hydraulic_witness"]["hours"][0]["thermal_post_state"]["litter"]
            ["enthalpy_j_m2"] = serde_json::json!(f64::from_bits(original_litter_h.to_bits() + 1));
        assert_v6_rejected(litter_copy, "sink V6 transport litter copy");
        let mut phase_cache = actual_v6.clone();
        let original_liquid = phase_cache["hydraulic_witness"]["hours"][0]
            ["thermal_post_state"]["soil"][0]["liquid_kg_m2"]
            .as_f64()
            .expect("phase liquid");
        phase_cache["hydraulic_witness"]["hours"][0]["thermal_post_state"]["soil"][0]
            ["liquid_kg_m2"] = serde_json::json!(f64::from_bits(original_liquid.to_bits() + 1));
        assert_v6_rejected(phase_cache, "sink V6 state");
        let mut empty_endpoint = actual_v6.clone();
        let original_h = empty_endpoint["hydraulic_witness"]["hours"][empty_hour]
            ["thermal_post_state"]["soil"][0]["enthalpy_j_m2"]
            .as_f64()
            .expect("empty thermal enthalpy");
        empty_endpoint["hydraulic_witness"]["hours"][empty_hour]["thermal_post_state"]["soil"][0]
            ["enthalpy_j_m2"] = serde_json::json!(f64::from_bits(original_h.to_bits() + 1));
        assert_v6_rejected(empty_endpoint, "sink V6 empty transport endpoint");
        let mut scratch = actual_v6.clone();
        scratch["hydraulic_witness"]["uptake"]["demand_scratch_m"][0] = serde_json::json!(0.125);
        assert_v6_rejected(scratch, "sink V6 uptake readback");
        let mut compensated = actual_v6.clone();
        let original = compensated["hydraulic_witness"]["uptake"]["pre_swu_scratch_m"][0].as_f64().expect("scratch");
        let donor = compensated["hydraulic_witness"]["uptake"]["pre_swu_scratch_m"][1].as_f64().expect("scratch");
        let delta = donor.min(original).min(0.000_001) / 2.0;
        assert!(delta.is_finite() && delta > 0.0 && donor - delta >= 0.0 && original + delta >= 0.0, "bounded compensated scratch");
        compensated["hydraulic_witness"]["uptake"]["pre_swu_scratch_m"][0] = serde_json::json!(original + delta);
        compensated["hydraulic_witness"]["uptake"]["pre_swu_scratch_m"][1] = serde_json::json!(donor - delta);
        assert_eq!((original + donor).to_bits(), ((original + delta) + (donor - delta)).to_bits(), "reported two-layer sum remains exact");
        assert_v6_rejected(compensated, "sink V6 uptake readback");
        let mut tile = actual_v6.clone();
        tile["hydraulic_witness"]["hours"][0]["tile_drainage_after_m"] = serde_json::json!(-0.0);
        assert_v6_rejected(tile, "sink V6 tile carry");
        let mut extra = actual_v6.clone();
        extra["hydraulic_witness"]["hours"][0]["receipt_extra"]["inward_snow_drain_mass_kg_m2"] = serde_json::json!(1.0);
        assert_v6_rejected(extra, "sink V6 receipt");
        let mut signed_zero_extra = actual_v6.clone();
        signed_zero_extra["hydraulic_witness"]["hours"][0]["receipt_extra"]["inward_snow_drain_mass_kg_m2"] = serde_json::json!(-0.0);
        assert_v6_rejected(signed_zero_extra, "sink V6 receipt");
        let mut identity = actual_v6.clone();
        identity["hydraulic_witness"]["hours"].as_array_mut().expect("hours").swap(0, 1);
        assert_v6_rejected(identity, "sink V6 hour");
        let mut precedence = actual_v6.clone();
        precedence["hydraulic_witness"]["hours"][0]["receipt_extra"]["accepted_steps"] = serde_json::json!(1);
        precedence["hydraulic_witness"]["hours"][1]["hour_ordinal"] = serde_json::json!(0);
        assert_v6_rejected(precedence, "sink V6 hour");
        let mut interval_precedence = actual_v6.clone();
        interval_precedence["hydraulic_witness"]["hours"][0]["receipt_extra"]["accepted_steps"] = serde_json::json!(1);
        let interval = interval_precedence["hydraulic_witness"]["hours"][1]["interval_id"]
            .as_u64()
            .expect("hour-one interval");
        interval_precedence["hydraulic_witness"]["hours"][1]["interval_id"] =
            serde_json::json!(interval + 1);
        assert_v6_rejected(interval_precedence, "sink V6 hourly join");
        let mut unknown = actual_v6.clone();
        unknown["hydraulic_witness"]["hours"][0]["receipt_extra"]["accepted_steps"] = serde_json::json!(1);
        assert_v6_rejected(unknown, "sink V6 receipt");
        let assert_v5_rejected = |value: &serde_json::Value, expected_guard: &str| {
            let changed = serde_json::to_vec(value).expect("mutated V5 JSON");
            let changed_request = crate::hillslope::supplied_native_publication::NativeDayPublication {
                sink_bytes: &changed,
                ..expected_v5_request.clone()
            };
            let error = crate::hillslope::supplied_native_publication::authenticated_v5_checkpoint_witness(
                &changed, &crate::shared::sha256_bytes_hex(&changed), &changed_request,
            ).expect_err("rehashed V5 semantic mutation must reject");
            assert!(matches!(error, crate::hillslope::supplied_native_publication::NativeDayPublicationError::InvalidRequest(field) if field == expected_guard), "unexpected V5 guard: {error}");
        };
        let authentic_v5: serde_json::Value = serde_json::from_slice(&sink0).expect("actual V5");
        // Frozen V5 proves the capture seam is necessary, but not a measured
        // loss of any particular original bit: it contains neither the
        // post-thermal endpoint nor the two native-depth PMET/SWU stages.
        assert!(authentic_v5.pointer("/hydraulic_witness").is_none());
        assert!(authentic_v5.pointer("/vegetation/uptake/0/demand_scratch_m").is_none());
        assert!(authentic_v5.pointer("/vegetation/uptake/0/pre_swu_scratch_m").is_none());
        // Finite, well-shaped substitutions must fail the independent source
        // and pure-equation joins even after digest authentication succeeds.
        for path in ["/vegetation/weather/temperature_max_c", "/vegetation/initial_source/state/live_biomass_kg_m2", "/vegetation/pmet/pressure_kpa", "/vegetation/pmet/source/latitude_degrees", "/vegetation/pmet/source/elevation_m", "/vegetation/pmet/source/dew_point_c", "/vegetation/pmet/source/wind10m_m_s"] {
            let mut changed = authentic_v5.clone();
            let field = changed.pointer_mut(path).expect("published biology primitive");
            *field = serde_json::json!(field.as_f64().expect("finite primitive") + 0.125);
            assert_v5_rejected(&changed, "sink V5 biology readback");
        }
        let mut changed_lineage = authentic_v5.clone();
        changed_lineage["vegetation"]["pmet"]["witness_id"] = serde_json::json!("foreign-sidecar-witness");
        assert_v5_rejected(&changed_lineage, "sink V5 biology readback");
        let mut changed_post = authentic_v5.clone();
        let altered_biomass = changed_post["vegetation"]["post"]["live_biomass_kg_m2"].as_f64().expect("post biomass") + 0.001;
        changed_post["vegetation"]["post"]["live_biomass_kg_m2"] = serde_json::json!(altered_biomass);
        changed_post["next_day_seed"]["state"]["live_biomass_kg_m2"] = serde_json::json!(altered_biomass);
        changed_post["vegetation"]["actual_biomass_delta_kg_m2"] = serde_json::json!(altered_biomass - changed_post["vegetation"]["prior"]["live_biomass_kg_m2"].as_f64().expect("prior biomass"));
        assert_v5_rejected(&changed_post, "sink V5 biology readback");
        // The public grammar intentionally accepts this finite retained
        // primitive. Rehash it and prove Direct's private full-history join
        // rejects it atomically before owner installation.
        let mut material_history_alias = authentic_v5.clone();
        let original_material_dry_mass = material_history_alias["material"]["days"][0]["after"]["dry_mass_kg_m2"].as_f64().expect("actual material dry mass");
        material_history_alias["material"]["days"][0]["after"]["dry_mass_kg_m2"] = serde_json::json!(original_material_dry_mass + 0.125);
        let material_history_alias_bytes = serde_json::to_vec(&material_history_alias).expect("rehashed material V5 JSON");
        let rehashed_material_sink_sha256 = crate::shared::sha256_bytes_hex(&material_history_alias_bytes);
        let material_history_alias_request = crate::hillslope::supplied_native_publication::NativeDayPublication { sink_bytes: &material_history_alias_bytes, ..expected_v5_request.clone() };
        assert!(
            crate::hillslope::supplied_native_publication::authenticated_v5_checkpoint_witness(
                &material_history_alias_bytes,
                &rehashed_material_sink_sha256,
                &material_history_alias_request,
            )
            .is_err(),
            "standalone public material history must reject a coherent rehashed dry-mass forgery"
        );
        let mut genesis_alias = authentic_v5.clone();
        let raw_width = genesis_alias["material"]["genesis"]["raw_width_m"]
            .as_f64()
            .expect("published source raw width");
        genesis_alias["material"]["genesis"]["raw_width_m"] = serde_json::json!(raw_width + 0.125);
        let genesis_alias_bytes = serde_json::to_vec(&genesis_alias).expect("rehashed genesis V5 JSON");
        let genesis_alias_request = crate::hillslope::supplied_native_publication::NativeDayPublication {
            sink_bytes: &genesis_alias_bytes,
            ..expected_v5_request.clone()
        };
        assert!(
            crate::hillslope::supplied_native_publication::authenticated_v5_checkpoint_witness(
                &genesis_alias_bytes,
                &crate::shared::sha256_bytes_hex(&genesis_alias_bytes),
                &genesis_alias_request,
            )
            .is_err(),
            "fresh parsed management genesis must reject a coherent rehashed source primitive"
        );
        // These finite, internally well-shaped changes used to pass the public
        // grammar.  The standalone reader must reconstruct them from fresh
        // source and canonical material primitives, without a private owner.
        for path in [
            "/material/days/0/tave_c",
            "/material/days/0/precipitation_m",
            "/material/days/0/wcf_cells/0/above_residual_liquid_m",
            "/material/days/0/flat_receiver/mass_kg_m2",
            "/material/days/0/operations/0/rate_per_day",
        ] {
            let mut changed = authentic_v5.clone();
            let primitive = changed
                .pointer_mut(path)
                .expect("published material reconstruction primitive");
            *primitive = serde_json::json!(primitive.as_f64().expect("finite primitive") + 0.125);
            assert_v5_rejected(&changed, "sink V5 material history readback");
        }
        // Litter ice has no soil-phase cache alias: this is a domain-valid
        // signed-zero change that reaches the public material prestate join.
        let mut initial_state_signed_zero = authentic_v5.clone();
        assert_eq!(
            initial_state_signed_zero["initial_state"]["litter"]["ice_kg_m2"].as_f64(),
            Some(0.0)
        );
        initial_state_signed_zero["initial_state"]["litter"]["ice_kg_m2"] = serde_json::json!(-0.0_f64);
        assert_v5_rejected(
            &initial_state_signed_zero,
            "sink V5 material history readback",
        );
        let mut wrong_area = authentic_v5.clone();
        wrong_area["binding"]["area_m2"] = serde_json::json!(input.run_binding.area_m2 + 1.0);
        assert_v5_rejected(&wrong_area, "sink V5 source envelope");
        let mut negative_radiation = authentic_v5.clone();
        negative_radiation["vegetation"]["weather"]["radiation_mj_m2"] = serde_json::json!(-1.0);
        assert_v5_rejected(&negative_radiation, "sink V5 growth weather");
        for key in ["requests", "rain_receipts"] {
            let mut null_entries = authentic_v5.clone();
            null_entries[key] = serde_json::json!(vec![serde_json::Value::Null; 24]);
            assert_v5_rejected(&null_entries, "sink V5 envelope");
            let mut unknown_field = authentic_v5.clone();
            unknown_field[key][0]["unexpected_custody"] = serde_json::json!(true);
            assert_v5_rejected(&unknown_field, "sink V5 envelope");
        }
        // The frozen V3 receipt is positive JSON zero. The canonical typed
        // envelope rejects signed-zero mass before source-tuple comparison.
        let mut signed_zero_receipt = authentic_v5.clone();
        signed_zero_receipt["rain_receipts"][0]["mass_kg_m2"] = serde_json::json!(-0.0);
        assert_v5_rejected(&signed_zero_receipt, "sink V5 envelope");
        let mut missing_state_field = authentic_v5.clone();
        missing_state_field["initial_state"]["litter"]
            .as_object_mut()
            .expect("actual V5 litter")
            .remove("temperature_k");
        assert_v5_rejected(&missing_state_field, "sink V5 native accounting");
        let mut unknown_state_field = authentic_v5.clone();
        unknown_state_field["final_state"]["soil"][0]["foreign_state"] = serde_json::json!(true);
        assert_v5_rejected(&unknown_state_field, "sink V5 native accounting");
        let mut truncated_hours = authentic_v5.clone();
        truncated_hours["diagnostics"]["hourly"]
            .as_array_mut()
            .expect("actual V5 hourly")
            .pop();
        assert_v5_rejected(&truncated_hours, "sink V5 native accounting");
        let mut phase_cache = authentic_v5.clone();
        phase_cache["final_state"]["soil"][0]["liquid_kg_m2"] = serde_json::json!(0.0);
        assert_v5_rejected(&phase_cache, "sink V5 native accounting");
        // Native-state typed domains permit signed zero, so this reaches the
        // recursive bitwise chronology join rather than a parser guard.
        assert_eq!(authentic_v5["diagnostics"]["hourly"][0]["pre_state"]["litter"]["ice_kg_m2"].as_f64(), Some(0.0));
        let mut signed_zero_state = authentic_v5.clone();
        signed_zero_state["diagnostics"]["hourly"][0]["pre_state"]["litter"]["ice_kg_m2"] = serde_json::json!(-0.0);
        assert_v5_rejected(&signed_zero_state, "sink V5 native accounting");
        // Rehash well-formed numeric substitutions.  These exercise the V5
        // reader's receipt/edge/partition/footer reconstruction, rather than
        // merely its closed-object grammar.
        let mut partition_alias = authentic_v5.clone();
        partition_alias["diagnostics"]["wb14_partitions"][0]["ingress_kg_m2"] = serde_json::json!(0.125);
        assert_v5_rejected(&partition_alias, "sink V5 native accounting");
        let mut ledger_alias = authentic_v5.clone();
        ledger_alias["diagnostics"]["hourly"][0]["ledger"]["q_sw_j_m2"] = serde_json::json!(1.0);
        ledger_alias["authoritative"]["q_sw_j_m2"] = serde_json::json!(1.0);
        assert_v5_rejected(&ledger_alias, "sink V5 native accounting");
        let mut edge_alias = authentic_v5.clone();
        {
            let edge = edge_alias["diagnostics"]["hourly"]
                .as_array_mut()
                .expect("actual V5 hours")
                .iter_mut()
                .find_map(|hour| hour["edges"].as_array_mut().and_then(|edges| edges.first_mut()))
                .expect("actual V5 plant/hydraulic edge");
            let mass = edge["mass_kg_m2"].as_f64().expect("finite actual V5 edge mass");
            edge["mass_kg_m2"] = serde_json::json!(mass + 0.125);
        }
        assert_v5_rejected(&edge_alias, "sink V5 native accounting");
        let mut footer_alias = authentic_v5.clone();
        footer_alias["residuals"]["energy_j_m2"] = serde_json::json!(1.0);
        assert_v5_rejected(&footer_alias, "sink V5 native accounting");
        let mut phase_cardinality = authentic_v5.clone();
        phase_cardinality["diagnostics"]["hourly"][0]["soil_melt_kg_m2"]
            .as_array_mut()
            .expect("actual V5 phase array")
            .push(serde_json::json!(0.0));
        assert_v5_rejected(&phase_cardinality, "sink V5 native accounting");
        let mut negative_mass = authentic_v5.clone();
        negative_mass["diagnostics"]["hourly"][0]["ledger"]["liquid_in_kg_m2"] = serde_json::json!(-0.125);
        assert_v5_rejected(&negative_mass, "sink V5 native accounting");
        let mut layer_phase = authentic_v5.clone();
        layer_phase["diagnostics"]["hourly"][0]["transport_soil_melt_kg_m2"][0] = serde_json::json!(0.125);
        assert_v5_rejected(&layer_phase, "sink V5 native accounting");
        let mut uptake_id = authentic_v5.clone();
        uptake_id["vegetation"]["uptake"][0]["receiver_id"] = serde_json::json!("foreign-plant");
        assert_v5_rejected(&uptake_id, "sink V5 native accounting");
        let mut uptake_enthalpy = authentic_v5.clone();
        uptake_enthalpy["vegetation"]["uptake"][0]["plant_enthalpy_j_m2"] = serde_json::json!(1.0);
        assert_v5_rejected(&uptake_enthalpy, "sink V5 native accounting");
        let mut uptake_negative_zero = authentic_v5.clone();
        let zero_row = uptake_negative_zero["vegetation"]["uptake"].as_array_mut().expect("uptake")
            .iter_mut().find(|row| row["actual_uptake_m"].as_f64() == Some(0.0)).expect("unrooted zero row");
        zero_row["actual_uptake_m"] = serde_json::json!(-0.0_f64);
        assert_v5_rejected(&uptake_negative_zero, "sink V5 native accounting");
        let mut compensated_radiation = authentic_v5.clone();
        let first = compensated_radiation["diagnostics"]["hourly"][0]["ledger"]["q_sw_j_m2"].as_f64().expect("actual V5 qsw first");
        let second = compensated_radiation["diagnostics"]["hourly"][1]["ledger"]["q_sw_j_m2"].as_f64().expect("actual V5 qsw second");
        compensated_radiation["diagnostics"]["hourly"][0]["ledger"]["q_sw_j_m2"] = serde_json::json!(first + 0.125);
        compensated_radiation["diagnostics"]["hourly"][1]["ledger"]["q_sw_j_m2"] = serde_json::json!(second - 0.125);
        assert_v5_rejected(&compensated_radiation, "sink V5 native accounting");
        let expected_supplied_receipt_ids = input.days[0].rain_receipts.iter().map(|receipt| receipt.receipt_id.clone()).collect::<std::collections::BTreeSet<_>>();
        let expected_precipitation_m = input.days[0].rain_receipts.iter().map(|receipt| receipt.mass_kg_m2).sum::<f64>() / 1000.0;
        let restore_inputs = DirectSuppliedNativeV3RestoreInputs { percolation: &percolation, subsurface: &subsurface, expected_v5: &expected_v5, expected_supplied_receipt_ids: &expected_supplied_receipt_ids, expected_precipitation_m, next_day_date: &input.days[1].identity.utc_date, residue_seed: &residue };
        let assert_rejected = |candidate: &mut openwepp_hillslope_orchestrator::DirectRunFrame, bytes: &[u8], expected| {
            let before = candidate.clone();
            let before_debug = format!("{before:#?}");
            assert_eq!(candidate.restore_supplied_native_v3_checkpoint_bytes(0, bytes, &context, &restore_inputs), Err(expected));
            assert_eq!(format!("{candidate:#?}"), before_debug, "failed restore must preserve every fresh-owner bit, including signed zero");
            assert_eq!(*candidate, before, "failed restore must preserve the complete fresh owner");
        };
        // These byte edits preserve the serializer's declared object order.
        // They therefore exercise the semantic guards after canonical decoding.
        let altered_genesis = replace_canonical_number_after(checkpoint.as_bytes(), "\"genesis\":{", "\"cover_coefficient\":", "0.125");
        let altered_genesis = replace_canonical_number_after(&altered_genesis, "\"event\":{", "\"cover_coefficient\":", "0.125");
        assert_rejected(&mut restored, &altered_genesis, DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v3.checkpoint.source_material" });
        let altered_hydraulics = replace_canonical_number_after(checkpoint.as_bytes(), "\"hydraulic_references\":[{", "\"theta_m\":", "0.0");
        assert_rejected(&mut restored, &altered_hydraulics, DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v3.checkpoint.source_material" });
        let material_json: serde_json::Value = serde_json::from_slice(checkpoint.as_bytes()).expect("checkpoint JSON");
        for key in [
            "source_flat_mass_after_kg_m2", "dry_mass_before_kg_m2", "dry_mass_after_kg_m2",
            "projection_residual_kg_m2", "mass_residual_kg_m2", "energy_residual_j_m2",
            "depth_before_m", "depth_after_m", "donor_temperature_k",
            "donor_specific_heat_j_kg_k", "dry_density_kg_m3",
            "dry_heat_capacity_before_j_m2_k", "dry_heat_capacity_after_j_m2_k",
        ] {
            let original = material_json["material"]["days"][0]["event"]["report"][key].as_f64().expect("dry report scalar");
            let altered = replace_canonical_number_after(checkpoint.as_bytes(), "\"report\":{", &format!("\"{key}\":"), &(original + 0.125).to_string());
            assert_rejected(&mut restored, &altered, DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.dry_report" });
        }
        for key in ["source_dry_mass_before_kg_m2", "source_dry_mass_after_kg_m2"] {
            let original = material_json["material"]["days"][0]["event"]["report"]["event"][key].as_f64().expect("source dry scalar");
            let altered = replace_canonical_number_after(checkpoint.as_bytes(), "\"report\":{", &format!("\"{key}\":"), &(original + 0.125).to_string());
            assert_rejected(&mut restored, &altered, DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.dry_report" });
        }
        for key in ["raw_dead_root_kg_m2", "raw_buried_kg_m2"] {
            let original = material_json["material"][key].as_f64().expect("raw source alias");
            let altered = replace_canonical_number_after(checkpoint.as_bytes(), "\"material\":{", &format!("\"{key}\":"), &(original + 0.125).to_string());
            assert_rejected(&mut restored, &altered, DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.genesis" });
        }
        let tmax = material_json.pointer("/material/days/0/temperature_max_c").and_then(serde_json::Value::as_f64).expect("material Tmax");
        let tmin = material_json.pointer("/material/days/0/temperature_min_c").and_then(serde_json::Value::as_f64).expect("material Tmin");
        let same_mean_temperature = replace_canonical_number_after(checkpoint.as_bytes(), "\"days\":[{", "\"temperature_max_c\":", &(tmax + 0.5).to_string());
        let same_mean_temperature = replace_canonical_number_after(&same_mean_temperature, "\"days\":[{", "\"temperature_min_c\":", &(tmin - 0.5).to_string());
        assert_eq!((tmax + tmin).to_bits(), ((tmax + 0.5) + (tmin - 0.5)).to_bits(), "mutation retains displayed mean");
        assert_rejected(&mut restored, &same_mean_temperature, DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v3.checkpoint.source_material" });
        let altered_recurrence_genesis = replace_canonical_number_after(checkpoint.as_bytes(), "\"material\":{\"initial_pools\":", "\"total_kg_m2\":", "-0.0");
        assert_rejected(&mut restored, &altered_recurrence_genesis, DirectRuntimeError::DirectDomainViolation { field: "native_material.history_prefix" });
        let signed_zero_terminal = replace_canonical_number_after(checkpoint.as_bytes(), "\"plant_water_stress_bits\":", "\"plant_water_stress_bits\":", "9223372036854775808");
        assert_rejected(&mut restored, &signed_zero_terminal, DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v3.checkpoint.terminal_witness" });
        let duplicate_receipt = duplicate_first_canonical_string(checkpoint.as_bytes(), "\"supplied_receipt_ids\":[");
        assert_rejected(&mut restored, &duplicate_receipt, DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v3.checkpoint.terminal_witness" });
        for field in ["flat_dry_residue_custody_ids", "dry_residue_custody_ids"] {
            let malformed = mutate_canonical_consumer_ids(checkpoint.as_bytes(), field, |ids| {
                ids.push(ids[0].clone());
            });
            let guard = if field == "flat_dry_residue_custody_ids" {
                "native-ground checkpoint flat dry residue lineage"
            } else {
                "native-ground checkpoint dry residue lineage"
            };
            assert_rejected(&mut restored, &malformed, DirectRuntimeError::NativeGroundAdmission(
                openwepp_hillslope_orchestrator::NativeGroundError::Invalid(guard),
            ));
        }
        let omitted_flat = mutate_canonical_consumer_ids(checkpoint.as_bytes(), "flat_dry_residue_custody_ids", Vec::clear);
        assert_rejected(&mut restored, &omitted_flat, DirectRuntimeError::NativeGroundAdmission(
            openwepp_hillslope_orchestrator::NativeGroundError::Invalid("native-ground checkpoint flat dry residue lineage"),
        ));
        let wrong_flat = mutate_canonical_consumer_ids(checkpoint.as_bytes(), "flat_dry_residue_custody_ids", |ids| {
            ids[0].clone_from(&expected_v5.root_receiver_id);
        });
        assert_rejected(&mut restored, &wrong_flat, DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v3.checkpoint.terminal_witness" });
        let omitted_receiver = mutate_canonical_consumer_ids(checkpoint.as_bytes(), "dry_residue_custody_ids", |ids| {
            ids.retain(|id| id != &expected_v5.root_receiver_id);
        });
        assert_rejected(&mut restored, &omitted_receiver, DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v3.checkpoint.terminal_witness" });
        let foreign_receiver = mutate_canonical_consumer_ids(checkpoint.as_bytes(), "dry_residue_custody_ids", |ids| {
            ids.push("foreign-material-receiver".to_owned());
            ids.sort();
        });
        assert_rejected(&mut restored, &foreign_receiver, DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v3.checkpoint.terminal_witness" });
        for index in ["-0.0", "-1.0", "0.5", "4294967296.0"] {
            let altered_wcf = replace_canonical_number_after(checkpoint.as_bytes(), "\"wcf_cells\":[[", "\"wcf_cells\":[[", index);
            assert_rejected(&mut restored, &altered_wcf, DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.wcf" });
        }
        for retired in ["water", "subsurface_layers"] {
            let original = std::str::from_utf8(checkpoint.as_bytes()).expect("checkpoint UTF-8");
            let altered = format!("{{\"{retired}\":{{}},{rest}", rest = &original[1..]);
            assert_rejected(&mut restored, altered.as_bytes(), DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v3.checkpoint.deserialize" });
        }
        let altered_receiver = replace_canonical_number_after(checkpoint.as_bytes(), "\"receivers\":{", "\"flat_mass\":", "0.0");
        assert_rejected(&mut restored, &altered_receiver, DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.receiver_join" });
        let zero_root_export = replace_canonical_number_after(checkpoint.as_bytes(), "\"material\":{", "\"root_export_kg_m2\":", "0.0");
        assert_rejected(&mut restored, &zero_root_export, DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.receiver_export" });
        let zero_buried_export = replace_canonical_number_after(checkpoint.as_bytes(), "\"material\":{", "\"buried_export_kg_m2\":", "0.0");
        assert_rejected(&mut restored, &zero_buried_export, DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.receiver_export" });
        let root_operation_mismatch = replace_canonical_number_after(checkpoint.as_bytes(), "\"report\":{", "\"root_physical_loss_kg_m2\":", "0.0");
        let root_operation_mismatch = replace_canonical_number_after(&root_operation_mismatch, "\"root_receiver\":{", "\"mass_kg_m2\":", "0.0");
        let root_operation_mismatch = replace_canonical_number_after(&root_operation_mismatch, "\"receivers\":{", "\"root_mass\":", "0.0");
        assert_rejected(&mut restored, &root_operation_mismatch, DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.receiver_operation" });
        let displayed_factor = replace_canonical_number_after(checkpoint.as_bytes(), "\"days\":[{", "\"temperature_factor\":", "0.0");
        assert_rejected(&mut restored, &displayed_factor, DirectRuntimeError::DirectDomainViolation { field: "native_material.v3_checkpoint.environment" });
        let bad_precipitation_inputs = DirectSuppliedNativeV3RestoreInputs { percolation: &percolation, subsurface: &subsurface, expected_v5: &expected_v5, expected_supplied_receipt_ids: &expected_supplied_receipt_ids, expected_precipitation_m: expected_precipitation_m + 0.001, next_day_date: &input.days[1].identity.utc_date, residue_seed: &residue };
        let before_precipitation = restored.clone();
        let before_precipitation_debug = format!("{before_precipitation:#?}");
        assert_eq!(restored.restore_supplied_native_v3_checkpoint_bytes(0, checkpoint.as_bytes(), &context, &bad_precipitation_inputs), Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v3.checkpoint.source_material" }));
        assert_eq!(format!("{restored:#?}"), before_precipitation_debug);
        assert_eq!(restored, before_precipitation);
        let mut terminal_mutation = expected_v5.clone();
        terminal_mutation.final_water_stress = 0.0;
        let (mut terminal_rejected, _) = initial_frame_v3(&input).expect("fresh witness frame");
        assert!(terminal_rejected.restore_supplied_native_v3_checkpoint_bytes(0, checkpoint.as_bytes(), &context, &DirectSuppliedNativeV3RestoreInputs { percolation: &percolation, subsurface: &subsurface, expected_v5: &terminal_mutation, expected_supplied_receipt_ids: &expected_supplied_receipt_ids, expected_precipitation_m, next_day_date: &input.days[1].identity.utc_date, residue_seed: &residue }).is_err(), "V5 terminal mutation must fail before owner replacement");
        // Keep the direct private restore boundary independently exercised.
        // Public admission rejects the JSON forgery above; this typed mutation
        // proves the owner comparison itself remains atomic if a future caller
        // reaches it with an otherwise authenticated expected witness.
        let mut material_terminal = expected_v5.clone();
        material_terminal.material_history.days[0].after.dry_mass_kg_m2 += 0.125;
        let (mut material_rejected, _) = initial_frame_v3(&input).expect("fresh material witness frame");
        let material_before = material_rejected.clone();
        let material_before_debug = format!("{material_before:#?}");
        assert_eq!(
            material_rejected.restore_supplied_native_v3_checkpoint_bytes(
                0,
                checkpoint.as_bytes(),
                &context,
                &DirectSuppliedNativeV3RestoreInputs {
                    percolation: &percolation,
                    subsurface: &subsurface,
                    expected_v5: &material_terminal,
                    expected_supplied_receipt_ids: &expected_supplied_receipt_ids,
                    expected_precipitation_m,
                    next_day_date: &input.days[1].identity.utc_date,
                    residue_seed: &residue,
                },
            ),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.checkpoint.terminal_witness"
            })
        );
        assert_eq!(format!("{material_rejected:#?}"), material_before_debug);
        assert_eq!(material_rejected, material_before);
        restored.restore_supplied_native_v3_checkpoint_bytes(0, checkpoint.as_bytes(), &context, &DirectSuppliedNativeV3RestoreInputs { percolation: &percolation, subsurface: &subsurface, expected_v5: &expected_v5, expected_supplied_receipt_ids: &expected_supplied_receipt_ids, expected_precipitation_m, next_day_date: &input.days[1].identity.utc_date, residue_seed: &residue }).expect("fresh restore");
        let run_day_two = |candidate: &mut openwepp_hillslope_orchestrator::DirectRunFrame| { let seal = DirectFrameExecutor::prepare_supplied_native_annual_biology(candidate, weather(1)).expect("day one biology"); let packet = v3_day_packet(&input, 1, &seal, &residue).expect("day one packet"); let envelope = super::v3_day_envelope(&input, 1).expect("day one envelope"); let result = executor.run_supplied_native_v3_daily_packet(candidate, &packet, &envelope, &seal).expect("day one commit"); (openwepp_hillslope_output::native_daily_sink::render_native_vegetated_daily_sink_v5(&result).expect("day one V5 sink"), openwepp_hillslope_output::native_daily_sink::render_native_vegetated_daily_sink_v6(&result).expect("day one V6 sink")) };
        let (uninterrupted_day_two, uninterrupted_v6_day_two) = run_day_two(&mut frame);
        let (restored_day_two, restored_v6_day_two) = run_day_two(&mut restored);
        assert_eq!(uninterrupted_day_two, restored_day_two);
        assert_eq!(uninterrupted_v6_day_two, restored_v6_day_two);
        // This is the public D1 positive: unlike the checkpoint restore above,
        // admission must reconstruct both material days from the immutable D0
        // daily final state and fresh source, with no owner available.
        let day_one_request = crate::hillslope::supplied_native_publication::NativeDayPublication {
            native_daily: &native_daily,
            run_id: input.run_binding.run_id,
            day_ordinal: 1,
            day_interval_id: 2,
            utc_date: &input.days[1].identity.utc_date,
            supplied_json_sha256: &context.supplied_sha256,
            runfile_sha256: &context.runfile_sha256,
            supplied_pointer: "test",
            sink_bytes: &restored_day_two,
            v4_parameters: None,
            v5_source: Some(&input), v2_source: None,
        };
        crate::hillslope::supplied_native_publication::publish_native_day(&day_one_request)
            .expect("publish genuine day-one V5 with public material history");
        let v6_day_one_request = crate::hillslope::supplied_native_publication::NativeDayPublication { native_daily: &v6_daily, sink_bytes: &restored_v6_day_two, ..day_one_request.clone() };
        crate::hillslope::supplied_native_publication::publish_native_day(&v6_day_one_request).expect("publish genuine day-one V6 with public D0");
        crate::hillslope::supplied_native_publication::authenticated_v5_checkpoint_witness(&restored_v6_day_two, &crate::shared::sha256_bytes_hex(&restored_v6_day_two), &v6_day_one_request).expect("public V6 reader re-admits genuine D1 against D0 V6");
        // Rehash a semantically forged D0 and its manifest.  D1 must still
        // refuse the predecessor through public readback rather than trusting
        // a digest/manifest pair.
        let v6_dir = v6_daily.join(input.run_binding.run_id.to_string()).join("lane-000");
        let v6_d0 = v6_dir.join("day-1.json");
        let v6_d0_manifest = v6_dir.join("day-1.manifest.json");
        let original_d0 = std::fs::read(&v6_d0).expect("genuine V6 D0");
        let original_manifest = std::fs::read(&v6_d0_manifest).expect("genuine V6 D0 manifest");
        let mut forged_d0: serde_json::Value = serde_json::from_slice(&original_d0).expect("V6 D0 JSON");
        forged_d0["hydraulic_witness"]["uptake"]["demand_scratch_m"][0] = serde_json::json!(0.125);
        let forged_d0 = serde_json::to_vec(&forged_d0).expect("forged V6 D0");
        let mut forged_manifest: serde_json::Value = serde_json::from_slice(&original_manifest).expect("V6 D0 manifest JSON");
        forged_manifest["sink_sha256"] = serde_json::json!(crate::shared::sha256_bytes_hex(&forged_d0));
        let forged_manifest = serde_json::to_vec(&forged_manifest).expect("rehashed V6 D0 manifest");
        std::fs::write(&v6_d0, &forged_d0).expect("install forged D0");
        std::fs::write(&v6_d0_manifest, &forged_manifest).expect("install forged manifest");
        assert!(crate::hillslope::supplied_native_publication::authenticated_v5_checkpoint_witness(&restored_v6_day_two, &crate::shared::sha256_bytes_hex(&restored_v6_day_two), &v6_day_one_request).is_err(), "D1 public readback rejects rehashed forged V6 D0");
        std::fs::write(&v6_d0, &original_d0).expect("restore genuine D0");
        std::fs::write(&v6_d0_manifest, &original_manifest).expect("restore genuine manifest");
        crate::hillslope::supplied_native_publication::authenticated_v5_checkpoint_witness(&restored_v6_day_two, &crate::shared::sha256_bytes_hex(&restored_v6_day_two), &v6_day_one_request).expect("restored genuine D0 permits genuine D1");
        let daily_dir = native_daily.join(input.run_binding.run_id.to_string()).join("lane-000");
        let d0_sink = daily_dir.join("day-1.json");
        let d0_manifest = daily_dir.join("day-1.manifest.json");
        let d1_sink = daily_dir.join("day-2.json");
        let d1_manifest = daily_dir.join("day-2.manifest.json");
        let genuine_d0 = std::fs::read(&d0_sink).expect("genuine D0");
        let genuine_d0_manifest = std::fs::read(&d0_manifest).expect("genuine D0 manifest");
        let genuine_d1 = std::fs::read(&d1_sink).expect("genuine D1");
        let genuine_d1_manifest = std::fs::read(&d1_manifest).expect("genuine D1 manifest");
        // Change D0's transition and mirror it into D1's retained prefix;
        // update D0's manifest hash so no superficial digest join can reject it.
        let mut forged_d0: serde_json::Value = serde_json::from_slice(&genuine_d0).expect("D0 JSON");
        let rate = forged_d0["material"]["days"][0]["operations"][0]["rate_per_day"].as_f64().expect("rate");
        forged_d0["material"]["days"][0]["operations"][0]["rate_per_day"] = serde_json::json!(rate + 0.125);
        let forged_d0 = serde_json::to_vec(&forged_d0).expect("forged D0 bytes");
        let mut forged_manifest: serde_json::Value = serde_json::from_slice(&genuine_d0_manifest).expect("D0 manifest JSON");
        forged_manifest["sink_sha256"] = serde_json::json!(crate::shared::sha256_bytes_hex(&forged_d0));
        let forged_manifest = serde_json::to_vec(&forged_manifest).expect("matching D0 manifest");
        let mut forged_d1: serde_json::Value = serde_json::from_slice(&genuine_d1).expect("D1 JSON");
        forged_d1["material"]["days"][0]["operations"][0]["rate_per_day"] = serde_json::json!(rate + 0.125);
        let forged_d1 = serde_json::to_vec(&forged_d1).expect("coherent D1 prefix");
        std::fs::write(&d0_sink, &forged_d0).expect("install forged D0");
        std::fs::write(&d0_manifest, &forged_manifest).expect("install matching D0 manifest");
        let forged_d1_request = crate::hillslope::supplied_native_publication::NativeDayPublication { sink_bytes: &forged_d1, ..day_one_request.clone() };
        let error = crate::hillslope::supplied_native_publication::publish_native_day(&forged_d1_request).expect_err("source-bound material reader rejects coherent D0/D1 forgery");
        assert!(matches!(error, crate::hillslope::supplied_native_publication::NativeDayPublicationError::InvalidRequest("sink V5 material history readback")), "unexpected coherent-prefix guard: {error}");
        assert_eq!(std::fs::read(&d1_sink).expect("D1 after rejection"), genuine_d1);
        assert_eq!(std::fs::read(&d1_manifest).expect("D1 manifest after rejection"), genuine_d1_manifest);
        std::fs::write(&d0_sink, &genuine_d0).expect("restore D0");
        std::fs::write(&d0_manifest, &genuine_d0_manifest).expect("restore D0 manifest");
        crate::hillslope::supplied_native_publication::authenticated_v5_checkpoint_witness(&genuine_d1, &crate::shared::sha256_bytes_hex(&genuine_d1), &day_one_request).expect("restored D0 permits genuine D1 readback");
        let mut parameter_alias: serde_json::Value = serde_json::from_slice(&genuine_d1).expect("D1 parameter JSON");
        let conductivity = parameter_alias["parameters_after"]["soil_solid_k_w_m_k"][0].as_f64().expect("conductivity");
        parameter_alias["parameters_before"]["soil_solid_k_w_m_k"][0] = serde_json::json!(conductivity + 0.125);
        parameter_alias["parameters_after"]["soil_solid_k_w_m_k"][0] = serde_json::json!(conductivity + 0.125);
        let parameter_alias = serde_json::to_vec(&parameter_alias).expect("parameter alias bytes");
        let parameter_alias_request = crate::hillslope::supplied_native_publication::NativeDayPublication { sink_bytes: &parameter_alias, ..day_one_request.clone() };
        assert!(crate::hillslope::supplied_native_publication::authenticated_v5_checkpoint_witness(&parameter_alias, &crate::shared::sha256_bytes_hex(&parameter_alias), &parameter_alias_request).is_err(), "material parameters must be source-bound");
        let mut signed_zero_alias: serde_json::Value = serde_json::from_slice(&genuine_d1).expect("D1 signed-zero JSON");
        assert_eq!(signed_zero_alias["material"]["days"][0]["operations"][1]["fact_debit"]["numerical_kg_m2"].as_f64(), Some(0.0));
        signed_zero_alias["material"]["days"][0]["operations"][1]["fact_debit"]["numerical_kg_m2"] = serde_json::json!(-0.0_f64);
        let signed_zero_alias = serde_json::to_vec(&signed_zero_alias).expect("signed-zero alias bytes");
        let signed_zero_request = crate::hillslope::supplied_native_publication::NativeDayPublication { sink_bytes: &signed_zero_alias, ..day_one_request.clone() };
        assert!(crate::hillslope::supplied_native_publication::authenticated_v5_checkpoint_witness(&signed_zero_alias, &crate::shared::sha256_bytes_hex(&signed_zero_alias), &signed_zero_request).is_err(), "material signed-zero alias must reject by bits");
        let day_two_request = crate::hillslope::supplied_native_publication::NativeDayPublication {
            native_daily: &native_daily,
            run_id: input.run_binding.run_id,
            day_ordinal: 1,
            day_interval_id: 2,
            utc_date: &input.days[1].identity.utc_date,
            supplied_json_sha256: &context.supplied_sha256,
            runfile_sha256: &context.runfile_sha256,
            supplied_pointer: "test",
            sink_bytes: &uninterrupted_day_two,
            v4_parameters: None,
            v5_source: Some(&input), v2_source: None,
        };
        crate::hillslope::supplied_native_publication::authenticated_v5_checkpoint_witness(
            &uninterrupted_day_two,
            &crate::shared::sha256_bytes_hex(&uninterrupted_day_two),
            &day_two_request,
        )
        .expect("actual day-two V5 re-admits against its current material day");
        let mut changed_prior: serde_json::Value = serde_json::from_slice(&uninterrupted_day_two).expect("actual day two");
        let altered_prior = changed_prior["vegetation"]["prior"]["live_biomass_kg_m2"].as_f64().expect("prior biomass") + 0.001;
        changed_prior["vegetation"]["prior"]["live_biomass_kg_m2"] = serde_json::json!(altered_prior);
        changed_prior["vegetation"]["actual_biomass_delta_kg_m2"] = serde_json::json!(changed_prior["vegetation"]["post"]["live_biomass_kg_m2"].as_f64().expect("post biomass") - altered_prior);
        let changed_prior_bytes = serde_json::to_vec(&changed_prior).expect("changed prior encoding");
        let changed_prior_request = crate::hillslope::supplied_native_publication::NativeDayPublication { sink_bytes: &changed_prior_bytes, ..day_two_request.clone() };
        let error = crate::hillslope::supplied_native_publication::authenticated_v5_checkpoint_witness(&changed_prior_bytes, &crate::shared::sha256_bytes_hex(&changed_prior_bytes), &changed_prior_request).expect_err("current document cannot select its own predecessor seed");
        assert!(matches!(error, crate::hillslope::supplied_native_publication::NativeDayPublicationError::InvalidRequest("sink V5 biology readback")), "unexpected predecessor guard: {error}");
        std::fs::remove_dir_all(&native_daily).expect("remove owned V5 fixture");
        }
    }

    #[test]
    fn v3_later_day_common_tamper_rejects_before_frame_construction() {
        let mut input = decode_v3(include_bytes!("../../../../docs/work-packages/20261218-native-vegetated-hillslope-001/inputs/limited/input.json"))
            .expect("frozen V3 input parses");
        input.days[1].requests[23].provider_id = "foreign-provider".into();
        assert!(super::v3_day_envelope(&input, 1).is_err());
    }

    #[test]
    fn v3_biology_seal_rejects_foreign_receipt_stale_state_and_forged_date() {
        let input = v3_wheat_fixture();
        let (mut frame, surfaces) = initial_frame_v3(&input).expect("source frame");
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        let seal =
            DirectFrameExecutor::prepare_supplied_native_annual_biology(&frame, v3_weather(&input))
                .expect("receipt-backed biology");
        let residue = surfaces
            .native_cropland_residue_seed
            .clone()
            .expect("residue seed");
        let packet = v3_day_packet(&input, 0, &seal, &residue).expect("sealed packet");
        let envelope = super::v3_day_envelope(&input, 0).expect("sealed envelope");

        // A same-date weather token cannot be paired with the packet qualified
        // from another weather/hydraulic source, even before any candidate
        // owner mutation begins.
        let mut altered_weather = v3_weather(&input);
        altered_weather.radiation_mj_m2 += 0.25;
        let weather_result =
            DirectFrameExecutor::prepare_supplied_native_annual_biology(&frame, altered_weather);
        assert!(matches!(
            weather_result,
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.weather_custody"
            })
        ));

        // A token from one frame cannot be injected into an equally identified
        // frame with different retained management coefficients.
        let mut foreign_input = v3_wheat_fixture();
        foreign_input.vegetated.management_utf8 = foreign_input
            .vegetated
            .management_utf8
            .replacen("1.00001", "0.90001", 1);
        foreign_input.vegetated.management_sha256 =
            crate::shared::sha256_bytes_hex(foreign_input.vegetated.management_utf8.as_bytes());
        let (mut foreign, _) = initial_frame_v3(&foreign_input).expect("foreign frame");
        *foreign.lanes[0].plant_growth_state = *frame.lanes[0].plant_growth_state;
        foreign.lanes[0].plant_water_stress = frame.lanes[0].plant_water_stress;
        let foreign_result =
            executor.run_supplied_native_v3_daily_packet(&mut foreign, &packet, &envelope, &seal);
        assert!(
            matches!(
                foreign_result,
                Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.management_receipt"
                })
            ),
            "foreign result: {foreign_result:?}"
        );

        let seal =
            DirectFrameExecutor::prepare_supplied_native_annual_biology(&frame, v3_weather(&input))
                .expect("replacement seal");
        frame.lanes[0].plant_water_stress = 0.5;
        assert!(matches!(
            executor.run_supplied_native_v3_daily_packet(&mut frame, &packet, &envelope, &seal),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.annual_biology_binding"
            })
        ));

        let (mut pre_mutated, _) = initial_frame_v3(&input).expect("preparation frame");
        pre_mutated.lanes[0].plant_water_stress = 0.5;
        assert!(matches!(
            DirectFrameExecutor::prepare_supplied_native_annual_biology(
                &pre_mutated,
                v3_weather(&input)
            ),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.initial_biology_custody"
            })
        ));

        let (mut dated_frame, _) = initial_frame_v3(&input).expect("dated frame");
        let seal = DirectFrameExecutor::prepare_supplied_native_annual_biology(
            &dated_frame,
            v3_weather(&input),
        )
        .expect("dated seal");
        let mut forged_packet = v3_day_packet(&input, 0, &seal, &residue).expect("packet");
        forged_packet
            .native_ground_day_input
            .as_mut()
            .expect("native packet")
            .identity
            .calendar_date = "2026-12-31".into();
        assert!(matches!(
            executor.run_supplied_native_v3_daily_packet(
                &mut dated_frame,
                &forged_packet,
                &envelope,
                &seal,
            ),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.envelope_binding"
            })
        ));
    }

    #[test]
    fn v3_biology_seal_uses_402_raw_ly_and_source_wheat_state() {
        let input = v3_wheat_fixture();
        let (frame, _) = initial_frame_v3(&input).expect("source frame");
        let seal =
            DirectFrameExecutor::prepare_supplied_native_annual_biology(&frame, v3_weather(&input))
                .expect("receipt-backed biology");
        assert_eq!(
            seal.biology().state_before().leaf_area_index.to_bits(),
            0.471_965_244_371_012_5_f64.to_bits()
        );
        assert_eq!((16.81968_f64 / 0.04184_f64).to_bits(), 402.0_f64.to_bits());
        assert!(
            (seal.biology().par() - 2.419_638_565_701_227).abs() < 1.0e-12,
            "PAR={}",
            seal.biology().par()
        );
        assert!(
            (seal.biology().par() - 2.419_637_614).abs() < 1.0e-6,
            "actual source-extinction PAR must retain the stated rounded equivalence"
        );
    }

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
        let fresh_column = initial_column(&projection.common).expect("r3 fresh initial column");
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
            v5_source: None,
            v2_source: Some(
                crate::hillslope::supplied_native_publication::NativeDayV2Source {
                    common: &projection.common,
                    cold_source: &projection.cold_days[1],
                    cold_day: &cold.days()[1],
                    initial_state: &fresh_column.state,
                    parameters: &fresh_column.parameters,
                },
            ),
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
        v2_source: crate::hillslope::supplied_native_publication::NativeDayV2Source<'_>,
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
            v5_source: None,
            v2_source: Some(v2_source),
            v4_parameters: None,
        };
        let missing_source = crate::hillslope::supplied_native_publication::NativeDayPublication {
            v2_source: None,
            ..request.clone()
        };
        assert!(matches!(
            crate::hillslope::supplied_native_publication::publish_native_day(&missing_source),
            Err(crate::hillslope::supplied_native_publication::NativeDayPublicationError::InvalidRequest("sink V2 fresh source"))
        ));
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
        let fresh_column = initial_column(&projection.common).expect("r7 fresh initial column");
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
            crate::hillslope::supplied_native_publication::NativeDayV2Source {
                common: &projection.common,
                cold_source: &projection.cold_days[1],
                cold_day: &cold.days()[1],
                initial_state: &fresh_column.state,
                parameters: &fresh_column.parameters,
            },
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
        let fresh_column =
            initial_column(&projection.common).expect("recooling fresh initial column");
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
            crate::hillslope::supplied_native_publication::NativeDayV2Source {
                common: &projection.common,
                cold_source: &projection.cold_days[1],
                cold_day: &cold.days()[1],
                initial_state: &fresh_column.state,
                parameters: &fresh_column.parameters,
            },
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
        let positive_run = DirectGenericColdRunInput::try_new(&support, &positive, &envelopes)
            .expect("qualified positive endpoint source");
        let pre_cover_fraction = 0.1;
        let projected = positive_run.days()[1]
            .project_endpoint_snow(0, pre_cover_fraction)
            .expect("positive endpoint projection")
            .expect("positive endpoint store");
        let wire = openwepp_hillslope_output::native_daily_sink::project_native_daily_snow_state(
            Some(&projected),
        );
        assert_eq!(wire["mass_kg_m2"].as_f64(), Some(0.0036));
        assert_eq!(wire["enthalpy_j_m2"].as_f64(), Some(-17.540609330314524));
        assert_eq!(wire["temperature_k"].as_f64(), Some(270.8298135806462));
        assert_eq!(wire["thickness_m"].as_f64(), Some(0.000036));
        assert_eq!(wire["density_kg_m3"].as_f64(), Some(100.0));
        assert_eq!(wire["age_days"].as_f64(), Some(0.0));
        assert!(
            positive_run.days()[1]
                .project_endpoint_snow(48, pre_cover_fraction)
                .is_err()
        );
        assert!(
            positive_run.days()[1]
                .project_endpoint_snow(0, 0.0)
                .is_err()
        );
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
        let zero_run = DirectGenericColdRunInput::try_new(&support, &zero, &envelopes)
            .expect("qualified zero endpoint source");
        assert!(
            zero_run.days()[1]
                .project_endpoint_snow(0, pre_cover_fraction)
                .expect("zero endpoint projection")
                .is_none()
        );
        assert!(
            openwepp_hillslope_output::native_daily_sink::project_native_daily_snow_state(None)
                .is_null()
        );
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
        let wb_source = &input.days[0].wb14;
        let wb_day = openwepp_hillslope_orchestrator::NativeWb14ReadbackDay {
            conductivity: openwepp_unit_boundary::LinearRateMetersPerSecond::try_new(
                wb_source.effective_conductivity_m_s,
            )
            .expect("WB14 conductivity"),
            matric_potential: openwepp_unit_boundary::WaterDepthMeters::try_new(
                wb_source.matric_potential_m,
            )
            .expect("WB14 matric potential"),
            storage_capacity: openwepp_unit_boundary::WaterDepthMeters::try_new(
                wb_source.storage_capacity_m,
            )
            .expect("WB14 storage capacity"),
            depression_storage_capacity: openwepp_unit_boundary::WaterDepthMeters::try_new(
                wb_source.depression_storage_capacity_m,
            )
            .expect("WB14 depression storage"),
            start: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(f64::from(
                u32::try_from(input.days[0].identity.start_epoch_s).expect("WB14 day start range"),
            ))
            .expect("WB14 day start"),
            end: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(f64::from(
                u32::try_from(input.days[0].identity.end_epoch_s).expect("WB14 day end range"),
            ))
            .expect("WB14 day end"),
            provider: &input.days[0].identity.provider_id,
            tile: &wb_source.tile_id,
            area: &input.days[0].identity.area_id,
            receiver_lineage: &wb_source.receiver_lineage,
            day_index: 0,
        };
        let mut wb_readback =
            openwepp_hillslope_orchestrator::NativeWb14ReadbackSession::new(wb_day)
                .expect("WB14 readback session");
        for (hour, receipt) in hourly.iter().enumerate() {
            let request = &input.days[0].requests[hour];
            let rain = &input.days[0].rain_receipts[hour];
            let thermal = receipt.thermal_receipt();
            let proposal = wb_readback
                .propose_hour(
                    wb_day,
                    openwepp_hillslope_orchestrator::NativeWb14ReadbackHour {
                        interval_id: request.interval_id,
                        hour_index: hour,
                        start: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(f64::from(
                            u32::try_from(request.start_epoch_s).expect("WB14 hour start range"),
                        ))
                        .expect("WB14 hour start"),
                        end: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(f64::from(
                            u32::try_from(request.start_epoch_s + request.duration_s)
                                .expect("WB14 hour end range"),
                        ))
                        .expect("WB14 hour end"),
                        source_lineage: &rain.receiver_lineage,
                        drain_mass: openwepp_unit_boundary::AreaMass::try_new(
                            thermal.ledger.drain_mass_out,
                        )
                        .expect("thermal drain mass"),
                        drain_energy: openwepp_unit_boundary::AreaEnergy::try_new(
                            thermal.ledger.drain_energy_out,
                        )
                        .expect("thermal drain energy"),
                        inter_ofe_receipts: &[],
                    },
                )
                .expect("WB14 readback proposal");
            let actual = receipt.wb14_partition();
            assert_eq!(
                (proposal.ingress_m * 1000.0).to_bits(),
                actual.ingress_mass.as_kg_m2().to_bits()
            );
            assert_eq!(
                (proposal.infiltration_m * 1000.0).to_bits(),
                actual.infiltration_mass.as_kg_m2().to_bits()
            );
            assert_eq!(
                (proposal.retention_m * 1000.0).to_bits(),
                actual.retention_mass.as_kg_m2().to_bits()
            );
            assert_eq!(
                (proposal.runoff_m * 1000.0).to_bits(),
                actual.runoff_mass.as_kg_m2().to_bits()
            );
            assert_eq!(
                proposal.ingress_energy_j_m2.to_bits(),
                actual.ingress_energy.as_j_m2().to_bits()
            );
            assert_eq!(
                proposal.infiltration_energy_j_m2.to_bits(),
                actual.infiltration_energy.as_j_m2().to_bits()
            );
            assert_eq!(
                proposal.retention_energy_j_m2.to_bits(),
                actual.retention_energy.as_j_m2().to_bits()
            );
            assert_eq!(
                proposal.runoff_energy_j_m2.to_bits(),
                actual.runoff_energy.as_j_m2().to_bits()
            );
            assert_eq!(
                proposal.ingress_m.to_bits(),
                (proposal.infiltration_m + proposal.retention_m).to_bits()
            );
        }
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
