//! Fixed-gross, evolving-enthalpy soil transport (SC-NATIVEGROUND-001 v9/v12).
//!
//! This is deliberately a pure native-column proposal.  The Direct/WB14 owner
//! supplies the already ordered gross plan and owns the physical-hour cursor.

use super::*;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HourlySoilTransportPlan {
    /// Each amount is the complete, positive gross amount for lambda in 0..=1.
    pub edges: Vec<NativeGroundLiquidTransfer>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HourlySoilTransportEdgeReceipt {
    pub transfer: NativeGroundLiquidTransfer,
    pub mass: AreaMass,
    /// External supplied H, or the evolving donor-temperature integral.
    pub enthalpy: AreaEnergy,
    pub donor_debit_mass: Option<AreaMass>,
    pub receiver_credit_mass: Option<AreaMass>,
    pub donor_debit_enthalpy: Option<AreaEnergy>,
    pub receiver_credit_enthalpy: Option<AreaEnergy>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HourlySoilTransportReport {
    pub poststate: NativeGroundState,
    pub edge_receipts: Vec<HourlySoilTransportEdgeReceipt>,
    pub accepted_lambda_steps: usize,
    /// Fine-path gross conversions; never inferred from endpoint net phase.
    pub soil_melt: Vec<AreaMass>,
    pub soil_freeze: Vec<AreaMass>,
    /// AND-reduced accepted-fine-stage warm/zero-ice certificate.
    pub warm_zero_ice_witness: bool,
    pub closure: HourlySoilTransportClosure,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HourlySoilTransportClosure {
    /// Per-layer M/H reconstruction before the column sum can cancel edges.
    pub layer_mass_residuals: Vec<f64>,
    pub layer_energy_residuals: Vec<f64>,
    pub liquid_phase_residuals: Vec<f64>,
    pub ice_phase_residuals: Vec<f64>,
    pub layer_mass_tolerances: Vec<f64>,
    pub layer_energy_tolerances: Vec<f64>,
    pub mass_residual: f64,
    pub energy_residual: f64,
    pub mass_tolerance: f64,
    pub energy_tolerance: f64,
}

/// Complete physical transport operand for closure-only readback.  It carries
/// no solver trace or operational report.
#[derive(Debug, Clone, Copy)]
pub struct TransportClosureEdgeView {
    pub donor: Option<usize>,
    pub receiver: Option<usize>,
    pub gross_mass_kg_m2: f64,
    pub receipt_mass_kg_m2: f64,
    pub enthalpy_j_m2: f64,
    pub donor_debit_enthalpy_j_m2: Option<f64>,
    pub receiver_credit_enthalpy_j_m2: Option<f64>,
}

#[derive(Clone)]
struct Edge {
    transfer: NativeGroundLiquidTransfer,
    donor: Option<usize>,
    receiver: Option<usize>,
    mass: f64,
    external_h: Option<f64>,
}
#[derive(Clone, Copy)]
struct LayerRates {
    incoming: f64,
    outgoing: f64,
    net: f64,
}
struct EulerResult {
    state: NativeGroundState,
    edge_energy: Vec<f64>,
    melt: Vec<f64>,
    freeze: Vec<f64>,
    warm_zero_ice_witness: bool,
    /// Test-only custody for the two chronological fine halves.  Production
    /// retains only their conjunction in the report.
    #[cfg(test)]
    fine_piece_witnesses: Option<[bool; 2]>,
}

/// v11 keeps finite candidate excursions separate from hard arithmetic and
/// closure guards.  This is intentionally local to the fixed-gross controller:
/// it is not another transport method.
enum TransportStageOutcome {
    Complete(EulerResult),
    Support(Vec<RawLiquidSupportEvidence>),
    /// Every finite physical crossing observed in this trial.  Keeping this a
    /// collection is important: layer iteration order is not chronology.
    Boundary(Vec<BoundaryEvidence>, Vec<RawLiquidSupportEvidence>),
    /// A hard guard may follow finite crossings from other owners in one trial.
    /// Keep both until the caller makes its atomic disposition.
    Guard {
        evidence: Vec<BoundaryEvidence>,
        support: Vec<RawLiquidSupportEvidence>,
        error: NativeGroundError,
        completed_prefix: Option<CompletedFinePrefix>,
        fine_offset: f64,
    },
}

#[derive(Clone, Copy, Debug)]
enum TransportBoundary {
    ZeroLiquid,
    ThermalLower,
    ThermalUpper,
    FullPore,
}

#[derive(Clone)]
struct CompletedFinePrefix {
    state: NativeGroundState,
    edge_energy: Vec<f64>,
    melt: Vec<f64>,
    freeze: Vec<f64>,
}

/// A finite, non-publishing crossing witness. It records the actual fine
/// trajectory start and (for a second half) the completed first half, so a
/// later failure can neither discard nor fabricate chronology.
#[derive(Clone, Copy, PartialEq, Eq)]
enum BoundaryEvidenceKind {
    Crossing,
    AdmittedOutward,
}

#[derive(Clone)]
struct BoundaryEvidence {
    kind: BoundaryEvidenceKind,
    layer: usize,
    boundary: TransportBoundary,
    /// Signed outward derivative/crossing tendency at the admitted endpoint.
    signed_tendency: f64,
    left_margin: f64,
    right_margin: f64,
    admitted_stage_start: f64,
    fine_offset: f64,
    completed_prefix: Option<CompletedFinePrefix>,
}

/// Candidate assessment is deliberately composite: a later arithmetic failure
/// is not permission to discard finite witnesses already established for other
/// owners in the same trial.
struct CandidateAssessment {
    evidence: Vec<BoundaryEvidence>,
    support: Vec<RawLiquidSupportEvidence>,
    hard_error: Option<NativeGroundError>,
}

/// Raw liquid exhaustion is a signed numerical-support witness only.  It is
/// intentionally distinct from `ZeroLiquid`, which requires admitted boundary
/// membership and can carry physical infeasibility semantics.
struct RawLiquidSupportEvidence {
    layer: usize,
    signed_rate: f64,
    left_margin: f64,
    right_margin: f64,
    admitted_stage_start: f64,
    fine_offset: f64,
    completed_prefix: Option<CompletedFinePrefix>,
}

/// One-sided caloric and pore derivatives used at an admitted endpoint.  This
/// is deliberately a value object: the boundary classifier and its regression
/// vectors exercise the identical branch selection and operands.
#[derive(Clone, Copy, Debug)]
struct TransportBoundaryDerivatives {
    h_m: f64,
    temperature: f64,
    liquid: f64,
    pore: f64,
    all_liquid: bool,
}

#[derive(Clone, Copy)]
struct TransportDerivativeInput {
    t: f64,
    m: f64,
    w: f64,
    ice: f64,
    a: f64,
    b: f64,
}

#[derive(Clone, Copy, Debug)]
struct DirectedEnergyBound {
    layer: usize,
    outgoing_lower: f64,
    withdrawal_lower: f64,
    h_upper: f64,
    lower: f64,
}

/// A private, non-publishing transport boundary witness.  `left` is an
/// admitted prefix and `right` is the first rejected candidate; both are
/// replayed from the immutable accepted state.
#[derive(Clone, Copy)]
struct BoundaryBracket {
    left: f64,
    right: f64,
}

/// Advances the approved v9 lambda operator without mutating its input.
///
/// All fixed gross transfer amounts are consumed.  A failed candidate returns a
/// typed error before the caller can commit its native or Direct transaction.
#[allow(clippy::too_many_lines)] // Keeps the canonical coarse/fine transaction and its atomic journal contiguous.
pub(crate) fn advance_hourly_soil_transport(
    pre: &NativeGroundState,
    parameters: &NativeGroundParameters,
    profile: NativeGroundNumericalProfile,
    plan: &HourlySoilTransportPlan,
) -> Result<HourlySoilTransportReport, NativeGroundError> {
    #[cfg(feature = "test-instrumentation")]
    crate::test_instrumentation::record_hourly_soil_transport();
    pre.validate(parameters)?;
    profile.validate_tightening()?;
    let edges = checked_edges(plan, pre.soil.len())?;
    let rates = checked_layer_rates(&edges, pre.soil.len())?;
    reject_negative_final_mass(pre, &rates)?;
    final_pore_guard(pre, parameters, &rates)?;
    if edges.is_empty() {
        return Ok(HourlySoilTransportReport {
            poststate: pre.clone(),
            edge_receipts: Vec::new(),
            accepted_lambda_steps: 0,
            soil_melt: vec![mass(0.0)?; pre.soil.len()],
            soil_freeze: vec![mass(0.0)?; pre.soil.len()],
            warm_zero_ice_witness: transport_warm_zero_ice_piece(pre, pre, parameters)?,
            closure: HourlySoilTransportClosure {
                layer_mass_residuals: vec![0.0; pre.soil.len()],
                layer_energy_residuals: vec![0.0; pre.soil.len()],
                liquid_phase_residuals: vec![0.0; pre.soil.len()],
                ice_phase_residuals: vec![0.0; pre.soil.len()],
                layer_mass_tolerances: vec![1e-9; pre.soil.len()],
                layer_energy_tolerances: vec![1e-6; pre.soil.len()],
                mass_residual: 0.0,
                energy_residual: 0.0,
                mass_tolerance: 1e-9,
                energy_tolerance: 1e-6,
            },
        });
    }
    let mut state = pre.clone();
    let mut lambda = 0.0;
    let mut support = (profile.proposal_cap_s / NATIVE_HOURLY_SUPPORT_S).min(1.0);
    let mut receipts = vec![0.0; edges.len()];
    let mut melt = vec![0.0; pre.soil.len()];
    let mut freeze = vec![0.0; pre.soil.len()];
    let mut accepted = 0;
    let mut warm_zero_ice_witness = true;
    let mut rejected = 0_u8;
    while lambda < 1.0 {
        if let Some(evidence) = boundary_at_admitted_endpoint(&state, parameters, &edges, &rates)? {
            let _ = (evidence.layer, evidence.boundary, evidence.signed_tendency);
            return Err(NativeGroundError::Unsupported("hourly transport boundary"));
        }
        // This is only the v11 sufficient out-only rejection.  It is evaluated
        // against the same affine final mass and caloric lower bound used by
        // ordinary admission; equality deliberately remains inconclusive.
        out_only_energy_guard(&state, pre, lambda, parameters, &edges, &rates)?;
        let cap = stage_limit(&state, parameters, &rates, 1.0 - lambda)?;
        support = support.min(cap);
        if !support.is_finite()
            || support < 1e-9 / NATIVE_HOURLY_SUPPORT_S
            || lambda + support <= lambda
        {
            return Err(NativeGroundError::Numerical("hourly transport support"));
        }
        // The canonical controller evaluates its full coarse proposal and two
        // sequential half proposals; only the latter can be committed.
        let coarse = stage_outcome(
            pre,
            &state,
            lambda,
            support,
            parameters,
            &edges,
            &rates,
            euler_stage(pre, &state, lambda, parameters, &edges, &rates, support),
        );
        let fine = replay_fine(pre, &state, lambda, parameters, &edges, &rates, support);
        // Capture all fine evidence before inspecting hard guards.  The guard
        // remains the returned atomic error, but cannot prevent its peer
        // owners from completing their arithmetic and producing a witness.
        let observed = fine_boundary_only(&coarse, &fine);
        // Inspect both paths before soft disposition: a finite soft excursion
        // from one owner must never hide another owner's numerical guard.
        if let Some(error) = hard_guard_from_outcomes([&coarse, &fine]) {
            return Err(error);
        }
        // This witness comes from an actually admitted fine endpoint, not a
        // rejected candidate or a substituted boundary diagnostic. Its strict
        // outward classification already proves infeasibility; do not discard
        // it in a fresh variable-support localization.
        if observed
            .iter()
            .any(|e| e.kind == BoundaryEvidenceKind::AdmittedOutward)
        {
            return Err(NativeGroundError::Unsupported("hourly transport boundary"));
        }
        #[cfg(test)]
        let fine_piece_witnesses = match &fine {
            TransportStageOutcome::Complete(result) => result.fine_piece_witnesses,
            _ => None,
        };
        let (end, fine_energy, step_melt, step_freeze, step_warm_zero_ice_witness) =
            match (coarse, fine) {
                (
                    TransportStageOutcome::Complete(coarse),
                    TransportStageOutcome::Complete(fine),
                ) if lte_ok(
                    &coarse,
                    &fine.state,
                    &fine.edge_energy,
                    &receipts,
                    parameters,
                    profile,
                )? =>
                {
                    (
                        fine.state,
                        fine.edge_energy,
                        fine.melt,
                        fine.freeze,
                        fine.warm_zero_ice_witness,
                    )
                }
                (coarse, _fine) => {
                    // Coarse is scratch only.  A boundary in either fine half is
                    // localized by immutable replay before this component reports
                    // that no continuation branch is owned here.
                    // A later hard guard has priority, but `observed` is deliberately
                    // materialized before it: no soft crossing is erased while all
                    // owner arithmetic is being evaluated.
                    if !observed.is_empty() {
                        // One global bracket is the only admissible chronology
                        // certificate: only a complete replay advances its left
                        // endpoint, and the right witness is refreshed at every
                        // rejected replay.  Do not localize later owners through
                        // an earlier invalid state.
                        let bracket = localize_boundary(
                            pre, &state, lambda, parameters, &edges, &rates, support,
                        )?;
                        let right = replay_fine(
                            pre,
                            &state,
                            lambda,
                            parameters,
                            &edges,
                            &rates,
                            bracket.right,
                        );
                        let evidence = fine_boundary_only(&coarse, &right);
                        if let Some(error) = hard_guard_from_outcomes([&right]) {
                            return Err(error);
                        }
                        if evidence
                            .iter()
                            .any(|e| e.kind == BoundaryEvidenceKind::AdmittedOutward)
                        {
                            return Err(NativeGroundError::Unsupported(
                                "hourly transport boundary",
                            ));
                        }
                        let evidence = evidence.first().ok_or(NativeGroundError::Numerical(
                            "hourly transport boundary evidence",
                        ))?;
                        debug_assert!(
                            evidence.admitted_stage_start.is_finite()
                                && evidence.fine_offset.is_finite()
                                && evidence.fine_offset >= 0.0
                        );
                        if let Some(prefix) = &evidence.completed_prefix {
                            debug_assert_eq!(prefix.state.soil.len(), pre.soil.len());
                            debug_assert_eq!(prefix.edge_energy.len(), edges.len());
                            debug_assert_eq!(prefix.melt.len(), pre.soil.len());
                            debug_assert_eq!(prefix.freeze.len(), pre.soil.len());
                        }
                        let left = replay_fine(
                            pre,
                            &state,
                            lambda,
                            parameters,
                            &edges,
                            &rates,
                            bracket.left,
                        );
                        if let TransportStageOutcome::Complete(left) = left {
                            if let Some(endpoint) = boundary_at_admitted_endpoint(
                                &left.state,
                                parameters,
                                &edges,
                                &rates,
                            )? {
                                if endpoint.layer == evidence.layer
                                    && matches_boundary(endpoint.boundary, evidence.boundary)
                                    && endpoint.signed_tendency != 0.0
                                {
                                    return Err(NativeGroundError::Unsupported(
                                        "hourly transport boundary",
                                    ));
                                }
                            }
                        }
                        return Err(NativeGroundError::Numerical(
                            "hourly transport boundary localization",
                        ));
                    }
                    let _ = coarse;
                    rejected += 1;
                    support *= 0.5;
                    if rejected >= 64 {
                        return Err(NativeGroundError::Numerical(
                            "hourly transport LTE exhaustion",
                        ));
                    }
                    continue;
                }
            };
        for (total, increment) in receipts.iter_mut().zip(fine_energy) {
            *total += increment;
        }
        for (total, increment) in melt.iter_mut().zip(step_melt) {
            *total += increment;
        }
        for (total, increment) in freeze.iter_mut().zip(step_freeze) {
            *total += increment;
        }
        warm_zero_ice_witness &= step_warm_zero_ice_witness;
        #[cfg(test)]
        if let Some(pair) = fine_piece_witnesses {
            tests::ACCEPTED_FINE_PAIRS.with(|pairs| pairs.borrow_mut().push(pair));
        }
        state = end;
        lambda += support;
        support = (support * 2.0).min(profile.proposal_cap_s / NATIVE_HOURLY_SUPPORT_S);
        rejected = 0;
        accepted += 1;
    }
    state.validate(parameters)?;
    let edge_receipts = edges
        .iter()
        .zip(receipts)
        .map(|(edge, h)| {
            let h = energy(h)?;
            Ok(HourlySoilTransportEdgeReceipt {
                transfer: edge.transfer.clone(),
                mass: mass(edge.mass)?,
                enthalpy: h,
                donor_debit_mass: edge.donor.map(|_| mass(edge.mass)).transpose()?,
                receiver_credit_mass: edge.receiver.map(|_| mass(edge.mass)).transpose()?,
                donor_debit_enthalpy: edge.donor.map(|_| h),
                receiver_credit_enthalpy: edge.receiver.map(|_| h),
            })
        })
        .collect::<Result<Vec<_>, NativeGroundError>>()?;
    let closure = transport_closure(
        pre,
        &state,
        parameters,
        &edges,
        &edge_receipts,
        &melt,
        &freeze,
    )?;
    validate_transport_closure(&closure)?;
    Ok(HourlySoilTransportReport {
        poststate: state,
        edge_receipts,
        accepted_lambda_steps: accepted,
        soil_melt: melt.into_iter().map(mass).collect::<Result<Vec<_>, _>>()?,
        soil_freeze: freeze
            .into_iter()
            .map(mass)
            .collect::<Result<Vec<_>, _>>()?,
        warm_zero_ice_witness,
        closure,
    })
}

fn transport_warm_zero_ice_piece(
    start: &NativeGroundState,
    end: &NativeGroundState,
    parameters: &NativeGroundParameters,
) -> Result<bool, NativeGroundError> {
    for (index, (before, after)) in start.soil.iter().zip(&end.soil).enumerate() {
        let (_, before_ice, _) = soil_phase(
            before.temperature.as_kelvin(),
            before.total_water.as_kg_m2(),
            parameters,
            index,
        )?;
        let (_, after_ice, _) = soil_phase(
            after.temperature.as_kelvin(),
            after.total_water.as_kg_m2(),
            parameters,
            index,
        )?;
        if before_ice != 0.0
            || after_ice != 0.0
            || before.temperature.as_kelvin() < TF
            || after.temperature.as_kelvin() < TF
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Applies the canonical hourly transport closure acceptance predicate.
///
/// This is shared by the producer and public readback. It deliberately keeps
/// the producer's residual association, scales, and tolerances unchanged.
pub fn validate_transport_closure(
    closure: &HourlySoilTransportClosure,
) -> Result<(), NativeGroundError> {
    let layers = closure.layer_mass_residuals.len();
    if closure.layer_energy_residuals.len() != layers
        || closure.liquid_phase_residuals.len() != layers
        || closure.ice_phase_residuals.len() != layers
        || closure.layer_mass_tolerances.len() != layers
        || closure.layer_energy_tolerances.len() != layers
        || !closure.mass_residual.is_finite()
        || !closure.energy_residual.is_finite()
        || !closure.mass_tolerance.is_finite()
        || !closure.energy_tolerance.is_finite()
        || closure.mass_tolerance < 0.0
        || closure.energy_tolerance < 0.0
        || closure.mass_residual.abs() > closure.mass_tolerance
        || closure.energy_residual.abs() > closure.energy_tolerance
        || closure
            .layer_mass_residuals
            .iter()
            .zip(&closure.layer_mass_tolerances)
            .any(|(r, t)| !r.is_finite() || !t.is_finite() || *t < 0.0 || r.abs() > *t)
        || closure
            .layer_energy_residuals
            .iter()
            .zip(&closure.layer_energy_tolerances)
            .any(|(r, t)| !r.is_finite() || !t.is_finite() || *t < 0.0 || r.abs() > *t)
        || closure
            .liquid_phase_residuals
            .iter()
            .zip(&closure.layer_mass_tolerances)
            .any(|(r, t)| !r.is_finite() || !t.is_finite() || *t < 0.0 || r.abs() > *t)
        || closure
            .ice_phase_residuals
            .iter()
            .zip(&closure.layer_mass_tolerances)
            .any(|(r, t)| !r.is_finite() || !t.is_finite() || *t < 0.0 || r.abs() > *t)
    {
        return Err(NativeGroundError::Conservation("hourly transport closure"));
    }
    Ok(())
}

fn replay_fine(
    origin: &NativeGroundState,
    accepted: &NativeGroundState,
    lambda: f64,
    p: &NativeGroundParameters,
    edges: &[Edge],
    rates: &[LayerRates],
    proposal: f64,
) -> TransportStageOutcome {
    let half = proposal * 0.5;
    let first = stage_outcome(
        origin,
        accepted,
        lambda,
        half,
        p,
        edges,
        rates,
        euler_stage(origin, accepted, lambda, p, edges, rates, half),
    );
    match first {
        TransportStageOutcome::Complete(first) => {
            match boundary_at_admitted_endpoint(&first.state, p, edges, rates) {
                Err(error) => attach_fine_prefix(
                    TransportStageOutcome::Guard {
                        evidence: Vec::new(),
                        support: Vec::new(),
                        error,
                        completed_prefix: None,
                        fine_offset: 0.0,
                    },
                    &first,
                    half,
                ),
                Ok(Some(mut endpoint)) => {
                    endpoint.admitted_stage_start = lambda + half;
                    endpoint.fine_offset = half;
                    endpoint.completed_prefix = Some(CompletedFinePrefix {
                        state: first.state.clone(),
                        edge_energy: first.edge_energy.clone(),
                        melt: first.melt.clone(),
                        freeze: first.freeze.clone(),
                    });
                    TransportStageOutcome::Boundary(vec![endpoint], Vec::new())
                }
                Ok(None) => match stage_outcome(
                    origin,
                    &first.state,
                    lambda + half,
                    half,
                    p,
                    edges,
                    rates,
                    euler_stage(origin, &first.state, lambda + half, p, edges, rates, half),
                ) {
                    TransportStageOutcome::Complete(second) => {
                        TransportStageOutcome::Complete(EulerResult {
                            state: second.state,
                            edge_energy: first
                                .edge_energy
                                .into_iter()
                                .zip(second.edge_energy)
                                .map(|(a, b)| a + b)
                                .collect(),
                            melt: first
                                .melt
                                .into_iter()
                                .zip(second.melt)
                                .map(|(a, b)| a + b)
                                .collect(),
                            freeze: first
                                .freeze
                                .into_iter()
                                .zip(second.freeze)
                                .map(|(a, b)| a + b)
                                .collect(),
                            warm_zero_ice_witness: first.warm_zero_ice_witness
                                && second.warm_zero_ice_witness,
                            #[cfg(test)]
                            fine_piece_witnesses: Some([
                                first.warm_zero_ice_witness,
                                second.warm_zero_ice_witness,
                            ]),
                        })
                    }
                    other => attach_fine_prefix(other, &first, half),
                },
            }
        }
        other => other,
    }
}

/// Preserve the actual completed first half on every rejected second half.
fn attach_fine_prefix(
    mut outcome: TransportStageOutcome,
    first: &EulerResult,
    offset: f64,
) -> TransportStageOutcome {
    let prefix = CompletedFinePrefix {
        state: first.state.clone(),
        edge_energy: first.edge_energy.clone(),
        melt: first.melt.clone(),
        freeze: first.freeze.clone(),
    };
    if let TransportStageOutcome::Guard {
        completed_prefix,
        fine_offset,
        ..
    } = &mut outcome
    {
        *completed_prefix = Some(prefix.clone());
        *fine_offset = offset;
    }
    let (evidence, support) = match &mut outcome {
        TransportStageOutcome::Boundary(evidence, support)
        | TransportStageOutcome::Guard {
            evidence, support, ..
        } => (evidence.as_mut_slice(), support.as_mut_slice()),
        TransportStageOutcome::Support(support) => (&mut [][..], support.as_mut_slice()),
        TransportStageOutcome::Complete(_) => return outcome,
    };
    for witness in evidence {
        witness.fine_offset = offset;
        witness.completed_prefix = Some(prefix.clone());
    }
    for witness in support {
        witness.fine_offset = offset;
        witness.completed_prefix = Some(prefix.clone());
    }
    outcome
}

fn hard_guard_from_outcomes<'a>(
    outcomes: impl IntoIterator<Item = &'a TransportStageOutcome>,
) -> Option<NativeGroundError> {
    outcomes.into_iter().find_map(|outcome| match outcome {
        TransportStageOutcome::Guard { error, .. } => Some(error.clone()),
        _ => None,
    })
}

/// Coarse trajectory crossings are estimator scratch.  Only the sequential
/// fine trajectory can supply an event bracket or physical boundary outcome.
fn fine_boundary_only(
    _coarse: &TransportStageOutcome,
    fine: &TransportStageOutcome,
) -> Vec<BoundaryEvidence> {
    match fine {
        TransportStageOutcome::Boundary(evidence, _)
        | TransportStageOutcome::Guard { evidence, .. } => evidence.clone(),
        _ => Vec::new(),
    }
}

fn support_payload(outcome: &TransportStageOutcome) -> &[RawLiquidSupportEvidence] {
    match outcome {
        TransportStageOutcome::Support(support)
        | TransportStageOutcome::Boundary(_, support)
        | TransportStageOutcome::Guard { support, .. } => support,
        TransportStageOutcome::Complete(_) => &[],
    }
}

#[allow(clippy::too_many_arguments)]
fn stage_outcome(
    origin: &NativeGroundState,
    state: &NativeGroundState,
    lambda: f64,
    dl: f64,
    p: &NativeGroundParameters,
    edges: &[Edge],
    rates: &[LayerRates],
    result: Result<EulerResult, NativeGroundError>,
) -> TransportStageOutcome {
    let error = match result {
        Ok(value) => return TransportStageOutcome::Complete(value),
        Err(error) => error,
    };
    let CandidateAssessment {
        evidence,
        support,
        hard_error,
    } = candidate_boundary_evidence(origin, state, lambda, dl, p, edges, rates);
    let soft = matches!(
        error,
        NativeGroundError::Unsupported(
            "hourly transport candidate liquid availability"
                | "hourly transport candidate thermal"
                | "hourly transport candidate pore"
        )
    );
    if !soft {
        return TransportStageOutcome::Guard {
            evidence,
            support,
            error,
            completed_prefix: None,
            fine_offset: 0.0,
        };
    }
    if let Some(error) = hard_error {
        return TransportStageOutcome::Guard {
            evidence,
            support,
            error,
            completed_prefix: None,
            fine_offset: 0.0,
        };
    }
    if evidence.is_empty() {
        TransportStageOutcome::Support(support)
    } else {
        TransportStageOutcome::Boundary(evidence, support)
    }
}

/// Retains a finite same-owner interior crossing without promoting its rejected
/// endpoint to state.  Raw-liquid exhaustion is deliberately ordinary support,
/// not a physical `ZeroLiquid` event.
#[allow(clippy::too_many_lines)] // Each finite owner margin remains explicit for audit.
fn candidate_boundary_evidence(
    origin: &NativeGroundState,
    state: &NativeGroundState,
    lambda: f64,
    dl: f64,
    p: &NativeGroundParameters,
    edges: &[Edge],
    rates: &[LayerRates],
) -> CandidateAssessment {
    let n = state.soil.len();
    let mut dh = vec![0.0; n];
    let mut energy_complete = vec![true; n];
    let mut observed = Vec::new();
    let mut support = Vec::new();
    let mut hard_error = None;
    for edge in edges {
        let h = match edge.donor {
            Some(i) => edge.mass * (LF + CW * (state.soil[i].temperature.as_kelvin() - TF)),
            None => {
                if let Some(h) = edge.external_h {
                    h
                } else {
                    hard_error.get_or_insert(NativeGroundError::Invalid("hourly external H"));
                    if let Some(i) = edge.receiver {
                        energy_complete[i] = false;
                    }
                    continue;
                }
            }
        };
        if !valid(h) {
            hard_error.get_or_insert(NativeGroundError::Numerical("hourly crossing energy"));
            if let Some(i) = edge.donor {
                energy_complete[i] = false;
            }
            if let Some(i) = edge.receiver {
                energy_complete[i] = false;
            }
            continue;
        }
        if let Some(i) = edge.donor {
            let next = dh[i] - h * dl;
            if valid(next) {
                dh[i] = next;
            } else {
                hard_error.get_or_insert(NativeGroundError::Numerical("hourly crossing energy"));
                energy_complete[i] = false;
            }
        }
        if let Some(i) = edge.receiver {
            let next = dh[i] + h * dl;
            if valid(next) {
                dh[i] = next;
            } else {
                hard_error.get_or_insert(NativeGroundError::Numerical("hourly crossing energy"));
                energy_complete[i] = false;
            }
        }
    }
    for (i, stage_dh) in dh.iter().enumerate().take(n) {
        let rate = &rates[i];
        let total = origin.soil[i].total_water.as_kg_m2() + (lambda + dl) * rate.net;
        let (start_w, start_ice, _) = match soil_phase(
            state.soil[i].temperature.as_kelvin(),
            state.soil[i].total_water.as_kg_m2(),
            p,
            i,
        ) {
            Ok(value) => value,
            Err(error) => {
                hard_error.get_or_insert(error);
                continue;
            }
        };
        let signed_rate = rate.net;
        let raw_w = start_w + signed_rate * dl;
        if valid(raw_w) && raw_w < 0.0 {
            support.push(RawLiquidSupportEvidence {
                layer: i,
                signed_rate,
                left_margin: start_w,
                right_margin: raw_w,
                admitted_stage_start: lambda,
                fine_offset: 0.0,
                completed_prefix: None,
            });
        }
        if !valid(total) || !valid(raw_w) {
            hard_error.get_or_insert(NativeGroundError::Numerical("hourly crossing arithmetic"));
            continue;
        }
        // Raw-liquid support uses only the complete mass operands. A failed
        // energy term cannot erase it, but cannot support caloric evidence.
        if total < 0.0 || !energy_complete[i] {
            continue;
        }
        let h = state.soil[i].enthalpy.as_j_m2() + stage_dh;
        if !valid(h) {
            hard_error.get_or_insert(NativeGroundError::Numerical("hourly crossing arithmetic"));
            continue;
        }
        let (lower_start, upper_start) =
            match soil_enthalpy_bounds(state.soil[i].total_water.as_kg_m2(), p, i) {
                Ok(value) => value,
                Err(error) => {
                    hard_error.get_or_insert(error);
                    continue;
                }
            };
        let (lower, upper) = match soil_enthalpy_bounds(total, p, i) {
            Ok(value) => value,
            Err(error) => {
                hard_error.get_or_insert(error);
                continue;
            }
        };
        let lower_left = state.soil[i].enthalpy.as_j_m2() - lower_start;
        let upper_left = upper_start - state.soil[i].enthalpy.as_j_m2();
        if lower_left > 0.0 && h < lower {
            let evidence = BoundaryEvidence {
                kind: BoundaryEvidenceKind::Crossing,
                layer: i,
                boundary: TransportBoundary::ThermalLower,
                signed_tendency: 0.0,
                left_margin: lower_left,
                right_margin: h - lower,
                admitted_stage_start: lambda,
                fine_offset: 0.0,
                completed_prefix: None,
            };
            observed.push(evidence);
        }
        if upper_left > 0.0 && h > upper {
            let evidence = BoundaryEvidence {
                kind: BoundaryEvidenceKind::Crossing,
                layer: i,
                boundary: TransportBoundary::ThermalUpper,
                signed_tendency: 0.0,
                left_margin: upper_left,
                right_margin: upper - h,
                admitted_stage_start: lambda,
                fine_offset: 0.0,
                completed_prefix: None,
            };
            observed.push(evidence);
        }
        if h < lower || h > upper {
            continue;
        }
        let (_, w, ice) = match soil_inverse(h, total, p, i) {
            Ok(value) => value,
            Err(error) => {
                hard_error.get_or_insert(error);
                continue;
            }
        };
        let pore = w / 1000.0 + ice / 917.0;
        let start_pore = start_w / 1000.0 + start_ice / 917.0;
        let cap = p.soil_porosity[i] * p.soil_depth_m[i];
        if !valid(pore) || !valid(start_pore) || !valid(cap) {
            hard_error.get_or_insert(NativeGroundError::Numerical("hourly crossing pore"));
            continue;
        }
        if cap - start_pore > 0.0 && pore > cap {
            let evidence = BoundaryEvidence {
                kind: BoundaryEvidenceKind::Crossing,
                layer: i,
                boundary: TransportBoundary::FullPore,
                signed_tendency: 0.0,
                left_margin: cap - start_pore,
                right_margin: cap - pore,
                admitted_stage_start: lambda,
                fine_offset: 0.0,
                completed_prefix: None,
            };
            observed.push(evidence);
        }
    }
    CandidateAssessment {
        evidence: observed,
        support,
        hard_error,
    }
}

/// Replay a candidate from the immutable accepted prefix until its lambda
/// bracket is at most one physical microsecond.  No endpoint state is altered
/// or published: this component has no transport-event continuation owner.
fn localize_boundary(
    origin: &NativeGroundState,
    accepted: &NativeGroundState,
    lambda: f64,
    p: &NativeGroundParameters,
    edges: &[Edge],
    rates: &[LayerRates],
    proposal: f64,
) -> Result<BoundaryBracket, NativeGroundError> {
    #[cfg(test)]
    tests::LOCALIZATION_CALLS.with(|count| count.set(count.get() + 1));
    let mut bracket = BoundaryBracket {
        left: 0.0,
        right: proposal,
    };
    let width = 1.0e-6 / NATIVE_HOURLY_SUPPORT_S;
    for _ in 0..64 {
        if bracket.right - bracket.left <= width {
            return Ok(bracket);
        }
        let middle = f64::midpoint(bracket.left, bracket.right);
        let first = stage_outcome(
            origin,
            accepted,
            lambda,
            middle * 0.5,
            p,
            edges,
            rates,
            euler_stage(origin, accepted, lambda, p, edges, rates, middle * 0.5),
        );
        let outcome = match first {
            TransportStageOutcome::Complete(first) => stage_outcome(
                origin,
                &first.state,
                lambda + middle * 0.5,
                middle * 0.5,
                p,
                edges,
                rates,
                euler_stage(
                    origin,
                    &first.state,
                    lambda + middle * 0.5,
                    p,
                    edges,
                    rates,
                    middle * 0.5,
                ),
            ),
            other => other,
        };
        match outcome {
            TransportStageOutcome::Complete(_) => bracket.left = middle,
            TransportStageOutcome::Boundary(_, _) => {
                bracket.right = middle;
            }
            TransportStageOutcome::Support(_) => {
                return Err(NativeGroundError::Numerical(
                    "hourly transport boundary evidence",
                ));
            }
            TransportStageOutcome::Guard { error, .. } => return Err(error),
        }
    }
    Err(NativeGroundError::Numerical(
        "hourly transport boundary localization",
    ))
}

fn matches_boundary(left: TransportBoundary, right: TransportBoundary) -> bool {
    std::mem::discriminant(&left) == std::mem::discriminant(&right)
}

#[allow(clippy::too_many_lines)] // Keeps all owner derivatives in one auditable boundary classifier.
fn boundary_at_admitted_endpoint(
    state: &NativeGroundState,
    p: &NativeGroundParameters,
    edges: &[Edge],
    rates: &[LayerRates],
) -> Result<Option<BoundaryEvidence>, NativeGroundError> {
    let mut first_boundary = None;
    for i in 0..state.soil.len() {
        let rate = rates.get(i).ok_or(NativeGroundError::Invalid(
            "hourly immutable layer-rate dimensions",
        ))?;
        let a = rate.net;
        let mut b = 0.0;
        for edge in edges {
            let h = match edge.donor {
                Some(donor) => {
                    edge.mass * (LF + CW * (state.soil[donor].temperature.as_kelvin() - TF))
                }
                None => edge
                    .external_h
                    .ok_or(NativeGroundError::Invalid("hourly external H"))?,
            };
            if !valid(h) {
                return Err(NativeGroundError::Numerical("hourly boundary energy"));
            }
            if edge.receiver == Some(i) {
                b += h;
            }
            if edge.donor == Some(i) {
                b -= h;
            }
        }
        if !valid(a) || !valid(b) {
            return Err(NativeGroundError::Numerical("hourly boundary rates"));
        }
        let t = state.soil[i].temperature.as_kelvin();
        let m = state.soil[i].total_water.as_kg_m2();
        let (w, ice, _) = soil_phase(t, m, p, i)?;
        if w == 0.0 && rate.outgoing > rate.incoming {
            first_boundary.get_or_insert(BoundaryEvidence {
                kind: BoundaryEvidenceKind::AdmittedOutward,
                layer: i,
                boundary: TransportBoundary::ZeroLiquid,
                signed_tendency: rate.outgoing - rate.incoming,
                left_margin: 0.0,
                right_margin: 0.0,
                admitted_stage_start: 0.0,
                fine_offset: 0.0,
                completed_prefix: None,
            });
        }
        let derivatives =
            transport_boundary_derivatives(TransportDerivativeInput { t, m, w, ice, a, b }, p, i)?;
        let (lower, upper) = soil_enthalpy_bounds(m, p, i)?;
        if state.soil[i].enthalpy.as_j_m2().to_bits() == lower.to_bits() {
            let (boundary_w, boundary_ice, _) = soil_phase(250.0, m, p, i)?;
            let boundary = transport_boundary_derivatives(
                TransportDerivativeInput {
                    t: 250.0,
                    m,
                    w: boundary_w,
                    ice: boundary_ice,
                    a,
                    b,
                },
                p,
                i,
            )?;
            let signed = b - boundary.h_m * a;
            if signed < 0.0 {
                first_boundary.get_or_insert(BoundaryEvidence {
                    kind: BoundaryEvidenceKind::AdmittedOutward,
                    layer: i,
                    boundary: TransportBoundary::ThermalLower,
                    signed_tendency: signed,
                    left_margin: 0.0,
                    right_margin: 0.0,
                    admitted_stage_start: 0.0,
                    fine_offset: 0.0,
                    completed_prefix: None,
                });
            }
        }
        if state.soil[i].enthalpy.as_j_m2().to_bits() == upper.to_bits() {
            let (boundary_w, boundary_ice, _) = soil_phase(320.0, m, p, i)?;
            let boundary = transport_boundary_derivatives(
                TransportDerivativeInput {
                    t: 320.0,
                    m,
                    w: boundary_w,
                    ice: boundary_ice,
                    a,
                    b,
                },
                p,
                i,
            )?;
            let signed = b - boundary.h_m * a;
            if signed > 0.0 {
                first_boundary.get_or_insert(BoundaryEvidence {
                    kind: BoundaryEvidenceKind::AdmittedOutward,
                    layer: i,
                    boundary: TransportBoundary::ThermalUpper,
                    signed_tendency: signed,
                    left_margin: 0.0,
                    right_margin: 0.0,
                    admitted_stage_start: 0.0,
                    fine_offset: 0.0,
                    completed_prefix: None,
                });
            }
        }
        let pore = w / 1000.0 + ice / 917.0;
        if !valid(pore) || !valid(derivatives.pore) {
            return Err(NativeGroundError::Numerical(
                "hourly pore boundary derivative",
            ));
        }
        let pore_capacity = p.soil_porosity[i] * p.soil_depth_m[i];
        if pore.to_bits() == pore_capacity.to_bits() && derivatives.pore > 0.0 {
            first_boundary.get_or_insert(BoundaryEvidence {
                kind: BoundaryEvidenceKind::AdmittedOutward,
                layer: i,
                boundary: TransportBoundary::FullPore,
                signed_tendency: derivatives.pore,
                left_margin: 0.0,
                right_margin: 0.0,
                admitted_stage_start: 0.0,
                fine_offset: 0.0,
                completed_prefix: None,
            });
        }
    }
    Ok(first_boundary)
}

/// SC-NATIVEGROUND-001 v11's changing-mass derivatives.  At the caloric kink
/// the selected branch is the outgoing physical branch, not an epsilon probe.
fn transport_boundary_derivatives(
    input: TransportDerivativeInput,
    p: &NativeGroundParameters,
    i: usize,
) -> Result<TransportBoundaryDerivatives, NativeGroundError> {
    let TransportDerivativeInput { t, m, w, ice, a, b } = input;
    let dry = p.soil_depth_m[i] * (1.0 - p.soil_porosity[i]) * p.soil_solid_heat_capacity_j_m3_k[i];
    let all_liquid = if ice != 0.0 {
        false
    } else if t >= TF {
        true
    } else {
        // Below freezing, W=M can be either the all-liquid interior
        // (Wcurve>M) or the Wcurve=M kink.  Only equality is a one-sided
        // selection problem; treating every ice-free cold state as a kink
        // incorrectly borrows the curve derivative at the 250 K boundary.
        let curve_water = soil_phase(t, f64::MAX, p, i)?.0;
        if !valid(curve_water) {
            return Err(NativeGroundError::Numerical("hourly kink curve"));
        }
        if m < curve_water {
            true
        } else {
            let denominator = p.soil_b[i] * t * (TF - t);
            let w_t = w * TF / denominator;
            let h_l = LF + CW * (t - TF);
            let h_t = dry + CW * m;
            if !valid(w_t) || !valid(h_l) || !valid(h_t) || h_t <= 0.0 {
                return Err(NativeGroundError::Numerical("hourly kink derivative"));
            }
            let t_prime = (b - h_l * a) / h_t;
            let crossing = w_t * t_prime - a;
            if !valid(t_prime) || !valid(crossing) {
                return Err(NativeGroundError::Numerical("hourly kink tendency"));
            }
            // A zero tangent is inconclusive, and therefore cannot manufacture a
            // new ice-bearing continuation or boundary rejection.
            crossing >= 0.0
        }
    };
    let (h_m, h_t, liquid) = if all_liquid {
        let h_l = LF + CW * (t - TF);
        let h_t = dry + CW * m;
        if !valid(h_l) || !valid(h_t) || h_t <= 0.0 {
            return Err(NativeGroundError::Numerical(
                "hourly liquid boundary derivative",
            ));
        }
        (h_l, h_t, a)
    } else {
        let denominator = p.soil_b[i] * t * (TF - t);
        let w_t = w * TF / denominator;
        let h_i = CI * (t - TF);
        let h_l = LF + CW * (t - TF);
        let h_t = dry + CI * m + (CW - CI) * w + (h_l - h_i) * w_t;
        if !valid(w_t) || !valid(h_i) || !valid(h_l) || !valid(h_t) || h_t <= 0.0 {
            return Err(NativeGroundError::Numerical(
                "hourly ice boundary derivative",
            ));
        }
        let t_prime = (b - h_i * a) / h_t;
        if !valid(t_prime) {
            return Err(NativeGroundError::Numerical(
                "hourly ice temperature derivative",
            ));
        }
        (h_i, h_t, w_t * t_prime)
    };
    let temperature = (b - h_m * a) / h_t;
    let pore = a / 917.0 + (1.0 / 1000.0 - 1.0 / 917.0) * liquid;
    if !valid(temperature) || !valid(liquid) || !valid(pore) {
        return Err(NativeGroundError::Numerical("hourly boundary tendency"));
    }
    Ok(TransportBoundaryDerivatives {
        h_m,
        temperature,
        liquid,
        pore,
        all_liquid,
    })
}

fn next_up(x: f64) -> Result<f64, NativeGroundError> {
    if !valid(x) {
        return Err(NativeGroundError::Numerical(
            "hourly directed rounding input",
        ));
    }
    let y = if x == 0.0 {
        f64::from_bits(1)
    } else if x > 0.0 {
        f64::from_bits(x.to_bits() + 1)
    } else {
        f64::from_bits(x.to_bits() - 1)
    };
    if valid(y) {
        Ok(y)
    } else {
        Err(NativeGroundError::Numerical(
            "hourly directed rounding result",
        ))
    }
}

fn next_down(x: f64) -> Result<f64, NativeGroundError> {
    if !valid(x) {
        return Err(NativeGroundError::Numerical(
            "hourly directed rounding input",
        ));
    }
    let y = if x == 0.0 {
        -f64::from_bits(1)
    } else if x > 0.0 {
        f64::from_bits(x.to_bits() - 1)
    } else {
        f64::from_bits(x.to_bits() + 1)
    };
    if valid(y) {
        Ok(y)
    } else {
        Err(NativeGroundError::Numerical(
            "hourly directed rounding result",
        ))
    }
}

fn down_add(x: f64, y: f64) -> Result<f64, NativeGroundError> {
    if !valid(x) || !valid(y) {
        return Err(NativeGroundError::Numerical("hourly directed add input"));
    }
    let nearest = x + y;
    if !valid(nearest) {
        return Err(NativeGroundError::Numerical("hourly directed add"));
    }
    next_down(nearest)
}

fn down_mul(x: f64, y: f64) -> Result<f64, NativeGroundError> {
    if !valid(x) || !valid(y) {
        return Err(NativeGroundError::Numerical(
            "hourly directed product input",
        ));
    }
    let nearest = x * y;
    if !valid(nearest) {
        return Err(NativeGroundError::Numerical("hourly directed product"));
    }
    next_down(nearest)
}

fn up_sub(x: f64, y: f64) -> Result<f64, NativeGroundError> {
    if !valid(x) || !valid(y) {
        return Err(NativeGroundError::Numerical(
            "hourly directed subtraction input",
        ));
    }
    let nearest = x - y;
    if !valid(nearest) {
        return Err(NativeGroundError::Numerical("hourly directed subtraction"));
    }
    next_up(nearest)
}

/// The v11 sufficient out-only rejection.  It is deliberately conservative:
/// all directed-rounding operands are checked before their successor operation,
/// and overlap with the canonical computed domain remains inconclusive.
fn out_only_energy_guard(
    state: &NativeGroundState,
    origin: &NativeGroundState,
    lambda: f64,
    p: &NativeGroundParameters,
    edges: &[Edge],
    rates: &[LayerRates],
) -> Result<(), NativeGroundError> {
    if !valid(lambda) || !(0.0..=1.0).contains(&lambda) {
        return Err(NativeGroundError::Numerical("hourly remaining progress"));
    }
    for bound in out_only_energy_bounds(state, origin, lambda, p, edges, rates)? {
        if directed_energy_rejects(&bound) {
            return Err(NativeGroundError::Unsupported(
                "hourly transport energy domain",
            ));
        }
    }
    Ok(())
}

fn directed_energy_rejects(bound: &DirectedEnergyBound) -> bool {
    bound.h_upper < bound.lower
}

/// Computes the complete v11 directed expression before applying its strict
/// comparison.  Keeping the represented operands visible lets regression
/// vectors verify equality/adjacency without reimplementing the guard.
fn out_only_energy_bounds(
    state: &NativeGroundState,
    origin: &NativeGroundState,
    lambda: f64,
    p: &NativeGroundParameters,
    edges: &[Edge],
    rates: &[LayerRates],
) -> Result<Vec<DirectedEnergyBound>, NativeGroundError> {
    if !valid(lambda) || !(0.0..=1.0).contains(&lambda) {
        return Err(NativeGroundError::Numerical("hourly remaining progress"));
    }
    let mut bounds = Vec::new();
    for i in 0..state.soil.len() {
        let rate = rates.get(i).ok_or(NativeGroundError::Invalid(
            "hourly immutable layer-rate dimensions",
        ))?;
        let has_incoming = rate.incoming > 0.0;
        if has_incoming {
            continue;
        }
        let mut outgoing_lower = 0.0;
        for edge in edges.iter().filter(|edge| edge.donor == Some(i)) {
            if !valid(edge.mass) || edge.mass < 0.0 {
                return Err(NativeGroundError::Numerical("hourly outgoing bound mass"));
            }
            outgoing_lower = down_add(outgoing_lower, edge.mass)?.max(0.0);
        }
        if outgoing_lower == 0.0 {
            continue;
        }
        let remaining_lower = down_add(1.0, -lambda)?.max(0.0);
        let withdrawal_mass_lower = down_mul(remaining_lower, outgoing_lower)?.max(0.0);
        let dt_lower = next_down(250.0 - TF)?;
        let sensible_lower = down_mul(CW, dt_lower)?;
        let liquid_h_lower = down_add(LF, sensible_lower)?;
        if !valid(liquid_h_lower) || liquid_h_lower <= 0.0 {
            return Err(NativeGroundError::Numerical(
                "hourly directed liquid enthalpy",
            ));
        }
        let withdrawal_h_lower = down_mul(withdrawal_mass_lower, liquid_h_lower)?;
        let h_upper = up_sub(state.soil[i].enthalpy.as_j_m2(), withdrawal_h_lower)?;
        let incoming = rate.incoming;
        let outgoing = rate.outgoing;
        if !valid(incoming) || !valid(outgoing) {
            return Err(NativeGroundError::Numerical("hourly affine bound rates"));
        }
        let final_mass = origin.soil[i].total_water.as_kg_m2() + rate.net;
        if !valid(final_mass) {
            return Err(NativeGroundError::Numerical("hourly affine bound mass"));
        }
        if final_mass < 0.0 {
            return Err(NativeGroundError::Unsupported(
                "hourly transport plan mass domain",
            ));
        }
        let (lower, _) = soil_enthalpy_bounds(final_mass, p, i)?;
        if !valid(lower) {
            return Err(NativeGroundError::Numerical("hourly canonical lower bound"));
        }
        bounds.push(DirectedEnergyBound {
            layer: i,
            outgoing_lower,
            withdrawal_lower: withdrawal_h_lower,
            h_upper,
            lower,
        });
    }
    Ok(bounds)
}

fn checked_layer_rates(edges: &[Edge], n: usize) -> Result<Vec<LayerRates>, NativeGroundError> {
    let mut rates = vec![
        LayerRates {
            incoming: 0.0,
            outgoing: 0.0,
            net: 0.0
        };
        n
    ];
    for edge in edges {
        if let Some(i) = edge.receiver {
            rates[i].incoming += edge.mass;
        }
        if let Some(i) = edge.donor {
            rates[i].outgoing += edge.mass;
        }
    }
    for rate in &mut rates {
        rate.net = rate.incoming - rate.outgoing;
        if !valid(rate.incoming) || !valid(rate.outgoing) || !valid(rate.net) {
            return Err(NativeGroundError::Numerical("hourly immutable layer rates"));
        }
    }
    Ok(rates)
}

fn reject_negative_final_mass(
    origin: &NativeGroundState,
    rates: &[LayerRates],
) -> Result<(), NativeGroundError> {
    for (i, rate) in rates.iter().enumerate() {
        let final_mass = origin.soil[i].total_water.as_kg_m2() + rate.net;
        if !valid(final_mass) {
            return Err(NativeGroundError::Numerical("hourly affine final mass"));
        }
        if final_mass < 0.0 {
            return Err(NativeGroundError::Unsupported(
                "hourly transport plan mass domain",
            ));
        }
    }
    Ok(())
}

/// V12's conservative necessary consequence of V >= M / `rho_w`.
fn final_pore_guard(
    origin: &NativeGroundState,
    p: &NativeGroundParameters,
    rates: &[LayerRates],
) -> Result<(), NativeGroundError> {
    for (i, rate) in rates.iter().enumerate() {
        let final_mass = origin.soil[i].total_water.as_kg_m2() + rate.net;
        if !valid(final_mass) {
            return Err(NativeGroundError::Numerical("hourly final pore mass"));
        }
        if final_mass < 0.0 {
            continue;
        }
        let mass_low = next_down(final_mass)?.max(0.0);
        let vcap_nearest = p.soil_porosity[i] * p.soil_depth_m[i];
        if !valid(vcap_nearest) {
            return Err(NativeGroundError::Numerical("hourly final pore volume"));
        }
        let v_up = next_up(vcap_nearest)?;
        let capacity_nearest = 1000.0 * v_up;
        if !valid(capacity_nearest) {
            return Err(NativeGroundError::Numerical("hourly final pore capacity"));
        }
        let capacity_up = next_up(capacity_nearest)?;
        if mass_low > capacity_up {
            return Err(NativeGroundError::Unsupported(
                "hourly transport pore domain",
            ));
        }
    }
    Ok(())
}

fn checked_edges(plan: &HourlySoilTransportPlan, n: usize) -> Result<Vec<Edge>, NativeGroundError> {
    plan.edges
        .iter()
        .map(|transfer| match transfer {
            NativeGroundLiquidTransfer::ExternalIngress {
                donor_lineage,
                receiver_layer,
                mass,
                enthalpy,
                donor_temperature,
                caloric_model,
            } => {
                if donor_lineage.is_empty()
                    || *receiver_layer >= n
                    || *caloric_model != NativeGroundLiquidCaloricModel::V1
                    || !(250.0..=320.0).contains(&donor_temperature.as_kelvin())
                {
                    return Err(NativeGroundError::Invalid("hourly ingress lineage"));
                }
                let m = mass.as_kg_m2();
                let h = enthalpy.as_j_m2();
                let expected = m * (LF + CW * (donor_temperature.as_kelvin() - TF));
                let scale = h.abs() + expected.abs();
                if !valid(m)
                    || m <= 0.0
                    || !valid(h)
                    || !valid(expected)
                    || !valid(scale)
                    || (h - expected).abs() > 1e-6 + 1e-8 * scale
                {
                    return Err(NativeGroundError::Invalid("hourly ingress calorics"));
                }
                Ok(Edge {
                    transfer: transfer.clone(),
                    donor: None,
                    receiver: Some(*receiver_layer),
                    mass: m,
                    external_h: Some(h),
                })
            }
            NativeGroundLiquidTransfer::Internal {
                donor_layer,
                receiver_layer,
                donor_lineage,
                receiver_lineage,
                mass,
            } => {
                if donor_lineage.is_empty()
                    || receiver_lineage.is_empty()
                    || donor_layer == receiver_layer
                    || *donor_layer >= n
                    || *receiver_layer >= n
                    || !valid(mass.as_kg_m2())
                    || mass.as_kg_m2() <= 0.0
                {
                    return Err(NativeGroundError::Invalid("hourly internal edge"));
                }
                Ok(Edge {
                    transfer: transfer.clone(),
                    donor: Some(*donor_layer),
                    receiver: Some(*receiver_layer),
                    mass: mass.as_kg_m2(),
                    external_h: None,
                })
            }
            NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer,
                donor_lineage,
                receiver_lineage,
                mass,
            } => {
                if donor_lineage.is_empty()
                    || receiver_lineage.is_empty()
                    || *donor_layer >= n
                    || !valid(mass.as_kg_m2())
                    || mass.as_kg_m2() <= 0.0
                {
                    return Err(NativeGroundError::Invalid("hourly egress edge"));
                }
                Ok(Edge {
                    transfer: transfer.clone(),
                    donor: Some(*donor_layer),
                    receiver: None,
                    mass: mass.as_kg_m2(),
                    external_h: None,
                })
            }
        })
        .collect()
}

fn stage_limit(
    state: &NativeGroundState,
    p: &NativeGroundParameters,
    rates: &[LayerRates],
    remaining: f64,
) -> Result<f64, NativeGroundError> {
    let n = state.soil.len();
    if rates.len() != n {
        return Err(NativeGroundError::Invalid(
            "hourly immutable layer-rate dimensions",
        ));
    }
    let mut limit = remaining.min(900.0 / 3600.0);
    for (i, rate) in rates.iter().enumerate() {
        let (w, _, _) = soil_phase(
            state.soil[i].temperature.as_kelvin(),
            state.soil[i].total_water.as_kg_m2(),
            p,
            i,
        )?;
        if rate.outgoing > rate.incoming {
            let withdrawal_limit = w / (rate.outgoing - rate.incoming);
            limit = limit.min(withdrawal_limit);
        }
        if rate.outgoing > 0.0 {
            let dry = p.soil_depth_m[i]
                * (1.0 - p.soil_porosity[i])
                * p.soil_solid_heat_capacity_j_m3_k[i];
            limit = limit.min(dry / (CW * rate.outgoing));
        }
    }
    Ok(limit)
}

fn euler_stage(
    origin: &NativeGroundState,
    state: &NativeGroundState,
    lambda: f64,
    p: &NativeGroundParameters,
    edges: &[Edge],
    rates: &[LayerRates],
    dl: f64,
) -> Result<EulerResult, NativeGroundError> {
    let n = state.soil.len();
    let mut dh = vec![0.0; n];
    let mut edge_h = vec![0.0; edges.len()];
    let mut melt = vec![0.0; n];
    let mut freeze = vec![0.0; n];
    // Retain finite candidate excursions until every layer's arithmetic has
    // been inspected; a later hard guard must never be erased into support.
    let mut soft_candidate = false;
    for (k, edge) in edges.iter().enumerate() {
        let h = match edge.donor {
            Some(i) => edge.mass * (LF + CW * (state.soil[i].temperature.as_kelvin() - TF)),
            None => edge
                .external_h
                .ok_or(NativeGroundError::Invalid("hourly external H"))?,
        };
        if !valid(h) {
            return Err(NativeGroundError::Numerical("hourly transport energy"));
        }
        edge_h[k] = h * dl;
        if let Some(i) = edge.donor {
            dh[i] -= h * dl;
        }
        if let Some(i) = edge.receiver {
            dh[i] += h * dl;
        }
    }
    let mut post = state.clone();
    for i in 0..n {
        let rate = rates.get(i).ok_or(NativeGroundError::Invalid(
            "hourly immutable layer-rate dimensions",
        ))?;
        let incoming = rate.incoming;
        let outgoing = rate.outgoing;
        // Exact affine M(lambda), not accumulated Euler mass drift.
        let total = origin.soil[i].total_water.as_kg_m2() + (lambda + dl) * rate.net;
        let h = state.soil[i].enthalpy.as_j_m2() + dh[i];
        if !valid(total) || !valid(h) {
            return Err(NativeGroundError::Numerical(
                "hourly transport candidate arithmetic",
            ));
        }
        if total < 0.0 {
            soft_candidate = true;
            continue;
        }
        let (start_w, raw_ice, _) = soil_phase(
            state.soil[i].temperature.as_kelvin(),
            state.soil[i].total_water.as_kg_m2(),
            p,
            i,
        )?;
        if outgoing > incoming && dl * (outgoing - incoming) > start_w {
            soft_candidate = true;
            continue;
        }
        let raw_w = start_w + dl * rate.net;
        let (lower, upper) = soil_enthalpy_bounds(total, p, i)?;
        if h < lower || h > upper {
            soft_candidate = true;
            continue;
        }
        let (t, w, ice) = soil_inverse(h, total, p, i)?;
        let pore = w / 1000.0 + ice / 917.0;
        if !pore.is_finite() || pore > p.soil_porosity[i] * p.soil_depth_m[i] {
            soft_candidate = true;
            continue;
        }
        post.soil[i] = NativeGroundSoilLayer {
            total_water: mass(total)?,
            enthalpy: energy(h)?,
            temperature: temp(t)?,
        };
        melt[i] = (w - raw_w).max(0.0);
        freeze[i] = (raw_w - w).max(0.0);
        let _ = raw_ice; // Raw ice remains unchanged before caloric projection.
    }
    if soft_candidate {
        return Err(NativeGroundError::Unsupported(
            "hourly transport candidate thermal",
        ));
    }
    post.validate(p)?;
    let warm_zero_ice_witness = transport_warm_zero_ice_piece(state, &post, p)?;
    Ok(EulerResult {
        state: post,
        edge_energy: edge_h,
        melt,
        freeze,
        warm_zero_ice_witness,
        #[cfg(test)]
        fine_piece_witnesses: None,
    })
}

fn lte_ok(
    coarse: &EulerResult,
    fine: &NativeGroundState,
    fine_energy: &[f64],
    accepted_energy: &[f64],
    p: &NativeGroundParameters,
    profile: NativeGroundNumericalProfile,
) -> Result<bool, NativeGroundError> {
    for i in 0..fine.soil.len() {
        let (cw, ci, _) = soil_phase(
            coarse.state.soil[i].temperature.as_kelvin(),
            coarse.state.soil[i].total_water.as_kg_m2(),
            p,
            i,
        )?;
        let (fw, fi, _) = soil_phase(
            fine.soil[i].temperature.as_kelvin(),
            fine.soil[i].total_water.as_kg_m2(),
            p,
            i,
        )?;
        for (a, b, abs) in [
            (
                coarse.state.soil[i].total_water.as_kg_m2(),
                fine.soil[i].total_water.as_kg_m2(),
                profile.mass_abs,
            ),
            (
                coarse.state.soil[i].enthalpy.as_j_m2(),
                fine.soil[i].enthalpy.as_j_m2(),
                profile.energy_abs,
            ),
            (cw, fw, profile.mass_abs),
            (ci, fi, profile.mass_abs),
        ] {
            if (a - b).abs() > abs + profile.relative * a.abs().max(b.abs()) {
                return Ok(false);
            }
        }
    }
    if coarse.edge_energy.len() != fine_energy.len() || fine_energy.len() != accepted_energy.len() {
        return Err(NativeGroundError::Invalid(
            "hourly transport LTE dimensions",
        ));
    }
    for ((coarse_increment, fine_increment), accepted) in coarse
        .edge_energy
        .iter()
        .zip(fine_energy)
        .zip(accepted_energy)
    {
        let a = accepted + coarse_increment;
        let b = accepted + fine_increment;
        if !a.is_finite() || !b.is_finite() {
            return Err(NativeGroundError::Numerical("hourly cumulative energy"));
        }
        if (a - b).abs() > profile.energy_abs + profile.relative * a.abs().max(b.abs()) {
            return Ok(false);
        }
    }
    Ok(true)
}

#[allow(clippy::too_many_lines)] // Every uncancelled layer/phase/system operand remains visible for audit.
fn transport_closure(
    pre: &NativeGroundState,
    post: &NativeGroundState,
    p: &NativeGroundParameters,
    edges: &[Edge],
    receipts: &[HourlySoilTransportEdgeReceipt],
    melt: &[f64],
    freeze: &[f64],
) -> Result<HourlySoilTransportClosure, NativeGroundError> {
    let views = edges
        .iter()
        .zip(receipts)
        .map(|(edge, receipt)| TransportClosureEdgeView {
            donor: edge.donor,
            receiver: edge.receiver,
            gross_mass_kg_m2: edge.mass,
            receipt_mass_kg_m2: receipt.mass.as_kg_m2(),
            enthalpy_j_m2: receipt.enthalpy.as_j_m2(),
            donor_debit_enthalpy_j_m2: receipt.donor_debit_enthalpy.map(AreaEnergy::as_j_m2),
            receiver_credit_enthalpy_j_m2: receipt
                .receiver_credit_enthalpy
                .map(AreaEnergy::as_j_m2),
        })
        .collect::<Vec<_>>();
    transport_closure_view(pre, post, p, &views, melt, freeze)
}

#[allow(clippy::too_many_lines)] // Preserves canonical per-layer transport arithmetic.
pub fn transport_closure_view(
    pre: &NativeGroundState,
    post: &NativeGroundState,
    p: &NativeGroundParameters,
    edges: &[TransportClosureEdgeView],
    melt: &[f64],
    freeze: &[f64],
) -> Result<HourlySoilTransportClosure, NativeGroundError> {
    pre.validate(p)?;
    post.validate(p)?;
    if pre.soil.len() != post.soil.len()
        || melt.len() != pre.soil.len()
        || freeze.len() != pre.soil.len()
        || melt
            .iter()
            .chain(freeze)
            .any(|value| !value.is_finite() || *value < 0.0)
    {
        return Err(NativeGroundError::Invalid("hourly transport closure shape"));
    }
    let pre_m: f64 = pre.soil.iter().map(|x| x.total_water.as_kg_m2()).sum();
    let post_m: f64 = post.soil.iter().map(|x| x.total_water.as_kg_m2()).sum();
    let pre_h: f64 = pre.soil.iter().map(|x| x.enthalpy.as_j_m2()).sum();
    let post_h: f64 = post.soil.iter().map(|x| x.enthalpy.as_j_m2()).sum();
    let mut external_m = 0.0;
    let mut external_h = 0.0;
    let mut mass_scale = pre_m.abs() + post_m.abs();
    let mut energy_scale = pre_h.abs() + post_h.abs();
    let mut layer_m = vec![0.0; pre.soil.len()];
    let mut layer_h = vec![0.0; pre.soil.len()];
    let mut layer_mass_scale: Vec<f64> = pre
        .soil
        .iter()
        .zip(&post.soil)
        .map(|(a, b)| a.total_water.as_kg_m2().abs() + b.total_water.as_kg_m2().abs())
        .collect();
    let mut layer_energy_scale: Vec<f64> = pre
        .soil
        .iter()
        .zip(&post.soil)
        .map(|(a, b)| a.enthalpy.as_j_m2().abs() + b.enthalpy.as_j_m2().abs())
        .collect();
    for edge in edges {
        if !edge.gross_mass_kg_m2.is_finite()
            || !edge.receipt_mass_kg_m2.is_finite()
            || !edge.enthalpy_j_m2.is_finite()
            || edge.gross_mass_kg_m2 < 0.0
            || edge.receipt_mass_kg_m2 < 0.0
            || edge.gross_mass_kg_m2.to_bits() != edge.receipt_mass_kg_m2.to_bits()
        {
            return Err(NativeGroundError::Invalid("hourly transport closure edge"));
        }
        mass_scale += edge.receipt_mass_kg_m2.abs();
        energy_scale += edge.enthalpy_j_m2.abs();
        if let Some(i) = edge.donor {
            if i >= pre.soil.len() {
                return Err(NativeGroundError::Invalid("hourly transport closure donor"));
            }
            layer_mass_scale[i] += edge.gross_mass_kg_m2;
            layer_energy_scale[i] += edge.enthalpy_j_m2.abs();
        }
        if let Some(i) = edge.receiver {
            if i >= pre.soil.len() {
                return Err(NativeGroundError::Invalid(
                    "hourly transport closure receiver",
                ));
            }
            layer_mass_scale[i] += edge.gross_mass_kg_m2;
            layer_energy_scale[i] += edge.enthalpy_j_m2.abs();
        }
        let exact_posting = |posting: Option<f64>| {
            posting.is_some_and(|posting| {
                posting.is_finite() && posting.to_bits() == edge.enthalpy_j_m2.to_bits()
            })
        };
        match (edge.donor, edge.receiver) {
            (None, Some(receiver)) => {
                if edge.donor_debit_enthalpy_j_m2.is_some()
                    || !exact_posting(edge.receiver_credit_enthalpy_j_m2)
                {
                    return Err(NativeGroundError::Conservation(
                        "hourly ingress energy receipt",
                    ));
                }
                external_m += edge.gross_mass_kg_m2;
                external_h += edge.enthalpy_j_m2;
                layer_m[receiver] += edge.gross_mass_kg_m2;
                layer_h[receiver] += edge.enthalpy_j_m2;
            }
            (Some(donor), None) => {
                if !exact_posting(edge.donor_debit_enthalpy_j_m2)
                    || edge.receiver_credit_enthalpy_j_m2.is_some()
                {
                    return Err(NativeGroundError::Conservation(
                        "hourly egress energy receipt",
                    ));
                }
                external_m -= edge.gross_mass_kg_m2;
                external_h -= edge.enthalpy_j_m2;
                layer_m[donor] -= edge.gross_mass_kg_m2;
                layer_h[donor] -= edge.enthalpy_j_m2;
            }
            (Some(_), Some(_))
                if !exact_posting(edge.donor_debit_enthalpy_j_m2)
                    || !exact_posting(edge.receiver_credit_enthalpy_j_m2) =>
            {
                return Err(NativeGroundError::Conservation(
                    "hourly internal energy receipt",
                ));
            }
            (Some(donor), Some(receiver)) => {
                layer_m[donor] -= edge.gross_mass_kg_m2;
                layer_m[receiver] += edge.gross_mass_kg_m2;
                layer_h[donor] -= edge.enthalpy_j_m2;
                layer_h[receiver] += edge.enthalpy_j_m2;
            }
            _ => return Err(NativeGroundError::Invalid("hourly edge endpoints")),
        }
    }
    Ok(HourlySoilTransportClosure {
        layer_mass_residuals: post
            .soil
            .iter()
            .zip(&pre.soil)
            .zip(&layer_m)
            .map(|((after, before), expected)| {
                after.total_water.as_kg_m2() - before.total_water.as_kg_m2() - expected
            })
            .collect(),
        layer_energy_residuals: post
            .soil
            .iter()
            .zip(&pre.soil)
            .zip(&layer_h)
            .map(|((after, before), expected)| {
                after.enthalpy.as_j_m2() - before.enthalpy.as_j_m2() - expected
            })
            .collect(),
        liquid_phase_residuals: post
            .soil
            .iter()
            .zip(&pre.soil)
            .zip(&layer_m)
            .zip(melt)
            .zip(freeze)
            .enumerate()
            .map(|(i, ((((after, before), expected), melt), freeze))| {
                let (before_w, _, _) = soil_phase(
                    before.temperature.as_kelvin(),
                    before.total_water.as_kg_m2(),
                    p,
                    i,
                )?;
                let (after_w, _, _) = soil_phase(
                    after.temperature.as_kelvin(),
                    after.total_water.as_kg_m2(),
                    p,
                    i,
                )?;
                Ok(after_w - before_w - expected - melt + freeze)
            })
            .collect::<Result<Vec<_>, NativeGroundError>>()?,
        ice_phase_residuals: post
            .soil
            .iter()
            .zip(&pre.soil)
            .zip(melt)
            .zip(freeze)
            .enumerate()
            .map(|(i, (((after, before), melt), freeze))| {
                let (_, before_i, _) = soil_phase(
                    before.temperature.as_kelvin(),
                    before.total_water.as_kg_m2(),
                    p,
                    i,
                )?;
                let (_, after_i, _) = soil_phase(
                    after.temperature.as_kelvin(),
                    after.total_water.as_kg_m2(),
                    p,
                    i,
                )?;
                Ok(after_i - before_i + melt - freeze)
            })
            .collect::<Result<Vec<_>, NativeGroundError>>()?,
        layer_mass_tolerances: layer_mass_scale
            .into_iter()
            .map(|s| 1e-9 + 1e-8 * s)
            .collect(),
        layer_energy_tolerances: layer_energy_scale
            .into_iter()
            .map(|s| 1e-6 + 1e-8 * s)
            .collect(),
        mass_residual: (post_m - pre_m) - external_m,
        energy_residual: (post_h - pre_h) - external_h,
        mass_tolerance: 1e-9 + 1e-8 * mass_scale,
        energy_tolerance: 1e-6 + 1e-8 * energy_scale,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    thread_local! {
        pub(super) static LOCALIZATION_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        pub(super) static ACCEPTED_FINE_PAIRS: std::cell::RefCell<Vec<[bool; 2]>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    /// Test-local observer scope.  The observer is deliberately restored on
    /// drop so nested tests cannot retain a prior controller's accepted pairs.
    struct AcceptedFinePairScope {
        previous: Vec<[bool; 2]>,
    }

    impl AcceptedFinePairScope {
        fn new() -> Self {
            let previous =
                ACCEPTED_FINE_PAIRS.with(|pairs| std::mem::take(&mut *pairs.borrow_mut()));
            Self { previous }
        }

        fn take() -> Vec<[bool; 2]> {
            ACCEPTED_FINE_PAIRS.with(|pairs| std::mem::take(&mut *pairs.borrow_mut()))
        }
    }

    impl Drop for AcceptedFinePairScope {
        fn drop(&mut self) {
            ACCEPTED_FINE_PAIRS
                .with(|pairs| *pairs.borrow_mut() = std::mem::take(&mut self.previous));
        }
    }

    fn rates(edges: &[Edge], n: usize) -> Vec<LayerRates> {
        checked_layer_rates(edges, n).expect("checked rates")
    }

    fn assert_closure_bits_equal(
        actual: &HourlySoilTransportClosure,
        expected: &HourlySoilTransportClosure,
    ) {
        for (actual, expected) in [
            (&actual.layer_mass_residuals, &expected.layer_mass_residuals),
            (
                &actual.layer_energy_residuals,
                &expected.layer_energy_residuals,
            ),
            (
                &actual.liquid_phase_residuals,
                &expected.liquid_phase_residuals,
            ),
            (&actual.ice_phase_residuals, &expected.ice_phase_residuals),
            (
                &actual.layer_mass_tolerances,
                &expected.layer_mass_tolerances,
            ),
            (
                &actual.layer_energy_tolerances,
                &expected.layer_energy_tolerances,
            ),
        ] {
            assert_eq!(
                actual
                    .iter()
                    .map(|value| value.to_bits())
                    .collect::<Vec<_>>(),
                expected
                    .iter()
                    .map(|value| value.to_bits())
                    .collect::<Vec<_>>()
            );
        }
        for (actual, expected) in [
            (actual.mass_residual, expected.mass_residual),
            (actual.energy_residual, expected.energy_residual),
            (actual.mass_tolerance, expected.mass_tolerance),
            (actual.energy_tolerance, expected.energy_tolerance),
        ] {
            assert_eq!(actual.to_bits(), expected.to_bits());
        }
    }

    fn parameters() -> NativeGroundParameters {
        NativeGroundParameters {
            litter_depth_m: 0.02,
            litter_dry_density_kg_m3: 100.0,
            litter_specific_heat_j_kg_k: 1500.0,
            soil_depth_m: vec![0.2, 0.2],
            soil_porosity: vec![0.45; 2],
            soil_solid_heat_capacity_j_m3_k: vec![2.0e6; 2],
            soil_suction_m: vec![0.2; 2],
            soil_b: vec![4.0; 2],
            soil_solid_k_w_m_k: vec![2.5; 2],
            soil_dry_k_w_m_k: vec![0.2; 2],
        }
    }
    fn state(ts: [f64; 2], ms: [f64; 2]) -> NativeGroundState {
        let p = parameters();
        state_for(&p, ts, ms)
    }
    fn state_for(p: &NativeGroundParameters, ts: [f64; 2], ms: [f64; 2]) -> NativeGroundState {
        project_native_ground_seed(
            p,
            &NativeGroundSeed {
                litter_enthalpy: energy(0.0).expect("energy"),
                litter_raw_liquid: mass(0.0).expect("mass"),
                litter_raw_ice: mass(0.0).expect("mass"),
                soil_total_water: ms.into_iter().map(|m| mass(m).expect("mass")).collect(),
                soil_enthalpy: ts
                    .into_iter()
                    .zip(ms)
                    .enumerate()
                    .map(|(i, (t, m))| {
                        energy(soil_phase(t, m, p, i).expect("phase").2).expect("energy")
                    })
                    .collect(),
            },
        )
        .expect("state")
    }
    fn state_vec(p: &NativeGroundParameters, ts: &[f64], ms: &[f64]) -> NativeGroundState {
        project_native_ground_seed(
            p,
            &NativeGroundSeed {
                litter_enthalpy: energy(0.0).expect("energy"),
                litter_raw_liquid: mass(0.0).expect("mass"),
                litter_raw_ice: mass(0.0).expect("mass"),
                soil_total_water: ms.iter().map(|&m| mass(m).expect("mass")).collect(),
                soil_enthalpy: ts
                    .iter()
                    .zip(ms)
                    .enumerate()
                    .map(|(i, (&t, &m))| {
                        energy(soil_phase(t, m, p, i).expect("phase").2).expect("energy")
                    })
                    .collect(),
            },
        )
        .expect("state")
    }
    fn ingress(layer: usize, m: f64, t: f64) -> NativeGroundLiquidTransfer {
        NativeGroundLiquidTransfer::ExternalIngress {
            donor_lineage: "external".into(),
            receiver_layer: layer,
            mass: mass(m).expect("mass"),
            enthalpy: energy(m * (LF + CW * (t - TF))).expect("energy"),
            donor_temperature: temp(t).expect("temp"),
            caloric_model: NativeGroundLiquidCaloricModel::V1,
        }
    }

    fn ingress_with_excess(
        layer: usize,
        m: f64,
        t: f64,
        excess: f64,
    ) -> NativeGroundLiquidTransfer {
        NativeGroundLiquidTransfer::ExternalIngress {
            donor_lineage: "external-excess".into(),
            receiver_layer: layer,
            mass: mass(m).expect("mass"),
            enthalpy: energy(m * (LF + CW * (t - TF)) + excess).expect("energy"),
            donor_temperature: temp(t).expect("temp"),
            caloric_model: NativeGroundLiquidCaloricModel::V1,
        }
    }

    #[test]
    fn constant_mass_warm_witness_uses_evolving_temperature() {
        let mut p = parameters();
        p.soil_depth_m[0] = 0.3; // Test-only capacity: 135 kg m^-2.
        let pre = state_for(&p, [280.0, 280.0], [100.0, 20.0]);
        let report = advance_hourly_soil_transport(
            &pre,
            &p,
            NativeGroundNumericalProfile::practical(),
            &HourlySoilTransportPlan {
                edges: vec![
                    ingress(0, 1.0, 300.0),
                    NativeGroundLiquidTransfer::ExternalEgress {
                        donor_layer: 0,
                        donor_lineage: "soil".into(),
                        receiver_lineage: "out".into(),
                        mass: mass(1.0).expect("mass"),
                    },
                ],
            },
        )
        .expect("transport");
        let dry =
            p.soil_depth_m[0] * (1.0 - p.soil_porosity[0]) * p.soil_solid_heat_capacity_j_m3_k[0];
        let expected = 300.0 + (280.0 - 300.0) * (-CW / (dry + CW * 100.0)).exp();
        assert!((report.poststate.soil[0].temperature.as_kelvin() - expected).abs() < 0.03);
        let hin = LF + CW * (300.0 - TF);
        let reconstructed_out =
            hin - (report.poststate.soil[0].enthalpy.as_j_m2() - pre.soil[0].enthalpy.as_j_m2());
        assert!((report.edge_receipts[1].enthalpy.as_j_m2() - reconstructed_out).abs() < 1e-6);
    }

    #[test]
    fn incoming_finances_throughflow_and_receipts_preserve_gross_direction() {
        let p = parameters();
        let pre = state([280.0, 280.0], [0.1, 20.0]);
        let report = advance_hourly_soil_transport(
            &pre,
            &p,
            NativeGroundNumericalProfile::practical(),
            &HourlySoilTransportPlan {
                edges: vec![
                    ingress(0, 2.0, 280.0),
                    NativeGroundLiquidTransfer::ExternalEgress {
                        donor_layer: 0,
                        donor_lineage: "soil".into(),
                        receiver_lineage: "out".into(),
                        mass: mass(2.0).expect("mass"),
                    },
                ],
            },
        )
        .expect("throughflow");
        assert!((report.poststate.soil[0].total_water.as_kg_m2() - 0.1).abs() < 1e-10);
        assert_eq!(report.edge_receipts.len(), 2);
        assert!(report.edge_receipts[1].donor_debit_enthalpy.is_some());
    }

    #[test]
    fn checked_rate_net_controls_raw_phase_for_ordered_multiedges() {
        let p = parameters();
        let pre = state([280.0, 280.0], [1e-17, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![
                ingress(0, 1.0, 280.0),
                ingress(0, 1e-16, 280.0),
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil".into(),
                    receiver_lineage: "out".into(),
                    mass: mass(1.0).expect("mass"),
                },
            ],
        };
        let edges = checked_edges(&plan, pre.soil.len()).expect("edges");
        let rates = rates(&edges, pre.soil.len());
        let dl = 0.1;
        let obsolete_per_edge_dm: f64 = (1.0 * dl + 1e-16 * dl) - 1.0 * dl;
        assert_ne!(obsolete_per_edge_dm.to_bits(), 0.0_f64.to_bits());
        assert_eq!(rates[0].incoming.to_bits(), 1.0_f64.to_bits());
        assert_eq!(rates[0].outgoing.to_bits(), 1.0_f64.to_bits());
        assert_eq!(rates[0].net.to_bits(), 0.0_f64.to_bits());
        let result =
            euler_stage(&pre, &pre, 0.0, &p, &edges, &rates, dl).expect("checked-rate stage");
        assert_eq!(result.state.soil[0].total_water, pre.soil[0].total_water);
        assert_eq!(result.melt[0].to_bits(), 0.0_f64.to_bits());
        assert_eq!(result.freeze[0].to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn v11_out_only_energy_domain_witness_is_atomic() {
        let p = parameters();
        let pre = state([260.0, 280.0], [20.0, 20.0]);
        let (_, pre_ice, _) = soil_phase(260.0, 20.0, &p, 0).expect("phase");
        assert!(pre_ice > 0.0);
        let plan = HourlySoilTransportPlan {
            edges: vec![NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer: 0,
                donor_lineage: "soil".into(),
                receiver_lineage: "out".into(),
                mass: mass(15.0).expect("mass"),
            }],
        };
        let error = advance_hourly_soil_transport(
            &pre,
            &p,
            NativeGroundNumericalProfile::practical(),
            &plan,
        )
        .expect_err("v11 directed energy-domain rejection");
        assert!(
            matches!(
                error,
                NativeGroundError::Unsupported("hourly transport energy domain")
            ),
            "{error:?}"
        );
        assert_eq!(pre, state([260.0, 280.0], [20.0, 20.0]));
    }

    #[test]
    fn v12_final_pore_proof_rejects_strict_excess_and_keeps_equality_control() {
        let p = parameters();
        let pre = state([280.0, 280.0], [89.0, 20.0]);
        let excess = HourlySoilTransportPlan {
            edges: vec![ingress(0, 1.3, 280.0)],
        };
        assert!(matches!(
            advance_hourly_soil_transport(
                &pre,
                &p,
                NativeGroundNumericalProfile::practical(),
                &excess
            ),
            Err(NativeGroundError::Unsupported(
                "hourly transport pore domain"
            ))
        ));
        let control = HourlySoilTransportPlan {
            edges: vec![ingress(0, 1.0, 280.0)],
        };
        assert!(
            final_pore_guard(
                &pre,
                &p,
                &checked_layer_rates(
                    &checked_edges(&control, pre.soil.len()).expect("edges"),
                    pre.soil.len()
                )
                .expect("rates"),
            )
            .is_ok()
        );
    }

    #[test]
    fn exact_first_half_outward_contact_is_consumed_without_relocalization() {
        let p = parameters();
        for delta in [1.0e-7, 1.1e-7, 1.2e-7] {
            let pre = state([320.0 - delta, 280.0], [20.0, 20.0]);
            let (_, upper) = soil_enthalpy_bounds(20.0, &p, 0).expect("bounds");
            let donor_h = 200.0 * (LF + CW * (pre.soil[0].temperature.as_kelvin() - TF));
            let seed_h = donor_h + (upper - pre.soil[0].enthalpy.as_j_m2()) / 0.125;
            let mut supplied_h = seed_h;
            for _ in 0..16 {
                supplied_h = next_down(supplied_h).expect("adjacent finite H");
            }
            let mut exercised = false;
            // Select only on exact canonical first-half membership, never on
            // the controller's answer. Every candidate retains supplied H.
            for _ in 0..33 {
                let mut input = ingress(0, 200.0, 320.0);
                if let NativeGroundLiquidTransfer::ExternalIngress { enthalpy, .. } = &mut input {
                    *enthalpy = energy(supplied_h).expect("supplied H");
                }
                let plan = HourlySoilTransportPlan {
                    edges: vec![
                        input,
                        NativeGroundLiquidTransfer::ExternalEgress {
                            donor_layer: 0,
                            donor_lineage: "soil".into(),
                            receiver_lineage: "out".into(),
                            mass: mass(200.0).expect("mass"),
                        },
                    ],
                };
                let edges = checked_edges(&plan, 2).expect("within existing caloric allowance");
                let fixed = rates(&edges, 2);
                if let Ok(first) = euler_stage(&pre, &pre, 0.0, &p, &edges, &fixed, 0.125) {
                    if first.state.soil[0].enthalpy.as_j_m2().to_bits() == upper.to_bits() {
                        let endpoint =
                            boundary_at_admitted_endpoint(&first.state, &p, &edges, &fixed)
                                .expect("classification")
                                .expect("strict outward contact");
                        assert!(matches!(endpoint.boundary, TransportBoundary::ThermalUpper));
                        assert!(endpoint.signed_tendency > 0.0);
                        let fine = replay_fine(&pre, &pre, 0.0, &p, &edges, &fixed, 0.25);
                        let TransportStageOutcome::Boundary(evidence, _) = fine else {
                            panic!("actual first-half contact must stop dependent half");
                        };
                        let prefix = evidence[0].completed_prefix.as_ref().expect("first half");
                        assert_eq!(prefix.state, first.state);
                        assert_eq!(prefix.edge_energy, first.edge_energy);
                        assert_eq!(evidence[0].fine_offset.to_bits(), 0.125_f64.to_bits());
                        LOCALIZATION_CALLS.with(|count| count.set(0));
                        let result = advance_hourly_soil_transport(
                            &pre,
                            &p,
                            NativeGroundNumericalProfile::practical(),
                            &plan,
                        );
                        assert!(
                            matches!(
                                result,
                                Err(NativeGroundError::Unsupported("hourly transport boundary"))
                            ),
                            "actual admitted contact was not consumed: {result:?}"
                        );
                        LOCALIZATION_CALLS.with(|count| {
                            assert_eq!(
                                count.get(),
                                0,
                                "an admitted outward endpoint needs no new localization"
                            );
                        });
                        exercised = true;
                        break;
                    }
                }
                supplied_h = next_up(supplied_h).expect("adjacent finite H");
            }
            assert!(exercised, "must exercise exact first-half membership");
        }
    }

    #[test]
    fn v12_warm_first_half_crossing_is_localized_from_fine_evidence() {
        let p = parameters();
        let pre = state([320.0 - 1.0e-8, 280.0], [20.0, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![
                ingress_with_excess(0, 200.0, 320.0, 0.2),
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil".into(),
                    receiver_lineage: "out".into(),
                    mass: mass(200.0).expect("mass"),
                },
            ],
        };
        assert!(matches!(
            advance_hourly_soil_transport(
                &pre,
                &p,
                NativeGroundNumericalProfile::practical(),
                &plan
            ),
            Err(NativeGroundError::Unsupported("hourly transport boundary"))
        ));
    }

    #[test]
    fn v12_warm_second_half_crossing_retains_the_first_fine_prefix() {
        let p = parameters();
        let pre = state([320.0 - 1.5e-7, 280.0], [20.0, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![
                ingress_with_excess(0, 200.0, 320.0, 0.2),
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil".into(),
                    receiver_lineage: "out".into(),
                    mass: mass(200.0).expect("mass"),
                },
            ],
        };
        let _scope = AcceptedFinePairScope::new();
        assert!(matches!(
            advance_hourly_soil_transport(
                &pre,
                &p,
                NativeGroundNumericalProfile::practical(),
                &plan,
            ),
            Err(NativeGroundError::Unsupported("hourly transport boundary"))
        ));
        assert!(
            AcceptedFinePairScope::take().is_empty(),
            "localized/rejected work cannot publish pairs"
        );
        let edges = checked_edges(&plan, pre.soil.len()).expect("edges");
        let first = euler_stage(
            &pre,
            &pre,
            0.0,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
            0.125,
        )
        .expect("first prefix");
        assert!(matches!(
            stage_outcome(
                &pre,
                &first.state,
                0.125,
                0.125,
                &p,
                &edges,
                &rates(&edges, pre.soil.len()),
                euler_stage(&pre, &first.state, 0.125, &p, &edges, &rates(&edges, pre.soil.len()), 0.125),
            ),
            TransportStageOutcome::Boundary(ref evidence, _)
                if evidence.iter().any(|e| matches!(e.boundary, TransportBoundary::ThermalUpper))
        ));
        let bracket = localize_boundary(
            &pre,
            &pre,
            0.0,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
            0.25,
        )
        .expect("joint second-half bracket");
        assert!(bracket.right - bracket.left <= 1.0e-6 / NATIVE_HOURLY_SUPPORT_S);
        let refreshed = replay_fine(
            &pre,
            &pre,
            0.0,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
            bracket.right,
        );
        let witness = fine_boundary_only(&TransportStageOutcome::Support(Vec::new()), &refreshed)
            .into_iter()
            .find(|e| matches!(e.boundary, TransportBoundary::ThermalUpper))
            .expect("refreshed upper witness");
        let prefix = witness
            .completed_prefix
            .expect("refreshed second-half prefix");
        assert!(witness.fine_offset < 0.125);
        assert_eq!(prefix.edge_energy.len(), edges.len());
    }

    #[test]
    fn v12_competing_warm_crossings_do_not_depend_on_layer_iteration_order() {
        let p = parameters();
        let pre = state([320.0 - 4.0e-8, 320.0 - 1.0e-8], [20.0, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![
                ingress_with_excess(0, 200.0, 320.0, 0.2),
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil-0".into(),
                    receiver_lineage: "out-0".into(),
                    mass: mass(200.0).expect("mass"),
                },
                ingress_with_excess(1, 200.0, 320.0, 0.2),
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 1,
                    donor_lineage: "soil-1".into(),
                    receiver_lineage: "out-1".into(),
                    mass: mass(200.0).expect("mass"),
                },
            ],
        };
        let edges = checked_edges(&plan, pre.soil.len()).expect("edges");
        let outcome = stage_outcome(
            &pre,
            &pre,
            0.0,
            0.125,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
            euler_stage(
                &pre,
                &pre,
                0.0,
                &p,
                &edges,
                &rates(&edges, pre.soil.len()),
                0.125,
            ),
        );
        assert!(matches!(
            outcome,
            TransportStageOutcome::Boundary(ref evidence, _)
                if evidence.iter().any(|e| e.layer == 1 && matches!(e.boundary, TransportBoundary::ThermalUpper))
        ));
        let bracket = localize_boundary(
            &pre,
            &pre,
            0.0,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
            0.25,
        )
        .expect("joint competing bracket");
        assert!(bracket.right - bracket.left <= 1.0e-6 / NATIVE_HOURLY_SUPPORT_S);
        let refreshed = replay_fine(
            &pre,
            &pre,
            0.0,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
            bracket.right,
        );
        let selected = fine_boundary_only(&TransportStageOutcome::Support(Vec::new()), &refreshed)
            .into_iter()
            .find(|e| e.layer == 1 && matches!(e.boundary, TransportBoundary::ThermalUpper))
            .expect("earliest layer-one witness");
        assert!(selected.left_margin > 0.0 && selected.right_margin < 0.0);
        assert!(matches!(
            advance_hourly_soil_transport(
                &pre,
                &p,
                NativeGroundNumericalProfile::practical(),
                &plan
            ),
            Err(NativeGroundError::Unsupported("hourly transport boundary"))
        ));
    }

    #[test]
    fn v12_thermal_membership_uses_conserved_enthalpy_not_cached_temperature() {
        let p = parameters();
        let mut member = state([260.0, 280.0], [20.0, 20.0]);
        let (lower, _) = soil_enthalpy_bounds(20.0, &p, 0).expect("bounds");
        let (cache_t, _, _) = soil_inverse(lower, 20.0, &p, 0).expect("inverse cache");
        member.soil[0].enthalpy = energy(lower).expect("H");
        member.soil[0].temperature = temp(cache_t).expect("cache");
        assert_ne!(cache_t.to_bits(), 250.0_f64.to_bits());
        let plan = HourlySoilTransportPlan {
            edges: vec![NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer: 0,
                donor_lineage: "soil".into(),
                receiver_lineage: "out".into(),
                mass: mass(1.0).expect("mass"),
            }],
        };
        let edges = checked_edges(&plan, member.soil.len()).expect("edges");
        assert!(matches!(
            boundary_at_admitted_endpoint(&member, &p, &edges, &rates(&edges, member.soil.len()))
                .expect("membership"),
            Some(BoundaryEvidence {
                boundary: TransportBoundary::ThermalLower,
                ..
            })
        ));
        let interior = state([260.0, 280.0], [20.0, 20.0]);
        assert!(
            boundary_at_admitted_endpoint(
                &interior,
                &p,
                &edges,
                &rates(&edges, interior.soil.len())
            )
            .expect("interior")
            .is_none()
        );
    }

    #[test]
    fn v12_cold_inverse_failure_remains_hard_before_localization() {
        let p = parameters();
        let pre = state([TF, 280.0], [89.995, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![
                ingress(0, 1.3, 250.0),
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil".into(),
                    receiver_lineage: "out".into(),
                    mass: mass(1.3).expect("mass"),
                },
            ],
        };
        let edges = checked_edges(&plan, pre.soil.len()).expect("edges");
        assert!(matches!(
            euler_stage(
                &pre,
                &pre,
                0.0,
                &p,
                &edges,
                &rates(&edges, pre.soil.len()),
                0.125
            ),
            Err(NativeGroundError::Numerical("soil inversion"))
        ));
        let assessment = candidate_boundary_evidence(
            &pre,
            &pre,
            0.0,
            0.125,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
        );
        assert!(matches!(
            assessment.hard_error,
            Some(NativeGroundError::Numerical("soil inversion"))
        ));
    }

    #[test]
    fn v12_nonlinear_pore_evidence_is_not_an_admitted_state() {
        let p = parameters();
        let pre = state([TF, 280.0], [89.998, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![
                ingress(0, 1.3, 250.0),
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil".into(),
                    receiver_lineage: "out".into(),
                    mass: mass(1.3).expect("mass"),
                },
            ],
        };
        let edges = checked_edges(&plan, pre.soil.len()).expect("edges");
        let assessment = candidate_boundary_evidence(
            &pre,
            &pre,
            0.0,
            0.125,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
        );
        assert!(assessment.evidence.iter().any(|e| e.layer == 0
            && matches!(e.boundary, TransportBoundary::FullPore)
            && e.left_margin > 0.0
            && e.right_margin < 0.0));
        assert!(assessment.hard_error.is_none());
    }

    #[test]
    fn v11_out_only_control_can_melt_more_than_initial_liquid() {
        let p = parameters();
        let pre = state([260.0, 280.0], [20.0, 20.0]);
        let (liquid, _, _) = soil_phase(260.0, 20.0, &p, 0).expect("phase");
        let report = advance_hourly_soil_transport(
            &pre,
            &p,
            NativeGroundNumericalProfile::practical(),
            &HourlySoilTransportPlan {
                edges: vec![NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil".into(),
                    receiver_lineage: "out".into(),
                    mass: mass(10.0).expect("mass"),
                }],
            },
        )
        .expect("ice-bearing v11 control");
        assert!(10.0 > liquid);
        assert!((report.poststate.soil[0].total_water.as_kg_m2() - 10.0).abs() < 1e-9);
    }

    #[test]
    fn v11_incoming_financed_layer_bypasses_out_only_energy_rejection() {
        let p = parameters();
        let pre = state([260.0, 280.0], [20.0, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![
                ingress(0, 1.0, 280.0),
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil".into(),
                    receiver_lineage: "out".into(),
                    mass: mass(15.0).expect("mass"),
                },
            ],
        };
        let edges = checked_edges(&plan, pre.soil.len()).expect("edges");
        assert!(
            out_only_energy_guard(&pre, &pre, 0.0, &p, &edges, &rates(&edges, pre.soil.len()))
                .is_ok()
        );
    }

    #[test]
    fn v11_full_pore_outward_and_inward_are_distinguished() {
        let mut p = parameters();
        // These binary64 values give W / 1000 == phi * dz exactly.
        p.soil_depth_m[0] = 0.25;
        p.soil_porosity[0] = 0.5;
        let pre = state_for(&p, [280.0, 280.0], [125.0, 20.0]);
        assert_eq!(
            (125.0_f64 / 1000.0).to_bits(),
            (p.soil_porosity[0] * p.soil_depth_m[0]).to_bits()
        );
        let outward = checked_edges(
            &HourlySoilTransportPlan {
                edges: vec![ingress(0, 1.0, 280.0)],
            },
            pre.soil.len(),
        )
        .expect("outward");
        let inward = checked_edges(
            &HourlySoilTransportPlan {
                edges: vec![NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil".into(),
                    receiver_lineage: "out".into(),
                    mass: mass(1.0).expect("mass"),
                }],
            },
            pre.soil.len(),
        )
        .expect("inward");
        assert!(matches!(
            boundary_at_admitted_endpoint(&pre, &p, &outward, &rates(&outward, pre.soil.len()))
                .expect("outward classify"),
            Some(BoundaryEvidence {
                boundary: TransportBoundary::FullPore,
                ..
            })
        ));
        assert!(
            boundary_at_admitted_endpoint(&pre, &p, &inward, &rates(&inward, pre.soil.len()))
                .expect("inward classify")
                .is_none()
        );
    }

    #[test]
    fn v11_actual_out_only_bound_is_strict_at_equality_and_adjacent_values() {
        let p = parameters();
        let pre = state([260.0, 280.0], [20.0, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer: 0,
                donor_lineage: "soil".into(),
                receiver_lineage: "out".into(),
                mass: mass(10.0).expect("mass"),
            }],
        };
        let edges = checked_edges(&plan, pre.soil.len()).expect("edges");
        let bound =
            out_only_energy_bounds(&pre, &pre, 0.0, &p, &edges, &rates(&edges, pre.soil.len()))
                .expect("directed bound")
                .into_iter()
                .next()
                .expect("out-only layer");
        assert_eq!(bound.layer, 0);
        // Find represented current enthalpies for which the production
        // `up(fl(H-withdrawalL))` expression is equal to, or adjacent to, the
        // canonical lower bound.  These are then sent through the actual
        // guard; changing its `<` to `<=` would fail this regression.
        let seed = bound.lower + bound.withdrawal_lower;
        let mut candidates = Vec::new();
        let mut h = seed;
        for _ in 0..128 {
            candidates.push(h);
            h = next_down(h).expect("finite predecessor");
        }
        let mut h = next_up(seed).expect("finite successor");
        for _ in 0..128 {
            candidates.push(h);
            h = next_up(h).expect("finite successor");
        }
        let mut equality = None;
        let mut below = None;
        for h in candidates {
            let mut candidate = pre.clone();
            candidate.soil[0].enthalpy = energy(h).expect("finite H");
            let candidate_bound = out_only_energy_bounds(
                &candidate,
                &pre,
                0.0,
                &p,
                &edges,
                &rates(&edges, pre.soil.len()),
            )
            .expect("candidate bound")
            .into_iter()
            .next()
            .expect("out-only layer");
            if candidate_bound.h_upper.to_bits() == candidate_bound.lower.to_bits() {
                equality = Some(candidate.clone());
            }
            if candidate_bound.h_upper.to_bits()
                == next_down(candidate_bound.lower)
                    .expect("adjacent below")
                    .to_bits()
            {
                below = Some(candidate);
            }
        }
        let equality = equality.expect("represented equality witness");
        let below = below.expect("represented adjacent rejection witness");
        assert!(
            out_only_energy_guard(
                &equality,
                &pre,
                0.0,
                &p,
                &edges,
                &rates(&edges, pre.soil.len())
            )
            .is_ok()
        );
        assert!(matches!(
            out_only_energy_guard(
                &below,
                &pre,
                0.0,
                &p,
                &edges,
                &rates(&edges, pre.soil.len())
            ),
            Err(NativeGroundError::Unsupported(
                "hourly transport energy domain"
            ))
        ));
        assert!(bound.withdrawal_lower > 0.0 && bound.outgoing_lower > 0.0);
    }

    #[test]
    fn v11_lower_all_liquid_phase_uses_actual_branch_without_a_temperature_switch() {
        let p = parameters();
        let mut pre = state([250.0, 280.0], [0.01, 20.0]);
        let (w, ice, _) = soil_phase(250.0, 0.01, &p, 0).expect("canonical phase");
        assert_eq!(w.to_bits(), 0.01_f64.to_bits());
        assert_eq!(ice.to_bits(), 0.0_f64.to_bits());
        // The classifier is an exact-boundary predicate.  Seed the same
        // canonical caloric point without the inverse's bracket midpoint.
        pre.soil[0].temperature = temp(250.0).expect("temperature");
        pre.soil[0].enthalpy =
            energy(soil_phase(250.0, 0.01, &p, 0).expect("phase").2).expect("enthalpy");
        let h_l = LF + CW * (250.0 - TF);
        let edge = Edge {
            transfer: ingress(0, 0.001, 250.0),
            donor: None,
            receiver: Some(0),
            mass: 1.0,
            // This makes b-H_l*a negative.  The witness intentionally enters
            // the private classifier after checked ingress provenance, because
            // valid external packet temperatures cannot be below 250 K.
            external_h: Some(h_l - 1.0),
        };
        assert!(matches!(
            boundary_at_admitted_endpoint(
                &pre,
                &p,
                std::slice::from_ref(&edge),
                &rates(std::slice::from_ref(&edge), pre.soil.len())
            )
            .expect("actual all-liquid lower branch"),
            Some(BoundaryEvidence {
                boundary: TransportBoundary::ThermalLower,
                ..
            })
        ));
    }

    #[test]
    fn v11_multiedge_directed_energy_guard_is_below_independent_represented_sum() {
        let p = parameters();
        let pre = state([260.0, 280.0], [20.0, 20.0]);
        let tiny = f64::from_bits(0x3ca0_0000_0000_0000); // 2^-53.
        let plan = HourlySoilTransportPlan {
            edges: vec![
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil".into(),
                    receiver_lineage: "out-a".into(),
                    mass: mass(10.0).expect("mass"),
                },
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil".into(),
                    receiver_lineage: "out-b".into(),
                    mass: mass(tiny).expect("mass"),
                },
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil".into(),
                    receiver_lineage: "out-c".into(),
                    mass: mass(tiny).expect("mass"),
                },
            ],
        };
        let edges = checked_edges(&plan, pre.soil.len()).expect("edges");
        let bound =
            out_only_energy_bounds(&pre, &pre, 0.0, &p, &edges, &rates(&edges, pre.soil.len()))
                .expect("bound")
                .into_iter()
                .next()
                .expect("out-only layer");
        // Independent exact reference: all three represented inputs are exact
        // multiples of 2^-53.  Ordinary binary64 addition loses both tiny
        // edges; the directed recurrence must remain below their represented
        // exact sum rather than silently use that rounded aggregate.
        let scale = 1_u128 << 53;
        let represented = 10_u128 * scale + 2;
        let ordinary = 10.0 + tiny + tiny;
        assert_eq!(ordinary.to_bits(), 10.0_f64.to_bits());
        assert_eq!(represented - 10_u128 * scale, 2);
        assert!(bound.outgoing_lower < ordinary);
        // The actual guard traverses every immutable edge; this remains an
        // inconclusive feasible control, not an ordinary-rounded rejection.
        assert!(
            out_only_energy_guard(&pre, &pre, 0.0, &p, &edges, &rates(&edges, pre.soil.len()))
                .is_ok()
        );
    }

    #[test]
    fn v12_nearest_pore_product_overflow_is_hard() {
        let mut p = parameters();
        p.soil_depth_m[0] = 1e308;
        p.soil_porosity[0] = 0.5;
        p.soil_solid_heat_capacity_j_m3_k[0] = 1e-300;
        let pre = state_for(&p, [280.0, 280.0], [20.0, 20.0]);
        let rates = vec![
            LayerRates {
                incoming: 0.0,
                outgoing: 0.0,
                net: 0.0
            };
            2
        ];
        assert!(matches!(
            final_pore_guard(&pre, &p, &rates),
            Err(NativeGroundError::Numerical("hourly final pore capacity"))
        ));
    }

    #[test]
    fn v11_individual_outgoing_sum_overflow_is_hard() {
        let p = parameters();
        let pre = state([260.0, 280.0], [20.0, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "a".into(),
                    receiver_lineage: "out".into(),
                    mass: mass(1e308).expect("mass"),
                },
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "b".into(),
                    receiver_lineage: "out".into(),
                    mass: mass(1e308).expect("mass"),
                },
            ],
        };
        let edges = checked_edges(&plan, pre.soil.len()).expect("finite edges");
        let probe_rates = vec![
            LayerRates {
                incoming: 0.0,
                outgoing: 0.0,
                net: 0.0
            };
            pre.soil.len()
        ];
        let error = out_only_energy_bounds(&pre, &pre, 0.0, &p, &edges, &probe_rates)
            .expect_err("overflow");
        assert!(
            matches!(error, NativeGroundError::Numerical(_)),
            "{error:?}"
        );
    }

    #[test]
    fn v11_kink_outgoing_branches_and_tangent_match_independent_derivatives() {
        let p = parameters();
        let (curve_water, _, _) = soil_phase(260.0, 1_000.0, &p, 0).expect("curve");
        let (w, ice, _) = soil_phase(260.0, curve_water, &p, 0).expect("kink phase");
        assert_eq!(w.to_bits(), curve_water.to_bits());
        assert_eq!(ice.to_bits(), 0.0_f64.to_bits());
        let dry =
            p.soil_depth_m[0] * (1.0 - p.soil_porosity[0]) * p.soil_solid_heat_capacity_j_m3_k[0];
        let w_t = w * TF / (p.soil_b[0] * 260.0 * (TF - 260.0));
        let h_l = LF + CW * (260.0 - TF);
        let h_i = CI * (260.0 - TF);
        let h_t_liquid = dry + CW * curve_water;
        // Signed Wcurve-M tendencies select liquid, ice, and the required
        // tangent-inconclusive liquid branch respectively.  a=-1 is an
        // outgoing-mass direction in all three witnesses.
        for (crossing, expected_liquid) in [(1.0, true), (-1.0, false), (0.0, true)] {
            let a = -1.0;
            let t_liquid = (a + crossing) / w_t;
            let b = h_l * a + h_t_liquid * t_liquid;
            let got = transport_boundary_derivatives(
                TransportDerivativeInput {
                    t: 260.0,
                    m: curve_water,
                    w,
                    ice,
                    a,
                    b,
                },
                &p,
                0,
            )
            .expect("production derivative");
            assert_eq!(got.all_liquid, expected_liquid);
            if expected_liquid {
                assert!((got.temperature - t_liquid).abs() < 1e-12);
                assert_eq!(got.liquid.to_bits(), a.to_bits());
            } else {
                let h_t_ice = dry + CI * curve_water + (CW - CI) * w + (h_l - h_i) * w_t;
                let expected_t = (b - h_i * a) / h_t_ice;
                assert!((got.temperature - expected_t).abs() < 1e-12);
                assert!((got.liquid - w_t * expected_t).abs() < 1e-12);
            }
            let expected_pore = a / 917.0 + (1.0 / 1000.0 - 1.0 / 917.0) * got.liquid;
            assert!((got.pore - expected_pore).abs() < 1e-18);
        }
    }

    #[test]
    fn v11_upper_temperature_outward_and_inward_use_variable_mass_sign() {
        let p = parameters();
        let m = 20.0;
        let (w, ice, _) = soil_phase(320.0, m, &p, 0).expect("phase");
        let h_max_m = LF + CW * (320.0 - TF);
        for (offset, outward) in [(1.0, true), (-1.0, false)] {
            let a = 1.0;
            let b = h_max_m * a + offset;
            let derivative = transport_boundary_derivatives(
                TransportDerivativeInput {
                    t: 320.0,
                    m,
                    w,
                    ice,
                    a,
                    b,
                },
                &p,
                0,
            )
            .expect("upper derivative");
            let signed = b - derivative.h_m * a;
            assert_eq!(signed > 0.0, outward);
            assert!(derivative.all_liquid);
        }
    }

    #[test]
    fn euler_stage_later_hard_guard_survives_earlier_real_soft_candidate() {
        let mut p = parameters();
        // Layer zero exhausts liquid during this whole-stage candidate and is
        // a real finite support excursion.  Layer one then reaches its lower
        // caloric bound with NaN suction, a hard owner arithmetic failure.
        p.soil_suction_m[1] = f64::NAN;
        let pre = state([280.0, 280.0], [20.0, 20.0]);
        let edge = Edge {
            transfer: NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer: 0,
                donor_lineage: "soil".into(),
                receiver_lineage: "out".into(),
                mass: mass(30.0).expect("mass"),
            },
            donor: Some(0),
            receiver: None,
            mass: 30.0,
            external_h: None,
        };
        let Err(error) = euler_stage(
            &pre,
            &pre,
            0.0,
            &p,
            std::slice::from_ref(&edge),
            &rates(std::slice::from_ref(&edge), pre.soil.len()),
            1.0,
        ) else {
            panic!("later hard guard must not become support");
        };
        assert!(matches!(
            error,
            NativeGroundError::Numerical("soil freezing curve")
        ));
        let assessment = candidate_boundary_evidence(
            &pre,
            &pre,
            0.0,
            1.0,
            &p,
            std::slice::from_ref(&edge),
            &rates(std::slice::from_ref(&edge), pre.soil.len()),
        );
        assert!(matches!(
            assessment.hard_error,
            Some(NativeGroundError::Numerical("soil freezing curve"))
        ));
        let raw = assessment
            .support
            .first()
            .expect("raw-liquid support witness");
        assert_eq!(raw.layer, 0);
        assert!(raw.signed_rate < 0.0 && raw.left_margin > 0.0 && raw.right_margin < 0.0);
        assert_eq!(raw.admitted_stage_start.to_bits(), 0.0_f64.to_bits());
        assert_eq!(raw.fine_offset.to_bits(), 0.0_f64.to_bits());
        assert!(raw.completed_prefix.is_none());
    }

    #[test]
    fn second_half_inverse_failure_preserves_completed_replay_even_without_crossings() {
        let p = parameters();
        let pre = state([TF, 280.0], [89.995, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![
                ingress(0, 1.3, 250.0),
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil".into(),
                    receiver_lineage: "out".into(),
                    mass: mass(1.3).expect("mass"),
                },
            ],
        };
        let edges = checked_edges(&plan, 2).expect("edges");
        let mut exercised = 0;
        // Canonical cold inverse control across the retained controller's
        // halved supports. This checks propagation, never relaxes inversion.
        for proposal in [0.25, 0.125, 0.0625, 0.03125, 0.015_625] {
            let half = proposal * 0.5;
            let Ok(first) = euler_stage(
                &pre,
                &pre,
                0.0,
                &p,
                &edges,
                &rates(&edges, pre.soil.len()),
                half,
            ) else {
                continue;
            };
            let Err(NativeGroundError::Numerical("soil inversion")) = euler_stage(
                &pre,
                &first.state,
                half,
                &p,
                &edges,
                &rates(&edges, pre.soil.len()),
                half,
            ) else {
                continue;
            };
            let TransportStageOutcome::Guard {
                error,
                completed_prefix,
                fine_offset,
                ..
            } = replay_fine(
                &pre,
                &pre,
                0.0,
                &p,
                &edges,
                &rates(&edges, pre.soil.len()),
                proposal,
            )
            else {
                panic!("second-half inverse failure must remain hard");
            };
            assert!(matches!(
                error,
                NativeGroundError::Numerical("soil inversion")
            ));
            assert_eq!(fine_offset.to_bits(), half.to_bits());
            let prefix = completed_prefix.expect("actual completed first half");
            assert_eq!(prefix.state, first.state);
            assert_eq!(prefix.edge_energy, first.edge_energy);
            assert_eq!(prefix.melt, first.melt);
            assert_eq!(prefix.freeze, first.freeze);
            exercised += 1;
        }
        assert!(
            exercised > 0,
            "must execute a second-half hard inverse failure"
        );
    }

    #[test]
    fn second_half_raw_support_retains_actual_replay_prefix() {
        let p = parameters();
        let pre = state([280.0, 280.0], [20.0, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer: 0,
                donor_lineage: "soil".into(),
                receiver_lineage: "out".into(),
                mass: mass(100.0).expect("mass"),
            }],
        };
        let edges = checked_edges(&plan, 2).expect("edges");
        // A direct arithmetic probe: the public final-mass proof rejects this
        // plan earlier. Its first half is valid; its second cannot be seeded
        // into an admitted negative-mass state.
        let first = euler_stage(
            &pre,
            &pre,
            0.0,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
            0.125,
        )
        .expect("first half");
        let outcome = replay_fine(
            &pre,
            &pre,
            0.0,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
            0.25,
        );
        let support = support_payload(&outcome);
        assert_eq!(support.len(), 1);
        let witness = &support[0];
        assert_eq!(witness.layer, 0);
        assert!(witness.left_margin > 0.0 && witness.right_margin < 0.0);
        assert_eq!(witness.admitted_stage_start.to_bits(), 0.125_f64.to_bits());
        assert_eq!(witness.fine_offset.to_bits(), 0.125_f64.to_bits());
        let prefix = witness
            .completed_prefix
            .as_ref()
            .expect("actual first half");
        assert_eq!(prefix.state, first.state);
        assert_eq!(prefix.edge_energy, first.edge_energy);
        assert_eq!(prefix.melt, first.melt);
        assert_eq!(prefix.freeze, first.freeze);
    }

    #[test]
    fn v12_three_layer_later_overflow_retains_layer_zero_crossing() {
        let mut p = parameters();
        for values in [
            &mut p.soil_depth_m,
            &mut p.soil_porosity,
            &mut p.soil_solid_heat_capacity_j_m3_k,
            &mut p.soil_suction_m,
            &mut p.soil_b,
            &mut p.soil_solid_k_w_m_k,
            &mut p.soil_dry_k_w_m_k,
        ] {
            values.push(values[0]);
        }
        let pre = state_vec(&p, &[320.0 - 1.0e-8, 280.0, 280.0], &[20.0, 20.0, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![
                ingress_with_excess(0, 200.0, 320.0, 0.2),
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "l0".into(),
                    receiver_lineage: "out".into(),
                    mass: mass(200.0).expect("mass"),
                },
                NativeGroundLiquidTransfer::Internal {
                    donor_layer: 1,
                    receiver_layer: 2,
                    donor_lineage: "l1".into(),
                    receiver_lineage: "l2".into(),
                    mass: mass(1e308).expect("mass"),
                },
                NativeGroundLiquidTransfer::Internal {
                    donor_layer: 2,
                    receiver_layer: 1,
                    donor_lineage: "l2".into(),
                    receiver_lineage: "l1".into(),
                    mass: mass(1e308).expect("mass"),
                },
            ],
        };
        let edges = checked_edges(&plan, 3).expect("valid immutable inputs");
        let assessment = candidate_boundary_evidence(
            &pre,
            &pre,
            0.0,
            0.125,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
        );
        assert!(
            assessment
                .evidence
                .iter()
                .any(|e| e.layer == 0 && matches!(e.boundary, TransportBoundary::ThermalUpper))
        );
        assert!(matches!(
            assessment.hard_error,
            Some(NativeGroundError::Numerical("hourly crossing energy"))
        ));
        assert!(matches!(
            euler_stage(
                &pre,
                &pre,
                0.0,
                &p,
                &edges,
                &rates(&edges, pre.soil.len()),
                0.125
            ),
            Err(NativeGroundError::Numerical("hourly transport energy"))
        ));
        let outcome = stage_outcome(
            &pre,
            &pre,
            0.0,
            0.125,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
            euler_stage(
                &pre,
                &pre,
                0.0,
                &p,
                &edges,
                &rates(&edges, pre.soil.len()),
                0.125,
            ),
        );
        let TransportStageOutcome::Guard {
            evidence, error, ..
        } = outcome
        else {
            panic!("hard stage must preserve its finite evidence");
        };
        assert!(matches!(error, NativeGroundError::Numerical(_)));
        assert_eq!(evidence.len(), 1);
        assert_eq!(evidence[0].layer, 0, "tainted owners cannot emit witnesses");
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn coarse_fine_elementary_map_keeps_scratch_and_fine_boundary_distinct() {
        let p = parameters();
        let pre = state([260.0, 280.0], [20.0, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer: 0,
                donor_lineage: "soil".into(),
                receiver_lineage: "out".into(),
                mass: mass(10.0).expect("mass"),
            }],
        };
        let edges = checked_edges(&plan, pre.soil.len()).expect("edges");
        // This is an elementary-map discrimination witness: the whole Euler
        // candidate withdraws more than the initially liquid ice-bearing
        // store, while sequential half stages melt sufficient ice and remain
        // admissible.  h=1 exceeds the retained controller's 0.25 cap, so it
        // proves fine-only ownership routing, not a controller-reachable
        // proposal.  The coarse finite excursion remains estimator scratch.
        let coarse_only = stage_outcome(
            &pre,
            &pre,
            0.0,
            1.0,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
            euler_stage(
                &pre,
                &pre,
                0.0,
                &p,
                &edges,
                &rates(&edges, pre.soil.len()),
                1.0,
            ),
        );
        let first = euler_stage(
            &pre,
            &pre,
            0.0,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
            0.5,
        )
        .expect("fine first");
        let fine_complete = stage_outcome(
            &pre,
            &first.state,
            0.5,
            0.5,
            &p,
            &edges,
            &rates(&edges, pre.soil.len()),
            euler_stage(
                &pre,
                &first.state,
                0.5,
                &p,
                &edges,
                &rates(&edges, pre.soil.len()),
                0.5,
            ),
        );
        assert!(matches!(
            coarse_only,
            TransportStageOutcome::Support(_) | TransportStageOutcome::Boundary(_, _)
        ));
        assert!(matches!(fine_complete, TransportStageOutcome::Complete(_)));
        assert!(fine_boundary_only(&coarse_only, &fine_complete).is_empty());
        let zero = state([280.0, 280.0], [0.0, 20.0]);
        let zero_edges = checked_edges(
            &HourlySoilTransportPlan {
                edges: vec![NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil".into(),
                    receiver_lineage: "out".into(),
                    mass: mass(1.0).expect("mass"),
                }],
            },
            zero.soil.len(),
        )
        .expect("zero edges");
        let raw_liquid_support = stage_outcome(
            &zero,
            &zero,
            0.0,
            0.5,
            &p,
            &zero_edges,
            &rates(&zero_edges, zero.soil.len()),
            euler_stage(
                &zero,
                &zero,
                0.0,
                &p,
                &zero_edges,
                &rates(&zero_edges, zero.soil.len()),
                0.5,
            ),
        );
        assert!(matches!(
            raw_liquid_support,
            TransportStageOutcome::Support(_)
        ));
        let support = support_payload(&raw_liquid_support);
        assert_eq!(support.len(), 1);
        assert_eq!(support[0].layer, 0);
        assert!(support[0].signed_rate < 0.0);
        assert_eq!(support[0].left_margin.to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn exact_zero_liquid_outward_boundary_is_typed_infeasible() {
        let p = parameters();
        let pre = state([280.0, 280.0], [0.0, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer: 0,
                donor_lineage: "soil".into(),
                receiver_lineage: "out".into(),
                mass: mass(1.0).expect("mass"),
            }],
        };
        assert!(matches!(
            advance_hourly_soil_transport(
                &pre,
                &p,
                NativeGroundNumericalProfile::practical(),
                &plan
            ),
            Err(NativeGroundError::Unsupported(_))
        ));
        assert_eq!(pre, state([280.0, 280.0], [0.0, 20.0]));
    }

    #[test]
    fn internal_debit_and_credit_are_the_same_integral() {
        let p = parameters();
        let pre = state([290.0, 275.0], [20.0, 20.0]);
        let report = advance_hourly_soil_transport(
            &pre,
            &p,
            NativeGroundNumericalProfile::practical(),
            &HourlySoilTransportPlan {
                edges: vec![NativeGroundLiquidTransfer::Internal {
                    donor_layer: 0,
                    receiver_layer: 1,
                    donor_lineage: "a".into(),
                    receiver_lineage: "b".into(),
                    mass: mass(2.0).expect("mass"),
                }],
            },
        )
        .expect("internal");
        let r = &report.edge_receipts[0];
        assert_eq!(r.donor_debit_enthalpy, r.receiver_credit_enthalpy);
        assert!((report.poststate.soil[0].total_water.as_kg_m2() - 18.0).abs() < 1e-10);
        assert!((report.poststate.soil[1].total_water.as_kg_m2() - 22.0).abs() < 1e-10);
    }

    #[test]
    fn warm_out_only_keeps_temperature_constant() {
        let p = parameters();
        let pre = state([285.0, 280.0], [20.0, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer: 0,
                donor_lineage: "soil".into(),
                receiver_lineage: "out".into(),
                mass: mass(2.0).expect("mass"),
            }],
        };
        let report = advance_hourly_soil_transport(
            &pre,
            &p,
            NativeGroundNumericalProfile::practical(),
            &plan,
        )
        .expect("warm egress");
        assert!((report.poststate.soil[0].temperature.as_kelvin() - 285.0).abs() < 1e-10);
    }

    #[test]
    fn opposing_edges_remain_gross_and_have_nonzero_directional_energy() {
        let p = parameters();
        let pre = state([290.0, 275.0], [20.0, 20.0]);
        let report = advance_hourly_soil_transport(
            &pre,
            &p,
            NativeGroundNumericalProfile::practical(),
            &HourlySoilTransportPlan {
                edges: vec![
                    NativeGroundLiquidTransfer::Internal {
                        donor_layer: 0,
                        receiver_layer: 1,
                        donor_lineage: "a".into(),
                        receiver_lineage: "b".into(),
                        mass: mass(2.0).expect("mass"),
                    },
                    NativeGroundLiquidTransfer::Internal {
                        donor_layer: 1,
                        receiver_layer: 0,
                        donor_lineage: "b".into(),
                        receiver_lineage: "a".into(),
                        mass: mass(2.0).expect("mass"),
                    },
                ],
            },
        )
        .expect("opposing gross edges");
        assert_eq!(report.edge_receipts.len(), 2);
        assert!(
            report
                .edge_receipts
                .iter()
                .all(|r| r.enthalpy.as_j_m2() > 0.0)
        );
        assert!((report.poststate.soil[0].total_water.as_kg_m2() - 20.0).abs() < 1e-10);
        assert!((report.poststate.soil[1].total_water.as_kg_m2() - 20.0).abs() < 1e-10);
        assert!(
            report
                .poststate
                .soil
                .iter()
                .zip(&pre.soil)
                .any(|(after, before)| after.enthalpy.as_j_m2().to_bits()
                    != before.enthalpy.as_j_m2().to_bits()
                    && after.temperature.as_kelvin().to_bits()
                        != before.temperature.as_kelvin().to_bits())
        );
        let views = report
            .edge_receipts
            .iter()
            .enumerate()
            .map(|(index, receipt)| TransportClosureEdgeView {
                donor: Some(index),
                receiver: Some(1 - index),
                gross_mass_kg_m2: receipt.mass.as_kg_m2(),
                receipt_mass_kg_m2: receipt.mass.as_kg_m2(),
                enthalpy_j_m2: receipt.enthalpy.as_j_m2(),
                donor_debit_enthalpy_j_m2: receipt.donor_debit_enthalpy.map(AreaEnergy::as_j_m2),
                receiver_credit_enthalpy_j_m2: receipt
                    .receiver_credit_enthalpy
                    .map(AreaEnergy::as_j_m2),
            })
            .collect::<Vec<_>>();
        assert_eq!(views.len(), 2, "opposing gross edges remain nonempty");
        let closure = transport_closure_view(
            &pre,
            &report.poststate,
            &p,
            &views,
            &report
                .soil_melt
                .iter()
                .map(|value| value.as_kg_m2())
                .collect::<Vec<_>>(),
            &report
                .soil_freeze
                .iter()
                .map(|value| value.as_kg_m2())
                .collect::<Vec<_>>(),
        )
        .expect("opposing public closure");
        assert_closure_bits_equal(&closure, &report.closure);
    }

    #[test]
    fn supplied_external_enthalpy_is_credited_unchanged() {
        let p = parameters();
        let pre = state([280.0, 280.0], [20.0, 20.0]);
        let h = LF + CW * (280.0 - TF) + 0.001;
        let report = advance_hourly_soil_transport(
            &pre,
            &p,
            NativeGroundNumericalProfile::practical(),
            &HourlySoilTransportPlan {
                edges: vec![NativeGroundLiquidTransfer::ExternalIngress {
                    donor_lineage: "external".into(),
                    receiver_layer: 0,
                    mass: mass(1.0).expect("mass"),
                    enthalpy: energy(h).expect("energy"),
                    donor_temperature: temp(280.0).expect("temp"),
                    caloric_model: NativeGroundLiquidCaloricModel::V1,
                }],
            },
        )
        .expect("calorically admitted supplied H");
        assert!((report.edge_receipts[0].enthalpy.as_j_m2() - h).abs() < f64::EPSILON);
    }
    #[test]
    fn overflowing_external_caloric_operands_are_invalid_at_admission() {
        let p = parameters();
        let pre = state([280.0, 280.0], [20.0, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![NativeGroundLiquidTransfer::ExternalIngress {
                donor_lineage: "finite-overflow".into(),
                receiver_layer: 0,
                mass: mass(f64::MAX / 2.0).expect("finite mass"),
                enthalpy: energy(1.0).expect("finite but mismatched H"),
                donor_temperature: temp(280.0).expect("temperature"),
                caloric_model: NativeGroundLiquidCaloricModel::V1,
            }],
        };
        assert!(matches!(
            checked_edges(&plan, pre.soil.len()),
            Err(NativeGroundError::Invalid("hourly ingress calorics"))
        ));
        let error = advance_hourly_soil_transport(
            &pre,
            &p,
            NativeGroundNumericalProfile::practical(),
            &plan,
        )
        .expect_err("invalid source");
        assert_eq!(error.code(), "NG-E-001");
    }

    #[test]
    fn directional_energy_lte_uses_accepted_cumulative_receipts() {
        let p = parameters();
        let fine = state([280.0, 280.0], [20.0, 20.0]);
        let coarse = EulerResult {
            state: fine.clone(),
            edge_energy: vec![100.0],
            melt: vec![0.0; 2],
            freeze: vec![0.0; 2],
            warm_zero_ice_witness: true,
            fine_piece_witnesses: None,
        };
        let profile = NativeGroundNumericalProfile::practical();
        assert!(!lte_ok(&coarse, &fine, &[110.0], &[0.0], &p, profile).expect("fresh receipt"));
        assert!(
            lte_ok(&coarse, &fine, &[110.0], &[1000.0], &p, profile).expect("cumulative receipt")
        );
        assert!(matches!(
            lte_ok(&coarse, &fine, &[f64::MAX], &[f64::MAX], &p, profile),
            Err(NativeGroundError::Numerical("hourly cumulative energy"))
        ));
    }

    #[test]
    fn transport_warm_zero_ice_witness_uses_phase_not_gross_ledgers() {
        let p = parameters();
        let warm = state([280.0, 280.0], [20.0, 20.0]);
        assert!(transport_warm_zero_ice_piece(&warm, &warm, &p).expect("warm prestate"));

        // Empty transport owns no synthetic truth: it certifies the actual
        // prestate and leaves its diagnostic ledgers/closure byte-for-byte
        // canonical zeroes.
        let empty = advance_hourly_soil_transport(
            &warm,
            &p,
            NativeGroundNumericalProfile::practical(),
            &HourlySoilTransportPlan { edges: Vec::new() },
        )
        .expect("empty transport");
        assert!(empty.warm_zero_ice_witness);
        assert!(empty.soil_melt.iter().all(|value| value.as_kg_m2() == 0.0));
        assert!(
            empty
                .soil_freeze
                .iter()
                .all(|value| value.as_kg_m2() == 0.0)
        );
        assert_eq!(empty.closure.mass_residual.to_bits(), 0.0_f64.to_bits());
        assert_eq!(empty.closure.energy_residual.to_bits(), 0.0_f64.to_bits());

        let cold = state([TF - 1.0, 280.0], [20.0, 20.0]);
        let cold_empty = advance_hourly_soil_transport(
            &cold,
            &p,
            NativeGroundNumericalProfile::practical(),
            &HourlySoilTransportPlan { edges: Vec::new() },
        )
        .expect("cold empty transport remains physically valid");
        assert!(!cold_empty.warm_zero_ice_witness);
    }

    #[test]
    fn accepted_fine_pairs_retain_first_half_false_only_after_controller_commit() {
        let p = parameters();
        let pre = state([260.0, 280.0], [20.0, 20.0]);
        let plan = HourlySoilTransportPlan {
            edges: vec![
                ingress(0, 20.0, 320.0),
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer: 0,
                    donor_lineage: "soil".into(),
                    receiver_lineage: "out".into(),
                    mass: mass(20.0).expect("mass"),
                },
            ],
        };
        let _scope = AcceptedFinePairScope::new();
        let report = advance_hourly_soil_transport(
            &pre,
            &p,
            NativeGroundNumericalProfile::practical(),
            &plan,
        )
        .expect("accepted public transport");
        let pairs = AcceptedFinePairScope::take();
        assert_eq!(pairs.len(), report.accepted_lambda_steps);
        assert!(pairs.iter().any(|pair| !pair[0]));
        assert!(!report.warm_zero_ice_witness);

        // The observer is not an input to acceptance or aggregation.
        let unobserved = advance_hourly_soil_transport(
            &pre,
            &p,
            NativeGroundNumericalProfile::practical(),
            &plan,
        )
        .expect("unobserved public transport");
        assert_eq!(unobserved, report);
        assert_eq!(
            AcceptedFinePairScope::take().len(),
            unobserved.accepted_lambda_steps
        );
    }

    #[test]
    fn accepted_fine_pairs_find_the_first_frozen_second_half_false_case() {
        let p = parameters();
        let mut selected = None;
        for k in 1..=200 {
            let pre = state([TF + 0.01 * f64::from(k), 280.0], [20.0, 20.0]);
            let plan = HourlySoilTransportPlan {
                edges: vec![
                    ingress(0, 20.0, 250.0),
                    NativeGroundLiquidTransfer::ExternalEgress {
                        donor_layer: 0,
                        donor_lineage: "soil".into(),
                        receiver_lineage: "out".into(),
                        mass: mass(20.0).expect("mass"),
                    },
                ],
            };
            let _scope = AcceptedFinePairScope::new();
            let result = advance_hourly_soil_transport(
                &pre,
                &p,
                NativeGroundNumericalProfile::practical(),
                &plan,
            );
            let pairs = AcceptedFinePairScope::take();
            if let Ok(report) = result {
                if pairs.contains(&[true, false]) {
                    selected = Some((k, report, pairs));
                    break;
                }
            }
        }
        let (k, report, pairs) = selected.expect("frozen ascending [true, false] candidate");
        eprintln!(
            "phase-witness hourly second_half_false k={k} accepted_steps={} pairs={pairs:?}",
            report.accepted_lambda_steps,
        );
        assert!((1..=200).contains(&k));
        assert_eq!(pairs.len(), report.accepted_lambda_steps);
        assert!(pairs.contains(&[true, false]));
        assert!(!report.warm_zero_ice_witness);
    }

    #[test]
    fn fine_phase_ledgers_close_each_store_during_melting_and_freezing() {
        let p = parameters();
        let pre = state([260.0, 280.0], [20.0, 20.0]);
        let (w0, i0, _) = soil_phase(260.0, 20.0, &p, 0).expect("phase");
        assert!(i0 > 0.0);
        for source_t in [320.0, 250.0] {
            let report = advance_hourly_soil_transport(
                &pre,
                &p,
                NativeGroundNumericalProfile::practical(),
                &HourlySoilTransportPlan {
                    edges: vec![
                        ingress(0, 20.0, source_t),
                        NativeGroundLiquidTransfer::ExternalEgress {
                            donor_layer: 0,
                            donor_lineage: "soil".into(),
                            receiver_lineage: "out".into(),
                            mass: mass(20.0).expect("mass"),
                        },
                    ],
                },
            )
            .expect("phase-changing financed flow");
            let after = &report.poststate.soil[0];
            let (w1, i1, _) = soil_phase(
                after.temperature.as_kelvin(),
                after.total_water.as_kg_m2(),
                &p,
                0,
            )
            .expect("phase");
            let melted = report.soil_melt[0].as_kg_m2();
            let frozen = report.soil_freeze[0].as_kg_m2();
            if source_t > TF {
                assert!(melted > 0.0 && w1 > w0);
            } else {
                assert!(frozen > 0.0 && i1 > i0);
            }
            assert!((w1 - w0 - melted + frozen).abs() < 1e-8);
            assert!((i1 - i0 + melted - frozen).abs() < 1e-8);
            let source_h = 20.0 * (LF + CW * (source_t - TF));
            let residual = after.enthalpy.as_j_m2() - pre.soil[0].enthalpy.as_j_m2() - source_h
                + report.edge_receipts[1].enthalpy.as_j_m2();
            assert!(residual.abs() <= report.closure.layer_energy_tolerances[0]);
            for i in 0..pre.soil.len() {
                assert!(
                    report.closure.layer_mass_residuals[i].abs()
                        <= report.closure.layer_mass_tolerances[i]
                );
                assert!(
                    report.closure.layer_energy_residuals[i].abs()
                        <= report.closure.layer_energy_tolerances[i]
                );
                assert!(
                    report.closure.liquid_phase_residuals[i].abs()
                        <= report.closure.layer_mass_tolerances[i]
                );
                assert!(
                    report.closure.ice_phase_residuals[i].abs()
                        <= report.closure.layer_mass_tolerances[i]
                );
            }
            assert!(report.closure.mass_residual.abs() <= report.closure.mass_tolerance);
            assert!(report.closure.energy_residual.abs() <= report.closure.energy_tolerance);
        }
    }

    #[test]
    fn unequal_temperature_internal_edge_matches_constant_donor_integral() {
        let p = parameters();
        let pre = state([290.0, 275.0], [20.0, 20.0]);
        let transferred = 2.0;
        let report = advance_hourly_soil_transport(
            &pre,
            &p,
            NativeGroundNumericalProfile::practical(),
            &HourlySoilTransportPlan {
                edges: vec![NativeGroundLiquidTransfer::Internal {
                    donor_layer: 0,
                    receiver_layer: 1,
                    donor_lineage: "warm".into(),
                    receiver_lineage: "cool".into(),
                    mass: mass(transferred).expect("mass"),
                }],
            },
        )
        .expect("internal flow");
        // Out-only all-liquid removal leaves donor T constant: H_M=h_l(T).
        let integral = transferred * (LF + CW * (290.0 - TF));
        assert!((report.edge_receipts[0].enthalpy.as_j_m2() - integral).abs() < 1e-6);
        let dry =
            p.soil_depth_m[1] * (1.0 - p.soil_porosity[1]) * p.soil_solid_heat_capacity_j_m3_k[1];
        let receiver_m = 20.0 + transferred;
        let receiver_t = TF
            + (pre.soil[1].enthalpy.as_j_m2() + integral - LF * receiver_m)
                / (dry + CW * receiver_m);
        assert!((report.poststate.soil[1].temperature.as_kelvin() - receiver_t).abs() < 1e-9);
    }

    #[test]
    fn public_transport_view_preserves_nonzero_producer_closure_bits() {
        let p = parameters();
        let pre = state([280.0, 280.0], [20.0, 20.0]);
        let report = advance_hourly_soil_transport(
            &pre,
            &p,
            NativeGroundNumericalProfile::practical(),
            &HourlySoilTransportPlan {
                edges: vec![ingress(0, 1.0, 300.0)],
            },
        )
        .expect("nonzero transport");
        let receipt = &report.edge_receipts[0];
        let view = TransportClosureEdgeView {
            donor: None,
            receiver: Some(0),
            gross_mass_kg_m2: receipt.mass.as_kg_m2(),
            receipt_mass_kg_m2: receipt.mass.as_kg_m2(),
            enthalpy_j_m2: receipt.enthalpy.as_j_m2(),
            donor_debit_enthalpy_j_m2: None,
            receiver_credit_enthalpy_j_m2: receipt
                .receiver_credit_enthalpy
                .map(AreaEnergy::as_j_m2),
        };
        let closure = transport_closure_view(
            &pre,
            &report.poststate,
            &p,
            &[view],
            &report
                .soil_melt
                .iter()
                .map(|value| value.as_kg_m2())
                .collect::<Vec<_>>(),
            &report
                .soil_freeze
                .iter()
                .map(|value| value.as_kg_m2())
                .collect::<Vec<_>>(),
        )
        .expect("public closure");
        assert_closure_bits_equal(&closure, &report.closure);
        validate_transport_closure(&closure).expect("shared acceptance");
    }

    #[test]
    fn public_transport_acceptance_rejects_truncated_or_negative_tolerance_vectors() {
        let closure = HourlySoilTransportClosure {
            layer_mass_residuals: vec![0.0],
            layer_energy_residuals: vec![0.0],
            liquid_phase_residuals: vec![0.0],
            ice_phase_residuals: vec![0.0],
            layer_mass_tolerances: Vec::new(),
            layer_energy_tolerances: vec![1.0],
            mass_residual: 0.0,
            energy_residual: 0.0,
            mass_tolerance: 1.0,
            energy_tolerance: 1.0,
        };
        assert!(validate_transport_closure(&closure).is_err());
        let closure = HourlySoilTransportClosure {
            layer_mass_tolerances: vec![-0.0_f64 - 1.0],
            ..closure
        };
        assert!(validate_transport_closure(&closure).is_err());
    }

    #[test]
    fn public_transport_rejects_compensated_layer_energy_residuals() {
        let p = parameters();
        let pre = state([280.0, 280.0], [20.0, 20.0]);
        let post = state([280.01, 279.99], [20.0, 20.0]);
        let closure = transport_closure_view(&pre, &post, &p, &[], &[0.0, 0.0], &[0.0, 0.0])
            .expect("canonical warm endpoints");
        assert!(closure.mass_residual.abs() <= closure.mass_tolerance);
        assert!(closure.energy_residual.abs() <= closure.energy_tolerance);
        assert!(closure.layer_energy_residuals[0] > closure.layer_energy_tolerances[0]);
        assert!(closure.layer_energy_residuals[1] < -closure.layer_energy_tolerances[1]);
        assert!(validate_transport_closure(&closure).is_err());
    }
}
