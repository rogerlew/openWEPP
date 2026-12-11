//! Fixed-support dense numerical path, branch/donor admission and gross ledgers.
use crate::{caloric::*, interval::*, *};

pub fn certify_dense_path(input: DenseCertificateInput) -> Result<DenseCertificate, SupportError> {
    Ok(donor(
        Poly::point(input.phase_mass),
        I::p(input.outward_rate.c0),
        I::p(input.outward_rate.c0).add(I::p(input.outward_rate.c1)),
    ))
}
fn donor(phase: Poly, q0: I, q1: I) -> DenseCertificate {
    let Some(r) = phase.range() else {
        return DenseCertificate::Unresolved;
    };
    if r.negative || r.hi < 0.0 {
        return DenseCertificate::NegativeInteriorPhase;
    }
    if !q0.valid() || !q1.valid() {
        return DenseCertificate::Unresolved;
    }
    if q0.hi < 0. || q1.hi < 0. {
        return DenseCertificate::NegativeDirectionalRate;
    }
    if r.lo < 0. || q0.lo < 0. || q1.lo < 0. {
        return DenseCertificate::Unresolved;
    }
    if r.lo > 0. {
        return DenseCertificate::Admitted;
    }
    if phase.zero() {
        return if q0.zero() && q1.zero() {
            DenseCertificate::Admitted
        } else {
            DenseCertificate::NegativeDirectionalRate
        };
    }
    // Nonliteral contacts are not displaced or silently treated as zero.
    DenseCertificate::Unresolved
}
pub fn litter_gross_conversion(
    branch: LitterCaloricBranch,
    q: DenseQuadratic,
) -> Result<GrossConversion, SupportError> {
    if [q.c0, q.c1, q.c2].iter().any(|v| !v.is_finite()) {
        return Err(SupportError::NonFinite {
            operand: "gross_polynomial",
        });
    }
    if branch != LitterCaloricBranch::Mixed {
        return Ok(GrossConversion {
            melt_kg_m2: 0.,
            freeze_kg_m2: 0.,
        });
    }
    let mut points = vec![q.c0];
    if let Some(t) = vertex(q) {
        points.push(value(q, t));
    }
    points.push(value(q, 1.));
    let mut melt = 0.;
    let mut freeze = 0.;
    for pair in points.windows(2) {
        let d = pair[1] - pair[0];
        if d >= 0. {
            melt += d
        } else {
            freeze -= d
        }
    }
    if !melt.is_finite() || !freeze.is_finite() {
        return Err(SupportError::NonFinite {
            operand: "gross_variation",
        });
    }
    Ok(GrossConversion {
        melt_kg_m2: melt,
        freeze_kg_m2: freeze,
    })
}
pub(crate) fn receipt_index(name: &str) -> Option<usize> {
    native_ground_radau_proof::Receipt::from_name(name).map(|r| r.index())
}
pub(crate) fn receipt(s: &StageOutput, name: &str) -> Result<f64, SupportError> {
    let Some(i) = receipt_index(name) else {
        return Err(SupportError::InvalidInput {
            field: "receipt_inventory",
        });
    };
    s.receipts
        .get(i)
        .copied()
        .ok_or(SupportError::InvalidInput {
            field: "receipt_inventory",
        })
}
fn branch(s: &StageOutput) -> LitterCaloricBranch {
    if s.y[1] < 0. {
        LitterCaloricBranch::AllIce
    } else if s.y[1] > LF * s.y[0] {
        LitterCaloricBranch::AllLiquid
    } else {
        LitterCaloricBranch::Mixed
    }
}
// Diagnostic-only copy of the frozen EXP-002 unmultiplied exchange law.
// Admission classification only: never used for tendencies, states or receipts.
// Bound to independent 44 canonical + 44 threshold/absent-phase fixtures below.
#[cfg(test)]
fn thresholds(
    s: &StageOutput,
    f: &ForcingInput,
    g: &GeometryInput,
    ice: bool,
) -> Result<[f64; 2], SupportError> {
    let p = s.projected.litter;
    let t = p.temperature_k;
    let cap = 1000. * 0.12 * g.litter_depth_m;
    let theta = if ice {
        p.ice_kg_m2 / cap
    } else if cap > p.ice_kg_m2 {
        p.liquid_kg_m2 / (cap - p.ice_kg_m2)
    } else {
        0.
    };
    let logt = t.ln();
    let loge = if ice {
        9.550426 - 5723.265 / t + 3.53068 * logt - 0.00728332 * t
    } else {
        54.842763 - 6763.22 / t - 4.210 * logt
            + 0.000367 * t
            + (0.0415 * (t - 218.8)).tanh() * (53.878 - 1331.22 / t - 9.44523 * logt + 0.014025 * t)
    };
    let e = loge.exp();
    let qs = 0.622 * e / (f.pressure_pa - 0.378 * e);
    let lower = 0.5 * (1. - (std::f64::consts::PI * theta).cos()) * qs;
    if !qs.is_finite() || !lower.is_finite() {
        return Err(SupportError::NonFinite {
            operand: "vapor_mode",
        });
    }
    Ok([lower, qs])
}
#[cfg(test)]
fn mode(
    s: &StageOutput,
    f: &ForcingInput,
    g: &GeometryInput,
    ice: bool,
) -> Result<VaporMode, SupportError> {
    let [lower, qs] = thresholds(s, f, g, ice)?;
    Ok(if f.specific_humidity_kg_kg < lower {
        VaporMode::Outgoing
    } else if f.specific_humidity_kg_kg > qs {
        VaporMode::Incoming
    } else {
        VaporMode::Deadband
    })
}
fn need(p: Poly, reason: PhysicalAdmissionReason, reasons: &mut Vec<PhysicalAdmissionReason>) {
    match p.nonnegative() {
        Some(true) => {}
        Some(false) => reasons.push(reason),
        None => reasons.push(PhysicalAdmissionReason::DensePolynomialUnresolved),
    }
}
pub(crate) struct Assessment {
    pub admission: PhysicalAdmission,
    pub reasons: Vec<PhysicalAdmissionReason>,
    pub modes: Option<[[VaporMode; 2]; 3]>,
    pub melt: Option<[f64; 4]>,
    pub freeze: Option<[f64; 4]>,
    pub rounding: Option<[[f64; 2]; 5]>,
}
fn rounding(y: [f64; 3], p: Poly) -> Option<[f64; 2]> {
    let q = point_nodes(y);
    let point = [q.c0, q.c1, q.c2];
    let mut radius = I::p(0.);
    for (x, c) in point.into_iter().zip(p.c) {
        let d = I::p(x).sub(c);
        if !d.valid() {
            return None;
        }
        radius = radius.add(I::p(d.lo.abs().max(d.hi.abs())));
    }
    let magnitude = point
        .into_iter()
        .map(f64::abs)
        .fold(I::p(0.), |a, x| a.add(I::p(x)));
    // Horner, node comparison and represented theta rounding: conservative
    // gamma_16 bound plus subnormal absolute-rounding allowance.
    radius = radius
        .add(magnitude.mul(I::p(16. * f64::EPSILON / (1. - 16. * f64::EPSILON))))
        .add(I::p(16. * f64::from_bits(1)));
    if !radius.valid() {
        return None;
    }
    Some([-radius.hi, radius.hi])
}
fn saturation_bounds(g: &GeometryInput, i: usize, warm: bool) -> Option<(f64, f64)> {
    let m = g.soil_total_water_kg_m2[i];
    let low = I::p(m).div(
        I::p(1000.)
            .mul(I::p(g.soil_layer_depths_m[i]))
            .mul(I::p(g.soil_porosity)),
    );
    let high = I::p(m).div(
        I::p(917.)
            .mul(I::p(g.soil_layer_depths_m[i]))
            .mul(I::p(g.soil_porosity)),
    );
    if !low.valid() || !high.valid() {
        return None;
    }
    if warm {
        // Fixed all-liquid partition makes Sr exactly constant over the path.
        let sr = (m / (1000. * g.soil_layer_depths_m[i])) / g.soil_porosity;
        if !sr.is_finite() {
            return None;
        }
        Some((sr, sr))
    } else {
        Some((low.lo, high.hi))
    }
}
pub(crate) fn assess(
    input: &SupportInput,
    s: [&StageOutput; 3],
    work: &mut WorkLedger,
) -> Result<Assessment, SupportError> {
    let g = &input.geometry;
    let h = input.target_s - input.start_s;
    let nodes: [[f64; 3]; 5] = std::array::from_fn(|j| [s[0].y[j], s[1].y[j], s[2].y[j]]);
    let p = nodes.map(Poly::nodes);
    let mut reasons = Vec::new();
    let mut rounding_bounds = [[0.; 2]; 5];
    let mut rounding_valid = true;
    for j in 0..5 {
        if let Some(bound) = rounding(nodes[j], p[j]) {
            rounding_bounds[j] = bound;
        } else {
            rounding_valid = false;
            reasons.push(PhysicalAdmissionReason::DensePolynomialUnresolved);
        }
    }
    let mut modes = [[VaporMode::Deadband; 2]; 3];
    for (i, pair) in modes.iter_mut().enumerate() {
        for (j, slot) in pair.iter_mut().enumerate() {
            *slot = match s[i].vapor_modes[j] {
                -1 => VaporMode::Incoming,
                0 => VaporMode::Deadband,
                1 => VaporMode::Outgoing,
                _ => {
                    return Err(SupportError::InvalidInput {
                        field: "vapor_mode_metadata",
                    })
                }
            };
        }
    }
    let b = branch(s[0]);
    let cap = 1000. * 0.12 * g.litter_depth_m;
    let cd = litter_cd(g);
    if s[1..].iter().any(|x| branch(x) != b) {
        reasons.push(PhysicalAdmissionReason::InteriorPhaseTransition)
    }
    need(
        p[0],
        PhysicalAdmissionReason::DensePolynomialViolation,
        &mut reasons,
    );
    need(
        Poly::constant(cap).sub(p[0]),
        PhysicalAdmissionReason::DensePolynomialViolation,
        &mut reasons,
    );
    need(
        p[1].sub(Poly::constant(cd * (250. - TF)).add(p[0].scale(CI * (250. - TF)))),
        PhysicalAdmissionReason::DensePolynomialViolation,
        &mut reasons,
    );
    need(
        Poly::constant(cd * (320. - TF))
            .add(p[0].scale(LF + CW * (320. - TF)))
            .sub(p[1]),
        PhysicalAdmissionReason::DensePolynomialViolation,
        &mut reasons,
    );
    let (w, ice) = match b {
        LitterCaloricBranch::AllIce => {
            need(
                p[1].scale(-1.),
                PhysicalAdmissionReason::InteriorPhaseTransition,
                &mut reasons,
            );
            (Poly::constant(0.), p[0])
        }
        LitterCaloricBranch::AllLiquid => {
            need(
                p[1].sub(p[0].scale(LF)),
                PhysicalAdmissionReason::InteriorPhaseTransition,
                &mut reasons,
            );
            (p[0], Poly::constant(0.))
        }
        LitterCaloricBranch::Mixed => (p[1].scale(1. / LF), p[0].sub(p[1].scale(1. / LF))),
    };
    for phase in [w, ice] {
        need(
            phase,
            PhysicalAdmissionReason::InteriorPhaseTransition,
            &mut reasons,
        );
    }
    for (&a1, &a2) in s[1].receipts.iter().zip(&s[2].receipts) {
        let q0 = I::p(a1).mul(I::p(3.)).sub(I::p(a2)).div(I::p(2.));
        if !q0.valid() || !a2.is_finite() {
            reasons.push(PhysicalAdmissionReason::DensePolynomialUnresolved);
        }
    }
    for j in 0..2 {
        let equality = s.iter().any(|stage| {
            matches!(
                stage.branches.vapor[j],
                native_ground_radau_proof::BranchTag::VaporDeadBandLower
                    | native_ground_radau_proof::BranchTag::VaporDeadBandUpper
            )
        });
        let stationary = s
            .iter()
            .all(|stage| stage.y[0] == s[0].y[0] && stage.y[1] == s[0].y[1]);
        if equality && !stationary {
            reasons.push(PhysicalAdmissionReason::DensePolynomialUnresolved);
        }
        if modes[0][j] != modes[1][j] || modes[0][j] != modes[2][j] {
            reasons.push(PhysicalAdmissionReason::VaporModeMismatch)
        }
        for direction in ["in", "out"] {
            let key = [
                ["ledger.liquid_in", "ledger.liquid_out"],
                ["ledger.ice_in", "ledger.ice_out"],
            ][j][usize::from(direction == "out")];
            let a1 = receipt(s[1], key)?;
            let a2 = receipt(s[2], key)?;
            let q0 = I::p(a1).mul(I::p(3.)).sub(I::p(a2)).div(I::p(2.));
            let q1 = I::p(a2);
            if !q0.valid() || !q1.valid() || q0.lo < 0. || q1.lo < 0. {
                reasons.push(if q0.hi < 0. || q1.hi < 0. {
                    PhysicalAdmissionReason::DirectionalReceiptViolation
                } else {
                    PhysicalAdmissionReason::DensePolynomialUnresolved
                })
            }
            let inactive = match modes[0][j] {
                VaporMode::Incoming => direction == "out",
                VaporMode::Outgoing => direction == "in",
                VaporMode::Deadband => true,
            };
            if inactive && (a1 != 0. || a2 != 0.) {
                reasons.push(PhysicalAdmissionReason::VaporOppositeDirectionNonzero)
            }
            if direction == "out" {
                match donor(if j == 0 { w } else { ice }, q0, q1) {
                    DenseCertificate::Admitted => {}
                    DenseCertificate::Unresolved => {
                        reasons.push(PhysicalAdmissionReason::DensePolynomialUnresolved)
                    }
                    _ => reasons.push(PhysicalAdmissionReason::VaporZeroPhaseWithdrawal),
                }
            }
        }
    }
    for i in 0..3 {
        let hp = p[i + 2];
        let m = g.soil_total_water_kg_m2[i];
        need(
            hp.sub(Poly::constant(fields(g, i, 250.)?.0)),
            PhysicalAdmissionReason::DensePolynomialViolation,
            &mut reasons,
        );
        need(
            Poly::constant(fields(g, i, 320.)?.0).sub(hp),
            PhysicalAdmissionReason::DensePolynomialViolation,
            &mut reasons,
        );
        let t0 = s[0].projected.soil[i].temperature_k;
        let warm = t0 >= TF;
        need(
            if warm {
                hp.sub(Poly::constant(LF * m))
            } else {
                Poly::constant(LF * m).sub(hp)
            },
            PhysicalAdmissionReason::SoilBranchCrossing,
            &mut reasons,
        );
        if !warm && m > 0. {
            let Some(tc) = cap_temperature(g, i) else {
                return Err(SupportError::NonFinite {
                    operand: "soil_cap_threshold",
                });
            };
            if (250. ..=320.).contains(&tc) {
                let hc = fields(g, i, tc)?.0;
                need(
                    if t0 >= tc {
                        hp.sub(Poly::constant(hc))
                    } else {
                        Poly::constant(hc).sub(hp)
                    },
                    PhysicalAdmissionReason::SoilBranchCrossing,
                    &mut reasons,
                );
            }
        }
        // Constitutive Sr bounds for every possible phase partition. These
        // suffice for the fixed cohorts; overlap is unresolved, never guessed.
        let Some((sr_low, sr_high)) = saturation_bounds(g, i, warm) else {
            reasons.push(PhysicalAdmissionReason::DensePolynomialUnresolved);
            continue;
        };
        if sr_high > 1. {
            reasons.push(PhysicalAdmissionReason::DensePolynomialUnresolved)
        }
        for &limit in if warm { &[1e-7, 0.1][..] } else { &[1e-7][..] } {
            if sr_low <= limit && sr_high > limit {
                reasons.push(PhysicalAdmissionReason::DensePolynomialUnresolved)
            }
        }
    }
    if !reasons.is_empty() {
        let admission = if reasons.contains(&PhysicalAdmissionReason::InteriorPhaseTransition) {
            PhysicalAdmission::InteriorPhaseTransitionUnsupported
        } else if reasons
            .iter()
            .any(|r| *r != PhysicalAdmissionReason::DensePolynomialUnresolved)
        {
            PhysicalAdmission::DenseAdmissionRejected
        } else {
            PhysicalAdmission::DenseAdmissionUnresolved
        };
        return Ok(Assessment {
            admission,
            reasons,
            modes: Some(modes),
            melt: None,
            freeze: None,
            rounding: if rounding_valid {
                Some(rounding_bounds)
            } else {
                None
            },
        });
    }
    let mut melt = [0.; 4];
    let mut freeze = [0.; 4];
    let mut c = point_nodes(nodes[1]);
    c.c0 = c.c0 / LF - s[0].projected.litter.liquid_kg_m2;
    c.c1 /= LF;
    c.c2 /= LF;
    let v1 = receipt(s[1], "ledger.liquid_in")? - receipt(s[1], "ledger.liquid_out")?;
    let v2 = receipt(s[2], "ledger.liquid_in")? - receipt(s[2], "ledger.liquid_out")?;
    c.c1 -= h * (1.5 * v1 - 0.5 * v2);
    c.c2 -= h * (-0.75 * v1 + 0.75 * v2);
    let gross = litter_gross_conversion(b, c)?;
    melt[0] = gross.melt_kg_m2;
    freeze[0] = gross.freeze_kg_m2;
    for i in 0..3 {
        let q = point_nodes(nodes[i + 2]);
        let mut water = [s[0].projected.soil[i].liquid_kg_m2, 0., 0.];
        let mut count = 1;
        if let Some(t) = vertex(q) {
            work.exceptional_soil_inversions += 1;
            let inverse = inverse_counted(g, i, value(q, t), &mut work.soil_inverse_iterations)?;
            water[count] = inverse.liquid_kg_m2;
            count += 1;
        }
        water[count] = s[2].projected.soil[i].liquid_kg_m2;
        count += 1;
        for pair in water[..count].windows(2) {
            let d = pair[1] - pair[0];
            if d >= 0. {
                melt[i + 1] += d
            } else {
                freeze[i + 1] -= d
            }
        }
    }
    Ok(Assessment {
        admission: PhysicalAdmission::Admitted,
        reasons,
        modes: Some(modes),
        melt: Some(melt),
        freeze: Some(freeze),
        rounding: if rounding_valid {
            Some(rounding_bounds)
        } else {
            None
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use native_ground_radau_proof::{
        BranchTag, ForwardStage, PreparedForcing, PreparedGeometry, StageCoordinate,
    };
    fn controls() -> serde_json::Value {
        serde_json::from_str(include_str!(
            "../../../20261209-native-ground-radau-support-001/inputs/mode-controls.json"
        ))
        .unwrap()
    }
    fn stage(input: &SupportInput) -> StageOutput {
        ForwardStage::evaluate(
            &PreparedGeometry::new(input.geometry.clone()).unwrap(),
            &PreparedForcing::new(input.forcing.clone()).unwrap(),
            StageCoordinate { values: input.z0 },
        )
        .unwrap()
    }
    #[test]
    fn diagnostic_modes_bound_to_independent_vectors_and_canonical_receipts() {
        let fixtures = controls();
        assert_eq!(fixtures["canonical_count"], 44);
        for row in fixtures["rows"].as_array().unwrap() {
            let input: SupportInput = serde_json::from_value(row.clone()).unwrap();
            let s = stage(&input);
            for j in 0..2 {
                let actual = mode(&s, &input.forcing, &input.geometry, j == 1).unwrap();
                assert_eq!(
                    s.vapor_modes[j],
                    match actual {
                        VaporMode::Incoming => -1,
                        VaporMode::Outgoing => 1,
                        VaporMode::Deadband => 0,
                    }
                );
                assert_eq!(
                    serde_json::to_value(actual).unwrap(),
                    row["expected_modes"][j],
                    "{} phase {}",
                    input.case_id,
                    j
                );
                let phase = if j == 0 { "liquid" } else { "ice" };
                let incoming = receipt(&s, &format!("ledger.{phase}_in")).unwrap();
                let outgoing = receipt(&s, &format!("ledger.{phase}_out")).unwrap();
                match actual {
                    VaporMode::Incoming => assert_eq!(outgoing, 0.),
                    VaporMode::Outgoing => assert_eq!(incoming, 0.),
                    VaporMode::Deadband => {
                        assert_eq!(incoming, 0.);
                        assert_eq!(outgoing, 0.);
                    }
                }
                if matches!(
                    s.branches.vapor[j],
                    BranchTag::VaporDeadBandLower | BranchTag::VaporDeadBandUpper
                ) {
                    assert_eq!(actual, VaporMode::Deadband);
                }
                let mass = if j == 0 {
                    s.projected.litter.liquid_kg_m2
                } else {
                    s.projected.litter.ice_kg_m2
                };
                if mass > 0. {
                    if incoming > 0. {
                        assert_eq!(actual, VaporMode::Incoming)
                    }
                    if outgoing > 0. {
                        assert_eq!(actual, VaporMode::Outgoing)
                    }
                }
            }
        }
    }
    #[test]
    fn native_threshold_equalities_and_neighbors_match_primitive_tags() {
        let rows = controls();
        for n in [0, 16, 34, 32] {
            let base: SupportInput = serde_json::from_value(rows["rows"][n].clone()).unwrap();
            let initial = stage(&base);
            for j in 0..2 {
                let bounds = thresholds(&initial, &base.forcing, &base.geometry, j == 1).unwrap();
                for (k, q) in bounds.into_iter().enumerate() {
                    for (which, humidity) in [(-1, q.next_down()), (0, q), (1, q.next_up())] {
                        if humidity < 0. {
                            continue;
                        }
                        let mut input = base.clone();
                        input.forcing.specific_humidity_kg_kg = humidity;
                        let s = stage(&input);
                        let tag = if k == 0 {
                            BranchTag::VaporDeadBandLower
                        } else {
                            BranchTag::VaporDeadBandUpper
                        };
                        if which == 0 {
                            assert_eq!(s.branches.vapor[j], tag);
                        } else {
                            assert_ne!(s.branches.vapor[j], tag);
                        }
                        let expected = if k == 0 && which < 0 {
                            VaporMode::Outgoing
                        } else if k == 1 && which > 0 {
                            VaporMode::Incoming
                        } else {
                            VaporMode::Deadband
                        };
                        assert_eq!(
                            mode(&s, &input.forcing, &input.geometry, j == 1).unwrap(),
                            expected
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn saturation_interval_overflow_is_unresolved() {
        let mut input: SupportInput =
            serde_json::from_value(controls()["rows"][0].clone()).unwrap();
        input.geometry.soil_layer_depths_m[0] = f64::MAX;
        assert!(saturation_bounds(&input.geometry, 0, false).is_none());
        input.geometry.soil_layer_depths_m[0] = f64::from_bits(1);
        input.geometry.soil_porosity = f64::from_bits(1);
        assert!(saturation_bounds(&input.geometry, 0, false).is_none());
    }
    #[test]
    fn dense_overflow_is_unresolved_and_proven_violation_dominates() {
        let input: SupportInput = serde_json::from_value(controls()["rows"][0].clone()).unwrap();
        let s = stage(&input);
        let mut a = s.clone();
        a.y[2] = f64::MAX;
        let mut work = WorkLedger::default();
        let result = assess(&input, [&s, &a, &s], &mut work).unwrap();
        assert_eq!(
            result.admission,
            PhysicalAdmission::DenseAdmissionUnresolved
        );
        assert!(result.rounding.is_none());
        a.y[0] = -1.;
        let result = assess(&input, [&s, &a, &s], &mut work).unwrap();
        assert_ne!(
            result.admission,
            PhysicalAdmission::DenseAdmissionUnresolved
        );
    }
    #[test]
    fn energy_receipt_overflow_cannot_admit() {
        let input: SupportInput = serde_json::from_value(controls()["rows"][0].clone()).unwrap();
        let s = stage(&input);
        let mut a = s.clone();
        let i = a.receipt_names.iter().position(|x| *x == "q_sw").unwrap();
        a.receipts[i] = f64::MAX;
        let result = assess(&input, [&s, &a, &s], &mut WorkLedger::default()).unwrap();
        assert_eq!(
            result.admission,
            PhysicalAdmission::DenseAdmissionUnresolved
        );
    }
}
