use openwepp_hillslope_orchestrator::{
    NativeGroundBoundary, NativeGroundConsumer, NativeGroundForcing, NativeGroundInterval,
    NativeGroundLiquidCaloricModel, NativeGroundLiquidTransfer, NativeGroundMassTemperatureSeed,
    NativeGroundMaterialEvent, NativeGroundMaterialLayerReport, NativeGroundParameters,
    NativeGroundRunRequest, project_native_ground_mass_temperature_seed,
};
use openwepp_unit_boundary::{AreaEnergy, AreaMass, TemperatureKelvin};

const TF: f64 = 273.15;
const LF: f64 = 333_600.0;
const CW: f64 = 4_218.0;
const SIGMA: f64 = 5.670_374_419e-8;

fn mass(x: f64) -> AreaMass { AreaMass::try_new(x).expect("mass") }
fn energy(x: f64) -> AreaEnergy { AreaEnergy::try_new(x).expect("energy") }
fn temp(x: f64) -> TemperatureKelvin { TemperatureKelvin::try_new(x).expect("temperature") }

fn parameters() -> NativeGroundParameters {
    NativeGroundParameters {
        litter_depth_m: 0.02,
        litter_dry_density_kg_m3: 100.0,
        litter_specific_heat_j_kg_k: 1_500.0,
        soil_depth_m: vec![0.1],
        soil_porosity: vec![0.45],
        soil_solid_heat_capacity_j_m3_k: vec![2.0e6],
        soil_suction_m: vec![0.2],
        soil_b: vec![4.0],
        soil_solid_k_w_m_k: vec![2.5],
        soil_dry_k_w_m_k: vec![0.2],
    }
}

fn request(t: f64) -> NativeGroundRunRequest {
    NativeGroundRunRequest {
        interval: NativeGroundInterval { interval_id: 1, provider_id: "witness-provider".into(), area_id: "witness-area".into() },
        start_time_s: 0.0,
        duration_s: 1.0,
        forcing: NativeGroundForcing {
            boundary_temperature: temp(t), specific_humidity_kg_kg: 0.0,
            sw_direct_vis_w_m2: 0.0, sw_diffuse_vis_w_m2: 0.0,
            sw_direct_nir_w_m2: 0.0, sw_diffuse_nir_w_m2: 0.0,
            lw_down_w_m2: SIGMA * t.powi(4), rain_kg_m2_s: 0.0,
            ground_snow_kg_m2: 0.0, terminal_packet: false,
        },
        boundary: NativeGroundBoundary {
            provider_id: "witness-provider".into(), area_id: "witness-area".into(),
            pai: 0.0, canopy_provider_id: None, pressure_pa: 101_325.0, wind_m_s: 2.0,
            reference_height_m: 2.0, displacement_m: 0.0, momentum_roughness_m: 0.1,
            ground_roughness_m: 0.01, vis_albedo: 0.2, nir_albedo: 0.2,
            emissivity: 1.0, neutral: true,
        },
        trace: false,
    }
}

fn print_layer(prefix: &str, x: &NativeGroundMaterialLayerReport) {
    for (name, value) in [
        ("pre_m", x.pre.total_water.as_kg_m2()), ("pre_h", x.pre.enthalpy.as_j_m2()),
        ("pre_t", x.pre.temperature.as_kelvin()), ("pre_w", x.pre_phase.liquid.as_kg_m2()),
        ("pre_i", x.pre_phase.ice.as_kg_m2()), ("post_m", x.post.total_water.as_kg_m2()),
        ("post_h", x.post.enthalpy.as_j_m2()), ("post_t", x.post.temperature.as_kelvin()),
        ("post_w", x.post_phase.liquid.as_kg_m2()), ("post_i", x.post_phase.ice.as_kg_m2()),
        ("melt", x.event_melt.as_kg_m2()), ("freeze", x.event_freeze.as_kg_m2()),
    ] { println!("{prefix}.{name}={value:.17e}"); }
}

fn run(prefix: &str, soil_t: f64, soil_m: f64, donor_t: f64, incoming_m: f64) {
    let p = parameters();
    let state = project_native_ground_mass_temperature_seed(&p, &NativeGroundMassTemperatureSeed {
        litter_total_water: mass(0.0), litter_temperature: temp(soil_t),
        litter_liquid_fraction_at_freezing: None, soil_total_water: vec![mass(soil_m)],
        soil_temperature: vec![temp(soil_t)],
    }).expect("initial state");
    let mut consumer = NativeGroundConsumer::new(p, state).expect("consumer");
    consumer.consume(&request(soil_t)).expect("cursor");
    let supplied_h = incoming_m * (LF + CW * (donor_t - TF)) + 1.0e-3;
    let report = consumer.consume_material_event(&NativeGroundMaterialEvent {
        event_id: 0, provider_id: "witness-provider".into(), area_id: "witness-area".into(),
        time_s: 1.0, transfers: vec![NativeGroundLiquidTransfer::ExternalIngress {
            donor_lineage: format!("{prefix}-donor"), receiver_layer: 0, mass: mass(incoming_m),
            enthalpy: energy(supplied_h), donor_temperature: temp(donor_t),
            caloric_model: NativeGroundLiquidCaloricModel::V1,
        }],
    }).expect("material event");
    println!("{prefix}.incoming_m={incoming_m:.17e}");
    println!("{prefix}.supplied_h={supplied_h:.17e}");
    println!("{prefix}.receipt_h={:.17e}", report.transfers[0].enthalpy.as_j_m2());
    print_layer(prefix, &report.layers[0]);
}

fn main() {
    run("warm", 280.0, 10.0, 290.0, 0.4);
    run("cold", 260.0, 20.0, 255.0, 0.5);
}
