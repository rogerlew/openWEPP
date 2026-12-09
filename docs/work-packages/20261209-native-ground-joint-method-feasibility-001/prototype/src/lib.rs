//! Numerical helpers for isolated `NG-JM-EXP-001`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CandidateError {
    NonFinite,
    OutwardPhaseSupport,
    StagedFailure,
    InvalidInput,
    InverseFailure,
    RootAmbiguity,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Bs32Result<const N: usize> {
    pub stages: [[f64; N]; 4],
    pub high: [f64; N],
    pub low: [f64; N],
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EventPolynomial {
    pub identity: u32,
    pub coefficients: [f64; 4],
}
#[derive(Debug, Clone, PartialEq)]
pub struct EventGroup {
    pub theta: f64,
    pub identities: Vec<u32>,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrossVariation {
    pub positive: f64,
    pub negative: f64,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoilParameters {
    pub depth_m: f64,
    pub porosity: f64,
    pub solid_heat_capacity_j_m3_k: f64,
    pub suction_m: f64,
    pub clapp_hornberger_b: f64,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaloricInverseInput {
    pub enthalpy_j_m2: f64,
    pub total_water_kg_m2: f64,
    pub soil: SoilParameters,
    pub seed_temperature_k: f64,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaloricInverseResult {
    pub temperature_k: f64,
    pub liquid_kg_m2: f64,
    pub ice_kg_m2: f64,
    pub lo_k: f64,
    pub hi_k: f64,
    pub residual_j_m2: f64,
    pub evaluations: u8,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Snapshot {
    pub mass_kg_m2: f64,
    pub enthalpy_j_m2: f64,
    pub directional_receipt_kg_m2: f64,
}

pub fn bs32_step<const N: usize, F>(
    initial: [f64; N],
    h_s: f64,
    rhs: F,
) -> Result<Bs32Result<N>, CandidateError>
where
    F: Fn(&[f64; N]) -> Result<[f64; N], CandidateError>,
{
    if !h_s.is_finite() || initial.iter().any(|x| !x.is_finite()) {
        return Err(CandidateError::NonFinite);
    }
    if h_s <= 0.0 {
        return Err(CandidateError::InvalidInput);
    }
    let k1 = rhs(&initial)?;
    if k1.iter().any(|x| !x.is_finite()) {
        return Err(CandidateError::NonFinite);
    }
    let mut s2 = initial;
    for i in 0..N {
        s2[i] += h_s * k1[i] / 2.;
    }
    if s2.iter().any(|x| !x.is_finite()) {
        return Err(CandidateError::NonFinite);
    }
    let k2 = rhs(&s2)?;
    if k2.iter().any(|x| !x.is_finite()) {
        return Err(CandidateError::NonFinite);
    }
    let mut s3 = initial;
    for i in 0..N {
        s3[i] += 3. * h_s * k2[i] / 4.;
    }
    if s3.iter().any(|x| !x.is_finite()) {
        return Err(CandidateError::NonFinite);
    }
    let k3 = rhs(&s3)?;
    if k3.iter().any(|x| !x.is_finite()) {
        return Err(CandidateError::NonFinite);
    }
    let mut high = initial;
    for i in 0..N {
        high[i] += h_s * (2. * k1[i] / 9. + k2[i] / 3. + 4. * k3[i] / 9.);
    }
    if high.iter().any(|x| !x.is_finite()) {
        return Err(CandidateError::NonFinite);
    }
    let k4 = rhs(&high)?;
    if k4.iter().any(|x| !x.is_finite()) {
        return Err(CandidateError::NonFinite);
    }
    let mut low = initial;
    for i in 0..N {
        low[i] += h_s * (7. * k1[i] / 24. + k2[i] / 4. + k3[i] / 3. + k4[i] / 8.);
    }
    if low.iter().any(|x| !x.is_finite()) {
        return Err(CandidateError::NonFinite);
    }
    Ok(Bs32Result {
        stages: [initial, s2, s3, high],
        high,
        low,
    })
}
fn poly(c: [f64; 4], x: f64) -> f64 {
    c[0] + x * (c[1] + x * (c[2] + x * c[3]))
}
pub fn dense_cubic_roots(c: [f64; 4]) -> Result<Vec<f64>, CandidateError> {
    if c.iter().any(|x| !x.is_finite()) {
        return Err(CandidateError::NonFinite);
    }
    // Derivative partitioning catches tangent roots; a fixed grid does not.
    let mut cuts = vec![0.0, 1.0];
    let (a, b, d) = (3.0 * c[3], 2.0 * c[2], c[1]);
    if !a.is_finite() || !b.is_finite() || !d.is_finite() {
        return Err(CandidateError::NonFinite);
    }
    if a == 0.0 {
        if b != 0.0 {
            cuts.push(-d / b);
        }
    } else {
        let discriminant = b.mul_add(b, -4.0 * a * d);
        if !discriminant.is_finite() {
            return Err(CandidateError::NonFinite);
        }
        if discriminant >= 0.0 {
            let q = discriminant.sqrt();
            // q-form avoids losing the small derivative root to cancellation.
            let qform = -0.5 * (b + b.signum() * q);
            if qform != 0.0 {
                cuts.push(qform / a);
                cuts.push(d / qform);
            } else {
                cuts.push(-b / (2.0 * a));
            }
        }
    }
    cuts.retain(|x| x.is_finite() && *x >= 0.0 && *x <= 1.0);
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|x, y| x.to_bits() == y.to_bits());
    let mut r = Vec::new();
    for &x in &cuts {
        if x > 0.0 && x < 1.0 {
            let value = poly(c, x);
            let scale =
                c[0].abs() + x.abs() * (c[1].abs() + x.abs() * (c[2].abs() + x.abs() * c[3].abs()));
            let bound = 64.0 * f64::EPSILON * scale;
            if !value.is_finite() || !scale.is_finite() || !bound.is_finite() {
                return Err(CandidateError::NonFinite);
            }
            if value == 0.0 {
                r.push(x);
            } else if value.abs() <= bound {
                return Err(CandidateError::RootAmbiguity);
            }
        }
    }
    for pair in cuts.windows(2) {
        let (mut lo, mut hi) = (pair[0], pair[1]);
        let (flo, fhi) = (poly(c, lo), poly(c, hi));
        if !flo.is_finite() || !fhi.is_finite() {
            return Err(CandidateError::NonFinite);
        }
        if flo == 0.0 || fhi == 0.0 || flo.signum() == fhi.signum() {
            continue;
        }
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            let fmid = poly(c, mid);
            if !fmid.is_finite() {
                return Err(CandidateError::NonFinite);
            }
            if poly(c, lo).signum() == fmid.signum() {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let root = 0.5 * (lo + hi);
        if root > 0.0 && root < 1.0 {
            r.push(root);
        }
    }
    r.sort_by(f64::total_cmp);
    r.dedup_by(|a, b| a.to_bits() == b.to_bits());
    Ok(r)
}
/// Groups roots using the physical event-time tolerance, converted to theta only
/// for this normalized dense polynomial representation.
pub fn group_dense_events_with_support(
    events: &[EventPolynomial],
    support_s: f64,
) -> Result<Vec<EventGroup>, CandidateError> {
    if !support_s.is_finite() || support_s <= 0.0 {
        return Err(CandidateError::InvalidInput);
    }
    let mut all = Vec::new();
    for e in events {
        for theta in dense_cubic_roots(e.coefficients)? {
            all.push((theta, e.identity))
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut out: Vec<EventGroup> = Vec::new();
    for (theta, id) in all {
        if let Some(g) = out.last_mut()
            && (g.theta - theta).abs() * support_s <= 1e-6
        {
            g.identities.push(id);
            continue;
        }
        out.push(EventGroup {
            theta,
            identities: vec![id],
        })
    }
    Ok(out)
}
/// Future gross phase variation over a cubic cumulative conversion.
pub fn cubic_total_variation(c: [f64; 4]) -> Result<GrossVariation, CandidateError> {
    if c.iter().any(|x| !x.is_finite()) {
        return Err(CandidateError::NonFinite);
    }
    let mut x = vec![0., 1.];
    let a = 3. * c[3];
    let b = 2. * c[2];
    let d = c[1];
    let disc = b * b - 4. * a * d;
    if a == 0.0 {
        if b != 0.0 {
            x.push(-d / b)
        }
    } else if !disc.is_finite() {
        return Err(CandidateError::NonFinite);
    } else if disc >= 0. {
        x.push((-b + disc.sqrt()) / (2. * a));
        x.push((-b - disc.sqrt()) / (2. * a))
    }
    let mut interior: Vec<f64> = x.into_iter().filter(|v| *v > 0. && *v < 1.).collect();
    interior.push(0.);
    interior.push(1.);
    let mut x = interior;
    x.sort_by(f64::total_cmp);
    let (mut p, mut n) = (0., 0.);
    for w in x.windows(2) {
        let delta = poly(c, w[1]) - poly(c, w[0]);
        if !delta.is_finite() {
            return Err(CandidateError::NonFinite);
        }
        if delta >= 0. { p += delta } else { n -= delta }
    }
    if !p.is_finite() || !n.is_finite() {
        return Err(CandidateError::NonFinite);
    }
    Ok(GrossVariation {
        positive: p,
        negative: n,
    })
}
/// Future dry/warm/cold inverse from actual caloric operands.
pub fn invert_soil_caloric(
    input: CaloricInverseInput,
) -> Result<CaloricInverseResult, CandidateError> {
    let p = input.soil;
    let capacity = 1000.0 * p.depth_m * p.porosity;
    if [
        input.enthalpy_j_m2,
        input.total_water_kg_m2,
        input.seed_temperature_k,
        p.depth_m,
        p.porosity,
        p.solid_heat_capacity_j_m3_k,
        p.suction_m,
        p.clapp_hornberger_b,
    ]
    .iter()
    .any(|x| !x.is_finite())
        || p.depth_m <= 0.0
        || !(0.0..1.0).contains(&p.porosity)
        || p.solid_heat_capacity_j_m3_k <= 0.0
        || p.suction_m <= 0.0
        || p.clapp_hornberger_b <= 0.0
        || input.total_water_kg_m2 < 0.0
        || !capacity.is_finite()
        || input.total_water_kg_m2 > capacity
    {
        return Err(CandidateError::InvalidInput);
    }
    let cd = p.depth_m * (1. - p.porosity) * p.solid_heat_capacity_j_m3_k;
    if !cd.is_finite() || cd <= 0.0 {
        return Err(CandidateError::InverseFailure);
    }
    let m = input.total_water_kg_m2;
    // The experimental Newton is the cold inverse.  The printed dry and warm
    // calorics are affine and therefore retain their exact v2 inverses.
    if m == 0.0 {
        let t = 273.15 + input.enthalpy_j_m2 / cd;
        if !(250.0..=320.0).contains(&t) {
            return Err(CandidateError::InverseFailure);
        }
        let residual = cd * (t - 273.15) - input.enthalpy_j_m2;
        let lo = next_down(t).max(250.0);
        let hi = next_up(t).min(320.0);
        let scale = (cd * (t - 273.15)).abs() + input.enthalpy_j_m2.abs();
        let flo = cd * (lo - 273.15) - input.enthalpy_j_m2;
        let fhi = cd * (hi - 273.15) - input.enthalpy_j_m2;
        let admitted = t.is_finite()
            && residual.is_finite()
            && scale.is_finite()
            && flo.is_finite()
            && fhi.is_finite()
            && residual.abs() <= 1e-6_f64.max(1e-12 * scale)
            && lo <= t
            && t <= hi
            && hi - lo <= 1e-10
            && flo <= 0.
            && fhi >= 0.;
        if !admitted {
            return Err(CandidateError::InverseFailure);
        }
        return Ok(CaloricInverseResult {
            temperature_k: t,
            liquid_kg_m2: 0.0,
            ice_kg_m2: 0.0,
            lo_k: lo,
            hi_k: hi,
            residual_j_m2: residual,
            evaluations: 0,
        });
    }
    if input.enthalpy_j_m2 >= m * 333600.0 {
        let t = 273.15 + (input.enthalpy_j_m2 - m * 333600.0) / (cd + 4218.0 * m);
        if !(273.15..=320.0).contains(&t) {
            return Err(CandidateError::InverseFailure);
        }
        let residual =
            cd * (t - 273.15) + m * (333600.0 + 4218.0 * (t - 273.15)) - input.enthalpy_j_m2;
        let lo = next_down(t).max(273.15);
        let hi = next_up(t).min(320.0);
        let warm_h = |x: f64| cd * (x - 273.15) + m * (333600.0 + 4218.0 * (x - 273.15));
        let scale = (cd * (t - 273.15)).abs()
            + (m * (333600.0 + 4218.0 * (t - 273.15))).abs()
            + input.enthalpy_j_m2.abs();
        let flo = warm_h(lo) - input.enthalpy_j_m2;
        let fhi = warm_h(hi) - input.enthalpy_j_m2;
        let admitted = t.is_finite()
            && residual.is_finite()
            && scale.is_finite()
            && flo.is_finite()
            && fhi.is_finite()
            && residual.abs() <= 1e-6_f64.max(1e-12 * scale)
            && lo <= t
            && t <= hi
            && hi - lo <= 1e-10
            && flo <= 0.
            && fhi >= 0.;
        if !admitted {
            return Err(CandidateError::InverseFailure);
        }
        return Ok(CaloricInverseResult {
            temperature_k: t,
            liquid_kg_m2: m,
            ice_kg_m2: 0.0,
            lo_k: lo,
            hi_k: hi,
            residual_j_m2: residual,
            evaluations: 0,
        });
    }
    let eval = |t: f64| -> Result<(f64, f64, f64), CandidateError> {
        if !t.is_finite() || !(250.0..=320.0).contains(&t) {
            return Err(CandidateError::InverseFailure);
        }
        if m == 0.0 {
            return Ok((cd * (t - 273.15), cd, 0.0));
        }
        if t >= 273.15 {
            return Ok((
                cd * (t - 273.15) + m * (333600.0 + 4218.0 * (t - 273.15)),
                cd + 4218.0 * m,
                m,
            ));
        }
        let x = 333600.0 * (273.15 - t) / (9.80616 * t * p.suction_m);
        if !x.is_finite() || x <= 0.0 {
            return Err(CandidateError::InverseFailure);
        }
        let log_w = (1000.0 * p.depth_m * p.porosity).ln() - x.ln() / p.clapp_hornberger_b;
        let log_m = m.ln();
        if !log_w.is_finite() || !log_m.is_finite() {
            return Err(CandidateError::InverseFailure);
        }
        // Decide the cap in log space: the exact equality is the caloric kink
        // and must select its capped derivative without an overflowing exp.
        let capped = log_w >= log_m;
        let w = if capped { m } else { log_w.exp() };
        if !w.is_finite() {
            return Err(CandidateError::InverseFailure);
        }
        let h = cd * (t - 273.15)
            + (m - w) * 2106.0 * (t - 273.15)
            + w * (333600.0 + 4218.0 * (t - 273.15));
        let dh = if capped {
            cd + 4218.0 * m
        } else {
            let wp = w * 273.15 / (p.clapp_hornberger_b * t * (273.15 - t));
            cd + 2106.0 * m + 2112.0 * w + (333600.0 + 2112.0 * (t - 273.15)) * wp
        };
        if !h.is_finite() || !dh.is_finite() || dh < cd + 2106.0 * m {
            return Err(CandidateError::InverseFailure);
        }
        Ok((h, dh, w))
    };
    let mut evaluations = 0u8;
    let mut counted = |t| -> Result<(f64, f64, f64), CandidateError> {
        evaluations += 1;
        if evaluations > 96 {
            Err(CandidateError::InverseFailure)
        } else {
            let value = eval(t)?;
            if !(value.0 - input.enthalpy_j_m2).is_finite() {
                return Err(CandidateError::InverseFailure);
            }
            Ok(value)
        }
    };
    let (mut lo, mut hi) = (250.0, 273.15);
    let (mut flo, mut fhi) = (
        counted(lo)?.0 - input.enthalpy_j_m2,
        counted(hi)?.0 - input.enthalpy_j_m2,
    );
    if flo > 0.0 || fhi < 0.0 {
        return Err(CandidateError::InverseFailure);
    }
    let mut t = if input.seed_temperature_k > lo && input.seed_temperature_k < hi {
        input.seed_temperature_k
    } else {
        0.5 * (lo + hi)
    };
    let mut v = counted(t)?;
    loop {
        let f = v.0 - input.enthalpy_j_m2;
        if f <= 0.0 {
            lo = t;
            flo = f;
        } else {
            hi = t;
            fhi = f;
        }
        // The residual scale is the sum of the caloric operands, never the
        // potentially cancelling net enthalpy.
        let dt = t - 273.15;
        let operand_scale = (cd * dt).abs()
            + ((m - v.2) * 2106.0 * dt).abs()
            + (v.2 * (333600.0 + 4218.0 * dt)).abs()
            + input.enthalpy_j_m2.abs();
        if !operand_scale.is_finite() {
            return Err(CandidateError::InverseFailure);
        }
        let tolerance = 1e-6_f64.max(1e-12 * operand_scale);
        if f.abs() <= tolerance {
            let radius = (2.0 * f.abs() / (cd + 2106.0 * m)).max(2.5e-11);
            let (pl, ph) = (lo.max(next_down(t - radius)), hi.min(next_up(t + radius)));
            if pl < ph {
                let fl = counted(pl)?.0 - input.enthalpy_j_m2;
                let fh = counted(ph)?.0 - input.enthalpy_j_m2;
                if fl <= 0.0 {
                    lo = pl;
                    flo = fl;
                }
                if fh >= 0.0 {
                    hi = ph;
                    fhi = fh;
                }
                if fl <= 0.0 && fh >= 0.0 && ph - pl <= 1e-10 {
                    return Ok(CaloricInverseResult {
                        temperature_k: t,
                        liquid_kg_m2: v.2,
                        ice_kg_m2: m - v.2,
                        lo_k: pl,
                        hi_k: ph,
                        residual_j_m2: f,
                        evaluations,
                    });
                }
            }
        }
        let width = hi - lo;
        let n = t - f / v.1;
        let trial = if n.is_finite() && n > lo && n < hi {
            n
        } else {
            0.5 * (lo + hi)
        };
        let nv = counted(trial)?;
        let nf = nv.0 - input.enthalpy_j_m2;
        if nf <= 0.0 {
            lo = trial;
            flo = nf;
        } else {
            hi = trial;
            fhi = nf;
        }
        if nf.abs() > 0.5 * f.abs() && hi - lo > 0.75 * width {
            let mid = 0.5 * (lo + hi);
            let mv = counted(mid)?;
            let mf = mv.0 - input.enthalpy_j_m2;
            if mf <= 0.0 {
                lo = mid;
                flo = mf;
            } else {
                hi = mid;
                fhi = mf;
            }
            t = mid;
            v = mv;
            continue;
        }
        let _ = (flo, fhi);
        t = trial;
        v = nv;
    }
}

fn next_up(x: f64) -> f64 {
    f64::from_bits(if x >= 0.0 {
        x.to_bits() + 1
    } else {
        x.to_bits() - 1
    })
}
fn next_down(x: f64) -> f64 {
    f64::from_bits(if x > 0.0 {
        x.to_bits() - 1
    } else {
        x.to_bits() + 1
    })
}
/// Future per-stage own-phase support predicate.
pub fn stage_own_phase_support(
    _mass: f64,
    _h_s: f64,
    _outward_flux: f64,
) -> Result<(), CandidateError> {
    if !_mass.is_finite() || !_h_s.is_finite() || !_outward_flux.is_finite() {
        Err(CandidateError::NonFinite)
    } else if _mass < 0.0 || _h_s <= 0.0 || _outward_flux < 0.0 {
        Err(CandidateError::InvalidInput)
    } else if !(_h_s * _outward_flux).is_finite() {
        Err(CandidateError::NonFinite)
    } else if (_mass == 0. && _outward_flux == 0.) || _h_s * _outward_flux < _mass {
        Ok(())
    } else {
        Err(CandidateError::OutwardPhaseSupport)
    }
}
/// Future transaction: a failing staged callback must not mutate the caller snapshot.
pub fn transactional_proposal<F>(_snapshot: &mut Snapshot, _stage: F) -> Result<(), CandidateError>
where
    F: FnOnce(&mut Snapshot) -> Result<(), CandidateError>,
{
    let mut tentative = *_snapshot;
    _stage(&mut tentative)?;
    *_snapshot = tentative;
    Ok(())
}

#[cfg(test)]
mod expected_red {
    use super::*;
    use std::cell::Cell;
    const EPS: f64 = 1e-12;
    const TF: f64 = 273.15;
    const LF: f64 = 333_600.0;
    const CI: f64 = 2106.0;
    const CW: f64 = 4218.0;
    fn close(a: f64, b: f64) {
        assert!((a - b).abs() <= EPS, "{a:.17e} != {b:.17e}");
    }
    fn close_array<const N: usize>(actual: [f64; N], expected: [f64; N]) {
        for (actual, expected) in actual.into_iter().zip(expected) {
            close(actual, expected);
        }
    }
    fn caloric(t: f64, m: f64, p: SoilParameters) -> f64 {
        let cd = p.depth_m * (1.0 - p.porosity) * p.solid_heat_capacity_j_m3_k;
        if m == 0.0 {
            return cd * (t - TF);
        }
        if t >= TF {
            return cd * (t - TF) + m * (LF + CW * (t - TF));
        }
        let x = LF * (TF - t) / (9.80616 * t * p.suction_m);
        let w = (1000.0 * p.depth_m * p.porosity * x.powf(-1.0 / p.clapp_hornberger_b)).min(m);
        cd * (t - TF) + (m - w) * CI * (t - TF) + w * (LF + CW * (t - TF))
    }
    fn phases(t: f64, m: f64, p: SoilParameters) -> (f64, f64) {
        if m == 0.0 {
            return (0.0, 0.0);
        }
        if t >= TF {
            return (m, 0.0);
        }
        let x = LF * (TF - t) / (9.80616 * t * p.suction_m);
        let liquid = (1000.0 * p.depth_m * p.porosity * x.powf(-1.0 / p.clapp_hornberger_b)).min(m);
        (liquid, m - liquid)
    }
    fn assert_inverse(r: CaloricInverseResult, input: CaloricInverseInput, t: f64) {
        assert!((r.temperature_k - t).abs() <= 1e-10);
        close(r.liquid_kg_m2 + r.ice_kg_m2, input.total_water_kg_m2);
        assert!(r.lo_k <= r.temperature_k && r.temperature_k <= r.hi_k && r.hi_k - r.lo_k <= 1e-10);
        assert!(r.evaluations <= 96);
        assert!(r.liquid_kg_m2.is_finite() && r.ice_kg_m2.is_finite());
        assert!(
            (0.0..=input.total_water_kg_m2).contains(&r.liquid_kg_m2)
                && (0.0..=input.total_water_kg_m2).contains(&r.ice_kg_m2)
        );
        let (expected_liquid, expected_ice) =
            phases(r.temperature_k, input.total_water_kg_m2, input.soil);
        assert!((r.liquid_kg_m2 - expected_liquid).abs() <= 1e-10);
        assert!((r.ice_kg_m2 - expected_ice).abs() <= 1e-10);
        let reconstructed = caloric(r.temperature_k, input.total_water_kg_m2, input.soil);
        let residual = reconstructed - input.enthalpy_j_m2;
        let residual_limit =
            1e-6_f64.max(1e-12 * (reconstructed.abs() + input.enthalpy_j_m2.abs()));
        assert!(residual.abs() <= residual_limit);
        assert!((r.residual_j_m2 - residual).abs() <= residual_limit);
        assert!(caloric(r.lo_k, input.total_water_kg_m2, input.soil) - input.enthalpy_j_m2 <= 0.0);
        assert!(caloric(r.hi_k, input.total_water_kg_m2, input.soil) - input.enthalpy_j_m2 >= 0.0);
    }
    #[test]
    fn bs32_generic_rhs_has_fixed_tableau_and_third_order_outputs() {
        let c = bs32_step([2.0], 0.5, |_| Ok([1.0])).expect("expected-red constant");
        for (actual, expected) in c.stages.into_iter().zip([[2.0], [2.25], [2.375], [2.5]]) {
            close_array(actual, expected);
        }
        close_array(c.high, [2.5]);
        close_array(c.low, [2.5]);
        let x = bs32_step([1.0], 0.1, |y| Ok([y[0]])).expect("expected-red exponential");
        for (actual, expected) in
            x.stages
                .into_iter()
                .zip([[1.0], [1.05], [1.07875], [1.1051666666666666]])
        {
            close_array(actual, expected);
        }
        close(x.high[0], 1.1051666666666666);
        close(x.low[0], 1.1051895833333333);
    }
    #[test]
    fn bs32_halving_has_third_order_error_ratio() {
        let whole = bs32_step([1.0], 0.02, |y| Ok([y[0]])).expect("expected-red whole");
        let half = bs32_step([1.0], 0.01, |y| Ok([y[0]])).expect("expected-red first half");
        let twice = bs32_step(half.high, 0.01, |y| Ok([y[0]])).expect("expected-red second half");
        let exact = 0.02_f64.exp();
        let ratio = (whole.high[0] - exact).abs() / (twice.high[0] - exact).abs();
        assert!((ratio - 8.0).abs() < 0.2, "ratio={ratio}");
    }
    #[test]
    fn bs32_augmented_receipts_integrate_distinct_components_and_close() {
        let initial = [5.0, 20.0, 0.0, 0.0, 0.0, 0.0];
        let r = bs32_step(initial, 0.25, |_| Ok([-2.0, -2.0, 3.0, 5.0, 11.0, 13.0]))
            .expect("expected-red augmented");
        close_array(r.high, [4.5, 19.5, 0.75, 1.25, 2.75, 3.25]);
        close(r.high[0] - initial[0], r.high[2] - r.high[3]);
        close(r.high[1] - initial[1], r.high[4] - r.high[5]);
        assert_ne!(r.high[2], r.high[3]);
        assert_ne!(r.high[4], r.high[5]);
    }
    #[test]
    fn dense_roots_and_same_time_distinct_event_ids_are_concrete() {
        let coeff = [0.1875, -1.0, 1.0, 0.0];
        let roots = dense_cubic_roots(coeff).expect("expected-red roots");
        assert_eq!(roots.len(), 2);
        assert!((roots[0] - 0.25).abs() <= 1e-6 && (roots[1] - 0.75).abs() <= 1e-6);
        let groups = group_dense_events_with_support(
            &[
                EventPolynomial {
                    identity: 11,
                    coefficients: coeff,
                },
                EventPolynomial {
                    identity: 29,
                    coefficients: coeff,
                },
            ],
            1.0,
        )
        .expect("expected-red groups");
        assert_eq!(groups.len(), 2);
        assert!((groups[0].theta - 0.25).abs() <= 1e-6 && (groups[1].theta - 0.75).abs() <= 1e-6);
        assert_eq!(groups[0].identities, vec![11, 29]);
        assert_eq!(groups[1].identities, vec![11, 29]);
        // (theta - 1/2)^2 has no sign change: this is the regression for the
        // rejected 4096-point sign scan.
        let tangent = dense_cubic_roots([0.25, -1.0, 1.0, 0.0]).expect("tangent root");
        assert_eq!(tangent.len(), 1);
        assert!((tangent[0] - 0.5).abs() <= 1e-12);
        for c in [
            [0.25 - 1e-15, -1.0, 1.0, 0.0],
            [0.25 + 1e-15, -1.0, 1.0, 0.0],
        ] {
            assert!(
                matches!(dense_cubic_roots(c), Ok(ref r) if r.len() == 2)
                    || matches!(dense_cubic_roots(c), Err(CandidateError::RootAmbiguity))
            );
        }
        let nonbinary = dense_cubic_roots([1.0, -5.0, 3.0, 9.0]).expect("nonbinary tangent");
        assert!(nonbinary.iter().any(|x| (*x - 1.0 / 3.0).abs() < 1e-14));
    }
    #[test]
    fn cubic_variation_preserves_reversal_and_monotone_partition() {
        let reversal = cubic_total_variation([0.0, 4.0, -4.0, 0.0]).expect("expected-red reversal");
        close(reversal.positive, 1.0);
        close(reversal.negative, 1.0);
        let monotone = cubic_total_variation([0.0, 1.0, 0.0, 0.0]).expect("expected-red monotone");
        close(monotone.positive, 1.0);
        close(monotone.negative, 0.0);
        let scaled = cubic_total_variation([0.0, 4e-16, -4e-16, 0.0]).expect("scaled");
        assert!((scaled.positive - 1e-16).abs() <= 1e-28);
        assert!((scaled.negative - 1e-16).abs() <= 1e-28);
        assert_eq!(
            dense_cubic_roots([0.0, 0.0, f64::MAX, f64::MAX]),
            Err(CandidateError::NonFinite)
        );
        assert_eq!(
            cubic_total_variation([0.0, 1e200, -3e200, 2e200]),
            Err(CandidateError::NonFinite)
        );
    }
    #[test]
    fn inverse_uses_actual_dry_warm_cold_and_kink_operands() {
        let p = SoilParameters {
            depth_m: 0.1,
            porosity: 0.45,
            solid_heat_capacity_j_m3_k: 2e6,
            suction_m: 0.2,
            clapp_hornberger_b: 4.0,
        };
        for (t, m) in [(270.0, 0.0), (280.0, 20.0), (268.0, 20.0)] {
            let input = CaloricInverseInput {
                enthalpy_j_m2: caloric(t, m, p),
                total_water_kg_m2: m,
                soil: p,
                seed_temperature_k: 269.0,
            };
            assert_inverse(
                invert_soil_caloric(input).expect("expected-red inverse"),
                input,
                t,
            );
        }
        let t = 270.0;
        let x = LF * (TF - t) / (9.80616 * t * p.suction_m);
        let m = 1000.0 * p.depth_m * p.porosity * x.powf(-1.0 / p.clapp_hornberger_b);
        let input = CaloricInverseInput {
            enthalpy_j_m2: caloric(t, m, p),
            total_water_kg_m2: m,
            soil: p,
            seed_temperature_k: 271.0,
        };
        assert_inverse(
            invert_soil_caloric(input).expect("expected-red kink"),
            input,
            t,
        );
        for delta in [-1e-4, 0.0, 1e-4] {
            let near_kink = CaloricInverseInput {
                enthalpy_j_m2: input.enthalpy_j_m2 + delta,
                ..input
            };
            assert!(invert_soil_caloric(near_kink).is_ok(), "kink delta={delta}");
        }
        let unrepresentable = CaloricInverseInput {
            enthalpy_j_m2: 1e292,
            total_water_kg_m2: 0.0,
            soil: SoilParameters {
                depth_m: 1.0,
                porosity: 0.5,
                solid_heat_capacity_j_m3_k: 1e308,
                suction_m: 0.2,
                clapp_hornberger_b: 4.0,
            },
            seed_temperature_k: TF,
        };
        assert!(matches!(
            invert_soil_caloric(unrepresentable),
            Err(CandidateError::InvalidInput) | Err(CandidateError::InverseFailure)
        ));
    }
    #[test]
    fn own_phase_support_zero_case_and_nonfinite_precedence_are_typed() {
        assert_eq!(
            stage_own_phase_support(1.0, 2.0, 0.5),
            Err(CandidateError::OutwardPhaseSupport)
        );
        assert_eq!(stage_own_phase_support(0.0, 2.0, 0.0), Ok(()));
        assert_eq!(
            stage_own_phase_support(f64::NAN, 2.0, 0.5),
            Err(CandidateError::NonFinite)
        );
        assert_eq!(
            stage_own_phase_support(-1.0, 2.0, 0.5),
            Err(CandidateError::InvalidInput)
        );
        assert_eq!(
            stage_own_phase_support(1.0, 0.0, 0.5),
            Err(CandidateError::InvalidInput)
        );
        assert_eq!(
            stage_own_phase_support(1.0, f64::MAX, f64::MAX),
            Err(CandidateError::NonFinite)
        );
    }
    #[test]
    fn bs32_rejects_nonfinite_inputs_and_rhs_before_any_candidate_is_published() {
        assert_eq!(
            bs32_step([f64::NAN], 1.0, |_| Ok([0.0])),
            Err(CandidateError::NonFinite)
        );
        assert_eq!(
            bs32_step([0.0], 1.0, |_| Ok([f64::INFINITY])),
            Err(CandidateError::NonFinite)
        );
        let calls = Cell::new(0);
        let overflow = bs32_step([f64::MAX], f64::MAX, |_| {
            calls.set(calls.get() + 1);
            Ok([1.0])
        });
        assert_eq!(overflow, Err(CandidateError::NonFinite));
        assert_eq!(calls.get(), 1, "overflowed stage must not invoke RHS");
    }
    #[test]
    fn staged_failure_rolls_back_a_mutable_snapshot_after_tentative_mutation() {
        let mut caller = Snapshot {
            mass_kg_m2: 1.0,
            enthalpy_j_m2: -5.0,
            directional_receipt_kg_m2: 0.25,
        };
        let before = caller;
        let result = transactional_proposal(&mut caller, |trial| {
            trial.mass_kg_m2 = 0.0;
            trial.enthalpy_j_m2 = 99.0;
            trial.directional_receipt_kg_m2 += 3.0;
            Err(CandidateError::StagedFailure)
        });
        assert_eq!(result, Err(CandidateError::StagedFailure));
        assert_eq!(caller, before);
    }
}
