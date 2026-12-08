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
            atmospheric_pressure_pa: 101_324.6,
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

fn prepared(
    warm: bool,
) -> (
    DirectActiveSnowPartitionInputs,
    DirectSnowStage3PersistentState,
) {
    let input = inputs(warm);
    let state = Wb11HydrologyKernel::initialize_stage3_persistent_state_with_terminal_event(
        if warm { 12 } else { 14 },
        input.snow_layers.clone(),
        DirectSnowTerminalEventRequest::ENTHALPY_EVENT_V1,
    )
    .unwrap();
    (input, state)
}

fn evaluate(
    input: &DirectActiveSnowPartitionInputs,
    state: &DirectSnowStage3PersistentState,
    day: u32,
) -> DirectSnowStage3PersistentDayResult {
    Wb11HydrologyKernel::evaluate_stage3_persistent_day_with_terminal_event(
        input,
        state,
        day,
        0,
        DirectSnowTerminalEventRequest::ENTHALPY_EVENT_V1,
    )
    .unwrap()
}

fn guard_discriminant() -> String {
    let (mut input, state) = prepared(false);
    input.surface_energy_options.atmospheric_pressure_pa = 0.0;
    let failure = Wb11HydrologyKernel::evaluate_stage3_persistent_day_with_terminal_event(
        &input,
        &state,
        14,
        0,
        DirectSnowTerminalEventRequest::ENTHALPY_EVENT_V1,
    )
    .unwrap_err();
    format!("{failure:#?}")
}

fn main() {
    let (event_input, event_state) = prepared(true);
    let (control_input, control_state) = prepared(false);
    let event_start = Instant::now();
    let event = evaluate(&event_input, &event_state, 12);
    let event_ns = event_start.elapsed().as_nanos();
    let control_start = Instant::now();
    let control = evaluate(&control_input, &control_state, 14);
    let control_ns = control_start.elapsed().as_nanos();
    let terminal = event.terminal_event.as_ref().unwrap();
    assert!(terminal.event_occurred && terminal.evaluated_seconds > 0.0);
    assert!(control
        .terminal_intervals
        .iter()
        .all(|interval| !interval.event_occurred));
    assert_eq!(control.terminal_intervals.len(), 24);
    let accepted: u32 = control
        .terminal_intervals
        .iter()
        .map(|interval| interval.accepted_trials)
        .sum();
    let rejected: u32 = control
        .terminal_intervals
        .iter()
        .map(|interval| interval.rejected_trials)
        .sum();
    assert_eq!((accepted, rejected), (76_765, 33));
    let guard = guard_discriminant();
    println!(
        "{}",
        serde_json::json!({
            "event": format!("{event:#?}"),
            "control": format!("{control:#?}"),
            "accepted": accepted,
            "rejected": rejected,
            "guard": guard,
            "event_ns": event_ns,
            "control_ns": control_ns,
        })
    );
}
