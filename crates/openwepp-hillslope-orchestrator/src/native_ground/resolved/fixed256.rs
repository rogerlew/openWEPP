//! Fixed-precision arithmetic boundary for the ordinary cold-solar slab.
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    reason = "Every conversion is bounded by fixed binary64/256-bit representation limits."
)]

use astro_float_num::{BigFloat, RoundingMode, Sign, WORD_BIT_SIZE, Word};

pub(super) const PRECISION_BITS: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FixedError {
    NonFinite,
    Operation,
    Overflow,
}

#[derive(Debug, Clone)]
pub(super) struct Fixed256(BigFloat);

impl Fixed256 {
    pub(super) fn import(value: f64) -> Result<Self, FixedError> {
        if !value.is_finite() {
            return Err(FixedError::NonFinite);
        }
        let bits = value.to_bits();
        let sign = if bits >> 63 == 0 {
            Sign::Pos
        } else {
            Sign::Neg
        };
        let exponent_bits = ((bits >> 52) & 0x7ff) as i32;
        let fraction = bits & ((1_u64 << 52) - 1);
        if exponent_bits == 0 && fraction == 0 {
            let mut zero = BigFloat::new(PRECISION_BITS);
            zero.set_sign(sign);
            return Ok(Self(zero));
        }

        // Form the exact binary64 value M * 2^(e - 256) through the public
        // raw API. In particular, a binary64 subnormal is still a normal
        // arbitrary-precision value: normalize its nonzero fraction and
        // retain its physical exponent rather than using BigFloat::from_f64's
        // raw subnormal import.
        let (significand, shift, exponent) = if exponent_bits == 0 {
            let highest = 63 - fraction.leading_zeros() as usize;
            (fraction, 255 - highest, highest as i32 - 1073)
        } else {
            ((1_u64 << 52) | fraction, 203, exponent_bits - 1022)
        };
        let mut mantissa = [0 as Word; PRECISION_BITS / WORD_BIT_SIZE];
        for bit in 0..53 {
            if significand & (1_u64 << bit) != 0 {
                let destination = shift + bit;
                mantissa[destination / WORD_BIT_SIZE] |=
                    (1 as Word) << (destination % WORD_BIT_SIZE);
            }
        }
        let value = BigFloat::from_raw_parts(&mantissa, PRECISION_BITS, sign, exponent, false);
        if value.is_nan() || value.is_inf() {
            Err(FixedError::Operation)
        } else {
            Ok(Self(value))
        }
    }

    pub(super) fn add(&self, rhs: &Self) -> Result<Self, FixedError> {
        Self::checked(self.0.add(&rhs.0, PRECISION_BITS, RoundingMode::ToEven))
    }
    pub(super) fn sub(&self, rhs: &Self) -> Result<Self, FixedError> {
        Self::checked(self.0.sub(&rhs.0, PRECISION_BITS, RoundingMode::ToEven))
    }
    pub(super) fn mul(&self, rhs: &Self) -> Result<Self, FixedError> {
        Self::checked(self.0.mul(&rhs.0, PRECISION_BITS, RoundingMode::ToEven))
    }
    pub(super) fn div(&self, rhs: &Self) -> Result<Self, FixedError> {
        Self::checked(self.0.div(&rhs.0, PRECISION_BITS, RoundingMode::ToEven))
    }
    pub(super) fn sqrt(&self) -> Result<Self, FixedError> {
        Self::checked(self.0.sqrt(PRECISION_BITS, RoundingMode::ToEven))
    }

    /// Normalize a positive spectral group in its authenticated stored order.
    ///
    /// Each binary64 operand is imported exactly before the ordered 256-bit
    /// sum and nearest-even divisions.  Callers must not pre-normalize the
    /// values in binary64 or repair a residual band afterward.
    pub(super) fn normalize_positive_group(values: &[f64]) -> Result<Vec<Self>, FixedError> {
        if values.is_empty()
            || values
                .iter()
                .any(|value| !value.is_finite() || *value <= 0.)
        {
            return Err(FixedError::Operation);
        }
        let mut imported = Vec::with_capacity(values.len());
        let mut sum = Self::import(0.)?;
        for value in values {
            let imported_value = Self::import(*value)?;
            sum = sum.add(&imported_value)?;
            imported.push(imported_value);
        }
        if sum.cmp(&Self::import(0.)?)? != core::cmp::Ordering::Greater {
            return Err(FixedError::Operation);
        }
        imported.iter().map(|value| value.div(&sum)).collect()
    }

    pub(super) fn cmp(&self, rhs: &Self) -> Result<core::cmp::Ordering, FixedError> {
        self.0
            .cmp(&rhs.0)
            .map(|comparison| comparison.cmp(&0))
            .ok_or(FixedError::Operation)
    }

    pub(super) fn abs(&self) -> Self {
        let mut value = self.0.clone();
        value.set_sign(Sign::Pos);
        Self(value)
    }

    pub(super) fn neg(&self) -> Self {
        Self(self.0.neg())
    }

    /// Converts the finite raw astro-float representation to binary64.
    ///
    /// astro-float stores `M * 2^(e - p)`, with little-endian limb integer M
    /// and limb capacity p. This independently applies IEEE guard/sticky
    /// nearest-even rounding; astro-float's test-only converter truncates.
    pub(super) fn to_f64(&self) -> Result<f64, FixedError> {
        let (mantissa, _, sign, exponent, _) =
            self.0.as_raw_parts().ok_or(FixedError::NonFinite)?;
        let sign_bit = if sign == Sign::Neg { 1_u64 << 63 } else { 0 };
        if !any_set(mantissa, mantissa.len() * WORD_BIT_SIZE) {
            return Ok(f64::from_bits(sign_bit));
        }

        let capacity = mantissa
            .len()
            .checked_mul(WORD_BIT_SIZE)
            .ok_or(FixedError::Operation)?;
        let highest = highest_set_bit(mantissa).ok_or(FixedError::Operation)?;
        let unbiased = i64::from(exponent) + highest as i64 - capacity as i64;

        if unbiased >= -1022 {
            let mut significand = rounded_shift(mantissa, highest as i64 - 52)?;
            let mut rounded_exponent = unbiased;
            if significand == (1_u64 << 53) {
                significand >>= 1;
                rounded_exponent += 1;
            }
            if rounded_exponent > 1023 {
                return Err(FixedError::Overflow);
            }
            let exponent_bits = (rounded_exponent + 1023) as u64;
            return Ok(f64::from_bits(
                sign_bit | (exponent_bits << 52) | (significand & ((1_u64 << 52) - 1)),
            ));
        }

        // A subnormal fraction is an integer count of 2^-1074 units.
        let shift = capacity as i64 - i64::from(exponent) - 1074;
        let fraction = rounded_shift(mantissa, shift)?;
        if fraction >= (1_u64 << 52) {
            return Ok(f64::from_bits(sign_bit | (1_u64 << 52)));
        }
        Ok(f64::from_bits(sign_bit | fraction))
    }

    fn checked(value: BigFloat) -> Result<Self, FixedError> {
        if value.is_nan() || value.is_inf() {
            Err(FixedError::Operation)
        } else {
            Ok(Self(value))
        }
    }
}

fn highest_set_bit(words: &[Word]) -> Option<usize> {
    words.iter().rposition(|word| *word != 0).map(|index| {
        index * WORD_BIT_SIZE + (WORD_BIT_SIZE - 1 - words[index].leading_zeros() as usize)
    })
}

fn bit_at(words: &[Word], bit: usize) -> bool {
    let word = bit / WORD_BIT_SIZE;
    word < words.len() && (words[word] & ((1 as Word) << (bit % WORD_BIT_SIZE))) != 0
}

fn any_set(words: &[Word], end_exclusive: usize) -> bool {
    let whole_words = end_exclusive / WORD_BIT_SIZE;
    if words.iter().take(whole_words).any(|word| *word != 0) {
        return true;
    }
    let remainder = end_exclusive % WORD_BIT_SIZE;
    remainder != 0
        && whole_words < words.len()
        && (words[whole_words] & (((1 as Word) << remainder) - 1)) != 0
}

/// Returns `round_to_nearest_even(M * 2^-shift)` without floating arithmetic.
fn rounded_shift(words: &[Word], shift: i64) -> Result<u64, FixedError> {
    if shift <= 0 {
        let left = shift.checked_neg().ok_or(FixedError::Operation)? as usize;
        let highest = highest_set_bit(words).ok_or(FixedError::Operation)?;
        if highest.checked_add(left).ok_or(FixedError::Overflow)? >= 64 {
            return Err(FixedError::Overflow);
        }
        let mut value = 0_u64;
        for bit in 0..=highest {
            if bit_at(words, bit) {
                value |= 1_u64 << (bit + left);
            }
        }
        return Ok(value);
    }

    let shift = shift as usize;
    let highest = highest_set_bit(words).ok_or(FixedError::Operation)?;
    let retained_highest = highest.saturating_sub(shift);
    if retained_highest >= 64 {
        return Err(FixedError::Overflow);
    }
    let mut value = 0_u64;
    for bit in shift..=highest {
        if bit_at(words, bit) {
            value |= 1_u64 << (bit - shift);
        }
    }
    if bit_at(words, shift - 1) && (any_set(words, shift - 1) || value & 1 != 0) {
        value = value.checked_add(1).ok_or(FixedError::Overflow)?;
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    const ONE_LIMB: u64 = 1_u64 << 63;

    fn raw(limbs: [u64; 4], exponent: i32, sign: Sign) -> Fixed256 {
        let mut words = [0 as Word; PRECISION_BITS / WORD_BIT_SIZE];
        for (limb_index, limb) in limbs.iter().enumerate() {
            for bit in 0..64 {
                if limb & (1_u64 << bit) != 0 {
                    let destination = limb_index * 64 + bit;
                    words[destination / WORD_BIT_SIZE] |=
                        (1 as Word) << (destination % WORD_BIT_SIZE);
                }
            }
        }
        Fixed256(BigFloat::from_raw_parts(
            &words,
            PRECISION_BITS,
            sign,
            exponent,
            false,
        ))
    }

    fn raw_limbs(words: &[Word]) -> [u64; 4] {
        let mut limbs = [0_u64; 4];
        for (limb_index, limb) in limbs.iter_mut().enumerate() {
            for bit in 0..64 {
                if bit_at(words, limb_index * 64 + bit) {
                    *limb |= 1_u64 << bit;
                }
            }
        }
        limbs
    }
    fn bits(value: Result<f64, FixedError>) -> u64 {
        value.expect("finite conversion").to_bits()
    }

    fn f64_hex(value: &str) -> f64 {
        f64::from_bits(u64::from_str_radix(value, 16).expect("hex binary64"))
    }

    fn expected_limbs(value: &serde_json::Value) -> [u64; 4] {
        let limbs = value["mantissa_le_u64_hex"]
            .as_array()
            .expect("four expected limbs");
        core::array::from_fn(|index| {
            u64::from_str_radix(limbs[index].as_str().expect("limb string"), 16).expect("limb hex")
        })
    }

    #[test]
    fn exact_imports_round_trip_including_signed_zero() {
        for value in [
            0.0,
            -0.0,
            1.0,
            -1.5,
            f64::MIN_POSITIVE,
            f64::from_bits(1),
            f64::MAX,
        ] {
            assert_eq!(
                bits(Fixed256::import(value).and_then(|fixed| fixed.to_f64())),
                value.to_bits()
            );
        }
    }

    #[test]
    fn normal_nearest_even_ties_neighbors_and_carry() {
        assert_eq!(
            bits(raw([0, 0, 0, ONE_LIMB], 1, Sign::Pos).to_f64()),
            0x3ff0_0000_0000_0000
        );
        // 1 + half ulp: lower significand is even.
        assert_eq!(
            bits(raw([0, 0, 0, ONE_LIMB | (1_u64 << 10)], 1, Sign::Pos).to_f64()),
            0x3ff0_0000_0000_0000
        );
        assert_eq!(
            bits(
                raw(
                    [0, 0, 0, ONE_LIMB + (1_u64 << 10) - (1_u64 << 9)],
                    1,
                    Sign::Pos
                )
                .to_f64()
            ),
            0x3ff0_0000_0000_0000
        );
        assert_eq!(
            bits(
                raw(
                    [0, 0, 0, ONE_LIMB | (1_u64 << 10) | (1_u64 << 9)],
                    1,
                    Sign::Pos
                )
                .to_f64()
            ),
            0x3ff0_0000_0000_0001
        );
        assert_eq!(
            bits(raw([1, 0, 0, ONE_LIMB | (1_u64 << 10)], 1, Sign::Pos).to_f64()),
            0x3ff0_0000_0000_0001
        );
        // 1 + 1.5 ulp: lower significand is odd, so the tie rounds upward.
        assert_eq!(
            bits(raw([0, 0, 0, ONE_LIMB | (3_u64 << 10)], 1, Sign::Pos).to_f64()),
            0x3ff0_0000_0000_0002
        );
        // 2 - half ulp rounds through the significand carry to 2.
        assert_eq!(
            bits(raw([0, 0, 0, u64::MAX << 10], 1, Sign::Pos).to_f64()),
            0x4000_0000_0000_0000
        );
    }

    #[test]
    fn subnormal_boundary_and_overflow_are_exact() {
        assert_eq!(
            bits(
                Fixed256::import(f64::from_bits(0x000f_ffff_ffff_ffff))
                    .and_then(|fixed| fixed.to_f64())
            ),
            0x000f_ffff_ffff_ffff
        );
        assert_eq!(
            bits(Fixed256::import(f64::MIN_POSITIVE).and_then(|fixed| fixed.to_f64())),
            0x0010_0000_0000_0000
        );
        // Half minimum subnormal ties to even zero; neighboring values bracket it.
        assert_eq!(bits(raw([u64::MAX; 4], -1075, Sign::Pos).to_f64()), 0);
        assert_eq!(bits(raw([0, 0, 0, ONE_LIMB], -1074, Sign::Pos).to_f64()), 0);
        assert_eq!(bits(raw([1, 0, 0, ONE_LIMB], -1074, Sign::Pos).to_f64()), 1);
        // A normalized arbitrary-precision e=-1073 raw value is min-subnormal.
        assert_eq!(bits(raw([0, 0, 0, ONE_LIMB], -1073, Sign::Pos).to_f64()), 1);
        // The midpoint between one and two minimum subnormals rounds to even two.
        assert_eq!(
            bits(raw([0, 0, 0, ONE_LIMB | (1_u64 << 62)], -1073, Sign::Pos).to_f64()),
            2
        );
        assert!(matches!(
            raw([0, 0, 0, ONE_LIMB], 1025, Sign::Pos).to_f64(),
            Err(FixedError::Overflow)
        ));
    }

    #[test]
    fn fixed_arithmetic_is_exact_at_the_boundary_and_rejects_domains() {
        let two = Fixed256::import(2.0).expect("finite import");
        let three = Fixed256::import(3.0).expect("finite import");
        assert_eq!(
            bits(two.add(&three).and_then(|value| value.to_f64())),
            5.0_f64.to_bits()
        );
        assert_eq!(
            bits(two.mul(&three).and_then(|value| value.to_f64())),
            6.0_f64.to_bits()
        );
        assert_eq!(
            bits(three.sub(&two).and_then(|value| value.to_f64())),
            1.0_f64.to_bits()
        );
        assert_eq!(
            bits(two.sqrt().and_then(|value| value.to_f64())),
            2.0_f64.sqrt().to_bits()
        );
        let zero = Fixed256::import(0.0).expect("zero import");
        let negative = Fixed256::import(-1.0).expect("negative import");
        let min_normal = Fixed256::import(f64::MIN_POSITIVE).expect("minimum normal import");
        let two_to_fifty_two =
            Fixed256::import(4_503_599_627_370_496.0).expect("power-of-two import");
        assert!(matches!(two.div(&zero), Err(FixedError::Operation)));
        assert!(matches!(negative.sqrt(), Err(FixedError::Operation)));
        assert_eq!(
            bits(
                min_normal
                    .div(&two_to_fifty_two)
                    .and_then(|value| value.to_f64())
            ),
            1
        );
        assert!(matches!(
            Fixed256::import(f64::NAN),
            Err(FixedError::NonFinite)
        ));
        assert!(matches!(
            Fixed256::import(f64::INFINITY),
            Err(FixedError::NonFinite)
        ));
    }

    #[test]
    fn sqrt_three_has_the_independent_256_bit_nearest_even_raw_value() {
        let three = Fixed256::import(3.0).expect("finite import");
        let root = three.sqrt().expect("positive square root");
        let (mantissa, significant_bits, sign, exponent, inexact) =
            root.0.as_raw_parts().expect("finite raw parts");
        assert_eq!(significant_bits, PRECISION_BITS);
        assert_eq!(sign, Sign::Pos);
        assert_eq!(exponent, 1);
        assert!(inexact);
        assert_eq!(
            raw_limbs(mantissa),
            [
                0x6390_5324_3722_d371,
                0x92ec_1a66_29ed_23cc,
                0x92ba_16b8_3c5c_1dc4,
                0xddb3_d742_c265_539d,
            ]
        );
    }

    #[test]
    fn comparison_and_sign_helpers_preserve_256_bit_values() {
        let one = Fixed256::import(1.0).expect("finite import");
        let one_plus_two_to_minus_two_hundred = raw([0, 1_u64 << 55, 0, ONE_LIMB], 1, Sign::Pos);
        assert_eq!(
            bits(one.to_f64()),
            bits(one_plus_two_to_minus_two_hundred.to_f64())
        );
        assert_eq!(
            one_plus_two_to_minus_two_hundred.cmp(&one),
            Ok(core::cmp::Ordering::Greater)
        );
        let negative = one.neg();
        assert_eq!(bits(negative.abs().to_f64()), 1.0_f64.to_bits());
        assert_eq!(bits(negative.to_f64()), (-1.0_f64).to_bits());
    }

    #[test]
    fn ordered_nir_group_normalization_matches_independent_integer_vectors() {
        let scalar_vectors = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/native-b-daylight-control-r1/fixed256-exact-scalars-r1.json"
        ));
        assert_eq!(
            format!("{:x}", Sha256::digest(scalar_vectors.as_bytes())),
            "fb72e57c26c2d7488e9b5c11be03d3c0209299041b1854a5b9c6dbbe5fc3966e",
            "a changed scalar fixture is not an accepted expectation"
        );
        let vectors: serde_json::Value =
            serde_json::from_str(scalar_vectors).expect("independent normalization vectors");
        let basis = super::super::raw_optics::ColdRawBasis::embedded()
            .expect("authenticated embedded raw basis");
        for (group_index, group) in vectors["groups"]
            .as_array()
            .expect("groups")
            .iter()
            .enumerate()
        {
            let raw = group["raw_f64_bits"].as_array().expect("raw weights");
            let weights: Vec<f64> = raw
                .iter()
                .map(|value| f64_hex(value.as_str().expect("raw weight hex")))
                .collect();
            let direct = group_index == 0;
            let authenticated = basis.nir_weights(direct);
            let expected_bits: [u64; 4] = weights
                .iter()
                .map(|value| value.to_bits())
                .collect::<Vec<_>>()
                .try_into()
                .expect("four expected weights");
            assert_eq!(
                authenticated.map(f64::to_bits),
                expected_bits,
                "frozen vector must retain the authenticated stored order"
            );
            let normalized = basis
                .normalized_nir_weights(direct)
                .expect("positive authenticated NIR group");
            for (actual, expected) in normalized.iter().zip(
                group["normalized"]
                    .as_array()
                    .expect("independent normalized values"),
            ) {
                let (mantissa, _, sign, exponent, _) =
                    actual.0.as_raw_parts().expect("finite normalized value");
                assert_eq!(sign, Sign::Pos);
                assert_eq!(
                    exponent,
                    expected["exponent"].as_i64().expect("exponent") as i32
                );
                assert_eq!(raw_limbs(mantissa), expected_limbs(expected));
            }
            let reversed: Vec<f64> = weights.iter().copied().rev().collect();
            let mismatched = Fixed256::normalize_positive_group(&reversed)
                .expect("reversed positive group remains arithmetic-valid");
            assert_ne!(
                raw_limbs(mismatched[0].0.as_raw_parts().expect("finite").0),
                expected_limbs(&group["normalized"][0]),
                "a changed stored band order must fail the exact-vector comparator"
            );
        }
    }

    #[test]
    fn nir_group_normalization_rejects_nonpositive_and_nonfinite_weights() {
        for invalid in [
            vec![],
            vec![1., 0.],
            vec![1., -0.5],
            vec![1., f64::NAN],
            vec![1., f64::INFINITY],
        ] {
            assert!(Fixed256::normalize_positive_group(&invalid).is_err());
        }
    }
}
