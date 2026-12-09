//! One finite analytic Newton solve; failures never select another method.
use crate::{caloric::*, dense, *};
use native_ground_radau_proof::{
    AugmentedDoubleFilter, BlockBandedRadau10, ForwardStage, PreparedForcing, PreparedGeometry,
    RadauResidual, StageCoordinate,
};
const ORDER: [(usize, usize); 10] = [
    (0, 0),
    (0, 1),
    (1, 0),
    (1, 1),
    (0, 2),
    (1, 2),
    (0, 3),
    (1, 3),
    (0, 4),
    (1, 4),
];
fn primitive(error: native_ground_radau_proof::RadauProofError) -> SupportError {
    SupportError::Primitive { error }
}
fn domain(z: [f64; 5], g: &GeometryInput) -> Result<bool, SupportError> {
    if z.iter().any(|x| !x.is_finite()) {
        return Err(SupportError::NonFinite {
            operand: "newton_trial",
        });
    }
    let m = z[0];
    let cap = 1000. * 0.12 * g.litter_depth_m;
    if m < 0. || m > cap {
        return Ok(false);
    }
    let cd = litter_cd(g);
    let lo = (cd + CI * m) * (250. - TF);
    let hi = cd * (320. - TF) + m * (LF + CW * (320. - TF));
    if !lo.is_finite() || !hi.is_finite() {
        return Err(SupportError::NonFinite {
            operand: "trial_thermal_bounds",
        });
    }
    if !(z[1] >= lo && z[1] <= hi && z[2..].iter().all(|t| (250. ..=320.).contains(t))) {
        return Ok(false);
    }
    for i in 0..3 {
        let (_, w, _) = fields(g, i, z[i + 2])?;
        let sr = (w / (1000. * g.soil_layer_depths_m[i])
            + (g.soil_total_water_kg_m2[i] - w) / (917. * g.soil_layer_depths_m[i]))
            / g.soil_porosity;
        if !sr.is_finite() {
            return Err(SupportError::NonFinite {
                operand: "trial_soil_saturation",
            });
        }
        if !(0. ..=1.).contains(&sr) {
            return Ok(false);
        }
    }
    Ok(true)
}
fn norms(r: &[f64; 10], tau: &[f64; 5]) -> Result<(bool, f64), SupportError> {
    let mut phi = 0.;
    let mut converged = true;
    for (x, (_, j)) in r.iter().zip(ORDER) {
        let v = x / tau[j];
        converged &= v.abs() <= 1.;
        phi += v * v;
    }
    if !phi.is_finite() {
        return Err(SupportError::NonFinite {
            operand: "newton_merit",
        });
    }
    Ok((converged, phi))
}
fn closure_ok(terms: &[f64], mass: bool) -> bool {
    let sum: f64 = terms.iter().sum();
    let abs: f64 = terms.iter().map(|x| x.abs()).sum();
    sum.is_finite() && abs.is_finite() && sum.abs() <= (if mass { 1e-9 } else { 1e-6 }) + 1e-8 * abs
}
pub fn solve_support(input: &SupportInput) -> Result<SupportOutput, SupportError> {
    if input.case_id.trim().is_empty() {
        return Err(SupportError::InvalidInput { field: "case_id" });
    }
    let h = input.target_s - input.start_s;
    if !h.is_finite() || !input.start_s.is_finite() || input.start_s < 0. || h <= 0. {
        return Err(SupportError::InvalidInput {
            field: "support_interval",
        });
    }
    if input.z0.iter().any(|x| !x.is_finite()) {
        return Err(SupportError::InvalidInput { field: "z0" });
    }
    let end = input.forcing.start_s + input.forcing.duration_s;
    if !end.is_finite() || input.start_s < input.forcing.start_s || input.target_s > end {
        return Err(SupportError::InvalidInput {
            field: "forcing_interval_bounds",
        });
    }
    let geo = PreparedGeometry::new(input.geometry.clone()).map_err(primitive)?;
    let forcing = PreparedForcing::new(input.forcing.clone()).map_err(primitive)?;
    let evaluate = |z| {
        ForwardStage::evaluate(&geo, &forcing, StageCoordinate { values: z }).map_err(primitive)
    };
    let mut work = WorkLedger::default();
    let result = (|| {
        work.stage_evaluations += 1;
        let initial = evaluate(input.z0)?;
        let y0 = initial.y;
        let tau = std::array::from_fn(|j| {
            ((if j == 0 { 1e-9 } else { 1e-6 }) + 1e-8 * y0[j].abs()) / 64.
        });
        work.residual_assemblies += 1;
        // Identical immutable stage/start coordinates permit exact initial reuse.
        let mut stages = [initial.clone(), initial.clone()];
        let mut z = [input.z0; 2];
        let mut r = RadauResidual::evaluate(y0, h, &stages[0], &stages[1]).map_err(primitive)?;
        let (mut converged, mut phi) = norms(&r.value, &tau)?;
        for _ in 0..8 {
            if converged {
                break;
            }
            work.nonlinear_factor_solves += 1;
            let delta = BlockBandedRadau10::factor_solve(r.jacobian, r.value.map(|x| -x))
                .map_err(primitive)?;
            let mut accepted = None;
            for damping in 0..8 {
                work.damping_candidates += 1;
                let lambda = 2_f64.powi(-damping);
                let mut trial = z;
                for (k, (s, j)) in ORDER.into_iter().enumerate() {
                    trial[s][j] += lambda * delta.x[k];
                }
                // Scan both stages for nonfinite coordinates before classifying a
                // finite domain excursion. No generic primitive error is retried.
                let first = domain(trial[0], &input.geometry)?;
                let second = domain(trial[1], &input.geometry)?;
                if !first || !second {
                    continue;
                }
                work.stage_evaluations += 1;
                let a = evaluate(trial[0])?;
                work.stage_evaluations += 1;
                let b = evaluate(trial[1])?;
                work.residual_assemblies += 1;
                let candidate = RadauResidual::evaluate(y0, h, &a, &b).map_err(primitive)?;
                let (done, merit) = norms(&candidate.value, &tau)?;
                if done || merit <= (1. - 1e-4 * lambda) * phi {
                    accepted = Some((trial, [a, b], candidate, done, merit));
                    break;
                }
            }
            let Some((trial, pair, res, done, merit)) = accepted else {
                break;
            };
            z = trial;
            stages = pair;
            r = res;
            converged = done;
            phi = merit;
        }
        let [a, b] = stages;
        let names: Vec<String> = b.receipt_names.iter().map(|s| s.to_string()).collect();
        if a.receipt_names != b.receipt_names || initial.receipt_names != b.receipt_names {
            return Err(SupportError::InvalidInput {
                field: "receipt_inventory",
            });
        }
        let receipts: Vec<f64> = a
            .receipts
            .iter()
            .zip(&b.receipts)
            .map(|(x, y)| h * (0.75 * x + 0.25 * y))
            .collect();
        let mut res = [[0.; 5]; 2];
        for (k, (s, j)) in ORDER.into_iter().enumerate() {
            res[s][j] = r.value[k];
        }
        let raw_y = std::array::from_fn(|j| {
            h * (0.375 * a.f_y[j] - 0.125 * b.f_y[j] - 0.25 * initial.f_y[j])
        });
        let raw_a: Vec<f64> = a
            .receipts
            .iter()
            .zip(&b.receipts)
            .zip(&initial.receipts)
            .map(|((x, y), start)| h * (0.375 * x - 0.125 * y - 0.25 * start))
            .collect();
        if raw_y
            .iter()
            .chain(&raw_a)
            .chain(&receipts)
            .any(|x| !x.is_finite())
        {
            return Err(SupportError::NonFinite {
                operand: "support_quadrature",
            });
        }
        let (estimate_y, estimate_a) = if converged {
            let mut j = b.jacobian_by_z;
            let mut k = b.passive_derivatives.clone();
            for c in 0..5 {
                let scale = b.dy_dz[c][c];
                if !scale.is_finite() || scale <= 0. {
                    return Err(SupportError::NonFinite {
                        operand: "conserved_jacobian_conversion",
                    });
                }
                for row in &mut j {
                    row[c] /= scale
                }
                for row in &mut k {
                    row[c] /= scale
                }
            }
            if j.iter()
                .flatten()
                .chain(k.iter().flatten())
                .any(|x| !x.is_finite())
            {
                return Err(SupportError::NonFinite {
                    operand: "conserved_jacobian_conversion",
                });
            }
            work.filter_factorizations = 1;
            work.filter_solve_upper_bound = 2;
            let filter =
                AugmentedDoubleFilter::apply(h, j, &k, raw_y, &raw_a).map_err(primitive)?;
            work.filter_solve_upper_bound = 0;
            work.filter_solves = 2;
            (filter.filtered_y, filter.filtered_receipts)
        } else {
            ([0.; 5], vec![0.; names.len()])
        };
        // Unavailable estimates on failed Newton solves are explicitly marked;
        // they cannot enter comparison/admission or a controller.
        let eps: [f64; 5] = std::array::from_fn(|j| estimate_y[j].abs() + res[1][j].abs());
        let converted = ConvertedIndicators {
            soil_temperature_k: std::array::from_fn(|i| {
                eps[i + 2]
                    / (cd(&input.geometry, i) + CI * input.geometry.soil_total_water_kg_m2[i])
            }),
            soil_phase_kg_m2: std::array::from_fn(|i| eps[i + 2] / (LF + (CW - CI) * (250. - TF))),
            litter_temperature_k: (eps[1] + (LF + CW * (320. - TF)) * eps[0])
                / litter_cd(&input.geometry),
            litter_phase_kg_m2: eps[0] + eps[1] / LF,
        };
        let mut assessment = if converged {
            dense::assess(input, [&initial, &a, &b], &mut work)?
        } else {
            dense::Assessment {
                admission: PhysicalAdmission::DenseAdmissionRejected,
                reasons: vec![PhysicalAdmissionReason::NonlinearFailure],
                modes: None,
                melt: None,
                freeze: None,
                rounding: None,
            }
        };
        let integral = |name: &str| -> Result<f64, SupportError> {
            let Some(index) = names.iter().position(|s| s == name) else {
                return Err(SupportError::InvalidInput {
                    field: "receipt_inventory",
                });
            };
            Ok(receipts[index])
        };
        let mass_terms = [
            b.y[0],
            -y0[0],
            -integral("ledger.liquid_in")?,
            -integral("ledger.ice_in")?,
            integral("ledger.liquid_out")?,
            integral("ledger.ice_out")?,
        ];
        let litter_terms = [
            b.y[1],
            -y0[1],
            -integral("q_sw")?,
            -integral("q_lw")?,
            integral("sensible")?,
            integral("top_litter_debit")?,
            -integral("ledger.liquid_energy_in")?,
            -integral("ledger.ice_energy_in")?,
            integral("ledger.liquid_energy_out")?,
            integral("ledger.ice_energy_out")?,
        ];
        let mut closure = [0.; 5];
        closure[0] = mass_terms.iter().sum();
        closure[1] = litter_terms.iter().sum();
        let mut closed = closure_ok(&mass_terms, true) && closure_ok(&litter_terms, false);
        let mut system_terms = litter_terms.to_vec();
        for i in 0..3 {
            let incoming = if i == 0 {
                integral("top_soil_credit")?
            } else {
                integral(&format!("internal_receiver_credits.{}", i - 1))?
            };
            let outgoing = if i < 2 {
                integral(&format!("internal_owner_debits.{i}"))?
            } else {
                0.
            };
            let terms = [b.y[i + 2], -y0[i + 2], incoming, outgoing];
            closure[i + 2] = terms.iter().sum();
            closed &= closure_ok(&terms, false);
            system_terms.extend(terms);
        }
        closed &= closure_ok(&system_terms, false);
        closed &= closure_ok(
            &[integral("top_litter_debit")?, integral("top_soil_credit")?],
            false,
        );
        for i in 0..2 {
            closed &= closure_ok(
                &[
                    integral(&format!("internal_owner_debits.{i}"))?,
                    integral(&format!("internal_receiver_credits.{i}"))?,
                ],
                false,
            );
        }
        if let (Some(melt), Some(freeze)) = (assessment.melt, assessment.freeze) {
            for i in 0..4 {
                let (w0, i0, w1, i1) = if i == 0 {
                    (
                        initial.projected.litter.liquid_kg_m2,
                        initial.projected.litter.ice_kg_m2,
                        b.projected.litter.liquid_kg_m2,
                        b.projected.litter.ice_kg_m2,
                    )
                } else {
                    let pre = initial.projected.soil[i - 1];
                    let post = b.projected.soil[i - 1];
                    (
                        pre.liquid_kg_m2,
                        pre.ice_kg_m2,
                        post.liquid_kg_m2,
                        post.ice_kg_m2,
                    )
                };
                let mut wt = vec![w1, -w0, -melt[i], freeze[i]];
                let mut it = vec![i1, -i0, melt[i], -freeze[i]];
                if i == 0 {
                    wt.extend([
                        -integral("ledger.liquid_in")?,
                        integral("ledger.liquid_out")?,
                    ]);
                    it.extend([-integral("ledger.ice_in")?, integral("ledger.ice_out")?]);
                }
                closed &= closure_ok(&wt, true) && closure_ok(&it, true);
            }
        }
        if !closed {
            assessment.admission = PhysicalAdmission::DenseAdmissionRejected;
            assessment
                .reasons
                .push(PhysicalAdmissionReason::ClosureFailure);
        }
        let bound = std::array::from_fn(|i| 1.125 * res[0][i].abs() + res[1][i].abs());
        if eps
            .iter()
            .chain(&estimate_y)
            .chain(&estimate_a)
            .chain(&closure)
            .chain(&bound)
            .chain(&converted.soil_temperature_k)
            .chain(&converted.soil_phase_kg_m2)
            .chain([
                &converted.litter_temperature_k,
                &converted.litter_phase_kg_m2,
            ])
            .chain(assessment.melt.iter().flatten())
            .chain(assessment.freeze.iter().flatten())
            .any(|x| !x.is_finite())
        {
            return Err(SupportError::NonFinite {
                operand: "support_derived_output",
            });
        }
        let endpoint = b.y;
        Ok(SupportOutput {
            case_id: input.case_id.clone(),
            initial_y: y0,
            stage_z: z,
            stage_outputs: vec![a, b],
            endpoint_y: endpoint,
            endpoint_z: z[1],
            residual: res,
            receipt_names: names,
            receipt_integrals: receipts,
            raw_defect_y: raw_y,
            filtered_estimate_y: estimate_y,
            raw_defect_receipts: raw_a,
            filtered_estimate_receipts: estimate_a,
            algebraic_status: if converged {
                AlgebraicStatus::Converged
            } else {
                AlgebraicStatus::NonlinearSupportFailure
            },
            estimator_available: converged,
            physical_admission: assessment.admission,
            physical_admission_reasons: assessment.reasons,
            vapor_modes: assessment.modes,
            gross_melt_kg_m2: assessment.melt,
            gross_freeze_kg_m2: assessment.freeze,
            endpoint_closure: closure,
            dense_residual_bound: bound,
            dense_construction_enclosure: assessment.rounding,
            converted_indicators: converted,
            work,
        })
    })();
    result.map_err(|error| SupportError::Attempted {
        work,
        error: Box::new(error),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trial_pore_capacity_is_a_domain_rejection() {
        let fixtures: serde_json::Value =
            serde_json::from_str(include_str!("../../inputs/mode-controls.json")).unwrap();
        let mut input: SupportInput = serde_json::from_value(fixtures["rows"][0].clone()).unwrap();
        for i in 0..3 {
            input.geometry.soil_total_water_kg_m2[i] =
                1000. * input.geometry.soil_layer_depths_m[i] * input.geometry.soil_porosity;
        }
        assert!(domain(input.z0, &input.geometry).unwrap());
        let mut cold = input.z0;
        cold[2] = 250.;
        assert!(!domain(cold, &input.geometry).unwrap());
        cold[2] = f64::INFINITY;
        assert!(matches!(
            domain(cold, &input.geometry),
            Err(SupportError::NonFinite { .. })
        ));
    }
    #[test]
    fn convergence_scales_follow_interleaved_physical_ownership() {
        let tau = [1e-10, 1e-5, 1e-3, 2e-3, 4e-3];
        for (k, (_, owner)) in ORDER.into_iter().enumerate() {
            let mut r = [0.; 10];
            r[k] = 2. * tau[owner];
            assert!(!norms(&r, &tau).unwrap().0);
            r[k] = 0.5 * tau[owner];
            assert!(norms(&r, &tau).unwrap().0);
        }
    }
}
