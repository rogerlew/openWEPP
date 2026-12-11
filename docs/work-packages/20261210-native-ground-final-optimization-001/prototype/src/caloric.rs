//! Printed v2 soil forward law and its one bounded inverse for dense extrema.
use crate::*;
pub(crate) const TF: f64 = 273.15;
pub(crate) const LF: f64 = 333600.;
pub(crate) const CI: f64 = 2106.;
pub(crate) const CW: f64 = 4218.;
pub(crate) fn cd(g: &GeometryInput, i: usize) -> f64 {
    g.soil_layer_depths_m[i] * (1. - g.soil_porosity) * g.soil_solid_volumetric_heat_capacity_j_m3_k
}
pub(crate) fn litter_cd(g: &GeometryInput) -> f64 {
    g.litter_depth_m * g.litter_dry_density_kg_m3 * g.litter_dry_specific_heat_j_kg_k
}
pub(crate) fn fields(g: &GeometryInput, i: usize, t: f64) -> Result<(f64, f64, f64), SupportError> {
    if i >= 3 || !t.is_finite() || !(250. ..=320.).contains(&t) {
        return Err(SupportError::InvalidInput {
            field: "soil_projection",
        });
    }
    let m = g.soil_total_water_kg_m2[i];
    let w = if m == 0. || t >= TF {
        m
    } else {
        let x = LF * (TF - t) / (9.80616 * t * g.soil_saturated_suction_m);
        let logcap = (1000. * g.soil_layer_depths_m[i] * g.soil_porosity).ln()
            - x.ln() / g.soil_clapp_hornberger_b;
        if logcap >= m.ln() {
            m
        } else {
            logcap.exp()
        }
    };
    let dry = cd(g, i) * (t - TF);
    let ice = (m - w) * CI * (t - TF);
    let liquid = w * (LF + CW * (t - TF));
    let h = dry + ice + liquid;
    if !h.is_finite() || !w.is_finite() {
        return Err(SupportError::NonFinite {
            operand: "soil_forward",
        });
    }
    Ok((h, w, dry.abs() + ice.abs() + liquid.abs()))
}
pub fn soil_extremum_inverse(
    g: &GeometryInput,
    i: usize,
    h: f64,
) -> Result<SoilExtremumInverse, SupportError> {
    inverse_counted(g, i, h, &mut 0)
}
pub(crate) fn inverse_counted(
    g: &GeometryInput,
    i: usize,
    h: f64,
    iterations: &mut u16,
) -> Result<SoilExtremumInverse, SupportError> {
    inverse_counted_with_width(g, i, h, iterations, 1e-10)
}
pub(crate) fn adaptive_inverse_counted(
    g: &GeometryInput,
    i: usize,
    h: f64,
    iterations: &mut u16,
) -> Result<SoilExtremumInverse, SupportError> {
    inverse_counted_with_width(g, i, h, iterations, 1e-13)
}
pub(crate) fn inverse_counted_with_width(
    g: &GeometryInput,
    i: usize,
    h: f64,
    iterations: &mut u16,
    width: f64,
) -> Result<SoilExtremumInverse, SupportError> {
    if !width.is_finite() {
        return Err(SupportError::NonFinite {
            operand: "inverse_precision",
        });
    }
    if width <= 0. || width > 1e-10 {
        return Err(SupportError::InvalidInput {
            field: "inverse_precision",
        });
    }
    if i >= 3 || !h.is_finite() {
        return Err(SupportError::InvalidInput {
            field: "soil_extremum",
        });
    }
    native_ground_radau_proof::PreparedGeometry::new(g.clone())
        .map_err(|error| SupportError::Primitive { error })?;
    let m = g.soil_total_water_kg_m2[i];
    if m == 0. || h >= LF * m {
        let t = if m == 0. {
            TF + h / cd(g, i)
        } else {
            TF + (h - LF * m) / (cd(g, i) + CW * m)
        };
        let (actual, w, sum) = fields(g, i, t)?;
        if (actual - h).abs() > 1e-6_f64.max(1e-12 * (sum + h.abs())) {
            return Err(SupportError::InverseFailure { layer: i });
        }
        return Ok(SoilExtremumInverse {
            temperature_k: t,
            temperature_lo_k: t,
            temperature_hi_k: t,
            liquid_kg_m2: w,
            iterations: 0,
            bracket_width_k: 0.,
            caloric_residual_j_m2: actual - h,
        });
    }
    let mut lo = 250.;
    let mut hi = 320.;
    if h < fields(g, i, lo)?.0 || h > fields(g, i, hi)?.0 {
        return Err(SupportError::InverseFailure { layer: i });
    }
    for iteration in 1..=96 {
        *iterations += 1;
        let t = 0.5 * (lo + hi);
        let (actual, w, sum) = fields(g, i, t)?;
        let r = actual - h;
        if hi - lo <= width && r.abs() <= 1e-6_f64.max(1e-12 * (sum + h.abs())) {
            return Ok(SoilExtremumInverse {
                temperature_k: t,
                temperature_lo_k: lo,
                temperature_hi_k: hi,
                liquid_kg_m2: w,
                iterations: iteration,
                bracket_width_k: hi - lo,
                caloric_residual_j_m2: r,
            });
        }
        if width < 1e-10 && (t == lo || t == hi) {
            return Err(SupportError::InverseFailure { layer: i });
        }
        if r < 0. {
            lo = t
        } else {
            hi = t
        }
    }
    Err(SupportError::InverseFailure { layer: i })
}
pub(crate) fn cap_temperature(g: &GeometryInput, i: usize) -> Option<f64> {
    let m = g.soil_total_water_kg_m2[i];
    if m == 0. {
        return None;
    }
    let x =
        (1000. * g.soil_layer_depths_m[i] * g.soil_porosity / m).powf(g.soil_clapp_hornberger_b);
    let t = LF * TF / (LF + 9.80616 * g.soil_saturated_suction_m * x);
    if t.is_finite() {
        Some(t)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inverse_counts_each_iteration_across_calls() {
        let fixtures: serde_json::Value = serde_json::from_str(include_str!(
            "../../../20261209-native-ground-radau-support-001/inputs/mode-controls.json"
        ))
        .unwrap();
        let input: SupportInput = serde_json::from_value(fixtures["rows"][16].clone()).unwrap();
        let mut count = 7;
        let mut expected = 7;
        for i in 0..3 {
            let h = fields(&input.geometry, i, 267.).unwrap().0;
            let inverse = inverse_counted(&input.geometry, i, h, &mut count).unwrap();
            assert!(inverse.iterations > 0);
            expected += u16::from(inverse.iterations);
            assert_eq!(count, expected);
        }
    }
    #[test]
    fn adaptive_inverse_precision_retains_residual_bound_and_counted_work() {
        let v: serde_json::Value =
            serde_json::from_str(include_str!("../../inputs/piecewise-gross-controls.json"))
                .unwrap();
        let g: GeometryInput = serde_json::from_value(v["soil"]["geometry"].clone()).unwrap();
        let h = fields(&g, 1, 270.).unwrap().0;
        let mut old_count = 0;
        let old = inverse_counted(&g, 1, h, &mut old_count).unwrap();
        let mut count = 0;
        let fine = inverse_counted_with_width(&g, 1, h, &mut count, 1e-13).unwrap();
        assert!(fine.bracket_width_k <= 1e-13);
        assert!(count >= old_count && count <= 96);
        assert_eq!(count, u16::from(fine.iterations));
        assert!(
            fine.caloric_residual_j_m2.abs()
                <= 1e-6_f64.max(1e-12 * (fields(&g, 1, fine.temperature_k).unwrap().2 + h.abs()))
        );
        let same = inverse_counted_with_width(&g, 1, h, &mut 0, 1e-10).unwrap();
        assert_eq!(same.temperature_k.to_bits(), old.temperature_k.to_bits());
        assert_eq!(same.iterations, old.iterations);
        for width in [0., -1., f64::NAN, f64::INFINITY, 1e-9] {
            assert!(inverse_counted_with_width(&g, 1, h, &mut 0, width).is_err());
        }
        let mut exhausted = 0;
        assert!(inverse_counted_with_width(&g, 1, h, &mut exhausted, 1e-30).is_err());
        assert!(exhausted > 0 && exhausted <= 96);
    }
}
