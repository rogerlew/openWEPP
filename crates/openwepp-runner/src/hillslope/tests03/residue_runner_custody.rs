fn residue_custody_builder_fixture(
) -> (
    std::path::PathBuf,
    DirectRunFrame,
    DirectProductionDayInputBuilder<'static>,
) {
    let source_fixture_dir = fixture_path("hillslope_run_dir");
    let temp_run_dir = copy_fixture_to_temp(&source_fixture_dir, "residue_runner_custody");
    let request = HillslopeRunRequest {
        run_dir: temp_run_dir.clone(),
        run_file: PathBuf::from("case.run"),
        output_dir: temp_run_dir.join("output"),
        sidecar_policy: SidecarPolicy::Compat,
        legacy_sidecar_discovery: false,
        manifest_path: None,
    };
    let inputs = Box::leak(Box::new(
        load_hillslope_run_inputs(&request).expect("authoritative fixture inputs"),
    ));
    let targets = resolve_hillslope_output_targets(&inputs.runfile).expect("output targets");
    let sidecars = Box::leak(Box::new(
        resolve_hillslope_sidecars(&request, inputs, &targets).expect("sidecars"),
    ));
    let setup = build_static_hillslope_runtime_setup(
        &request,
        inputs,
        sidecars,
        HillslopeRuntimeSelection::DirectProductionExecutor,
    )
    .expect("static runtime setup");
    let HillslopeClimateExecutionState {
        per_ofe_lane_areas_m2,
        per_ofe_runoff_publication_geometries,
        lane_context,
        climate_span,
    } = setup.execution_state;
    let climate_request = Box::leak(Box::new(
        build_hillslope_climate_runtime_request(&inputs.climate).expect("climate request"),
    ));
    let climate_span = Box::leak(Box::new(climate_span));
    let mut seed_authority = DirectProductionSeedAuthority::from_typed_inputs(
        climate_request,
        inputs,
        sidecars,
        per_ofe_lane_areas_m2.len(),
        lane_context.lane,
    )
    .expect("production seed authority");
    let residue = &mut seed_authority.lanes[0].day_input.residue_cover;
    residue.rescov_interrill_weight = 0.25;
    residue.residue_plants = vec![
        DirectProductionResiduePlantAuthority::Cropland {
            oratea: 0.1,
            fact: 0.9,
            cf: 0.11,
        },
        DirectProductionResiduePlantAuthority::Cropland {
            oratea: 0.0,
            fact: 0.5,
            cf: 0.22,
        },
        DirectProductionResiduePlantAuthority::Cropland {
            oratea: 0.2,
            fact: 0.5,
            cf: 0.33,
        },
        DirectProductionResiduePlantAuthority::Native,
    ];
    let mut frame = build_direct_production_run_frame(&DirectProductionRunFrameBuildInputs {
        output_hillslope_id: targets.output_hillslope_id,
        lane_areas_m2: &per_ofe_lane_areas_m2,
        runoff_publication_geometries: &per_ofe_runoff_publication_geometries,
        day_count: 2,
        seed_authority: &seed_authority,
    })
    .expect("production frame");
    let layer = &mut frame.lanes[0].subsurface_layers[0];
    layer.depth_m = 0.20;
    layer.theta_m = 0.06;
    layer.residual_theta = 0.0;
    layer.frozen_depth_m = 0.0;
    layer.porosity = 0.50;
    let builder = DirectProductionDayInputBuilder::new(climate_request, climate_span, &seed_authority)
        .expect("day input builder");
    (temp_run_dir, frame, builder)
}

fn assert_residue_close(actual: f64, expected: f64, label: &str) {
    assert!(
        (actual - expected).abs() <= 1.0e-12,
        "{label}: expected {expected:.15e}, observed {actual:.15e}"
    );
}

// These custody arrays are persisted ledger values, so preserve exact IEEE
// identity rather than changing the test's assertion to a tolerance.
fn assert_exact_residue_array(actual: [f64; 3], expected: [f64; 3]) {
    for (actual, expected) in actual.into_iter().zip(expected) {
        assert_eq!(actual.to_bits(), expected.to_bits());
    }
}

fn consume_runner_residue_inputs(
    identity: openwepp_hillslope_orchestrator::DirectRunIdentity,
    day_inputs: [DirectPublicationDayInput; 2],
) -> Vec<(f64, f64, f64)> {
    let mut observed_cover = Vec::new();
    for (day_index, day_input) in day_inputs.into_iter().enumerate() {
        let mut direct_day = openwepp_hillslope_orchestrator::DirectDayFrame::seed(
            identity, 0, day_index,
        )
        .expect("direct day frame");
        *direct_day.decomposition_inputs = day_input
            .decomposition_inputs
            .expect("immutable runner decomposition input");
        direct_day.residue_partition_inputs = day_input
            .residue_partition_inputs
            .expect("immutable runner residue partition input");
        direct_day
            .run_r5b_normalization_phase()
            .expect("runner normalization before residue consumer");
        direct_day
            .run_r5b_storage_bounds_phase()
            .expect("runner storage bounds before residue consumer");
        direct_day
            .run_r5c_decomposition_phase()
            .expect("runner decomposition must consume immutable input");
        direct_day
            .run_r5c_residue_partition_phase()
            .expect("runner residue partition consumer");
        observed_cover.push((
            direct_day.residue_partition.interrill_cover_fraction,
            direct_day.residue_partition.rill_cover_fraction,
            direct_day.residue_partition.cover_fraction,
        ));
    }
    observed_cover
}

#[test]
fn runner_builder_carries_global_residue_ids_and_regional_custody_for_two_days() {
    let (temp_run_dir, frame, builder) = residue_custody_builder_fixture();
    *builder.residue_cover_state.borrow_mut() = vec![DirectProductionResidueCoverState {
        standing_residue_kg_m2: 0.2,
        cropland_residue_ids: [2, 1, 3],
        cropland_ridge_kg_m2: [0.3, 0.1, 0.05],
        cropland_rill_kg_m2: [0.1, 0.2, 0.02],
        surface_residue_kg_m2: 0.0,
        root_residue_kg_m2: 0.0,
        interrill_ground_residue_kg_m2: 0.0,
        rill_ground_residue_kg_m2: 0.0,
        pending_surface_litter_kg_m2: 0.0,
        residue_depth_m: 0.0,
    }];

    let day0 = builder.build(&frame, 0, 0).expect("first runner day input");
    let day0_for_direct_phase = day0.clone();
    let et0 = day0
        .evapotranspiration_compute_inputs
        .expect("first ET snapshot");
    assert_eq!(et0.residue_mass_snapshot_day, Some(0));
    assert_residue_close(et0.residue_mass_kg_m2, 0.5525, "day one cv");
    let day0_decomposition = day0.decomposition_inputs.expect("first decomposition input");
    let day0_update = day0_decomposition
        .compute_state()
        .expect("immutable day-one decomposition input")
        .cropland_custody_update
        .expect("cropland custody update");
    assert_residue_close(day0_update.state.standing_kg_m2, 0.1, "day one standing");
    assert_exact_residue_array(day0_update.state.ridge_kg_m2, [0.4, 0.1, 0.05]);
    assert_exact_residue_array(day0_update.state.rill_kg_m2, [0.2, 0.2, 0.02]);
    assert_eq!(
        day0_decomposition.compute_state().expect("reconsumed immutable input").cropland_custody_update,
        Some(day0_update),
        "the direct phase must not advance the retained runner state a second time"
    );

    let day1 = builder.build(&frame, 1, 0).expect("second runner day input");
    let day1_for_direct_phase = day1.clone();
    let et1 = day1
        .evapotranspiration_compute_inputs
        .expect("second ET snapshot");
    assert_eq!(et1.residue_mass_snapshot_day, Some(1));
    assert_residue_close(et1.residue_mass_kg_m2, 0.5525, "day two cv");
    let day1_update = day1
        .decomposition_inputs
        .expect("second decomposition input")
        .compute_state()
        .expect("immutable day-two decomposition input")
        .cropland_custody_update
        .expect("cropland custody update");
    assert_residue_close(day1_update.state.standing_kg_m2, 0.05, "day two standing");
    assert_exact_residue_array(day1_update.state.ridge_kg_m2, [0.45, 0.1, 0.05]);
    assert_exact_residue_array(day1_update.state.rill_kg_m2, [0.25, 0.2, 0.02]);
    {
        let retained = builder.residue_cover_state.borrow()[0];
        assert_eq!(retained.cropland_residue_ids, [2, 1, 3]);
        assert_exact_residue_array(retained.cropland_ridge_kg_m2, [0.45, 0.1, 0.05]);
        assert_exact_residue_array(retained.cropland_rill_kg_m2, [0.25, 0.2, 0.02]);
    }

    let identity = openwepp_hillslope_orchestrator::DirectRunIdentity::new(7, 2637, 1, 2)
        .expect("two-day direct identity");
    let observed_cover = consume_runner_residue_inputs(
        identity,
        [day0_for_direct_phase, day1_for_direct_phase],
    );
    // `covcal.for:153-176`: sum each regional `cf_i * mass_i`, exponentiate
    // each regional cover, then form the `rescov` area-weighted blend.  Do
    // not exponentiate a weighted area: Jensen nonlinearity makes it distinct.
    let expected = [
        (
            1.0 - (-0.115_5_f64).exp(),
            1.0 - (-0.072_6_f64).exp(),
            0.079_790_298_388_890_85_f64,
        ),
        (
            1.0 - (-0.126_5_f64).exp(),
            1.0 - (-0.083_6_f64).exp(),
            0.089_857_135_992_717_55_f64,
        ),
    ];
    assert_eq!(observed_cover.len(), 2);
    for (day_index, ((ridge, rill, blend), (expected_ridge, expected_rill, expected_blend))) in
        observed_cover.into_iter().zip(expected).enumerate()
    {
        assert_residue_close(ridge, expected_ridge, &format!("day {day_index} ridge CF cover"));
        assert_residue_close(rill, expected_rill, &format!("day {day_index} rill CF cover"));
        assert_residue_close(blend, expected_blend, &format!("day {day_index} regional CF blend"));
    }
    let _ = std::fs::remove_dir_all(temp_run_dir);
}

#[test]
fn runner_builder_cropland_floor_ledger_weights_regional_additions_once() {
    let (temp_run_dir, frame, builder) = residue_custody_builder_fixture();
    *builder.residue_cover_state.borrow_mut() = vec![DirectProductionResidueCoverState {
        standing_residue_kg_m2: 0.0,
        cropland_residue_ids: [2, 1, 3],
        cropland_ridge_kg_m2: [0.0; 3],
        cropland_rill_kg_m2: [0.0; 3],
        surface_residue_kg_m2: 0.0,
        root_residue_kg_m2: 0.0,
        interrill_ground_residue_kg_m2: 0.0,
        rill_ground_residue_kg_m2: 0.0,
        pending_surface_litter_kg_m2: 0.0,
        residue_depth_m: 0.0,
    }];

    let day = builder.build(&frame, 0, 0).expect("floor runner day input");
    let update = day
        .decomposition_inputs
        .expect("floor decomposition input")
        .compute_state()
        .expect("floor decomposition")
        .cropland_custody_update
        .expect("cropland floor ledger");
    assert_residue_close(update.floor_added_standing_kg_m2, 1.0e-5, "standing floor");
    assert_exact_residue_array(update.floor_added_ridge_kg_m2, [1.0e-5; 3]);
    assert_exact_residue_array(update.floor_added_rill_kg_m2, [1.0e-5; 3]);
    let regional_floor = update
        .floor_added_ridge_kg_m2
        .iter()
        .zip(update.floor_added_rill_kg_m2)
        .map(|(ridge, rill)| 0.25 * ridge + 0.75 * rill)
        .sum::<f64>();
    assert_residue_close(
        update.floor_added_standing_kg_m2 + regional_floor,
        4.0e-5,
        "global floor addition",
    );
    assert_residue_close(update.state.standing_kg_m2, 0.5e-5, "FACT standing");
    assert_residue_close(
        update.flat_mass_kg_m2.iter().sum(),
        3.5e-5,
        "FACT ground transfer",
    );
    let _ = std::fs::remove_dir_all(temp_run_dir);
}

#[test]
fn runner_builder_ignores_inactive_cohort_sentinels_in_cv_snapshot() {
    let (temp_run_dir, frame, builder) = residue_custody_builder_fixture();
    *builder.residue_cover_state.borrow_mut() = vec![DirectProductionResidueCoverState {
        standing_residue_kg_m2: 0.2,
        cropland_residue_ids: [2, 0, 0],
        cropland_ridge_kg_m2: [0.3, f64::NAN, f64::INFINITY],
        cropland_rill_kg_m2: [0.1, f64::INFINITY, f64::NAN],
        surface_residue_kg_m2: 0.4,
        root_residue_kg_m2: 0.3,
        interrill_ground_residue_kg_m2: 0.0,
        rill_ground_residue_kg_m2: 0.0,
        pending_surface_litter_kg_m2: 0.0,
        residue_depth_m: 0.0,
    }];
    let day = builder.build(&frame, 0, 0).expect("active prefix only");
    let et = day
        .evapotranspiration_compute_inputs
        .expect("finite active-only ET snapshot");
    assert_residue_close(et.residue_mass_kg_m2, 0.35, "active-only cv");
    let retained = builder.residue_cover_state.borrow()[0];
    assert!(retained.cropland_ridge_kg_m2[1].is_nan());
    assert!(retained.cropland_rill_kg_m2[1].is_infinite());
    let _ = std::fs::remove_dir_all(temp_run_dir);
}

#[test]
fn runner_builder_native_preserves_same_day_surface_root_and_depth_recurrence() {
    let (temp_run_dir, frame, builder) = residue_custody_builder_fixture();
    *builder.residue_cover_state.borrow_mut() = vec![DirectProductionResidueCoverState {
        standing_residue_kg_m2: 0.0,
        cropland_residue_ids: [4, 0, 0],
        cropland_ridge_kg_m2: [0.0; 3],
        cropland_rill_kg_m2: [0.0; 3],
        surface_residue_kg_m2: 0.4,
        root_residue_kg_m2: 0.3,
        interrill_ground_residue_kg_m2: 0.2,
        rill_ground_residue_kg_m2: 0.1,
        pending_surface_litter_kg_m2: 0.0,
        residue_depth_m: 0.0,
    }];
    let day = builder.build(&frame, 0, 0).expect("native runner day");
    let expected = day
        .decomposition_inputs
        .expect("native decomposition input")
        .compute_state()
        .expect("native decomposition");
    let retained = builder.residue_cover_state.borrow()[0];
    assert_residue_close(retained.surface_residue_kg_m2, expected.surface_residue_kg_m2, "native surface");
    assert_residue_close(retained.root_residue_kg_m2, expected.root_residue_kg_m2, "native root");
    assert_residue_close(retained.interrill_ground_residue_kg_m2, expected.interrill_ground_residue_kg_m2, "native interrill");
    assert_residue_close(retained.rill_ground_residue_kg_m2, expected.rill_ground_residue_kg_m2, "native rill");
    assert_residue_close(retained.residue_depth_m, expected.residue_depth_m, "native depth");
    assert!(retained.surface_residue_kg_m2 > 0.0);
    assert!(retained.root_residue_kg_m2 > 0.0);
    let _ = std::fs::remove_dir_all(temp_run_dir);
}
