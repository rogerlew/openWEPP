// Evidence-only extraction of the existing May model producer. No evolution.
use openwepp_hillslope_orchestrator::produce_rme_modeled_native_initial_column_for_analysis;
use serde_json::json;

fn main() {
    let model = produce_rme_modeled_native_initial_column_for_analysis(
        "20240501T00Z",
        "40b03e93cfc5ff96d4d97271cdf4ec9e5f7f42b3409554ff822494b25f2e50b8",
    ).expect("existing admitted May model producer");
    let column = model.direct_initial_column();
    let p = &column.parameters;
    let state = &column.state;
    let layers: Vec<_> = model.direct_subsurface_layers().iter().map(|x| json!({
        "depth_m":x.depth_m,"porosity_1":x.porosity,
        "residual_theta_1":x.residual_theta,"field_capacity_m":x.field_capacity_m,
        "upper_limit_m":x.upper_limit_m,"conductivity_m_s":x.conductivity_m_s,
        "field_capacity_theta_1":x.field_capacity_theta,"coca_1":x.coca,
        "lateral_conductivity_m_s":x.lateral_conductivity_m_s,"theta_m":x.theta_m,
        "frozen_depth_m":x.frozen_depth_m,"frozen_water_m":x.frozen_water_m
    })).collect();
    let water: Vec<_> = state.soil.iter().map(|x|x.total_water.as_kg_m2()).collect();
    let temperatures: Vec<_> = state.soil.iter().map(|x|x.temperature.as_kelvin()).collect();
    let soil_h: Vec<_> = state.soil.iter().map(|x|x.enthalpy.as_j_m2()).collect();
    println!("{}",serde_json::to_string_pretty(&json!({
        "source_id":column.source_id,"provider_id":column.provider_id,
        "tile_id":column.tile_id,"area_id":column.area_id,
        "analysis_sha256":model.analysis_sha256(),
        "hydraulic_method":model.hydraulic_method(),
        "initial_column_method":model.initial_column_method(),
        "native_parameters":{
            "litter_depth_m":p.litter_depth_m,
            "litter_dry_density_kg_m3":p.litter_dry_density_kg_m3,
            "litter_specific_heat_j_kg_k":p.litter_specific_heat_j_kg_k,
            "soil_depth_m":p.soil_depth_m,"soil_porosity":p.soil_porosity,
            "soil_solid_heat_capacity_j_m3_k":p.soil_solid_heat_capacity_j_m3_k,
            "soil_suction_m":p.soil_suction_m,"soil_b":p.soil_b,
            "soil_solid_k_w_m_k":p.soil_solid_k_w_m_k,
            "soil_dry_k_w_m_k":p.soil_dry_k_w_m_k
        },
        "mass_temperature_seed":{
            "litter_total_water_kg_m2":state.litter.total_water.as_kg_m2(),
            "litter_temperature_k":state.litter.temperature.as_kelvin(),
            "litter_liquid_fraction_at_freezing":null,
            "soil_total_water_kg_m2":water,"soil_temperature_k":temperatures
        },
        "initial_enthalpy_j_m2":{"litter":state.litter.enthalpy.as_j_m2(),"soil":soil_h},
        "layers":layers
    })).expect("finite model extraction"));
}
