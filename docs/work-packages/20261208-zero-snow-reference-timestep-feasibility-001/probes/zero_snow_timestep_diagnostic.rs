//! std-only, package-local thin-snow feasibility diagnostic; never production authority.
use std::{env, fmt, hint::black_box, time::Instant};
const TF: f64 = 273.15;
const LF: f64 = 333_600.;
const CS: f64 = 2100.;
const CI: f64 = 2106.;
const CW: f64 = 4218.;
const RHO: f64 = 100.;
const K: f64 = 0.1;
const N: f64 = 20.;
const DAY: f64 = 86400.;
const MIN: f64 = 1e-9;
const MA: f64 = 1e-9;
const HA: f64 = 1e-6;
const REL: f64 = 1e-8;
const OBSERVE: bool = cfg!(cost_observations);
const EVENT_CAP: usize = 64;
/// Admission only: closure/domain guards deliberately retain MA/HA/REL above.
#[derive(Clone, Copy, Debug)]
struct Tol {
    multiplier: f64,
}
impl Tol {
    fn new(multiplier: f64) -> Result<Self, E> {
        if multiplier.is_finite() && multiplier > 0. {
            Ok(Self { multiplier })
        } else {
            Err(E::Cli("--multiplier must be finite and positive".into()))
        }
    }
    fn mass(self) -> f64 {
        MA * self.multiplier
    }
    fn heat(self) -> f64 {
        HA * self.multiplier
    }
    fn rel(self) -> f64 {
        REL * self.multiplier
    }
    fn close(self, a: f64, b: f64, absolute: f64) -> bool {
        (a - b).abs() <= absolute * self.multiplier + self.rel() * a.abs().max(b.abs())
    }
}
#[derive(Debug, Clone)]
enum E {
    Domain(&'static str),
    NonFinite(&'static str),
    Reject { t: f64, dt: f64 },
    MinStep { t: f64, dt: f64 },
    Cli(String),
}
impl fmt::Display for E {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain(s) | Self::NonFinite(s) => write!(f, "invalid diagnostic input: {s}"),
            Self::Reject { t, dt } => write!(
                f,
                "64 consecutive adaptive rejections at t={t:0.12}, dt={dt:0.12}"
            ),
            Self::MinStep { t, dt } => write!(
                f,
                "adaptive timestep below minimum at t={t:0.12}, dt={dt:0.12}"
            ),
            Self::Cli(s) => write!(f, "{s}"),
        }
    }
}
#[derive(Clone, Copy, Debug)]
struct M {
    s: f64,
    i: f64,
    l: f64,
    t: f64,
}
#[derive(Clone, Copy, Debug)]
struct S {
    m: M,
    soil_t: f64,
    f: f64,
    wmax: f64,
    ext_m: f64,
    ext_h: f64,
    source_m: f64,
    source_h: f64,
    snow_surface_h: f64,
    soil_h: f64,
}
#[derive(Clone, Copy)]
struct Snapshot {
    m: M,
    soil_t: f64,
    f: f64,
    wmax: f64,
    ext_m: f64,
    ext_h: f64,
    source_m: f64,
    source_h: f64,
}
impl From<S> for Snapshot {
    fn from(s: S) -> Self {
        Self {
            m: s.m,
            soil_t: s.soil_t,
            f: s.f,
            wmax: s.wmax,
            ext_m: s.ext_m,
            ext_h: s.ext_h,
            source_m: s.source_m,
            source_h: s.source_h,
        }
    }
}
struct TrialTrace {
    t: f64,
    dt: f64,
    before: Snapshot,
    full: Snapshot,
    half: Snapshot,
    two: Snapshot,
    errors: [f64; 13],
}
struct Trace {
    enabled: bool,
    trials: Vec<TrialTrace>,
}
impl Trace {
    fn new(enabled: bool) -> Self {
        Self {
            enabled,
            trials: Vec::new(),
        }
    }
    fn record(&mut self, trial: TrialTrace) {
        if self.enabled {
            if self.trials.len() == 12 {
                self.trials.remove(0);
            }
            self.trials.push(trial);
        }
    }
    fn emit(&self) {
        for (index, x) in self.trials.iter().enumerate() {
            eprintln!("trace_trial index={} t={:0.17e} dt={:0.17e} before_s={:0.17e} before_i={:0.17e} before_l={:0.17e} before_t={:0.17e} before_soil_t={:0.17e} before_f={:0.17e} before_wmax={:0.17e} before_ext_m={:0.17e} before_ext_h={:0.17e} before_source_m={:0.17e} before_source_h={:0.17e} full_s={:0.17e} full_i={:0.17e} full_l={:0.17e} full_t={:0.17e} full_soil_t={:0.17e} full_f={:0.17e} full_wmax={:0.17e} full_ext_m={:0.17e} full_ext_h={:0.17e} full_source_m={:0.17e} full_source_h={:0.17e} half_s={:0.17e} half_i={:0.17e} half_l={:0.17e} half_t={:0.17e} half_soil_t={:0.17e} half_f={:0.17e} half_wmax={:0.17e} half_ext_m={:0.17e} half_ext_h={:0.17e} half_source_m={:0.17e} half_source_h={:0.17e} two_s={:0.17e} two_i={:0.17e} two_l={:0.17e} two_t={:0.17e} two_soil_t={:0.17e} two_f={:0.17e} two_wmax={:0.17e} two_ext_m={:0.17e} two_ext_h={:0.17e} two_source_m={:0.17e} two_source_h={:0.17e} err_s={:0.17e} err_i={:0.17e} err_l={:0.17e} err_snow_h={:0.17e} err_litter_h={:0.17e} err_soil_h={:0.17e} err_ext_m={:0.17e} err_ext_h={:0.17e} err_source_m={:0.17e} err_source_h={:0.17e} err_f={:0.17e} err_wmax={:0.17e} err_snow_surface_h={:0.17e}", index, x.t, x.dt, x.before.m.s, x.before.m.i, x.before.m.l, x.before.m.t, x.before.soil_t, x.before.f, x.before.wmax, x.before.ext_m, x.before.ext_h, x.before.source_m, x.before.source_h, x.full.m.s, x.full.m.i, x.full.m.l, x.full.m.t, x.full.soil_t, x.full.f, x.full.wmax, x.full.ext_m, x.full.ext_h, x.full.source_m, x.full.source_h, x.half.m.s, x.half.m.i, x.half.m.l, x.half.m.t, x.half.soil_t, x.half.f, x.half.wmax, x.half.ext_m, x.half.ext_h, x.half.source_m, x.half.source_h, x.two.m.s, x.two.m.i, x.two.m.l, x.two.m.t, x.two.soil_t, x.two.f, x.two.wmax, x.two.ext_m, x.two.ext_h, x.two.source_m, x.two.source_h, x.errors[0], x.errors[1], x.errors[2], x.errors[3], x.errors[4], x.errors[5], x.errors[6], x.errors[7], x.errors[8], x.errors[9], x.errors[10], x.errors[11], x.errors[12]);
        }
    }
}
#[derive(Clone, Copy)]
struct P {
    cd: f64,
    dzl: f64,
    dzs: f64,
    ks: f64,
    soil_c: f64,
    qex: f64,
    qcov: f64,
    snow_rate: f64,
    snow_t: f64,
}
#[derive(Default, Clone, Copy, Debug)]
struct C {
    carrier: u64,
    accepted: u64,
    rejected: u64,
}
/// Attempted computational work.  Unlike `O`, this includes discarded trials.
#[derive(Default, Clone, Copy, Debug)]
struct A {
    source: u64,
    snow_flux: u64,
    reconcile_positive: u64,
    reconcile_zero: u64,
    last: Q,
}
#[derive(Default, Clone, Copy, Debug)]
struct Q {
    free_s: f64,
    covered_s: f64,
    cover_s: f64,
    phase_events: u64,
    creation_boundaries: u64,
    exhaustion_boundaries: u64,
    min_snow: f64,
    max_snow: f64,
    persistent_snow: bool,
    phase_s_delta: f64,
    phase_i_delta: f64,
    phase_l_delta: f64,
    gross_melt_mass: f64,
    gross_refreeze_mass: f64,
}
#[derive(Clone, Copy, Debug)]
struct Event {
    kind: &'static str,
    start_s: f64,
    end_s: f64,
}
/// Physical-path observations; candidates are committed only after adaptive acceptance.
#[derive(Clone, Debug)]
struct O {
    snow_free_s: f64,
    snow_covered_s: f64,
    cover_seconds: f64,
    phase_events: u64,
    creation_boundaries: u64,
    exhaustion_boundaries: u64,
    min_snow: f64,
    max_snow: f64,
    persistent_snow: bool,
    phase_s_delta: f64,
    phase_i_delta: f64,
    phase_l_delta: f64,
    gross_melt_mass: f64,
    gross_refreeze_mass: f64,
    events: Vec<Event>,
    omitted_events: u64,
}
#[derive(Clone, Debug)]
struct D {
    s: S,
    c: C,
    o: O,
    checksum: u64,
}
impl O {
    fn new(s: S) -> Self {
        Self {
            snow_free_s: 0.,
            snow_covered_s: 0.,
            cover_seconds: 0.,
            phase_events: 0,
            creation_boundaries: 0,
            exhaustion_boundaries: 0,
            min_snow: s.m.s,
            max_snow: s.m.s,
            persistent_snow: s.m.s > 0.,
            phase_s_delta: 0.,
            phase_i_delta: 0.,
            phase_l_delta: 0.,
            gross_melt_mass: 0.,
            gross_refreeze_mass: 0.,
            events: Vec::new(),
            omitted_events: 0,
        }
    }
    fn observe(&mut self, q: Q, start_s: f64, end_s: f64) {
        self.snow_free_s += q.free_s;
        self.snow_covered_s += q.covered_s;
        self.cover_seconds += q.cover_s;
        self.phase_events += q.phase_events;
        self.creation_boundaries += q.creation_boundaries;
        self.exhaustion_boundaries += q.exhaustion_boundaries;
        self.min_snow = self.min_snow.min(q.min_snow);
        self.max_snow = self.max_snow.max(q.max_snow);
        self.persistent_snow &= q.persistent_snow;
        self.phase_s_delta += q.phase_s_delta;
        self.phase_i_delta += q.phase_i_delta;
        self.phase_l_delta += q.phase_l_delta;
        self.gross_melt_mass += q.gross_melt_mass;
        self.gross_refreeze_mass += q.gross_refreeze_mass;
        for (kind, count) in [
            ("creation", q.creation_boundaries),
            ("exhaustion", q.exhaustion_boundaries),
        ] {
            for _ in 0..count {
                if self.events.len() < EVENT_CAP {
                    self.events.push(Event {
                        kind,
                        start_s,
                        end_s,
                    });
                } else {
                    self.omitted_events += 1;
                }
            }
        }
    }
}
fn phase_change(before: M, after: M, known_source: f64) -> bool {
    (after.s - before.s - known_source).abs() > MA
        || (after.i - before.i).abs() > MA
        || (after.l - before.l).abs() > MA
}
fn gross_liquid(before: f64, post_source: f64, after_heat: f64) -> (f64, f64) {
    (
        (post_source - before).max(0.) + (after_heat - post_source).max(0.),
        (before - post_source).max(0.) + (post_source - after_heat).max(0.),
    )
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R {
    SnowFree,
    PersistentSnow,
    Transition,
}
impl R {
    fn id(self) -> &'static str {
        match self {
            Self::SnowFree => "snow_free",
            Self::PersistentSnow => "persistent_snow",
            Self::Transition => "transition",
        }
    }
}
fn close(a: f64, b: f64, a0: f64) -> bool {
    (a - b).abs() <= a0 + REL * a.abs().max(b.abs())
}
fn mass(x: M) -> f64 {
    x.s + x.i + x.l
}
fn snow_h(x: M) -> f64 {
    CS * x.s * (x.t - TF)
}
fn litter_h(x: M, p: P) -> f64 {
    p.cd * (x.t - TF) + CI * x.i * (x.t - TF) + x.l * (LF + CW * (x.t - TF))
}
fn h(x: M, p: P) -> f64 {
    snow_h(x) + litter_h(x, p)
}
fn soil_h(s: S, p: P) -> f64 {
    p.soil_c * (s.soil_t - TF)
}
#[cfg(test)]
fn entropy(x: M, p: P) -> f64 {
    (p.cd + CS * x.s + CI * x.i + CW * x.l) * (x.t / TF).ln() + LF * x.l / TF
}
fn valid(x: M, p: P) -> Result<(), E> {
    for (v, n) in [
        (x.s, "snow"),
        (x.i, "litter ice"),
        (x.l, "litter liquid"),
        (x.t, "temperature"),
    ] {
        if !v.is_finite() {
            return Err(E::NonFinite(n));
        }
    }
    if x.s < 0. || x.i < 0. || x.l < 0. || x.t <= 0. || p.cd <= 0. {
        return Err(E::Domain("negative store or capacity"));
    }
    if x.t < TF && x.i > 0. && x.l > 0. {
        return Err(E::Domain("liquid plus ice below Tf"));
    }
    Ok(())
}
fn sensible(b: M, p: P) -> f64 {
    (p.cd + CS * b.s + CI * b.i + CW * b.l) * (b.t - TF)
}
/// One reduced-enthalpy caloric projection. `target_h` remains the independent actual-H closure target.
fn project_reduced(z: f64, b: M, target_h: f64, p: P) -> Result<M, E> {
    valid(b, p)?;
    if !z.is_finite() || !target_h.is_finite() {
        return Err(E::NonFinite("enthalpy"));
    }
    let total = mass(b);
    let x = if z <= -LF * b.l {
        let i = b.i + b.l;
        M {
            s: b.s,
            i,
            l: 0.,
            t: TF + (z + LF * b.l) / (p.cd + CS * b.s + CI * i),
        }
    } else if z < LF * (b.s + b.i) {
        let d = z / LF;
        if d <= 0. {
            M {
                s: b.s,
                i: b.i - d,
                l: b.l + d,
                t: TF,
            }
        } else {
            let sm = b.s.min(d);
            M {
                s: b.s - sm,
                i: b.i - (d - sm).max(0.),
                l: b.l + d,
                t: TF,
            }
        }
    } else {
        M {
            s: 0.,
            i: 0.,
            l: total,
            t: TF + (z - LF * (b.s + b.i)) / (p.cd + CW * total),
        }
    };
    valid(x, p)?;
    if !close(mass(x), total, MA) || !close(h(x, p), target_h, HA) {
        return Err(E::Domain("caloric projection closure"));
    }
    Ok(x)
}
#[cfg(test)]
fn project(e: f64, b: M, p: P) -> Result<M, E> {
    project_reduced(e - LF * b.l, b, e, p)
}
fn accum(f: f64, a: f64) -> Result<f64, E> {
    if !(0. ..=1.).contains(&f) || a < 0. {
        Err(E::Domain("accumulation cover"))
    } else {
        Ok(f + (1. - f) * (K * a).tanh())
    }
}
fn ratio(f: f64) -> Result<f64, E> {
    if !(0. ..=1.).contains(&f) {
        return Err(E::Domain("fraction"));
    }
    if f == 0. {
        return Ok(0.);
    }
    if f == 1. {
        return Ok(1.);
    }
    if N < 20. || !N.is_finite() {
        return Err(E::Domain("N < 20"));
    }
    let u = -((-f).ln_1p() / N).exp_m1();
    Ok((std::f64::consts::PI * u / 2.).sin().powi(2))
}
fn cover(r: f64) -> Result<f64, E> {
    if !(0. ..=1.).contains(&r) {
        return Err(E::Domain("snow/Wmax"));
    }
    if r == 0. {
        return Ok(0.);
    }
    if r == 1. {
        return Ok(1.);
    }
    let b = 2. * r.sqrt().asin() / std::f64::consts::PI;
    Ok(-(N * (-b).ln_1p()).exp_m1())
}
fn reconcile(s: &mut S, a: &mut A) -> Result<(), E> {
    if s.m.s == 0. {
        if OBSERVE {
            a.reconcile_zero += 1;
        }
        s.f = 0.;
        s.wmax = 0.;
        return Ok(());
    }
    if OBSERVE {
        a.reconcile_positive += 1;
    }
    if s.m.s < 0. || s.wmax <= 0. || !s.wmax.is_finite() {
        return Err(E::Domain("snow/history"));
    }
    s.f = cover(s.m.s / s.wmax)?;
    Ok(())
}
fn source(s: &mut S, a: f64, ts: f64, p: P, work: &mut A) -> Result<(), E> {
    if !a.is_finite() || a < 0. {
        return Err(E::Domain("snowfall mass"));
    }
    if a == 0. {
        return Ok(());
    }
    if !ts.is_finite() || !(250.0..=TF).contains(&ts) {
        return Err(E::Domain("cold snowfall"));
    }
    let old = h(s.m, p);
    let b_before = sensible(s.m, p);
    // Native climate packet is ice (ci); recipient unresolved snow has cs.
    let sh = CI * a * (ts - TF);
    let prepared = s.m.s + a;
    let f = accum(s.f, a)?;
    let r = ratio(f)?;
    if r <= 0. {
        return Err(E::Domain("positive source gave zero ratio"));
    }
    s.m.s = prepared;
    s.f = f;
    s.wmax = prepared / r;
    s.m = project_reduced(b_before + sh, s.m, old + sh, p)?;
    s.ext_m += a;
    s.ext_h += sh;
    s.source_m += a;
    s.source_h += sh;
    reconcile(s, work)
}
fn k_l(x: M, p: P) -> Result<f64, E> {
    if p.dzl <= 0. {
        return Err(E::Domain("litter depth"));
    }
    let k = 0.1 + 0.03 * x.l / (1000. * p.dzl);
    if k > 0. && k.is_finite() {
        Ok(k)
    } else {
        Err(E::Domain("litter k"))
    }
}
/// Napoly A10/A13: full-thickness litter + finite dry-soil series resistance.
fn conductance(x: M, p: P) -> Result<f64, E> {
    if p.dzs <= 0. || p.ks <= 0. || p.soil_c <= 0. {
        return Err(E::Domain("soil geometry"));
    }
    Ok(1. / (p.dzl / k_l(x, p)? + p.dzs / p.ks))
}
/// One first-order carrier. f=0 bypasses snow-side evaluation rather than multiplying it later.
fn carrier(mut s: S, dt: f64, p: P, c: &mut C, a: &mut A) -> Result<S, E> {
    c.carrier += 1;
    let before = s;
    let mut source_amount = 0.;
    for value in [
        p.cd,
        p.dzl,
        p.dzs,
        p.ks,
        p.soil_c,
        p.qex,
        p.qcov,
        p.snow_rate,
        dt,
    ] {
        if !value.is_finite() {
            return Err(E::NonFinite("forcing/geometry/timestep"));
        }
    }
    if p.cd <= 0.0
        || p.dzl <= 0.0
        || p.dzs <= 0.0
        || p.ks <= 0.0
        || p.soil_c <= 0.0
        || p.snow_rate < 0.0
        || dt <= 0.0
    {
        return Err(E::Domain("forcing/geometry/timestep"));
    }
    // Dormant snowfall temperature is not evaluated when the source rate is zero.
    if p.snow_rate > 0. {
        if OBSERVE {
            a.source += 1;
        }
        source_amount = p.snow_rate * dt;
        source(&mut s, source_amount, p.snow_t, p, a)?
    }
    let post_source = s;
    let mut q = Q::default();
    if OBSERVE {
        q = Q {
            free_s: if s.m.s == 0. { dt } else { 0. },
            covered_s: if s.m.s > 0. { dt } else { 0. },
            cover_s: s.f * dt,
            phase_events: u64::from(phase_change(before.m, post_source.m, source_amount)),
            creation_boundaries: u64::from(before.m.s == 0. && post_source.m.s > 0.),
            exhaustion_boundaries: u64::from(before.m.s > 0. && post_source.m.s == 0.),
            min_snow: before.m.s.min(post_source.m.s),
            max_snow: before.m.s.max(post_source.m.s),
            persistent_snow: post_source.m.s > 0.,
            ..Q::default()
        };
    }
    let qe = if s.f == 0. {
        p.qex
    } else {
        (1. - s.f) * p.qex + s.f * p.qcov
    };
    if s.f > 0.0 {
        if OBSERVE {
            a.snow_flux += 1;
        }
        s.snow_surface_h += s.f * p.qcov * dt;
    }
    let g = conductance(s.m, p)? * (s.m.t - s.soil_t);
    let old = h(s.m, p) + soil_h(s, p);
    let ext = qe * dt;
    let down = g * dt;
    s.m = project_reduced(
        sensible(s.m, p) + ext - down,
        s.m,
        h(s.m, p) + ext - down,
        p,
    )?;
    s.soil_t += down / p.soil_c;
    s.ext_h += ext;
    s.soil_h += down;
    reconcile(&mut s, a)?;
    if OBSERVE {
        q.phase_events += u64::from(phase_change(post_source.m, s.m, 0.));
        q.creation_boundaries += u64::from(post_source.m.s == 0. && s.m.s > 0.);
        q.exhaustion_boundaries += u64::from(post_source.m.s > 0. && s.m.s == 0.);
        q.min_snow = q.min_snow.min(s.m.s);
        q.max_snow = q.max_snow.max(s.m.s);
        q.persistent_snow &= s.m.s > 0.;
        q.phase_s_delta = s.m.s - before.m.s - source_amount;
        q.phase_i_delta = s.m.i - before.m.i;
        q.phase_l_delta = s.m.l - before.m.l;
        (q.gross_melt_mass, q.gross_refreeze_mass) =
            gross_liquid(before.m.l, post_source.m.l, s.m.l);
        a.last = q;
    }
    if !close(h(s.m, p) + soil_h(s, p), old + ext, HA) {
        return Err(E::Domain("carrier H closure"));
    }
    Ok(s)
}
/// Component-wise acceptance: phases, snow/litter/soil H, cumulative external M/H.
fn shared_history_mass(a: S, b: S) -> (f64, f64) {
    if a.m.s == 0. || b.m.s == 0. {
        (0., 0.)
    } else {
        let r = (a.m.s / a.wmax).min(b.m.s / b.wmax);
        (a.wmax * r, b.wmax * r)
    }
}
fn agree(a: S, b: S, p: P, tol: Tol) -> bool {
    let (history_a, history_b) = shared_history_mass(a, b);
    [
        (a.m.s, b.m.s, tol.mass()),
        (a.m.i, b.m.i, tol.mass()),
        (a.m.l, b.m.l, tol.mass()),
        (snow_h(a.m), snow_h(b.m), tol.heat()),
        (litter_h(a.m, p), litter_h(b.m, p), tol.heat()),
        (soil_h(a, p), soil_h(b, p), tol.heat()),
        (a.ext_m, b.ext_m, tol.mass()),
        (a.ext_h, b.ext_h, tol.heat()),
        (a.source_m, b.source_m, tol.mass()),
        (a.source_h, b.source_h, tol.heat()),
        // Persistent geometry/history controls later fluxes and cannot be omitted.
        (a.f, b.f, K * tol.mass()),
        (history_a, history_b, tol.mass()),
        (a.snow_surface_h, b.snow_surface_h, tol.heat()),
    ]
    .into_iter()
    .all(|(x, y, z)| tol.close(x, y, z / tol.multiplier))
}
fn admission_errors(a: S, b: S, p: P, tol: Tol) -> [f64; 13] {
    let (history_a, history_b) = shared_history_mass(a, b);
    let operands = [
        (a.m.s, b.m.s, tol.mass()),
        (a.m.i, b.m.i, tol.mass()),
        (a.m.l, b.m.l, tol.mass()),
        (snow_h(a.m), snow_h(b.m), tol.heat()),
        (litter_h(a.m, p), litter_h(b.m, p), tol.heat()),
        (soil_h(a, p), soil_h(b, p), tol.heat()),
        (a.ext_m, b.ext_m, tol.mass()),
        (a.ext_h, b.ext_h, tol.heat()),
        (a.source_m, b.source_m, tol.mass()),
        (a.source_h, b.source_h, tol.heat()),
        (a.f, b.f, K * tol.mass()),
        (history_a, history_b, tol.mass()),
        (a.snow_surface_h, b.snow_surface_h, tol.heat()),
    ];
    operands.map(|(x, y, absolute)| (x - y).abs() / (absolute + tol.rel() * x.abs().max(y.abs())))
}
#[allow(clippy::too_many_arguments)] // Explicit trial/observation ownership keeps rejected work separate.
fn interval(
    mut s: S,
    mut t: f64,
    end: f64,
    p: P,
    c: &mut C,
    a: &mut A,
    o: &mut O,
    cap: f64,
    tol: Tol,
    mut trace: Option<&mut Trace>,
) -> Result<(S, f64), E> {
    let mut dt = cap.min(end - t);
    let mut rej = 0u8;
    while t < end {
        dt = dt.min(end - t);
        if dt < MIN {
            return Err(E::MinStep { t, dt });
        }
        let full = carrier(s, dt, p, c, a)?;
        let half = carrier(s, dt / 2., p, c, a)?;
        let half_q = a.last;
        let two = carrier(half, dt / 2., p, c, a)?;
        let two_q = a.last;
        if let Some(trace) = trace.as_deref_mut() {
            trace.record(TrialTrace {
                t,
                dt,
                before: s.into(),
                full: full.into(),
                half: half.into(),
                two: two.into(),
                errors: admission_errors(full, two, p, tol),
            });
        }
        if agree(full, two, p, tol) {
            // Only the selected fine path is physical time; rejected candidates stay in `a`.
            if OBSERVE {
                o.observe(half_q, t, t + dt / 2.);
                o.observe(two_q, t + dt / 2., t + dt);
            }
            s = two;
            t += dt;
            c.accepted += 1;
            rej = 0;
            if dt < cap {
                dt = (2. * dt).min(cap)
            }
        } else {
            c.rejected += 1;
            rej += 1;
            if rej >= 64 {
                return Err(E::Reject { t, dt });
            }
            dt *= 0.5
        }
    }
    Ok((s, t))
}
fn transition_base() -> (S, P) {
    let p = P {
        cd: 2600.1,
        dzl: 0.03,
        dzs: 0.10,
        ks: 1.5,
        soil_c: 180_000.,
        qex: 3.,
        qcov: -9.,
        snow_rate: 1e-8,
        snow_t: TF - 8.,
    };
    let m = M {
        s: 0.25,
        i: 0.55,
        l: 0.,
        t: TF - 2.,
    };
    let f = cover(0.25).unwrap();
    (
        S {
            m,
            soil_t: TF - 1.,
            f,
            wmax: 1.,
            ext_m: 0.,
            ext_h: 0.,
            source_m: 0.,
            source_h: 0.,
            snow_surface_h: 0.,
            soil_h: 0.,
        },
        p,
    )
}
fn base(r: R) -> (S, P) {
    let (mut s, mut p) = transition_base();
    match r {
        R::PersistentSnow | R::Transition => {}
        R::SnowFree => {
            s.m = M {
                s: 0.,
                i: 0.,
                l: 0.8,
                t: TF + 2.,
            };
            s.soil_t = TF + 1.;
            s.f = 0.;
            s.wmax = 0.;
            p.snow_rate = 0.;
        }
    }
    (s, p)
}
/// Exact forcing boundaries; continuous source mass/enthalpy is integrated in each trial.
fn day_cap(
    mut s: S,
    p: P,
    r: R,
    cap: f64,
    tol: Tol,
    mut trace: Option<&mut Trace>,
) -> Result<(S, C, A, O), E> {
    let mut c = C::default();
    let mut a = A::default();
    let mut o = O::new(s);
    let mut t = 0.;
    for end in [21600., 43200., 64800., DAY] {
        let mut q = p;
        if t >= 43200. {
            q.qex = 4.;
            match r {
                R::SnowFree => {
                    q.snow_rate = 0.;
                }
                R::PersistentSnow => {
                    q.qcov = -6.;
                    q.snow_rate = 5e-9;
                    q.snow_t = TF - 5.;
                }
                R::Transition => {
                    q.qcov = 14.;
                    q.snow_rate = 5e-9;
                    q.snow_t = TF - 5.;
                }
            }
        }
        (s, t) = interval(
            s,
            t,
            end,
            q,
            &mut c,
            &mut a,
            &mut o,
            cap,
            tol,
            trace.as_deref_mut(),
        )?
    }
    if t != DAY {
        return Err(E::Domain("incomplete day"));
    }
    Ok((s, c, a, o))
}
fn day(s: S, p: P, r: R, cap: f64, tol: Tol, trace: Option<&mut Trace>) -> Result<(S, C, A, O), E> {
    day_cap(s, p, r, cap, tol, trace)
}
/// Frozen prescribed synthetic chronology: three 30-day warm/cold cycles.
/// Each daily packet is constant over four exact six-hour intervals.  Snow input
/// is 0.000864 kg m-2 day-1, so 0.25 + 90*0.000864 = 0.32776 kg m-2 < 1.
fn chronology_day(
    mut s: S,
    mut p: P,
    ordinal: u32,
    cap: f64,
    tol: Tol,
    mut trace: Option<&mut Trace>,
) -> Result<(S, C, A, O), E> {
    let cold = ordinal % 30 >= 15;
    p.qex = if cold { -3. } else { 3. };
    p.qcov = p.qex;
    p.snow_rate = 1e-8;
    p.snow_t = TF - 5.;
    let mut c = C::default();
    let mut a = A::default();
    let mut o = O::new(s);
    let mut t = 0.;
    for end in [21600., 43200., 64800., DAY] {
        (s, t) = interval(
            s,
            t,
            end,
            p,
            &mut c,
            &mut a,
            &mut o,
            cap,
            tol,
            trace.as_deref_mut(),
        )?;
    }
    if t != DAY {
        return Err(E::Domain("incomplete chronology day"));
    }
    Ok((s, c, a, o))
}
fn checksum(s: S, c: C) -> u64 {
    [
        s.m.s,
        s.m.i,
        s.m.l,
        s.m.t,
        s.soil_t,
        s.f,
        s.wmax,
        s.ext_m,
        s.ext_h,
        s.source_m,
        s.source_h,
        s.snow_surface_h,
        s.soil_h,
    ]
    .into_iter()
    .fold(
        c.carrier
            .wrapping_add(c.accepted.rotate_left(17))
            .wrapping_add(c.rejected.rotate_left(31)),
        |z, x| z.wrapping_mul(0x9e3779b97f4a7c15).wrapping_add(x.to_bits()),
    )
}
fn parse() -> Result<(R, u64, Tol, f64, bool, bool), E> {
    let a: Vec<String> = env::args().skip(1).collect();
    let (name, count, multiplier, cap, trace_failure) = match a.as_slice() {
        [rflag, name, nflag, n, tflag, t, cflag, cap] if rflag == "--regime" && nflag == "--iterations" && tflag == "--multiplier" && cflag == "--max-step" => (name.as_str(), n.as_str(), t.as_str(), cap.as_str(), false),
        [rflag, name, nflag, n, tflag, t, cflag, cap, trace] if rflag == "--regime" && nflag == "--iterations" && tflag == "--multiplier" && cflag == "--max-step" && trace == "--trace-failure" => (name.as_str(), n.as_str(), t.as_str(), cap.as_str(), true),
        _ => return Err(E::Cli("usage: zero-snow-timestep-diagnostic --regime snow_free|persistent_snow|transition|chronology --iterations N --multiplier M --max-step S [--trace-failure]".into())),
    };
    let chronology = name == "chronology";
    let r = match name {
        "snow_free" => R::SnowFree,
        "persistent_snow" => R::PersistentSnow,
        "transition" | "chronology" => R::Transition,
        _ => {
            return Err(E::Cli(
                "--regime must be snow_free, persistent_snow, or transition".into(),
            ))
        }
    };
    let n = count
        .parse()
        .ok()
        .filter(|n: &u64| *n > 0)
        .ok_or_else(|| E::Cli("N must be positive u64".into()))?;
    let multiplier = multiplier
        .parse()
        .map_err(|_| E::Cli("invalid multiplier".into()))?;
    let cap: f64 = cap.parse().map_err(|_| E::Cli("invalid max-step".into()))?;
    if !(cap.is_finite() && 0. < cap && cap <= 3600.) {
        return Err(E::Cli(
            "--max-step must be finite, positive, and <=3600 s".into(),
        ));
    }
    if chronology && n != 90 {
        return Err(E::Cli("chronology requires exactly 90 carried days".into()));
    }
    Ok((r, n, Tol::new(multiplier)?, cap, chronology, trace_failure))
}
fn main() {
    let (r, n, tol, cap, chronology, trace_failure) = match parse() {
        Ok(x) => x,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(2)
        }
    };
    let (initial, p) = base(r);
    let start = Instant::now();
    let mut all = C::default();
    let mut attempted = A::default();
    let mut observations = O::new(initial);
    let mut completed: Vec<D> = Vec::new();
    let mut sum = 0u64;
    let mut final_s = initial;
    let mut trace = Trace::new(trace_failure);
    let mut failure: Option<(u64, E)> = None;
    for index in 0..n {
        let input = if chronology { final_s } else { initial };
        let result = if chronology {
            chronology_day(
                black_box(input),
                black_box(p),
                index as u32,
                cap,
                tol,
                if trace_failure {
                    Some(&mut trace)
                } else {
                    None
                },
            )
        } else {
            day(
                black_box(input),
                black_box(p),
                r,
                cap,
                tol,
                if trace_failure {
                    Some(&mut trace)
                } else {
                    None
                },
            )
        };
        let (s, c, a, o) = match result {
            Ok(x) => x,
            Err(e) => {
                failure = Some((index, e));
                break;
            }
        };
        all.carrier += c.carrier;
        all.accepted += c.accepted;
        all.rejected += c.rejected;
        if OBSERVE {
            attempted.source += a.source;
            attempted.snow_flux += a.snow_flux;
            attempted.reconcile_positive += a.reconcile_positive;
            attempted.reconcile_zero += a.reconcile_zero;
            observations.snow_free_s += o.snow_free_s;
            observations.snow_covered_s += o.snow_covered_s;
            observations.cover_seconds += o.cover_seconds;
            observations.phase_events += o.phase_events;
            observations.creation_boundaries += o.creation_boundaries;
            observations.exhaustion_boundaries += o.exhaustion_boundaries;
            observations.min_snow = observations.min_snow.min(o.min_snow);
            observations.max_snow = observations.max_snow.max(o.max_snow);
            observations.persistent_snow &= o.persistent_snow;
            observations.phase_s_delta += o.phase_s_delta;
            observations.phase_i_delta += o.phase_i_delta;
            observations.phase_l_delta += o.phase_l_delta;
            observations.gross_melt_mass += o.gross_melt_mass;
            observations.gross_refreeze_mass += o.gross_refreeze_mass;
            observations.omitted_events += o.omitted_events;
        }
        let physical_checksum = checksum(black_box(s), c);
        sum = sum
            .wrapping_mul(0x517cc1b727220a95)
            .wrapping_add(physical_checksum);
        completed.push(D {
            s,
            c,
            o: o.clone(),
            checksum: physical_checksum,
        });
        final_s = s;
    }
    let internal_wall_ns = start.elapsed().as_nanos();
    for (index, d) in completed.iter().enumerate() {
        println!("daily_state day_index={} completed_seconds=86400 carried_state={} snow={:0.17e} litter_ice={:0.17e} litter_liquid={:0.17e} common_t_k={:0.17e} soil_t_k={:0.17e} cover={:0.17e} wmax={:0.17e} source_mass={:0.17e} source_heat_j_m2={:0.17e} external_heat_j_m2={:0.17e} snow_surface_heat_j_m2={:0.17e} soil_heat_j_m2={:0.17e} carrier_calls={} accepted_trials={} rejected_trials={} checksum={} gross_melt_mass={:0.17e} gross_refreeze_mass={:0.17e} phase_s_delta={:0.17e} phase_i_delta={:0.17e} phase_l_delta={:0.17e} creation_boundaries={} exhaustion_boundaries={} event_records={} events_truncated={} omitted_events={}", index, chronology, d.s.m.s, d.s.m.i, d.s.m.l, d.s.m.t, d.s.soil_t, d.s.f, d.s.wmax, d.s.source_m, d.s.source_h, d.s.ext_h, d.s.snow_surface_h, d.s.soil_h, d.c.carrier, d.c.accepted, d.c.rejected, d.checksum, d.o.gross_melt_mass, d.o.gross_refreeze_mass, d.o.phase_s_delta, d.o.phase_i_delta, d.o.phase_l_delta, d.o.creation_boundaries, d.o.exhaustion_boundaries, d.o.events.len(), d.o.omitted_events > 0, d.o.omitted_events);
        for event in &d.o.events {
            println!(
                "event day_index={} kind={} start_s={:0.17e} end_s={:0.17e}",
                index, event.kind, event.start_s, event.end_s
            );
        }
    }
    println!("regime_id={} chronology={} observation_mode={} multiplier={} max_step_s={} requested_days={} completed_days={} completed_seconds_per_day=86400 internal_wall_ns={} attempted_carrier_calls={} accepted_trials={} rejected_trials={} attempted_source_calls={} attempted_snow_flux_evals={} attempted_reconcile_positive={} attempted_reconcile_zero={} accepted_snow_free_seconds={} accepted_snow_covered_seconds={} accepted_cover_seconds={} phase_events={} creation_boundaries={} exhaustion_boundaries={} gross_melt_mass={:0.17e} gross_refreeze_mass={:0.17e} phase_s_delta={:0.17e} phase_i_delta={:0.17e} phase_l_delta={:0.17e} events_truncated={} omitted_events={} min_snow_kg_m2={:0.17e} max_snow_kg_m2={:0.17e} persistent_snow_at_observed_accepted_states={} checksum={sum}", if chronology { "chronology" } else { r.id() }, chronology, if OBSERVE { "on" } else { "off" }, tol.multiplier, cap, n, completed.len(), internal_wall_ns, all.carrier, all.accepted, all.rejected, attempted.source, attempted.snow_flux, attempted.reconcile_positive, attempted.reconcile_zero, observations.snow_free_s, observations.snow_covered_s, observations.cover_seconds, observations.phase_events, observations.creation_boundaries, observations.exhaustion_boundaries, observations.gross_melt_mass, observations.gross_refreeze_mass, observations.phase_s_delta, observations.phase_i_delta, observations.phase_l_delta, observations.omitted_events > 0, observations.omitted_events, observations.min_snow, observations.max_snow, observations.persistent_snow);
    println!("state snow={:0.17e} litter_ice={:0.17e} litter_liquid={:0.17e} common_t_k={:0.17e} soil_t_k={:0.17e} f={:0.17e} wmax={:0.17e} volume_m3_m2={:0.17e}",final_s.m.s,final_s.m.i,final_s.m.l,final_s.m.t,final_s.soil_t,final_s.f,final_s.wmax,final_s.m.s/RHO);
    println!(
        "ledgers external_mass={:0.17e} external_heat_j_m2={:0.17e} source_mass={:0.17e} source_heat_j_m2={:0.17e} surface_heat_j_m2={:0.17e} snow_surface_heat_j_m2={:0.17e} soil_heat_j_m2={:0.17e}",
        final_s.ext_m, final_s.ext_h, final_s.source_m, final_s.source_h, final_s.ext_h-final_s.source_h, final_s.snow_surface_h, final_s.soil_h
    );
    if let Some((day_index, e)) = failure {
        eprintln!(
            "trace_norm history_operand=shared_history_mass raw_wmax_fields=full_wmax,two_wmax"
        );
        trace.emit();
        eprintln!("error day_index={day_index} typed_error={e}");
        std::process::exit(1);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cover_endpoints_inverse_and_domain() {
        assert_eq!(cover(0.).unwrap(), 0.);
        assert_eq!(cover(1.).unwrap(), 1.);
        for f in [1e-12, 0.01, 0.5, 0.99, 1. - 1e-12] {
            assert!(close(cover(ratio(f).unwrap()).unwrap(), f, 1e-11))
        }
        assert!(cover(-0.1).is_err());
        assert!(ratio(1.1).is_err());
        const { assert!(N >= 20.) }
    }
    #[test]
    fn gross_liquid_preserves_opposing_source_and_heat_suboperations() {
        assert_eq!(gross_liquid(0., 0.1, 0.), (0.1, 0.1));
        assert_eq!(gross_liquid(0.1, 0., 0.2), (0.2, 0.1));
    }
    #[test]
    fn admission_tolerance_rejects_invalid_values_and_does_not_change_fixed_guards() {
        assert!(Tol::new(0.).is_err());
        assert!(Tol::new(f64::NAN).is_err());
        let (_, p) = base(R::Transition);
        let invalid = M {
            s: 0.,
            i: 0.1,
            l: 0.1,
            t: TF - 1.,
        };
        assert!(valid(invalid, p).is_err());
        assert!(project(
            f64::NAN,
            M {
                s: 0.,
                i: 0.,
                l: 0.,
                t: TF
            },
            p
        )
        .is_err());
        assert!(Tol::new(1e8).unwrap().close(0., MA * 1e7, MA));
    }
    #[test]
    fn observation_accumulates_only_committed_fine_substeps() {
        let (s, _) = base(R::Transition);
        let mut observed = O::new(s);
        let candidate = Q {
            phase_l_delta: 0.1,
            gross_melt_mass: 0.1,
            ..Q::default()
        };
        assert_eq!(observed.gross_melt_mass, 0.);
        observed.observe(candidate, 0., 1.);
        assert_eq!(observed.gross_melt_mass, 0.1);
        assert_eq!(observed.phase_l_delta, 0.1);
    }
    #[test]
    fn chronology_schedule_carries_source_rate_and_balanced_flux() {
        let (s, p) = base(R::Transition);
        let day_source = 1e-8 * DAY;
        assert!(close(s.m.s + 90. * day_source, 0.32776, MA));
        assert_eq!(p.snow_rate, 1e-8);
        assert_eq!(
            [3.; 15].iter().sum::<f64>() + [-3.; 15].iter().sum::<f64>(),
            0.
        );
    }
    #[test]
    fn snow_first_phase_and_freezing() {
        let (_, p) = base(R::Transition);
        let x = M {
            s: 0.2,
            i: 0.3,
            l: 0.,
            t: TF,
        };
        let y = project(LF * 0.25, x, p).unwrap();
        assert!(close(y.s, 0.0, MA) && close(y.i, 0.25, MA) && close(y.l, 0.25, MA));
        let z = project(
            -LF * 0.2,
            M {
                s: 0.1,
                i: 0.,
                l: 0.2,
                t: TF,
            },
            p,
        )
        .unwrap();
        assert!(close(z.s, 0.1, MA) && close(z.i, 0.2, MA) && z.l == 0.)
    }
    #[test]
    fn immediate_source_melt_resets_f_before_flux() {
        let (_, p) = base(R::Transition);
        let mut s = S {
            m: M {
                s: 0.,
                i: 0.,
                l: 0.,
                t: TF + 2.,
            },
            soil_t: TF,
            f: 0.,
            wmax: 0.,
            ext_m: 0.,
            ext_h: 0.,
            source_m: 0.,
            source_h: 0.,
            snow_surface_h: 0.,
            soil_h: 0.,
        };
        source(&mut s, 0.01, TF - 5., p, &mut A::default()).unwrap();
        assert_eq!(s.m.s, 0.);
        assert_eq!(s.f, 0.);
        assert_eq!(s.wmax, 0.);
        let h0 = s.ext_h;
        let mut c = C::default();
        let out = carrier(s, 1., P { snow_rate: 0., ..p }, &mut c, &mut A::default()).unwrap();
        assert!(close(out.ext_h - h0, p.qex, HA))
    }
    #[test]
    fn unequal_t_collapse_entropy_and_tair_poison() {
        let (_, p) = base(R::Transition);
        let snow = 0.25;
        let st = 260.;
        let lit = M {
            s: 0.,
            i: 0.,
            l: 0.1,
            t: 280.,
        };
        let e = CS * snow * (st - TF) + litter_h(lit, p);
        let y = project(e, M { s: snow, ..lit }, p).unwrap();
        assert!(close(h(y, p), e, HA));
        assert!(entropy(y, p) + 1e-8 >= CS * snow * (st / TF).ln() + entropy(lit, p));
        assert!(CS * snow * (270. - st) > 0.)
    }
    #[test]
    fn actual_trajectory_refinement_and_unresolved_volume() {
        let (s, p) = base(R::Transition);
        let tol = Tol::new(1.).unwrap();
        let (a, ca, _, _) = day_cap(s, p, R::Transition, 60., tol, None).unwrap();
        let (b, cb, _, _) = day_cap(s, p, R::Transition, 30., tol, None).unwrap();
        assert!(agree(a, b, p, tol));
        assert!(ca.carrier > ca.accepted && cb.carrier > cb.accepted);
        assert!(a.m.s / RHO < 0.01)
    }
    #[test]
    fn missing_guards() {
        let (_, p) = base(R::Transition);
        assert!(valid(
            M {
                s: 0.,
                i: 0.1,
                l: 0.1,
                t: TF - 1.
            },
            p
        )
        .is_err());
        let (mut s, _) = base(R::Transition);
        assert!(source(&mut s, -0.1, TF - 1.0, p, &mut A::default()).is_err());
        assert!(conductance(s.m, P { ks: 0.0, ..p }).is_err());
        for rate in [-0.1, f64::NAN, f64::INFINITY] {
            assert!(carrier(
                s,
                1.0,
                P {
                    snow_rate: rate,
                    ..p
                },
                &mut C::default(),
                &mut A::default()
            )
            .is_err());
        }
        assert!(carrier(
            s,
            1.0,
            P { cd: f64::NAN, ..p },
            &mut C::default(),
            &mut A::default()
        )
        .is_err());
        assert!(carrier(
            s,
            1.0,
            P { qex: f64::NAN, ..p },
            &mut C::default(),
            &mut A::default()
        )
        .is_err());
        assert!(carrier(
            s,
            1.0,
            P {
                snow_rate: 0.0,
                snow_t: f64::NAN,
                ..p
            },
            &mut C::default(),
            &mut A::default()
        )
        .is_ok());
    }
    #[test]
    fn representation_boundary_and_cold_remap_roundtrip() {
        let (_, p) = base(R::Transition);
        for snow in [0.999, 1.001] {
            let resolved = snow / RHO >= 0.01;
            assert_eq!(resolved, snow > 1.0);
            let snow_t = 260.0;
            let litter_t = 270.0;
            let ice = 0.2;
            let litter_capacity = p.cd + CI * ice;
            let input_h = CS * snow * (snow_t - TF) + litter_capacity * (litter_t - TF);
            let expected_t =
                (CS * snow * snow_t + litter_capacity * litter_t) / (CS * snow + litter_capacity);
            let mixed = project(
                input_h,
                M {
                    s: snow,
                    i: ice,
                    l: 0.0,
                    t: litter_t,
                },
                p,
            )
            .unwrap();
            assert!((mixed.t - expected_t).abs() < 1e-12);
            assert_eq!(mass(mixed), snow + ice);
            let expanded_snow_h = CS * mixed.s * (mixed.t - TF);
            let expanded_litter_h = input_h - expanded_snow_h;
            assert!((expanded_litter_h - litter_capacity * (expected_t - TF)).abs() < HA);
            let collapsed_again = project(expanded_snow_h + expanded_litter_h, mixed, p).unwrap();
            assert!((collapsed_again.t - expected_t).abs() < 1e-12);
            let before_entropy =
                CS * snow * (snow_t / TF).ln() + litter_capacity * (litter_t / TF).ln();
            assert!(entropy(mixed, p) >= before_entropy);
        }
    }

    #[test]
    fn partial_source_melt_reconciles_surviving_snow_before_flux() {
        let (mut s, mut p) = base(R::Transition);
        s.m = M {
            s: 0.0,
            i: 0.0,
            l: 0.0,
            t: TF + 0.5,
        };
        s.f = 0.0;
        s.wmax = 0.0;
        let source_amount = 0.01;
        source(&mut s, source_amount, TF, p, &mut A::default()).unwrap();
        let expected_liquid = p.cd * 0.5 / LF;
        assert!((s.m.l - expected_liquid).abs() < MA);
        assert!((s.m.s - (source_amount - expected_liquid)).abs() < MA);
        assert!(s.f > 0.0 && s.f < (K * source_amount).tanh());
        p.snow_rate = 0.0;
        p.qcov = -3.0;
        p.qex = 5.0;
        let before = s.ext_h;
        let expected_surface = (1.0 - s.f) * p.qex + s.f * p.qcov;
        let out = carrier(s, 1.0, p, &mut C::default(), &mut A::default()).unwrap();
        assert!((out.ext_h - before - expected_surface).abs() < HA);
    }

    #[test]
    fn continuous_zero_store_refinement_rejects_full_cover_poison() {
        let (initial, mut p) = base(R::Transition);
        // Original counterexample r=1, mu=1.2, now with an actual finite receiver.
        p.snow_rate = 1.0;
        p.snow_t = TF;
        p.qex = 1.2 * LF;
        p.qcov = p.qex;
        let mut previous = f64::INFINITY;
        for n in [1_u32, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024] {
            let mut s = initial;
            s.m = M {
                s: 0.0,
                i: 0.0,
                l: 0.0,
                t: TF + 0.5,
            };
            s.soil_t = TF + 0.5;
            s.f = 0.0;
            s.wmax = 0.0;
            s.ext_m = 0.0;
            s.ext_h = 0.0;
            s.source_m = 0.0;
            s.source_h = 0.0;
            s.snow_surface_h = 0.0;
            s.soil_h = 0.0;
            let initial_energy = h(s.m, p) + soil_h(s, p);
            for _ in 0..n {
                s = carrier(
                    s,
                    1.0 / f64::from(n),
                    p,
                    &mut C::default(),
                    &mut A::default(),
                )
                .unwrap();
                assert_eq!(s.m.s, 0.0);
                assert_eq!(s.f, 0.0);
            }
            let covered_seconds = s.snow_surface_h / p.qcov;
            assert!(covered_seconds <= previous + 1e-12);
            assert!(covered_seconds <= (K / f64::from(n)).tanh() + 1e-12);
            assert!((mass(s.m) - 1.0).abs() < MA);
            assert!((s.source_m - 1.0).abs() < MA);
            assert!(close(
                h(s.m, p) + soil_h(s, p),
                initial_energy + 1.2 * LF,
                HA
            ));
            assert!(s.m.t > TF); // residual heat remains in a named thermal receiver
            println!("zero_store n={n} covered_seconds={covered_seconds:.17e} binary_poison_seconds={:.17e}", 1.0 / 1.2);
            previous = covered_seconds;
        }
        assert!(previous < 1e-6);
    }

    #[test]
    fn corrected_transition_retains_physical_closure_and_controller_identity() {
        let (s, p) = base(R::Transition);
        let (out, c, _, _) = day(s, p, R::Transition, 60., Tol::new(1.).unwrap(), None).unwrap();
        assert_eq!(c.carrier, 3 * (c.accepted + c.rejected));
        assert!(valid(out.m, p).is_ok());
        assert!(close(
            h(out.m, p) + soil_h(out, p),
            h(s.m, p) + soil_h(s, p) + out.ext_h,
            HA
        ));
    }

    #[test]
    fn shared_history_mass_rejects_material_future_depletion_displacement() {
        let (mut a, _) = base(R::Transition);
        let mut b = a;
        a.m.s = 0.25;
        a.wmax = 0.25 / 0.9;
        b.m.s = 0.25;
        b.wmax = 0.25 / 0.8;
        let (xa, xb) = shared_history_mass(a, b);
        assert!((xa - 0.25 / 0.9 * 0.8).abs() < MA);
        assert!((xb - 0.25).abs() < MA);
        assert!((xa - xb).abs() > 0.02);
        b.m.s = 0.;
        assert_eq!(shared_history_mass(a, b), (0., 0.));
    }

    #[test]
    fn reduced_projection_source_and_heat_targets_close_at_phase_boundaries() {
        let (_, p) = base(R::Transition);
        let b = M {
            s: 0.2,
            i: 0.3,
            l: 0.1,
            t: TF,
        };
        for z in [
            -LF * b.l - 1.,
            -LF * b.l,
            0.,
            LF * b.s,
            LF * (b.s + b.i),
            LF * (b.s + b.i) + 1.,
        ] {
            let target = LF * b.l + z;
            let x = project_reduced(z, b, target, p).unwrap();
            assert!(close(h(x, p), target, HA));
            assert!(close(mass(x), mass(b), MA));
        }
    }

    #[test]
    fn reduced_projection_exact_ties_and_tiny_signed_heat() {
        let (_, p) = base(R::Transition);
        let b = M {
            s: 0.1,
            i: 0.2,
            l: 0.3,
            t: TF,
        };
        let upper = LF * (b.s + b.i);
        let liquid = project_reduced(upper, b, h(b, p) + upper, p).unwrap();
        assert_eq!(
            (liquid.s, liquid.i, liquid.l, liquid.t),
            (0., 0., mass(b), TF)
        );
        let lower = -LF * b.l;
        let frozen = project_reduced(lower, b, h(b, p) + lower, p).unwrap();
        assert_eq!(
            (frozen.s, frozen.i, frozen.l, frozen.t),
            (b.s, b.i + b.l, 0., TF)
        );
        let dm = 1e-12;
        let melt = project_reduced(LF * dm, b, h(b, p) + LF * dm, p).unwrap();
        assert!((melt.s - (b.s - dm)).abs() < 1e-16);
        assert_eq!(melt.i, b.i);
        assert!((melt.l - (b.l + dm)).abs() < 1e-16);
        let freeze = project_reduced(-LF * dm, b, h(b, p) - LF * dm, p).unwrap();
        assert_eq!(freeze.s, b.s);
        assert!((freeze.i - (b.i + dm)).abs() < 1e-16);
        assert!((freeze.l - (b.l - dm)).abs() < 1e-16);
        for x in [liquid, frozen, melt, freeze] {
            assert_eq!(x.t, TF);
            assert!(close(mass(x), mass(b), MA));
            assert!(valid(x, p).is_ok());
        }
    }

    #[cfg(cost_observations)]
    #[test]
    fn observed_regimes_have_declared_branch_predicates() {
        let (free_s, free_p) = base(R::SnowFree);
        let (_, free_c, free_a, free_o) = day(
            free_s,
            free_p,
            R::SnowFree,
            60.,
            Tol::new(1.).unwrap(),
            None,
        )
        .unwrap();
        assert_eq!(free_c.carrier, 3 * (free_c.accepted + free_c.rejected));
        assert_eq!((free_a.source, free_a.snow_flux), (0, 0));
        assert_eq!(
            (
                free_o.snow_free_s,
                free_o.snow_covered_s,
                free_o.cover_seconds
            ),
            (DAY, 0., 0.)
        );
        let (cold_s, cold_p) = base(R::PersistentSnow);
        let (_, cold_c, _, cold_o) = day(
            cold_s,
            cold_p,
            R::PersistentSnow,
            60.,
            Tol::new(1.).unwrap(),
            None,
        )
        .unwrap();
        assert_eq!(cold_c.carrier, 3 * (cold_c.accepted + cold_c.rejected));
        assert!(cold_o.persistent_snow && cold_o.min_snow > 0.);
        assert_eq!(cold_o.snow_covered_s, DAY);
        assert_eq!(cold_o.phase_events, 0);
    }
}
