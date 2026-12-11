//! Certified bounded quadratic event-root isolation for EXP-005.
use crate::{
    interval::{Poly, I},
    DenseQuadratic, SupportError,
};

const DEFAULT_TOLERANCE_S: f64 = 1e-6;
const MAX_BISECTIONS: usize = 64;

/// Attempt accounting for callers that need actual root work.  The legacy
/// wrapper deliberately keeps its historical, uncounted surface.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct RootWork {
    pub(crate) brackets: u16,
    pub(crate) bisections: u16,
}

/// Canonical owner identity used by the event journal seam.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventOwner {
    Litter,
    SoilLayer(u8),
}
/// A boundary kind is a canonical physical threshold, never an arbitrary byte.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BoundaryKind {
    EnthalpyZero,
    LiquidCapacity,
    SoilFreezing,
    SoilCapOnset,
    SoilSaturationDry,
    SoilWarmKersten,
}
/// Validated physical event identity. Direction is an occurrence property, not
/// caller metadata, so it is intentionally absent from the key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BoundaryKey {
    owner: EventOwner,
    boundary: BoundaryKind,
}
impl BoundaryKey {
    pub fn new(owner: EventOwner, boundary: BoundaryKind) -> Result<Self, SupportError> {
        if matches!(owner, EventOwner::SoilLayer(layer) if layer > 2) {
            return Err(SupportError::InvalidInput {
                field: "adaptive_root_owner",
            });
        }
        let compatible = matches!(
            (owner, boundary),
            (
                EventOwner::Litter,
                BoundaryKind::EnthalpyZero | BoundaryKind::LiquidCapacity
            ) | (
                EventOwner::SoilLayer(_),
                BoundaryKind::SoilFreezing
                    | BoundaryKind::SoilCapOnset
                    | BoundaryKind::SoilSaturationDry
            )
        );
        if !compatible {
            return Err(SupportError::InvalidInput {
                field: "adaptive_root_boundary_owner",
            });
        }
        Ok(Self { owner, boundary })
    }
    pub fn boundary_kind(self) -> BoundaryKind {
        self.boundary
    }
    pub(crate) fn owner(self) -> EventOwner {
        self.owner
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RootEnclosure {
    pub key: BoundaryKey,
    pub lo_s: f64,
    pub hi_s: f64,
    pub direction: i8,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RootIsolation {
    Inactive,
    Roots(Vec<RootEnclosure>),
    /// The start equality is not an occurrence. Caller rearms with the
    /// certified strict outgoing direction, then preserves `later_roots`.
    EndpointRequiresRearm {
        key: BoundaryKey,
        outgoing_direction: i8,
        later_roots: Vec<RootEnclosure>,
    },
    Uncertain {
        key: BoundaryKey,
    },
}

/// Opaque source/provenance binding for an event polynomial. Only construction
/// from actual dense nodes may prove literal/start/end equality.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EventPolynomial {
    poly: Poly,
    literal_zero: bool,
    start_zero: bool,
    end_zero: bool,
}

impl EventPolynomial {
    /// Constant source boundary with outward subtraction, retaining only
    /// equalities proved by the actual represented conserved nodes.
    pub(crate) fn from_shifted_nodes(nodes: [f64; 3], boundary: f64) -> Result<Self, SupportError> {
        if !boundary.is_finite() || nodes.iter().any(|v| !v.is_finite()) {
            return Err(nonfinite());
        }
        Ok(Self {
            poly: Poly::adaptive_nodes(nodes).sub(Poly::constant(boundary)),
            literal_zero: nodes.iter().all(|v| *v == boundary),
            start_zero: nodes[0] == boundary,
            end_zero: nodes[2] == boundary,
        })
    }
    #[allow(dead_code)] // Integration consumes actual dense-node evidence next.
    pub(crate) fn from_nodes(nodes: [f64; 3]) -> Result<Self, SupportError> {
        if nodes.iter().any(|value| !value.is_finite()) {
            return Err(nonfinite());
        }
        Ok(Self {
            poly: Poly::adaptive_nodes(nodes),
            literal_zero: nodes == [0.0; 3],
            start_zero: nodes[0] == 0.0,
            end_zero: nodes[2] == 0.0,
        })
    }

    /// Capacity H-Lf*M retains construction uncertainty from both operands.
    pub(crate) fn from_capacity_nodes(
        enthalpy: [f64; 3],
        mass: [f64; 3],
        latent_heat: f64,
    ) -> Result<Self, SupportError> {
        if !latent_heat.is_finite()
            || enthalpy.iter().any(|value| !value.is_finite())
            || mass.iter().any(|value| !value.is_finite())
        {
            return Err(nonfinite());
        }
        let equal: [bool; 3] = std::array::from_fn(|i| enthalpy[i] == latent_heat * mass[i]);
        // A literal inactive proof is deliberately narrower than per-node
        // rounded equality.  It is sound only when both represented dense
        // sources are constant and that one canonical represented product is
        // exactly the constant enthalpy source.  A varying mass path can have
        // three rounded node equalities while its outward polynomial still
        // carries product/interpolation uncertainty between nodes.
        let constant_mass = mass[0] == mass[1] && mass[1] == mass[2];
        let constant_enthalpy = enthalpy[0] == enthalpy[1] && enthalpy[1] == enthalpy[2];
        let constant_literal =
            constant_mass && constant_enthalpy && enthalpy[0] == latent_heat * mass[0];
        Ok(Self {
            poly: Poly::adaptive_nodes(enthalpy).sub(Poly::adaptive_nodes(mass).scale(latent_heat)),
            literal_zero: constant_literal,
            start_zero: equal[0],
            end_zero: equal[2],
        })
    }

    /// Coefficient enclosures have no source-equality authority. They can
    /// certify signs and roots but cannot suppress or rearm an endpoint.
    pub(crate) fn from_enclosures(poly: Poly) -> Result<Self, SupportError> {
        if poly.c.iter().any(|coefficient| !coefficient.valid()) {
            return Err(nonfinite());
        }
        Ok(Self {
            poly,
            literal_zero: false,
            start_zero: false,
            end_zero: false,
        })
    }
}

fn nonfinite() -> SupportError {
    SupportError::NonFinite {
        operand: "adaptive_root_input",
    }
}
fn certified_sign(value: I) -> Option<i8> {
    if value.lo > 0.0 {
        Some(1)
    } else if value.hi < 0.0 {
        Some(-1)
    } else {
        None
    }
}
fn signed_at(poly: Poly, theta: f64) -> Result<Option<i8>, SupportError> {
    let value = poly.at(I::p(theta));
    if !value.valid() {
        return Err(nonfinite());
    }
    Ok(certified_sign(value))
}

/// Outward physical bounds intersect the known support `[0, duration]`.
fn physical_bounds(lo: f64, hi: f64, duration_s: f64) -> Result<(f64, f64), SupportError> {
    let lo_s = I::p(lo).mul(I::p(duration_s));
    let hi_s = I::p(hi).mul(I::p(duration_s));
    if !lo_s.valid() || !hi_s.valid() {
        return Err(nonfinite());
    }
    let bounds = (lo_s.lo.max(0.0), hi_s.hi.min(duration_s));
    if !bounds.0.is_finite() || !bounds.1.is_finite() || bounds.0 > bounds.1 {
        return Err(nonfinite());
    }
    Ok(bounds)
}
fn narrow_enough(
    lo: f64,
    hi: f64,
    duration_s: f64,
    tolerance_s: f64,
) -> Result<bool, SupportError> {
    let (lo_s, hi_s) = physical_bounds(lo, hi, duration_s)?;
    // Interval subtraction, rather than a nearest scalar subtraction, is the
    // authoritative outward width test.
    let width = I::p(hi_s).sub(I::p(lo_s));
    if !width.valid() {
        return Err(nonfinite());
    }
    Ok(width.hi <= tolerance_s)
}

fn narrow_interior_enough(
    lo: f64,
    hi: f64,
    duration_s: f64,
    tolerance_s: f64,
    require_interior_root: bool,
) -> Result<bool, SupportError> {
    if !narrow_enough(lo, hi, duration_s, tolerance_s)? {
        return Ok(false);
    }
    if !require_interior_root {
        return Ok(true);
    }
    let (lo_s, hi_s) = physical_bounds(lo, hi, duration_s)?;
    Ok(lo_s > 0.0 && hi_s < duration_s)
}

#[allow(clippy::too_many_arguments)] // Explicit root-certificate operands preserve the shared bounded-work ledger.
fn bisect(
    poly: Poly,
    mut lo: f64,
    mut hi: f64,
    lo_sign: i8,
    hi_sign: i8,
    duration_s: f64,
    tolerance_s: f64,
    budget: usize,
    require_interior_root: bool,
    work: &mut RootWork,
) -> Result<Option<(f64, f64)>, SupportError> {
    for _ in 0..budget.min(MAX_BISECTIONS) {
        if narrow_interior_enough(lo, hi, duration_s, tolerance_s, require_interior_root)? {
            return Ok(Some((lo, hi)));
        }
        let mid = lo + (hi - lo) * 0.5;
        work.bisections = work.bisections.saturating_add(1);
        match signed_at(poly, mid)? {
            Some(sign) if sign == lo_sign => lo = mid,
            Some(sign) if sign == hi_sign => hi = mid,
            Some(_) => return Ok(None),
            None => {
                let left = lo + (mid - lo) * 0.5;
                let right = mid + (hi - mid) * 0.5;
                let left_sign = signed_at(poly, left)?;
                let right_sign = signed_at(poly, right)?;
                let candidates = [
                    (lo, left, Some(lo_sign), left_sign),
                    (left, right, left_sign, right_sign),
                    (right, hi, right_sign, Some(hi_sign)),
                ];
                let Some((next_lo, next_hi, _, _)) = candidates
                    .into_iter()
                    .find(|(_, _, a, b)| matches!((a, b), (Some(a), Some(b)) if a != b))
                else {
                    return Ok(None);
                };
                lo = next_lo;
                hi = next_hi;
            }
        }
    }
    if narrow_interior_enough(lo, hi, duration_s, tolerance_s, require_interior_root)? {
        Ok(Some((lo, hi)))
    } else {
        Ok(None)
    }
}
fn root(
    key: BoundaryKey,
    lo: f64,
    hi: f64,
    direction: i8,
    duration_s: f64,
) -> Result<RootEnclosure, SupportError> {
    // Source-proven final equality is an exact support boundary, not an
    // arithmetic product enclosure which would spuriously widen below it.
    let (lo_s, hi_s) = if lo == 1.0 && hi == 1.0 {
        (duration_s, duration_s)
    } else {
        physical_bounds(lo, hi, duration_s)?
    };
    Ok(RootEnclosure {
        key,
        lo_s,
        hi_s,
        direction,
    })
}

/// Isolates the complete root inventory of an actual dense-node polynomial.
/// Every absence is monotonicity/range certified; every unresolved topology is
/// returned as `Uncertain` rather than false absence.
pub(crate) fn isolate_event(
    event: EventPolynomial,
    duration_s: f64,
    tolerance_s: f64,
    key: BoundaryKey,
    budget: usize,
) -> Result<RootIsolation, SupportError> {
    isolate_event_counted(
        event,
        duration_s,
        tolerance_s,
        key,
        budget,
        &mut RootWork::default(),
    )
}

pub(crate) fn isolate_event_counted(
    event: EventPolynomial,
    duration_s: f64,
    tolerance_s: f64,
    key: BoundaryKey,
    budget: usize,
    work: &mut RootWork,
) -> Result<RootIsolation, SupportError> {
    isolate_event_counted_with_interior_roots(
        event,
        duration_s,
        tolerance_s,
        key,
        budget,
        false,
        work,
    )
}

/// Soil gross reconstruction partitions variation only at a certified
/// interior root.  The extra endpoint-separation proof is restricted to that
/// caller; source-proven endpoint equality continues through rearm/exact-end
/// handling below.
pub(crate) fn isolate_event_counted_with_interior_roots(
    event: EventPolynomial,
    duration_s: f64,
    tolerance_s: f64,
    key: BoundaryKey,
    budget: usize,
    require_interior_root: bool,
    work: &mut RootWork,
) -> Result<RootIsolation, SupportError> {
    let poly = event.poly;
    if !duration_s.is_finite()
        || duration_s <= 0.0
        || !tolerance_s.is_finite()
        || tolerance_s <= 0.0
        || poly.c.iter().any(|coefficient| !coefficient.valid())
    {
        return Err(nonfinite());
    }
    if event.literal_zero {
        return Ok(RootIsolation::Inactive);
    }
    // A constant may be declared root-free only when its enclosure has a
    // strict sign; c0[-1, 1] is unresolved, not absent.
    if poly.c[1].zero() && poly.c[2].zero() {
        return match certified_sign(poly.c[0]) {
            Some(_) => Ok(RootIsolation::Roots(Vec::new())),
            None => Ok(RootIsolation::Uncertain { key }),
        };
    }

    let hull = match poly.adaptive_range_typed() {
        crate::interval::AdaptiveRange::Range(range) => range,
        crate::interval::AdaptiveRange::NonFinite => return Err(nonfinite()),
    };
    // A full-range sign proves absence without inventing a derivative sign.
    // Explicit source equalities retain their canonical rearm/endpoint path.
    if !event.start_zero && !event.end_zero && (hull.lo > 0. || hull.hi < 0.) {
        return Ok(RootIsolation::Roots(Vec::new()));
    }

    let derivative = poly.c[1].add(poly.c[2].mul(I { lo: 0.0, hi: 2.0 }));
    if !derivative.valid() {
        return Err(nonfinite());
    }
    // (lo, hi, certified increasing/decreasing direction)
    let mut pieces = Vec::new();
    if let Some(direction) = certified_sign(derivative) {
        pieces.push((0.0, 1.0, direction));
    } else if let Some(curvature) = certified_sign(poly.c[2]) {
        let vertex = poly.c[1].neg().div(poly.c[2].mul(I::p(2.0)));
        if !vertex.valid() {
            return Err(nonfinite());
        }
        if vertex.lo <= 0.0 || vertex.hi >= 1.0 {
            return Ok(RootIsolation::Uncertain { key });
        }
        let vertex_value = poly.at(vertex);
        if !vertex_value.valid() {
            return Err(nonfinite());
        }
        if certified_sign(vertex_value).is_none() {
            return Ok(RootIsolation::Uncertain { key });
        }
        pieces.push((0.0, vertex.lo, -curvature));
        pieces.push((vertex.hi, 1.0, curvature));
    } else {
        return Ok(RootIsolation::Uncertain { key });
    }

    let mut roots = Vec::new();
    let mut rearm_direction = None;
    for (lo, hi, direction) in pieces {
        let start_endpoint = lo == 0.0 && event.start_zero;
        let end_endpoint = hi == 1.0 && event.end_zero;
        if start_endpoint && end_endpoint {
            return Ok(RootIsolation::Uncertain { key });
        }
        let lo_sign = if start_endpoint {
            None
        } else {
            signed_at(poly, lo)?
        };
        let hi_sign = if end_endpoint {
            None
        } else {
            signed_at(poly, hi)?
        };
        if start_endpoint {
            // The strict point at the other end proves departure into the
            // selected monotone piece, while `direction` is the outgoing side.
            if hi_sign != Some(direction) {
                return Ok(RootIsolation::Uncertain { key });
            }
            rearm_direction = Some(direction);
            continue;
        }
        if end_endpoint {
            // Equality at the final source node is an exact canonical endpoint
            // event, with direction from the certified monotone piece.
            if lo_sign != Some(-direction) {
                return Ok(RootIsolation::Uncertain { key });
            }
            roots.push(root(key, 1.0, 1.0, direction, duration_s)?);
            continue;
        }
        let (Some(lo_sign), Some(hi_sign)) = (lo_sign, hi_sign) else {
            return Ok(RootIsolation::Uncertain { key });
        };
        if lo_sign == hi_sign {
            continue;
        }
        work.brackets = work.brackets.saturating_add(1);
        let Some((root_lo, root_hi)) = bisect(
            poly,
            lo,
            hi,
            lo_sign,
            hi_sign,
            duration_s,
            tolerance_s,
            budget,
            require_interior_root,
            work,
        )?
        else {
            return Ok(RootIsolation::Uncertain { key });
        };
        roots.push(root(key, root_lo, root_hi, direction, duration_s)?);
    }
    if let Some(outgoing_direction) = rearm_direction {
        Ok(RootIsolation::EndpointRequiresRearm {
            key,
            outgoing_direction,
            later_roots: roots,
        })
    } else {
        Ok(RootIsolation::Roots(roots))
    }
}

/// Compatibility wrapper lacks actual-node source identity, so endpoint and
/// literal-zero suppression remain fail-closed. New callers use `EventPolynomial`.
pub fn isolate_quadratic_root(
    q: DenseQuadratic,
    duration_s: f64,
    key: BoundaryKey,
) -> Result<RootIsolation, SupportError> {
    if [q.c0, q.c1, q.c2].iter().any(|value| !value.is_finite()) {
        return Err(nonfinite());
    }
    isolate_event(
        EventPolynomial::from_enclosures(Poly::point(q))?,
        duration_s,
        DEFAULT_TOLERANCE_S,
        key,
        MAX_BISECTIONS,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key() -> BoundaryKey {
        BoundaryKey::new(EventOwner::Litter, BoundaryKind::EnthalpyZero).unwrap()
    }
    fn nodes_for(q: DenseQuadratic) -> [f64; 3] {
        [q.c0, q.c0 + q.c1 / 3.0 + q.c2 / 9.0, q.c0 + q.c1 + q.c2]
    }
    fn roots(nodes: [f64; 3]) -> Vec<RootEnclosure> {
        match isolate_event(
            EventPolynomial::from_nodes(nodes).unwrap(),
            1.0,
            1e-6,
            key(),
            MAX_BISECTIONS,
        )
        .unwrap()
        {
            RootIsolation::Roots(roots) => roots,
            other => panic!("expected roots, got {other:?}"),
        }
    }
    #[test]
    fn linear_root_from_actual_nodes() {
        let roots = roots(nodes_for(DenseQuadratic {
            c0: -0.25,
            c1: 1.0,
            c2: 0.0,
        }));
        assert_eq!(roots.len(), 1);
        assert!(roots[0].lo_s <= 0.25 && roots[0].hi_s >= 0.25);
        assert_eq!(roots[0].direction, 1);
    }
    #[test]
    fn quadratic_two_roots_from_actual_nodes() {
        let roots = roots(nodes_for(DenseQuadratic {
            c0: 0.125,
            c1: -1.0,
            c2: 1.0,
        }));
        assert_eq!(roots.len(), 2);
        assert!(roots[0].lo_s <= 0.1464466094 && roots[0].hi_s >= 0.1464466094);
        assert!(roots[1].lo_s <= 0.8535533906 && roots[1].hi_s >= 0.8535533906);
        assert_eq!([roots[0].direction, roots[1].direction], [-1, 1]);
    }
    #[test]
    fn no_root_literal_zero_and_uncertain_constant() {
        assert!(roots([1.0; 3]).is_empty());
        assert_eq!(
            isolate_event(
                EventPolynomial::from_nodes([0.0; 3]).unwrap(),
                1.,
                1e-6,
                key(),
                64
            )
            .unwrap(),
            RootIsolation::Inactive
        );
        let uncertain = EventPolynomial::from_enclosures(Poly {
            c: [I { lo: -1., hi: 1. }, I::p(0.), I::p(0.)],
        })
        .unwrap();
        assert!(matches!(
            isolate_event(uncertain, 1., 1e-6, key(), 64).unwrap(),
            RootIsolation::Uncertain { .. }
        ));
    }
    #[test]
    fn constant_capacity_source_has_the_only_literal_inactive_proof() {
        let event = EventPolynomial::from_capacity_nodes([2.0; 3], [1.0; 3], 2.0).unwrap();
        assert!(matches!(
            isolate_event(event, 1., 1e-6, key(), 64).unwrap(),
            RootIsolation::Inactive
        ));
    }
    #[test]
    fn varying_rounded_capacity_equalities_do_not_suppress_uncertainty() {
        let lf = 1.0 + f64::EPSILON;
        let mass = [1.0, 1.5, 2.0];
        let h = mass.map(|m| lf * m);
        let event = EventPolynomial::from_capacity_nodes(h, mass, lf).unwrap();
        assert!(!matches!(
            isolate_event(event, 1., 1e-6, key(), 64).unwrap(),
            RootIsolation::Inactive
        ));
    }
    #[test]
    fn rearm_keeps_later_root() {
        let event = EventPolynomial::from_nodes(nodes_for(DenseQuadratic {
            c0: 0.,
            c1: -0.5,
            c2: 1.,
        }))
        .unwrap();
        let RootIsolation::EndpointRequiresRearm {
            outgoing_direction,
            later_roots,
            ..
        } = isolate_event(event, 1., 1e-6, key(), 64).unwrap()
        else {
            panic!()
        };
        assert_eq!(outgoing_direction, -1);
        assert_eq!(later_roots.len(), 1);
        assert!(later_roots[0].lo_s <= 0.5 && later_roots[0].hi_s >= 0.5);
    }
    #[test]
    fn exact_final_endpoint_root_is_retained() {
        let roots = roots([-1., -2. / 3., 0.]);
        assert_eq!(roots.len(), 1);
        assert_eq!(
            (roots[0].lo_s, roots[0].hi_s, roots[0].direction),
            (1., 1., 1)
        );
    }
    #[test]
    fn soil_interior_root_requires_strict_support_separation() {
        let duration = 7.408_439_417_488_921e-9;
        let event = EventPolynomial::from_shifted_nodes(
            [
                6_672_000.000000176,
                6_672_000.000000099,
                6_671_999.999999956,
            ],
            6_672_000.,
        )
        .unwrap();
        let mut work = RootWork::default();
        let RootIsolation::Roots(roots) = isolate_event_counted_with_interior_roots(
            event,
            duration,
            1e-6,
            key(),
            64,
            true,
            &mut work,
        )
        .unwrap() else {
            panic!("short interior crossing must not retain the full support")
        };
        assert_eq!(roots.len(), 1);
        assert!(roots[0].lo_s > 0. && roots[0].hi_s < duration);
        assert!(work.bisections <= 64);

        let start = EventPolynomial::from_nodes([0., -1. / 3., -1.]).unwrap();
        assert!(matches!(
            isolate_event_counted_with_interior_roots(
                start,
                duration,
                1e-6,
                key(),
                64,
                true,
                &mut RootWork::default(),
            )
            .unwrap(),
            RootIsolation::EndpointRequiresRearm { .. }
        ));
        let end = EventPolynomial::from_nodes([-1., -2. / 3., 0.]).unwrap();
        let RootIsolation::Roots(roots) = isolate_event_counted_with_interior_roots(
            end,
            duration,
            1e-6,
            key(),
            64,
            true,
            &mut RootWork::default(),
        )
        .unwrap() else {
            panic!("exact final equality must remain an endpoint identity")
        };
        assert_eq!((roots[0].lo_s, roots[0].hi_s), (duration, duration));
    }
    #[test]
    fn tangent_uncertainty_and_coefficient_uncertainty() {
        assert!(matches!(
            isolate_event(
                EventPolynomial::from_nodes([0.25, 1. / 36., 0.25]).unwrap(),
                1.,
                1e-6,
                key(),
                64
            )
            .unwrap(),
            RootIsolation::Uncertain { .. }
        ));
        let event = EventPolynomial::from_enclosures(Poly {
            c: [I { lo: 0.1, hi: 0.2 }, I { lo: -0.3, hi: -0.2 }, I::p(0.)],
        })
        .unwrap();
        assert!(matches!(
            isolate_event(event, 1., 1e-6, key(), 64).unwrap(),
            RootIsolation::Uncertain { .. }
        ));
    }
    #[test]
    fn exhaustion_width_and_invalid_key_are_fail_closed() {
        let event = EventPolynomial::from_nodes(nodes_for(DenseQuadratic {
            c0: -0.25,
            c1: 1.,
            c2: 0.,
        }))
        .unwrap();
        assert!(matches!(
            isolate_event(event, 1., 1e-30, key(), 1).unwrap(),
            RootIsolation::Uncertain { .. }
        ));
        assert!(matches!(
            BoundaryKey::new(EventOwner::SoilLayer(3), BoundaryKind::EnthalpyZero),
            Err(SupportError::InvalidInput { .. })
        ));
        let roots = roots(nodes_for(DenseQuadratic {
            c0: -0.25,
            c1: 1.,
            c2: 0.,
        }));
        assert!(roots[0].lo_s >= 0. && roots[0].hi_s <= 1.);
    }
    #[test]
    fn nonfinite_is_hard_error() {
        assert!(matches!(
            EventPolynomial::from_nodes([f64::NAN, 0., 0.]),
            Err(SupportError::NonFinite { .. })
        ));
    }

    #[test]
    fn prospective_horner_root_absence_requires_strict_full_hull() {
        for c0 in [-1., 1.] {
            let event = EventPolynomial::from_enclosures(Poly {
                c: [
                    I::p(c0),
                    I {
                        lo: -1e-8,
                        hi: 1e-8,
                    },
                    I {
                        lo: -1e-8,
                        hi: 1e-8,
                    },
                ],
            })
            .unwrap();
            assert!(
                matches!(isolate_event(event,1.,1e-6,key(),64).unwrap(),RootIsolation::Roots(r) if r.is_empty())
            );
        }
        let event = EventPolynomial::from_enclosures(Poly {
            c: [
                I {
                    lo: -1e-8,
                    hi: 1e-8,
                },
                I {
                    lo: -1e-8,
                    hi: 1e-8,
                },
                I {
                    lo: -1e-8,
                    hi: 1e-8,
                },
            ],
        })
        .unwrap();
        assert!(matches!(
            isolate_event(event, 1., 1e-6, key(), 64).unwrap(),
            RootIsolation::Uncertain { .. }
        ));
    }
}
