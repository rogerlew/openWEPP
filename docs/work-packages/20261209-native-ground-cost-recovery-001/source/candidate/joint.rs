//! Isolated NG-JM-EXP-001 evolution. No call to the retained v2 reference solver.
use super::*;
use native_ground_joint_method_prototype::{
    CandidateError, dense_cubic_roots, stage_own_phase_support,
};

#[derive(Debug)]
enum Failure {
    Hard(NativeGroundError),
    Mass,
    Capacity,
    Thermal,
    OwnPhase,
    Cfl,
    Vapor,
}
impl From<NativeGroundError> for Failure {
    fn from(e: NativeGroundError) -> Self {
        Self::Hard(e)
    }
}
type Trial<T> = Result<T, Failure>;
fn numerical(message: &'static str) -> Failure {
    Failure::Hard(NativeGroundError::Numerical(message))
}
fn rejection_label(failure: &Failure) -> &'static str {
    match failure {
        Failure::Hard(_) => "hard",
        Failure::Mass => "mass",
        Failure::Capacity => "capacity",
        Failure::Thermal => "thermal",
        Failure::OwnPhase => "own_phase",
        Failure::Cfl => "cfl",
        Failure::Vapor => "vapor",
    }
}
fn candidate_error_label(error: CandidateError) -> &'static str {
    match error {
        CandidateError::NonFinite => "nonfinite",
        CandidateError::OutwardPhaseSupport => "outward_phase_support",
        CandidateError::StagedFailure => "staged_failure",
        CandidateError::InvalidInput => "invalid_input",
        CandidateError::InverseFailure => "inverse_failure",
        CandidateError::RootAmbiguity => "root_ambiguity",
    }
}
fn finite(values: &[f64]) -> Trial<()> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(numerical("joint nonfinite arithmetic"))
    }
}
#[derive(Clone)]
struct Stage {
    state: NativeGroundState,
    dy: Vec<f64>,
    receipt: NativeGroundReceipt,
}
struct Proposal {
    stages: [Stage; 4],
    high: NativeGroundState,
    low: NativeGroundState,
    receipt: NativeGroundReceipt,
    low_receipt: NativeGroundReceipt,
}
fn conserved(s: &NativeGroundState) -> Vec<f64> {
    let mut y = vec![
        s.litter.liquid.as_kg_m2() + s.litter.ice.as_kg_m2(),
        s.litter.enthalpy.as_j_m2(),
    ];
    y.extend(s.soil.iter().map(|x| x.enthalpy.as_j_m2()));
    y
}
fn zero(n: usize) -> NativeGroundReceipt {
    NativeGroundReceipt {
        q_sw: 0.,
        q_lw: 0.,
        sensible: 0.,
        top_conduction: 0.,
        top_litter_debit: 0.,
        top_soil_credit: 0.,
        internal_conduction: vec![0.; n - 1],
        internal_owner_debits: vec![0.; n - 1],
        internal_receiver_credits: vec![0.; n - 1],
        soil_melt: vec![0.; n],
        soil_freeze: vec![0.; n],
        ledger: NativeGroundLedger::default(),
        accepted_steps: 0,
    }
}
fn project(
    y: &[f64],
    base: &NativeGroundState,
    p: &NativeGroundParameters,
) -> Trial<NativeGroundState> {
    let _scope = diagnostics::Scope::enter(diagnostics::Category::Project);
    finite(y)?;
    let (lower, upper) = litter_enthalpy_bounds(y[0], p)?;
    let bounds = base
        .soil
        .iter()
        .enumerate()
        .map(|(i, x)| soil_enthalpy_bounds(x.total_water.as_kg_m2(), p, i))
        .collect::<Result<Vec<_>, _>>()?;
    let cap = 1000. * 0.12 * p.litter_depth_m;
    finite(&[cap])?;
    let mut failure = if y[0] < 0. {
        Some(Failure::Mass)
    } else if y[0] > cap {
        Some(Failure::Capacity)
    } else if y[1] < lower || y[1] > upper {
        Some(Failure::Thermal)
    } else {
        None
    };
    let mut result = base.clone();
    if failure.is_none() {
        let (t, w, i) = litter_inverse(y[1], y[0], 0., p)?;
        result.litter = NativeGroundLitter {
            liquid: mass(w)?,
            ice: mass(i)?,
            enthalpy: energy(y[1])?,
            temperature: temp(t)?,
        };
    }
    for (i, x) in result.soil.iter_mut().enumerate() {
        if y[i + 2] < bounds[i].0 || y[i + 2] > bounds[i].1 {
            failure = Some(Failure::Thermal);
            continue;
        }
        let (t, w, ice) = soil_inverse_seed(
            y[i + 2],
            x.total_water.as_kg_m2(),
            p,
            i,
            x.temperature.as_kelvin(),
        )?;
        k_soil(t, w, ice, p, i)?; // Fixed-M pore-volume violations remain hard.
        x.enthalpy = energy(y[i + 2])?;
        x.temperature = soil_temp(t)?;
    }
    if let Some(failure) = failure {
        return Err(failure);
    }
    Ok(result)
}
fn rhs(
    s: NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    h: f64,
) -> Trial<Stage> {
    let _scope = diagnostics::Scope::enter(diagnostics::Category::Rhs);
    let lt = s.litter.temperature.as_kelvin();
    let tb = f.boundary_temperature.as_kelvin();
    let rho = b.pressure_pa / (287.05 * tb);
    let g = conductance(b)?;
    let qsw = (1. - b.vis_albedo) * (f.sw_direct_vis_w_m2 + f.sw_diffuse_vis_w_m2)
        + (1. - b.nir_albedo) * (f.sw_direct_nir_w_m2 + f.sw_diffuse_nir_w_m2);
    let qlw = b.emissivity * (f.lw_down_w_m2 - SIGMA * lt.powi(4));
    let sensible = rho * 1004.64 * g * (lt - tb);
    if !rho.is_finite()
        || rho <= 0.0
        || !qsw.is_finite()
        || !qlw.is_finite()
        || !sensible.is_finite()
    {
        return Err(NativeGroundError::Numerical("surface flux domain").into());
    }
    let w = s.litter.liquid.as_kg_m2();
    let ice = s.litter.ice.as_kg_m2();
    let cap = 1000.0 * 0.12 * p.litter_depth_m;
    if w + ice > cap {
        return Err(NativeGroundError::Unsupported("litter capacity").into());
    }
    let qs_l = qsat(lt, b.pressure_pa, false)?;
    let qs_i = qsat(lt, b.pressure_pa, true)?;
    let phase = |qs: f64, share: f64, theta: f64| {
        let availability = 0.5 * (1.0 - (std::f64::consts::PI * theta).cos());
        let e = if f.specific_humidity_kg_kg < availability * qs {
            availability * qs - f.specific_humidity_kg_kg
        } else if f.specific_humidity_kg_kg <= qs {
            0.0
        } else {
            qs - f.specific_humidity_kg_kg
        };
        rho * g * share * e
    };
    let den = w + ice;
    let phi_l = if den == 0.0 {
        if lt >= TF { 1.0 } else { 0.0 }
    } else {
        w / den
    };
    let phi_i = 1.0 - phi_l;
    let theta_l = if cap > ice { w / (cap - ice) } else { 0.0 };
    let theta_i = ice / cap;
    let el = phase(qs_l, phi_l, theta_l);
    let ei = phase(qs_i, phi_i, theta_i);
    let mut sk = Vec::with_capacity(s.soil.len());
    for (i, x) in s.soil.iter().enumerate() {
        let (ww, ii, _) = soil_phase(x.temperature.as_kelvin(), x.total_water.as_kg_m2(), p, i)?;
        sk.push(k_soil(x.temperature.as_kelvin(), ww, ii, p, i)?);
    }
    let kl = 0.1 + 0.03 * w / (1000.0 * p.litter_depth_m);
    let mut faces = Vec::with_capacity(s.soil.len());
    faces.push(
        (lt - s.soil[0].temperature.as_kelvin())
            / (p.litter_depth_m / kl + p.soil_depth_m[0] / sk[0]),
    );
    for i in 0..s.soil.len() - 1 {
        faces.push(
            (s.soil[i].temperature.as_kelvin() - s.soil[i + 1].temperature.as_kelvin())
                / (p.soil_depth_m[i] / (2.0 * sk[i]) + p.soil_depth_m[i + 1] / (2.0 * sk[i + 1])),
        );
    }
    if faces.iter().any(|face| !face.is_finite()) {
        return Err(NativeGroundError::Numerical("conductive flux domain").into());
    }
    let hv_l = LF + 2.501e6 + CPV * ((if el >= 0.0 { lt } else { tb }) - TF);
    let hv_i = LF + 2.501e6 + CPV * ((if ei >= 0.0 { lt } else { tb }) - TF);
    let mdot = -(el + ei);
    let hdot = qsw + qlw - sensible - faces[0] - el * hv_l - ei * hv_i;
    let mut dy = vec![mdot, hdot];
    for i in 0..s.soil.len() {
        dy.push(faces[i] - faces.get(i + 1).copied().unwrap_or(0.));
    }
    let mut r = zero(s.soil.len());
    r.q_sw = qsw;
    r.q_lw = qlw;
    r.sensible = sensible;
    r.top_conduction = faces[0];
    r.top_litter_debit = faces[0];
    r.top_soil_credit = -faces[0];
    r.internal_conduction = faces[1..].to_vec();
    r.internal_owner_debits = faces[1..].to_vec();
    r.internal_receiver_credits = faces[1..].iter().map(|x| -x).collect();
    r.ledger.liquid_in = (-el).max(0.);
    r.ledger.liquid_out = el.max(0.);
    r.ledger.ice_in = (-ei).max(0.);
    r.ledger.ice_out = ei.max(0.);
    r.ledger.liquid_energy_in = r.ledger.liquid_in * hv_l;
    r.ledger.liquid_energy_out = r.ledger.liquid_out * hv_l;
    r.ledger.ice_energy_in = r.ledger.ice_in * hv_i;
    r.ledger.ice_energy_out = r.ledger.ice_out * hv_i;
    r.ledger.vapor_energy_in = r.ledger.liquid_energy_in + r.ledger.ice_energy_in;
    r.ledger.vapor_energy_out = r.ledger.liquid_energy_out + r.ledger.ice_energy_out;
    finite(&dy)?;
    finite(&[
        el,
        ei,
        hv_l,
        hv_i,
        r.ledger.vapor_energy_in,
        r.ledger.vapor_energy_out,
        h * el,
        h * ei,
    ])?;
    let lower_tendency = hdot - CI * (250. - TF) * mdot;
    let upper_tendency = hdot - (LF + CW * (320. - TF)) * mdot;
    finite(&[lower_tendency, upper_tendency])?;
    if (at_thermal_lower(lt) && lower_tendency < 0.)
        || (at_thermal_upper(lt) && upper_tendency > 0.)
    {
        return Err(numerical("litter thermal boundary outward"));
    }
    for (i, x) in s.soil.iter().enumerate() {
        let t = x.temperature.as_kelvin();
        if (at_thermal_lower(t) && dy[i + 2] < 0.) || (at_thermal_upper(t) && dy[i + 2] > 0.) {
            return Err(numerical("soil thermal boundary outward"));
        }
    }
    if den == cap && mdot > 0. {
        return Err(NativeGroundError::Unsupported("receiverless outward capacity").into());
    }
    let stage = Stage {
        state: s,
        dy,
        receipt: r,
    };
    stage_support(&stage, p, h)?;
    Ok(stage)
}
fn stage_support(stage: &Stage, p: &NativeGroundParameters, h: f64) -> Trial<()> {
    let cfl = cfl_limit(&stage.state, p)?;
    let l = &stage.receipt.ledger;
    let phases = [
        (stage.state.litter.liquid.as_kg_m2(), l.liquid_out),
        (stage.state.litter.ice.as_kg_m2(), l.ice_out),
    ];
    finite(&[h * phases[0].1, h * phases[1].1])?;
    for (m, e) in phases {
        match stage_own_phase_support(m, h, e) {
            Ok(()) => {}
            Err(CandidateError::OutwardPhaseSupport) => {
                return Err(Failure::OwnPhase);
            }
            Err(error) => {
                diagnostics::root_failure("stage_own_phase_support", candidate_error_label(error));
                return Err(numerical("own phase arithmetic"));
            }
        }
    }
    if h > cfl {
        return Err(Failure::Cfl);
    }
    Ok(())
}
fn scaled_receipt(r: &NativeGroundReceipt, x: f64) -> NativeGroundReceipt {
    let mut r = r.clone();
    macro_rules! scale{($($field:ident),*)=>{$(r.$field*=x;)*}}
    scale!(
        q_sw,
        q_lw,
        sensible,
        top_conduction,
        top_litter_debit,
        top_soil_credit
    );
    for array in [
        &mut r.internal_conduction,
        &mut r.internal_owner_debits,
        &mut r.internal_receiver_credits,
        &mut r.soil_melt,
        &mut r.soil_freeze,
    ] {
        for v in array {
            *v *= x;
        }
    }
    macro_rules! ledger{($($field:ident),*)=>{$(r.ledger.$field*=x;)*}}
    ledger!(
        liquid_in,
        liquid_out,
        ice_in,
        ice_out,
        melt,
        freeze,
        liquid_energy_in,
        liquid_energy_out,
        ice_energy_in,
        ice_energy_out,
        vapor_energy_in,
        vapor_energy_out
    );
    r
}
fn receipt_finite(r: &NativeGroundReceipt) -> Trial<()> {
    let l = &r.ledger;
    finite(&[
        r.q_sw,
        r.q_lw,
        r.sensible,
        r.top_conduction,
        r.top_litter_debit,
        r.top_soil_credit,
        l.liquid_in,
        l.liquid_out,
        l.ice_in,
        l.ice_out,
        l.vapor_energy_in,
        l.vapor_energy_out,
        l.liquid_energy_in,
        l.liquid_energy_out,
        l.ice_energy_in,
        l.ice_energy_out,
        l.melt,
        l.freeze,
    ])?;
    for a in [
        &r.internal_conduction,
        &r.internal_owner_debits,
        &r.internal_receiver_credits,
        &r.soil_melt,
        &r.soil_freeze,
    ] {
        finite(a)?;
    }
    Ok(())
}
fn integrate(base: &[f64], stages: &[&Stage], weights: &[f64], h: f64) -> Trial<Vec<f64>> {
    let result = base
        .iter()
        .enumerate()
        .map(|(i, y)| {
            y + h * stages
                .iter()
                .zip(weights)
                .map(|(k, w)| w * k.dy[i])
                .sum::<f64>()
        })
        .collect::<Vec<_>>();
    finite(&result)?;
    Ok(result)
}
fn proposal(
    base: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    h: f64,
    cache: Option<&Stage>,
) -> Trial<Proposal> {
    let _scope = diagnostics::Scope::enter(diagnostics::Category::Proposal);
    let y = conserved(base);
    let k1 = match cache {
        Some(k) if k.state == *base => {
            stage_support(k, p, h)?;
            k.clone()
        }
        _ => rhs(project(&y, base, p)?, p, b, f, h)?,
    };
    let k2 = rhs(
        project(&integrate(&y, &[&k1], &[0.5], h)?, base, p)?,
        p,
        b,
        f,
        h,
    )?;
    let k3 = rhs(
        project(&integrate(&y, &[&k2], &[0.75], h)?, base, p)?,
        p,
        b,
        f,
        h,
    )?;
    let high = project(
        &integrate(&y, &[&k1, &k2, &k3], &[2. / 9., 1. / 3., 4. / 9.], h)?,
        base,
        p,
    )?;
    let k4 = rhs(high.clone(), p, b, f, h)?;
    let low = project(
        &integrate(
            &y,
            &[&k1, &k2, &k3, &k4],
            &[7. / 24., 0.25, 1. / 3., 0.125],
            h,
        )?,
        base,
        p,
    )?;
    if h > cfl_limit(&low, p)? {
        return Err(Failure::Cfl);
    }
    let mut receipt = zero(base.soil.len());
    let mut low_receipt = zero(base.soil.len());
    for (k, w) in [(&k1, 2. / 9.), (&k2, 1. / 3.), (&k3, 4. / 9.)] {
        add(&mut receipt, &scaled_receipt(&k.receipt, h * w));
    }
    for (k, w) in [(&k1, 7. / 24.), (&k2, 0.25), (&k3, 1. / 3.), (&k4, 0.125)] {
        add(&mut low_receipt, &scaled_receipt(&k.receipt, h * w));
    }
    receipt_finite(&receipt)?;
    receipt_finite(&low_receipt)?;
    Ok(Proposal {
        stages: [k1, k2, k3, k4],
        high,
        low,
        receipt,
        low_receipt,
    })
}
#[derive(Clone, Copy)]
struct Cubic([f64; 4]);
impl Cubic {
    fn from_rates(initial: f64, h: f64, k: [f64; 4]) -> Trial<Self> {
        let c = Self([
            initial,
            h * k[0],
            h * (-4. * k[0] / 3. + k[1] + 4. * k[2] / 3. - k[3]),
            h * (5. * k[0] / 9. - 2. * k[1] / 3. - 8. * k[2] / 9. + k[3]),
        ]);
        finite(&c.0)?;
        Ok(c)
    }
    fn value(self, t: f64) -> Trial<f64> {
        let c = self.0;
        let v = c[0] + t * (c[1] + t * (c[2] + t * c[3]));
        finite(&[v])?;
        Ok(v)
    }
    fn plus(self, other: Self, scale: f64) -> Trial<Self> {
        let c = Self(std::array::from_fn(|i| self.0[i] + scale * other.0[i]));
        finite(&c.0)?;
        Ok(c)
    }
    fn scaled(self, x: f64) -> Trial<Self> {
        Self([0.; 4]).plus(self, x)
    }
    fn roots(self) -> Trial<Vec<f64>> {
        dense_cubic_roots(self.0).map_err(|error| {
            diagnostics::root_failure("dense_cubic_roots", candidate_error_label(error));
            numerical("dense root arithmetic")
        })
    }
    fn extrema(self) -> Trial<Vec<f64>> {
        Cubic([self.0[1], 2. * self.0[2], 3. * self.0[3], 0.]).roots()
    }
    fn nonnegative(self, failure: Failure) -> Trial<()> {
        let mut cuts = self.extrema()?;
        cuts.extend([0., 1.]);
        for t in cuts {
            if self.value(t)? < 0. {
                return Err(failure);
            }
        }
        Ok(())
    }
}
fn dense_state(base: &NativeGroundState, q: &Proposal, h: f64) -> Trial<Vec<Cubic>> {
    conserved(base)
        .iter()
        .enumerate()
        .map(|(j, y)| Cubic::from_rates(*y, h, std::array::from_fn(|i| q.stages[i].dy[j])))
        .collect()
}
fn phase_totals(
    base: &NativeGroundState,
    q: &mut Proposal,
    p: &NativeGroundParameters,
    h: f64,
    curves: &[Cubic],
) -> Trial<()> {
    let _scope = diagnostics::Scope::enter(diagnostics::Category::PhaseTotals);
    let mass_curve = curves[0];
    let energy_curve = curves[1];
    let warm = energy_curve.plus(mass_curve, -LF)?;
    let liquid = Cubic::from_rates(
        0.,
        h,
        std::array::from_fn(|i| {
            q.stages[i].receipt.ledger.liquid_in - q.stages[i].receipt.ledger.liquid_out
        }),
    )?;
    let mut cuts = vec![0., 1.];
    cuts.extend(energy_curve.roots()?);
    cuts.extend(warm.roots()?);
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    let mut melt = 0.;
    let mut freeze = 0.;
    for part in cuts.windows(2) {
        let middle = (part[0] + part[1]) * 0.5;
        let water = if energy_curve.value(middle)? < 0. {
            Cubic([0.; 4])
        } else if warm.value(middle)? > 0. {
            mass_curve
        } else {
            energy_curve.scaled(1. / LF)?
        };
        let conversion = water.plus(liquid, -1.)?;
        let mut points = vec![part[0], part[1]];
        points.extend(
            conversion
                .extrema()?
                .into_iter()
                .filter(|x| *x > part[0] && *x < part[1]),
        );
        points.sort_by(f64::total_cmp);
        for pair in points.windows(2) {
            let delta = conversion.value(pair[1])? - conversion.value(pair[0])?;
            finite(&[delta])?;
            if delta >= 0. {
                melt += delta
            } else {
                freeze -= delta
            }
        }
    }
    q.receipt.ledger.melt = melt;
    q.receipt.ledger.freeze = freeze;
    for (i, curve) in curves[2..].iter().enumerate() {
        let mut points = vec![0., 1.];
        points.extend(curve.extrema()?);
        points.sort_by(f64::total_cmp);
        let total = base.soil[i].total_water.as_kg_m2();
        let mut previous = None;
        let mut seed = base.soil[i].temperature.as_kelvin();
        for t in points {
            let (temp, water, _) = soil_inverse_seed(curve.value(t)?, total, p, i, seed)?;
            seed = temp;
            if let Some(before) = previous {
                let delta: f64 = water - before;
                finite(&[delta])?;
                if delta >= 0. {
                    q.receipt.soil_melt[i] += delta
                } else {
                    q.receipt.soil_freeze[i] -= delta
                }
            }
            previous = Some(water);
        }
    }
    finite(&[melt, freeze])?;
    finite(&q.receipt.soil_melt)?;
    finite(&q.receipt.soil_freeze)?;
    Ok(())
}
fn dense_domain(
    base: &NativeGroundState,
    q: &Proposal,
    p: &NativeGroundParameters,
    h: f64,
    curves: &[Cubic],
) -> Trial<bool> {
    let _scope = diagnostics::Scope::enter(diagnostics::Category::DenseDomain);
    curves[0].nonnegative(Failure::Mass)?;
    let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
    let lower = curves[0]
        .scaled(CI * (250. - TF))?
        .plus(Cubic([cd * (250. - TF), 0., 0., 0.]), 1.)?;
    let upper = curves[0]
        .scaled(LF + CW * (320. - TF))?
        .plus(Cubic([cd * (320. - TF), 0., 0., 0.]), 1.)?;
    curves[1].plus(lower, -1.)?.nonnegative(Failure::Thermal)?;
    upper.plus(curves[1], -1.)?.nonnegative(Failure::Thermal)?;
    for (i, c) in curves[2..].iter().enumerate() {
        let (low, high) = soil_enthalpy_bounds(base.soil[i].total_water.as_kg_m2(), p, i)?;
        c.plus(Cubic([low, 0., 0., 0.]), -1.)?
            .nonnegative(Failure::Thermal)?;
        Cubic([high, 0., 0., 0.])
            .plus(*c, -1.)?
            .nonnegative(Failure::Thermal)?;
        let mut points = c.extrema()?;
        points.extend([0., 1.]);
        for theta in points {
            let (t, w, ice) = soil_inverse_seed(
                c.value(theta)?,
                base.soil[i].total_water.as_kg_m2(),
                p,
                i,
                base.soil[i].temperature.as_kelvin(),
            )?;
            k_soil(t, w, ice, p, i)?;
        }
    }
    for component in 0..4 {
        let c = Cubic::from_rates(
            0.,
            h,
            std::array::from_fn(|i| {
                let l = &q.stages[i].receipt.ledger;
                match component {
                    0 => l.liquid_in,
                    1 => l.liquid_out,
                    2 => l.ice_in,
                    _ => l.ice_out,
                }
            }),
        )?;
        Cubic([c.0[1], 2. * c.0[2], 3. * c.0[3], 0.]).nonnegative(Failure::Vapor)?;
    }
    let cap = Cubic([1000. * 0.12 * p.litter_depth_m, 0., 0., 0.]).plus(curves[0], -1.)?;
    let mut points = cap.extrema()?;
    points.extend([0., 1.]);
    let mut capacity_cross = false;
    for x in points {
        capacity_cross |= cap.value(x)? < 0.;
    }
    Ok(capacity_cross)
}
fn onset_temperature(log_ratio: f64, b: f64, suction: f64) -> Trial<Option<f64>> {
    let log_x_lower = LF.ln() + (TF - 250.).ln() - 9.80616_f64.ln() - 250_f64.ln() - suction.ln();
    let boundary_ratio = log_x_lower / b;
    finite(&[log_ratio, log_x_lower, boundary_ratio])?;
    if log_ratio > boundary_ratio {
        return Ok(None);
    }
    if log_ratio == boundary_ratio {
        return Ok(Some(250.));
    } // Exact log-domain boundary identity.
    let logx = b * log_ratio;
    let ratio = (logx + 9.80616_f64.ln() + suction.ln() - LF.ln()).exp();
    let onset = TF / (1. + ratio);
    finite(&[logx, ratio, onset])?;
    Ok(Some(onset))
}
fn events(
    base: &NativeGroundState,
    q: &Proposal,
    p: &NativeGroundParameters,
    curves: &[Cubic],
) -> Trial<Vec<(f64, NativeGroundEventKey)>> {
    let _scope = diagnostics::Scope::enter(diagnostics::Category::Events);
    let mut functions = Vec::new();
    functions.push((curves[1], NativeGroundEventKey::LitterFreezeTransition));
    functions.push((
        curves[1].plus(curves[0], -LF)?,
        NativeGroundEventKey::LitterMeltTransition,
    ));
    functions.push((
        Cubic([1000. * 0.12 * p.litter_depth_m, 0., 0., 0.]).plus(curves[0], -1.)?,
        NativeGroundEventKey::LitterCapacity,
    ));
    for (i, x) in base.soil.iter().enumerate() {
        let m = x.total_water.as_kg_m2();
        let (_, _, freeze) = soil_phase(TF, m, p, i)?;
        functions.push((
            curves[i + 2].plus(Cubic([freeze, 0., 0., 0.]), -1.)?,
            NativeGroundEventKey::SoilFreezeTransition { layer: i },
        ));
        if m > 0. {
            let log_ratio = (1000. * p.soil_depth_m[i] * p.soil_porosity[i]).ln() - m.ln();
            let Some(onset) = onset_temperature(log_ratio, p.soil_b[i], p.soil_suction_m[i])?
            else {
                continue;
            };
            let (_, _, threshold) = soil_phase(onset, m, p, i)?;
            functions.push((
                curves[i + 2].plus(Cubic([threshold, 0., 0., 0.]), -1.)?,
                NativeGroundEventKey::SoilIceOnset { layer: i },
            ));
        }
    }
    let mut found = Vec::new();
    for (c, key) in functions {
        let mut roots = c.roots()?;
        if c.value(1.)? == 0. && c.0[1..].iter().any(|x| *x != 0.) {
            roots.push(1.);
        }
        for (index, t) in roots.iter().copied().enumerate() {
            if matches!(
                key,
                NativeGroundEventKey::LitterFreezeTransition
                    | NativeGroundEventKey::LitterMeltTransition
            ) && curves[0].value(t)? <= 0.
            {
                continue;
            }
            if key == NativeGroundEventKey::LitterCapacity {
                let left = if index == 0 { 0. } else { roots[index - 1] };
                let right = roots.get(index + 1).copied().unwrap_or(1.);
                let before = c.value((left + t) * 0.5)?;
                let after = c.value((t + right) * 0.5)?;
                let derivative = c.0[1] + 2. * c.0[2] * t + 3. * c.0[3] * t * t;
                finite(&[derivative])?;
                if !(before > 0. && (after < 0. || (t == 1. && after == 0. && derivative < 0.))) {
                    continue;
                }
            }
            found.push((t, key));
        }
    }
    for key in event_keys(base, &q.high, p) {
        if !found.iter().any(|(_, k)| *k == key) {
            found.push((1., key));
        }
    }
    found.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| event_priority(&a.1).cmp(&event_priority(&b.1)))
    });
    diagnostics::events(found.len());
    Ok(found)
}
struct Probe {
    proposal: Proposal,
    events: Vec<(f64, NativeGroundEventKey)>,
    capacity: bool,
}
fn probe(
    base: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    h: f64,
    cache: Option<&Stage>,
) -> Trial<Probe> {
    let _scope = diagnostics::Scope::enter(diagnostics::Category::Probe);
    diagnostics::attempted_support(h);
    let mut q = proposal(base, p, b, f, h, cache)?;
    let curves = dense_state(base, &q, h)?;
    let capacity = dense_domain(base, &q, p, h, &curves)?;
    let events = events(base, &q, p, &curves)?;
    if !capacity {
        phase_totals(base, &mut q, p, h, &curves)?;
        q.receipt.accepted_steps = 1;
        closure(base, &q.high, p, &q.receipt)?;
    }
    Ok(Probe {
        proposal: q,
        events,
        capacity,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Occurrence {
    key: NativeGroundEventKey,
    ordinal: usize,
}
fn occurrence_sequence(events: &[(f64, NativeGroundEventKey)]) -> Vec<Occurrence> {
    events
        .iter()
        .enumerate()
        .map(|(i, (_, key))| Occurrence {
            key: *key,
            ordinal: events[..i].iter().filter(|(_, prior)| prior == key).count(),
        })
        .collect()
}
fn earliest_group(events: &[(f64, NativeGroundEventKey)], h: f64) -> Vec<Occurrence> {
    let Some((first, _)) = events.first() else {
        return Vec::new();
    };
    let ids = occurrence_sequence(events);
    let mut group = events
        .iter()
        .zip(ids)
        .take_while(|((theta, _), _)| h * (theta - first) <= 1e-6)
        .map(|(_, id)| id)
        .collect::<Vec<_>>();
    group.sort_by_key(|id| (event_priority(&id.key), id.ordinal));
    group
}
fn group_replay<F>(h: f64, initial: Probe, mut run: F) -> Trial<(f64, Probe)>
where
    F: FnMut(f64) -> Trial<Probe>,
{
    if initial.events.is_empty() && !initial.capacity {
        return Ok((h, initial));
    }
    let required = earliest_group(&initial.events, h);
    if required.is_empty() {
        return Err(numerical("capacity crossing lacks observed root"));
    }
    let (mut lo, mut hi) = (0., h);
    for _ in 0..64 {
        if hi - lo <= 1e-6 && hi >= 1e-9 {
            let final_probe = run(hi)?;
            if final_probe.capacity
                || final_probe
                    .events
                    .iter()
                    .any(|(_, key)| *key == NativeGroundEventKey::LitterCapacity)
            {
                return Err(NativeGroundError::Unsupported("receiverless capacity event").into());
            }
            let group = earliest_group(&final_probe.events, hi);
            if group == required
                && final_probe
                    .events
                    .first()
                    .is_some_and(|(theta, _)| hi * (1. - theta) <= 1e-6)
            {
                return Ok((hi, final_probe));
            }
        }
        let mid = (lo + hi) * 0.5;
        if mid == lo || mid == hi {
            break;
        }
        let value = run(mid)?;
        let observed = occurrence_sequence(&value.events);
        if value.capacity || required.iter().all(|id| observed.contains(id)) {
            hi = mid
        } else {
            lo = mid
        }
    }
    Err(numerical("joint group localization unresolved"))
}
fn replay(
    base: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    h: f64,
    initial: Probe,
) -> Trial<(f64, Probe)> {
    let _scope = diagnostics::Scope::enter(diagnostics::Category::Replay);
    diagnostics::replay();
    group_replay(h, initial, |support| probe(base, p, b, f, support, None))
}

fn full_lte(
    q: &Proposal,
    p: &NativeGroundParameters,
    profile: NativeGroundNumericalProfile,
) -> Result<f64, NativeGroundError> {
    let _scope = diagnostics::Scope::enter(diagnostics::Category::FullLte);
    let mut error = lte(&q.low, &q.high, p, &q.low_receipt, &q.receipt, profile)?;
    error = error.max(scaled_delta(
        q.low.litter.liquid.as_kg_m2() + q.low.litter.ice.as_kg_m2(),
        q.high.litter.liquid.as_kg_m2() + q.high.litter.ice.as_kg_m2(),
        profile.mass_abs,
        profile.relative,
    ));
    for (a, b) in [
        (
            &q.low_receipt.internal_conduction,
            &q.receipt.internal_conduction,
        ),
        (
            &q.low_receipt.internal_owner_debits,
            &q.receipt.internal_owner_debits,
        ),
        (
            &q.low_receipt.internal_receiver_credits,
            &q.receipt.internal_receiver_credits,
        ),
    ] {
        for (x, y) in a.iter().zip(b) {
            error = error.max(scaled_delta(*x, *y, profile.energy_abs, profile.relative));
        }
    }
    for (a, b) in [
        (q.low_receipt.top_litter_debit, q.receipt.top_litter_debit),
        (q.low_receipt.top_soil_credit, q.receipt.top_soil_credit),
        (
            q.low_receipt.ledger.vapor_energy_in,
            q.receipt.ledger.vapor_energy_in,
        ),
        (
            q.low_receipt.ledger.vapor_energy_out,
            q.receipt.ledger.vapor_energy_out,
        ),
    ] {
        error = error.max(scaled_delta(a, b, profile.energy_abs, profile.relative));
    }
    if !error.is_finite() {
        return Err(NativeGroundError::Numerical("nonfinite joint LTE"));
    }
    Ok(error)
}
#[allow(clippy::too_many_arguments)]
pub(super) fn advance(
    state: &mut NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    duration: f64,
    profile: NativeGroundNumericalProfile,
    trace: Option<&mut Vec<NativeGroundStepTrace>>,
) -> Result<NativeGroundReceipt, NativeGroundError> {
    let _scope = diagnostics::Scope::enter(diagnostics::Category::Advance);
    let mut working = state.clone();
    let mut total = zero(state.soil.len());
    let mut traces = Vec::new();
    let mut elapsed = 0.;
    let mut h = profile.proposal_cap_s.min(duration);
    let mut rejections = 0;
    // Local FSAL lifetime fixes forcing and parameters; every rejection/event clears it.
    let mut cache: Option<Stage> = None;
    while elapsed < duration {
        h = h
            .min(duration - elapsed)
            .min(profile.proposal_cap_s)
            .min(cfl_limit(&working, p)?);
        if h < 1e-9 || elapsed + h <= elapsed {
            diagnostics::root_failure("advance", "nonadvancing_support");
            return Err(NativeGroundError::Numerical("joint nonadvancing support"));
        }
        let result = probe(&working, p, b, f, h, cache.as_ref())
            .and_then(|q| replay(&working, p, b, f, h, q));
        let (accepted_h, value) = match result {
            Ok(v) => v,
            Err(Failure::Hard(e)) => {
                diagnostics::root_failure("advance_probe_replay", e.code());
                return Err(e);
            }
            Err(failure) => {
                diagnostics::proposal_rejection(rejection_label(&failure), h);
                cache = None;
                h *= 0.5;
                rejections += 1;
                if rejections >= 64 {
                    diagnostics::root_failure("advance", "support_rejection_exhaustion");
                    return Err(NativeGroundError::Numerical(
                        "joint support rejection exhaustion",
                    ));
                }
                continue;
            }
        };
        let error = full_lte(&value.proposal, p, profile)?;
        if error > 1. {
            diagnostics::lte_rejection(accepted_h);
            cache = None;
            h = accepted_h * 0.5;
            rejections += 1;
            if rejections >= 64 {
                diagnostics::root_failure("advance", "lte_exhaustion");
                return Err(NativeGroundError::Numerical("joint LTE exhaustion"));
            }
            continue;
        }
        let had_rejection = rejections > 0;
        rejections = 0;
        diagnostics::accepted_step();
        let endpoint = if accepted_h >= duration - elapsed {
            duration
        } else {
            elapsed + accepted_h
        };
        if trace.is_some() {
            let keys = earliest_group(&value.events, accepted_h)
                .into_iter()
                .map(|id| id.key)
                .collect::<Vec<_>>();
            let time = if keys.is_empty() {
                None
            } else {
                Some(endpoint)
            };
            traces.push(NativeGroundStepTrace {
                dt_s: accepted_h,
                event_keys: keys,
                event_time_s: time,
                pre: working.clone(),
                post: value.proposal.high.clone(),
                receipt: value.proposal.receipt.clone(),
                rk_stages: std::array::from_fn(|i| value.proposal.stages[i].state.clone()),
            });
        }
        cache = if value.events.is_empty() {
            Some(value.proposal.stages[3].clone())
        } else {
            None
        };
        add(&mut total, &value.proposal.receipt);
        working = value.proposal.high;
        elapsed = endpoint;
        let factor = if error == 0. {
            2.
        } else {
            (0.9 * error.powf(-1. / 3.)).clamp(0.2, 2.)
        };
        h = accepted_h
            * if had_rejection {
                factor.min(1.)
            } else {
                factor
            };
    }
    if let Some(out) = trace {
        out.extend(traces)
    }
    *state = working;
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (
        NativeGroundState,
        NativeGroundParameters,
        NativeGroundBoundary,
        NativeGroundForcing,
    ) {
        let p = NativeGroundParameters {
            litter_depth_m: 0.02,
            litter_dry_density_kg_m3: 100.,
            litter_specific_heat_j_kg_k: 1500.,
            soil_depth_m: vec![0.1],
            soil_porosity: vec![0.45],
            soil_solid_heat_capacity_j_m3_k: vec![2e6],
            soil_suction_m: vec![0.2],
            soil_b: vec![4.],
            soil_solid_k_w_m_k: vec![2.5],
            soil_dry_k_w_m_k: vec![0.2],
        };
        let state = project_native_ground_mass_temperature_seed(
            &p,
            &NativeGroundMassTemperatureSeed {
                litter_total_water: mass(1.).unwrap(),
                litter_temperature: temp(TF).unwrap(),
                litter_liquid_fraction_at_freezing: Some(1.),
                soil_total_water: vec![mass(20.).unwrap()],
                soil_temperature: vec![temp(268.).unwrap()],
            },
        )
        .unwrap();
        let b = NativeGroundBoundary {
            provider_id: "test".into(),
            area_id: "test".into(),
            pai: 0.,
            canopy_provider_id: None,
            pressure_pa: 101325.,
            wind_m_s: 2.,
            reference_height_m: 2.,
            displacement_m: 0.,
            momentum_roughness_m: 0.01,
            ground_roughness_m: 0.01,
            vis_albedo: 0.2,
            nir_albedo: 0.3,
            emissivity: 0.96,
            neutral: true,
        };
        let f = NativeGroundForcing {
            boundary_temperature: temp(280.).unwrap(),
            specific_humidity_kg_kg: 0.004,
            sw_direct_vis_w_m2: 100.,
            sw_diffuse_vis_w_m2: 0.,
            sw_direct_nir_w_m2: 100.,
            sw_diffuse_nir_w_m2: 0.,
            lw_down_w_m2: 300.,
            rain_kg_m2_s: 0.,
            ground_snow_kg_m2: 0.,
            terminal_packet: false,
        };
        (state, p, b, f)
    }
    fn synthetic(base: &NativeGroundState, mass_rates: [f64; 4], heat_rates: [f64; 4]) -> Proposal {
        Proposal {
            stages: std::array::from_fn(|i| Stage {
                state: base.clone(),
                dy: vec![mass_rates[i], heat_rates[i], heat_rates[i]],
                receipt: zero(1),
            }),
            high: base.clone(),
            low: base.clone(),
            receipt: zero(1),
            low_receipt: zero(1),
        }
    }
    #[test]
    fn dense_reversal_counts_both_litter_and_soil_directions() {
        let (mut s, p, _, _) = fixture();
        s.litter.liquid = mass(0.5).unwrap();
        s.litter.ice = mass(0.5).unwrap();
        s.litter.enthalpy = energy(0.5 * LF).unwrap();
        let mut q = synthetic(&s, [0.; 4], [4. * LF, 0., -2. * LF, -4. * LF]);
        let curves = dense_state(&s, &q, 1.).unwrap();
        phase_totals(&s, &mut q, &p, 1., &curves).unwrap();
        assert!((q.receipt.ledger.melt - 0.5).abs() < 1e-12);
        assert!((q.receipt.ledger.freeze - 0.5).abs() < 1e-12);
        let (_, initial, _) = soil_inverse(s.soil[0].enthalpy.as_j_m2(), 20., &p, 0).unwrap();
        let (_, peak, _) = soil_inverse(s.soil[0].enthalpy.as_j_m2() + LF, 20., &p, 0).unwrap();
        assert!((q.receipt.soil_melt[0] - (peak - initial)).abs() < 1e-9);
        assert!((q.receipt.soil_freeze[0] - (peak - initial)).abs() < 1e-9);
    }
    #[test]
    fn dense_interior_return_is_visible_with_equal_endpoints() {
        let (mut s, p, _, _) = fixture();
        let (t, w, i) = litter_inverse(-0.2 * LF, 1., 0., &p).unwrap();
        s.litter = NativeGroundLitter {
            liquid: mass(w).unwrap(),
            ice: mass(i).unwrap(),
            enthalpy: energy(-0.2 * LF).unwrap(),
            temperature: temp(t).unwrap(),
        };
        let q = synthetic(&s, [0.; 4], [4. * LF, 0., -2. * LF, -4. * LF]);
        let curves = dense_state(&s, &q, 1.).unwrap();
        let found = events(&s, &q, &p, &curves).unwrap();
        assert_eq!(
            found
                .iter()
                .filter(|(_, k)| *k == NativeGroundEventKey::LitterFreezeTransition)
                .count(),
            2
        );
    }
    #[test]
    fn dense_capacity_is_physical_but_stage_capacity_is_support() {
        let (mut s, p, _, _) = fixture();
        s.litter.liquid = mass(2.3).unwrap();
        s.litter.ice = mass(0.).unwrap();
        s.litter.enthalpy = energy(2.3 * LF).unwrap();
        let q = synthetic(&s, [1., 0., -0.5, -1.], [0.; 4]);
        let curves = dense_state(&s, &q, 1.).unwrap();
        assert!(dense_domain(&s, &q, &p, 1., &curves).unwrap());
        let mut y = conserved(&s);
        y[0] = 2.5;
        assert!(matches!(project(&y, &s, &p), Err(Failure::Capacity)));
        y[2] = f64::NAN;
        assert!(matches!(
            project(&y, &s, &p),
            Err(Failure::Hard(NativeGroundError::Numerical(_)))
        ));
    }
    #[test]
    fn fsal_cached_rhs_rechecks_new_support_and_preserves_receipts() {
        let (s, p, b, f) = fixture();
        let first = proposal(&s, &p, &b, &f, 0.01, None).unwrap();
        let next = proposal(&first.high, &p, &b, &f, 0.01, Some(&first.stages[3])).unwrap();
        let fresh = proposal(&first.high, &p, &b, &f, 0.01, None).unwrap();
        assert_eq!(next.high, fresh.high);
        assert_eq!(next.receipt, fresh.receipt);
        let cfl = cfl_limit(&first.high, &p).unwrap();
        assert!(stage_support(&first.stages[3], &p, 2. * cfl).is_err());
    }
    #[test]
    fn event_screen_retains_empty_endpoint_excursion_and_tangent_but_not_dry_roots() {
        let (mut s, p, _, _) = fixture();
        s.litter.liquid = mass(0.).unwrap();
        s.litter.ice = mass(0.).unwrap();
        s.litter.enthalpy = energy(-0.1).unwrap();
        s.litter.temperature = temp(TF - 0.1 / 3000.).unwrap();
        let q = synthetic(&s, [1., 0., -0.5, -1.], [1., 0., -0.5, -1.]);
        let curves = dense_state(&s, &q, 1.).unwrap();
        let e = events(&s, &q, &p, &curves).unwrap();
        assert_eq!(
            e.iter()
                .filter(|(_, k)| *k == NativeGroundEventKey::LitterFreezeTransition)
                .count(),
            2
        );
        let dry = synthetic(&s, [0.; 4], [1., 0., -0.5, -1.]);
        let curves = dense_state(&s, &dry, 1.).unwrap();
        assert!(
            !events(&s, &dry, &p, &curves)
                .unwrap()
                .iter()
                .any(|(_, k)| matches!(
                    k,
                    NativeGroundEventKey::LitterFreezeTransition
                        | NativeGroundEventKey::LitterMeltTransition
                ))
        );
        s.litter.ice = mass(1.).unwrap();
        s.litter.enthalpy = energy(-0.25).unwrap();
        s.litter.temperature = temp(TF - 0.25 / (3000. + CI)).unwrap();
        let q = synthetic(&s, [0.; 4], [1., 0., -0.5, -1.]);
        let curves = dense_state(&s, &q, 1.).unwrap();
        let e = events(&s, &q, &p, &curves).unwrap();
        assert!(e.contains(&(0.5, NativeGroundEventKey::LitterFreezeTransition)));
    }
    #[test]
    fn tiny_positive_soil_mass_has_no_out_of_domain_onset_overflow() {
        let (mut s, p, _, _) = fixture();
        s.soil[0].total_water = mass(1e-300).unwrap();
        let (_, _, h) = soil_phase(268., 1e-300, &p, 0).unwrap();
        s.soil[0].enthalpy = energy(h).unwrap();
        let q = synthetic(&s, [0.; 4], [0.; 4]);
        let curves = dense_state(&s, &q, 1.).unwrap();
        assert!(
            !events(&s, &q, &p, &curves)
                .unwrap()
                .iter()
                .any(|(_, k)| matches!(k, NativeGroundEventKey::SoilIceOnset { .. }))
        );
    }
    #[test]
    fn integrated_proposal_obeys_tableau_order_and_component_quadrature() {
        let (mut s, mut p, b, f) = fixture();
        p.soil_depth_m = vec![0.1, 0.2, 0.4];
        p.soil_porosity = vec![0.45; 3];
        p.soil_solid_heat_capacity_j_m3_k = vec![2e6; 3];
        p.soil_suction_m = vec![0.2; 3];
        p.soil_b = vec![4.; 3];
        p.soil_solid_k_w_m_k = vec![2.5; 3];
        p.soil_dry_k_w_m_k = vec![0.2; 3];
        for (i, m, t) in [(1, 40., 269.), (2, 80., 270.)] {
            let (_, _, h) = soil_phase(t, m, &p, i).unwrap();
            s.soil.push(NativeGroundSoilLayer {
                total_water: mass(m).unwrap(),
                enthalpy: energy(h).unwrap(),
                temperature: temp(t).unwrap(),
            });
        }
        let h = 1.;
        let q = proposal(&s, &p, &b, &f, h, None).unwrap();
        let y = conserved(&s);
        for (j, initial) in y.iter().copied().enumerate() {
            let stages = &q.stages;
            let expected = [
                initial,
                initial + h * stages[0].dy[j] / 2.,
                initial + 3. * h * stages[1].dy[j] / 4.,
                initial
                    + h * (2. * stages[0].dy[j] / 9.
                        + stages[1].dy[j] / 3.
                        + 4. * stages[2].dy[j] / 9.),
            ];
            for (i, v) in expected.iter().enumerate() {
                assert!((conserved(&stages[i].state)[j] - v).abs() < 1e-8);
            }
            let low = initial
                + h * (7. * stages[0].dy[j] / 24.
                    + stages[1].dy[j] / 4.
                    + stages[2].dy[j] / 3.
                    + stages[3].dy[j] / 8.);
            assert!((conserved(&q.low)[j] - low).abs() < 1e-8);
        }
        let components = |r: &NativeGroundReceipt| {
            let mut values = vec![
                r.q_sw,
                r.q_lw,
                r.sensible,
                r.top_conduction,
                r.top_litter_debit,
                r.top_soil_credit,
                r.ledger.liquid_in,
                r.ledger.liquid_out,
                r.ledger.ice_in,
                r.ledger.ice_out,
                r.ledger.liquid_energy_in,
                r.ledger.liquid_energy_out,
                r.ledger.ice_energy_in,
                r.ledger.ice_energy_out,
                r.ledger.vapor_energy_in,
                r.ledger.vapor_energy_out,
            ];
            for a in [
                &r.internal_conduction,
                &r.internal_owner_debits,
                &r.internal_receiver_credits,
            ] {
                values.extend(a);
            }
            values
        };
        for (j, high) in components(&q.receipt).iter().enumerate() {
            let k = q.stages.each_ref().map(|s| components(&s.receipt)[j]);
            let expected = h * (2. * k[0] / 9. + k[1] / 3. + 4. * k[2] / 9.);
            assert!((high - expected).abs() < 1e-8);
            let low = h * (7. * k[0] / 24. + k[1] / 4. + k[2] / 3. + k[3] / 8.);
            assert!((components(&q.low_receipt)[j] - low).abs() < 1e-8);
        }
        let integrate_steps = |n: usize| {
            let mut value = s.clone();
            for _ in 0..n {
                value = proposal(&value, &p, &b, &f, 8. / n as f64, None)
                    .unwrap()
                    .high;
            }
            value.litter.enthalpy.as_j_m2()
        };
        let (a, b, c) = (integrate_steps(1), integrate_steps(2), integrate_steps(4));
        let ratio = ((a - b) / (b - c)).abs();
        assert!(
            (6.5..9.5).contains(&ratio),
            "observed third-order refinement ratio {ratio}"
        );
    }

    fn synthetic_probe(
        base: &NativeGroundState,
        h: f64,
        roots: &[(f64, NativeGroundEventKey)],
    ) -> Probe {
        Probe {
            proposal: synthetic(base, [0.; 4], [0.; 4]),
            events: roots
                .iter()
                .filter(|(t, _)| *t <= h)
                .map(|(t, k)| (t / h, *k))
                .collect(),
            capacity: false,
        }
    }
    #[test]
    fn group_membership_uses_first_time_without_transitive_chaining() {
        let a = NativeGroundEventKey::SoilFreezeTransition { layer: 0 };
        let b = NativeGroundEventKey::SoilFreezeTransition { layer: 1 };
        let c = NativeGroundEventKey::SoilFreezeTransition { layer: 2 };
        let roots = [(1., a), (1. + 0.7e-6, b), (1. + 1.4e-6, c)];
        let normalized = roots.map(|(t, k)| (t / 2., k));
        let group = earliest_group(&normalized, 2.);
        assert_eq!(
            group,
            vec![
                Occurrence { key: a, ordinal: 0 },
                Occurrence { key: b, ordinal: 0 }
            ]
        );
        let repeats = [(1., a), (1. + 0.7e-6, a)];
        assert_eq!(
            earliest_group(&repeats.map(|(t, k)| (t / 2., k)), 2.)[1].ordinal,
            1
        );
    }
    #[test]
    fn group_replay_completes_below_equal_and_above_window_cases() {
        let (s, _, _, _) = fixture();
        let a = NativeGroundEventKey::SoilFreezeTransition { layer: 0 };
        let b = NativeGroundEventKey::SoilFreezeTransition { layer: 1 };
        for separation in [0.7e-6, 1e-6, 1.1e-6] {
            let roots = [(1., a), (1. + separation, b)];
            let initial = synthetic_probe(&s, 2., &roots);
            let (h, probe) =
                group_replay(2., initial, |h| Ok(synthetic_probe(&s, h, &roots))).unwrap();
            let expected = if separation <= 1e-6 { 2 } else { 1 };
            assert_eq!(earliest_group(&probe.events, h).len(), expected);
            assert!(
                h >= if expected == 2 {
                    roots[1].0
                } else {
                    roots[0].0
                }
            );
            assert!(h - roots[0].0 <= 1e-6);
        }
    }
    #[test]
    fn group_replay_never_publishes_disappeared_hint_or_failed_final_support() {
        let (s, _, _, _) = fixture();
        let roots = [
            (1., NativeGroundEventKey::SoilFreezeTransition { layer: 0 }),
            (
                1. + 0.7e-6,
                NativeGroundEventKey::SoilFreezeTransition { layer: 1 },
            ),
        ];
        let initial = synthetic_probe(&s, 2., &roots);
        assert!(matches!(
            group_replay(2., initial, |h| Ok(synthetic_probe(&s, h, &roots[..1]))),
            Err(Failure::Hard(NativeGroundError::Numerical(_)))
        ));
        let initial = synthetic_probe(&s, 2., &roots);
        let mut seen = std::collections::BTreeSet::new();
        let mut final_replayed = false;
        let result = group_replay(2., initial, |h| {
            if !seen.insert(h.to_bits()) {
                final_replayed = true;
                Err(Failure::Cfl)
            } else {
                Ok(synthetic_probe(&s, h, &roots))
            }
        });
        assert!(matches!(result, Err(Failure::Cfl)));
        assert!(final_replayed && seen.len() > 1);
    }

    #[test]
    fn capacity_tangent_contact_is_not_outward_overflow() {
        let (mut s, p, _, _) = fixture();
        let m = 1000. * 0.12 * p.litter_depth_m - 0.25;
        s.litter.liquid = mass(m).unwrap();
        s.litter.ice = mass(0.).unwrap();
        s.litter.enthalpy = energy(m * LF).unwrap();
        let q = synthetic(&s, [1., 0., -0.5, -1.], [0.; 4]);
        let curves = dense_state(&s, &q, 1.).unwrap();
        assert!(!dense_domain(&s, &q, &p, 1., &curves).unwrap());
        assert!(
            !events(&s, &q, &p, &curves)
                .unwrap()
                .iter()
                .any(|(_, k)| *k == NativeGroundEventKey::LitterCapacity)
        );
    }

    #[test]
    fn group_priority_is_not_input_order() {
        let a = NativeGroundEventKey::LitterFreezeTransition;
        let b = NativeGroundEventKey::LitterMeltTransition;
        let c = NativeGroundEventKey::SoilIceOnset { layer: 2 };
        let d = NativeGroundEventKey::LitterCapacity;
        let group = earliest_group(&[(0.5, d), (0.5, c), (0.5, b), (0.5, a)], 2.);
        assert_eq!(
            group.iter().map(|x| x.key).collect::<Vec<_>>(),
            vec![a, b, c, d]
        );
    }
    #[test]
    fn onset_range_includes_exact_lower_boundary() {
        let b = 4.;
        let suction = 0.2_f64;
        let boundary =
            (LF.ln() + (TF - 250.).ln() - 9.80616_f64.ln() - 250_f64.ln() - suction.ln()) / b;
        assert!(
            onset_temperature(boundary - 0.1, b, suction)
                .unwrap()
                .unwrap()
                > 250.
        );
        assert_eq!(onset_temperature(boundary, b, suction).unwrap(), Some(250.));
        assert_eq!(onset_temperature(boundary + 0.1, b, suction).unwrap(), None);
    }
}
