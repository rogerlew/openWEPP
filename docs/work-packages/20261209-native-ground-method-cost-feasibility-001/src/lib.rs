//! Disconnected, package-owned cost diagnostic generated from main95f9fb687.
// The copied baseline modules retain their original lint posture; these are
// inherited baseline documentation/style diagnostics, not artifact mutations.
#![allow(clippy::collapsible_if, clippy::missing_errors_doc)]
#[path = "../source/control/native_ground.rs"]
pub mod control_core;
#[path = "../source/control/runner_native_ground.rs"]
pub mod control_runner;
#[path = "../source/instrumented/native_ground.rs"]
pub mod instrumented_core;
#[path = "../source/instrumented/runner_native_ground.rs"]
pub mod instrumented_runner;

#[cfg(test)]
mod tests {
    use super::instrumented_core::*;
    use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};

    fn mass(value: f64) -> AreaMass {
        AreaMass::try_new(value).expect("test mass")
    }
    fn temperature(value: f64) -> TemperatureKelvin {
        TemperatureKelvin::try_new(value).expect("test temperature")
    }

    #[test]
    fn counters_reset_and_report_actual_elementary_work() {
        let parameters = NativeGroundParameters {
            litter_depth_m: 0.02,
            litter_dry_density_kg_m3: 100.0,
            litter_specific_heat_j_kg_k: 1500.0,
            soil_depth_m: vec![0.1, 0.2, 0.4],
            soil_porosity: vec![0.45; 3],
            soil_solid_heat_capacity_j_m3_k: vec![2_000_000.0; 3],
            soil_suction_m: vec![0.2; 3],
            soil_b: vec![4.0; 3],
            soil_solid_k_w_m_k: vec![2.5; 3],
            soil_dry_k_w_m_k: vec![0.2; 3],
        };
        let mut state = project_native_ground_mass_temperature_seed(
            &parameters,
            &NativeGroundMassTemperatureSeed {
                litter_total_water: mass(0.0),
                litter_temperature: temperature(283.0),
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: vec![mass(20.0), mass(40.0), mass(80.0)],
                soil_temperature: vec![temperature(283.0); 3],
            },
        )
        .expect("valid test seed");
        let boundary = NativeGroundBoundary {
            provider_id: "test".into(),
            area_id: "test".into(),
            pai: 0.0,
            canopy_provider_id: None,
            pressure_pa: 101_325.0,
            wind_m_s: 2.0,
            reference_height_m: 2.0,
            displacement_m: 0.0,
            momentum_roughness_m: 0.1,
            ground_roughness_m: 0.01,
            vis_albedo: 0.2,
            nir_albedo: 0.2,
            emissivity: 0.96,
            neutral: true,
        };
        let forcing = NativeGroundForcing {
            boundary_temperature: temperature(283.0),
            specific_humidity_kg_kg: 0.003,
            sw_direct_vis_w_m2: 0.0,
            sw_diffuse_vis_w_m2: 0.0,
            sw_direct_nir_w_m2: 0.0,
            sw_diffuse_nir_w_m2: 0.0,
            lw_down_w_m2: 360.0,
            rain_kg_m2_s: 0.0,
            ground_snow_kg_m2: 0.0,
            terminal_packet: false,
        };
        reset_native_ground_cost_counters();
        advance_native_ground_with_profile(
            &mut state,
            &parameters,
            &boundary,
            &forcing,
            &NativeGroundInterval {
                interval_id: 1,
                provider_id: "test".into(),
                area_id: "test".into(),
            },
            3600.0,
            NativeGroundNumericalProfile::practical(),
            None,
        )
        .expect("valid advance");
        let counters = native_ground_cost_counters();
        assert!(counters.proposals > 0 && counters.accepted_proposals > 0);
        assert!(counters.elementary_fine > 0 && counters.elementary_coarse > 0);
        assert!(counters.cfl_limit_evaluations > 0 && counters.soil_phase_evaluations > 0);
        reset_native_ground_cost_counters();
        assert_eq!(
            native_ground_cost_counters(),
            NativeGroundCostCounters::default()
        );
    }
}
