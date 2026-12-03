use super::direct_runtime_test_lock;
use crate::{
    DIRECT_R4N_ROOT_PHASE_SPAN_COUNT, DIRECT_R4N_ROOT_UPTAKE_SPAN, DIRECT_R4N_SURFACE_ET_SPAN,
    DIRECT_R4N_SURFACE_PHASE_SPAN_COUNT, DirectDayFrame, DirectEvapotranspirationComputeInputs,
    DirectEvapotranspirationPmetComputeInputs, DirectEvapotranspirationPmetInputs,
    DirectEvapotranspirationStageState, DirectPhaseKind, DirectRunIdentity, DirectRuntimeError,
    DirectSubsurfaceComputeInputs, DirectSubsurfaceLayerInputs, DirectSubsurfaceLayerState,
    reset_direct_runtime_audit_counters,
};

const TOL: f64 = 1.0e-12;

#[test]
fn r4n_surface_et_matches_wb17_soil_evaporation_layer_mutation_fixture() {
    let _audit_guard = direct_runtime_test_lock()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    reset_direct_runtime_audit_counters();

    assert_eq!(
        DIRECT_R4N_SURFACE_ET_SPAN,
        [DirectPhaseKind::Evapotranspiration]
    );

    let mut day = seeded_day_with_layers(vec![
        layer_state(0.03, 0.05, 1.0),
        layer_state(0.08, 0.20, 1.0),
    ]);
    day.evapotranspiration_compute_inputs = DirectEvapotranspirationComputeInputs {
        et_demand_m: 0.04,
        leaf_area_index: 0.0,
        canopy_height_m: 0.0,
        canopy_cover_fraction: 0.0,
        residue_mass_kg_m2: 0.0,
        residue_mass_snapshot_day: Some(0),
        residue_interception_m: 0.0,
        same_pass_infiltration_m: 0.0,
        baseline_fin: None,
        root_depth_m: 0.0,
        plant_tolerance: 0.25,
        growth_context_required: false,
        stage_state: None,
        pmet: None,
        pmet_compute: None,
    };
    day.run_r4m_percolation_span()
        .expect("R4M no-loss percolation should seed R4N layers");

    let report = day
        .run_r4n_surface_et_span()
        .expect("valid direct WB17 surface ET should execute");

    let expected_es = 0.04 * (-0.05_f64).exp();
    let expected_layer_1 = 0.0;
    let expected_layer_2 = 0.08 - (expected_es - 0.03);
    let expected_soil_water = expected_layer_1 + expected_layer_2;

    assert_eq!(report.phase_count, DIRECT_R4N_SURFACE_PHASE_SPAN_COUNT);
    assert_eq!(
        report.phase_entry_count,
        DIRECT_R4N_SURFACE_PHASE_SPAN_COUNT as u64
    );
    assert_eq!(report.direct_compute_count, 1);
    assert_eq!(report.state_mutation_count, 1);
    assert_eq!(report.downstream_operand_count, 1);
    assert_eq!(report.shadow_projection_count, 1);
    assert_eq!(report.compatibility_edge_invocation_count, 0);
    assert_close(
        day.evapotranspiration_surface.soil_evaporation_m,
        expected_es,
    );
    assert_close(
        day.evapotranspiration_surface.layer_state_after_soil_evap[0].theta_m,
        expected_layer_1,
    );
    assert_close(
        day.evapotranspiration_surface.layer_state_after_soil_evap[1].theta_m,
        expected_layer_2,
    );
    assert_close(
        day.evapotranspiration_surface.soil_water_after_soil_evap_m,
        expected_soil_water,
    );
    assert_close(day.water.soil_water_m, expected_soil_water);
}

#[test]
fn r4n_root_uptake_matches_swu_fixture_and_finalizes_aggregate_et() {
    let _audit_guard = direct_runtime_test_lock()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    reset_direct_runtime_audit_counters();

    assert_eq!(
        DIRECT_R4N_ROOT_UPTAKE_SPAN,
        [
            DirectPhaseKind::PlantRootUptake,
            DirectPhaseKind::StorageReconciliation
        ]
    );

    let mut day = seeded_day_with_layers(vec![
        layer_state(0.004, 0.10, 0.02),
        layer_state(0.004, 0.10, 0.02),
    ]);
    day.evapotranspiration_compute_inputs = DirectEvapotranspirationComputeInputs {
        et_demand_m: 0.0,
        leaf_area_index: 0.0,
        canopy_height_m: 0.0,
        canopy_cover_fraction: 0.0,
        residue_mass_kg_m2: 0.0,
        residue_mass_snapshot_day: Some(0),
        residue_interception_m: 0.0,
        same_pass_infiltration_m: 0.0,
        baseline_fin: None,
        root_depth_m: 0.20,
        plant_tolerance: 0.25,
        growth_context_required: false,
        stage_state: None,
        pmet: Some(DirectEvapotranspirationPmetInputs {
            soil_evaporation_m: 0.0,
            plant_transpiration_m: 0.006,
            soil_evaporation_storage_return_m: 0.0,
        }),
        pmet_compute: None,
    };
    day.run_r4m_percolation_span()
        .expect("R4M no-loss percolation should seed R4N layers");
    day.run_r4n_surface_et_span()
        .expect("R4N surface ET should seed transpiration demand");
    day.subsurface_compute_inputs = no_loss_subsurface_inputs(&day.percolation.layer_state_after);
    day.run_r4o_subsurface_compute_span()
        .expect("R4O no-loss subsurface should pass root layers through");

    let report = day
        .run_r4n_root_uptake_span()
        .expect("valid direct WB17 SWU root uptake should execute");

    let expected_layer_1_uptake = 0.003_947_385_293_021_583_f64;
    let expected_layer_2_uptake = 0.000_852_615_503_174_695_3_f64;
    let expected_ep = expected_layer_1_uptake + expected_layer_2_uptake;

    assert_eq!(report.phase_count, DIRECT_R4N_ROOT_PHASE_SPAN_COUNT);
    assert_eq!(
        report.phase_entry_count,
        DIRECT_R4N_ROOT_PHASE_SPAN_COUNT as u64
    );
    assert_close(
        day.evapotranspiration_compute.layer_uptake_actual_m[0],
        expected_layer_1_uptake,
    );
    assert_close(
        day.evapotranspiration_compute.layer_uptake_actual_m[1],
        expected_layer_2_uptake,
    );
    assert_close(
        day.evapotranspiration_compute.plant_transpiration_m,
        expected_ep,
    );
    assert_close(
        day.evapotranspiration_compute.evapotranspiration_m,
        expected_ep,
    );
    assert_close(
        day.evapotranspiration_compute.water_stress,
        expected_ep / 0.006,
    );
    assert_close(
        day.evapotranspiration_compute.layer_state_after_root_uptake[0].theta_m,
        0.004 - expected_layer_1_uptake,
    );
    assert_close(
        day.evapotranspiration_compute.layer_state_after_root_uptake[1].theta_m,
        0.004 - expected_layer_2_uptake,
    );
    assert_close(
        day.storage_reconciliation_inputs.evapotranspiration_m,
        expected_ep,
    );
}

#[test]
fn r4o_consumes_r4n_surface_et_mutated_layer_state_when_present() {
    let _audit_guard = direct_runtime_test_lock()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    reset_direct_runtime_audit_counters();

    let mut day = seeded_day_with_layers(vec![
        layer_state(0.03, 0.05, 1.0),
        layer_state(0.08, 0.20, 1.0),
    ]);
    day.evapotranspiration_compute_inputs = DirectEvapotranspirationComputeInputs {
        et_demand_m: 0.04,
        leaf_area_index: 0.0,
        canopy_height_m: 0.0,
        canopy_cover_fraction: 0.0,
        residue_mass_kg_m2: 0.0,
        residue_mass_snapshot_day: Some(0),
        residue_interception_m: 0.0,
        same_pass_infiltration_m: 0.0,
        baseline_fin: None,
        root_depth_m: 0.0,
        plant_tolerance: 0.25,
        growth_context_required: false,
        stage_state: None,
        pmet: None,
        pmet_compute: None,
    };
    day.run_r4m_percolation_span()
        .expect("R4M no-loss percolation should seed R4N layers");
    let percolation_soil_water = day.percolation.soil_water_after_m;
    day.run_r4n_surface_et_span()
        .expect("R4N surface ET should mutate layers before R4O");
    let surface_soil_water = day.evapotranspiration_surface.soil_water_after_soil_evap_m;
    day.subsurface_compute_inputs =
        no_loss_subsurface_inputs(&day.evapotranspiration_surface.layer_state_after_soil_evap);

    day.run_r4o_subsurface_compute_span()
        .expect("R4O no-loss subsurface should consume R4N surface layers");

    assert_ne!(
        percolation_soil_water.to_bits(),
        surface_soil_water.to_bits()
    );
    assert_close(
        day.subsurface_compute.soil_water_before_m,
        surface_soil_water,
    );
    assert_close(
        day.subsurface_compute.layer_state_after[0].theta_m,
        day.evapotranspiration_surface.layer_state_after_soil_evap[0].theta_m,
    );
    assert_close(
        day.subsurface_compute.layer_state_after[1].theta_m,
        day.evapotranspiration_surface.layer_state_after_soil_evap[1].theta_m,
    );
}

#[test]
fn r4n_feeds_r4b_final_et_not_handoff_or_publication_aliases() {
    let _audit_guard = direct_runtime_test_lock()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    reset_direct_runtime_audit_counters();

    let mut day = seeded_day_with_layers(vec![
        layer_state(0.004, 0.10, 0.02),
        layer_state(0.004, 0.10, 0.02),
    ]);
    day.evapotranspiration_inputs.evapotranspiration_handoff_m = 0.5;
    day.publication.evapotranspiration_m = 0.75;
    day.storage_reconciliation.closure_residual_m = 0.875;
    day.evapotranspiration_compute_inputs = DirectEvapotranspirationComputeInputs {
        et_demand_m: 0.0,
        leaf_area_index: 0.0,
        canopy_height_m: 0.0,
        canopy_cover_fraction: 0.0,
        residue_mass_kg_m2: 0.0,
        residue_mass_snapshot_day: Some(0),
        residue_interception_m: 0.01,
        same_pass_infiltration_m: 0.0,
        baseline_fin: None,
        root_depth_m: 0.20,
        plant_tolerance: 0.25,
        growth_context_required: false,
        stage_state: None,
        pmet: Some(DirectEvapotranspirationPmetInputs {
            soil_evaporation_m: 0.04,
            plant_transpiration_m: 0.006,
            soil_evaporation_storage_return_m: 0.0,
        }),
        pmet_compute: None,
    };
    day.run_r4m_percolation_span()
        .expect("R4M no-loss percolation should seed R4N layers");
    day.run_r4n_surface_et_span()
        .expect("R4N surface ET should execute");
    day.subsurface_compute_inputs =
        no_loss_subsurface_inputs(&day.evapotranspiration_surface.layer_state_after_soil_evap);
    day.run_r4o_subsurface_compute_span()
        .expect("R4O no-loss subsurface should pass root layers through");
    day.run_r4n_root_uptake_span()
        .expect("R4N root uptake should finalize aggregate ET");

    let final_et = day.evapotranspiration_compute.evapotranspiration_m;
    assert_close(
        day.storage_reconciliation_inputs.evapotranspiration_m,
        final_et,
    );
    assert_ne!(
        final_et.to_bits(),
        day.evapotranspiration_inputs
            .evapotranspiration_handoff_m
            .to_bits()
    );
    assert_ne!(
        final_et.to_bits(),
        day.publication.evapotranspiration_m.to_bits()
    );
    assert_ne!(
        final_et.to_bits(),
        day.evapotranspiration_compute.soil_evaporation_m.to_bits()
    );
    assert_ne!(
        final_et.to_bits(),
        day.evapotranspiration_compute
            .residue_evaporation_m
            .to_bits()
    );
    assert_ne!(
        final_et.to_bits(),
        day.evapotranspiration_compute
            .plant_transpiration_m
            .to_bits()
    );
    assert_ne!(
        final_et.to_bits(),
        day.storage_reconciliation.closure_residual_m.to_bits()
    );
}

#[test]
fn r4n_zero_demand_preserves_zero_uptake_and_unit_stress() {
    let _audit_guard = direct_runtime_test_lock()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);

    let (label, demand_m, root_depth_m) = ("zero-demand", 0.0, 0.20);
    let mut day = seeded_day_with_layers(vec![
        layer_state(0.004, 0.10, 0.10),
        layer_state(0.004, 0.10, 0.10),
    ]);
    day.evapotranspiration_compute_inputs = DirectEvapotranspirationComputeInputs {
        et_demand_m: 0.0,
        leaf_area_index: 0.0,
        canopy_height_m: 0.0,
        canopy_cover_fraction: 0.0,
        residue_mass_kg_m2: 0.0,
        residue_mass_snapshot_day: Some(0),
        residue_interception_m: 0.0,
        same_pass_infiltration_m: 0.0,
        baseline_fin: None,
        root_depth_m,
        plant_tolerance: 0.25,
        growth_context_required: false,
        stage_state: None,
        pmet: Some(DirectEvapotranspirationPmetInputs {
            soil_evaporation_m: 0.0,
            plant_transpiration_m: demand_m,
            soil_evaporation_storage_return_m: 0.0,
        }),
        pmet_compute: None,
    };
    day.run_r4m_percolation_span().expect("{label}: R4M");
    day.run_r4n_surface_et_span().expect("{label}: surface ET");
    day.subsurface_compute_inputs =
        no_loss_subsurface_inputs(&day.evapotranspiration_surface.layer_state_after_soil_evap);
    day.run_r4o_subsurface_compute_span().expect("{label}: R4O");
    let root_before = day.subsurface_compute.layer_state_after.clone();
    day.run_r4n_root_uptake_span()
        .expect("{label}: root uptake");

    assert!(
        day.evapotranspiration_compute
            .layer_uptake_potential_m
            .iter()
            .all(|value| value.to_bits() == 0.0_f64.to_bits())
    );
    assert!(
        day.evapotranspiration_compute
            .layer_uptake_actual_m
            .iter()
            .all(|value| value.to_bits() == 0.0_f64.to_bits())
    );
    assert_eq!(
        day.evapotranspiration_compute
            .plant_transpiration_m
            .to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        day.evapotranspiration_compute
            .evapotranspiration_m
            .to_bits(),
        day.evapotranspiration_surface
            .evapotranspiration_seed_m
            .to_bits()
    );
    assert_eq!(
        day.evapotranspiration_compute.water_stress.to_bits(),
        1.0_f64.to_bits()
    );
    assert_eq!(
        day.evapotranspiration_compute.layer_state_after_root_uptake, root_before,
        "{label}: zero uptake must not mutate the R4O layer vector"
    );
}

#[test]
fn r4n_positive_demand_zero_root_uses_zero_stress_canonical_regression() {
    let _audit_guard = direct_runtime_test_lock()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut day = seeded_day_with_layers(vec![
        layer_state(0.004, 0.10, 0.10),
        layer_state(0.004, 0.10, 0.10),
    ]);
    day.evapotranspiration_compute_inputs = DirectEvapotranspirationComputeInputs {
        et_demand_m: 0.0,
        leaf_area_index: 0.0,
        canopy_height_m: 0.0,
        canopy_cover_fraction: 0.0,
        residue_mass_kg_m2: 0.0,
        residue_mass_snapshot_day: Some(0),
        residue_interception_m: 0.0,
        same_pass_infiltration_m: 0.0,
        baseline_fin: None,
        root_depth_m: 0.0,
        plant_tolerance: 0.25,
        growth_context_required: false,
        stage_state: None,
        pmet: Some(DirectEvapotranspirationPmetInputs {
            soil_evaporation_m: 0.0,
            plant_transpiration_m: 0.006,
            soil_evaporation_storage_return_m: 0.0,
        }),
        pmet_compute: None,
    };
    day.run_r4m_percolation_span().expect("zero-root R4M");
    day.run_r4n_surface_et_span().expect("zero-root surface ET");
    day.subsurface_compute_inputs =
        no_loss_subsurface_inputs(&day.evapotranspiration_surface.layer_state_after_soil_evap);
    day.run_r4o_subsurface_compute_span()
        .expect("zero-root R4O");
    day.run_r4n_root_uptake_span()
        .expect("zero-root root uptake");

    assert!(
        day.evapotranspiration_compute
            .layer_uptake_actual_m
            .iter()
            .all(|value| value.to_bits() == 0.0_f64.to_bits())
    );
    assert_eq!(
        day.evapotranspiration_compute
            .plant_transpiration_m
            .to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        day.evapotranspiration_compute.water_stress.to_bits(),
        0.0_f64.to_bits(),
        "SC-EVAP-001 P006: positive Etp with rtd=0 has Ep=0 and Ws=Ep/Etp=0"
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn r4n_pmet_residue_and_storage_return_credits_reach_r4b_operands_once() {
    let _audit_guard = direct_runtime_test_lock()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);

    let mut residue_credit = seeded_day_with_layers(vec![layer_state(0.020, 0.10, 0.080)]);
    residue_credit.evapotranspiration_compute_inputs = DirectEvapotranspirationComputeInputs {
        et_demand_m: 0.0,
        leaf_area_index: 0.0,
        canopy_height_m: 0.0,
        canopy_cover_fraction: 0.0,
        residue_mass_kg_m2: 0.0,
        residue_mass_snapshot_day: Some(0),
        residue_interception_m: 0.003,
        same_pass_infiltration_m: 0.0,
        baseline_fin: None,
        root_depth_m: 0.0,
        plant_tolerance: 0.25,
        growth_context_required: false,
        stage_state: None,
        pmet: Some(DirectEvapotranspirationPmetInputs {
            soil_evaporation_m: 0.001,
            plant_transpiration_m: 0.0,
            soil_evaporation_storage_return_m: 0.0,
        }),
        pmet_compute: None,
    };
    residue_credit
        .run_r4m_percolation_span()
        .expect("residue credit R4M");
    residue_credit
        .run_r4n_surface_et_span()
        .expect("residue credit surface ET");
    assert_close(
        residue_credit
            .evapotranspiration_surface
            .layer_state_after_soil_evap[0]
            .theta_m,
        0.022,
    );
    assert_close(
        residue_credit
            .evapotranspiration_surface
            .residue_evaporation_m,
        0.001,
    );
    assert_close(
        residue_credit.evapotranspiration_surface.soil_evaporation_m,
        0.0,
    );
    assert_close(
        residue_credit
            .evapotranspiration_surface
            .evapotranspiration_seed_m,
        0.001,
    );
    residue_credit.subsurface_compute_inputs = no_loss_subsurface_inputs(
        &residue_credit
            .evapotranspiration_surface
            .layer_state_after_soil_evap,
    );
    residue_credit
        .run_r4o_subsurface_compute_span()
        .expect("residue credit R4O");
    residue_credit
        .run_r4n_root_uptake_span()
        .expect("residue credit root uptake");
    assert_close(
        residue_credit
            .evapotranspiration_compute
            .layer_state_after_root_uptake[0]
            .theta_m,
        0.022,
    );
    assert_eq!(
        residue_credit
            .storage_reconciliation_inputs
            .evapotranspiration_storage_return_m
            .to_bits(),
        0.0_f64.to_bits()
    );

    let mut explicit_return = seeded_day_with_layers(vec![layer_state(0.020, 0.10, 0.080)]);
    explicit_return.evapotranspiration_compute_inputs =
        residue_credit.evapotranspiration_compute_inputs.clone();
    explicit_return
        .evapotranspiration_compute_inputs
        .residue_interception_m = 0.0;
    explicit_return.evapotranspiration_compute_inputs.pmet =
        Some(DirectEvapotranspirationPmetInputs {
            soil_evaporation_m: 0.0,
            plant_transpiration_m: 0.0,
            soil_evaporation_storage_return_m: 0.003,
        });
    explicit_return
        .run_r4m_percolation_span()
        .expect("explicit return R4M");
    explicit_return
        .run_r4n_surface_et_span()
        .expect("explicit return surface ET");
    explicit_return.subsurface_compute_inputs = no_loss_subsurface_inputs(
        &explicit_return
            .evapotranspiration_surface
            .layer_state_after_soil_evap,
    );
    explicit_return
        .run_r4o_subsurface_compute_span()
        .expect("explicit return R4O");
    explicit_return
        .run_r4n_root_uptake_span()
        .expect("explicit return root uptake");
    assert_close(
        explicit_return
            .evapotranspiration_surface
            .layer_state_after_soil_evap[0]
            .theta_m,
        0.023,
    );
    assert_close(
        explicit_return
            .storage_reconciliation_inputs
            .evapotranspiration_storage_return_m,
        0.003,
    );
    assert_close(
        explicit_return
            .evapotranspiration_compute
            .soil_evaporation_storage_return_m,
        0.003,
    );
    assert_close(
        explicit_return
            .evapotranspiration_compute
            .layer_state_after_root_uptake[0]
            .theta_m,
        0.023,
    );

    let mut computed_return = seeded_day_with_layers(vec![layer_state(0.020, 0.10, 0.080)]);
    computed_return.evapotranspiration_compute_inputs =
        explicit_return.evapotranspiration_compute_inputs.clone();
    computed_return.evapotranspiration_compute_inputs.pmet = None;
    computed_return
        .evapotranspiration_compute_inputs
        .pmet_compute = Some(DirectEvapotranspirationPmetComputeInputs {
        runtime_day_of_year: 120,
        radiation_ly: 0.0,
        wind_m_s: 2.4,
        dew_point_c: 30.0,
        temperature_max_c: 18.0,
        temperature_min_c: 4.0,
        latitude_degrees: 45.0,
        elevation_m: 1_200.0,
        kcb: 1.05,
        rawp: 0.5,
        canopy_height_m: 0.30,
        radpot_ly: Some(620.0),
        solthk_m: vec![Some(0.10)],
    });
    computed_return
        .run_r4m_percolation_span()
        .expect("computed return R4M");
    computed_return
        .run_r4n_surface_et_span()
        .expect("computed return surface ET");
    let computed_credit_m = computed_return
        .evapotranspiration_surface
        .soil_evaporation_storage_return_m;
    assert!(
        computed_credit_m > 0.0,
        "fixed finite humid/low-radiation input must exercise the computed PMET return"
    );
    assert_eq!(
        computed_return
            .evapotranspiration_surface
            .soil_evaporation_m
            .to_bits(),
        0.0_f64.to_bits()
    );
    assert_close(
        computed_return
            .evapotranspiration_surface
            .layer_state_after_soil_evap[0]
            .theta_m,
        0.020 + computed_credit_m,
    );
    computed_return.subsurface_compute_inputs = no_loss_subsurface_inputs(
        &computed_return
            .evapotranspiration_surface
            .layer_state_after_soil_evap,
    );
    computed_return
        .run_r4o_subsurface_compute_span()
        .expect("computed return R4O");
    computed_return
        .run_r4n_root_uptake_span()
        .expect("computed return root uptake");
    assert_close(
        computed_return
            .evapotranspiration_compute
            .soil_evaporation_storage_return_m,
        computed_credit_m,
    );
    assert_close(
        computed_return
            .storage_reconciliation_inputs
            .evapotranspiration_storage_return_m,
        computed_credit_m,
    );
    assert_close(
        computed_return
            .evapotranspiration_compute
            .layer_state_after_root_uptake[0]
            .theta_m,
        0.020 + computed_credit_m,
    );
}

#[test]
#[allow(clippy::similar_names, clippy::manual_midpoint)]
fn r4n_pmet_fixed_humid_low_radiation_return_uses_transformed_wind_denominator_canonical_regression()
 {
    let _audit_guard = direct_runtime_test_lock()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut day = seeded_day_with_layers(vec![layer_state(0.020, 0.10, 0.080)]);
    day.evapotranspiration_compute_inputs = DirectEvapotranspirationComputeInputs {
        et_demand_m: 0.0,
        leaf_area_index: 0.0,
        canopy_height_m: 0.0,
        canopy_cover_fraction: 0.0,
        residue_mass_kg_m2: 0.0,
        residue_mass_snapshot_day: Some(0),
        residue_interception_m: 0.0,
        same_pass_infiltration_m: 0.0,
        baseline_fin: None,
        root_depth_m: 0.0,
        plant_tolerance: 0.25,
        growth_context_required: false,
        stage_state: None,
        pmet: None,
        pmet_compute: Some(DirectEvapotranspirationPmetComputeInputs {
            runtime_day_of_year: 120,
            radiation_ly: 0.0,
            wind_m_s: 2.4,
            dew_point_c: 30.0,
            temperature_max_c: 18.0,
            temperature_min_c: 4.0,
            latitude_degrees: 45.0,
            elevation_m: 1_200.0,
            kcb: 1.05,
            rawp: 0.5,
            canopy_height_m: 0.30,
            radpot_ly: Some(620.0),
            solthk_m: vec![Some(0.10)],
        }),
    };

    // Independent frozen-vector reconstruction of evappm.for:259-265. This
    // deliberately does not call the production PMET helpers under test.
    let saturation_vapor_pressure_kpa =
        |temperature_c: f64| 0.6108 * (17.27 * temperature_c / (temperature_c + 237.3)).exp();
    let tave_c: f64 = (18.0 + 4.0) / 2.0;
    let ed_kpa = saturation_vapor_pressure_kpa(30.0);
    let ee_kpa = (saturation_vapor_pressure_kpa(18.0) + saturation_vapor_pressure_kpa(4.0)) / 2.0;
    let ra_mj_m2 = 0.0 / 23.9;
    let rso_mj_m2 = 620.0 / 23.9;
    let rbo_mj_m2 = (0.34 - 0.14 * ed_kpa.sqrt())
        * 4.9e-9
        * (((18.0_f64 + 273.2).powi(4) + (4.0_f64 + 273.2).powi(4)) / 2.0)
        * (1.35 * (ra_mj_m2 / rso_mj_m2) - 0.35);
    let rn_mj_m2 = ra_mj_m2 * 0.77 - rbo_mj_m2;
    let fwv_m_s = 2.4 * 4.87 / (67.8_f64.mul_add(10.0, -5.42)).ln();
    let dlt = 4098.0 / (tave_c + 237.3).powi(2) * saturation_vapor_pressure_kpa(tave_c);
    let pb = 101.3 * (1.0_f64 - 0.0065 * 1_200.0 / 293.0).powf(5.26);
    let gma = 0.000_665 * pb;
    let etorc_mm = (0.408 * dlt * rn_mj_m2
        + gma * (900.0 / (tave_c + 273.0)) * (ee_kpa - ed_kpa) * fwv_m_s)
        / (dlt + gma * (1.0 + 0.34 * fwv_m_s));
    let expected_return_m = -etorc_mm * 1.2 * 0.001;
    assert!(
        expected_return_m > 0.0,
        "fixed vector must have negative raw Es"
    );

    day.run_r4m_percolation_span().expect("fixed PMET R4M");
    day.run_r4n_surface_et_span()
        .expect("fixed PMET surface ET");
    assert_close(
        day.evapotranspiration_surface
            .soil_evaporation_storage_return_m,
        expected_return_m,
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn r4n_phase_custody_uses_valid_r4m_handoff_before_wb19_and_swu() {
    let _audit_guard = direct_runtime_test_lock()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut day = seeded_day_with_layers(vec![
        layer_state_with_field_capacity(0.040, 0.10, 0.080, 0.020),
        layer_state_with_field_capacity(0.080, 1.90, 0.100, 0.040),
    ]);
    day.evapotranspiration_compute_inputs = DirectEvapotranspirationComputeInputs {
        et_demand_m: 0.0,
        leaf_area_index: 0.0,
        canopy_height_m: 0.0,
        canopy_cover_fraction: 0.0,
        residue_mass_kg_m2: 0.0,
        residue_mass_snapshot_day: Some(0),
        residue_interception_m: 0.0,
        same_pass_infiltration_m: 0.0,
        baseline_fin: None,
        root_depth_m: 2.0,
        plant_tolerance: 0.25,
        growth_context_required: false,
        stage_state: None,
        pmet: Some(DirectEvapotranspirationPmetInputs {
            soil_evaporation_m: 0.010,
            plant_transpiration_m: 0.006,
            soil_evaporation_storage_return_m: 0.0,
        }),
        pmet_compute: None,
    };
    day.run_r4m_percolation_span().expect("valid R4M seed");
    let pre_et = day.percolation.layer_state_after.clone();
    day.run_r4n_surface_et_span().expect("surface ET");
    assert_close(
        day.evapotranspiration_surface.layer_state_after_soil_evap[0].theta_m,
        pre_et[0].theta_m - 0.010,
    );
    assert_close(
        day.evapotranspiration_surface.layer_state_after_soil_evap[1].theta_m,
        pre_et[1].theta_m,
    );
    day.subsurface_compute_inputs = DirectSubsurfaceComputeInputs {
        avg_slope: 0.0,
        slope_length_m: 1.0,
        lateral_anisotropy_ratio: 1.0,
        soil_depth_m: 2.0,
        solwpv_mode: 2006,
        mofe_hourly_carry_arrays_enabled: false,
        lane_substeps: 1,
        drainage_capacity_m: 0.015_625,
        drain_enabled: true,
        drain_depth_m: 1.5,
        drain_spacing_m: 2.0,
        drain_diameter_m: 0.1,
        layers: day
            .evapotranspiration_surface
            .layer_state_after_soil_evap
            .iter()
            .map(layer_inputs_from_state)
            .collect(),
    };
    day.run_r4o_subsurface_compute_span()
        .expect("material WB19 drainage");
    assert_eq!(
        day.subsurface_compute.soil_water_before_m.to_bits(),
        day.evapotranspiration_surface
            .soil_water_after_soil_evap_m
            .to_bits()
    );
    assert!(
        day.subsurface_compute.tile_drainage_m > 0.0,
        "valid R4M/R4N handoff must retain material WB19 drainage"
    );
    assert_close(day.subsurface_compute.lateral_flow_m, 0.0);
    assert_close(
        day.subsurface_compute.tile_drainage_m,
        day.subsurface_compute.soil_water_before_m - day.subsurface_compute.soil_water_after_m,
    );
    let root_start = day.subsurface_compute.layer_state_after.clone();
    day.run_r4n_root_uptake_span()
        .expect("SWU after material WB19");
    assert_eq!(
        day.evapotranspiration_compute
            .soil_water_before_root_uptake_m
            .to_bits(),
        day.subsurface_compute.soil_water_after_m.to_bits()
    );
    assert_ne!(
        root_start,
        day.evapotranspiration_surface.layer_state_after_soil_evap
    );
    // Independent SWU reconstruction is intentionally conditioned on the
    // actual post-WB19 vector; this test proves phase custody, not WB19's
    // separate drainage-potential constitutive law.
    let effective_root_depth_m = 2.0_f64.min(root_start.iter().map(|layer| layer.depth_m).sum());
    let mut cumulative_depth_m = 0.0;
    let mut previous_potential_m = 0.0;
    let mut remaining_demand_m = 0.006;
    let mut expected_potential_m = Vec::new();
    let mut expected_actual_m = Vec::new();
    for (index, layer) in root_start.iter().enumerate() {
        cumulative_depth_m += layer.depth_m;
        let gx_m = if index + 1 == root_start.len() {
            effective_root_depth_m
        } else {
            cumulative_depth_m
        };
        let potential_m = (1.0 - (-3.065_f64 * gx_m / effective_root_depth_m).exp()) * 0.006
            / 0.953_346
            - previous_potential_m;
        previous_potential_m += potential_m;
        let threshold_m = 0.25 * layer.upper_limit_m;
        let available_m = if layer.theta_m < threshold_m {
            potential_m * layer.theta_m / threshold_m
        } else {
            potential_m
        };
        let actual_m = available_m.min(layer.theta_m).min(remaining_demand_m);
        remaining_demand_m -= actual_m;
        expected_potential_m.push(potential_m);
        expected_actual_m.push(actual_m);
    }
    assert_eq!(
        day.evapotranspiration_compute
            .layer_uptake_potential_m
            .len(),
        expected_potential_m.len()
    );
    assert_eq!(
        day.evapotranspiration_compute.layer_uptake_actual_m.len(),
        expected_actual_m.len()
    );
    for (actual_m, expected_m) in day
        .evapotranspiration_compute
        .layer_uptake_potential_m
        .iter()
        .zip(expected_potential_m.iter())
    {
        assert_close(*actual_m, *expected_m);
    }
    for (actual_m, expected_m) in day
        .evapotranspiration_compute
        .layer_uptake_actual_m
        .iter()
        .zip(expected_actual_m.iter())
    {
        assert_close(*actual_m, *expected_m);
    }
    assert!(day.evapotranspiration_compute.uptake_actual_m > 0.0);
    assert!(day.evapotranspiration_compute.uptake_actual_m <= 0.006);
    assert_close(
        day.evapotranspiration_compute.uptake_actual_m,
        day.evapotranspiration_compute
            .layer_uptake_actual_m
            .iter()
            .sum(),
    );
    assert_close(
        day.evapotranspiration_compute.plant_transpiration_m,
        day.evapotranspiration_compute.uptake_actual_m,
    );
    let expected_ep_m = expected_actual_m.iter().sum::<f64>();
    assert_close(
        day.evapotranspiration_compute.uptake_actual_m,
        expected_ep_m,
    );
    assert_close(
        day.evapotranspiration_compute.water_stress,
        expected_ep_m / 0.006,
    );
    assert_close(
        day.evapotranspiration_compute
            .soil_water_before_root_uptake_m
            - day.evapotranspiration_compute.soil_water_after_m,
        day.evapotranspiration_compute.uptake_actual_m,
    );
    for (before, (uptake, after)) in root_start.iter().zip(
        day.evapotranspiration_compute
            .layer_uptake_actual_m
            .iter()
            .zip(
                day.evapotranspiration_compute
                    .layer_state_after_root_uptake
                    .iter(),
            ),
    ) {
        assert_close(after.theta_m, before.theta_m - uptake);
    }
}

#[test]
fn r4n_manual_stage_memory_reconstructs_stage_one_two_and_reset() {
    let _audit_guard = direct_runtime_test_lock()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for (
        label,
        stage,
        infiltration_m,
        potential_m,
        expected_es_m,
        expected_s1_m,
        expected_s2_m,
        expected_tv,
    ) in [
        (
            "stage-one",
            DirectEvapotranspirationStageState {
                s1_m: 0.001,
                s2_m: 0.0,
                threshold_m: 0.003,
                counter: 0.0,
            },
            0.0,
            0.004,
            0.0032,
            0.005,
            0.0012,
            (0.0012_f64 / 0.0035).powi(2),
        ),
        (
            "stage-two",
            DirectEvapotranspirationStageState {
                s1_m: 0.004,
                s2_m: 0.003,
                threshold_m: 0.003,
                counter: 1.0,
            },
            0.0,
            0.004,
            0.0035 * 2.0_f64.sqrt() - 0.003,
            0.004,
            0.0035 * 2.0_f64.sqrt(),
            2.0,
        ),
        (
            "reset",
            DirectEvapotranspirationStageState {
                s1_m: 0.004,
                s2_m: 0.001,
                threshold_m: 0.003,
                counter: 1.0,
            },
            0.006,
            0.002,
            0.002,
            0.002,
            0.0,
            0.0,
        ),
    ] {
        let mut day = seeded_day_with_layers(vec![layer_state(0.10, 0.10, 0.20)]);
        day.evapotranspiration_compute_inputs = DirectEvapotranspirationComputeInputs {
            et_demand_m: potential_m / (-0.05_f64).exp(),
            leaf_area_index: 0.0,
            canopy_height_m: 0.0,
            canopy_cover_fraction: 0.0,
            residue_mass_kg_m2: 0.0,
            residue_mass_snapshot_day: Some(0),
            residue_interception_m: 0.0,
            same_pass_infiltration_m: infiltration_m,
            baseline_fin: None,
            root_depth_m: 0.0,
            plant_tolerance: 0.25,
            growth_context_required: false,
            stage_state: Some(stage),
            pmet: None,
            pmet_compute: None,
        };
        day.run_r4m_percolation_span()
            .unwrap_or_else(|error| panic!("{label}: R4M: {error}"));
        day.run_r4n_surface_et_span()
            .unwrap_or_else(|error| panic!("{label}: staged surface ET: {error}"));
        let observed = day
            .evapotranspiration_surface
            .stage_state_after
            .unwrap_or_else(|| panic!("{label}: stage state"));
        assert_close(
            day.evapotranspiration_surface.soil_evaporation_m,
            expected_es_m,
        );
        assert_close(observed.s1_m, expected_s1_m);
        assert_close(observed.s2_m, expected_s2_m);
        assert_close(observed.counter, expected_tv);
    }
}

#[test]
fn r4n_fails_closed_on_missing_upstream_and_invalid_domain() {
    let _audit_guard = direct_runtime_test_lock()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    reset_direct_runtime_audit_counters();

    let identity =
        DirectRunIdentity::new(7, 2637, 1, 1).expect("valid direct span identity should construct");
    let mut missing_r4m_day =
        DirectDayFrame::seed(identity, 0, 0).expect("direct day should construct");
    assert_eq!(
        missing_r4m_day
            .run_r4n_surface_et_span()
            .expect_err("R4N surface ET should require R4M"),
        DirectRuntimeError::MissingDirectUpstream {
            upstream: "R4M percolation producer"
        }
    );

    let mut invalid_day = seeded_day_with_layers(vec![layer_state(0.03, 0.10, 1.0)]);
    invalid_day
        .run_r4m_percolation_span()
        .expect("R4M no-loss percolation should seed invalid R4N test");
    invalid_day
        .evapotranspiration_compute_inputs
        .canopy_cover_fraction = f64::NAN;
    assert_eq!(
        invalid_day
            .run_r4n_surface_et_span()
            .expect_err("nonfinite canopy cover should fail closed"),
        DirectRuntimeError::NonFiniteDirectValue {
            field: "evapotranspiration.canopy_cover_fraction"
        }
    );

    let mut root_without_subsurface_day =
        seeded_day_with_layers(vec![layer_state(0.004, 0.10, 0.02)]);
    root_without_subsurface_day.evapotranspiration_compute_inputs =
        DirectEvapotranspirationComputeInputs {
            et_demand_m: 0.0,
            leaf_area_index: 0.0,
            canopy_height_m: 0.0,
            canopy_cover_fraction: 0.0,
            residue_mass_kg_m2: 0.0,
            residue_mass_snapshot_day: Some(0),
            residue_interception_m: 0.0,
            same_pass_infiltration_m: 0.0,
            baseline_fin: None,
            root_depth_m: 0.10,
            plant_tolerance: 0.25,
            growth_context_required: false,
            stage_state: None,
            pmet: Some(DirectEvapotranspirationPmetInputs {
                soil_evaporation_m: 0.0,
                plant_transpiration_m: 0.006,
                soil_evaporation_storage_return_m: 0.0,
            }),
            pmet_compute: None,
        };
    root_without_subsurface_day
        .run_r4m_percolation_span()
        .expect("R4M no-loss percolation should seed surface ET");
    root_without_subsurface_day
        .run_r4n_surface_et_span()
        .expect("R4N surface ET should seed root uptake");
    assert_eq!(
        root_without_subsurface_day
            .run_r4n_root_uptake_span()
            .expect_err("R4N root uptake should require R4O"),
        DirectRuntimeError::MissingDirectUpstream {
            upstream: "R4O subsurface compute producer"
        }
    );
}

fn seeded_day_with_layers(layers: Vec<DirectSubsurfaceLayerState>) -> DirectDayFrame {
    let identity =
        DirectRunIdentity::new(7, 2637, 1, 1).expect("valid direct span identity should construct");
    let mut day =
        DirectDayFrame::seed(identity, 0, 0).expect("valid direct day frame should construct");
    let soil_water_initial_m = layers
        .iter()
        .map(|layer| layer.theta_m + layer.residual_theta * layer.depth_m)
        .sum::<f64>();
    day.water.soil_water_m = soil_water_initial_m;
    day.percolation_inputs.soil_water_initial_m = soil_water_initial_m;
    day.percolation_inputs.layers = layers;
    day
}

fn layer_state(theta_m: f64, depth_m: f64, upper_limit_m: f64) -> DirectSubsurfaceLayerState {
    DirectSubsurfaceLayerState::from(DirectSubsurfaceLayerInputs {
        theta_m,
        field_capacity_m: upper_limit_m,
        upper_limit_m,
        conductivity_m_s: 1.0,
        depth_m,
        residual_theta: 0.0,
        frozen_depth_m: 0.0,
        frozen_water_m: 0.0,
        porosity: 1.0,
        field_capacity_theta: 0.5,
        coca: 1.0,
        lateral_conductivity_m_s: 1.0,
    })
}

fn layer_state_with_field_capacity(
    theta_m: f64,
    depth_m: f64,
    upper_limit_m: f64,
    field_capacity_m: f64,
) -> DirectSubsurfaceLayerState {
    DirectSubsurfaceLayerState::from(DirectSubsurfaceLayerInputs {
        theta_m,
        field_capacity_m,
        upper_limit_m,
        conductivity_m_s: 1.0,
        depth_m,
        residual_theta: 0.0,
        frozen_depth_m: 0.0,
        frozen_water_m: 0.0,
        porosity: 1.0,
        field_capacity_theta: field_capacity_m / depth_m,
        coca: 1.0,
        lateral_conductivity_m_s: 1.0,
    })
}

fn no_loss_subsurface_inputs(
    layers: &[DirectSubsurfaceLayerState],
) -> DirectSubsurfaceComputeInputs {
    DirectSubsurfaceComputeInputs {
        avg_slope: 0.0,
        slope_length_m: 1.0,
        lateral_anisotropy_ratio: 1.0,
        soil_depth_m: layers.iter().map(|layer| layer.depth_m).sum::<f64>(),
        solwpv_mode: 2006,
        mofe_hourly_carry_arrays_enabled: false,
        lane_substeps: 1,
        drainage_capacity_m: 0.0,
        drain_enabled: false,
        drain_depth_m: 0.5,
        drain_spacing_m: 1.0,
        drain_diameter_m: 0.1,
        layers: layers.iter().map(layer_inputs_from_state).collect(),
    }
}

fn layer_inputs_from_state(layer: &DirectSubsurfaceLayerState) -> DirectSubsurfaceLayerInputs {
    DirectSubsurfaceLayerInputs {
        theta_m: layer.theta_m,
        field_capacity_m: layer.field_capacity_m,
        upper_limit_m: layer.upper_limit_m,
        conductivity_m_s: layer.conductivity_m_s,
        depth_m: layer.depth_m,
        residual_theta: layer.residual_theta,
        frozen_depth_m: layer.frozen_depth_m,
        frozen_water_m: layer.frozen_water_m,
        porosity: layer.porosity,
        field_capacity_theta: layer.field_capacity_theta,
        coca: layer.coca,
        lateral_conductivity_m_s: layer.lateral_conductivity_m_s,
    }
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= TOL,
        "expected {actual} to equal {expected}"
    );
}

#[test]
fn hphys0321_missing_fin_rejects_observable_frozen_cap_without_surface_commit() {
    let _guard = direct_runtime_test_lock()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut lower = layer_state(0.009, 0.1, 0.010);
    lower.frozen_water_m = 0.004;
    let mut day = seeded_day_with_layers(vec![layer_state(0.0005, 0.1, 0.010), lower]);
    day.evapotranspiration_compute_inputs.et_demand_m = 0.0;
    day.evapotranspiration_compute_inputs
        .residue_mass_snapshot_day = Some(0);
    day.percolation_inputs.restrictive_layer_enabled = true;
    day.percolation_inputs.restrictive_layer_conductivity_m_s = 0.0;
    day.run_r4m_percolation_span().unwrap();
    let before = day.clone();
    let result = day.run_r4n_surface_et_span();
    assert!(
        matches!(
            result,
            Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "baseline fin selector"
            })
        ),
        "missing selector must not silently choose UL: {result:?}"
    );
    assert_eq!(day, before);
}

#[test]
fn hphys0321_signed_fin_is_a_selector_not_nonnegative_water_mass() {
    let _guard = direct_runtime_test_lock()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut lower = layer_state(0.009, 0.1, 0.010);
    lower.frozen_water_m = 0.004;
    let mut day = seeded_day_with_layers(vec![layer_state(0.0005, 0.1, 0.010), lower]);
    day.evapotranspiration_compute_inputs.et_demand_m = 0.0;
    day.evapotranspiration_compute_inputs
        .residue_mass_snapshot_day = Some(0);
    day.evapotranspiration_compute_inputs.baseline_fin =
        Some(crate::direct_runtime::DirectBaselineFin::diagnostic(-0.001));
    day.percolation_inputs.restrictive_layer_enabled = true;
    day.percolation_inputs.restrictive_layer_conductivity_m_s = 0.0;
    day.run_r4m_percolation_span().unwrap();
    day.run_r4n_surface_et_span()
        .expect("finite signed fin selects UL without becoming ingress");
    assert_close(
        day.evapotranspiration_surface.layer_state_after_soil_evap[1].theta_m,
        0.009,
    );
    assert_close(
        day.evapotranspiration_surface.layer_state_after_soil_evap[0].theta_m,
        0.0005,
    );
}
