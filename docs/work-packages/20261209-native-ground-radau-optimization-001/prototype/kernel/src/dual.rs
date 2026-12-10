//! Compile-time physically sparse tangent forward differentiation of the admitted equations.
use std::ops::{Add, Div, Mul, Neg, Sub};
#[derive(Clone, Copy, Debug)]
pub(crate) struct D<const N: usize = 5> {
    pub v: f64,
    pub g: [f64; N],
}
impl<const N: usize> D<N> {
    pub fn c(v: f64) -> Self {
        Self { v, g: [0.0; N] }
    }
    pub fn variable(v: f64, i: usize) -> Self {
        let mut x = Self::c(v);
        x.g[i] = 1.0;
        x
    }
    fn chain(self, v: f64, slope: f64) -> Self {
        Self {
            v,
            g: self.g.map(|x| x * slope),
        }
    }
    pub fn lift(self, offset: usize) -> D<5> {
        let mut g = [0.; 5];
        for (j, x) in self.g.into_iter().enumerate() {
            g[offset + j] = x;
        }
        D { v: self.v, g }
    }
    pub fn ln(self) -> Self {
        self.chain(self.v.ln(), 1.0 / self.v)
    }
    pub fn log10(self) -> Self {
        self.chain(self.v.log10(), 1.0 / (self.v * std::f64::consts::LN_10))
    }
    pub fn exp(self) -> Self {
        let v = self.v.exp();
        self.chain(v, v)
    }
    pub fn cos(self) -> Self {
        self.chain(self.v.cos(), -self.v.sin())
    }
    pub fn powi(self, n: i32) -> Self {
        self.chain(self.v.powi(n), f64::from(n) * self.v.powi(n - 1))
    }
    pub fn pow_base(self, base: f64) -> Self {
        let v = base.powf(self.v);
        self.chain(v, v * base.ln())
    }
    pub fn finite(self) -> bool {
        self.v.is_finite() && self.g.iter().all(|x| x.is_finite())
    }
}
impl<const N: usize> Add for D<N> {
    type Output = Self;
    fn add(self, r: Self) -> Self {
        Self {
            v: self.v + r.v,
            g: std::array::from_fn(|i| self.g[i] + r.g[i]),
        }
    }
}
impl<const N: usize> Sub for D<N> {
    type Output = Self;
    fn sub(self, r: Self) -> Self {
        Self {
            v: self.v - r.v,
            g: std::array::from_fn(|i| self.g[i] - r.g[i]),
        }
    }
}
// The product rule necessarily adds the two tangent contributions.
#[allow(clippy::suspicious_arithmetic_impl)]
impl<const N: usize> Mul for D<N> {
    type Output = Self;
    fn mul(self, r: Self) -> Self {
        Self {
            v: self.v * r.v,
            g: std::array::from_fn(|i| self.g[i] * r.v + self.v * r.g[i]),
        }
    }
}
// The quotient rule necessarily subtracts the denominator tangent.
#[allow(clippy::suspicious_arithmetic_impl)]
impl<const N: usize> Div for D<N> {
    type Output = Self;
    fn div(self, r: Self) -> Self {
        let v = self.v / r.v;
        Self {
            v,
            g: std::array::from_fn(|i| (self.g[i] - v * r.g[i]) / r.v),
        }
    }
}
impl<const N: usize> Neg for D<N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            v: -self.v,
            g: self.g.map(|x| -x),
        }
    }
}
macro_rules! scalar_ops {
    ($trait:ident,$method:ident) => {
        impl<const N: usize> $trait<f64> for D<N> {
            type Output = D<N>;
            fn $method(self, r: f64) -> D<N> {
                self.$method(D::c(r))
            }
        }
        impl<const N: usize> $trait<D<N>> for f64 {
            type Output = D<N>;
            fn $method(self, r: D<N>) -> D<N> {
                D::c(self).$method(r)
            }
        }
    };
}
scalar_ops!(Add, add);
scalar_ops!(Sub, sub);
scalar_ops!(Mul, mul);
scalar_ops!(Div, div);
