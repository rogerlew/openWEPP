//! EXP-005 physical admission of one already-solved elementary Radau support.
//!
//! This module intentionally consumes the actual elementary stages.  It never
//! calls the historical fixed-support solver/filter: all quadrature, dense
//! checks, gross reconstruction, and closure evidence below belong to this
//! attempted support.
use crate::{
    adaptive_dense::RootEnclosure,
    adaptive_gross::{
        analyse_litter_gross, LitterGrossAnalysis, LitterGrossInput, LitterGrossWork,
    },
    adaptive_soil::{analyse_soil_gross, SoilGrossAnalysis, SoilGrossInput, SoilGrossWork},
    adaptive_solver::{ElementaryOutput, ElementaryWork},
    interval::{Poly, I},
    GeometryInput, N_PHYSICAL,
};
use native_ground_radau_proof::{Receipt, StageOutput, NAMES};
#[cfg(test)]
use std::cell::Cell;
#[cfg(test)]
thread_local! { static CONTROLLED_GROSS_UNCERTAINTY: Cell<bool> = const { Cell::new(false) }; }

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum AdmissionFailure {
    NonFinite { operand: &'static str },
    Unresolved,
    FinePhaseMismatch,
    HardDomain,
    HardClosure,
    Helper(crate::SupportError),
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct AdmissionWork {
    pub(crate) elementary: ElementaryWork,
    pub(crate) litter: LitterGrossWork,
    pub(crate) soil: SoilGrossWork,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct PhaseDiagnostics {
    pub(crate) scalar_residuals: [f64; 8],
    pub(crate) enclosure_residuals: [I; 8],
    pub(crate) closed: [bool; 8],
    pub(crate) scalar_closed: [bool; 8],
    pub(crate) interval_closed: [bool; 8],
}
impl Default for PhaseDiagnostics {
    fn default() -> Self {
        Self {
            scalar_residuals: [0.; 8],
            enclosure_residuals: [I::p(0.); 8],
            closed: [false; 8],
            scalar_closed: [false; 8],
            interval_closed: [false; 8],
        }
    }
}
#[derive(Clone, Debug)]
pub(crate) struct AdmittedElementary {
    pub(crate) initial_y: [f64; N_PHYSICAL],
    pub(crate) initial_stage: StageOutput,
    #[allow(dead_code)] // Retained for independent stage/closure diagnostic custody.
    pub(crate) stage_z: [[f64; N_PHYSICAL]; 2],
    pub(crate) stages: [StageOutput; 2],
    pub(crate) endpoint_y: [f64; N_PHYSICAL],
    pub(crate) receipt_integrals: [f64; 22],
    pub(crate) gross_melt: [f64; 4],
    pub(crate) gross_freeze: [f64; 4],
    pub(crate) gross_enclosures: [(I, I); 4],
    #[allow(dead_code)] // Retained with the admission evidence for diagnostic reconstruction.
    pub(crate) closure: [f64; N_PHYSICAL],
    pub(crate) roots: Vec<RootEnclosure>,
    pub(crate) work: AdmissionWork,
    pub(crate) phase: PhaseDiagnostics,
}
#[derive(Clone, Debug)]
pub(crate) struct RejectedElementary {
    pub(crate) failure: AdmissionFailure,
    #[allow(dead_code)] // Rejected-stage provenance is retained for diagnostic custody.
    pub(crate) initial_y: [f64; N_PHYSICAL],
    #[allow(dead_code)] // Rejected-stage provenance is retained for diagnostic custody.
    pub(crate) initial_stage: StageOutput,
    pub(crate) stages: [StageOutput; 2],
    #[allow(dead_code)] // Required to reconstruct rejected receipt evidence.
    pub(crate) receipt_integrals: [f64; 22],
    #[allow(dead_code)] // Required to reconstruct rejected closure evidence.
    pub(crate) closure: [f64; N_PHYSICAL],
    pub(crate) roots: Vec<RootEnclosure>,
    pub(crate) work: AdmissionWork,
    pub(crate) phase: PhaseDiagnostics,
}
pub(crate) type AdmissionResult = Result<AdmittedElementary, RejectedElementary>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PhaseRole {
    Coarse,
    Fine,
}
/// Interval phase residual with an uncancelled lower bound on operand norm.
/// `incoming`/`outgoing` stay separate so a cancellation cannot shrink the
/// closure denominator.
fn phase_closed_interval(
    end: f64,
    start: f64,
    melt: I,
    freeze: I,
    incoming: f64,
    outgoing: f64,
) -> Option<bool> {
    if !end.is_finite()
        || !start.is_finite()
        || !incoming.is_finite()
        || !outgoing.is_finite()
        || !melt.valid()
        || !freeze.valid()
        || melt.lo < 0.
        || freeze.lo < 0.
    {
        return None;
    }
    let residual = I::p(end)
        .sub(I::p(start))
        .sub(melt)
        .add(freeze)
        .sub(I::p(incoming))
        .add(I::p(outgoing));
    if !residual.valid() {
        return None;
    }
    let min_abs = |x: I| {
        if x.lo <= 0. && x.hi >= 0. {
            0.
        } else {
            x.lo.abs().min(x.hi.abs())
        }
    };
    let down_add = |a: f64, b: f64| (a + b).next_down().max(0.);
    let mut norm = 0.;
    for x in [
        end.abs(),
        start.abs(),
        min_abs(melt),
        min_abs(freeze),
        incoming.abs(),
        outgoing.abs(),
    ] {
        norm = down_add(norm, x);
    }
    if !norm.is_finite() {
        return None;
    }
    let limit = down_add(1e-9, (1e-8 * norm).next_down());
    Some(residual.lo >= -limit && residual.hi <= limit)
}
fn phase_role(role: PhaseRole, args: (f64, f64, I, I, f64, f64)) -> Result<(), AdmissionFailure> {
    match phase_closed_interval(args.0, args.1, args.2, args.3, args.4, args.5) {
        None => Err(AdmissionFailure::HardDomain),
        Some(true) => Ok(()),
        Some(false) if role == PhaseRole::Fine => Err(AdmissionFailure::FinePhaseMismatch),
        Some(false) => Ok(()), // coarse discrepancy is retained diagnostic only
    }
}

fn receipts(h: f64, stage: &[StageOutput; 2]) -> Option<[f64; 22]> {
    if !h.is_finite()
        || h <= 0.
        || stage[0].receipt_names != NAMES
        || stage[1].receipt_names != NAMES
    {
        return None;
    }
    let out =
        std::array::from_fn(|i| h * (0.75 * stage[0].receipts[i] + 0.25 * stage[1].receipts[i]));
    out.iter().all(|x| x.is_finite()).then_some(out)
}
fn close(terms: &[f64], mass: bool) -> Option<f64> {
    let sum: f64 = terms.iter().sum();
    let absolute: f64 = terms.iter().map(|x| x.abs()).sum();
    (sum.is_finite()
        && absolute.is_finite()
        && sum.abs() <= (if mass { 1e-9 } else { 1e-6 }) + 1e-8 * absolute)
        .then_some(sum)
}
fn midpoint(x: I) -> Option<f64> {
    (x.valid() && x.lo >= 0. && x.hi >= x.lo).then_some(x.lo + (x.hi - x.lo) * 0.5)
}
#[cfg(test)]
fn controlled_uncertainty(gross: &mut [(I, I); 4]) -> bool {
    if !CONTROLLED_GROSS_UNCERTAINTY.with(Cell::get) {
        return false;
    }
    for (melt, _) in gross.iter_mut() {
        let Some(mid) = midpoint(*melt) else { continue };
        if mid <= 0. || !mid.is_finite() {
            continue;
        }
        let widened = I {
            lo: 0.,
            hi: 2. * mid,
        };
        if widened.valid()
            && widened.lo <= melt.lo
            && widened.hi >= melt.hi
            && midpoint(widened) == Some(mid)
        {
            *melt = widened;
            return true;
        }
    }
    false
}
/// Classify a complete outward dense-domain margin.  Non-finite source
/// coefficients are a hard physical-domain failure; a finite enclosure that
/// cannot prove its sign is an unresolved certificate, not a negative state.
fn dense_margin(margin: Poly) -> Result<(), AdmissionFailure> {
    match margin.adaptive_range_typed() {
        crate::interval::AdaptiveRange::Range(range) if range.lo >= 0. => Ok(()),
        crate::interval::AdaptiveRange::Range(range) if range.negative => {
            Err(AdmissionFailure::HardDomain)
        }
        crate::interval::AdaptiveRange::Range(_) => Err(AdmissionFailure::Unresolved),
        crate::interval::AdaptiveRange::NonFinite => Err(AdmissionFailure::NonFinite {
            operand: "dense_margin_range",
        }),
    }
}
/// The complete soil enthalpy hull has the same fail-closed distinction as a
/// margin: invalid source coefficients are physical-domain failures, while a
/// finite outward polynomial whose extrema cannot be certified is unresolved.
fn dense_range(poly: Poly) -> Result<crate::interval::Range, AdmissionFailure> {
    if poly.c.iter().any(|coefficient| !coefficient.valid()) {
        return Err(AdmissionFailure::NonFinite {
            operand: "soil_dense_range",
        });
    }
    match poly.adaptive_range_typed() {
        crate::interval::AdaptiveRange::Range(range) => Ok(range),
        crate::interval::AdaptiveRange::NonFinite => Err(AdmissionFailure::NonFinite {
            operand: "soil_dense_range",
        }),
    }
}
/// Independently reconstruct complete-system conservation from original
/// owner/source operands.  In particular, this never starts from an already
/// cancelled owner residual: every store, directional external receipt, and
/// signed interface debit/credit remains a separate closure operand.
fn whole_system_closure(
    geometry: &GeometryInput,
    initial_y: [f64; N_PHYSICAL],
    endpoint_y: [f64; N_PHYSICAL],
    receipt_integrals: &[f64; 22],
) -> Option<(f64, f64)> {
    let li = Receipt::LiquidIn.index();
    let lo = Receipt::LiquidOut.index();
    let ii = Receipt::IceIn.index();
    let io = Receipt::IceOut.index();
    let qsw = Receipt::Shortwave.index();
    let qlw = Receipt::Longwave.index();
    let sens = Receipt::Sensible.index();
    let lei = Receipt::LiquidEnergyIn.index();
    let leo = Receipt::LiquidEnergyOut.index();
    let iei = Receipt::IceEnergyIn.index();
    let ieo = Receipt::IceEnergyOut.index();
    // Owner and interface checks are deliberately retained in addition to the
    // uncancelled whole-system reconstruction below.
    let mass = close(
        &[
            endpoint_y[0],
            -initial_y[0],
            geometry.soil_total_water_kg_m2[0],
            -geometry.soil_total_water_kg_m2[0],
            geometry.soil_total_water_kg_m2[1],
            -geometry.soil_total_water_kg_m2[1],
            geometry.soil_total_water_kg_m2[2],
            -geometry.soil_total_water_kg_m2[2],
            -receipt_integrals[li],
            -receipt_integrals[ii],
            receipt_integrals[lo],
            receipt_integrals[io],
        ],
        true,
    )?;
    let energy = close(
        &[
            endpoint_y[1],
            -initial_y[1],
            endpoint_y[2],
            -initial_y[2],
            endpoint_y[3],
            -initial_y[3],
            endpoint_y[4],
            -initial_y[4],
            -receipt_integrals[qsw],
            -receipt_integrals[qlw],
            receipt_integrals[sens],
            -receipt_integrals[lei],
            -receipt_integrals[iei],
            receipt_integrals[leo],
            receipt_integrals[ieo],
            receipt_integrals[Receipt::TopLitterDebit.index()],
            receipt_integrals[Receipt::TopSoilCredit.index()],
            receipt_integrals[Receipt::InternalDebit0.index()],
            receipt_integrals[Receipt::InternalCredit0.index()],
            receipt_integrals[Receipt::InternalDebit1.index()],
            receipt_integrals[Receipt::InternalCredit1.index()],
        ],
        false,
    )?;
    Some((mass, energy))
}
fn soil_sr(geometry: &GeometryInput, layer: usize, water: I) -> Option<I> {
    let m = geometry.soil_total_water_kg_m2[layer];
    let dz = geometry.soil_layer_depths_m[layer];
    let phi = geometry.soil_porosity;
    let pore = water
        .div(I::p(1000.))
        .add(I::p(m).sub(water).div(I::p(917.)));
    let sr = pore.div(I::p(dz)).div(I::p(phi));
    sr.valid().then_some(sr)
}
fn stage_domain(
    g: &GeometryInput,
    stage: &StageOutput,
    li: usize,
    lo: usize,
    ii: usize,
    io: usize,
) -> Result<(), AdmissionFailure> {
    if [li, lo, ii, io]
        .into_iter()
        .any(|r| !stage.receipts[r].is_finite() || stage.receipts[r] < 0.)
    {
        return Err(AdmissionFailure::HardDomain);
    }
    let l = stage.projected.litter;
    if !l.temperature_k.is_finite()
        || !(250. ..=320.).contains(&l.temperature_k)
        || !l.liquid_kg_m2.is_finite()
        || !l.ice_kg_m2.is_finite()
        || l.liquid_kg_m2 < 0.
        || l.ice_kg_m2 < 0.
        || close(&[l.liquid_kg_m2, l.ice_kg_m2, -stage.y[0]], true).is_none()
        || (l.liquid_kg_m2 == 0. && stage.receipts[lo] != 0.)
        || (l.ice_kg_m2 == 0. && stage.receipts[io] != 0.)
    {
        return Err(AdmissionFailure::HardDomain);
    }
    if !stage.projected.soil.iter().enumerate().all(|(i, s)| {
        s.temperature_k.is_finite()
            && (250. ..=320.).contains(&s.temperature_k)
            && s.liquid_kg_m2.is_finite()
            && s.ice_kg_m2.is_finite()
            && s.liquid_kg_m2 >= 0.
            && s.ice_kg_m2 >= 0.
            && close(
                &[s.liquid_kg_m2, s.ice_kg_m2, -g.soil_total_water_kg_m2[i]],
                true,
            )
            .is_some()
            && soil_sr(g, i, I::p(s.liquid_kg_m2)).is_some_and(|sr| sr.lo >= 0. && sr.hi <= 1.)
    }) {
        return Err(AdmissionFailure::HardDomain);
    }
    Ok(())
}
#[track_caller]
fn rejected(
    failure: AdmissionFailure,
    output: &ElementaryOutput,
    receipts: [f64; 22],
    closure: [f64; N_PHYSICAL],
    roots: Vec<RootEnclosure>,
    soil: SoilGrossWork,
) -> RejectedElementary {
    #[cfg(feature = "profile")]
    eprintln!(
        "admission_rejection_site {} cause={:?}",
        std::panic::Location::caller(),
        failure
    );
    RejectedElementary {
        failure,
        initial_y: output.initial_y,
        initial_stage: output.initial_stage.clone(),
        stages: output.stage_outputs.clone(),
        receipt_integrals: receipts,
        closure,
        roots,
        work: AdmissionWork {
            elementary: output.work,
            litter: LitterGrossWork::default(),
            soil,
        },
        phase: PhaseDiagnostics::default(),
    }
}
#[track_caller]
fn rejected_after_litter(
    failure: AdmissionFailure,
    output: &ElementaryOutput,
    receipts: [f64; 22],
    closure: [f64; N_PHYSICAL],
    roots: Vec<RootEnclosure>,
    litter: LitterGrossWork,
    soil: SoilGrossWork,
) -> RejectedElementary {
    let mut result = rejected(failure, output, receipts, closure, roots, soil);
    result.work.litter = litter;
    result
}
#[allow(clippy::too_many_arguments)] // Explicit physical receipt/work operands preserve rejection provenance.
#[track_caller]
fn rejected_after_phase(
    failure: AdmissionFailure,
    output: &ElementaryOutput,
    receipts: [f64; 22],
    closure: [f64; N_PHYSICAL],
    roots: Vec<RootEnclosure>,
    litter: LitterGrossWork,
    soil: SoilGrossWork,
    phase: PhaseDiagnostics,
) -> RejectedElementary {
    let mut result = rejected_after_litter(failure, output, receipts, closure, roots, litter, soil);
    result.phase = phase;
    result
}

/// Certify dense state/domain, independently close conserved receipts, then
/// reconstruct gross phase variation on the actual support.  A caller may use
/// every rejected payload for retry/work accounting; nothing here is committed.
#[allow(clippy::result_large_err)] // Rejections deliberately retain full transactional evidence without hot-path boxing.
pub(crate) fn admit_elementary(
    geometry: &GeometryInput,
    h_s: f64,
    output: &ElementaryOutput,
    phase_role_for_support: PhaseRole,
) -> AdmissionResult {
    if !output.matches_input(geometry, h_s) {
        return Err(rejected(
            AdmissionFailure::HardDomain,
            output,
            [0.; 22],
            [0.; N_PHYSICAL],
            Vec::new(),
            SoilGrossWork::default(),
        ));
    }
    let stages = &output.stage_outputs;
    let Some(receipt_integrals) = receipts(h_s, stages) else {
        return Err(rejected(
            AdmissionFailure::HardDomain,
            output,
            [0.; 22],
            [0.; 5],
            Vec::new(),
            SoilGrossWork::default(),
        ));
    };
    let nodes = |i| [output.initial_y[i], stages[0].y[i], stages[1].y[i]];
    let mut closure = [0.; N_PHYSICAL];
    let li = Receipt::LiquidIn.index();
    let lo = Receipt::LiquidOut.index();
    let ii = Receipt::IceIn.index();
    let io = Receipt::IceOut.index();
    let qsw = Receipt::Shortwave.index();
    let qlw = Receipt::Longwave.index();
    let sens = Receipt::Sensible.index();
    let top_litter = Receipt::TopLitterDebit.index();
    let lei = Receipt::LiquidEnergyIn.index();
    let leo = Receipt::LiquidEnergyOut.index();
    let iei = Receipt::IceEnergyIn.index();
    let ieo = Receipt::IceEnergyOut.index();
    let mass_terms = [
        stages[1].y[0],
        -output.initial_y[0],
        -receipt_integrals[li],
        -receipt_integrals[ii],
        receipt_integrals[lo],
        receipt_integrals[io],
    ];
    let litter_terms = [
        stages[1].y[1],
        -output.initial_y[1],
        -receipt_integrals[qsw],
        -receipt_integrals[qlw],
        receipt_integrals[sens],
        receipt_integrals[top_litter],
        -receipt_integrals[lei],
        -receipt_integrals[iei],
        receipt_integrals[leo],
        receipt_integrals[ieo],
    ];
    let Some(c0) = close(&mass_terms, true) else {
        return Err(rejected(
            AdmissionFailure::HardClosure,
            output,
            receipt_integrals,
            closure,
            Vec::new(),
            SoilGrossWork::default(),
        ));
    };
    closure[0] = c0;
    let Some(c1) = close(&litter_terms, false) else {
        return Err(rejected(
            AdmissionFailure::HardClosure,
            output,
            receipt_integrals,
            closure,
            Vec::new(),
            SoilGrossWork::default(),
        ));
    };
    closure[1] = c1;
    for layer in 0..3 {
        let incoming = if layer == 0 {
            receipt_integrals[Receipt::TopSoilCredit.index()]
        } else {
            receipt_integrals
                [[Receipt::InternalCredit0, Receipt::InternalCredit1][layer - 1].index()]
        };
        let outgoing = if layer < 2 {
            receipt_integrals[[Receipt::InternalDebit0, Receipt::InternalDebit1][layer].index()]
        } else {
            0.
        };
        let terms = [
            stages[1].y[layer + 2],
            -output.initial_y[layer + 2],
            incoming,
            outgoing,
        ];
        let Some(c) = close(&terms, false) else {
            return Err(rejected(
                AdmissionFailure::HardClosure,
                output,
                receipt_integrals,
                closure,
                Vec::new(),
                SoilGrossWork::default(),
            ));
        };
        closure[layer + 2] = c;
    }
    // Interface receipts have independently retained debit/credit identities.
    if close(
        &[
            receipt_integrals[top_litter],
            receipt_integrals[Receipt::TopSoilCredit.index()],
        ],
        false,
    )
    .is_none()
        || close(
            &[
                receipt_integrals[Receipt::InternalDebit0.index()],
                receipt_integrals[Receipt::InternalCredit0.index()],
            ],
            false,
        )
        .is_none()
        || close(
            &[
                receipt_integrals[Receipt::InternalDebit1.index()],
                receipt_integrals[Receipt::InternalCredit1.index()],
            ],
            false,
        )
        .is_none()
    {
        return Err(rejected(
            AdmissionFailure::HardClosure,
            output,
            receipt_integrals,
            closure,
            Vec::new(),
            SoilGrossWork::default(),
        ));
    }
    if whole_system_closure(geometry, output.initial_y, stages[1].y, &receipt_integrals).is_none() {
        return Err(rejected(
            AdmissionFailure::HardClosure,
            output,
            receipt_integrals,
            closure,
            Vec::new(),
            SoilGrossWork::default(),
        ));
    }
    let cap = 1000. * 0.12 * geometry.litter_depth_m;
    let cd = crate::caloric::litter_cd(geometry);
    let mass_poly = Poly::adaptive_nodes(nodes(0));
    let h_poly = Poly::adaptive_nodes(nodes(1));
    let lower = Poly::constant(cd * (250. - crate::caloric::TF))
        .add(mass_poly.scale(crate::caloric::CI * (250. - crate::caloric::TF)));
    let upper = Poly::constant(cd * (320. - crate::caloric::TF)).add(
        mass_poly.scale(crate::caloric::LF + crate::caloric::CW * (320. - crate::caloric::TF)),
    );
    let margins = [
        mass_poly,
        Poly::constant(cap).sub(mass_poly),
        h_poly.sub(lower),
        upper.sub(h_poly),
    ];
    if !cap.is_finite() {
        return Err(rejected(
            AdmissionFailure::HardDomain,
            output,
            receipt_integrals,
            closure,
            Vec::new(),
            SoilGrossWork::default(),
        ));
    }
    for margin in margins {
        if let Err(failure) = dense_margin(margin) {
            return Err(rejected(
                failure,
                output,
                receipt_integrals,
                closure,
                Vec::new(),
                SoilGrossWork::default(),
            ));
        }
    }
    // Positive Radau weights preserve directional receipt ownership.  Actual
    // stage receipt rates, not a differentiated dense receipt polynomial, are
    // the donor evidence.
    for stage in std::iter::once(&output.initial_stage).chain(stages.iter()) {
        if stage_domain(geometry, stage, li, lo, ii, io).is_err() {
            return Err(rejected(
                AdmissionFailure::HardDomain,
                output,
                receipt_integrals,
                closure,
                Vec::new(),
                SoilGrossWork::default(),
            ));
        }
    }
    let mut roots = Vec::new();
    let liquid_rate = [
        stages[0].receipts[li] - stages[0].receipts[lo],
        stages[1].receipts[li] - stages[1].receipts[lo],
    ];
    let mut litter_work = LitterGrossWork::default();
    let litter = analyse_litter_gross(
        LitterGrossInput {
            mass_nodes_kg_m2: nodes(0),
            enthalpy_nodes_j_m2: nodes(1),
            duration_s: h_s,
            liquid_vapor_stage_rates_kg_m2_s: liquid_rate,
            latent_heat_j_kg: crate::caloric::LF,
            canonical_w_start_kg_m2: output.initial_stage.projected.litter.liquid_kg_m2,
        },
        &mut litter_work,
    );
    let (lm, lf) = match litter {
        Ok(LitterGrossAnalysis::Gross {
            melt_kg_m2,
            freeze_kg_m2,
            roots: r,
        }) => {
            roots.extend(r);
            (melt_kg_m2, freeze_kg_m2)
        }
        Err(error) => {
            return Err(rejected_after_litter(
                AdmissionFailure::Helper(error),
                output,
                receipt_integrals,
                closure,
                roots,
                litter_work,
                SoilGrossWork::default(),
            ))
        }
        Ok(LitterGrossAnalysis::Uncertain { roots: r }) => {
            roots.extend(r);
            return Err(rejected_after_litter(
                AdmissionFailure::Unresolved,
                output,
                receipt_integrals,
                closure,
                roots,
                litter_work,
                SoilGrossWork::default(),
            ));
        }
    };
    let mut soil_work = SoilGrossWork::default();
    let mut gross = [(lm, lf); 4];
    for layer in 0..3 {
        let range = match dense_range(Poly::adaptive_nodes(nodes(layer + 2))) {
            Ok(range) => range,
            Err(failure) => {
                return Err(rejected_after_litter(
                    failure,
                    output,
                    receipt_integrals,
                    closure,
                    roots,
                    litter_work,
                    soil_work,
                ))
            }
        };
        // The monotone canonical inverse validates the complete dense H hull,
        // including its pore/thermal forward-law domain, not just three nodes.
        let mut water_bounds = [I::p(0.); 2];
        for (index, h) in [range.lo, range.hi].into_iter().enumerate() {
            soil_work.inverse_calls += 1;
            match crate::caloric::inverse_counted(
                geometry,
                layer,
                h,
                &mut soil_work.inverse_iterations,
            ) {
                Ok(t)
                    if (250. ..=320.).contains(&t.temperature_lo_k)
                        && (250. ..=320.).contains(&t.temperature_hi_k) =>
                {
                    soil_work.scalar_probes = soil_work.scalar_probes.saturating_add(1);
                    let lo = crate::caloric::fields(geometry, layer, t.temperature_lo_k);
                    soil_work.scalar_probes = soil_work.scalar_probes.saturating_add(1);
                    let hi = crate::caloric::fields(geometry, layer, t.temperature_hi_k);
                    match (lo, hi) {
                        (Ok((_, _, _)), Ok((_, _, _)))
                            if geometry.soil_total_water_kg_m2[layer] == 0. =>
                        {
                            water_bounds[index] = I::p(0.)
                        }
                        (Ok((_, a, _)), Ok((_, b, _))) if a.is_finite() && b.is_finite() => {
                            water_bounds[index] = I {
                                lo: a.min(b).next_down(),
                                hi: a.max(b).next_up(),
                            }
                        }
                        (Err(error), _) | (_, Err(error)) => {
                            return Err(rejected_after_litter(
                                AdmissionFailure::Helper(error),
                                output,
                                receipt_integrals,
                                closure,
                                roots,
                                litter_work,
                                soil_work,
                            ))
                        }
                        _ => {
                            return Err(rejected_after_litter(
                                AdmissionFailure::HardDomain,
                                output,
                                receipt_integrals,
                                closure,
                                roots,
                                litter_work,
                                soil_work,
                            ))
                        }
                    }
                }
                Err(error) => {
                    return Err(rejected_after_litter(
                        AdmissionFailure::Helper(error),
                        output,
                        receipt_integrals,
                        closure,
                        roots,
                        litter_work,
                        soil_work,
                    ))
                }
                Ok(_) => {
                    return Err(rejected_after_litter(
                        AdmissionFailure::HardDomain,
                        output,
                        receipt_integrals,
                        closure,
                        roots,
                        litter_work,
                        soil_work,
                    ))
                }
            }
        }
        let water = I {
            lo: water_bounds[0].lo.min(water_bounds[1].lo),
            hi: water_bounds[0].hi.max(water_bounds[1].hi),
        };
        match soil_sr(geometry, layer, water) {
            Some(sr) if sr.lo >= 0. && sr.hi <= 1. => {}
            _ => {
                return Err(rejected_after_litter(
                    AdmissionFailure::HardDomain,
                    output,
                    receipt_integrals,
                    closure,
                    roots,
                    litter_work,
                    soil_work,
                ))
            }
        }
        match analyse_soil_gross(
            SoilGrossInput {
                geometry: geometry.clone(),
                layer,
                enthalpy_nodes_j_m2: nodes(layer + 2),
                duration_s: h_s,
            },
            &mut soil_work,
        ) {
            Ok(SoilGrossAnalysis::Gross {
                melt_kg_m2,
                freeze_kg_m2,
                roots: r,
                ..
            }) => {
                roots.extend(r);
                gross[layer + 1] = (melt_kg_m2, freeze_kg_m2);
            }
            Err(error) => {
                return Err(rejected_after_litter(
                    AdmissionFailure::Helper(error),
                    output,
                    receipt_integrals,
                    closure,
                    roots,
                    litter_work,
                    soil_work,
                ))
            }
            Ok(SoilGrossAnalysis::Uncertain { roots: r, .. }) => {
                #[cfg(feature = "profile")]
                eprintln!(
                    "soil_gross_unresolved layer={layer} nodes={:?}",
                    nodes(layer + 2)
                );
                roots.extend(r);
                return Err(rejected_after_litter(
                    AdmissionFailure::Unresolved,
                    output,
                    receipt_integrals,
                    closure,
                    roots,
                    litter_work,
                    soil_work,
                ));
            }
        }
    }
    let mut melt = [0.; 4];
    let mut freeze = [0.; 4];
    #[cfg(test)]
    let controlled_uncertainty_applied = controlled_uncertainty(&mut gross);
    for i in 0..4 {
        let (Some(m), Some(f)) = (midpoint(gross[i].0), midpoint(gross[i].1)) else {
            return Err(rejected_after_litter(
                AdmissionFailure::Unresolved,
                output,
                receipt_integrals,
                closure,
                roots,
                litter_work,
                soil_work,
            ));
        };
        melt[i] = m;
        freeze[i] = f;
    }
    // Fine only: interval certificate first, then actual published midpoint
    // operands.  Directional vapor remains uncancelled in both predicates.
    let mut phase = PhaseDiagnostics::default();
    let mut fine_phase_mismatch = false;
    for owner in 0..4 {
        let (w0, i0, w1, i1, lin, lout, iin, iout) = if owner == 0 {
            (
                output.initial_stage.projected.litter.liquid_kg_m2,
                output.initial_stage.projected.litter.ice_kg_m2,
                stages[1].projected.litter.liquid_kg_m2,
                stages[1].projected.litter.ice_kg_m2,
                receipt_integrals[li],
                receipt_integrals[lo],
                receipt_integrals[ii],
                receipt_integrals[io],
            )
        } else {
            let a = output.initial_stage.projected.soil[owner - 1];
            let b = stages[1].projected.soil[owner - 1];
            (
                a.liquid_kg_m2,
                a.ice_kg_m2,
                b.liquid_kg_m2,
                b.ice_kg_m2,
                0.,
                0.,
                0.,
                0.,
            )
        };
        let liquid_phase = phase_role(
            phase_role_for_support,
            (w1, w0, gross[owner].0, gross[owner].1, lin, lout),
        );
        let ice_phase = phase_role(
            phase_role_for_support,
            (i1, i0, gross[owner].1, gross[owner].0, iin, iout),
        );
        let k = 2 * owner;
        phase.enclosure_residuals[k] = I::p(w1)
            .sub(I::p(w0))
            .sub(gross[owner].0)
            .add(gross[owner].1)
            .sub(I::p(lin))
            .add(I::p(lout));
        phase.enclosure_residuals[k + 1] = I::p(i1)
            .sub(I::p(i0))
            .sub(gross[owner].1)
            .add(gross[owner].0)
            .sub(I::p(iin))
            .add(I::p(iout));
        phase.scalar_residuals[k] = w1 - w0 - melt[owner] + freeze[owner] - lin + lout;
        phase.scalar_residuals[k + 1] = i1 - i0 + melt[owner] - freeze[owner] - iin + iout;
        let liquid_scalar = close(&[w1, -w0, -melt[owner], freeze[owner], -lin, lout], true);
        let ice_scalar = close(&[i1, -i0, melt[owner], -freeze[owner], -iin, iout], true);
        phase.interval_closed[k] = matches!(
            phase_closed_interval(w1, w0, gross[owner].0, gross[owner].1, lin, lout),
            Some(true)
        );
        phase.scalar_closed[k] = liquid_scalar.is_some();
        phase.closed[k] = phase.interval_closed[k] && phase.scalar_closed[k];
        phase.interval_closed[k + 1] = matches!(
            phase_closed_interval(i1, i0, gross[owner].1, gross[owner].0, iin, iout),
            Some(true)
        );
        phase.scalar_closed[k + 1] = ice_scalar.is_some();
        phase.closed[k + 1] = phase.interval_closed[k + 1] && phase.scalar_closed[k + 1];
        if matches!(liquid_phase, Err(AdmissionFailure::HardDomain))
            || matches!(ice_phase, Err(AdmissionFailure::HardDomain))
        {
            return Err(rejected_after_litter(
                AdmissionFailure::HardDomain,
                output,
                receipt_integrals,
                closure,
                roots,
                litter_work,
                soil_work,
            ));
        }
        fine_phase_mismatch |= phase_role_for_support == PhaseRole::Fine
            && (matches!(liquid_phase, Err(AdmissionFailure::FinePhaseMismatch))
                || matches!(ice_phase, Err(AdmissionFailure::FinePhaseMismatch))
                || liquid_scalar.is_none()
                || ice_scalar.is_none());
    }
    #[cfg(test)]
    if CONTROLLED_GROSS_UNCERTAINTY.with(Cell::get) && !controlled_uncertainty_applied {
        return Err(rejected_after_phase(
            AdmissionFailure::Unresolved,
            output,
            receipt_integrals,
            closure,
            roots,
            litter_work,
            soil_work,
            phase,
        ));
    }
    if fine_phase_mismatch {
        return Err(rejected_after_phase(
            AdmissionFailure::FinePhaseMismatch,
            output,
            receipt_integrals,
            closure,
            roots,
            litter_work,
            soil_work,
            phase,
        ));
    }
    Ok(AdmittedElementary {
        initial_y: output.initial_y,
        initial_stage: output.initial_stage.clone(),
        stage_z: output.stage_z,
        stages: output.stage_outputs.clone(),
        endpoint_y: stages[1].y,
        receipt_integrals,
        gross_melt: melt,
        gross_freeze: freeze,
        gross_enclosures: gross,
        closure,
        roots,
        work: AdmissionWork {
            elementary: output.work,
            litter: litter_work,
            soil: soil_work,
        },
        phase,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adaptive_solver::{solve_elementary, ElementaryCache, ElementaryInput};
    fn old_case(id: &str, h: f64) -> (GeometryInput, crate::ForcingInput, [f64; 5]) {
        let v: serde_json::Value = serde_json::from_str(include_str!(
            "../../../20261209-native-ground-radau-optimization-001/inputs/cases.json"
        ))
        .unwrap();
        let row = v["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["case_id"] == id)
            .unwrap();
        let mut f: crate::ForcingInput = serde_json::from_value(row["forcing"].clone()).unwrap();
        f.duration_s = h;
        (
            serde_json::from_value(row["geometry"].clone()).unwrap(),
            f,
            serde_json::from_value(row["z0"].clone()).unwrap(),
        )
    }
    fn actual(id: &str, h: f64) -> (GeometryInput, ElementaryOutput) {
        let (g, f, z0) = old_case(id, h);
        let mut cache = ElementaryCache::default();
        let out = solve_elementary(
            ElementaryInput {
                geometry: &g,
                forcing: &f,
                z0,
                h_s: h,
                geometry_identity: 91,
                forcing_identity: 92,
                regime_identity: 93,
                history: None,
            },
            &mut cache,
        )
        .unwrap();
        (g, out)
    }
    #[test]
    fn dense_margin_classifies_nonfinite_negative_and_unresolved_certificates() {
        assert_eq!(
            dense_margin(Poly {
                c: [I::p(-1.), I::p(0.), I::p(0.)]
            }),
            Err(AdmissionFailure::HardDomain)
        );
        assert_eq!(
            dense_margin(Poly {
                c: [I::bad(), I::p(0.), I::p(0.)]
            }),
            Err(AdmissionFailure::NonFinite {
                operand: "dense_margin_range"
            })
        );
        // A vertex denominator straddling zero cannot be located relative to
        // the support; it is an unresolved certificate, not a hard violation.
        assert_eq!(
            dense_margin(Poly {
                c: [I::p(1.), I::p(0.), I { lo: -1., hi: 1. }]
            }),
            Err(AdmissionFailure::Unresolved)
        );
    }
    #[test]
    fn dense_margin_accepts_positive_nearly_linear_adaptive_hull() {
        let margin = Poly {
            c: [I::p(1.), I { lo: 2., hi: 3. }, I { lo: -0.1, hi: 0.1 }],
        };
        assert!(margin.range().is_none());
        assert_eq!(dense_margin(margin), Ok(()));
    }
    #[test]
    fn soil_dense_range_separates_nonfinite_and_finite_hulls() {
        assert!(matches!(
            dense_range(Poly {
                c: [I::bad(), I::p(0.), I::p(0.)]
            }),
            Err(AdmissionFailure::NonFinite {
                operand: "soil_dense_range"
            })
        ));
        assert!(matches!(
            dense_range(Poly {
                c: [I::p(1.), I::p(0.), I { lo: -1., hi: 1. }]
            }),
            Ok(range) if range.lo<=0.&&range.hi>=2.
        ));
    }
    #[test]
    fn whole_system_reconstruction_rejects_poisoned_external_operand() {
        let (g, out) = actual("warm_1800", 10.);
        let receipts = receipts(10., &out.stage_outputs).unwrap();
        assert!(
            whole_system_closure(&g, out.initial_y, out.stage_outputs[1].y, &receipts).is_some()
        );
        let mut poisoned = receipts;
        poisoned[Receipt::Shortwave.index()] = f64::NAN;
        assert!(
            whole_system_closure(&g, out.initial_y, out.stage_outputs[1].y, &poisoned).is_none()
        );
    }
    #[test]
    fn scalar_midpoint_can_close_while_entire_gross_enclosure_fails() {
        let gross = I { lo: 0., hi: 2e-8 };
        // The published midpoint can close a 1e-8 state change, but the
        // outward enclosure also permits zero or 2e-8 and is not certified.
        assert!(close(&[1e-8, -gross.lo - (gross.hi - gross.lo) * 0.5], true).is_some());
        assert_eq!(
            phase_closed_interval(1e-8, 0., gross, I::p(0.), 0., 0.),
            Some(false)
        );
    }
    #[test]
    fn coarse_phase_discrepancy_is_diagnostic_fine_is_typed_failure() {
        let x = (1., 0., I::p(0.), I::p(0.), 0., 0.);
        assert_eq!(phase_role(PhaseRole::Coarse, x), Ok(()));
        assert_eq!(
            phase_role(PhaseRole::Fine, x),
            Err(AdmissionFailure::FinePhaseMismatch)
        );
    }
    #[test]
    fn real_warm_and_frozen_elementaries_are_physically_admitted() {
        for (id, h) in [("warm_1800", 10.), ("frozen_1800", 60.)] {
            let (g, out) = actual(id, h);
            let admitted = admit_elementary(&g, h, &out, PhaseRole::Fine)
                .unwrap_or_else(|e| panic!("{id} rejected: {e:?}"));
            assert!(admitted.closure.iter().all(|x| x.is_finite()));
            assert!(admitted.work.elementary.stage_evaluations > 0);
        }
    }
    #[test]
    fn actual_binding_mismatch_is_hard_before_admission() {
        let (mut g, out) = actual("warm_1800", 10.);
        g.soil_porosity = g.soil_porosity.next_up();
        assert!(matches!(
            admit_elementary(&g, 10., &out, PhaseRole::Fine),
            Err(RejectedElementary {
                failure: AdmissionFailure::HardDomain,
                ..
            })
        ));
        let (g, out) = actual("warm_1800", 10.);
        assert!(matches!(
            admit_elementary(&g, 10f64.next_up(), &out, PhaseRole::Fine),
            Err(RejectedElementary {
                failure: AdmissionFailure::HardDomain,
                ..
            })
        ));
    }
    #[test]
    fn real_litter_crossing_exposes_role_dependent_phase_diagnostics() {
        let (g, out) = actual("litter_phase_crossing", 1800.);
        let coarse = admit_elementary(&g, 1800., &out, PhaseRole::Coarse);
        let fine = admit_elementary(&g, 1800., &out, PhaseRole::Fine);
        let phase = match &coarse {
            Ok(x) => &x.phase,
            Err(e) => panic!("coarse crossing did not reach diagnostics: {e:?}"),
        };
        assert!(phase.enclosure_residuals.iter().all(|x| x.valid()));
        // The fine result may share a non-phase hard disposition, but it may
        // never admit a phase mismatch which coarse retained diagnostically.
        if phase.closed.iter().any(|closed| !closed) {
            let Err(rejected) = fine else {
                panic!("fine crossing admitted despite retained phase mismatch")
            };
            assert_eq!(rejected.failure, AdmissionFailure::FinePhaseMismatch);
            assert_eq!(rejected.phase.closed, phase.closed);
            assert!(rejected.phase.enclosure_residuals.iter().all(|x| x.valid()));
        }
    }
    #[test]
    fn controlled_gross_uncertainty_retains_payload_and_rejects_fine_interval_mismatch() {
        let (g, out) = actual("litter_phase_crossing", 1800.);
        let baseline = admit_elementary(&g, 1800., &out, PhaseRole::Fine)
            .expect("baseline fine admission must be closed");
        CONTROLLED_GROSS_UNCERTAINTY.with(|flag| flag.set(true));
        let coarse = admit_elementary(&g, 1800., &out, PhaseRole::Coarse)
            .expect("controlled uncertainty coarse admission must remain diagnostic");
        let fine = admit_elementary(&g, 1800., &out, PhaseRole::Fine);
        CONTROLLED_GROSS_UNCERTAINTY.with(|flag| flag.set(false));
        assert!(coarse.phase.scalar_closed.iter().all(|closed| *closed));
        assert!(coarse.phase.interval_closed.iter().any(|closed| !closed));
        let Err(rejected) = fine else {
            panic!("controlled uncertainty fine admitted")
        };
        assert_eq!(rejected.failure, AdmissionFailure::FinePhaseMismatch);
        assert_eq!(
            rejected.phase.scalar_residuals.map(f64::to_bits),
            baseline.phase.scalar_residuals.map(f64::to_bits)
        );
        assert_eq!(
            rejected.stages[1].y.map(f64::to_bits),
            baseline.endpoint_y.map(f64::to_bits)
        );
        assert_eq!(
            rejected.receipt_integrals.map(f64::to_bits),
            baseline.receipt_integrals.map(f64::to_bits)
        );
        assert_eq!(
            rejected.closure.map(f64::to_bits),
            baseline.closure.map(f64::to_bits)
        );
        assert_eq!(rejected.work, baseline.work);
        assert_eq!(rejected.roots, baseline.roots);
        assert_eq!(
            rejected.phase.scalar_residuals.map(f64::to_bits),
            coarse.phase.scalar_residuals.map(f64::to_bits)
        );
        assert_eq!(
            rejected
                .phase
                .enclosure_residuals
                .map(|x| (x.lo.to_bits(), x.hi.to_bits())),
            coarse
                .phase
                .enclosure_residuals
                .map(|x| (x.lo.to_bits(), x.hi.to_bits()))
        );
        assert_eq!(rejected.phase.closed, coarse.phase.closed);
        assert_eq!(rejected.phase.scalar_closed, coarse.phase.scalar_closed);
        assert_eq!(rejected.phase.interval_closed, coarse.phase.interval_closed);
    }
    #[test]
    fn stage_domain_poisons_reach_pore_partition_and_absent_phase_guards() {
        let (g, out) = actual("warm_1800", 10.);
        let (li, lo, ii, io) = (
            Receipt::LiquidIn.index(),
            Receipt::LiquidOut.index(),
            Receipt::IceIn.index(),
            Receipt::IceOut.index(),
        );
        assert_eq!(
            stage_domain(&g, &out.stage_outputs[0], li, lo, ii, io),
            Ok(())
        );
        let mut pore = g.clone();
        pore.soil_porosity = 1e-12;
        assert_eq!(
            stage_domain(&pore, &out.stage_outputs[0], li, lo, ii, io),
            Err(AdmissionFailure::HardDomain)
        );
        let mut partition = out.stage_outputs[0].clone();
        partition.projected.soil[0].ice_kg_m2 += 1.;
        assert_eq!(
            stage_domain(&g, &partition, li, lo, ii, io),
            Err(AdmissionFailure::HardDomain)
        );
        let mut absent = out.stage_outputs[0].clone();
        absent.projected.litter.liquid_kg_m2 = 0.;
        absent.receipts[lo] = 1.;
        assert_eq!(
            stage_domain(&g, &absent, li, lo, ii, io),
            Err(AdmissionFailure::HardDomain)
        );
    }
    #[test]
    fn admission_stage_poisons_are_hard_domain_after_closure_reconstruction() {
        let (g, mut temperature) = actual("warm_1800", 10.);
        temperature.stage_outputs[0].projected.litter.temperature_k = f64::NAN;
        assert!(matches!(
            admit_elementary(&g, 10., &temperature, PhaseRole::Fine),
            Err(RejectedElementary {
                failure: AdmissionFailure::HardDomain,
                ..
            })
        ));
        let (_, mut liquid) = actual("warm_1800", 10.);
        liquid.stage_outputs[0].projected.litter.liquid_kg_m2 = -1.;
        liquid.stage_outputs[0].projected.litter.ice_kg_m2 = liquid.stage_outputs[0].y[0] + 1.;
        assert!(matches!(
            admit_elementary(&g, 10., &liquid, PhaseRole::Fine),
            Err(RejectedElementary {
                failure: AdmissionFailure::HardDomain,
                ..
            })
        ));
    }

    #[test]
    fn prospective_horner_margin_is_not_a_false_negative_witness() {
        let p = Poly {
            c: [
                I::p(1.),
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
        assert_eq!(dense_margin(p), Ok(()));
        let straddling = Poly {
            c: [I::p(0.), p.c[1], p.c[2]],
        };
        assert_eq!(dense_margin(straddling), Err(AdmissionFailure::Unresolved));
    }
}
