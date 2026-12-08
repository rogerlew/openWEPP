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
fn main() {
    let start = Instant::now();
    let d = run(true);
    let c = run(false);
    let e = d.terminal_event.unwrap();
    assert!(
        e.event_occurred
            && e.evaluated_seconds > 0.0
            && e.unevaluated_seconds > 0.0
            && d.end_ice_kg_m2.abs() <= f64::EPSILON
            && d.state.layers.is_empty()
    );
    assert!(
        e.solid_mass_closure_residual_kg_m2.abs() <= 1e-9
            && e.liquid_mass_closure_residual_kg_m2.abs() <= 1e-9
            && e.energy_closure_residual_j_m2.abs() <= 1e-6
    );
    assert!(
        !c.terminal_intervals.last().unwrap().event_occurred
            && c.refrozen_kg_m2 > 0.0
            && c.ice_mass_closure_residual_kg_m2.abs() <= 1e-12
            && c.total_water_closure_residual_kg_m2.abs() <= 1e-12
    );
    println!("{{\"start_ice\":{},\"end_ice\":{},\"melt\":{},\"refrozen\":{},\"deposition\":{},\"sublimation\":{},\"external\":{},\"terminal_liquid\":{},\"complete_energy\":{},\"cold_change\":{},\"terminal_energy\":{},\"evaluated_s\":{},\"unevaluated_s\":{},\"energy_residual\":{},\"accepted\":{},\"rejected\":{},\"control_refrozen\":{},\"loop_ns\":{}}}",e.start_ice_kg_m2,e.end_ice_kg_m2,e.melt_kg_m2,e.refrozen_kg_m2,e.deposition_kg_m2,e.sublimation_kg_m2,e.external_liquid_kg_m2,e.terminal_liquid_kg_m2,e.complete_energy_j_m2,e.cold_energy_change_j_m2,e.terminal_unallocated_energy_j_m2,e.evaluated_seconds,e.unevaluated_seconds,e.energy_closure_residual_j_m2,e.accepted_trials,e.rejected_trials,c.refrozen_kg_m2,start.elapsed().as_nanos());
}
