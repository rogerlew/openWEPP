//! The one fail-closed outward-rounded certificate arithmetic.
use crate::DenseQuadratic;
#[derive(Clone, Copy, Debug)]
pub(crate) struct I {
    pub lo: f64,
    pub hi: f64,
}
impl I {
    #[inline(always)]
    pub fn p(x: f64) -> Self {
        Self { lo: x, hi: x }
    }
    #[inline(always)]
    pub fn bad() -> Self {
        Self::p(f64::NAN)
    }
    #[inline(always)]
    pub fn valid(self) -> bool {
        self.lo.is_finite() && self.hi.is_finite() && self.lo <= self.hi
    }
    #[inline(always)]
    pub fn zero(self) -> bool {
        self.lo == 0. && self.hi == 0.
    }
    #[inline(always)]
    pub fn add(self, b: Self) -> Self {
        if !self.valid() || !b.valid() {
            return Self::bad();
        }
        if self.zero() {
            return b;
        }
        if b.zero() {
            return self;
        }
        Self {
            lo: (self.lo + b.lo).next_down(),
            hi: (self.hi + b.hi).next_up(),
        }
    }
    #[inline(always)]
    pub fn neg(self) -> Self {
        Self {
            lo: -self.hi,
            hi: -self.lo,
        }
    }
    #[inline(always)]
    pub fn sub(self, b: Self) -> Self {
        if self.valid() && b.valid() && self.lo == self.hi && b.lo == b.hi && self.lo == b.lo {
            return Self::p(0.);
        }
        self.add(b.neg())
    }
    #[inline(always)]
    pub fn mul(self, b: Self) -> Self {
        if !self.valid() || !b.valid() {
            return Self::bad();
        }
        if self.zero() || b.zero() {
            return Self::p(0.);
        }
        let corners = [
            self.lo * b.lo,
            self.lo * b.hi,
            self.hi * b.lo,
            self.hi * b.hi,
        ];
        if corners.iter().any(|x| !x.is_finite()) {
            return Self::bad();
        }
        // Monotonic outward rounding commutes with extrema of these same
        // finite represented products (EXP-004 equivalence).
        Self {
            lo: corners
                .into_iter()
                .fold(f64::INFINITY, f64::min)
                .next_down(),
            hi: corners
                .into_iter()
                .fold(f64::NEG_INFINITY, f64::max)
                .next_up(),
        }
    }

    #[inline(always)]
    pub fn div(self, b: Self) -> Self {
        if !b.valid() || (b.lo <= 0. && b.hi >= 0.) {
            return Self::bad();
        }
        self.mul(Self {
            lo: (1. / b.hi).next_down(),
            hi: (1. / b.lo).next_up(),
        })
    }
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Poly {
    pub c: [I; 3],
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Range {
    pub lo: f64,
    pub hi: f64,
    pub negative: bool,
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum AdaptiveRange {
    Range(Range),
    NonFinite,
}
impl Poly {
    pub fn point(q: DenseQuadratic) -> Self {
        Self {
            c: [I::p(q.c0), I::p(q.c1), I::p(q.c2)],
        }
    }
    pub fn constant(x: f64) -> Self {
        Self {
            c: [I::p(x), I::p(0.), I::p(0.)],
        }
    }
    /// EXP005 only: the same interpolating polynomial, constructed from
    /// source differences so a large conserved offset does not widen curvature.
    pub fn adaptive_nodes(y: [f64; 3]) -> Self {
        if y.iter().any(|x| !x.is_finite()) {
            return Self { c: [I::bad(); 3] };
        }
        if y[0] == y[1] && y[1] == y[2] {
            return Self::constant(y[0]);
        }
        let a = I::p(y[0]);
        let d1 = I::p(y[1]).sub(a);
        let d2 = I::p(y[2]).sub(a);
        Self {
            c: [
                a,
                d1.mul(I::p(4.5)).sub(d2.mul(I::p(0.5))),
                d2.mul(I::p(1.5)).sub(d1.mul(I::p(4.5))),
            ],
        }
    }
    pub fn nodes(y: [f64; 3]) -> Self {
        if y.iter().any(|x| !x.is_finite()) {
            return Self { c: [I::bad(); 3] };
        }
        // Exact represented-source identity, not an interval-zero heuristic.
        if y[0] == y[1] && y[1] == y[2] {
            return Self::constant(y[0]);
        }
        let [a, b, c] = y.map(I::p);
        Self {
            c: [
                a,
                a.mul(I::p(-4.)).add(b.mul(I::p(4.5))).sub(c.mul(I::p(0.5))),
                a.mul(I::p(3.)).sub(b.mul(I::p(4.5))).add(c.mul(I::p(1.5))),
            ],
        }
    }
    #[inline(always)]
    pub fn add(self, b: Self) -> Self {
        Self {
            c: std::array::from_fn(|i| self.c[i].add(b.c[i])),
        }
    }
    #[inline(always)]
    pub fn sub(self, b: Self) -> Self {
        Self {
            c: std::array::from_fn(|i| self.c[i].sub(b.c[i])),
        }
    }
    pub fn scale(self, x: f64) -> Self {
        Self {
            c: self.c.map(|c| c.mul(I::p(x))),
        }
    }
    #[inline(always)]
    pub fn zero(self) -> bool {
        self.c.iter().all(|c| c.zero())
    }
    #[inline(always)]
    pub fn at(self, t: I) -> I {
        self.c[2].mul(t).add(self.c[1]).mul(t).add(self.c[0])
    }
    pub fn range(self) -> Option<Range> {
        if self.c.iter().any(|c| !c.valid()) {
            return None;
        }
        let mut values = [self.at(I::p(0.)), self.at(I::p(1.)), I::p(0.)];
        let mut count = 2;
        if !self.c[2].zero() {
            if self.c[2].lo <= 0. && self.c[2].hi >= 0. {
                return None;
            }
            let v = self.c[1].neg().div(self.c[2].mul(I::p(2.)));
            if !v.valid() {
                return None;
            }
            if v.lo > 0. && v.hi < 1. {
                values[2] = self.at(v);
                count = 3;
            } else if !(v.hi < 0. || v.lo > 1.) {
                return None;
            }
        }
        let values = &values[..count];
        if values.iter().any(|v| !v.valid()) {
            return None;
        }
        Some(Range {
            lo: values.iter().map(|v| v.lo).fold(f64::INFINITY, f64::min),
            hi: values
                .iter()
                .map(|v| v.hi)
                .fold(f64::NEG_INFINITY, f64::max),
            negative: values.iter().any(|v| v.hi < 0.),
        })
    }
    /// EXP-005-only supplement to the historical vertex certificate.  It
    /// first preserves the historical result unchanged, then proves monotonic
    /// range bounds from the outward derivative hull without dividing by c2.
    /// A general Horner hull covers finite cases without a sharper proof.
    pub fn adaptive_range_typed(self) -> AdaptiveRange {
        if let Some(range) = self.range() {
            return AdaptiveRange::Range(range);
        }
        if self.c.iter().any(|c| !c.valid()) {
            return AdaptiveRange::NonFinite;
        }
        let derivative = self.c[1].add(self.c[2].mul(I { lo: 0., hi: 2. }));
        if !derivative.valid() {
            return AdaptiveRange::NonFinite;
        }
        let endpoints = [self.at(I::p(0.)), self.at(I::p(1.))];
        if endpoints.iter().any(|x| !x.valid()) {
            return AdaptiveRange::NonFinite;
        }
        if !(derivative.lo > 0. || derivative.hi < 0.) {
            // Full interval inclusion remains available when no derivative or
            // vertex location can be certified. A negative lower hull bound
            // is not a witness of a negative actual state.
            let hull = self.at(I { lo: 0., hi: 1. });
            if !hull.valid() {
                return AdaptiveRange::NonFinite;
            }
            return AdaptiveRange::Range(Range {
                lo: hull.lo,
                hi: hull.hi,
                negative: endpoints.iter().any(|x| x.hi < 0.),
            });
        }
        AdaptiveRange::Range(Range {
            lo: endpoints.iter().map(|x| x.lo).fold(f64::INFINITY, f64::min),
            hi: endpoints
                .iter()
                .map(|x| x.hi)
                .fold(f64::NEG_INFINITY, f64::max),
            negative: endpoints.iter().any(|x| x.hi < 0.),
        })
    }
    #[cfg(test)]
    pub fn adaptive_range(self) -> Option<Range> {
        match self.adaptive_range_typed() {
            AdaptiveRange::Range(x) => Some(x),
            _ => None,
        }
    }
    #[inline(always)]
    pub fn nonnegative(self) -> Option<bool> {
        let r = self.range()?;
        if r.lo >= 0. {
            Some(true)
        } else if r.negative {
            Some(false)
        } else {
            None
        }
    }
}
pub(crate) fn point_nodes(y: [f64; 3]) -> DenseQuadratic {
    DenseQuadratic {
        c0: y[0],
        c1: -4. * y[0] + 4.5 * y[1] - 0.5 * y[2],
        c2: 3. * y[0] - 4.5 * y[1] + 1.5 * y[2],
    }
}
pub(crate) fn value(q: DenseQuadratic, t: f64) -> f64 {
    (q.c2 * t + q.c1) * t + q.c0
}
pub(crate) fn vertex(q: DenseQuadratic) -> Option<f64> {
    if q.c2 == 0. {
        None
    } else {
        let t = -q.c1 / (2. * q.c2);
        if t > 0. && t < 1. {
            Some(t)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn literal_corner_product(a: I, b: I) -> I {
        if !a.valid() || !b.valid() {
            return I::bad();
        }
        if a.zero() || b.zero() {
            return I::p(0.);
        }
        let corners = [a.lo * b.lo, a.lo * b.hi, a.hi * b.lo, a.hi * b.hi];
        if corners.iter().any(|x| !x.is_finite()) {
            return I::bad();
        }
        I {
            lo: corners
                .iter()
                .map(|x| x.next_down())
                .fold(f64::INFINITY, f64::min),
            hi: corners
                .iter()
                .map(|x| x.next_up())
                .fold(f64::NEG_INFINITY, f64::max),
        }
    }
    #[test]
    fn interval_multiplication_matches_literal_four_rounded_corners() {
        let mut cases = vec![
            I::p(0.),
            I::p(-0.),
            I::p(f64::from_bits(1)),
            I::p(-f64::from_bits(1)),
            I::p(f64::MIN_POSITIVE),
            I::p(-f64::MIN_POSITIVE),
            I::p(f64::MAX),
            I::p(-f64::MAX),
            I { lo: -2., hi: 3. },
            I { lo: -0., hi: 1. },
            I { lo: -1., hi: 0. },
            I { lo: 1., hi: 4. },
            I { lo: -4., hi: -1. },
            I::p(f64::INFINITY),
            I::bad(),
        ];
        let mut state = 0x8ab7_0145_32de_9013_u64;
        for _ in 0..96 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let a = f64::from_bits(state);
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let b = f64::from_bits(state);
            cases.push(I {
                lo: a.min(b),
                hi: a.max(b),
            });
        }
        for &a in &cases {
            for &b in &cases {
                let actual = a.mul(b);
                let expected = literal_corner_product(a, b);
                if expected.lo.is_nan() {
                    assert!(actual.lo.is_nan() && actual.hi.is_nan());
                } else {
                    assert_eq!(actual.lo.to_bits(), expected.lo.to_bits());
                    assert_eq!(actual.hi.to_bits(), expected.hi.to_bits());
                }
            }
        }
    }
    #[test]
    fn interval_domain_and_cancellation_are_fail_closed() {
        assert!(!I::p(1.).div(I { lo: -1., hi: 1. }).valid());
        assert!(!I::p(f64::MAX).mul(I::p(2.)).valid());
        assert!(I::p(1.).sub(I::p(1.)).zero());
        let uncertain = I {
            lo: -f64::EPSILON,
            hi: f64::EPSILON,
        };
        assert!(!uncertain.sub(uncertain).zero());
        assert!(Poly {
            c: [I::p(1.), I::p(0.1), uncertain]
        }
        .range()
        .is_none());
        let constant = Poly::nodes([4., 4., 4.]);
        assert_eq!(constant.range().unwrap().lo, 4.);
        assert_eq!(constant.range().unwrap().hi, 4.);
    }
    #[test]
    fn adaptive_range_derivative_hull_controls_retrospective_contract_reds() {
        // Retrospective controls: the historical proof is intentionally
        // unresolved when c2 straddles zero, while EXP-005's signed D proves
        // both almost-linear directions without treating c2 as zero.
        for c1 in [I { lo: 2., hi: 3. }, I { lo: -3., hi: -2. }] {
            let p = Poly {
                c: [I::p(4.), c1, I { lo: -0.1, hi: 0.1 }],
            };
            assert!(p.range().is_none());
            assert!(p.adaptive_range().is_some());
        }
        let ambiguous = Poly {
            c: [I::p(4.), I { lo: -0.1, hi: 0.1 }, I { lo: -0.1, hi: 0.1 }],
        };
        assert!(ambiguous.adaptive_range().is_some());
        let vertex = Poly {
            c: [I::p(1.), I::p(-2.), I::p(2.)],
        };
        assert_eq!(
            vertex.adaptive_range().unwrap().lo,
            vertex.range().unwrap().lo
        );
        assert!(Poly {
            c: [I::bad(), I::p(1.), I::p(0.)]
        }
        .adaptive_range()
        .is_none());
    }
    #[test]
    fn adaptive_range_separates_finite_full_hull_from_derived_overflow() {
        let ambiguous = Poly {
            c: [I::p(1.), I { lo: -0.1, hi: 0.1 }, I { lo: -0.1, hi: 0.1 }],
        };
        assert!(matches!(
            ambiguous.adaptive_range_typed(),
            AdaptiveRange::Range(_)
        ));
        let derivative_overflow = Poly {
            c: [I::p(1.), I::p(1.), I::p(f64::MAX)],
        };
        assert!(matches!(
            derivative_overflow.adaptive_range_typed(),
            AdaptiveRange::NonFinite
        ));
        let endpoint_overflow = Poly {
            c: [I::p(f64::MAX), I::p(f64::MAX), I::p(0.)],
        };
        assert!(matches!(
            endpoint_overflow.adaptive_range_typed(),
            AdaptiveRange::NonFinite
        ));
    }
    #[test]
    fn outward_products_cover_underflow_and_neighbors() {
        let tiny = f64::from_bits(1);
        let product = I::p(tiny).mul(I::p(0.5));
        assert!(product.lo <= 0. && product.hi >= tiny);
        let product = I::p(0.1).mul(I::p(0.2));
        assert!(product.lo < 0.1 * 0.2 && product.hi > 0.1 * 0.2);
        for c0 in [-f64::EPSILON, 0., f64::EPSILON] {
            let polynomial = Poly::point(DenseQuadratic { c0, c1: 0., c2: 0. });
            assert_eq!(polynomial.nonnegative(), Some(c0 >= 0.));
        }
    }

    #[test]
    fn prospective_horner_nearly_constant_range_controls() {
        for c0 in [-1., 0., 1.] {
            let p = Poly {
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
            };
            assert!(p.range().is_none());
            let AdaptiveRange::Range(r) = p.adaptive_range_typed() else {
                panic!("general finite hull missing")
            };
            for c1 in [-1e-8, 1e-8] {
                for c2 in [-1e-8, 1e-8] {
                    for theta in [0., 0.25, 0.5, 0.75, 1.] {
                        let value = (c2 * theta + c1) * theta + c0;
                        assert!(r.lo <= value && value <= r.hi);
                    }
                }
            }
            assert_eq!(r.negative, c0 < 0.);
        }
    }
    #[test]
    fn adaptive_precision_node_coefficients_and_near_constant_width() {
        for (nodes, coefficients) in [
            ([1., 2., 4.], [1., 3., 0.]),
            ([1., 2., 8.], [1., 1., 6.]),
            ([1., 2., 0.], [1., 5., -6.]),
        ] {
            let p = Poly::adaptive_nodes(nodes);
            for (c, true_c) in p.c.iter().zip(coefficients) {
                assert!(c.lo <= true_c && true_c <= c.hi);
            }
            for t in [0., 0.25, 0.5, 0.75, 1.] {
                let expected = coefficients[0] + coefficients[1] * t + coefficients[2] * t * t;
                let got = p.at(I::p(t));
                assert!(got.lo <= expected && expected <= got.hi);
            }
        }
        let h = 3450343.2557884394_f64;
        let p = Poly::adaptive_nodes([h, h.next_up(), h.next_up().next_up().next_up()]);
        assert!(!p.c[1].zero() || !p.c[2].zero());
        assert!(
            p.c[1].hi - p.c[1].lo < 1e-12,
            "near-constant coefficient cancellation is avoidable"
        );
        let c = Poly::adaptive_nodes([h; 3]);
        assert!(c.c[1].zero() && c.c[2].zero());
        assert!(matches!(
            Poly::adaptive_nodes([-1e308, 1e308, 1e308]).adaptive_range_typed(),
            AdaptiveRange::NonFinite
        ));
    }
}
