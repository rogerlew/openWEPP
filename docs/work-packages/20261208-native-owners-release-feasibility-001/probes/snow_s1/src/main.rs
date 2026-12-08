use openwepp_hillslope_orchestrator::*;
use std::time::Instant;

fn inputs(warm: bool) -> DirectActiveSnowPartitionInputs {
    let mut layer = DirectSnowLayerState::new(0.0006, 0.0012, 450.0, 12.0);
    layer.temperature_c = if warm { 0.0 } else { -5.0 };
    layer.cold_content_j_m2 = if warm { 0.0 } else { 50_000.0 };
    layer.liquid_water_m = if warm { 0.0 } else { 0.0001 };
    let hour = DirectSnowHourlyForcing {
        radiation_mj_m2: if warm { 1000.0 } else { 0.0 },
        air_temperature_c: if warm { 0.0 } else { -10.0 },
        ..DirectSnowHourlyForcing::zero()
    };
    DirectActiveSnowPartitionInputs {
        hyetograph_rainfall_m: 0.0,
        rst_c: 0.0,
        newsnw_kg_m3: 100.0,
        ssd_kg_m3: 522.0,
        runtime_swe_m: 0.18,
        runtime_depth_m: 0.40,
        runtime_density_kg_m3: 450.0,
        runtime_settle_day_count: 12.0,
        liquid_water_retained_m: 0.0,
        tmax_c: -3.0,
        tmin_c: -7.0,
        canopy_cover_fraction: 0.45,
        wind_m_s: 3.0,
        dewpoint_c: -15.0,
        snow_melt_model: SnowMeltModel::CoeLiquidHoldingCapacityV1,
        snow_density_model: SnowDensityModel::PhysicsBulkDensityCompactionV1,
        stage3_liquid_routing_model: SnowStage3LiquidRoutingModel::LayeredThermalLiquidV1,
        surface_energy_options: DirectSnowSurfaceEnergyOptions {
            longwave_model: SnowSurfaceLongwaveModel::DilleyUnsworthSubcanopyV1,
            sublimation_model: SnowSurfaceSublimationModel::Disabled,
            daily_solar_radiation_mj_m2: if warm { 48.0 } else { 5.0 },
            daily_extraterrestrial_radiation_mj_m2: 10.0,
            daylight: true,
            atmospheric_pressure_pa: 101324.6,
            turbulent_geometry: DirectSnowTurbulentGeometry::CLIGEN_V1,
            complete_carrier_shadow: false,
        },
        sturm_climate_class: None,
        sturm_day_of_year: None,
        coe_boundary_depth_m: 0.40,
        coe_boundary_density_kg_m3: 450.0,
        coe_boundary_settle_day_count: 12.0,
        snow_albedo_model: None,
        snow_albedo_state: None,
        snow_layers: vec![layer],
        underlying_surface_albedo: 0.2,
        hourly: [hour; 24],
    }
}
fn run(warm: bool) -> DirectSnowStage3PersistentDayResult {
    let i = inputs(warm);
    let s = Wb11HydrologyKernel::initialize_stage3_persistent_state_with_terminal_event(
        if warm { 12 } else { 14 },
        i.snow_layers.clone(),
        DirectSnowTerminalEventRequest::ENTHALPY_EVENT_V1,
    )
    .unwrap();
    Wb11HydrologyKernel::evaluate_stage3_persistent_day_with_terminal_event(
        &i,
        &s,
        if warm { 12 } else { 14 },
        0,
        DirectSnowTerminalEventRequest::ENTHALPY_EVENT_V1,
    )
    .unwrap()
}
fn emit(key: &str, value: f64) {
    assert!(value.is_finite());
    print!("\"{key}\":{value},");
}
fn main() {
    let start = Instant::now();
    let d = run(true);
    let event_ns = start.elapsed().as_nanos();
    let control_start = Instant::now();
    let c = run(false);
    let control_ns = control_start.elapsed().as_nanos();
    let e = d.terminal_event.unwrap();
    assert!(e.event_occurred && e.evaluated_seconds > 0.0 && e.unevaluated_seconds > 0.0);
    assert!(d.end_ice_kg_m2.abs() <= f64::EPSILON && d.state.layers.is_empty());
    assert!(!c.terminal_intervals.last().unwrap().event_occurred && c.refrozen_kg_m2 > 0.0);
    print!("{{");
    emit("start_ice", e.start_ice_kg_m2);
    emit("end_ice", e.end_ice_kg_m2);
    emit("start_liquid", e.start_liquid_kg_m2);
    emit("terminal_liquid", e.terminal_liquid_kg_m2);
    emit("melt", e.melt_kg_m2);
    emit("refrozen", e.refrozen_kg_m2);
    emit("deposition", e.deposition_kg_m2);
    emit("sublimation", e.sublimation_kg_m2);
    emit("external", e.external_liquid_kg_m2);
    emit("complete_energy", e.complete_energy_j_m2);
    emit("shortwave_energy", e.shortwave_energy_j_m2);
    emit("longwave_energy", e.longwave_energy_j_m2);
    emit("sensible_energy", e.sensible_energy_j_m2);
    emit("latent_energy", e.latent_energy_j_m2);
    emit("advected_energy", e.advected_energy_j_m2);
    emit("start_cold", e.start_cold_content_j_m2);
    emit("end_cold", e.end_cold_content_j_m2);
    emit("cold_change", e.cold_energy_change_j_m2);
    emit("terminal_energy", e.terminal_unallocated_energy_j_m2);
    emit("evaluated_s", e.evaluated_seconds);
    emit("unevaluated_s", e.unevaluated_seconds);
    emit("requested_s", e.requested_seconds);
    emit("entry_solid", e.entry_solid_precipitation_kg_m2);
    emit("event_bracket_width_seconds", e.event_bracket_width_seconds);
    emit("event_bracket_lower_seconds", e.event_bracket_lower_seconds);
    emit("event_bracket_upper_seconds", e.event_bracket_upper_seconds);
    emit(
        "event_bracket_lower_solid_kg_m2",
        e.event_bracket_lower_solid_kg_m2,
    );
    emit(
        "event_bracket_upper_solid_kg_m2",
        e.event_bracket_upper_solid_kg_m2,
    );
    emit("maximum_scaled_error", e.maximum_scaled_error);
    emit("lte_coarse_ice_kg_m2", e.lte_coarse_ice_kg_m2);
    emit("lte_fine_ice_kg_m2", e.lte_fine_ice_kg_m2);
    emit("lte_coarse_liquid_kg_m2", e.lte_coarse_liquid_kg_m2);
    emit("lte_fine_liquid_kg_m2", e.lte_fine_liquid_kg_m2);
    emit(
        "lte_coarse_cold_content_j_m2",
        e.lte_coarse_cold_content_j_m2,
    );
    emit("lte_fine_cold_content_j_m2", e.lte_fine_cold_content_j_m2);
    emit(
        "lte_coarse_complete_energy_j_m2",
        e.lte_coarse_complete_energy_j_m2,
    );
    emit(
        "lte_fine_complete_energy_j_m2",
        e.lte_fine_complete_energy_j_m2,
    );
    emit(
        "lte_coarse_unallocated_energy_j_m2",
        e.lte_coarse_unallocated_energy_j_m2,
    );
    emit(
        "lte_fine_unallocated_energy_j_m2",
        e.lte_fine_unallocated_energy_j_m2,
    );
    emit("accepted", e.accepted_trials as f64);
    emit("rejected", e.rejected_trials as f64);
    assert!(c
        .terminal_intervals
        .iter()
        .all(|v| !v.event_occurred && v.requested_seconds == 3600.0));
    emit("control_interval_count", c.terminal_intervals.len() as f64);
    emit(
        "control_requested_s",
        c.terminal_intervals
            .iter()
            .map(|v| v.requested_seconds)
            .sum(),
    );
    emit(
        "control_evaluated_s",
        c.terminal_intervals
            .iter()
            .map(|v| v.evaluated_seconds)
            .sum(),
    );
    emit(
        "control_unevaluated_s",
        c.terminal_intervals
            .iter()
            .map(|v| v.unevaluated_seconds)
            .sum(),
    );
    emit("control_start_ice", c.start_ice_kg_m2);
    emit("control_end_ice", c.end_ice_kg_m2);
    emit("control_start_liquid", c.start_retained_liquid_kg_m2);
    emit("control_end_liquid", c.end_retained_liquid_kg_m2);
    emit("control_snowfall", c.snowfall_kg_m2);
    emit("control_external", c.external_liquid_kg_m2);
    emit("control_deposition", c.deposition_kg_m2);
    emit("control_refrozen", c.refrozen_kg_m2);
    emit("control_sublimation", c.sublimation_kg_m2);
    emit("control_melt", c.melt_kg_m2);
    emit(
        "control_censored_loss",
        c.retained_liquid_censored_loss_kg_m2,
    );
    emit("control_unresolved_liquid", c.unresolved_liquid_kg_m2);
    emit(
        "control_accepted",
        c.terminal_intervals
            .iter()
            .map(|v| v.accepted_trials as f64)
            .sum(),
    );
    emit(
        "control_rejected",
        c.terminal_intervals
            .iter()
            .map(|v| v.rejected_trials as f64)
            .sum(),
    );
    println!(
        "\"event_ns\":{event_ns},\"control_ns\":{control_ns},\"loop_ns\":{}}}",
        start.elapsed().as_nanos()
    );
}
