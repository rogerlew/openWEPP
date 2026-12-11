//! Behavior controls for the detached EXP-005 elementary solver.
use super::*;

fn fixture() -> (GeometryInput, ForcingInput, [f64; 5]) {
    let value: serde_json::Value =
        serde_json::from_str(include_str!("../../inputs/focused-crossings.json")).unwrap();
    let support = &value["cases"][0]["support"];
    (
        serde_json::from_value(support["geometry"].clone()).unwrap(),
        serde_json::from_value(support["forcing"].clone()).unwrap(),
        serde_json::from_value(support["z0"].clone()).unwrap(),
    )
}
fn old_case(id: &str, h: f64) -> (GeometryInput, ForcingInput, [f64; 5]) {
    let v: serde_json::Value = serde_json::from_str(include_str!(
        "../../../20261209-native-ground-radau-optimization-001/inputs/cases.json"
    ))
    .unwrap();
    let row = v["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["case_id"] == id)
        .unwrap();
    let mut f: ForcingInput = serde_json::from_value(row["forcing"].clone()).unwrap();
    f.duration_s = h;
    (
        serde_json::from_value(row["geometry"].clone()).unwrap(),
        f,
        serde_json::from_value(row["z0"].clone()).unwrap(),
    )
}
fn solve(
    g: &GeometryInput,
    f: &ForcingInput,
    z0: [f64; 5],
    cache: &mut ElementaryCache,
) -> Result<ElementaryOutput, AttemptedElementaryFailure> {
    solve_elementary(
        ElementaryInput {
            geometry: g,
            forcing: f,
            z0,
            h_s: f.duration_s,
            geometry_identity: 91,
            forcing_identity: 92,
            regime_identity: 93,
            history: None,
        },
        cache,
    )
}

#[test]
fn serde_geometry_binding_covers_every_scalar_and_array_operand_at_one_ulp() {
    let (g, _, _) = old_case("warm_1800", 10.0);
    let serialized = serde_json::to_value(&g).expect("geometry must serialize");
    let object = serialized.as_object().expect("geometry is a serde object");
    let mut keys: Vec<_> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "area_m2",
            "litter_depth_m",
            "litter_dry_density_kg_m3",
            "litter_dry_specific_heat_j_kg_k",
            "soil_clapp_hornberger_b",
            "soil_dry_conductivity_w_m_k",
            "soil_layer_depths_m",
            "soil_porosity",
            "soil_saturated_suction_m",
            "soil_solid_conductivity_w_m_k",
            "soil_solid_volumetric_heat_capacity_j_m3_k",
            "soil_total_water_kg_m2",
        ]
    );
    assert_eq!(
        object["soil_layer_depths_m"].as_array().map(Vec::len),
        Some(3)
    );
    assert_eq!(
        object["soil_total_water_kg_m2"].as_array().map(Vec::len),
        Some(3)
    );
    let baseline = GeometryBinding::from(&g);
    let mut variants = Vec::new();
    for index in 0..10 {
        let mut changed = g.clone();
        match index {
            0 => changed.area_m2 = changed.area_m2.next_up(),
            1 => changed.litter_depth_m = changed.litter_depth_m.next_up(),
            2 => changed.litter_dry_density_kg_m3 = changed.litter_dry_density_kg_m3.next_up(),
            3 => {
                changed.litter_dry_specific_heat_j_kg_k =
                    changed.litter_dry_specific_heat_j_kg_k.next_up()
            }
            4 => changed.soil_porosity = changed.soil_porosity.next_up(),
            5 => {
                changed.soil_solid_volumetric_heat_capacity_j_m3_k =
                    changed.soil_solid_volumetric_heat_capacity_j_m3_k.next_up()
            }
            6 => changed.soil_saturated_suction_m = changed.soil_saturated_suction_m.next_up(),
            7 => changed.soil_clapp_hornberger_b = changed.soil_clapp_hornberger_b.next_up(),
            8 => {
                changed.soil_solid_conductivity_w_m_k =
                    changed.soil_solid_conductivity_w_m_k.next_up()
            }
            9 => {
                changed.soil_dry_conductivity_w_m_k = changed.soil_dry_conductivity_w_m_k.next_up()
            }
            _ => unreachable!(),
        }
        variants.push(changed);
    }
    for index in 0..3 {
        let mut depth = g.clone();
        depth.soil_layer_depths_m[index] = depth.soil_layer_depths_m[index].next_up();
        variants.push(depth);
        let mut water = g.clone();
        water.soil_total_water_kg_m2[index] = water.soil_total_water_kg_m2[index].next_up();
        variants.push(water);
    }
    assert_eq!(variants.len(), 16);
    for changed in variants {
        assert_ne!(GeometryBinding::from(&changed), baseline);
    }
}

#[test]
fn serde_forcing_binding_covers_every_scalar_string_option_bool_and_u64() {
    let (_, f, _) = old_case("warm_1800", 10.0);
    let serialized = serde_json::to_value(&f).expect("forcing must serialize");
    let object = serialized.as_object().expect("forcing is a serde object");
    let mut keys: Vec<_> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "area_id",
            "canopy_provider_id",
            "displacement_m",
            "duration_s",
            "emissivity",
            "ground_roughness_m",
            "ground_snow_kg_m2",
            "interval_id",
            "lw_down_w_m2",
            "momentum_roughness_m",
            "neutral",
            "nir_albedo",
            "pai",
            "pressure_pa",
            "provider_id",
            "rain_kg_m2_s",
            "reference_height_m",
            "specific_humidity_kg_kg",
            "start_s",
            "sw_diffuse_nir_w_m2",
            "sw_diffuse_vis_w_m2",
            "sw_direct_nir_w_m2",
            "sw_direct_vis_w_m2",
            "temperature_k",
            "vis_albedo",
            "wind_m_s",
        ]
    );
    let baseline = ForcingBinding::from(&f);
    let mut variants = Vec::new();
    for index in 0..21 {
        let mut changed = f.clone();
        match index {
            0 => changed.start_s = changed.start_s.next_up(),
            1 => changed.duration_s = changed.duration_s.next_up(),
            2 => changed.temperature_k = changed.temperature_k.next_up(),
            3 => changed.specific_humidity_kg_kg = changed.specific_humidity_kg_kg.next_up(),
            4 => changed.sw_direct_vis_w_m2 = changed.sw_direct_vis_w_m2.next_up(),
            5 => changed.sw_diffuse_vis_w_m2 = changed.sw_diffuse_vis_w_m2.next_up(),
            6 => changed.sw_direct_nir_w_m2 = changed.sw_direct_nir_w_m2.next_up(),
            7 => changed.sw_diffuse_nir_w_m2 = changed.sw_diffuse_nir_w_m2.next_up(),
            8 => changed.lw_down_w_m2 = changed.lw_down_w_m2.next_up(),
            9 => changed.pressure_pa = changed.pressure_pa.next_up(),
            10 => changed.wind_m_s = changed.wind_m_s.next_up(),
            11 => changed.reference_height_m = changed.reference_height_m.next_up(),
            12 => changed.displacement_m = changed.displacement_m.next_up(),
            13 => changed.momentum_roughness_m = changed.momentum_roughness_m.next_up(),
            14 => changed.ground_roughness_m = changed.ground_roughness_m.next_up(),
            15 => changed.pai = changed.pai.next_up(),
            16 => changed.vis_albedo = changed.vis_albedo.next_up(),
            17 => changed.nir_albedo = changed.nir_albedo.next_up(),
            18 => changed.emissivity = changed.emissivity.next_up(),
            19 => changed.rain_kg_m2_s = changed.rain_kg_m2_s.next_up(),
            20 => changed.ground_snow_kg_m2 = changed.ground_snow_kg_m2.next_up(),
            _ => unreachable!(),
        }
        variants.push(changed);
    }
    for mutate in [
        |x: &mut ForcingInput| x.provider_id.push('_'),
        |x: &mut ForcingInput| x.canopy_provider_id = Some("other-canopy".into()),
        |x: &mut ForcingInput| x.area_id.push('_'),
        |x: &mut ForcingInput| x.interval_id = x.interval_id.saturating_add(1),
        |x: &mut ForcingInput| x.neutral = !x.neutral,
    ] {
        let mut changed = f.clone();
        mutate(&mut changed);
        variants.push(changed);
    }
    assert_eq!(variants.len(), 26);
    for changed in variants {
        assert_ne!(ForcingBinding::from(&changed), baseline);
    }
}

#[test]
fn failed_first_factor_build_charges_build_without_solve_or_cache() {
    let (g, f, z0) = old_case("warm_1800", 10.0);
    let mut cache = ElementaryCache::default();
    force_first_factor_build_zero(true);
    let failed = solve(&g, &f, z0, &mut cache).expect_err("zero factor matrix must fail");
    assert!(matches!(
        failed.error,
        ElementaryFailure::Primitive {
            error: native_ground_radau_proof::RadauProofError::BlockPivotFailure { .. }
        }
    ));
    assert_eq!(failed.work.matrix_builds, 1);
    assert_eq!(failed.work.linear_solves, 0);
    assert!(cache.factor.is_none() && cache.identity.is_none());
}

#[test]
fn cache_lifetime_is_exactly_four_accepted_macro_supports() {
    let (g, f, z0) = old_case("warm_1800", 1.0);
    let mut cache = ElementaryCache::default();
    let seed = solve(&g, &f, z0, &mut cache).expect("cache seed succeeds");
    assert!(seed.cache_reusable && cache.factor.is_some());
    for accepted_macro_support in 1..=4 {
        cache.record_accepted();
        if accepted_macro_support < 4 {
            assert!(
                cache.factor.is_some(),
                "cache expires only after support four"
            );
        }
    }
    assert!(cache.factor.is_none());
    let rebuilt = solve(&g, &f, z0, &mut cache).expect("post-expiry rebuild succeeds");
    assert_eq!(rebuilt.work.inherited_factor_uses, 0);
    assert!(rebuilt.work.matrix_builds >= 1);
}

fn litter_enthalpy(mass: f64, temperature_k: f64) -> f64 {
    let dry_capacity = 0.02 * 100.0 * 1500.0;
    mass * 333_600.0 + (dry_capacity + 4218.0 * mass) * (temperature_k - 273.15)
}

fn assert_actual_stage_signature_cache_policy(
    g: &GeometryInput,
    f: &ForcingInput,
    cached_z0: [f64; 5],
    changed_z0: [f64; 5],
) -> bool {
    let mut cache = ElementaryCache::default();
    let first = solve(g, f, cached_z0, &mut cache).expect("cache seed must converge");
    assert!(first.cache_reusable && cache.factor.is_some());
    cache.record_accepted();
    let changed = solve(g, f, changed_z0, &mut cache)
        .expect("selected-side regime control must reach an actual elementary solve");
    let lookup = changed
        .first_cache_lookup
        .expect("changed solve must reach a factor-cache lookup");
    let cached = lookup
        .cached
        .expect("accepted seed must publish cache lookup signatures");
    let changed_signature = lookup.predicted != cached;
    if changed_signature {
        assert_eq!(changed.work.inherited_factor_uses, 0);
        assert!(changed.work.matrix_builds >= 1);
    } else {
        assert!(changed.work.inherited_factor_uses >= 1);
    }
    changed_signature
}

#[test]
fn actual_interior_regime_changes_never_inherit_a_cached_factor() {
    let (g, f, liquid) = old_case("warm_1800", 1.0);
    let mut changed_signatures = 0;
    // All three wet litter branches plus the distinct zero-mass cold/warm sides.
    for z0 in [
        [0.6, -1000.0, 281.0, 282.0, 283.0],
        [0.6, 100.0, 281.0, 282.0, 283.0],
        [0.0, -100.0, 281.0, 282.0, 283.0],
        [0.0, 100.0, 281.0, 282.0, 283.0],
    ] {
        changed_signatures += usize::from(assert_actual_stage_signature_cache_policy(
            &g, &f, liquid, z0,
        ));
    }
    // Soil thermal signatures straddle the Tf interior instead of only testing
    // an endpoint crossing fixture.
    for temperature_k in [270.0, 273.14, 274.0] {
        let mut z0 = liquid;
        z0[2] = temperature_k;
        changed_signatures += usize::from(assert_actual_stage_signature_cache_policy(
            &g, &f, liquid, z0,
        ));
    }
    // Vapor direction/mode has a separate branch signature.  Alter forcing
    // only while creating the cache would merely test the forcing binding, so
    // these retain forcing and change the actual litter temperature state.
    let mut vapor_forcing = f.clone();
    vapor_forcing.specific_humidity_kg_kg = 0.005;
    let cached = [0.6, litter_enthalpy(0.6, 285.0), 281.0, 282.0, 283.0];
    for litter_temperature_k in [275.0, 285.0, 310.0] {
        let changed = [
            0.6,
            litter_enthalpy(0.6, litter_temperature_k),
            281.0,
            282.0,
            283.0,
        ];
        changed_signatures += usize::from(assert_actual_stage_signature_cache_policy(
            &g,
            &vapor_forcing,
            cached,
            changed,
        ));
    }
    assert!(
        changed_signatures > 0,
        "controls must exercise a changed stage signature"
    );
    let mut warm_changed_coordinate = liquid;
    warm_changed_coordinate[2] = 274.0;
    assert!(
        !assert_actual_stage_signature_cache_policy(&g, &f, liquid, warm_changed_coordinate),
        "changed warm coordinate retains an equal lookup signature and inherited reuse"
    );
}

#[test]
fn near_capacity_cold_litter_predictor_uses_a_real_domain_backoff() {
    let (g, base_f, _) = old_case("warm_1800", 10.0);
    // 1000*dz*phi is the litter capacity here: dz=0.02 m and phi=0.12.
    // Keep the soil cold while the litter starts just above its liquid onset;
    // this makes the predictor, rather than setup validation, encounter the
    // near-capacity domain boundary.
    let capacity = 1000.0 * g.litter_depth_m * 0.12;
    assert_eq!(capacity, 120.0 * g.litter_depth_m);
    let mut observed = 0;
    for mass_fraction in [0.95, 0.99, 0.999] {
        for onset_offset_k in [1e-5, 1e-4] {
            for h_s in [10.0, 60.0, 300.0, 900.0, 1800.0] {
                let mut f = base_f.clone();
                f.duration_s = h_s;
                let mass = mass_fraction * capacity;
                let z0 = [
                    mass,
                    litter_enthalpy(mass, 273.15 + onset_offset_k),
                    260.0,
                    260.0,
                    260.0,
                ];
                let mut cache = ElementaryCache::default();
                let attempt = solve(&g, &f, z0, &mut cache);
                let work = match attempt {
                    Ok(output) => output.work,
                    Err(failure) => {
                        assert!(matches!(
                            failure.error,
                            ElementaryFailure::NonlinearSupportFailure
                        ));
                        failure.work
                    }
                };
                assert!(
                    work.stage_evaluations >= 3,
                    "must reach predictor/stages at h={h_s}"
                );
                observed += u16::from(work.predictor_domain_backoffs);
            }
        }
    }
    assert!(
        observed > 0,
        "near-capacity cases must exercise predictor backoff"
    );
}

#[test]
fn finite_soil_saturation_prediction_backs_off_through_the_canonical_primitive() {
    let (mut g, mut f, _) = old_case("warm_1800", 1.0);
    for (water, depth) in g
        .soil_total_water_kg_m2
        .iter_mut()
        .zip(g.soil_layer_depths_m)
    {
        *water = 0.999 * 1000.0 * depth * g.soil_porosity;
    }
    f.temperature_k = 260.0;
    let z0 = [0.6, -1_000.0, 274.0, 274.0, 274.0];
    let history = PredictorHistory {
        previous_zdot: [0.0, 0.0, 10.0, 10.0, 10.0],
        previous_h_s: 1.0,
        allow_difference: true,
    };
    let prepared_g = PreparedGeometry::new(g.clone()).expect("finite geometry prepares");
    let prepared_f = PreparedForcing::new(f.clone()).expect("finite forcing prepares");
    let initial = ForwardStage::evaluate(&prepared_g, &prepared_f, StageCoordinate { values: z0 })
        .expect("warm initial state is valid");
    let current = zdot(&initial).expect("initial derivative is finite");
    let raw: [[f64; 5]; 2] = std::array::from_fn(|s| {
        let c = [1.0 / 3.0, 1.0][s];
        std::array::from_fn(|j| {
            z0[j]
                + c * f.duration_s * current[j]
                + (c * f.duration_s).powi(2) * (current[j] - history.previous_zdot[j])
                    / (2.0 * history.previous_h_s)
        })
    });
    let predicted = [
        ForwardStage::evaluate(&prepared_g, &prepared_f, StageCoordinate { values: raw[0] }),
        ForwardStage::evaluate(&prepared_g, &prepared_f, StageCoordinate { values: raw[1] }),
    ];
    assert!(predicted.iter().any(|result| matches!(
        result,
        Err(native_ground_radau_proof::RadauProofError::InvalidInput {
            field: "soil_saturation"
        })
    )));
    let mut cache = ElementaryCache::default();
    let outcome = solve_elementary(
        ElementaryInput {
            geometry: &g,
            forcing: &f,
            z0,
            h_s: 1.0,
            geometry_identity: 91,
            forcing_identity: 92,
            regime_identity: 93,
            history: Some(history),
        },
        &mut cache,
    );
    let work = match outcome {
        Ok(output) => output.work,
        Err(failure) => {
            assert!(matches!(
                failure.error,
                ElementaryFailure::NonlinearSupportFailure
            ));
            failure.work
        }
    };
    assert!(work.predictor_domain_backoffs > 0);
    assert!(work.stage_evaluations > 1);
}

#[test]
fn fixed13_development_crossing_keeps_attempted_work_bounded() {
    let (g, f, z0) = fixture();
    let mut cache = ElementaryCache::default();
    let result = solve(&g, &f, z0, &mut cache);
    match result {
        Ok(out) => {
            assert!(out.work.correction_attempts <= MAX_CORRECTIONS);
            assert!(out.work.damping_trials <= MAX_CORRECTIONS * MAX_DAMPING);
            assert!(out.work.matrix_builds <= 2);
            assert_eq!(out.work.linear_solves, out.work.correction_attempts);
        }
        Err(err) => {
            assert!(err.work.correction_attempts <= MAX_CORRECTIONS);
            assert!(err.work.matrix_builds <= 2);
            assert!(cache.factor.is_none());
        }
    }
}

#[test]
fn exact_geometry_operand_mutation_never_reuses_fixed13_factor() {
    let (mut g, f, z0) = old_case("warm_1800", 10.0);
    let mut cache = ElementaryCache::default();
    let first = solve(&g, &f, z0, &mut cache).expect("measured warm10 control succeeds");
    assert_eq!(first.work.matrix_builds, 1);
    assert!(cache.factor.is_some());
    cache.record_accepted();
    let inherited = solve(&g, &f, z0, &mut cache).expect("warm10 inherited solve succeeds");
    assert_eq!(inherited.work.matrix_builds, 0);
    assert!(inherited.work.matrix_reuses >= 1);
    cache.record_accepted();
    g.soil_layer_depths_m[0] = g.soil_layer_depths_m[0].next_up();
    let second = solve(&g, &f, z0, &mut cache).expect("one-ULP geometry control succeeds");
    // Local modified-Newton reuse is allowed; changed operands must still
    // force a fresh initial factorization instead of inherited reuse.
    assert_eq!(second.work.inherited_factor_uses, 0);
    assert!(second.work.matrix_builds >= 1);
}

#[test]
fn measured_multi_correction_and_refresh_controls() {
    let (g, f, z0) = old_case("warm_1800", 10.0);
    let mut c = ElementaryCache::default();
    let warm = solve(&g, &f, z0, &mut c).expect("warm10");
    assert!(warm.work.correction_attempts >= 3 && warm.work.matrix_builds == 1);
    let (g, f, z0) = old_case("frozen_1800", 60.0);
    let mut c = ElementaryCache::default();
    let frozen = solve(&g, &f, z0, &mut c).expect("frozen60");
    assert!(frozen.work.correction_attempts >= 3 && frozen.work.matrix_builds == 1);
    let (g, f, z0) = old_case("soil_freezing_conductivity_crossing", 60.0);
    let mut c = ElementaryCache::default();
    let soil = solve(&g, &f, z0, &mut c).expect("soil Tf60");
    assert_eq!(soil.work.matrix_builds, 2);
}

#[test]
fn final_branch_identity_can_make_success_uncacheable() {
    let (g, f, z0) = old_case("litter_phase_crossing", 1800.0);
    let mut c = ElementaryCache::default();
    let out = solve(&g, &f, z0, &mut c).expect("measured litter1800 success");
    assert!(!out.cache_reusable && c.factor.is_none());
}

#[test]
fn diagnostic_old_case_work_grid() {
    let controls: serde_json::Value = serde_json::from_str(include_str!(
        "../../../20261209-native-ground-radau-optimization-001/inputs/cases.json"
    ))
    .unwrap();
    for row in controls["cases"].as_array().unwrap() {
        let case = row["case_id"].as_str().unwrap();
        if ![
            "warm_1800",
            "frozen_1800",
            "mixed_1800",
            "litter_phase_crossing",
            "soil_freezing_conductivity_crossing",
        ]
        .contains(&case)
        {
            continue;
        }
        let g: GeometryInput = serde_json::from_value(row["geometry"].clone()).unwrap();
        let z0: [f64; 5] = serde_json::from_value(row["z0"].clone()).unwrap();
        let base: ForcingInput = serde_json::from_value(row["forcing"].clone()).unwrap();
        for requested in [1.0_f64, 10.0, 60.0, 300.0, 900.0, 1800.0] {
            let mut f = base.clone();
            f.duration_s = requested.min(base.duration_s);
            let mut cache = ElementaryCache::default();
            match solve(&g, &f, z0, &mut cache) {
                Ok(first) => {
                    let w = first.work;
                    let valid = first.cache_reusable;
                    cache.record_accepted();
                    match solve(&g, &f, z0, &mut cache) {
                        Ok(second) => eprintln!(
                            "GRID {case} h={} OK c={} b={} r={} cache={} repeat(c,b,r)=({},{},{})",
                            f.duration_s,
                            w.correction_attempts,
                            w.matrix_builds,
                            w.matrix_reuses,
                            valid,
                            second.work.correction_attempts,
                            second.work.matrix_builds,
                            second.work.matrix_reuses
                        ),
                        Err(err) => eprintln!(
                            "GRID {case} h={} FIRST_OK {:?} REPEAT_ERR {:?} {:?}",
                            f.duration_s, w, err.error, err.work
                        ),
                    }
                }
                Err(err) => eprintln!(
                    "GRID {case} h={} ERR {:?} {:?} cache={}",
                    f.duration_s,
                    err.error,
                    err.work,
                    cache.factor.is_some()
                ),
            }
        }
    }
}
