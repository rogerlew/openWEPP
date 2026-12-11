//! Detached EXP-005 chronological controller.  Only accepted fine supports
//! advance the cursor; coarse supports are estimator scratch.
#![allow(
    clippy::large_enum_variant,
    clippy::result_large_err,
    clippy::too_many_arguments
)] // Transactional failures retain complete attempted-work/evidence payloads; explicit solver operands avoid hot-path heap allocation.
use crate::adaptive_admission::{admit_elementary, AdmissionFailure, PhaseRole};
use crate::adaptive_solver::{
    solve_elementary, ElementaryCache, ElementaryFailure, ElementaryInput, PredictorHistory,
};
use crate::*;
use native_ground_radau_proof::{Receipt, NAMES};
use serde::{Deserialize, Serialize};

const N_FIELDS: usize = 30;
const N_RECEIPTS: usize = 22;
const DAY_S: f64 = 86_400.0;
const MIN_H: f64 = 1e-9;
#[derive(Clone, Copy, Debug, Serialize)]
pub struct ControllerFieldMetadata {
    pub name: &'static str,
    pub unit: &'static str,
    pub budget: f64,
    pub prefix_applicable: bool,
}

const CONTROLLER_FIELDS: [ControllerFieldMetadata; N_FIELDS] = [
    ControllerFieldMetadata {
        name: "litter.temperature_k",
        unit: "K",
        budget: 0.1,
        prefix_applicable: false,
    },
    ControllerFieldMetadata {
        name: "litter.liquid_kg_m2",
        unit: "kg m^-2",
        budget: 0.1,
        prefix_applicable: false,
    },
    ControllerFieldMetadata {
        name: "litter.ice_kg_m2",
        unit: "kg m^-2",
        budget: 0.1,
        prefix_applicable: false,
    },
    ControllerFieldMetadata {
        name: "soil0.temperature_k",
        unit: "K",
        budget: 0.1,
        prefix_applicable: false,
    },
    ControllerFieldMetadata {
        name: "soil0.liquid_kg_m2",
        unit: "kg m^-2",
        budget: 0.1,
        prefix_applicable: false,
    },
    ControllerFieldMetadata {
        name: "soil0.ice_kg_m2",
        unit: "kg m^-2",
        budget: 0.1,
        prefix_applicable: false,
    },
    ControllerFieldMetadata {
        name: "soil1.temperature_k",
        unit: "K",
        budget: 0.1,
        prefix_applicable: false,
    },
    ControllerFieldMetadata {
        name: "soil1.liquid_kg_m2",
        unit: "kg m^-2",
        budget: 0.1,
        prefix_applicable: false,
    },
    ControllerFieldMetadata {
        name: "soil1.ice_kg_m2",
        unit: "kg m^-2",
        budget: 0.1,
        prefix_applicable: false,
    },
    ControllerFieldMetadata {
        name: "soil2.temperature_k",
        unit: "K",
        budget: 0.1,
        prefix_applicable: false,
    },
    ControllerFieldMetadata {
        name: "soil2.liquid_kg_m2",
        unit: "kg m^-2",
        budget: 0.1,
        prefix_applicable: false,
    },
    ControllerFieldMetadata {
        name: "soil2.ice_kg_m2",
        unit: "kg m^-2",
        budget: 0.1,
        prefix_applicable: false,
    },
    ControllerFieldMetadata {
        name: "litter.gross_melt",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "soil0.gross_melt",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "soil1.gross_melt",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "soil2.gross_melt",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "litter.gross_freeze",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "soil0.gross_freeze",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "soil1.gross_freeze",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "soil2.gross_freeze",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "litter.liquid_in",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "litter.liquid_out",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "litter.ice_in",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "litter.ice_out",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "litter.signed_phase",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "soil0.signed_phase",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "soil1.signed_phase",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "soil2.signed_phase",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "litter.signed_liquid_vapor",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
    ControllerFieldMetadata {
        name: "litter.signed_ice_vapor",
        unit: "kg m^-2",
        budget: 1.,
        prefix_applicable: true,
    },
];

#[derive(Clone, Debug, Deserialize)]
pub struct TrajectoryInput {
    pub case_id: String,
    pub geometry: GeometryInput,
    pub z0: [f64; N_PHYSICAL],
    pub forcing: Vec<ForcingInput>,
    #[serde(default)]
    pub trace: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct TrajectoryWork {
    pub elementary_solves: u64,
    pub stage_evaluations: u64,
    pub residual_assemblies: u64,
    pub matrix_builds: u64,
    pub matrix_reuses: u64,
    pub linear_solves: u64,
    pub damping_trials: u64,
    pub correction_attempts: u64,
    pub predictor_domain_backoffs: u64,
    pub inherited_factor_uses: u64,
    pub matrix_refreshes: u64,
    pub accepted_branch_changes: u64,
    pub root_isolations: u64,
    pub root_brackets: u64,
    pub root_bisections: u64,
    pub scalar_probes: u64,
    pub inverse_calls: u64,
    pub inverse_iterations: u64,
    pub threshold_bisections: u64,
    pub accepted_macro_supports: u64,
    pub rejected_macro_supports: u64,
    pub event_brackets: u64,
    pub event_bisections: u64,
    pub event_replays: u64,
    pub committed_s: f64,
    pub completed_days: u64,
}

#[derive(Clone, Debug, Default)]
struct DailyWork {
    elementary_solves: u64,
    stage_evaluations: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct StateView {
    pub litter: OwnerView,
    pub soil: [SoilView; 3],
}
#[derive(Clone, Debug, Serialize)]
pub struct OwnerView {
    pub temperature_k: f64,
    pub liquid_kg_m2: f64,
    pub ice_kg_m2: f64,
    pub enthalpy_j_m2: f64,
}
#[derive(Clone, Debug, Serialize)]
pub struct SoilView {
    pub temperature_k: f64,
    pub liquid_kg_m2: f64,
    pub ice_kg_m2: f64,
    pub enthalpy_j_m2: f64,
    pub total_water_kg_m2: f64,
}
#[derive(Clone, Debug, Serialize)]
pub struct ReceiptView {
    pub integrals: [f64; N_RECEIPTS],
    pub gross_melt_kg_m2: [f64; 4],
    pub gross_freeze_kg_m2: [f64; 4],
}
#[derive(Clone, Debug, Serialize)]
pub struct HourlyOutput {
    pub interval_id: u64,
    pub completed_s: f64,
    pub poststate: StateView,
    pub receipt: ReceiptView,
}
#[derive(Clone, Debug, Serialize)]
pub struct DailyOutput {
    pub completed_s: f64,
    pub poststate: StateView,
    /// Fine-only physical transfers committed since the preceding exact day
    /// boundary. This is independent from controller indications.
    pub receipt: ReceiptView,
    pub controller_indications: [f64; N_FIELDS],
}
#[derive(Clone, Debug, Serialize)]
pub struct FineHalfTrace {
    pub start_s: f64,
    pub end_s: f64,
    pub endpoint_y: [f64; 5],
    pub endpoint_state: StateView,
    pub receipt: ReceiptView,
    pub stage_z: [[f64; 5]; 2],
    pub initial_y: [f64; 5],
    pub residual: [[f64; 5]; 2],
    pub stage_vapor_modes: [[i8; 2]; 2],
    pub tau: [f64; 5],
    pub gross_enclosures: GrossEnclosures,
    pub root_enclosures: Vec<RootTrace>,
}
#[derive(Clone, Debug, Serialize)]
pub struct GrossEnclosures {
    pub melt: [[f64; 2]; 4],
    pub freeze: [[f64; 2]; 4],
}
#[derive(Clone, Debug, Serialize)]
pub struct RootTrace {
    pub key: EventKeyTrace,
    pub lo_s: f64,
    pub hi_s: f64,
    pub direction: i8,
}
#[derive(Clone, Debug, Serialize)]
pub struct EventKeyTrace {
    pub owner: EventOwnerTrace,
    pub boundary: &'static str,
}
#[derive(Clone, Debug, Serialize)]
pub enum EventOwnerTrace {
    Litter,
    SoilLayer(u8),
}
#[derive(Clone, Debug, Serialize)]
pub struct EventTrace {
    pub key: EventKeyTrace,
    pub lo_s: f64,
    pub hi_s: f64,
    pub direction: i8,
    pub ordinal: u64,
}
#[derive(Clone, Debug, Serialize)]
pub struct EventReplayTrace {
    pub start_s: f64,
    pub start_y: [f64; 5],
    pub selected_from_end_s: f64,
    pub selected_members: Vec<EventMemberTrace>,
    pub replay_count: u64,
}
#[derive(Clone, Debug, Serialize)]
pub struct EventMemberTrace {
    pub key: EventKeyTrace,
    pub direction: i8,
    /// Per-key/direction ordinal from the immutable original fine-root
    /// inventory used to propose this replay (not the global commit ordinal).
    pub ordinal: u64,
    pub lo_s: f64,
    pub hi_s: f64,
}
#[derive(Clone, Debug, Serialize)]
pub struct AcceptedSupportTrace {
    pub start_s: f64,
    pub end_s: f64,
    pub eta: f64,
    pub coarse_endpoint_y: [f64; 5],
    /// Actual admitted coarse endpoint operands used in C/F indications.
    /// This is trace evidence only; it does not replace independent physics
    /// reconstruction from conserved coordinates.
    pub coarse_endpoint_state: StateView,
    pub coarse_initial_y: [f64; 5],
    pub coarse_stage_z: [[f64; 5]; 2],
    pub coarse_residual: [[f64; 5]; 2],
    pub coarse_tau: [f64; 5],
    pub coarse_phase_scalar_residuals: [f64; 8],
    pub coarse_phase_enclosure_residuals: [[f64; 2]; 8],
    pub coarse_phase_scalar_closed: [bool; 8],
    pub coarse_phase_interval_closed: [bool; 8],
    pub coarse_receipt: ReceiptView,
    pub coarse_gross_enclosures: GrossEnclosures,
    pub fine_halves: [FineHalfTrace; 2],
    pub indications: [f64; N_FIELDS],
    pub indication_enclosures: [[f64; 2]; N_FIELDS],
    pub indication_upper_bounds: [f64; N_FIELDS],
    pub events: Vec<EventTrace>,
    pub event_replay: Option<EventReplayTrace>,
}
#[derive(Clone, Debug, Serialize)]
pub struct TrajectoryOutput {
    pub case_id: String,
    pub status: &'static str,
    pub rollback: bool,
    pub completed_s: f64,
    pub completed_days: u64,
    pub receipt_names: &'static [&'static str],
    pub controller_fields: &'static [ControllerFieldMetadata; N_FIELDS],
    pub controller_field_names: [&'static str; N_FIELDS],
    pub prefix_indication_totals: [f64; N_FIELDS],
    pub initial_state: StateView,
    pub final_state: StateView,
    pub hourly: Vec<HourlyOutput>,
    pub daily: Vec<DailyOutput>,
    pub work: TrajectoryWork,
    pub accepted_supports: Option<Vec<AcceptedSupportTrace>>,
}

#[derive(Clone, Debug, Serialize)]
pub enum TrajectoryError {
    InvalidInput {
        field: &'static str,
    },
    NumericalFailure {
        error: AdaptiveFailure,
        attempted_work: TrajectoryWork,
        rollback: bool,
    },
    WorkLimit {
        limit: &'static str,
        attempted_work: TrajectoryWork,
        rollback: bool,
    },
    RejectedAtMinimum {
        attempted_work: TrajectoryWork,
        rollback: bool,
    },
}
#[derive(Clone, Debug, Serialize)]
pub enum AdaptiveFailure {
    EventIdentityUnresolved { stage: &'static str },
    EventLocalizationUnrepresentable { start_s: f64, original_h_s: f64 },
    Support { error: SupportError },
    Elementary { kind: &'static str, detail: String },
    Admission { kind: &'static str, detail: String },
}
fn elementary_failure(error: ElementaryFailure) -> AdaptiveFailure {
    let kind = match error {
        ElementaryFailure::InvalidInput { .. } => "InvalidInput",
        ElementaryFailure::NonFinite { .. } => "NonFinite",
        ElementaryFailure::DomainPredictionExhausted => "DomainPredictionExhausted",
        ElementaryFailure::Primitive { .. } => "Primitive",
        ElementaryFailure::NonlinearSupportFailure => "NonlinearSupportFailure",
    };
    AdaptiveFailure::Elementary {
        kind,
        detail: format!("{error:?}"),
    }
}
fn admission_failure(error: AdmissionFailure) -> AdaptiveFailure {
    let kind = match error {
        AdmissionFailure::NonFinite { operand } => {
            return AdaptiveFailure::Support {
                error: SupportError::NonFinite { operand },
            }
        }
        AdmissionFailure::Unresolved => "Unresolved",
        AdmissionFailure::FinePhaseMismatch => "FinePhaseMismatch",
        AdmissionFailure::HardDomain => "HardDomain",
        AdmissionFailure::HardClosure => "HardClosure",
        AdmissionFailure::Helper(error) => return AdaptiveFailure::Support { error },
    };
    AdaptiveFailure::Admission {
        kind,
        detail: format!("{error:?}"),
    }
}

enum SupportAttempt {
    Retry,
    Rejected(RejectedAdaptiveAttempt),
    Hard(TrajectoryError),
}
/// One actual EXP-005 elementary attempt.  Historical fixed-support output is
/// deliberately not reconstructed here: controller, trace, and accounting own
/// the solved elementary payload and its independent admission evidence.
struct AdaptiveAttempt {
    elementary: crate::adaptive_solver::ElementaryOutput,
    admitted: crate::adaptive_admission::AdmittedElementary,
}
struct RejectedAdaptiveAttempt {
    elementary: crate::adaptive_solver::ElementaryOutput,
    failure: AdmissionFailure,
    rejected: crate::adaptive_admission::RejectedElementary,
}
enum MacroLeg {
    Complete(AdaptiveAttempt),
    Boundary(RejectedAdaptiveAttempt),
}
enum MacroScratch {
    Complete {
        coarse: AdaptiveAttempt,
        fine_a: MacroLeg,
        fine_b: MacroLeg,
    },
    Retry,
}
enum Localization {
    Localized {
        scratch: MacroScratch,
        h_s: f64,
        replays: u64,
        selected: Vec<crate::adaptive_dense::RootEnclosure>,
        fresh_group: Vec<crate::adaptive_dense::RootEnclosure>,
    },
    StagnationRetry,
    NumericalRetry,
}

fn shift_root(
    mut root: crate::adaptive_dense::RootEnclosure,
    start: f64,
    end: f64,
) -> Result<crate::adaptive_dense::RootEnclosure, SupportError> {
    let duration = end - start;
    if !start.is_finite() || !end.is_finite() || !root.lo_s.is_finite() || !root.hi_s.is_finite() {
        return Err(SupportError::NonFinite {
            operand: "event_root_time",
        });
    }
    if duration <= 0. || root.lo_s < 0. || root.lo_s > root.hi_s || root.hi_s > duration {
        return Err(SupportError::InvalidInput {
            field: "event_root_support",
        });
    }
    // Exact source boundaries retain the represented support times. Interior
    // addition is outward rounded and intersected with its known time domain.
    root.lo_s = if root.lo_s == 0. {
        start
    } else if root.lo_s == duration {
        end
    } else {
        (start + root.lo_s).next_down().max(start)
    };
    root.hi_s = if root.hi_s == duration {
        end
    } else if root.hi_s == 0. {
        start
    } else {
        (start + root.hi_s).next_up().min(end)
    };
    Ok(root)
}
fn leg_roots(
    leg: &MacroLeg,
    start: f64,
    end: f64,
) -> Result<Vec<crate::adaptive_dense::RootEnclosure>, SupportError> {
    let roots = match leg {
        MacroLeg::Complete(x) => &x.admitted.roots,
        MacroLeg::Boundary(x) => &x.rejected.roots,
    };
    roots
        .iter()
        .map(|root| shift_root(*root, start, end))
        .collect()
}
fn event_order(root: &crate::adaptive_dense::RootEnclosure) -> (u8, u8, u8, i8) {
    use crate::adaptive_dense::{BoundaryKind as B, EventOwner as O};
    let boundary = match root.key.boundary_kind() {
        B::EnthalpyZero => 0,
        B::LiquidCapacity => 1,
        B::SoilFreezing => 2,
        B::SoilCapOnset => 3,
        B::SoilSaturationDry => 4,
        B::SoilWarmKersten => 5,
    };
    let owner = match root.key.owner() {
        O::Litter => 0,
        O::SoilLayer(i) => i + 1,
    };
    (u8::from(boundary >= 3), owner, boundary, root.direction)
}
fn same_members(
    a: &[crate::adaptive_dense::RootEnclosure],
    b: &[crate::adaptive_dense::RootEnclosure],
) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(a, b)| a.key == b.key && a.direction == b.direction)
}
/// A first-occurrence window cannot grow through transitive overlap.
fn checked_group(
    roots: &[crate::adaptive_dense::RootEnclosure],
) -> Result<Vec<crate::adaptive_dense::RootEnclosure>, ()> {
    if roots.is_empty()
        || roots.iter().any(|r| {
            !r.lo_s.is_finite()
                || !r.hi_s.is_finite()
                || r.lo_s > r.hi_s
                || r.hi_s - r.lo_s > 1e-6
                || !matches!(r.direction, -1 | 1)
        })
    {
        return Err(());
    }
    let first = roots.iter().map(|r| r.lo_s).fold(f64::INFINITY, f64::min);
    let mut group = Vec::new();
    for root in roots {
        if root.hi_s - first <= 1e-6 {
            group.push(*root);
        } else if root.lo_s - first <= 1e-6 {
            return Err(());
        }
    }
    group.sort_by(|a, b| {
        event_order(a)
            .cmp(&event_order(b))
            .then_with(|| a.lo_s.total_cmp(&b.lo_s))
            .then_with(|| a.hi_s.total_cmp(&b.hi_s))
    });
    if group
        .windows(2)
        .any(|p| p[0].key == p[1].key && p[0].direction == p[1].direction && p[0].hi_s >= p[1].lo_s)
    {
        return Err(());
    }
    if group.is_empty() {
        Err(())
    } else {
        Ok(group)
    }
}
fn macro_roots(
    scratch: &MacroScratch,
    start: f64,
    h: f64,
) -> Result<Vec<crate::adaptive_dense::RootEnclosure>, SupportError> {
    let MacroScratch::Complete { fine_a, fine_b, .. } = scratch else {
        return Ok(Vec::new());
    };
    let middle = start + h / 2.;
    let mut roots = leg_roots(fine_a, start, middle)?;
    roots.extend(leg_roots(fine_b, middle, start + h)?);
    Ok(roots)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EventObservation {
    Before,
    Post { admitted_bridge: bool },
    Unknown,
}
fn occurrence_ordinal(
    roots: &[crate::adaptive_dense::RootEnclosure],
    root: &crate::adaptive_dense::RootEnclosure,
) -> Option<u64> {
    if roots.iter().filter(|r| *r == root).count() != 1 {
        return None;
    }
    let mut ordinal = 1;
    for other in roots
        .iter()
        .filter(|r| r.key == root.key && r.direction == root.direction && *r != root)
    {
        if other.hi_s < root.lo_s {
            ordinal += 1;
        } else if other.lo_s <= root.hi_s {
            return None;
        }
    }
    Some(ordinal)
}
fn same_occurrences(
    original: &[crate::adaptive_dense::RootEnclosure],
    selected: &[crate::adaptive_dense::RootEnclosure],
    fresh: &[crate::adaptive_dense::RootEnclosure],
    group: &[crate::adaptive_dense::RootEnclosure],
) -> bool {
    same_members(selected, group)
        && selected.iter().zip(group).all(|(a, b)| {
            occurrence_ordinal(original, a)
                .zip(occurrence_ordinal(fresh, b))
                .is_some_and(|(x, y)| x == y)
        })
}
fn event_observation(
    roots: &[crate::adaptive_dense::RootEnclosure],
    original: &[crate::adaptive_dense::RootEnclosure],
    selected: &[crate::adaptive_dense::RootEnclosure],
    end: f64,
    admitted: bool,
    scalar_phase_bridge: bool,
    certified_before: bool,
    certified_outgoing: bool,
) -> EventObservation {
    if roots.is_empty() {
        return if admitted && certified_before {
            EventObservation::Before
        } else {
            EventObservation::Unknown
        };
    }
    let Ok(group) = checked_group(roots) else {
        return EventObservation::Unknown;
    };
    if !same_occurrences(original, selected, roots, &group) || !certified_outgoing {
        return EventObservation::Unknown;
    }
    let first = group.iter().map(|r| r.lo_s).fold(f64::INFINITY, f64::min);
    let narrow =
        roots.len() == group.len() && end - first <= 1e-6 && group.iter().all(|r| r.hi_s <= end);
    if admitted {
        EventObservation::Post {
            admitted_bridge: narrow,
        }
    } else if scalar_phase_bridge {
        EventObservation::Post {
            admitted_bridge: false,
        }
    } else {
        EventObservation::Unknown
    }
}
fn endpoint_side(
    stage: &StageOutput,
    g: &GeometryInput,
    key: crate::adaptive_dense::BoundaryKey,
    work: &mut TrajectoryWork,
) -> Result<i8, SupportError> {
    use crate::adaptive_dense::{BoundaryKind as B, EventOwner as O};
    work.scalar_probes += 1;
    let (value, boundary) = match (key.owner(), key.boundary_kind()) {
        (O::Litter, B::EnthalpyZero) => (stage.y[1], 0.),
        (O::Litter, B::LiquidCapacity) => (stage.y[1], crate::caloric::LF * stage.y[0]),
        (O::SoilLayer(i), B::SoilFreezing) => (
            stage.projected.soil[usize::from(i)].temperature_k,
            crate::caloric::TF,
        ),
        (O::SoilLayer(i), B::SoilCapOnset) => {
            let i = usize::from(i);
            let t = stage.projected.soil[i].temperature_k;
            if t >= crate::caloric::TF {
                return Ok(1);
            }
            let capacity = 1000. * g.soil_layer_depths_m[i] * g.soil_porosity;
            let x = crate::caloric::LF * (crate::caloric::TF - t)
                / (9.80616 * t * g.soil_saturated_suction_m);
            (
                capacity.ln() - x.ln() / g.soil_clapp_hornberger_b,
                g.soil_total_water_kg_m2[i].ln(),
            )
        }
        (O::SoilLayer(i), B::SoilSaturationDry) => {
            let i = usize::from(i);
            let soil = stage.projected.soil[i];
            let sr = (soil.liquid_kg_m2 / (1000. * g.soil_layer_depths_m[i])
                + soil.ice_kg_m2 / (917. * g.soil_layer_depths_m[i]))
                / g.soil_porosity;
            (1e-7, sr)
        }
        _ => {
            return Err(SupportError::InvalidInput {
                field: "event_endpoint_key",
            })
        }
    };
    if !value.is_finite() || !boundary.is_finite() {
        return Err(SupportError::NonFinite {
            operand: "event_endpoint_side",
        });
    }
    Ok(if value < boundary {
        -1
    } else if value > boundary {
        1
    } else {
        0
    })
}
fn endpoint_sides(
    scratch: &MacroScratch,
    g: &GeometryInput,
    selected: &[crate::adaptive_dense::RootEnclosure],
    work: &mut TrajectoryWork,
) -> Result<(bool, bool), SupportError> {
    let MacroScratch::Complete { fine_b, .. } = scratch else {
        return Ok((false, false));
    };
    let stage = match fine_b {
        MacroLeg::Complete(x) => &x.admitted.stages[1],
        MacroLeg::Boundary(x) => &x.rejected.stages[1],
    };
    let mut before = true;
    let mut outgoing = true;
    for root in selected {
        let side = endpoint_side(stage, g, root.key, work)?;
        before &= side == -root.direction;
        outgoing &= side == root.direction || side == 0;
    }
    Ok((before, outgoing))
}
#[derive(Default)]
struct EventBudget {
    brackets: u16,
    replays: u16,
}
fn charge_event(
    budget: &mut EventBudget,
    work: &mut TrajectoryWork,
    replay: bool,
) -> Result<(), TrajectoryError> {
    let (count, limit) = if replay {
        budget.replays += 1;
        work.event_replays += 1;
        (budget.replays, "event_replays")
    } else {
        budget.brackets += 1;
        work.event_brackets += 1;
        (budget.brackets, "event_brackets")
    };
    if count > 64 {
        return Err(TrajectoryError::WorkLimit {
            limit,
            attempted_work: work.clone(),
            rollback: true,
        });
    }
    Ok(())
}
fn fine_disposition(scratch: &MacroScratch) -> (bool, bool) {
    let MacroScratch::Complete { fine_a, fine_b, .. } = scratch else {
        return (false, false);
    };
    let admitted = |leg: &MacroLeg| matches!(leg, MacroLeg::Complete(_));
    let bridge = |leg: &MacroLeg| match leg {
        MacroLeg::Complete(_) => true,
        MacroLeg::Boundary(x) => {
            x.failure == AdmissionFailure::FinePhaseMismatch
                && x.rejected.phase.scalar_closed.iter().any(|closed| !closed)
        }
    };
    (
        admitted(fine_a) && admitted(fine_b),
        bridge(fine_a) && bridge(fine_b),
    )
}
fn event_identity_failure(stage: &'static str, work: &TrajectoryWork) -> TrajectoryError {
    TrajectoryError::NumericalFailure {
        error: AdaptiveFailure::EventIdentityUnresolved { stage },
        attempted_work: work.clone(),
        rollback: true,
    }
}
fn require_known_observation(
    value: EventObservation,
    work: &TrajectoryWork,
) -> Result<EventObservation, TrajectoryError> {
    if value == EventObservation::Unknown {
        Err(event_identity_failure("fresh_membership_or_side", work))
    } else {
        Ok(value)
    }
}
fn stalled_event_bracket(
    start: f64,
    original_h: f64,
    budget: &EventBudget,
    work: &TrajectoryWork,
) -> Result<Localization, TrajectoryError> {
    if budget.replays >= 64 {
        return Err(TrajectoryError::WorkLimit {
            limit: "event_replays",
            attempted_work: work.clone(),
            rollback: true,
        });
    }
    let half = original_h * 0.5;
    if half.is_finite()
        && half >= MIN_H
        && half < original_h
        && (start + half).is_finite()
        && start + half > start
    {
        // Caller rejects/halves the original proposal, retaining charged work
        // and committed predictor history; this scratch scope publishes nothing.
        return Ok(Localization::StagnationRetry);
    }
    Err(TrajectoryError::NumericalFailure {
        error: AdaptiveFailure::EventLocalizationUnrepresentable {
            start_s: start,
            original_h_s: original_h,
        },
        attempted_work: work.clone(),
        rollback: true,
    })
}
fn localize_event_group(
    input: &TrajectoryInput,
    forcing: &ForcingInput,
    source: [f64; 5],
    start: f64,
    original_h: f64,
    observed: MacroScratch,
    work: &mut TrajectoryWork,
    daily: &mut DailyWork,
    budget: &mut EventBudget,
) -> Result<Localization, TrajectoryError> {
    let roots = macro_roots(&observed, start, original_h).map_err(|error| {
        TrajectoryError::NumericalFailure {
            error: AdaptiveFailure::Support { error },
            attempted_work: work.clone(),
            rollback: true,
        }
    })?;
    let selected = match checked_group(&roots) {
        Ok(group) => group,
        Err(()) => return Err(event_identity_failure("original_group", work)),
    };
    // Original fine roots witness an occurrence. Their right endpoint proposes
    // a new solve; it is never treated as a certified post-event replay.
    let mut lo = start;
    let mut hi = start + original_h;
    let mut proposal = selected.iter().map(|r| r.hi_s).fold(start, f64::max);
    charge_event(budget, work, false)?;
    for replay in 1..=64 {
        if proposal <= lo || proposal > hi || proposal - start < MIN_H {
            return Err(TrajectoryError::RejectedAtMinimum {
                attempted_work: work.clone(),
                rollback: true,
            });
        }
        charge_event(budget, work, true)?;
        let mut scratch_cache = ElementaryCache::default();
        let fresh = run_macro(
            input,
            forcing,
            source,
            start,
            proposal,
            work,
            daily,
            &mut scratch_cache,
            None,
        )?;
        if matches!(fresh, MacroScratch::Retry) {
            // A charged canonical nonlinear support failure is not an event
            // membership observation. It retains the ordinary numerical retry.
            return Ok(Localization::NumericalRetry);
        }
        let got = macro_roots(&fresh, start, proposal - start).map_err(|error| {
            TrajectoryError::NumericalFailure {
                error: AdaptiveFailure::Support { error },
                attempted_work: work.clone(),
                rollback: true,
            }
        })?;
        let (admitted, bridge) = fine_disposition(&fresh);
        let (before, outgoing) =
            endpoint_sides(&fresh, &input.geometry, &selected, work).map_err(|error| {
                TrajectoryError::NumericalFailure {
                    error: AdaptiveFailure::Support { error },
                    attempted_work: work.clone(),
                    rollback: true,
                }
            })?;
        let observation = event_observation(
            &got, &roots, &selected, proposal, admitted, bridge, before, outgoing,
        );
        #[cfg(feature = "profile")]
        eprintln!("localization_step lo={lo:.17e} hi={hi:.17e} proposal={proposal:.17e} observation={observation:?} admitted={admitted} bridge={bridge} before={before} outgoing={outgoing} selected={selected:?} got={got:?}");
        let observation = require_known_observation(observation, work)?;
        match observation {
            EventObservation::Before => lo = proposal,
            EventObservation::Post {
                admitted_bridge: true,
            } => {
                return Ok(Localization::Localized {
                    scratch: fresh,
                    h_s: proposal - start,
                    replays: replay,
                    selected,
                    fresh_group: checked_group(&got).map_err(|_| {
                        TrajectoryError::InvalidInput {
                            field: "fresh_event_group",
                        }
                    })?,
                })
            }
            EventObservation::Post {
                admitted_bridge: false,
            } => hi = proposal,
            // Failure/uncertainty is no observation of either side. Return to
            // canonical proposal refinement without corrupting this bracket.
            EventObservation::Unknown => {
                #[cfg(feature = "profile")]
                eprintln!("localization_unknown start={start:.17e} end={proposal:.17e} admitted={admitted} scalar_bridge={bridge} before={before} outgoing={outgoing} selected={selected:?} got={got:?}");
                return Err(event_identity_failure("fresh_membership_or_side", work));
            }
        }
        let middle = lo + (hi - lo) * 0.5;
        if middle == lo || middle == hi {
            return stalled_event_bracket(start, original_h, budget, work);
        }
        work.event_bisections += 1;
        proposal = middle;
    }
    Err(TrajectoryError::WorkLimit {
        limit: "event_replays",
        attempted_work: work.clone(),
        rollback: true,
    })
}

/// Scratch C+2F transaction.  It publishes neither cache/history nor caller
/// state; each elementary call charges its own attempted work.
fn run_macro(
    input: &TrajectoryInput,
    forcing: &ForcingInput,
    z0: [f64; 5],
    start_s: f64,
    end_s: f64,
    work: &mut TrajectoryWork,
    daily: &mut DailyWork,
    cache: &mut ElementaryCache,
    history: Option<PredictorHistory>,
) -> Result<MacroScratch, TrajectoryError> {
    let h_s = end_s - start_s;
    let middle_s = start_s + h_s / 2.;
    let mut coarse_cache = ElementaryCache::default();
    let coarse = match support(
        input,
        forcing,
        z0,
        start_s,
        end_s,
        work,
        daily,
        false,
        &mut coarse_cache,
        history,
    ) {
        Ok(x) => x,
        Err(SupportAttempt::Hard(e)) => return Err(e),
        _ => return Ok(MacroScratch::Retry),
    };
    let a = match support(
        input, forcing, z0, start_s, middle_s, work, daily, true, cache, history,
    ) {
        Ok(x) => MacroLeg::Complete(x),
        Err(SupportAttempt::Rejected(x)) => MacroLeg::Boundary(x),
        Err(SupportAttempt::Hard(e)) => return Err(e),
        Err(SupportAttempt::Retry) => return Ok(MacroScratch::Retry),
    };
    let az = match &a {
        MacroLeg::Complete(x) => x.elementary.stage_z[1],
        MacroLeg::Boundary(x) => x.elementary.stage_z[1],
    };
    let b = match support(
        input,
        forcing,
        az,
        middle_s,
        end_s,
        work,
        daily,
        true,
        cache,
        match &a {
            MacroLeg::Complete(x) if x.admitted.roots.is_empty() => Some(PredictorHistory {
                previous_zdot: x.elementary.initial_zdot,
                previous_h_s: middle_s - start_s,
                allow_difference: true,
            }),
            MacroLeg::Complete(_) | MacroLeg::Boundary(_) => None,
        },
    ) {
        Ok(x) => MacroLeg::Complete(x),
        Err(SupportAttempt::Rejected(x)) => MacroLeg::Boundary(x),
        Err(SupportAttempt::Hard(e)) => return Err(e),
        Err(SupportAttempt::Retry) => return Ok(MacroScratch::Retry),
    };
    Ok(MacroScratch::Complete {
        coarse,
        fine_a: a,
        fine_b: b,
    })
}

fn receipt(output: &AdaptiveAttempt) -> Result<ReceiptView, TrajectoryError> {
    let melt = output.admitted.gross_melt;
    let freeze = output.admitted.gross_freeze;
    Ok(ReceiptView {
        integrals: output.admitted.receipt_integrals,
        gross_melt_kg_m2: melt,
        gross_freeze_kg_m2: freeze,
    })
}
fn state_from_stage(stage: &StageOutput) -> StateView {
    let litter = stage.projected.litter;
    let soil = stage.projected.soil;
    StateView {
        litter: OwnerView {
            temperature_k: litter.temperature_k,
            liquid_kg_m2: litter.liquid_kg_m2,
            ice_kg_m2: litter.ice_kg_m2,
            enthalpy_j_m2: litter.enthalpy_j_m2,
        },
        soil: std::array::from_fn(|i| SoilView {
            temperature_k: soil[i].temperature_k,
            liquid_kg_m2: soil[i].liquid_kg_m2,
            ice_kg_m2: soil[i].ice_kg_m2,
            enthalpy_j_m2: soil[i].enthalpy_j_m2,
            total_water_kg_m2: soil[i].liquid_kg_m2 + soil[i].ice_kg_m2,
        }),
    }
}
fn state(output: &AdaptiveAttempt) -> StateView {
    state_from_stage(&output.admitted.stages[1])
}
fn observable(output: &AdaptiveAttempt) -> Result<[f64; N_FIELDS], TrajectoryError> {
    let s = state(output);
    let r = receipt(output)?;
    let mut result = [0.; N_FIELDS];
    result[0] = s.litter.temperature_k;
    result[1] = s.litter.liquid_kg_m2;
    result[2] = s.litter.ice_kg_m2;
    for i in 0..3 {
        let k = 3 + 3 * i;
        result[k] = s.soil[i].temperature_k;
        result[k + 1] = s.soil[i].liquid_kg_m2;
        result[k + 2] = s.soil[i].ice_kg_m2;
    }
    result[12..16].copy_from_slice(&r.gross_melt_kg_m2);
    result[16..20].copy_from_slice(&r.gross_freeze_kg_m2);
    result[20] = r.integrals[Receipt::LiquidIn.index()];
    result[21] = r.integrals[Receipt::LiquidOut.index()];
    result[22] = r.integrals[Receipt::IceIn.index()];
    result[23] = r.integrals[Receipt::IceOut.index()];
    for i in 0..4 {
        result[24 + i] = r.gross_melt_kg_m2[i] - r.gross_freeze_kg_m2[i];
    }
    result[28] = result[20] - result[21];
    result[29] = result[22] - result[23];
    if result.iter().any(|x| !x.is_finite()) {
        return Err(TrajectoryError::InvalidInput {
            field: "controller_observable",
        });
    }
    Ok(result)
}
fn add_receipt(total: &mut ReceiptView, add: &ReceiptView) {
    for i in 0..N_RECEIPTS {
        total.integrals[i] += add.integrals[i];
    }
    for i in 0..4 {
        total.gross_melt_kg_m2[i] += add.gross_melt_kg_m2[i];
        total.gross_freeze_kg_m2[i] += add.gross_freeze_kg_m2[i];
    }
}
fn zero_receipt() -> ReceiptView {
    ReceiptView {
        integrals: [0.; N_RECEIPTS],
        gross_melt_kg_m2: [0.; 4],
        gross_freeze_kg_m2: [0.; 4],
    }
}
fn reset_daily_receipt(receipt: &mut ReceiptView) {
    *receipt = zero_receipt();
}
fn charge(
    work: &mut TrajectoryWork,
    daily: &mut DailyWork,
    attempted: crate::adaptive_admission::AdmissionWork,
) -> Result<(), TrajectoryError> {
    work.elementary_solves += 1;
    work.stage_evaluations += u64::from(attempted.elementary.stage_evaluations);
    work.residual_assemblies += u64::from(attempted.elementary.residual_assemblies);
    work.matrix_builds += u64::from(attempted.elementary.matrix_builds);
    work.matrix_reuses += u64::from(attempted.elementary.matrix_reuses);
    work.linear_solves += u64::from(attempted.elementary.linear_solves);
    work.damping_trials += u64::from(attempted.elementary.damping_trials);
    work.correction_attempts += u64::from(attempted.elementary.correction_attempts);
    work.predictor_domain_backoffs += u64::from(attempted.elementary.predictor_domain_backoffs);
    work.inherited_factor_uses += u64::from(attempted.elementary.inherited_factor_uses);
    work.matrix_refreshes += u64::from(attempted.elementary.matrix_refreshes);
    work.accepted_branch_changes += u64::from(attempted.elementary.accepted_branch_changes);
    work.root_isolations += u64::from(attempted.soil.root_isolations);
    work.root_brackets +=
        u64::from(attempted.litter.root_brackets) + u64::from(attempted.soil.root_brackets);
    work.root_bisections +=
        u64::from(attempted.litter.root_bisections) + u64::from(attempted.soil.root_bisections);
    work.scalar_probes += u64::from(attempted.soil.scalar_probes);
    work.inverse_calls += u64::from(attempted.soil.inverse_calls);
    work.inverse_iterations += u64::from(attempted.soil.inverse_iterations);
    work.threshold_bisections += u64::from(attempted.soil.threshold_bisections);
    daily.elementary_solves += 1;
    daily.stage_evaluations += u64::from(attempted.elementary.stage_evaluations);
    check_daily_work(work, daily)
}
fn check_daily_work(work: &TrajectoryWork, daily: &DailyWork) -> Result<(), TrajectoryError> {
    if daily.elementary_solves > 16_384 || daily.stage_evaluations > 2_200_000 {
        return Err(TrajectoryError::WorkLimit {
            limit: "daily_elementary_solves_or_stage_evaluations",
            attempted_work: work.clone(),
            rollback: true,
        });
    }
    Ok(())
}
fn hard(error: AdaptiveFailure, work: &TrajectoryWork) -> SupportAttempt {
    SupportAttempt::Hard(TrajectoryError::NumericalFailure {
        error,
        attempted_work: work.clone(),
        rollback: true,
    })
}
fn support(
    input: &TrajectoryInput,
    forcing: &ForcingInput,
    z0: [f64; 5],
    start_s: f64,
    target_s: f64,
    work: &mut TrajectoryWork,
    daily: &mut DailyWork,
    require_physical_admission: bool,
    cache: &mut ElementaryCache,
    history: Option<PredictorHistory>,
) -> Result<AdaptiveAttempt, SupportAttempt> {
    let h_s = target_s - start_s;
    let elementary = solve_elementary(
        ElementaryInput {
            geometry: &input.geometry,
            forcing,
            z0,
            h_s,
            geometry_identity: 0,
            forcing_identity: forcing.interval_id,
            regime_identity: 0,
            history,
        },
        cache,
    )
    .map_err(|failure| {
        let charged = crate::adaptive_admission::AdmissionWork {
            elementary: failure.work,
            litter: Default::default(),
            soil: Default::default(),
        };
        if let Err(error) = charge(work, daily, charged) {
            return SupportAttempt::Hard(error);
        }
        cache.invalidate();
        #[cfg(feature="profile")]
        eprintln!("elementary_failure start={start_s:.17e} end={target_s:.17e} role_fine={require_physical_admission} z0={z0:?} cause={:?}",failure.error);
        match failure.error {
            ElementaryFailure::NonlinearSupportFailure
            | ElementaryFailure::DomainPredictionExhausted => SupportAttempt::Retry,
            error => hard(elementary_failure(error), work),
        }
    })?;
    let admission = admit_elementary(
        &input.geometry,
        h_s,
        &elementary,
        if require_physical_admission {
            PhaseRole::Fine
        } else {
            PhaseRole::Coarse
        },
    );
    let result = match admission {
        Ok(a) => AdaptiveAttempt {
            elementary,
            admitted: a,
        },
        Err(r) => {
            #[cfg(feature = "profile")]
            eprintln!("admission_failure start={start_s:.17e} end={target_s:.17e} role_fine={require_physical_admission} cause={:?} roots={:?} phase={:?}",r.failure,r.roots,r.phase);
            charge(work, daily, r.work).map_err(SupportAttempt::Hard)?;
            cache.invalidate();
            return match r.failure.clone() {
                AdmissionFailure::Unresolved | AdmissionFailure::FinePhaseMismatch => {
                    Err(SupportAttempt::Rejected(RejectedAdaptiveAttempt {
                        elementary,
                        failure: r.failure.clone(),
                        rejected: r,
                    }))
                }
                error => Err(hard(admission_failure(error), work)),
            };
        }
    };
    charge(work, daily, result.admitted.work).map_err(SupportAttempt::Hard)?;
    Ok(result)
}
struct Indications {
    scalar: [f64; N_FIELDS],
    bounds: [[f64; 2]; N_FIELDS],
    upper: [f64; N_FIELDS],
}
fn indication(
    coarse: &AdaptiveAttempt,
    a: &AdaptiveAttempt,
    b: &AdaptiveAttempt,
) -> Result<Indications, TrajectoryError> {
    use crate::interval::I;
    let c = observable(coarse)?;
    let av = observable(a)?;
    let mut f = observable(b)?;
    for i in 12..24 {
        f[i] += av[i];
    }
    for i in 0..4 {
        f[24 + i] = f[12 + i] - f[16 + i];
    }
    f[28] = f[20] - f[21];
    f[29] = f[22] - f[23];
    let scalar = std::array::from_fn(|i| (c[i] - f[i]).abs());
    let mut cb = c.map(I::p);
    let mut fb = f.map(I::p);
    for i in 0..4 {
        cb[12 + i] = coarse.admitted.gross_enclosures[i].0;
        cb[16 + i] = coarse.admitted.gross_enclosures[i].1;
        fb[12 + i] = a.admitted.gross_enclosures[i]
            .0
            .add(b.admitted.gross_enclosures[i].0);
        fb[16 + i] = a.admitted.gross_enclosures[i]
            .1
            .add(b.admitted.gross_enclosures[i].1);
        cb[24 + i] = cb[12 + i].sub(cb[16 + i]);
        fb[24 + i] = fb[12 + i].sub(fb[16 + i]);
    }
    let mut bounds = scalar.map(|x| [x, x]);
    for i in (12..20).chain(24..28) {
        let v = cb[i].sub(fb[i]);
        if !v.valid() {
            return Err(TrajectoryError::InvalidInput {
                field: "controller_enclosure_nonfinite",
            });
        }
        bounds[i] = [
            if v.lo <= 0. && v.hi >= 0. {
                0.
            } else {
                v.lo.abs().min(v.hi.abs())
            },
            v.lo.abs().max(v.hi.abs()),
        ];
        if scalar[i] < bounds[i][0] || scalar[i] > bounds[i][1] {
            return Err(TrajectoryError::InvalidInput {
                field: "controller_scalar_outside_enclosure",
            });
        }
    }
    Ok(Indications {
        scalar,
        bounds,
        upper: bounds.map(|x| x[1]),
    })
}
fn gross_trace(a: &AdaptiveAttempt) -> GrossEnclosures {
    GrossEnclosures {
        melt: a.admitted.gross_enclosures.map(|x| [x.0.lo, x.0.hi]),
        freeze: a.admitted.gross_enclosures.map(|x| [x.1.lo, x.1.hi]),
    }
}
fn event_key(key: crate::adaptive_dense::BoundaryKey) -> EventKeyTrace {
    use crate::adaptive_dense::{BoundaryKind as B, EventOwner as O};
    EventKeyTrace {
        owner: match key.owner() {
            O::Litter => EventOwnerTrace::Litter,
            O::SoilLayer(i) => EventOwnerTrace::SoilLayer(i),
        },
        boundary: match key.boundary_kind() {
            B::EnthalpyZero => "EnthalpyZero",
            B::LiquidCapacity => "LiquidCapacity",
            B::SoilFreezing => "SoilFreezing",
            B::SoilCapOnset => "SoilCapOnset",
            B::SoilSaturationDry => "SoilSaturationDry",
            B::SoilWarmKersten => "SoilWarmKersten",
        },
    }
}
fn root_trace(root: crate::adaptive_dense::RootEnclosure) -> RootTrace {
    RootTrace {
        key: event_key(root.key),
        lo_s: root.lo_s,
        hi_s: root.hi_s,
        direction: root.direction,
    }
}
fn fine_trace(a: &AdaptiveAttempt, start: f64, end: f64) -> Result<FineHalfTrace, TrajectoryError> {
    let roots = a
        .admitted
        .roots
        .iter()
        .map(|r| shift_root(*r, start, end).map(root_trace))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| TrajectoryError::InvalidInput {
            field: "fine_trace_root",
        })?;
    Ok(FineHalfTrace {
        start_s: start,
        end_s: end,
        initial_y: a.admitted.initial_y,
        endpoint_y: a.admitted.endpoint_y,
        endpoint_state: state(a),
        receipt: receipt(a)?,
        stage_z: a.elementary.stage_z,
        residual: a.elementary.residual,
        tau: a.elementary.tau,
        stage_vapor_modes: a.admitted.stages.each_ref().map(|x| x.vapor_modes),
        gross_enclosures: gross_trace(a),
        root_enclosures: roots,
    })
}
fn eta(
    indication: &[f64; N_FIELDS],
    daily: &[f64; N_FIELDS],
    prefix: &[f64; N_FIELDS],
    h: f64,
    horizon: f64,
) -> Result<f64, SupportError> {
    let mut value: f64 = 0.;
    for i in 0..N_FIELDS {
        if !indication[i].is_finite() || !daily[i].is_finite() || !prefix[i].is_finite() {
            return Err(SupportError::NonFinite {
                operand: "controller_accumulator",
            });
        }
        let metadata = CONTROLLER_FIELDS[i];
        if indication[i] < 0. || h <= 0. || !h.is_finite() || horizon <= 0. || !horizon.is_finite()
        {
            return Err(SupportError::NonFinite {
                operand: "controller_quota",
            });
        }
        let q_day = 0.8 * metadata.budget * h / DAY_S;
        if !q_day.is_finite() || q_day <= 0. {
            return Err(SupportError::NonFinite {
                operand: "controller_daily_quota",
            });
        }
        value = value.max(indication[i] / q_day);
        if metadata.prefix_applicable {
            let q_prefix = 0.8 * metadata.budget * h / horizon;
            if !q_prefix.is_finite() || q_prefix <= 0. {
                return Err(SupportError::NonFinite {
                    operand: "controller_prefix_quota",
                });
            }
            value = value.max(indication[i] / q_prefix);
            let proposed_prefix = prefix[i] + indication[i];
            if !proposed_prefix.is_finite() {
                return Err(SupportError::NonFinite {
                    operand: "controller_prefix_accumulator",
                });
            }
            value = value.max(proposed_prefix / (0.8 * metadata.budget));
        }
        let proposed_daily = daily[i] + indication[i];
        if !proposed_daily.is_finite() {
            return Err(SupportError::NonFinite {
                operand: "controller_daily_accumulator",
            });
        }
        value = value.max(proposed_daily / (0.8 * metadata.budget));
    }
    if value.is_finite() {
        Ok(value)
    } else {
        Err(SupportError::NonFinite {
            operand: "controller_eta",
        })
    }
}
fn reset_daily_ledger(day: &mut [f64; N_FIELDS], daily_work: &mut DailyWork) {
    *day = [0.; N_FIELDS];
    *daily_work = DailyWork::default();
}
fn reject_macro(work: &mut TrajectoryWork, streak: &mut u64) -> bool {
    work.rejected_macro_supports += 1;
    *streak += 1;
    *streak <= 64
}
fn commit_indications(
    day: &mut [f64; N_FIELDS],
    prefix: &mut [f64; N_FIELDS],
    e: &[f64; N_FIELDS],
) {
    for i in 0..N_FIELDS {
        day[i] += e[i];
        if CONTROLLER_FIELDS[i].prefix_applicable {
            prefix[i] += e[i];
        }
    }
}
pub fn evaluate_trajectory(input: &TrajectoryInput) -> Result<TrajectoryOutput, TrajectoryError> {
    if input.case_id.trim().is_empty()
        || input.forcing.is_empty()
        || input.z0.iter().any(|x| !x.is_finite())
    {
        return Err(TrajectoryError::InvalidInput {
            field: "trajectory_input",
        });
    }
    // Validate all externally supplied chronology/lineage before preparation or
    // solver work so a late malformed interval cannot partially consume a run.
    let mut expected_start = 0.;
    let mut previous_interval = None;
    let identity = (
        &input.forcing[0].provider_id,
        &input.forcing[0].area_id,
        input.forcing[0].canopy_provider_id.as_deref(),
    );
    for forcing in &input.forcing {
        if forcing.provider_id.trim().is_empty()
            || forcing.area_id.trim().is_empty()
            || forcing
                .canopy_provider_id
                .as_deref()
                .is_some_and(|id| id.trim().is_empty())
            || !forcing.start_s.is_finite()
            || !forcing.duration_s.is_finite()
            || forcing.duration_s <= 0.
            || forcing.start_s != expected_start
            || previous_interval.is_some_and(|id| forcing.interval_id <= id)
            || forcing.provider_id != *identity.0
            || forcing.area_id != *identity.1
            || forcing.canopy_provider_id.as_deref() != identity.2
        {
            return Err(TrajectoryError::InvalidInput {
                field: "forcing_lineage_or_chronology",
            });
        }
        let end = forcing.start_s + forcing.duration_s;
        // A finite duration is insufficient if it cannot advance the
        // represented cursor. Reject before any preparation or solver work.
        if !end.is_finite() || end <= forcing.start_s {
            return Err(TrajectoryError::InvalidInput {
                field: "forcing_lineage_or_chronology",
            });
        }
        expected_start = end;
        previous_interval = Some(forcing.interval_id);
    }
    let horizon = expected_start;
    if !horizon.is_finite() || horizon <= 0. {
        return Err(TrajectoryError::InvalidInput { field: "horizon" });
    }
    let geometry = native_ground_radau_proof::PreparedGeometry::new(input.geometry.clone())
        .map_err(|_| TrajectoryError::InvalidInput { field: "geometry" })?;
    let forcing = native_ground_radau_proof::PreparedForcing::new(input.forcing[0].clone())
        .map_err(|_| TrajectoryError::InvalidInput { field: "forcing" })?;
    let mut work = TrajectoryWork::default();
    let mut daily_work = DailyWork::default();
    work.stage_evaluations += 1;
    daily_work.stage_evaluations += 1;
    check_daily_work(&work, &daily_work)?;
    let initial_stage = native_ground_radau_proof::ForwardStage::evaluate(
        &geometry,
        &forcing,
        native_ground_radau_proof::StageCoordinate { values: input.z0 },
    )
    .map_err(|error| TrajectoryError::NumericalFailure {
        error: AdaptiveFailure::Support {
            error: SupportError::Primitive { error },
        },
        attempted_work: work.clone(),
        rollback: true,
    })?;
    let initial_state = state_from_stage(&initial_stage);
    let mut z = input.z0;
    let mut h: f64 = 1800.;
    let mut hourly = Vec::new();
    let mut daily = Vec::new();
    let mut trace = input.trace.then(Vec::new);
    let mut prefix = [0.; N_FIELDS];
    let mut day_sum = [0.; N_FIELDS];
    let mut day_receipt = zero_receipt();
    let mut consecutive_rejections = 0_u64;
    let mut cache = ElementaryCache::default();
    let mut committed_history: Option<PredictorHistory>;
    let mut final_state = None;
    let mut ordinals: Vec<(crate::adaptive_dense::BoundaryKey, i8, u64)> = Vec::new();
    for forcing in &input.forcing {
        cache.invalidate();
        committed_history = None;
        let end = forcing.start_s + forcing.duration_s;
        let mut interval_receipt = zero_receipt();
        while work.committed_s < end {
            let day_end = ((work.committed_s / DAY_S).floor() + 1.) * DAY_S;
            let commit_target = (work.committed_s + h.min(3600.)).min(end).min(day_end);
            let mut actual_h = commit_target - work.committed_s;
            if !actual_h.is_finite()
                || actual_h < MIN_H
                || work.committed_s + actual_h == work.committed_s
            {
                return Err(TrajectoryError::RejectedAtMinimum {
                    attempted_work: work,
                    rollback: true,
                });
            }
            let start = work.committed_s;
            let original_h = actual_h;
            let mut budget = EventBudget::default();
            let mut scratch_cache = std::mem::take(&mut cache);
            let mut scratch = run_macro(
                input,
                forcing,
                z,
                start,
                commit_target,
                &mut work,
                &mut daily_work,
                &mut scratch_cache,
                committed_history,
            )?;
            let roots = macro_roots(&scratch, start, actual_h).map_err(|error| {
                TrajectoryError::NumericalFailure {
                    error: AdaptiveFailure::Support { error },
                    attempted_work: work.clone(),
                    rollback: true,
                }
            })?;
            let mut replay_witness = None;
            let mut committed_roots = Vec::new();
            if !roots.is_empty() {
                match localize_event_group(
                    input,
                    forcing,
                    z,
                    start,
                    original_h,
                    scratch,
                    &mut work,
                    &mut daily_work,
                    &mut budget,
                )? {
                    Localization::Localized {
                        scratch: fresh,
                        h_s,
                        replays,
                        selected,
                        fresh_group,
                    } => {
                        actual_h = h_s;
                        let MacroScratch::Complete { coarse, .. } = &fresh else {
                            return Err(TrajectoryError::InvalidInput {
                                field: "localized_macro",
                            });
                        };
                        let selected_members = selected
                            .iter()
                            .map(|r| {
                                Ok(EventMemberTrace {
                                    key: event_key(r.key),
                                    direction: r.direction,
                                    ordinal: occurrence_ordinal(&roots, r).ok_or(
                                        TrajectoryError::InvalidInput {
                                            field: "event_occurrence_ordinal",
                                        },
                                    )?,
                                    lo_s: r.lo_s,
                                    hi_s: r.hi_s,
                                })
                            })
                            .collect::<Result<Vec<_>, TrajectoryError>>()?;
                        replay_witness = Some(EventReplayTrace {
                            start_s: start,
                            start_y: coarse.admitted.initial_y,
                            selected_from_end_s: start + original_h,
                            selected_members,
                            replay_count: replays,
                        });
                        committed_roots = fresh_group;
                        scratch = fresh;
                        scratch_cache.invalidate();
                    }
                    Localization::StagnationRetry | Localization::NumericalRetry => {
                        scratch = MacroScratch::Retry
                    }
                }
            }
            let (coarse, fine_a, fine_b) = match scratch {
                MacroScratch::Complete {
                    coarse,
                    fine_a: MacroLeg::Complete(a),
                    fine_b: MacroLeg::Complete(b),
                } => (coarse, a, b),
                _ => {
                    scratch_cache.invalidate();
                    if !reject_macro(&mut work, &mut consecutive_rejections) {
                        return Err(TrajectoryError::WorkLimit {
                            limit: "consecutive_rejections",
                            attempted_work: work,
                            rollback: true,
                        });
                    }
                    h = original_h / 2.;
                    continue;
                }
            };
            let e = indication(&coarse, &fine_a, &fine_b).map_err(|_| {
                TrajectoryError::NumericalFailure {
                    error: AdaptiveFailure::Elementary {
                        kind: "ControllerObservable",
                        detail: "controller_observable".to_owned(),
                    },
                    attempted_work: work.clone(),
                    rollback: true,
                }
            })?;
            let local_eta =
                eta(&e.upper, &day_sum, &prefix, actual_h, horizon).map_err(|error| {
                    TrajectoryError::NumericalFailure {
                        error: AdaptiveFailure::Elementary {
                            kind: "ControllerQuota",
                            detail: format!("{error:?}"),
                        },
                        attempted_work: work.clone(),
                        rollback: true,
                    }
                })?;
            if local_eta > 1. {
                #[cfg(feature = "profile")]
                eprintln!("lte_reject start={start:.17e} h={actual_h:.17e} eta={local_eta:.17e} indications={:?}",e.upper);
                scratch_cache.invalidate();
                if !reject_macro(&mut work, &mut consecutive_rejections) {
                    return Err(TrajectoryError::WorkLimit {
                        limit: "consecutive_rejections",
                        attempted_work: work,
                        rollback: true,
                    });
                }
                h = actual_h / 2.;
                continue;
            }
            let a_receipt = receipt(&fine_a)?;
            let b_receipt = receipt(&fine_b)?;
            let coarse_receipt = receipt(&coarse)?;
            let mut proposed_interval_receipt = interval_receipt.clone();
            add_receipt(&mut proposed_interval_receipt, &a_receipt);
            add_receipt(&mut proposed_interval_receipt, &b_receipt);
            let mut proposed_day_receipt = day_receipt.clone();
            add_receipt(&mut proposed_day_receipt, &a_receipt);
            add_receipt(&mut proposed_day_receipt, &b_receipt);
            let mut proposed_day = day_sum;
            let mut proposed_prefix = prefix;
            commit_indications(&mut proposed_day, &mut proposed_prefix, &e.upper);
            if proposed_interval_receipt
                .integrals
                .iter()
                .chain(&proposed_interval_receipt.gross_melt_kg_m2)
                .chain(&proposed_interval_receipt.gross_freeze_kg_m2)
                .chain(&proposed_day_receipt.integrals)
                .chain(&proposed_day_receipt.gross_melt_kg_m2)
                .chain(&proposed_day_receipt.gross_freeze_kg_m2)
                .chain(proposed_day.iter())
                .chain(proposed_prefix.iter())
                .any(|value| !value.is_finite())
            {
                return Err(TrajectoryError::NumericalFailure {
                    error: AdaptiveFailure::Elementary {
                        kind: "TrajectoryLedgerNonFinite",
                        detail: "prospective_trajectory_ledger".to_owned(),
                    },
                    attempted_work: work,
                    rollback: true,
                });
            }
            interval_receipt = proposed_interval_receipt;
            day_receipt = proposed_day_receipt;
            day_sum = proposed_day;
            prefix = proposed_prefix;
            z = fine_b.elementary.stage_z[1];
            work.committed_s = if replay_witness.is_some() {
                start + actual_h
            } else {
                commit_target
            };
            work.accepted_macro_supports += 1;
            consecutive_rejections = 0;
            final_state = Some(state(&fine_b));
            let mut events = Vec::new();
            for r in committed_roots {
                let ordinal = if let Some(entry) = ordinals
                    .iter_mut()
                    .find(|e| e.0 == r.key && e.1 == r.direction)
                {
                    entry.2 += 1;
                    entry.2
                } else {
                    ordinals.push((r.key, r.direction, 1));
                    1
                };
                events.push(EventTrace {
                    key: event_key(r.key),
                    lo_s: r.lo_s,
                    hi_s: r.hi_s,
                    direction: r.direction,
                    ordinal,
                });
            }
            let changed = replay_witness.is_some()
                || coarse
                    .admitted
                    .stages
                    .iter()
                    .chain(&fine_a.admitted.stages)
                    .chain(&fine_b.admitted.stages)
                    .any(|stage| stage.vapor_modes != fine_a.admitted.initial_stage.vapor_modes);
            if changed || !fine_b.elementary.cache_reusable {
                scratch_cache.invalidate();
            } else {
                scratch_cache.record_accepted();
            }
            cache = scratch_cache;
            committed_history = if replay_witness.is_some() {
                None
            } else {
                Some(PredictorHistory {
                    previous_zdot: fine_a.elementary.initial_zdot,
                    previous_h_s: actual_h,
                    allow_difference: true,
                })
            };
            if let Some(traces) = &mut trace {
                traces.push(AcceptedSupportTrace {
                    start_s: start,
                    end_s: work.committed_s,
                    eta: local_eta,
                    coarse_endpoint_y: coarse.admitted.endpoint_y,
                    coarse_endpoint_state: state(&coarse),
                    coarse_initial_y: coarse.admitted.initial_y,
                    coarse_stage_z: coarse.elementary.stage_z,
                    coarse_residual: coarse.elementary.residual,
                    coarse_tau: coarse.elementary.tau,
                    coarse_phase_scalar_residuals: coarse.admitted.phase.scalar_residuals,
                    coarse_phase_enclosure_residuals: coarse
                        .admitted
                        .phase
                        .enclosure_residuals
                        .map(|x| [x.lo, x.hi]),
                    coarse_phase_scalar_closed: coarse.admitted.phase.scalar_closed,
                    coarse_phase_interval_closed: coarse.admitted.phase.interval_closed,
                    coarse_receipt,
                    coarse_gross_enclosures: gross_trace(&coarse),
                    fine_halves: [
                        fine_trace(&fine_a, start, start + actual_h / 2.)?,
                        fine_trace(&fine_b, start + actual_h / 2., work.committed_s)?,
                    ],
                    indications: e.scalar,
                    indication_enclosures: e.bounds,
                    indication_upper_bounds: e.upper,
                    events,
                    event_replay: replay_witness,
                });
            }
            let factor = if local_eta == 0. {
                2.
            } else {
                (0.9 * local_eta.powf(-1. / 3.)).clamp(0.5, 2.)
            };
            h = if (0.8..=1.2).contains(&factor) {
                actual_h
            } else {
                actual_h * factor
            };
            if changed {
                h = h.min(actual_h);
            }
            if work.committed_s == day_end {
                work.completed_days += 1;
                daily.push(DailyOutput {
                    completed_s: work.committed_s,
                    poststate: final_state.clone().ok_or(TrajectoryError::InvalidInput {
                        field: "final_state",
                    })?,
                    receipt: day_receipt.clone(),
                    controller_indications: day_sum,
                });
                reset_daily_receipt(&mut day_receipt);
                reset_daily_ledger(&mut day_sum, &mut daily_work);
            }
        }
        hourly.push(HourlyOutput {
            interval_id: forcing.interval_id,
            completed_s: work.committed_s,
            poststate: final_state.clone().ok_or(TrajectoryError::InvalidInput {
                field: "final_state",
            })?,
            receipt: interval_receipt,
        });
    }
    Ok(TrajectoryOutput {
        case_id: input.case_id.clone(),
        status: "SUCCESS",
        rollback: false,
        completed_s: work.committed_s,
        completed_days: work.completed_days,
        receipt_names: &NAMES,
        controller_fields: &CONTROLLER_FIELDS,
        controller_field_names: CONTROLLER_FIELDS.map(|field| field.name),
        prefix_indication_totals: prefix,
        initial_state,
        final_state: final_state.ok_or(TrajectoryError::InvalidInput {
            field: "final_state",
        })?,
        hourly,
        daily,
        work,
        accepted_supports: trace,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_event_window_is_nontransitive() {
        use crate::adaptive_dense::{BoundaryKey, BoundaryKind, EventOwner, RootEnclosure};
        let key = BoundaryKey::new(EventOwner::Litter, BoundaryKind::EnthalpyZero).unwrap();
        let roots = vec![
            RootEnclosure {
                key,
                lo_s: 1.,
                hi_s: 1.0 + 0.5e-6,
                direction: 1,
            },
            RootEnclosure {
                key,
                lo_s: 1.0 + 0.8e-6,
                hi_s: 1.0 + 1.2e-6,
                direction: -1,
            },
            RootEnclosure {
                key,
                lo_s: 1.0 + 1.1e-6,
                hi_s: 1.0 + 1.4e-6,
                direction: 1,
            },
        ];
        assert!(checked_group(&roots).is_err());
    }
    #[test]
    fn group_rejects_straddling_window_and_overlapping_repeats() {
        use crate::adaptive_dense::{BoundaryKey, BoundaryKind, EventOwner, RootEnclosure};
        let key = BoundaryKey::new(EventOwner::Litter, BoundaryKind::EnthalpyZero).unwrap();
        let straddle = vec![
            RootEnclosure {
                key,
                lo_s: 1.,
                hi_s: 1. + 0.5e-6,
                direction: 1,
            },
            RootEnclosure {
                key,
                lo_s: 1. + 0.9e-6,
                hi_s: 1. + 1.1e-6,
                direction: 1,
            },
        ];
        assert!(checked_group(&straddle).is_err());
        let overlap = vec![
            RootEnclosure {
                key,
                lo_s: 1.,
                hi_s: 1. + 0.4e-6,
                direction: 1,
            },
            RootEnclosure {
                key,
                lo_s: 1. + 0.3e-6,
                hi_s: 1. + 0.7e-6,
                direction: 1,
            },
        ];
        assert!(checked_group(&overlap).is_err());
    }

    #[test]
    fn eta_rejects_nonfinite_and_underflowed_quotas() {
        let zero = [0.; N_FIELDS];
        let mut nan = zero;
        nan[0] = f64::NAN;
        assert!(matches!(
            eta(&nan, &zero, &zero, 1., 1.),
            Err(SupportError::NonFinite { .. })
        ));
        assert!(matches!(
            eta(&zero, &zero, &zero, 0., 1.),
            Err(SupportError::NonFinite { .. })
        ));
    }

    #[test]
    fn metadata_is_exhaustive_and_prefix_mapping_is_stable() {
        assert_eq!(CONTROLLER_FIELDS.len(), N_FIELDS);
        for (i, field) in CONTROLLER_FIELDS.iter().enumerate() {
            assert!(!field.name.is_empty(), "field {i}");
            assert!(field.budget > 0. && field.budget.is_finite(), "field {i}");
            assert_eq!(field.prefix_applicable, i >= 12, "field {i}");
        }
    }

    #[test]
    fn daily_reset_preserves_reported_cumulative_work() {
        let mut day = [2.; N_FIELDS];
        let mut daily = DailyWork {
            elementary_solves: 9,
            stage_evaluations: 11,
        };
        let total = TrajectoryWork {
            elementary_solves: 40,
            stage_evaluations: 80,
            matrix_builds: 0,
            linear_solves: 0,
            damping_trials: 0,
            accepted_macro_supports: 0,
            rejected_macro_supports: 0,
            event_brackets: 0,
            event_bisections: 0,
            committed_s: DAY_S,
            completed_days: 1,
            ..TrajectoryWork::default()
        };
        reset_daily_ledger(&mut day, &mut daily);
        assert_eq!(day, [0.; N_FIELDS]);
        assert_eq!(daily.elementary_solves, 0);
        assert_eq!(daily.stage_evaluations, 0);
        assert_eq!(total.elementary_solves, 40);
        assert_eq!(total.stage_evaluations, 80);
    }

    #[test]
    fn day_receipt_is_fine_only_exact_sum_and_resets_at_exact_boundary() {
        // Receipt transaction seam for a short development forcing ending at
        // DAY_S: the production loop emits it only at that exact boundary.
        let fine_a = ReceiptView {
            integrals: std::array::from_fn(|i| i as f64 + 0.25),
            gross_melt_kg_m2: [0.25, 0.5, 0.75, 1.0],
            gross_freeze_kg_m2: [1.0, 0.75, 0.5, 0.25],
        };
        let fine_b = ReceiptView {
            integrals: std::array::from_fn(|i| -(i as f64) - 0.5),
            gross_melt_kg_m2: [1.0, 0.75, 0.5, 0.25],
            gross_freeze_kg_m2: [0.25, 0.5, 0.75, 1.0],
        };
        let mut day = zero_receipt();
        add_receipt(&mut day, &fine_a);
        add_receipt(&mut day, &fine_b);
        assert_eq!(day.integrals, std::array::from_fn(|_| -0.25_f64));
        assert_eq!(day.gross_melt_kg_m2, [1.25; 4]);
        assert_eq!(day.gross_freeze_kg_m2, [1.25; 4]);
        reset_daily_receipt(&mut day);
        assert_eq!(day.integrals, [0.; N_RECEIPTS]);
        assert_eq!(day.gross_melt_kg_m2, [0.; 4]);
        assert_eq!(day.gross_freeze_kg_m2, [0.; 4]);
    }

    #[test]
    fn accepted_support_resets_streak_not_total_rejections() {
        let mut work = TrajectoryWork {
            elementary_solves: 0,
            stage_evaluations: 0,
            matrix_builds: 0,
            linear_solves: 0,
            damping_trials: 0,
            accepted_macro_supports: 0,
            rejected_macro_supports: 0,
            event_brackets: 0,
            event_bisections: 0,
            committed_s: 0.,
            completed_days: 0,
            ..TrajectoryWork::default()
        };
        let mut streak = 0;
        assert!(reject_macro(&mut work, &mut streak));
        assert_eq!((work.rejected_macro_supports, streak), (1, 1));
        streak = 0; // production acceptance path
        assert!(reject_macro(&mut work, &mut streak));
        assert_eq!((work.rejected_macro_supports, streak), (2, 1));
    }

    #[test]
    fn prefix_indications_survive_daily_reset() {
        let mut day = [0.; N_FIELDS];
        let mut prefix = [0.; N_FIELDS];
        let e = std::array::from_fn(|i| i as f64 + 1.);
        commit_indications(&mut day, &mut prefix, &e);
        let mut daily = DailyWork::default();
        reset_daily_ledger(&mut day, &mut daily);
        assert_eq!(day, [0.; N_FIELDS]);
        for i in 0..N_FIELDS {
            assert_eq!(
                prefix[i],
                if CONTROLLER_FIELDS[i].prefix_applicable {
                    e[i]
                } else {
                    0.
                }
            );
        }
    }

    #[test]
    fn charge_preserves_unequal_matrix_build_and_linear_solve_counts() {
        let mut total = TrajectoryWork::default();
        let mut daily = DailyWork::default();
        let mut work = crate::adaptive_admission::AdmissionWork::default();
        work.elementary.matrix_builds = 1;
        work.elementary.linear_solves = 3;
        work.elementary.residual_assemblies = 4;
        charge(&mut total, &mut daily, work).unwrap();
        assert_eq!(total.matrix_builds, 1);
        assert_eq!(total.linear_solves, 3);
        assert_eq!(total.residual_assemblies, 4);
        assert_eq!(total.elementary_solves, 1);
    }

    #[test]
    fn rejected_attempt_charges_elementary_once() {
        let mut total = TrajectoryWork::default();
        let mut daily = DailyWork::default();
        let mut attempted = crate::adaptive_admission::AdmissionWork::default();
        attempted.elementary.stage_evaluations = 7;
        attempted.elementary.damping_trials = 2;
        charge(&mut total, &mut daily, attempted).unwrap();
        assert_eq!(
            (
                total.elementary_solves,
                total.stage_evaluations,
                total.damping_trials
            ),
            (1, 7, 2)
        );
        assert_eq!((daily.elementary_solves, daily.stage_evaluations), (1, 7));
    }

    #[test]
    fn rejected_admission_charges_litter_and_soil_helper_work() {
        let mut total = TrajectoryWork::default();
        let mut daily = DailyWork::default();
        let mut rejected = crate::adaptive_admission::AdmissionWork::default();
        rejected.litter.root_brackets = 2;
        rejected.litter.root_bisections = 3;
        rejected.soil.root_isolations = 5;
        rejected.soil.root_brackets = 7;
        rejected.soil.root_bisections = 11;
        rejected.soil.scalar_probes = 13;
        rejected.soil.inverse_calls = 17;
        rejected.soil.inverse_iterations = 19;
        rejected.soil.threshold_bisections = 23;
        charge(&mut total, &mut daily, rejected).unwrap();
        assert_eq!(total.root_isolations, 5);
        assert_eq!(total.root_brackets, 9);
        assert_eq!(total.root_bisections, 14);
        assert_eq!(total.scalar_probes, 13);
        assert_eq!(total.inverse_calls, 17);
        assert_eq!(total.inverse_iterations, 19);
        assert_eq!(total.threshold_bisections, 23);
    }

    #[test]
    fn root_time_shift_and_identity_controls() {
        use crate::adaptive_dense::{BoundaryKey, BoundaryKind, EventOwner, RootEnclosure};
        let key = BoundaryKey::new(EventOwner::SoilLayer(0), BoundaryKind::SoilFreezing).unwrap();
        let r = RootEnclosure {
            key,
            lo_s: 0.1,
            hi_s: 0.1,
            direction: 1,
        };
        let shifted = shift_root(r, 10., 11.).unwrap();
        assert_eq!(shifted.lo_s, (10.1_f64).next_down());
        assert_eq!(shifted.hi_s, (10.1_f64).next_up());
        let endpoint = shift_root(
            RootEnclosure {
                lo_s: 1.,
                hi_s: 1.,
                ..r
            },
            10.,
            11.,
        )
        .unwrap();
        assert_eq!((endpoint.lo_s, endpoint.hi_s), (11., 11.));
        assert!(same_members(&[r], &[shifted]));
        assert!(shift_root(RootEnclosure { hi_s: 2., ..r }, 10., 11.).is_err());
    }
    #[test]
    fn root_group_priority_and_straddling_controls() {
        use crate::adaptive_dense::{
            BoundaryKey, BoundaryKind as B, EventOwner as O, RootEnclosure,
        };
        let phase = RootEnclosure {
            key: BoundaryKey::new(O::SoilLayer(1), B::SoilFreezing).unwrap(),
            lo_s: 0.,
            hi_s: 0.,
            direction: 1,
        };
        let capacity = RootEnclosure {
            key: BoundaryKey::new(O::SoilLayer(0), B::SoilCapOnset).unwrap(),
            ..phase
        };
        let group = checked_group(&[capacity, phase]).unwrap();
        assert_eq!(group[0].key, phase.key);
        let straddle = RootEnclosure {
            lo_s: 1e-6,
            hi_s: 1.1e-6,
            ..capacity
        };
        assert!(checked_group(&[phase, straddle]).is_err());
        assert!(checked_group(&[phase, phase]).is_err());
    }

    #[test]
    fn event_bracket_requires_side_proof_and_occurrence_ordinal() {
        use crate::adaptive_dense::{BoundaryKey, BoundaryKind, EventOwner, RootEnclosure};
        let r = RootEnclosure {
            key: BoundaryKey::new(EventOwner::SoilLayer(0), BoundaryKind::SoilFreezing).unwrap(),
            lo_s: 1.,
            hi_s: 1.,
            direction: 1,
        };
        let moved = RootEnclosure {
            lo_s: 2.,
            hi_s: 2.,
            ..r
        };
        assert_eq!(
            event_observation(&[], &[r], &[r], 2., true, false, false, false),
            EventObservation::Unknown
        );
        assert_eq!(
            event_observation(&[], &[r], &[r], 2., true, false, true, false),
            EventObservation::Before
        );
        assert_eq!(
            event_observation(&[moved], &[r], &[r], 2., true, false, false, true),
            EventObservation::Post {
                admitted_bridge: true
            }
        );
        assert_eq!(
            event_observation(&[moved], &[r], &[r], 2., false, false, false, true),
            EventObservation::Unknown
        );
        assert_eq!(
            event_observation(&[moved], &[r], &[r], 2., false, true, false, true),
            EventObservation::Post {
                admitted_bridge: false
            }
        );
        assert!(!same_occurrences(&[r, moved], &[moved], &[moved], &[moved]));
        let mut budget = EventBudget {
            brackets: 64,
            replays: 0,
        };
        let mut work = TrajectoryWork::default();
        assert!(matches!(
            charge_event(&mut budget, &mut work, false),
            Err(TrajectoryError::WorkLimit {
                limit: "event_brackets",
                ..
            })
        ));
        assert_eq!(work.event_brackets, 1);
    }

    #[test]
    fn broad_scalar_phase_scratch_is_post_evidence_only() {
        use crate::adaptive_dense::{BoundaryKey, BoundaryKind, EventOwner, RootEnclosure};
        let r = RootEnclosure {
            key: BoundaryKey::new(EventOwner::Litter, BoundaryKind::EnthalpyZero).unwrap(),
            lo_s: 0.67,
            hi_s: 0.6700001,
            direction: 1,
        };
        // Prospective sequencing clarification: a broad mismatched scratch
        // can narrow only the upper bracket, never become an admitted bridge.
        assert_eq!(
            event_observation(&[r], &[r], &[r], 0.69, false, true, false, true),
            EventObservation::Post {
                admitted_bridge: false
            }
        );
        assert_eq!(
            event_observation(&[r], &[r], &[r], 0.69, false, false, false, true),
            EventObservation::Unknown
        );
        assert_eq!(
            event_observation(&[], &[r], &[r], 0.66, false, true, true, false),
            EventObservation::Unknown
        );
        assert_eq!(
            event_observation(&[r], &[r], &[r], 0.69, false, true, false, false),
            EventObservation::Unknown
        );
        let other = RootEnclosure { direction: -1, ..r };
        assert_eq!(
            event_observation(&[other], &[r], &[r], 0.69, false, true, false, true),
            EventObservation::Unknown
        );
    }
    fn warm_workflow_input() -> TrajectoryInput {
        let v: serde_json::Value = serde_json::from_str(include_str!(
            "../../../20261209-native-ground-radau-optimization-001/inputs/cases.json"
        ))
        .unwrap();
        let row = &v["cases"][0];
        TrajectoryInput {
            case_id: "history_workflow".into(),
            geometry: serde_json::from_value(row["geometry"].clone()).unwrap(),
            z0: serde_json::from_value(row["z0"].clone()).unwrap(),
            forcing: vec![serde_json::from_value(row["forcing"].clone()).unwrap()],
            trace: false,
        }
    }
    #[test]
    fn actual_macro_preserves_fine_factor_across_disposable_coarse_solve() {
        let input = warm_workflow_input();
        let f = &input.forcing[0];
        let mut work = TrajectoryWork::default();
        let mut day = DailyWork::default();
        let mut cache = ElementaryCache::default();
        let first = run_macro(
            &input, f, input.z0, 0., 10., &mut work, &mut day, &mut cache, None,
        )
        .unwrap();
        let MacroScratch::Complete {
            coarse,
            fine_a: MacroLeg::Complete(a),
            fine_b: MacroLeg::Complete(b),
        } = first
        else {
            panic!("first macro must admit")
        };
        assert_eq!(coarse.elementary.initial_zdot, a.elementary.initial_zdot);
        assert!(b.elementary.cache_reusable);
        cache.record_accepted();
        let history = Some(PredictorHistory {
            previous_zdot: a.elementary.initial_zdot,
            previous_h_s: 10.,
            allow_difference: true,
        });
        let second = run_macro(
            &input,
            f,
            b.elementary.stage_z[1],
            10.,
            20.,
            &mut work,
            &mut day,
            &mut cache,
            history,
        )
        .unwrap();
        let MacroScratch::Complete {
            fine_a: MacroLeg::Complete(a),
            fine_b: MacroLeg::Complete(_),
            ..
        } = second
        else {
            panic!("second macro must admit")
        };
        assert!(
            a.elementary.work.inherited_factor_uses > 0,
            "coarse solve must not overwrite prior fine factor"
        );
        assert_eq!(work.elementary_solves, 6);
    }
    #[test]
    fn actual_initial_stage_failure_is_charged_without_elementary_solve() {
        let mut input = warm_workflow_input();
        input.z0[0] = -1.;
        let Err(TrajectoryError::NumericalFailure {
            attempted_work,
            rollback: true,
            ..
        }) = evaluate_trajectory(&input)
        else {
            panic!("typed initial stage failure")
        };
        assert_eq!(attempted_work.stage_evaluations, 1);
        assert_eq!(attempted_work.elementary_solves, 0);
        assert_eq!(attempted_work.committed_s, 0.);
    }

    #[test]
    fn event_stagnation_retries_only_with_original_proposal_room() {
        let work = TrajectoryWork::default();
        let room = EventBudget {
            brackets: 1,
            replays: 60,
        };
        assert!(matches!(
            stalled_event_bracket(0., 60., &room, &work),
            Ok(Localization::StagnationRetry)
        ));
        let spent = EventBudget {
            brackets: 1,
            replays: 64,
        };
        assert!(matches!(
            stalled_event_bracket(0., 60., &spent, &work),
            Err(TrajectoryError::WorkLimit {
                limit: "event_replays",
                ..
            })
        ));
        for (start, h) in [(0., MIN_H), (9007199254740992., 2.)] {
            assert!(matches!(
                stalled_event_bracket(start, h, &room, &work),
                Err(TrajectoryError::NumericalFailure { rollback: true, .. })
            ));
        }
    }

    #[test]
    fn unresolved_event_observation_is_never_stagnation_retry() {
        let work = TrajectoryWork {
            event_replays: 12,
            ..TrajectoryWork::default()
        };
        assert!(matches!(
            require_known_observation(EventObservation::Unknown, &work),
            Err(TrajectoryError::NumericalFailure {
                error: AdaptiveFailure::EventIdentityUnresolved { .. },
                attempted_work: TrajectoryWork {
                    event_replays: 12,
                    ..
                },
                rollback: true
            })
        ));
        assert!(matches!(
            require_known_observation(EventObservation::Before, &work),
            Ok(EventObservation::Before)
        ));
    }
}
