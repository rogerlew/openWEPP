//! Fixed five-tangent forward differentiation of the admitted equations.
use std::ops::{Add, Div, Mul, Neg, Sub};
#[derive(Clone, Copy, Debug)]
pub(crate) struct D {
    pub v: f64,
    pub g: [f64; 5],
}
impl D {
    pub fn c(v: f64) -> Self {
        Self { v, g: [0.0; 5] }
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
    pub fn tanh(self) -> Self {
        let v = self.v.tanh();
        self.chain(v, 1.0 - v * v)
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
impl Add for D {
    type Output = Self;
    fn add(self, r: Self) -> Self {
        Self {
            v: self.v + r.v,
            g: std::array::from_fn(|i| self.g[i] + r.g[i]),
        }
    }
}
impl Sub for D {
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
impl Mul for D {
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
impl Div for D {
    type Output = Self;
    fn div(self, r: Self) -> Self {
        let v = self.v / r.v;
        Self {
            v,
            g: std::array::from_fn(|i| (self.g[i] - v * r.g[i]) / r.v),
        }
    }
}
impl Neg for D {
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
        impl $trait<f64> for D {
            type Output = D;
            fn $method(self, r: f64) -> D {
                self.$method(D::c(r))
            }
        }
        impl $trait<D> for f64 {
            type Output = D;
            fn $method(self, r: D) -> D {
                D::c(self).$method(r)
            }
        }
    };
}
scalar_ops!(Add, add);
scalar_ops!(Sub, sub);
scalar_ops!(Mul, mul);
scalar_ops!(Div, div);
