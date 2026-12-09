use openwepp_hillslope_orchestrator::{
    FrozenHydraulicFineLayer, FrozenHydraulicKfactorSelector, FrozenHydraulicLayerInput,
    Wb11HydrologyKernelGuardError, compute_frozen_layer_conductivities,
};
use openwepp_sim_contract::status::BoundaryClass;

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs()
            <= actual.abs().max(expected.abs()) * 1.0e-12 + f64::EPSILON * 8.0,
        "actual={actual} expected={expected}"
    );
}

fn assert_relative_close(actual: f64, expected: f64) {
    assert!(
        ((actual / expected) - 1.0).abs() <= 1.0e-12,
        "actual={actual} expected={expected}"
    );
}

fn assert_domain_guard(
    error: Wb11HydrologyKernelGuardError,
    expected_symbol: &str,
    expected_value: f64,
) {
    assert_eq!(error.boundary_class(), BoundaryClass::DomainViolation);
    match error {
        Wb11HydrologyKernelGuardError::StateSymbolOutOfRange { symbol, value, .. } => {
            assert_eq!(symbol.to_string(), expected_symbol);
            assert_close(value, expected_value);
        }
        other => panic!("expected range guard for {expected_symbol}, got {other:?}"),
    }
}

fn assert_nonfinite_guard(error: Wb11HydrologyKernelGuardError, expected_symbol: &str) {
    assert_eq!(error.boundary_class(), BoundaryClass::NonFinite);
    match error {
        Wb11HydrologyKernelGuardError::NonFiniteStateSymbol { symbol, value, .. } => {
            assert_eq!(symbol.to_string(), expected_symbol);
            assert!(!value.is_finite());
        }
        other => panic!("expected non-finite guard for {expected_symbol}, got {other:?}"),
    }
}

fn assert_missing_guard(error: Wb11HydrologyKernelGuardError, expected_symbol: &str) {
    assert_eq!(error.boundary_class(), BoundaryClass::MissingRequiredInput);
    match error {
        Wb11HydrologyKernelGuardError::MissingRequiredStateSymbol { symbol, .. } => {
            assert_eq!(symbol.to_string(), expected_symbol);
        }
        other => panic!("expected missing-state guard for {expected_symbol}, got {other:?}"),
    }
}

#[test]
fn frsoil_keeps_the_baseline_unclamped_counterexample() {
    let output = compute_frozen_layer_conductivities(FrozenHydraulicLayerInput {
        layer_index: 1,
        frozen_bottom_layer_index: 1,
        sand_fraction: 0.4,
        clay_fraction: 0.2,
        orgmat_fraction: 0.02,
        thickness_m: 0.05,
        unfrozen_ssc_m_s: 1.0e-3 / 3_600.0,
        kfactor_selector: FrozenHydraulicKfactorSelector::Crop {
            stem_diameter_m: 0.01,
            perennial_root_mass_max: 1.0,
            kfactor1: 0.1,
            kfactor2: 0.5,
            kfactor3: 0.9,
        },
        fine_layers: vec![FrozenHydraulicFineLayer {
            fine_index: 1,
            fgfrst: 1.0,
            slfsd_m: 0.05,
            slsic_m: 0.0011,
            slsw_theta: 0.2,
            sltime_s: 0.0,
        }],
    })
    .expect("admitted baseline vector");

    assert_close(output.ssc_m_s * 3_600_000.0, 3.690_212_401_905_867_5);
    assert_close(output.sscv_m_s * 3_600_000.0, 3.690_212_401_905_867_5);
}

#[test]
fn frsoil_preserves_zero_unfrozen_heave_and_selector_precedence() {
    let input = |selector| FrozenHydraulicLayerInput {
        layer_index: 1,
        frozen_bottom_layer_index: 1,
        sand_fraction: 0.4,
        clay_fraction: 0.2,
        orgmat_fraction: 0.02,
        thickness_m: 0.05,
        unfrozen_ssc_m_s: 1.0e-6,
        kfactor_selector: selector,
        fine_layers: vec![FrozenHydraulicFineLayer {
            fine_index: 1,
            fgfrst: 1.0,
            slfsd_m: 0.05,
            slsic_m: 0.03,
            slsw_theta: 0.2,
            sltime_s: 0.0,
        }],
    };
    let crop = compute_frozen_layer_conductivities(input(FrozenHydraulicKfactorSelector::Crop {
        stem_diameter_m: 0.11,
        perennial_root_mass_max: 2.0,
        kfactor1: 0.1,
        kfactor2: 0.2,
        kfactor3: 0.3,
    }))
    .expect("heave branch selects tree crop slot");
    assert_close(crop.ssc_m_s, 0.3e-6);
    let range = compute_frozen_layer_conductivities(input(FrozenHydraulicKfactorSelector::Range {
        grass_height_m: 0.1,
        shrub_height_m: 0.0,
        tree_height_m: 4.0,
        kfactor1: 0.1,
        kfactor2: 0.2,
        kfactor3: 0.3,
    }))
    .expect("grass precedes tree in baseline selector");
    assert_close(range.sscv_m_s, 0.2e-6);
}

#[test]
fn frsoil_rejects_missing_fine_state_and_invalid_layer_domain() {
    let base = FrozenHydraulicLayerInput {
        layer_index: 1,
        frozen_bottom_layer_index: 1,
        sand_fraction: 0.4,
        clay_fraction: 0.2,
        orgmat_fraction: 0.02,
        thickness_m: 0.05,
        unfrozen_ssc_m_s: 1.0e-6,
        kfactor_selector: FrozenHydraulicKfactorSelector::Crop {
            stem_diameter_m: 0.0,
            perennial_root_mass_max: 0.0,
            kfactor1: 0.5,
            kfactor2: 0.5,
            kfactor3: 0.5,
        },
        fine_layers: vec![],
    };
    assert_missing_guard(
        compute_frozen_layer_conductivities(base).unwrap_err(),
        "frsoil.fine_layers",
    );
}

#[test]
fn frsoil_boundary_and_typed_domain_vectors() {
    let valid = || FrozenHydraulicLayerInput {
        layer_index: 1,
        frozen_bottom_layer_index: 1,
        sand_fraction: 0.4,
        clay_fraction: 0.2,
        orgmat_fraction: 0.02,
        thickness_m: 0.05,
        unfrozen_ssc_m_s: 1.0e-6,
        kfactor_selector: FrozenHydraulicKfactorSelector::Range {
            grass_height_m: 0.0,
            shrub_height_m: 0.0,
            tree_height_m: 1.0,
            kfactor1: 0.1,
            kfactor2: 0.2,
            kfactor3: 0.3,
        },
        fine_layers: vec![FrozenHydraulicFineLayer {
            fine_index: 1,
            fgfrst: 1.0,
            slfsd_m: 0.05,
            slsic_m: 0.001,
            slsw_theta: 0.2,
            sltime_s: 0.0,
        }],
    };
    // The source threshold is strict: exactly .001 is unfrozen; just above is frozen.
    let at = compute_frozen_layer_conductivities(valid()).expect("ice threshold equality admitted");
    assert_close(at.ssc_m_s, 1.0e-6);
    let mut above = valid();
    above.fine_layers[0].slsic_m = 0.001_000_000_1;
    assert!(compute_frozen_layer_conductivities(above).is_ok());
    let mut deeper = valid();
    deeper.frozen_bottom_layer_index = 0;
    let identity = compute_frozen_layer_conductivities(deeper).expect("deeper layer identity");
    assert_close(identity.ssc_m_s, 1.0e-6);
    let mut bad_texture = valid();
    bad_texture.orgmat_fraction = 0.100_000_1;
    assert_domain_guard(
        compute_frozen_layer_conductivities(bad_texture).unwrap_err(),
        "frsoil.orgmat_fraction",
        0.100_000_1,
    );
    let mut bad_order = valid();
    bad_order.fine_layers[0].fine_index = 2;
    assert_domain_guard(
        compute_frozen_layer_conductivities(bad_order).unwrap_err(),
        "frsoil.fine_index",
        2.0,
    );
    let mut bad_fine = valid();
    bad_fine.fine_layers[0].slsw_theta = f64::NAN;
    assert_nonfinite_guard(
        compute_frozen_layer_conductivities(bad_fine).unwrap_err(),
        "frsoil.slsw_theta",
    );
    let mut bad_geometry = valid();
    bad_geometry.thickness_m = 0.0;
    assert_domain_guard(
        compute_frozen_layer_conductivities(bad_geometry).unwrap_err(),
        "frsoil.dg_m",
        0.0,
    );
}

#[test]
fn frsoil_harmonic_denominator_omits_exact_epsilon_terms() {
    let input = FrozenHydraulicLayerInput {
        layer_index: 1,
        frozen_bottom_layer_index: 1,
        sand_fraction: 0.4,
        clay_fraction: 0.2,
        orgmat_fraction: 0.02,
        thickness_m: 0.1,
        unfrozen_ssc_m_s: 1.0e-6,
        kfactor_selector: FrozenHydraulicKfactorSelector::Crop {
            stem_diameter_m: 0.0,
            perennial_root_mass_max: 0.0,
            kfactor1: 1.0e-6,
            kfactor2: 1.0e-6,
            kfactor3: 1.0e-6,
        },
        fine_layers: vec![
            FrozenHydraulicFineLayer {
                fine_index: 1,
                fgfrst: 1.0,
                slfsd_m: 0.05,
                slsic_m: 0.05,
                slsw_theta: 0.2,
                sltime_s: 0.0,
            },
            FrozenHydraulicFineLayer {
                fine_index: 2,
                fgfrst: 0.0,
                slfsd_m: 0.05,
                slsic_m: 0.0,
                slsw_theta: 0.2,
                sltime_s: 0.0,
            },
        ],
    };
    let output = compute_frozen_layer_conductivities(input).expect("epsilon vector");
    assert_close(output.ssc_m_s, 5.000_005e-7);
    assert_close(output.sscv_m_s, 2.0e-6);
}

#[test]
fn frsoil_remaining_threshold_selector_and_guard_matrix() {
    let build = |selector, u, ice| FrozenHydraulicLayerInput {
        layer_index: 1,
        frozen_bottom_layer_index: 1,
        sand_fraction: 0.4,
        clay_fraction: 0.2,
        orgmat_fraction: 0.02,
        thickness_m: 0.05,
        unfrozen_ssc_m_s: u,
        kfactor_selector: selector,
        fine_layers: vec![FrozenHydraulicFineLayer {
            fine_index: 1,
            fgfrst: 1.0,
            slfsd_m: 0.05,
            slsic_m: ice,
            slsw_theta: 0.2,
            sltime_s: 0.0,
        }],
    };
    let crop = |d: f64, r: f64, k: (f64, f64, f64)| FrozenHydraulicKfactorSelector::Crop {
        stem_diameter_m: d,
        perennial_root_mass_max: r,
        kfactor1: k.0,
        kfactor2: k.1,
        kfactor3: k.2,
    };
    assert_close(
        compute_frozen_layer_conductivities(build(crop(0.0, 0.0, (0.1, 0.2, 0.3)), 1e-6, 0.05))
            .unwrap()
            .ssc_m_s,
        0.1e-6,
    );
    assert_close(
        compute_frozen_layer_conductivities(build(crop(0.0, 1.0, (0.1, 0.2, 0.3)), 1e-6, 0.05))
            .unwrap()
            .ssc_m_s,
        0.2e-6,
    );
    assert_close(
        compute_frozen_layer_conductivities(build(crop(0.11, 1.0, (0.1, 0.2, 0.3)), 1e-6, 0.05))
            .unwrap()
            .ssc_m_s,
        0.3e-6,
    );
    // Zero U: heave remains zero, whereas SAXFUN branch stays positive.
    assert_close(
        compute_frozen_layer_conductivities(build(crop(0.0, 0.0, (0.5, 0.5, 0.5)), 0.0, 0.05))
            .unwrap()
            .ssc_m_s,
        0.0,
    );
    assert!(
        compute_frozen_layer_conductivities(build(crop(0.0, 0.0, (0.5, 0.5, 0.5)), 0.0, 0.0011))
            .unwrap()
            .ssc_m_s
            > 0.0
    );
    // Exact ice threshold is unfrozen; immediately above crosses into FRSOIL.
    assert_close(
        compute_frozen_layer_conductivities(build(crop(0.0, 0.0, (0.5, 0.5, 0.5)), 1e-6, 0.001))
            .unwrap()
            .ssc_m_s,
        1e-6,
    );
    let above_ice = compute_frozen_layer_conductivities(build(
        crop(0.0, 0.0, (0.5, 0.5, 0.5)),
        1e-6,
        0.001_000_000_1,
    ))
    .unwrap();
    assert_close(above_ice.ssc_m_s, 1.101_626_579_899_975_2e-6);
    assert_close(above_ice.sscv_m_s, 1.101_626_579_899_975_2e-6);
    let bad_selector = build(crop(f64::NAN, 0.0, (0.5, 0.5, 0.5)), 1e-6, 0.05);
    assert!(compute_frozen_layer_conductivities(bad_selector).is_err());
}

#[test]
fn frsoil_includes_just_above_epsilon_and_falls_back_for_all_tiny_terms() {
    let input = |u, factors| FrozenHydraulicLayerInput {
        layer_index: 1,
        frozen_bottom_layer_index: 1,
        sand_fraction: 0.4,
        clay_fraction: 0.2,
        orgmat_fraction: 0.02,
        thickness_m: 0.1,
        unfrozen_ssc_m_s: u,
        kfactor_selector: FrozenHydraulicKfactorSelector::Crop {
            stem_diameter_m: 0.0,
            perennial_root_mass_max: 0.0,
            kfactor1: factors,
            kfactor2: factors,
            kfactor3: factors,
        },
        fine_layers: vec![
            FrozenHydraulicFineLayer {
                fine_index: 1,
                fgfrst: 0.0,
                slfsd_m: 0.05,
                slsic_m: 0.0,
                slsw_theta: 0.2,
                sltime_s: 0.0,
            },
            FrozenHydraulicFineLayer {
                fine_index: 2,
                fgfrst: 0.0,
                slfsd_m: 0.05,
                slsic_m: 0.0,
                slsw_theta: 0.2,
                sltime_s: 0.0,
            },
        ],
    };
    let just_above = compute_frozen_layer_conductivities(input(1.000_001e-12, 0.5)).unwrap();
    assert_close(just_above.ssc_m_s, 1.000_001e-12);
    assert_close(just_above.sscv_m_s, 1.000_001e-12);
    let mut included = input(1e-6, 1.000_001e-6);
    included.fine_layers[0].slsic_m = 0.05;
    let included = compute_frozen_layer_conductivities(included).unwrap();
    assert_relative_close(included.sscv_m_s, 1.999_999_999_998e-12);
    let mut all_tiny = input(1e-12, 0.5);
    all_tiny.fine_layers[0].slsic_m = 0.05;
    let all_tiny = compute_frozen_layer_conductivities(all_tiny).unwrap();
    assert_relative_close(all_tiny.ssc_m_s, 7.5e-13);
    assert_relative_close(all_tiny.sscv_m_s, 7.5e-13);
}

#[test]
fn frsoil_covers_varsm_and_kfactor_comparison_boundaries() {
    let build = |u, ice| FrozenHydraulicLayerInput {
        layer_index: 1,
        frozen_bottom_layer_index: 1,
        sand_fraction: 0.4,
        clay_fraction: 0.2,
        orgmat_fraction: 0.02,
        thickness_m: 0.05,
        unfrozen_ssc_m_s: u,
        kfactor_selector: FrozenHydraulicKfactorSelector::Crop {
            stem_diameter_m: 0.10,
            perennial_root_mass_max: 0.0,
            kfactor1: 0.5,
            kfactor2: 0.6,
            kfactor3: 0.7,
        },
        fine_layers: vec![FrozenHydraulicFineLayer {
            fine_index: 1,
            fgfrst: 0.0,
            slfsd_m: 0.05,
            slsic_m: ice,
            slsw_theta: 0.2,
            sltime_s: 0.0,
        }],
    };
    // The representable values straddle FRSOIL's `varsm <= .01` decision.
    let heave = compute_frozen_layer_conductivities(build(
        0.0,
        (0.394_469_837_491_2 - 0.009_999_999) * 0.05,
    ))
    .unwrap();
    assert_close(heave.ssc_m_s, 0.0);
    let saxfun = compute_frozen_layer_conductivities(build(
        0.0,
        (0.394_469_837_491_2 - 0.010_000_001) * 0.05,
    ))
    .unwrap();
    assert_relative_close(saxfun.ssc_m_s, 7.525_852_514_865_959e-28);
    let at_epsilon = compute_frozen_layer_conductivities(build(
        1e-12,
        (0.394_469_837_491_2 - 0.010_000_001) * 0.05,
    ))
    .unwrap();
    assert_relative_close(at_epsilon.ssc_m_s, 7.525_852_514_865_959e-28);
    let next_up_epsilon = f64::from_bits(1e-12f64.to_bits() + 1);
    let above_epsilon = compute_frozen_layer_conductivities(build(
        next_up_epsilon,
        (0.394_469_837_491_2 - 0.010_000_001) * 0.05,
    ))
    .unwrap();
    assert_close(above_epsilon.ssc_m_s, 0.5 * next_up_epsilon);
    // At V/U=kf, the strict comparison retains SAXFUN rather than applying the floor.
    let equal =
        compute_frozen_layer_conductivities(build(2.203_253_159_799_950_4e-6, 0.001_000_000_1))
            .unwrap();
    assert_close(equal.ssc_m_s, 1.101_626_579_899_975_2e-6);
    let at_epsilon = compute_frozen_layer_conductivities(build(1e-12, 0.001_000_000_1)).unwrap();
    assert_close(at_epsilon.ssc_m_s, 1.101_626_579_899_975_2e-6);
    let above_epsilon =
        compute_frozen_layer_conductivities(build(2.3e-6, 0.001_000_000_1)).unwrap();
    assert_close(above_epsilon.ssc_m_s, 1.15e-6);
}

fn frsoil_guard_base_input() -> FrozenHydraulicLayerInput {
    FrozenHydraulicLayerInput {
        layer_index: 1,
        frozen_bottom_layer_index: 1,
        sand_fraction: 0.4,
        clay_fraction: 0.2,
        orgmat_fraction: 0.02,
        thickness_m: 0.05,
        unfrozen_ssc_m_s: 1e-6,
        kfactor_selector: FrozenHydraulicKfactorSelector::Range {
            grass_height_m: 0.0,
            shrub_height_m: 0.0,
            tree_height_m: 0.0,
            kfactor1: 0.1,
            kfactor2: 0.2,
            kfactor3: 0.3,
        },
        fine_layers: vec![FrozenHydraulicFineLayer {
            fine_index: 1,
            fgfrst: 0.0,
            slfsd_m: 0.05,
            slsic_m: 0.05,
            slsw_theta: 0.2,
            sltime_s: 0.0,
        }],
    }
}

#[test]
fn frsoil_selectors_tsaxwp_are_specific() {
    for (grass, shrub, tree, expected) in [
        (0.0, 0.0, 0.0, 0.1e-6),
        (0.1, 0.0, 4.0, 0.2e-6),
        (0.0, 0.1, 4.0, 0.2e-6),
        (0.0, 0.0, 4.0, 0.3e-6),
    ] {
        let mut input = frsoil_guard_base_input();
        input.kfactor_selector = FrozenHydraulicKfactorSelector::Range {
            grass_height_m: grass,
            shrub_height_m: shrub,
            tree_height_m: tree,
            kfactor1: 0.1,
            kfactor2: 0.2,
            kfactor3: 0.3,
        };
        assert_close(
            compute_frozen_layer_conductivities(input).unwrap().ssc_m_s,
            expected,
        );
    }
    let mut crop = frsoil_guard_base_input();
    crop.kfactor_selector = FrozenHydraulicKfactorSelector::Crop {
        stem_diameter_m: 0.10,
        perennial_root_mass_max: 0.0,
        kfactor1: 0.1,
        kfactor2: 0.2,
        kfactor3: 0.3,
    };
    assert_close(
        compute_frozen_layer_conductivities(crop).unwrap().ssc_m_s,
        0.1e-6,
    );
    let mut near_sand = frsoil_guard_base_input();
    near_sand.sand_fraction = 0.99;
    near_sand.clay_fraction = 0.005;
    near_sand.orgmat_fraction = 0.0;
    near_sand.fine_layers[0].slsic_m = 0.0011;
    assert_close(
        compute_frozen_layer_conductivities(near_sand)
            .unwrap()
            .ssc_m_s,
        0.067_090_803_658_416_76,
    );
}

fn frsoil_selector_guard_errors_are_specific() {
    let mut nonfinite = frsoil_guard_base_input();
    nonfinite.kfactor_selector = FrozenHydraulicKfactorSelector::Crop {
        stem_diameter_m: f64::NAN,
        perennial_root_mass_max: 0.0,
        kfactor1: 0.1,
        kfactor2: 0.2,
        kfactor3: 0.3,
    };
    assert_nonfinite_guard(
        compute_frozen_layer_conductivities(nonfinite).unwrap_err(),
        "frsoil.crop.stem_diameter_m",
    );
    let mut range_nonfinite = frsoil_guard_base_input();
    range_nonfinite.kfactor_selector = FrozenHydraulicKfactorSelector::Range {
        grass_height_m: f64::NAN,
        shrub_height_m: 0.0,
        tree_height_m: 0.0,
        kfactor1: 0.1,
        kfactor2: 0.2,
        kfactor3: 0.3,
    };
    assert_nonfinite_guard(
        compute_frozen_layer_conductivities(range_nonfinite).unwrap_err(),
        "frsoil.range.grass_height_m",
    );
    let mut selected = frsoil_guard_base_input();
    selected.kfactor_selector = FrozenHydraulicKfactorSelector::Crop {
        stem_diameter_m: 0.0,
        perennial_root_mass_max: 0.0,
        kfactor1: 0.0,
        kfactor2: 0.2,
        kfactor3: 0.3,
    };
    assert_domain_guard(
        compute_frozen_layer_conductivities(selected).unwrap_err(),
        "frsoil.kfactor1",
        0.0,
    );
    let mut unselected_nonfinite = frsoil_guard_base_input();
    unselected_nonfinite.kfactor_selector = FrozenHydraulicKfactorSelector::Crop {
        stem_diameter_m: 0.0,
        perennial_root_mass_max: 0.0,
        kfactor1: 0.1,
        kfactor2: f64::NAN,
        kfactor3: 0.3,
    };
    assert_nonfinite_guard(
        compute_frozen_layer_conductivities(unselected_nonfinite).unwrap_err(),
        "frsoil.kfactor2",
    );
    let mut unselected_out_of_range = frsoil_guard_base_input();
    unselected_out_of_range.kfactor_selector = FrozenHydraulicKfactorSelector::Crop {
        stem_diameter_m: 0.0,
        perennial_root_mass_max: 0.0,
        kfactor1: 0.1,
        kfactor2: 0.2,
        kfactor3: 1.1,
    };
    assert_domain_guard(
        compute_frozen_layer_conductivities(unselected_out_of_range).unwrap_err(),
        "frsoil.kfactor3",
        1.1,
    );
    let mut subnormal_factor = frsoil_guard_base_input();
    subnormal_factor.kfactor_selector = FrozenHydraulicKfactorSelector::Crop {
        stem_diameter_m: 0.0,
        perennial_root_mass_max: 0.0,
        kfactor1: f64::from_bits(1),
        kfactor2: 0.2,
        kfactor3: 0.3,
    };
    assert!(compute_frozen_layer_conductivities(subnormal_factor).is_ok());
}

fn frsoil_base_state_guard_errors_are_specific() {
    let mut texture = frsoil_guard_base_input();
    texture.sand_fraction = 0.8;
    texture.clay_fraction = 0.3;
    assert_domain_guard(
        compute_frozen_layer_conductivities(texture).unwrap_err(),
        "frsoil.sand_plus_clay_fraction",
        1.1,
    );
    let mut geometry = frsoil_guard_base_input();
    geometry.fine_layers[0].slfsd_m = 0.051;
    assert_domain_guard(
        compute_frozen_layer_conductivities(geometry).unwrap_err(),
        "frsoil.slfsd_m",
        0.051,
    );
    let mut flag = frsoil_guard_base_input();
    flag.fine_layers[0].fgfrst = 1.5;
    assert_domain_guard(
        compute_frozen_layer_conductivities(flag).unwrap_err(),
        "frsoil.fgfrst",
        1.5,
    );
    let mut theta = frsoil_guard_base_input();
    theta.fine_layers[0].slsw_theta = 1.000_001;
    assert_domain_guard(
        compute_frozen_layer_conductivities(theta).unwrap_err(),
        "frsoil.slsw_theta",
        1.000_001,
    );
}

#[test]
fn frsoil_typed_guards_are_specific() {
    frsoil_selector_guard_errors_are_specific();
    frsoil_base_state_guard_errors_are_specific();
}
