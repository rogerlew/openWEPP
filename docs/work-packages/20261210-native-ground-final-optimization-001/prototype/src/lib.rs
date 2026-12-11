//! Detached fixed-support consumer for NG-RADAU-SUPPORT-EXP-003.
//!
//! This crate is intentionally unreachable from the workspace and has no
//! controller, support retry, event localization, commit, or publication path.

pub use native_ground_radau_proof::{
    ForcingInput, ForwardStage, GeometryInput, PreparedForcing, PreparedGeometry, StageCoordinate,
    StageOutput,
};
use serde::{Deserialize, Serialize};

pub const N_PHYSICAL: usize = 5;
pub const N_STAGES: usize = 2;

/// One preselected, nonadaptive support. `forcing` is the complete merged
/// predecessor forcing object; a forcing discontinuity is represented by two
/// inputs and may not lie inside this interval.
#[derive(Clone, Debug, Deserialize)]
pub struct SupportInput {
    pub case_id: String,
    pub geometry: GeometryInput,
    pub forcing: ForcingInput,
    pub z0: [f64; N_PHYSICAL],
    pub start_s: f64,
    pub target_s: f64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum AlgebraicStatus {
    Converged,
    NonlinearSupportFailure,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum PhysicalAdmission {
    Admitted,
    InteriorPhaseTransitionUnsupported,
    DenseAdmissionUnresolved,
    DenseAdmissionRejected,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum VaporMode {
    Incoming,
    Outgoing,
    Deadband,
}

/// Work is charged even when the attempted support is not physically admitted.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
pub struct WorkLedger {
    pub stage_evaluations: u16,
    pub residual_assemblies: u16,
    pub nonlinear_factor_solves: u8,
    pub damping_candidates: u8,
    pub filter_factorizations: u8,
    pub filter_solves: u8,
    /// Conservative charge when the frozen composite cannot expose which solve failed.
    pub filter_solve_upper_bound: u8,
    pub exceptional_soil_inversions: u8,
    pub soil_inverse_iterations: u16,
    pub vapor_mode_evaluations: u8,
}

/// Complete diagnostic surface retained for converged-but-nonadmitted supports.
/// Receipt vectors use `receipt_names` order and are never netted or repaired.
#[derive(Clone, Debug, Serialize)]
pub struct SupportOutput {
    pub case_id: String,
    pub initial_y: [f64; N_PHYSICAL],
    pub stage_z: [[f64; N_PHYSICAL]; N_STAGES],
    pub stage_outputs: [StageOutput; 2],
    pub endpoint_y: [f64; N_PHYSICAL],
    pub endpoint_z: [f64; N_PHYSICAL],
    pub residual: [[f64; N_PHYSICAL]; N_STAGES],
    pub receipt_names: &'static [&'static str],
    pub receipt_integrals: [f64; 22],
    pub raw_defect_y: [f64; N_PHYSICAL],
    pub filtered_estimate_y: [f64; N_PHYSICAL],
    pub raw_defect_receipts: [f64; 22],
    pub filtered_estimate_receipts: [f64; 22],
    pub algebraic_status: AlgebraicStatus,
    pub estimator_available: bool,
    pub physical_admission: PhysicalAdmission,
    pub physical_admission_reasons: Vec<PhysicalAdmissionReason>,
    /// Unmultiplied exchange modes at start, first stage, and endpoint.
    pub vapor_modes: Option<[[VaporMode; 2]; 3]>,
    /// Litter then three soil owners; `None` when transition rejection makes
    /// gross totals not well-defined.
    pub gross_melt_kg_m2: Option<[f64; 4]>,
    pub gross_freeze_kg_m2: Option<[f64; 4]>,
    pub endpoint_closure: [f64; N_PHYSICAL],
    /// Ideal algebraic 9|R1|/8+|R2| bound, separate from rounding.
    pub dense_residual_bound: [f64; N_PHYSICAL],
    /// Outward enclosure of point polynomial construction/evaluation rounding
    /// relative to exact interpolation of represented nodes, over [0,1].
    pub dense_construction_enclosure: Option<[[f64; 2]; N_PHYSICAL]>,
    pub converted_indicators: ConvertedIndicators,
    pub work: WorkLedger,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub enum SupportError {
    Attempted {
        work: WorkLedger,
        error: Box<SupportError>,
    },
    Primitive {
        error: native_ground_radau_proof::RadauProofError,
    },
    InvalidInput {
        field: &'static str,
    },
    NonFinite {
        operand: &'static str,
    },
    InverseFailure {
        layer: usize,
    },
    ThresholdUnresolved {
        layer: usize,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum PhysicalAdmissionReason {
    InteriorPhaseTransition,
    DensePolynomialViolation,
    DensePolynomialUnresolved,
    DirectionalReceiptViolation,
    VaporModeMismatch,
    VaporOppositeDirectionNonzero,
    VaporZeroPhaseWithdrawal,
    SoilBranchCrossing,
    NonlinearFailure,
    ClosureFailure,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct ConvertedIndicators {
    pub soil_temperature_k: [f64; 3],
    pub soil_phase_kg_m2: [f64; 3],
    pub litter_temperature_k: f64,
    pub litter_phase_kg_m2: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct DenseQuadratic {
    pub c0: f64,
    pub c1: f64,
    pub c2: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct DenseLinear {
    pub c0: f64,
    pub c1: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct DenseCertificateInput {
    pub phase_mass: DenseQuadratic,
    pub outward_rate: DenseLinear,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum DenseCertificate {
    Admitted,
    NegativeInteriorPhase,
    NegativeDirectionalRate,
    Unresolved,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct GrossConversion {
    pub melt_kg_m2: f64,
    pub freeze_kg_m2: f64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum LitterCaloricBranch {
    AllLiquid,
    Mixed,
    AllIce,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct SoilExtremumInverse {
    pub temperature_k: f64,
    pub temperature_lo_k: f64,
    pub temperature_hi_k: f64,
    pub liquid_kg_m2: f64,
    pub iterations: u8,
    pub bracket_width_k: f64,
    pub caloric_residual_j_m2: f64,
}

mod adaptive_admission;
pub mod adaptive_dense;
mod adaptive_gross;
mod adaptive_soil;
#[allow(dead_code)]
mod adaptive_solver;
mod caloric;
mod dense;
mod interval;
mod solver;
pub use caloric::soil_extremum_inverse;
pub use dense::{certify_dense_path, litter_gross_conversion};
pub use solver::solve_support;

mod trajectory;
pub use trajectory::{
    evaluate_trajectory, TrajectoryError, TrajectoryInput, TrajectoryOutput, TrajectoryWork,
};

mod profile;
pub use profile::phase_nanoseconds;
