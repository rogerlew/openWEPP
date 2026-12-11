//! Private EXP-005 soil gross-phase and threshold-event reconstruction.
#![allow(dead_code)]
use crate::{
    adaptive_dense::{
        isolate_event_counted_with_interior_roots, BoundaryKey, BoundaryKind, EventOwner,
        EventPolynomial, RootEnclosure, RootIsolation, RootWork,
    },
    caloric::{adaptive_inverse_counted as inverse_counted, fields, LF, TF},
    interval::{Poly, I},
    GeometryInput, SupportError,
};

#[derive(Clone, Debug)]
pub(crate) struct SoilGrossInput {
    pub geometry: GeometryInput,
    pub layer: usize,
    pub enthalpy_nodes_j_m2: [f64; 3],
    pub duration_s: f64,
}
#[derive(Clone, Debug)]
pub(crate) enum SoilGrossAnalysis {
    Gross {
        melt_kg_m2: I,
        freeze_kg_m2: I,
        roots: Vec<RootEnclosure>,
        inverse_iterations: u16,
    },
    Uncertain {
        roots: Vec<RootEnclosure>,
        inverse_iterations: u16,
    },
}
/// Charged by every root isolation and inverse call, including a later typed
/// failure. The caller owns this ledger across the enclosing support attempt.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct SoilGrossWork {
    pub(crate) scalar_probes: u16,
    pub(crate) root_isolations: u16,
    pub(crate) root_brackets: u16,
    pub(crate) root_bisections: u16,
    pub(crate) inverse_calls: u16,
    pub(crate) inverse_iterations: u16,
    pub(crate) threshold_bisections: u16,
}
#[derive(Clone, Copy)]
struct Point {
    theta: I,
    h: I,
    water: Option<I>,
    vertex: bool,
}
#[derive(Clone, Copy, Debug)]
struct Threshold {
    h: I,
    water: I,
    temperatures: [f64; 2],
    sides: [bool; 2],
}
// Used only after the complete vertex/threshold partition is certified.
fn same_point_h(left: Point, right: Point) -> bool {
    left.h.lo == left.h.hi
        && right.h.lo == right.h.hi
        && left.h.lo.to_bits() == right.h.lo.to_bits()
}
fn forward(
    g: &GeometryInput,
    layer: usize,
    t: f64,
    work: &mut SoilGrossWork,
) -> Result<(f64, f64, f64), SupportError> {
    work.scalar_probes += 1;
    fields(g, layer, t)
}
fn nf() -> SupportError {
    SupportError::NonFinite {
        operand: "adaptive_soil_gross",
    }
}
fn sign(x: I) -> Option<i8> {
    if x.lo > 0. {
        Some(1)
    } else if x.hi < 0. {
        Some(-1)
    } else {
        None
    }
}
fn capped_at_bound(
    g: &GeometryInput,
    layer: usize,
    t: f64,
    work: &mut SoilGrossWork,
) -> Result<bool, SupportError> {
    work.scalar_probes += 1;
    if !t.is_finite() || !(250.0..=320.0).contains(&t) {
        return Err(nf());
    }
    if t >= TF {
        Ok(true)
    } else {
        cold_predicate(g, layer, t, DerivedPredicate::Cap)
    }
}
fn water(
    g: &GeometryInput,
    layer: usize,
    h: I,
    work: &mut SoilGrossWork,
) -> Result<I, SupportError> {
    if !h.valid() {
        return Err(nf());
    }
    // Tf is an independent canonical source identity.  This is not a cap-H
    // equality shortcut: every H on this side is all liquid by the forward law.
    let h_tf = forward(g, layer, TF, work)?.0;
    if h.lo >= h_tf {
        return Ok(I::p(g.soil_total_water_kg_m2[layer]));
    }
    // Never infer the capped branch from a rounded H equality.  The canonical
    // inverse/forward pair owns both endpoint classifications.
    work.inverse_calls += 1;
    let lo_inverse = inverse_counted(g, layer, h.lo, &mut work.inverse_iterations)?;
    work.inverse_calls += 1;
    let hi_inverse = inverse_counted(g, layer, h.hi, &mut work.inverse_iterations)?;
    if lo_inverse.temperature_lo_k > hi_inverse.temperature_hi_k {
        return Err(nf());
    }
    let lower_capped = capped_at_bound(g, layer, lo_inverse.temperature_lo_k, work)?;
    let upper_capped = capped_at_bound(g, layer, hi_inverse.temperature_hi_k, work)?;
    if lower_capped && upper_capped {
        // Actual canonical predicates at both inverse extremes, not W==M or
        // a rounded threshold-H equality, certify the whole constant plateau.
        return Ok(I::p(g.soil_total_water_kg_m2[layer]));
    }
    let lo = forward(g, layer, lo_inverse.temperature_lo_k, work)?.1;
    let hi = forward(g, layer, hi_inverse.temperature_hi_k, work)?.1;
    if !lo.is_finite() || !hi.is_finite() || lo > hi {
        return Err(nf());
    }
    Ok(I {
        lo: lo.next_down(),
        hi: hi.next_up(),
    })
}
fn root_nodes(
    event: EventPolynomial,
    duration: f64,
    layer: usize,
    kind: BoundaryKind,
    work: &mut SoilGrossWork,
) -> Result<Result<Vec<RootEnclosure>, ()>, SupportError> {
    let key = BoundaryKey::new(EventOwner::SoilLayer(layer as u8), kind)?;
    let mut counted = RootWork::default();
    let result = isolate_event_counted_with_interior_roots(
        event,
        duration,
        1e-6,
        key,
        64,
        true,
        &mut counted,
    );
    work.root_brackets = work.root_brackets.saturating_add(counted.brackets);
    work.root_bisections = work.root_bisections.saturating_add(counted.bisections);
    match result? {
        RootIsolation::Inactive => Ok(Ok(Vec::new())),
        RootIsolation::Roots(v) => Ok(Ok(v)),
        RootIsolation::EndpointRequiresRearm { later_roots, .. } => Ok(Ok(later_roots)),
        RootIsolation::Uncertain { .. } => Ok(Err(())),
    }
}
#[derive(Clone, Copy)]
enum DerivedPredicate {
    Cap,
    Dry,
}
/// Exact scalar operation order of the forward cold-soil branch.  This is
/// intentionally predicate based: neither rounded W==M nor a powf H estimate
/// is a threshold certificate.
fn cold_predicate(
    g: &GeometryInput,
    layer: usize,
    t: f64,
    which: DerivedPredicate,
) -> Result<bool, SupportError> {
    if !t.is_finite() || !(250.0..TF).contains(&t) {
        return Err(nf());
    }
    let m = g.soil_total_water_kg_m2[layer];
    let capacity = 1000.0 * g.soil_layer_depths_m[layer] * g.soil_porosity;
    let x = LF * (TF - t) / (9.80616 * t * g.soil_saturated_suction_m);
    let logcap = capacity.ln() - x.ln() / g.soil_clapp_hornberger_b;
    let capped = logcap >= m.ln();
    if !logcap.is_finite() || !m.is_finite() || m <= 0.0 {
        return Err(nf());
    }
    if matches!(which, DerivedPredicate::Cap) {
        return Ok(capped);
    }
    let water = if capped { m } else { logcap.exp() };
    let ice = m - water;
    let sr = (water / (1000.0 * g.soil_layer_depths_m[layer])
        + ice / (917.0 * g.soil_layer_depths_m[layer]))
        / g.soil_porosity;
    if !water.is_finite() || !ice.is_finite() || !sr.is_finite() {
        return Err(nf());
    }
    if water < 0. || ice < 0. || !(0. ..=1.).contains(&sr) {
        // This is a hypothetical threshold-search probe, not a certified
        // actual-path point. It cannot establish a physical state violation.
        return Err(SupportError::ThresholdUnresolved { layer });
    }
    Ok(sr <= 1e-7)
}
fn threshold_hull(
    g: &GeometryInput,
    layer: usize,
    lo: f64,
    hi: f64,
    work: &mut SoilGrossWork,
) -> Result<Threshold, SupportError> {
    let (h0, w0, _) = forward(g, layer, lo, work)?;
    let (h1, w1, _) = forward(g, layer, hi, work)?;
    let m = g.soil_total_water_kg_m2[layer];
    if !h0.is_finite() || !h1.is_finite() || !w0.is_finite() || !w1.is_finite() {
        return Err(nf());
    }
    if w0 < 0. || w0 > w1 || w1 > m || h0 > h1 {
        return Err(SupportError::InvalidInput {
            field: "threshold_monotonicity",
        });
    }
    let water = I { lo: w0, hi: w1 };
    let dt = I { lo, hi }.sub(I::p(TF));
    let cd = I::p(g.soil_layer_depths_m[layer])
        .mul(I::p(1.).sub(I::p(g.soil_porosity)))
        .mul(I::p(g.soil_solid_volumetric_heat_capacity_j_m3_k));
    let h = cd
        .mul(dt)
        .add(I::p(m).sub(water).mul(I::p(crate::caloric::CI)).mul(dt))
        .add(water.mul(I::p(LF).add(I::p(crate::caloric::CW).mul(dt))));
    if !h.valid() {
        return Err(nf());
    }
    Ok(Threshold {
        h: I {
            lo: h.lo.min(h0).min(h1),
            hi: h.hi.max(h0).max(h1),
        },
        water,
        temperatures: [lo, hi],
        sides: [false, true],
    })
}
fn bracket_threshold(
    g: &GeometryInput,
    layer: usize,
    which: DerivedPredicate,
    work: &mut SoilGrossWork,
) -> Result<Option<Threshold>, SupportError> {
    bracket_threshold_bounded(g, layer, which, work, 96, 1e-13)
}
fn bracket_threshold_on_path(
    g: &GeometryInput,
    layer: usize,
    which: DerivedPredicate,
    h_range: I,
    work: &mut SoilGrossWork,
) -> Result<Option<Threshold>, SupportError> {
    if !h_range.valid() {
        return Err(nf());
    }
    let h250 = forward(g, layer, 250., work)?.0;
    let htf = forward(g, layer, TF, work)?.0;
    let lo_h = h_range.lo.max(h250);
    let hi_h = h_range.hi.min(htf.next_down());
    if lo_h > hi_h {
        return Ok(None);
    }
    work.inverse_calls += 1;
    let lo = inverse_counted(g, layer, lo_h, &mut work.inverse_iterations)?
        .temperature_lo_k
        .max(250.);
    work.inverse_calls += 1;
    let hi = inverse_counted(g, layer, hi_h, &mut work.inverse_iterations)?
        .temperature_hi_k
        .min(TF.next_down());
    if !lo.is_finite() || !hi.is_finite() || lo > hi {
        return Err(SupportError::ThresholdUnresolved { layer });
    }
    let mut a = lo;
    let mut b = hi;
    work.scalar_probes += 1;
    let left = cold_predicate(g, layer, a, which)?;
    work.scalar_probes += 1;
    let right = cold_predicate(g, layer, b, which)?;
    if left == right {
        return Ok(None);
    }
    if left || !right {
        return Err(SupportError::ThresholdUnresolved { layer });
    }
    for _ in 0..96 {
        // Keep the existing 1e-13 downstream root-refinement precision while
        // remaining within the same 96 canonical predicate probes.
        if b - a <= 1e-13 {
            return threshold_hull(g, layer, a, b, work).map(Some);
        }
        let mid = a + (b - a) * 0.5;
        if mid == a || mid == b {
            return Err(SupportError::ThresholdUnresolved { layer });
        }
        work.threshold_bisections += 1;
        work.scalar_probes += 1;
        if cold_predicate(g, layer, mid, which)? == left {
            a = mid;
        } else {
            b = mid;
        }
    }
    Err(SupportError::ThresholdUnresolved { layer })
}
fn bracket_threshold_bounded(
    g: &GeometryInput,
    layer: usize,
    which: DerivedPredicate,
    work: &mut SoilGrossWork,
    budget: usize,
    width: f64,
) -> Result<Option<Threshold>, SupportError> {
    let (mut lo, mut hi) = (250.0, TF.next_down());
    work.scalar_probes += 1;
    let lo_side = cold_predicate(g, layer, lo, which)?;
    work.scalar_probes += 1;
    let hi_side = cold_predicate(g, layer, hi, which)?;
    if lo_side == hi_side {
        return Ok(None);
    }
    if lo_side || !hi_side {
        return Err(SupportError::InvalidInput {
            field: "threshold_side_order",
        });
    }
    for _ in 0..budget.min(96) {
        // Meet the required 1e-10 K certificate then refine it for the
        // downstream enthalpy/root enclosure.
        if hi - lo <= width {
            return threshold_hull(g, layer, lo, hi, work).map(Some);
        }
        work.threshold_bisections += 1;
        let mid = lo + (hi - lo) * 0.5;
        if mid == lo || mid == hi {
            return Err(SupportError::ThresholdUnresolved { layer });
        }
        work.scalar_probes += 1;
        if cold_predicate(g, layer, mid, which)? == lo_side {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Err(SupportError::ThresholdUnresolved { layer })
}
pub(crate) fn analyse_soil_gross(
    input: SoilGrossInput,
    work: &mut SoilGrossWork,
) -> Result<SoilGrossAnalysis, SupportError> {
    if input.layer >= 3
        || !input.duration_s.is_finite()
        || input.duration_s <= 0.
        || input.enthalpy_nodes_j_m2.iter().any(|x| !x.is_finite())
    {
        return Err(nf());
    }
    let m = input.geometry.soil_total_water_kg_m2[input.layer];
    if !m.is_finite() || m < 0. {
        return Err(nf());
    }
    native_ground_radau_proof::PreparedGeometry::new(input.geometry.clone())
        .map_err(|error| SupportError::Primitive { error })?;
    if m == 0.0 {
        return Ok(SoilGrossAnalysis::Gross {
            melt_kg_m2: I::p(0.0),
            freeze_kg_m2: I::p(0.0),
            roots: Vec::new(),
            inverse_iterations: 0,
        });
    }
    let hp = Poly::adaptive_nodes(input.enthalpy_nodes_j_m2);
    if hp.c.iter().any(|x| !x.valid()) {
        return Err(nf());
    }
    let h_range = match hp.adaptive_range_typed() {
        crate::interval::AdaptiveRange::Range(range) => range,
        crate::interval::AdaptiveRange::NonFinite => return Err(nf()),
    };
    let htf = forward(&input.geometry, input.layer, TF, work)?.0;
    // The complete outward dense range is strictly on canonical W(H)=M.
    // Its phase integrand is identically zero even if enthalpy has extrema.
    // Equality/crossing/cold paths retain all threshold and vertex logic.
    if h_range.lo > htf {
        return Ok(SoilGrossAnalysis::Gross {
            melt_kg_m2: I::p(0.),
            freeze_kg_m2: I::p(0.),
            roots: Vec::new(),
            inverse_iterations: 0,
        });
    }

    let mut thresholds = vec![(I::p(htf), BoundaryKind::SoilFreezing, None)];
    for (which, kind) in [
        (DerivedPredicate::Cap, BoundaryKind::SoilCapOnset),
        (DerivedPredicate::Dry, BoundaryKind::SoilSaturationDry),
    ] {
        match bracket_threshold_on_path(
            &input.geometry,
            input.layer,
            which,
            I {
                lo: h_range.lo,
                hi: h_range.hi,
            },
            work,
        ) {
            Ok(Some(h)) => thresholds.push((h.h, kind, Some(h))),
            Ok(None) => {}
            Err(SupportError::ThresholdUnresolved { .. }) => {
                #[cfg(feature = "profile")]
                eprintln!(
                    "soil_uncertain_site {} layer={} nodes={:?}",
                    line!(),
                    input.layer,
                    input.enthalpy_nodes_j_m2
                );
                return Ok(SoilGrossAnalysis::Uncertain {
                    roots: Vec::new(),
                    inverse_iterations: work.inverse_iterations,
                });
            }
            Err(error) => return Err(error),
        }
    }
    let mut roots = Vec::new();
    // Keep every physical key in `roots`, but partition the scalar caloric
    // path once for source-identical coincident endpoints.
    let mut root_h = Vec::new();
    for (threshold, kind, certificate) in thresholds {
        let threshold_poly = Poly {
            c: [threshold, I::p(0.0), I::p(0.0)],
        };
        let event = if kind == BoundaryKind::SoilFreezing {
            EventPolynomial::from_shifted_nodes(input.enthalpy_nodes_j_m2, htf)?
        } else {
            EventPolynomial::from_enclosures(hp.sub(threshold_poly))?
        };
        work.root_isolations = work.root_isolations.saturating_add(1);
        match root_nodes(event, input.duration_s, input.layer, kind, work)? {
            Ok(found) => {
                root_h.extend(
                    found
                        .iter()
                        .copied()
                        .map(|root| (root, threshold, kind, certificate)),
                );
                roots.extend(found)
            }
            Err(_) => {
                #[cfg(feature = "profile")]
                eprintln!(
                    "soil_uncertain_site {} layer={} nodes={:?}",
                    line!(),
                    input.layer,
                    input.enthalpy_nodes_j_m2
                );
                return Ok(SoilGrossAnalysis::Uncertain {
                    roots,
                    inverse_iterations: 0,
                });
            }
        }
    }
    roots.sort_by(|a, b| a.lo_s.total_cmp(&b.lo_s));
    if roots.windows(2).any(|p| p[0].hi_s > p[1].lo_s) {
        #[cfg(feature = "profile")]
        eprintln!(
            "soil_uncertain_site {} layer={} nodes={:?}",
            line!(),
            input.layer,
            input.enthalpy_nodes_j_m2
        );
        return Ok(SoilGrossAnalysis::Uncertain {
            roots,
            inverse_iterations: 0,
        });
    }
    let mut points = vec![Point {
        theta: I::p(0.),
        h: hp.at(I::p(0.)),
        water: None,
        vertex: false,
    }];
    for root in &roots {
        let theta = if root.lo_s == input.duration_s && root.hi_s == input.duration_s {
            I::p(1.)
        } else {
            I {
                lo: root.lo_s,
                hi: root.hi_s,
            }
            .div(I::p(input.duration_s))
        };
        if !theta.valid() {
            return Err(nf());
        };
        let Some((_, threshold, kind, certificate)) =
            root_h.iter().find(|(known, _, _, _)| known == root)
        else {
            return Err(nf());
        };
        if points
            .last()
            .is_none_or(|prior| prior.theta.lo != theta.lo || prior.theta.hi != theta.hi)
        {
            points.push(Point {
                theta,
                h: *threshold,
                water: match kind {
                    BoundaryKind::SoilFreezing => Some(I::p(m)),
                    BoundaryKind::SoilCapOnset | BoundaryKind::SoilSaturationDry => {
                        certificate.map(|c| c.water)
                    }
                    _ => return Err(nf()),
                },
                vertex: false,
            });
        }
    }
    let derivative = hp.c[1].add(hp.c[2].mul(I { lo: 0., hi: 2. }));
    if !derivative.valid() {
        return Err(nf());
    };
    let mut certified_vertex = None;
    let mut vertex_curvature = None;
    if sign(derivative).is_none() && sign(hp.c[2]).is_some() {
        let v = hp.c[1].neg().div(hp.c[2].mul(I::p(2.)));
        if !v.valid() {
            return Err(nf());
        };
        if v.lo > 0. && v.hi < 1. {
            certified_vertex = Some(v);
            vertex_curvature = sign(hp.c[2]);
            points.push(Point {
                theta: v,
                h: hp.at(v),
                water: None,
                vertex: true,
            });
        } else if v.hi > 0. && v.lo < 1. {
            // An uncertain boundary-adjacent vertex cannot be omitted before
            // invoking the exact endpoint-correlation proof below.
            return Ok(SoilGrossAnalysis::Uncertain {
                roots,
                inverse_iterations: work.inverse_iterations,
            });
        }
    } else if sign(derivative).is_none() && !hp.c[2].zero() {
        #[cfg(feature = "profile")]
        eprintln!(
            "soil_uncertain_site {} layer={} nodes={:?}",
            line!(),
            input.layer,
            input.enthalpy_nodes_j_m2
        );
        return Ok(SoilGrossAnalysis::Uncertain {
            roots,
            inverse_iterations: 0,
        });
    }
    let endpoint = Point {
        theta: I::p(1.),
        // The final dense source node is exact represented input, not a
        // rounded interval polynomial re-evaluation.
        h: I::p(input.enthalpy_nodes_j_m2[2]),
        water: None,
        vertex: false,
    };
    // Deduplicate only an exact source endpoint, never near-equal roots.
    if let Some(last) = points
        .iter_mut()
        .find(|p| p.theta.lo == 1. && p.theta.hi == 1.)
    {
        *last = endpoint;
    } else {
        points.push(endpoint);
    }
    points.sort_by(|a, b| a.theta.lo.total_cmp(&b.theta.lo));
    if points.windows(2).any(|p| p[0].theta.hi >= p[1].theta.lo) {
        #[cfg(feature = "profile")]
        eprintln!(
            "soil_uncertain_site {} layer={} nodes={:?}",
            line!(),
            input.layer,
            input.enthalpy_nodes_j_m2
        );
        return Ok(SoilGrossAnalysis::Uncertain {
            roots,
            inverse_iterations: 0,
        });
    }
    let waters: Result<Vec<_>, _> = points
        .iter()
        .map(|p| {
            p.water
                .map_or_else(|| water(&input.geometry, input.layer, p.h, work), Ok)
        })
        .collect();
    let waters = waters?;
    let (mut melt, mut freeze) = (I::p(0.), I::p(0.));
    for (pair, enthalpies) in waters.windows(2).zip(points.windows(2)) {
        if same_point_h(enthalpies[0], enthalpies[1]) {
            continue;
        }
        let d = pair[1].sub(pair[0]);
        if d.zero() {
            continue;
        }
        // W(H) is monotone; ordered conserved enclosures certify the
        // direction even when water enclosures overlap on a capped plateau.
        let direction = if let Some(global) = sign(derivative) {
            Some(global)
        } else if enthalpies[1].h.lo > enthalpies[0].h.hi {
            Some(1)
        } else if enthalpies[0].h.lo > enthalpies[1].h.hi {
            Some(-1)
        } else {
            // A vertex is an actual ordered partition point.  On either side
            // the strict curvature establishes H orientation independently of
            // overlapping outward H/W endpoint enclosures.
            match (certified_vertex, vertex_curvature) {
                (Some(_), Some(curvature)) if enthalpies[1].vertex => Some(-curvature),
                (Some(_), Some(curvature)) if enthalpies[0].vertex => Some(curvature),
                (Some(_), Some(_)) => None,
                _ => sign(d),
            }
        };
        match direction {
            Some(1) if d.hi >= 0. => {
                melt = melt.add(I {
                    lo: d.lo.max(0.),
                    hi: d.hi,
                })
            }
            Some(-1) if d.lo <= 0. => {
                freeze = freeze.add(I {
                    lo: (-d.hi).max(0.),
                    hi: -d.lo,
                })
            }
            None => {
                #[cfg(feature = "profile")]
                eprintln!(
                    "soil_uncertain_site {} layer={} nodes={:?}",
                    line!(),
                    input.layer,
                    input.enthalpy_nodes_j_m2
                );
                return Ok(SoilGrossAnalysis::Uncertain {
                    roots,
                    inverse_iterations: work.inverse_iterations,
                });
            }
            _ => {
                return Err(SupportError::InvalidInput {
                    field: "soil_monotone_variation",
                })
            }
        }
    }
    Ok(SoilGrossAnalysis::Gross {
        // Intersection with the proven nonnegative variation range, not
        // physical-state normalization: only outward addition can lower zero.
        melt_kg_m2: I {
            lo: melt.lo.max(0.),
            hi: melt.hi,
        },
        freeze_kg_m2: I {
            lo: freeze.lo.max(0.),
            hi: freeze.hi,
        },
        roots,
        inverse_iterations: work.inverse_iterations,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn geometry() -> GeometryInput {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../../inputs/piecewise-gross-controls.json"))
                .unwrap();
        serde_json::from_value(fixture["soil"]["geometry"].clone()).unwrap()
    }
    fn contains(x: I, y: f64) {
        assert!(x.lo <= y && x.hi >= y, "{x:?} excludes {y}")
    }
    #[test]
    fn reversal_and_threshold_events() {
        let g = geometry();
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../../inputs/piecewise-gross-controls.json"))
                .unwrap();
        let nodes: [f64; 3] =
            serde_json::from_value(fixture["soil"]["enthalpy_nodes_j_m2"].clone()).unwrap();
        let coefficients: [f64; 3] =
            serde_json::from_value(fixture["soil"]["enthalpy_coefficients_j_m2"].clone()).unwrap();
        let p = Poly::point(crate::DenseQuadratic {
            c0: coefficients[0],
            c1: coefficients[1],
            c2: coefficients[2],
        });
        for (theta, node) in [0., 1. / 3., 1.].into_iter().zip(nodes) {
            contains(p.at(I::p(theta)), node);
        }
        match analyse_soil_gross(
            SoilGrossInput {
                geometry: g,
                layer: 0,
                enthalpy_nodes_j_m2: nodes,
                duration_s: 1.,
            },
            &mut SoilGrossWork::default(),
        )
        .unwrap()
        {
            SoilGrossAnalysis::Gross {
                melt_kg_m2,
                freeze_kg_m2,
                roots,
                ..
            } => {
                let expected = fixture["soil"]["melt"].as_f64().unwrap();
                contains(melt_kg_m2, expected);
                contains(freeze_kg_m2, expected);
                assert!(roots
                    .iter()
                    .any(|root| root.key.boundary_kind() == BoundaryKind::SoilCapOnset));
                assert!(roots
                    .iter()
                    .any(|root| root.key.boundary_kind() == BoundaryKind::SoilFreezing));
            }
            other => panic!("{other:?}"),
        }
    }
    #[test]
    fn represented_threshold_brackets_and_primitive_parity() {
        use native_ground_radau_proof::{
            ForwardStage, PreparedForcing, PreparedGeometry, SoilConductivityRegime,
            SoilWaterRegime, StageCoordinate,
        };
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "../../../20261209-native-ground-radau-optimization-001/inputs/cases.json"
        ))
        .unwrap();
        let forcing = PreparedForcing::new(
            serde_json::from_value(cases["cases"][0]["forcing"].clone()).unwrap(),
        )
        .unwrap();
        for which in [DerivedPredicate::Cap, DerivedPredicate::Dry] {
            let mut g = geometry();
            if matches!(which, DerivedPredicate::Dry) {
                g.soil_clapp_hornberger_b = 0.25;
                g.soil_total_water_kg_m2 = g
                    .soil_layer_depths_m
                    .map(|dz| 1000. * dz * g.soil_porosity * 0.96e-7);
            }
            let mut work = SoilGrossWork::default();
            let threshold = bracket_threshold(&g, 0, which, &mut work).unwrap().unwrap();
            assert_eq!(threshold.sides, [false, true]);
            assert!(threshold.temperatures[1] > threshold.temperatures[0]);
            assert!(threshold.temperatures[1] - threshold.temperatures[0] <= 1e-10);
            let pg = PreparedGeometry::new(g.clone()).unwrap();
            for (index, t) in threshold.temperatures.into_iter().enumerate() {
                assert_eq!(
                    cold_predicate(&g, 0, t, which).unwrap(),
                    threshold.sides[index]
                );
                let stage = ForwardStage::evaluate(
                    &pg,
                    &forcing,
                    StageCoordinate {
                        values: [0.6, 238045.98, t, t, t],
                    },
                )
                .unwrap();
                let (h, w, _) = fields(&g, 0, t).unwrap();
                assert_eq!(h.to_bits(), stage.y[2].to_bits());
                assert_eq!(w.to_bits(), stage.projected.soil[0].liquid_kg_m2.to_bits());
                let actual = match which {
                    DerivedPredicate::Cap => {
                        stage.selected_regimes.soil_water[0] == SoilWaterRegime::ColdCapped
                    }
                    DerivedPredicate::Dry => {
                        stage.selected_regimes.conductivity[0] == SoilConductivityRegime::ColdDry
                    }
                };
                assert_eq!(actual, threshold.sides[index]);
            }
            for k in 0..=16 {
                let t = threshold.temperatures[0]
                    + (threshold.temperatures[1] - threshold.temperatures[0])
                        * (f64::from(k) / 16.);
                let (h, w, _) = fields(&g, 0, t).unwrap();
                contains(threshold.h, h);
                contains(threshold.water, w);
            }
            assert!(
                work.threshold_bisections > 0
                    && work.scalar_probes == work.threshold_bisections + 4
            );
            if matches!(which, DerivedPredicate::Cap) {
                assert!(threshold.water.lo < g.soil_total_water_kg_m2[0]);
            }
        }
    }
    #[test]
    fn source_tf_endpoint_is_not_a_duplicate_partition() {
        let g = geometry();
        let htf = fields(&g, 0, TF).unwrap().0;
        let result = analyse_soil_gross(
            SoilGrossInput {
                geometry: g,
                layer: 0,
                enthalpy_nodes_j_m2: [htf - 3., htf - 2., htf],
                duration_s: 1.,
            },
            &mut SoilGrossWork::default(),
        )
        .unwrap();
        match result {
            SoilGrossAnalysis::Gross { roots, .. } => {
                assert!(roots.iter().any(|r| r.lo_s == 1. && r.hi_s == 1.))
            }
            other => panic!("{other:?}"),
        }
    }
    #[test]
    fn failed_calls_preserve_exact_attempted_work() {
        let g = geometry();
        let mut work = SoilGrossWork::default();
        assert!(water(&g, 0, I::p(-1e300), &mut work).is_err());
        assert_eq!(work.inverse_calls, 1);
        assert_eq!(work.scalar_probes, 1);
        let event = EventPolynomial::from_nodes([-1., -1. / 3., 1.]).unwrap();
        let mut work = SoilGrossWork::default();
        assert!(root_nodes(event, f64::MAX, 0, BoundaryKind::SoilFreezing, &mut work).is_err());
        assert_eq!(work.root_brackets, 1);
        let mut invalid = g;
        invalid.soil_saturated_suction_m = f64::NAN;
        let mut work = SoilGrossWork::default();
        assert!(bracket_threshold(&invalid, 0, DerivedPredicate::Cap, &mut work).is_err());
        assert_eq!(work.scalar_probes, 1);
    }
    #[test]
    fn threshold_limits_and_hypothetical_domain_are_unresolved() {
        let mut g = geometry();
        let mut work = SoilGrossWork::default();
        assert!(matches!(
            bracket_threshold_bounded(&g, 0, DerivedPredicate::Cap, &mut work, 0, 1e-13),
            Err(SupportError::ThresholdUnresolved { .. })
        ));
        assert_eq!(work.scalar_probes, 2);
        assert_eq!(work.threshold_bisections, 0);
        let mut work = SoilGrossWork::default();
        assert!(matches!(
            bracket_threshold_bounded(&g, 0, DerivedPredicate::Cap, &mut work, 96, 0.),
            Err(SupportError::ThresholdUnresolved { .. })
        ));
        assert!(work.threshold_bisections > 0 && work.threshold_bisections < 96);
        g.soil_total_water_kg_m2[0] = 44.;
        assert!(matches!(
            cold_predicate(&g, 0, 250., DerivedPredicate::Dry),
            Err(SupportError::ThresholdUnresolved { .. })
        ));
        let h = fields(&g, 0, 280.).unwrap().0;
        assert!(matches!(
            analyse_soil_gross(
                SoilGrossInput {
                    geometry: g,
                    layer: 0,
                    enthalpy_nodes_j_m2: [h; 3],
                    duration_s: 1.
                },
                &mut SoilGrossWork::default()
            )
            .unwrap(),
            SoilGrossAnalysis::Gross { .. }
        ));
    }
    #[test]
    fn equality_is_a_side_not_a_point_threshold_and_inactive_is_explicit() {
        let mut g = geometry();
        let t = 270.;
        let capacity = 1000. * g.soil_layer_depths_m[0] * g.soil_porosity;
        let x = LF * (TF - t) / (9.80616 * t * g.soil_saturated_suction_m);
        let logcap = capacity.ln() - x.ln() / g.soil_clapp_hornberger_b;
        let mut m = logcap.exp();
        for _ in 0..32 {
            if m.ln() == logcap {
                break;
            }
            m = if m.ln() < logcap {
                m.next_up()
            } else {
                m.next_down()
            };
        }
        assert_eq!(m.ln(), logcap);
        g.soil_total_water_kg_m2[0] = m;
        assert!(cold_predicate(&g, 0, t, DerivedPredicate::Cap).unwrap());
        let b = bracket_threshold(&g, 0, DerivedPredicate::Cap, &mut SoilGrossWork::default())
            .unwrap()
            .unwrap();
        assert!(b.temperatures[0] < b.temperatures[1] && b.h.lo < b.h.hi);
        g.soil_total_water_kg_m2[0] = 1e-12;
        assert!(
            bracket_threshold(&g, 0, DerivedPredicate::Cap, &mut SoilGrossWork::default())
                .unwrap()
                .is_none()
        );
        assert!(
            bracket_threshold(&g, 0, DerivedPredicate::Dry, &mut SoilGrossWork::default())
                .unwrap()
                .is_none()
        );
    }
    #[test]
    fn warm_monotone_is_zero_and_bad_is_hard() {
        let g = geometry();
        let h = fields(&g, 0, 280.).unwrap().0;
        match analyse_soil_gross(
            SoilGrossInput {
                geometry: g.clone(),
                layer: 0,
                enthalpy_nodes_j_m2: [h, h, h],
                duration_s: 1.,
            },
            &mut SoilGrossWork::default(),
        )
        .unwrap()
        {
            SoilGrossAnalysis::Gross {
                melt_kg_m2,
                freeze_kg_m2,
                ..
            } => {
                contains(melt_kg_m2, 0.);
                contains(freeze_kg_m2, 0.)
            }
            other => panic!("{other:?}"),
        };
        assert!(matches!(
            analyse_soil_gross(
                SoilGrossInput {
                    geometry: g,
                    layer: 0,
                    enthalpy_nodes_j_m2: [f64::NAN, 0., 0.],
                    duration_s: 1.
                },
                &mut SoilGrossWork::default()
            ),
            Err(SupportError::NonFinite { .. })
        ));
    }
    #[test]
    fn frozen_reversal_preserves_both_gross_directions() {
        let g = geometry();
        let h0 = fields(&g, 0, 270.).unwrap().0;
        let peak = fields(&g, 0, 272.).unwrap().0;
        let nodes = [h0, h0 + 8. * (peak - h0) / 9., h0];
        match analyse_soil_gross(
            SoilGrossInput {
                geometry: g,
                layer: 0,
                enthalpy_nodes_j_m2: nodes,
                duration_s: 1.,
            },
            &mut SoilGrossWork::default(),
        )
        .unwrap()
        {
            SoilGrossAnalysis::Gross {
                melt_kg_m2,
                freeze_kg_m2,
                ..
            } => {
                assert!(melt_kg_m2.lo > 0.);
                assert!(freeze_kg_m2.lo > 0.);
            }
            other => panic!("{other:?}"),
        }
    }
    #[test]
    fn certified_warm_constant_water_ignores_enthalpy_roundoff_turns() {
        let g = geometry();
        for (layer, nodes) in [
            (0, [8281630.661046468, 8281630.661046468, 8281630.661046479]),
            (
                2,
                [34315566.41322331, 34315566.41322331, 34315566.413223274],
            ),
        ] {
            let mut w = SoilGrossWork::default();
            let result = analyse_soil_gross(
                SoilGrossInput {
                    geometry: g.clone(),
                    layer,
                    enthalpy_nodes_j_m2: nodes,
                    duration_s: 1e-8,
                },
                &mut w,
            )
            .unwrap();
            let SoilGrossAnalysis::Gross {
                melt_kg_m2,
                freeze_kg_m2,
                roots,
                ..
            } = result
            else {
                panic!("certified wholly warm path")
            };
            assert!(melt_kg_m2.zero() && freeze_kg_m2.zero());
            assert!(roots.is_empty());
            assert_eq!(w.scalar_probes, 1);
            assert_eq!(w.root_isolations, 0);
            assert_eq!(w.inverse_calls, 0);
            assert_eq!(w.threshold_bisections, 0);
        }
        let htf = fields(&g, 0, TF).unwrap().0;
        let mut w = SoilGrossWork::default();
        let _ = analyse_soil_gross(
            SoilGrossInput {
                geometry: g,
                layer: 0,
                enthalpy_nodes_j_m2: [htf; 3],
                duration_s: 1.,
            },
            &mut w,
        )
        .unwrap();
        assert!(
            w.root_isolations > 0,
            "equality must retain canonical threshold logic"
        );
    }

    #[test]
    fn adaptive_precision_constant_cold_correlation_and_reversal_poison() {
        let g = geometry();
        let h = 6900659.968419187;
        let run = |nodes| {
            analyse_soil_gross(
                SoilGrossInput {
                    geometry: g.clone(),
                    layer: 2,
                    enthalpy_nodes_j_m2: nodes,
                    duration_s: 1.,
                },
                &mut SoilGrossWork::default(),
            )
            .unwrap()
        };
        let SoilGrossAnalysis::Gross {
            melt_kg_m2,
            freeze_kg_m2,
            ..
        } = run([h; 3])
        else {
            panic!("identical H has identical W")
        };
        assert!(melt_kg_m2.zero() && freeze_kg_m2.zero());
        let SoilGrossAnalysis::Gross {
            melt_kg_m2,
            freeze_kg_m2,
            ..
        } = run([h, h + 1000., h])
        else {
            panic!("resolved reversal")
        };
        assert!(
            melt_kg_m2.hi > 0. && freeze_kg_m2.hi > 0.,
            "equal macro endpoints do not erase interior variation"
        );
        let a = Point {
            theta: I::p(0.),
            h: I::p(h),
            water: Some(I { lo: 1., hi: 2. }),
            vertex: false,
        };
        let b = Point {
            theta: I::p(1.),
            h: I::p(h.next_up()),
            water: a.water,
            vertex: false,
        };
        assert!(
            !same_point_h(a, b),
            "equal inverse enclosures do not prove source identity"
        );
    }

    #[test]
    fn cold_vertex_orientation_and_ambiguity_are_not_interchangeable() {
        let g = geometry();
        let run = |nodes| {
            analyse_soil_gross(
                SoilGrossInput {
                    geometry: g.clone(),
                    layer: 2,
                    enthalpy_nodes_j_m2: nodes,
                    duration_s: 1.,
                },
                &mut SoilGrossWork::default(),
            )
            .unwrap()
        };

        // Actual post-crossing cold trace: its certified convex vertex is an
        // ordered partition, even though outward endpoint H/W enclosures meet.
        let actual_cold = [6900659.968397796, 6900659.968399358, 6900659.968412086];
        let SoilGrossAnalysis::Gross {
            melt_kg_m2,
            freeze_kg_m2,
            ..
        } = run(actual_cold)
        else {
            panic!("actual cold trace must retain certified orientation")
        };
        assert!(melt_kg_m2.hi > 0.);
        assert_eq!(freeze_kg_m2.lo, 0.);

        // Resolved concave and convex paths each retain total variation in
        // both directions; equal macro endpoints cannot net either ledger.
        let h = 6900659.968419187;
        for nodes in [[h, h + 1000., h], [h, h - 1000., h]] {
            let SoilGrossAnalysis::Gross {
                melt_kg_m2,
                freeze_kg_m2,
                ..
            } = run(nodes)
            else {
                panic!("resolved vertex reversal")
            };
            assert!(melt_kg_m2.hi > 0. && freeze_kg_m2.hi > 0.);
        }

        // Source-distinct near-equal endpoints with overlapping inverse
        // enclosures never qualify for the exact-source skip.  Absent the
        // certified vertex proof, such a segment remains ambiguous.
        let overlapping_a = Point {
            theta: I::p(0.),
            h: I {
                lo: h,
                hi: h.next_up(),
            },
            water: Some(I { lo: 1., hi: 2. }),
            vertex: false,
        };
        let overlapping_b = Point {
            theta: I::p(1.),
            h: I {
                lo: h,
                hi: h.next_up(),
            },
            water: overlapping_a.water,
            vertex: false,
        };
        assert!(!same_point_h(overlapping_a, overlapping_b));
        assert!(overlapping_a.h.hi >= overlapping_b.h.lo);
        assert!(overlapping_b.h.hi >= overlapping_a.h.lo);
    }

    #[test]
    fn adaptive_inverse_capped_plateau_is_structural_but_straddle_is_not() {
        let g = geometry();
        let layer = 0;
        let htf = fields(&g, layer, TF).unwrap().0;
        let m = g.soil_total_water_kg_m2[layer];
        let mut work = SoilGrossWork::default();
        let plateau = water(
            &g,
            layer,
            I {
                lo: htf - 1e-6,
                hi: htf - 5e-7,
            },
            &mut work,
        )
        .unwrap();
        assert_eq!((plateau.lo, plateau.hi), (m, m));
        assert!(work.inverse_calls == 2 && work.inverse_iterations > 0);
        let cold = fields(&g, layer, 270.).unwrap().0;
        let straddle = water(&g, layer, I { lo: cold, hi: htf }, &mut work).unwrap();
        assert!(straddle.lo < m && straddle.hi >= m);
        let cold_only = water(&g, layer, I::p(cold), &mut work).unwrap();
        assert!(cold_only.hi < m);
    }

    #[test]
    fn capped_bound_equality_and_classification_work_are_explicit() {
        let mut g = geometry();
        let mut work = SoilGrossWork::default();
        assert!(capped_at_bound(&g, 0, TF, &mut work).unwrap());
        assert!(!capped_at_bound(&g, 0, 270., &mut work).unwrap());
        assert_eq!(work.scalar_probes, 2);
        let t = 270.;
        let capacity = 1000. * g.soil_layer_depths_m[0] * g.soil_porosity;
        let x = LF * (TF - t) / (9.80616 * t * g.soil_saturated_suction_m);
        let logcap = capacity.ln() - x.ln() / g.soil_clapp_hornberger_b;
        g.soil_total_water_kg_m2[0] = logcap.exp();
        assert_eq!(g.soil_total_water_kg_m2[0].ln(), logcap);
        assert!(
            capped_at_bound(&g, 0, t, &mut work).unwrap(),
            "exact logcap equality is capped"
        );
        assert!(!capped_at_bound(&g, 0, t - 1e-4, &mut work).unwrap());
        assert!(capped_at_bound(&g, 0, f64::NAN, &mut work).is_err());
        assert_eq!(work.scalar_probes, 5);
    }
}
