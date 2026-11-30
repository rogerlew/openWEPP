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
    frame.lanes[0].water.soil_water_m = frame.lanes[0].raw_liquid_soil_water_m().expect("coherent physical fixture");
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

// These are deliberately test-local reconstructions of `evap.for:160+` and
// `evappm.for:435-448`.  They do not call the runner's ET helpers: a paired
// sensitivity assertion alone could pass while an intermediate ET law drifts.
fn baseline_eaj(cv_kg_m2: f64) -> f64 {
    (-0.5 * (cv_kg_m2 + 0.1)).exp()
}

fn baseline_pt_demand_m(forcing: &HillslopeDirectClimateDayForcing, lai: f64, salb: f64, cv: f64) -> (f64, f64, f64) {
    let eaj = baseline_eaj(cv);
    let albedo = if lai > 0.0 { 0.23 * (1.0 - eaj) + salb * eaj } else { salb };
    let tk = 0.5 * (forcing.tmax_c + forcing.tmin_c) + 273.0;
    let delta = (21.255 - 5304.0 / tk).exp() * 5304.0 / (tk * tk);
    let demand = 0.00128 * (forcing.rad_ly * (1.0 - albedo) / 58.3) * delta / (delta + 0.68);
    (eaj, albedo, demand)
}

fn baseline_svp_kpa(temperature_c: f64) -> f64 {
    0.6108 * ((17.27 * temperature_c) / (temperature_c + 237.3)).exp()
}

fn residue_mass_builder_day(
    residue_mass_kg_m2: f64,
    pmet: bool,
) -> (std::path::PathBuf, DirectPublicationDayInput) {
    let (temp_run_dir, mut frame, mut builder) = residue_custody_builder_fixture();
    // Deliberately wet PMET vector: both the pinned baseline and current
    // storage paths select etkr=1, isolating the residue attenuation seam.
    let layer = &mut frame.lanes[0].subsurface_layers[0];
    layer.theta_m = layer.field_capacity_theta * layer.depth_m;
    frame.lanes[0].water.soil_water_m = frame.lanes[0].raw_liquid_soil_water_m().expect("coherent wet fixture");
    *frame.lanes[0].plant_growth_state = openwepp_hillslope_orchestrator::DirectGrowthStateSurface {
        leaf_area_index: 0.1,
        canopy_cover_fraction: 0.6,
        root_depth_m: 0.1,
        ..openwepp_hillslope_orchestrator::DirectGrowthStateSurface::zero()
    };
    let authority = &mut builder.lane_authority[0].evapotranspiration;
    authority.leaf_area_index = 0.1;
    authority.canopy_cover_fraction = 0.6;
    authority.root_depth_m = 0.1;
    authority.priestley_taylor.salb = 0.20;
    if !pmet {
        authority.pmet = None;
    }
    *builder.residue_cover_state.borrow_mut() = vec![DirectProductionResidueCoverState {
        standing_residue_kg_m2: residue_mass_kg_m2,
        cropland_residue_ids: [1, 0, 0],
        cropland_ridge_kg_m2: [0.0; 3],
        cropland_rill_kg_m2: [0.0; 3],
        surface_residue_kg_m2: 0.0,
        root_residue_kg_m2: 0.0,
        interrill_ground_residue_kg_m2: 0.0,
        rill_ground_residue_kg_m2: 0.0,
        pending_surface_litter_kg_m2: 0.0,
        residue_depth_m: 0.0,
    }];
    let day = builder.build(&frame, 0, 0).expect("ET residue-mass builder day");
    (temp_run_dir, day)
}

#[test]
fn runner_builder_pt_residue_mass_matches_independent_baseline_oracle_and_growth_handoff() {
    let (low_dir, low) = residue_mass_builder_day(0.0, false);
    let (high_dir, high) = residue_mass_builder_day(2.0, false);
    let (oracle_dir, _oracle_frame, oracle_builder) = residue_custody_builder_fixture();
    let (_calendar, _year, forcing) = oracle_builder
        .climate_day_for_build(0)
        .expect("fixed PT fixture forcing");
    let low_et = low.evapotranspiration_compute_inputs.expect("PT low ET");
    let high_et = high.evapotranspiration_compute_inputs.expect("PT high ET");
    assert!(low_et.leaf_area_index > 0.0);
    assert_ne!(0.20_f64.to_bits(), 0.23_f64.to_bits());
    assert!(low_et.et_demand_m > 0.0);
    assert!((low_et.et_demand_m - high_et.et_demand_m).abs() > 1.0e-9);
    let (low_eaj, low_albedo, low_expected) = baseline_pt_demand_m(
        &forcing, low_et.leaf_area_index, 0.20, low_et.residue_mass_kg_m2,
    );
    let (high_eaj, high_albedo, high_expected) = baseline_pt_demand_m(
        &forcing, high_et.leaf_area_index, 0.20, high_et.residue_mass_kg_m2,
    );
    eprintln!(
        "PT fixed rad_ly={} tmax_c={} tmin_c={} lai={} salb=.20; low cv=0 finalcv={} eaj={} albedo={} expected_demand={} actual_demand={}; high cv=2 finalcv={} eaj={} albedo={} expected_demand={} actual_demand={}",
        forcing.rad_ly, forcing.tmax_c, forcing.tmin_c, low_et.leaf_area_index, low_et.residue_mass_kg_m2, low_eaj,
        low_albedo, low_expected, low_et.et_demand_m, high_et.residue_mass_kg_m2, high_eaj, high_albedo, high_expected, high_et.et_demand_m,
    );
    assert_residue_close(low_et.et_demand_m, low_expected, "PT low independent demand");
    assert_residue_close(high_et.et_demand_m, high_expected, "PT high independent demand");
    assert_residue_close(
        low.annual_growth_inputs.expect("PT low growth").et_demand_m,
        low_et.et_demand_m,
        "PT low growth demand",
    );
    assert_residue_close(
        high.annual_growth_inputs.expect("PT high growth").et_demand_m,
        high_et.et_demand_m,
        "PT high growth demand",
    );
    let _ = std::fs::remove_dir_all(low_dir);
    let _ = std::fs::remove_dir_all(high_dir);
    let _ = std::fs::remove_dir_all(oracle_dir);
}

#[test]
fn runner_builder_crop_et_seed_uses_saved_pre_growth_surface_not_post_growth_surface() {
    let (temp_run_dir, mut frame, mut builder) = residue_custody_builder_fixture();
    let pre_growth_surface = openwepp_hillslope_orchestrator::DirectGrowthStateSurface {
        leaf_area_index: 0.1,
        canopy_cover_fraction: 0.6,
        root_depth_m: 0.1,
        ..openwepp_hillslope_orchestrator::DirectGrowthStateSurface::zero()
    };
    *frame.lanes[0].plant_growth_state = pre_growth_surface;
    let authority = &mut builder.lane_authority[0];
    authority.evapotranspiration.pmet = None;
    authority.evapotranspiration.priestley_taylor.salb = 0.20;
    authority.growth.active = true;
    let crop = &mut authority.growth.slots[0].crops[0];
    // This is a synthetic in-memory day-one planting reset, not an edit to
    // the campaign fixture. It makes the active final growth surface differ
    // from the saved ET seed surface.
    crop.imngmt = 1;
    crop.jdplt = 1;
    crop.jdharv = 366;
    crop.jdstop = 366;
    *builder.residue_cover_state.borrow_mut() = vec![DirectProductionResidueCoverState {
        standing_residue_kg_m2: 1.0,
        cropland_residue_ids: [1, 0, 0],
        cropland_ridge_kg_m2: [0.0; 3],
        cropland_rill_kg_m2: [0.0; 3],
        surface_residue_kg_m2: 0.0,
        root_residue_kg_m2: 0.0,
        interrill_ground_residue_kg_m2: 0.0,
        rill_ground_residue_kg_m2: 0.0,
        pending_surface_litter_kg_m2: 0.0,
        residue_depth_m: 0.0,
    }];

    let day = builder.build(&frame, 0, 0).expect("active crop builder day");
    let et = day.evapotranspiration_compute_inputs.expect("crop ET seed");
    let annual = day.annual_growth_inputs.expect("active crop handoff");
    let perennial = day.perennial_growth_inputs.expect("perennial handoff");
    assert!(annual.active_context.is_active(), "synthetic crop must be active");
    assert_eq!(annual.state_before, pre_growth_surface);
    let post_growth_surface = annual
        .compute_annual_or_fallow()
        .expect("active growth state")
        .state_after;
    assert!((post_growth_surface.leaf_area_index - pre_growth_surface.leaf_area_index).abs() > 1.0e-12);

    let (_calendar, _year, forcing) = builder
        .climate_day_for_build(0)
        .expect("synthetic crop forcing");
    let (_eaj, _albedo, expected_pre_growth_seed) = baseline_pt_demand_m(
        &forcing,
        pre_growth_surface.leaf_area_index,
        0.20,
        et.residue_mass_kg_m2,
    );
    let (_eaj, _albedo, post_growth_alternative) = baseline_pt_demand_m(
        &forcing,
        post_growth_surface.leaf_area_index,
        0.20,
        et.residue_mass_kg_m2,
    );
    assert_residue_close(et.et_demand_m, expected_pre_growth_seed, "saved pre-growth ET seed");
    assert!((et.et_demand_m - post_growth_alternative).abs() > 1.0e-9);
    assert_residue_close(annual.et_demand_m, et.et_demand_m, "annual final ET handoff");
    assert_residue_close(perennial.et_demand_m, et.et_demand_m, "perennial final ET handoff");
    let _ = std::fs::remove_dir_all(temp_run_dir);
}

#[test]
fn runner_builder_pmet_residue_mass_matches_independent_baseline_oracle_and_growth_handoff() {
    let (low_dir, low) = residue_mass_builder_day(0.0, true);
    let (high_dir, high) = residue_mass_builder_day(2.0, true);
    let (oracle_dir, mut oracle_frame, oracle_builder) = residue_custody_builder_fixture();
    let oracle_layer = &mut oracle_frame.lanes[0].subsurface_layers[0];
    oracle_layer.theta_m = oracle_layer.field_capacity_theta * oracle_layer.depth_m;
    let (calendar, _year, forcing) = oracle_builder
        .climate_day_for_build(0)
        .expect("fixed PMET fixture forcing");
    let et_authority = &oracle_builder.lane_authority[0].evapotranspiration;
    let pmet_authority = et_authority.pmet.as_ref().expect("fixture PMET authority");
    let layer = &oracle_frame.lanes[0].subsurface_layers[0];
    let low_et = low.evapotranspiration_compute_inputs.expect("PMET low ET");
    let high_et = high.evapotranspiration_compute_inputs.expect("PMET high ET");
    let low_pmet = low_et.pmet.expect("PMET low components");
    let high_pmet = high_et.pmet.expect("PMET high components");
    assert!(low_pmet.soil_evaporation_m > low_et.residue_interception_m);
    assert!(low_pmet.soil_evaporation_m > 0.0);
    assert!((low_pmet.soil_evaporation_m - high_pmet.soil_evaporation_m).abs() > 1.0e-9);
    // Independent EVAPPM reconstruction.  The fixture has one 0.20-m layer,
    // so the authoritative 0.10-m evaporation zone takes one half of it.
    let tave = 0.5 * (forcing.tmax_c + forcing.tmin_c);
    let ed = baseline_svp_kpa(forcing.tdpt_c);
    let emaxt = baseline_svp_kpa(forcing.tmax_c);
    let ee = 0.5 * (emaxt + baseline_svp_kpa(forcing.tmin_c));
    let ra = forcing.rad_ly / 23.9;
    let radpot = pmet_authority.radpot_ly.unwrap_or_else(|| legacy_sunmap_horizontal_radpot_ly(
        oracle_builder.climate_request.direct_latitude_degrees(), f64::from(calendar.julian_day),
    ));
    let rso = radpot / 23.9;
    let rbo = (0.34 - 0.14 * ed.sqrt()) * 4.9e-9
        * f64::midpoint((forcing.tmax_c + 273.2).powi(4), (forcing.tmin_c + 273.2).powi(4))
        * (1.35 * (ra / rso) - 0.35);
    let rn = ra * 0.77 - rbo; // baseline PMET reference albedo, not PT salb.
    let fwv = forcing.vwind_m_s * 4.87 / (67.8_f64.mul_add(10.0, -5.42)).ln();
    let dlt = 4098.0 * baseline_svp_kpa(tave) / (tave + 237.3).powi(2);
    let pb = 101.3 * (1.0 - 0.0065 * oracle_builder.climate_request.direct_elevation_m() / 293.0).powf(5.26);
    let gma = 0.000_665 * pb;
    let etorc = (0.408 * dlt * rn + gma * (900.0 / (tave + 273.0)) * (ee - ed) * fwv)
        / (dlt + gma * (1.0 + 0.34 * fwv));
    let rhd = ed / emaxt * 100.0;
    let height_factor = (pmet_authority.canhgt / 3.0).powf(0.3);
    let kcbadj = pmet_authority.kcb + (0.04 * (fwv - 2.0) - 0.004 * (rhd - 45.0)) * height_factor;
    let etke = kcbadj * (-0.45 * low_et.leaf_area_index).exp();
    let evaporation_reduction = 1.0; // fixed wet vector; avoids claiming the unowned soil-term migration.
    let potes = etorc * etke * 0.001;
    for (label, et, pmet) in [("low", &low_et, low_pmet), ("high", &high_et, high_pmet)] {
        let eaj = baseline_eaj(et.residue_mass_kg_m2);
        let kcmax = 1.2 + (0.04 * (fwv - 2.0) - 0.004 * (rhd - 45.0)) * height_factor;
        let kecon = (etke * evaporation_reduction).min(eaj * kcmax);
        let expected_es = kecon * (potes - et.residue_interception_m) / etke + et.residue_interception_m;
        eprintln!("PMET {label}: rad_ly={} tmax_c={} tmin_c={} dewpoint_c={} wind_m_s={} elevation_m={} radpot_ly={} lai={} rootdepth_m={} canopyheight_m={} kcb={} canhgt={} layer_depth_m={} theta_m={} fc_fraction={} residual_fraction={} cv={} finalcv={} eaj={} reference_albedo=.23 etorc={} etke={} etkr={} kcmax={} resint={} kecon={} expected_es={} actual_es={} actual_demand={}", forcing.rad_ly, forcing.tmax_c, forcing.tmin_c, forcing.tdpt_c, forcing.vwind_m_s, oracle_builder.climate_request.direct_elevation_m(), radpot, et.leaf_area_index, et.root_depth_m, et.canopy_height_m, pmet_authority.kcb, pmet_authority.canhgt, layer.depth_m, layer.theta_m, layer.field_capacity_theta, layer.residual_theta, et.residue_mass_kg_m2, et.residue_mass_kg_m2, eaj, etorc, etke, evaporation_reduction, kcmax, et.residue_interception_m, kecon, expected_es, pmet.soil_evaporation_m, et.et_demand_m);
        assert!(eaj * kcmax < etke * evaporation_reduction, "{label} fixture must select eaj kcmax branch");
        assert!(potes > et.residue_interception_m && etke > 0.0);
        assert_residue_close(pmet.soil_evaporation_m, expected_es, &format!("PMET {label} independent ES"));
    }
    assert_residue_close(
        low.annual_growth_inputs.expect("PMET low growth").et_demand_m,
        low_et.et_demand_m,
        "PMET low growth demand",
    );
    assert_residue_close(
        high.annual_growth_inputs.expect("PMET high growth").et_demand_m,
        high_et.et_demand_m,
        "PMET high growth demand",
    );
    let _ = std::fs::remove_dir_all(low_dir);
    let _ = std::fs::remove_dir_all(high_dir);
    let _ = std::fs::remove_dir_all(oracle_dir);
}

#[test]
fn runner_et_consumers_reject_nonfinite_or_negative_residue_before_pt_or_pmet_demand() {
    for pmet in [false, true] {
        let (temp_run_dir, frame, mut builder) = residue_custody_builder_fixture();
        let (day, _year, forcing) = builder
            .climate_day_for_build(0)
            .expect("fixture forcing");
        let authority = &mut builder.lane_authority[0].evapotranspiration;
        if !pmet {
            authority.pmet = None;
        }
        let surface = openwepp_hillslope_orchestrator::DirectGrowthStateSurface {
            leaf_area_index: 2.0,
            canopy_cover_fraction: 0.6,
            root_depth_m: 0.1,
            ..openwepp_hillslope_orchestrator::DirectGrowthStateSurface::zero()
        };
        for invalid_cv in [f64::NAN, -1.0] {
            let error = authority
                .inputs_with_growth_surface(
                    &day,
                    &forcing,
                    None,
                    &frame.lanes[0].subsurface_layers,
                    builder.climate_request,
                    surface,
                    invalid_cv,
                    0,
                    0,
                )
                .expect_err("raw invalid residue must fail before ET branch demand");
            assert!(
                error.to_string().contains("current-day residue snapshot mass"),
                "pmet={pmet}: {error}"
            );
        }
        let error = authority
            .inputs_with_growth_surface(
                &day, &forcing, None, &frame.lanes[0].subsurface_layers,
                builder.climate_request, surface, 0.0, 0, 1,
            )
            .expect_err("stale snapshot must fail before ET branch demand");
        assert!(error.to_string().contains("stale for ET execution day"), "pmet={pmet}: {error}");
        let _ = std::fs::remove_dir_all(temp_run_dir);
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

#[test]
fn runner_growth_preview_is_state_only_until_final_et_demand_binding() {
    let (temp_run_dir, frame, builder) = residue_custody_builder_fixture();
    let (day, simulation_year, forcing) = builder.climate_day_for_build(0).expect("fixture day");
    let authority = builder.lane_authority(0).expect("lane authority");
    let growth = builder
        .growth_state_for_build(authority, &day, simulation_year, 0, &forcing, &frame.lanes[0])
        .expect("state-only preview inputs");
    let preview = direct_production_growth_state_for_publication(
        &growth.annual_growth_inputs,
        &growth.perennial_growth_inputs,
        growth.growth_state_before,
    )
    .expect("state-only growth preview");
    assert_eq!(preview, growth.growth_state_for_publication);
    let bound = growth.annual_growth_inputs.bind_et_demand(0.003).expect("final demand binding");
    assert_eq!(bound.et_demand_m.to_bits(), 0.003_f64.to_bits());
    assert!(growth.annual_growth_inputs.bind_et_demand(-0.001).is_err());
    let _ = std::fs::remove_dir_all(temp_run_dir);
}
