//! Private EXP-005 litter gross-phase reconstruction analysis.
//!
//! It is deliberately not fixed-support admission or event replay.  It exposes
//! root evidence and uncertainty to the later controller/closure owner.
#![allow(dead_code)] // Deliberately private until controller integration.
use crate::{
    adaptive_dense::{
        isolate_event_counted, BoundaryKey, BoundaryKind, EventOwner, EventPolynomial,
        RootEnclosure, RootIsolation, RootWork,
    },
    interval::{Poly, I},
    SupportError,
};

#[derive(Clone, Copy, Debug)]
pub(crate) struct LitterGrossInput {
    pub mass_nodes_kg_m2: [f64; 3],
    pub enthalpy_nodes_j_m2: [f64; 3],
    pub duration_s: f64,
    pub liquid_vapor_stage_rates_kg_m2_s: [f64; 2],
    pub latent_heat_j_kg: f64,
    pub canonical_w_start_kg_m2: f64,
}

#[derive(Clone, Debug)]
pub(crate) enum LitterGrossAnalysis {
    Gross {
        melt_kg_m2: I,
        freeze_kg_m2: I,
        roots: Vec<RootEnclosure>,
    },
    Uncertain {
        roots: Vec<RootEnclosure>,
    },
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct LitterGrossWork {
    pub(crate) root_brackets: u16,
    pub(crate) root_bisections: u16,
}

#[derive(Clone, Copy)]
enum PhaseBoundary {
    EnthalpyZero,
    LiquidCapacity,
}
#[derive(Clone, Copy)]
struct TaggedRoot {
    theta: I,
    boundary: PhaseBoundary,
    enclosure: RootEnclosure,
}

fn nonfinite() -> SupportError {
    SupportError::NonFinite {
        operand: "adaptive_litter_gross",
    }
}
fn sign(value: I) -> Option<i8> {
    if value.lo > 0.0 {
        Some(1)
    } else if value.hi < 0.0 {
        Some(-1)
    } else {
        None
    }
}
fn theta(root: RootEnclosure, duration_s: f64) -> Result<I, SupportError> {
    if root.lo_s < 0. || root.hi_s > duration_s || root.lo_s > root.hi_s {
        return Err(SupportError::InvalidInput {
            field: "litter_root_support",
        });
    }
    if root.lo_s == duration_s && root.hi_s == duration_s {
        return Ok(I::p(1.0));
    }
    let theta = I {
        lo: root.lo_s,
        hi: root.hi_s,
    }
    .div(I::p(duration_s));
    if theta.valid() {
        // Intersect an outward ratio with the already proved support domain.
        // This does not alter any physical state or root occurrence.
        Ok(I {
            lo: theta.lo.max(0.),
            hi: theta.hi.min(1.),
        })
    } else {
        Err(nonfinite())
    }
}
fn gap_is_empty(left_hi_s: f64, right_lo_s: f64) -> Option<bool> {
    if left_hi_s > right_lo_s {
        None
    } else {
        Some(left_hi_s == right_lo_s)
    }
}
fn roots(
    event: EventPolynomial,
    duration_s: f64,
    tolerance_s: f64,
    theta_limit: f64,
    key: BoundaryKey,
    boundary: PhaseBoundary,
    work: &mut LitterGrossWork,
) -> Result<Result<Vec<TaggedRoot>, Vec<RootEnclosure>>, SupportError> {
    let mut actual = RootWork::default();
    let result = isolate_event_counted(event, duration_s, tolerance_s, key, 64, &mut actual);
    work.root_brackets = work.root_brackets.saturating_add(actual.brackets);
    work.root_bisections = work.root_bisections.saturating_add(actual.bisections);
    let found = match result? {
        RootIsolation::Inactive => return Ok(Ok(Vec::new())),
        RootIsolation::Roots(found) => found,
        RootIsolation::EndpointRequiresRearm { later_roots, .. } => later_roots,
        RootIsolation::Uncertain { .. } => return Ok(Err(Vec::new())),
    };
    let mut tagged = Vec::new();
    for enclosure in &found {
        let t = theta(*enclosure, duration_s)?;
        let width = I::p(t.hi).sub(I::p(t.lo));
        if !width.valid() {
            return Err(nonfinite());
        }
        if width.hi > theta_limit {
            return Ok(Err(found));
        }
        tagged.push(TaggedRoot {
            theta: t,
            boundary,
            enclosure: *enclosure,
        });
    }
    Ok(Ok(tagged))
}

/// Reconstruct gross melt/freeze as total variation of C only on certified
/// mixed pieces. Pure ice/liquid pieces contribute exactly zero gross phase.
pub(crate) fn analyse_litter_gross(
    input: LitterGrossInput,
    work: &mut LitterGrossWork,
) -> Result<LitterGrossAnalysis, SupportError> {
    if !input.duration_s.is_finite()
        || input.duration_s <= 0.0
        || !input.latent_heat_j_kg.is_finite()
        || input.latent_heat_j_kg <= 0.0
        || !input.canonical_w_start_kg_m2.is_finite()
        || input
            .mass_nodes_kg_m2
            .iter()
            .chain(input.enthalpy_nodes_j_m2.iter())
            .chain(input.liquid_vapor_stage_rates_kg_m2_s.iter())
            .any(|value| !value.is_finite())
        || input.mass_nodes_kg_m2.iter().any(|mass| *mass < 0.0)
    {
        return Err(nonfinite());
    }
    if input.mass_nodes_kg_m2[0] == 0.0 && input.enthalpy_nodes_j_m2[0] == 0.0 {
        return Err(SupportError::InvalidInput {
            field: "adaptive_litter_dry_nondifferentiable",
        });
    }
    let mass = Poly::adaptive_nodes(input.mass_nodes_kg_m2);
    let enthalpy = Poly::adaptive_nodes(input.enthalpy_nodes_j_m2);
    let h_over_lf = Poly {
        c: enthalpy
            .c
            .map(|coefficient| coefficient.div(I::p(input.latent_heat_j_kg))),
    };
    // Construct the actual mixed-branch C polynomial before root isolation so
    // its outward derivative supplies the required root-width certificate.
    let [rate_1, rate_2] = input.liquid_vapor_stage_rates_kg_m2_s.map(I::p);
    let duration = I::p(input.duration_s);
    let a1 = duration.mul(rate_1.mul(I::p(1.5)).add(rate_2.mul(I::p(-0.5))));
    let a2 = duration.mul(rate_1.mul(I::p(-0.75)).add(rate_2.mul(I::p(0.75))));
    let c = h_over_lf
        .sub(Poly {
            c: [I::p(0.0), a1, a2],
        })
        .sub(Poly::constant(input.canonical_w_start_kg_m2));
    let derivative = c.c[1].add(c.c[2].mul(I { lo: 0., hi: 2. }));
    if !derivative.valid() {
        return Err(nonfinite());
    }
    let l = derivative.lo.abs().max(derivative.hi.abs());
    if !l.is_finite() {
        return Err(nonfinite());
    }
    // Four roots at most (two quadratic boundaries). Each gets floor/8,
    // leaving half the closure floor for other uncertainty. Final whole
    // scalar/interval closure remains independently mandatory.
    let budget = 1e-9_f64 / 8.;
    let theta_limit = if l <= budget {
        1.
    } else {
        (budget / l).next_down()
    };
    if !theta_limit.is_finite() {
        return Err(nonfinite());
    }
    if theta_limit <= 0. {
        return Ok(LitterGrossAnalysis::Uncertain { roots: Vec::new() });
    }
    // Half the requested width reserves rounding room for time->theta.
    // The actual outward width is still checked after isolation.
    let tolerance_s = (theta_limit * (input.duration_s * 0.5))
        .next_down()
        .min(1e-6);
    if !tolerance_s.is_finite() {
        return Err(nonfinite());
    }
    if tolerance_s <= 0. {
        return Ok(LitterGrossAnalysis::Uncertain { roots: Vec::new() });
    }

    let h_key = BoundaryKey::new(EventOwner::Litter, BoundaryKind::EnthalpyZero)?;
    let capacity_key = BoundaryKey::new(EventOwner::Litter, BoundaryKind::LiquidCapacity)?;
    let h_roots = roots(
        EventPolynomial::from_nodes(input.enthalpy_nodes_j_m2)?,
        input.duration_s,
        tolerance_s,
        theta_limit,
        h_key,
        PhaseBoundary::EnthalpyZero,
        work,
    )?;
    let capacity_roots = roots(
        EventPolynomial::from_capacity_nodes(
            input.enthalpy_nodes_j_m2,
            input.mass_nodes_kg_m2,
            input.latent_heat_j_kg,
        )?,
        input.duration_s,
        tolerance_s,
        theta_limit,
        capacity_key,
        PhaseBoundary::LiquidCapacity,
        work,
    )?;
    let mut visible_roots = Vec::new();
    let (mut h_roots, mut capacity_roots) = match (h_roots, capacity_roots) {
        (Ok(h_roots), Ok(capacity_roots)) => (h_roots, capacity_roots),
        (Ok(h_roots), Err(_)) => {
            visible_roots.extend(h_roots.iter().map(|root| root.enclosure));
            return Ok(LitterGrossAnalysis::Uncertain {
                roots: visible_roots,
            });
        }
        (Err(_), Ok(capacity_roots)) => {
            visible_roots.extend(capacity_roots.iter().map(|root| root.enclosure));
            return Ok(LitterGrossAnalysis::Uncertain {
                roots: visible_roots,
            });
        }
        (Err(_), Err(_)) => {
            return Ok(LitterGrossAnalysis::Uncertain {
                roots: visible_roots,
            })
        }
    };
    visible_roots.extend(h_roots.iter().map(|root| root.enclosure));
    visible_roots.extend(capacity_roots.iter().map(|root| root.enclosure));
    h_roots.append(&mut capacity_roots);
    reconstruct_litter_partition(input, mass, h_over_lf, c, h_roots, visible_roots)
}

fn reconstruct_litter_partition(
    input: LitterGrossInput,
    mass: Poly,
    h_over_lf: Poly,
    c: Poly,
    mut h_roots: Vec<TaggedRoot>,
    visible_roots: Vec<RootEnclosure>,
) -> Result<LitterGrossAnalysis, SupportError> {
    h_roots.sort_by(|left, right| left.theta.lo.total_cmp(&right.theta.lo));
    if h_roots
        .windows(2)
        .any(|pair| pair[0].enclosure.hi_s > pair[1].enclosure.lo_s)
    {
        return Ok(LitterGrossAnalysis::Uncertain {
            roots: visible_roots,
        });
    }

    // A(theta) is the cumulative net liquid-vapor transfer through the two
    // actual Radau stage rates, not an endpoint netted phase receipt.
    if c.c.iter().any(|coefficient| !coefficient.valid())
        || mass.c.iter().any(|coefficient| !coefficient.valid())
    {
        return Err(nonfinite());
    }
    let start_h = h_over_lf.at(I::p(0.0));
    let start_capacity = start_h.sub(mass.at(I::p(0.0)));
    let expected_start_w = if input.enthalpy_nodes_j_m2[0] == 0.0 {
        0.0
    } else if input.enthalpy_nodes_j_m2[0] == input.latent_heat_j_kg * input.mass_nodes_kg_m2[0] {
        input.mass_nodes_kg_m2[0]
    } else {
        match (sign(start_h), sign(start_capacity)) {
            (Some(-1), _) => 0.0,
            (_, Some(1)) => input.mass_nodes_kg_m2[0],
            (Some(1), Some(-1)) => input.enthalpy_nodes_j_m2[0] / input.latent_heat_j_kg,
            _ => {
                return Ok(LitterGrossAnalysis::Uncertain {
                    roots: visible_roots,
                })
            }
        }
    };
    if input.canonical_w_start_kg_m2 != expected_start_w {
        return Ok(LitterGrossAnalysis::Uncertain {
            roots: visible_roots,
        });
    }

    let mut points = vec![(I::p(0.), I::p(0.))];
    for root in &h_roots {
        points.push((
            root.theta,
            I {
                lo: root.enclosure.lo_s,
                hi: root.enclosure.hi_s,
            },
        ));
    }
    points.push((I::p(1.), I::p(input.duration_s)));
    let mut melt = I::p(0.0);
    let mut freeze = I::p(0.0);
    // A finite root enclosure is not discarded: only a certified monotone C
    // across it supplies an outward total-variation contribution.
    for root in &h_roots {
        if root.theta.lo == root.theta.hi {
            continue;
        }
        let derivative = c.c[1].add(c.c[2].mul(root.theta.mul(I::p(2.0))));
        let Some(direction) = sign(derivative) else {
            return Ok(LitterGrossAnalysis::Uncertain {
                roots: visible_roots,
            });
        };
        let delta = c.at(I::p(root.theta.hi)).sub(c.at(I::p(root.theta.lo)));
        if !delta.valid() {
            return Err(nonfinite());
        }
        if delta.zero() {
            continue;
        }
        // The phase boundary lies somewhere in this enclosure. Its mixed-only
        // share is bounded by the full monotone C variation, never treated as
        // a midpoint/exact crossing.
        let bound = if direction > 0 {
            I {
                lo: 0.0,
                hi: delta.hi.max(0.0),
            }
        } else {
            I {
                lo: 0.0,
                hi: (-delta.lo).max(0.0),
            }
        };
        if direction > 0 {
            melt = melt.add(bound)
        } else {
            freeze = freeze.add(bound)
        }
    }
    for pair in points.windows(2) {
        let ((left, left_time), (right, right_time)) = (pair[0], pair[1]);
        if gap_is_empty(left_time.hi, right_time.lo) == Some(true) {
            // Root-enclosure variation was accumulated above. No open gap
            // remains here, and neither root nor variation is discarded.
            continue;
        }
        if gap_is_empty(left_time.hi, right_time.lo).is_none() || left.hi > right.lo {
            return Ok(LitterGrossAnalysis::Uncertain {
                roots: visible_roots,
            });
        }
        let midpoint = I::p(left.hi + (right.lo - left.hi) * 0.5);
        let h_sign = sign(h_over_lf.at(midpoint));
        let capacity_sign = sign(h_over_lf.sub(mass).at(midpoint));
        let mixed = matches!((h_sign, capacity_sign), (Some(1), Some(-1)));
        let pure = matches!((h_sign, capacity_sign), (Some(-1), _) | (_, Some(1)));
        if !mixed && !pure {
            return Ok(LitterGrossAnalysis::Uncertain {
                roots: visible_roots,
            });
        }
        if !mixed {
            continue;
        }
        if c.c[1].zero() && c.c[2].zero() {
            continue;
        }
        let mut c_points = vec![left, right];
        let derivative = c.c[1].add(c.c[2].mul(I { lo: 0.0, hi: 2.0 }));
        if !derivative.valid() {
            return Err(nonfinite());
        }
        if sign(derivative).is_none() && sign(c.c[2]).is_some() {
            let vertex = c.c[1].neg().div(c.c[2].mul(I::p(2.0)));
            if !vertex.valid() {
                return Err(nonfinite());
            }
            if vertex.hi >= left.lo && vertex.lo <= right.hi {
                if vertex.lo <= left.hi || vertex.hi >= right.lo {
                    return Ok(LitterGrossAnalysis::Uncertain {
                        roots: visible_roots,
                    });
                }
                c_points.push(vertex);
                c_points.sort_by(|a, b| a.lo.total_cmp(&b.lo));
            }
        } else if sign(derivative).is_none() && !c.c[2].zero() {
            return Ok(LitterGrossAnalysis::Uncertain {
                roots: visible_roots,
            });
        }
        let c_values: Result<Vec<_>, _> = c_points
            .into_iter()
            .map(|point| {
                let value = c.at(point);
                if value.valid() {
                    Ok(value)
                } else {
                    Err(nonfinite())
                }
            })
            .collect();
        for pair in c_values?.windows(2) {
            let delta = pair[1].sub(pair[0]);
            if delta.zero() {
                continue;
            }
            match sign(delta) {
                Some(1) => melt = melt.add(delta),
                Some(-1) => freeze = freeze.add(delta.neg()),
                None => {
                    return Ok(LitterGrossAnalysis::Uncertain {
                        roots: visible_roots,
                    })
                }
                _ => unreachable!(),
            }
        }
    }
    if !melt.valid() || !freeze.valid() {
        return Err(nonfinite());
    }
    Ok(LitterGrossAnalysis::Gross {
        melt_kg_m2: melt,
        freeze_kg_m2: freeze,
        roots: visible_roots,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input(mass: [f64; 3], h_over_lf: [f64; 3], rates: [f64; 2]) -> LitterGrossInput {
        LitterGrossInput {
            mass_nodes_kg_m2: mass,
            enthalpy_nodes_j_m2: h_over_lf,
            duration_s: 1.0,
            liquid_vapor_stage_rates_kg_m2_s: rates,
            latent_heat_j_kg: 1.0,
            canonical_w_start_kg_m2: if h_over_lf[0] < 0.0 {
                0.0
            } else if h_over_lf[0] > mass[0] {
                mass[0]
            } else {
                h_over_lf[0]
            },
        }
    }
    fn gross(input: LitterGrossInput) -> (I, I) {
        match analyse_litter_gross(input, &mut LitterGrossWork::default()).unwrap() {
            LitterGrossAnalysis::Gross {
                melt_kg_m2,
                freeze_kg_m2,
                ..
            } => (melt_kg_m2, freeze_kg_m2),
            other => panic!("unexpected {other:?}"),
        }
    }
    fn contains(value: I, expected: f64) {
        assert!(
            value.lo <= expected && value.hi >= expected,
            "{value:?} excludes {expected}"
        );
    }
    #[test]
    fn five_piecewise_controls() {
        let (melt, freeze) = gross(input(
            [1.0, 1.0, 1.0],
            [-0.25, 1.0 / 12.0, 0.75],
            [0.0, 0.0],
        ));
        contains(melt, 0.75);
        contains(freeze, 0.0);
        let (melt, freeze) = gross(input(
            [1.0, 1.0, 1.0],
            [0.2, 0.6444444444444444, 0.2],
            [0.0, 0.0],
        ));
        contains(melt, 0.5);
        contains(freeze, 0.5);
        let (melt, freeze) = gross(input(
            [1.0, 1.0, 1.0],
            [0.8, 1.1555555555555554, 0.8],
            [0.0, 0.0],
        ));
        contains(melt, 0.2);
        contains(freeze, 0.2);
        let (melt, freeze) = gross(input(
            [1.0, 1.0333333333333334, 1.3],
            [0.2, 0.6444444444444444, 0.2],
            [0.2, 0.6],
        ));
        contains(melt, 1.0 / 2.3);
        contains(freeze, 0.3 + 1.0 / 2.3);
        let (melt, freeze) = gross(input(
            [1.0, 1.0333333333333334, 1.1],
            [0.8, 1.1555555555555554, 0.8],
            [0.1, 0.1],
        ));
        contains(melt, 0.2);
        contains(freeze, 0.3);
    }
    #[test]
    fn nonfinite_and_unresolved_are_visible() {
        assert!(matches!(
            analyse_litter_gross(
                input([f64::NAN, 1., 1.], [0., 0., 0.], [0., 0.]),
                &mut LitterGrossWork::default()
            ),
            Err(SupportError::NonFinite { .. })
        ));
        let result = analyse_litter_gross(
            input([1., 1., 1.], [0., 0., 0.], [0., 0.]),
            &mut LitterGrossWork::default(),
        )
        .unwrap();
        assert!(matches!(result, LitterGrossAnalysis::Uncertain { .. }));
    }
    #[test]
    fn retained_fixture_controls_are_consumed() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../../inputs/piecewise-gross-controls.json"))
                .unwrap();
        for row in fixture["litter"].as_array().unwrap() {
            let array =
                |name: &str| -> [f64; 3] { serde_json::from_value(row[name].clone()).unwrap() };
            let rates: [f64; 2] =
                serde_json::from_value(row["net_liquid_vapor_stage_rates"].clone()).unwrap();
            let result = gross(LitterGrossInput {
                mass_nodes_kg_m2: array("mass"),
                enthalpy_nodes_j_m2: array("enthalpy_over_Lf"),
                duration_s: 1.0,
                liquid_vapor_stage_rates_kg_m2_s: rates,
                latent_heat_j_kg: 1.0,
                canonical_w_start_kg_m2: row["canonical_w_start"].as_f64().unwrap(),
            });
            contains(result.0, row["melt"].as_f64().unwrap());
            contains(result.1, row["freeze"].as_f64().unwrap());
        }
    }
    #[test]
    fn exact_endpoint_roots_and_zero_variation_are_not_uncertain() {
        for case in [
            input([1.0, 1.0, 1.0], [0.2, 0.13333333333333333, 0.0], [0.0, 0.0]),
            input(
                [0.5, 0.6666666666666666, 1.0],
                [0.2, 0.4666666666666667, 1.0],
                [0.0, 0.0],
            ),
            input([1.0, 1.0, 1.0], [0.2, 0.2, 0.2], [0.0, 0.0]),
            input([1.0, 1.0, 1.0], [-0.2, -0.2, -0.2], [0.0, 0.0]),
            input([1.0, 1.0, 1.0], [1.2, 1.2, 1.2], [0.0, 0.0]),
        ] {
            match analyse_litter_gross(case, &mut LitterGrossWork::default()).unwrap() {
                LitterGrossAnalysis::Gross { .. } => {}
                other => panic!("{other:?}"),
            }
        }
        for case in [
            input([1.0, 1.0, 1.0], [0.2, 0.2, 0.2], [0.0, 0.0]),
            input([1.0, 1.0, 1.0], [-0.2, -0.2, -0.2], [0.0, 0.0]),
            input([1.0, 1.0, 1.0], [1.2, 1.2, 1.2], [0.0, 0.0]),
        ] {
            let (melt, freeze) = gross(case);
            contains(melt, 0.0);
            contains(freeze, 0.0);
        }
    }

    #[test]
    fn prospective_zero_width_endpoint_gaps_retain_root_variation() {
        let mut case = input([1.; 3], [-0.25, 1. / 12., 0.75], [0.; 2]);
        case.duration_s = 1e-9;
        match analyse_litter_gross(case, &mut LitterGrossWork::default()).unwrap() {
            LitterGrossAnalysis::Gross {
                melt_kg_m2,
                freeze_kg_m2,
                roots,
            } => {
                assert_eq!(roots.len(), 1);
                assert!(roots[0].lo_s > 0. && roots[0].hi_s < case.duration_s);
                assert!(roots[0].hi_s - roots[0].lo_s <= 1e-6);
                contains(melt_kg_m2, 0.75);
                contains(freeze_kg_m2, 0.);
                assert!(melt_kg_m2.hi > 0.);
            }
            other => panic!("zero-width open gaps are empty: {other:?}"),
        }
    }
    #[test]
    fn actual_litter_analysis_retains_two_boundary_identities_and_variation() {
        // These are actual Radau nodes (0, 1/3, 1): H/Lf crosses zero at
        // theta=.4 and H/Lf-M crosses capacity at theta=.6. The tiny time
        // scale keeps this in the same production partition path while the
        // derivative certificate narrows its two identities enough to return
        // Gross rather than an overlap-driven Uncertain result.
        let mut case = input(
            [2e-10; 3],
            [-4e-10, (-0.4 + 1. / 3.) * 1e-9, 6e-10],
            [0.; 2],
        );
        case.duration_s = 1e-9;
        case.canonical_w_start_kg_m2 = 0.;
        match analyse_litter_gross(case, &mut LitterGrossWork::default()).unwrap() {
            LitterGrossAnalysis::Gross {
                melt_kg_m2, roots, ..
            } => {
                assert_eq!(roots.len(), 2);
                assert_ne!(roots[0].key, roots[1].key);
                assert!(roots[0].hi_s <= roots[1].lo_s);
                contains(melt_kg_m2, 2e-10);
                assert!(melt_kg_m2.hi > 0.);
            }
            other => panic!("actual touching partition must remain gross: {other:?}"),
        }
    }
    #[test]
    fn root_precision_is_certified_after_outward_conversion() {
        let mut case = input([1.; 3], [-0.25, 1. / 12., 0.75], [0.; 2]);
        case.duration_s = 0.001405;
        let mut work = LitterGrossWork::default();
        let result = analyse_litter_gross(case, &mut work).unwrap();
        let LitterGrossAnalysis::Gross {
            roots, melt_kg_m2, ..
        } = result
        else {
            panic!("precision unresolved")
        };
        for root in roots {
            let t = theta(root, case.duration_s).unwrap();
            assert!(I::p(t.hi).sub(I::p(t.lo)).hi <= (1e-9_f64 / 8.).next_down());
        }
        assert!(work.root_bisections > 20);
        contains(melt_kg_m2, 0.75);
    }
    #[test]
    fn touching_time_partition_retains_both_roots() {
        let key = BoundaryKey::new(EventOwner::Litter, BoundaryKind::EnthalpyZero).unwrap();
        let other = BoundaryKey::new(EventOwner::Litter, BoundaryKind::LiquidCapacity).unwrap();
        let a = RootEnclosure {
            lo_s: 0.1,
            hi_s: 0.3,
            key,
            direction: 1,
        };
        let b = RootEnclosure {
            lo_s: 0.3,
            hi_s: 0.6,
            key: other,
            direction: 1,
        };
        let ta = theta(a, 0.9).unwrap();
        let tb = theta(b, 0.9).unwrap();
        assert!(ta.hi > tb.lo, "independent ratios overlap");
        assert_eq!(gap_is_empty(a.hi_s, b.lo_s), Some(true));
        assert_eq!(gap_is_empty(a.hi_s, b.lo_s.next_down()), None);
        assert_eq!(gap_is_empty(a.hi_s, b.lo_s.next_up()), Some(false));
        assert_ne!(a.key, b.key);
        let c = Poly {
            c: [I::p(0.), I::p(1.), I::p(0.)],
        };
        for t in [ta, tb] {
            assert!(c.at(I::p(t.hi)).sub(c.at(I::p(t.lo))).lo > 0.);
        }
    }

    #[test]
    fn production_partition_retains_exact_touching_roots_and_rejects_overlap() {
        let mut case = input(
            [4e-13; 3],
            [-9.8e-12, (2. / 3. - 0.98) * 1e-11, 1.02e-11],
            [0.; 2],
        );
        case.duration_s = 1e-9;
        let h = Poly::adaptive_nodes(case.enthalpy_nodes_j_m2);
        let mass = Poly::adaptive_nodes(case.mass_nodes_kg_m2);
        let keys = [
            BoundaryKey::new(EventOwner::Litter, BoundaryKind::EnthalpyZero).unwrap(),
            BoundaryKey::new(EventOwner::Litter, BoundaryKind::LiquidCapacity).unwrap(),
        ];
        let original = vec![
            RootEnclosure {
                key: keys[0],
                direction: 1,
                lo_s: 0.25e-9,
                hi_s: 0.5e-9,
            },
            RootEnclosure {
                key: keys[1],
                direction: 1,
                lo_s: 0.5e-9,
                hi_s: 0.75e-9,
            },
        ];
        for overlap in [false, true] {
            let mut roots = original.clone();
            if overlap {
                roots[0].hi_s = roots[0].hi_s.next_up();
            }
            let tagged = roots
                .iter()
                .enumerate()
                .map(|(i, r)| TaggedRoot {
                    theta: theta(*r, case.duration_s).unwrap(),
                    boundary: if i == 0 {
                        PhaseBoundary::EnthalpyZero
                    } else {
                        PhaseBoundary::LiquidCapacity
                    },
                    enclosure: *r,
                })
                .collect();
            let result =
                reconstruct_litter_partition(case, mass, h, h, tagged, roots.clone()).unwrap();
            if overlap {
                assert!(matches!(result, LitterGrossAnalysis::Uncertain { .. }));
            } else {
                let LitterGrossAnalysis::Gross {
                    melt_kg_m2,
                    freeze_kg_m2,
                    roots: retained,
                } = result
                else {
                    panic!("exact touching partition rejected")
                };
                assert_eq!(retained.len(), 2);
                assert_ne!(retained[0].key, retained[1].key);
                assert_eq!(retained[0].hi_s, retained[1].lo_s);
                contains(melt_kg_m2, case.mass_nodes_kg_m2[0]);
                contains(freeze_kg_m2, 0.);
                // Each separately accumulated root gap spans ~5e-12 kg.
                assert!(melt_kg_m2.hi > 9e-12, "both root variations retained");
            }
        }
    }
}
