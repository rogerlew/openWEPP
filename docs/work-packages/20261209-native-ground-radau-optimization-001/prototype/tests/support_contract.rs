use native_ground_radau_support::{
    certify_dense_path, litter_gross_conversion, soil_extremum_inverse, solve_support,
    DenseCertificate, DenseCertificateInput, DenseLinear, DenseQuadratic, ForcingInput,
    GeometryInput, LitterCaloricBranch, SupportError, SupportInput,
};

fn input() -> SupportInput {
    SupportInput {
        case_id: "scaffold".into(),
        geometry: GeometryInput {
            area_m2: 1.0,
            litter_depth_m: 0.01,
            litter_dry_density_kg_m3: 40.0,
            litter_dry_specific_heat_j_kg_k: 1500.0,
            soil_layer_depths_m: [0.1; 3],
            soil_porosity: 0.4,
            soil_solid_volumetric_heat_capacity_j_m3_k: 2.0e6,
            soil_saturated_suction_m: 0.1,
            soil_clapp_hornberger_b: 4.0,
            soil_solid_conductivity_w_m_k: 2.0,
            soil_dry_conductivity_w_m_k: 0.2,
            soil_total_water_kg_m2: [20.0; 3],
        },
        forcing: ForcingInput {
            provider_id: "boundary".into(),
            canopy_provider_id: None,
            area_id: "area".into(),
            interval_id: 1,
            start_s: 0.0,
            duration_s: 1800.0,
            temperature_k: 280.0,
            specific_humidity_kg_kg: 0.005,
            sw_direct_vis_w_m2: 0.0,
            sw_diffuse_vis_w_m2: 0.0,
            sw_direct_nir_w_m2: 0.0,
            sw_diffuse_nir_w_m2: 0.0,
            lw_down_w_m2: 300.0,
            pressure_pa: 101325.0,
            wind_m_s: 1.0,
            reference_height_m: 2.0,
            displacement_m: 0.0,
            momentum_roughness_m: 0.01,
            ground_roughness_m: 0.01,
            pai: 0.0,
            vis_albedo: 0.2,
            nir_albedo: 0.2,
            emissivity: 0.95,
            rain_kg_m2_s: 0.0,
            ground_snow_kg_m2: 0.0,
            neutral: true,
        },
        z0: [0.1, 100.0, 280.0, 280.0, 280.0],
        start_s: 0.0,
        target_s: 1800.0,
    }
}

#[test]
fn invalid_interval_precedes_unimplemented_solver() {
    let mut value = input();
    value.target_s = value.start_s;
    assert!(matches!(
        solve_support(&value),
        Err(SupportError::InvalidInput {
            field: "support_interval"
        })
    ));
}

// Expected-red contract vectors. They deliberately call the planned numerical
// APIs and assert independent numerical predicates. The scaffold currently
// fails them only because those APIs return typed `Unimplemented`.

#[test]
fn equilibrium_support_preserves_coordinate_endpoint_and_zero_receipts() {
    let mut value = input();
    let temperature_k: f64 = 280.0;
    value.forcing.temperature_k = temperature_k;
    value.forcing.lw_down_w_m2 = 5.670_374_419e-8 * temperature_k.powi(4);
    value.forcing.specific_humidity_kg_kg = 0.5 * saturation_specific_humidity(temperature_k);
    let cd = value.geometry.litter_depth_m
        * value.geometry.litter_dry_density_kg_m3
        * value.geometry.litter_dry_specific_heat_j_kg_k;
    let h = cd * (temperature_k - 273.15) + 0.1 * (333_600.0 + 4218.0 * (temperature_k - 273.15));
    value.z0 = [0.1, h, temperature_k, temperature_k, temperature_k];
    let output = solve_support(&value).expect("fixed Radau equilibrium support");
    assert_eq!(output.endpoint_z, value.z0);
    assert!(output
        .residual
        .iter()
        .flatten()
        .all(|value| value.abs() <= 1.0e-9));
    assert!(output
        .receipt_integrals
        .iter()
        .all(|value| value.abs() <= 1.0e-9));
}

#[test]
fn forced_support_reaches_frozen_scaled_residual_allocation() {
    let mut value = input();
    value.target_s = 10.0;
    let output = solve_support(&value).expect("forced nonlinear support");
    assert_eq!(
        output.algebraic_status,
        native_ground_radau_support::AlgebraicStatus::Converged
    );
    assert_eq!(output.stage_outputs.len(), 2);
    assert_eq!(output.endpoint_y, output.stage_outputs[1].y);
    assert_eq!(output.endpoint_z, output.stage_z[1]);
    let a = [[5.0 / 12.0, -1.0 / 12.0], [0.75, 0.25]];
    let geo = native_ground_radau_proof::PreparedGeometry::new(value.geometry.clone()).unwrap();
    let forcing = native_ground_radau_proof::PreparedForcing::new(value.forcing.clone()).unwrap();
    let initial = native_ground_radau_proof::ForwardStage::evaluate(
        &geo,
        &forcing,
        native_ground_radau_proof::StageCoordinate { values: value.z0 },
    )
    .unwrap();
    assert_eq!(output.initial_y, initial.y);
    let mut independent_residual = [[0.0; 5]; 2];
    let mut arithmetic_allowance = [[0.0; 5]; 2];
    for (i, coefficients) in a.iter().enumerate() {
        for j in 0..5 {
            let independent = output.stage_outputs[i].y[j]
                - initial.y[j]
                - 10.0
                    * (coefficients[0] * output.stage_outputs[0].f_y[j]
                        + coefficients[1] * output.stage_outputs[1].f_y[j]);
            let threshold = ((if j == 0 { 1e-9 } else { 1e-6 }) + 1e-8 * initial.y[j].abs()) / 64.0;
            assert!(independent.abs() <= threshold);
            independent_residual[i][j] = independent;
            let allowance = 16.0
                * f64::EPSILON
                * (output.stage_outputs[i].y[j].abs()
                    + initial.y[j].abs()
                    + 10.0
                        * (coefficients[0].abs() * output.stage_outputs[0].f_y[j].abs()
                            + coefficients[1].abs() * output.stage_outputs[1].f_y[j].abs()));
            arithmetic_allowance[i][j] = allowance;
            assert!((output.residual[i][j] - independent).abs() <= allowance);
        }
    }
    for j in 0..output.receipt_integrals.len() {
        let expected = 10.0
            * (0.75 * output.stage_outputs[0].receipts[j]
                + 0.25 * output.stage_outputs[1].receipts[j]);
        assert!((output.receipt_integrals[j] - expected).abs() < 1e-9);
    }
    assert!(output.work.nonlinear_factor_solves <= 8);
    assert!(output.work.stage_evaluations <= 131);
    assert_eq!(output.work.filter_factorizations, 1);
    assert_eq!(output.work.filter_solves, 2);
    assert_eq!(output.work.filter_solve_upper_bound, 0);
    for j in 0..5 {
        let ideal = 1.125 * independent_residual[0][j].abs() + independent_residual[1][j].abs();
        assert!(
            (output.dense_residual_bound[j] - ideal).abs()
                <= 1.125 * arithmetic_allowance[0][j] + arithmetic_allowance[1][j]
        );
        let [lo, hi] = output
            .dense_construction_enclosure
            .expect("certified rounding")[j];
        assert!(lo.is_finite() && hi.is_finite() && lo <= 0.0 && hi >= 0.0);
        let y0 = initial.y[j];
        let y1 = output.stage_outputs[0].y[j];
        let y2 = output.stage_outputs[1].y[j];
        let c1 = -4.0 * y0 + 4.5 * y1 - 0.5 * y2;
        let c2 = 3.0 * y0 - 4.5 * y1 + 1.5 * y2;
        for (t, y) in [(0.0, y0), (1.0 / 3.0, y1), (1.0, y2)] {
            let difference = (c2 * t + c1) * t + y0 - y;
            assert!(difference >= lo && difference <= hi);
        }
    }
    let eps_h = output.filtered_estimate_y[1].abs() + output.residual[1][1].abs();
    let eps_m = output.filtered_estimate_y[0].abs() + output.residual[1][0].abs();
    let expected_phase = eps_m + eps_h / 333600.0;
    assert!((output.converted_indicators.litter_phase_kg_m2 - expected_phase).abs() < 1e-12);
    let scales = [
        (1.0e-9 + 1.0e-8 * output.initial_y[0].abs()) / 64.0,
        (1.0e-6 + 1.0e-8 * output.initial_y[1].abs()) / 64.0,
        (1.0e-6 + 1.0e-8 * output.initial_y[2].abs()) / 64.0,
        (1.0e-6 + 1.0e-8 * output.initial_y[3].abs()) / 64.0,
        (1.0e-6 + 1.0e-8 * output.initial_y[4].abs()) / 64.0,
    ];
    assert!(output
        .residual
        .iter()
        .flatten()
        .enumerate()
        .all(|(i, residual)| { residual.abs() <= scales[i % scales.len()] }));
}

#[test]
fn dense_vertex_rejects_phase_loss_between_nonnegative_nodes() {
    let certificate = certify_dense_path(DenseCertificateInput {
        // M(0)=.02, M(1/3)=.02, M(1)=.68666..., but M(1/6)<0.
        phase_mass: DenseQuadratic {
            c0: 0.02,
            c1: -1.0 / 3.0,
            c2: 1.0,
        },
        outward_rate: DenseLinear { c0: 0.0, c1: 0.0 },
    })
    .expect("dense certificate");
    assert_eq!(certificate, DenseCertificate::NegativeInteriorPhase);
}

#[test]
fn dense_directional_reversal_rejects_positive_phase_path() {
    let certificate = certify_dense_path(DenseCertificateInput {
        phase_mass: DenseQuadratic {
            c0: 0.1,
            c1: 0.0,
            c2: 0.0,
        },
        outward_rate: DenseLinear { c0: 1.0, c1: -2.0 },
    })
    .expect("dense certificate");
    assert_eq!(certificate, DenseCertificate::NegativeDirectionalRate);
}

#[test]
fn mixed_litter_extremum_reports_equal_gross_melt_and_freeze() {
    let gross = litter_gross_conversion(
        LitterCaloricBranch::Mixed,
        DenseQuadratic {
            c0: 0.0,
            c1: 0.1,
            c2: -0.1,
        },
    )
    .expect("mixed gross conversion");
    assert!((gross.melt_kg_m2 - 0.025).abs() <= 1.0e-15);
    assert!((gross.freeze_kg_m2 - 0.025).abs() <= 1.0e-15);
}

#[test]
fn branch_fixed_pure_liquid_has_no_fictitious_gross_conversion() {
    let gross = litter_gross_conversion(
        LitterCaloricBranch::AllLiquid,
        DenseQuadratic {
            c0: 0.3,
            c1: -0.2,
            c2: 0.0,
        },
    )
    .expect("pure-liquid gross conversion");
    assert_eq!(gross.melt_kg_m2, 0.0);
    assert_eq!(gross.freeze_kg_m2, 0.0);
}

#[test]
fn dense_positive_path_is_admitted_by_interval_certificate() {
    let certificate = certify_dense_path(DenseCertificateInput {
        phase_mass: DenseQuadratic {
            c0: 0.2,
            c1: 0.1,
            c2: 0.0,
        },
        outward_rate: DenseLinear { c0: 0.0, c1: 0.0 },
    })
    .expect("positive dense certificate");
    assert_eq!(certificate, DenseCertificate::Admitted);
}

#[test]
fn dense_tangent_zero_without_certified_departure_is_unresolved() {
    let certificate = certify_dense_path(DenseCertificateInput {
        phase_mass: DenseQuadratic {
            c0: 0.25,
            c1: -1.0,
            c2: 1.0,
        },
        outward_rate: DenseLinear { c0: 0.0, c1: 0.0 },
    })
    .expect("tangent dense certificate");
    assert_eq!(certificate, DenseCertificate::Unresolved);
}

fn saturation_specific_humidity(temperature_k: f64) -> f64 {
    let log_temperature = temperature_k.ln();
    let log_pressure = 54.842_763 - 6763.22 / temperature_k - 4.210 * log_temperature
        + 0.000_367 * temperature_k
        + (0.0415 * (temperature_k - 218.8)).tanh()
            * (53.878 - 1331.22 / temperature_k - 9.44523 * log_temperature
                + 0.014_025 * temperature_k);
    let vapor_pressure = log_pressure.exp();
    0.622 * vapor_pressure / (101_325.0 - 0.378 * vapor_pressure)
}

#[test]
fn forcing_interval_bounds_are_checked_before_candidate_work() {
    let mut value = input();
    value.target_s = 1801.0;
    assert!(matches!(
        solve_support(&value),
        Err(SupportError::InvalidInput {
            field: "forcing_interval_bounds"
        })
    ));
}

#[test]
fn soil_interior_extremum_uses_bounded_conjunctive_canonical_inverse() {
    let value = input();
    let inverse = soil_extremum_inverse(&value.geometry, 0, 366_025.067_359_940_03)
        .expect("canonical soil inverse at dense extremum");
    assert!(inverse.iterations <= 96);
    assert!(inverse.bracket_width_k <= 1.0e-10);
    assert!(inverse.caloric_residual_j_m2.abs() <= 2.615_997_377_258_255e-6);
    assert!((inverse.temperature_k - 267.0).abs() <= 1e-9);
    assert!((inverse.liquid_kg_m2 - 4.251_451_812_537_853).abs() <= 1e-9);
}

#[test]
fn certificate_preserves_literal_zero_and_rejects_uncertain_boundary() {
    for (mass, expected) in [
        (
            DenseQuadratic {
                c0: 0.0,
                c1: 0.0,
                c2: 0.0,
            },
            DenseCertificate::Admitted,
        ),
        (
            DenseQuadratic {
                c0: f64::MIN_POSITIVE,
                c1: 0.0,
                c2: 0.0,
            },
            DenseCertificate::Admitted,
        ),
        (
            DenseQuadratic {
                c0: 0.1,
                c1: 0.0,
                c2: 1.0,
            },
            DenseCertificate::Unresolved,
        ),
        (
            DenseQuadratic {
                c0: f64::MAX,
                c1: f64::MAX,
                c2: 1.0,
            },
            DenseCertificate::Unresolved,
        ),
    ] {
        let result = certify_dense_path(DenseCertificateInput {
            phase_mass: mass,
            outward_rate: DenseLinear { c0: 0.0, c1: 0.0 },
        })
        .unwrap();
        assert_eq!(result, expected);
    }
}

#[test]
fn zero_donor_cannot_support_outward_withdrawal() {
    let result = certify_dense_path(DenseCertificateInput {
        phase_mass: DenseQuadratic {
            c0: 0.0,
            c1: 0.0,
            c2: 0.0,
        },
        outward_rate: DenseLinear { c0: 1.0, c1: 0.0 },
    })
    .unwrap();
    assert_ne!(result, DenseCertificate::Admitted);
}

#[test]
fn dry_origin_retains_typed_primitive_nondifferentiability() {
    let mut value = input();
    value.z0[0] = 0.0;
    value.z0[1] = 0.0;
    let Err(SupportError::Attempted { work, error }) = solve_support(&value) else {
        panic!("expected charged primitive failure")
    };
    assert_eq!(work.stage_evaluations, 1);
    assert!(matches!(
        *error,
        SupportError::Primitive {
            error: native_ground_radau_proof::RadauProofError::NondifferentiableStage {
                stage: 0,
                branch: "dry_freezing_intersection"
            }
        }
    ));
}

#[test]
fn equilibrium_initial_primitive_is_independently_balanced() {
    let mut value = input();
    let t: f64 = 280.0;
    value.forcing.temperature_k = t;
    value.forcing.lw_down_w_m2 = 5.670_374_419e-8 * t.powi(4);
    value.forcing.specific_humidity_kg_kg = 0.5 * saturation_specific_humidity(t);
    let cd = value.geometry.litter_depth_m
        * value.geometry.litter_dry_density_kg_m3
        * value.geometry.litter_dry_specific_heat_j_kg_k;
    value.z0 = [
        0.1,
        cd * (t - 273.15) + 0.1 * (333600.0 + 4218.0 * (t - 273.15)),
        t,
        t,
        t,
    ];
    let geo = native_ground_radau_proof::PreparedGeometry::new(value.geometry).unwrap();
    let forcing = native_ground_radau_proof::PreparedForcing::new(value.forcing).unwrap();
    let stage = native_ground_radau_proof::ForwardStage::evaluate(
        &geo,
        &forcing,
        native_ground_radau_proof::StageCoordinate { values: value.z0 },
    )
    .unwrap();
    assert!(stage.f_y.iter().all(|x| x.abs() < 1e-12));
    assert!(stage.receipts.iter().all(|x| x.abs() < 1e-12));
}

#[test]
fn failed_newton_retains_last_iterate_and_skips_dense_work() {
    let mut value = input();
    value.forcing.sw_direct_vis_w_m2 = 10000.;
    let out = solve_support(&value).unwrap();
    assert_eq!(
        out.algebraic_status,
        native_ground_radau_support::AlgebraicStatus::NonlinearSupportFailure
    );
    assert!(!out.estimator_available);
    assert!(out.vapor_modes.is_none());
    assert!(out.dense_construction_enclosure.is_none());
    assert!(out.gross_melt_kg_m2.is_none());
    assert_eq!(out.work.vapor_mode_evaluations, 0);
    assert_eq!(out.work.exceptional_soil_inversions, 0);
    assert!(out.work.nonlinear_factor_solves > 0);
    assert!(out.residual.iter().flatten().all(|x| x.is_finite()));
}
