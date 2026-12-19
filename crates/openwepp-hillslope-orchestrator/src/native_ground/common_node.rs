//! Revision-45 finite common-node inventory projection.
//!
//! This module deliberately owns only the conservative raw-label update and
//! revision-19 projection. Radiation, vapor constitutive laws, RK control and
//! publication remain with their respective owners.

use super::{
    NativeGroundError, NativeGroundParameters, SnowContactEquilibrium, litter_inverse,
    snow_litter_contact_equilibrium,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CommonNodeState {
    pub(super) snow_ice: f64,
    pub(super) litter_total: f64,
    pub(super) litter_liquid: f64,
    pub(super) litter_ice: f64,
    /// Combined snow/litter enthalpy relative to the r19 phase reference.
    pub(super) enthalpy: f64,
    pub(super) temperature_k: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum CommonNodeProjection {
    Surviving(CommonNodeState),
    Exhausted(CommonNodeState),
}

/// Signed, tile-area rates supplied by the selected common-node surface law.
/// Mass is positive inward and `power_w_m2` is the complete external receiver
/// power; phase allocation is intentionally delegated to r19 projection.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CommonNodeIntegrals {
    /// Signed native conductive receipt into each soil layer; index zero is
    /// the litter/soil face and the insulated bottom remains zero.
    pub(super) soil_faces: [f64; 10],
    pub(super) snow_ice_vapor_in: f64,
    pub(super) snow_ice_vapor_out: f64,
    pub(super) litter_liquid_vapor_in: f64,
    pub(super) litter_liquid_vapor_out: f64,
    pub(super) litter_ice_vapor_in: f64,
    pub(super) litter_ice_vapor_out: f64,
    pub(super) melt: f64,
    pub(super) freeze: f64,
    pub(super) snow_shortwave: f64,
    pub(super) snow_longwave: f64,
    pub(super) litter_shortwave: f64,
    pub(super) litter_longwave: f64,
    pub(super) snow_sensible: f64,
    pub(super) litter_sensible: f64,
    pub(super) sensible: f64,
    pub(super) soil_top_debit: f64,
    pub(super) soil_top_credit: f64,
    pub(super) ice_vapor_in_energy: f64,
    pub(super) ice_vapor_out_energy: f64,
    pub(super) liquid_vapor_in_energy: f64,
    pub(super) liquid_vapor_out_energy: f64,
    pub(super) litter_ice_vapor_in_energy: f64,
    pub(super) litter_ice_vapor_out_energy: f64,
}

impl CommonNodeIntegrals {
    fn finite(self) -> bool {
        [
            self.snow_ice_vapor_in,
            self.snow_ice_vapor_out,
            self.litter_liquid_vapor_in,
            self.litter_liquid_vapor_out,
            self.litter_ice_vapor_in,
            self.litter_ice_vapor_out,
            self.melt,
            self.freeze,
            self.snow_shortwave,
            self.snow_longwave,
            self.litter_shortwave,
            self.litter_longwave,
            self.snow_sensible,
            self.litter_sensible,
            self.sensible,
            self.soil_top_debit,
            self.soil_top_credit,
            self.ice_vapor_in_energy,
            self.ice_vapor_out_energy,
            self.liquid_vapor_in_energy,
            self.liquid_vapor_out_energy,
            self.litter_ice_vapor_in_energy,
            self.litter_ice_vapor_out_energy,
        ]
        .iter()
        .all(|value| value.is_finite())
            && self.soil_faces.iter().all(|value| value.is_finite())
    }
    fn add_scaled(mut self, other: Self, factor: f64) -> Self {
        for (value, increment) in std::iter::zip(
            [
                &mut self.snow_ice_vapor_in,
                &mut self.snow_ice_vapor_out,
                &mut self.litter_liquid_vapor_in,
                &mut self.litter_liquid_vapor_out,
                &mut self.litter_ice_vapor_in,
                &mut self.litter_ice_vapor_out,
                &mut self.melt,
                &mut self.freeze,
                &mut self.snow_shortwave,
                &mut self.snow_longwave,
                &mut self.litter_shortwave,
                &mut self.litter_longwave,
                &mut self.snow_sensible,
                &mut self.litter_sensible,
                &mut self.sensible,
                &mut self.soil_top_debit,
                &mut self.soil_top_credit,
                &mut self.ice_vapor_in_energy,
                &mut self.ice_vapor_out_energy,
                &mut self.liquid_vapor_in_energy,
                &mut self.liquid_vapor_out_energy,
                &mut self.litter_ice_vapor_in_energy,
                &mut self.litter_ice_vapor_out_energy,
            ],
            [
                other.snow_ice_vapor_in,
                other.snow_ice_vapor_out,
                other.litter_liquid_vapor_in,
                other.litter_liquid_vapor_out,
                other.litter_ice_vapor_in,
                other.litter_ice_vapor_out,
                other.melt,
                other.freeze,
                other.snow_shortwave,
                other.snow_longwave,
                other.litter_shortwave,
                other.litter_longwave,
                other.snow_sensible,
                other.litter_sensible,
                other.sensible,
                other.soil_top_debit,
                other.soil_top_credit,
                other.ice_vapor_in_energy,
                other.ice_vapor_out_energy,
                other.liquid_vapor_in_energy,
                other.liquid_vapor_out_energy,
                other.litter_ice_vapor_in_energy,
                other.litter_ice_vapor_out_energy,
            ],
        ) {
            *value += factor * increment;
        }
        for (value, increment) in self.soil_faces.iter_mut().zip(other.soil_faces) {
            *value += factor * increment;
        }
        self
    }
    /// Compare a bounded subproposal against its coarse/fine or replay peer.
    /// `weight` is its immutable fraction of the enclosing physical support;
    /// it tightens local numerical evidence without changing global closure.
    fn agrees(self, other: Self, weight: f64) -> bool {
        if !(weight.is_finite() && (0.0..=1.0).contains(&weight)) {
            return false;
        }
        let difference = self.add_scaled(other, -1.);
        [
            difference.snow_ice_vapor_in,
            difference.snow_ice_vapor_out,
            difference.litter_liquid_vapor_in,
            difference.litter_liquid_vapor_out,
            difference.litter_ice_vapor_in,
            difference.litter_ice_vapor_out,
            difference.melt,
            difference.freeze,
        ]
        .iter()
        .all(|value| value.abs() <= weight * 1e-9)
            && [
                difference.snow_shortwave,
                difference.snow_longwave,
                difference.litter_shortwave,
                difference.litter_longwave,
                difference.snow_sensible,
                difference.litter_sensible,
                difference.sensible,
                difference.soil_top_debit,
                difference.soil_top_credit,
                difference.ice_vapor_in_energy,
                difference.ice_vapor_out_energy,
                difference.liquid_vapor_in_energy,
                difference.liquid_vapor_out_energy,
                difference.litter_ice_vapor_in_energy,
                difference.litter_ice_vapor_out_energy,
            ]
            .iter()
            .all(|value| value.abs() <= weight * 1e-6)
            && difference
                .soil_faces
                .iter()
                .all(|value| value.abs() <= weight * 1e-6)
            && difference
                .soil_faces
                .iter()
                .enumerate()
                .all(|(index, face)| {
                    let next = difference.soil_faces.get(index + 1).copied().unwrap_or(0.0);
                    // Each soil owner receives its upper face minus its lower
                    // face; the lower boundary of the last layer is insulated.
                    (face - next).abs() <= weight * 1e-6
                })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct CommonNodeRates {
    /// Dry-ice-facing snow vapor receipt (kg m-2 s-1).
    pub(super) snow_ice_vapor: f64,
    /// Liquid-facing litter vapor receipt (kg m-2 s-1).
    pub(super) litter_liquid_vapor: f64,
    /// Ice-facing litter vapor receipt (kg m-2 s-1).
    pub(super) litter_ice_vapor: f64,
    /// All external radiation, sensible, vapor-energy, and soil-face power.
    pub(super) power_w_m2: f64,
    /// Gross directional custody and paired receiver/soil powers per second.
    pub(super) integrals: CommonNodeIntegrals,
}

/// A single accepted common-node prefix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CommonNodeAdvance {
    pub(super) state: CommonNodeState,
    pub(super) elapsed_s: f64,
    pub(super) integrals: CommonNodeIntegrals,
    pub(super) exhausted: bool,
    pub(super) remainder_s: f64,
}

/// Surface response evaluated at one RK4 stage.  `max_step_s` is the minimum
/// of the fresh all-layer soil CFL and any response support boundary.  It is
/// carried with the stage rather than cached from the accepted left state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CommonNodeStage {
    pub(super) rates: CommonNodeRates,
    pub(super) max_step_s: f64,
}

const COMMON_NODE_MAX_STEP_S: f64 = 225. / 256.;
const COMMON_NODE_MIN_STEP_S: f64 = 1e-9;
const COMMON_NODE_MAX_REJECTIONS: u32 = 64;

/// Advance the r45 common-node regime with the same time-coordinate RK4
/// step-doubling controller as the cold resolved segment.  Every tableau
/// state is the finite r45 raw projection from the immutable step start;
/// consequently a stage cannot carry a negative raw label or an unprojected
/// phase allocation.  A rejected proposal returns no state to the caller.
///
/// Snow exhaustion is intentionally a typed boundary here.  It needs the
/// separately-qualified bare-remainder/event receipt path and must never be
/// approximated by accepting a tableau endpoint or by a constant-rate retry.
#[allow(clippy::too_many_lines)] // Event-chart dispatch retains one controller and its atomic prefix.
pub(super) fn advance_rk4_adaptive<F>(
    initial: CommonNodeState,
    duration_s: f64,
    initial_step_s: f64,
    parameters: &NativeGroundParameters,
    mut stage_at: F,
) -> Result<CommonNodeAdvance, NativeGroundError>
where
    F: FnMut(CommonNodeState, CommonNodeIntegrals) -> Result<CommonNodeStage, NativeGroundError>,
{
    if !(duration_s.is_finite()
        && duration_s >= 0.
        && initial_step_s.is_finite()
        && initial_step_s > 0.)
    {
        return Err(NativeGroundError::Invalid("common-node adaptive control"));
    }
    let mut state = initial;
    let mut integrals = CommonNodeIntegrals::default();
    let mut elapsed_s = 0.;
    let mut step_s = initial_step_s.min(duration_s).min(COMMON_NODE_MAX_STEP_S);
    let mut rejected = 0_u32;
    while elapsed_s < duration_s {
        step_s = step_s
            .min(duration_s - elapsed_s)
            .min(COMMON_NODE_MAX_STEP_S);
        let coarse = rk4_step(state, integrals, step_s, parameters, &mut stage_at)?;
        let first = rk4_step(state, integrals, step_s / 2., parameters, &mut stage_at)?;
        let fine = match first {
            StepOutcome::Surviving {
                state: midpoint,
                integrals: first_integrals,
            } => match rk4_step(
                midpoint,
                integrals.add_scaled(first_integrals, 1.),
                step_s / 2.,
                parameters,
                &mut stage_at,
            )? {
                StepOutcome::Surviving {
                    state,
                    integrals: second_integrals,
                } => StepOutcome::Surviving {
                    state,
                    integrals: first_integrals.add_scaled(second_integrals, 1.),
                },
                other => other,
            },
            StepOutcome::Retry => StepOutcome::Retry,
            boundary @ StepOutcome::Boundary(_) => boundary,
        };
        let (
            StepOutcome::Surviving {
                state: coarse_state,
                integrals: coarse_integrals,
            },
            StepOutcome::Surviving {
                state: fine_state,
                integrals: fine_integrals,
            },
        ) = (coarse, fine)
        else {
            if matches!(
                coarse,
                StepOutcome::Boundary(
                    CommonNodeBoundary::EnthalpyZero | CommonNodeBoundary::LiquidZero
                )
            ) || matches!(
                fine,
                StepOutcome::Boundary(
                    CommonNodeBoundary::EnthalpyZero | CommonNodeBoundary::LiquidZero
                )
            ) {
                if let Some((phase_state, phase_integrals, phase_elapsed)) =
                    localize_phase_boundary(
                        state,
                        integrals,
                        step_s,
                        duration_s - elapsed_s,
                        parameters,
                        &mut stage_at,
                    )?
                {
                    state = phase_state;
                    integrals = phase_integrals;
                    elapsed_s += phase_elapsed;
                    if duration_s - elapsed_s <= 1e-6 {
                        // The event is the clock's right endpoint under the
                        // controller's certified time budget.  There is no
                        // outgoing positive-duration branch to propose.
                        elapsed_s = duration_s;
                        break;
                    }
                    // The chart has admitted the exact H=W=0 endpoint.  The
                    // ordinary time-coordinate controller owns the outgoing
                    // branch; it is not a second phase solver or a fallback.
                    step_s = (2. * phase_elapsed)
                        .min(duration_s - elapsed_s)
                        .min(COMMON_NODE_MAX_STEP_S);
                    rejected = 0;
                    continue;
                }
            }
            if matches!(
                coarse,
                StepOutcome::Boundary(CommonNodeBoundary::SnowExhaustion)
            ) || matches!(
                fine,
                StepOutcome::Boundary(CommonNodeBoundary::SnowExhaustion)
            ) {
                if let Some(event) = localize_exhaustion(
                    state,
                    integrals,
                    elapsed_s,
                    step_s,
                    duration_s,
                    parameters,
                    &mut stage_at,
                )? {
                    return Ok(event);
                }
                // The mass-chart probe located S=0 beyond this candidate or
                // clock. It owns no event; reduce and retain the accepted
                // ordinary prefix rather than manufacturing a negative tail.
                rejected += 1;
                if rejected > COMMON_NODE_MAX_REJECTIONS || step_s <= COMMON_NODE_MIN_STEP_S {
                    return Err(NativeGroundError::Numerical(
                        "common-node clock-before-event",
                    ));
                }
                step_s /= 2.;
                continue;
            }
            rejected += 1;
            if rejected > COMMON_NODE_MAX_REJECTIONS || step_s <= COMMON_NODE_MIN_STEP_S {
                return Err(NativeGroundError::Numerical("common-node RK4 refinement"));
            }
            step_s /= 2.;
            continue;
        };
        let weight = step_s / duration_s;
        if states_agree(coarse_state, fine_state, weight)
            && coarse_integrals.agrees(fine_integrals, weight)
        {
            state = fine_state;
            integrals = integrals.add_scaled(fine_integrals, 1.);
            elapsed_s += step_s;
            step_s = (2. * step_s).min(duration_s - elapsed_s);
            rejected = 0;
        } else {
            rejected += 1;
            if rejected > COMMON_NODE_MAX_REJECTIONS || step_s <= COMMON_NODE_MIN_STEP_S {
                return Err(NativeGroundError::Numerical(
                    "common-node adaptive refinement",
                ));
            }
            step_s /= 2.;
        }
    }
    Ok(CommonNodeAdvance {
        state,
        elapsed_s,
        integrals,
        exhausted: false,
        remainder_s: 0.,
    })
}

/// Localize an H=0 / W=0 phase crossing in the contract's monotone phase
/// coordinate.  `x=1-H/Ha` owns the endpoint exactly; `dt/dx=-Ha/P` is
/// evaluated anew at every classical RK4 stage.  This changes only the event
/// localization, not the finite projector or the outgoing time controller.
#[allow(clippy::too_many_lines)] // The required coarse/fine/replay certificate is deliberately adjacent.
#[allow(clippy::large_types_passed_by_value)] // Copy ledger snapshots preserve independent replay operands.
fn localize_phase_boundary<F>(
    start: CommonNodeState,
    prefix: CommonNodeIntegrals,
    proposal_s: f64,
    remaining_s: f64,
    parameters: &NativeGroundParameters,
    stage_at: &mut F,
) -> Result<Option<(CommonNodeState, CommonNodeIntegrals, f64)>, NativeGroundError>
where
    F: FnMut(CommonNodeState, CommonNodeIntegrals) -> Result<CommonNodeStage, NativeGroundError>,
{
    let ha = start.enthalpy;
    if !ha.is_finite()
        || ha == 0.
        || start.snow_ice.partial_cmp(&0.) != Some(std::cmp::Ordering::Greater)
    {
        return Ok(None);
    }
    // A cold state can only warm to H=0; a wet plateau can only freeze to the
    // same H=W=0 event.  Other signs are not a license to reinterpret a trial.
    if (ha < 0. && start.litter_liquid != 0.) || (ha > 0. && start.litter_liquid <= 0.) {
        return Ok(None);
    }
    let mut x = 0.;
    let mut dx: f64 = 1. / 64.;
    let mut state = start;
    let mut local_integrals = CommonNodeIntegrals::default();
    let mut local_time = 0.;
    let mut rejected = 0_u32;
    while x < 1. {
        dx = dx.min(1. - x);
        let coarse = rk4_phase_step(
            ha,
            state,
            prefix.add_scaled(local_integrals, 1.),
            x,
            dx,
            parameters,
            stage_at,
        )?;
        let first = rk4_phase_step(
            ha,
            state,
            prefix.add_scaled(local_integrals, 1.),
            x,
            dx / 2.,
            parameters,
            stage_at,
        )?;
        let fine = match first {
            PhaseStepOutcome::Complete {
                state: middle,
                integrals: first_i,
                elapsed_s: first_t,
            } => rk4_phase_step(
                ha,
                middle,
                prefix.add_scaled(local_integrals.add_scaled(first_i, 1.), 1.),
                x + dx / 2.,
                dx / 2.,
                parameters,
                stage_at,
            )
            .map(|second| (first_i, first_t, second))?,
            PhaseStepOutcome::Retry => {
                rejected += 1;
                if rejected > COMMON_NODE_MAX_REJECTIONS {
                    return Err(NativeGroundError::Numerical("common-node phase refinement"));
                }
                dx /= 2.;
                continue;
            }
        };
        let (coarse_state, coarse_i, coarse_t) = match coarse {
            PhaseStepOutcome::Complete {
                state,
                integrals,
                elapsed_s,
            } => (state, integrals, elapsed_s),
            PhaseStepOutcome::Retry => {
                rejected += 1;
                if rejected > COMMON_NODE_MAX_REJECTIONS {
                    return Err(NativeGroundError::Numerical("common-node phase refinement"));
                }
                dx /= 2.;
                continue;
            }
        };
        let (first_i, first_t, second) = fine;
        let PhaseStepOutcome::Complete {
            state: fine_state,
            integrals: second_i,
            elapsed_s: second_t,
        } = second
        else {
            rejected += 1;
            if rejected > COMMON_NODE_MAX_REJECTIONS {
                return Err(NativeGroundError::Numerical("common-node phase refinement"));
            }
            dx /= 2.;
            continue;
        };
        let fine_i = first_i.add_scaled(second_i, 1.);
        let fine_t = first_t + second_t;
        // A distinct 1/3 + 2/3 replay prevents one accepted half trajectory
        // from becoming evidence for the localized phase endpoint.
        let replay_first = rk4_phase_step(
            ha,
            state,
            prefix.add_scaled(local_integrals, 1.),
            x,
            dx / 3.,
            parameters,
            stage_at,
        )?;
        let replay = match replay_first {
            PhaseStepOutcome::Complete {
                state: middle,
                integrals: first_i,
                elapsed_s: first_t,
            } => rk4_phase_step(
                ha,
                middle,
                prefix.add_scaled(local_integrals.add_scaled(first_i, 1.), 1.),
                x + dx / 3.,
                2. * dx / 3.,
                parameters,
                stage_at,
            )
            .map(|second| (first_i, first_t, second))?,
            PhaseStepOutcome::Retry => {
                rejected += 1;
                if rejected > COMMON_NODE_MAX_REJECTIONS {
                    return Err(NativeGroundError::Numerical(
                        "common-node phase replay refinement",
                    ));
                }
                dx /= 2.;
                continue;
            }
        };
        let (replay_first_i, replay_first_t, replay_second) = replay;
        let PhaseStepOutcome::Complete {
            state: replay_state,
            integrals: replay_second_i,
            elapsed_s: replay_second_t,
        } = replay_second
        else {
            rejected += 1;
            if rejected > COMMON_NODE_MAX_REJECTIONS {
                return Err(NativeGroundError::Numerical(
                    "common-node phase replay refinement",
                ));
            }
            dx /= 2.;
            continue;
        };
        let replay_i = replay_first_i.add_scaled(replay_second_i, 1.);
        let replay_t = replay_first_t + replay_second_t;
        let coarse_fine_state = states_agree(coarse_state, fine_state, dx);
        let coarse_fine_integrals = coarse_i.agrees(fine_i, dx);
        let coarse_fine_time = (coarse_t - fine_t).abs() <= dx * 1e-6;
        let fine_replay_state = states_agree(fine_state, replay_state, dx);
        let fine_replay_integrals = fine_i.agrees(replay_i, dx);
        let fine_replay_time = (fine_t - replay_t).abs() <= dx * 1e-6;
        let progress = fine_t >= COMMON_NODE_MIN_STEP_S || (x + dx).to_bits() == 1_f64.to_bits();
        if coarse_fine_state
            && coarse_fine_integrals
            && coarse_fine_time
            && fine_replay_state
            && fine_replay_integrals
            && fine_replay_time
            && progress
        {
            state = fine_state;
            local_integrals = local_integrals.add_scaled(fine_i, 1.);
            local_time += fine_t;
            x += dx;
            dx = (2. * dx).min(1. - x);
            rejected = 0;
        } else {
            rejected += 1;
            if rejected > COMMON_NODE_MAX_REJECTIONS {
                return Err(NativeGroundError::Numerical("common-node phase refinement"));
            }
            dx /= 2.;
        }
    }
    if local_time > proposal_s + 1e-6 || local_time > remaining_s + 1e-6 {
        return Ok(None);
    }
    // The coordinate, rather than a near-zero trial, owns this discrete phase
    // identity.  At H=0 the common-node inverse is isothermal.
    state.enthalpy = 0.;
    state.temperature_k = 273.15;
    if state.litter_liquid.abs() <= 1e-9 {
        state.litter_liquid = 0.;
        state.litter_ice = state.litter_total;
    }
    Ok(Some((
        state,
        prefix.add_scaled(local_integrals, 1.),
        local_time,
    )))
}

#[allow(clippy::large_enum_variant)] // Keeps the certified step result allocation-free like MassStepOutcome.
#[derive(Clone, Copy)]
enum PhaseStepOutcome {
    Complete {
        state: CommonNodeState,
        integrals: CommonNodeIntegrals,
        elapsed_s: f64,
    },
    Retry,
}

#[allow(clippy::large_types_passed_by_value)] // Copy ledger snapshots keep each RK tableau stage immutable.
fn rk4_phase_step<F>(
    ha: f64,
    start: CommonNodeState,
    prefix: CommonNodeIntegrals,
    x: f64,
    dx: f64,
    parameters: &NativeGroundParameters,
    stage_at: &mut F,
) -> Result<PhaseStepOutcome, NativeGroundError>
where
    F: FnMut(CommonNodeState, CommonNodeIntegrals) -> Result<CommonNodeStage, NativeGroundError>,
{
    let a = phase_stage(ha, start, prefix, false, stage_at)?;
    let Some((ar, at, acap)) = a else {
        return Ok(PhaseStepOutcome::Retry);
    };
    if at * dx > acap.min(COMMON_NODE_MAX_STEP_S) {
        return Ok(PhaseStepOutcome::Retry);
    }
    let b_state = project_phase(start, dx / 2., ar, ha * (1. - (x + dx / 2.)), parameters)?;
    let b = phase_stage(
        ha,
        b_state,
        prefix.add_scaled(ar.integrals, dx / 2.),
        false,
        stage_at,
    )?;
    let Some((br, bt, bcap)) = b else {
        return Ok(PhaseStepOutcome::Retry);
    };
    if bt * dx > bcap.min(COMMON_NODE_MAX_STEP_S) {
        return Ok(PhaseStepOutcome::Retry);
    }
    let c_state = project_phase(start, dx / 2., br, ha * (1. - (x + dx / 2.)), parameters)?;
    let c = phase_stage(
        ha,
        c_state,
        prefix.add_scaled(br.integrals, dx / 2.),
        false,
        stage_at,
    )?;
    let Some((cr, ct, ccap)) = c else {
        return Ok(PhaseStepOutcome::Retry);
    };
    if ct * dx > ccap.min(COMMON_NODE_MAX_STEP_S) {
        return Ok(PhaseStepOutcome::Retry);
    }
    let d_state = project_phase(start, dx, cr, ha * (1. - (x + dx)), parameters)?;
    let d = phase_stage(
        ha,
        d_state,
        prefix.add_scaled(cr.integrals, dx),
        (x + dx).to_bits() == 1_f64.to_bits(),
        stage_at,
    )?;
    let Some((dr, dt, dcap)) = d else {
        return Ok(PhaseStepOutcome::Retry);
    };
    if dt * dx > dcap.min(COMMON_NODE_MAX_STEP_S) {
        return Ok(PhaseStepOutcome::Retry);
    }
    let rates = blended(ar, br, cr, dr);
    let state = project_phase(start, dx, rates, ha * (1. - (x + dx)), parameters)?;
    Ok(PhaseStepOutcome::Complete {
        state,
        integrals: CommonNodeIntegrals::default().add_scaled(rates.integrals, dx),
        elapsed_s: dx * (at + 2. * bt + 2. * ct + dt) / 6.,
    })
}

#[allow(clippy::large_types_passed_by_value)] // The stage callback receives a self-contained immutable ledger snapshot.
fn phase_stage<F>(
    ha: f64,
    state: CommonNodeState,
    prefix: CommonNodeIntegrals,
    endpoint: bool,
    stage_at: &mut F,
) -> Result<Option<(CommonNodeRates, f64, f64)>, NativeGroundError>
where
    F: FnMut(CommonNodeState, CommonNodeIntegrals) -> Result<CommonNodeStage, NativeGroundError>,
{
    let response = stage_at(state, prefix)?;
    let p = response.rates.power_w_m2;
    if !((ha < 0. && p > 0.) || (ha > 0. && p < 0.))
        || (!endpoint && state.enthalpy != 0. && state.enthalpy.signum() != ha.signum())
    {
        return Ok(None);
    }
    let scale = -ha / p;
    if !(scale.is_finite()
        && scale > 0.
        && response.max_step_s.is_finite()
        && response.max_step_s > 0.)
    {
        return Ok(None);
    }
    let mut rates = response.rates;
    rates.snow_ice_vapor *= scale;
    rates.litter_liquid_vapor *= scale;
    rates.litter_ice_vapor *= scale;
    rates.power_w_m2 *= scale;
    rates.integrals = CommonNodeIntegrals::default().add_scaled(rates.integrals, scale);
    Ok(Some((rates, scale, response.max_step_s)))
}

#[allow(clippy::large_types_passed_by_value)] // Rates are Copy tableau operands, matching the mass chart.
fn project_phase(
    start: CommonNodeState,
    dx: f64,
    rates: CommonNodeRates,
    prescribed_enthalpy: f64,
    parameters: &NativeGroundParameters,
) -> Result<CommonNodeState, NativeGroundError> {
    let mut state = match project_finite(
        start,
        dx,
        rates.snow_ice_vapor,
        rates.litter_liquid_vapor,
        rates.litter_ice_vapor,
        rates.power_w_m2,
        parameters,
    )? {
        CommonNodeProjection::Surviving(state) => state,
        CommonNodeProjection::Exhausted(_) => {
            return Err(NativeGroundError::Unsupported(
                "common-node phase snow exhaustion",
            ));
        }
    };
    if (state.enthalpy - prescribed_enthalpy).abs() > 1e-6 {
        return Err(NativeGroundError::Conservation(
            "common-node phase coordinate",
        ));
    }
    state.enthalpy = prescribed_enthalpy;
    if prescribed_enthalpy == 0. {
        state.temperature_k = 273.15;
    }
    Ok(state)
}

fn states_agree(coarse: CommonNodeState, fine: CommonNodeState, weight: f64) -> bool {
    weight.is_finite()
        && (0.0..=1.0).contains(&weight)
        && (coarse.snow_ice - fine.snow_ice).abs() <= weight * 1e-9
        && (coarse.litter_total - fine.litter_total).abs() <= weight * 1e-9
        && (coarse.litter_liquid - fine.litter_liquid).abs() <= weight * 1e-9
        && (coarse.litter_ice - fine.litter_ice).abs() <= weight * 1e-9
        && (coarse.enthalpy - fine.enthalpy).abs() <= weight * 1e-6
        && (coarse.temperature_k - fine.temperature_k).abs() <= weight * 1e-9
}

#[allow(clippy::large_types_passed_by_value)] // Copy ledger snapshots preserve independent replay operands.
#[allow(clippy::too_many_lines)] // Coarse/fine/asymmetric replay remains one auditable atomic localization transaction.
fn localize_exhaustion<F>(
    start: CommonNodeState,
    prefix: CommonNodeIntegrals,
    elapsed_s: f64,
    step_s: f64,
    duration_s: f64,
    parameters: &NativeGroundParameters,
    stage_at: &mut F,
) -> Result<Option<CommonNodeAdvance>, NativeGroundError>
where
    F: FnMut(CommonNodeState, CommonNodeIntegrals) -> Result<CommonNodeStage, NativeGroundError>,
{
    // r45 plateau exhaustion is localized in mass, never by accepting a
    // truncated time tableau.  The exact coordinate owns S=0 at x=1.
    let mut x: f64 = 0.;
    let mut dx: f64 = 1. / 64.;
    let mut state = start;
    let mut local_integrals = CommonNodeIntegrals::default();
    let mut local_time = 0.;
    let mut rejected = 0_u32;
    while x < 1. {
        dx = dx.min(1. - x);
        let coarse = rk4_mass_step(
            start.snow_ice,
            state,
            prefix.add_scaled(local_integrals, 1.),
            x,
            dx,
            parameters,
            stage_at,
        )?;
        let first = rk4_mass_step(
            start.snow_ice,
            state,
            prefix.add_scaled(local_integrals, 1.),
            x,
            dx / 2.,
            parameters,
            stage_at,
        )?;
        let fine = match first {
            MassStepOutcome::Complete {
                state: middle,
                integrals: first_i,
                elapsed_s: first_t,
            } => rk4_mass_step(
                start.snow_ice,
                middle,
                prefix.add_scaled(local_integrals.add_scaled(first_i, 1.), 1.),
                x + dx / 2.,
                dx / 2.,
                parameters,
                stage_at,
            )
            .map(|second| (first_i, first_t, second))?,
            MassStepOutcome::Retry => {
                rejected += 1;
                if rejected > COMMON_NODE_MAX_REJECTIONS {
                    return Err(NativeGroundError::Numerical("common-node mass refinement"));
                }
                dx /= 2.;
                continue;
            }
        };
        let (coarse_state, coarse_i, coarse_t) = match coarse {
            MassStepOutcome::Complete {
                state,
                integrals,
                elapsed_s,
            } => (state, integrals, elapsed_s),
            MassStepOutcome::Retry => {
                rejected += 1;
                if rejected > COMMON_NODE_MAX_REJECTIONS {
                    return Err(NativeGroundError::Numerical("common-node mass refinement"));
                }
                dx /= 2.;
                continue;
            }
        };
        let (first_i, first_t, second) = fine;
        let MassStepOutcome::Complete {
            state: fine_state,
            integrals: second_i,
            elapsed_s: second_t,
        } = second
        else {
            rejected += 1;
            if rejected > COMMON_NODE_MAX_REJECTIONS {
                return Err(NativeGroundError::Numerical("common-node mass refinement"));
            }
            dx /= 2.;
            continue;
        };
        let fine_i = first_i.add_scaled(second_i, 1.);
        let fine_t = first_t + second_t;
        // Independent asymmetric replay; it starts from the immutable
        // accepted left state and does not reuse either half-step ledger.
        let replay_first = rk4_mass_step(
            start.snow_ice,
            state,
            prefix.add_scaled(local_integrals, 1.),
            x,
            dx / 3.,
            parameters,
            stage_at,
        )?;
        let replay = match replay_first {
            MassStepOutcome::Complete {
                state: middle,
                integrals: first_i,
                elapsed_s: first_t,
            } => rk4_mass_step(
                start.snow_ice,
                middle,
                prefix.add_scaled(local_integrals.add_scaled(first_i, 1.), 1.),
                x + dx / 3.,
                2. * dx / 3.,
                parameters,
                stage_at,
            )
            .map(|second| (first_i, first_t, second))?,
            MassStepOutcome::Retry => {
                rejected += 1;
                if rejected > COMMON_NODE_MAX_REJECTIONS {
                    return Err(NativeGroundError::Numerical(
                        "common-node mass replay refinement",
                    ));
                }
                dx /= 2.;
                continue;
            }
        };
        let (replay_first_i, replay_first_t, replay_second) = replay;
        let MassStepOutcome::Complete {
            state: replay_state,
            integrals: replay_second_i,
            elapsed_s: replay_second_t,
        } = replay_second
        else {
            rejected += 1;
            if rejected > COMMON_NODE_MAX_REJECTIONS {
                return Err(NativeGroundError::Numerical(
                    "common-node mass replay refinement",
                ));
            }
            dx /= 2.;
            continue;
        };
        let replay_i = replay_first_i.add_scaled(replay_second_i, 1.);
        let replay_t = replay_first_t + replay_second_t;
        let coarse_fine_state = states_agree(coarse_state, fine_state, dx);
        let coarse_fine_integrals = coarse_i.agrees(fine_i, dx);
        let coarse_fine_time = (coarse_t - fine_t).abs() <= dx * 1e-6;
        let fine_replay_state = states_agree(fine_state, replay_state, dx);
        let fine_replay_integrals = fine_i.agrees(replay_i, dx);
        let fine_replay_time = (fine_t - replay_t).abs() <= dx * 1e-6;
        let progress = fine_t >= COMMON_NODE_MIN_STEP_S || (x + dx).to_bits() == 1_f64.to_bits();
        if coarse_fine_state
            && coarse_fine_integrals
            && coarse_fine_time
            && fine_replay_state
            && fine_replay_integrals
            && fine_replay_time
            && progress
        {
            let prescribed = start.snow_ice * (1. - (x + dx));
            if (fine_state.snow_ice - prescribed).abs() > 1e-9 {
                return Err(NativeGroundError::Conservation("common-node mass geometry"));
            }
            state = fine_state;
            local_integrals = local_integrals.add_scaled(fine_i, 1.);
            local_time += fine_t;
            x += dx;
            dx = (2. * dx).min(1. - x);
            rejected = 0;
        } else {
            rejected += 1;
            if rejected > COMMON_NODE_MAX_REJECTIONS {
                return Err(NativeGroundError::Numerical("common-node mass refinement"));
            }
            dx /= 2.;
        }
    }
    // The clock boundary has priority over a later physical exhaustion.  The
    // fractional tolerance certifies an endpoint reconstruction; it never
    // authorizes negative elapsed support for the following bare segment.
    if local_time > step_s || local_time > duration_s - elapsed_s {
        return Ok(None);
    }
    Ok(Some(CommonNodeAdvance {
        state,
        elapsed_s: elapsed_s + local_time,
        integrals: prefix.add_scaled(local_integrals, 1.),
        exhausted: true,
        remainder_s: duration_s - elapsed_s - local_time,
    }))
}

#[allow(clippy::large_enum_variant)] // The allocation-free adaptive result preserves certified state/ledger pairing.
#[derive(Clone, Copy)]
enum MassStepOutcome {
    Complete {
        state: CommonNodeState,
        integrals: CommonNodeIntegrals,
        elapsed_s: f64,
    },
    Retry,
}

#[allow(clippy::large_types_passed_by_value)] // Copy ledger snapshots preserve the RK tableau's immutable receipts.
fn rk4_mass_step<F>(
    sa: f64,
    start: CommonNodeState,
    prefix: CommonNodeIntegrals,
    x: f64,
    dx: f64,
    parameters: &NativeGroundParameters,
    stage_at: &mut F,
) -> Result<MassStepOutcome, NativeGroundError>
where
    F: FnMut(CommonNodeState, CommonNodeIntegrals) -> Result<CommonNodeStage, NativeGroundError>,
{
    let a = mass_stage(sa, start, prefix, x, false, stage_at)?;
    let Some((ar, at, acap)) = a else {
        return Ok(MassStepOutcome::Retry);
    };
    if at * dx > acap.min(COMMON_NODE_MAX_STEP_S) {
        return Ok(MassStepOutcome::Retry);
    }
    let b_state = project_mass(start, dx / 2., ar, sa * (1. - (x + dx / 2.)), parameters)?;
    let b = mass_stage(
        sa,
        b_state,
        prefix.add_scaled(ar.integrals, dx / 2.),
        x + dx / 2.,
        false,
        stage_at,
    )?;
    let Some((br, bt, bcap)) = b else {
        return Ok(MassStepOutcome::Retry);
    };
    if bt * dx > bcap.min(COMMON_NODE_MAX_STEP_S) {
        return Ok(MassStepOutcome::Retry);
    }
    let c_state = project_mass(start, dx / 2., br, sa * (1. - (x + dx / 2.)), parameters)?;
    let c = mass_stage(
        sa,
        c_state,
        prefix.add_scaled(br.integrals, dx / 2.),
        x + dx / 2.,
        false,
        stage_at,
    )?;
    let Some((cr, ct, ccap)) = c else {
        return Ok(MassStepOutcome::Retry);
    };
    if ct * dx > ccap.min(COMMON_NODE_MAX_STEP_S) {
        return Ok(MassStepOutcome::Retry);
    }
    let d_state = project_mass(start, dx, cr, sa * (1. - (x + dx)), parameters)?;
    let d = mass_stage(
        sa,
        d_state,
        prefix.add_scaled(cr.integrals, dx),
        x + dx,
        (x + dx).to_bits() == 1_f64.to_bits(),
        stage_at,
    )?;
    let Some((dr, dt, dcap)) = d else {
        return Ok(MassStepOutcome::Retry);
    };
    if dt * dx > dcap.min(COMMON_NODE_MAX_STEP_S) {
        return Ok(MassStepOutcome::Retry);
    }
    let rates = blended(ar, br, cr, dr);
    let state = project_mass(start, dx, rates, sa * (1. - (x + dx)), parameters)?;
    Ok(MassStepOutcome::Complete {
        state,
        integrals: CommonNodeIntegrals::default().add_scaled(rates.integrals, dx),
        elapsed_s: dx * (at + 2. * bt + 2. * ct + dt) / 6.,
    })
}

#[allow(clippy::float_cmp)] // The endpoint plateau is a contract-defined exact binary64 state identity.
#[allow(clippy::large_types_passed_by_value)] // The callback receives an immutable self-contained ledger receipt.
fn mass_stage<F>(
    sa: f64,
    state: CommonNodeState,
    prefix: CommonNodeIntegrals,
    _x: f64,
    endpoint: bool,
    stage_at: &mut F,
) -> Result<Option<(CommonNodeRates, f64, f64)>, NativeGroundError>
where
    F: FnMut(CommonNodeState, CommonNodeIntegrals) -> Result<CommonNodeStage, NativeGroundError>,
{
    let response = stage_at(state, prefix)?;
    let melt = response.rates.power_w_m2 / super::LF - response.rates.litter_liquid_vapor;
    let v_s = response.rates.snow_ice_vapor - melt;
    let endpoint_plateau = endpoint
        // The exact S=0 coordinate owns a one-sided plateau derivative, but
        // only at the canonical full-liquid Tf boundary.  This is deliberately
        // an identity check: a genuinely warm bare state remains a retry.
        && state.snow_ice == 0.
        && state.litter_ice == 0.
        && state.litter_liquid == state.litter_total
        && state.temperature_k == super::TF
        && state.enthalpy == super::LF * state.litter_total;
    let plateau = state.enthalpy >= 0.
        && (state.enthalpy < super::LF * (state.snow_ice + state.litter_total) || endpoint_plateau);
    if !(melt > 0. && v_s < 0. && plateau) {
        return Ok(None);
    }
    let scale = sa / -v_s;
    if !(scale.is_finite()
        && scale > 0.
        && response.max_step_s.is_finite()
        && response.max_step_s > 0.)
    {
        return Ok(None);
    }
    let mut rates = response.rates;
    rates.snow_ice_vapor *= scale;
    rates.litter_liquid_vapor *= scale;
    rates.litter_ice_vapor *= scale;
    rates.power_w_m2 *= scale;
    rates.integrals = CommonNodeIntegrals::default().add_scaled(rates.integrals, scale);
    if endpoint {
        // The exact S=0 coordinate is the one-sided terminal mass stage, not
        // a bare-state evaluation.  The phase receipt must therefore remain
        // the same `power/L_f - q_l` melt rate that supplied its snow-mass
        // velocity.  This branch is reachable only after the strict plateau,
        // melt, and v_s checks above; no ordinary bare state receives melt.
        rates.integrals.melt = melt * scale;
    }
    Ok(Some((rates, scale, response.max_step_s)))
}

#[allow(clippy::large_types_passed_by_value)] // A Copy rate receipt avoids aliasing among RK projection stages.
fn project_mass(
    start: CommonNodeState,
    dx: f64,
    rates: CommonNodeRates,
    prescribed_snow_ice: f64,
    parameters: &NativeGroundParameters,
) -> Result<CommonNodeState, NativeGroundError> {
    let mut state = match project_finite(
        start,
        dx,
        rates.snow_ice_vapor,
        rates.litter_liquid_vapor,
        rates.litter_ice_vapor,
        rates.power_w_m2,
        parameters,
    )? {
        CommonNodeProjection::Surviving(state) | CommonNodeProjection::Exhausted(state) => state,
    };
    if (state.snow_ice - prescribed_snow_ice).abs() > 1e-9 {
        return Err(NativeGroundError::Conservation(
            "common-node mass coordinate",
        ));
    }
    // The coordinate owns S exactly after the independent finite-projector
    // agreement check; no positive residual is treated as exhaustion.
    state.snow_ice = prescribed_snow_ice;
    Ok(state)
}

#[allow(clippy::large_enum_variant)] // The allocation-free adaptive result preserves certified state/ledger pairing.
#[derive(Clone, Copy)]
enum StepOutcome {
    Surviving {
        state: CommonNodeState,
        integrals: CommonNodeIntegrals,
    },
    Boundary(CommonNodeBoundary),
    Retry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CommonNodeBoundary {
    SnowExhaustion,
    EnthalpyZero,
    LiquidZero,
}

#[allow(clippy::large_types_passed_by_value)] // The finite projector consumes an immutable RK rate receipt.
fn project_stage(
    start: CommonNodeState,
    dt_s: f64,
    rates: CommonNodeRates,
    parameters: &NativeGroundParameters,
) -> Result<StepOutcome, NativeGroundError> {
    if !rates.integrals.finite() {
        return Err(NativeGroundError::Invalid("common-node integral rate"));
    }
    if rates.snow_ice_vapor < 0. {
        let limit = start.snow_ice / -rates.snow_ice_vapor;
        if limit.is_finite() && limit <= dt_s {
            // A stage sees only a prospective crossing.  No truncated-stage
            // receipt or exhaustion state is admissible before the complete
            // coarse/two-half mass-coordinate event reconstruction.
            return Ok(StepOutcome::Boundary(CommonNodeBoundary::SnowExhaustion));
        }
    }
    match project_finite(
        start,
        dt_s,
        rates.snow_ice_vapor,
        rates.litter_liquid_vapor,
        rates.litter_ice_vapor,
        rates.power_w_m2,
        parameters,
    )? {
        CommonNodeProjection::Surviving(state) => {
            if start.enthalpy < 0. && state.enthalpy >= 0. {
                return Ok(StepOutcome::Boundary(CommonNodeBoundary::EnthalpyZero));
            }
            if start.enthalpy >= 0. && start.litter_liquid > 0. && state.litter_liquid <= 0. {
                return Ok(StepOutcome::Boundary(CommonNodeBoundary::LiquidZero));
            }
            Ok(StepOutcome::Surviving {
                state,
                integrals: CommonNodeIntegrals::default().add_scaled(rates.integrals, dt_s),
            })
        }
        CommonNodeProjection::Exhausted(_) => {
            Ok(StepOutcome::Boundary(CommonNodeBoundary::SnowExhaustion))
        }
    }
}

#[allow(clippy::large_types_passed_by_value)] // RK4 coefficients are copied so each stage remains an immutable receipt.
fn blended(
    a: CommonNodeRates,
    b: CommonNodeRates,
    c: CommonNodeRates,
    d: CommonNodeRates,
) -> CommonNodeRates {
    CommonNodeRates {
        snow_ice_vapor: (a.snow_ice_vapor
            + 2. * b.snow_ice_vapor
            + 2. * c.snow_ice_vapor
            + d.snow_ice_vapor)
            / 6.,
        litter_liquid_vapor: (a.litter_liquid_vapor
            + 2. * b.litter_liquid_vapor
            + 2. * c.litter_liquid_vapor
            + d.litter_liquid_vapor)
            / 6.,
        litter_ice_vapor: (a.litter_ice_vapor
            + 2. * b.litter_ice_vapor
            + 2. * c.litter_ice_vapor
            + d.litter_ice_vapor)
            / 6.,
        power_w_m2: (a.power_w_m2 + 2. * b.power_w_m2 + 2. * c.power_w_m2 + d.power_w_m2) / 6.,
        integrals: CommonNodeIntegrals::default()
            .add_scaled(a.integrals, 1. / 6.)
            .add_scaled(b.integrals, 1. / 3.)
            .add_scaled(c.integrals, 1. / 3.)
            .add_scaled(d.integrals, 1. / 6.),
    }
}

#[allow(clippy::large_types_passed_by_value)] // The adaptive stage callback receives an immutable ledger snapshot.
fn rk4_step<F>(
    start: CommonNodeState,
    prefix_integrals: CommonNodeIntegrals,
    dt_s: f64,
    parameters: &NativeGroundParameters,
    stage_at: &mut F,
) -> Result<StepOutcome, NativeGroundError>
where
    F: FnMut(CommonNodeState, CommonNodeIntegrals) -> Result<CommonNodeStage, NativeGroundError>,
{
    let a = stage_at(start, prefix_integrals)?;
    if !(a.max_step_s.is_finite() && a.max_step_s > 0.)
        || dt_s > a.max_step_s.min(COMMON_NODE_MAX_STEP_S)
    {
        return Ok(StepOutcome::Retry);
    }
    let first = project_stage(start, dt_s / 2., a.rates, parameters)?;
    let StepOutcome::Surviving {
        state: b_state,
        integrals: a_integrals,
    } = first
    else {
        return Ok(match first {
            StepOutcome::Boundary(boundary) => StepOutcome::Boundary(boundary),
            _ => StepOutcome::Retry,
        });
    };
    let b = stage_at(b_state, prefix_integrals.add_scaled(a_integrals, 1.))?;
    if !(b.max_step_s.is_finite() && b.max_step_s > 0.)
        || dt_s > b.max_step_s.min(COMMON_NODE_MAX_STEP_S)
    {
        return Ok(StepOutcome::Retry);
    }
    let second = project_stage(start, dt_s / 2., b.rates, parameters)?;
    let StepOutcome::Surviving {
        state: c_state,
        integrals: b_integrals,
    } = second
    else {
        return Ok(match second {
            StepOutcome::Boundary(boundary) => StepOutcome::Boundary(boundary),
            _ => StepOutcome::Retry,
        });
    };
    let c = stage_at(c_state, prefix_integrals.add_scaled(b_integrals, 1.))?;
    if !(c.max_step_s.is_finite() && c.max_step_s > 0.)
        || dt_s > c.max_step_s.min(COMMON_NODE_MAX_STEP_S)
    {
        return Ok(StepOutcome::Retry);
    }
    let third = project_stage(start, dt_s, c.rates, parameters)?;
    let StepOutcome::Surviving {
        state: d_state,
        integrals: c_integrals,
    } = third
    else {
        return Ok(match third {
            StepOutcome::Boundary(boundary) => StepOutcome::Boundary(boundary),
            _ => StepOutcome::Retry,
        });
    };
    let d = stage_at(d_state, prefix_integrals.add_scaled(c_integrals, 1.))?;
    if !(d.max_step_s.is_finite() && d.max_step_s > 0.)
        || dt_s > d.max_step_s.min(COMMON_NODE_MAX_STEP_S)
    {
        return Ok(StepOutcome::Retry);
    }
    project_stage(
        start,
        dt_s,
        blended(a.rates, b.rates, c.rates, d.rates),
        parameters,
    )
}

/// Apply the zero-duration r19 contact projection from distinct snow/litter
/// inventories. It has no external flux; callers retain the independent
/// pre-contact operands for ledger reconstruction.
pub(super) fn project_contact(
    snow_ice: f64,
    litter_total: f64,
    litter_liquid: f64,
    litter_enthalpy: f64,
    snow_enthalpy: f64,
    parameters: &NativeGroundParameters,
) -> Result<CommonNodeProjection, NativeGroundError> {
    let enthalpy = litter_enthalpy + snow_enthalpy;
    match snow_litter_contact_equilibrium(
        snow_ice,
        litter_total,
        litter_liquid,
        enthalpy,
        parameters,
    )? {
        SnowContactEquilibrium::Surviving {
            snow_ice: survivor,
            total_liquid,
            temperature,
        } => {
            let litter_total = litter_total + snow_ice - survivor;
            let litter_ice = litter_total - total_liquid;
            if survivor <= 0.
                || !valid(litter_total)
                || !valid(total_liquid)
                || !valid(litter_ice)
                || litter_total > litter_capacity(parameters)?
            {
                return Err(NativeGroundError::Conservation(
                    "common-node contact projection",
                ));
            }
            Ok(CommonNodeProjection::Surviving(CommonNodeState {
                snow_ice: survivor,
                litter_total,
                litter_liquid: total_liquid,
                litter_ice,
                enthalpy,
                temperature_k: temperature,
            }))
        }
        SnowContactEquilibrium::Exhausted {
            litter_liquid,
            temperature,
        } => {
            let litter_total = litter_total + snow_ice;
            let litter_ice = litter_total - litter_liquid;
            if !valid(litter_total)
                || !valid(litter_liquid)
                || !valid(litter_ice)
                || litter_total > litter_capacity(parameters)?
            {
                return Err(NativeGroundError::Conservation(
                    "common-node contact exhaustion",
                ));
            }
            Ok(CommonNodeProjection::Exhausted(CommonNodeState {
                snow_ice: 0.,
                litter_total,
                litter_liquid,
                litter_ice,
                enthalpy,
                temperature_k: temperature,
            }))
        }
    }
}

fn valid(value: f64) -> bool {
    value.is_finite() && value >= 0.
}

fn litter_capacity(parameters: &NativeGroundParameters) -> Result<f64, NativeGroundError> {
    let capacity = 1000. * 0.12 * parameters.litter_depth_m;
    if !valid(capacity) || capacity <= 0. {
        return Err(NativeGroundError::Invalid("common-node litter capacity"));
    }
    Ok(capacity)
}

fn validate_projected_state(
    state: CommonNodeState,
    parameters: &NativeGroundParameters,
) -> Result<(), NativeGroundError> {
    let capacity = litter_capacity(parameters)?;
    if state.litter_total > capacity {
        return Err(NativeGroundError::Unsupported(
            "common-node litter capacity",
        ));
    }
    let SnowContactEquilibrium::Surviving {
        snow_ice,
        total_liquid,
        temperature,
    } = snow_litter_contact_equilibrium(
        state.snow_ice,
        state.litter_total,
        state.litter_liquid,
        state.enthalpy,
        parameters,
    )?
    else {
        return Err(NativeGroundError::Invalid(
            "common-node projected snow state",
        ));
    };
    let expected_ice = state.litter_total - total_liquid;
    if (state.snow_ice - snow_ice).abs() > 1e-9
        || (state.litter_liquid - total_liquid).abs() > 1e-9
        || (state.litter_ice - expected_ice).abs() > 1e-9
        || (state.temperature_k - temperature).abs() > 1e-9
    {
        return Err(NativeGroundError::Invalid("common-node state cache"));
    }
    Ok(())
}

/// Validate a published joint common-node state against the admitted phase
/// projector.  This is deliberately read-only publication validation: it does
/// not construct a solver state or normalize a report.
pub(super) fn validate_reported_state(
    snow_ice: f64,
    litter_total: f64,
    litter_liquid: f64,
    litter_ice: f64,
    enthalpy: f64,
    temperature_k: f64,
    parameters: &NativeGroundParameters,
) -> Result<(), NativeGroundError> {
    let state = CommonNodeState {
        snow_ice,
        litter_total,
        litter_liquid,
        litter_ice,
        enthalpy,
        temperature_k,
    };
    if snow_ice > 0. {
        return validate_projected_state(state, parameters);
    }
    if snow_ice != 0.
        || !valid(litter_total)
        || !valid(litter_liquid)
        || !valid(litter_ice)
        || !enthalpy.is_finite()
        || !temperature_k.is_finite()
        || (litter_liquid + litter_ice - litter_total).abs() > 1e-9
        || litter_total > litter_capacity(parameters)?
    {
        return Err(NativeGroundError::Invalid("common-node reported state"));
    }
    let (canonical_temperature, canonical_liquid, canonical_ice) =
        litter_inverse(enthalpy, litter_total, 0., parameters)?;
    if (temperature_k - canonical_temperature).abs() > 1e-9
        || (litter_liquid - canonical_liquid).abs() > 1e-9
        || (litter_ice - canonical_ice).abs() > 1e-9
    {
        return Err(NativeGroundError::Invalid("common-node reported state"));
    }
    Ok(())
}

/// Apply one finite external increment before, and only before, r19 phase
/// allocation. All mass rates are signed inward kg m^-2 s^-1 and power is
/// signed inward W m^-2. `q_lw` is liquid-facing litter vapor; `q_li` is
/// ice-facing litter vapor. The projection is intentionally not a clipping
/// operator: invalid donor/capacity states fail before mutation.
#[allow(clippy::similar_names)] // `q_li` and `q_si` are canonical litter-ice and snow-ice flux symbols.
#[allow(clippy::too_many_lines)] // All input guards and phase allocations precede mutation in one atomic projection.
pub(super) fn project_finite(
    state: CommonNodeState,
    dt_s: f64,
    q_si: f64,
    q_lw: f64,
    q_li: f64,
    power_w_m2: f64,
    parameters: &NativeGroundParameters,
) -> Result<CommonNodeProjection, NativeGroundError> {
    if !valid(state.snow_ice)
        || !valid(state.litter_total)
        || !valid(state.litter_liquid)
        || !valid(state.litter_ice)
        || !state.enthalpy.is_finite()
        || !state.temperature_k.is_finite()
        || state.snow_ice <= 0.
        || (state.litter_liquid + state.litter_ice - state.litter_total).abs() > 1e-9
        || !dt_s.is_finite()
        || dt_s < 0.
        || [q_si, q_lw, q_li, power_w_m2]
            .iter()
            .any(|value| !value.is_finite())
    {
        return Err(NativeGroundError::Invalid("common-node raw state"));
    }
    validate_projected_state(state, parameters)?;
    let snow_raw = state.snow_ice + dt_s * q_si;
    let litter_raw = state.litter_total + dt_s * (q_lw + q_li);
    let liquid_raw = state.litter_liquid + dt_s * q_lw;
    let enthalpy_trial = state.enthalpy + dt_s * power_w_m2;
    if !valid(snow_raw)
        || !valid(litter_raw)
        || !valid(liquid_raw)
        || liquid_raw > litter_raw
        || !enthalpy_trial.is_finite()
    {
        return Err(NativeGroundError::Unsupported(
            "common-node donor or mass support",
        ));
    }
    if litter_raw > litter_capacity(parameters)? {
        return Err(NativeGroundError::Unsupported(
            "common-node litter capacity",
        ));
    }
    // Exact sublimation exhaustion has no positive snow store to pass to r19.
    // It is an event boundary, not a clipped negative mass or a fallback.
    if snow_raw == 0. {
        let (temperature_k, litter_liquid, litter_ice) =
            litter_inverse(enthalpy_trial, litter_raw, 0., parameters)?;
        return Ok(CommonNodeProjection::Exhausted(CommonNodeState {
            snow_ice: 0.,
            litter_total: litter_raw,
            litter_liquid,
            litter_ice,
            enthalpy: enthalpy_trial,
            temperature_k,
        }));
    }
    match snow_litter_contact_equilibrium(
        snow_raw,
        litter_raw,
        liquid_raw,
        enthalpy_trial,
        parameters,
    )? {
        SnowContactEquilibrium::Surviving {
            snow_ice,
            total_liquid,
            temperature,
        } => {
            let melt = snow_raw - snow_ice;
            let litter_total = litter_raw + melt;
            let litter_ice = litter_total - total_liquid;
            if !valid(snow_ice)
                || snow_ice <= 0.
                || !valid(litter_total)
                || !valid(total_liquid)
                || !valid(litter_ice)
                || (litter_ice + total_liquid - litter_total).abs() > 1e-9
                || litter_total > litter_capacity(parameters)?
            {
                return Err(NativeGroundError::Conservation("common-node projection"));
            }
            Ok(CommonNodeProjection::Surviving(CommonNodeState {
                snow_ice,
                litter_total,
                litter_liquid: total_liquid,
                litter_ice,
                enthalpy: enthalpy_trial,
                temperature_k: temperature,
            }))
        }
        SnowContactEquilibrium::Exhausted {
            litter_liquid,
            temperature,
        } => {
            let litter_total = litter_raw + snow_raw;
            let litter_ice = litter_total - litter_liquid;
            if !valid(litter_total)
                || !valid(litter_liquid)
                || !valid(litter_ice)
                || (litter_ice + litter_liquid - litter_total).abs() > 1e-9
                || litter_total > litter_capacity(parameters)?
            {
                return Err(NativeGroundError::Conservation("common-node exhaustion"));
            }
            Ok(CommonNodeProjection::Exhausted(CommonNodeState {
                snow_ice: 0.,
                litter_total,
                litter_liquid,
                litter_ice,
                enthalpy: enthalpy_trial,
                temperature_k: temperature,
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CommonNodeAdvance, CommonNodeIntegrals, CommonNodeProjection, CommonNodeRates,
        CommonNodeStage, CommonNodeState, advance_rk4_adaptive, mass_stage, project_finite,
        states_agree,
    };
    use crate::native_ground::LF;
    use crate::native_ground::tests::parameters;

    fn state() -> CommonNodeState {
        let parameters = parameters();
        let snow_ice = 0.02;
        let litter_total = 0.04;
        let enthalpy = -100.;
        let dry = parameters.litter_depth_m
            * parameters.litter_dry_density_kg_m3
            * parameters.litter_specific_heat_j_kg_k;
        CommonNodeState {
            snow_ice,
            litter_total,
            litter_liquid: 0.,
            litter_ice: litter_total,
            enthalpy,
            temperature_k: 273.15 + enthalpy / (dry + 2100. * snow_ice + 2106. * litter_total),
        }
    }

    #[test]
    fn common_node_preserves_cold_surviving_ice_and_external_enthalpy() {
        let before = state();
        let CommonNodeProjection::Surviving(after) =
            project_finite(before, 10., -1e-5, 2e-6, 3e-6, -2., &parameters())
                .expect("cold projection")
        else {
            panic!("ice must survive");
        };
        assert!((after.enthalpy - (before.enthalpy - 20.)).abs() < 1e-12);
        assert!((after.snow_ice - 0.0199).abs() < 1e-12);
        assert!((after.litter_total - 0.04005).abs() < 1e-12);
        assert_eq!(after.litter_liquid.to_bits(), 0_f64.to_bits());
    }

    #[test]
    fn common_node_melts_snow_before_litter_ice() {
        let mut before = state();
        before.enthalpy = 0.;
        before.temperature_k = 273.15;
        let CommonNodeProjection::Surviving(after) =
            project_finite(before, 1., 0., 0., 0., LF * 0.01, &parameters())
                .expect("plateau projection")
        else {
            panic!("partial snow melt must survive");
        };
        assert!((after.snow_ice - 0.01).abs() < 1e-12);
        assert!((after.litter_total - 0.05).abs() < 1e-12);
        assert!((after.litter_liquid - 0.01).abs() < 1e-12);
        assert!((after.litter_ice - 0.04).abs() < 1e-12);
    }

    #[test]
    fn common_node_fractional_refinement_scales_state_and_gross_integral_budget() {
        let before = state();
        let mut perturbed = before;
        perturbed.snow_ice += 0.5e-9;
        assert!(states_agree(before, perturbed, 0.5));
        assert!(!states_agree(before, perturbed, 0.25));

        let coarse = CommonNodeIntegrals {
            snow_ice_vapor_in: 0.5e-9,
            ..CommonNodeIntegrals::default()
        };
        assert!(coarse.agrees(CommonNodeIntegrals::default(), 0.5));
        assert!(!coarse.agrees(CommonNodeIntegrals::default(), 0.25));
    }

    #[test]
    fn common_node_fractional_owner_divergence_rejects_opposing_faces() {
        let mut coarse = CommonNodeIntegrals::default();
        // Each face independently fits the 0.75 * 1e-6 J m-2 subbudget,
        // but their owner divergence must not cancel through the renderer.
        coarse.soil_faces[0] = 0.75e-6;
        coarse.soil_faces[1] = -0.75e-6;
        assert!(!coarse.agrees(CommonNodeIntegrals::default(), 0.75));
    }

    #[test]
    fn common_node_rk4_preserves_constant_raw_labels_and_enthalpy() {
        let before = state();
        let rates = CommonNodeRates {
            snow_ice_vapor: -1e-5,
            litter_liquid_vapor: 2e-6,
            litter_ice_vapor: 3e-6,
            power_w_m2: -2.,
            integrals: CommonNodeIntegrals {
                snow_shortwave: 2.,
                soil_top_debit: 3.,
                soil_top_credit: 3.,
                ..CommonNodeIntegrals::default()
            },
        };
        let CommonNodeAdvance {
            state: after,
            elapsed_s,
            integrals,
            ..
        } = advance_rk4_adaptive(before, 10., 4., &parameters(), |_, _| {
            Ok(CommonNodeStage {
                rates,
                max_step_s: 60.,
            })
        })
        .expect("accepted prefix");
        assert_eq!(elapsed_s.to_bits(), 10_f64.to_bits());
        assert!((after.enthalpy - (before.enthalpy + 10. * rates.power_w_m2)).abs() < 1e-12);
        assert!((after.snow_ice - (before.snow_ice + 10. * rates.snow_ice_vapor)).abs() < 1e-12);
        assert!((integrals.snow_shortwave - 20.).abs() < 1e-12);
        assert!((integrals.soil_top_debit - 30.).abs() < 1e-12);
        assert!((integrals.soil_top_credit - 30.).abs() < 1e-12);
        assert!(
            (after.litter_total
                - (before.litter_total
                    + 10. * (rates.litter_liquid_vapor + rates.litter_ice_vapor)))
                .abs()
                < 1e-12
        );
    }

    #[test]
    fn common_node_rk4_controller_accepts_only_projected_prefixes() {
        let before = state();
        let result = advance_rk4_adaptive(before, 12., 4., &parameters(), |_, _| {
            Ok(CommonNodeStage {
                rates: CommonNodeRates {
                    snow_ice_vapor: -1e-6,
                    litter_liquid_vapor: 0.,
                    litter_ice_vapor: 0.,
                    power_w_m2: -1.,
                    ..CommonNodeRates::default()
                },
                max_step_s: 60.,
            })
        })
        .expect("constant surface law");
        let CommonNodeAdvance {
            state: after,
            elapsed_s,
            ..
        } = result;
        assert_eq!(elapsed_s.to_bits(), 12_f64.to_bits());
        assert!((after.snow_ice - (before.snow_ice - 12e-6)).abs() < 1e-12);
        assert!((after.enthalpy - (before.enthalpy - 12.)).abs() < 1e-12);
    }

    #[test]
    fn common_node_localizes_cold_warming_h_zero_then_continues_in_time() {
        let mut before = state();
        before.enthalpy = -1.;
        let dry = parameters().litter_depth_m
            * parameters().litter_dry_density_kg_m3
            * parameters().litter_specific_heat_j_kg_k;
        before.temperature_k = 273.15
            + before.enthalpy / (dry + 2100. * before.snow_ice + 2106. * before.litter_total);
        let result = advance_rk4_adaptive(before, 0.3, 0.3, &parameters(), |_, _| {
            Ok(CommonNodeStage {
                rates: CommonNodeRates {
                    power_w_m2: 10.,
                    ..CommonNodeRates::default()
                },
                max_step_s: 60.,
            })
        })
        .expect("cold warming phase chart");
        assert_eq!(result.elapsed_s.to_bits(), 0.3_f64.to_bits());
        assert!((result.state.enthalpy - 2.).abs() <= 1e-6);
        assert!(result.state.snow_ice > 0.);
        assert!(!result.exhausted);
    }

    #[test]
    fn common_node_phase_clock_before_event_keeps_the_cold_prefix() {
        let mut before = state();
        before.enthalpy = -1.;
        let dry = parameters().litter_depth_m
            * parameters().litter_dry_density_kg_m3
            * parameters().litter_specific_heat_j_kg_k;
        before.temperature_k = 273.15
            + before.enthalpy / (dry + 2100. * before.snow_ice + 2106. * before.litter_total);
        let result = advance_rk4_adaptive(before, 0.05, 0.05, &parameters(), |_, _| {
            Ok(CommonNodeStage {
                rates: CommonNodeRates {
                    power_w_m2: 10.,
                    ..CommonNodeRates::default()
                },
                max_step_s: 60.,
            })
        })
        .expect("clock before cold phase event");
        assert_eq!(result.elapsed_s.to_bits(), 0.05_f64.to_bits());
        assert!((result.state.enthalpy + 0.5).abs() <= 1e-6);
        assert!(result.state.enthalpy < 0.);
    }

    #[test]
    fn common_node_localizes_plateau_freezing_w_zero_then_continues_in_time() {
        let mut before = state();
        before.enthalpy = 0.01 * LF;
        before.litter_liquid = 0.01;
        before.litter_ice = 0.03;
        before.temperature_k = 273.15;
        let result = advance_rk4_adaptive(before, 0.5, 0.5, &parameters(), |_, _| {
            Ok(CommonNodeStage {
                rates: CommonNodeRates {
                    power_w_m2: -10_000.,
                    ..CommonNodeRates::default()
                },
                max_step_s: 60.,
            })
        })
        .expect("freezing phase chart");
        assert_eq!(result.elapsed_s.to_bits(), 0.5_f64.to_bits());
        assert!(result.state.litter_liquid.abs() <= 1e-12);
        assert!((result.state.enthalpy - (before.enthalpy - 5000.)).abs() <= 1e-6);
        assert!(result.state.snow_ice > 0.);
        assert!(!result.exhausted);
    }

    #[test]
    fn common_node_rk4_uses_stage_rates_not_a_midpoint_rate() {
        let before = state();
        let CommonNodeAdvance { state: after, .. } =
            advance_rk4_adaptive(before, 0.8, 0.8, &parameters(), |stage, _| {
                Ok(CommonNodeStage {
                    rates: CommonNodeRates {
                        snow_ice_vapor: 0.,
                        litter_liquid_vapor: 0.,
                        litter_ice_vapor: 0.,
                        power_w_m2: 10. + 0.01 * stage.enthalpy * stage.enthalpy,
                        ..CommonNodeRates::default()
                    },
                    max_step_s: 60.,
                })
            })
            .expect("rk4 surface response");
        let midpoint_power = 10. + 0.01 * (before.enthalpy + 0.4 * 110.).powi(2);
        assert!((after.enthalpy - (before.enthalpy + 0.8 * midpoint_power)).abs() > 1e-3);
    }

    #[test]
    fn common_node_rk4_rechecks_cfl_at_each_tableau_state() {
        let before = state();
        let result = advance_rk4_adaptive(before, 0.8, 0.8, &parameters(), |stage, _| {
            Ok(CommonNodeStage {
                rates: CommonNodeRates {
                    snow_ice_vapor: 0.,
                    litter_liquid_vapor: 0.,
                    litter_ice_vapor: 0.,
                    power_w_m2: 100.,
                    ..CommonNodeRates::default()
                },
                max_step_s: if stage.enthalpy > -80. { 0.2 } else { 60. },
            })
        })
        .expect("controller refines to fresh stage CFL");
        let CommonNodeAdvance { elapsed_s, .. } = result;
        assert_eq!(elapsed_s.to_bits(), 0.8_f64.to_bits());
    }

    #[test]
    fn common_node_rk4_passes_cumulative_receipts_to_later_tableau_stages() {
        let mut seen = Vec::new();
        let result = advance_rk4_adaptive(state(), 0.8, 0.8, &parameters(), |_, cumulative| {
            seen.push(cumulative.soil_top_debit);
            Ok(CommonNodeStage {
                rates: CommonNodeRates {
                    integrals: CommonNodeIntegrals {
                        soil_top_debit: 2.,
                        soil_top_credit: 2.,
                        ..CommonNodeIntegrals::default()
                    },
                    ..CommonNodeRates::default()
                },
                max_step_s: 60.,
            })
        })
        .expect("positive-duration common-node clock");
        assert!(
            seen.iter().any(|value| *value > 0.),
            "later tableau states see paired soil receipts"
        );
        assert!((result.integrals.soil_top_debit - 1.6).abs() < 1e-12);
        assert!((result.integrals.soil_top_credit - 1.6).abs() < 1e-12);
    }

    #[test]
    fn common_node_localizes_variable_rate_exhaustion_with_projected_endpoint() {
        let mut before = state();
        before.enthalpy = 0.;
        before.temperature_k = 273.15;
        let a = 0.005;
        let b = 0.25;
        let melt = 0.001;
        let result = advance_rk4_adaptive(before, 4., 0.8, &parameters(), |stage, _| {
            Ok(CommonNodeStage {
                rates: CommonNodeRates {
                    snow_ice_vapor: -(a + b * stage.snow_ice),
                    power_w_m2: melt * LF,
                    integrals: CommonNodeIntegrals {
                        snow_ice_vapor_out: a + b * stage.snow_ice,
                        melt,
                        soil_faces: [2., -2., 0., 0., 0., 0., 0., 0., 0., 0.],
                        soil_top_debit: 2.,
                        soil_top_credit: -2.,
                        ..CommonNodeIntegrals::default()
                    },
                    ..CommonNodeRates::default()
                },
                max_step_s: 60.,
            })
        })
        .expect("localized exhaustion");
        assert!(result.exhausted);
        assert!(result.state.snow_ice.abs() <= 1e-12);
        let expected = (1. + b * before.snow_ice / (a + melt)).ln() / b;
        assert!((result.elapsed_s - expected).abs() <= 1e-6);
        assert!((result.remainder_s - (4. - expected)).abs() <= 1e-6);
        assert!(result.integrals.melt > 0.);
        assert!(result.integrals.snow_ice_vapor_out > 0.);
        assert!(
            (result.integrals.soil_top_debit + result.integrals.soil_top_credit).abs() <= 1e-12
        );
        assert!((result.integrals.soil_faces[0] + result.integrals.soil_faces[1]).abs() <= 1e-12);
    }

    #[test]
    fn common_node_terminal_mass_stage_keeps_one_sided_melt_receipt() {
        let mut before = state();
        before.enthalpy = LF * before.litter_total;
        before.litter_liquid = before.litter_total;
        before.litter_ice = 0.;
        before.temperature_k = 273.15;
        let melt = 0.001;
        let result = advance_rk4_adaptive(before, 4., 0.8, &parameters(), |stage, _| {
            // Ordinary bare stages have no melt.  The mass localizer's exact
            // S=0 k4 is instead the one-sided plateau endpoint and must keep
            // the phase receipt used for its mass velocity.
            let stage_melt = if stage.snow_ice == 0. { 0. } else { melt };
            Ok(CommonNodeStage {
                rates: CommonNodeRates {
                    snow_ice_vapor: -0.005,
                    power_w_m2: melt * LF,
                    integrals: CommonNodeIntegrals {
                        snow_ice_vapor_out: 0.005,
                        melt: stage_melt,
                        ..CommonNodeIntegrals::default()
                    },
                    ..CommonNodeRates::default()
                },
                max_step_s: 60.,
            })
        })
        .expect("one-sided terminal mass receipt");
        assert!(result.exhausted);
        assert!(result.state.snow_ice.abs() <= 1e-12);
        assert!(
            (result.integrals.melt - melt * result.elapsed_s).abs() <= 1e-12,
            "the exact S=0 k4 receipt must remain the one-sided plateau melt"
        );
    }

    #[test]
    fn common_node_mass_endpoint_rejects_genuinely_warm_full_liquid_state() {
        let parameters = parameters();
        let mut warm = state();
        warm.snow_ice = 0.;
        warm.litter_liquid = warm.litter_total;
        warm.litter_ice = 0.;
        warm.enthalpy = LF * warm.litter_total + 1.;
        let dry = parameters.litter_depth_m
            * parameters.litter_dry_density_kg_m3
            * parameters.litter_specific_heat_j_kg_k;
        warm.temperature_k = 273.15 + 1. / (dry + 4186. * warm.litter_total);
        let mut stage = |_, _| {
            Ok(CommonNodeStage {
                rates: CommonNodeRates {
                    snow_ice_vapor: -0.005,
                    power_w_m2: 0.001 * LF,
                    ..CommonNodeRates::default()
                },
                max_step_s: 60.,
            })
        };
        assert!(
            mass_stage(
                0.02,
                warm,
                CommonNodeIntegrals::default(),
                1.,
                true,
                &mut stage,
            )
            .expect("warm endpoint stage")
            .is_none(),
            "a warm S=0 state cannot borrow the one-sided plateau receipt"
        );
    }

    #[test]
    fn common_node_clock_before_variable_mass_event_has_no_negative_remainder() {
        let mut before = state();
        before.enthalpy = 0.;
        before.temperature_k = 273.15;
        let result = advance_rk4_adaptive(before, 0.2, 0.2, &parameters(), |stage, _| {
            Ok(CommonNodeStage {
                rates: CommonNodeRates {
                    snow_ice_vapor: -(0.005 + 0.25 * stage.snow_ice),
                    power_w_m2: 0.001 * LF,
                    ..CommonNodeRates::default()
                },
                max_step_s: 60.,
            })
        })
        .expect("clock completes before mass event");
        assert!(!result.exhausted);
        assert_eq!(result.elapsed_s.to_bits(), 0.2_f64.to_bits());
        assert_eq!(result.remainder_s.to_bits(), 0_f64.to_bits());
        assert!(result.state.snow_ice > 0.);
    }

    #[test]
    fn common_node_rejects_unfunded_liquid_withdrawal() {
        let result = project_finite(state(), 1., 0., -1., 0., 0., &parameters());
        assert!(result.is_err(), "no hidden liquid donor is permitted");
    }

    #[test]
    fn common_node_freezes_litter_before_any_snow_fabrication() {
        let mut before = state();
        before.enthalpy = 0.01 * LF;
        before.litter_liquid = 0.01;
        before.litter_ice = 0.03;
        before.temperature_k = 273.15;
        let CommonNodeProjection::Surviving(after) =
            project_finite(before, 1., 0., 0., 0., -0.005 * LF, &parameters())
                .expect("litter-first freeze")
        else {
            panic!("snow must survive");
        };
        assert_eq!(after.snow_ice.to_bits(), before.snow_ice.to_bits());
        assert!((after.litter_liquid - 0.005).abs() < 1e-12);
        assert!((after.litter_ice - 0.035).abs() < 1e-12);
        assert!((after.enthalpy - 0.005 * LF).abs() < 1e-9);
    }

    #[test]
    fn common_node_reports_full_melt_without_a_hidden_snow_store() {
        let mut before = state();
        before.enthalpy = 0.;
        before.temperature_k = 273.15;
        let CommonNodeProjection::Exhausted(after) = project_finite(
            before,
            1.,
            0.,
            0.,
            0.,
            LF * (before.snow_ice + before.litter_total + 0.01),
            &parameters(),
        )
        .expect("full melt") else {
            panic!("full melt must exhaust snow");
        };
        assert_eq!(after.snow_ice.to_bits(), 0_f64.to_bits());
        assert!((after.litter_total - 0.06).abs() < 1e-12);
        assert!((after.litter_liquid - 0.06).abs() < 1e-12);
        assert!(after.temperature_k > 273.15);
    }

    #[test]
    fn common_node_preserves_actual_subthreshold_snow_phase_gap() {
        // Frozen actual clock-52 stage operands, one representable energy
        // value below the full-melt threshold.
        let before = CommonNodeState {
            snow_ice: 3.426_728_477_359_881e-5,
            litter_total: 1.633_506_425_585_700_4e-1,
            litter_liquid: 1.633_506_425_585_700_4e-1,
            litter_ice: 0.,
            enthalpy: 5.449_377_435_753_896e4,
            temperature_k: 273.15,
        };
        let CommonNodeProjection::Surviving(after) = project_finite(
            before,
            1.770_833_333_333_333_4e-1,
            -7.887_164_114_495_036e-7,
            0.,
            0.,
            6.429_161_098_427_96e1,
            &parameters(),
        )
        .expect("subthreshold raw phase endpoint") else {
            panic!("subthreshold energy must retain snow");
        };
        assert!(after.snow_ice > 0.);
        assert_eq!(after.litter_ice.to_bits(), 0_f64.to_bits());
        assert_eq!(
            (after.litter_total - after.litter_liquid).to_bits(),
            0_f64.to_bits()
        );
        assert_eq!(after.temperature_k.to_bits(), 273.15_f64.to_bits());
    }

    #[test]
    fn common_node_sublimation_exhaustion_uses_the_bare_litter_inverse() {
        let before = state();
        let CommonNodeProjection::Exhausted(after) =
            project_finite(before, 1., -before.snow_ice, 0., 0., 0., &parameters())
                .expect("exact sublimation exhaustion")
        else {
            panic!("exact zero snow must become the exhaustion event");
        };
        assert_eq!(after.snow_ice.to_bits(), 0_f64.to_bits());
        assert_eq!(after.litter_total.to_bits(), before.litter_total.to_bits());
        assert_eq!(after.litter_liquid.to_bits(), 0_f64.to_bits());
        assert_eq!(after.litter_ice.to_bits(), before.litter_total.to_bits());
    }

    #[test]
    fn common_node_rejects_litter_capacity_before_projection() {
        let parameters = parameters();
        let mut before = state();
        before.litter_total = 1000. * 0.12 * parameters.litter_depth_m;
        before.litter_liquid = 0.;
        before.litter_ice = before.litter_total;
        let dry = parameters.litter_depth_m
            * parameters.litter_dry_density_kg_m3
            * parameters.litter_specific_heat_j_kg_k;
        before.temperature_k = 273.15
            + before.enthalpy / (dry + 2100. * before.snow_ice + 2106. * before.litter_total);
        let result = project_finite(before, 1., 0., 0., 1e-6, 0., &parameters);
        assert!(result.is_err(), "capacity excess cannot be projected away");
    }
}
