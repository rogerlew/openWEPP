//! Fixed-256 delta-Eddington slab transfer and boundary composition.
#![allow(
    clippy::needless_range_loop,
    clippy::nonminimal_bool,
    reason = "Fixed-size transfer matrices retain indexed provenance and explicit fail-closed predicates."
)]

use super::fixed256::{Fixed256, FixedError};
use core::cmp::Ordering;

type Matrix = Vec<Vec<Fixed256>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SolarSlabError {
    Domain(&'static str),
    Arithmetic,
}
#[derive(Debug, Clone, Copy)]
pub(super) struct RawLayer {
    pub extinction_m2_kg: f64,
    pub single_scatter_albedo: f64,
    pub asymmetry: f64,
    pub covered_mass_kg_m2: f64,
    pub cover_fraction: f64,
}
#[derive(Debug, Clone)]
pub(super) struct SlabResponse {
    #[cfg(test)]
    pub top_net: Fixed256,
    #[cfg(test)]
    pub snow_absorbed_face: Fixed256,
    pub snow_absorbed_integral: Fixed256,
    pub floor_absorbed: Fixed256,
    #[cfg(test)]
    pub floor_downward: Fixed256,
}

fn f(v: f64) -> Result<Fixed256, SolarSlabError> {
    Fixed256::import(v).map_err(|_| SolarSlabError::Domain("nonfinite input"))
}
fn e<T>(v: Result<T, FixedError>) -> Result<T, SolarSlabError> {
    v.map_err(|_| SolarSlabError::Arithmetic)
}
fn add(a: &Fixed256, b: &Fixed256) -> Result<Fixed256, SolarSlabError> {
    e(a.add(b))
}
fn sub(a: &Fixed256, b: &Fixed256) -> Result<Fixed256, SolarSlabError> {
    e(a.sub(b))
}
fn mul(a: &Fixed256, b: &Fixed256) -> Result<Fixed256, SolarSlabError> {
    e(a.mul(b))
}
fn div(a: &Fixed256, b: &Fixed256) -> Result<Fixed256, SolarSlabError> {
    e(a.div(b))
}
fn gt(a: &Fixed256, b: &Fixed256) -> Result<bool, SolarSlabError> {
    Ok(e(a.cmp(b))? == Ordering::Greater)
}
fn nonnegative(value: &Fixed256) -> Result<bool, SolarSlabError> {
    Ok(e(value.cmp(&zero()?))? != Ordering::Less)
}
fn within(value: &Fixed256, bound: &Fixed256) -> Result<bool, SolarSlabError> {
    Ok(e(value.abs().cmp(bound))? != Ordering::Greater)
}
fn all_nonnegative(values: &[Fixed256]) -> Result<bool, SolarSlabError> {
    for value in values {
        if !nonnegative(value)? {
            return Ok(false);
        }
    }
    Ok(true)
}
fn zero() -> Result<Fixed256, SolarSlabError> {
    f(0.)
}
fn one() -> Result<Fixed256, SolarSlabError> {
    f(1.)
}
fn matrix(r: usize, c: usize) -> Result<Matrix, SolarSlabError> {
    let z = zero()?;
    Ok(vec![vec![z; c]; r])
}
fn identity(n: usize) -> Result<Matrix, SolarSlabError> {
    let mut m = matrix(n, n)?;
    let one = one()?;
    for i in 0..n {
        m[i][i] = one.clone();
    }
    Ok(m)
}
fn matmul(a: &Matrix, b: &Matrix) -> Result<Matrix, SolarSlabError> {
    if a[0].len() != b.len() {
        return Err(SolarSlabError::Arithmetic);
    }
    let mut out = matrix(a.len(), b[0].len())?;
    for i in 0..a.len() {
        for j in 0..b[0].len() {
            for k in 0..b.len() {
                out[i][j] = add(&out[i][j], &mul(&a[i][k], &b[k][j])?)?;
            }
        }
    }
    Ok(out)
}
fn matvec(a: &Matrix, v: &[Fixed256]) -> Result<Vec<Fixed256>, SolarSlabError> {
    if a[0].len() != v.len() {
        return Err(SolarSlabError::Arithmetic);
    }
    let mut out = vec![zero()?; a.len()];
    for i in 0..a.len() {
        for k in 0..v.len() {
            out[i] = add(&out[i], &mul(&a[i][k], &v[k])?)?;
        }
    }
    Ok(out)
}
fn infinity_norm(a: &Matrix) -> Result<Fixed256, SolarSlabError> {
    let mut n = zero()?;
    for row in a {
        let mut sum = zero()?;
        for x in row {
            sum = add(&sum, &x.abs())?;
        }
        if gt(&sum, &n)? {
            n = sum;
        }
    }
    Ok(n)
}

fn join(upper: &Matrix, lower: &Matrix) -> Result<(Matrix, Matrix, Matrix), SolarSlabError> {
    let mut reflected = zero()?;
    for k in 0..2 {
        reflected = add(&reflected, &mul(&lower[2][k], &upper[k][2])?)?;
    }
    let d = sub(&one()?, &reflected)?;
    if !gt(&d, &zero()?)? {
        return Err(SolarSlabError::Domain(
            "nonpositive multiple-reflection denominator",
        ));
    }
    let mut top = identity(3)?;
    for j in 0..2 {
        let mut numerator = zero()?;
        for k in 0..2 {
            numerator = add(&numerator, &mul(&lower[2][k], &upper[k][j])?)?;
        }
        top[2][j] = div(&numerator, &d)?;
    }
    top[2][2] = div(&lower[2][2], &d)?;
    let mut bottom = identity(3)?;
    for i in 0..2 {
        for j in 0..3 {
            bottom[i][j] = zero()?;
            for k in 0..3 {
                bottom[i][j] = add(&bottom[i][j], &mul(&upper[i][k], &top[k][j])?)?;
            }
        }
    }
    let mut result = matrix(4, 3)?;
    for i in 0..2 {
        for j in 0..3 {
            for k in 0..3 {
                result[i][j] = add(&result[i][j], &mul(&lower[i][k], &bottom[k][j])?)?;
            }
        }
    }
    for j in 0..3 {
        for k in 0..3 {
            result[2][j] = add(&result[2][j], &mul(&upper[2][k], &top[k][j])?)?;
            result[3][j] = add(&result[3][j], &mul(&upper[3][k], &top[k][j])?)?;
            result[3][j] = add(&result[3][j], &mul(&lower[3][k], &bottom[k][j])?)?;
        }
    }
    Ok((result, top, bottom))
}

fn exp_taylor64(mut g: Matrix) -> Result<(Matrix, usize), SolarSlabError> {
    let mut count = 0;
    while gt(&infinity_norm(&g)?, &one()?)? {
        for row in &mut g {
            for x in row {
                *x = div(x, &f(2.)?)?;
            }
        }
        count += 1;
    }
    let mut sum = identity(4)?;
    let mut term = identity(4)?;
    for k in 1..=64 {
        term = matmul(&term, &g)?;
        let k = f(f64::from(k))?;
        for row in &mut term {
            for x in row {
                *x = div(x, &k)?;
            }
        }
        for i in 0..4 {
            for j in 0..4 {
                sum[i][j] = add(&sum[i][j], &term[i][j])?;
            }
        }
    }
    Ok((sum, count))
}

fn response(layer: &RawLayer, mu: &Fixed256) -> Result<Matrix, SolarSlabError> {
    if !layer.extinction_m2_kg.is_finite()
        || layer.extinction_m2_kg < 0.
        || !layer.single_scatter_albedo.is_finite()
        || !(0. ..=1.).contains(&layer.single_scatter_albedo)
        || !layer.asymmetry.is_finite()
        || !(0. ..1.).contains(&layer.asymmetry)
        || !layer.covered_mass_kg_m2.is_finite()
        || layer.covered_mass_kg_m2 < 0.
    {
        return Err(SolarSlabError::Domain("unsupported layer"));
    }
    if !matches!(e(mu.cmp(&zero()?))?, Ordering::Greater)
        || !matches!(e(mu.cmp(&one()?))?, Ordering::Less | Ordering::Equal)
    {
        return Err(SolarSlabError::Domain("unsupported cosine"));
    }
    let tau = mul(&f(layer.extinction_m2_kg)?, &f(layer.covered_mass_kg_m2)?)?;
    let w = f(layer.single_scatter_albedo)?;
    let g = f(layer.asymmetry)?;
    let one = one()?;
    let two = f(2.)?;
    let root = e(f(3.)?.sqrt())?;
    let a = sub(&one, &mul(&w, &mul(&g, &g)?)?)?;
    if !gt(&a, &zero()?)? {
        return Err(SolarSlabError::Domain("delta scaling"));
    }
    let x = mul(&a, &tau)?;
    let omega = div(&mul(&w, &sub(&one, &mul(&g, &g)?)?)?, &a)?;
    let beta = div(&g, &add(&one, &g)?)?;
    let p = div(
        &mul(&root, &sub(&two, &mul(&omega, &add(&one, &beta)?)?)?)?,
        &two,
    )?;
    let q = div(&mul(&root, &mul(&omega, &sub(&one, &beta)?)?)?, &two)?;
    let c = div(&sub(&one, &mul(&mul(&root, &beta)?, mu)?)?, &two)?;
    let mut h = matrix(4, 4)?;
    h[0][0] = mul(&p, &x)?.neg();
    h[0][1] = mul(&div(&mul(&omega, &sub(&one, &c)?)?, mu)?, &x)?;
    h[0][2] = mul(&q, &x)?;
    h[1][1] = div(&x, mu)?.neg();
    h[2][0] = mul(&q, &x)?.neg();
    h[2][1] = mul(&div(&mul(&omega, &c)?, mu)?, &x)?.neg();
    h[2][2] = mul(&p, &x)?;
    let r = mul(&root, &sub(&one, &omega)?)?;
    h[3][0] = mul(&r, &x)?;
    h[3][1] = mul(&div(&sub(&one, &omega)?, mu)?, &x)?;
    h[3][2] = mul(&r, &x)?;
    let (transfer, count) = exp_taylor64(h)?;
    if !gt(&transfer[2][2], &zero()?)? {
        return Err(SolarSlabError::Domain("singular upward transfer"));
    }
    let mut incident = identity(3)?;
    for j in 0..2 {
        incident[2][j] = div(&transfer[2][j], &transfer[2][2])?.neg();
    }
    incident[2][2] = div(&one, &transfer[2][2])?;
    let mut out = matrix(4, 3)?;
    for i in 0..4 {
        for j in 0..3 {
            out[i][j] = transfer[i][j].clone();
        }
    }
    out = matmul(&out, &incident)?;
    out[2].clone_from(&incident[2]);
    for _ in 0..count {
        out = join(&out, &out)?.0;
    }
    Ok(out)
}

#[cfg(test)]
pub(super) fn response_matrix_for_test(layer: RawLayer, mu: f64) -> Result<Matrix, SolarSlabError> {
    response(&layer, &f(mu)?)
}

pub(super) fn boundary_response(
    layers: &[RawLayer],
    mu: f64,
    albedo: f64,
    direct: f64,
    diffuse: f64,
) -> Result<SlabResponse, SolarSlabError> {
    boundary_response_in_regime(
        layers,
        mu,
        albedo,
        direct,
        diffuse,
        1. ..=11.,
        "ordinary layer",
    )
}

/// r45 finite-slab entrance.  It shares the same transfer transport as the
/// resolved response but owns its distinct closed [0,1] mass support.
pub(super) fn unresolved_boundary_response(
    layers: &[RawLayer],
    mu: f64,
    albedo: f64,
    direct: f64,
    diffuse: f64,
) -> Result<SlabResponse, SolarSlabError> {
    boundary_response_in_regime(
        layers,
        mu,
        albedo,
        direct,
        diffuse,
        0. ..=1.,
        "unresolved layer",
    )
}

fn boundary_response_in_regime(
    layers: &[RawLayer],
    mu: f64,
    albedo: f64,
    direct: f64,
    diffuse: f64,
    mass_domain: std::ops::RangeInclusive<f64>,
    layer_domain: &'static str,
) -> Result<SlabResponse, SolarSlabError> {
    if layers.len() != 1
        || !mu.is_finite()
        || !(0. < mu && mu <= 1.)
        || !albedo.is_finite()
        || !(0. ..=1.).contains(&albedo)
        || !direct.is_finite()
        || direct < 0.
        || !diffuse.is_finite()
        || diffuse < 0.
    {
        return Err(SolarSlabError::Domain("boundary"));
    }
    let mu = f(mu)?;
    let alpha = f(albedo)?;
    let cover = f(layers[0].cover_fraction)?;
    if !gt(&cover, &zero()?)? || gt(&cover, &f(0.1)?)? {
        return Err(SolarSlabError::Domain("cover"));
    }
    for layer in layers {
        if !layer.cover_fraction.is_finite()
            || e(f(layer.cover_fraction)?.cmp(&cover))? != Ordering::Equal
            || !mass_domain.contains(&layer.covered_mass_kg_m2)
        {
            return Err(SolarSlabError::Domain(layer_domain));
        }
    }
    let z = zero()?;
    let o = one()?;
    let floor = vec![
        vec![o.clone(), z.clone(), z.clone()],
        vec![z.clone(), o.clone(), z.clone()],
        vec![alpha.clone(), alpha.clone(), z.clone()],
        vec![z.clone(), z.clone(), z.clone()],
    ];
    let mut slab: Option<Matrix> = None;
    for layer in layers.iter().rev() {
        let response = response(layer, &mu)?;
        slab = Some(match slab {
            None => response,
            Some(lower) => join(&response, &lower)?.0,
        });
    }
    let slab = slab.ok_or(SolarSlabError::Domain("empty slab"))?;
    let (stack, top, _) = join(&slab, &floor)?;
    let incoming = vec![f(diffuse)?, f(direct)?, z.clone()];
    let top_flux = matvec(&top, &incoming)?;
    let out = matvec(&slab, &top_flux)?;
    let stack_out = matvec(&stack, &incoming)?;
    let closure_bound = f(1e-40)?;
    if !all_nonnegative(&top_flux)? || !all_nonnegative(&out)? || !all_nonnegative(&stack_out)? {
        return Err(SolarSlabError::Domain("negative radiation"));
    }
    let entering = sub(&add(&top_flux[0], &top_flux[1])?, &out[2])?;
    let leaving = sub(&add(&out[0], &out[1])?, &top_flux[2])?;
    let snow_absorbed_face_covered = mul(&cover, &sub(&entering, &leaving)?)?;
    let snow_absorbed_integral = mul(&cover, &out[3])?;
    if !nonnegative(&snow_absorbed_face_covered)?
        || !nonnegative(&snow_absorbed_integral)?
        || !within(
            &sub(&snow_absorbed_face_covered, &snow_absorbed_integral)?,
            &closure_bound,
        )?
    {
        return Err(SolarSlabError::Domain("snow absorption closure"));
    }
    let total = add(&f(diffuse)?, &f(direct)?)?;
    let floor = add(
        &mul(&cover, &add(&stack_out[0], &stack_out[1])?)?,
        &mul(&sub(&o, &cover)?, &total)?,
    )?;
    let floor_abs = mul(&sub(&o, &alpha)?, &floor)?;
    let top_net = add(
        &mul(&cover, &sub(&total, &stack_out[2])?)?,
        &mul(&sub(&o, &cover)?, &mul(&sub(&o, &alpha)?, &total)?)?,
    )?;
    let snow_absorbed_face = sub(&top_net, &floor_abs)?;
    if !nonnegative(&floor)?
        || !nonnegative(&floor_abs)?
        || !nonnegative(&top_net)?
        || !nonnegative(&snow_absorbed_face)?
        || !within(
            &sub(&snow_absorbed_face, &snow_absorbed_integral)?,
            &closure_bound,
        )?
    {
        return Err(SolarSlabError::Domain("negative radiation"));
    }
    Ok(SlabResponse {
        #[cfg(test)]
        top_net,
        #[cfg(test)]
        snow_absorbed_face,
        snow_absorbed_integral,
        floor_absorbed: floor_abs,
        #[cfg(test)]
        floor_downward: floor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    const REFERENCE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/native-b-daylight-control-r1/solar-reference-r5.json"
    ));

    fn f64_hex(value: &serde_json::Value) -> f64 {
        let hex = value["f64_hex"].as_str().expect("binary64 hex");
        f64::from_bits(u64::from_str_radix(hex, 16).expect("binary64 bits"))
    }

    fn layer(vector: &serde_json::Value) -> RawLayer {
        let input = &vector["input"]["layers"][0];
        RawLayer {
            extinction_m2_kg: f64_hex(&input["extinction_m2_kg"]),
            single_scatter_albedo: f64_hex(&input["omega"]),
            asymmetry: f64_hex(&input["g"]),
            covered_mass_kg_m2: f64_hex(&input["covered_mass_kg_m2"]),
            cover_fraction: f64_hex(&input["cover_fraction"]),
        }
    }

    fn assert_reference_value(actual: f64, expected: &serde_json::Value, context: &str) {
        let expected = f64_hex(expected);
        let actual_bits = actual.to_bits();
        let expected_bits = expected.to_bits();
        if expected_bits == 0 || expected_bits == (1_u64 << 63) {
            assert_eq!(actual_bits, expected_bits, "{context}: zero must be exact");
            return;
        }
        assert!(actual.is_finite(), "{context}: non-finite actual");
        assert!(expected.is_finite(), "{context}: non-finite reference");
        assert_eq!(
            actual.is_sign_negative(),
            expected.is_sign_negative(),
            "{context}: wrong sign"
        );
        let difference = actual_bits.abs_diff(expected_bits);
        assert!(difference <= 2, "{context}: {difference} ULP exceeds 2");
    }

    fn response_value(value: &Fixed256) -> f64 {
        value.to_f64().expect("finite fixed response")
    }
    #[test]
    fn transparent_band_is_exactly_passive_and_reaches_the_floor() {
        let r = boundary_response(
            &[RawLayer {
                extinction_m2_kg: 0.,
                single_scatter_albedo: 0.,
                asymmetry: 0.,
                covered_mass_kg_m2: 4.,
                cover_fraction: 0.04,
            }],
            1.,
            0.,
            2.,
            3.,
        )
        .expect("transparent");
        assert_eq!(r.snow_absorbed_face.to_f64().expect("finite").to_bits(), 0);
        assert_eq!(
            r.floor_downward.to_f64().expect("finite").to_bits(),
            5_f64.to_bits()
        );
    }
    #[test]
    fn finite_scattering_band_has_a_canonical_response() {
        let r = boundary_response(
            &[RawLayer {
                extinction_m2_kg: 1.,
                single_scatter_albedo: 0.5,
                asymmetry: 0.2,
                covered_mass_kg_m2: 4.,
                cover_fraction: 0.04,
            }],
            1.,
            0.1,
            2.,
            3.,
        );
        assert!(r.is_ok());
    }

    #[test]
    fn independent_r5_response_matrix_vectors_compare_within_two_ulps() {
        assert_eq!(
            format!("{:x}", Sha256::digest(REFERENCE.as_bytes())),
            "7ecaf3e806403ec134442c654e82c7ddf0884e9599506dbe9bcaeceedace6268",
            "a changed r5 fixture is not an accepted comparator"
        );
        let reference: serde_json::Value = serde_json::from_str(REFERENCE).expect("frozen r5 JSON");
        let vectors = reference["response_vectors"]
            .as_array()
            .expect("response vectors");
        assert_eq!(vectors.len(), 540);
        for (case, vector) in vectors.iter().enumerate() {
            let matrix = response_matrix_for_test(layer(vector), f64_hex(&vector["input"]["mu"]))
                .unwrap_or_else(|error| panic!("response vector {case} rejected: {error:?}"));
            for (row, expected_row) in vector["matrix_rows_down_diffuse_down_direct_up_integral"]
                .as_array()
                .expect("four response rows")
                .iter()
                .enumerate()
            {
                for (column, expected) in expected_row
                    .as_array()
                    .expect("three columns")
                    .iter()
                    .enumerate()
                {
                    let actual = response_value(&matrix[row][column]);
                    assert!(
                        actual >= 0.,
                        "response {case} [{row},{column}] is nonpassive"
                    );
                    assert_reference_value(
                        actual,
                        expected,
                        &format!("response {case} [{row},{column}]"),
                    );
                }
            }
        }
    }

    #[test]
    fn independent_r5_boundary_receipts_compare_within_two_ulps() {
        let reference: serde_json::Value = serde_json::from_str(REFERENCE).expect("frozen r5 JSON");
        let vectors = reference["boundary_vectors"]
            .as_array()
            .expect("boundary vectors");
        assert_eq!(vectors.len(), 80);
        for (case, vector) in vectors.iter().enumerate() {
            let input = &vector["input"];
            let response = boundary_response(
                &[layer(vector)],
                f64_hex(&input["mu"]),
                f64_hex(&input["floor_albedo"]),
                f64_hex(&input["direct_top"]),
                f64_hex(&input["diffuse_top"]),
            )
            .unwrap_or_else(|error| panic!("boundary vector {case} rejected: {error:?}"));
            let receipt = &vector["receipt"];
            for (name, actual, expected) in [
                (
                    "top_net",
                    response_value(&response.top_net),
                    &receipt["top_net"],
                ),
                (
                    "snow_absorbed_face",
                    response_value(&response.snow_absorbed_face),
                    &receipt["net_absorbed"],
                ),
                (
                    "snow_absorbed_integral",
                    response_value(&response.snow_absorbed_integral),
                    &receipt["snow_absorbed_integral"],
                ),
                (
                    "floor_net",
                    response_value(&response.floor_absorbed),
                    &receipt["floor_net"],
                ),
                (
                    "floor_down",
                    response_value(&response.floor_downward),
                    &receipt["floor_down"],
                ),
            ] {
                assert!(actual >= 0., "boundary {case} {name} is nonpassive");
                assert_reference_value(actual, expected, &format!("boundary {case} {name}"));
            }
        }
    }

    #[test]
    fn unequal_split_layer_closes_at_the_retained_internal_bound() {
        let full = RawLayer {
            extinction_m2_kg: 2.,
            single_scatter_albedo: 0.5,
            asymmetry: 0.2,
            covered_mass_kg_m2: 0.75,
            cover_fraction: 0.04,
        };
        let first = RawLayer {
            covered_mass_kg_m2: 0.25,
            ..full
        };
        let final_two = RawLayer {
            covered_mass_kg_m2: 0.5,
            ..full
        };
        let full_response = response_matrix_for_test(full, 0.5).expect("full response");
        let first_response = response_matrix_for_test(first, 0.5).expect("first third response");
        let final_response =
            response_matrix_for_test(final_two, 0.5).expect("final two thirds response");
        let joined = join(&first_response, &final_response)
            .expect("positive interface denominator")
            .0;
        let bound = f(1e-40).expect("finite bound");
        for row in 0..4 {
            for column in 0..3 {
                assert!(
                    within(
                        &sub(&full_response[row][column], &joined[row][column])
                            .expect("finite response difference"),
                        &bound,
                    )
                    .expect("finite closure comparison"),
                    "unequal split response [{row},{column}] exceeded the retained 1e-40 bound"
                );
            }
        }
    }

    #[test]
    fn reference_negative_domains_remain_rejected() {
        let valid = RawLayer {
            extinction_m2_kg: 1.,
            single_scatter_albedo: 0.5,
            asymmetry: 0.2,
            covered_mass_kg_m2: 4.,
            cover_fraction: 0.04,
        };
        assert!(
            response_matrix_for_test(
                RawLayer {
                    extinction_m2_kg: -1.,
                    ..valid
                },
                0.5,
            )
            .is_err()
        );
        assert!(response_matrix_for_test(valid, 0.).is_err());
        assert!(
            response_matrix_for_test(
                RawLayer {
                    single_scatter_albedo: 1.1,
                    ..valid
                },
                0.5,
            )
            .is_err()
        );
        let mut upper = matrix(4, 3).expect("matrix");
        let mut lower = matrix(4, 3).expect("matrix");
        upper[0][2] = one().expect("one");
        lower[2][0] = one().expect("one");
        assert!(join(&upper, &lower).is_err());
    }

    #[test]
    fn boundary_rejects_unsupported_ordinary_layer_domains() {
        let admitted = RawLayer {
            extinction_m2_kg: 1.,
            single_scatter_albedo: 0.5,
            asymmetry: 0.2,
            covered_mass_kg_m2: 4.,
            cover_fraction: 0.04,
        };
        let call = |layers: &[RawLayer]| boundary_response(layers, 0.5, 0.1, 1., 0.);
        assert!(call(&[admitted, admitted]).is_err());
        assert!(
            call(&[RawLayer {
                cover_fraction: 0.,
                ..admitted
            }])
            .is_err()
        );
        assert!(
            call(&[RawLayer {
                cover_fraction: 0.100_000_000_000_000_02,
                ..admitted
            }])
            .is_err()
        );
        assert!(
            call(&[RawLayer {
                covered_mass_kg_m2: 1.0_f64.next_down(),
                ..admitted
            }])
            .is_err()
        );
        assert!(
            call(&[RawLayer {
                covered_mass_kg_m2: 4.0_f64.next_down(),
                ..admitted
            }])
            .is_ok()
        );
        assert!(
            call(&[RawLayer {
                covered_mass_kg_m2: 11.000_000_000_000_002,
                ..admitted
            }])
            .is_err()
        );
    }
}
