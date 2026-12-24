//! Bounded snow-free native receiving-ground consumer (SC-NATIVEGROUND-001).
//!
//! This module deliberately has no compatibility or net-heat entry point.  A caller
//! provides the named atmospheric boundary and retains the persistent column state.

// Canonical equations retain their published one-letter symbols (H, W, I, T, k).
#![allow(clippy::many_single_char_names)]

mod common_node;
#[allow(
    dead_code,
    clippy::wildcard_imports,
    reason = "The approved transport keeps boundary witnesses available for focused contract controls."
)]
pub(crate) mod hourly_transport;
pub use hourly_transport::{
    HourlySoilTransportClosure, TransportClosureEdgeView, transport_closure_view,
    validate_transport_closure,
};
mod melt;
mod resolved;
pub use resolved::{
    ColdRadiationGeometry, ColdRawBasis, ColdRawOpticsError, ColdThermalForcing, ColdThermalOptics,
    ColdThermalPrepared, GenericColdClock, LitterPhaseCoverReplay, NativeGroundCollapseReport,
    NativeGroundCommonNodeContactProjection, NativeGroundCommonNodeIntegralsReport,
    NativeGroundCommonNodeReport, NativeGroundCommonNodeStateReport, NativeGroundGenericColdClock,
    NativeGroundGenericColdClockIdentity, NativeGroundGenericColdEndpoint,
    NativeGroundGenericColdEndpointSeal, NativeGroundMayClock, NativeGroundNightReport,
    NativeGroundRadiationCustody, NativeGroundRadiationInput, NativeGroundRemapReport,
    NativeGroundResolvedReport, prepare_cold_radiation_geometry, prepare_cold_thermal_optics,
    replay_litter_phase_cover, validate_generic_cold_snapshot, validate_generic_endpoint_snapshot,
};
pub(crate) use resolved::{common_node_receipt_from_integrals, validate_common_node_owner_epoch};

/// Read-only validation of a V4 published joint common-node report against the
/// same finite projector admitted by the native-ground runtime.
pub fn validate_native_ground_common_node_state_report(
    report: &NativeGroundCommonNodeStateReport,
    parameters: &NativeGroundParameters,
) -> Result<(), NativeGroundError> {
    common_node::validate_reported_state(
        report.snow_ice_kg_m2,
        report.litter_total_kg_m2,
        report.litter_liquid_kg_m2,
        report.litter_ice_kg_m2,
        report.enthalpy_j_m2,
        report.temperature_k,
        parameters,
    )
}

/// Separate stores supplied to the canonical zero-duration contact projector.
#[derive(Debug, Clone, Copy)]
pub struct NativeGroundCommonNodeContactOperands {
    pub snow_mass_kg_m2: f64,
    pub snow_enthalpy_j_m2: f64,
    pub litter_total_kg_m2: f64,
    pub litter_liquid_kg_m2: f64,
    pub litter_enthalpy_j_m2: f64,
}
/// Verify contact custody against the parameter-bound canonical projector.
///
/// # Errors
/// Rejects invalid inputs, exhaustion, or any changed projected state.
pub fn validate_native_ground_common_node_contact_report(
    report: &NativeGroundCommonNodeStateReport,
    operands: NativeGroundCommonNodeContactOperands,
    parameters: &NativeGroundParameters,
) -> Result<(), NativeGroundError> {
    let projected = common_node::project_contact(
        operands.snow_mass_kg_m2,
        operands.litter_total_kg_m2,
        operands.litter_liquid_kg_m2,
        operands.litter_enthalpy_j_m2,
        operands.snow_enthalpy_j_m2,
        parameters,
    )?;
    let common_node::CommonNodeProjection::Surviving(projected) = projected else {
        return Err(NativeGroundError::Conservation("SC47 contact projector"));
    };
    if NativeGroundCommonNodeStateReport::from(projected) != *report {
        return Err(NativeGroundError::Conservation(
            "SC47 contact projector custody",
        ));
    }
    Ok(())
}

#[cfg(test)]
use std::cell::{Cell, RefCell};
use std::{collections::BTreeSet, fmt, sync::Arc};

use crate::snow_cover::{
    SnowCoverCandidate, SnowCoverCheckpointV1, SnowCoverClockIdentity,
    SnowCoverMaterialObservation, SnowCoverProposal, SnowCoverStartObservation, SnowCoverState,
    SnowHistoryKind, SnowHistoryReceipt, SnowMassKgM2, SnowReceiptIdentity, SnowRepresentation,
    SnowfallTiming, begin_cover_clock, begin_cover_clock_with_timing, complete_cover_clock,
    complete_cover_clock_with_timing,
};
use crate::winter_column::DirectSnowLayerState;
use openwepp_meteorology::precipitation_caloric::{
    ExternalDryReceiptCheckpointV1, PrecipitationCaloricModelId,
    PrecipitationCaloricProducerProfile, PrecipitationCaloricReceipt, PrescribedPrecipitationPhase,
};
use openwepp_unit_boundary::{AreaEnergy, AreaMass, TemperatureKelvin};

const TF: f64 = 273.15;
pub(crate) const LF: f64 = 333_600.0;
const CI: f64 = 2106.0;
const CW: f64 = 4218.0;
const CPV: f64 = 1846.0;
const SIGMA: f64 = 5.670_374_419_184_429_4e-8;
pub use melt::{
    NativeGroundSnowMeltReceipt, NativeGroundSnowMeltReport, NativeGroundSnowMeltRequest,
};
const NATIVE_HOURLY_SUPPORT_S: f64 = 3600.0;
#[cfg(test)]
thread_local! {
    static TEST_LATE_FINE_NUMERICAL_FAILURE: Cell<bool> = const { Cell::new(false) };
    static TEST_REFRESHED_CFL_FAILURE: Cell<bool> = const { Cell::new(false) };
    static TEST_COARSE_SOLID_OVERFLOW: Cell<bool> = const { Cell::new(false) };
    static TEST_WARM_VAPOR_OBSERVATION_ENABLED: Cell<bool> = const { Cell::new(false) };
    static TEST_WARM_VAPOR_OBSERVATIONS: RefCell<Vec<WarmVaporObservation>> = const { RefCell::new(Vec::new()) };
}
#[cfg(test)]
#[derive(Debug, Clone)]
struct WarmVaporObservation {
    es_hi: f64,
    ell: f64,
    qprime: f64,
    rows: Vec<f64>,
    start_mass: Option<f64>,
    step_s: Option<f64>,
    limit: Option<f64>,
}
#[cfg(test)]
struct WarmVaporObservationGuard;
#[cfg(test)]
impl WarmVaporObservationGuard {
    fn arm() -> Self {
        TEST_WARM_VAPOR_OBSERVATION_ENABLED.with(|enabled| enabled.set(true));
        TEST_WARM_VAPOR_OBSERVATIONS.with(|observations| observations.borrow_mut().clear());
        Self
    }

    fn take() -> Vec<WarmVaporObservation> {
        TEST_WARM_VAPOR_OBSERVATIONS
            .with(|observations| std::mem::take(&mut *observations.borrow_mut()))
    }
}
#[cfg(test)]
impl Drop for WarmVaporObservationGuard {
    fn drop(&mut self) {
        TEST_WARM_VAPOR_OBSERVATION_ENABLED.with(|enabled| enabled.set(false));
        TEST_WARM_VAPOR_OBSERVATIONS.with(|observations| observations.borrow_mut().clear());
    }
}
#[cfg(test)]
struct LateFineFailureGuard;
#[cfg(test)]
impl LateFineFailureGuard {
    fn arm() -> Self {
        TEST_LATE_FINE_NUMERICAL_FAILURE.with(|flag| flag.set(true));
        Self
    }
}
#[cfg(test)]
impl Drop for LateFineFailureGuard {
    fn drop(&mut self) {
        TEST_LATE_FINE_NUMERICAL_FAILURE.with(|flag| flag.set(false));
    }
}
#[cfg(test)]
struct RefreshedCflFailureGuard;
#[cfg(test)]
impl RefreshedCflFailureGuard {
    fn arm() -> Self {
        TEST_REFRESHED_CFL_FAILURE.with(|f| f.set(true));
        Self
    }
}
#[cfg(test)]
impl Drop for RefreshedCflFailureGuard {
    fn drop(&mut self) {
        TEST_REFRESHED_CFL_FAILURE.with(|f| f.set(false));
    }
}
#[cfg(test)]
struct CoarseSolidOverflowGuard;
#[cfg(test)]
impl CoarseSolidOverflowGuard {
    fn arm() -> Self {
        TEST_COARSE_SOLID_OVERFLOW.with(|f| f.set(true));
        Self
    }
}
#[cfg(test)]
impl Drop for CoarseSolidOverflowGuard {
    fn drop(&mut self) {
        TEST_COARSE_SOLID_OVERFLOW.with(|f| f.set(false));
    }
}

/// Numerical admission profile; changing it may only tighten the native V1 limits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NativeGroundNumericalProfile {
    pub mass_abs: f64,
    pub energy_abs: f64,
    pub relative: f64,
    pub proposal_cap_s: f64,
}
impl NativeGroundNumericalProfile {
    #[must_use]
    pub const fn practical() -> Self {
        Self {
            mass_abs: 1e-3,
            energy_abs: 1.0,
            relative: 1e-2,
            proposal_cap_s: 900.0,
        }
    }
    pub fn validate_tightening(self) -> Result<(), NativeGroundError> {
        let p = Self::practical();
        if !valid(self.mass_abs)
            || !valid(self.energy_abs)
            || !valid(self.relative)
            || !valid(self.proposal_cap_s)
            || self.mass_abs <= 0.0
            || self.energy_abs <= 0.0
            || self.relative <= 0.0
            || self.proposal_cap_s <= 0.0
            || self.mass_abs > p.mass_abs
            || self.energy_abs > p.energy_abs
            || self.relative > p.relative
            || self.proposal_cap_s > p.proposal_cap_s
        {
            Err(NativeGroundError::Invalid(
                "numerical profile may only tighten V1",
            ))
        } else {
            Ok(())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeGroundError {
    Invalid(&'static str),
    Unsupported(&'static str),
    Conservation(&'static str),
    Numerical(&'static str),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NativeGroundEventKey {
    LitterFreezeTransition,
    LitterMeltTransition,
    LitterCapacity,
    SoilFreezeTransition { layer: usize },
    SoilIceOnset { layer: usize },
}
#[derive(Debug, Clone)]
enum TrialOutcome {
    Complete(Box<TrialResult>),
    WithdrawalSupportLimited(Phase, Vec<PieceJournal>, Vec<NativeGroundStepTrace>),
    ThermalSupportLimited(
        ThermalOwner,
        ThermalBoundary,
        Vec<PieceJournal>,
        Vec<NativeGroundStepTrace>,
    ),
    BoundaryLimited(
        NativeGroundEventKey,
        Vec<PieceJournal>,
        Vec<NativeGroundStepTrace>,
    ),
    NumericalSupportLimited(Vec<PieceJournal>, Vec<NativeGroundStepTrace>),
    GuardFailure(
        NativeGroundError,
        Vec<PieceJournal>,
        Vec<NativeGroundStepTrace>,
    ),
}
/// The controller's durable event record.  Unlike a diagnostic trace it never
/// owns a state or a receipt, so speculative/adaptive paths can retain their
/// chronology without cloning numerical payloads.
#[derive(Debug, Clone, Default)]
struct PieceJournal {
    start_time_s: f64,
    dt_s: f64,
    event_keys: Vec<NativeGroundEventKey>,
    event_time_s: Option<f64>,
    capacity_contact: Option<NativeGroundCapacityContact>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ThermalOwner {
    Litter,
    Soil(usize),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ThermalBoundary {
    Lower,
    Upper,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Liquid,
    Ice,
}
#[derive(Debug)]
enum TrialFailure {
    Guard(NativeGroundError),
    WithdrawalSupportLimited(Phase),
    ThermalSupportLimited(ThermalOwner, ThermalBoundary),
    CapacityLimited,
    NumericalSupportLimited,
}
#[derive(Debug)]
struct EventFailure {
    failure: TrialFailure,
    journal: Vec<PieceJournal>,
    prefix_pieces: Vec<NativeGroundStepTrace>,
}
impl From<TrialFailure> for EventFailure {
    fn from(failure: TrialFailure) -> Self {
        Self {
            failure,
            journal: Vec::new(),
            prefix_pieces: Vec::new(),
        }
    }
}
impl From<NativeGroundError> for EventFailure {
    fn from(error: NativeGroundError) -> Self {
        TrialFailure::Guard(error).into()
    }
}
impl EventFailure {
    fn prepend(
        mut self,
        mut prefix: Vec<NativeGroundStepTrace>,
        mut journal: Vec<PieceJournal>,
        offset_s: f64,
    ) -> Self {
        for piece in &mut self.journal {
            piece.start_time_s += offset_s;
            if let Some(time) = piece.event_time_s {
                piece.event_time_s = Some(time + offset_s);
            }
            if let Some(contact) = &mut piece.capacity_contact {
                contact.time_s += offset_s;
            }
        }
        for piece in &mut self.prefix_pieces {
            piece.start_time_s += offset_s;
            if let Some(time) = piece.event_time_s {
                piece.event_time_s = Some(time + offset_s);
            }
            if let Some(contact) = &mut piece.capacity_contact {
                contact.time_s += offset_s;
            }
        }
        journal.extend(self.journal);
        prefix.extend(self.prefix_pieces);
        self.journal = journal;
        self.prefix_pieces = prefix;
        self
    }
}
impl From<NativeGroundError> for TrialFailure {
    fn from(error: NativeGroundError) -> Self {
        Self::Guard(error)
    }
}
enum Localized {
    Complete(f64, Box<FineTrial>),
    WithdrawalSupportLimited,
    ThermalSupportLimited,
    NumericalSupportLimited,
}
struct FineTrial {
    half: Box<TrialResult>,
    end: Box<TrialResult>,
    events: Vec<NativeGroundEventKey>,
}
#[derive(Debug, Clone)]
struct TrialResult {
    state: NativeGroundState,
    receipt: NativeGroundReceipt,
    journal: Vec<PieceJournal>,
    pieces: Vec<NativeGroundStepTrace>,
}
fn observe_piece_event(
    result: &mut TrialResult,
    key: NativeGroundEventKey,
    time_s: f64,
) -> Result<(), TrialFailure> {
    let piece = result
        .journal
        .last_mut()
        .ok_or(TrialFailure::NumericalSupportLimited)?;
    piece.event_keys.push(key);
    piece.event_time_s = Some(time_s);
    if let Some(piece) = result.pieces.last_mut() {
        piece.post = result.state.clone();
        piece.event_keys.push(key);
        piece.event_time_s = Some(time_s);
    }
    Ok(())
}
fn observe_capacity_contact(
    result: &mut TrialResult,
    contact: NativeGroundCapacityContact,
) -> Result<(), TrialFailure> {
    let trace_contact = contact.clone();
    let piece = result
        .journal
        .last_mut()
        .ok_or(TrialFailure::NumericalSupportLimited)?;
    piece.capacity_contact = Some(contact);
    if let Some(piece) = result.pieces.last_mut() {
        piece.capacity_contact = Some(trace_contact);
    }
    Ok(())
}
enum FineOutcome {
    Complete(Box<FineTrial>),
    WithdrawalSupportLimited {
        phase: Phase,
        valid_prefix_s: f64,
        prefix_events: Vec<NativeGroundEventKey>,
        prefix_pieces: Vec<NativeGroundStepTrace>,
    },
    ThermalSupportLimited {
        owner: ThermalOwner,
        boundary: ThermalBoundary,
        valid_prefix_s: f64,
        prefix_events: Vec<NativeGroundEventKey>,
        prefix_pieces: Vec<NativeGroundStepTrace>,
    },
    NumericalSupportLimited {
        valid_prefix_s: f64,
        prefix_events: Vec<NativeGroundEventKey>,
        prefix_pieces: Vec<NativeGroundStepTrace>,
    },
    BoundaryLimited {
        key: NativeGroundEventKey,
        valid_prefix_s: f64,
        prefix_events: Vec<NativeGroundEventKey>,
        prefix_pieces: Vec<NativeGroundStepTrace>,
    },
    GuardFailure {
        error: NativeGroundError,
        valid_prefix_s: f64,
        prefix_events: Vec<NativeGroundEventKey>,
        prefix_pieces: Vec<NativeGroundStepTrace>,
    },
}
impl NativeGroundError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Invalid(_) => "NG-E-001",
            Self::Conservation(_) => "NG-E-002",
            Self::Unsupported(_) => "NG-E-003",
            Self::Numerical(_) => "NG-E-004",
        }
    }
}
impl fmt::Display for NativeGroundError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(x)
            | Self::Unsupported(x)
            | Self::Conservation(x)
            | Self::Numerical(x) => write!(f, "{} {x}", self.code()),
        }
    }
}
impl std::error::Error for NativeGroundError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeGroundIdentity {
    pub interval_id: u64,
    pub provider_id: String,
    pub area_id: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundRunRequest {
    pub interval: NativeGroundInterval,
    /// Absolute support start, in seconds on the caller's interval clock.
    pub start_time_s: f64,
    pub duration_s: f64,
    pub forcing: NativeGroundForcing,
    pub boundary: NativeGroundBoundary,
    pub trace: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundRunReport {
    pub receipt: NativeGroundReceipt,
    pub poststate: NativeGroundState,
    pub trace: Vec<NativeGroundStepTrace>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeGroundLiquidCaloricModel {
    V1,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NativeGroundLiquidTransfer {
    ExternalIngress {
        donor_lineage: String,
        receiver_layer: usize,
        mass: AreaMass,
        enthalpy: AreaEnergy,
        donor_temperature: TemperatureKelvin,
        caloric_model: NativeGroundLiquidCaloricModel,
    },
    Internal {
        donor_layer: usize,
        receiver_layer: usize,
        donor_lineage: String,
        receiver_lineage: String,
        mass: AreaMass,
    },
    ExternalEgress {
        donor_layer: usize,
        donor_lineage: String,
        receiver_lineage: String,
        mass: AreaMass,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMaterialEvent {
    pub event_id: u64,
    pub provider_id: String,
    pub area_id: String,
    pub time_s: f64,
    pub transfers: Vec<NativeGroundLiquidTransfer>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMaterialTransferReceipt {
    pub transfer: NativeGroundLiquidTransfer,
    pub donor_layer: Option<usize>,
    pub receiver_layer: Option<usize>,
    pub donor_lineage: String,
    pub receiver_lineage: String,
    pub mass: AreaMass,
    pub enthalpy: AreaEnergy,
    pub donor_temperature: TemperatureKelvin,
    /// Debits and credits are positive packet magnitudes; their transfer
    /// direction is carried by the donor/receiver endpoints.
    pub donor_debit_mass: Option<AreaMass>,
    pub donor_debit_enthalpy: Option<AreaEnergy>,
    pub receiver_credit_mass: Option<AreaMass>,
    pub receiver_credit_enthalpy: Option<AreaEnergy>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMaterialLayerReport {
    pub layer: usize,
    pub pre: NativeGroundSoilLayer,
    pub post: NativeGroundSoilLayer,
    pub pre_phase: NativeGroundSoilPhase,
    pub post_phase: NativeGroundSoilPhase,
    pub raw_liquid: AreaMass,
    pub event_melt: AreaMass,
    pub event_freeze: AreaMass,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMaterialClosure {
    pub liquid_mass_residual: f64,
    pub ice_mass_residual: f64,
    pub total_mass_residual: f64,
    pub energy_residual: f64,
    pub liquid_mass_tolerance: f64,
    pub ice_mass_tolerance: f64,
    pub total_mass_tolerance: f64,
    pub energy_tolerance: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMaterialEventReport {
    pub event: NativeGroundMaterialEvent,
    pub prestate: NativeGroundState,
    pub poststate: NativeGroundState,
    pub transfers: Vec<NativeGroundMaterialTransferReceipt>,
    pub layers: Vec<NativeGroundMaterialLayerReport>,
    /// One closure for each layer, then each internal debit/credit pair, then
    /// the final whole-column reconstruction.
    pub closures: Vec<NativeGroundMaterialClosure>,
}

/// A dry-residue transition owned by RESIDUE and applied atomically by the
/// native litter owner.  `physical_loss_kg_m2` is deliberately distinct from
/// numerical floors and recurrence roundoff, which never alter Cdry.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundDryResidueEvent {
    /// RESIDUE's day/support/product identity, separate from hourly interval IDs.
    pub custody_id: String,
    pub provider_id: String,
    pub area_id: String,
    pub time_s: f64,
    pub source_date: String,
    pub residue_id: u32,
    pub support_id: String,
    /// RESIDUE-sealed geometry before and after this physical-only transition.
    pub source_dry_mass_before_kg_m2: f64,
    pub source_dry_mass_after_kg_m2: f64,
    pub physical_loss_kg_m2: f64,
    pub receiver_lineage: String,
    pub root_receiver_id: String,
    pub root_receiver_lineage: String,
    pub root_physical_loss_kg_m2: f64,
    pub buried_receiver_id: String,
    pub buried_receiver_lineage: String,
    pub buried_physical_loss_kg_m2: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMassOnlyMaterialReceiver {
    pub receiver_id: String,
    pub receiver_lineage: String,
    pub mass_kg_m2: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundDryResidueEventReport {
    pub event: NativeGroundDryResidueEvent,
    /// Source-owned physical flat mass (`M_flat`), distinct from sealed Md.
    pub source_flat_mass_after_kg_m2: f64,
    pub dry_mass_before_kg_m2: f64,
    pub dry_mass_after_kg_m2: f64,
    pub projection_residual_kg_m2: f64,
    pub mass_residual_kg_m2: f64,
    pub energy_residual_j_m2: f64,
    pub flat_receiver: NativeGroundMassOnlyMaterialReceiver,
    pub root_receiver: NativeGroundMassOnlyMaterialReceiver,
    pub buried_receiver: NativeGroundMassOnlyMaterialReceiver,
    pub depth_before_m: f64,
    pub depth_after_m: f64,
    pub external_energy_j_m2: f64,
    pub donor_temperature_k: f64,
    pub donor_specific_heat_j_kg_k: f64,
    pub dry_density_kg_m3: f64,
    pub dry_heat_capacity_before_j_m2_k: f64,
    pub dry_heat_capacity_after_j_m2_k: f64,
    pub prestate: NativeGroundState,
    pub poststate: NativeGroundState,
}

/// Pure NG50 dry-material projection used by the owner and private custody replay.
/// Lineage, chronology, replay sets and owner installation remain with the caller.
pub fn calculate_dry_residue_event(
    prestate: &NativeGroundState,
    parameters: &NativeGroundParameters,
    event: &NativeGroundDryResidueEvent,
) -> Result<(NativeGroundParameters, NativeGroundDryResidueEventReport), NativeGroundError> {
    let prestate = prestate.clone();
    let mut parameters = parameters.clone();
    let depth_before_m = parameters.litter_depth_m;
    let dry_mass_before = parameters.litter_depth_m * parameters.litter_dry_density_kg_m3;
    if !dry_mass_before.is_finite()
        || event.physical_loss_kg_m2 > dry_mass_before
        || event.source_dry_mass_before_kg_m2.to_bits() != dry_mass_before.to_bits()
        || event.source_dry_mass_after_kg_m2 <= 0.0
    {
        return Err(NativeGroundError::Invalid("dry residue event mass"));
    }
    let temperature = prestate.litter.temperature.as_kelvin();
    let donor_specific_heat_j_kg_k = parameters.litter_specific_heat_j_kg_k;
    let dry_density_kg_m3 = parameters.litter_dry_density_kg_m3;
    let external_energy_j_m2 =
        event.physical_loss_kg_m2 * parameters.litter_specific_heat_j_kg_k * (temperature - TF);
    // Source `M_flat` is projected through dz then sealed Md.  It is not
    // required to equal `Md_before-L`: finite binary64 projection residual
    // is retained as evidence rather than treated as a forged geometry.
    parameters.litter_depth_m =
        event.source_dry_mass_after_kg_m2 / parameters.litter_dry_density_kg_m3;
    if !parameters.litter_depth_m.is_finite() || parameters.litter_depth_m <= 0.0 {
        return Err(NativeGroundError::Invalid("dry residue event depth"));
    }
    let mut poststate = prestate.clone();
    let h = prestate.litter.enthalpy.as_j_m2() - external_energy_j_m2;
    let (post_temperature, liquid, ice) = litter_inverse(
        h,
        prestate.litter.liquid.as_kg_m2(),
        prestate.litter.ice.as_kg_m2(),
        &parameters,
    )?;
    if liquid.to_bits() != prestate.litter.liquid.as_kg_m2().to_bits()
        || ice.to_bits() != prestate.litter.ice.as_kg_m2().to_bits()
    {
        return Err(NativeGroundError::Invalid(
            "dry residue event phase preservation",
        ));
    }
    poststate.litter.enthalpy = energy(h)?;
    poststate.litter.temperature = soil_temp(post_temperature)?;
    poststate.litter.liquid = mass(liquid)?;
    poststate.litter.ice = mass(ice)?;
    poststate.litter.total_water = prestate.litter.total_water;
    poststate.validate(&parameters)?;
    let dry_mass_after = parameters.litter_depth_m * dry_density_kg_m3;
    let projection_residual = dry_mass_after - event.source_dry_mass_after_kg_m2;
    let mass_residual = dry_mass_after - dry_mass_before + event.physical_loss_kg_m2;
    let energy_residual = (h - prestate.litter.enthalpy.as_j_m2()) + external_energy_j_m2;
    let mass_scale = dry_mass_after.abs() + dry_mass_before.abs() + event.physical_loss_kg_m2.abs();
    let energy_scale =
        h.abs() + prestate.litter.enthalpy.as_j_m2().abs() + external_energy_j_m2.abs();
    if !projection_residual.is_finite()
        || !mass_residual.is_finite()
        || !energy_residual.is_finite()
        || mass_residual.abs() > 1.0e-9 + 1.0e-8 * mass_scale
        || energy_residual.abs() > 1.0e-6 + 1.0e-8 * energy_scale
    {
        return Err(NativeGroundError::Conservation(
            "dry residue projection closure",
        ));
    }
    let report = NativeGroundDryResidueEventReport {
        event: event.clone(),
        source_flat_mass_after_kg_m2: event.source_dry_mass_after_kg_m2,
        dry_mass_before_kg_m2: dry_mass_before,
        dry_mass_after_kg_m2: dry_mass_after,
        projection_residual_kg_m2: projection_residual,
        mass_residual_kg_m2: mass_residual,
        energy_residual_j_m2: energy_residual,
        flat_receiver: NativeGroundMassOnlyMaterialReceiver {
            receiver_id: event.custody_id.clone(),
            receiver_lineage: event.receiver_lineage.clone(),
            mass_kg_m2: event.physical_loss_kg_m2,
        },
        root_receiver: NativeGroundMassOnlyMaterialReceiver {
            receiver_id: event.root_receiver_id.clone(),
            receiver_lineage: event.root_receiver_lineage.clone(),
            mass_kg_m2: event.root_physical_loss_kg_m2,
        },
        buried_receiver: NativeGroundMassOnlyMaterialReceiver {
            receiver_id: event.buried_receiver_id.clone(),
            receiver_lineage: event.buried_receiver_lineage.clone(),
            mass_kg_m2: event.buried_physical_loss_kg_m2,
        },
        depth_before_m,
        depth_after_m: parameters.litter_depth_m,
        external_energy_j_m2,
        donor_temperature_k: temperature,
        donor_specific_heat_j_kg_k,
        dry_density_kg_m3,
        dry_heat_capacity_before_j_m2_k: dry_mass_before * donor_specific_heat_j_kg_k,
        dry_heat_capacity_after_j_m2_k: dry_mass_after * donor_specific_heat_j_kg_k,
        prestate,
        poststate,
    };
    Ok((parameters, report))
}

/// Tile-area SC-SNOWENERGY liquid at freezing (H = Lf m), never covered-area
/// density or litter-caloric material. Sublimation was debited before this event.
#[derive(Debug, PartialEq)]
pub struct SnowTerminalReceipt {
    pub event_id: u64,
    pub clock: SnowCoverClockIdentity,
    pub time_s: f64,
    pub donor_lineage: String,
    pub pre_event_sublimation: AreaMass,
    pub mass: AreaMass,
    pub enthalpy: AreaEnergy,
    pub donor_temperature: TemperatureKelvin,
}

/// Interior event supplied by the snow owner. Only successful completion
/// consumes this non-cloneable request and its donor.
#[derive(Debug)]
pub struct NativeGroundSnowExhaustionRequest {
    pub proposal: SnowCoverProposal,
    pub completion: SnowCoverMaterialObservation,
    pub receipt: SnowTerminalReceipt,
    pub q_unallocated: AreaEnergy,
    pub remainder: NativeGroundRunRequest,
}

#[derive(Debug, Clone)]
pub struct NativeGroundSnowExhaustionReport {
    pub cover: SnowCoverCandidate,
    pub intermediate_litter: NativeGroundLitter,
    pub remainder: NativeGroundRunReport,
    pub terminal_mass: AreaMass,
    pub terminal_enthalpy: AreaEnergy,
    pub q_unallocated: AreaEnergy,
}

/// Clock-start dry-snow contact packet.  This owns the ordered Direct strata;
/// successful consumption removes them only with the cover and ground commit.
#[derive(Debug)]
pub struct NativeGroundSnowContactRequest {
    pub event_id: u64,
    pub source: SnowReceiptIdentity,
    pub layers: Vec<DirectSnowLayerState>,
    pub bare: NativeGroundRunRequest,
}

#[derive(Debug, Clone)]
pub struct NativeGroundSnowContactReport {
    pub cover: SnowCoverCandidate,
    pub intermediate_litter: NativeGroundLitter,
    pub remainder: NativeGroundRunReport,
    pub terminal_mass: AreaMass,
    pub terminal_enthalpy: AreaEnergy,
    pub snow_enthalpy: AreaEnergy,
    pub paired_internal_heat: AreaEnergy,
}

/// One sealed, right-endpoint dry-snow arrival.  This is a material store, not
/// an invitation to integrate snow physics over the preceding bare clock.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundDrySnow {
    event_id: u64,
    source: SnowReceiptIdentity,
    receipt: PrecipitationCaloricReceipt,
    layer: DirectSnowLayerState,
    upper_mass: AreaMass,
    upper_enthalpy: AreaEnergy,
    lower_mass: Option<AreaMass>,
    lower_enthalpy: Option<AreaEnergy>,
}

impl NativeGroundDrySnow {
    #[must_use]
    pub const fn event_id(&self) -> u64 {
        self.event_id
    }
    #[must_use]
    pub fn source(&self) -> &SnowReceiptIdentity {
        &self.source
    }
    #[must_use]
    pub fn receipt(&self) -> &PrecipitationCaloricReceipt {
        &self.receipt
    }
    #[must_use]
    pub const fn layer(&self) -> DirectSnowLayerState {
        self.layer
    }
    #[must_use]
    pub const fn upper_mass(&self) -> AreaMass {
        self.upper_mass
    }
    #[must_use]
    pub const fn upper_enthalpy(&self) -> AreaEnergy {
        self.upper_enthalpy
    }
    #[must_use]
    pub const fn lower_mass(&self) -> Option<AreaMass> {
        self.lower_mass
    }
    #[must_use]
    pub const fn lower_enthalpy(&self) -> Option<AreaEnergy> {
        self.lower_enthalpy
    }
}

/// Sealed point arrival at the exact right endpoint of a bare cover clock.
#[derive(Debug, PartialEq)]
pub struct NativeGroundSnowDepositionRequest {
    pub event_id: u64,
    pub source: SnowReceiptIdentity,
    pub receipt: PrecipitationCaloricReceipt,
    pub density_kg_m3: f64,
    pub bare: NativeGroundRunRequest,
}

/// Move-only continuation of the exact resolved dry-snow arrival admitted by
/// SC-NATIVEGROUND-001 revisions 23 and 24.
#[derive(Debug)]
pub struct NativeGroundResolvedRequest {
    pub event_id: u64,
    pub source: SnowReceiptIdentity,
    pub interval: NativeGroundRunRequest,
}

/// Immutable external custody witnesses for authorized occupied clock continuations.
/// They establish identity only and are never additional material stores.
#[derive(Debug, Clone, PartialEq)]
struct NativeGroundOccupiedSnowEvent {
    cover: SnowCoverState,
    snow: NativeGroundDrySnow,
    stage: OccupiedSnowStage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OccupiedSnowStage {
    CompletedClockArrival,
    Arrival { eligible: bool },
    ResolvedClockOne,
    MayNight,
    MaySix,
    MayDark,
    GenericCold,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum SnowContactEquilibrium {
    Surviving {
        snow_ice: f64,
        total_liquid: f64,
        temperature: f64,
    },
    Exhausted {
        litter_liquid: f64,
        temperature: f64,
    },
}

fn snow_litter_contact_equilibrium(
    snow_ice: f64,
    litter_total: f64,
    litter_liquid: f64,
    joint_h: f64,
    parameters: &NativeGroundParameters,
) -> Result<SnowContactEquilibrium, NativeGroundError> {
    if !valid(snow_ice)
        || !valid(litter_total)
        || !valid(litter_liquid)
        || !valid(joint_h)
        || snow_ice <= 0.0
        || litter_total < 0.0
        || !(0.0..=litter_total).contains(&litter_liquid)
    {
        return Err(NativeGroundError::Invalid(
            "snow contact equilibrium domain",
        ));
    }
    let cd = parameters.litter_depth_m
        * parameters.litter_dry_density_kg_m3
        * parameters.litter_specific_heat_j_kg_k;
    if !valid(cd) || cd <= 0.0 {
        return Err(NativeGroundError::Invalid("snow contact dry heat capacity"));
    }
    let total = snow_ice + litter_total;
    if joint_h < 0.0 {
        let temperature = TF + joint_h / (cd + 2100.0 * snow_ice + CI * litter_total);
        return Ok(SnowContactEquilibrium::Surviving {
            snow_ice,
            total_liquid: 0.0,
            temperature,
        });
    }
    if joint_h < LF * (litter_liquid + snow_ice) {
        // The full-melt threshold above owns phase identity.  Below the
        // pre-existing litter-liquid threshold, freeze litter only; once
        // litter is liquid, reconstruct the positive surviving snow from its
        // latent-energy gap instead of subtracting nearly equal phase masses.
        if joint_h <= LF * litter_liquid {
            return Ok(SnowContactEquilibrium::Surviving {
                snow_ice,
                total_liquid: joint_h / LF,
                temperature: TF,
            });
        }
        let snow_remaining = (LF * (litter_liquid + snow_ice) - joint_h) / LF;
        let melt = snow_ice - snow_remaining;
        let liquid = litter_liquid + melt;
        return Ok(SnowContactEquilibrium::Surviving {
            snow_ice: snow_remaining,
            total_liquid: liquid,
            temperature: TF,
        });
    }
    let (temperature, litter_liquid, _) = litter_inverse(joint_h, total, 0.0, parameters)?;
    Ok(SnowContactEquilibrium::Exhausted {
        litter_liquid,
        temperature,
    })
}

fn dry_snow_arrival_store(
    event_id: u64,
    source: &SnowReceiptIdentity,
    receipt: &PrecipitationCaloricReceipt,
    density_kg_m3: f64,
    clock: &SnowCoverClockIdentity,
    fraction: f64,
) -> Result<NativeGroundDrySnow, NativeGroundError> {
    let expected_support = format!(
        "tile:{}:provider:{}:clock:{}:end:{}:event:{}:kg_m2_tile",
        clock.tile, clock.provider, clock.ordinal, clock.exact_end_seconds, event_id
    );
    dry_snow_arrival_store_with_support(
        event_id,
        source,
        receipt,
        density_kg_m3,
        clock,
        fraction,
        Some(&expected_support),
    )
}

/// Ordinary V2 accepts the admitted NP18 support verbatim.  Its caller has
/// already sealed the run-local clock identity; this helper deliberately does
/// not reinterpret that external provenance as the legacy diagnostic grammar.
pub(crate) fn generic_dry_snow_arrival_store(
    event_id: u64,
    source: &SnowReceiptIdentity,
    receipt: &PrecipitationCaloricReceipt,
    density_kg_m3: f64,
    clock: &SnowCoverClockIdentity,
    fraction: f64,
) -> Result<NativeGroundDrySnow, NativeGroundError> {
    dry_snow_arrival_store_with_support(
        event_id,
        source,
        receipt,
        density_kg_m3,
        clock,
        fraction,
        None,
    )
}

fn dry_snow_arrival_store_with_support(
    event_id: u64,
    source: &SnowReceiptIdentity,
    receipt: &PrecipitationCaloricReceipt,
    density_kg_m3: f64,
    clock: &SnowCoverClockIdentity,
    fraction: f64,
    expected_support: Option<&str>,
) -> Result<NativeGroundDrySnow, NativeGroundError> {
    let mass_value = receipt.mass().as_kg_m2();
    let enthalpy_value = receipt.enthalpy().as_j_m2();
    let ice_capacity = 2100.0 * mass_value;
    if event_id == 0
        || source.clock != *clock
        || source.receipt_id.trim().is_empty()
        || receipt.phase() != PrescribedPrecipitationPhase::DrySnow
        || receipt.caloric_model_id() != PrecipitationCaloricModelId::ExternalDrySnowV1
        || receipt.producer_profile() != PrecipitationCaloricProducerProfile::ExternalHpCaloricV1
        || receipt.vapor_pressure_provenance().source_identity() != source.receipt_id
        || receipt
            .vapor_pressure_provenance()
            .support()
            .trim()
            .is_empty()
        || expected_support
            .is_some_and(|support| receipt.vapor_pressure_provenance().support() != support)
        || !valid(mass_value)
        || mass_value <= 1e-9
        || !valid(enthalpy_value)
        || !valid(ice_capacity)
        || ice_capacity <= 0.0
        || !(2100.0 * (250.0 - TF)..=0.0).contains(&(enthalpy_value / mass_value))
        || !valid(density_kg_m3)
        || !(0.0..=917.0).contains(&density_kg_m3)
        || density_kg_m3 == 0.0
        || !valid(fraction)
        || fraction <= 0.0
    {
        return Err(NativeGroundError::Invalid("snow deposition donor"));
    }
    let thickness = mass_value / density_kg_m3;
    let covered_thickness = thickness / fraction;
    let mass_swe_m = mass_value / 1000.0;
    let cold_content = -enthalpy_value;
    let temperature_c = enthalpy_value / ice_capacity;
    let layer = DirectSnowLayerState::new(mass_swe_m, thickness, density_kg_m3, 0.0)
        .with_stage3_thermal_liquid_state(temperature_c, 0.0, cold_content, 0.0);
    if !valid(thickness)
        || thickness <= 0.0
        || !valid(covered_thickness)
        || covered_thickness <= 0.0
        || !dry_snow_swe_cache_roundtrip_is_admissible(mass_value, layer.mass_swe_m)
        || !valid(cold_content)
        || !valid(temperature_c)
        || (cold_content == 0.0) != (temperature_c == 0.0)
    {
        return Err(NativeGroundError::Invalid("snow deposition geometry"));
    }
    let (upper_fraction, lower_fraction) = if thickness > 0.25 * fraction {
        let upper = (0.25 * fraction) / thickness;
        (upper, (thickness - 0.25 * fraction) / thickness)
    } else {
        (1.0, 0.0)
    };
    let upper_value = mass_value * upper_fraction;
    let upper_h = enthalpy_value * upper_fraction;
    let lower_value = mass_value * lower_fraction;
    let lower_h = enthalpy_value * lower_fraction;
    let keep_lower = lower_value >= fraction;
    let (upper_value, upper_h, lower_mass, lower_enthalpy) = if keep_lower {
        (
            upper_value,
            upper_h,
            Some(mass(lower_value)?),
            Some(energy(lower_h)?),
        )
    } else {
        (mass_value, enthalpy_value, None, None)
    };
    if !valid(upper_value)
        || upper_value <= 0.0
        || !valid(upper_h)
        || !valid(upper_fraction)
        || !(0.0..=1.0).contains(&upper_fraction)
        || !valid(lower_fraction)
        || !(0.0..=1.0).contains(&lower_fraction)
        || keep_lower && (!valid(lower_value) || lower_value <= 0.0 || !valid(lower_h))
        || (upper_value + lower_mass.map_or(0.0, AreaMass::as_kg_m2) - mass_value).abs() > 1e-9
        || (upper_h + lower_enthalpy.map_or(0.0, AreaEnergy::as_j_m2) - enthalpy_value).abs() > 1e-6
    {
        return Err(NativeGroundError::Conservation("snow deposition partition"));
    }
    Ok(NativeGroundDrySnow {
        event_id,
        source: source.clone(),
        receipt: receipt.clone(),
        layer,
        upper_mass: mass(upper_value)?,
        upper_enthalpy: energy(upper_h)?,
        lower_mass,
        lower_enthalpy,
    })
}

/// Accept the bounded IEEE-754 round-trip of the derived SWE geometry cache.
///
/// `mass_kg_m2` remains the receipt-coordinate material owner.  The cache is
/// only accepted when converting it back to the receipt unit differs by at
/// most one adjacent positive binary64 value; no value is normalized here.
fn dry_snow_swe_cache_roundtrip_is_admissible(mass_kg_m2: f64, swe_m: f64) -> bool {
    let readback =
        openwepp_unit_boundary::conversions::snow_water_equivalent_meters_to_area_mass_kg_m2(swe_m);
    valid(mass_kg_m2)
        && mass_kg_m2 > 1e-9
        && valid(swe_m)
        && swe_m > 0.0
        && valid(readback)
        && readback > 0.0
        && readback.to_bits().abs_diff(mass_kg_m2.to_bits()) <= 1
}

#[derive(Debug, Clone, PartialEq)]
/// Persistent transactional owner for the SC-NATIVEGROUND-001 column.
///
/// It lives beside the kernel advance routine so eventual direct-frame
/// integration can retain an atomic day commit without a runner dependency.
pub struct NativeGroundConsumer {
    parameters: NativeGroundParameters,
    profile: NativeGroundNumericalProfile,
    state: NativeGroundState,
    binding: Option<NativeGroundBinding>,
    last: Option<NativeGroundIdentity>,
    last_end_time_s: Option<f64>,
    consumed_interval_ids: BTreeSet<u64>,
    /// RESIDUE transaction replay has a distinct identity namespace. It must
    /// never collide with ordinary hourly interval IDs.
    dry_residue_custody_ids: BTreeSet<String>,
    /// V3 keeps the flat dry-material receiver namespace separate from the
    /// all-receiver replay set (flat, root, buried).
    flat_dry_residue_custody_ids: BTreeSet<String>,
    /// Ordinary V2 endpoint receipt/event pairs are a separate namespace from
    /// interval IDs and remain replay-protected while the live owner exists.
    generic_cold_endpoint_ids: BTreeSet<String>,
    /// Typed ordinary-V2 cover/history custody.  It is installed only from
    /// the validated supplied packet and is retained even while material is
    /// absent, so a bare endpoint arrival has no unowned cover cursor.
    generic_cold_cover: Option<SnowCoverState>,
    occupied_snow_event: Option<Box<NativeGroundOccupiedSnowEvent>>,
}

/// Test-only observation of authoritative dry-snow custody while a Direct
/// owner is occupied. Every field stores binary64 bits, not a numeric value.
/// This is not a runtime selector or serialized surface.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct NativeGroundOccupiedDrySnowSnapshot {
    pub receipt_mass: u64,
    pub receipt_enthalpy: u64,
    pub upper_mass: u64,
    pub upper_enthalpy: u64,
    pub lower_mass: Option<u64>,
    pub lower_enthalpy: Option<u64>,
    pub layer_mass_swe: u64,
}

/// A thermal hour whose hydraulic gross plan has not yet been admitted to the
/// caloric transport owner.  This deliberately cannot be cloned: Direct must
/// complete the same thermal candidate that supplied its sealed plan.
#[derive(Debug)]
pub(crate) struct NativeGroundPendingHourly {
    consumer: NativeGroundConsumer,
    report: NativeGroundRunReport,
    identity: NativeGroundIdentity,
    request: NativeGroundRunRequest,
    rain: NativeGroundHourlyRainReceipt,
    source: NativeGroundDirectSourceIdentity,
    /// Private in-process custody capability.  This is deliberately neither a
    /// serialized identity nor a physical input: it proves that the sealed
    /// hydraulic result descended from this exact proposal.
    capability: Arc<()>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NativeGroundDirectSourceIdentity {
    pub(crate) source_id: String,
    pub(crate) tile_id: String,
    pub(crate) day_index: usize,
}

/// Non-cloneable actual-hydraulic planner.  It owns the only origin minted
/// from a pending proposal; callers can inspect thermal state but cannot
/// complete transport until they return a sealed result.
#[derive(Debug)]
pub(crate) struct NativeGroundHydraulicPlanner {
    pending: NativeGroundPendingHourly,
    origin: NativeGroundHydraulicOrigin,
}

#[cfg(test)]
#[derive(Debug)]
pub(crate) struct NativeGroundThermalReferencePlan {
    capability: Arc<()>,
}

/// Non-cloneable custody carried from a thermal proposal into the actual
/// Direct hydraulic planner.  Explicit source-day bounds and ordinal prevent
/// a valid 23:00--24:00 request from being relabelled as hour zero of a
/// different day with the same source/tile/day-index labels.
#[derive(Debug)]
pub(crate) struct NativeGroundHydraulicOrigin {
    capability: Arc<()>,
    request: NativeGroundRunRequest,
    rain: NativeGroundHourlyRainReceipt,
    source: NativeGroundDirectSourceIdentity,
    day_start_s: f64,
    day_end_s: f64,
    hour_index: u8,
    lane_index: usize,
}

/// Immutable Direct execution coordinates minted with the proposal.  Direct
/// must take these from the planner rather than relabel a valid proposal with
/// independently supplied day/lane/hour values.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NativeGroundHydraulicExecutionContext {
    pub(crate) request: NativeGroundRunRequest,
    pub(crate) day_index: usize,
    pub(crate) lane_index: usize,
    pub(crate) hour_index: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NativeGroundCompletedHourly {
    pub(crate) thermal: NativeGroundRunReport,
    pub(crate) transport: hourly_transport::HourlySoilTransportReport,
    pub(crate) source: NativeGroundDirectSourceIdentity,
    pub(crate) request: NativeGroundRunRequest,
    pub(crate) rain: NativeGroundHourlyRainReceipt,
    pub(crate) day_start_s: f64,
    pub(crate) day_end_s: f64,
    pub(crate) hour_index: u8,
    pub(crate) lane_index: usize,
}

impl NativeGroundPendingHourly {
    pub(crate) fn soil_phase_snapshot(
        &self,
    ) -> Result<Vec<NativeGroundSoilPhase>, NativeGroundError> {
        self.consumer.soil_phase_snapshot()
    }

    #[must_use]
    #[allow(
        dead_code,
        reason = "Direct's next sealed-plan checks consume the post-thermal state"
    )]
    pub(crate) fn state(&self) -> &NativeGroundState {
        self.consumer.state()
    }

    #[must_use]
    pub(crate) fn thermal_report(&self) -> &NativeGroundRunReport {
        &self.report
    }

    /// Consume the pending proposal to mint its sole Direct planning carrier.
    /// The Direct executor retains its immutable hydraulic/root operands in
    /// its private wrapper around this carrier; this type owns the proposal
    /// identity and the non-forgeable in-process link.
    pub(crate) fn into_hydraulic_planner(
        self,
        day_start_s: f64,
        day_end_s: f64,
        hour_index: u8,
        lane_index: usize,
    ) -> Result<NativeGroundHydraulicPlanner, NativeGroundError> {
        let expected_start = day_start_s + f64::from(hour_index) * NATIVE_HOURLY_SUPPORT_S;
        let request_end = self.request.start_time_s + self.request.duration_s;
        if !day_start_s.is_finite()
            || !day_end_s.is_finite()
            || day_end_s <= day_start_s
            || hour_index >= 24
            || self.request.start_time_s.to_bits() != expected_start.to_bits()
            || request_end > day_end_s
            || self.request.duration_s.to_bits() != NATIVE_HOURLY_SUPPORT_S.to_bits()
        {
            return Err(NativeGroundError::Invalid("native hydraulic origin clock"));
        }
        // `rain` is intentionally retained by value even though its equality
        // is checked again at bind: a planner cannot swap a same-state thermal
        // proposal onto a different supplied rain receipt.
        let origin = NativeGroundHydraulicOrigin {
            capability: Arc::clone(&self.capability),
            request: self.request.clone(),
            rain: self.rain.clone(),
            source: self.source.clone(),
            day_start_s,
            day_end_s,
            hour_index,
            lane_index,
        };
        Ok(NativeGroundHydraulicPlanner {
            pending: self,
            origin,
        })
    }

    #[cfg(test)]
    #[allow(
        clippy::unnecessary_wraps,
        reason = "test-only completion keeps the former call shape"
    )]
    pub(crate) fn bind_thermal_reference_plan(
        &self,
    ) -> Result<NativeGroundThermalReferencePlan, NativeGroundError> {
        Ok(NativeGroundThermalReferencePlan {
            capability: Arc::clone(&self.capability),
        })
    }

    #[cfg(test)]
    #[allow(
        clippy::needless_pass_by_value,
        reason = "test-only token is deliberately consumed"
    )]
    pub(crate) fn finish(
        self,
        reference: NativeGroundThermalReferencePlan,
    ) -> Result<(NativeGroundConsumer, NativeGroundCompletedHourly), NativeGroundError> {
        if !Arc::ptr_eq(&self.capability, &reference.capability) {
            return Err(NativeGroundError::Invalid(
                "pending hourly interval identity",
            ));
        }
        let day_start_s = self.request.start_time_s;
        let day_end_s = self.request.start_time_s + self.request.duration_s;
        self.into_hydraulic_planner(day_start_s, day_end_s, 0, 0)?
            .finish_thermal_reference()
    }
}

impl NativeGroundHydraulicPlanner {
    pub(crate) fn capability(&self) -> Arc<()> {
        Arc::clone(&self.origin.capability)
    }

    pub(crate) fn finish_sealed_direct_hour(
        sealed: crate::direct_runtime::NativeDirectSealedHydraulicHour,
    ) -> Result<(NativeGroundConsumer, NativeGroundCompletedHourly), NativeGroundError> {
        let (planner, seal_capability, edges) = sealed.into_completion_parts();
        if !Arc::ptr_eq(&planner.capability(), &seal_capability) {
            return Err(NativeGroundError::Invalid("native Direct sealed carrier"));
        }
        planner.finish_bound_transport_edges(edges)
    }
    pub(crate) fn soil_phase_snapshot(
        &self,
    ) -> Result<Vec<NativeGroundSoilPhase>, NativeGroundError> {
        self.pending.soil_phase_snapshot()
    }

    pub(crate) fn thermal_report(&self) -> &NativeGroundRunReport {
        self.pending.thermal_report()
    }

    pub(crate) fn execution_context(&self) -> NativeGroundHydraulicExecutionContext {
        NativeGroundHydraulicExecutionContext {
            request: self.origin.request.clone(),
            day_index: self.origin.source.day_index,
            lane_index: self.origin.lane_index,
            hour_index: usize::from(self.origin.hour_index),
        }
    }

    #[cfg(test)]
    fn finish_thermal_reference(
        self,
    ) -> Result<(NativeGroundConsumer, NativeGroundCompletedHourly), NativeGroundError> {
        let NativeGroundHydraulicPlanner {
            mut pending,
            origin,
        } = self;
        let transport = hourly_transport::advance_hourly_soil_transport(
            &pending.consumer.state,
            &pending.consumer.parameters,
            pending.consumer.profile,
            &hourly_transport::HourlySoilTransportPlan { edges: Vec::new() },
        )?;
        pending.consumer.state = transport.poststate.clone();
        let completed = NativeGroundCompletedHourly {
            thermal: pending.report,
            transport,
            source: pending.source,
            request: origin.request,
            rain: origin.rain,
            day_start_s: origin.day_start_s,
            day_end_s: origin.day_end_s,
            hour_index: origin.hour_index,
            lane_index: origin.lane_index,
        };
        Ok((pending.consumer, completed))
    }

    fn finish_bound_transport_edges(
        self,
        edges: Vec<NativeGroundLiquidTransfer>,
    ) -> Result<(NativeGroundConsumer, NativeGroundCompletedHourly), NativeGroundError> {
        if self.pending.source.source_id.is_empty()
            || self.pending.source.tile_id.is_empty()
            || !Arc::ptr_eq(&self.pending.capability, &self.origin.capability)
            || self.pending.request != self.origin.request
            || self.pending.rain != self.origin.rain
            || self.pending.source != self.origin.source
            || self.origin.day_end_s
                < self.origin.request.start_time_s + self.origin.request.duration_s
            || self
                .origin
                .rain
                .validate_for_duration(self.origin.request.duration_s)
                .is_err()
        {
            return Err(NativeGroundError::Invalid(
                "native hydraulic origin custody",
            ));
        }
        let planner = self;
        let NativeGroundHydraulicPlanner {
            mut pending,
            origin,
        } = planner;
        if pending.identity.interval_id != origin.request.interval.interval_id
            || pending.consumer.last_identity() != Some(&pending.identity)
            || !Arc::ptr_eq(&pending.capability, &origin.capability)
        {
            return Err(NativeGroundError::Invalid(
                "pending hourly interval identity",
            ));
        }
        let transport = hourly_transport::advance_hourly_soil_transport(
            &pending.consumer.state,
            &pending.consumer.parameters,
            pending.consumer.profile,
            &hourly_transport::HourlySoilTransportPlan { edges },
        )?;
        pending.consumer.state = transport.poststate.clone();
        let completed = NativeGroundCompletedHourly {
            thermal: pending.report,
            transport,
            source: pending.source,
            request: origin.request,
            rain: origin.rain,
            day_start_s: origin.day_start_s,
            day_end_s: origin.day_end_s,
            hour_index: origin.hour_index,
            lane_index: origin.lane_index,
        };
        Ok((pending.consumer, completed))
    }
}

/// Derives the V1 diagnostic donor temperature from supplied liquid M/H.  The
/// supplied H remains the authoritative packet quantity; this helper never
/// reconstructs H from its diagnostic result.
pub fn native_liquid_temperature_from_supplied_enthalpy(
    mass_kg_m2: f64,
    energy_j_m2: f64,
) -> Result<TemperatureKelvin, NativeGroundError> {
    if !valid(mass_kg_m2) || mass_kg_m2 <= 0.0 || !valid(energy_j_m2) {
        return Err(NativeGroundError::Invalid("supplied liquid calorics"));
    }
    let temperature = TF + (energy_j_m2 / mass_kg_m2 - LF) / CW;
    if !(250.0..=320.0).contains(&temperature) {
        return Err(NativeGroundError::Invalid("supplied liquid temperature"));
    }
    TemperatureKelvin::try_new(temperature)
        .map_err(|_| NativeGroundError::Invalid("supplied liquid temperature"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct NativeGroundBinding {
    provider_id: String,
    area_id: String,
}

#[allow(clippy::float_cmp)] // The next request must reproduce the committed binary endpoint exactly.
fn strictly_contiguous(start_time_s: f64, prior_end_time_s: f64) -> bool {
    start_time_s == prior_end_time_s
}

impl NativeGroundConsumer {
    /// Installs the source binding required by a time-zero RESIDUE transition.
    /// It is deliberately narrower than an hourly cursor: no interval ID or
    /// time cursor is minted, so the first ordinary hourly request remains
    /// the sole owner of interval one.
    pub(crate) fn bootstrap_dry_residue_binding(
        &mut self,
        provider_id: &str,
        area_id: &str,
    ) -> Result<(), NativeGroundError> {
        if provider_id.trim().is_empty()
            || area_id.trim().is_empty()
            || self.binding.is_some()
            || self.last.is_some()
            || self.last_end_time_s.is_some()
            || !self.consumed_interval_ids.is_empty()
            || !self.dry_residue_custody_ids.is_empty()
        {
            return Err(NativeGroundError::Invalid("dry residue bootstrap binding"));
        }
        self.binding = Some(NativeGroundBinding {
            provider_id: provider_id.to_owned(),
            area_id: area_id.to_owned(),
        });
        Ok(())
    }

    /// Exact generic-cold cover cursor retained in V2 checkpoint custody.
    #[must_use]
    pub fn generic_cold_next_clock_ordinal(&self) -> Option<u64> {
        self.generic_cold_cover
            .as_ref()
            .map(|cover| cover.next_clock().ordinal)
    }
    pub(crate) fn generic_cold_cover(&self) -> Option<&SnowCoverState> {
        self.generic_cold_cover.as_ref()
    }
    pub(crate) fn generic_cold_terminal_snow(&self) -> Option<&NativeGroundDrySnow> {
        self.occupied_snow_event.as_deref().map(|event| &event.snow)
    }
    pub(crate) fn generic_cold_endpoint_ids(&self) -> &BTreeSet<String> {
        &self.generic_cold_endpoint_ids
    }
    pub(crate) fn consumed_interval_ids(&self) -> &BTreeSet<u64> {
        &self.consumed_interval_ids
    }
    pub(crate) fn dry_residue_custody_ids(&self) -> &BTreeSet<String> {
        &self.dry_residue_custody_ids
    }
    pub(crate) fn flat_dry_residue_custody_ids(&self) -> &BTreeSet<String> {
        &self.flat_dry_residue_custody_ids
    }
    #[cfg(test)]
    pub(crate) fn occupied_dry_snow_snapshot(&self) -> Option<NativeGroundOccupiedDrySnowSnapshot> {
        self.occupied_snow_event.as_deref().map(|event| {
            let snow = &event.snow;
            NativeGroundOccupiedDrySnowSnapshot {
                receipt_mass: snow.receipt().mass().as_kg_m2().to_bits(),
                receipt_enthalpy: snow.receipt().enthalpy().as_j_m2().to_bits(),
                upper_mass: snow.upper_mass().as_kg_m2().to_bits(),
                upper_enthalpy: snow.upper_enthalpy().as_j_m2().to_bits(),
                lower_mass: snow.lower_mass().map(|value| value.as_kg_m2().to_bits()),
                lower_enthalpy: snow.lower_enthalpy().map(|value| value.as_j_m2().to_bits()),
                layer_mass_swe: snow.layer().mass_swe_m.to_bits(),
            }
        })
    }
    pub(crate) fn has_same_numerical_profile(&self, other: &Self) -> bool {
        self.profile == other.profile
    }
    fn check_snow_litter_capacity(&self, total: f64, h: f64) -> Result<(), NativeGroundError> {
        let capacity = 1000.0 * 0.12 * self.parameters.litter_depth_m;
        if !total.is_finite() || !h.is_finite() || total > capacity {
            return Err(NativeGroundError::Invalid(
                "snow exhaustion litter capacity",
            ));
        }
        Ok(())
    }

    #[allow(clippy::float_cmp)] // Exact capacity contact sets the persisted tag.
    fn receive_snow_liquid(
        &self,
        m: f64,
        material_h: f64,
        q: f64,
        h: f64,
        phases: (f64, f64, f64),
    ) -> Result<NativeGroundLitter, NativeGroundError> {
        let pre = &self.state.litter;
        let total = pre.total_water.as_kg_m2() + m;

        let capacity = 1000.0 * 0.12 * self.parameters.litter_depth_m;
        let (temperature, liquid, ice) = phases;
        let melt = pre.ice.as_kg_m2() - ice;
        if melt < 0.0 {
            return Err(NativeGroundError::Unsupported(
                "snow exhaustion solid return",
            ));
        }
        let intermediate_litter = NativeGroundLitter {
            total_water: mass(total)?,
            capacity_state: if total == capacity {
                NativeGroundCapacityState::CapacityActive
            } else {
                NativeGroundCapacityState::Free
            },
            liquid: mass(liquid)?,
            ice: mass(ice)?,
            enthalpy: energy(h)?,
            temperature: temp(temperature)?,
        };
        material_require_closure(&material_closure(
            liquid - pre.liquid.as_kg_m2() - m - melt,
            ice - pre.ice.as_kg_m2() + melt,
            liquid + ice - pre.total_water.as_kg_m2() - m,
            h - pre.enthalpy.as_j_m2() - material_h - q,
            &[pre.liquid.as_kg_m2(), liquid, m, melt],
            &[pre.ice.as_kg_m2(), ice, melt],
            &[pre.total_water.as_kg_m2(), total, m],
            &[pre.enthalpy.as_j_m2(), h, material_h, q],
        ))?;
        Ok(intermediate_litter)
    }

    fn consume_bare_from_intermediate(
        &mut self,
        intermediate_litter: NativeGroundLitter,
        bare: &NativeGroundRunRequest,
    ) -> Result<NativeGroundRunReport, NativeGroundError> {
        let original = std::mem::replace(&mut self.state.litter, intermediate_litter);
        match self.consume(bare) {
            Ok(report) => Ok(report),
            Err(error) => {
                self.state.litter = original;
                Err(error)
            }
        }
    }

    fn commit_snow_cover_event(
        &mut self,
        live_cover: &mut SnowCoverState,
        cover: &SnowCoverCandidate,
        event_id: u64,
    ) {
        self.consumed_interval_ids.insert(event_id);
        *live_cover = cover.state.clone();
    }

    /// Advances the complete bare clock, then installs one sealed dry-snow
    /// point arrival at its exact right boundary.  No snow process is evaluated
    /// over the preceding interval.
    #[allow(
        clippy::float_cmp,
        clippy::cast_precision_loss,
        reason = "Both exact integer endpoints are bounded by 2^53 seconds."
    )]
    pub fn consume_snow_deposition(
        &mut self,
        live_cover: &mut SnowCoverState,
        snow: &mut Option<NativeGroundDrySnow>,
        request: &mut Option<NativeGroundSnowDepositionRequest>,
    ) -> Result<NativeGroundRunReport, NativeGroundError> {
        self.reject_occupied_snow_clock()?;
        let input = request
            .as_ref()
            .ok_or(NativeGroundError::Invalid("snow deposition donor"))?;
        let clock = live_cover.next_clock();
        let expected_provider = format!("provider:{}", clock.provider);
        let expected_area = format!("tile:{}", clock.tile);
        if snow.is_some()
            || live_cover.fraction().get() != 0.0
            || live_cover.history().get() != 0.0
            || input.event_id == 0
            || input.event_id == input.bare.interval.interval_id
            || input.source.clock != *clock
            || input.source.receipt_id.trim().is_empty()
            || input.bare.interval.provider_id != expected_provider
            || input.bare.interval.area_id != expected_area
            || input.bare.boundary.provider_id != expected_provider
            || input.bare.boundary.area_id != expected_area
            || input.bare.start_time_s != clock.exact_start_seconds as f64
            || input.bare.duration_s != 1800.0
            || input.bare.start_time_s + input.bare.duration_s != clock.exact_end_seconds as f64
            || input.bare.forcing.rain_kg_m2_s != 0.0
            || input.bare.forcing.ground_snow_kg_m2 != 0.0
            || input.bare.forcing.terminal_packet
            || input.bare.boundary.pai != 0.0
            || !input.bare.boundary.neutral
            || self.consumed_interval_ids.contains(&input.event_id)
            || self
                .consumed_interval_ids
                .contains(&input.bare.interval.interval_id)
            || clock.exact_start_seconds > (1_u64 << 53)
            || clock.exact_end_seconds > (1_u64 << 53)
            || self
                .last_end_time_s
                .is_some_and(|end| end != clock.exact_start_seconds as f64)
            || (self.last_end_time_s.is_none()
                && (clock.ordinal != 0 || clock.exact_start_seconds != 0))
            || self.binding.as_ref().is_some_and(|binding| {
                binding.provider_id != expected_provider || binding.area_id != expected_area
            })
        {
            return Err(NativeGroundError::Invalid("snow deposition lineage"));
        }
        let proposal = begin_cover_clock(
            live_cover,
            SnowCoverStartObservation {
                representation: SnowRepresentation::Absent,
                snow: SnowMassKgM2::new(0.0)
                    .map_err(|_| NativeGroundError::Invalid("snow deposition mass"))?,
                snowfall: SnowMassKgM2::new(input.receipt.mass().as_kg_m2())
                    .map_err(|_| NativeGroundError::Invalid("snow deposition mass"))?,
                snowfall_id: input.source.clone(),
            },
            input.event_id,
        )
        .map_err(|_| NativeGroundError::Invalid("snow deposition cover"))?;
        let fraction = proposal.f_pre_flux().get();
        let deposit = dry_snow_arrival_store(
            input.event_id,
            &input.source,
            &input.receipt,
            input.density_kg_m3,
            clock,
            fraction,
        )?;
        let completion = SnowCoverMaterialObservation {
            proposal_id: input.event_id,
            end_representation: SnowRepresentation::ResolvedIceLiquid,
            end_snow: SnowMassKgM2::new(deposit.receipt().mass().as_kg_m2())
                .map_err(|_| NativeGroundError::Invalid("snow deposition mass"))?,
            current_drainage: SnowMassKgM2::new(0.0)
                .map_err(|_| NativeGroundError::Invalid("snow deposition drainage"))?,
            snowfall_id: input.source.clone(),
            snowfall: SnowMassKgM2::new(deposit.receipt().mass().as_kg_m2())
                .map_err(|_| NativeGroundError::Invalid("snow deposition mass"))?,
            history_receipts: Vec::new(),
        };
        let cover = complete_cover_clock(&proposal, completion)
            .map_err(|_| NativeGroundError::Invalid("snow deposition cover"))?;
        let eligible = clock.ordinal == 0
            && input.bare.interval.interval_id != 0
            && live_cover.prior_drainage().get() == 0.0
            && live_cover.site().tile == 1
            && live_cover.site().provider == 2
            && live_cover.site().sigma_topo_m == 25.0
            && resolved::eligible_material(&deposit, fraction)
            && self.validate_june_column(&input.bare, true).is_ok();
        let mut candidate = self.clone();
        let report = candidate.consume(&input.bare)?;
        candidate.consumed_interval_ids.insert(input.event_id);
        candidate.occupied_snow_event = Some(Box::new(NativeGroundOccupiedSnowEvent {
            cover: cover.state.clone(),
            snow: deposit.clone(),
            stage: OccupiedSnowStage::Arrival { eligible },
        }));
        *self = candidate;
        *live_cover = cover.state;
        *snow = Some(deposit);
        *request = None;
        Ok(report)
    }

    /// Installs a sealed dry arrival at the right endpoint of an already
    /// completed Direct candidate clock.  This shares the arrival geometry and
    /// cover transaction with `consume_snow_deposition` but never replays bare
    /// ground duration.
    #[allow(
        clippy::cast_precision_loss,
        reason = "The cover clock is bounded by its exact integer constructor."
    )]
    pub(crate) fn install_snow_deposition_at_completed_clock(
        &mut self,
        live_cover: &mut SnowCoverState,
        snow: &mut Option<NativeGroundDrySnow>,
        event_id: u64,
        source: SnowReceiptIdentity,
        receipt: &PrecipitationCaloricReceipt,
        density_kg_m3: f64,
    ) -> Result<(), NativeGroundError> {
        self.reject_occupied_snow_clock()?;
        let clock = live_cover.next_clock();
        if snow.is_some()
            || live_cover.fraction().get() != 0.0
            || live_cover.history().get() != 0.0
            || event_id == 0
            || source.clock != *clock
            || source.receipt_id.trim().is_empty()
            || self.consumed_interval_ids.contains(&event_id)
            || self.last_end_time_s != Some(clock.exact_end_seconds as f64)
        {
            return Err(NativeGroundError::Invalid("snow deposition lineage"));
        }
        let proposal = begin_cover_clock(
            live_cover,
            SnowCoverStartObservation {
                representation: SnowRepresentation::Absent,
                snow: SnowMassKgM2::new(0.0)
                    .map_err(|_| NativeGroundError::Invalid("snow deposition mass"))?,
                snowfall: SnowMassKgM2::new(receipt.mass().as_kg_m2())
                    .map_err(|_| NativeGroundError::Invalid("snow deposition mass"))?,
                snowfall_id: source.clone(),
            },
            event_id,
        )
        .map_err(|_| NativeGroundError::Invalid("snow deposition cover"))?;
        let deposit = dry_snow_arrival_store(
            event_id,
            &source,
            receipt,
            density_kg_m3,
            clock,
            proposal.f_pre_flux().get(),
        )?;
        let cover = complete_cover_clock(
            &proposal,
            SnowCoverMaterialObservation {
                proposal_id: event_id,
                end_representation: SnowRepresentation::ResolvedIceLiquid,
                end_snow: SnowMassKgM2::new(deposit.receipt().mass().as_kg_m2())
                    .map_err(|_| NativeGroundError::Invalid("snow deposition mass"))?,
                current_drainage: SnowMassKgM2::new(0.0)
                    .map_err(|_| NativeGroundError::Invalid("snow deposition drainage"))?,
                snowfall_id: source,
                snowfall: SnowMassKgM2::new(deposit.receipt().mass().as_kg_m2())
                    .map_err(|_| NativeGroundError::Invalid("snow deposition mass"))?,
                history_receipts: Vec::new(),
            },
        )
        .map_err(|_| NativeGroundError::Invalid("snow deposition cover"))?;
        let mut candidate = self.clone();
        candidate.consumed_interval_ids.insert(event_id);
        candidate.occupied_snow_event = Some(Box::new(NativeGroundOccupiedSnowEvent {
            cover: cover.state.clone(),
            snow: deposit.clone(),
            stage: OccupiedSnowStage::CompletedClockArrival,
        }));
        *self = candidate;
        *live_cover = cover.state;
        *snow = Some(deposit);
        Ok(())
    }

    /// Atomically contacts ordered dry snow strata with native litter at the
    /// beginning of a fresh cover clock.  A surviving snow result is a typed
    /// hold: this entry never advances an unsupported snow-covered interval.
    #[allow(
        clippy::too_many_lines,
        clippy::cast_precision_loss,
        clippy::float_cmp,
        reason = "Clock and donor identity equalities are transactional boundaries."
    )]
    pub fn consume_snow_contact(
        &mut self,
        live_cover: &mut SnowCoverState,
        request: &mut Option<NativeGroundSnowContactRequest>,
    ) -> Result<NativeGroundSnowContactReport, NativeGroundError> {
        self.reject_occupied_snow_clock()?;
        let input = request
            .as_ref()
            .ok_or(NativeGroundError::Invalid("snow contact donor"))?;
        let clock = live_cover.next_clock();
        let expected_provider = format!("provider:{}", clock.provider);
        let expected_area = format!("tile:{}", clock.tile);
        if input.event_id == 0
            || input.source.clock != *clock
            || input.source.receipt_id.is_empty()
            || input.bare.interval.interval_id == input.event_id
            || input.bare.interval.provider_id != expected_provider
            || input.bare.interval.area_id != expected_area
            || input.bare.boundary.provider_id != expected_provider
            || input.bare.boundary.area_id != expected_area
            || input.bare.start_time_s != clock.exact_start_seconds as f64
            || input.bare.duration_s != 1800.0
            || input.bare.forcing.rain_kg_m2_s != 0.0
            || input.bare.forcing.ground_snow_kg_m2 != 0.0
            || input.bare.forcing.terminal_packet
            || input.bare.boundary.pai != 0.0
            || !input.bare.boundary.neutral
            || self.consumed_interval_ids.contains(&input.event_id)
            || self
                .consumed_interval_ids
                .contains(&input.bare.interval.interval_id)
            || clock.exact_start_seconds > (1_u64 << 53)
            || clock.exact_end_seconds > (1_u64 << 53)
            || self
                .last_end_time_s
                .is_some_and(|end| end != clock.exact_start_seconds as f64)
            || (self.last_end_time_s.is_none()
                && (clock.ordinal != 0 || clock.exact_start_seconds != 0))
            || self.binding.as_ref().is_some_and(|binding| {
                binding.provider_id != expected_provider || binding.area_id != expected_area
            })
        {
            return Err(NativeGroundError::Invalid("snow contact lineage"));
        }
        let mut snow = 0.0;
        let mut snow_h = 0.0;
        for layer in &input.layers {
            let m = openwepp_unit_boundary::conversions::snow_water_equivalent_meters_to_area_mass_kg_m2(layer.mass_swe_m);
            let liquid = openwepp_unit_boundary::conversions::snow_water_equivalent_meters_to_area_mass_kg_m2(layer.liquid_water_m);
            let refrozen = openwepp_unit_boundary::conversions::snow_water_equivalent_meters_to_area_mass_kg_m2(layer.refrozen_liquid_m);
            if !valid(m)
                || m <= 1e-9
                || !valid(layer.thickness_m)
                || layer.thickness_m <= 0.0
                || !valid(layer.density_kg_m3)
                || layer.density_kg_m3 <= 0.0
                || layer.density_kg_m3 > 917.0
                || !valid(layer.settle_day_count)
                || layer.settle_day_count < 0.0
                || layer.temperature_c > 0.0
                || !valid(layer.temperature_c)
                || !(250.0..=TF).contains(&(TF + layer.temperature_c))
                || !valid(layer.cold_content_j_m2)
                || liquid != 0.0
                || !valid(refrozen)
                || refrozen < 0.0
                || refrozen > m
                || layer.thickness_m != m / layer.density_kg_m3
                || layer.cold_content_j_m2 < 0.0
                || (layer.cold_content_j_m2 == 0.0) != (layer.temperature_c == 0.0)
                || layer.temperature_c != -layer.cold_content_j_m2 / (m * 2100.0)
            {
                return Err(NativeGroundError::Invalid("snow contact strata"));
            }
            snow += m;
            snow_h -= layer.cold_content_j_m2;
        }
        if !valid(snow) || !valid(snow_h) || snow <= 0.0 || live_cover.fraction().get() <= 0.0 {
            return Err(NativeGroundError::Invalid(
                "snow contact unresolved inventory",
            ));
        }
        let proposal = begin_cover_clock(
            live_cover,
            SnowCoverStartObservation {
                representation: if snow > live_cover.fraction().get() {
                    SnowRepresentation::ResolvedIceLiquid
                } else {
                    SnowRepresentation::UnresolvedIce
                },
                snow: SnowMassKgM2::new(snow)
                    .map_err(|_| NativeGroundError::Invalid("snow contact mass"))?,
                snowfall: SnowMassKgM2::new(0.0)
                    .map_err(|_| NativeGroundError::Invalid("snow contact snowfall"))?,
                snowfall_id: input.source.clone(),
            },
            input.event_id,
        )
        .map_err(|_| NativeGroundError::Invalid("snow contact cover"))?;
        if proposal.f_pre_flux().get() <= 0.0 || snow > proposal.f_pre_flux().get() {
            return Err(NativeGroundError::Invalid(
                "snow contact unresolved inventory",
            ));
        }
        let pre = &self.state.litter;
        let joint_h = pre.enthalpy.as_j_m2() + snow_h;
        if joint_h >= LF * (pre.liquid.as_kg_m2() + snow) {
            self.check_snow_litter_capacity(pre.total_water.as_kg_m2() + snow, joint_h)?;
        }
        let equilibrium = snow_litter_contact_equilibrium(
            snow,
            pre.total_water.as_kg_m2(),
            pre.liquid.as_kg_m2(),
            joint_h,
            &self.parameters,
        )?;
        let SnowContactEquilibrium::Exhausted {
            litter_liquid,
            temperature,
        } = equilibrium
        else {
            return Err(NativeGroundError::Unsupported("snow contact surviving ice"));
        };
        let terminal_enthalpy = energy(LF * snow)?;
        let paired_internal_heat = energy(terminal_enthalpy.as_j_m2() - snow_h)?;
        let ice = pre.total_water.as_kg_m2() + snow - litter_liquid;
        // Preserve the directly summed joint enthalpy. The closure separately
        // reconstructs the terminal credit and the heat spent melting snow.
        let intermediate_litter = self.receive_snow_liquid(
            snow,
            terminal_enthalpy.as_j_m2(),
            -paired_internal_heat.as_j_m2(),
            joint_h,
            (temperature, litter_liquid, ice),
        )?;
        let completion = SnowCoverMaterialObservation {
            proposal_id: input.event_id,
            end_representation: SnowRepresentation::Absent,
            end_snow: SnowMassKgM2::new(0.0)
                .map_err(|_| NativeGroundError::Invalid("snow contact end mass"))?,
            current_drainage: SnowMassKgM2::new(0.0)
                .map_err(|_| NativeGroundError::Invalid("snow contact drainage"))?,
            snowfall_id: input.source.clone(),
            snowfall: SnowMassKgM2::new(0.0)
                .map_err(|_| NativeGroundError::Invalid("snow contact snowfall"))?,
            history_receipts: Vec::new(),
        };
        let cover = complete_cover_clock(&proposal, completion)
            .map_err(|_| NativeGroundError::Invalid("snow contact cover"))?;
        let terminal_mass = mass(snow)?;
        let snow_enthalpy = energy(snow_h)?;

        let remainder =
            self.consume_bare_from_intermediate(intermediate_litter.clone(), &input.bare)?;
        self.commit_snow_cover_event(live_cover, &cover, input.event_id);
        let report = NativeGroundSnowContactReport {
            cover,
            intermediate_litter,
            remainder,
            terminal_mass,
            terminal_enthalpy,
            snow_enthalpy,
            paired_internal_heat,
        };
        *request = None;
        Ok(report)
    }

    /// Atomically admits a localized, liquid-only snow exhaustion and advances
    /// only the fresh snow-free remainder of the sealed cover clock.
    #[allow(
        clippy::too_many_lines,
        clippy::cast_precision_loss,
        clippy::float_cmp,
        reason = "The exact clock and donor equalities are authenticated transaction boundaries."
    )]
    pub fn consume_snow_exhaustion(
        &mut self,
        live_cover: &mut crate::snow_cover::SnowCoverState,
        request: &mut Option<NativeGroundSnowExhaustionRequest>,
    ) -> Result<NativeGroundSnowExhaustionReport, NativeGroundError> {
        self.reject_occupied_snow_clock()?;
        let request_ref = request
            .as_ref()
            .ok_or(NativeGroundError::Invalid("snow exhaustion donor"))?;
        let clock = request_ref.proposal.clock();
        let expected_provider = format!("provider:{}", clock.provider);
        let expected_area = format!("tile:{}", clock.tile);
        let time = request_ref.receipt.time_s;
        if clock.exact_start_seconds > (1_u64 << 53)
            || clock.exact_end_seconds > (1_u64 << 53)
            || request_ref.proposal.f_pre_flux().get() <= 0.0
            || request_ref.proposal.initial_representation() != SnowRepresentation::UnresolvedIce
            || !request_ref.proposal.matches_live_state(live_cover)
            || request_ref.completion.end_representation != SnowRepresentation::Absent
            || request_ref.completion.end_snow.get() != 0.0
            || request_ref.completion.snowfall.get() != 0.0
            || request_ref.completion.current_drainage.get() != 0.0
            || !request_ref.completion.history_receipts.is_empty()
            || request_ref.receipt.event_id == 0
            || request_ref.receipt.event_id != request_ref.proposal.proposal_id()
            || request_ref.receipt.clock != *clock
            || request_ref.receipt.donor_lineage
                != format!(
                    "{}:terminal:{}",
                    request_ref.completion.snowfall_id.receipt_id, request_ref.receipt.event_id
                )
            || !time.is_finite()
            || time <= clock.exact_start_seconds as f64
            || time >= clock.exact_end_seconds as f64
            || request_ref.receipt.mass.as_kg_m2() < 0.0
            || request_ref.receipt.pre_event_sublimation.as_kg_m2() < 0.0
            || request_ref.proposal.initial_snow().get()
                != request_ref.receipt.mass.as_kg_m2()
                    + request_ref.receipt.pre_event_sublimation.as_kg_m2()
            || request_ref.receipt.donor_temperature.as_kelvin() != TF
            || request_ref.receipt.enthalpy.as_j_m2() != LF * request_ref.receipt.mass.as_kg_m2()
            || request_ref.remainder.interval.interval_id == request_ref.receipt.event_id
            || request_ref.remainder.interval.provider_id != expected_provider
            || request_ref.remainder.interval.area_id != expected_area
            || request_ref.remainder.boundary.provider_id != expected_provider
            || request_ref.remainder.boundary.area_id != expected_area
            || request_ref.remainder.start_time_s != time
            || request_ref.remainder.duration_s != clock.exact_end_seconds as f64 - time
            || request_ref.remainder.forcing.rain_kg_m2_s != 0.0
            || request_ref.remainder.forcing.ground_snow_kg_m2 != 0.0
            || request_ref.remainder.forcing.terminal_packet
            || request_ref.remainder.boundary.pai != 0.0
            || !request_ref.remainder.boundary.neutral
            || self.last_end_time_s != Some(time)
            || self
                .binding
                .as_ref()
                .is_none_or(|b| b.provider_id != expected_provider || b.area_id != expected_area)
            || self
                .consumed_interval_ids
                .contains(&request_ref.receipt.event_id)
            || self
                .consumed_interval_ids
                .contains(&request_ref.remainder.interval.interval_id)
        {
            return Err(NativeGroundError::Invalid("snow exhaustion lineage"));
        }
        let cover = complete_cover_clock(&request_ref.proposal, request_ref.completion.clone())
            .map_err(|_| NativeGroundError::Invalid("snow exhaustion cover"))?;
        let pre = &self.state.litter;
        let m = request_ref.receipt.mass.as_kg_m2();
        let material_h = request_ref.receipt.enthalpy.as_j_m2();
        let q = request_ref.q_unallocated.as_j_m2();
        let h = pre.enthalpy.as_j_m2() + material_h + q;
        let total = pre.total_water.as_kg_m2() + m;
        self.check_snow_litter_capacity(total, h)?;
        let phases = litter_inverse(h, total, 0.0, &self.parameters)?;
        let intermediate_litter = self.receive_snow_liquid(m, material_h, q, h, phases)?;
        // The shared bare commit restores the intermediate replacement on any
        // late interval failure without copying the owner's replay history.
        let remainder = self
            .consume_bare_from_intermediate(intermediate_litter.clone(), &request_ref.remainder)?;
        self.commit_snow_cover_event(live_cover, &cover, request_ref.receipt.event_id);
        let report = NativeGroundSnowExhaustionReport {
            cover,
            intermediate_litter,
            remainder,
            terminal_mass: request_ref.receipt.mass,
            terminal_enthalpy: request_ref.receipt.enthalpy,
            q_unallocated: request_ref.q_unallocated,
        };
        *request = None;
        Ok(report)
    }

    /// Constructs a consumer only from a fully valid persistent native column.
    pub fn new(
        parameters: NativeGroundParameters,
        state: NativeGroundState,
    ) -> Result<Self, NativeGroundError> {
        Self::new_with_profile(parameters, state, NativeGroundNumericalProfile::practical())
    }

    /// Constructs a consumer using a profile that can only tighten V1 admission.
    pub fn new_with_profile(
        parameters: NativeGroundParameters,
        state: NativeGroundState,
        profile: NativeGroundNumericalProfile,
    ) -> Result<Self, NativeGroundError> {
        state.validate(&parameters)?;
        profile.validate_tightening()?;
        Ok(Self {
            parameters,
            profile,
            state,
            binding: None,
            last: None,
            last_end_time_s: None,
            consumed_interval_ids: BTreeSet::new(),
            dry_residue_custody_ids: BTreeSet::new(),
            flat_dry_residue_custody_ids: BTreeSet::new(),
            generic_cold_endpoint_ids: BTreeSet::new(),
            generic_cold_cover: None,
            occupied_snow_event: None,
        })
    }

    fn reject_occupied_snow_clock(&self) -> Result<(), NativeGroundError> {
        if self.occupied_snow_event.is_some() {
            return Err(NativeGroundError::Unsupported("occupied snow clock"));
        }
        Ok(())
    }

    #[must_use]
    pub fn state(&self) -> &NativeGroundState {
        &self.state
    }

    pub(crate) fn litter_dry_mass_kg_m2(&self) -> f64 {
        self.parameters.litter_depth_m * self.parameters.litter_dry_density_kg_m3
    }

    /// Crate-local projection of the current, post-thermal soil phase split.
    /// Direct's native hydraulic adapter consumes this exact projection; it
    /// must not infer liquid/ice from endpoint storage or temperature.
    pub(crate) fn soil_phase_snapshot(
        &self,
    ) -> Result<Vec<NativeGroundSoilPhase>, NativeGroundError> {
        project_native_ground_soil_phases(&self.state, &self.parameters)
    }

    /// Immutable native geometry for Direct identity checks.  Hydraulic
    /// residual/FC/UL references remain Direct-owned operands.
    pub(crate) fn soil_parameters(&self) -> &NativeGroundParameters {
        &self.parameters
    }

    /// Serializes the complete versioned persistent owner state.
    pub fn serialize_checkpoint(&self) -> Result<Vec<u8>, NativeGroundError> {
        // GenericCold is the only occupied stage authorized for V2 custody.
        // Preserve the older occupied-clock guard for every other stage;
        // callers depend on that precedence before any codec-scope detail.
        if self
            .occupied_snow_event
            .as_ref()
            .is_some_and(|event| event.stage != OccupiedSnowStage::GenericCold)
        {
            self.reject_occupied_snow_clock()?;
        }
        self.state.validate(&self.parameters)?;
        let generic_cold_cover = self
            .generic_cold_cover
            .as_ref()
            .map(SnowCoverState::checkpoint_v1)
            .transpose()
            .map_err(|_| NativeGroundError::Invalid("generic cold cover checkpoint"))?;
        let occupied_snow_event = self
            .occupied_snow_event
            .as_deref()
            .map(occupied_snow_event_to_dto)
            .transpose()?;
        let dto = NativeGroundCheckpointDto {
            version: if !self.dry_residue_custody_ids.is_empty() {
                3
            } else if generic_cold_cover.is_some() || occupied_snow_event.is_some() {
                2
            } else {
                1
            },
            parameters: parameters_to_dto(&self.parameters),
            profile: NativeGroundProfileDto {
                mass_abs: self.profile.mass_abs,
                energy_abs: self.profile.energy_abs,
                relative: self.profile.relative,
                proposal_cap_s: self.profile.proposal_cap_s,
            },
            state: state_to_dto(&self.state),
            binding: self.binding.as_ref().map(|binding| NativeGroundBindingDto {
                provider_id: binding.provider_id.clone(),
                area_id: binding.area_id.clone(),
            }),
            last: self.last.as_ref().map(|last| NativeGroundIdentityDto {
                interval_id: last.interval_id,
                provider_id: last.provider_id.clone(),
                area_id: last.area_id.clone(),
            }),
            last_end_time_s: self.last_end_time_s,
            consumed_interval_ids: self.consumed_interval_ids.iter().copied().collect(),
            dry_residue_custody_ids: self.dry_residue_custody_ids.iter().cloned().collect(),
            flat_dry_residue_custody_ids: self
                .flat_dry_residue_custody_ids
                .iter()
                .cloned()
                .collect(),
            generic_cold_endpoint_ids: self.generic_cold_endpoint_ids.iter().cloned().collect(),
            generic_cold_cover,
            occupied_snow_event,
        };
        // V1 must retain its historical direct-struct field order because
        // Direct authenticates legacy checkpoint bytes exactly. V2 carries
        // every custody member, including canonical [] and null values.
        if dto.version == 1 {
            return serde_json::to_vec(&NativeGroundCheckpointV1Dto {
                version: dto.version,
                parameters: dto.parameters,
                profile: dto.profile,
                state: dto.state,
                binding: dto.binding,
                last: dto.last,
                last_end_time_s: dto.last_end_time_s,
                consumed_interval_ids: dto.consumed_interval_ids,
            })
            .map_err(|_| NativeGroundError::Invalid("native-ground checkpoint serialize"));
        }
        if dto.version == 2 {
            return serde_json::to_vec(&NativeGroundCheckpointV2Dto {
                version: dto.version,
                parameters: dto.parameters,
                profile: dto.profile,
                state: dto.state,
                binding: dto.binding,
                last: dto.last,
                last_end_time_s: dto.last_end_time_s,
                consumed_interval_ids: dto.consumed_interval_ids,
                generic_cold_endpoint_ids: dto.generic_cold_endpoint_ids,
                generic_cold_cover: dto.generic_cold_cover,
                occupied_snow_event: dto.occupied_snow_event,
            })
            .map_err(|_| NativeGroundError::Invalid("native-ground checkpoint serialize"));
        }
        serde_json::to_vec(&dto)
            .map_err(|_| NativeGroundError::Invalid("native-ground checkpoint serialize"))
    }

    /// Restores a checked versioned checkpoint using caller-owned column parameters.
    #[allow(
        clippy::too_many_lines,
        reason = "the versioned checkpoint gate validates all persistent owners before constructing one consumer"
    )]
    pub fn restore_checkpoint(
        parameters: NativeGroundParameters,
        bytes: &[u8],
    ) -> Result<Self, NativeGroundError> {
        let raw: serde_json::Value = serde_json::from_slice(bytes)
            .map_err(|_| NativeGroundError::Invalid("native-ground checkpoint deserialize"))?;
        let dto: NativeGroundCheckpointDto = serde_json::from_value(raw.clone())
            .map_err(|_| NativeGroundError::Invalid("native-ground checkpoint deserialize"))?;
        if !(1..=NATIVE_GROUND_CHECKPOINT_VERSION).contains(&dto.version) {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint version",
            ));
        }
        if dto.version == 2
            && ![
                "generic_cold_endpoint_ids",
                "generic_cold_cover",
                "occupied_snow_event",
            ]
            .iter()
            .all(|field| raw.get(*field).is_some())
        {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint v2 custody fields",
            ));
        }
        if dto.version <= 2
            && ["dry_residue_custody_ids", "flat_dry_residue_custody_ids"]
                .iter()
                .any(|field| raw.get(*field).is_some())
        {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint dry residue version",
            ));
        }
        if dto.version == 3
            && ![
                "generic_cold_endpoint_ids",
                "generic_cold_cover",
                "occupied_snow_event",
                "dry_residue_custody_ids",
                "flat_dry_residue_custody_ids",
            ]
            .iter()
            .all(|field| raw.get(*field).is_some())
        {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint v3 custody fields",
            ));
        }
        if dto.version == 1
            && [
                "generic_cold_endpoint_ids",
                "generic_cold_cover",
                "occupied_snow_event",
            ]
            .iter()
            .any(|field| raw.get(*field).is_some())
        {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint v1 custody fields",
            ));
        }
        if dto.version == 2
            && dto.generic_cold_endpoint_ids.is_empty()
            && dto.generic_cold_cover.is_none()
            && dto.occupied_snow_event.is_none()
        {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint empty v2 custody",
            ));
        }
        if dto.version == 3 && dto.dry_residue_custody_ids.is_empty() {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint empty v3 dry custody",
            ));
        }
        if dto.parameters != parameters_to_dto(&parameters) {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint parameters",
            ));
        }
        let profile = NativeGroundNumericalProfile {
            mass_abs: dto.profile.mass_abs,
            energy_abs: dto.profile.energy_abs,
            relative: dto.profile.relative,
            proposal_cap_s: dto.profile.proposal_cap_s,
        };
        profile.validate_tightening()?;
        let state = state_from_dto(dto.state)?;
        state.validate(&parameters)?;
        let binding = dto
            .binding
            .map(|binding| {
                if binding.provider_id.is_empty() || binding.area_id.is_empty() {
                    Err(NativeGroundError::Invalid(
                        "native-ground checkpoint binding",
                    ))
                } else {
                    Ok(NativeGroundBinding {
                        provider_id: binding.provider_id,
                        area_id: binding.area_id,
                    })
                }
            })
            .transpose()?;
        let last = dto
            .last
            .map(|last| {
                if last.interval_id == 0 || last.provider_id.is_empty() || last.area_id.is_empty() {
                    Err(NativeGroundError::Invalid(
                        "native-ground checkpoint identity",
                    ))
                } else {
                    Ok(NativeGroundIdentity {
                        interval_id: last.interval_id,
                        provider_id: last.provider_id,
                        area_id: last.area_id,
                    })
                }
            })
            .transpose()?;
        if dto
            .last_end_time_s
            .is_some_and(|time| !time.is_finite() || time < 0.0)
            || last.is_some() != dto.last_end_time_s.is_some()
            || last.as_ref().is_some_and(|identity| {
                binding.as_ref().is_none_or(|b| {
                    b.provider_id != identity.provider_id || b.area_id != identity.area_id
                })
            })
        {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint cursor",
            ));
        }
        let consumed_interval_ids: BTreeSet<u64> =
            dto.consumed_interval_ids.iter().copied().collect();
        if consumed_interval_ids.len() != dto.consumed_interval_ids.len()
            || last
                .as_ref()
                .is_some_and(|identity| !consumed_interval_ids.contains(&identity.interval_id))
        {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint replay lineage",
            ));
        }
        let dry_residue_custody_ids: BTreeSet<String> =
            dto.dry_residue_custody_ids.iter().cloned().collect();
        let flat_dry_residue_custody_ids: BTreeSet<String> =
            dto.flat_dry_residue_custody_ids.iter().cloned().collect();
        if dry_residue_custody_ids.len() != dto.dry_residue_custody_ids.len()
            || dry_residue_custody_ids
                .iter()
                .any(|id| id.trim().is_empty())
        {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint dry residue lineage",
            ));
        }
        if dto.version == 3
            && (flat_dry_residue_custody_ids.is_empty()
                || flat_dry_residue_custody_ids.len() != dto.flat_dry_residue_custody_ids.len()
                || flat_dry_residue_custody_ids
                    .iter()
                    .any(|id| id.trim().is_empty())
                || !flat_dry_residue_custody_ids.is_subset(&dry_residue_custody_ids))
        {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint flat dry residue lineage",
            ));
        }
        let pristine = binding.is_none()
            && last.is_none()
            && dto.last_end_time_s.is_none()
            && consumed_interval_ids.is_empty();
        let bound = binding.is_some()
            && last.is_some()
            && dto.last_end_time_s.is_some()
            && !consumed_interval_ids.is_empty();
        if !(pristine || bound) {
            return Err(NativeGroundError::Invalid("native-ground checkpoint tuple"));
        }
        let generic_cold_endpoint_ids: BTreeSet<String> =
            dto.generic_cold_endpoint_ids.iter().cloned().collect();
        if generic_cold_endpoint_ids.len() != dto.generic_cold_endpoint_ids.len()
            || generic_cold_endpoint_ids
                .iter()
                .any(|id| id.trim().is_empty())
        {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint generic cold lineage",
            ));
        }
        let generic_cold_cover = dto
            .generic_cold_cover
            .map(|cover| SnowCoverState::restore_checkpoint_v1(&cover))
            .transpose()
            .map_err(|_| {
                NativeGroundError::Invalid("native-ground checkpoint generic cold cover")
            })?;
        if (!generic_cold_endpoint_ids.is_empty() || dto.occupied_snow_event.is_some())
            && generic_cold_cover.is_none()
        {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint generic cold owner",
            ));
        }
        let occupied_snow_event = dto
            .occupied_snow_event
            .map(|event| occupied_snow_event_from_dto(&event, generic_cold_cover.as_ref()))
            .transpose()?;
        if let Some(event) = &occupied_snow_event {
            let event_id = format!("event:{}", event.snow.event_id());
            let receipt_id = format!("receipt:{}", event.snow.source().receipt_id);
            if event.snow.event_id()
                != event.snow.source().clock.ordinal.checked_add(1).ok_or(
                    NativeGroundError::Invalid(
                        "native-ground checkpoint occupied endpoint lineage",
                    ),
                )?
                || !generic_cold_endpoint_ids.contains(&event_id)
                || !generic_cold_endpoint_ids.contains(&receipt_id)
            {
                return Err(NativeGroundError::Invalid(
                    "native-ground checkpoint occupied endpoint lineage",
                ));
            }
        }
        if dto.version == 1
            && (!generic_cold_endpoint_ids.is_empty()
                || generic_cold_cover.is_some()
                || occupied_snow_event.is_some())
        {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint version custody",
            ));
        }
        Ok(Self {
            parameters,
            profile,
            state,
            binding,
            last,
            last_end_time_s: dto.last_end_time_s,
            consumed_interval_ids,
            dry_residue_custody_ids,
            flat_dry_residue_custody_ids,
            generic_cold_endpoint_ids,
            generic_cold_cover,
            occupied_snow_event: occupied_snow_event.map(Box::new),
        })
    }

    #[must_use]
    pub fn last_identity(&self) -> Option<&NativeGroundIdentity> {
        self.last.as_ref()
    }

    #[must_use]
    pub fn last_end_time_s(&self) -> Option<f64> {
        self.last_end_time_s
    }

    pub(crate) fn is_first_native_midnight(&self, provider: &str, area: &str) -> bool {
        self.last_identity().is_some_and(|last| {
            last.provider_id == provider && last.area_id == area && last.interval_id == 24
        }) && self.last_end_time_s() == Some(86_400.0)
            && self.consumed_interval_ids.iter().copied().eq(1..=24)
    }

    /// Direct may accept a completed day only when this consumer retains all
    /// prior lineage (including non-hourly material event IDs) and adds exactly
    /// the supplied native hourly request IDs plus its sealed V2 auxiliary
    /// IDs (which are empty for V1).
    pub(crate) fn has_exact_direct_successor_lineage(
        &self,
        prior: Option<&Self>,
        requests: &[NativeGroundRunRequest],
        auxiliary_interval_ids: &[u64],
    ) -> bool {
        let prior_len = prior.map_or(0, |consumer| consumer.consumed_interval_ids.len());
        if self.consumed_interval_ids.len()
            != prior_len + requests.len() + auxiliary_interval_ids.len()
            || prior.is_some_and(|consumer| {
                !consumer
                    .consumed_interval_ids
                    .iter()
                    .all(|id| self.consumed_interval_ids.contains(id))
            })
        {
            return false;
        }
        let mut added = BTreeSet::new();
        requests.iter().all(|request| {
            let id = request.interval.interval_id;
            !prior.is_some_and(|consumer| consumer.consumed_interval_ids.contains(&id))
                && added.insert(id)
                && self.consumed_interval_ids.contains(&id)
        }) && auxiliary_interval_ids.iter().all(|id| {
            !prior.is_some_and(|consumer| consumer.consumed_interval_ids.contains(id))
                && added.insert(*id)
                && self.consumed_interval_ids.contains(id)
        })
    }

    pub fn consume(
        &mut self,
        request: &NativeGroundRunRequest,
    ) -> Result<NativeGroundRunReport, NativeGroundError> {
        let mut reports = self.consume_batch(std::slice::from_ref(request))?;
        reports
            .pop()
            .ok_or(NativeGroundError::Invalid("empty native-ground batch"))
    }

    /// Proposes one source-qualified hourly thermal/rain advance.  The caller
    /// owns the enclosing WB14/hydraulic transaction and commits this returned
    /// owner only with the rest of its day candidate.
    pub(crate) fn propose_direct_hourly(
        &self,
        request: &NativeGroundRunRequest,
        rain: &NativeGroundHourlyRainReceipt,
        source: NativeGroundDirectSourceIdentity,
    ) -> Result<NativeGroundPendingHourly, NativeGroundError> {
        self.reject_occupied_snow_clock()?;
        let mut candidate = self.clone();
        let report = candidate.consume_direct_hourly_in_place(request, rain)?;
        let identity = candidate
            .last
            .clone()
            .ok_or(NativeGroundError::Invalid("pending hourly identity"))?;
        Ok(NativeGroundPendingHourly {
            consumer: candidate,
            report,
            identity,
            request: request.clone(),
            rain: rain.clone(),
            source,
            capability: Arc::new(()),
        })
    }

    fn consume_direct_hourly_in_place(
        &mut self,
        request: &NativeGroundRunRequest,
        rain: &NativeGroundHourlyRainReceipt,
    ) -> Result<NativeGroundRunReport, NativeGroundError> {
        let id = NativeGroundIdentity {
            interval_id: request.interval.interval_id,
            provider_id: request.interval.provider_id.clone(),
            area_id: request.interval.area_id.clone(),
        };
        if !request.start_time_s.is_finite() || request.start_time_s < 0.0 {
            return Err(NativeGroundError::Invalid("interval start time"));
        }
        if self
            .last_end_time_s
            .is_some_and(|end| !strictly_contiguous(request.start_time_s, end))
        {
            return Err(NativeGroundError::Invalid("noncontiguous interval support"));
        }
        if self.consumed_interval_ids.contains(&id.interval_id) {
            return Err(NativeGroundError::Invalid("replayed interval lineage"));
        }
        let requested_binding = NativeGroundBinding {
            provider_id: id.provider_id.clone(),
            area_id: id.area_id.clone(),
        };
        if self
            .binding
            .as_ref()
            .is_some_and(|binding| binding != &requested_binding)
        {
            return Err(NativeGroundError::Invalid(
                "immutable provider/area binding",
            ));
        }
        if request.boundary.provider_id != id.provider_id || request.boundary.area_id != id.area_id
        {
            return Err(NativeGroundError::Invalid("boundary interval lineage"));
        }

        let original_state = self.state.clone();
        let original_binding = self.binding.clone();
        let original_last = self.last.clone();
        let original_end = self.last_end_time_s;
        let mut trace = Vec::new();
        let result = advance_native_ground_with_profile_and_rain(
            &mut self.state,
            &self.parameters,
            &request.boundary,
            &request.forcing,
            &request.interval,
            request.duration_s,
            self.profile,
            Some(rain),
            if request.trace {
                Some(&mut trace)
            } else {
                None
            },
        );
        let receipt = match result {
            Ok(receipt) => receipt,
            Err(error) => {
                self.state = original_state;
                self.binding = original_binding;
                self.last = original_last;
                self.last_end_time_s = original_end;
                return Err(error);
            }
        };
        let end_time_s = request.start_time_s + request.duration_s;
        if !end_time_s.is_finite() {
            self.state = original_state;
            self.binding = original_binding;
            self.last = original_last;
            self.last_end_time_s = original_end;
            return Err(NativeGroundError::Invalid("interval end time"));
        }
        self.binding = Some(requested_binding);
        self.last_end_time_s = Some(end_time_s);
        self.consumed_interval_ids.insert(id.interval_id);
        self.last = Some(id);
        Ok(NativeGroundRunReport {
            receipt,
            poststate: self.state.clone(),
            trace,
        })
    }

    #[allow(clippy::too_many_lines)] // The atomic reconstruction retains every contract operand together.
    pub fn consume_material_event(
        &mut self,
        event: &NativeGroundMaterialEvent,
    ) -> Result<NativeGroundMaterialEventReport, NativeGroundError> {
        self.reject_occupied_snow_clock()?;
        if self.last_end_time_s != Some(event.time_s)
            || event.transfers.is_empty()
            || !event.time_s.is_finite()
            || event.provider_id.is_empty()
            || event.area_id.is_empty()
            || self.consumed_interval_ids.contains(&event.event_id)
            || self
                .binding
                .as_ref()
                .is_none_or(|b| b.provider_id != event.provider_id || b.area_id != event.area_id)
        {
            return Err(NativeGroundError::Invalid("material event lineage"));
        }
        let pre = self.state.clone();
        let n = pre.soil.len();
        let mut dm = vec![0.0; n];
        let mut dh = vec![0.0; n];
        let mut outgoing = vec![0.0; n];
        let mut receipts = Vec::with_capacity(event.transfers.len());
        for transfer in &event.transfers {
            let (donor, receiver, donor_lineage, receiver_lineage, m, h, t) = match transfer {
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
                        return Err(NativeGroundError::Invalid("material ingress"));
                    }
                    validate_material_packet_calorics(
                        mass.as_kg_m2(),
                        enthalpy.as_j_m2(),
                        donor_temperature.as_kelvin(),
                    )?;
                    (
                        None,
                        Some(*receiver_layer),
                        donor_lineage.clone(),
                        format!("soil-layer:{receiver_layer}"),
                        *mass,
                        *enthalpy,
                        *donor_temperature,
                    )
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
                    {
                        return Err(NativeGroundError::Invalid("material internal lineage"));
                    }
                    let t = pre.soil[*donor_layer].temperature;
                    let h = energy(mass.as_kg_m2() * (LF + CW * (t.as_kelvin() - TF)))?;
                    (
                        Some(*donor_layer),
                        Some(*receiver_layer),
                        donor_lineage.clone(),
                        receiver_lineage.clone(),
                        *mass,
                        h,
                        t,
                    )
                }
                NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer,
                    donor_lineage,
                    receiver_lineage,
                    mass,
                } => {
                    if donor_lineage.is_empty() || receiver_lineage.is_empty() || *donor_layer >= n
                    {
                        return Err(NativeGroundError::Invalid("material egress lineage"));
                    }
                    let t = pre.soil[*donor_layer].temperature;
                    let h = energy(mass.as_kg_m2() * (LF + CW * (t.as_kelvin() - TF)))?;
                    (
                        Some(*donor_layer),
                        None,
                        donor_lineage.clone(),
                        receiver_lineage.clone(),
                        *mass,
                        h,
                        t,
                    )
                }
            };
            if !valid(m.as_kg_m2()) || m.as_kg_m2() <= 0.0 {
                return Err(NativeGroundError::Invalid("material mass"));
            }
            if let Some(i) = donor {
                outgoing[i] += m.as_kg_m2();
                dm[i] -= m.as_kg_m2();
                dh[i] -= h.as_j_m2();
            }
            if let Some(i) = receiver {
                dm[i] += m.as_kg_m2();
                dh[i] += h.as_j_m2();
            }
            receipts.push(NativeGroundMaterialTransferReceipt {
                transfer: transfer.clone(),
                donor_layer: donor,
                receiver_layer: receiver,
                donor_lineage,
                receiver_lineage,
                mass: m,
                enthalpy: h,
                donor_temperature: t,
                donor_debit_mass: donor.map(|_| m),
                donor_debit_enthalpy: donor.map(|_| h),
                receiver_credit_mass: receiver.map(|_| m),
                receiver_credit_enthalpy: receiver.map(|_| h),
            });
        }
        let mut post = pre.clone();
        #[allow(clippy::needless_range_loop)] // Layer index is a contract-visible receipt identity.
        #[allow(clippy::needless_range_loop)] // Index identifies the state/receipt layer.
        for i in 0..n {
            let total = pre.soil[i].total_water.as_kg_m2() + dm[i];
            if outgoing[i]
                > soil_phase(
                    pre.soil[i].temperature.as_kelvin(),
                    pre.soil[i].total_water.as_kg_m2(),
                    &self.parameters,
                    i,
                )?
                .0
            {
                return Err(NativeGroundError::Invalid("material donor overdraw"));
            }
            let h = pre.soil[i].enthalpy.as_j_m2() + dh[i];
            let (t, _, _) = soil_inverse(h, total, &self.parameters, i)?;
            let pore_capacity =
                1000.0 * self.parameters.soil_depth_m[i] * self.parameters.soil_porosity[i];
            if total > pore_capacity {
                return Err(NativeGroundError::Invalid("material pore capacity"));
            }
            post.soil[i] = NativeGroundSoilLayer {
                total_water: mass(total)?,
                enthalpy: energy(h)?,
                temperature: soil_temp(t)?,
            };
        }
        post.validate(&self.parameters)?;
        let mut layers = Vec::with_capacity(n);
        let mut closures = Vec::with_capacity(n + receipts.len() + 1);
        #[allow(clippy::needless_range_loop)] // Index is retained as the report's layer identity.
        for i in 0..n {
            let (pre_w, pre_i, _) = soil_phase(
                pre.soil[i].temperature.as_kelvin(),
                pre.soil[i].total_water.as_kg_m2(),
                &self.parameters,
                i,
            )?;
            let (post_w, post_i, _) = soil_phase(
                post.soil[i].temperature.as_kelvin(),
                post.soil[i].total_water.as_kg_m2(),
                &self.parameters,
                i,
            )?;
            let raw_w = pre_w + dm[i];
            let melt = (post_w - raw_w).max(0.0);
            let freeze = (raw_w - post_w).max(0.0);
            let incoming: Vec<&NativeGroundMaterialTransferReceipt> = receipts
                .iter()
                .filter(|r| r.receiver_layer == Some(i))
                .collect();
            let outgoing_receipts: Vec<&NativeGroundMaterialTransferReceipt> = receipts
                .iter()
                .filter(|r| r.donor_layer == Some(i))
                .collect();
            let in_mass: f64 = incoming.iter().map(|r| r.mass.as_kg_m2()).sum();
            let out_mass: f64 = outgoing_receipts.iter().map(|r| r.mass.as_kg_m2()).sum();
            let in_energy: f64 = incoming.iter().map(|r| r.enthalpy.as_j_m2()).sum();
            let out_energy: f64 = outgoing_receipts.iter().map(|r| r.enthalpy.as_j_m2()).sum();
            let mut liquid_operands = vec![pre_w, post_w, melt, freeze];
            liquid_operands.extend(incoming.iter().map(|r| r.mass.as_kg_m2()));
            liquid_operands.extend(outgoing_receipts.iter().map(|r| r.mass.as_kg_m2()));
            let mut total_operands = vec![
                pre.soil[i].total_water.as_kg_m2(),
                post.soil[i].total_water.as_kg_m2(),
            ];
            total_operands.extend(incoming.iter().map(|r| r.mass.as_kg_m2()));
            total_operands.extend(outgoing_receipts.iter().map(|r| r.mass.as_kg_m2()));
            let mut energy_operands = vec![
                pre.soil[i].enthalpy.as_j_m2(),
                post.soil[i].enthalpy.as_j_m2(),
            ];
            energy_operands.extend(incoming.iter().map(|r| r.enthalpy.as_j_m2()));
            energy_operands.extend(outgoing_receipts.iter().map(|r| r.enthalpy.as_j_m2()));
            let layer_closure = material_closure(
                post_w - pre_w - in_mass + out_mass - melt + freeze,
                post_i - pre_i - freeze + melt,
                post.soil[i].total_water.as_kg_m2() - pre.soil[i].total_water.as_kg_m2() - in_mass
                    + out_mass,
                post.soil[i].enthalpy.as_j_m2() - pre.soil[i].enthalpy.as_j_m2() - in_energy
                    + out_energy,
                &liquid_operands,
                &[pre_i, post_i, melt, freeze],
                &total_operands,
                &energy_operands,
            );
            material_require_closure(&layer_closure)?;
            closures.push(layer_closure);
            layers.push(NativeGroundMaterialLayerReport {
                layer: i,
                pre: pre.soil[i].clone(),
                post: post.soil[i].clone(),
                pre_phase: NativeGroundSoilPhase {
                    liquid: mass(pre_w)?,
                    ice: mass(pre_i)?,
                },
                post_phase: NativeGroundSoilPhase {
                    liquid: mass(post_w)?,
                    ice: mass(post_i)?,
                },
                raw_liquid: mass(raw_w)?,
                event_melt: mass(melt)?,
                event_freeze: mass(freeze)?,
            });
        }
        for receipt in &receipts {
            if receipt.donor_layer.is_some() && receipt.receiver_layer.is_some() {
                let (Some(debit_mass), Some(debit_energy), Some(credit_mass), Some(credit_energy)) = (
                    receipt.donor_debit_mass,
                    receipt.donor_debit_enthalpy,
                    receipt.receiver_credit_mass,
                    receipt.receiver_credit_enthalpy,
                ) else {
                    return Err(NativeGroundError::Conservation(
                        "internal material receipt endpoints",
                    ));
                };
                let pair = material_closure(
                    credit_mass.as_kg_m2() - debit_mass.as_kg_m2(),
                    0.0,
                    credit_mass.as_kg_m2() - debit_mass.as_kg_m2(),
                    credit_energy.as_j_m2() - debit_energy.as_j_m2(),
                    &[debit_mass.as_kg_m2(), credit_mass.as_kg_m2()],
                    &[],
                    &[debit_mass.as_kg_m2(), credit_mass.as_kg_m2()],
                    &[debit_energy.as_j_m2(), credit_energy.as_j_m2()],
                );
                material_require_closure(&pair)?;
                closures.push(pair);
            }
        }
        let debit_mass: Vec<f64> = receipts
            .iter()
            .filter_map(|r| r.donor_debit_mass.map(AreaMass::as_kg_m2))
            .collect();
        let credit_mass: Vec<f64> = receipts
            .iter()
            .filter_map(|r| r.receiver_credit_mass.map(AreaMass::as_kg_m2))
            .collect();
        let debit_energy: Vec<f64> = receipts
            .iter()
            .filter_map(|r| r.donor_debit_enthalpy.map(AreaEnergy::as_j_m2))
            .collect();
        let credit_energy: Vec<f64> = receipts
            .iter()
            .filter_map(|r| r.receiver_credit_enthalpy.map(AreaEnergy::as_j_m2))
            .collect();
        let pre_w: f64 = layers.iter().map(|x| x.pre_phase.liquid.as_kg_m2()).sum();
        let post_w: f64 = layers.iter().map(|x| x.post_phase.liquid.as_kg_m2()).sum();
        let pre_i: f64 = layers.iter().map(|x| x.pre_phase.ice.as_kg_m2()).sum();
        let post_i: f64 = layers.iter().map(|x| x.post_phase.ice.as_kg_m2()).sum();
        let melt: f64 = layers.iter().map(|x| x.event_melt.as_kg_m2()).sum();
        let freeze: f64 = layers.iter().map(|x| x.event_freeze.as_kg_m2()).sum();
        let mut liquid_operands = vec![pre_w, post_w, melt, freeze];
        liquid_operands.extend(debit_mass.iter().copied());
        liquid_operands.extend(credit_mass.iter().copied());
        let mut total_operands: Vec<f64> =
            pre.soil.iter().map(|x| x.total_water.as_kg_m2()).collect();
        total_operands.extend(post.soil.iter().map(|x| x.total_water.as_kg_m2()));
        total_operands.extend(debit_mass.iter().copied());
        total_operands.extend(credit_mass.iter().copied());
        let mut energy_operands: Vec<f64> = pre.soil.iter().map(|x| x.enthalpy.as_j_m2()).collect();
        energy_operands.extend(post.soil.iter().map(|x| x.enthalpy.as_j_m2()));
        energy_operands.extend(debit_energy.iter().copied());
        energy_operands.extend(credit_energy.iter().copied());
        let whole = material_closure(
            post_w - pre_w - credit_mass.iter().sum::<f64>() + debit_mass.iter().sum::<f64>()
                - melt
                + freeze,
            post_i - pre_i - freeze + melt,
            post.soil
                .iter()
                .map(|x| x.total_water.as_kg_m2())
                .sum::<f64>()
                - pre
                    .soil
                    .iter()
                    .map(|x| x.total_water.as_kg_m2())
                    .sum::<f64>()
                - credit_mass.iter().sum::<f64>()
                + debit_mass.iter().sum::<f64>(),
            post.soil.iter().map(|x| x.enthalpy.as_j_m2()).sum::<f64>()
                - pre.soil.iter().map(|x| x.enthalpy.as_j_m2()).sum::<f64>()
                - credit_energy.iter().sum::<f64>()
                + debit_energy.iter().sum::<f64>(),
            &liquid_operands,
            &[pre_i, post_i, melt, freeze],
            &total_operands,
            &energy_operands,
        );
        material_require_closure(&whole)?;
        closures.push(whole);
        self.state = post.clone();
        self.consumed_interval_ids.insert(event.event_id);
        Ok(NativeGroundMaterialEventReport {
            event: event.clone(),
            prestate: pre,
            poststate: post,
            transfers: receipts,
            layers,
            closures,
        })
    }

    /// Applies a source-owned physical dry-residue loss without changing the
    /// litter's liquid or ice mass.  The exported sensible energy is signed:
    /// `Q = L * c_ld * (T - Tf)`, so warm loss exports positive energy and
    /// cold loss exports negative energy.  All state/parameter mutation is
    /// prepared on local copies and committed only after caloric inversion
    /// and full-state validation succeed.
    #[allow(
        clippy::too_many_lines,
        reason = "Validate mass, caloric state, and geometry before atomic installation."
    )]
    pub(crate) fn consume_dry_residue_event(
        &mut self,
        event: &NativeGroundDryResidueEvent,
    ) -> Result<NativeGroundDryResidueEventReport, NativeGroundError> {
        if !(self.last_end_time_s == Some(event.time_s)
            || (self.last_end_time_s.is_none() && event.time_s == 0.0))
            || !event.time_s.is_finite()
            || event.custody_id.trim().is_empty()
            || self.dry_residue_custody_ids.contains(&event.custody_id)
            || event.provider_id.is_empty()
            || event.area_id.is_empty()
            || event.source_date.is_empty()
            || event.residue_id == 0
            || event.support_id.is_empty()
            || event.receiver_lineage.is_empty()
            || event.root_receiver_id.is_empty()
            || event.root_receiver_lineage.is_empty()
            || event.buried_receiver_id.is_empty()
            || event.buried_receiver_lineage.is_empty()
            || event.root_receiver_id == event.buried_receiver_id
            || event.root_receiver_id == event.custody_id
            || event.buried_receiver_id == event.custody_id
            || self
                .dry_residue_custody_ids
                .contains(&event.root_receiver_id)
            || self
                .dry_residue_custody_ids
                .contains(&event.buried_receiver_id)
            || !event.physical_loss_kg_m2.is_finite()
            || event.physical_loss_kg_m2 < 0.0
            || !event.root_physical_loss_kg_m2.is_finite()
            || event.root_physical_loss_kg_m2 < 0.0
            || !event.buried_physical_loss_kg_m2.is_finite()
            || event.buried_physical_loss_kg_m2 < 0.0
            || !event.source_dry_mass_before_kg_m2.is_finite()
            || !event.source_dry_mass_after_kg_m2.is_finite()
            || self.binding.as_ref().is_none_or(|binding| {
                binding.provider_id != event.provider_id || binding.area_id != event.area_id
            })
        {
            return Err(NativeGroundError::Invalid("dry residue event lineage"));
        }
        self.reject_occupied_snow_clock()?;
        let (parameters, report) =
            calculate_dry_residue_event(&self.state, &self.parameters, event)?;
        self.parameters = parameters;
        self.state = report.poststate.clone();
        self.dry_residue_custody_ids
            .insert(event.custody_id.clone());
        self.flat_dry_residue_custody_ids
            .insert(event.custody_id.clone());
        self.dry_residue_custody_ids
            .insert(event.root_receiver_id.clone());
        self.dry_residue_custody_ids
            .insert(event.buried_receiver_id.clone());
        Ok(report)
    }

    /// Atomically consumes a contiguous interval batch.
    ///
    /// On failure the persistent column, provider/area binding, replay history,
    /// time cursor, and returned reports are all discarded.  Replay tracking is a
    /// `BTreeSet`, so admission is logarithmic in retained interval count and does
    /// not clone historical records per interval.
    pub fn consume_batch(
        &mut self,
        requests: &[NativeGroundRunRequest],
    ) -> Result<Vec<NativeGroundRunReport>, NativeGroundError> {
        if requests.is_empty() {
            return Ok(Vec::new());
        }
        self.reject_occupied_snow_clock()?;
        let original_state = self.state.clone();
        let original_binding = self.binding.clone();
        let original_last = self.last.clone();
        let original_end = self.last_end_time_s;
        let mut inserted_ids = Vec::with_capacity(requests.len());
        let mut reports = Vec::with_capacity(requests.len());
        for request in requests {
            match self.consume_staged(request, &mut inserted_ids) {
                Ok(report) => reports.push(report),
                Err(error) => {
                    self.state = original_state;
                    self.binding = original_binding;
                    self.last = original_last;
                    self.last_end_time_s = original_end;
                    for id in inserted_ids {
                        self.consumed_interval_ids.remove(&id);
                    }
                    return Err(error);
                }
            }
        }
        Ok(reports)
    }

    fn consume_staged(
        &mut self,
        request: &NativeGroundRunRequest,
        inserted_ids: &mut Vec<u64>,
    ) -> Result<NativeGroundRunReport, NativeGroundError> {
        let id = NativeGroundIdentity {
            interval_id: request.interval.interval_id,
            provider_id: request.interval.provider_id.clone(),
            area_id: request.interval.area_id.clone(),
        };
        if !request.start_time_s.is_finite() || request.start_time_s < 0.0 {
            return Err(NativeGroundError::Invalid("interval start time"));
        }
        if self
            .last_end_time_s
            .is_some_and(|end| !strictly_contiguous(request.start_time_s, end))
        {
            return Err(NativeGroundError::Invalid("noncontiguous interval support"));
        }
        if self.consumed_interval_ids.contains(&id.interval_id) {
            return Err(NativeGroundError::Invalid("replayed interval lineage"));
        }
        let requested_binding = NativeGroundBinding {
            provider_id: id.provider_id.clone(),
            area_id: id.area_id.clone(),
        };
        if self
            .binding
            .as_ref()
            .is_some_and(|binding| binding != &requested_binding)
        {
            return Err(NativeGroundError::Invalid(
                "immutable provider/area binding",
            ));
        }
        if request.boundary.provider_id != id.provider_id || request.boundary.area_id != id.area_id
        {
            return Err(NativeGroundError::Invalid("boundary interval lineage"));
        }
        let mut trace = Vec::new();
        let receipt = advance_native_ground_with_profile(
            &mut self.state,
            &self.parameters,
            &request.boundary,
            &request.forcing,
            &request.interval,
            request.duration_s,
            self.profile,
            if request.trace {
                Some(&mut trace)
            } else {
                None
            },
        )?;
        let end_time_s = request.start_time_s + request.duration_s;
        if !end_time_s.is_finite() {
            return Err(NativeGroundError::Invalid("interval end time"));
        }
        self.binding = Some(requested_binding);
        self.last_end_time_s = Some(end_time_s);
        self.consumed_interval_ids.insert(id.interval_id);
        inserted_ids.push(id.interval_id);
        self.last = Some(id);
        Ok(NativeGroundRunReport {
            receipt,
            poststate: self.state.clone(),
            trace,
        })
    }
}

/// Engine-owned V1/V2 optical asset identities for restart authentication.
#[must_use]
pub(crate) const fn generic_cold_optical_asset_identities() -> (
    &'static str,
    &'static str,
    u64,
    &'static str,
    &'static str,
    u64,
) {
    resolved::embedded_asset_identities()
}

#[allow(clippy::too_many_arguments)] // One closure report has four independent conservation families.
fn material_closure(
    liquid_mass_residual: f64,
    ice_mass_residual: f64,
    total_mass_residual: f64,
    energy_residual: f64,
    liquid_operands: &[f64],
    ice_operands: &[f64],
    total_operands: &[f64],
    energy_operands: &[f64],
) -> NativeGroundMaterialClosure {
    let tolerance = |absolute: f64, operands: &[f64]| {
        absolute + 1e-8 * operands.iter().map(|x| x.abs()).sum::<f64>()
    };
    NativeGroundMaterialClosure {
        liquid_mass_residual,
        ice_mass_residual,
        total_mass_residual,
        energy_residual,
        liquid_mass_tolerance: tolerance(1e-9, liquid_operands),
        ice_mass_tolerance: tolerance(1e-9, ice_operands),
        total_mass_tolerance: tolerance(1e-9, total_operands),
        energy_tolerance: tolerance(1e-6, energy_operands),
    }
}

fn material_require_closure(
    closure: &NativeGroundMaterialClosure,
) -> Result<(), NativeGroundError> {
    let values = [
        closure.liquid_mass_residual,
        closure.ice_mass_residual,
        closure.total_mass_residual,
        closure.energy_residual,
        closure.liquid_mass_tolerance,
        closure.ice_mass_tolerance,
        closure.total_mass_tolerance,
        closure.energy_tolerance,
    ];
    if values.iter().any(|value| !value.is_finite())
        || closure.liquid_mass_residual.abs() > closure.liquid_mass_tolerance
        || closure.ice_mass_residual.abs() > closure.ice_mass_tolerance
        || closure.total_mass_residual.abs() > closure.total_mass_tolerance
        || closure.energy_residual.abs() > closure.energy_tolerance
    {
        return Err(NativeGroundError::Conservation("material event closure"));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundLitter {
    /// Canonical persistent litter water mass. Projection caches below never own mass.
    pub total_water: AreaMass,
    /// Exact capacity classification for the canonical mass coordinate.
    pub capacity_state: NativeGroundCapacityState,
    pub liquid: AreaMass,
    pub ice: AreaMass,
    pub enthalpy: AreaEnergy,
    pub temperature: TemperatureKelvin,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeGroundCapacityState {
    Free,
    CapacityActive,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundSoilLayer {
    pub total_water: AreaMass,
    pub enthalpy: AreaEnergy,
    pub temperature: TemperatureKelvin,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundState {
    pub litter: NativeGroundLitter,
    pub soil: Vec<NativeGroundSoilLayer>,
}

const NATIVE_GROUND_CHECKPOINT_VERSION: u32 = 3;

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeGroundCheckpointDto {
    version: u32,
    parameters: NativeGroundParametersDto,
    profile: NativeGroundProfileDto,
    state: NativeGroundStateDto,
    binding: Option<NativeGroundBindingDto>,
    last: Option<NativeGroundIdentityDto>,
    last_end_time_s: Option<f64>,
    consumed_interval_ids: Vec<u64>,
    #[serde(default)]
    dry_residue_custody_ids: Vec<String>,
    #[serde(default)]
    flat_dry_residue_custody_ids: Vec<String>,
    #[serde(default)]
    generic_cold_endpoint_ids: Vec<String>,
    #[serde(default)]
    generic_cold_cover: Option<SnowCoverCheckpointV1>,
    #[serde(default)]
    occupied_snow_event: Option<NativeGroundOccupiedSnowEventDto>,
}

/// Frozen pre-V2 wire layout. Its field order is part of Direct's legacy
/// byte authentication and must not be routed through `serde_json::Value`.
#[derive(serde::Serialize)]
struct NativeGroundCheckpointV1Dto {
    version: u32,
    parameters: NativeGroundParametersDto,
    profile: NativeGroundProfileDto,
    state: NativeGroundStateDto,
    binding: Option<NativeGroundBindingDto>,
    last: Option<NativeGroundIdentityDto>,
    last_end_time_s: Option<f64>,
    consumed_interval_ids: Vec<u64>,
}

/// Frozen V2 layout: V3 dry-residue custody must not perturb authenticated
/// V2 bytes when that owner is absent.
#[derive(serde::Serialize)]
struct NativeGroundCheckpointV2Dto {
    version: u32,
    parameters: NativeGroundParametersDto,
    profile: NativeGroundProfileDto,
    state: NativeGroundStateDto,
    binding: Option<NativeGroundBindingDto>,
    last: Option<NativeGroundIdentityDto>,
    last_end_time_s: Option<f64>,
    consumed_interval_ids: Vec<u64>,
    generic_cold_endpoint_ids: Vec<String>,
    generic_cold_cover: Option<SnowCoverCheckpointV1>,
    occupied_snow_event: Option<NativeGroundOccupiedSnowEventDto>,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeGroundOccupiedSnowEventDto {
    cover: SnowCoverCheckpointV1,
    event_id: u64,
    source_clock: SnowCoverClockIdentityDto,
    receipt_id: String,
    receipt: ExternalDryReceiptCheckpointV1,
    layer: DirectSnowLayerState,
    upper_mass_kg_m2: f64,
    upper_enthalpy_j_m2: f64,
    lower_mass_kg_m2: Option<f64>,
    lower_enthalpy_j_m2: Option<f64>,
    stage: String,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SnowCoverClockIdentityDto {
    tile: u64,
    provider: u64,
    ordinal: u64,
    exact_start_seconds: u64,
    exact_end_seconds: u64,
}

fn clock_to_dto(clock: &SnowCoverClockIdentity) -> SnowCoverClockIdentityDto {
    SnowCoverClockIdentityDto {
        tile: clock.tile,
        provider: clock.provider,
        ordinal: clock.ordinal,
        exact_start_seconds: clock.exact_start_seconds,
        exact_end_seconds: clock.exact_end_seconds,
    }
}

fn clock_from_dto(dto: SnowCoverClockIdentityDto) -> SnowCoverClockIdentity {
    SnowCoverClockIdentity {
        tile: dto.tile,
        provider: dto.provider,
        ordinal: dto.ordinal,
        exact_start_seconds: dto.exact_start_seconds,
        exact_end_seconds: dto.exact_end_seconds,
    }
}

fn occupied_snow_event_to_dto(
    event: &NativeGroundOccupiedSnowEvent,
) -> Result<NativeGroundOccupiedSnowEventDto, NativeGroundError> {
    if event.stage != OccupiedSnowStage::GenericCold {
        return Err(NativeGroundError::Unsupported(
            "occupied snow checkpoint scope",
        ));
    }
    Ok(NativeGroundOccupiedSnowEventDto {
        cover: event
            .cover
            .checkpoint_v1()
            .map_err(|_| NativeGroundError::Invalid("occupied snow cover checkpoint"))?,
        event_id: event.snow.event_id(),
        source_clock: clock_to_dto(&event.snow.source().clock),
        receipt_id: event.snow.source().receipt_id.clone(),
        receipt: event
            .snow
            .receipt()
            .external_dry_checkpoint_v1()
            .map_err(|_| NativeGroundError::Invalid("occupied snow receipt checkpoint"))?,
        layer: event.snow.layer(),
        upper_mass_kg_m2: event.snow.upper_mass().as_kg_m2(),
        upper_enthalpy_j_m2: event.snow.upper_enthalpy().as_j_m2(),
        lower_mass_kg_m2: event.snow.lower_mass().map(AreaMass::as_kg_m2),
        lower_enthalpy_j_m2: event.snow.lower_enthalpy().map(AreaEnergy::as_j_m2),
        stage: "generic_cold".into(),
    })
}

fn occupied_snow_event_from_dto(
    dto: &NativeGroundOccupiedSnowEventDto,
    generic_cover: Option<&SnowCoverState>,
) -> Result<NativeGroundOccupiedSnowEvent, NativeGroundError> {
    if dto.stage != "generic_cold" || dto.event_id == 0 || dto.receipt_id.trim().is_empty() {
        return Err(NativeGroundError::Invalid(
            "occupied snow checkpoint custody",
        ));
    }
    let cover = SnowCoverState::restore_checkpoint_v1(&dto.cover)
        .map_err(|_| NativeGroundError::Invalid("occupied snow checkpoint cover"))?;
    if generic_cover != Some(&cover) {
        return Err(NativeGroundError::Invalid(
            "occupied snow checkpoint cover lineage",
        ));
    }
    let source = SnowReceiptIdentity {
        clock: clock_from_dto(dto.source_clock),
        receipt_id: dto.receipt_id.clone(),
    };
    if source.clock.tile != cover.next_clock().tile
        || source.clock.provider != cover.next_clock().provider
        || source.clock.ordinal.checked_add(1) != Some(cover.next_clock().ordinal)
        || source.clock.exact_end_seconds != cover.next_clock().exact_start_seconds
        || source
            .clock
            .exact_end_seconds
            .checked_sub(source.clock.exact_start_seconds)
            != Some(1800)
    {
        return Err(NativeGroundError::Invalid("occupied snow checkpoint clock"));
    }
    let receipt =
        PrecipitationCaloricReceipt::restore_external_dry_checkpoint_v1(dto.receipt.clone())
            .map_err(|_| NativeGroundError::Invalid("occupied snow checkpoint receipt"))?;
    if receipt.vapor_pressure_provenance().source_identity() != source.receipt_id {
        return Err(NativeGroundError::Invalid(
            "occupied snow checkpoint receipt lineage",
        ));
    }
    let snow = evolved_generic_cold_snow_from_checkpoint(dto, source, receipt)?;
    Ok(NativeGroundOccupiedSnowEvent {
        cover,
        snow,
        stage: OccupiedSnowStage::GenericCold,
    })
}

fn evolved_generic_cold_snow_from_checkpoint(
    dto: &NativeGroundOccupiedSnowEventDto,
    source: SnowReceiptIdentity,
    receipt: PrecipitationCaloricReceipt,
) -> Result<NativeGroundDrySnow, NativeGroundError> {
    if dto.lower_mass_kg_m2.is_some()
        || dto.lower_enthalpy_j_m2.is_some()
        || !dto.upper_mass_kg_m2.is_finite()
        || dto.upper_mass_kg_m2 <= 0.0
        || !dto.upper_enthalpy_j_m2.is_finite()
        || dto.upper_enthalpy_j_m2 > 0.0
    {
        return Err(NativeGroundError::Invalid(
            "occupied snow checkpoint material",
        ));
    }
    let age = dto.layer.settle_day_count;
    if !age.is_finite() || age < 0.0 {
        return Err(NativeGroundError::Invalid(
            "occupied snow checkpoint material",
        ));
    }
    let canonical = DirectSnowLayerState::new(
        dto.upper_mass_kg_m2 / 1000.0,
        dto.upper_mass_kg_m2 / 100.0,
        100.0,
        age,
    )
    .with_stage3_thermal_liquid_state(
        dto.upper_enthalpy_j_m2 / (2100.0 * dto.upper_mass_kg_m2),
        0.0,
        -dto.upper_enthalpy_j_m2,
        0.0,
    );
    let temperature_k = TF + canonical.temperature_c;
    if !(265.0..=TF).contains(&temperature_k) || dto.layer != canonical {
        return Err(NativeGroundError::Invalid(
            "occupied snow checkpoint material",
        ));
    }
    Ok(NativeGroundDrySnow {
        event_id: dto.event_id,
        source,
        receipt,
        layer: canonical,
        upper_mass: mass(dto.upper_mass_kg_m2)?,
        upper_enthalpy: energy(dto.upper_enthalpy_j_m2)?,
        lower_mass: None,
        lower_enthalpy: None,
    })
}
#[derive(serde::Serialize, serde::Deserialize, PartialEq)]
pub(crate) struct NativeGroundParametersDto {
    pub(crate) litter_depth_m: f64,
    pub(crate) litter_dry_density_kg_m3: f64,
    pub(crate) litter_specific_heat_j_kg_k: f64,
    pub(crate) soil_depth_m: Vec<f64>,
    pub(crate) soil_porosity: Vec<f64>,
    pub(crate) soil_solid_heat_capacity_j_m3_k: Vec<f64>,
    pub(crate) soil_suction_m: Vec<f64>,
    pub(crate) soil_b: Vec<f64>,
    pub(crate) soil_solid_k_w_m_k: Vec<f64>,
    pub(crate) soil_dry_k_w_m_k: Vec<f64>,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct NativeGroundProfileDto {
    mass_abs: f64,
    energy_abs: f64,
    relative: f64,
    proposal_cap_s: f64,
}
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct NativeGroundStateDto {
    litter: NativeGroundLitterDto,
    soil: Vec<NativeGroundSoilDto>,
}
/// Private V3 material-report custody.  This does not alter native-ground's
/// public checkpoint layouts; Direct owns the enclosing restart grammar.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NativeGroundDryResidueEventReportV3Dto {
    pub event: NativeGroundDryResidueEventV3Dto,
    pub source_flat_mass_after_kg_m2: f64,
    pub dry_mass_before_kg_m2: f64,
    pub dry_mass_after_kg_m2: f64,
    pub projection_residual_kg_m2: f64,
    pub mass_residual_kg_m2: f64,
    pub energy_residual_j_m2: f64,
    pub flat_receiver: NativeGroundMassOnlyMaterialReceiverV3Dto,
    pub root_receiver: NativeGroundMassOnlyMaterialReceiverV3Dto,
    pub buried_receiver: NativeGroundMassOnlyMaterialReceiverV3Dto,
    pub depth_before_m: f64,
    pub depth_after_m: f64,
    pub external_energy_j_m2: f64,
    pub donor_temperature_k: f64,
    pub donor_specific_heat_j_kg_k: f64,
    pub dry_density_kg_m3: f64,
    pub dry_heat_capacity_before_j_m2_k: f64,
    pub dry_heat_capacity_after_j_m2_k: f64,
    pub prestate: NativeGroundStateDto,
    pub poststate: NativeGroundStateDto,
}
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NativeGroundDryResidueEventV3Dto {
    pub custody_id: String,
    pub provider_id: String,
    pub area_id: String,
    pub time_s: f64,
    pub source_date: String,
    pub residue_id: u32,
    pub support_id: String,
    pub source_dry_mass_before_kg_m2: f64,
    pub source_dry_mass_after_kg_m2: f64,
    pub physical_loss_kg_m2: f64,
    pub receiver_lineage: String,
    pub root_receiver_id: String,
    pub root_receiver_lineage: String,
    pub root_physical_loss_kg_m2: f64,
    pub buried_receiver_id: String,
    pub buried_receiver_lineage: String,
    pub buried_physical_loss_kg_m2: f64,
}
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NativeGroundMassOnlyMaterialReceiverV3Dto {
    pub receiver_id: String,
    pub receiver_lineage: String,
    pub mass_kg_m2: f64,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct NativeGroundLitterDto {
    total_water: f64,
    capacity_state: String,
    liquid: f64,
    ice: f64,
    enthalpy: f64,
    temperature: f64,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct NativeGroundSoilDto {
    total_water: f64,
    enthalpy: f64,
    temperature: f64,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct NativeGroundBindingDto {
    provider_id: String,
    area_id: String,
}
#[allow(clippy::struct_field_names)]
#[derive(serde::Serialize, serde::Deserialize)]
struct NativeGroundIdentityDto {
    interval_id: u64,
    provider_id: String,
    area_id: String,
}

/// Raw caloric seed inputs projected through the canonical litter and soil inversions.
///
/// This is intentionally a seed-only helper for callers and harnesses.  It does not
/// advance the column or provide a second constitutive implementation.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundSeed {
    pub litter_enthalpy: AreaEnergy,
    pub litter_raw_liquid: AreaMass,
    pub litter_raw_ice: AreaMass,
    pub soil_total_water: Vec<AreaMass>,
    pub soil_enthalpy: Vec<AreaEnergy>,
}

/// Mass-and-temperature seed inputs for externally specified initial columns.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundMassTemperatureSeed {
    pub litter_total_water: AreaMass,
    pub litter_temperature: TemperatureKelvin,
    /// Required only at exactly `Tf`; otherwise phase is selected by temperature.
    pub litter_liquid_fraction_at_freezing: Option<f64>,
    pub soil_total_water: Vec<AreaMass>,
    pub soil_temperature: Vec<TemperatureKelvin>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundSoilPhase {
    pub liquid: AreaMass,
    pub ice: AreaMass,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundParameters {
    pub litter_depth_m: f64,
    pub litter_dry_density_kg_m3: f64,
    pub litter_specific_heat_j_kg_k: f64,
    pub soil_depth_m: Vec<f64>,
    pub soil_porosity: Vec<f64>,
    pub soil_solid_heat_capacity_j_m3_k: Vec<f64>,
    pub soil_suction_m: Vec<f64>,
    pub soil_b: Vec<f64>,
    pub soil_solid_k_w_m_k: Vec<f64>,
    pub soil_dry_k_w_m_k: Vec<f64>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundBoundary {
    pub provider_id: String,
    pub area_id: String,
    pub pai: f64,
    pub canopy_provider_id: Option<String>,
    pub pressure_pa: f64,
    pub wind_m_s: f64,
    pub reference_height_m: f64,
    pub displacement_m: f64,
    pub momentum_roughness_m: f64,
    pub ground_roughness_m: f64,
    pub vis_albedo: f64,
    pub nir_albedo: f64,
    pub emissivity: f64,
    pub neutral: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundForcing {
    pub boundary_temperature: TemperatureKelvin,
    pub specific_humidity_kg_kg: f64,
    pub sw_direct_vis_w_m2: f64,
    pub sw_diffuse_vis_w_m2: f64,
    pub sw_direct_nir_w_m2: f64,
    pub sw_diffuse_nir_w_m2: f64,
    pub lw_down_w_m2: f64,
    pub rain_kg_m2_s: f64,
    pub ground_snow_kg_m2: f64,
    pub terminal_packet: bool,
}

/// Source-qualified rain receipt used only by the v9 Direct hourly transaction.
/// It is deliberately separate from `NativeGroundForcing`: the historical public
/// advance API remains rain-free unless a real Direct receiver owns this packet.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundHourlyRainReceipt {
    pub mass: AreaMass,
    pub enthalpy: AreaEnergy,
    pub temperature: TemperatureKelvin,
    pub receiver_lineage: String,
}

impl NativeGroundHourlyRainReceipt {
    /// Validates the sole hourly liquid-caloric receipt model at an intake boundary.
    pub fn validate_for_duration(&self, duration_s: f64) -> Result<(), NativeGroundError> {
        if duration_s != NATIVE_HOURLY_SUPPORT_S
            || !valid(self.mass.as_kg_m2())
            || !valid(self.enthalpy.as_j_m2())
            || self.mass.as_kg_m2() < 0.0
            || self.receiver_lineage.is_empty()
            || !(250.0..=320.0).contains(&self.temperature.as_kelvin())
        {
            return Err(NativeGroundError::Invalid("hourly rain receipt"));
        }
        if self.mass.as_kg_m2() == 0.0 && self.enthalpy.as_j_m2() != 0.0 {
            return Err(NativeGroundError::Invalid("hourly rain caloric receipt"));
        }
        validate_rain_receipt_calorics(
            self.mass.as_kg_m2(),
            self.enthalpy.as_j_m2(),
            self.temperature.as_kelvin(),
        )?;
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeGroundInterval {
    pub interval_id: u64,
    pub provider_id: String,
    pub area_id: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NativeGroundLedger {
    pub liquid_in: f64,
    pub liquid_out: f64,
    /// Source-qualified rain, distinct from atmospheric-vapor exchange.
    pub rain_mass_in: f64,
    pub ice_in: f64,
    pub ice_out: f64,
    pub melt: f64,
    pub freeze: f64,
    pub vapor_energy_in: f64,
    pub vapor_energy_out: f64,
    pub liquid_energy_in: f64,
    pub liquid_energy_out: f64,
    /// Supplied rain enthalpy, distinct from atmospheric-vapor exchange.
    pub rain_energy_in: f64,
    pub ice_energy_in: f64,
    pub ice_energy_out: f64,
    /// Accepted native litter drain only; it is never a vapor exchange.
    pub drain_mass_out: f64,
    /// Caloric debit integrated at each accepted drain stage's pre-stage state.
    pub drain_energy_out: f64,
    /// Sealed snow-to-litter internal transfer.  This is neither rain nor
    /// atmospheric vapor and remains paired with the snow phase receipt.
    pub inward_snow_drain_mass: f64,
    pub inward_snow_drain_energy: f64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeGroundEnergyOwnership {
    SeparateLitter,
    JointSurface,
    CompositeSurfaceEpochs,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundReceipt {
    pub energy_ownership: NativeGroundEnergyOwnership,
    /// Signed contact energy from litter to separately owned snow (J m^-2).
    pub snow_contact_out: f64,
    pub q_sw: f64,
    pub q_lw: f64,
    pub sensible: f64,
    pub top_conduction: f64,
    pub internal_conduction: Vec<f64>,
    /// Positive owner debit and negative receiver credit are retained separately.
    pub top_litter_debit: f64,
    pub top_soil_credit: f64,
    pub internal_owner_debits: Vec<f64>,
    pub internal_receiver_credits: Vec<f64>,
    pub soil_melt: Vec<f64>,
    pub soil_freeze: Vec<f64>,
    pub ledger: NativeGroundLedger,
    /// Accepted numerical contacts, retained even when detailed tracing is off.
    pub capacity_contacts: Vec<NativeGroundCapacityContact>,
    pub accepted_steps: usize,
    /// AND-reduced certificate over accepted fine thermal Euler pieces only.
    pub warm_zero_ice_witness: bool,
}

/// The three V6-only public facts for the admitted bare thermal regime.  The
/// remainder of the physical operands stay borrowed from the existing,
/// complete receipt; this is deliberately not a second receipt grammar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NativeGroundV6BareReceiptExtra {
    pub energy_ownership: NativeGroundEnergyOwnership,
    pub inward_snow_drain_mass_kg_m2: f64,
    pub inward_snow_drain_energy_j_m2: f64,
}

/// Borrowed physical operands consumed by canonical thermal closure.  This
/// intentionally excludes operational contacts and accepted-step diagnostics.
#[derive(Debug, Clone, Copy)]
pub struct NativeGroundPhysicalOperandView<'a> {
    pub energy_ownership: NativeGroundEnergyOwnership,
    pub snow_contact_out: f64,
    pub q_sw: f64,
    pub q_lw: f64,
    pub sensible: f64,
    pub top_litter_debit: f64,
    pub top_soil_credit: f64,
    pub internal_owner_debits: &'a [f64],
    pub internal_receiver_credits: &'a [f64],
    pub soil_melt: &'a [f64],
    pub soil_freeze: &'a [f64],
    pub ledger: &'a NativeGroundLedger,
}

impl<'a> From<&'a NativeGroundReceipt> for NativeGroundPhysicalOperandView<'a> {
    fn from(r: &'a NativeGroundReceipt) -> Self {
        Self {
            energy_ownership: r.energy_ownership,
            snow_contact_out: r.snow_contact_out,
            q_sw: r.q_sw,
            q_lw: r.q_lw,
            sensible: r.sensible,
            top_litter_debit: r.top_litter_debit,
            top_soil_credit: r.top_soil_credit,
            internal_owner_debits: &r.internal_owner_debits,
            internal_receiver_credits: &r.internal_receiver_credits,
            soil_melt: &r.soil_melt,
            soil_freeze: &r.soil_freeze,
            ledger: &r.ledger,
        }
    }
}

/// Invoke canonical bare closure from either actual receipt or public physical
/// operands. No solver is run and no operational receipt is fabricated.
pub fn validate_v6_bare_physical_closure(
    pre: &NativeGroundState,
    post: &NativeGroundState,
    parameters: &NativeGroundParameters,
    view: NativeGroundPhysicalOperandView<'_>,
) -> Result<(), NativeGroundError> {
    project_native_ground_soil_phases(pre, parameters)?;
    project_native_ground_soil_phases(post, parameters)?;
    if view.snow_contact_out != 0.0 {
        return Err(NativeGroundError::Invalid("snow contact on bare receipt"));
    }
    thermal_closure_view(pre, post, parameters, view)
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundStepTrace {
    /// Offset from the caller's requested interval start, in seconds.
    pub start_time_s: f64,
    pub dt_s: f64,
    pub event_keys: Vec<NativeGroundEventKey>,
    /// Absolute event offset from the caller's requested interval start.
    pub event_time_s: Option<f64>,
    /// A certified capacity contact without a physical event identity.
    pub capacity_contact: Option<NativeGroundCapacityContact>,
    pub pre: NativeGroundState,
    pub post: NativeGroundState,
    pub receipt: NativeGroundReceipt,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundCapacityContact {
    /// Request-relative endpoint time of the accepted contacting piece.
    pub time_s: f64,
    /// Root bracket bounds measured from the contacting piece's prestate.
    pub bracket_lower_s: f64,
    pub bracket_upper_s: f64,
    pub residual_kg_m2: f64,
    pub certificate_kg_m2: f64,
    pub capacity_kg_m2: f64,
    pub initial_mass_kg_m2: f64,
    pub rate_kg_m2_s: f64,
    pub support_s: f64,
}

fn valid(x: f64) -> bool {
    x.is_finite()
}

fn validate_caloric_receipt(
    mass_kg_m2: f64,
    enthalpy_j_m2: f64,
    temperature_k: f64,
    error: &'static str,
) -> Result<(), NativeGroundError> {
    let expected = mass_kg_m2 * (LF + CW * (temperature_k - TF));
    let residual = (enthalpy_j_m2 - expected).abs();
    let scale = enthalpy_j_m2.abs() + expected.abs();
    let bound = 1e-6 + 1e-8 * scale;
    if !expected.is_finite()
        || !residual.is_finite()
        || !scale.is_finite()
        || !bound.is_finite()
        || residual > bound
    {
        return Err(NativeGroundError::Invalid(error));
    }
    Ok(())
}

fn validate_material_packet_calorics(
    mass_kg_m2: f64,
    enthalpy_j_m2: f64,
    temperature_k: f64,
) -> Result<(), NativeGroundError> {
    validate_caloric_receipt(
        mass_kg_m2,
        enthalpy_j_m2,
        temperature_k,
        "material packet enthalpy",
    )
}

fn validate_rain_receipt_calorics(
    mass_kg_m2: f64,
    enthalpy_j_m2: f64,
    temperature_k: f64,
) -> Result<(), NativeGroundError> {
    validate_caloric_receipt(
        mass_kg_m2,
        enthalpy_j_m2,
        temperature_k,
        "hourly rain caloric receipt",
    )
}
#[allow(clippy::float_cmp)] // Exact zero is the binary64 outward-rounding endpoint.
fn next_up_nonnegative(value: f64) -> f64 {
    if value == 0.0 {
        f64::from_bits(1)
    } else if value.is_finite() && value > 0.0 {
        f64::from_bits(value.to_bits() + 1)
    } else {
        value
    }
}
#[allow(clippy::float_cmp)] // Exact zero is the binary64 outward-rounding endpoint.
fn next_down_nonnegative(value: f64) -> f64 {
    if value == 0.0 {
        0.0
    } else if value.is_finite() && value > 0.0 {
        f64::from_bits(value.to_bits() - 1)
    } else {
        value
    }
}
/// SC-NATIVEGROUND-001 v10's fixed outward association for a root residual.
/// `eta` retains the caller's mass/energy/time unit; nonfinite support is
/// rejected by the caller as numerical support rather than normalized.
fn event_root_certificate(scale: f64, rate: f64, eta_value: f64, eta_time: f64) -> f64 {
    let u = 2_f64.powi(-53);
    let gamma8 = next_up_nonnegative(8.0 * u / (1.0 - 8.0 * u));
    let first = next_up_nonnegative(gamma8 * scale);
    let second = next_up_nonnegative(8.0 * eta_value);
    let rate8 = next_up_nonnegative(8.0 * rate.abs());
    let third = next_up_nonnegative(rate8 * eta_time);
    next_up_nonnegative(next_up_nonnegative(first + second) + third)
}
fn cache_certificate_bound(mass_value: f64) -> f64 {
    // SC-NATIVEGROUND-001 v10: gamma_4 and each sum/product are rounded outward.
    let unit_roundoff = 2_f64.powi(-53);
    let gamma_4 = next_up_nonnegative((4.0 * unit_roundoff) / (1.0 - 4.0 * unit_roundoff));
    next_up_nonnegative(
        next_up_nonnegative(gamma_4 * mass_value.abs())
            + next_up_nonnegative(4.0 * f64::from_bits(1)),
    )
}
fn at_thermal_lower(x: f64) -> bool {
    x.to_bits() == 250.0_f64.to_bits()
}
fn at_thermal_upper(x: f64) -> bool {
    x.to_bits() == 320.0_f64.to_bits()
}
fn mass(x: f64) -> Result<AreaMass, NativeGroundError> {
    AreaMass::try_new(x).map_err(|_| NativeGroundError::Invalid("native_ground mass"))
}
fn energy(x: f64) -> Result<AreaEnergy, NativeGroundError> {
    AreaEnergy::try_new(x).map_err(|_| NativeGroundError::Invalid("native_ground energy"))
}
fn temp(x: f64) -> Result<TemperatureKelvin, NativeGroundError> {
    if !(250.0..=320.0).contains(&x) {
        return Err(NativeGroundError::Numerical(
            "native ground temperature domain",
        ));
    }
    TemperatureKelvin::try_new(x)
        .map_err(|_| NativeGroundError::Invalid("native_ground temperature"))
}
fn soil_temp(x: f64) -> Result<TemperatureKelvin, NativeGroundError> {
    if !(250.0..=320.0).contains(&x) {
        return Err(NativeGroundError::Numerical("soil inversion temperature"));
    }
    temp(x)
}
pub(crate) fn state_to_dto(state: &NativeGroundState) -> NativeGroundStateDto {
    NativeGroundStateDto {
        litter: NativeGroundLitterDto {
            total_water: state.litter.total_water.as_kg_m2(),
            capacity_state: match state.litter.capacity_state {
                NativeGroundCapacityState::Free => "free",
                NativeGroundCapacityState::CapacityActive => "capacity_active",
            }
            .to_owned(),
            liquid: state.litter.liquid.as_kg_m2(),
            ice: state.litter.ice.as_kg_m2(),
            enthalpy: state.litter.enthalpy.as_j_m2(),
            temperature: state.litter.temperature.as_kelvin(),
        },
        soil: state
            .soil
            .iter()
            .map(|layer| NativeGroundSoilDto {
                total_water: layer.total_water.as_kg_m2(),
                enthalpy: layer.enthalpy.as_j_m2(),
                temperature: layer.temperature.as_kelvin(),
            })
            .collect(),
    }
}
pub(crate) fn parameters_to_dto(parameters: &NativeGroundParameters) -> NativeGroundParametersDto {
    NativeGroundParametersDto {
        litter_depth_m: parameters.litter_depth_m,
        litter_dry_density_kg_m3: parameters.litter_dry_density_kg_m3,
        litter_specific_heat_j_kg_k: parameters.litter_specific_heat_j_kg_k,
        soil_depth_m: parameters.soil_depth_m.clone(),
        soil_porosity: parameters.soil_porosity.clone(),
        soil_solid_heat_capacity_j_m3_k: parameters.soil_solid_heat_capacity_j_m3_k.clone(),
        soil_suction_m: parameters.soil_suction_m.clone(),
        soil_b: parameters.soil_b.clone(),
        soil_solid_k_w_m_k: parameters.soil_solid_k_w_m_k.clone(),
        soil_dry_k_w_m_k: parameters.soil_dry_k_w_m_k.clone(),
    }
}
pub(crate) fn parameters_from_dto(
    dto: NativeGroundParametersDto,
) -> Result<NativeGroundParameters, NativeGroundError> {
    let parameters = NativeGroundParameters {
        litter_depth_m: dto.litter_depth_m,
        litter_dry_density_kg_m3: dto.litter_dry_density_kg_m3,
        litter_specific_heat_j_kg_k: dto.litter_specific_heat_j_kg_k,
        soil_depth_m: dto.soil_depth_m,
        soil_porosity: dto.soil_porosity,
        soil_solid_heat_capacity_j_m3_k: dto.soil_solid_heat_capacity_j_m3_k,
        soil_suction_m: dto.soil_suction_m,
        soil_b: dto.soil_b,
        soil_solid_k_w_m_k: dto.soil_solid_k_w_m_k,
        soil_dry_k_w_m_k: dto.soil_dry_k_w_m_k,
    };
    parameters.validate(parameters.soil_depth_m.len())?;
    Ok(parameters)
}
pub(crate) fn dry_residue_report_to_v3_dto(
    report: &NativeGroundDryResidueEventReport,
) -> NativeGroundDryResidueEventReportV3Dto {
    let event = &report.event;
    let receiver =
        |value: &NativeGroundMassOnlyMaterialReceiver| NativeGroundMassOnlyMaterialReceiverV3Dto {
            receiver_id: value.receiver_id.clone(),
            receiver_lineage: value.receiver_lineage.clone(),
            mass_kg_m2: value.mass_kg_m2,
        };
    NativeGroundDryResidueEventReportV3Dto {
        event: NativeGroundDryResidueEventV3Dto {
            custody_id: event.custody_id.clone(),
            provider_id: event.provider_id.clone(),
            area_id: event.area_id.clone(),
            time_s: event.time_s,
            source_date: event.source_date.clone(),
            residue_id: event.residue_id,
            support_id: event.support_id.clone(),
            source_dry_mass_before_kg_m2: event.source_dry_mass_before_kg_m2,
            source_dry_mass_after_kg_m2: event.source_dry_mass_after_kg_m2,
            physical_loss_kg_m2: event.physical_loss_kg_m2,
            receiver_lineage: event.receiver_lineage.clone(),
            root_receiver_id: event.root_receiver_id.clone(),
            root_receiver_lineage: event.root_receiver_lineage.clone(),
            root_physical_loss_kg_m2: event.root_physical_loss_kg_m2,
            buried_receiver_id: event.buried_receiver_id.clone(),
            buried_receiver_lineage: event.buried_receiver_lineage.clone(),
            buried_physical_loss_kg_m2: event.buried_physical_loss_kg_m2,
        },
        source_flat_mass_after_kg_m2: report.source_flat_mass_after_kg_m2,
        dry_mass_before_kg_m2: report.dry_mass_before_kg_m2,
        dry_mass_after_kg_m2: report.dry_mass_after_kg_m2,
        projection_residual_kg_m2: report.projection_residual_kg_m2,
        mass_residual_kg_m2: report.mass_residual_kg_m2,
        energy_residual_j_m2: report.energy_residual_j_m2,
        flat_receiver: receiver(&report.flat_receiver),
        root_receiver: receiver(&report.root_receiver),
        buried_receiver: receiver(&report.buried_receiver),
        depth_before_m: report.depth_before_m,
        depth_after_m: report.depth_after_m,
        external_energy_j_m2: report.external_energy_j_m2,
        donor_temperature_k: report.donor_temperature_k,
        donor_specific_heat_j_kg_k: report.donor_specific_heat_j_kg_k,
        dry_density_kg_m3: report.dry_density_kg_m3,
        dry_heat_capacity_before_j_m2_k: report.dry_heat_capacity_before_j_m2_k,
        dry_heat_capacity_after_j_m2_k: report.dry_heat_capacity_after_j_m2_k,
        prestate: state_to_dto(&report.prestate),
        poststate: state_to_dto(&report.poststate),
    }
}
pub(crate) fn dry_residue_report_from_v3_dto(
    dto: NativeGroundDryResidueEventReportV3Dto,
) -> Result<NativeGroundDryResidueEventReport, NativeGroundError> {
    let finite = [
        dto.source_flat_mass_after_kg_m2,
        dto.dry_mass_before_kg_m2,
        dto.dry_mass_after_kg_m2,
        dto.projection_residual_kg_m2,
        dto.mass_residual_kg_m2,
        dto.energy_residual_j_m2,
        dto.depth_before_m,
        dto.depth_after_m,
        dto.external_energy_j_m2,
        dto.donor_temperature_k,
        dto.donor_specific_heat_j_kg_k,
        dto.dry_density_kg_m3,
        dto.dry_heat_capacity_before_j_m2_k,
        dto.dry_heat_capacity_after_j_m2_k,
    ];
    if finite.iter().any(|value| !value.is_finite())
        || dto.event.custody_id.is_empty()
        || dto.event.provider_id.is_empty()
        || dto.event.area_id.is_empty()
        || dto.event.source_date.is_empty()
        || dto.event.support_id.is_empty()
    {
        return Err(NativeGroundError::Invalid(
            "native-ground material checkpoint",
        ));
    }
    let receiver =
        |value: NativeGroundMassOnlyMaterialReceiverV3Dto| NativeGroundMassOnlyMaterialReceiver {
            receiver_id: value.receiver_id,
            receiver_lineage: value.receiver_lineage,
            mass_kg_m2: value.mass_kg_m2,
        };
    let event = dto.event;
    Ok(NativeGroundDryResidueEventReport {
        event: NativeGroundDryResidueEvent {
            custody_id: event.custody_id,
            provider_id: event.provider_id,
            area_id: event.area_id,
            time_s: event.time_s,
            source_date: event.source_date,
            residue_id: event.residue_id,
            support_id: event.support_id,
            source_dry_mass_before_kg_m2: event.source_dry_mass_before_kg_m2,
            source_dry_mass_after_kg_m2: event.source_dry_mass_after_kg_m2,
            physical_loss_kg_m2: event.physical_loss_kg_m2,
            receiver_lineage: event.receiver_lineage,
            root_receiver_id: event.root_receiver_id,
            root_receiver_lineage: event.root_receiver_lineage,
            root_physical_loss_kg_m2: event.root_physical_loss_kg_m2,
            buried_receiver_id: event.buried_receiver_id,
            buried_receiver_lineage: event.buried_receiver_lineage,
            buried_physical_loss_kg_m2: event.buried_physical_loss_kg_m2,
        },
        source_flat_mass_after_kg_m2: dto.source_flat_mass_after_kg_m2,
        dry_mass_before_kg_m2: dto.dry_mass_before_kg_m2,
        dry_mass_after_kg_m2: dto.dry_mass_after_kg_m2,
        projection_residual_kg_m2: dto.projection_residual_kg_m2,
        mass_residual_kg_m2: dto.mass_residual_kg_m2,
        energy_residual_j_m2: dto.energy_residual_j_m2,
        flat_receiver: receiver(dto.flat_receiver),
        root_receiver: receiver(dto.root_receiver),
        buried_receiver: receiver(dto.buried_receiver),
        depth_before_m: dto.depth_before_m,
        depth_after_m: dto.depth_after_m,
        external_energy_j_m2: dto.external_energy_j_m2,
        donor_temperature_k: dto.donor_temperature_k,
        donor_specific_heat_j_kg_k: dto.donor_specific_heat_j_kg_k,
        dry_density_kg_m3: dto.dry_density_kg_m3,
        dry_heat_capacity_before_j_m2_k: dto.dry_heat_capacity_before_j_m2_k,
        dry_heat_capacity_after_j_m2_k: dto.dry_heat_capacity_after_j_m2_k,
        prestate: state_from_dto(dto.prestate)?,
        poststate: state_from_dto(dto.poststate)?,
    })
}
pub(crate) fn state_from_dto(
    dto: NativeGroundStateDto,
) -> Result<NativeGroundState, NativeGroundError> {
    if !(250.0..=320.0).contains(&dto.litter.temperature)
        || dto
            .soil
            .iter()
            .any(|layer| !(250.0..=320.0).contains(&layer.temperature))
    {
        return Err(NativeGroundError::Invalid(
            "native-ground checkpoint temperature",
        ));
    }
    let capacity_state = match dto.litter.capacity_state.as_str() {
        "free" => NativeGroundCapacityState::Free,
        "capacity_active" => NativeGroundCapacityState::CapacityActive,
        _ => {
            return Err(NativeGroundError::Invalid(
                "native-ground checkpoint capacity state",
            ));
        }
    };
    Ok(NativeGroundState {
        litter: NativeGroundLitter {
            total_water: mass(dto.litter.total_water)?,
            capacity_state,
            liquid: mass(dto.litter.liquid)?,
            ice: mass(dto.litter.ice)?,
            enthalpy: energy(dto.litter.enthalpy)?,
            temperature: temp(dto.litter.temperature)?,
        },
        soil: dto
            .soil
            .into_iter()
            .map(|layer| {
                Ok(NativeGroundSoilLayer {
                    total_water: mass(layer.total_water)?,
                    enthalpy: energy(layer.enthalpy)?,
                    temperature: temp(layer.temperature)?,
                })
            })
            .collect::<Result<Vec<_>, NativeGroundError>>()?,
    })
}

impl NativeGroundParameters {
    fn validate(&self, count: usize) -> Result<(), NativeGroundError> {
        let ns = [
            &self.soil_depth_m,
            &self.soil_porosity,
            &self.soil_solid_heat_capacity_j_m3_k,
            &self.soil_suction_m,
            &self.soil_b,
            &self.soil_solid_k_w_m_k,
            &self.soil_dry_k_w_m_k,
        ];
        if count == 0
            || ns.iter().any(|x| x.len() != count)
            || !valid(self.litter_depth_m)
            || self.litter_depth_m <= 0.0
            || !valid(self.litter_dry_density_kg_m3)
            || self.litter_dry_density_kg_m3 <= 0.0
            || !valid(self.litter_specific_heat_j_kg_k)
            || self.litter_specific_heat_j_kg_k <= 0.0
        {
            return Err(NativeGroundError::Invalid("parameter dimensions"));
        }
        for i in 0..count {
            if !(valid(self.soil_depth_m[i])
                && self.soil_depth_m[i] > 0.0
                && valid(self.soil_porosity[i])
                && 0.0 < self.soil_porosity[i]
                && self.soil_porosity[i] < 1.0
                && valid(self.soil_solid_heat_capacity_j_m3_k[i])
                && self.soil_solid_heat_capacity_j_m3_k[i] > 0.0
                && valid(self.soil_suction_m[i])
                && self.soil_suction_m[i] > 0.0
                && valid(self.soil_b[i])
                && self.soil_b[i] > 0.0
                && valid(self.soil_solid_k_w_m_k[i])
                && self.soil_solid_k_w_m_k[i] > 0.0
                && valid(self.soil_dry_k_w_m_k[i])
                && self.soil_dry_k_w_m_k[i] > 0.0)
            {
                return Err(NativeGroundError::Invalid("soil parameter domain"));
            }
        }
        Ok(())
    }
}

fn murphy_koop_liquid_es(t: f64) -> f64 {
    (54.842_763 - 6763.22 / t - 4.210 * t.ln()
        + 0.000_367 * t
        + (0.0415 * (t - 218.8)).tanh() * (53.878 - 1331.22 / t - 9.44523 * t.ln() + 0.014_025 * t))
        .exp()
}

fn qsat(t: f64, p: f64, ice: bool) -> Result<f64, NativeGroundError> {
    let ln = if ice {
        9.550_426 - 5723.265 / t + 3.53068 * t.ln() - 0.007_283_32 * t
    } else {
        return qsat_from_es(murphy_koop_liquid_es(t), p);
    };
    let e = ln.exp();
    qsat_from_es(e, p)
}

fn qsat_from_es(e: f64, p: f64) -> Result<f64, NativeGroundError> {
    if !valid(e) || p <= e {
        return Err(NativeGroundError::Invalid("Murphy--Koop pressure"));
    }
    Ok(0.622 * e / (p - 0.378 * e))
}
fn conductance(b: &NativeGroundBoundary) -> Result<f64, NativeGroundError> {
    if !b.neutral
        || b.wind_m_s <= 0.0
        || b.reference_height_m <= b.displacement_m
        || b.momentum_roughness_m <= 0.0
        || b.ground_roughness_m <= 0.0
    {
        return Err(NativeGroundError::Unsupported(
            "non-neutral or calm boundary",
        ));
    }
    if b.pai > 0.0 && b.canopy_provider_id.as_deref().is_none_or(str::is_empty) {
        return Err(NativeGroundError::Unsupported(
            "missing external canopy provenance",
        ));
    }
    let ustar = 0.4 * b.wind_m_s
        / ((b.reference_height_m - b.displacement_m) / b.momentum_roughness_m).ln();
    if !valid(ustar) {
        return Err(NativeGroundError::Numerical(
            "neutral conductance arithmetic",
        ));
    }
    if ustar <= 0.0 {
        return Err(NativeGroundError::Numerical(
            "neutral conductance arithmetic",
        ));
    }
    let bare = (0.4 / 0.13) * (b.ground_roughness_m * ustar / 1.5e-5).powf(-0.45);
    let ground = ((-b.pai).exp() * bare + (1.0 - (-b.pai).exp()) * 0.004) * ustar;
    if !bare.is_finite() || !ground.is_finite() {
        return Err(NativeGroundError::Numerical(
            "neutral conductance arithmetic",
        ));
    }
    if bare <= 0.0 || ground <= 0.0 {
        return Err(NativeGroundError::Numerical(
            "neutral conductance arithmetic",
        ));
    }
    Ok(ground)
}
fn soil_phase(
    t: f64,
    total: f64,
    p: &NativeGroundParameters,
    i: usize,
) -> Result<(f64, f64, f64), NativeGroundError> {
    let dry = p.soil_depth_m[i] * (1.0 - p.soil_porosity[i]) * p.soil_solid_heat_capacity_j_m3_k[i];
    if total == 0.0 {
        return Ok((0.0, 0.0, dry * (t - TF)));
    }
    if t >= TF {
        return Ok((total, 0.0, dry * (t - TF) + total * (LF + CW * (t - TF))));
    }
    let x = LF * (TF - t) / (9.80616 * t * p.soil_suction_m[i]);
    if !valid(x) || x <= 0.0 {
        return Err(NativeGroundError::Numerical("soil freezing curve"));
    }
    let log_water = (1000.0 * p.soil_depth_m[i] * p.soil_porosity[i]).ln() - x.ln() / p.soil_b[i];
    let water = if log_water >= total.ln() {
        total
    } else {
        log_water.exp()
    };
    Ok((
        water,
        total - water,
        dry * (t - TF) + (total - water) * CI * (t - TF) + water * (LF + CW * (t - TF)),
    ))
}
fn soil_inverse(
    h: f64,
    total: f64,
    p: &NativeGroundParameters,
    i: usize,
) -> Result<(f64, f64, f64), NativeGroundError> {
    let dry = p.soil_depth_m[i] * (1.0 - p.soil_porosity[i]) * p.soil_solid_heat_capacity_j_m3_k[i];
    if total == 0.0 {
        let t = TF + h / dry;
        soil_temp(t)?;
        return Ok((t, 0.0, 0.0));
    }
    let warm = TF + (h - LF * total) / (dry + CW * total);
    if warm >= TF {
        soil_temp(warm)?;
        return Ok((warm, total, 0.0));
    }
    let mut lo = 250.0;
    let mut hi = TF;
    for _ in 0..96 {
        let mid = f64::midpoint(lo, hi);
        let (w, ice, hm) = soil_phase(mid, total, p, i)?;
        let dt = mid - TF;
        let residual_scale =
            (dry * dt).abs() + (ice * CI * dt).abs() + (w * (LF + CW * dt)).abs() + h.abs();
        let residual_ok = (hm - h).abs() <= (1e-6_f64).max(1e-12 * residual_scale);
        if hi - lo <= 1e-10 && residual_ok {
            return Ok((mid, w, ice));
        }
        if hm < h {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Err(NativeGroundError::Numerical("soil inversion"))
}

fn litter_enthalpy_bounds(
    mass: f64,
    p: &NativeGroundParameters,
) -> Result<(f64, f64), NativeGroundError> {
    let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
    let lower = (cd + CI * mass) * (250.0 - TF);
    let upper = cd * (320.0 - TF) + mass * (LF + CW * (320.0 - TF));
    if !mass.is_finite() || !lower.is_finite() || !upper.is_finite() {
        return Err(NativeGroundError::Numerical(
            "litter thermal bound arithmetic",
        ));
    }
    Ok((lower, upper))
}

fn soil_enthalpy_bounds(
    total: f64,
    p: &NativeGroundParameters,
    i: usize,
) -> Result<(f64, f64), NativeGroundError> {
    let (_, _, lower) = soil_phase(250.0, total, p, i)?;
    let (_, _, upper) = soil_phase(320.0, total, p, i)?;
    if !lower.is_finite() || !upper.is_finite() {
        return Err(NativeGroundError::Numerical(
            "soil thermal bound arithmetic",
        ));
    }
    Ok((lower, upper))
}
fn litter_inverse(
    h: f64,
    wraw: f64,
    iraw: f64,
    p: &NativeGroundParameters,
) -> Result<(f64, f64, f64), NativeGroundError> {
    let m = wraw + iraw;
    let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
    let result = if m == 0.0 {
        (TF + h / cd, 0.0, 0.0)
    } else if h < 0.0 {
        (TF + h / (cd + CI * m), 0.0, m)
    } else if h <= LF * m {
        (TF, h / LF, m - h / LF)
    } else {
        (TF + (h - LF * m) / (cd + CW * m), m, 0.0)
    };
    if !(250.0..=320.0).contains(&result.0) || !result.1.is_finite() || !result.2.is_finite() {
        return Err(NativeGroundError::Numerical("litter inversion domain"));
    }
    Ok(result)
}
fn k_soil(
    t: f64,
    w: f64,
    ice: f64,
    p: &NativeGroundParameters,
    i: usize,
) -> Result<f64, NativeGroundError> {
    let tw = w / (1000.0 * p.soil_depth_m[i]);
    let ti = ice / (917.0 * p.soil_depth_m[i]);
    let sr = (tw + ti) / p.soil_porosity[i];
    if !(0.0..=1.0).contains(&sr) {
        return Err(NativeGroundError::Invalid("soil saturation"));
    }
    if sr <= 1e-7 {
        return Ok(p.soil_dry_k_w_m_k[i]);
    }
    let fw = if tw + ti == 0.0 { 0.0 } else { tw / (tw + ti) };
    let ks = p.soil_solid_k_w_m_k[i].powf(1.0 - p.soil_porosity[i])
        * 0.57f64.powf(p.soil_porosity[i] * fw)
        * 2.29f64.powf(p.soil_porosity[i] * (1.0 - fw));
    let ke = if t < TF {
        sr
    } else {
        (1.0 + sr.log10()).max(0.0)
    };
    let conductivity = p.soil_dry_k_w_m_k[i] + ke * (ks - p.soil_dry_k_w_m_k[i]);
    if !fw.is_finite()
        || !ks.is_finite()
        || ks <= 0.0
        || !ke.is_finite()
        || ke < 0.0
        || !conductivity.is_finite()
        || conductivity <= 0.0
    {
        return Err(NativeGroundError::Numerical("soil conductivity"));
    }
    Ok(conductivity)
}
fn cfl_limit(s: &NativeGroundState, p: &NativeGroundParameters) -> Result<f64, NativeGroundError> {
    let mut k = Vec::with_capacity(s.soil.len());
    for (i, x) in s.soil.iter().enumerate() {
        let (w, ice, _) = soil_phase(x.temperature.as_kelvin(), x.total_water.as_kg_m2(), p, i)?;
        k.push(k_soil(x.temperature.as_kelvin(), w, ice, p, i)?);
    }
    let kl = 0.1 + 0.03 * s.litter.liquid.as_kg_m2() / (1000.0 * p.litter_depth_m);
    let mut incident = vec![0.0; s.soil.len() + 1];
    let top = 1.0 / (p.litter_depth_m / kl + p.soil_depth_m[0] / k[0]);
    incident[0] += top;
    incident[1] += top;
    for i in 0..s.soil.len() - 1 {
        let face =
            1.0 / (p.soil_depth_m[i] / (2.0 * k[i]) + p.soil_depth_m[i + 1] / (2.0 * k[i + 1]));
        incident[i + 1] += face;
        incident[i + 2] += face;
    }
    let lc = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
    let mut out = 0.5 * lc / incident[0];
    for i in 0..s.soil.len() {
        let c =
            p.soil_depth_m[i] * (1.0 - p.soil_porosity[i]) * p.soil_solid_heat_capacity_j_m3_k[i];
        out = out.min(0.5 * c / incident[i + 1]);
    }
    if !valid(out) || out <= 0.0 {
        Err(NativeGroundError::Numerical("conductive CFL"))
    } else {
        Ok(out)
    }
}

// Checked physical rates shared by root selection and its Euler update.
struct StageRates {
    lt: f64,
    w: f64,
    ice: f64,
    m: f64,
    cap: f64,
    qsw: f64,
    qlw: f64,
    sensible: f64,
    el: f64,
    ei: f64,
    rain_mass_rate: f64,
    rain_energy_rate: f64,
    hv_l: f64,
    hv_i: f64,
    a: f64,
    b_total: f64,
    drain_rate: f64,
    drain_energy_rate: f64,
    hdot: f64,
    faces: Vec<f64>,
    sw: Vec<f64>,
}

#[allow(clippy::too_many_lines)] // One physical rate evaluation shared by event selection and integration.
fn stage_rates(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
) -> Result<StageRates, TrialFailure> {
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
    let m = s.litter.total_water.as_kg_m2();
    let cap = 1000.0 * 0.12 * p.litter_depth_m;
    if m > cap {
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
    let den = m;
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
    let rain_mass_rate = rain.map_or(0.0, |receipt| {
        receipt.mass.as_kg_m2() / NATIVE_HOURLY_SUPPORT_S
    });
    let rain_energy_rate = rain.map_or(0.0, |receipt| {
        receipt.enthalpy.as_j_m2() / NATIVE_HOURLY_SUPPORT_S
    });
    let mut sw = Vec::with_capacity(s.soil.len());
    let mut si = Vec::with_capacity(s.soil.len());
    let mut sk = Vec::with_capacity(s.soil.len());
    for (i, x) in s.soil.iter().enumerate() {
        let (ww, ii, _) = soil_phase(x.temperature.as_kelvin(), x.total_water.as_kg_m2(), p, i)?;
        sw.push(ww);
        si.push(ii);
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
    let a = rain_mass_rate - (el + ei);
    let b_total = qsw + qlw - sensible - faces[0] - el * hv_l - ei * hv_i + rain_energy_rate;
    let nonmaterial = qsw + qlw - sensible - faces[0];
    #[allow(clippy::float_cmp)]
    // Capacity event construction represents B exactly; no tolerance/clamp is allowed.
    let at_capacity = s.litter.capacity_state == NativeGroundCapacityState::CapacityActive;
    let (drain_rate, drain_energy_rate, hdot) = if rain.is_some() && at_capacity && a > 0.0 {
        let liquid_caloric = LF + CW * (lt - TF);
        if s.litter.enthalpy.as_j_m2() > 0.0 {
            (a, a * liquid_caloric, b_total - a * liquid_caloric)
        } else if s.litter.enthalpy.as_j_m2() < 0.0 {
            return Err(NativeGroundError::Unsupported("solid overflow").into());
        } else {
            let j = nonmaterial
                + rain.map_or(0.0, |receipt| {
                    (receipt.enthalpy.as_j_m2() - LF * receipt.mass.as_kg_m2())
                        / NATIVE_HOURLY_SUPPORT_S
                })
                - el * (hv_l - LF)
                - ei * (hv_i - LF);
            if j < 0.0 {
                return Err(NativeGroundError::Unsupported("solid overflow").into());
            }
            (a, a * LF, j)
        }
    } else {
        (0.0, 0.0, b_total)
    };
    if [
        lt,
        w,
        ice,
        m,
        cap,
        qsw,
        qlw,
        sensible,
        el,
        ei,
        rain_mass_rate,
        rain_energy_rate,
        hv_l,
        hv_i,
        a,
        b_total,
        drain_rate,
        drain_energy_rate,
        hdot,
    ]
    .iter()
    .any(|rate| !rate.is_finite())
    {
        return Err(NativeGroundError::Numerical("stage rate arithmetic").into());
    }
    Ok(StageRates {
        lt,
        w,
        ice,
        m,
        cap,
        qsw,
        qlw,
        sensible,
        el,
        ei,
        rain_mass_rate,
        rain_energy_rate,
        hv_l,
        hv_i,
        a,
        b_total,
        drain_rate,
        drain_energy_rate,
        hdot,
        faces,
        sw,
    })
}

fn elementary(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    h: f64,
) -> Result<(NativeGroundState, NativeGroundReceipt), TrialFailure> {
    let rates = stage_rates(s, p, b, f, rain)?;
    match wet_thermal_step_limit(s, p, b, f, rain, &rates)? {
        WetThermalSupport::NotApplicable => {}
        WetThermalSupport::Limited(limit) if h <= limit => {}
        WetThermalSupport::Limited(_) | WetThermalSupport::Rejected => {
            return Err(TrialFailure::NumericalSupportLimited);
        }
    }
    let mut result = elementary_with_rates(s, p, h, rates)?;
    if !wet_thermal_candidate_certificate(s, &result.0, p, b, f, rain, h)? {
        return Err(TrialFailure::NumericalSupportLimited);
    }
    result.1.warm_zero_ice_witness = warm_zero_ice_piece(s, &result.0, p)?;
    Ok(result)
}

/// Accepted-piece phase certificate for the bounded erosion bridge.  The
/// caller retains it only through receipt aggregation, so rejected candidate
/// trials never enter the witness.
fn warm_zero_ice_piece(
    start: &NativeGroundState,
    end: &NativeGroundState,
    p: &NativeGroundParameters,
) -> Result<bool, TrialFailure> {
    let warm_litter = |litter: &NativeGroundLitter| {
        litter.ice.as_kg_m2() == 0.0 && litter.temperature.as_kelvin() >= TF
    };
    if !warm_litter(&start.litter) || !warm_litter(&end.litter) {
        return Ok(false);
    }
    for (index, (before, after)) in start.soil.iter().zip(&end.soil).enumerate() {
        let (_, before_ice, _) = soil_phase(
            before.temperature.as_kelvin(),
            before.total_water.as_kg_m2(),
            p,
            index,
        )?;
        let (_, after_ice, _) = soil_phase(
            after.temperature.as_kelvin(),
            after.total_water.as_kg_m2(),
            p,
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

#[derive(Clone, Copy, Debug, PartialEq)]
enum WetThermalSupport {
    NotApplicable,
    Limited(f64),
    Rejected,
}

/// Revision-45 support for the single snow-free Euler controller.  It is kept
/// outside `stage_rates`: common-node RK4 also obtains those physical rates,
/// but it is not an ordinary snow-free Euler piece.
#[allow(clippy::float_cmp)] // Warm support applies only to exact no-vapor/no-ice phase identities.
fn wet_thermal_step_limit(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    forcing: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    rates: &StageRates,
) -> Result<WetThermalSupport, NativeGroundError> {
    let cap = rates.cap;
    let h = s.litter.enthalpy.as_j_m2();
    let warm =
        h - LF * rates.m > 0.0 || (h - LF * rates.m == 0.0 && rates.hdot - LF * (-rates.el) > 0.0);
    let frozen =
        rates.w == 0.0 && rates.ice == rates.m && (h < 0.0 || (h == 0.0 && rates.hdot < 0.0));
    if rain
        .is_some_and(|receipt| receipt.mass.as_kg_m2() != 0.0 || receipt.enthalpy.as_j_m2() != 0.0)
        || s.litter.capacity_state != NativeGroundCapacityState::Free
        || !(rates.m > 0.0 && rates.m < cap)
        || !(warm && rates.w == rates.m && rates.ice == 0.0
            || frozen && rates.w == 0.0 && rates.ice == rates.m)
    {
        return Ok(WetThermalSupport::NotApplicable);
    }
    let mut active_vapor_limit = None;
    // Revision 54 retains the ordinary controller and obtains the active
    // vapor ceiling from the candidate certificate; cold support remains
    // outside this warm/all-liquid branch.
    if rates.ei != 0.0 && !warm {
        return Ok(WetThermalSupport::NotApplicable);
    }
    if !(250.0..=320.0).contains(&rates.lt) || warm && rates.lt < TF || frozen && rates.lt > TF {
        return Ok(WetThermalSupport::Rejected);
    }
    for (index, soil) in s.soil.iter().enumerate() {
        let temperature = soil.temperature.as_kelvin();
        let (_, ice, _) = soil_phase(temperature, soil.total_water.as_kg_m2(), p, index)?;
        let outgoing = rates.faces[index] - rates.faces.get(index + 1).copied().unwrap_or(0.0);
        if temperature < TF || ice != 0.0 || temperature > 320.0 {
            return Ok(if frozen {
                WetThermalSupport::NotApplicable
            } else {
                WetThermalSupport::Rejected
            });
        }
        if temperature == TF && outgoing < 0.0 {
            return Ok(if frozen {
                WetThermalSupport::NotApplicable
            } else {
                WetThermalSupport::Rejected
            });
        }
    }
    if warm {
        active_vapor_limit = Some(warm_vapor_support_limit(s, p, b, forcing, rates)?);
    }
    let kl = 0.1 + 0.03 * rates.w / (1000.0 * p.litter_depth_m);
    let (_, ice, _) = soil_phase(
        s.soil[0].temperature.as_kelvin(),
        s.soil[0].total_water.as_kg_m2(),
        p,
        0,
    )?;
    let ksoil = k_soil(
        s.soil[0].temperature.as_kelvin(),
        s.soil[0].total_water.as_kg_m2(),
        ice,
        p,
        0,
    )?;
    let top = 1.0 / (p.litter_depth_m / kl + p.soil_depth_m[0] / ksoil);
    let rho = b.pressure_pa / (287.05 * forcing.boundary_temperature.as_kelvin());
    let atmospheric = rho * 1004.64 * conductance(b)?;
    let radiation = 4.0 * b.emissivity * SIGMA * 320.0_f64.powi(3);
    let dry_capacity =
        p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
    let limit = 0.5 * dry_capacity / (top + atmospheric + radiation);
    if !limit.is_finite() || limit <= 0.0 {
        return Err(NativeGroundError::Numerical("warm wet support"));
    }
    Ok(WetThermalSupport::Limited(
        limit
            .min(active_vapor_limit.unwrap_or(f64::INFINITY))
            .min(900.0),
    ))
}

/// Revision 54's analytic, scaled Jacobian support ceiling.  This is one
/// canonical warm-regime solver certificate, not a convergence fallback.
#[allow(clippy::too_many_lines)]
fn warm_vapor_support_limit(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rates: &StageRates,
) -> Result<f64, NativeGroundError> {
    let m = s.litter.total_water.as_kg_m2();
    let cap = rates.cap;
    let t = s.litter.temperature.as_kelvin();
    if !(m > 0.0 && m < cap && (TF..=320.0).contains(&t)) || rates.ei != 0.0 {
        return Err(NativeGroundError::Numerical("warm vapor support domain"));
    }
    let mut soil_lo = Vec::with_capacity(s.soil.len());
    let mut soil_hi = Vec::with_capacity(s.soil.len());
    for (i, soil) in s.soil.iter().enumerate() {
        let ts = soil.temperature.as_kelvin();
        let (w, ice, _) = soil_phase(ts, soil.total_water.as_kg_m2(), p, i)?;
        if ice != 0.0 || !(TF..=320.0).contains(&ts) {
            return Err(NativeGroundError::Numerical("warm vapor soil domain"));
        }
        soil_lo.push(ts);
        soil_hi.push(ts);
        let _ = w;
    }
    warm_vapor_box_limit(s, p, b, f, m, m, t, t, &soil_lo, &soil_hi)
}

#[allow(clippy::too_many_lines, clippy::too_many_arguments)]
fn warm_vapor_box_limit(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    mlo: f64,
    mhi: f64,
    tlo: f64,
    thi: f64,
    soil_lo: &[f64],
    soil_hi: &[f64],
) -> Result<f64, NativeGroundError> {
    let cap = 1000.0 * 0.12 * p.litter_depth_m;
    let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
    if !(mlo > 0.0
        && mlo <= mhi
        && mhi <= cap
        && (TF..=320.0).contains(&tlo)
        && (TF..=320.0).contains(&thi)
        && tlo <= thi
        && soil_lo.len() == s.soil.len()
        && soil_hi.len() == s.soil.len())
    {
        return Err(NativeGroundError::Numerical("warm vapor box domain"));
    }
    let es_lo = murphy_koop_liquid_es(tlo);
    let es_hi = murphy_koop_liquid_es(thi);
    let vp = |x: f64| 1331.22 / x.powi(2) - 9.44523 / x + 0.014_025;
    let ap = |x: f64| 6763.22 / x.powi(2) - 4.210 / x + 0.000_367;
    let u = |x: f64| 0.0415 * (x - 218.8);
    let ell = ap(tlo)
        + u(tlo).tanh() * vp(tlo).max(vp(thi))
        + 0.0415 * (53.878 - 1331.22 / tlo - 9.44523 * tlo.ln() + 0.014_025 * tlo)
            / u(thi).cosh().powi(2);
    if !(es_lo.is_finite()
        && es_hi.is_finite()
        && es_lo > 0.0
        && es_hi > 0.0
        && b.pressure_pa > es_hi
        && ell.is_finite()
        && ell > 0.0)
    {
        return Err(NativeGroundError::Invalid("Murphy--Koop pressure"));
    }
    let qlo = 0.622 * es_lo / (b.pressure_pa - 0.378 * es_lo);
    let qhi = 0.622 * es_hi / (b.pressure_pa - 0.378 * es_hi);
    let qprime = 0.622 * b.pressure_pa * es_hi * ell / (b.pressure_pa - 0.378 * es_hi).powi(2);
    let alo = 0.5 * (1.0 - (std::f64::consts::PI * mlo / cap).cos());
    let ahi = 0.5 * (1.0 - (std::f64::consts::PI * mhi / cap).cos());
    let sin_max = if mlo <= cap / 2.0 && cap / 2.0 <= mhi {
        1.0
    } else {
        (std::f64::consts::PI * mlo / cap)
            .sin()
            .max((std::f64::consts::PI * mhi / cap).sin())
    };
    let rho = b.pressure_pa / (287.05 * f.boundary_temperature.as_kelvin());
    let r = rho * conductance(b)?;
    let evap = f.specific_humidity_kg_kg <= ahi * qhi;
    let cond = f.specific_humidity_kg_kg >= qlo;
    let et = r
        * qprime
        * if cond {
            1.0
        } else if evap {
            ahi
        } else {
            0.0
        };
    let em = if evap {
        r * std::f64::consts::PI * sin_max * qhi / (2.0 * cap)
    } else {
        0.0
    };
    let eout = r * (ahi * qhi - f.specific_humidity_kg_kg).max(0.0);
    let cmin = cd + CW * mlo;
    let h_liquid_max = LF + CW * (thi - TF);
    let h_vapor_max = (LF + 2.501e6 + CPV * (thi - TF))
        .max(LF + 2.501e6 + CPV * (f.boundary_temperature.as_kelvin() - TF));
    let kl_lo = 0.1 + 0.03 * mlo / (1000.0 * p.litter_depth_m);
    let kl_hi = 0.1 + 0.03 * mhi / (1000.0 * p.litter_depth_m);
    let (_, ice0, _) = soil_phase(soil_lo[0], s.soil[0].total_water.as_kg_m2(), p, 0)?;
    let k1 = k_soil(soil_lo[0], s.soil[0].total_water.as_kg_m2(), ice0, p, 0)?;
    let khi = 1.0 / (p.litter_depth_m / kl_hi + p.soil_depth_m[0] / k1);
    let km = 0.03 / (1000.0 * (p.litter_depth_m + p.soil_depth_m[0] * kl_lo / k1).powi(2));
    let d = r * 1004.64
        + 4.0 * b.emissivity * SIGMA * thi.powi(3)
        + khi
        + h_vapor_max * et
        + CPV * eout;
    let delta_lo = tlo - soil_hi[0];
    let delta_hi = thi - soil_lo[0];
    let dp = delta_hi.max(0.0);
    let dn = (-delta_lo).max(0.0);
    let bmm = em.max(et * h_liquid_max / cmin);
    let bhm = (d * h_liquid_max / cmin + km * dn).max(km * dp + h_vapor_max * em);
    let b1m = (km * dp).max(km * dn + khi * h_liquid_max / cmin);
    let hvref = LF + 2.501e6 + CPV * (320.0 - TF);
    let c = |i: usize| {
        p.soil_depth_m[i] * (1.0 - p.soil_porosity[i]) * p.soil_solid_heat_capacity_j_m3_k[i]
            + CW * s.soil[i].total_water.as_kg_m2()
    };
    let mut rows = vec![bmm + hvref * et / cmin, d / cmin + khi / c(0) + bhm / hvref];
    let mut ks = Vec::with_capacity(s.soil.len());
    for (i, soil) in s.soil.iter().enumerate() {
        let (w, ice, _) = soil_phase(soil_lo[i], soil.total_water.as_kg_m2(), p, i)?;
        if ice != 0.0 {
            return Err(NativeGroundError::Numerical("warm vapor soil domain"));
        }
        ks.push(k_soil(soil_lo[i], w, ice, p, i)?);
    }
    let face = |i: usize| {
        1.0 / (p.soil_depth_m[i] / (2.0 * ks[i]) + p.soil_depth_m[i + 1] / (2.0 * ks[i + 1]))
    };
    if s.soil.len() == 1 {
        rows.push(khi / cmin + khi / c(0) + b1m / hvref);
    } else {
        let k12 = face(0);
        rows.push(khi / cmin + (khi + k12) / c(0) + k12 / c(1) + b1m / hvref);
        for i in 1..s.soil.len() {
            let prev = face(i - 1);
            let next = if i + 1 < s.soil.len() { face(i) } else { 0.0 };
            rows.push(
                prev / c(i - 1)
                    + (prev + next) / c(i)
                    + if next > 0.0 { next / c(i + 1) } else { 0.0 },
            );
        }
    }
    #[cfg(test)]
    TEST_WARM_VAPOR_OBSERVATION_ENABLED.with(|enabled| {
        if enabled.get() {
            TEST_WARM_VAPOR_OBSERVATIONS.with(|observations| {
                observations.borrow_mut().push(WarmVaporObservation {
                    es_hi,
                    ell,
                    qprime,
                    rows: rows.clone(),
                    start_mass: None,
                    step_s: None,
                    limit: None,
                });
            });
        }
    });
    let l = rows.into_iter().fold(0.0_f64, f64::max);
    if !(alo.is_finite()
        && qlo.is_finite()
        && qhi.is_finite()
        && et.is_finite()
        && em.is_finite()
        && d.is_finite()
        && l.is_finite()
        && l > 0.0)
    {
        return Err(NativeGroundError::Numerical("warm vapor Jacobian"));
    }
    Ok(0.5 / l)
}

#[allow(clippy::float_cmp)] // The certificate rejects any exact mass or phase change in the warm Euler regime.
#[allow(clippy::too_many_lines)] // The shared litter/soil prefix must remain one auditable certificate transaction.
fn wet_thermal_candidate_certificate(
    start: &NativeGroundState,
    end: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    step_s: f64,
) -> Result<bool, TrialFailure> {
    let rates = stage_rates(start, p, b, f, rain)?;
    match wet_thermal_step_limit(start, p, b, f, rain, &rates)? {
        WetThermalSupport::NotApplicable => return Ok(true),
        WetThermalSupport::Rejected => return Ok(false),
        WetThermalSupport::Limited(_) => {}
    }
    let warm = start.litter.enthalpy.as_j_m2() - LF * start.litter.total_water.as_kg_m2() > 0.0
        || (start.litter.enthalpy.as_j_m2() - LF * start.litter.total_water.as_kg_m2() == 0.0
            && rates.hdot - LF * (-rates.el) > 0.0);
    if warm {
        return warm_vapor_candidate_certificate(start, end, p, b, f, &rates, step_s);
    }
    let start_mass = start.litter.total_water.as_kg_m2();
    let end_mass = end.litter.total_water.as_kg_m2();
    if end_mass != start_mass {
        return Ok(false);
    }
    let frozen = start.litter.liquid.as_kg_m2() == 0.0 && start.litter.ice.as_kg_m2() == start_mass;
    if !(step_s.is_finite() && step_s > 0.0) {
        return Ok(false);
    }
    let g_start = start.litter.enthalpy.as_j_m2() - LF * start_mass;
    let g_end = end.litter.enthalpy.as_j_m2() - LF * end_mass;
    let start_temperature = start.litter.temperature.as_kelvin();
    let litter_crossing = if frozen {
        start.litter.enthalpy.as_j_m2() < 0.0 && end.litter.enthalpy.as_j_m2() >= 0.0
    } else {
        g_start > 0.0 && g_end <= 0.0
    };
    let mut tau = step_s;
    if litter_crossing {
        let boundary = if frozen { 0.0 } else { LF * start_mass };
        let denominator = end.litter.enthalpy.as_j_m2() - start.litter.enthalpy.as_j_m2();
        let crossing_time = step_s * (boundary - start.litter.enthalpy.as_j_m2()) / denominator;
        if crossing_time > 0.0 && crossing_time <= step_s {
            tau = tau.min(crossing_time);
        }
    }
    for (index, (before, after)) in start.soil.iter().zip(&end.soil).enumerate() {
        let boundary = LF * before.total_water.as_kg_m2();
        let denominator = after.enthalpy.as_j_m2() - before.enthalpy.as_j_m2();
        if before.enthalpy.as_j_m2() > boundary && after.enthalpy.as_j_m2() <= boundary {
            let crossing_time = step_s * (boundary - before.enthalpy.as_j_m2()) / denominator;
            if crossing_time > 0.0 && crossing_time <= step_s {
                tau = tau.min(crossing_time);
            }
        }
        let _ = index;
    }
    let fraction = tau / step_s;
    let litter_boundary = if frozen { 0.0 } else { LF * start_mass };
    let litter_crossing_time = if litter_crossing {
        let denominator = end.litter.enthalpy.as_j_m2() - start.litter.enthalpy.as_j_m2();
        Some(step_s * (litter_boundary - start.litter.enthalpy.as_j_m2()) / denominator)
    } else {
        None
    };
    // `tau` is certificate-only.  When litter owns its exact affine boundary,
    // use that mathematical boundary rather than a rounded reconstruct-and-
    // invert value; soil-first prefixes deliberately retain their own litter
    // affine value and never force litter to Tf.
    let litter_enthalpy =
        if litter_crossing_time.is_some_and(|time| time.to_bits() == tau.to_bits()) {
            litter_boundary
        } else {
            start.litter.enthalpy.as_j_m2()
                + fraction * (end.litter.enthalpy.as_j_m2() - start.litter.enthalpy.as_j_m2())
        };
    let (prefix_temperature, _, _) = litter_inverse(litter_enthalpy, start_mass, 0.0, p)?;
    let (low, high) = (
        start_temperature.min(prefix_temperature),
        start_temperature.max(prefix_temperature),
    );
    if !(if frozen { 250.0 } else { TF }..=if frozen { TF } else { 320.0 }).contains(&low)
        || !(if frozen { 250.0 } else { TF }..=if frozen { TF } else { 320.0 }).contains(&high)
    {
        return Ok(false);
    }
    for (index, (before, after)) in start.soil.iter().zip(&end.soil).enumerate() {
        let (before_w, before_i, _) = soil_phase(
            before.temperature.as_kelvin(),
            before.total_water.as_kg_m2(),
            p,
            index,
        )?;
        let boundary = LF * before.total_water.as_kg_m2();
        let denominator = after.enthalpy.as_j_m2() - before.enthalpy.as_j_m2();
        let crossing_time = (before.enthalpy.as_j_m2() > boundary
            && after.enthalpy.as_j_m2() <= boundary)
            .then(|| step_s * (boundary - before.enthalpy.as_j_m2()) / denominator);
        // Exactly as for litter, this changes only certificate arithmetic for
        // the owner of tau.  The physical Euler endpoint/receipt remains the
        // original candidate and the fine localizer owns event time.
        let prefix_enthalpy = if crossing_time.is_some_and(|time| time.to_bits() == tau.to_bits()) {
            boundary
        } else {
            before.enthalpy.as_j_m2()
                + fraction * (after.enthalpy.as_j_m2() - before.enthalpy.as_j_m2())
        };
        let (prefix_temperature, after_w, after_i) =
            soil_inverse(prefix_enthalpy, before.total_water.as_kg_m2(), p, index)?;
        if before_i != 0.0
            || after_i != 0.0
            || before_w != after_w
            || !(TF..=320.0).contains(&before.temperature.as_kelvin())
            || !(TF..=320.0).contains(&prefix_temperature)
        {
            return Ok(false);
        }
    }
    let availability = 0.5 * (1.0 - (std::f64::consts::PI * start_mass / rates.cap).cos());
    let lower = availability * qsat(high, b.pressure_pa, frozen)?;
    let upper = qsat(low, b.pressure_pa, frozen)?;
    Ok(lower <= f.specific_humidity_kg_kg && f.specific_humidity_kg_kg <= upper)
}

/// Computes only a support box.  The returned prefix cannot alter physical
/// receipt duration or event ownership; the fine localizer still owns events.
#[allow(clippy::too_many_lines)]
#[allow(clippy::float_cmp)] // Exact state preservation is a certificate invariant, including signed zero.
fn warm_vapor_candidate_certificate(
    start: &NativeGroundState,
    end: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rates: &StageRates,
    step_s: f64,
) -> Result<bool, TrialFailure> {
    if !(step_s.is_finite() && step_s > 0.0) {
        return Ok(false);
    }
    let m0 = start.litter.total_water.as_kg_m2();
    let h0 = start.litter.enthalpy.as_j_m2();
    let mdot = -rates.el;
    let hdot = rates.hdot;
    let mend = end.litter.total_water.as_kg_m2();
    if !(mend.is_finite() && mend > 0.0 && mend <= rates.cap)
        || end.soil.iter().zip(&start.soil).any(|(after, before)| {
            !after.enthalpy.as_j_m2().is_finite()
                || after.total_water.as_kg_m2() != before.total_water.as_kg_m2()
        })
    {
        return Ok(false);
    }
    let mut tau = step_s;
    let g0 = h0 - LF * m0;
    let gdot = hdot - LF * mdot;
    if g0 >= 0.0 && gdot < 0.0 {
        let root = -g0 / gdot;
        if root > 0.0 && root <= step_s {
            tau = tau.min(root);
        }
    }
    for (i, soil) in start.soil.iter().enumerate() {
        let boundary = LF * soil.total_water.as_kg_m2();
        let sd = rates.faces[i] - rates.faces.get(i + 1).copied().unwrap_or(0.0);
        let v0 = soil.enthalpy.as_j_m2() - boundary;
        if v0 >= 0.0 && sd < 0.0 {
            let root = -v0 / sd;
            if root > 0.0 && root <= step_s {
                tau = tau.min(root);
            }
        }
    }
    let mp = m0 + tau * mdot;
    let hp = h0 + tau * hdot;
    let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
    let tp = TF + (hp - LF * mp) / (cd + CW * mp);
    if !(mp > 0.0 && mp <= rates.cap && tp.is_finite() && (TF..=320.0).contains(&tp)) {
        return Ok(false);
    }
    let mut slo = Vec::with_capacity(start.soil.len());
    let mut shi = Vec::with_capacity(start.soil.len());
    for (i, soil) in start.soil.iter().enumerate() {
        let sp = soil.enthalpy.as_j_m2()
            + tau * (rates.faces[i] - rates.faces.get(i + 1).copied().unwrap_or(0.0));
        let (t, w, ice) = soil_inverse(sp, soil.total_water.as_kg_m2(), p, i)?;
        let ts = soil.temperature.as_kelvin();
        if ice != 0.0
            || w != soil.total_water.as_kg_m2()
            || !(TF..=320.0).contains(&t)
            || !(TF..=320.0).contains(&ts)
        {
            return Ok(false);
        }
        slo.push(ts.min(t));
        shi.push(ts.max(t));
    }
    // The endpoint above is checked for ordinary candidate domain only.  It
    // cannot supply a certificate temperature beyond an earlier crossing.
    let limit = warm_vapor_box_limit(
        start,
        p,
        b,
        f,
        m0.min(mp),
        m0.max(mp),
        start.litter.temperature.as_kelvin().min(tp),
        start.litter.temperature.as_kelvin().max(tp),
        &slo,
        &shi,
    )?;
    #[cfg(test)]
    TEST_WARM_VAPOR_OBSERVATION_ENABLED.with(|enabled| {
        if enabled.get() {
            TEST_WARM_VAPOR_OBSERVATIONS.with(|observations| {
                observations.borrow_mut().push(WarmVaporObservation {
                    es_hi: f64::NAN,
                    ell: f64::NAN,
                    qprime: f64::NAN,
                    rows: Vec::new(),
                    start_mass: Some(m0),
                    step_s: Some(step_s),
                    limit: Some(limit),
                });
            });
        }
    });
    Ok(step_s <= limit)
}

#[allow(clippy::too_many_lines)]
#[allow(clippy::float_cmp)]
fn elementary_with_rates(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    h: f64,
    rates: StageRates,
) -> Result<(NativeGroundState, NativeGroundReceipt), TrialFailure> {
    elementary_with_rates_capacity(s, p, h, rates, None)
}

#[allow(clippy::too_many_lines)]
#[allow(clippy::float_cmp)]
fn elementary_with_rates_capacity(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    h: f64,
    rates: StageRates,
    certified_capacity: Option<f64>,
) -> Result<(NativeGroundState, NativeGroundReceipt), TrialFailure> {
    let StageRates {
        lt,
        w,
        ice,
        m,
        cap,
        qsw,
        qlw,
        sensible,
        el,
        ei,
        rain_mass_rate,
        rain_energy_rate,
        hv_l,
        hv_i,
        a,
        b_total,
        drain_rate,
        drain_energy_rate,
        hdot,
        faces,
        sw,
    } = rates;
    let shortwave_integrated = qsw * h;
    let longwave_integrated = qlw * h;
    let sensible_integrated = sensible * h;
    let top_conduction_integrated = faces[0] * h;
    let vapor_l = -h * el * hv_l;
    let vapor_i = -h * ei * hv_i;
    let mut soil_h = Vec::with_capacity(s.soil.len());
    for i in 0..s.soil.len() {
        let inflow = faces[i];
        let out = if i + 1 < faces.len() {
            faces[i + 1]
        } else {
            0.0
        };
        soil_h.push(s.soil[i].enthalpy.as_j_m2() + h * (inflow - out));
    }
    if !hv_l.is_finite()
        || !hv_i.is_finite()
        || !shortwave_integrated.is_finite()
        || !longwave_integrated.is_finite()
        || !sensible_integrated.is_finite()
        || !top_conduction_integrated.is_finite()
        || !vapor_l.is_finite()
        || !vapor_i.is_finite()
        || soil_h.iter().any(|candidate| !candidate.is_finite())
    {
        return Err(NativeGroundError::Numerical("thermal candidate arithmetic").into());
    }
    let wraw = w + h * (rain_mass_rate - el - drain_rate);
    let iraw = ice - h * ei;
    let hn = s.litter.enthalpy.as_j_m2() + h * hdot;
    if !el.is_finite()
        || !ei.is_finite()
        || !a.is_finite()
        || !b_total.is_finite()
        || !drain_rate.is_finite()
        || !drain_energy_rate.is_finite()
        || !wraw.is_finite()
        || !iraw.is_finite()
        || !hn.is_finite()
    {
        return Err(NativeGroundError::Numerical("vapor mass domain").into());
    }
    let mdot = a - drain_rate;
    if !mdot.is_finite() || !hdot.is_finite() {
        return Err(NativeGroundError::Numerical("thermal boundary tendency").into());
    }
    if (at_thermal_lower(lt) && hdot - CI * (250.0 - TF) * mdot < 0.0)
        || (at_thermal_upper(lt) && hdot - (LF + CW * (320.0 - TF)) * mdot > 0.0)
    {
        return Err(NativeGroundError::Numerical("litter thermal boundary outward").into());
    }
    for (i, layer) in s.soil.iter().enumerate() {
        let soil_hdot = if i + 1 < faces.len() {
            faces[i] - faces[i + 1]
        } else {
            faces[i]
        };
        if !soil_hdot.is_finite() {
            return Err(NativeGroundError::Numerical("soil thermal boundary tendency").into());
        }
        if (at_thermal_lower(layer.temperature.as_kelvin()) && soil_hdot < 0.0)
            || (at_thermal_upper(layer.temperature.as_kelvin()) && soil_hdot > 0.0)
        {
            return Err(NativeGroundError::Numerical("soil thermal boundary outward").into());
        }
    }
    // Soil mass is fixed, so every soil envelope is applicable even when litter
    // withdrawal/capacity support is not. Validate them before any soft return.
    // Canonical M is evolved directly from the physical mass rate; cache sums do
    // not re-enter the persistent coordinate after migration.
    let raw_litter_mass = certified_capacity.unwrap_or(m + h * mdot);
    let soil_bounds = s
        .soil
        .iter()
        .enumerate()
        .map(|(i, layer)| soil_enthalpy_bounds(layer.total_water.as_kg_m2(), p, i))
        .collect::<Result<Vec<_>, _>>()?;
    if w > 0.0 && el > 0.0 && wraw <= 0.0 {
        return Err(TrialFailure::WithdrawalSupportLimited(Phase::Liquid));
    }
    if ice > 0.0 && ei > 0.0 && iraw <= 0.0 {
        return Err(TrialFailure::WithdrawalSupportLimited(Phase::Ice));
    }
    // V010 withdrawal support can produce a negative raw phase mass; that is not
    // an admissible litter candidate and must retain its soft withdrawal outcome.
    let litter_bounds = litter_enthalpy_bounds(raw_litter_mass, p)?;
    let (candidate_litter_lower, candidate_litter_upper) = litter_bounds;
    if hn < candidate_litter_lower {
        return Err(TrialFailure::ThermalSupportLimited(
            ThermalOwner::Litter,
            ThermalBoundary::Lower,
        ));
    }
    if hn > candidate_litter_upper {
        return Err(TrialFailure::ThermalSupportLimited(
            ThermalOwner::Litter,
            ThermalBoundary::Upper,
        ));
    }
    for (i, hnew) in soil_h.iter().enumerate() {
        let (lower, upper) = soil_bounds[i];
        if *hnew < lower {
            return Err(TrialFailure::ThermalSupportLimited(
                ThermalOwner::Soil(i),
                ThermalBoundary::Lower,
            ));
        }
        if *hnew > upper {
            return Err(TrialFailure::ThermalSupportLimited(
                ThermalOwner::Soil(i),
                ThermalBoundary::Upper,
            ));
        }
    }
    if certified_capacity.is_none() && raw_litter_mass > cap {
        return Err(TrialFailure::CapacityLimited);
    }
    let (ntl, nw, ni) = litter_inverse(hn, raw_litter_mass, 0.0, p)?;
    let mut soil = Vec::with_capacity(s.soil.len());
    let mut soil_melt = Vec::with_capacity(s.soil.len());
    let mut soil_freeze = Vec::with_capacity(s.soil.len());
    for i in 0..s.soil.len() {
        let hnew = soil_h[i];
        let (t, post_w, post_i) = soil_inverse(hnew, s.soil[i].total_water.as_kg_m2(), p, i)?;
        k_soil(t, post_w, post_i, p, i)?;
        soil_melt.push((post_w - sw[i]).max(0.0));
        soil_freeze.push((sw[i] - post_w).max(0.0));
        soil.push(NativeGroundSoilLayer {
            total_water: s.soil[i].total_water,
            enthalpy: energy(hnew)?,
            temperature: temp(t)?,
        });
    }
    let ledger = NativeGroundLedger {
        liquid_in: (-el * h).max(0.0),
        liquid_out: (el * h).max(0.0),
        rain_mass_in: h * rain_mass_rate,
        ice_in: (-ei * h).max(0.0),
        ice_out: (ei * h).max(0.0),
        melt: (nw - wraw).max(0.0),
        freeze: (wraw - nw).max(0.0),
        vapor_energy_in: (-el * h * hv_l).max(0.0) + (-ei * h * hv_i).max(0.0),
        vapor_energy_out: (el * h * hv_l).max(0.0) + (ei * h * hv_i).max(0.0),
        liquid_energy_in: (-el * h * hv_l).max(0.0),
        liquid_energy_out: (el * h * hv_l).max(0.0),
        rain_energy_in: h * rain_energy_rate,
        ice_energy_in: (-ei * h * hv_i).max(0.0),
        ice_energy_out: (ei * h * hv_i).max(0.0),
        drain_mass_out: h * drain_rate,
        drain_energy_out: h * drain_energy_rate,
        inward_snow_drain_mass: 0.0,
        inward_snow_drain_energy: 0.0,
    };
    let rec = NativeGroundReceipt {
        energy_ownership: crate::native_ground::NativeGroundEnergyOwnership::SeparateLitter,
        snow_contact_out: 0.,
        q_sw: qsw * h,
        q_lw: qlw * h,
        sensible: sensible * h,
        top_conduction: faces[0] * h,
        internal_conduction: faces.iter().skip(1).map(|x| x * h).collect(),
        top_litter_debit: faces[0] * h,
        top_soil_credit: -faces[0] * h,
        internal_owner_debits: faces.iter().skip(1).map(|x| x * h).collect(),
        internal_receiver_credits: faces.iter().skip(1).map(|x| -x * h).collect(),
        soil_melt,
        soil_freeze,
        ledger,
        capacity_contacts: Vec::new(),
        accepted_steps: 1,
        warm_zero_ice_witness: true,
    };
    Ok((
        NativeGroundState {
            litter: NativeGroundLitter {
                total_water: mass(raw_litter_mass)?,
                capacity_state: if raw_litter_mass == cap {
                    NativeGroundCapacityState::CapacityActive
                } else {
                    NativeGroundCapacityState::Free
                },
                liquid: mass(nw)?,
                ice: mass(ni)?,
                enthalpy: energy(hn)?,
                temperature: temp(ntl)?,
            },
            soil,
        },
        rec,
    ))
}
pub(crate) fn add(a: &mut NativeGroundReceipt, b: &NativeGroundReceipt) {
    if a.energy_ownership != b.energy_ownership {
        a.energy_ownership = NativeGroundEnergyOwnership::CompositeSurfaceEpochs;
    }
    a.q_sw += b.q_sw;
    a.q_lw += b.q_lw;
    a.sensible += b.sensible;
    a.top_conduction += b.top_conduction;
    for (i, x) in b.internal_conduction.iter().enumerate() {
        a.internal_conduction[i] += x;
    }
    a.ledger.liquid_in += b.ledger.liquid_in;
    a.ledger.liquid_out += b.ledger.liquid_out;
    a.ledger.rain_mass_in += b.ledger.rain_mass_in;
    a.ledger.ice_in += b.ledger.ice_in;
    a.ledger.ice_out += b.ledger.ice_out;
    a.ledger.melt += b.ledger.melt;
    a.ledger.freeze += b.ledger.freeze;
    a.ledger.vapor_energy_in += b.ledger.vapor_energy_in;
    a.ledger.vapor_energy_out += b.ledger.vapor_energy_out;
    a.ledger.liquid_energy_in += b.ledger.liquid_energy_in;
    a.ledger.liquid_energy_out += b.ledger.liquid_energy_out;
    a.ledger.rain_energy_in += b.ledger.rain_energy_in;
    a.ledger.ice_energy_in += b.ledger.ice_energy_in;
    a.ledger.ice_energy_out += b.ledger.ice_energy_out;
    a.snow_contact_out += b.snow_contact_out;
    a.ledger.drain_mass_out += b.ledger.drain_mass_out;
    a.ledger.drain_energy_out += b.ledger.drain_energy_out;
    a.ledger.inward_snow_drain_mass += b.ledger.inward_snow_drain_mass;
    a.ledger.inward_snow_drain_energy += b.ledger.inward_snow_drain_energy;
    a.top_litter_debit += b.top_litter_debit;
    a.top_soil_credit += b.top_soil_credit;
    for (i, x) in b.internal_owner_debits.iter().enumerate() {
        a.internal_owner_debits[i] += x;
    }
    for (i, x) in b.internal_receiver_credits.iter().enumerate() {
        a.internal_receiver_credits[i] += x;
    }
    for (i, x) in b.soil_melt.iter().enumerate() {
        a.soil_melt[i] += x;
    }
    for (i, x) in b.soil_freeze.iter().enumerate() {
        a.soil_freeze[i] += x;
    }
    a.accepted_steps += b.accepted_steps;
    a.warm_zero_ice_witness &= b.warm_zero_ice_witness;
    a.capacity_contacts
        .extend(b.capacity_contacts.iter().cloned());
}
#[cfg(test)]
fn trial(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    h: f64,
) -> TrialOutcome {
    trial_with_trace(s, p, b, f, rain, h, true)
}

fn trial_with_trace(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    h: f64,
    record_trace: bool,
) -> TrialOutcome {
    match event_resolved_elementary_with_trace(s, p, b, f, rain, h, record_trace) {
        Ok(result) => TrialOutcome::Complete(Box::new(result)),
        Err(EventFailure {
            failure: TrialFailure::WithdrawalSupportLimited(phase),
            journal,
            prefix_pieces,
        }) => TrialOutcome::WithdrawalSupportLimited(phase, journal, prefix_pieces),
        Err(EventFailure {
            failure: TrialFailure::ThermalSupportLimited(owner, boundary),
            journal,
            prefix_pieces,
        }) => TrialOutcome::ThermalSupportLimited(owner, boundary, journal, prefix_pieces),
        Err(EventFailure {
            failure: TrialFailure::CapacityLimited,
            journal,
            prefix_pieces,
        }) => TrialOutcome::BoundaryLimited(
            NativeGroundEventKey::LitterCapacity,
            journal,
            prefix_pieces,
        ),
        Err(EventFailure {
            failure: TrialFailure::NumericalSupportLimited,
            journal,
            prefix_pieces,
        }) => TrialOutcome::NumericalSupportLimited(journal, prefix_pieces),
        Err(EventFailure {
            failure: TrialFailure::Guard(error),
            journal,
            prefix_pieces,
        }) => TrialOutcome::GuardFailure(error, journal, prefix_pieces),
    }
}

// The v10 capacity map is deliberately a wrapper around the one canonical
// Euler operator above: it only partitions its time support at an admitted
// capacity root.  It is not a second constitutive or drain implementation.
#[allow(clippy::float_cmp)] // Exact represented B is the contracted state boundary.
#[allow(clippy::too_many_lines)] // Both contracted roots must retain their operand certificates locally.
#[cfg(test)]
fn event_resolved_elementary(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    h: f64,
) -> Result<TrialResult, EventFailure> {
    event_resolved_elementary_with_trace(s, p, b, f, rain, h, true)
}

fn event_resolved_elementary_with_trace(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    h: f64,
    record_trace: bool,
) -> Result<TrialResult, EventFailure> {
    let mut piece_count = 0_u8;
    event_resolved_piece(s, p, b, f, rain, h, &mut piece_count, record_trace)
}

/// Commits exactly one already-selected positive Euler support.  Selection must
/// precede this guard: an interior capacity/H0 root may be below the fresh CFL
/// even when the caller's remaining proposal is not.
fn integrate_selected_event_piece(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    rates: StageRates,
    dt: f64,
    piece_count: &mut u8,
    record_trace: bool,
) -> Result<TrialResult, EventFailure> {
    integrate_selected_event_piece_capacity(s, p, rates, dt, piece_count, None, record_trace)
}

fn integrate_selected_event_piece_capacity(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    rates: StageRates,
    dt: f64,
    piece_count: &mut u8,
    certified_capacity: Option<f64>,
    record_trace: bool,
) -> Result<TrialResult, EventFailure> {
    if !(dt.is_finite() && dt > 0.0) || dt > cfl_limit(s, p)? {
        return Err(TrialFailure::NumericalSupportLimited.into());
    }
    #[cfg(test)]
    if TEST_REFRESHED_CFL_FAILURE.with(|flag| flag.replace(false)) {
        return Err(TrialFailure::NumericalSupportLimited.into());
    }
    *piece_count = piece_count.saturating_add(1);
    if *piece_count > 64 {
        return Err(TrialFailure::NumericalSupportLimited.into());
    }
    let (state, mut receipt) = elementary_with_rates_capacity(s, p, dt, rates, certified_capacity)?;
    receipt.warm_zero_ice_witness = warm_zero_ice_piece(s, &state, p)?;
    // Check each transient accepted support before its diagnostic state can be
    // discarded in trace-off operation.
    closure(s, &state, p, &receipt)?;
    let pieces = if record_trace {
        vec![NativeGroundStepTrace {
            start_time_s: 0.0,
            dt_s: dt,
            event_keys: Vec::new(),
            event_time_s: None,
            capacity_contact: None,
            pre: s.clone(),
            post: state.clone(),
            receipt: receipt.clone(),
        }]
    } else {
        Vec::new()
    };
    Ok(TrialResult {
        state,
        receipt,
        journal: vec![PieceJournal {
            start_time_s: 0.0,
            dt_s: dt,
            ..PieceJournal::default()
        }],
        pieces,
    })
}

#[allow(clippy::too_many_lines)] // Both certified roots and their shared piece budget are one map.
#[allow(clippy::too_many_arguments)] // The event map requires all physical inputs plus journal policy.
#[allow(clippy::float_cmp)] // Endpoint membership is binary64-contractual.
fn event_resolved_piece(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    h: f64,
    piece_count: &mut u8,
    record_trace: bool,
) -> Result<TrialResult, EventFailure> {
    // A canonical zero receipt is physically no ingress.  It therefore follows
    // the same checked Euler operation as the rain-free route, so every coarse,
    // fine, and localization replay refreshes revision-45 warm support.
    if rain
        .is_none_or(|receipt| receipt.mass.as_kg_m2() == 0.0 && receipt.enthalpy.as_j_m2() == 0.0)
    {
        let (state, receipt) = elementary(s, p, b, f, rain, h)?;
        closure(s, &state, p, &receipt)?;
        let pieces = if record_trace {
            vec![NativeGroundStepTrace {
                start_time_s: 0.0,
                dt_s: h,
                event_keys: Vec::new(),
                event_time_s: None,
                capacity_contact: None,
                pre: s.clone(),
                post: state.clone(),
                receipt: receipt.clone(),
            }]
        } else {
            Vec::new()
        };
        return Ok(TrialResult {
            state,
            receipt,
            journal: vec![PieceJournal {
                start_time_s: 0.0,
                dt_s: h,
                ..PieceJournal::default()
            }],
            pieces,
        });
    }
    let rates = stage_rates(s, p, b, f, rain)?;
    // The active enthalpy boundary has the same status as capacity: one Euler
    // stage is split at its certified root, then the exact H=0 state owns the
    // remainder.  No cold endpoint is admitted in lieu of that event.
    if s.litter.capacity_state == NativeGroundCapacityState::CapacityActive
        && rates.a > 0.0
        && s.litter.enthalpy.as_j_m2() > 0.0
    {
        {
            let h0 = s.litter.enthalpy.as_j_m2();
            let c = rates.hdot;
            if c < 0.0 {
                let q = -c;
                let t_l = next_down_nonnegative(next_down_nonnegative(h0) / q);
                let t_u = next_up_nonnegative(next_up_nonnegative(h0) / q);
                if t_l > h {
                    return integrate_selected_event_piece(
                        s,
                        p,
                        rates,
                        h,
                        piece_count,
                        record_trace,
                    );
                }
                let tau = if t_u < h { h0 / q } else { h };
                let product = tau * c;
                let residual = h0 + product;
                let scale = next_up_nonnegative(h0.abs() + product.abs());
                let certificate =
                    event_root_certificate(scale, c, f64::from_bits(1), f64::from_bits(1));
                if !(tau.is_finite() && tau > 0.0 && residual.is_finite())
                    || residual.abs() > certificate
                {
                    return Err(TrialFailure::NumericalSupportLimited.into());
                }
                let cap = 1000.0 * 0.12 * p.litter_depth_m;
                let mut root = integrate_selected_event_piece_capacity(
                    s,
                    p,
                    rates,
                    tau,
                    piece_count,
                    Some(cap),
                    record_trace,
                )?;
                let (temperature, liquid, ice) = litter_inverse(0.0, cap, 0.0, p)?;
                root.state.litter = NativeGroundLitter {
                    total_water: mass(cap)?,
                    capacity_state: NativeGroundCapacityState::CapacityActive,
                    liquid: mass(liquid)?,
                    ice: mass(ice)?,
                    enthalpy: energy(0.0)?,
                    temperature: temp(temperature)?,
                };
                // The exact event state replaces the Euler endpoint.  Refresh
                // the retained accepted-piece certificate against that state;
                // the pre-rewrite receipt cannot certify this manual root.
                root.receipt.warm_zero_ice_witness = warm_zero_ice_piece(s, &root.state, p)?;
                observe_piece_event(&mut root, NativeGroundEventKey::LitterFreezeTransition, tau)?;
                if tau == h {
                    return Ok(root);
                }
                let mut tail = event_resolved_piece(
                    &root.state,
                    p,
                    b,
                    f,
                    rain,
                    h - tau,
                    piece_count,
                    record_trace,
                )
                .map_err(|failure| {
                    failure.prepend(root.pieces.clone(), root.journal.clone(), tau)
                })?;
                shift_journal(&mut tail.journal, tau);
                for piece in &mut tail.pieces {
                    piece.start_time_s += tau;
                    if let Some(time) = piece.event_time_s {
                        piece.event_time_s = Some(time + tau);
                    }
                    if let Some(contact) = &mut piece.capacity_contact {
                        contact.time_s += tau;
                    }
                }
                add(&mut root.receipt, &tail.receipt);
                root.pieces.extend(tail.pieces);
                root.journal.extend(tail.journal);
                root.state = tail.state;
                return Ok(root);
            }
        }
    }
    if s.litter.capacity_state != NativeGroundCapacityState::Free || h <= 0.0 {
        return integrate_selected_event_piece(s, p, rates, h, piece_count, record_trace);
    }
    let m = s.litter.total_water.as_kg_m2();
    let cap = 1000.0 * 0.12 * p.litter_depth_m;
    let g0 = cap - m;
    if !(cap.is_finite() && g0.is_finite() && g0 > 0.0) {
        return integrate_selected_event_piece(s, p, rates, h, piece_count, record_trace);
    }
    let a = rates.a;
    if !(a.is_finite() && a > 0.0) {
        return integrate_selected_event_piece(s, p, rates, h, piece_count, record_trace);
    }
    let g_l = next_down_nonnegative(g0);
    let g_u = next_up_nonnegative(g0);
    let t_l = next_down_nonnegative(g_l / a);
    let t_u = next_up_nonnegative(g_u / a);
    if t_l > h {
        let m_new = m + h * a;
        if m_new > cap {
            return Err(TrialFailure::NumericalSupportLimited.into());
        }
        let mut ordinary =
            integrate_selected_event_piece(s, p, rates, h, piece_count, record_trace)?;
        if ordinary.state.litter.total_water.as_kg_m2() == cap {
            let residual = (cap - m) - h * a;
            let scale =
                next_up_nonnegative(next_up_nonnegative(cap.abs() + m.abs()) + (h * a).abs());
            let certificate =
                event_root_certificate(scale, a, f64::from_bits(1), f64::from_bits(1));
            if !(residual.is_finite() && residual.abs() <= certificate) {
                return Err(TrialFailure::NumericalSupportLimited.into());
            }
            observe_capacity_contact(
                &mut ordinary,
                NativeGroundCapacityContact {
                    time_s: h,
                    bracket_lower_s: t_l,
                    bracket_upper_s: t_u,
                    residual_kg_m2: residual,
                    certificate_kg_m2: certificate,
                    capacity_kg_m2: cap,
                    initial_mass_kg_m2: m,
                    rate_kg_m2_s: a,
                    support_s: h,
                },
            )?;
        }
        return Ok(ordinary);
    }
    let tau = if t_u < h { g0 / a } else { h };
    if !(tau.is_finite() && tau > 0.0) {
        return Err(TrialFailure::NumericalSupportLimited.into());
    }
    let p_mass = tau * a;
    let residual = (cap - m) - p_mass;
    let scale = next_up_nonnegative(next_up_nonnegative(cap.abs() + m.abs()) + p_mass.abs());
    let certificate = event_root_certificate(scale, a, f64::from_bits(1), f64::from_bits(1));
    if !residual.is_finite() || residual.abs() > certificate {
        return Err(TrialFailure::NumericalSupportLimited.into());
    }
    let mut root = integrate_selected_event_piece_capacity(
        s,
        p,
        rates,
        tau,
        piece_count,
        Some(cap),
        record_trace,
    )?;
    let h_root = root.state.litter.enthalpy.as_j_m2();
    let (temperature, liquid, ice) = litter_inverse(h_root, cap, 0.0, p)?;
    root.state.litter = NativeGroundLitter {
        total_water: mass(cap)?,
        capacity_state: NativeGroundCapacityState::CapacityActive,
        liquid: mass(liquid)?,
        ice: mass(ice)?,
        enthalpy: energy(h_root)?,
        temperature: temp(temperature)?,
    };
    // Capacity roots likewise replace the Euler endpoint with the canonical
    // inverse state, which is the phase owner for the erosion admission.
    root.receipt.warm_zero_ice_witness = warm_zero_ice_piece(s, &root.state, p)?;
    observe_piece_event(&mut root, NativeGroundEventKey::LitterCapacity, tau)?;
    if tau == h {
        return Ok(root);
    }
    let mut tail = event_resolved_piece(
        &root.state,
        p,
        b,
        f,
        rain,
        h - tau,
        piece_count,
        record_trace,
    )
    .map_err(|failure| failure.prepend(root.pieces.clone(), root.journal.clone(), tau))?;
    shift_journal(&mut tail.journal, tau);
    for piece in &mut tail.pieces {
        piece.start_time_s += tau;
        if let Some(time) = piece.event_time_s {
            piece.event_time_s = Some(time + tau);
        }
        if let Some(contact) = &mut piece.capacity_contact {
            contact.time_s += tau;
        }
    }
    add(&mut root.receipt, &tail.receipt);
    root.pieces.extend(tail.pieces);
    root.journal.extend(tail.journal);
    root.state = tail.state;
    Ok(root)
}

fn event_priority(key: &NativeGroundEventKey) -> (u8, usize, u8) {
    match *key {
        NativeGroundEventKey::LitterFreezeTransition => (0, 0, 0),
        NativeGroundEventKey::LitterMeltTransition => (0, 0, 1),
        NativeGroundEventKey::SoilFreezeTransition { layer } => (0, layer + 1, 0),
        NativeGroundEventKey::SoilIceOnset { layer } => (0, layer + 1, 1),
        NativeGroundEventKey::LitterCapacity => (1, 0, 0),
    }
}
// Zero starts are disarmed. A departure establishes the outgoing strict interior,
// which automatically rearms this boundary for the next support. No state epsilon
// or artificial material store is used to implement that rule.
fn crosses(a: f64, b: f64) -> bool {
    a != 0.0 && (b == 0.0 || a.is_sign_positive() != b.is_sign_positive())
}
fn event_keys(
    pre: &NativeGroundState,
    post: &NativeGroundState,
    p: &NativeGroundParameters,
) -> Vec<NativeGroundEventKey> {
    let mut keys = Vec::new();
    let m0 = pre.litter.total_water.as_kg_m2();
    let m1 = post.litter.total_water.as_kg_m2();
    if m0 > 0.0 && m1 > 0.0 {
        if crosses(
            pre.litter.enthalpy.as_j_m2(),
            post.litter.enthalpy.as_j_m2(),
        ) {
            keys.push(NativeGroundEventKey::LitterFreezeTransition);
        }
        if crosses(
            pre.litter.enthalpy.as_j_m2() - LF * m0,
            post.litter.enthalpy.as_j_m2() - LF * m1,
        ) {
            keys.push(NativeGroundEventKey::LitterMeltTransition);
        }
    }
    let capacity = 1000.0 * 0.12 * p.litter_depth_m;
    if capacity - m0 > 0.0 && capacity - m1 <= 0.0 {
        keys.push(NativeGroundEventKey::LitterCapacity);
    }
    for (layer, initial) in pre.soil.iter().enumerate() {
        let a = initial.temperature.as_kelvin();
        let b = post.soil[layer].temperature.as_kelvin();
        if crosses(a - TF, b - TF) {
            keys.push(NativeGroundEventKey::SoilFreezeTransition { layer });
        }
        let m = initial.total_water.as_kg_m2();
        if m > 0.0 {
            let margin = |t: f64| {
                if t >= TF {
                    return 1.0;
                }
                let x = LF * (TF - t) / (9.80616 * t * p.soil_suction_m[layer]);
                (1000.0 * p.soil_depth_m[layer] * p.soil_porosity[layer]).ln()
                    - x.ln() / p.soil_b[layer]
                    - m.ln()
            };
            if crosses(margin(a), margin(b)) {
                keys.push(NativeGroundEventKey::SoilIceOnset { layer });
            }
        }
    }
    keys
}

fn shift_pieces(pieces: &mut [NativeGroundStepTrace], offset_s: f64) {
    for piece in pieces {
        piece.start_time_s += offset_s;
        if let Some(time_s) = piece.event_time_s {
            piece.event_time_s = Some(time_s + offset_s);
        }
        if let Some(contact) = &mut piece.capacity_contact {
            contact.time_s += offset_s;
        }
    }
}
fn shift_journal(pieces: &mut [PieceJournal], offset_s: f64) {
    for piece in pieces {
        piece.start_time_s += offset_s;
        if let Some(time) = piece.event_time_s {
            piece.event_time_s = Some(time + offset_s);
        }
        if let Some(contact) = &mut piece.capacity_contact {
            contact.time_s += offset_s;
        }
    }
}
fn journal_duration(pieces: &[PieceJournal]) -> f64 {
    pieces
        .iter()
        .map(|piece| piece.start_time_s + piece.dt_s)
        .fold(0.0, f64::max)
}
fn journal_event_keys(pieces: &[PieceJournal]) -> Vec<NativeGroundEventKey> {
    pieces
        .iter()
        .flat_map(|piece| piece.event_keys.iter().copied())
        .collect()
}
fn fine_journal_has_events(value: &FineTrial) -> bool {
    value
        .half
        .journal
        .iter()
        .chain(value.end.journal.iter())
        .any(|piece| !piece.event_keys.is_empty())
}

#[allow(clippy::float_cmp)] // Journal endpoint identity is represented-time identity, not a tolerance decision.
fn unresolved_endpoint_events(
    pre: &NativeGroundState,
    post: &NativeGroundState,
    p: &NativeGroundParameters,
    pieces: &[PieceJournal],
) -> Vec<NativeGroundEventKey> {
    let endpoint_s = journal_duration(pieces);
    event_keys(pre, post, p)
        .into_iter()
        .filter(|key| {
            // A journaled root suppresses only its own represented endpoint;
            // the same key may recur at a later endpoint in this fine chain.
            !pieces.iter().any(|piece| {
                // Capacity is a one-way Free -> Active transition; any
                // resolved capacity root in this map owns that occurrence.
                (*key == NativeGroundEventKey::LitterCapacity
                    && (piece.event_keys.contains(key) || piece.capacity_contact.is_some()))
                    || (piece.event_keys.contains(key) && piece.event_time_s == Some(endpoint_s))
            })
        })
        .collect()
}
#[cfg(test)]
fn fine_probe(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    h: f64,
) -> Result<FineOutcome, NativeGroundError> {
    fine_probe_with_trace(s, p, b, f, rain, h, true)
}
#[allow(clippy::too_many_lines)] // Fine halves and their failure-prefix chronology are one transaction.
#[allow(clippy::unnecessary_wraps)] // The caller's uniform typed probe interface reserves fallible admission.
fn fine_probe_with_trace(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    h: f64,
    record_trace: bool,
) -> Result<FineOutcome, NativeGroundError> {
    #[cfg(test)]
    TEST_WARM_VAPOR_OBSERVATION_ENABLED.with(|enabled| {
        if enabled.get() {
            TEST_WARM_VAPOR_OBSERVATIONS.with(|observations| {
                observations.borrow_mut().push(WarmVaporObservation {
                    es_hi: f64::NAN,
                    ell: f64::NAN,
                    qprime: f64::NAN,
                    rows: Vec::new(),
                    start_mass: Some(s.litter.total_water.as_kg_m2()),
                    step_s: Some(h),
                    limit: None,
                });
            });
        }
    });
    let half = match trial_with_trace(s, p, b, f, rain, h * 0.5, record_trace) {
        TrialOutcome::Complete(result) => result,
        TrialOutcome::WithdrawalSupportLimited(phase, journal, prefix_pieces) => {
            return Ok(FineOutcome::WithdrawalSupportLimited {
                phase,
                valid_prefix_s: journal_duration(&journal),
                prefix_events: journal_event_keys(&journal),
                prefix_pieces,
            });
        }
        TrialOutcome::ThermalSupportLimited(owner, boundary, journal, prefix_pieces) => {
            return Ok(FineOutcome::ThermalSupportLimited {
                owner,
                boundary,
                valid_prefix_s: journal_duration(&journal),
                prefix_events: journal_event_keys(&journal),
                prefix_pieces,
            });
        }
        TrialOutcome::BoundaryLimited(key, journal, prefix_pieces) => {
            return Ok(FineOutcome::BoundaryLimited {
                key,
                valid_prefix_s: journal_duration(&journal),
                prefix_events: journal_event_keys(&journal),
                prefix_pieces,
            });
        }
        TrialOutcome::NumericalSupportLimited(journal, prefix_pieces) => {
            return Ok(FineOutcome::NumericalSupportLimited {
                valid_prefix_s: journal_duration(&journal),
                prefix_events: journal_event_keys(&journal),
                prefix_pieces,
            });
        }
        TrialOutcome::GuardFailure(error, journal, prefix_pieces) => {
            return Ok(FineOutcome::GuardFailure {
                error,
                valid_prefix_s: journal_duration(&journal),
                prefix_events: journal_event_keys(&journal),
                prefix_pieces,
            });
        }
    };
    #[cfg(test)]
    if TEST_LATE_FINE_NUMERICAL_FAILURE.with(|flag| flag.replace(false)) {
        return Ok(FineOutcome::NumericalSupportLimited {
            valid_prefix_s: h * 0.5,
            prefix_events: journal_event_keys(&half.journal),
            prefix_pieces: half.pieces.clone(),
        });
    }
    #[cfg(test)]
    TEST_WARM_VAPOR_OBSERVATION_ENABLED.with(|enabled| {
        if enabled.get() {
            TEST_WARM_VAPOR_OBSERVATIONS.with(|observations| {
                observations.borrow_mut().push(WarmVaporObservation {
                    es_hi: f64::NAN,
                    ell: f64::NAN,
                    qprime: f64::NAN,
                    rows: Vec::new(),
                    start_mass: Some(half.state.litter.total_water.as_kg_m2()),
                    step_s: Some(h * 0.5),
                    limit: None,
                });
            });
        }
    });
    let end = match trial_with_trace(&half.state, p, b, f, rain, h * 0.5, record_trace) {
        TrialOutcome::Complete(result) => result,
        TrialOutcome::WithdrawalSupportLimited(phase, mut journal, prefix_pieces) => {
            let mut prefix = half.pieces.clone();
            shift_journal(&mut journal, h * 0.5);
            let mut prefix_journal = half.journal.clone();
            prefix_journal.extend(journal);
            let mut later = prefix_pieces;
            shift_pieces(&mut later, h * 0.5);
            prefix.extend(later);
            return Ok(FineOutcome::WithdrawalSupportLimited {
                phase,
                valid_prefix_s: journal_duration(&prefix_journal),
                prefix_events: journal_event_keys(&prefix_journal),
                prefix_pieces: prefix,
            });
        }
        TrialOutcome::ThermalSupportLimited(owner, boundary, mut journal, prefix_pieces) => {
            let mut prefix = half.pieces.clone();
            shift_journal(&mut journal, h * 0.5);
            let mut prefix_journal = half.journal.clone();
            prefix_journal.extend(journal);
            let mut later = prefix_pieces;
            shift_pieces(&mut later, h * 0.5);
            prefix.extend(later);
            return Ok(FineOutcome::ThermalSupportLimited {
                owner,
                boundary,
                valid_prefix_s: journal_duration(&prefix_journal),
                prefix_events: journal_event_keys(&prefix_journal),
                prefix_pieces: prefix,
            });
        }
        TrialOutcome::BoundaryLimited(key, mut journal, prefix_pieces) => {
            let mut prefix = half.pieces.clone();
            shift_journal(&mut journal, h * 0.5);
            let mut prefix_journal = half.journal.clone();
            prefix_journal.extend(journal);
            let mut later = prefix_pieces;
            shift_pieces(&mut later, h * 0.5);
            prefix.extend(later);
            return Ok(FineOutcome::BoundaryLimited {
                key,
                valid_prefix_s: journal_duration(&prefix_journal),
                prefix_events: journal_event_keys(&prefix_journal),
                prefix_pieces: prefix,
            });
        }
        TrialOutcome::NumericalSupportLimited(mut journal, prefix_pieces) => {
            let mut prefix = half.pieces.clone();
            shift_journal(&mut journal, h * 0.5);
            let mut prefix_journal = half.journal.clone();
            prefix_journal.extend(journal);
            let mut later = prefix_pieces;
            shift_pieces(&mut later, h * 0.5);
            prefix.extend(later);
            return Ok(FineOutcome::NumericalSupportLimited {
                valid_prefix_s: journal_duration(&prefix_journal),
                prefix_events: journal_event_keys(&prefix_journal),
                prefix_pieces: prefix,
            });
        }
        TrialOutcome::GuardFailure(error, mut journal, prefix_pieces) => {
            let mut prefix = half.pieces.clone();
            shift_journal(&mut journal, h * 0.5);
            let mut prefix_journal = half.journal.clone();
            prefix_journal.extend(journal);
            let mut later = prefix_pieces;
            shift_pieces(&mut later, h * 0.5);
            prefix.extend(later);
            return Ok(FineOutcome::GuardFailure {
                error,
                valid_prefix_s: journal_duration(&prefix_journal),
                prefix_events: journal_event_keys(&prefix_journal),
                prefix_pieces: prefix,
            });
        }
    };
    let mut half = half;
    let mut end = end;
    let first_events = unresolved_endpoint_events(s, &half.state, p, &half.journal);
    let second_events = unresolved_endpoint_events(&half.state, &end.state, p, &end.journal);
    let mut events = first_events.clone();
    events.extend(second_events.clone());
    events.sort_by_key(event_priority);
    // Ordinary caloric events are selected by the outer fine/localization
    // controller, rather than recreated from an elementary endpoint.  Record
    // them on the actual accepted half-piece; internal capacity/H0 roots have
    // already recorded their own piece-local observation.
    if !first_events.is_empty() {
        if let Some(piece) = half.journal.last_mut() {
            piece.event_keys.extend(first_events.clone());
            piece.event_time_s = Some(h * 0.5);
        }
        if let Some(piece) = half.pieces.last_mut() {
            piece.event_keys.extend(first_events);
            piece.event_time_s = Some(h * 0.5);
        }
    }
    if !second_events.is_empty() {
        if let Some(piece) = end.journal.last_mut() {
            piece.event_keys.extend(second_events.clone());
            piece.event_time_s = Some(h * 0.5);
        }
        if let Some(piece) = end.pieces.last_mut() {
            piece.event_keys.extend(second_events);
            piece.event_time_s = Some(h * 0.5);
        }
    }
    Ok(FineOutcome::Complete(Box::new(FineTrial {
        half,
        end,
        events,
    })))
}
#[cfg(test)]
fn localize_boundary(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    upper: f64,
) -> Result<Localized, NativeGroundError> {
    localize_boundary_with_trace(s, p, b, f, rain, upper, true)
}
#[allow(clippy::too_many_lines)]
fn localize_boundary_with_trace(
    s: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    upper: f64,
    record_trace: bool,
) -> Result<Localized, NativeGroundError> {
    // Both late physical and numerical outcomes retain one prefix shape.
    let mut lo = 0.0;
    let mut hi = upper;
    // A valid prefix from the original trajectory is only an optimization hint:
    // re-evaluate the complete fine pair there before treating it as a bracket.
    #[allow(clippy::collapsible_match)]
    match fine_probe_with_trace(s, p, b, f, rain, upper, record_trace)? {
        FineOutcome::BoundaryLimited {
            valid_prefix_s,
            prefix_events,
            prefix_pieces,
            ..
        }
        | FineOutcome::NumericalSupportLimited {
            valid_prefix_s,
            prefix_events,
            prefix_pieces,
            ..
        }
        | FineOutcome::WithdrawalSupportLimited {
            valid_prefix_s,
            prefix_events,
            prefix_pieces,
            ..
        }
        | FineOutcome::ThermalSupportLimited {
            valid_prefix_s,
            prefix_events,
            prefix_pieces,
            ..
        }
        | FineOutcome::GuardFailure {
            valid_prefix_s,
            prefix_events,
            prefix_pieces,
            ..
        } => {
            // The prefix is retained for the outer localization transaction;
            // it is intentionally not published unless the final fine replay
            // is accepted.
            if valid_prefix_s > 0.0 {
                if let FineOutcome::Complete(prefix) =
                    fine_probe_with_trace(s, p, b, f, rain, valid_prefix_s, record_trace)?
                {
                    if fine_journal_has_events(&prefix) {
                        return Ok(Localized::Complete(valid_prefix_s, prefix));
                    }
                    if prefix.events.is_empty() {
                        lo = valid_prefix_s;
                    }
                }
            }
            let _ = (prefix_events, prefix_pieces);
        }
        FineOutcome::Complete(_) => {}
    }
    for _ in 0..64 {
        if hi - lo <= 1e-6 {
            break;
        }
        let mid = (lo + hi) * 0.5;
        match fine_probe_with_trace(s, p, b, f, rain, mid, record_trace)? {
            FineOutcome::Complete(value)
                if value.events.is_empty() && !fine_journal_has_events(&value) =>
            {
                lo = mid;
            }
            FineOutcome::Complete(_) | FineOutcome::BoundaryLimited { .. } => hi = mid,
            FineOutcome::WithdrawalSupportLimited {
                phase,
                valid_prefix_s,
                prefix_events,
                prefix_pieces,
            } => {
                if valid_prefix_s > 0.0 && !prefix_events.is_empty() {
                    if let FineOutcome::Complete(prefix) =
                        fine_probe_with_trace(s, p, b, f, rain, valid_prefix_s, record_trace)?
                    {
                        if fine_journal_has_events(&prefix) {
                            return Ok(Localized::Complete(valid_prefix_s, prefix));
                        }
                    }
                }
                let _ = prefix_pieces;
                let _ = phase;
                return Ok(Localized::WithdrawalSupportLimited);
            }
            FineOutcome::ThermalSupportLimited {
                owner,
                boundary,
                valid_prefix_s,
                prefix_events,
                prefix_pieces,
            } => {
                if valid_prefix_s > 0.0 && !prefix_events.is_empty() {
                    if let FineOutcome::Complete(prefix) =
                        fine_probe_with_trace(s, p, b, f, rain, valid_prefix_s, record_trace)?
                    {
                        if fine_journal_has_events(&prefix) {
                            return Ok(Localized::Complete(valid_prefix_s, prefix));
                        }
                    }
                }
                let _ = prefix_pieces;
                let _ = (owner, boundary);
                return Ok(Localized::ThermalSupportLimited);
            }
            FineOutcome::NumericalSupportLimited {
                valid_prefix_s,
                prefix_events,
                prefix_pieces,
            } => {
                if valid_prefix_s > 0.0 && !prefix_events.is_empty() {
                    if let FineOutcome::Complete(prefix) =
                        fine_probe_with_trace(s, p, b, f, rain, valid_prefix_s, record_trace)?
                    {
                        if fine_journal_has_events(&prefix) {
                            return Ok(Localized::Complete(valid_prefix_s, prefix));
                        }
                    }
                }
                let _ = prefix_pieces;
                return Ok(Localized::NumericalSupportLimited);
            }
            FineOutcome::GuardFailure {
                error,
                valid_prefix_s,
                prefix_events,
                prefix_pieces,
            } => {
                if valid_prefix_s > 0.0
                    && (!prefix_events.is_empty()
                        || prefix_pieces
                            .iter()
                            .any(|piece| !piece.event_keys.is_empty()))
                {
                    if let FineOutcome::Complete(prefix) =
                        fine_probe_with_trace(s, p, b, f, rain, valid_prefix_s, record_trace)?
                    {
                        let journaled_event = prefix
                            .half
                            .journal
                            .iter()
                            .chain(prefix.end.journal.iter())
                            .any(|piece| !piece.event_keys.is_empty());
                        if journaled_event {
                            return Ok(Localized::Complete(valid_prefix_s, prefix));
                        }
                    }
                }
                return Err(error);
            }
        }
    }
    if hi - lo > 1e-6 || hi < 1e-9 {
        return Err(NativeGroundError::Numerical("fine event localization"));
    }
    // Commit the admissible crossed endpoint, never a pre-event lower endpoint
    // mislabeled as a physical event. No invalid raw state is inverted here.
    match fine_probe_with_trace(s, p, b, f, rain, hi, record_trace)? {
        FineOutcome::Complete(value)
            if !value.events.is_empty() || fine_journal_has_events(&value) =>
        {
            Ok(Localized::Complete(hi, value))
        }
        FineOutcome::BoundaryLimited {
            key: NativeGroundEventKey::LitterCapacity,
            ..
        } => Err(NativeGroundError::Unsupported(
            "receiverless capacity overflow",
        )),
        FineOutcome::NumericalSupportLimited { .. } => Ok(Localized::NumericalSupportLimited),
        _ => Err(NativeGroundError::Numerical("no admissible event endpoint")),
    }
}
/// Crate-local receipt validator reused by Direct's daily custody boundary.
/// It retains the canonical uncancelled M/W/I/H reconstruction; callers do
/// not recreate endpoint or rate-derived arithmetic.
pub(crate) fn closure(
    pre: &NativeGroundState,
    post: &NativeGroundState,
    p: &NativeGroundParameters,
    r: &NativeGroundReceipt,
) -> Result<(), NativeGroundError> {
    if r.snow_contact_out != 0.0 {
        return Err(NativeGroundError::Invalid("snow contact on bare receipt"));
    }
    thermal_closure(pre, post, p, r)
}

#[allow(clippy::too_many_lines)] // Conservation reconstruction is intentionally one auditable sequence.
pub(crate) fn thermal_closure(
    pre: &NativeGroundState,
    post: &NativeGroundState,
    p: &NativeGroundParameters,
    r: &NativeGroundReceipt,
) -> Result<(), NativeGroundError> {
    thermal_closure_view(pre, post, p, r.into())
}

#[allow(clippy::too_many_lines)] // Conservation reconstruction is intentionally one auditable sequence.
fn thermal_closure_view(
    pre: &NativeGroundState,
    post: &NativeGroundState,
    p: &NativeGroundParameters,
    r: NativeGroundPhysicalOperandView<'_>,
) -> Result<(), NativeGroundError> {
    if r.energy_ownership != NativeGroundEnergyOwnership::SeparateLitter {
        return Err(NativeGroundError::Conservation(
            "ordinary closure energy ownership",
        ));
    }
    if pre.soil.len() != post.soil.len()
        || r.soil_melt.len() != pre.soil.len()
        || r.soil_freeze.len() != pre.soil.len()
        || r.internal_owner_debits.len() != pre.soil.len().saturating_sub(1)
        || r.internal_receiver_credits.len() != pre.soil.len().saturating_sub(1)
    {
        return Err(NativeGroundError::Invalid(
            "native ground physical operand shape",
        ));
    }
    for value in [
        r.snow_contact_out,
        r.q_sw,
        r.q_lw,
        r.sensible,
        r.top_litter_debit,
        r.top_soil_credit,
    ]
    .into_iter()
    .chain(r.internal_owner_debits.iter().copied())
    .chain(r.internal_receiver_credits.iter().copied())
    .chain(r.soil_melt.iter().copied())
    .chain(r.soil_freeze.iter().copied())
    {
        if !value.is_finite() {
            return Err(NativeGroundError::Invalid(
                "native ground physical operand domain",
            ));
        }
    }
    for value in [
        r.ledger.liquid_in,
        r.ledger.liquid_out,
        r.ledger.rain_mass_in,
        r.ledger.ice_in,
        r.ledger.ice_out,
        r.ledger.melt,
        r.ledger.freeze,
        r.ledger.vapor_energy_in,
        r.ledger.vapor_energy_out,
        r.ledger.liquid_energy_in,
        r.ledger.liquid_energy_out,
        r.ledger.rain_energy_in,
        r.ledger.ice_energy_in,
        r.ledger.ice_energy_out,
        r.ledger.drain_mass_out,
        r.ledger.drain_energy_out,
        r.ledger.inward_snow_drain_mass,
        r.ledger.inward_snow_drain_energy,
    ] {
        if !value.is_finite() {
            return Err(NativeGroundError::Invalid(
                "native ground physical operand domain",
            ));
        }
    }
    let mass_ok = |residual: f64, operands: &[f64]| {
        residual.abs() <= 1e-9 + 1e-8 * operands.iter().map(|x| x.abs()).sum::<f64>()
    };
    let energy_ok = |residual: f64, operands: &[f64]| {
        residual.abs() <= 1e-6 + 1e-8 * operands.iter().map(|x| x.abs()).sum::<f64>()
    };
    let mw = post.litter.liquid.as_kg_m2()
        - pre.litter.liquid.as_kg_m2()
        - r.ledger.liquid_in
        - r.ledger.inward_snow_drain_mass
        - r.ledger.rain_mass_in
        + r.ledger.liquid_out
        + r.ledger.drain_mass_out
        - r.ledger.melt
        + r.ledger.freeze;
    let mi = post.litter.ice.as_kg_m2() - pre.litter.ice.as_kg_m2() - r.ledger.ice_in
        + r.ledger.ice_out
        + r.ledger.melt
        - r.ledger.freeze;
    let litter_energy =
        (post.litter.enthalpy.as_j_m2() - pre.litter.enthalpy.as_j_m2()) - r.q_sw - r.q_lw
            + r.sensible
            + r.snow_contact_out
            + r.top_litter_debit
            - r.ledger.liquid_energy_in
            - r.ledger.inward_snow_drain_energy
            - r.ledger.rain_energy_in
            + r.ledger.liquid_energy_out
            - r.ledger.ice_energy_in
            + r.ledger.ice_energy_out
            + r.ledger.drain_energy_out;
    if !mass_ok(
        mw,
        &[
            post.litter.liquid.as_kg_m2(),
            pre.litter.liquid.as_kg_m2(),
            r.ledger.liquid_in,
            r.ledger.inward_snow_drain_mass,
            r.ledger.rain_mass_in,
            r.ledger.liquid_out,
            r.ledger.drain_mass_out,
            r.ledger.melt,
            r.ledger.freeze,
        ],
    ) || !mass_ok(
        mi,
        &[
            post.litter.ice.as_kg_m2(),
            pre.litter.ice.as_kg_m2(),
            r.ledger.ice_in,
            r.ledger.ice_out,
            r.ledger.melt,
            r.ledger.freeze,
        ],
    ) || !energy_ok(
        litter_energy,
        &[
            post.litter.enthalpy.as_j_m2(),
            pre.litter.enthalpy.as_j_m2(),
            r.q_sw,
            r.q_lw,
            r.sensible,
            r.snow_contact_out,
            r.top_litter_debit,
            r.ledger.liquid_energy_in,
            r.ledger.inward_snow_drain_energy,
            r.ledger.rain_energy_in,
            r.ledger.liquid_energy_out,
            r.ledger.ice_energy_in,
            r.ledger.ice_energy_out,
            r.ledger.drain_energy_out,
        ],
    ) || (r.ledger.vapor_energy_in - r.ledger.liquid_energy_in - r.ledger.ice_energy_in).abs()
        > 1e-6
        || (r.ledger.vapor_energy_out - r.ledger.liquid_energy_out - r.ledger.ice_energy_out).abs()
            > 1e-6
        || !energy_ok(
            r.top_litter_debit + r.top_soil_credit,
            &[r.top_litter_debit, r.top_soil_credit],
        )
    {
        Err(NativeGroundError::Conservation(
            "native ground uncancelled closure",
        ))?;
    }
    for i in 0..pre.soil.len() {
        let (pre_w, pre_i, _) = soil_phase(
            pre.soil[i].temperature.as_kelvin(),
            pre.soil[i].total_water.as_kg_m2(),
            p,
            i,
        )?;
        let (post_w, post_i, _) = soil_phase(
            post.soil[i].temperature.as_kelvin(),
            post.soil[i].total_water.as_kg_m2(),
            p,
            i,
        )?;
        let melt = r.soil_melt[i];
        let freeze = r.soil_freeze[i];
        let incoming = if i == 0 {
            -r.top_soil_credit
        } else {
            -r.internal_receiver_credits[i - 1]
        };
        let outgoing = if i < r.internal_owner_debits.len() {
            r.internal_owner_debits[i]
        } else {
            0.0
        };
        let soil_energy = (post.soil[i].enthalpy.as_j_m2() - pre.soil[i].enthalpy.as_j_m2())
            - incoming
            + outgoing;
        if !mass_ok(
            post.soil[i].total_water.as_kg_m2() - pre.soil[i].total_water.as_kg_m2(),
            &[
                post.soil[i].total_water.as_kg_m2(),
                pre.soil[i].total_water.as_kg_m2(),
            ],
        ) || !mass_ok(
            (post_w - pre_w) - melt + freeze,
            &[post_w, pre_w, melt, freeze],
        ) || !mass_ok(
            (post_i - pre_i) + melt - freeze,
            &[post_i, pre_i, melt, freeze],
        ) || !energy_ok(
            soil_energy,
            &[
                post.soil[i].enthalpy.as_j_m2(),
                pre.soil[i].enthalpy.as_j_m2(),
                incoming,
                outgoing,
            ],
        ) {
            return Err(NativeGroundError::Conservation("soil owner closure"));
        }
    }
    for i in 0..r.internal_owner_debits.len() {
        if !energy_ok(
            r.internal_owner_debits[i] + r.internal_receiver_credits[i],
            &[r.internal_owner_debits[i], r.internal_receiver_credits[i]],
        ) {
            return Err(NativeGroundError::Conservation("internal face closure"));
        }
    }
    let pre_h =
        pre.litter.enthalpy.as_j_m2() + pre.soil.iter().map(|x| x.enthalpy.as_j_m2()).sum::<f64>();
    let post_h = post.litter.enthalpy.as_j_m2()
        + post.soil.iter().map(|x| x.enthalpy.as_j_m2()).sum::<f64>();
    let internal_signed = r.top_litter_debit
        + r.top_soil_credit
        + r.internal_owner_debits.iter().sum::<f64>()
        + r.internal_receiver_credits.iter().sum::<f64>();
    let system = (post_h - pre_h) - r.q_sw - r.q_lw + r.sensible + r.snow_contact_out
        - r.ledger.liquid_energy_in
        - r.ledger.inward_snow_drain_energy
        - r.ledger.rain_energy_in
        + r.ledger.liquid_energy_out
        - r.ledger.ice_energy_in
        + r.ledger.ice_energy_out
        + r.ledger.drain_energy_out
        + internal_signed;
    let mut system_operands = vec![
        pre.litter.enthalpy.as_j_m2(),
        post.litter.enthalpy.as_j_m2(),
        r.q_sw,
        r.q_lw,
        r.sensible,
        r.snow_contact_out,
        r.ledger.liquid_energy_in,
        r.ledger.inward_snow_drain_energy,
        r.ledger.rain_energy_in,
        r.ledger.liquid_energy_out,
        r.ledger.ice_energy_in,
        r.ledger.ice_energy_out,
        r.ledger.drain_energy_out,
        r.top_litter_debit,
        r.top_soil_credit,
    ];
    for i in 0..pre.soil.len() {
        system_operands.push(pre.soil[i].enthalpy.as_j_m2());
        system_operands.push(post.soil[i].enthalpy.as_j_m2());
    }
    system_operands.extend(r.internal_owner_debits.iter());
    system_operands.extend(r.internal_receiver_credits.iter());
    let system_m = post.litter.total_water.as_kg_m2()
        - pre.litter.total_water.as_kg_m2()
        - r.ledger.liquid_in
        - r.ledger.inward_snow_drain_mass
        - r.ledger.rain_mass_in
        + r.ledger.liquid_out
        - r.ledger.ice_in
        + r.ledger.ice_out
        + r.ledger.drain_mass_out;
    let mut mass_operands = vec![
        post.litter.total_water.as_kg_m2(),
        pre.litter.total_water.as_kg_m2(),
        r.ledger.liquid_in,
        r.ledger.inward_snow_drain_mass,
        r.ledger.rain_mass_in,
        r.ledger.liquid_out,
        r.ledger.ice_in,
        r.ledger.ice_out,
        r.ledger.drain_mass_out,
    ];
    let mut system_m = system_m;
    for i in 0..pre.soil.len() {
        system_m += post.soil[i].total_water.as_kg_m2() - pre.soil[i].total_water.as_kg_m2();
        mass_operands.push(post.soil[i].total_water.as_kg_m2());
        mass_operands.push(pre.soil[i].total_water.as_kg_m2());
    }
    if !mass_ok(system_m, &mass_operands) || !energy_ok(system, &system_operands) {
        return Err(NativeGroundError::Conservation("system closure"));
    }
    Ok(())
}
fn scaled_delta(a: f64, b: f64, absolute: f64, relative: f64) -> f64 {
    (a - b).abs() / (absolute + relative * a.abs().max(b.abs()))
}
fn lte(
    coarse: &NativeGroundState,
    fine: &NativeGroundState,
    p: &NativeGroundParameters,
    cr: &NativeGroundReceipt,
    fr: &NativeGroundReceipt,
    profile: NativeGroundNumericalProfile,
) -> Result<f64, NativeGroundError> {
    let mut worst = 0.0_f64;
    macro_rules! mass {
        ($a:expr,$b:expr) => {
            worst = worst.max(scaled_delta($a, $b, profile.mass_abs, profile.relative));
        };
    }
    macro_rules! energy {
        ($a:expr,$b:expr) => {
            worst = worst.max(scaled_delta($a, $b, profile.energy_abs, profile.relative));
        };
    }
    mass!(
        coarse.litter.liquid.as_kg_m2(),
        fine.litter.liquid.as_kg_m2()
    );
    mass!(coarse.litter.ice.as_kg_m2(), fine.litter.ice.as_kg_m2());
    energy!(
        coarse.litter.enthalpy.as_j_m2(),
        fine.litter.enthalpy.as_j_m2()
    );
    for i in 0..fine.soil.len() {
        mass!(
            coarse.soil[i].total_water.as_kg_m2(),
            fine.soil[i].total_water.as_kg_m2()
        );
        energy!(
            coarse.soil[i].enthalpy.as_j_m2(),
            fine.soil[i].enthalpy.as_j_m2()
        );
        let (coarse_w, coarse_i, _) = soil_phase(
            coarse.soil[i].temperature.as_kelvin(),
            coarse.soil[i].total_water.as_kg_m2(),
            p,
            i,
        )?;
        let (fine_w, fine_i, _) = soil_phase(
            fine.soil[i].temperature.as_kelvin(),
            fine.soil[i].total_water.as_kg_m2(),
            p,
            i,
        )?;
        mass!(coarse_w, fine_w);
        mass!(coarse_i, fine_i);
    }
    for (a, b) in [
        (cr.ledger.liquid_in, fr.ledger.liquid_in),
        (cr.ledger.liquid_out, fr.ledger.liquid_out),
        (cr.ledger.rain_mass_in, fr.ledger.rain_mass_in),
        (cr.ledger.ice_in, fr.ledger.ice_in),
        (cr.ledger.ice_out, fr.ledger.ice_out),
        (cr.ledger.drain_mass_out, fr.ledger.drain_mass_out),
    ] {
        mass!(a, b);
    }
    for (a, b) in [
        (cr.q_sw, fr.q_sw),
        (cr.q_lw, fr.q_lw),
        (cr.sensible, fr.sensible),
        (cr.top_conduction, fr.top_conduction),
        (cr.ledger.liquid_energy_in, fr.ledger.liquid_energy_in),
        (cr.ledger.liquid_energy_out, fr.ledger.liquid_energy_out),
        (cr.ledger.rain_energy_in, fr.ledger.rain_energy_in),
        (cr.ledger.ice_energy_in, fr.ledger.ice_energy_in),
        (cr.ledger.ice_energy_out, fr.ledger.ice_energy_out),
        (cr.ledger.drain_energy_out, fr.ledger.drain_energy_out),
    ] {
        energy!(a, b);
    }
    Ok(worst)
}
#[allow(clippy::float_cmp)] // SC-NATIVEGROUND v10 tags capacity only at exact represented M=B.
impl NativeGroundState {
    /// Validate the complete native state and its caloric projection.
    ///
    /// # Errors
    /// Returns NG-E-001 for invalid geometry, phase, temperature, or caloric state.
    pub fn validate(&self, p: &NativeGroundParameters) -> Result<(), NativeGroundError> {
        p.validate(self.soil.len())?;
        let m = self.litter.total_water.as_kg_m2();
        let w = self.litter.liquid.as_kg_m2();
        let ice = self.litter.ice.as_kg_m2();
        let h = self.litter.enthalpy.as_j_m2();
        let t = self.litter.temperature.as_kelvin();
        let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
        let capacity = 1000.0 * 0.12 * p.litter_depth_m;
        if !cd.is_finite()
            || cd <= 0.0
            || !capacity.is_finite()
            || capacity <= 0.0
            || !(250.0..=320.0).contains(&t)
            || !h.is_finite()
            || !w.is_finite()
            || !ice.is_finite()
            || w < 0.0
            || ice < 0.0
            || m > capacity
            || (self.litter.capacity_state == NativeGroundCapacityState::CapacityActive
                && m != capacity)
            || (self.litter.capacity_state == NativeGroundCapacityState::Free && m >= capacity)
            || (t < TF && w > 0.0)
            || (t > TF && ice > 0.0)
        {
            return Err(NativeGroundError::Invalid("litter state domain"));
        }
        let cache_error = (w + ice - m).abs();
        let cache_bound = cache_certificate_bound(m);
        let terms = [cd * (t - TF), ice * CI * (t - TF), w * (LF + CW * (t - TF))];
        let expected: f64 = terms.iter().sum();
        let scale = h.abs() + terms.iter().map(|x| x.abs()).sum::<f64>();
        if cache_error > cache_bound {
            return Err(NativeGroundError::Numerical("litter cache certificate"));
        }
        if !expected.is_finite() || (expected - h).abs() > 1e-6 + 1e-8 * scale {
            return Err(NativeGroundError::Invalid("litter caloric consistency"));
        }
        for (i, x) in self.soil.iter().enumerate() {
            let t = x.temperature.as_kelvin();
            let m = x.total_water.as_kg_m2();
            let h = x.enthalpy.as_j_m2();
            if !(250.0..=320.0).contains(&t) || !m.is_finite() || m < 0.0 || !h.is_finite() {
                return Err(NativeGroundError::Invalid("soil state domain"));
            }
            let (w, ice, expected) = soil_phase(t, m, p, i)?;
            k_soil(t, w, ice, p, i)?;
            let cd = p.soil_depth_m[i]
                * (1.0 - p.soil_porosity[i])
                * p.soil_solid_heat_capacity_j_m3_k[i];
            let scale = (cd * (t - TF)).abs()
                + (ice * CI * (t - TF)).abs()
                + (w * (LF + CW * (t - TF))).abs()
                + h.abs();
            if !cd.is_finite()
                || cd <= 0.0
                || !expected.is_finite()
                || (expected - h).abs() > 1e-6_f64.max(1e-12 * scale)
            {
                return Err(NativeGroundError::Invalid("soil caloric consistency"));
            }
        }
        Ok(())
    }
}

/// Projects raw litter and soil caloric stores to a validated native-ground state.
///
/// # Errors
/// Returns the native typed error when dimensions or the authoritative inversion
/// domain is invalid.
#[allow(clippy::float_cmp)] // Legacy import classifies exact represented source mass once.
pub fn project_native_ground_seed(
    p: &NativeGroundParameters,
    seed: &NativeGroundSeed,
) -> Result<NativeGroundState, NativeGroundError> {
    if seed.soil_total_water.len() != seed.soil_enthalpy.len() {
        return Err(NativeGroundError::Invalid("soil seed dimensions"));
    }
    p.validate(seed.soil_total_water.len())?;
    let (litter_t, litter_w, litter_i) = litter_inverse(
        seed.litter_enthalpy.as_j_m2(),
        seed.litter_raw_liquid.as_kg_m2(),
        seed.litter_raw_ice.as_kg_m2(),
        p,
    )?;
    let mut soil = Vec::with_capacity(seed.soil_total_water.len());
    for i in 0..seed.soil_total_water.len() {
        let total_water = seed.soil_total_water[i];
        let enthalpy = seed.soil_enthalpy[i];
        let (temperature, _, _) = soil_inverse(enthalpy.as_j_m2(), total_water.as_kg_m2(), p, i)?;
        soil.push(NativeGroundSoilLayer {
            total_water,
            enthalpy,
            temperature: temp(temperature)?,
        });
    }
    let litter_mass = seed.litter_raw_liquid.as_kg_m2() + seed.litter_raw_ice.as_kg_m2();
    let litter_capacity = 1000.0 * 0.12 * p.litter_depth_m;
    let state = NativeGroundState {
        litter: NativeGroundLitter {
            // Legacy W/I are admitted once, then canonical M owns subsequent mass.
            total_water: mass(litter_mass)?,
            capacity_state: if litter_mass == litter_capacity {
                NativeGroundCapacityState::CapacityActive
            } else {
                NativeGroundCapacityState::Free
            },
            liquid: mass(litter_w)?,
            ice: mass(litter_i)?,
            enthalpy: seed.litter_enthalpy,
            temperature: temp(litter_t)?,
        },
        soil,
    };
    state.validate(p)?;
    Ok(state)
}

/// Projects a checked mass-and-temperature seed through the canonical calorics.
pub fn project_native_ground_mass_temperature_seed(
    p: &NativeGroundParameters,
    seed: &NativeGroundMassTemperatureSeed,
) -> Result<NativeGroundState, NativeGroundError> {
    if seed.soil_total_water.len() != seed.soil_temperature.len() {
        return Err(NativeGroundError::Invalid("soil seed dimensions"));
    }
    p.validate(seed.soil_total_water.len())?;
    let litter_total = seed.litter_total_water.as_kg_m2();
    let litter_t = seed.litter_temperature.as_kelvin();
    let liquid_fraction = if litter_t < TF {
        0.0
    } else if litter_t > TF {
        1.0
    } else {
        seed.litter_liquid_fraction_at_freezing
            .ok_or(NativeGroundError::Invalid("litter freezing phase fraction"))?
    };
    if !liquid_fraction.is_finite() || !(0.0..=1.0).contains(&liquid_fraction) {
        return Err(NativeGroundError::Invalid("litter liquid fraction"));
    }
    let litter_w = litter_total * liquid_fraction;
    let litter_i = litter_total - litter_w;
    let dry_capacity =
        p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
    let litter_h = dry_capacity * (litter_t - TF)
        + litter_i * CI * (litter_t - TF)
        + litter_w * (LF + CW * (litter_t - TF));
    let soil_enthalpy = seed
        .soil_total_water
        .iter()
        .zip(&seed.soil_temperature)
        .enumerate()
        .map(|(i, (total, temperature))| {
            soil_phase(temperature.as_kelvin(), total.as_kg_m2(), p, i)
                .and_then(|(_, _, enthalpy)| energy(enthalpy))
        })
        .collect::<Result<Vec<_>, _>>()?;
    project_native_ground_seed(
        p,
        &NativeGroundSeed {
            litter_enthalpy: energy(litter_h)?,
            litter_raw_liquid: mass(litter_w)?,
            litter_raw_ice: mass(litter_i)?,
            soil_total_water: seed.soil_total_water.clone(),
            soil_enthalpy,
        },
    )
}

/// Derives canonical liquid and ice phase stores from persistent soil state.
pub fn project_native_ground_soil_phases(
    state: &NativeGroundState,
    p: &NativeGroundParameters,
) -> Result<Vec<NativeGroundSoilPhase>, NativeGroundError> {
    state.validate(p)?;
    state
        .soil
        .iter()
        .enumerate()
        .map(|(i, layer)| {
            let (liquid, ice, _) = soil_phase(
                layer.temperature.as_kelvin(),
                layer.total_water.as_kg_m2(),
                p,
                i,
            )?;
            Ok(NativeGroundSoilPhase {
                liquid: mass(liquid)?,
                ice: mass(ice)?,
            })
        })
        .collect()
}
fn validate_pretrial(
    state: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
) -> Result<(), NativeGroundError> {
    state.validate(p)?;
    validate_boundary_forcing_domain(b, f)?;
    conductance(b)?;
    qsat(state.litter.temperature.as_kelvin(), b.pressure_pa, false)?;
    qsat(state.litter.temperature.as_kelvin(), b.pressure_pa, true)?;
    Ok(())
}

/// Read-only canonical boundary/forcing-domain admission used before proposal.
pub fn validate_boundary_forcing_domain(
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
) -> Result<(), NativeGroundError> {
    let values = [
        b.pai,
        b.pressure_pa,
        b.wind_m_s,
        b.reference_height_m,
        b.displacement_m,
        b.momentum_roughness_m,
        b.ground_roughness_m,
        b.vis_albedo,
        b.nir_albedo,
        b.emissivity,
        f.specific_humidity_kg_kg,
        f.sw_direct_vis_w_m2,
        f.sw_diffuse_vis_w_m2,
        f.sw_direct_nir_w_m2,
        f.sw_diffuse_nir_w_m2,
        f.lw_down_w_m2,
        f.rain_kg_m2_s,
        f.ground_snow_kg_m2,
        f.boundary_temperature.as_kelvin(),
    ];
    if values.iter().any(|x| !x.is_finite())
        || b.pai < 0.0
        || b.pressure_pa <= 0.0
        || !(0.0..=1.0).contains(&b.vis_albedo)
        || !(0.0..=1.0).contains(&b.nir_albedo)
        || !(0.0..=1.0).contains(&b.emissivity)
        || !(0.0..1.0).contains(&f.specific_humidity_kg_kg)
        || !(250.0..=320.0).contains(&f.boundary_temperature.as_kelvin())
        || [
            f.sw_direct_vis_w_m2,
            f.sw_diffuse_vis_w_m2,
            f.sw_direct_nir_w_m2,
            f.sw_diffuse_nir_w_m2,
            f.lw_down_w_m2,
            f.rain_kg_m2_s,
            f.ground_snow_kg_m2,
        ]
        .iter()
        .any(|x| *x < 0.0)
        || b.reference_height_m <= 0.0
        || b.displacement_m < 0.0
        || b.momentum_roughness_m <= 0.0
        || b.ground_roughness_m <= 0.0
        || b.reference_height_m - b.displacement_m <= b.momentum_roughness_m
        || b.provider_id.is_empty()
        || b.area_id.is_empty()
    {
        return Err(NativeGroundError::Invalid("pretrial forcing domain"));
    }
    Ok(())
}
pub fn advance_native_ground(
    state: &mut NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    interval: &NativeGroundInterval,
    duration_s: f64,
    trace: Option<&mut Vec<NativeGroundStepTrace>>,
) -> Result<NativeGroundReceipt, NativeGroundError> {
    advance_native_ground_with_profile(
        state,
        p,
        b,
        f,
        interval,
        duration_s,
        NativeGroundNumericalProfile::practical(),
        trace,
    )
}

/// Advances the native column using a profile that can only tighten V1 admission.
///
/// The practical wrapper remains the ordinary production entry point.  This API is
/// reference-tightening only; it changes neither the physical equations nor guards.
///
/// # Errors
/// Returns a native typed error for invalid input, unsupported physics, failed
/// conservation, or numerical admission failure.
#[allow(clippy::too_many_arguments)] // Public wrapper mirrors the established advance API plus profile.
#[allow(clippy::too_many_lines)] // Adaptive transaction remains contiguous for auditability.
pub fn advance_native_ground_with_profile(
    state: &mut NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    interval: &NativeGroundInterval,
    duration_s: f64,
    profile: NativeGroundNumericalProfile,
    trace: Option<&mut Vec<NativeGroundStepTrace>>,
) -> Result<NativeGroundReceipt, NativeGroundError> {
    advance_native_ground_with_profile_and_rain(
        state, p, b, f, interval, duration_s, profile, None, trace,
    )
}

/// The v9-only core is private to the Direct transaction.  Keeping the receipt
/// out of the public forcing API prevents a detached caller from admitting rain
/// without the matching WB14 consumer.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_lines)] // Adaptive transaction remains contiguous for auditability.
fn advance_native_ground_with_profile_and_rain(
    state: &mut NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    interval: &NativeGroundInterval,
    duration_s: f64,
    profile: NativeGroundNumericalProfile,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    trace: Option<&mut Vec<NativeGroundStepTrace>>,
) -> Result<NativeGroundReceipt, NativeGroundError> {
    #[cfg(feature = "test-instrumentation")]
    crate::test_instrumentation::record_native_ground();
    profile.validate_tightening()?;
    if interval.provider_id != b.provider_id
        || interval.area_id != b.area_id
        || interval.interval_id == 0
        || !valid(duration_s)
        || duration_s <= 0.
    {
        return Err(NativeGroundError::Invalid("interval lineage"));
    }
    if f.terminal_packet {
        return Err(NativeGroundError::Unsupported("terminal packet"));
    }
    if f.ground_snow_kg_m2 > 0. {
        return Err(NativeGroundError::Unsupported("snow"));
    }
    if f.rain_kg_m2_s > 0. {
        return Err(NativeGroundError::Unsupported("rain without receiver"));
    }
    if let Some(receipt) = rain {
        receipt.validate_for_duration(duration_s)?;
    }
    validate_pretrial(state, p, b, f)?;
    for x in [
        b.pressure_pa,
        b.pai,
        b.vis_albedo,
        b.nir_albedo,
        b.emissivity,
        f.specific_humidity_kg_kg,
        f.lw_down_w_m2,
    ] {
        if !valid(x) {
            return Err(NativeGroundError::Invalid("forcing domain"));
        }
    }
    let original = state.clone();
    let mut working = original.clone();
    let mut remaining = duration_s;
    let mut total = NativeGroundReceipt {
        energy_ownership: crate::native_ground::NativeGroundEnergyOwnership::SeparateLitter,
        snow_contact_out: 0.,
        q_sw: 0.0,
        q_lw: 0.0,
        sensible: 0.0,
        top_conduction: 0.0,
        internal_conduction: vec![0.0; state.soil.len() - 1],
        top_litter_debit: 0.0,
        top_soil_credit: 0.0,
        internal_owner_debits: vec![0.0; state.soil.len() - 1],
        internal_receiver_credits: vec![0.0; state.soil.len() - 1],
        soil_melt: vec![0.0; state.soil.len()],
        soil_freeze: vec![0.0; state.soil.len()],
        ledger: NativeGroundLedger::default(),
        capacity_contacts: Vec::new(),
        accepted_steps: 0,
        warm_zero_ice_witness: true,
    };
    let mut traces = Vec::new();
    let record_trace = trace.is_some();
    let mut h = remaining.min(profile.proposal_cap_s);
    let mut rejections = 0_u8;
    let mut elapsed = 0.0;
    while remaining > 0.0 {
        // Select this support from actual immutable-start rates before either
        // coarse or fine Euler candidate is constructed.
        let rates = stage_rates(&working, p, b, f, rain).map_err(|failure| match failure {
            TrialFailure::Guard(error) => error,
            _ => NativeGroundError::Numerical("warm wet stage rates"),
        })?;
        let warm_limit = match wet_thermal_step_limit(&working, p, b, f, rain, &rates)? {
            WetThermalSupport::Limited(limit) => limit,
            // The fine path owns the shared rejection/halve transaction for a
            // selected but uncertified start; only a certified ceiling clamps.
            WetThermalSupport::NotApplicable | WetThermalSupport::Rejected => f64::INFINITY,
        };
        h = h
            .min(remaining)
            .min(profile.proposal_cap_s)
            .min(cfl_limit(&working, p)?)
            .min(warm_limit);
        if h < 1e-9 || elapsed + h <= elapsed {
            return Err(NativeGroundError::Numerical("nonadvancing support"));
        }
        let pre = working.clone();
        // Coarse feasibility never prevents evaluating the physical fine path.
        let probe = fine_probe_with_trace(&pre, p, b, f, rain, h, record_trace)?;
        let fine = match probe {
            FineOutcome::WithdrawalSupportLimited {
                valid_prefix_s,
                prefix_events,
                prefix_pieces,
                ..
            } => {
                if !prefix_events.is_empty()
                    || prefix_pieces
                        .iter()
                        .any(|piece| !piece.event_keys.is_empty())
                {
                    if let Localized::Complete(support, value) =
                        localize_boundary_with_trace(&pre, p, b, f, rain, h, record_trace)?
                    {
                        h = support;
                        *value
                    } else {
                        rejections += 1;
                        h *= 0.5;
                        continue;
                    }
                } else {
                    let _ = valid_prefix_s;
                    rejections += 1;
                    h *= 0.5;
                    if rejections >= 64 || h < 1e-9 {
                        return Err(NativeGroundError::Numerical(
                            "fine withdrawal support exhaustion",
                        ));
                    }
                    continue;
                }
            }
            FineOutcome::NumericalSupportLimited { prefix_events, .. }
                if !prefix_events.is_empty() =>
            {
                #[allow(clippy::single_match_else)]
                // The non-complete localized outcomes share one retry transaction.
                match localize_boundary_with_trace(&pre, p, b, f, rain, h, record_trace)? {
                    Localized::Complete(support, value) => {
                        h = support;
                        *value
                    }
                    _ => {
                        rejections += 1;
                        h *= 0.5;
                        if rejections >= 64 || h < 1e-9 {
                            return Err(NativeGroundError::Numerical(
                                "fine numerical support exhaustion",
                            ));
                        }
                        continue;
                    }
                }
            }
            FineOutcome::NumericalSupportLimited { .. } => {
                // A rejected scratch path never commits its journal, but a
                // valid-prefix physical event remains evidence for outer
                // localization rather than being reclassified as a guard.
                rejections += 1;
                h *= 0.5;
                if rejections >= 64 || h < 1e-9 {
                    return Err(NativeGroundError::Numerical(
                        "fine numerical support exhaustion",
                    ));
                }
                continue;
            }
            FineOutcome::ThermalSupportLimited {
                owner,
                boundary,
                valid_prefix_s,
                prefix_events,
                prefix_pieces,
            } => {
                if !prefix_events.is_empty()
                    || prefix_pieces
                        .iter()
                        .any(|piece| !piece.event_keys.is_empty())
                {
                    if let Localized::Complete(support, value) =
                        localize_boundary_with_trace(&pre, p, b, f, rain, h, record_trace)?
                    {
                        h = support;
                        *value
                    } else {
                        rejections += 1;
                        h *= 0.5;
                        continue;
                    }
                } else {
                    let _ = valid_prefix_s;
                    let _ = (owner, boundary);
                    rejections += 1;
                    h *= 0.5;
                    if rejections >= 64 || h < 1e-9 {
                        return Err(NativeGroundError::Numerical(
                            "fine thermal support exhaustion",
                        ));
                    }
                    continue;
                }
            }
            FineOutcome::GuardFailure {
                error,
                prefix_events,
                prefix_pieces,
                ..
            } => {
                if !prefix_events.is_empty()
                    || prefix_pieces
                        .iter()
                        .any(|piece| !piece.event_keys.is_empty())
                {
                    // Replay/localize the earlier physical prefix privately so
                    // its chronology remains canonical, then keep the request
                    // atomic by publishing the original hard guard.
                    let _ = localize_boundary_with_trace(&pre, p, b, f, rain, h, record_trace);
                }
                return Err(error);
            }
            FineOutcome::Complete(value) if value.events.is_empty() => *value,
            _ => match localize_boundary_with_trace(&pre, p, b, f, rain, h, record_trace)? {
                Localized::Complete(support, value) => {
                    h = support;
                    *value
                }
                Localized::WithdrawalSupportLimited => {
                    rejections += 1;
                    h *= 0.5;
                    if rejections >= 64 || h < 1e-9 {
                        return Err(NativeGroundError::Numerical(
                            "localization withdrawal support exhaustion",
                        ));
                    }
                    continue;
                }
                Localized::ThermalSupportLimited => {
                    rejections += 1;
                    h *= 0.5;
                    if rejections >= 64 || h < 1e-9 {
                        return Err(NativeGroundError::Numerical(
                            "localization thermal support exhaustion",
                        ));
                    }
                    continue;
                }
                Localized::NumericalSupportLimited => {
                    rejections += 1;
                    h *= 0.5;
                    if rejections >= 64 || h < 1e-9 {
                        return Err(NativeGroundError::Numerical(
                            "localization numerical support exhaustion",
                        ));
                    }
                    continue;
                }
            },
        };
        #[cfg(test)]
        let coarse_trial =
            if rain.is_some() && TEST_COARSE_SOLID_OVERFLOW.with(|flag| flag.replace(false)) {
                TrialOutcome::GuardFailure(
                    NativeGroundError::Unsupported("solid overflow"),
                    Vec::new(),
                    Vec::new(),
                )
            } else {
                trial_with_trace(&pre, p, b, f, rain, h, record_trace)
            };
        #[cfg(not(test))]
        let coarse_trial = trial_with_trace(&pre, p, b, f, rain, h, record_trace);
        let (coarse, coarse_receipt) = match coarse_trial {
            TrialOutcome::Complete(result) => (result.state, result.receipt),
            TrialOutcome::WithdrawalSupportLimited(phase, _, _) => {
                let _ = phase;
                rejections += 1;
                h *= 0.5;
                if rejections >= 64 || h < 1e-9 {
                    return Err(NativeGroundError::Numerical("coarse support exhaustion"));
                }
                continue;
            }
            TrialOutcome::BoundaryLimited(..) | TrialOutcome::ThermalSupportLimited(..) => {
                rejections += 1;
                h *= 0.5;
                if rejections >= 64 || h < 1e-9 {
                    return Err(NativeGroundError::Numerical("coarse support exhaustion"));
                }
                continue;
            }
            TrialOutcome::NumericalSupportLimited(..) => {
                rejections += 1;
                h *= 0.5;
                if rejections >= 64 || h < 1e-9 {
                    return Err(NativeGroundError::Numerical(
                        "coarse numerical support exhaustion",
                    ));
                }
                continue;
            }
            TrialOutcome::GuardFailure(NativeGroundError::Unsupported("solid overflow"), _, _)
                if rain.is_some() =>
            {
                rejections += 1;
                h *= 0.5;
                if rejections >= 64 || h < 1e-9 {
                    return Err(NativeGroundError::Numerical(
                        "coarse solid-overflow exhaustion",
                    ));
                }
                continue;
            }
            TrialOutcome::GuardFailure(error, _, _) => return Err(error),
        };
        let mut combined = fine.half.receipt.clone();
        add(&mut combined, &fine.end.receipt);
        combined
            .capacity_contacts
            .extend(fine.half.journal.iter().filter_map(|piece| {
                piece.capacity_contact.clone().map(|mut contact| {
                    contact.time_s += elapsed;
                    contact
                })
            }));
        combined
            .capacity_contacts
            .extend(fine.end.journal.iter().filter_map(|piece| {
                piece.capacity_contact.clone().map(|mut contact| {
                    contact.time_s += elapsed + h * 0.5;
                    contact
                })
            }));
        if lte(
            &coarse,
            &fine.end.state,
            p,
            &coarse_receipt,
            &combined,
            profile,
        )? > 1.0
        {
            rejections += 1;
            h *= 0.5;
            if rejections >= 64 || h < 1e-9 {
                return Err(NativeGroundError::Numerical("LTE exhaustion"));
            }
            continue;
        }
        closure(&pre, &fine.half.state, p, &fine.half.receipt)?;
        closure(&fine.half.state, &fine.end.state, p, &fine.end.receipt)?;
        for piece in fine.half.pieces.iter().chain(fine.end.pieces.iter()) {
            closure(&piece.pre, &piece.post, p, &piece.receipt)?;
        }
        rejections = 0;
        let end_time = if h >= remaining {
            duration_s
        } else {
            elapsed + h
        };
        if record_trace {
            let mut accepted = fine.half.pieces.clone();
            for piece in &mut accepted {
                piece.start_time_s += elapsed;
                if let Some(time) = piece.event_time_s {
                    piece.event_time_s = Some(elapsed + time);
                }
                if let Some(contact) = &mut piece.capacity_contact {
                    contact.time_s += elapsed;
                }
            }
            let second_start = elapsed + h * 0.5;
            let mut second = fine.end.pieces.clone();
            for piece in &mut second {
                piece.start_time_s += second_start;
                if let Some(time) = piece.event_time_s {
                    piece.event_time_s = Some(second_start + time);
                }
                if let Some(contact) = &mut piece.capacity_contact {
                    contact.time_s += second_start;
                }
            }
            accepted.extend(second);
            traces.extend(accepted);
        }
        working = fine.end.state;
        add(&mut total, &combined);
        elapsed = end_time;
        remaining = duration_s - elapsed;
        h = (h * 2.0).min(profile.proposal_cap_s);
    }
    if let Some(out) = trace {
        out.extend(traces);
    }
    *state = working;
    Ok(total)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::float_cmp)] // Several vectors assert required exact binary64 contact.
    use super::*;
    use sha2::Digest;

    pub(super) fn parameters() -> NativeGroundParameters {
        NativeGroundParameters {
            litter_depth_m: 0.02,
            litter_dry_density_kg_m3: 100.0,
            litter_specific_heat_j_kg_k: 1500.0,
            soil_depth_m: vec![0.1],
            soil_porosity: vec![0.45],
            soil_solid_heat_capacity_j_m3_k: vec![2.0e6],
            soil_suction_m: vec![0.2],
            soil_b: vec![4.0],
            soil_solid_k_w_m_k: vec![2.5],
            soil_dry_k_w_m_k: vec![0.2],
        }
    }

    fn three_layer_parameters() -> NativeGroundParameters {
        let mut p = parameters();
        p.soil_depth_m = vec![0.1, 0.2, 0.4];
        p.soil_porosity = vec![0.45; 3];
        p.soil_solid_heat_capacity_j_m3_k = vec![2.0e6; 3];
        p.soil_suction_m = vec![0.2; 3];
        p.soil_b = vec![4.0; 3];
        p.soil_solid_k_w_m_k = vec![2.5; 3];
        p.soil_dry_k_w_m_k = vec![0.2; 3];
        p
    }

    #[test]
    fn material_closure_uses_uncancelled_directional_operands_and_separate_phase_scales() {
        let closure =
            material_closure(2.0e-9, 0.0, 0.0, 0.0, &[0.0], &[1.0e9], &[1.0e9], &[1.0e12]);
        assert!(closure.liquid_mass_residual.abs() > closure.liquid_mass_tolerance);
        assert!(closure.ice_mass_tolerance > closure.liquid_mass_tolerance);
        assert!(material_require_closure(&closure).is_err());
        let directional = material_closure(
            0.0,
            0.0,
            0.0,
            2.0e-6,
            &[2.0, 2.0],
            &[],
            &[2.0, 2.0],
            &[1.0, 1.0],
        );
        assert!(directional.energy_residual.abs() > directional.energy_tolerance);
        let nonfinite = material_closure(0.0, 0.0, 0.0, 0.0, &[f64::MAX, f64::MAX], &[], &[], &[]);
        assert!(material_require_closure(&nonfinite).is_err());
    }

    #[test]
    fn mixed_litter_interval_assigns_liquid_then_ice() {
        let (t, water, ice) =
            litter_inverse(0.25 * LF, 0.0, 1.0, &parameters()).expect("valid wet caloric interval");
        assert!((t - TF).abs() < f64::EPSILON);
        assert!((water - 0.25).abs() < 1e-12);
        assert!((ice - 0.75).abs() < 1e-12);
    }

    #[test]
    fn equal_temperature_conduction_is_zero() {
        let p = parameters();
        let (water, ice, _) = soil_phase(280.0, 20.0, &p, 0).expect("soil phase");
        let conductivity = k_soil(280.0, water, ice, &p, 0).expect("conductivity");
        let face = (280.0 - 280.0) / (p.litter_depth_m / 0.1 + p.soil_depth_m[0] / conductivity);
        assert!(face.abs() < f64::EPSILON);
    }

    fn state(litter_h: f64, soil_h: f64) -> NativeGroundState {
        NativeGroundState {
            litter: NativeGroundLitter {
                total_water: mass(0.0).expect("mass"),
                capacity_state: NativeGroundCapacityState::Free,
                liquid: mass(0.0).expect("mass"),
                ice: mass(0.0).expect("mass"),
                enthalpy: energy(litter_h).expect("energy"),
                temperature: temp(TF + litter_h / 3000.0).expect("temperature"),
            },
            soil: vec![NativeGroundSoilLayer {
                total_water: mass(0.0).expect("mass"),
                enthalpy: energy(soil_h).expect("energy"),
                temperature: temp(TF + soil_h / 110_000.0).expect("temperature"),
            }],
        }
    }

    #[test]
    fn warm_zero_ice_piece_rejects_cold_or_icy_selected_event_endpoint() {
        let p = parameters();
        let warm = state(1.0, 1.0);
        assert!(warm_zero_ice_piece(&warm, &warm, &p).expect("warm phase"));

        // This is the retained producer predicate used for every accepted
        // event-resolved piece, including a post-root manual litter rewrite.
        let cold = state(1.0, -1.0);
        assert!(!warm_zero_ice_piece(&warm, &cold, &p).expect("cold phase"));
        let mut icy = warm.clone();
        icy.litter.ice = mass(0.001).expect("ice");
        assert!(!warm_zero_ice_piece(&warm, &icy, &p).expect("icy litter"));
    }

    #[test]
    fn dry_residue_event_preserves_water_and_exports_signed_sensible_energy() {
        let mut owner = NativeGroundConsumer::new(parameters(), state(300.0, 0.0)).expect("owner");
        owner
            .bootstrap_dry_residue_binding("provider", "area")
            .expect("bootstrap");
        let report = owner
            .consume_dry_residue_event(&NativeGroundDryResidueEvent {
                custody_id: "1990-125/1/upper20/decomp".into(),
                provider_id: "provider".into(),
                area_id: "area".into(),
                time_s: 0.0,
                source_date: "1990-05-05".into(),
                residue_id: 1,
                support_id: "upper20".into(),
                source_dry_mass_before_kg_m2: 2.0,
                source_dry_mass_after_kg_m2: 1.5,
                physical_loss_kg_m2: 0.5,
                receiver_lineage: "residue-decay".into(),
                root_receiver_id: "1990-125/1/root".into(),
                root_receiver_lineage: "root-decay".into(),
                root_physical_loss_kg_m2: 0.0,
                buried_receiver_id: "1990-125/1/buried".into(),
                buried_receiver_lineage: "buried-decay".into(),
                buried_physical_loss_kg_m2: 0.0,
            })
            .expect("warm physical loss");
        assert_eq!(
            report.prestate.litter.total_water,
            report.poststate.litter.total_water
        );
        assert!(report.external_energy_j_m2 > 0.0);
        assert_eq!(report.depth_after_m, 0.015);
        assert_eq!(report.root_receiver.mass_kg_m2.to_bits(), 0.0_f64.to_bits());
        assert_eq!(
            report.buried_receiver.mass_kg_m2.to_bits(),
            0.0_f64.to_bits()
        );
        let mut duplicate_root = report.event.clone();
        duplicate_root.custody_id = "1990-125/1/upper20/next".into();
        duplicate_root.source_dry_mass_before_kg_m2 = 1.5;
        duplicate_root.source_dry_mass_after_kg_m2 = 1.5;
        duplicate_root.physical_loss_kg_m2 = 0.0;
        assert!(owner.consume_dry_residue_event(&duplicate_root).is_err());
        let before = owner.clone();
        assert!(
            owner
                .consume_dry_residue_event(&NativeGroundDryResidueEvent {
                    custody_id: "1990-125/1/upper20/bad".into(),
                    provider_id: "provider".into(),
                    area_id: "area".into(),
                    time_s: 0.0,
                    source_date: "1990-05-05".into(),
                    residue_id: 1,
                    support_id: "upper20".into(),
                    source_dry_mass_before_kg_m2: 1.5,
                    source_dry_mass_after_kg_m2: -0.5,
                    physical_loss_kg_m2: 2.0,
                    receiver_lineage: "residue-decay".into(),
                    root_receiver_id: "1990-125/1/bad-root".into(),
                    root_receiver_lineage: "root-decay".into(),
                    root_physical_loss_kg_m2: 0.0,
                    buried_receiver_id: "1990-125/1/bad-buried".into(),
                    buried_receiver_lineage: "buried-decay".into(),
                    buried_physical_loss_kg_m2: 0.0,
                })
                .is_err()
        );
        assert_eq!(owner, before, "invalid loss rolls back the full owner");

        let mut cold = NativeGroundConsumer::new(parameters(), state(-300.0, 0.0)).expect("cold");
        cold.bootstrap_dry_residue_binding("provider", "area")
            .expect("bootstrap");
        let report = cold
            .consume_dry_residue_event(&NativeGroundDryResidueEvent {
                custody_id: "1990-125/1/upper20/cold".into(),
                provider_id: "provider".into(),
                area_id: "area".into(),
                time_s: 0.0,
                source_date: "1990-05-05".into(),
                residue_id: 1,
                support_id: "upper20".into(),
                source_dry_mass_before_kg_m2: 2.0,
                source_dry_mass_after_kg_m2: 1.5,
                physical_loss_kg_m2: 0.5,
                receiver_lineage: "residue-decay".into(),
                root_receiver_id: "1990-125/1/cold-root".into(),
                root_receiver_lineage: "root-decay".into(),
                root_physical_loss_kg_m2: 0.0,
                buried_receiver_id: "1990-125/1/cold-buried".into(),
                buried_receiver_lineage: "buried-decay".into(),
                buried_physical_loss_kg_m2: 0.0,
            })
            .expect("cold physical loss");
        assert!(report.external_energy_j_m2 < 0.0);
    }
    fn zero_receipt() -> NativeGroundReceipt {
        NativeGroundReceipt {
            energy_ownership: crate::native_ground::NativeGroundEnergyOwnership::SeparateLitter,
            snow_contact_out: 0.,
            q_sw: 0.0,
            q_lw: 0.0,
            sensible: 0.0,
            top_conduction: 0.0,
            internal_conduction: vec![],
            top_litter_debit: 0.0,
            top_soil_credit: 0.0,
            internal_owner_debits: vec![],
            internal_receiver_credits: vec![],
            soil_melt: vec![0.0],
            soil_freeze: vec![0.0],
            ledger: NativeGroundLedger::default(),
            capacity_contacts: Vec::new(),
            accepted_steps: 1,
            warm_zero_ice_witness: true,
        }
    }

    #[test]
    fn v6_bare_physical_view_delegates_to_the_identical_closure() {
        let pre = state(0., 0.);
        let params = parameters();
        let receipt = zero_receipt();
        let view = NativeGroundPhysicalOperandView {
            energy_ownership: receipt.energy_ownership,
            snow_contact_out: receipt.snow_contact_out,
            q_sw: receipt.q_sw,
            q_lw: receipt.q_lw,
            sensible: receipt.sensible,
            top_litter_debit: receipt.top_litter_debit,
            top_soil_credit: receipt.top_soil_credit,
            internal_owner_debits: &receipt.internal_owner_debits,
            internal_receiver_credits: &receipt.internal_receiver_credits,
            soil_melt: &receipt.soil_melt,
            soil_freeze: &receipt.soil_freeze,
            ledger: &receipt.ledger,
        };
        assert_eq!(
            validate_v6_bare_physical_closure(&pre, &pre, &params, view),
            closure(&pre, &pre, &params, &receipt)
        );
    }

    #[test]
    fn v6_nonzero_receipt_view_preserves_all_physical_operands_and_closure() {
        let params = parameters();
        let pre = state(0.0, 0.0);
        let mut post = pre.clone();
        let receipt = advance_native_ground(
            &mut post,
            &params,
            &boundary(),
            &forcing(280.0, 0.0),
            &interval(),
            3600.0,
            None,
        )
        .expect("nonzero actual thermal receipt");
        let view = NativeGroundPhysicalOperandView::from(&receipt);
        assert!(receipt.q_sw != 0.0 || receipt.q_lw != 0.0 || receipt.sensible != 0.0);
        assert_eq!(view.energy_ownership, receipt.energy_ownership);
        assert_eq!(
            view.snow_contact_out.to_bits(),
            receipt.snow_contact_out.to_bits()
        );
        assert_eq!(view.q_sw.to_bits(), receipt.q_sw.to_bits());
        assert_eq!(view.q_lw.to_bits(), receipt.q_lw.to_bits());
        assert_eq!(view.sensible.to_bits(), receipt.sensible.to_bits());
        assert_eq!(
            view.top_litter_debit.to_bits(),
            receipt.top_litter_debit.to_bits()
        );
        assert_eq!(
            view.top_soil_credit.to_bits(),
            receipt.top_soil_credit.to_bits()
        );
        assert_eq!(
            view.internal_owner_debits,
            receipt.internal_owner_debits.as_slice()
        );
        assert_eq!(
            view.internal_receiver_credits,
            receipt.internal_receiver_credits.as_slice()
        );
        assert_eq!(view.soil_melt, receipt.soil_melt.as_slice());
        assert_eq!(view.soil_freeze, receipt.soil_freeze.as_slice());
        assert_eq!(view.ledger, &receipt.ledger);
        assert_eq!(
            thermal_closure(&pre, &post, &params, &receipt),
            validate_v6_bare_physical_closure(&pre, &post, &params, view)
        );
    }

    #[test]
    fn v6_separate_thermal_and_transport_closures_reject_opposite_stage_residuals() {
        let params = parameters();
        let pre = state(0.0, 0.0);
        let mut final_state = pre.clone();
        let receipt = advance_native_ground(
            &mut final_state,
            &params,
            &boundary(),
            &forcing(280.0, 0.0),
            &interval(),
            3600.0,
            None,
        )
        .expect("baseline receipt");
        thermal_closure(&pre, &final_state, &params, &receipt).expect("combined baseline");
        let mut thermal_endpoint = final_state.clone();
        let delta = 1.0e-3;
        thermal_endpoint.soil[0].enthalpy =
            energy(final_state.soil[0].enthalpy.as_j_m2() + delta).expect("perturbed enthalpy");
        thermal_endpoint.soil[0].temperature = temp(
            soil_inverse(
                thermal_endpoint.soil[0].enthalpy.as_j_m2(),
                thermal_endpoint.soil[0].total_water.as_kg_m2(),
                &params,
                0,
            )
            .expect("canonical perturbed temperature")
            .0,
        )
        .expect("perturbed temperature");
        thermal_endpoint
            .validate(&params)
            .expect("canonical endpoint");
        assert!(thermal_closure(&pre, &thermal_endpoint, &params, &receipt).is_err());
        let transport = transport_closure_view(
            &thermal_endpoint,
            &final_state,
            &params,
            &[],
            &[0.0],
            &[0.0],
        )
        .expect("transport residual reconstruction");
        assert!(validate_transport_closure(&transport).is_err());
        let thermal_residual =
            thermal_endpoint.soil[0].enthalpy.as_j_m2() - final_state.soil[0].enthalpy.as_j_m2();
        assert!(thermal_residual > 0.0);
        assert!(transport.layer_energy_residuals[0] < 0.0);
        assert_eq!(
            (thermal_residual + transport.layer_energy_residuals[0]).to_bits(),
            0.0_f64.to_bits()
        );
    }

    #[test]
    fn v6_bare_physical_view_rejects_changed_or_nonbare_operands() {
        let receipt = zero_receipt();
        let bad = NativeGroundPhysicalOperandView {
            snow_contact_out: 1.0,
            ..(&receipt).into()
        };
        assert_eq!(
            validate_v6_bare_physical_closure(&state(0., 0.), &state(0., 0.), &parameters(), bad),
            Err(NativeGroundError::Invalid("snow contact on bare receipt"))
        );
        let bad_shape = NativeGroundPhysicalOperandView {
            soil_melt: &[],
            ..(&receipt).into()
        };
        assert_eq!(
            validate_v6_bare_physical_closure(
                &state(0., 0.),
                &state(0., 0.),
                &parameters(),
                bad_shape
            ),
            Err(NativeGroundError::Invalid(
                "native ground physical operand shape"
            ))
        );
    }

    #[test]
    fn v6_bare_physical_view_rejects_nonfinite_ledger_before_closure() {
        let mut receipt = zero_receipt();
        receipt.ledger.vapor_energy_in = f64::NAN;
        assert_eq!(
            validate_v6_bare_physical_closure(
                &state(0., 0.),
                &state(0., 0.),
                &parameters(),
                (&receipt).into(),
            ),
            Err(NativeGroundError::Invalid(
                "native ground physical operand domain"
            ))
        );
    }

    #[test]
    fn sc47_ordinary_closure_rejects_joint_and_composite_ownership() {
        let pre = state(0., 0.);
        let params = parameters();
        let mut receipt = zero_receipt();
        thermal_closure(&pre, &pre, &params, &receipt).unwrap();
        for scope in [
            NativeGroundEnergyOwnership::JointSurface,
            NativeGroundEnergyOwnership::CompositeSurfaceEpochs,
        ] {
            receipt.energy_ownership = scope;
            assert_eq!(
                thermal_closure(&pre, &pre, &params, &receipt),
                Err(NativeGroundError::Conservation(
                    "ordinary closure energy ownership"
                ))
            );
        }
        let mut combined = zero_receipt();
        let mut joint = zero_receipt();
        joint.energy_ownership = NativeGroundEnergyOwnership::JointSurface;
        add(&mut combined, &joint);
        assert_eq!(
            combined.energy_ownership,
            NativeGroundEnergyOwnership::CompositeSurfaceEpochs
        );
        add(&mut combined, &zero_receipt());
        assert_eq!(
            combined.energy_ownership,
            NativeGroundEnergyOwnership::CompositeSurfaceEpochs
        );
    }

    #[test]
    fn may_snow_contact_requires_an_occupied_balanced_receipt() {
        let pre = state(0., 0.);
        let post = state(-14., 0.);
        let params = parameters();
        let mut receipt = zero_receipt();
        assert!(thermal_closure(&pre, &post, &params, &receipt).is_err());
        receipt.snow_contact_out = 14.;
        thermal_closure(&pre, &post, &params, &receipt).unwrap();
        assert_eq!(
            closure(&pre, &post, &params, &receipt),
            Err(NativeGroundError::Invalid("snow contact on bare receipt"))
        );
        receipt.snow_contact_out = -14.;
        assert!(thermal_closure(&pre, &post, &params, &receipt).is_err());
    }

    fn boundary() -> NativeGroundBoundary {
        NativeGroundBoundary {
            provider_id: "test".into(),
            area_id: "tile".into(),
            pai: 0.0,
            canopy_provider_id: None,
            pressure_pa: 101_325.0,
            wind_m_s: 2.0,
            reference_height_m: 2.0,
            displacement_m: 0.0,
            momentum_roughness_m: 0.1,
            ground_roughness_m: 0.01,
            vis_albedo: 0.2,
            nir_albedo: 0.2,
            emissivity: 0.96,
            neutral: true,
        }
    }

    fn forcing(t: f64, q: f64) -> NativeGroundForcing {
        NativeGroundForcing {
            boundary_temperature: temp(t).expect("temperature"),
            specific_humidity_kg_kg: q,
            sw_direct_vis_w_m2: 0.0,
            sw_diffuse_vis_w_m2: 0.0,
            sw_direct_nir_w_m2: 0.0,
            sw_diffuse_nir_w_m2: 0.0,
            lw_down_w_m2: SIGMA * t.powi(4),
            rain_kg_m2_s: 0.0,
            ground_snow_kg_m2: 0.0,
            terminal_packet: false,
        }
    }

    #[test]
    fn finite_dry_first_interval_overshoot_is_thermal_support_before_inversion() {
        let mut f = forcing(TF, 0.0);
        f.sw_direct_vis_w_m2 = 1.0e6;
        assert!(matches!(
            elementary(&state(0.0, 0.0), &parameters(), &boundary(), &f, None, 1.0),
            Err(TrialFailure::ThermalSupportLimited(
                ThermalOwner::Litter,
                ThermalBoundary::Upper
            ))
        ));
    }

    #[test]
    fn thermal_support_routes_coarse_fine_and_localization_without_events() {
        let mut f = forcing(TF, 0.0);
        f.sw_direct_vis_w_m2 = 1.0e6;
        let pre = state(0.0, 0.0);
        assert!(matches!(
            trial(&pre, &parameters(), &boundary(), &f, None, 1.0),
            TrialOutcome::ThermalSupportLimited(ThermalOwner::Litter, ThermalBoundary::Upper, _, _)
        ));
        assert!(matches!(
            fine_probe(&pre, &parameters(), &boundary(), &f, None, 1.0),
            Ok(FineOutcome::ThermalSupportLimited {
                owner: ThermalOwner::Litter,
                boundary: ThermalBoundary::Upper,
                ..
            })
        ));
        assert!(matches!(
            localize_boundary(&pre, &parameters(), &boundary(), &f, None, 1.0),
            Ok(Localized::ThermalSupportLimited)
        ));
    }

    #[test]
    fn thermal_support_scans_all_candidates_before_classification() {
        let mut f = forcing(TF, 0.0);
        f.sw_direct_vis_w_m2 = 1.0e308;
        assert!(matches!(
            elementary(
                &state(0.0, 0.0),
                &parameters(),
                &boundary(),
                &f,
                None,
                1.0e308
            ),
            Err(TrialFailure::Guard(NativeGroundError::Numerical(_)))
        ));
    }

    #[test]
    fn later_soil_bound_arithmetic_precedes_early_litter_thermal_support() {
        let mut p = three_layer_parameters();
        p.soil_solid_heat_capacity_j_m3_k[2] = 1.0e308;
        let mut pre = state(0.0, 0.0);
        pre.soil.push(NativeGroundSoilLayer {
            total_water: mass(0.0).expect("mass"),
            enthalpy: energy(0.0).expect("energy"),
            temperature: temp(TF).expect("temperature"),
        });
        pre.soil.push(NativeGroundSoilLayer {
            total_water: mass(0.0).expect("mass"),
            enthalpy: energy(0.0).expect("energy"),
            temperature: temp(TF).expect("temperature"),
        });
        let mut f = forcing(TF, 0.0);
        f.sw_direct_vis_w_m2 = 1.0e6;
        assert!(matches!(
            elementary(&pre, &p, &boundary(), &f, None, 1.0),
            Err(TrialFailure::Guard(NativeGroundError::Numerical(_)))
        ));
    }

    #[test]
    fn later_soil_bound_arithmetic_precedes_withdrawal_support() {
        let mut p = three_layer_parameters();
        p.litter_depth_m = 1e-9;
        p.soil_solid_heat_capacity_j_m3_k[2] = 1.0e308;
        let mut pre = state(0.0, 0.0);
        pre.litter = NativeGroundLitter {
            total_water: mass(1e-8).expect("mass"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(1e-8).expect("mass"),
            ice: mass(0.0).expect("mass"),
            enthalpy: energy(LF * 1e-8).expect("energy"),
            temperature: temp(TF).expect("temperature"),
        };
        pre.soil.push(NativeGroundSoilLayer {
            total_water: mass(0.0).expect("mass"),
            enthalpy: energy(0.0).expect("energy"),
            temperature: temp(TF).expect("temperature"),
        });
        pre.soil.push(NativeGroundSoilLayer {
            total_water: mass(0.0).expect("mass"),
            enthalpy: energy(0.0).expect("energy"),
            temperature: temp(TF).expect("temperature"),
        });
        assert!(matches!(
            elementary(&pre, &p, &boundary(), &forcing(TF, 0.0), None, 1.0),
            Err(TrialFailure::Guard(NativeGroundError::Numerical(_)))
        ));
    }

    #[test]
    fn protocol_dry_first_interval_completes_with_trace_equivalence() {
        let p = three_layer_parameters();
        let initial = project_native_ground_mass_temperature_seed(
            &p,
            &NativeGroundMassTemperatureSeed {
                litter_total_water: mass(0.0).expect("mass"),
                litter_temperature: temp(283.0).expect("temperature"),
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: vec![
                    mass(20.0).expect("mass"),
                    mass(40.0).expect("mass"),
                    mass(80.0).expect("mass"),
                ],
                soil_temperature: vec![
                    temp(283.0).expect("temperature"),
                    temp(283.0).expect("temperature"),
                    temp(283.0).expect("temperature"),
                ],
            },
        )
        .expect("protocol seed");
        let mut f = forcing(281.152_240_934_977_44, 0.003);
        f.lw_down_w_m2 = 354.305_532_816_672_1;
        let mut traced = initial.clone();
        let mut trace = Vec::new();
        let traced_receipt = advance_native_ground(
            &mut traced,
            &p,
            &boundary(),
            &f,
            &interval(),
            3600.0,
            Some(&mut trace),
        )
        .expect("protocol first interval");
        let mut plain = initial;
        let plain_receipt =
            advance_native_ground(&mut plain, &p, &boundary(), &f, &interval(), 3600.0, None)
                .expect("untraced protocol first interval");
        assert!(!trace.is_empty());
        assert!(trace.iter().all(|step| step.event_keys.is_empty()));
        assert!(traced_receipt.warm_zero_ice_witness);
        assert!(trace.iter().all(|step| step.receipt.warm_zero_ice_witness));
        assert_eq!(traced, plain);
        assert_eq!(traced_receipt, plain_receipt);
    }

    #[test]
    fn outward_thermal_boundary_tendency_is_hard_and_preserves_state() {
        let p = parameters();
        let mut column = state(3000.0 * (320.0 - TF), 110_000.0 * (320.0 - TF));
        let before = column.clone();
        let mut f = forcing(320.0, 0.0);
        f.sw_direct_vis_w_m2 = 1.0;
        assert!(matches!(
            advance_native_ground(&mut column, &p, &boundary(), &f, &interval(), 1.0, None,),
            Err(NativeGroundError::Numerical(_))
        ));
        assert_eq!(column, before);
    }

    #[test]
    fn cold_three_layer_inverse_requires_width_and_residual() {
        let mut p = parameters();
        p.soil_depth_m = vec![0.1; 3];
        p.soil_porosity = vec![0.45; 3];
        p.soil_solid_heat_capacity_j_m3_k = vec![2.0e6; 3];
        p.soil_suction_m = vec![0.2; 3];
        p.soil_b = vec![4.0; 3];
        p.soil_solid_k_w_m_k = vec![2.5; 3];
        p.soil_dry_k_w_m_k = vec![0.2; 3];
        for (i, (temperature, water)) in [(268.0, 20.0), (269.0, 40.0), (270.0, 80.0)]
            .iter()
            .enumerate()
        {
            let (_, _, enthalpy) = soil_phase(*temperature, *water, &p, i).expect("seed caloric");
            let (recovered, _, _) = soil_inverse(enthalpy, *water, &p, i).expect("cold inverse");
            assert!((recovered - temperature).abs() <= 1e-10);
        }
    }

    #[test]
    fn poisoned_paired_top_face_fails_before_system_cancellation() {
        let pre = state(0.0, 0.0);
        let post = state(-1.0, 1.0);
        let mut r = zero_receipt();
        r.top_litter_debit = 1.0;
        r.top_soil_credit = -0.5;
        assert!(matches!(
            closure(&pre, &post, &parameters(), &r),
            Err(NativeGroundError::Conservation(_))
        ));
    }

    #[test]
    fn equal_and_opposite_owner_error_is_not_hidden_by_system_total() {
        let pre = state(0.0, 0.0);
        let post = state(-1.0, 1.0);
        let mut r = zero_receipt();
        r.top_litter_debit = 0.5;
        r.top_soil_credit = -0.5;
        assert!(matches!(
            closure(&pre, &post, &parameters(), &r),
            Err(NativeGroundError::Conservation(_))
        ));
    }

    #[test]
    fn empty_dry_litter_undersaturation_has_zero_vapor_exchange() {
        let s = state(0.0, 0.0);
        let (_, r) = elementary(
            &s,
            &parameters(),
            &boundary(),
            &forcing(280.0, 0.0),
            None,
            1.0,
        )
        .expect("elementary");
        assert_eq!(
            (
                r.ledger.liquid_in,
                r.ledger.liquid_out,
                r.ledger.ice_in,
                r.ledger.ice_out
            ),
            (0.0, 0.0, 0.0, 0.0)
        );
    }

    #[test]
    fn supersaturation_uses_boundary_temperature_for_donor_enthalpy() {
        let mut s = state(0.0, 0.0);
        let surface = TF;
        s.litter = NativeGroundLitter {
            total_water: mass(0.2).expect("mass"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(0.1).expect("mass"),
            ice: mass(0.1).expect("mass"),
            enthalpy: energy(-0.1 * CI * (TF - surface) + 0.1 * (LF + CW * (surface - TF)))
                .expect("energy"),
            temperature: temp(surface).expect("temperature"),
        };
        let b = boundary();
        let tb = 285.0;
        let q = qsat(surface, b.pressure_pa, false).expect("qsat") + 0.001;
        let (_, r) =
            elementary(&s, &parameters(), &b, &forcing(tb, q), None, 1.0).expect("incoming vapor");
        assert!(r.ledger.liquid_in > 0.0 || r.ledger.ice_in > 0.0);
        let hv = LF + 2.501e6 + CPV * (tb - TF);
        assert!(
            (r.ledger.vapor_energy_in - hv * (r.ledger.liquid_in + r.ledger.ice_in)).abs() < 1e-6
        );
    }

    #[test]
    fn all_layer_cfl_selects_thin_deep_layer() {
        let mut p = parameters();
        p.soil_depth_m.push(1e-6);
        p.soil_porosity.push(0.45);
        p.soil_solid_heat_capacity_j_m3_k.push(2e6);
        p.soil_suction_m.push(0.2);
        p.soil_b.push(4.0);
        p.soil_solid_k_w_m_k.push(2.5);
        p.soil_dry_k_w_m_k.push(0.2);
        let mut s = state(0.0, 0.0);
        s.soil.push(NativeGroundSoilLayer {
            total_water: mass(0.0).expect("mass"),
            enthalpy: energy(0.0).expect("energy"),
            temperature: temp(TF).expect("temperature"),
        });
        let single = cfl_limit(&state(0.0, 0.0), &parameters()).expect("single CFL");
        let all = cfl_limit(&s, &p).expect("all-layer CFL");
        assert!(all < single);
    }

    fn warm_wet_state() -> NativeGroundState {
        let p = parameters();
        let m = 0.2;
        let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
        let mut value = state(0.0, 0.0);
        value.litter = NativeGroundLitter {
            total_water: mass(m).expect("warm water"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(m).expect("warm liquid"),
            ice: mass(0.0).expect("no warm ice"),
            enthalpy: energy(LF * m + (cd + CW * m) * (280.0 - TF)).expect("warm enthalpy"),
            temperature: temp(280.0).expect("warm temperature"),
        };
        value
    }

    #[test]
    fn rev54_expected_admission_active_warm_evaporation() {
        let s = warm_wet_state();
        assert!(
            elementary(
                &s,
                &parameters(),
                &boundary(),
                &forcing(280.0, 0.0),
                None,
                0.1,
            )
            .is_ok()
        );
    }

    fn frozen_wet_state() -> NativeGroundState {
        let p = parameters();
        let m = 0.2;
        let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
        let mut value = state(0.0, 0.0);
        value.litter = NativeGroundLitter {
            total_water: mass(m).expect("frozen water"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(0.0).expect("no frozen liquid"),
            ice: mass(m).expect("frozen ice"),
            enthalpy: energy((cd + CI * m) * (272.0 - TF)).expect("frozen enthalpy"),
            temperature: temp(272.0).expect("frozen temperature"),
        };
        value
    }

    #[test]
    fn revision46_frozen_wet_controller_selects_zero_vapor_support_and_refreshes_halves() {
        let p = parameters();
        let b = boundary();
        let mut start = frozen_wet_state();
        start.soil[0].enthalpy = energy(110_000.0 * (280.0 - TF)).expect("warm soil enthalpy");
        start.soil[0].temperature = temp(280.0).expect("warm soil temperature");
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        let a = 0.5 * (1.0 - (std::f64::consts::PI * 0.2 / cap).cos());
        let ice_saturation = qsat(272.0, b.pressure_pa, true).expect("ice saturation");
        let q = 0.5 * (a * ice_saturation + ice_saturation);
        let mut f = forcing(272.0, q);
        // Freeze the physical vector prospectively: the litter's radiative
        // loss balances its initial top-conduction gain, so the exact
        // zero-vapor certificate is tested without an incidental endpoint
        // humidity shift.
        f.lw_down_w_m2 =
            SIGMA * 272.0_f64.powi(4) + 2.964_604_580_553_614 * (272.0 - 280.0) / b.emissivity;
        let rates = stage_rates(&start, &p, &b, &f, None).expect("frozen rates");
        assert_eq!(rates.el.to_bits(), 0_f64.to_bits());
        assert_eq!(rates.ei.to_bits(), 0_f64.to_bits());
        let WetThermalSupport::Limited(first) =
            wet_thermal_step_limit(&start, &p, &b, &f, None, &rates).expect("frozen support")
        else {
            panic!("revision46 frozen branch was not selected");
        };
        let raw = elementary_with_rates(&start, &p, first.min(0.25), rates)
            .expect("raw frozen candidate");
        assert!(
            wet_thermal_candidate_certificate(&start, &raw.0, &p, &b, &f, None, first.min(0.25))
                .expect("frozen candidate certificate"),
            "raw candidate: {:?}",
            raw.0.litter
        );
        let half = elementary(&start, &p, &b, &f, None, first.min(0.25))
            .expect("first frozen half")
            .0;
        let second_rates = stage_rates(&half, &p, &b, &f, None).expect("fresh second rates");
        let WetThermalSupport::Limited(second) =
            wet_thermal_step_limit(&half, &p, &b, &f, None, &second_rates)
                .expect("fresh frozen support")
        else {
            panic!("revision46 frozen branch was not refreshed");
        };
        assert!(first.is_finite() && second.is_finite() && first > 0.25 && second > 0.25);
        assert!(
            wet_thermal_candidate_certificate(&start, &half, &p, &b, &f, None, first.min(0.25))
                .expect("frozen prefix certificate")
        );
    }

    #[test]
    fn revision46_frozen_cold_soil_preserves_existing_route_while_warm_rejects() {
        let p = parameters();
        let b = boundary();
        let mut frozen = frozen_wet_state();
        let mut warm = warm_wet_state();
        for state in [&mut frozen, &mut warm] {
            state.soil[0].temperature = temp(TF - 1.0).expect("cold soil temperature");
            state.soil[0].enthalpy = energy(-110_000.0).expect("cold soil enthalpy");
        }
        let frozen_rates = stage_rates(&frozen, &p, &b, &forcing(272.0, 0.0), None)
            .expect("frozen cold-soil rates");
        assert_eq!(
            wet_thermal_step_limit(&frozen, &p, &b, &forcing(272.0, 0.0), None, &frozen_rates)
                .expect("frozen cold-soil dispatch"),
            WetThermalSupport::NotApplicable
        );
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        let a = 0.5 * (1.0 - (std::f64::consts::PI * 0.2 / cap).cos());
        let warm_q = a * qsat(280.0, b.pressure_pa, false).expect("warm saturation");
        let warm_forcing = forcing(280.0, warm_q);
        let warm_rates =
            stage_rates(&warm, &p, &b, &warm_forcing, None).expect("warm cold-soil rates");
        assert_eq!(
            wet_thermal_step_limit(&warm, &p, &b, &warm_forcing, None, &warm_rates)
                .expect("warm cold-soil dispatch"),
            WetThermalSupport::Rejected
        );
    }

    #[test]
    fn revision46_frozen_production_step_rejects_above_ceiling() {
        let p = parameters();
        let b = boundary();
        let mut start = frozen_wet_state();
        start.soil[0].enthalpy = energy(110_000.0 * (280.0 - TF)).expect("warm soil enthalpy");
        start.soil[0].temperature = temp(280.0).expect("warm soil temperature");
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        let a = 0.5 * (1.0 - (std::f64::consts::PI * 0.2 / cap).cos());
        let qi = qsat(272.0, b.pressure_pa, true).expect("ice saturation");
        let mut f = forcing(272.0, 0.5 * (a * qi + qi));
        let ktop = 1.0 / (p.litter_depth_m / 0.1 + p.soil_depth_m[0] / 0.2);
        f.lw_down_w_m2 = SIGMA * 272.0_f64.powi(4) + ktop * (272.0 - 280.0) / b.emissivity;
        let rates = stage_rates(&start, &p, &b, &f, None).expect("rates");
        assert_eq!(rates.el.to_bits(), 0_f64.to_bits());
        assert_eq!(rates.ei.to_bits(), 0_f64.to_bits());
        let WetThermalSupport::Limited(limit) =
            wet_thermal_step_limit(&start, &p, &b, &f, None, &rates).expect("support")
        else {
            panic!("frozen support")
        };
        assert!(elementary(&start, &p, &b, &f, None, limit.min(0.25)).is_ok());
        assert!(matches!(
            elementary(&start, &p, &b, &f, None, next_up_nonnegative(limit)),
            Err(TrialFailure::NumericalSupportLimited)
        ));
    }

    #[test]
    fn revision46_frozen_production_fixed_step_is_both_sign_nonexpansive() {
        let p = parameters();
        let b = boundary();
        let mut origin = frozen_wet_state();
        origin.soil[0].enthalpy = energy(110_000.0 * (280.0 - TF)).expect("warm soil enthalpy");
        origin.soil[0].temperature = temp(280.0).expect("warm soil temperature");
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        let a = 0.5 * (1.0 - (std::f64::consts::PI * 0.2 / cap).cos());
        let qi = qsat(272.0, b.pressure_pa, true).expect("ice saturation");
        let mut f = forcing(272.0, 0.5 * (a * qi + qi));
        let ktop = 1.0 / (p.litter_depth_m / 0.1 + p.soil_depth_m[0] / 0.2);
        f.lw_down_w_m2 = SIGMA * 272.0_f64.powi(4) + ktop * (272.0 - 280.0) / b.emissivity;
        let mut low = origin.clone();
        let mut high = origin.clone();
        let cf = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k
            + CI * 0.2;
        for (state, delta) in [(&mut low, -1e-6), (&mut high, 1e-6)] {
            state.litter.temperature = temp(272.0 + delta).expect("perturbed temperature");
            state.litter.enthalpy =
                energy(origin.litter.enthalpy.as_j_m2() + cf * delta).expect("perturbed enthalpy");
        }
        let limits = [&origin, &low, &high]
            .into_iter()
            .map(|state| {
                let rates = stage_rates(state, &p, &b, &f, None).expect("perturbed rates");
                assert_eq!(rates.el.to_bits(), 0_f64.to_bits());
                assert_eq!(rates.ei.to_bits(), 0_f64.to_bits());
                let WetThermalSupport::Limited(limit) =
                    wet_thermal_step_limit(state, &p, &b, &f, None, &rates)
                        .expect("perturbed support")
                else {
                    panic!("perturbed frozen support")
                };
                limit
            })
            .fold(f64::INFINITY, f64::min);
        let step = limits.min(0.25);
        let low_end = elementary(&low, &p, &b, &f, None, step)
            .expect("low production step")
            .0;
        let high_end = elementary(&high, &p, &b, &f, None, step)
            .expect("high production step")
            .0;
        let norm = (high_end.litter.temperature.as_kelvin()
            - low_end.litter.temperature.as_kelvin())
        .abs()
        .max(
            high_end
                .soil
                .iter()
                .zip(&low_end.soil)
                .map(|(high, low)| {
                    (high.temperature.as_kelvin() - low.temperature.as_kelvin()).abs()
                })
                .fold(0.0, f64::max),
        );
        assert!(norm <= 2e-6 + 1e-12, "{norm}");
    }

    #[test]
    fn warm_vapor_support_admits_deadbands_and_adjacent_active_branches() {
        let p = parameters();
        let b = boundary();
        let s = warm_wet_state();
        let capacity = 1000.0 * 0.12 * p.litter_depth_m;
        let a = 0.5 * (1.0 - (std::f64::consts::PI * 0.2 / capacity).cos());
        let qsat_l = qsat(280.0, b.pressure_pa, false).expect("liquid saturation");
        let lower = a * qsat_l;
        for q in [lower, qsat_l] {
            let f = forcing(280.0, q);
            assert!(
                wet_thermal_candidate_certificate(&s, &s, &p, &b, &f, None, 1.0)
                    .expect("deadband certificate")
            );
        }
        let outside = forcing(280.0, next_down_nonnegative(lower));
        assert!(elementary(&s, &p, &b, &outside, None, 1.0).is_ok());
        let outside = forcing(280.0, next_up_nonnegative(qsat_l));
        assert!(elementary(&s, &p, &b, &outside, None, 1.0).is_ok());
    }

    #[test]
    fn warm_wet_support_retains_warm_to_plateau_as_localizer_evidence() {
        let p = parameters();
        let b = boundary();
        let mut start = warm_wet_state();
        let m = start.litter.total_water.as_kg_m2();
        let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
        start.litter.temperature = temp(TF + 0.05).expect("near-plateau warm temperature");
        start.litter.enthalpy =
            energy(LF * m + (cd + CW * m) * 0.05).expect("near-plateau warm enthalpy");
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        let a = 0.5 * (1.0 - (std::f64::consts::PI * m / cap).cos());
        let q = a * qsat(TF + 0.05, b.pressure_pa, false).expect("warm qsat");
        let mut f = forcing(TF, q);
        f.lw_down_w_m2 = 0.0;
        let rates = stage_rates(&start, &p, &b, &f, None).expect("crossing rates");
        let WetThermalSupport::Limited(support) =
            wet_thermal_step_limit(&start, &p, &b, &f, None, &rates).expect("crossing support")
        else {
            panic!("warm support");
        };
        let before = start.clone();
        let guard = WarmVaporObservationGuard::arm();
        match localize_boundary(&start, &p, &b, &f, None, support) {
            Ok(Localized::Complete(h, _)) => assert!(h > 0.0 && h < support),
            Ok(Localized::WithdrawalSupportLimited) => panic!("withdrawal support"),
            Ok(Localized::ThermalSupportLimited) => panic!("thermal support"),
            Ok(Localized::NumericalSupportLimited) => panic!("numerical support"),
            Err(error) => panic!("{error:?}"),
        }
        let observations = WarmVaporObservationGuard::take();
        drop(guard);
        assert_eq!(
            start, before,
            "localizer replays from immutable caller state"
        );
        let replay_starts = observations
            .iter()
            .filter_map(|observation| observation.start_mass.zip(observation.step_s))
            .collect::<Vec<_>>();
        assert!(
            replay_starts.len() >= 4,
            "localizer performed production fine replays"
        );
        assert!(
            replay_starts
                .windows(2)
                .any(|pair| pair[0].1.to_bits() != pair[1].1.to_bits())
        );
    }

    #[test]
    fn warm_active_vapor_localizer_replays_from_immutable_state() {
        let p = parameters();
        let b = boundary();
        let mut start = warm_wet_state();
        let mass = start.litter.total_water.as_kg_m2();
        let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
        start.litter.temperature = temp(TF + 0.05).expect("near-plateau warm temperature");
        start.litter.enthalpy =
            energy(LF * mass + (cd + CW * mass) * 0.05).expect("near-plateau warm enthalpy");
        let mut forcing = forcing(TF, 0.0);
        forcing.lw_down_w_m2 = 0.0;
        let rates = stage_rates(&start, &p, &b, &forcing, None).expect("active-vapor rates");
        assert!(rates.el > 0.0 && rates.hdot - LF * (-rates.el) < 0.0);
        let WetThermalSupport::Limited(support) =
            wet_thermal_step_limit(&start, &p, &b, &forcing, None, &rates)
                .expect("active-vapor support")
        else {
            panic!("warm active-vapor support");
        };
        let before = start.clone();
        let guard = WarmVaporObservationGuard::arm();
        let localized = localize_boundary(&start, &p, &b, &forcing, None, support)
            .expect("active-vapor localization");
        let observations = WarmVaporObservationGuard::take();
        drop(guard);
        assert_eq!(start, before, "localizer does not mutate caller state");
        let Localized::Complete(step, fine) = localized else {
            panic!("active vapor localizer completes");
        };
        assert!(step > 0.0 && step < support);
        assert!(fine_journal_has_events(&fine));
        assert!(
            fine.half.receipt.ledger.liquid_out > 0.0 || fine.end.receipt.ledger.liquid_out > 0.0
        );
        let starts = observations
            .iter()
            .filter_map(|observation| observation.start_mass.zip(observation.step_s))
            .collect::<Vec<_>>();
        assert!(
            starts.len() >= 4
                && starts
                    .windows(2)
                    .any(|pair| pair[0].1.to_bits() != pair[1].1.to_bits())
        );
        assert!(
            starts
                .iter()
                .any(|(start_mass, _)| start_mass.to_bits() != mass.to_bits())
        );
    }

    #[test]
    fn warm_wet_support_routes_caloric_g0_by_outgoing_direction_and_refreshes_fine_halves() {
        let p = parameters();
        let b = boundary();
        let mut warm = warm_wet_state();
        let m = warm.litter.total_water.as_kg_m2();
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        let a = 0.5 * (1.0 - (std::f64::consts::PI * m / cap).cos());
        warm.litter.enthalpy = energy(LF * m).expect("g0 enthalpy");
        warm.litter.temperature = temp(TF).expect("g0 temperature");
        let q = 0.5
            * (a * qsat(TF, b.pressure_pa, false).expect("lower liquid saturation")
                + qsat(TF, b.pressure_pa, false).expect("upper liquid saturation"));

        let mut warming = forcing(TF, q);
        warming.lw_down_w_m2 += 100.0;
        let warming_rates = stage_rates(&warm, &p, &b, &warming, None).expect("warming rates");
        assert!(warming_rates.hdot > 0.0);
        let WetThermalSupport::Limited(first) =
            wet_thermal_step_limit(&warm, &p, &b, &warming, None, &warming_rates)
                .expect("warm support")
        else {
            panic!("warm branch");
        };

        let first_half = elementary(&warm, &p, &b, &warming, None, 0.25)
            .expect("first warm elementary half")
            .0;
        let second_rates =
            stage_rates(&first_half, &p, &b, &warming, None).expect("fresh second-half rates");
        let WetThermalSupport::Limited(second) =
            wet_thermal_step_limit(&first_half, &p, &b, &warming, None, &second_rates)
                .expect("fresh second-half support")
        else {
            panic!("second warm branch");
        };
        let second_half = elementary(&first_half, &p, &b, &warming, None, 0.25)
            .expect("second warm elementary half")
            .0;
        assert!(first.is_finite() && second.is_finite() && first > 0.25 && second > 0.25);
        assert!(second_half.litter.temperature.as_kelvin() > TF);

        let mut cooling = forcing(TF, q);
        cooling.lw_down_w_m2 = 0.0;
        let cooling_rates = stage_rates(&warm, &p, &b, &cooling, None).expect("cooling rates");
        assert!(cooling_rates.hdot < 0.0);
        assert_eq!(
            wet_thermal_step_limit(&warm, &p, &b, &cooling, None, &cooling_rates)
                .expect("cooling g0 support"),
            WetThermalSupport::NotApplicable
        );
        let cooled = elementary(&warm, &p, &b, &cooling, None, 0.25)
            .expect("cooling plateau entry")
            .0;
        assert_eq!(cooled.litter.temperature.as_kelvin(), TF);
        assert!(cooled.litter.ice.as_kg_m2() > 0.0);
    }

    #[test]
    fn warm_vapor_support_bounds_perturbation_and_admits_active_vapor() {
        let p = parameters();
        let b = boundary();
        let mut start = warm_wet_state();
        start.soil[0].enthalpy = energy(110_000.0 * (280.0 - TF)).expect("warm soil enthalpy");
        start.soil[0].temperature = temp(280.0).expect("warm soil temperature");
        let m = start.litter.total_water.as_kg_m2();
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        let a = 0.5 * (1.0 - (std::f64::consts::PI * m / cap).cos());
        let qsat_l = qsat(280.0, b.pressure_pa, false).expect("liquid saturation");
        let lower = a * qsat_l;
        let q = 0.5 * (lower + qsat_l);
        let mut perturbed = forcing(280.01, q);
        perturbed.lw_down_w_m2 = SIGMA * 280.01_f64.powi(4);
        let mut evolved = start.clone();
        advance_native_ground(&mut evolved, &p, &b, &perturbed, &interval(), 1.0, None)
            .expect("bounded near-equilibrium continuation");
        assert!(evolved.litter.temperature.as_kelvin() > 280.0);
        assert!(evolved.litter.temperature.as_kelvin() < 280.01);
        assert!(evolved.soil[0].temperature.as_kelvin() > 279.999);

        let mut rejected = start.clone();
        let active_vapor = forcing(280.01, next_down_nonnegative(lower));
        advance_native_ground(&mut rejected, &p, &b, &active_vapor, &interval(), 1.0, None)
            .expect("active-vapor continuation");
        assert!(rejected.litter.total_water.as_kg_m2() < start.litter.total_water.as_kg_m2());
    }

    #[test]
    fn warm_vapor_murphy_koop_bound_reference_rows() {
        let pressure = 97_964.671_196_563_02;
        let references: [(f64, f64, f64, f64, f64); 3] = [
            (
                273.15,
                273.15,
                611.212_697_826_794_6,
                0.072_675_629_809_081_04,
                0.000_283_369_404_856_852_9,
            ),
            (
                280.0,
                282.0,
                1_136.755_272_071_822_4,
                0.068_754_213_724_671_28,
                0.000_500_616_764_119_318_1,
            ),
            (
                319.0,
                320.0,
                10_545.481_658_386_181,
                0.051_131_131_569_344_145,
                0.003_720_102_187_280_330_4,
            ),
        ];
        for (lo, hi, expected_es, expected_ell, expected_qprime) in references {
            let mut boundary = boundary();
            boundary.pressure_pa = pressure;
            let state = warm_wet_state();
            let guard = WarmVaporObservationGuard::arm();
            warm_vapor_box_limit(
                &state,
                &parameters(),
                &boundary,
                &forcing(lo, 0.0),
                state.litter.total_water.as_kg_m2(),
                state.litter.total_water.as_kg_m2(),
                lo,
                hi,
                &[280.0],
                &[280.0],
            )
            .expect("production Murphy--Koop bound");
            let observations = WarmVaporObservationGuard::take();
            drop(guard);
            let observed = observations
                .iter()
                .find(|observation| observation.es_hi.is_finite())
                .expect("production component observation");
            assert!((observed.es_hi - expected_es).abs() < 1e-9);
            assert!((observed.ell - expected_ell).abs() < 1e-14);
            assert!((observed.qprime - expected_qprime).abs() < 1e-15);
        }
    }

    #[test]
    fn warm_vapor_support_factor_and_availability_boxes() {
        let p = parameters();
        let b = boundary();
        let mut s = warm_wet_state();
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        // Actual boxes; the middle interval crosses B/2 and takes sin_max=1.
        for (lo_fraction, hi_fraction, expected_limit) in [
            (0.1, 0.2, 15.002_473_361_358_739),
            (0.4, 0.6, 16.755_409_285_720_734),
            (0.8, 0.9, 21.813_306_827_464_608),
        ] {
            let m = cap * lo_fraction;
            let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
            s.litter.total_water = mass(m).expect("box mass");
            s.litter.liquid = mass(m).expect("box liquid");
            s.litter.enthalpy = energy(LF * m + (cd + CW * m) * (280.0 - TF)).expect("box H");
            let f = forcing(280.0, 0.0);
            let analytic = warm_vapor_box_limit(
                &s,
                &p,
                &b,
                &f,
                cap * lo_fraction,
                cap * hi_fraction,
                280.0,
                280.0,
                &[s.soil[0].temperature.as_kelvin()],
                &[s.soil[0].temperature.as_kelvin()],
            )
            .expect("box analytic limit");
            assert!(analytic.is_finite() && analytic > 0.0);
            assert!((analytic - expected_limit).abs() < 1e-11, "{analytic}");
            let l = 0.5 / analytic;
            assert!(0.49 / l * l <= 0.5);
            assert!(0.51 / l * l > 0.5);
        }
        let s = warm_wet_state();
        let f = forcing(280.0, 0.0);
        let m = s.litter.total_water.as_kg_m2();
        let limit = warm_vapor_box_limit(
            &s,
            &p,
            &b,
            &f,
            m,
            m,
            280.0,
            280.0,
            &[s.soil[0].temperature.as_kelvin()],
            &[s.soil[0].temperature.as_kelvin()],
        )
        .expect("singleton limit");
        for (factor, expected) in [(0.98, true), (1.02, false)] {
            let h = factor * limit;
            let end = elementary_with_rates(
                &s,
                &p,
                h,
                stage_rates(&s, &p, &b, &f, None).expect("singleton rates"),
            )
            .expect("matching candidate")
            .0;
            assert_eq!(
                warm_vapor_candidate_certificate(
                    &s,
                    &end,
                    &p,
                    &b,
                    &f,
                    &stage_rates(&s, &p, &b, &f, None).expect("certificate rates"),
                    h
                )
                .expect("certificate"),
                expected
            );
        }
    }

    #[test]
    fn warm_vapor_two_layer_box_observes_bottom_row() {
        let mut parameters = parameters();
        parameters.soil_depth_m.push(0.2);
        parameters.soil_porosity.push(0.45);
        parameters.soil_solid_heat_capacity_j_m3_k.push(2.0e6);
        parameters.soil_suction_m.push(0.2);
        parameters.soil_b.push(4.0);
        parameters.soil_solid_k_w_m_k.push(2.5);
        parameters.soil_dry_k_w_m_k.push(0.2);
        let mut state = warm_wet_state();
        state.soil[0].temperature = temp(280.0).expect("warm top soil");
        state.soil[0].enthalpy = energy(110_000.0 * (280.0 - TF)).expect("warm top enthalpy");
        state.soil.push(NativeGroundSoilLayer {
            total_water: mass(0.0).expect("dry lower soil"),
            enthalpy: energy(220_000.0 * (280.0 - TF)).expect("warm lower enthalpy"),
            temperature: temp(280.0).expect("warm lower soil"),
        });
        let mass = state.litter.total_water.as_kg_m2();
        let guard = WarmVaporObservationGuard::arm();
        let limit = warm_vapor_box_limit(
            &state,
            &parameters,
            &boundary(),
            &forcing(280.0, 0.0),
            mass,
            mass,
            280.0,
            280.0,
            &[280.0, 280.0],
            &[280.0, 280.0],
        )
        .expect("two-layer production box");
        let observations = WarmVaporObservationGuard::take();
        drop(guard);
        let observed = observations
            .iter()
            .find(|observation| observation.rows.len() == 4)
            .expect("production two-layer rows");
        assert!(limit.is_finite() && limit > 0.0);
        assert!(
            observed
                .rows
                .iter()
                .all(|row| row.is_finite() && *row > 0.0)
        );
        assert!(
            (observed.rows[3] - 1.0 / 55_000.0).abs() < 1e-18,
            "bottom production row: {}",
            observed.rows[3]
        );
    }

    #[test]
    fn warm_vapor_near_zero_and_zero_water_keep_distinct_routes() {
        let parameters = parameters();
        let boundary = boundary();
        let mut near_zero = warm_wet_state();
        let mass0 = 1e-6;
        let cd = parameters.litter_depth_m
            * parameters.litter_dry_density_kg_m3
            * parameters.litter_specific_heat_j_kg_k;
        near_zero.litter.total_water = mass(mass0).expect("near-zero water");
        near_zero.litter.liquid = mass(mass0).expect("near-zero liquid");
        near_zero.litter.ice = mass(0.0).expect("no ice");
        near_zero.litter.temperature = temp(280.0).expect("warm near-zero litter");
        near_zero.litter.enthalpy =
            energy(LF * mass0 + (cd + CW * mass0) * (280.0 - TF)).expect("near-zero enthalpy");
        let (near_zero_end, receipt) = elementary(
            &near_zero,
            &parameters,
            &boundary,
            &forcing(280.0, 0.0),
            None,
            0.1,
        )
        .expect("near-zero warm evolution");
        let rates = stage_rates(
            &near_zero,
            &parameters,
            &boundary,
            &forcing(280.0, 0.0),
            None,
        )
        .expect("near-zero rates");
        assert!(rates.el > 0.0);
        assert!(matches!(
            wet_thermal_step_limit(
                &near_zero,
                &parameters,
                &boundary,
                &forcing(280.0, 0.0),
                None,
                &rates
            )
            .expect("near-zero support"),
            WetThermalSupport::Limited(limit) if limit.is_finite() && limit > 0.0
        ));
        assert!(
            near_zero_end.litter.total_water.as_kg_m2() > 0.0
                && near_zero_end.litter.total_water.as_kg_m2() < mass0
        );
        assert!(receipt.ledger.liquid_out > 0.0);
        let guard = WarmVaporObservationGuard::arm();
        assert!(
            warm_vapor_candidate_certificate(
                &near_zero,
                &near_zero_end,
                &parameters,
                &boundary,
                &forcing(280.0, 0.0),
                &rates,
                0.1,
            )
            .expect("near-zero certificate")
        );
        let observations = WarmVaporObservationGuard::take();
        drop(guard);
        assert!(observations.iter().any(|observation| {
            observation.start_mass == Some(mass0)
                && observation.step_s == Some(0.1)
                && observation
                    .limit
                    .is_some_and(|limit| limit.is_finite() && limit > 0.0)
        }));
        let mut zero = near_zero.clone();
        zero.litter.total_water = mass(0.0).expect("zero water");
        zero.litter.liquid = mass(0.0).expect("zero liquid");
        zero.litter.enthalpy = energy(cd * (280.0 - TF)).expect("dry enthalpy");
        assert!(matches!(
            warm_vapor_box_limit(
                &zero,
                &parameters,
                &boundary,
                &forcing(280.0, 0.0),
                0.0,
                0.0,
                280.0,
                280.0,
                &[280.0],
                &[280.0],
            ),
            Err(NativeGroundError::Numerical("warm vapor box domain"))
        ));
        let (_, receipt) = elementary(
            &zero,
            &parameters,
            &boundary,
            &forcing(280.0, 0.0),
            None,
            0.1,
        )
        .expect("dry route remains valid");
        assert_eq!(receipt.ledger.liquid_out, 0.0);
    }

    #[test]
    fn warm_vapor_tf_uses_gdot_not_hdot() {
        let p = parameters();
        let b = boundary();
        let mut s = warm_wet_state();
        let m = s.litter.total_water.as_kg_m2();
        s.litter.enthalpy = energy(LF * m).expect("Tf H");
        s.litter.temperature = temp(TF).expect("Tf T");
        let mut f = forcing(TF, 0.0);
        let initial = stage_rates(&s, &p, &b, &f, None).expect("rates");
        f.lw_down_w_m2 += (-0.5 * LF * initial.el - initial.hdot) / b.emissivity;
        let r = stage_rates(&s, &p, &b, &f, None).expect("forced rates");
        let gdot = r.hdot - LF * (-r.el);
        assert!(r.hdot < 0.0 && gdot > 0.0);
        assert!((r.hdot + 0.5 * LF * r.el).abs() < 1e-9);
        assert_eq!(
            matches!(
                wet_thermal_step_limit(&s, &p, &b, &f, None, &r).expect("support"),
                WetThermalSupport::Limited(_)
            ),
            gdot > 0.0
        );
    }

    #[test]
    fn warm_vapor_condensation_retains_boundary_donor_enthalpy() {
        let p = parameters();
        let b = boundary();
        let s = warm_wet_state();
        let q = qsat(280.0, b.pressure_pa, false).expect("qs") + 0.001;
        let f = forcing(285.0, q);
        let (_, receipt) = elementary(&s, &p, &b, &f, None, 0.1).expect("condensation");
        let hv = LF + 2.501e6 + CPV * (285.0 - TF);
        assert!(receipt.ledger.liquid_in > 0.0);
        assert!((receipt.ledger.vapor_energy_in - hv * receipt.ledger.liquid_in).abs() < 1e-6);
    }

    #[test]
    fn warm_vapor_hard_pressure_and_regime_exclusions() {
        let p = parameters();
        let mut b = boundary();
        let s = warm_wet_state();
        b.pressure_pa = murphy_koop_liquid_es(280.0);
        assert!(matches!(
            elementary(&s, &p, &b, &forcing(280.0, 0.0), None, 0.1),
            Err(TrialFailure::Guard(NativeGroundError::Invalid(
                "Murphy--Koop pressure"
            )))
        ));
        let b = boundary();
        let mut capacity = warm_wet_state();
        capacity.litter.capacity_state = NativeGroundCapacityState::CapacityActive;
        let rates =
            stage_rates(&capacity, &p, &b, &forcing(280.0, 0.0), None).expect("capacity rates");
        assert_eq!(
            wet_thermal_step_limit(&capacity, &p, &b, &forcing(280.0, 0.0), None, &rates)
                .expect("capacity exclusion"),
            WetThermalSupport::NotApplicable
        );
        let mut icy = warm_wet_state();
        icy.litter.liquid = mass(0.0).expect("no liquid");
        icy.litter.ice = icy.litter.total_water;
        let rates = stage_rates(&icy, &p, &b, &forcing(280.0, 0.0), None).expect("icy rates");
        assert_eq!(
            wet_thermal_step_limit(&icy, &p, &b, &forcing(280.0, 0.0), None, &rates)
                .expect("icy exclusion"),
            WetThermalSupport::NotApplicable
        );
    }

    #[test]
    fn warm_active_vapor_refreshes_coarse_and_fine_starts() {
        let p = parameters();
        let b = boundary();
        let s = warm_wet_state();
        let f = forcing(280.0, 0.0);
        let mut state = s.clone();
        let mut trace = Vec::new();
        let guard = WarmVaporObservationGuard::arm();
        advance_native_ground(&mut state, &p, &b, &f, &interval(), 0.2, Some(&mut trace))
            .expect("refined controller");
        let observations = WarmVaporObservationGuard::take();
        drop(guard);
        assert!(!trace.is_empty());
        let starts = observations
            .iter()
            .filter_map(|observation| observation.start_mass.zip(observation.step_s))
            .collect::<Vec<_>>();
        assert!(starts.iter().any(|(mass, step)| {
            mass.to_bits() == s.litter.total_water.as_kg_m2().to_bits() && *step > 0.0
        }));
        assert!(
            starts
                .iter()
                .any(|(mass, step)| *mass < s.litter.total_water.as_kg_m2() && *step > 0.0)
        );
    }

    #[test]
    fn warm_wet_support_treats_none_and_canonical_zero_rain_equivalently() {
        let p = parameters();
        let b = boundary();
        let start = warm_wet_state();
        let m = start.litter.total_water.as_kg_m2();
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        let a = 0.5 * (1.0 - (std::f64::consts::PI * m / cap).cos());
        let qsat_l = qsat(280.0, b.pressure_pa, false).expect("liquid saturation");
        let f = forcing(280.0, 0.5 * (a * qsat_l + qsat_l));
        let zero = hourly_rain(0.0, TF);
        let rates_none = stage_rates(&start, &p, &b, &f, None).expect("no-receipt rates");
        let rates_zero = stage_rates(&start, &p, &b, &f, Some(&zero)).expect("zero-receipt rates");
        assert_eq!(
            wet_thermal_step_limit(&start, &p, &b, &f, None, &rates_none)
                .expect("no-receipt support"),
            wet_thermal_step_limit(&start, &p, &b, &f, Some(&zero), &rates_zero)
                .expect("zero-receipt support")
        );
        assert_eq!(
            elementary(&start, &p, &b, &f, None, 0.25).expect("no-receipt step"),
            elementary(&start, &p, &b, &f, Some(&zero), 0.25).expect("zero-receipt step")
        );

        let mut no_receipt = start.clone();
        let mut zero_receipt = start;
        for state in [&mut no_receipt, &mut zero_receipt] {
            state.soil[0].enthalpy = energy(110_000.0 * (280.0 - TF)).expect("warm soil enthalpy");
            state.soil[0].temperature = temp(280.0).expect("warm soil temperature");
        }
        let mut trace = Vec::new();
        let none_receipt = advance_native_ground(
            &mut no_receipt,
            &p,
            &b,
            &f,
            &interval(),
            NATIVE_HOURLY_SUPPORT_S,
            Some(&mut trace),
        )
        .expect("rain-free controller");
        let zero_receipt_result = advance_native_ground_with_profile_and_rain(
            &mut zero_receipt,
            &p,
            &b,
            &f,
            &interval(),
            NATIVE_HOURLY_SUPPORT_S,
            NativeGroundNumericalProfile::practical(),
            Some(&zero),
            None,
        )
        .expect("zero-receipt controller");
        assert!(!trace.is_empty());
        assert_eq!(no_receipt, zero_receipt);
        assert_eq!(none_receipt, zero_receipt_result);

        let mut active_state = warm_wet_state();
        let active = forcing(280.0, next_down_nonnegative(a * qsat_l));
        advance_native_ground_with_profile_and_rain(
            &mut active_state,
            &p,
            &b,
            &active,
            &interval(),
            NATIVE_HOURLY_SUPPORT_S,
            NativeGroundNumericalProfile::practical(),
            Some(&zero),
            None,
        )
        .expect("zero-receipt active vapor");
        assert!(active_state.litter.total_water.as_kg_m2().is_finite());
    }

    #[test]
    fn warm_wet_selected_temperature_and_soil_envelope_reject_without_old_controller() {
        let p = parameters();
        let b = boundary();
        let mut start = warm_wet_state();
        let m = start.litter.total_water.as_kg_m2();
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
        let q_for = |temperature| {
            let a = 0.5 * (1.0 - (std::f64::consts::PI * m / cap).cos());
            let saturation = qsat(temperature, b.pressure_pa, false).expect("liquid saturation");
            forcing(temperature, 0.5 * (a * saturation + saturation))
        };

        // `TemperatureKelvin` rejects an initial value above 320 K.  Start at
        // the exact admitted endpoint and drive its Euler candidate outward.
        start.litter.temperature = temp(320.0).expect("upper litter temperature");
        start.litter.enthalpy =
            energy(LF * m + (cd + CW * m) * (320.0 - TF)).expect("upper litter enthalpy");
        let mut outward = q_for(320.0);
        outward.lw_down_w_m2 += 1_000.0;
        let outward_result = elementary(&start, &p, &b, &outward, None, 1.0);
        assert!(
            matches!(
                outward_result,
                Err(TrialFailure::NumericalSupportLimited
                    | TrialFailure::Guard(NativeGroundError::Numerical(
                        "litter thermal boundary outward"
                    )))
            ),
            "{outward_result:?}"
        );

        let mut cold_soil = warm_wet_state();
        cold_soil.soil[0].temperature = temp(TF - 1.0).expect("cold soil temperature");
        cold_soil.soil[0].enthalpy = energy(-110_000.0).expect("cold soil enthalpy");
        assert!(matches!(
            elementary(&cold_soil, &p, &b, &q_for(280.0), None, 1.0),
            Err(TrialFailure::NumericalSupportLimited)
        ));

        let mut icy_soil = warm_wet_state();
        icy_soil.soil[0].total_water = mass(1.0).expect("soil water");
        icy_soil.soil[0].temperature = temp(TF - 1.0).expect("cold soil temperature");
        icy_soil.soil[0].enthalpy = energy(-LF - 110_000.0).expect("cold soil enthalpy");
        assert!(matches!(
            elementary(&icy_soil, &p, &b, &q_for(280.0), None, 1.0),
            Err(TrialFailure::NumericalSupportLimited)
        ));

        let before = cold_soil.clone();
        assert!(matches!(
            advance_native_ground(
                &mut cold_soil,
                &p,
                &b,
                &q_for(280.0),
                &interval(),
                1.0,
                None
            ),
            Err(NativeGroundError::Numerical(_))
        ));
        assert_eq!(cold_soil, before);
    }

    #[test]
    fn localizer_replays_fine_chain_for_equilibrium_and_raw_phase_boundaries() {
        let p = parameters();
        let b = boundary();
        let mut crossing = state(-10.0, 0.0);
        crossing.litter = NativeGroundLitter {
            total_water: mass(0.2).expect("mass"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(0.0).expect("mass"),
            ice: mass(0.2).expect("mass"),
            enthalpy: energy(-10.0).expect("energy"),
            temperature: temp(TF - 10.0 / (3000.0 + CI * 0.2)).expect("temperature"),
        };
        let mut warm = forcing(285.0, 0.0);
        warm.lw_down_w_m2 = 1000.0;
        let t = localize_boundary(&crossing, &p, &b, &warm, None, 10.0).expect("equilibrium root");
        assert!(matches!(t,Localized::Complete(h,_) if h>0.0&&h<10.0));
        let mut thin = p.clone();
        thin.litter_depth_m = 1e-6;
        let mut dry = state(0.0, 0.0);
        dry.litter = NativeGroundLitter {
            total_water: mass(0.0001).expect("mass"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(0.0001).expect("mass"),
            ice: mass(0.0).expect("mass"),
            enthalpy: energy(LF * 0.0001 + (0.15 + CW * 0.0001) * (280.0 - TF)).expect("energy"),
            temperature: temp(280.0).expect("temperature"),
        };
        let mut cold_ice = dry;
        cold_ice.litter.liquid = mass(0.0).expect("liquid");
        cold_ice.litter.ice = mass(0.0001).expect("ice");
        cold_ice.litter.temperature = temp(272.0).expect("cold temperature");
        cold_ice.litter.enthalpy =
            energy((0.15 + CI * 0.0001) * (272.0 - TF)).expect("cold enthalpy");
        let cold_forcing = forcing(272.0, 0.0);
        assert!(matches!(
            fine_probe(&cold_ice, &thin, &b, &cold_forcing, None, 1.0),
            Ok(FineOutcome::WithdrawalSupportLimited {
                phase: Phase::Ice,
                ..
            })
        ));
    }
    fn interval() -> NativeGroundInterval {
        NativeGroundInterval {
            interval_id: 1,
            provider_id: "test".into(),
            area_id: "tile".into(),
        }
    }
    #[test]
    fn advance_localizes_one_real_melt_start_and_completes_support() {
        let p = parameters();
        let b = boundary();
        let mut initial = state(-10.0, 0.0);
        initial.litter = NativeGroundLitter {
            total_water: mass(0.2).expect("mass"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(0.0).expect("mass"),
            ice: mass(0.2).expect("mass"),
            enthalpy: energy(-10.0).expect("energy"),
            temperature: temp(TF - 10.0 / (3000.0 + CI * 0.2)).expect("temperature"),
        };
        let mut f = forcing(285.0, 0.0);
        f.lw_down_w_m2 = 1000.0;
        let mut traced = initial.clone();
        let mut steps = Vec::new();
        let receipt =
            advance_native_ground(&mut traced, &p, &b, &f, &interval(), 1.0, Some(&mut steps))
                .expect("full event interval");
        let mut plain = initial;
        let plain_receipt = advance_native_ground(&mut plain, &p, &b, &f, &interval(), 1.0, None)
            .expect("untraced interval");
        assert_eq!(traced, plain);
        assert_eq!(receipt, plain_receipt);
        let events: Vec<_> = steps
            .iter()
            .filter(|x| {
                x.event_keys
                    .contains(&NativeGroundEventKey::LitterFreezeTransition)
            })
            .collect();
        assert_eq!(events.len(), 1, "one physical ice-to-mixed transition");
        let time = events[0].event_time_s.expect("absolute event time");
        assert!((0.004..0.02).contains(&time), "event time {time}");
        assert!((steps.iter().map(|x| x.dt_s).sum::<f64>() - 1.0).abs() < 1e-12);
        assert!(traced.litter.liquid.as_kg_m2() > 0.0);
        assert!(steps.len() < 100);
        for step in &steps {
            closure(&step.pre, &step.post, &p, &step.receipt).expect("per-half closure");
        }
    }

    #[test]
    fn late_fine_numerical_scratch_failure_localizes_prefix_without_commit() {
        let p = parameters();
        let b = boundary();
        let mut initial = state(-10.0, 0.0);
        initial.litter = NativeGroundLitter {
            total_water: mass(0.2).expect("mass"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(0.0).expect("mass"),
            ice: mass(0.2).expect("mass"),
            enthalpy: energy(-10.0).expect("energy"),
            temperature: temp(TF - 10.0 / (3000.0 + CI * 0.2)).expect("temperature"),
        };
        let mut f = forcing(285.0, 0.0);
        f.lw_down_w_m2 = 1000.0;
        let mut control = initial.clone();
        let control_r = advance_native_ground(&mut control, &p, &b, &f, &interval(), 1.0, None)
            .expect("control");
        let _failure_guard = LateFineFailureGuard::arm();
        let mut injected = initial.clone();
        let mut trace = Vec::new();
        let injected_r = advance_native_ground(
            &mut injected,
            &p,
            &b,
            &f,
            &interval(),
            1.0,
            Some(&mut trace),
        )
        .expect("retry");
        assert!(trace.iter().any(|x| {
            x.event_keys
                .contains(&NativeGroundEventKey::LitterFreezeTransition)
        }));
        closure(&initial, &injected, &p, &injected_r).expect("closure");
        assert!(
            (control.litter.enthalpy.as_j_m2() - injected.litter.enthalpy.as_j_m2()).abs()
                <= NativeGroundNumericalProfile::practical().energy_abs
        );
        assert!(control_r.accepted_steps > 0 && injected_r.accepted_steps > 0);
    }

    #[test]
    fn refreshed_cfl_support_retries_without_committing_rejected_piece() {
        let mut p = parameters();
        p.litter_depth_m = 0.01;
        let b = boundary();
        let mut initial = state(0.0, 0.0);
        initial.litter = NativeGroundLitter {
            total_water: mass(0.973).expect("m"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(0.973).expect("w"),
            ice: mass(0.0).expect("i"),
            enthalpy: energy(LF * 0.973).expect("h"),
            temperature: temp(TF).expect("t"),
        };
        let f = forcing(TF, qsat(TF, 101_325.0, false).expect("q"));
        let rain = hourly_rain(1.332, TF);
        let mut control = initial.clone();
        let control_r = advance_native_ground_with_profile_and_rain(
            &mut control,
            &p,
            &b,
            &f,
            &interval(),
            NATIVE_HOURLY_SUPPORT_S,
            NativeGroundNumericalProfile::practical(),
            Some(&rain),
            None,
        )
        .expect("control");
        let _guard = RefreshedCflFailureGuard::arm();
        let mut injected = initial.clone();
        let injected_r = advance_native_ground_with_profile_and_rain(
            &mut injected,
            &p,
            &b,
            &f,
            &interval(),
            NATIVE_HOURLY_SUPPORT_S,
            NativeGroundNumericalProfile::practical(),
            Some(&rain),
            None,
        )
        .expect("retry");
        closure(&initial, &injected, &p, &injected_r).expect("closure");
        assert!(
            (control.litter.enthalpy.as_j_m2() - injected.litter.enthalpy.as_j_m2()).abs()
                <= NativeGroundNumericalProfile::practical().energy_abs
        );
        assert!(control_r.accepted_steps > 0 && injected_r.accepted_steps > 0);
        assert!(cfl_limit(&initial, &p).expect("initial cfl") > 0.0);
        assert!(cfl_limit(&injected, &p).expect("post cfl") > 0.0);
    }
    #[test]
    fn zero_start_stationary_dry_ground_has_no_zero_time_event_loop() {
        let mut column = state(0.0, 0.0);
        let initial = column.clone();
        let mut steps = Vec::new();
        advance_native_ground(
            &mut column,
            &parameters(),
            &boundary(),
            &forcing(TF, 0.0),
            &interval(),
            3600.0,
            Some(&mut steps),
        )
        .expect("complete stationary hour");
        assert_eq!(column, initial);
        assert!(
            steps
                .iter()
                .all(|x| x.event_keys.is_empty() && x.dt_s > 0.0)
        );
        assert!((steps.iter().map(|x| x.dt_s).sum::<f64>() - 3600.0).abs() < f64::EPSILON);
    }
    #[test]
    fn simultaneous_soil_crossings_retain_each_layer_identity() {
        let mut p = parameters();
        p.soil_depth_m.push(0.1);
        p.soil_porosity.push(0.45);
        p.soil_solid_heat_capacity_j_m3_k.push(2e6);
        p.soil_suction_m.push(0.2);
        p.soil_b.push(4.0);
        p.soil_solid_k_w_m_k.push(2.5);
        p.soil_dry_k_w_m_k.push(0.2);
        let mut pre = state(0.0, -110.0);
        pre.soil.push(pre.soil[0].clone());
        let mut post = state(0.0, 110.0);
        post.soil.push(post.soil[0].clone());
        assert_eq!(
            event_keys(&pre, &post, &p),
            vec![
                NativeGroundEventKey::SoilFreezeTransition { layer: 0 },
                NativeGroundEventKey::SoilFreezeTransition { layer: 1 }
            ]
        );
    }

    #[test]
    fn aggregate_face_and_soil_mass_poison_are_rejected() {
        // Receipt topology is qualified before closure arithmetic: a one-layer
        // column has no internal face, so this is an invalid operand shape.
        let p = parameters();
        let pre = state(0.0, 0.0);
        let post = pre.clone();
        let mut r = zero_receipt();
        r.top_litter_debit = 1.0;
        r.top_soil_credit = -1.0;
        r.internal_owner_debits = vec![1.0];
        r.internal_receiver_credits = vec![-0.5];
        assert!(matches!(
            closure(&pre, &post, &p, &r),
            Err(NativeGroundError::Invalid(
                "native ground physical operand shape"
            ))
        ));

        // With a valid two-layer/one-face topology, an uncancelled internal
        // posting must reach the conservation guard rather than shape entry.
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
        let mut pre = state(0.0, 0.0);
        pre.soil.push(pre.soil[0].clone());
        let post = pre.clone();
        let mut r = zero_receipt();
        r.soil_melt = vec![0.0; 2];
        r.soil_freeze = vec![0.0; 2];
        r.internal_owner_debits = vec![1.0];
        r.internal_receiver_credits = vec![-0.5];
        assert!(matches!(
            closure(&pre, &post, &p, &r),
            Err(NativeGroundError::Conservation(_))
        ));

        let p = parameters();
        let pre = state(0.0, 0.0);
        let mut post = pre.clone();
        post.soil[0].total_water = mass(1.0).expect("mass");
        let r = zero_receipt();
        assert!(matches!(
            closure(&pre, &post, &p, &r),
            Err(NativeGroundError::Conservation(_))
        ));
    }

    #[test]
    fn invalid_pretrial_state_fails_before_mutation() {
        let mut column = state(0.0, 0.0);
        let before = column.clone();
        column.soil[0].enthalpy = energy(1.0).expect("energy");
        assert!(matches!(
            advance_native_ground(
                &mut column,
                &parameters(),
                &boundary(),
                &forcing(TF, 0.0),
                &interval(),
                1.0,
                None
            ),
            Err(NativeGroundError::Invalid(_))
        ));
        assert!((column.soil[0].enthalpy.as_j_m2() - 1.0).abs() < f64::EPSILON);
        assert_eq!(before.litter, before.litter);
    }

    #[test]
    fn mixed_freezing_vapor_ledger_keeps_opposing_phase_energy_gross() {
        let p = parameters();
        let b = boundary();
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        let water = cap - 0.000_100_001;
        let ice = 0.0001;
        let mut pre = state(0.0, 0.0);
        pre.litter = NativeGroundLitter {
            total_water: mass(water + ice).expect("mass"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(water).expect("mass"),
            ice: mass(ice).expect("mass"),
            enthalpy: energy(LF * water).expect("energy"),
            temperature: temp(TF).expect("temperature"),
        };
        let qi = qsat(TF, b.pressure_pa, true).expect("ice qsat");
        let ql = qsat(TF, b.pressure_pa, false).expect("liquid qsat");
        assert!(qi < ql);
        let q_between = qi + 0.99 * (ql - qi);
        let (post, r) = elementary(&pre, &p, &b, &forcing(280.0, q_between), None, 1e-6)
            .expect("mixed phase step");
        assert!(
            (r.ledger.liquid_out > 0.0 && r.ledger.ice_in > 0.0)
                || (r.ledger.ice_out > 0.0 && r.ledger.liquid_in > 0.0)
        );
        assert!(r.ledger.vapor_energy_in > 0.0 && r.ledger.vapor_energy_out > 0.0);
        assert!(
            (r.ledger.vapor_energy_in - r.ledger.liquid_energy_in - r.ledger.ice_energy_in).abs()
                < 1e-6
        );
        assert!(
            (r.ledger.vapor_energy_out - r.ledger.liquid_energy_out - r.ledger.ice_energy_out)
                .abs()
                < 1e-6
        );
        closure(&pre, &post, &p, &r).expect("gross mixed-phase closure");
    }

    #[test]
    fn lte_rejects_soil_phase_difference_when_total_water_and_enthalpy_match() {
        let p = parameters();
        let mut coarse = state(0.0, 0.0);
        let mut fine = coarse.clone();
        coarse.soil[0].total_water = mass(40.0).expect("mass");
        fine.soil[0].total_water = mass(40.0).expect("mass");
        coarse.soil[0].temperature = temp(TF).expect("temperature");
        fine.soil[0].temperature = temp(270.0).expect("temperature");
        let receipt = zero_receipt();
        assert!(
            lte(
                &coarse,
                &fine,
                &p,
                &receipt,
                &receipt,
                NativeGroundNumericalProfile::practical(),
            )
            .expect("phase projection")
                > 1.0
        );
    }

    #[test]
    fn extreme_finite_flux_input_is_guard_failure_before_support_retries() {
        let mut b = boundary();
        b.pressure_pa = 1e308;
        b.wind_m_s = 1e100;
        assert!(matches!(
            elementary(
                &state(0.0, 0.0),
                &parameters(),
                &b,
                &forcing(TF, 0.0),
                None,
                1.0
            ),
            Err(TrialFailure::Guard(NativeGroundError::Numerical(_)))
        ));
    }

    #[test]
    fn mass_temperature_seed_and_phase_projection_use_canonical_calorics() {
        let p = parameters();
        let seeded = project_native_ground_mass_temperature_seed(
            &p,
            &NativeGroundMassTemperatureSeed {
                litter_total_water: mass(0.2).expect("mass"),
                litter_temperature: temp(280.0).expect("temperature"),
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: vec![mass(20.0).expect("mass")],
                soil_temperature: vec![temp(270.0).expect("temperature")],
            },
        )
        .expect("seed");
        let phase = project_native_ground_soil_phases(&seeded, &p).expect("phase");
        assert_eq!(phase.len(), 1);
        assert!((phase[0].liquid.as_kg_m2() + phase[0].ice.as_kg_m2() - 20.0).abs() < 1e-9);
        assert!(seeded.litter.liquid.as_kg_m2() > 0.0);
    }

    #[test]
    fn finite_subnormal_wind_underflow_is_numerical_not_unsupported() {
        let mut b = boundary();
        b.wind_m_s = f64::from_bits(1);
        assert!(matches!(
            conductance(&b),
            Err(NativeGroundError::Numerical(_))
        ));
    }

    #[test]
    fn external_canopy_provenance_is_required_and_uses_real_boundary() {
        let mut column = state(0.0, 0.0);
        let before = column.clone();
        let mut b = boundary();
        b.pai = 1.0;
        assert!(matches!(
            advance_native_ground(
                &mut column,
                &parameters(),
                &b,
                &forcing(280.0, 0.0),
                &interval(),
                1.0,
                None
            ),
            Err(NativeGroundError::Unsupported(_))
        ));
        assert_eq!(column, before);
        b.canopy_provider_id = Some("external-canopy".into());
        let receipt = advance_native_ground(
            &mut column,
            &parameters(),
            &b,
            &forcing(280.0, 0.0),
            &interval(),
            1.0,
            None,
        )
        .expect("external canopy boundary");
        assert!(receipt.ledger.liquid_in >= 0.0 && receipt.ledger.liquid_out >= 0.0);
        assert_ne!(column, before);
    }

    #[test]
    fn hourly_rain_receipt_requires_supplied_native_caloric_enthalpy() {
        let receipt = NativeGroundHourlyRainReceipt {
            mass: mass(2.0).expect("finite mass"),
            // Deliberately not h_l(280 K): air/boundary temperature cannot
            // substitute for the source rain caloric receipt.
            enthalpy: energy(2.0 * LF).expect("finite energy"),
            temperature: temp(280.0).expect("valid temperature"),
            receiver_lineage: "direct.wb14.hourly_additional_supply_m".into(),
        };
        assert!(matches!(
            receipt.validate_for_duration(3600.0),
            Err(NativeGroundError::Invalid("hourly rain caloric receipt"))
        ));
    }

    #[test]
    fn hourly_rain_receipt_credits_the_supplied_native_caloric_basis() {
        let m = 2.0;
        let t = 280.0;
        let receipt = NativeGroundHourlyRainReceipt {
            mass: mass(m).expect("finite mass"),
            enthalpy: energy(m * (LF + CW * (t - TF))).expect("finite energy"),
            temperature: temp(t).expect("valid temperature"),
            receiver_lineage: "direct.wb14.hourly_additional_supply_m".into(),
        };
        assert!(receipt.validate_for_duration(3600.0).is_ok());
    }

    #[test]
    fn direct_hour_proposal_is_atomic_until_the_outer_transaction_commits() {
        let consumer = NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer");
        let request = NativeGroundRunRequest {
            interval: interval(),
            start_time_s: 0.0,
            duration_s: NATIVE_HOURLY_SUPPORT_S,
            forcing: forcing(TF, qsat(TF, 101_325.0, false).expect("humidity")),
            boundary: boundary(),
            trace: false,
        };
        let rain = hourly_rain(0.0, TF);
        let before = consumer.clone();
        let pending = consumer
            .propose_direct_hourly(
                &request,
                &rain,
                NativeGroundDirectSourceIdentity {
                    source_id: "test-source".into(),
                    tile_id: "test-tile".into(),
                    day_index: 0,
                },
            )
            .expect("proposal");
        assert_eq!(consumer, before, "proposal must not mutate the lane owner");
        let mut wrong = request.clone();
        wrong.interval.interval_id += 1;
        let wrong_pending = consumer
            .propose_direct_hourly(
                &wrong,
                &rain,
                NativeGroundDirectSourceIdentity {
                    source_id: "test-source".into(),
                    tile_id: "test-tile".into(),
                    day_index: 0,
                },
            )
            .expect("different pending proposal");
        let wrong_plan = wrong_pending
            .bind_thermal_reference_plan()
            .expect("different plan");
        assert!(matches!(
            pending.finish(wrong_plan),
            Err(NativeGroundError::Invalid(
                "pending hourly interval identity"
            ))
        ));
        assert_eq!(
            consumer, before,
            "wrong completion must not mutate the lane owner"
        );
        let pending = consumer
            .propose_direct_hourly(
                &request,
                &rain,
                NativeGroundDirectSourceIdentity {
                    source_id: "test-source".into(),
                    tile_id: "test-tile".into(),
                    day_index: 0,
                },
            )
            .expect("proposal");
        let plan = pending.bind_thermal_reference_plan().expect("plan");
        let (candidate, _) = pending.finish(plan).expect("empty transport completion");
        let committed_before = candidate.clone();
        assert!(matches!(
            candidate.propose_direct_hourly(
                &request,
                &rain,
                NativeGroundDirectSourceIdentity {
                    source_id: "test-source".into(),
                    tile_id: "test-tile".into(),
                    day_index: 0
                }
            ),
            Err(NativeGroundError::Invalid("noncontiguous interval support"))
        ));
        assert_eq!(
            candidate, committed_before,
            "rejected candidate must roll back"
        );
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "The origin conflict matrix keeps each valid proposal beside its rejection."
    )]
    fn bound_transport_plan_rejects_same_interval_conflicting_source_identity() {
        let request = NativeGroundRunRequest {
            interval: interval(),
            start_time_s: 0.0,
            duration_s: NATIVE_HOURLY_SUPPORT_S,
            forcing: forcing(TF, qsat(TF, 101_325.0, false).expect("humidity")),
            boundary: boundary(),
            trace: false,
        };
        let rain = hourly_rain(0.0, TF);
        let canonical = NativeGroundDirectSourceIdentity {
            source_id: "source-a".into(),
            tile_id: "tile-a".into(),
            day_index: 0,
        };
        for conflicting in [
            NativeGroundDirectSourceIdentity {
                source_id: "source-b".into(),
                tile_id: "tile-a".into(),
                day_index: 0,
            },
            NativeGroundDirectSourceIdentity {
                source_id: "source-a".into(),
                tile_id: "tile-b".into(),
                day_index: 0,
            },
            NativeGroundDirectSourceIdentity {
                source_id: "source-a".into(),
                tile_id: "tile-a".into(),
                day_index: 1,
            },
        ] {
            let consumer =
                NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer");
            let before = consumer.clone();
            let plan = consumer
                .propose_direct_hourly(&request, &rain, canonical.clone())
                .expect("A")
                .bind_thermal_reference_plan()
                .expect("plan A");
            let pending_b = consumer
                .propose_direct_hourly(&request, &rain, conflicting)
                .expect("B");
            assert!(matches!(
                pending_b.finish(plan),
                Err(NativeGroundError::Invalid(
                    "pending hourly interval identity"
                ))
            ));
            assert_eq!(consumer, before);
        }
        let consumer = NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer");
        let pending = consumer
            .propose_direct_hourly(&request, &rain, canonical.clone())
            .expect("proposal");
        let plan = pending.bind_thermal_reference_plan().expect("plan");
        let (_, completed) = pending.finish(plan).expect("matching completion");
        assert_eq!(completed.source, canonical);

        let mut provider_request = request.clone();
        provider_request.interval.provider_id = "other-provider".into();
        provider_request.boundary.provider_id = "other-provider".into();
        let mut area_request = request.clone();
        area_request.interval.area_id = "other-area".into();
        area_request.boundary.area_id = "other-area".into();
        let mut later_request = request.clone();
        later_request.start_time_s = 3600.0;
        for conflict in [provider_request, area_request, later_request] {
            let consumer =
                NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer");
            let before = consumer.clone();
            let plan = consumer
                .propose_direct_hourly(&request, &rain, canonical.clone())
                .expect("A")
                .bind_thermal_reference_plan()
                .expect("plan A");
            let pending_b = consumer
                .propose_direct_hourly(&conflict, &rain, canonical.clone())
                .expect("valid B");
            assert!(matches!(
                pending_b.finish(plan),
                Err(NativeGroundError::Invalid(
                    "pending hourly interval identity"
                ))
            ));
            assert_eq!(consumer, before);
        }
        let consumer_a = NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("A");
        let plan = consumer_a
            .propose_direct_hourly(&request, &rain, canonical.clone())
            .expect("A pending")
            .bind_thermal_reference_plan()
            .expect("A plan");
        let consumer_b = NativeGroundConsumer::new(parameters(), state(0.0, 1.0)).expect("B");
        let before_b = consumer_b.clone();
        let pending_b = consumer_b
            .propose_direct_hourly(&request, &rain, canonical)
            .expect("state-valid B");
        assert!(matches!(
            pending_b.finish(plan),
            Err(NativeGroundError::Invalid(
                "pending hourly interval identity"
            ))
        ));
        assert_eq!(consumer_b, before_b);

        let mut parameters_b = parameters();
        parameters_b.soil_suction_m[0] = 0.21;
        let consumer_a = NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("grid A");
        let consumer_b = NativeGroundConsumer::new(parameters_b, state(0.0, 0.0)).expect("grid B");
        let before_a = consumer_a.clone();
        let before_b = consumer_b.clone();
        let source = NativeGroundDirectSourceIdentity {
            source_id: "source-a".into(),
            tile_id: "tile-a".into(),
            day_index: 0,
        };
        let pending_a = consumer_a
            .propose_direct_hourly(&request, &rain, source.clone())
            .expect("parameter A proposal");
        let plan = pending_a
            .bind_thermal_reference_plan()
            .expect("parameter A plan");
        let pending_b = consumer_b
            .propose_direct_hourly(&request, &rain, source)
            .expect("parameter B proposal");
        assert_eq!(
            pending_a.state(),
            pending_b.state(),
            "dry equilibrium isolates parameter binding"
        );
        assert!(matches!(
            pending_b.finish(plan),
            Err(NativeGroundError::Invalid(
                "pending hourly interval identity"
            ))
        ));
        assert_eq!(consumer_a, before_a);
        assert_eq!(consumer_b, before_b);
    }

    #[test]
    fn hydraulic_origin_rejects_cross_proposal_day_hour_ambiguity_and_rain_swap() {
        let request = NativeGroundRunRequest {
            interval: interval(),
            start_time_s: 23.0 * NATIVE_HOURLY_SUPPORT_S,
            duration_s: NATIVE_HOURLY_SUPPORT_S,
            forcing: forcing(TF, qsat(TF, 101_325.0, false).expect("humidity")),
            boundary: boundary(),
            trace: false,
        };
        let rain = hourly_rain(0.0, TF);
        let source = NativeGroundDirectSourceIdentity {
            source_id: "same-source".into(),
            tile_id: "same-tile".into(),
            day_index: 7,
        };
        let consumer = NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer");
        let pending_a = consumer
            .propose_direct_hourly(&request, &rain, source.clone())
            .expect("A proposal");
        let (_, completed_a) = pending_a
            .into_hydraulic_planner(0.0, 24.0 * NATIVE_HOURLY_SUPPORT_S, 23, 0)
            .expect("packet A hour 23")
            .finish_thermal_reference()
            .expect("complete A");

        // Same request/source/tile/day-index and same post-thermal state, but
        // B assigns this support as hour zero of the following daily packet.
        let mut swapped_rain = rain.clone();
        swapped_rain.receiver_lineage = "different-qualified-rain-source".into();
        let pending_b = consumer
            .propose_direct_hourly(&request, &swapped_rain, source)
            .expect("rain B proposal");
        let (_, completed_b) = pending_b
            .into_hydraulic_planner(
                23.0 * NATIVE_HOURLY_SUPPORT_S,
                47.0 * NATIVE_HOURLY_SUPPORT_S,
                0,
                1,
            )
            .expect("packet B hour 0")
            .finish_thermal_reference()
            .expect("complete B");
        assert_eq!(completed_a.hour_index, 23);
        assert_eq!(completed_b.hour_index, 0);
        assert_ne!(
            completed_a.day_start_s.to_bits(),
            completed_b.day_start_s.to_bits()
        );
        assert_ne!(
            completed_a.rain.receiver_lineage,
            completed_b.rain.receiver_lineage
        );
        // The sealed carrier owns the planner and is non-cloneable: no API can
        // pair A's origin/edges with B's completion.
    }

    #[test]
    fn caloric_admission_rejects_nonfinite_expected_residual_scale_and_bound_at_both_sites() {
        let cases = [
            (1e304, 0.0, 320.0),     // expected overflow
            (2e302, -1e308, 320.0),  // residual overflow
            (1e302, 1.5e308, 320.0), // scale overflow with finite expected/residual
        ];
        for (mass_kg_m2, enthalpy_j_m2, temperature_k) in cases {
            assert!(matches!(
                validate_material_packet_calorics(mass_kg_m2, enthalpy_j_m2, temperature_k),
                Err(NativeGroundError::Invalid("material packet enthalpy"))
            ));
            assert!(matches!(
                validate_rain_receipt_calorics(mass_kg_m2, enthalpy_j_m2, temperature_k),
                Err(NativeGroundError::Invalid("hourly rain caloric receipt"))
            ));
            let receipt = NativeGroundHourlyRainReceipt {
                mass: mass(mass_kg_m2).expect("finite mass carrier"),
                enthalpy: energy(enthalpy_j_m2).expect("finite enthalpy carrier"),
                temperature: temp(temperature_k).expect("temperature"),
                receiver_lineage: "direct.wb14.hourly_additional_supply_m".into(),
            };
            assert!(matches!(
                receipt.validate_for_duration(NATIVE_HOURLY_SUPPORT_S),
                Err(NativeGroundError::Invalid("hourly rain caloric receipt"))
            ));
        }
    }

    #[test]
    fn caloric_admission_accepts_ordinary_and_large_finite_valid_receipts_at_both_sites() {
        let cases = [
            (2.0, 2.0 * (LF + CW * (280.0 - TF)), 280.0),
            (1e300, 1e300 * (LF + CW * (320.0 - TF)), 320.0),
        ];
        for (mass_kg_m2, enthalpy_j_m2, temperature_k) in cases {
            assert!(
                validate_material_packet_calorics(mass_kg_m2, enthalpy_j_m2, temperature_k).is_ok()
            );
            assert!(
                validate_rain_receipt_calorics(mass_kg_m2, enthalpy_j_m2, temperature_k).is_ok()
            );
        }
    }

    #[test]
    fn material_event_caloric_overflow_rolls_back_and_reuses_event_id() {
        let mut consumer =
            NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer");
        let identity = interval();
        consumer
            .consume(&NativeGroundRunRequest {
                interval: identity.clone(),
                start_time_s: 0.0,
                duration_s: 1.0,
                forcing: forcing(TF, qsat(TF, 101_325.0, false).expect("humidity")),
                boundary: boundary(),
                trace: false,
            })
            .expect("thermal interval");
        let mut event = NativeGroundMaterialEvent {
            event_id: 7,
            provider_id: identity.provider_id,
            area_id: identity.area_id,
            time_s: 1.0,
            transfers: vec![NativeGroundLiquidTransfer::ExternalIngress {
                donor_lineage: "rain-source".into(),
                receiver_layer: 0,
                mass: mass(1e304).expect("finite mass"),
                enthalpy: energy(0.0).expect("finite energy"),
                donor_temperature: temp(320.0).expect("temperature"),
                caloric_model: NativeGroundLiquidCaloricModel::V1,
            }],
        };
        let before = consumer.clone();
        assert!(matches!(
            consumer.consume_material_event(&event),
            Err(NativeGroundError::Invalid("material packet enthalpy"))
        ));
        assert_eq!(consumer, before);
        event.transfers[0] = NativeGroundLiquidTransfer::ExternalIngress {
            donor_lineage: "rain-source".into(),
            receiver_layer: 0,
            mass: mass(0.01).expect("finite mass"),
            enthalpy: energy(0.01 * LF).expect("finite energy"),
            donor_temperature: temp(TF).expect("temperature"),
            caloric_model: NativeGroundLiquidCaloricModel::V1,
        };
        consumer
            .consume_material_event(&event)
            .expect("same event id remains reusable after rejected transaction");
    }

    #[test]
    fn zero_mass_rain_rejects_nonzero_supplied_energy() {
        let receipt = NativeGroundHourlyRainReceipt {
            mass: mass(0.0).expect("zero mass"),
            enthalpy: energy(1.0e-12).expect("finite energy"),
            temperature: temp(TF).expect("freezing temperature"),
            receiver_lineage: "direct.wb14.hourly_additional_supply_m".into(),
        };
        assert!(matches!(
            receipt.validate_for_duration(NATIVE_HOURLY_SUPPORT_S),
            Err(NativeGroundError::Invalid("hourly rain caloric receipt"))
        ));
    }

    fn hourly_rain(mass_kg_m2: f64, temperature_k: f64) -> NativeGroundHourlyRainReceipt {
        NativeGroundHourlyRainReceipt {
            mass: mass(mass_kg_m2).expect("finite rain mass"),
            enthalpy: energy(mass_kg_m2 * (LF + CW * (temperature_k - TF)))
                .expect("finite rain enthalpy"),
            temperature: temp(temperature_k).expect("rain temperature"),
            receiver_lineage: "direct.wb14.hourly_additional_supply_m".into(),
        }
    }

    fn litter_at_capacity(liquid: f64, ice: f64, enthalpy: f64) -> NativeGroundLitter {
        let p = parameters();
        let (temperature, liquid, ice) =
            litter_inverse(enthalpy, liquid, ice, &p).expect("capacity caloric state");
        NativeGroundLitter {
            total_water: mass(liquid + ice).expect("total mass"),
            capacity_state: NativeGroundCapacityState::CapacityActive,
            liquid: mass(liquid).expect("liquid"),
            ice: mass(ice).expect("ice"),
            enthalpy: energy(enthalpy).expect("enthalpy"),
            temperature: temp(temperature).expect("temperature"),
        }
    }

    fn cold_free_litter(mass_kg_m2: f64, p: &NativeGroundParameters) -> NativeGroundLitter {
        let enthalpy_j_m2 = -0.1 * LF * mass_kg_m2;
        let (temperature, liquid, ice) =
            litter_inverse(enthalpy_j_m2, mass_kg_m2, 0.0, p).expect("cold free litter");
        NativeGroundLitter {
            total_water: mass(mass_kg_m2).expect("total mass"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(liquid).expect("liquid"),
            ice: mass(ice).expect("ice"),
            enthalpy: energy(enthalpy_j_m2).expect("enthalpy"),
            temperature: temp(temperature).expect("temperature"),
        }
    }

    #[test]
    fn checkpoint_round_trip_retains_canonical_litter_mass_tag_and_lineage() {
        let mut initial = state(0.0, 0.0);
        initial.litter.total_water = mass(0.1).expect("canonical mass");
        initial.litter.capacity_state = NativeGroundCapacityState::Free;
        initial.litter.liquid = mass(0.1).expect("cache liquid");
        initial.litter.enthalpy = energy(LF * 0.1).expect("cache enthalpy");
        let consumer = NativeGroundConsumer::new(parameters(), initial).expect("consumer");
        let checkpoint = consumer.serialize_checkpoint().expect("checkpoint");
        let restored = NativeGroundConsumer::restore_checkpoint(parameters(), &checkpoint)
            .expect("restored checkpoint");
        assert_eq!(restored.state().litter.total_water.as_kg_m2(), 0.1);
        assert_eq!(
            restored.state().litter.capacity_state,
            NativeGroundCapacityState::Free
        );
    }

    #[test]
    fn checkpoint_legacy_versions_reject_flat_material_custody() {
        let pristine = NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer");
        let (mut cold, cover, _) = exhaustion_fixture(0.1);
        cold.generic_cold_cover = Some(cover);
        for (version, consumer) in [(1, pristine), (2, cold)] {
            let original = consumer.serialize_checkpoint().expect("legacy checkpoint");
            NativeGroundConsumer::restore_checkpoint(parameters(), &original)
                .expect("valid legacy control");
            for ids in [serde_json::json!([]), serde_json::json!(["foreign-flat"])] {
                let mut altered: serde_json::Value =
                    serde_json::from_slice(&original).expect("JSON");
                assert_eq!(altered["version"], version);
                altered["flat_dry_residue_custody_ids"] = ids;
                let bytes = serde_json::to_vec(&altered).expect("mutated JSON");
                assert_eq!(
                    NativeGroundConsumer::restore_checkpoint(parameters(), &bytes),
                    Err(NativeGroundError::Invalid(
                        "native-ground checkpoint dry residue version"
                    ))
                );
                assert_eq!(
                    consumer.serialize_checkpoint().expect("unchanged owner"),
                    original
                );
            }
        }
    }

    #[test]
    fn checkpoint_rejects_tampered_capacity_tag_without_mutation() {
        let consumer = NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer");
        let mut checkpoint: serde_json::Value =
            serde_json::from_slice(&consumer.serialize_checkpoint().expect("checkpoint"))
                .expect("json");
        checkpoint["state"]["litter"]["capacity_state"] = serde_json::json!("capacity_active");
        let bytes = serde_json::to_vec(&checkpoint).expect("json bytes");
        assert!(matches!(
            NativeGroundConsumer::restore_checkpoint(parameters(), &bytes),
            Err(NativeGroundError::Invalid(_))
        ));
        assert_eq!(
            consumer.state().litter.capacity_state,
            NativeGroundCapacityState::Free
        );
    }

    #[test]
    fn checkpoint_rejects_invalid_canonical_mass_and_cache_without_mutation() {
        let consumer = NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer");
        let checkpoint = consumer.serialize_checkpoint().expect("checkpoint");
        for (field, value, expected_code) in [
            ("total_water", 3.0, "NG-E-001"),
            ("liquid", 0.1, "NG-E-004"),
        ] {
            let mut tampered: serde_json::Value =
                serde_json::from_slice(&checkpoint).expect("json");
            tampered["state"]["litter"][field] = serde_json::json!(value);
            let bytes = serde_json::to_vec(&tampered).expect("json bytes");
            let error = NativeGroundConsumer::restore_checkpoint(parameters(), &bytes)
                .expect_err("tampered checkpoint must fail");
            assert_eq!(error.code(), expected_code);
        }
        assert_eq!(consumer.state().litter.total_water.as_kg_m2(), 0.0);
    }

    #[test]
    fn checkpoint_malformed_temperature_is_invalid_not_numerical() {
        let consumer = NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer");
        let mut checkpoint: serde_json::Value =
            serde_json::from_slice(&consumer.serialize_checkpoint().expect("checkpoint"))
                .expect("json");
        checkpoint["state"]["litter"]["temperature"] = serde_json::json!(321.0);
        let bytes = serde_json::to_vec(&checkpoint).expect("json bytes");
        assert!(matches!(
            NativeGroundConsumer::restore_checkpoint(parameters(), &bytes),
            Err(NativeGroundError::Invalid(
                "native-ground checkpoint temperature"
            ))
        ));
    }

    #[test]
    fn checkpoint_rejects_partial_binding_and_orphan_replay_history() {
        let consumer = NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer");
        let pristine: serde_json::Value =
            serde_json::from_slice(&consumer.serialize_checkpoint().expect("checkpoint"))
                .expect("json");
        let mut binding_only = pristine.clone();
        binding_only["binding"] = serde_json::json!({"provider_id": "p", "area_id": "a"});
        let mut orphan_history = pristine;
        orphan_history["consumed_interval_ids"] = serde_json::json!([0]);
        for invalid in [binding_only, orphan_history] {
            let error = NativeGroundConsumer::restore_checkpoint(
                parameters(),
                &serde_json::to_vec(&invalid).expect("bytes"),
            )
            .expect_err("unreachable checkpoint tuple");
            assert_eq!(error.code(), "NG-E-001");
        }
    }

    #[test]
    fn checkpoint_retains_zero_material_event_id_and_rejects_replay() {
        let mut consumer =
            NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer");
        let identity = interval();
        consumer
            .consume(&NativeGroundRunRequest {
                interval: identity.clone(),
                start_time_s: 0.0,
                duration_s: 1.0,
                forcing: forcing(TF, qsat(TF, 101_325.0, false).expect("q")),
                boundary: boundary(),
                trace: false,
            })
            .expect("thermal interval");
        let event = NativeGroundMaterialEvent {
            event_id: 0,
            provider_id: identity.provider_id,
            area_id: identity.area_id,
            time_s: 1.0,
            transfers: vec![NativeGroundLiquidTransfer::ExternalIngress {
                donor_lineage: "rain-source".into(),
                receiver_layer: 0,
                mass: mass(0.01).expect("mass"),
                enthalpy: energy(0.01 * LF).expect("energy"),
                donor_temperature: temp(TF).expect("temperature"),
                caloric_model: NativeGroundLiquidCaloricModel::V1,
            }],
        };
        consumer
            .consume_material_event(&event)
            .expect("opaque zero event id");
        let bytes = consumer.serialize_checkpoint().expect("checkpoint");
        let mut restored =
            NativeGroundConsumer::restore_checkpoint(parameters(), &bytes).expect("restore");
        assert_eq!(restored.state(), consumer.state());
        let before = restored.state().clone();
        assert!(matches!(
            restored.consume_material_event(&event),
            Err(NativeGroundError::Invalid("material event lineage"))
        ));
        assert_eq!(restored.state(), &before);
    }

    #[test]
    fn checkpoint_restores_cursor_replay_and_parameter_identity() {
        let mut consumer =
            NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer");
        let request = NativeGroundRunRequest {
            interval: interval(),
            start_time_s: 0.0,
            duration_s: 1.0,
            forcing: forcing(TF, qsat(TF, 101_325.0, false).expect("humidity")),
            boundary: boundary(),
            trace: false,
        };
        consumer.consume(&request).expect("first interval");
        let checkpoint = consumer.serialize_checkpoint().expect("checkpoint");
        let mut restored = NativeGroundConsumer::restore_checkpoint(parameters(), &checkpoint)
            .expect("restored checkpoint");
        let mut replay = request.clone();
        replay.start_time_s = 1.0;
        assert!(matches!(
            restored.consume(&replay),
            Err(NativeGroundError::Invalid("replayed interval lineage"))
        ));
        let mut mismatched = parameters();
        mismatched.litter_depth_m *= 2.0;
        assert!(matches!(
            NativeGroundConsumer::restore_checkpoint(mismatched, &checkpoint),
            Err(NativeGroundError::Invalid(
                "native-ground checkpoint parameters"
            ))
        ));
        let mut next = request;
        next.interval.interval_id = 2;
        next.start_time_s = 1.0;
        restored
            .consume(&next)
            .expect("contiguous restart interval");
    }

    #[test]
    fn capacity_all_ice_at_freezing_drains_warm_incoming_rain_without_ice_export() {
        let p = parameters();
        let capacity = 1000.0 * 0.12 * p.litter_depth_m;
        let mut column = state(0.0, 0.0);
        column.litter = litter_at_capacity(0.0, capacity, 0.0);
        let rain = hourly_rain(3.6, TF);
        let (post, receipt) = elementary(
            &column,
            &p,
            &boundary(),
            &forcing(TF, qsat(TF, 101_325.0, true).expect("qsat")),
            Some(&rain),
            1.0,
        )
        .expect("warm rain is financed by concurrent drain");
        assert!((post.litter.ice.as_kg_m2() - capacity).abs() < 1e-12);
        assert!(post.litter.liquid.as_kg_m2().abs() < 1e-12);
        assert!(receipt.ledger.drain_mass_out > 0.0);
        closure(&column, &post, &p, &receipt).expect("separate rain and drain closure");
    }

    #[test]
    fn capacity_freezing_limit_retains_small_supplied_rain_enthalpy_excess() {
        let p = parameters();
        let capacity = 1000.0 * 0.12 * p.litter_depth_m;
        let mut column = state(0.0, 0.0);
        column.litter = litter_at_capacity(0.0, capacity, 0.0);
        let rain = hourly_rain(3.6, TF + 1.0e-6);
        let (post, receipt) = elementary(
            &column,
            &p,
            &boundary(),
            &forcing(TF, qsat(TF, 101_325.0, true).expect("qsat")),
            Some(&rain),
            1.0,
        )
        .expect("positive supplied caloric excess admits the freezing limit");
        assert!(post.litter.enthalpy.as_j_m2() > 0.0);
        assert!(receipt.ledger.drain_mass_out > 0.0);
        closure(&column, &post, &p, &receipt).expect("supplied enthalpy closure");
    }

    #[test]
    fn capacity_freezing_limit_uses_valid_receipt_enthalpy_not_receipt_temperature() {
        let p = parameters();
        let capacity = 1000.0 * 0.12 * p.litter_depth_m;
        let mut column = state(0.0, 0.0);
        column.litter = litter_at_capacity(0.0, capacity, 0.0);
        let mut rain = hourly_rain(3.6, TF);
        rain.enthalpy = energy(rain.enthalpy.as_j_m2() + 1.0e-3).expect("perturbed rain enthalpy");
        rain.validate_for_duration(NATIVE_HOURLY_SUPPORT_S)
            .expect("receipt remains inside its canonical caloric validation bound");
        let (post, receipt) = elementary(
            &column,
            &p,
            &boundary(),
            &forcing(TF, qsat(TF, 101_325.0, true).expect("qsat")),
            Some(&rain),
            1.0,
        )
        .expect("authoritative supplied excess admits the freezing limit");
        assert!(post.litter.enthalpy.as_j_m2() > 0.0);
        closure(&column, &post, &p, &receipt).expect("authoritative receipt closure");
    }

    #[test]
    fn capacity_mixed_phase_with_positive_enthalpy_admits_continuous_drain() {
        let p = parameters();
        let capacity = 1000.0 * 0.12 * p.litter_depth_m;
        let mut column = state(0.0, 0.0);
        column.litter = litter_at_capacity(0.5 * capacity, 0.5 * capacity, 0.25 * LF * capacity);
        let rain = hourly_rain(3.6, TF + 2.0);
        let (post, receipt) = elementary(
            &column,
            &p,
            &boundary(),
            &forcing(TF, qsat(TF, 101_325.0, false).expect("qsat")),
            Some(&rain),
            1.0,
        )
        .expect("positive-enthalpy capacity state drains");
        assert!(
            (post.litter.liquid.as_kg_m2() + post.litter.ice.as_kg_m2() - capacity).abs() < 1e-12
        );
        assert!(receipt.ledger.drain_mass_out > 0.0);
        closure(&column, &post, &p, &receipt).expect("mixed-phase drain closure");
    }

    #[test]
    fn capacity_drain_debits_evolving_prestage_temperature_not_endpoint_temperature() {
        let p = parameters();
        let capacity = 1000.0 * 0.12 * p.litter_depth_m;
        let initial_temperature = TF + 4.0;
        let dry_heat_capacity =
            p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
        let initial_enthalpy = dry_heat_capacity * (initial_temperature - TF)
            + capacity * (LF + CW * (initial_temperature - TF));
        let mut column = state(0.0, 0.0);
        column.litter = litter_at_capacity(capacity, 0.0, initial_enthalpy);
        let rain = hourly_rain(36.0, TF + 20.0);
        let h = 10.0;
        let (post, receipt) = elementary(
            &column,
            &p,
            &boundary(),
            &forcing(
                initial_temperature,
                qsat(initial_temperature, 101_325.0, false).expect("qsat"),
            ),
            Some(&rain),
            h,
        )
        .expect("active capacity stage");
        let drain = h * rain.mass.as_kg_m2() / NATIVE_HOURLY_SUPPORT_S;
        let expected = drain * (LF + CW * (initial_temperature - TF));
        assert!((receipt.ledger.drain_energy_out - expected).abs() < 1e-6);
        let endpoint_shortcut = drain * (LF + CW * (post.litter.temperature.as_kelvin() - TF));
        assert!((receipt.ledger.drain_energy_out - endpoint_shortcut).abs() > 1e-3);
    }

    #[test]
    fn capacity_cold_solid_overflow_is_atomic_in_private_hourly_core() {
        let p = parameters();
        let capacity = 1000.0 * 0.12 * p.litter_depth_m;
        let mut column = state(0.0, 0.0);
        column.litter = litter_at_capacity(0.0, capacity, -0.1 * LF * capacity);
        let before = column.clone();
        let result = advance_native_ground_with_profile_and_rain(
            &mut column,
            &p,
            &boundary(),
            &forcing(TF, qsat(TF, 101_325.0, true).expect("qsat")),
            &interval(),
            NATIVE_HOURLY_SUPPORT_S,
            NativeGroundNumericalProfile::practical(),
            Some(&hourly_rain(3.6, TF + 3.0)),
            None,
        );
        assert!(matches!(
            result,
            Err(NativeGroundError::Unsupported("solid overflow"))
        ));
        assert_eq!(column, before);
    }

    #[test]
    #[allow(clippy::too_many_lines)] // Both real half placements share one audited atomicity witness.
    fn cold_capacity_root_then_real_solid_overflow_keeps_prefix_chronology_and_public_rollback() {
        let p = parameters();
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        let rain = hourly_rain(3.6, TF);
        let f = forcing(260.0, qsat(260.0, 101_325.0, true).expect("cold q"));
        // These gaps place the actual stage-rate roots in the first and second
        // 200 s fine halves.  Do not inject a guard: the active cold capacity
        // tail itself is the canonical unsupported solid-overflow path.
        for (gap, second_half) in [(0.1, false), (0.3, true)] {
            let mut initial = state(0.0, 0.0);
            initial.litter = cold_free_litter(cap - gap, &p);
            let rates = stage_rates(&initial, &p, &boundary(), &f, Some(&rain))
                .expect("actual pre-root rates");
            assert!(rates.a > 0.0);
            let root_s = gap / rates.a;
            assert_eq!(root_s >= 200.0, second_half, "actual root={root_s}");
            assert!(root_s < 400.0, "root remains inside fine support");

            let traced =
                fine_probe_with_trace(&initial, &p, &boundary(), &f, Some(&rain), 400.0, true)
                    .expect("traced real tail probe");
            let plain =
                fine_probe_with_trace(&initial, &p, &boundary(), &f, Some(&rain), 400.0, false)
                    .expect("untraced real tail probe");
            let (traced_prefix_s, traced_events, traced_pieces) = match traced {
                FineOutcome::GuardFailure {
                    error,
                    valid_prefix_s,
                    prefix_events,
                    prefix_pieces,
                } => {
                    assert_eq!(error, NativeGroundError::Unsupported("solid overflow"));
                    (valid_prefix_s, prefix_events, prefix_pieces)
                }
                _ => panic!("real cold tail must fail after its capacity root"),
            };
            let (plain_prefix_s, plain_events) = match plain {
                FineOutcome::GuardFailure {
                    error,
                    valid_prefix_s,
                    prefix_events,
                    prefix_pieces,
                } => {
                    assert_eq!(error, NativeGroundError::Unsupported("solid overflow"));
                    assert!(prefix_pieces.is_empty(), "trace-off retains no full pieces");
                    (valid_prefix_s, prefix_events)
                }
                _ => panic!("untraced cold tail must retain the same guard"),
            };
            let root_piece = traced_pieces
                .iter()
                .find(|piece| {
                    piece
                        .event_keys
                        .contains(&NativeGroundEventKey::LitterCapacity)
                })
                .expect("retained root piece");
            let actual_rates = stage_rates(&root_piece.pre, &p, &boundary(), &f, Some(&rain))
                .expect("actual root-stage rates");
            let actual_root_s = root_piece.start_time_s
                + (cap - root_piece.pre.litter.total_water.as_kg_m2()) / actual_rates.a;
            assert!((traced_prefix_s - actual_root_s).abs() <= 1e-6);
            assert!(
                (root_piece.event_time_s.expect("root timestamp") - actual_root_s).abs() <= 1e-6
            );
            assert_eq!(plain_prefix_s, traced_prefix_s);
            assert_eq!(plain_events, traced_events);
            assert_eq!(
                traced_events
                    .iter()
                    .filter(|key| **key == NativeGroundEventKey::LitterCapacity)
                    .count(),
                1,
                "one physical root occurrence is retained exactly once"
            );
            assert_eq!(
                traced_pieces
                    .iter()
                    .filter(|piece| piece
                        .event_keys
                        .contains(&NativeGroundEventKey::LitterCapacity))
                    .count(),
                1
            );
            let mut public = initial.clone();
            let before = public.clone();
            let mut external_trace = Vec::new();
            let failed = advance_native_ground_with_profile_and_rain(
                &mut public,
                &p,
                &boundary(),
                &f,
                &interval(),
                NATIVE_HOURLY_SUPPORT_S,
                NativeGroundNumericalProfile::practical(),
                Some(&rain),
                Some(&mut external_trace),
            );
            assert!(
                matches!(
                    failed,
                    Err(NativeGroundError::Unsupported("solid overflow"))
                ),
                "public result={failed:?}"
            );
            assert_eq!(public, before, "whole failed request is atomic");
            assert!(
                external_trace.is_empty(),
                "failed internal prefix is never public trace"
            );
        }
    }

    #[test]
    fn coarse_only_solid_overflow_retries_without_committing_scratch() {
        let p = parameters();
        let mut control = state(0.0, 0.0);
        let f = forcing(TF, qsat(TF, 101_325.0, false).expect("q"));
        let rain = hourly_rain(0.36, TF);
        let control_r = advance_native_ground_with_profile_and_rain(
            &mut control,
            &p,
            &boundary(),
            &f,
            &interval(),
            3600.0,
            NativeGroundNumericalProfile::practical(),
            Some(&rain),
            None,
        )
        .expect("control");
        let _guard = CoarseSolidOverflowGuard::arm();
        let mut injected = state(0.0, 0.0);
        let injected_r = advance_native_ground_with_profile_and_rain(
            &mut injected,
            &p,
            &boundary(),
            &f,
            &interval(),
            3600.0,
            NativeGroundNumericalProfile::practical(),
            Some(&rain),
            None,
        )
        .expect("retry");
        assert!(TEST_COARSE_SOLID_OVERFLOW.with(|flag| !flag.get()));
        closure(&state(0.0, 0.0), &injected, &p, &injected_r).expect("closure");
        assert!(
            (control.litter.enthalpy.as_j_m2() - injected.litter.enthalpy.as_j_m2()).abs()
                <= NativeGroundNumericalProfile::practical().energy_abs
        );
        assert!(
            (control.litter.total_water.as_kg_m2() - injected.litter.total_water.as_kg_m2()).abs()
                <= NativeGroundNumericalProfile::practical().mass_abs
        );
        assert!(
            (control_r.ledger.rain_mass_in - injected_r.ledger.rain_mass_in).abs()
                <= NativeGroundNumericalProfile::practical().mass_abs
        );
        assert!(
            (control_r.ledger.drain_mass_out - injected_r.ledger.drain_mass_out).abs()
                <= NativeGroundNumericalProfile::practical().mass_abs
        );
        assert!(control_r.accepted_steps > 0 && injected_r.accepted_steps > 0);
    }

    fn log_capacity_phase_witness(
        first_false: usize,
        piece: &NativeGroundStepTrace,
        parameters: &NativeGroundParameters,
    ) {
        let phase = |state: &NativeGroundState| {
            state
                .soil
                .iter()
                .enumerate()
                .map(|(index, layer)| {
                    (
                        layer.temperature.as_kelvin(),
                        layer.temperature.as_kelvin().to_bits(),
                        soil_phase(
                            layer.temperature.as_kelvin(),
                            layer.total_water.as_kg_m2(),
                            parameters,
                            index,
                        )
                        .expect("accepted soil phase")
                        .1,
                    )
                })
                .collect::<Vec<_>>()
        };
        eprintln!(
            "phase-witness capacity first_false index={first_false} start_s={:.17e} dt_s={:.17e} litter_pre=(T={:.17e},Tbits={:016x},ice={:.17e},icebits={:016x}) litter_post=(T={:.17e},Tbits={:016x},ice={:.17e},icebits={:016x}) soil_pre={:?} soil_post={:?}",
            piece.start_time_s,
            piece.dt_s,
            piece.pre.litter.temperature.as_kelvin(),
            piece.pre.litter.temperature.as_kelvin().to_bits(),
            piece.pre.litter.ice.as_kg_m2(),
            piece.pre.litter.ice.as_kg_m2().to_bits(),
            piece.post.litter.temperature.as_kelvin(),
            piece.post.litter.temperature.as_kelvin().to_bits(),
            piece.post.litter.ice.as_kg_m2(),
            piece.post.litter.ice.as_kg_m2().to_bits(),
            phase(&piece.pre),
            phase(&piece.post),
        );
    }

    fn assert_capacity_phase_witness(
        piece: &NativeGroundStepTrace,
        parameters: &NativeGroundParameters,
    ) {
        let independently_warm = |state: &NativeGroundState| {
            state.litter.ice.as_kg_m2() == 0.0
                && state.litter.temperature.as_kelvin() >= TF
                && state.soil.iter().enumerate().all(|(index, layer)| {
                    let (_, ice, _) = soil_phase(
                        layer.temperature.as_kelvin(),
                        layer.total_water.as_kg_m2(),
                        parameters,
                        index,
                    )
                    .expect("accepted soil phase");
                    ice == 0.0 && layer.temperature.as_kelvin() >= TF
                })
        };
        let independently_warm_piece =
            independently_warm(&piece.pre) && independently_warm(&piece.post);
        assert_eq!(
            piece.receipt.warm_zero_ice_witness,
            independently_warm_piece
        );
        assert!(
            !independently_warm_piece,
            "first false accepted piece must have exact start/end phase evidence"
        );
        assert!(
            piece.pre.litter.ice.as_kg_m2() > 0.0
                || piece.post.litter.ice.as_kg_m2() > 0.0
                || piece.pre.litter.temperature.as_kelvin() < TF
                || piece.post.litter.temperature.as_kelvin() < TF
                || piece.pre.soil.iter().enumerate().any(|(index, layer)| {
                    let (_, ice, _) = soil_phase(
                        layer.temperature.as_kelvin(),
                        layer.total_water.as_kg_m2(),
                        parameters,
                        index,
                    )
                    .expect("accepted soil phase");
                    ice > 0.0 || layer.temperature.as_kelvin() < TF
                })
                || piece.post.soil.iter().enumerate().any(|(index, layer)| {
                    let (_, ice, _) = soil_phase(
                        layer.temperature.as_kelvin(),
                        layer.total_water.as_kg_m2(),
                        parameters,
                        index,
                    )
                    .expect("accepted soil phase");
                    ice > 0.0 || layer.temperature.as_kelvin() < TF
                }),
            "false witness must not arise from aggregation without phase evidence"
        );
    }

    #[test]
    fn capacity_event_enters_active_state_and_drains_remaining_hour() {
        // SC-NATIVEGROUND-001 v10 required an accepted-fine-path witness. The
        // deliberately below-capacity start must be split at the physical hit,
        // rather than rejected as an overfull endpoint Euler proposal.
        let mut p = parameters();
        p.litter_depth_m = 0.01;
        let mut column = state(0.0, 0.0);
        column.litter = NativeGroundLitter {
            total_water: mass(0.973).expect("initial mass"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(0.973).expect("initial liquid"),
            ice: mass(0.0).expect("initial ice"),
            enthalpy: energy(LF * 0.973).expect("initial enthalpy"),
            temperature: temp(TF).expect("initial temperature"),
        };
        let mut untraced_column = column.clone();
        let rain = hourly_rain(1.332, TF);
        let q = qsat(TF, 101_325.0, false).expect("saturated liquid q");
        let mut trace = Vec::new();
        let receipt = advance_native_ground_with_profile_and_rain(
            &mut column,
            &p,
            &boundary(),
            &forcing(TF, q),
            &interval(),
            NATIVE_HOURLY_SUPPORT_S,
            NativeGroundNumericalProfile::practical(),
            Some(&rain),
            Some(&mut trace),
        )
        .expect("event-resolved capacity stage");
        assert_eq!(
            column.litter.capacity_state,
            NativeGroundCapacityState::CapacityActive
        );
        assert_eq!(column.litter.total_water.as_kg_m2(), 1.2);
        assert!((receipt.ledger.rain_mass_in - 1.332).abs() < 1e-12);
        assert!((receipt.ledger.drain_mass_out - 1.105).abs() < 1e-9);
        assert!((receipt.ledger.drain_energy_out - LF * 1.105).abs() < 1e-3);
        assert!((column.litter.enthalpy.as_j_m2() - LF * 1.2).abs() < 1e-3);
        let first_false = trace
            .iter()
            .position(|piece| !piece.receipt.warm_zero_ice_witness)
            .expect("accepted capacity run retains a cold/icy fine piece");
        assert!(
            trace[..first_false]
                .iter()
                .all(|piece| piece.receipt.warm_zero_ice_witness),
            "this is the first accepted false witness"
        );
        let piece = &trace[first_false];
        log_capacity_phase_witness(first_false, piece, &p);
        assert_capacity_phase_witness(piece, &p);
        assert!(!receipt.warm_zero_ice_witness);
        assert_eq!(
            receipt.warm_zero_ice_witness,
            trace
                .iter()
                .all(|piece| piece.receipt.warm_zero_ice_witness),
            "public witness is the conjunction of accepted pieces only"
        );
        let capacity_piece = trace
            .iter()
            .find(|piece| {
                piece
                    .event_keys
                    .contains(&NativeGroundEventKey::LitterCapacity)
            })
            .expect("accepted capacity root journal");
        assert!(capacity_piece.event_time_s.is_some());
        assert!(capacity_piece.dt_s > 0.0);
        closure(
            &capacity_piece.pre,
            &capacity_piece.post,
            &p,
            &capacity_piece.receipt,
        )
        .expect("piece closure");
        let untraced_receipt = advance_native_ground_with_profile_and_rain(
            &mut untraced_column,
            &p,
            &boundary(),
            &forcing(TF, q),
            &interval(),
            NATIVE_HOURLY_SUPPORT_S,
            NativeGroundNumericalProfile::practical(),
            Some(&rain),
            None,
        )
        .expect("untraced capacity stage");
        assert!(!untraced_receipt.warm_zero_ice_witness);
        assert_eq!(untraced_column, column);
        assert_eq!(untraced_receipt, receipt);
    }

    #[test]
    fn rounded_outside_capacity_contact_is_keyless_and_retained_without_trace() {
        let p = parameters();
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        let initial_mass = next_down_nonnegative(next_down_nonnegative(next_down_nonnegative(cap)));
        let mut column = state(0.0, 0.0);
        column.litter = litter_at_capacity(initial_mass, 0.0, LF * initial_mass);
        column.litter.capacity_state = NativeGroundCapacityState::Free;
        let gap = cap - initial_mass;
        let rate = gap * 0.99 / 900.0;
        let rain = hourly_rain(rate * NATIVE_HOURLY_SUPPORT_S, TF);
        let result = event_resolved_elementary(
            &column,
            &p,
            &boundary(),
            &forcing(TF, qsat(TF, 101_325.0, false).expect("saturated q")),
            Some(&rain),
            900.0,
        )
        .expect("rounded outside-root contact");
        assert_eq!(result.state.litter.total_water.as_kg_m2(), cap);
        assert_eq!(
            result.state.litter.capacity_state,
            NativeGroundCapacityState::CapacityActive
        );
        let piece = result.pieces.last().expect("contact piece");
        assert!(piece.event_keys.is_empty());
        let contact = piece.capacity_contact.as_ref().expect("keyless contact");
        assert!(contact.bracket_lower_s > 900.0);
        assert_eq!(contact.time_s, 900.0);
        // The adaptive public path may subdivide this contact and therefore
        // avoid the exact represented endpoint; the private event map above
        // is the deterministic trace-off receipt witness for this numerical
        // (non-physical) contact.
    }

    #[test]
    fn capacity_root_membership_matrix_pins_only_certified_endpoint() {
        let mut p = parameters();
        p.litter_depth_m = 0.01;
        let cap = 1.2;
        let rain = hourly_rain(1.332, TF);
        let f = forcing(TF, qsat(TF, 101_325.0, false).expect("saturated q"));
        let mut initial = state(0.0, 0.0);
        initial.litter = NativeGroundLitter {
            total_water: mass(1.19).expect("mass"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(1.19).expect("liquid"),
            ice: mass(0.0).expect("ice"),
            enthalpy: energy(LF * 1.19).expect("enthalpy"),
            temperature: temp(TF).expect("temperature"),
        };
        let rates = stage_rates(&initial, &p, &boundary(), &f, Some(&rain)).expect("rates");
        let root = (cap - 1.19) / rates.a;
        let lower = next_down_nonnegative(next_down_nonnegative(cap - 1.19) / rates.a);
        let upper = next_up_nonnegative(next_up_nonnegative(cap - 1.19) / rates.a);
        for (support, membership) in [
            (next_down_nonnegative(lower), false),
            (root, true),
            (upper, true),
        ] {
            let result =
                event_resolved_elementary(&initial, &p, &boundary(), &f, Some(&rain), support)
                    .expect("classified support");
            let events = result
                .pieces
                .iter()
                .flat_map(|piece| piece.event_keys.iter())
                .filter(|key| **key == NativeGroundEventKey::LitterCapacity)
                .count();
            assert_eq!(events == 1, membership, "support={support}");
            if membership {
                assert_eq!(result.state.litter.total_water.as_kg_m2(), cap);
                assert_eq!(
                    result.state.litter.capacity_state,
                    NativeGroundCapacityState::CapacityActive
                );
            } else {
                assert!(result.pieces.iter().all(|piece| {
                    !piece
                        .event_keys
                        .contains(&NativeGroundEventKey::LitterCapacity)
                }));
            }
        }
    }

    #[test]
    fn fine_capacity_entries_preserve_each_half_actual_timestamps_and_closure() {
        let mut p = parameters();
        p.litter_depth_m = 0.01;
        let cap = 1.2;
        let a = 0.00037;
        let rain = hourly_rain(a * NATIVE_HOURLY_SUPPORT_S, TF);
        let f = forcing(TF, qsat(TF, 101_325.0, false).expect("saturated q"));
        // Each root belongs to one of the two chronological 200 s fine maps.
        // The former 900 s proposal made a 450 s fine half exceed its fresh
        // CFL; this required vector deliberately stays below that bound.
        for (root_s, half_start_s) in [(100.0, 0.0), (300.0, 200.0)] {
            let m = cap - a * root_s;
            let mut initial = state(0.0, 0.0);
            initial.litter = NativeGroundLitter {
                total_water: mass(m).expect("mass"),
                capacity_state: NativeGroundCapacityState::Free,
                liquid: mass(m).expect("liquid"),
                ice: mass(0.0).expect("ice"),
                enthalpy: energy(LF * m).expect("enthalpy"),
                temperature: temp(TF).expect("temperature"),
            };
            let FineOutcome::Complete(result) =
                fine_probe(&initial, &p, &boundary(), &f, Some(&rain), 400.0).expect("fine probe")
            else {
                panic!("capacity root fine outcome");
            };
            assert!(
                !result
                    .events
                    .contains(&NativeGroundEventKey::LitterCapacity),
                "the internal root owns its occurrence; aggregate endpoint may not recreate it"
            );
            let (half, map_start_s) = if root_s < 200.0 {
                (&result.half, 0.0)
            } else {
                (&result.end, 200.0)
            };
            assert_eq!(map_start_s, half_start_s);
            let piece = half
                .pieces
                .iter()
                .find(|piece| {
                    piece
                        .event_keys
                        .contains(&NativeGroundEventKey::LitterCapacity)
                })
                .expect("capacity event piece");
            let observed = map_start_s + piece.event_time_s.expect("capacity event time");
            assert!((observed - root_s).abs() <= 1e-6);
            for piece in result.half.pieces.iter().chain(result.end.pieces.iter()) {
                assert!(piece.dt_s > 0.0);
                closure(&piece.pre, &piece.post, &p, &piece.receipt).expect("per-piece closure");
            }
        }
    }

    #[test]
    fn localizer_terminal_accepts_compact_capacity_root_without_synthetic_event() {
        let mut p = parameters();
        p.litter_depth_m = 0.01;
        let a = 0.00037;
        let mut initial = state(0.0, 0.0);
        initial.litter = NativeGroundLitter {
            total_water: mass(1.2 - a * 100.0).expect("mass"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(1.2 - a * 100.0).expect("liquid"),
            ice: mass(0.0).expect("ice"),
            enthalpy: energy(LF * (1.2 - a * 100.0)).expect("enthalpy"),
            temperature: temp(TF).expect("temperature"),
        };
        let rain = hourly_rain(a * NATIVE_HOURLY_SUPPORT_S, TF);
        let f = forcing(TF, qsat(TF, 101_325.0, false).expect("q"));
        let Localized::Complete(_, value) =
            localize_boundary_with_trace(&initial, &p, &boundary(), &f, Some(&rain), 400.0, false)
                .expect("compact terminal localization")
        else {
            panic!("capacity localization")
        };
        assert!(value.events.is_empty());
        assert!(fine_journal_has_events(&value));
        assert!(value.half.pieces.is_empty() && value.end.pieces.is_empty());
    }

    #[test]
    fn active_h0_root_retains_event_when_positive_j_tail_ends_above_zero() {
        let p = parameters();
        let cap = 1000.0 * 0.12 * p.litter_depth_m;
        let mut initial = state(0.0, 0.0);
        let initial_h = LF * cap
            + (p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k
                + CW * cap)
                * (300.0 - TF);
        initial.litter = litter_at_capacity(cap, 0.0, initial_h);
        // Warm, net-positive rain keeps a>0 while the 300 K surface cools to
        // H=0.  At Tf, the 280 K saturated boundary condenses and restores a
        // positive j, so the post-root tail must be retained above H=0.
        let rain = hourly_rain(15.0, 290.0);
        let mut b = boundary();
        b.wind_m_s = 10.0;
        let f = forcing(
            280.0,
            qsat(280.0, b.pressure_pa, false).expect("280 K qsat"),
        );
        let rates = stage_rates(&initial, &p, &b, &f, Some(&rain)).expect("rates");
        assert!(
            rates.a > 0.0 && rates.hdot < 0.0,
            "a={} hdot={}",
            rates.a,
            rates.hdot
        );
        let root_s = initial_h / -rates.hdot;
        let result = event_resolved_elementary(&initial, &p, &b, &f, Some(&rain), root_s * 1.5)
            .expect("active H0 root and tail");
        let end = result.state;
        let receipt = result.receipt;
        let root = result
            .pieces
            .iter()
            .find(|piece| {
                piece
                    .event_keys
                    .contains(&NativeGroundEventKey::LitterFreezeTransition)
            })
            .expect("retained H0 journal identity");
        assert!((root.event_time_s.expect("H0 timestamp") - root_s).abs() <= 1e-6);
        assert_eq!(root.post.litter.enthalpy.as_j_m2(), 0.0);
        assert!(end.litter.enthalpy.as_j_m2() > 0.0);
        let tail = result.pieces.last().expect("post-H0 tail");
        assert!(tail.start_time_s >= root_s);
        let tail_rates = stage_rates(&root.post, &p, &b, &f, Some(&rain)).expect("H0 rates");
        assert!(tail_rates.a > 0.0 && tail_rates.hdot > 0.0);
        for piece in &result.pieces {
            closure(&piece.pre, &piece.post, &p, &piece.receipt).expect("per-piece closure");
        }
        closure(&initial, &end, &p, &receipt).expect("whole event closure");
    }

    #[test]
    fn event_piece_counter_allows_64th_completion_and_rejects_required_65th() {
        let p = parameters();
        let s = state(0.0, 0.0);
        let mut count = 63;
        event_resolved_piece(
            &s,
            &p,
            &boundary(),
            &forcing(TF, qsat(TF, 101_325.0, false).expect("q")),
            Some(&hourly_rain(1.0, TF)),
            1.0,
            &mut count,
            true,
        )
        .expect("64th piece completes");
        assert_eq!(count, 64);
        let mut split = state(0.0, 0.0);
        split.litter = NativeGroundLitter {
            total_water: mass(1.1815).expect("mass"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: mass(1.1815).expect("liquid"),
            ice: mass(0.0).expect("ice"),
            enthalpy: energy(LF * 1.1815).expect("energy"),
            temperature: temp(TF).expect("temp"),
        };
        let mut p_split = p.clone();
        p_split.litter_depth_m = 0.01;
        p_split.soil_solid_heat_capacity_j_m3_k[0] = 1.0e10;
        let mut split_count = 63;
        assert!(matches!(
            event_resolved_piece(
                &split,
                &p_split,
                &boundary(),
                &forcing(TF, qsat(TF, 101_325.0, false).expect("q")),
                Some(&hourly_rain(1.332, TF)),
                100.0,
                &mut split_count,
                true,
            ),
            Err(EventFailure {
                failure: TrialFailure::NumericalSupportLimited,
                ..
            })
        ));
        assert_eq!(split_count, 65);
    }

    #[test]
    fn event_piece_counter_resets_for_each_public_event_call() {
        let p = parameters();
        let s = state(0.0, 0.0);
        let f = forcing(TF, 0.0);
        assert!(event_resolved_elementary(&s, &p, &boundary(), &f, None, 1.0).is_ok());
        assert!(event_resolved_elementary(&s, &p, &boundary(), &f, None, 1.0).is_ok());
    }

    fn exhaustion_fixture(
        snow: f64,
    ) -> (
        NativeGroundConsumer,
        crate::snow_cover::SnowCoverState,
        NativeGroundSnowExhaustionRequest,
    ) {
        use crate::snow_cover::*;
        let clock = SnowCoverClockIdentity {
            tile: 1,
            provider: 2,
            ordinal: 0,
            exact_start_seconds: 0,
            exact_end_seconds: 1800,
        };
        let snowfall_id = SnowReceiptIdentity {
            clock: clock.clone(),
            receipt_id: "snowfall".into(),
        };
        let cover = SnowCoverState::new(
            SnowFraction::new(0.4).expect("f"),
            SnowMassKgM2::new(snow).expect("m"),
            SnowMassKgM2::new(0.0).expect("d"),
            SnowCoverSiteIdentity {
                tile: 1,
                provider: 2,
                sigma_topo_m: 25.0,
            },
            clock.clone(),
            SnowCoverSourceRegime::SelectedNonlakeNonurban,
        )
        .expect("cover");
        let proposal = begin_cover_clock(
            &cover,
            SnowCoverStartObservation {
                representation: SnowRepresentation::UnresolvedIce,
                snow: SnowMassKgM2::new(snow).expect("snow"),
                snowfall: SnowMassKgM2::new(0.0).expect("fall"),
                snowfall_id: snowfall_id.clone(),
            },
            17,
        )
        .expect("proposal");
        let mut b = boundary();
        b.provider_id = "provider:2".into();
        b.area_id = "tile:1".into();
        let request = NativeGroundSnowExhaustionRequest {
            proposal,
            completion: SnowCoverMaterialObservation {
                proposal_id: 17,
                end_representation: SnowRepresentation::Absent,
                end_snow: SnowMassKgM2::new(0.0).expect("zero"),
                current_drainage: SnowMassKgM2::new(0.0).expect("drain"),
                snowfall_id,
                snowfall: SnowMassKgM2::new(0.0).expect("fall"),
                history_receipts: vec![],
            },
            receipt: SnowTerminalReceipt {
                event_id: 17,
                clock,
                time_s: 900.0,
                donor_lineage: "snowfall:terminal:17".into(),
                pre_event_sublimation: mass(0.0).expect("none"),
                mass: mass(snow).expect("liquid"),
                enthalpy: energy(LF * snow).expect("enthalpy"),
                donor_temperature: temp(TF).expect("tf"),
            },
            q_unallocated: energy(10.0).expect("signed heat"),
            remainder: NativeGroundRunRequest {
                interval: NativeGroundInterval {
                    interval_id: 18,
                    provider_id: "provider:2".into(),
                    area_id: "tile:1".into(),
                },
                start_time_s: 900.0,
                duration_s: 900.0,
                forcing: forcing(TF, 0.0),
                boundary: b,
                trace: false,
            },
        };
        let mut consumer =
            NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer");
        // Establish an actual owner cursor in thermal equilibrium. This is a
        // receiver fixture, not a calculation of the preceding snow fluxes.
        let mut prefix = request.remainder.clone();
        prefix.start_time_s = 0.0;
        prefix.interval.interval_id = 16;
        consumer.consume(&prefix).expect("cursor");
        (consumer, cover, request)
    }

    #[test]
    #[allow(clippy::too_many_lines)] // Full independent closure, custody, and restart checks remain colocated.
    fn snow_exhaustion_reconciles_terminal_and_remaining_time() {
        for liquid in [0.1, 0.0, 0.06] {
            let (mut owner, mut cover, mut input) = exhaustion_fixture(0.1);
            input.receipt.mass = mass(liquid).expect("liquid");
            input.receipt.enthalpy = energy(333_600.0 * liquid).expect("material heat");
            input.receipt.pre_event_sublimation = mass(0.1 - liquid).expect("loss");
            let mut original = Some(input);
            if liquid == 0.0 {
                owner
                    .consume_snow_exhaustion(&mut cover, &mut original)
                    .expect("original dry-zero control");
                assert!(original.is_none());
                assert_eq!(cover.next_clock().exact_start_seconds, 1800);
            } else {
                let report = owner
                    .consume_snow_exhaustion(&mut cover, &mut original)
                    .expect("warm liquid exhaustion");
                assert!(original.is_none());
                assert_eq!(cover.fraction().get(), 0.0);
                assert_eq!(cover.history().get(), 0.0);
                assert_eq!(cover.next_clock().exact_start_seconds, 1800);
                assert_eq!(report.intermediate_litter.total_water.as_kg_m2(), liquid);
                let expected_h = 333_600.0 * liquid + 10.0;
                assert_eq!(report.intermediate_litter.enthalpy.as_j_m2(), expected_h);
                let final_state = owner.state();
                let r = &report.remainder.receipt;
                let l = &r.ledger;
                let final_water = final_state.litter.liquid.as_kg_m2()
                    + final_state.litter.ice.as_kg_m2()
                    + final_state.soil[0].total_water.as_kg_m2();
                let final_heat =
                    final_state.litter.enthalpy.as_j_m2() + final_state.soil[0].enthalpy.as_j_m2();
                let external = r.q_sw + r.q_lw - r.sensible + l.vapor_energy_in
                    - l.vapor_energy_out
                    - l.drain_energy_out;
                assert!(
                    (final_water - liquid - l.liquid_in - l.ice_in
                        + l.liquid_out
                        + l.ice_out
                        + l.drain_mass_out)
                        .abs()
                        < 1e-9
                );
                assert!((final_heat - expected_h - external).abs() < 1e-6);
                assert_eq!(report.remainder.poststate, *owner.state());
                assert_eq!(
                    owner.last_identity().expect("terminal cursor").interval_id,
                    18
                );
                let bytes = owner.serialize_checkpoint().expect("checkpoint");
                assert_eq!(
                    NativeGroundConsumer::restore_checkpoint(parameters(), &bytes)
                        .expect("restore"),
                    owner
                );
            }
            let (mut owner, mut cover, mut input) = exhaustion_fixture(0.1);
            input.receipt.mass = mass(liquid).expect("liquid");
            input.receipt.enthalpy = energy(333_600.0 * liquid).expect("material heat");
            input.receipt.pre_event_sublimation = mass(0.1 - liquid).expect("loss");
            input.remainder.forcing.specific_humidity_kg_kg = 0.003;
            input.remainder.forcing.boundary_temperature = temp(TF).expect("supported air");
            input.remainder.forcing.lw_down_w_m2 = 315.657_822_311_071_4;
            let mut request = Some(input);
            let report = owner
                .consume_snow_exhaustion(&mut cover, &mut request)
                .expect("receipt");
            assert!(request.is_none());
            assert_eq!(cover.fraction().get(), 0.0);
            assert_eq!(cover.history().get(), 0.0);
            assert_eq!(cover.next_clock().exact_start_seconds, 1800);
            assert_eq!(report.intermediate_litter.total_water.as_kg_m2(), liquid);
            let expected_h = 333_600.0 * liquid + 10.0;
            assert_eq!(report.intermediate_litter.enthalpy.as_j_m2(), expected_h);
            let final_state = owner.state();
            let r = &report.remainder.receipt;
            let l = &r.ledger;
            let final_water = final_state.litter.liquid.as_kg_m2()
                + final_state.litter.ice.as_kg_m2()
                + final_state.soil[0].total_water.as_kg_m2();
            let final_heat =
                final_state.litter.enthalpy.as_j_m2() + final_state.soil[0].enthalpy.as_j_m2();
            let external = r.q_sw + r.q_lw - r.sensible + l.vapor_energy_in
                - l.vapor_energy_out
                - l.drain_energy_out;
            assert!(
                (final_water - liquid - l.liquid_in - l.ice_in
                    + l.liquid_out
                    + l.ice_out
                    + l.drain_mass_out)
                    .abs()
                    < 1e-9
            );
            assert!((final_heat - expected_h - external).abs() < 1e-6);
            assert_eq!(report.remainder.poststate, *owner.state());
            let bytes = owner.serialize_checkpoint().expect("checkpoint");
            let mut restored =
                NativeGroundConsumer::restore_checkpoint(parameters(), &bytes).expect("restore");
            let mut next = exhaustion_fixture(0.1).2.remainder;
            next.forcing.specific_humidity_kg_kg = 0.003;
            next.forcing.boundary_temperature = temp(TF).expect("supported air");
            next.forcing.lw_down_w_m2 = 315.657_822_311_071_4;
            next.start_time_s = 1800.0;
            for id in [17, 18] {
                next.interval.interval_id = id;
                assert!(restored.consume(&next).is_err());
                assert_eq!(restored, owner);
            }
            next.interval.interval_id = 19;
            restored.consume(&next).expect("fresh continuation");
        }
    }

    #[test]
    fn snow_exhaustion_rolls_back_every_owner() {
        for case in 0..14 {
            let (mut owner, mut cover, mut input) =
                exhaustion_fixture(if case == 0 { 4.0 } else { 0.1 });
            match case {
                0 => input.q_unallocated = energy(1e12).expect("both capacity and temperature"),
                1 => input.receipt.clock.tile = 9,
                2 => input.receipt.donor_lineage.push('x'),
                3 => input.receipt.enthalpy = energy(1.0).expect("wrong heat"),
                4 => input.receipt.pre_event_sublimation = mass(0.01).expect("extra loss"),
                5 => input.q_unallocated = energy(-10.0).expect("refreeze"),
                6 => input.remainder.interval.area_id.push('x'),
                7 => input.remainder.duration_s = 901.0,
                8 => {
                    owner =
                        NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("unbound");
                }
                9 => cover = exhaustion_fixture(0.2).1,
                10 => input.remainder.interval.interval_id = 16,
                11 => input.remainder.forcing.specific_humidity_kg_kg = -1.0,
                12 => input.remainder.forcing.sw_direct_vis_w_m2 = 1.0e6,
                _ => {
                    input.receipt.mass = mass(0.0).expect("zero terminal mass");
                    input.receipt.enthalpy = energy(0.0).expect("zero terminal heat");
                    input.receipt.pre_event_sublimation = mass(0.1).expect("all sublimated");
                    input.remainder.forcing.sw_direct_vis_w_m2 = 1.0e6;
                }
            }
            let before = owner.clone();
            let old_cover = cover.clone();
            let mut request = Some(input);
            let err = owner
                .consume_snow_exhaustion(&mut cover, &mut request)
                .expect_err("reject");
            if case == 0 {
                assert_eq!(
                    err,
                    NativeGroundError::Invalid("snow exhaustion litter capacity")
                );
            } else if case == 11 {
                assert_eq!(err, NativeGroundError::Invalid("pretrial forcing domain"));
            } else if case == 12 {
                assert_eq!(
                    err,
                    NativeGroundError::Numerical("fine thermal support exhaustion")
                );
            } else if case == 13 {
                assert!(matches!(err, NativeGroundError::Numerical(_)), "{err:?}");
            }
            assert_eq!(owner, before);
            assert_eq!(cover, old_cover);
            assert!(request.is_some());
        }
    }

    fn contact_fixture() -> (
        NativeGroundConsumer,
        crate::snow_cover::SnowCoverState,
        NativeGroundSnowContactRequest,
    ) {
        let (_, cover, exhaustion) = exhaustion_fixture(0.05);
        let layers = vec![
            DirectSnowLayerState::new(0.00002, 0.0002, 100.0, 0.0)
                .with_stage3_thermal_liquid_state(-2.0, 0.0, 84.0, 0.0),
            DirectSnowLayerState::new(0.00003, 0.0002, 150.0, 0.0)
                .with_stage3_thermal_liquid_state(
                    -4.0,
                    0.0,
                    -2100.0 * (0.00003 * 1000.0) * -4.0,
                    0.0,
                ),
        ];
        let mut bare = exhaustion.remainder;
        bare.start_time_s = 0.0;
        bare.duration_s = 1800.0;
        let owner = NativeGroundConsumer::new(parameters(), state(LF * 0.05 + 336.0, 0.0))
            .expect("fresh owner");
        (
            owner,
            cover,
            NativeGroundSnowContactRequest {
                event_id: 17,
                source: exhaustion.completion.snowfall_id,
                layers,
                bare,
            },
        )
    }

    fn dry_snow_deposition_fixture() -> (
        NativeGroundConsumer,
        crate::snow_cover::SnowCoverState,
        NativeGroundSnowDepositionRequest,
    ) {
        deposition_fixture(PrescribedPrecipitationPhase::DrySnow, 0.5)
    }

    fn deposition_fixture(
        phase: PrescribedPrecipitationPhase,
        amount: f64,
    ) -> (
        NativeGroundConsumer,
        crate::snow_cover::SnowCoverState,
        NativeGroundSnowDepositionRequest,
    ) {
        use crate::snow_cover::*;
        use openwepp_meteorology::precipitation_caloric::{
            ActualVaporPressurePascals, HumidityConvention, PrecipitationCaloricInput,
            PrecipitationCaloricResult, VaporPressureProvenance, produce,
        };
        let clock = SnowCoverClockIdentity {
            tile: 1,
            provider: 2,
            ordinal: 0,
            exact_start_seconds: 0,
            exact_end_seconds: 1800,
        };
        let source = SnowReceiptIdentity {
            clock: clock.clone(),
            receipt_id: "dry-arrival-19".into(),
        };
        let receipt = produce(PrecipitationCaloricInput {
            phase,
            mass: AreaMass::try_new(amount).expect("mass"),
            air_temperature: TemperatureKelvin::try_new(
                if phase == PrescribedPrecipitationPhase::Rain {
                    288.15
                } else {
                    268.15
                },
            )
            .expect("temperature"),
            actual_vapor_pressure: ActualVaporPressurePascals::try_new(
                if phase == PrescribedPrecipitationPhase::Rain {
                    1200.
                } else {
                    321.376_634_853_943_24
                },
            )
            .expect("vapor pressure"),
            vapor_pressure_provenance: VaporPressureProvenance::try_new(
                HumidityConvention::DirectVaporPressure,
                "direct",
                "fixture",
                source.receipt_id.clone(),
                "tile:1:provider:2:clock:0:end:1800:event:19:kg_m2_tile",
                "Pa",
            )
            .expect("provenance"),
        })
        .expect("receipt");
        let PrecipitationCaloricResult::Receipt(receipt) = receipt else {
            panic!("positive snow receipt")
        };
        let cover = SnowCoverState::new(
            SnowFraction::new(0.0).expect("zero fraction"),
            SnowMassKgM2::new(0.0).expect("zero history"),
            SnowMassKgM2::new(0.0).expect("zero drainage"),
            SnowCoverSiteIdentity {
                tile: 1,
                provider: 2,
                sigma_topo_m: 25.0,
            },
            clock,
            SnowCoverSourceRegime::SelectedNonlakeNonurban,
        )
        .expect("cover");
        let mut boundary = boundary();
        boundary.provider_id = "provider:2".into();
        boundary.area_id = "tile:1".into();
        let request = NativeGroundSnowDepositionRequest {
            event_id: 19,
            source,
            receipt,
            density_kg_m3: 10.0,
            bare: NativeGroundRunRequest {
                interval: NativeGroundInterval {
                    interval_id: 18,
                    provider_id: "provider:2".into(),
                    area_id: "tile:1".into(),
                },
                start_time_s: 0.0,
                duration_s: 1800.0,
                forcing: forcing(TF, 0.0),
                boundary,
                trace: false,
            },
        };
        (
            NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("consumer"),
            cover,
            request,
        )
    }

    #[test]
    fn snow_deposition_runs_bare_clock_then_commits_sealed_two_volume_snow() {
        let (mut owner, mut cover, input) = dry_snow_deposition_fixture();
        let mut snow = None;
        let mut request = Some(input);
        let report = owner
            .consume_snow_deposition(&mut cover, &mut snow, &mut request)
            .expect("deposition");
        let snow = snow.expect("committed snow");
        assert!(request.is_none());
        assert_eq!(report.poststate, *owner.state());
        assert!(cover.fraction().get() > 0.0);
        assert_eq!(cover.next_clock().exact_start_seconds, 1800);
        assert_eq!(snow.event_id(), 19);
        assert!(snow.lower_mass().is_some());
        assert!(
            (snow.upper_mass().as_kg_m2() + snow.lower_mass().expect("lower").as_kg_m2()
                - snow.receipt().mass().as_kg_m2())
            .abs()
                <= 1e-9
        );
        assert!(
            (snow.upper_enthalpy().as_j_m2()
                + snow.lower_enthalpy().expect("lower heat").as_j_m2()
                - snow.receipt().enthalpy().as_j_m2())
            .abs()
                <= 1e-6
        );
    }

    #[test]
    fn snow_deposition_rejects_stale_or_inconsistent_packets_atomically() {
        let (mut first, mut first_cover, input) = dry_snow_deposition_fixture();
        let mut existing = None;
        first
            .consume_snow_deposition(&mut first_cover, &mut existing, &mut Some(input))
            .unwrap();
        for case in 0..13 {
            let (mut owner, mut cover, mut input) = dry_snow_deposition_fixture();
            let mut snow = None;
            match case {
                0 => input.source.receipt_id.push('x'),
                1 => input.event_id += 1,
                2 => input.bare.duration_s -= 1.,
                3 => input.density_kg_m3 = 918.,
                4 => input.density_kg_m3 = f64::from_bits(1),
                5 => input.bare.forcing.rain_kg_m2_s = 1e-5,
                6 => snow.clone_from(&existing),
                7 => {
                    owner.consumed_interval_ids.insert(input.event_id);
                }
                8 => input.source.clock.ordinal += 1,
                9 => {
                    input.receipt = deposition_fixture(PrescribedPrecipitationPhase::Rain, 0.5)
                        .2
                        .receipt;
                }
                10 => input.bare.interval.interval_id = 0,
                _ => input.event_id = input.bare.interval.interval_id,
            }
            let mut packet = Some(input);
            let original = packet.as_ref().map(|v| NativeGroundSnowDepositionRequest {
                event_id: v.event_id,
                source: v.source.clone(),
                receipt: v.receipt.clone(),
                density_kg_m3: v.density_kg_m3,
                bare: v.bare.clone(),
            });
            let before = (owner.clone(), cover.clone(), snow.clone());
            let error = owner
                .consume_snow_deposition(&mut cover, &mut snow, &mut packet)
                .unwrap_err();
            match case {
                10 => assert_eq!(error, NativeGroundError::Invalid("interval lineage")),
                _ => assert!(
                    matches!(error, NativeGroundError::Invalid(_)),
                    "case {case}"
                ),
            }
            assert_eq!(packet, original);
            assert_eq!((owner, cover, snow), before, "case {case}");
        }
    }

    #[test]
    fn snow_deposition_accepts_ordinal_47_one_ulp_swe_geometry_without_rewriting_receipt() {
        let (mut owner, mut cover, mut input) = dry_snow_deposition_fixture();
        input.receipt = deposition_fixture(PrescribedPrecipitationPhase::DrySnow, 0.000_48)
            .2
            .receipt;
        let receipt_mass = input.receipt.mass();
        let receipt_enthalpy = input.receipt.enthalpy();
        let mut snow = None;
        let mut packet = Some(input);

        owner
            .consume_snow_deposition(&mut cover, &mut snow, &mut packet)
            .expect("one-ULP geometry cache remains admissible");
        let snow = snow.expect("committed sealed receipt");
        let cache_readback = snow.layer().mass_swe_m * 1000.0;
        assert_eq!(
            snow.receipt().mass().as_kg_m2().to_bits(),
            receipt_mass.as_kg_m2().to_bits()
        );
        assert_eq!(
            snow.receipt().enthalpy().as_j_m2().to_bits(),
            receipt_enthalpy.as_j_m2().to_bits()
        );
        assert_eq!(
            cache_readback
                .to_bits()
                .abs_diff(receipt_mass.as_kg_m2().to_bits()),
            1
        );
        assert!(packet.is_none());
    }

    #[test]
    fn dry_snow_swe_cache_bound_covers_both_rounding_directions_and_power_boundaries() {
        let upward = 0.000_48_f64;
        let downward = f64::from_bits(0x698f_af66_fd3c_38b7);
        assert_eq!(((upward / 1000.0) * 1000.0).to_bits() - upward.to_bits(), 1);
        assert_eq!(
            i128::from(((downward / 1000.0) * 1000.0).to_bits()) - i128::from(downward.to_bits()),
            -1
        );
        assert!(dry_snow_swe_cache_roundtrip_is_admissible(
            upward,
            upward / 1000.0
        ));
        assert!(dry_snow_swe_cache_roundtrip_is_admissible(
            downward,
            downward / 1000.0
        ));
        assert!(!dry_snow_swe_cache_roundtrip_is_admissible(1e-9, 1e-12));
        for mass_value in [
            f64::from_bits(1e-9_f64.to_bits() + 1),
            f64::MAX,
            f64::from_bits(f64::MAX.to_bits() - 1),
        ] {
            assert!(dry_snow_swe_cache_roundtrip_is_admissible(
                mass_value,
                mass_value / 1000.0
            ));
        }
        for exponent in -29..=1023 {
            let power = 2.0_f64.powi(exponent);
            for mass_value in [
                power,
                f64::from_bits(power.to_bits() - 1),
                f64::from_bits(power.to_bits() + 1),
            ] {
                assert!(mass_value > 1e-9);
                assert!(dry_snow_swe_cache_roundtrip_is_admissible(
                    mass_value,
                    mass_value / 1000.0
                ));
            }
        }
    }

    #[test]
    fn dry_snow_swe_cache_rejects_a_more_than_one_ulp_corruption() {
        let mass_value = 0.000_48_f64;
        let derived_swe = mass_value / 1000.0;
        let corrupt_swe = f64::from_bits(derived_swe.to_bits() + 2);
        assert!(!dry_snow_swe_cache_roundtrip_is_admissible(
            mass_value,
            corrupt_swe
        ));
    }

    #[test]
    fn snow_deposition_partition_keeps_exactly_one_covered_kg() {
        // Isolate the geometry with binary-exact operands. The production
        // caller instead supplies the live cover proposal.
        let (_, cover, mut input) = dry_snow_deposition_fixture();
        input.density_kg_m3 = 4.;
        let split = dry_snow_arrival_store(
            input.event_id,
            &input.source,
            &input.receipt,
            input.density_kg_m3,
            cover.next_clock(),
            0.25,
        )
        .unwrap();
        assert_eq!(split.lower_mass(), Some(AreaMass::try_new(0.25).unwrap()));
        assert_eq!(split.upper_mass(), AreaMass::try_new(0.25).unwrap());
        input.density_kg_m3 = 5.;
        let whole = dry_snow_arrival_store(
            input.event_id,
            &input.source,
            &input.receipt,
            input.density_kg_m3,
            cover.next_clock(),
            0.25,
        )
        .unwrap();
        assert_eq!(whole.lower_mass(), None);
        assert_eq!(whole.lower_enthalpy(), None);
        assert_eq!(whole.upper_mass(), input.receipt.mass());
        assert_eq!(whole.upper_enthalpy(), input.receipt.enthalpy());
    }

    #[test]
    fn snow_deposition_late_bare_failure_rolls_back_all_owners() {
        let (mut owner, mut cover, mut input) = dry_snow_deposition_fixture();
        input.bare.forcing.specific_humidity_kg_kg = -1.0;
        let owner_before = owner.clone();
        let cover_before = cover.clone();
        let mut snow = None;
        let mut request = Some(input);
        assert!(matches!(
            owner.consume_snow_deposition(&mut cover, &mut snow, &mut request),
            Err(NativeGroundError::Invalid("pretrial forcing domain"))
        ));
        assert_eq!(owner, owner_before);
        assert_eq!(cover, cover_before);
        assert!(snow.is_none());
        assert!(request.is_some());
    }

    #[test]
    fn snow_deposition_blocks_every_unjoined_owner_entry_and_preserves_custody() {
        let (mut owner, mut cover, input) = dry_snow_deposition_fixture();
        let mut snow = None;
        owner
            .consume_snow_deposition(&mut cover, &mut snow, &mut Some(input))
            .expect("deposition");
        let next = NativeGroundRunRequest {
            interval: NativeGroundInterval {
                interval_id: 20,
                provider_id: "provider:2".into(),
                area_id: "tile:1".into(),
            },
            start_time_s: 1800.0,
            duration_s: 1800.0,
            forcing: forcing(TF, 0.0),
            boundary: {
                let mut value = boundary();
                value.provider_id = "provider:2".into();
                value.area_id = "tile:1".into();
                value
            },
            trace: false,
        };
        let before = owner.clone();
        let cover_before = cover.clone();
        let snow_before = snow.clone();
        let unsupported = NativeGroundError::Unsupported("occupied snow clock");
        assert_eq!(owner.consume(&next), Err(unsupported.clone()));
        assert_eq!(
            owner.consume_batch(std::slice::from_ref(&next)),
            Err(unsupported.clone())
        );
        assert_eq!(owner.consume_batch(&[]).expect("empty no-op"), Vec::new());
        assert_eq!(owner.serialize_checkpoint(), Err(unsupported.clone()));
        assert_eq!(
            owner.consume_material_event(&NativeGroundMaterialEvent {
                event_id: 21,
                provider_id: "provider:2".into(),
                area_id: "tile:1".into(),
                time_s: 1800.0,
                transfers: Vec::new(),
            }),
            Err(unsupported.clone())
        );
        let (_, _, second) = dry_snow_deposition_fixture();
        let mut replacement = Some(second);
        assert_eq!(
            owner.consume_snow_deposition(&mut cover, &mut snow, &mut replacement),
            Err(unsupported.clone())
        );
        assert!(replacement.is_some());
        let mut contact = None;
        assert!(matches!(
            owner.consume_snow_contact(&mut cover, &mut contact),
            Err(error) if error == unsupported
        ));
        let mut exhaustion = None;
        assert!(matches!(
            owner.consume_snow_exhaustion(&mut cover, &mut exhaustion),
            Err(error) if error == unsupported
        ));
        let mut direct = next.clone();
        direct.duration_s = 3600.0;
        assert!(matches!(
            owner.propose_direct_hourly(
                &direct,
                &NativeGroundHourlyRainReceipt {
                    mass: mass(0.0).expect("zero rain"),
                    enthalpy: energy(0.0).expect("zero rain heat"),
                    temperature: temp(TF).expect("rain temperature"),
                    receiver_lineage: "occupied-test".into(),
                },
                NativeGroundDirectSourceIdentity {
                    source_id: "occupied-test".into(),
                    tile_id: "tile:1".into(),
                    day_index: 0,
                },
            ),
            Err(error) if error == unsupported
        ));
        assert_eq!(owner, before);
        assert_eq!(cover, cover_before);
        assert_eq!(snow, snow_before);
        let clone = owner.clone();
        assert_eq!(
            clone.serialize_checkpoint(),
            Err(NativeGroundError::Unsupported("occupied snow clock"))
        );
    }

    #[test]
    fn unoccupied_ground_checkpoint_remains_compatible() {
        let owner = NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("owner");
        let checkpoint = owner.serialize_checkpoint().expect("unoccupied checkpoint");
        assert_eq!(
            NativeGroundConsumer::restore_checkpoint(parameters(), &checkpoint).expect("restore"),
            owner
        );
    }

    #[test]
    fn frozen_base_v1_rme_midnight_wire_retains_legacy_shape() {
        const WIRE: &[u8] = include_bytes!(
            "../../../docs/work-packages/20261217-native-snow-restart-001/artifacts/legacy-v1/native-ground-checkpoint-v1-rme-midnight.json"
        );
        assert_eq!(
            format!("{:x}", sha2::Sha256::digest(WIRE)),
            "57181f46945a149578b43678532d3a3fc55c7ed2229f768c39c218480401623b"
        );
        let raw: serde_json::Value = serde_json::from_slice(WIRE).expect("frozen V1 JSON");
        assert_eq!(raw["version"], serde_json::json!(1));
        for field in [
            "generic_cold_endpoint_ids",
            "generic_cold_cover",
            "occupied_snow_event",
        ] {
            assert!(raw.get(field).is_none(), "V1 excludes {field}");
        }
    }

    #[test]
    fn snow_contact_exhausts_ordered_layers_then_runs_entire_clock() {
        let (mut owner, mut cover, input) = contact_fixture();
        let mut request = Some(input);
        let report = owner
            .consume_snow_contact(&mut cover, &mut request)
            .expect("contact");
        assert!(request.is_none());
        assert_eq!(report.terminal_mass.as_kg_m2(), 0.05);
        assert_eq!(report.snow_enthalpy.as_j_m2(), -336.0);
        assert_eq!(report.paired_internal_heat.as_j_m2(), LF * 0.05 + 336.0);
        assert_eq!(report.intermediate_litter.enthalpy.as_j_m2(), LF * 0.05);
        assert_eq!(report.intermediate_litter.liquid.as_kg_m2(), 0.05);
        assert_eq!(report.remainder.poststate, *owner.state());
        assert!(report.remainder.receipt.accepted_steps > 0);
        assert_eq!(cover.next_clock().exact_start_seconds, 1800);
    }

    #[test]
    fn snow_contact_cold_and_mixed_are_typed_holds_without_mutation() {
        let p = parameters();
        assert!(matches!(
            snow_litter_contact_equilibrium(0.05, 0.02, 0.0, LF * 0.05, &p),
            Ok(SnowContactEquilibrium::Exhausted { litter_liquid, temperature })
                if (litter_liquid - 0.05).abs() < 1e-12 && temperature == TF
        ));
        assert!(matches!(
            snow_litter_contact_equilibrium(-0.05, 0.02, 0.0, 0.0, &p),
            Err(NativeGroundError::Invalid(
                "snow contact equilibrium domain"
            ))
        ));
        assert!(matches!(
            snow_litter_contact_equilibrium(0.05, 0.02, 0.0, -100.0, &p),
            Ok(SnowContactEquilibrium::Surviving { snow_ice, total_liquid: 0.0, temperature })
                if snow_ice == 0.05 && ((temperature - TF) * (3000. + 105. + 42.12) + 100.).abs() < 1e-6
        ));
        assert!(matches!(
            snow_litter_contact_equilibrium(0.05, 0.02, 0.0, LF * 0.03, &p),
            Ok(SnowContactEquilibrium::Surviving { snow_ice, total_liquid, temperature })
                if (snow_ice - 0.02).abs() < 1e-12 && (total_liquid - 0.03).abs() < 1e-12 && temperature == TF
        ));
        let snow = 0.05;
        let liquid = 0.02;
        let threshold = LF * (liquid + snow);
        let below = f64::from_bits(threshold.to_bits() - 1);
        let above = f64::from_bits(threshold.to_bits() + 1);
        assert!(matches!(
            snow_litter_contact_equilibrium(snow, 0.04, liquid, below, &p),
            Ok(SnowContactEquilibrium::Surviving { snow_ice, total_liquid, temperature })
                if snow_ice > 0. && total_liquid < liquid + snow && temperature == TF
        ));
        assert!(matches!(
            snow_litter_contact_equilibrium(snow, 0.04, liquid, threshold, &p),
            Ok(SnowContactEquilibrium::Exhausted { .. })
        ));
        assert!(matches!(
            snow_litter_contact_equilibrium(snow, 0.04, liquid, above, &p),
            Ok(SnowContactEquilibrium::Exhausted { .. })
        ));
        let (_, mut cover, input) = contact_fixture();
        let mut owner =
            NativeGroundConsumer::new(parameters(), state(0.0, 0.0)).expect("cold owner");
        let before = owner.clone();
        let old_cover = cover.clone();
        let mut request = Some(input);
        assert!(matches!(
            owner.consume_snow_contact(&mut cover, &mut request),
            Err(NativeGroundError::Unsupported("snow contact surviving ice"))
        ));
        assert_eq!(owner, before);
        assert_eq!(cover, old_cover);
        assert!(request.is_some());
    }

    #[test]
    fn snow_contact_distinguishes_litter_water_from_snow_melt() {
        // S=4/64, B=8/64, W=2/64. Compare each owner independently
        // below, within and exactly at the snow-first melt threshold.
        for (liquid, remaining, litter_ice) in [(1., 4., 7.), (4., 2., 6.), (6., 0., 6.)] {
            let h = 333_600. * liquid / 64.;
            let projection =
                snow_litter_contact_equilibrium(4. / 64., 8. / 64., 2. / 64., h, &parameters())
                    .expect("plateau");
            let (snow, water) = match projection {
                SnowContactEquilibrium::Surviving {
                    snow_ice,
                    total_liquid,
                    ..
                } => {
                    assert!(snow_ice > 0.);
                    (snow_ice, total_liquid)
                }
                SnowContactEquilibrium::Exhausted { litter_liquid, .. } => (0., litter_liquid),
            };
            assert_eq!(snow * 64., remaining);
            assert_eq!((12. / 64. - water - snow) * 64., litter_ice);
            assert_eq!(333_600. * water, h);
        }

        // A physical wet start needs sensible heat to melt the incoming ice.
        let (_, mut cover, mut input) = contact_fixture();
        let mut initial = state(0., 0.);
        let water = mass(0.125).expect("water");
        let heat = 0.125 * 333_600. + (3000. + 4218. * 0.125) * 8.;
        initial.litter.total_water = water;
        initial.litter.liquid = water;
        initial.litter.enthalpy = energy(heat).expect("heat");
        initial.litter.temperature = temp(TF + 8.).expect("temperature");
        let mut owner =
            NativeGroundConsumer::new(parameters(), initial.clone()).expect("wet owner");
        let mut original = Some(input);
        let result = owner
            .consume_snow_contact(&mut cover, &mut original)
            .expect("warm contact");
        assert!(original.is_none());
        assert_eq!(cover.fraction().get(), 0.0);
        assert_eq!(cover.history().get(), 0.0);
        assert_eq!(cover.next_clock().exact_start_seconds, 1800);
        assert_eq!(result.terminal_mass.as_kg_m2(), 0.05);
        assert_eq!(result.terminal_enthalpy.as_j_m2(), 16_680.0);
        assert_eq!(result.snow_enthalpy.as_j_m2(), -336.0);
        assert_eq!(result.paired_internal_heat.as_j_m2(), 17_016.0);
        let post = owner.state();
        let r = &result.remainder.receipt;
        let l = &r.ledger;
        let initial_water = initial.litter.total_water.as_kg_m2()
            + initial
                .soil
                .iter()
                .map(|layer| layer.total_water.as_kg_m2())
                .sum::<f64>();
        let post_water = post.litter.total_water.as_kg_m2()
            + post
                .soil
                .iter()
                .map(|layer| layer.total_water.as_kg_m2())
                .sum::<f64>();
        let initial_heat = initial.litter.enthalpy.as_j_m2()
            + initial
                .soil
                .iter()
                .map(|layer| layer.enthalpy.as_j_m2())
                .sum::<f64>();
        let post_heat = post.litter.enthalpy.as_j_m2()
            + post
                .soil
                .iter()
                .map(|layer| layer.enthalpy.as_j_m2())
                .sum::<f64>();
        let external = r.q_sw + r.q_lw - r.sensible + l.vapor_energy_in
            - l.vapor_energy_out
            - l.drain_energy_out;
        assert!(
            (post_water - initial_water - 0.05 - l.liquid_in - l.ice_in
                + l.liquid_out
                + l.ice_out
                + l.drain_mass_out)
                .abs()
                < 1e-9
        );
        assert!(
            (post_heat - initial_heat - result.snow_enthalpy.as_j_m2() - external).abs() < 1e-6
        );
        assert_eq!(owner.state(), &result.remainder.poststate);
        let (_, replacement_cover, replacement_input) = contact_fixture();
        cover = replacement_cover;
        input = replacement_input;
        owner = NativeGroundConsumer::new(parameters(), initial).expect("wet owner");
        input.bare.forcing.specific_humidity_kg_kg = 0.0043;
        input.bare.forcing.boundary_temperature = temp(276.0).expect("supported air");
        input.bare.forcing.lw_down_w_m2 = 329.039_521_471_892_95;
        let result = owner
            .consume_snow_contact(&mut cover, &mut Some(input))
            .expect("wet contact");
        let litter = result.intermediate_litter;
        assert!((litter.liquid.as_kg_m2() - 0.175).abs() < 1e-9);
        assert_eq!(litter.ice.as_kg_m2(), 0.);
        let actual =
            333_600. * 0.175 + (3000. + 4218. * 0.175) * (litter.temperature.as_kelvin() - TF);
        assert!((actual - heat + 336.).abs() < 1e-6);
    }

    #[test]
    fn snow_contact_rejects_invalid_donors_without_consumption() {
        use crate::snow_cover::{SnowCoverSourceRegime, SnowFraction};
        for case in 0..16 {
            let (mut owner, mut cover, mut input) = contact_fixture();
            match case {
                0 => input.layers.clear(),
                1 => input.layers[0].liquid_water_m = 0.001,
                2 => input.layers[1].cold_content_j_m2 = 0.0,
                3 => input.layers[1].thickness_m *= 2.0,
                4 => input.layers[1].refrozen_liquid_m = 0.1,
                5 => input.source.clock.provider = 3,
                6 => input.event_id = 0,
                7 => input.bare.duration_s = 900.0,
                8 => input.bare.forcing.terminal_packet = true,
                9 => input.source.receipt_id.clear(),
                10 => input.event_id = input.bare.interval.interval_id,
                11 => input.layers[0].density_kg_m3 = f64::NAN,
                12 | 13 => {
                    cover = SnowCoverState::new(
                        SnowFraction::new(if case == 12 { 0. } else { 0.01 }).expect("cover"),
                        cover.history(),
                        cover.prior_drainage(),
                        cover.site(),
                        cover.next_clock().clone(),
                        SnowCoverSourceRegime::SelectedNonlakeNonurban,
                    )
                    .expect("initial cover");
                }
                14 => {
                    let mut full = state(0., 0.);
                    full.litter = litter_at_capacity(2.4, 0., LF * 2.4 + 30_000.);
                    owner =
                        NativeGroundConsumer::new(parameters(), full).expect("full warm bucket");
                }
                _ => {
                    let mut prefix = input.bare.clone();
                    prefix.interval.interval_id = input.event_id;
                    owner.consume(&prefix).expect("earlier interval");
                    input.source.clock.exact_start_seconds = 1800;
                    input.source.clock.exact_end_seconds = 3600;
                    input.source.clock.ordinal = 1;
                    input.bare.start_time_s = 1800.;
                    cover = SnowCoverState::new(
                        cover.fraction(),
                        cover.history(),
                        cover.prior_drainage(),
                        cover.site(),
                        input.source.clock.clone(),
                        SnowCoverSourceRegime::SelectedNonlakeNonurban,
                    )
                    .expect("next clock");
                }
            }
            let before = owner.clone();
            let old_cover = cover.clone();
            let mut request = Some(input);
            let error = owner
                .consume_snow_contact(&mut cover, &mut request)
                .expect_err("invalid contact");
            if case == 14 {
                assert_eq!(
                    error,
                    NativeGroundError::Invalid("snow exhaustion litter capacity")
                );
            } else if case == 15 {
                assert_eq!(error, NativeGroundError::Invalid("snow contact lineage"));
            }
            assert_eq!(owner, before);
            assert_eq!(cover, old_cover);
            assert!(request.is_some());
        }
    }

    #[test]
    fn snow_contact_uses_direct_cache_direction_and_preserves_actual_deficit() {
        let (mut owner, mut cover, mut input) = contact_fixture();
        let m = input.layers[0].mass_swe_m * 1000.;
        input.layers[0].cold_content_j_m2 = 23.;
        input.layers[0].temperature_c = -23. / (m * 2100.);
        assert_ne!(-input.layers[0].temperature_c * (m * 2100.), 23.);
        let m = input.layers[1].mass_swe_m * 1000.;
        input.layers[1].density_kg_m3 = 111.;
        input.layers[1].thickness_m = m / 111.;
        assert_ne!(input.layers[1].thickness_m * 111., m);
        input.bare.forcing.specific_humidity_kg_kg = 0.003;
        input.bare.forcing.boundary_temperature = temp(TF).expect("supported air");
        input.bare.forcing.lw_down_w_m2 = 315.657_822_311_071_4;
        let result = owner
            .consume_snow_contact(&mut cover, &mut Some(input))
            .expect("Direct quotients");
        assert!((result.snow_enthalpy.as_j_m2() + 275.).abs() < 1e-6);
        assert!((result.intermediate_litter.enthalpy.as_j_m2() - 16_741.).abs() < 1e-6);
    }

    #[test]
    fn snow_contact_late_bare_failure_rolls_back_all_owners() {
        let (mut owner, mut cover, mut input) = contact_fixture();
        input.bare.forcing.specific_humidity_kg_kg = -1.0;
        let before = owner.clone();
        let old_cover = cover.clone();
        let mut request = Some(input);
        assert!(matches!(
            owner.consume_snow_contact(&mut cover, &mut request),
            Err(NativeGroundError::Invalid("pretrial forcing domain"))
        ));
        assert_eq!(owner, before);
        assert_eq!(cover, old_cover);
        assert!(request.is_some());
    }
    // Physical SC46 fixtures exercise the production elementary, fine, and event paths.
    mod sc46_physical {
        use super::*;

        fn column(
            tl: f64,
            ml: f64,
            soil: &[(f64, f64)],
        ) -> (NativeGroundParameters, NativeGroundState) {
            let mut p = parameters();
            let n = soil.len();
            p.soil_depth_m = vec![0.1; n];
            p.soil_porosity = vec![0.45; n];
            p.soil_solid_heat_capacity_j_m3_k = vec![2e6; n];
            p.soil_suction_m = vec![0.2; n];
            p.soil_b = vec![4.; n];
            p.soil_solid_k_w_m_k = vec![2.5; n];
            p.soil_dry_k_w_m_k = vec![0.2; n];
            let cd = p.litter_depth_m * p.litter_dry_density_kg_m3 * p.litter_specific_heat_j_kg_k;
            let (w, i, h) = if tl < TF {
                (0., ml, (cd + CI * ml) * (tl - TF))
            } else {
                (ml, 0., cd * (tl - TF) + ml * (LF + CW * (tl - TF)))
            };
            let s = NativeGroundState {
                litter: NativeGroundLitter {
                    total_water: mass(ml).unwrap(),
                    capacity_state: NativeGroundCapacityState::Free,
                    liquid: mass(w).unwrap(),
                    ice: mass(i).unwrap(),
                    enthalpy: energy(h).unwrap(),
                    temperature: temp(tl).unwrap(),
                },
                soil: soil
                    .iter()
                    .enumerate()
                    .map(|(j, &(t, m))| NativeGroundSoilLayer {
                        total_water: mass(m).unwrap(),
                        temperature: temp(t).unwrap(),
                        enthalpy: energy(soil_phase(t, m, &p, j).unwrap().2).unwrap(),
                    })
                    .collect(),
            };
            (p, s)
        }
        fn interior(s: &NativeGroundState, p: &NativeGroundParameters) -> NativeGroundForcing {
            let t = s.litter.temperature.as_kelvin();
            let a = 0.5
                * (1.
                    - (std::f64::consts::PI * s.litter.total_water.as_kg_m2()
                        / (120. * p.litter_depth_m))
                        .cos());
            let q = qsat(
                t,
                boundary().pressure_pa,
                t < TF || s.litter.ice.as_kg_m2() > 0.,
            )
            .unwrap();
            forcing(t, (a * q + q) * 0.5)
        }
        fn support(
            s: &NativeGroundState,
            p: &NativeGroundParameters,
            f: &NativeGroundForcing,
            h: f64,
        ) {
            let r = stage_rates(s, p, &boundary(), f, None).unwrap();
            assert_eq!(r.el, 0.);
            assert_eq!(r.ei, 0.);
            match wet_thermal_step_limit(s, p, &boundary(), f, None, &r).unwrap() {
                WetThermalSupport::Limited(limit) => assert!(h <= limit, "h={h}, limit={limit}"),
                WetThermalSupport::NotApplicable => {}
                WetThermalSupport::Rejected => {
                    panic!("prospective fixture outside selected support")
                }
            }
            assert!(h <= cfl_limit(s, p).unwrap());
            assert!(h <= NativeGroundNumericalProfile::practical().proposal_cap_s);
        }
        fn no_material(
            pre: &NativeGroundState,
            post: &NativeGroundState,
            p: &NativeGroundParameters,
            r: &NativeGroundReceipt,
        ) {
            assert_eq!(pre.litter.total_water, post.litter.total_water);
            for (a, b) in pre.soil.iter().zip(&post.soil) {
                assert_eq!(a.total_water, b.total_water);
            }
            let l = &r.ledger;
            for x in [
                l.liquid_in,
                l.liquid_out,
                l.ice_in,
                l.ice_out,
                l.rain_mass_in,
                l.rain_energy_in,
                l.drain_mass_out,
                l.drain_energy_out,
                l.vapor_energy_in,
                l.vapor_energy_out,
                l.liquid_energy_in,
                l.liquid_energy_out,
                l.ice_energy_in,
                l.ice_energy_out,
                l.inward_snow_drain_mass,
                l.inward_snow_drain_energy,
            ] {
                assert_eq!(x, 0.);
            }
            let (t, w, i) = litter_inverse(
                post.litter.enthalpy.as_j_m2(),
                post.litter.liquid.as_kg_m2(),
                post.litter.ice.as_kg_m2(),
                p,
            )
            .unwrap();
            assert_eq!(post.litter.temperature.as_kelvin(), t);
            assert_eq!(post.litter.liquid.as_kg_m2(), w);
            assert_eq!(post.litter.ice.as_kg_m2(), i);
            closure(pre, post, p, r).unwrap();
        }
        fn checked_step(
            s: &NativeGroundState,
            p: &NativeGroundParameters,
            f: &NativeGroundForcing,
            h: f64,
        ) -> (NativeGroundState, NativeGroundReceipt) {
            support(s, p, f, h);
            let before = s.clone();
            let raw =
                elementary_with_rates(s, p, h, stage_rates(s, p, &boundary(), f, None).unwrap())
                    .unwrap();
            let saved = raw.clone();
            assert!(
                wet_thermal_candidate_certificate(s, &raw.0, p, &boundary(), f, None, h).unwrap()
            );
            assert_eq!(raw, saved);
            assert_eq!(*s, before);
            let actual = elementary(s, p, &boundary(), f, None, h).unwrap();
            let zero = hourly_rain(0., TF);
            assert_eq!(
                actual,
                elementary(s, p, &boundary(), f, Some(&zero), h).unwrap()
            );
            // The raw helper retains its construction placeholder for this
            // observer.  Recompute only the accepted-piece predicate, then
            // retain byte-for-byte equality of state and every arithmetic
            // receipt field.
            let mut expected = raw;
            expected.1.warm_zero_ice_witness = warm_zero_ice_piece(s, &expected.0, p).unwrap();
            assert_eq!(actual, expected);
            no_material(s, &actual.0, p, &actual.1);
            actual
        }
        fn fine(
            s: &NativeGroundState,
            p: &NativeGroundParameters,
            f: &NativeGroundForcing,
            h: f64,
        ) -> FineTrial {
            let first = checked_step(s, p, f, h * 0.5);
            let second = checked_step(&first.0, p, f, h * 0.5);
            let FineOutcome::Complete(result) = fine_probe(s, p, &boundary(), f, None, h).unwrap()
            else {
                panic!("physical fine pair not complete")
            };
            assert_eq!(result.half.state, first.0);
            assert_eq!(result.half.receipt, first.1);
            assert_eq!(result.end.state, second.0);
            assert_eq!(result.end.receipt, second.1);
            let zero = hourly_rain(0., TF);
            let FineOutcome::Complete(parity) =
                fine_probe(s, p, &boundary(), f, Some(&zero), h).unwrap()
            else {
                panic!("zero-rain fine pair")
            };
            assert_eq!(result.events, parity.events);
            assert_eq!(result.half.pieces, parity.half.pieces);
            assert_eq!(result.end.pieces, parity.end.pieces);
            let mut combined = result.half.receipt.clone();
            add(&mut combined, &result.end.receipt);
            no_material(s, &result.end.state, p, &combined);
            *result
        }
        fn localized(
            s: &NativeGroundState,
            p: &NativeGroundParameters,
            f: &NativeGroundForcing,
            h: f64,
            keys: &[NativeGroundEventKey],
        ) -> (f64, Box<FineTrial>) {
            let saved = s.clone();
            let Localized::Complete(t, result) =
                localize_boundary(s, p, &boundary(), f, None, h).unwrap()
            else {
                panic!("physical localization not complete")
            };
            assert!(t > 0. && t <= h);
            assert_eq!(*s, saved);
            let replay = fine(s, p, f, t);
            assert_eq!(result.events, replay.events);
            assert_eq!(result.half.pieces, replay.half.pieces);
            assert_eq!(result.end.pieces, replay.end.pieces);
            for key in keys {
                assert!(
                    result.events.contains(key),
                    "missing {key:?}; actual_events={:?}; localized_t={t:?}; upper={h:?}; litter_H={:?}; soil_T={:?}",
                    result.events,
                    result.end.state.litter.enthalpy,
                    result
                        .end
                        .state
                        .soil
                        .iter()
                        .map(|v| v.temperature.as_kelvin())
                        .collect::<Vec<_>>()
                );
            }
            if t > 1e-6 {
                let lower = fine(s, p, f, t - 1e-6);
                assert!(lower.events.is_empty(), "lower bracket contains event");
            }
            let zero = hourly_rain(0., TF);
            let Localized::Complete(zt, z) =
                localize_boundary(s, p, &boundary(), f, Some(&zero), h).unwrap()
            else {
                panic!("zero-rain localization")
            };
            assert_eq!(t, zt);
            assert_eq!(result.events, z.events);
            assert_eq!(result.half.pieces, z.half.pieces);
            assert_eq!(result.end.pieces, z.end.pieces);
            (t, result)
        }
        fn crossing(
            s: &NativeGroundState,
            p: &NativeGroundParameters,
            f: &NativeGroundForcing,
            j: usize,
        ) -> f64 {
            let r = stage_rates(s, p, &boundary(), f, None).unwrap();
            let rate = r.faces[j] - r.faces.get(j + 1).copied().unwrap_or(0.);
            assert!(rate < 0.);
            let t = (LF * s.soil[j].total_water.as_kg_m2() - s.soil[j].enthalpy.as_j_m2()) / rate;
            assert!(t > 0.);
            t
        }
        #[test]
        fn sc46_physical_top_crossing_both_halves_and_next_cold_route() {
            let (p, s) = column(272., 0.2, &[(TF + 1e-6, 20.), (TF, 20.)]);
            let f = interior(&s, &p);
            let tc = crossing(&s, &p, &f, 0);
            let key = NativeGroundEventKey::SoilFreezeTransition { layer: 0 };
            for (factor, first) in [(1.5, false), (2.5, true)] {
                let h = factor * tc;
                let pair = fine(&s, &p, &f, h);
                assert_eq!(pair.half.state.soil[0].temperature.as_kelvin() <= TF, first);
                assert!(pair.end.state.soil[0].temperature.as_kelvin() < TF);
                let journal = if first {
                    &pair.half.journal
                } else {
                    &pair.end.journal
                };
                assert!(journal.iter().any(|x| x.event_keys.contains(&key)));
                let (_, event) = localized(&s, &p, &f, h, std::slice::from_ref(&key));
                let end = &event.end.state;
                let rates = stage_rates(end, &p, &boundary(), &f, None).unwrap();
                assert_eq!(
                    wet_thermal_step_limit(end, &p, &boundary(), &f, None, &rates).unwrap(),
                    WetThermalSupport::NotApplicable
                );
                let after = checked_step(end, &p, &f, 0.25 * tc);
                assert!(!event_keys(end, &after.0, &p).contains(&key));
            }
        }
        #[test]
        fn sc46_physical_rounding_witnesses_preserve_candidate_and_receipt() {
            let (p, s) = column(272., 0.2, &[(TF + 1e-5, 1e-8)]);
            let f = interior(&s, &p);
            let tc = crossing(&s, &p, &f, 0);
            let upper = 1.5 * tc;
            let lower = next_up_nonnegative(next_up_nonnegative(next_up_nonnegative(upper)));
            for (h, negative) in [(upper, false), (lower, true)] {
                let raw = elementary_with_rates(
                    &s,
                    &p,
                    h,
                    stage_rates(&s, &p, &boundary(), &f, None).unwrap(),
                )
                .unwrap();
                let a = s.soil[0].enthalpy.as_j_m2();
                let b = raw.0.soil[0].enthalpy.as_j_m2();
                let boundary = LF * s.soil[0].total_water.as_kg_m2();
                let tau = h * (boundary - a) / (b - a);
                let rounded = a + (tau / h) * (b - a);
                assert_eq!(
                    rounded < boundary,
                    negative,
                    "h={h:?}, rounded={rounded:?}, boundary={boundary:?}"
                );
                assert_ne!(rounded, boundary);
                let capacity = p.soil_depth_m[0]
                    * (1. - p.soil_porosity[0])
                    * p.soil_solid_heat_capacity_j_m3_k[0]
                    + CW * s.soil[0].total_water.as_kg_m2();
                let inverse_t = soil_inverse(rounded, s.soil[0].total_water.as_kg_m2(), &p, 0)
                    .unwrap()
                    .0;
                eprintln!(
                    "SC46 physical roundoff: h={h:.17e}, negative={negative}, Hdeficit={:.17e}, C={capacity:.17e}, quotient={:.17e}, inverse_T={inverse_t:.17e}",
                    rounded - boundary,
                    (rounded - boundary) / capacity
                );
                let mut expected = raw;
                expected.1.warm_zero_ice_witness =
                    warm_zero_ice_piece(&s, &expected.0, &p).unwrap();
                assert_eq!(checked_step(&s, &p, &f, h), expected);
                fine(&s, &p, &f, h);
                localized(
                    &s,
                    &p,
                    &f,
                    h,
                    &[NativeGroundEventKey::SoilFreezeTransition { layer: 0 }],
                );
            }
        }
        #[test]
        fn sc46_physical_litter_first_refreshes_remainder_without_false_soil_event() {
            let (p, s) = column(TF - 0.01, 0.2, &[(TF + 1e-8, 20.)]);
            let mut f = interior(&s, &p);
            let tc = crossing(&s, &p, &f, 0);
            let r = stage_rates(&s, &p, &boundary(), &f, None).unwrap();
            let fl = -2. * s.litter.enthalpy.as_j_m2() / tc;
            f.lw_down_w_m2 = SIGMA * s.litter.temperature.as_kelvin().powi(4)
                + (fl + r.faces[0]) / boundary().emissivity;
            let raw = checked_step(&s, &p, &f, 1.5 * tc);
            assert!(raw.0.litter.enthalpy.as_j_m2() > 0.);
            assert!(raw.0.soil[0].temperature.as_kelvin() < TF);
            let (event_time, event) = localized(
                &s,
                &p,
                &f,
                1.5 * tc,
                &[NativeGroundEventKey::LitterFreezeTransition],
            );
            assert!(
                !event
                    .events
                    .contains(&NativeGroundEventKey::SoilFreezeTransition { layer: 0 })
            );
            let remaining = 1.5 * tc - event_time;
            assert!(remaining > 0.);
            let refreshed = stage_rates(&event.end.state, &p, &boundary(), &f, None).unwrap();
            assert_eq!(
                wet_thermal_step_limit(&event.end.state, &p, &boundary(), &f, None, &refreshed)
                    .unwrap(),
                WetThermalSupport::NotApplicable
            );
            let tail = fine(&event.end.state, &p, &f, remaining);
            assert!(
                tail.events.is_empty(),
                "plateau remainder must not commit the discarded cold-soil forecast"
            );
            assert!(tail.end.state.soil[0].temperature.as_kelvin() > TF);
            assert!(
                tail.half
                    .pieces
                    .iter()
                    .chain(&tail.end.pieces)
                    .all(|piece| piece.dt_s > 0. && piece.event_keys.is_empty())
            );
            let mut combined = event.half.receipt.clone();
            add(&mut combined, &event.end.receipt);
            add(&mut combined, &tail.half.receipt);
            add(&mut combined, &tail.end.receipt);
            no_material(&s, &tail.end.state, &p, &combined);
            eprintln!(
                "SC46 litter-first remainder: localized={event_time:.17e}, remainder={remaining:.17e}, soil_after_event={:.17e}, soil_after_remainder={:.17e}, later_events={:?}",
                event.end.state.soil[0].temperature.as_kelvin(),
                tail.end.state.soil[0].temperature.as_kelvin(),
                tail.events
            );
        }
        #[test]
        fn sc46_physical_r1_coarse_tie_is_not_a_fine_tie_diagnostic() {
            let (p, s) = column(TF - 0.01, 0.2, &[(TF + 1e-8, 20.)]);
            let mut f = interior(&s, &p);
            let tc = crossing(&s, &p, &f, 0);
            let r = stage_rates(&s, &p, &boundary(), &f, None).unwrap();
            f.lw_down_w_m2 = SIGMA * s.litter.temperature.as_kelvin().powi(4)
                + (-s.litter.enthalpy.as_j_m2() / tc + r.faces[0]) / boundary().emissivity;
            let pair = fine(&s, &p, &f, tc);
            assert!(pair.events.is_empty());
            eprintln!(
                "R1 fixed coarse tie: tc={tc:?} LW={:?} fine_litter_H={:?} fine_soil_T={:?}",
                f.lw_down_w_m2, pair.end.state.litter.enthalpy, pair.end.state.soil[0].temperature
            );
        }
        #[test]
        #[ignore = "Retained original prospective tie premise; execute explicitly as diagnostic expected failure, never acceptance"]
        fn sc46_physical_r1_original_tie_premise_expected_failure() {
            let (p, s) = column(TF - 0.01, 0.2, &[(TF + 1e-8, 20.)]);
            let mut f = interior(&s, &p);
            let tc = crossing(&s, &p, &f, 0);
            let r = stage_rates(&s, &p, &boundary(), &f, None).unwrap();
            f.lw_down_w_m2 = SIGMA * s.litter.temperature.as_kelvin().powi(4)
                + (-s.litter.enthalpy.as_j_m2() / tc + r.faces[0]) / boundary().emissivity;
            eprintln!(
                "Original R1 tie premise: tc={tc:?}, LW={:?}",
                f.lw_down_w_m2
            );
            localized(
                &s,
                &p,
                &f,
                1.5 * tc,
                &[
                    NativeGroundEventKey::LitterFreezeTransition,
                    NativeGroundEventKey::SoilFreezeTransition { layer: 0 },
                ],
            );
        }
        #[test]
        fn sc46_physical_r2_fine_and_localizer_simultaneous_litter_soil() {
            let (p, s) = column(TF - 0.01, 0.2, &[(TF + 1.238_471_889_443_802e-7, 20.)]);
            let mut f = interior(&s, &p);
            f.lw_down_w_m2 = 351.507_682_272_435_83;
            let keys = [
                NativeGroundEventKey::LitterFreezeTransition,
                NativeGroundEventKey::SoilFreezeTransition { layer: 0 },
            ];
            let pair = fine(&s, &p, &f, 1.);
            assert!(pair.half.state.litter.enthalpy.as_j_m2() < 0.);
            assert!(pair.half.state.soil[0].temperature.as_kelvin() > TF);
            assert_eq!(pair.events, keys);
            let (_, result) = localized(&s, &p, &f, 1., &keys);
            assert_eq!(result.events, keys);
            let coarse = checked_step(&s, &p, &f, 1.);
            let mut combined = pair.half.receipt.clone();
            add(&mut combined, &pair.end.receipt);
            assert!(
                lte(
                    &coarse.0,
                    &pair.end.state,
                    &p,
                    &coarse.1,
                    &combined,
                    NativeGroundNumericalProfile::practical()
                )
                .unwrap()
                    <= 1.
            );
        }
        #[test]
        fn sc46_physical_deeper_existing_route_and_boundary_row_exclusion() {
            let (p, s) = column(272., 0.2, &[(TF + 1e-6, 20.), (TF, 20.), (TF, 20.)]);
            let f = interior(&s, &p);
            let h = 1.5 * crossing(&s, &p, &f, 0);
            let mut conductances = Vec::new();
            for (j, soil) in s.soil.iter().enumerate() {
                let (w, i, _) = soil_phase(
                    soil.temperature.as_kelvin(),
                    soil.total_water.as_kg_m2(),
                    &p,
                    j,
                )
                .unwrap();
                conductances.push(k_soil(soil.temperature.as_kelvin(), w, i, &p, j).unwrap());
            }
            let top = 1. / (p.litter_depth_m / 0.1 + p.soil_depth_m[0] / conductances[0]);
            let internal = (0..2)
                .map(|j| {
                    1. / (p.soil_depth_m[j] / (2. * conductances[j])
                        + p.soil_depth_m[j + 1] / (2. * conductances[j + 1]))
                })
                .collect::<Vec<_>>();
            for j in 0..3 {
                let left = if j == 0 { top } else { internal[j - 1] };
                let right = internal.get(j).copied().unwrap_or(0.);
                let c = p.soil_depth_m[j]
                    * (1. - p.soil_porosity[j])
                    * p.soil_solid_heat_capacity_j_m3_k[j]
                    + CW * 20.;
                let weights = [1. - h * (left + right) / c, h * left / c, h * right / c];
                assert!(weights[0] >= 0.5);
                assert!(weights.iter().all(|w| *w >= 0.));
                assert!((weights.iter().sum::<f64>() - 1.).abs() < 1e-15);
            }
            let raw = checked_step(&s, &p, &f, h);
            assert!(raw.0.soil[0].temperature.as_kelvin() < TF);
            assert!(
                raw.0.soil[1..]
                    .iter()
                    .all(|v| v.temperature.as_kelvin() >= TF)
            );
            let (p, s) = column(272., 0.2, &[(TF - 1., 20.), (TF + 1e-6, 20.), (TF, 20.)]);
            let f = interior(&s, &p);
            let r = stage_rates(&s, &p, &boundary(), &f, None).unwrap();
            assert_eq!(
                wet_thermal_step_limit(&s, &p, &boundary(), &f, None, &r).unwrap(),
                WetThermalSupport::NotApplicable
            );
            let h = 1.5 * crossing(&s, &p, &f, 1);
            fine(&s, &p, &f, h);
            localized(
                &s,
                &p,
                &f,
                h,
                &[NativeGroundEventKey::SoilFreezeTransition { layer: 1 }],
            );
        }
        #[test]
        fn sc46_physical_soil_soil_grouped_tie_existing_route() {
            let (p, seed) = column(272., 0.2, &[(TF + 1e-6, 20.), (272., 20.), (TF, 20.)]);
            let f = interior(&seed, &p);
            let rates = stage_rates(&seed, &p, &boundary(), &f, None).unwrap();
            let kt = rates.faces[0] / (272. - seed.soil[0].temperature.as_kelvin());
            let ki = rates.faces[1] / (seed.soil[0].temperature.as_kelvin() - 272.);
            let a = ki * (TF - 272.);
            let b = kt * (TF - 272.) + a;
            let delta = 1e-6 * a / (kt * 1e-6 + b);
            let (p, s) = column(
                272.,
                0.2,
                &[(TF + 1e-6, 20.), (272., 20.), (TF + delta, 20.)],
            );
            let f = interior(&s, &p);
            let h = 1.5 * crossing(&s, &p, &f, 0);
            let (_, event) = localized(
                &s,
                &p,
                &f,
                h,
                &[
                    NativeGroundEventKey::SoilFreezeTransition { layer: 0 },
                    NativeGroundEventKey::SoilFreezeTransition { layer: 2 },
                ],
            );
            assert_eq!(
                event.events,
                vec![
                    NativeGroundEventKey::SoilFreezeTransition { layer: 0 },
                    NativeGroundEventKey::SoilFreezeTransition { layer: 2 }
                ]
            );
        }
        #[test]
        fn sc46_physical_exact_tf_direction_matrix_and_fresh_start() {
            for (frozen, direction) in [
                (true, -1),
                (true, 0),
                (true, 1),
                (false, -1),
                (false, 0),
                (false, 1),
            ] {
                let tl = if direction == 0 {
                    TF
                } else if frozen {
                    272.
                } else {
                    280.
                };
                let layers = if direction < 0 && !frozen {
                    vec![(TF, 20.), (250., 20.)]
                } else if direction > 0 && frozen {
                    vec![(TF, 20.), (280., 20.)]
                } else {
                    vec![(TF, 20.)]
                };
                let (p, mut s) = column(tl, 0.2, &layers);
                if frozen && direction == 0 {
                    s.litter.enthalpy = energy(0.).unwrap();
                    s.litter.liquid = mass(0.).unwrap();
                    s.litter.ice = mass(0.2).unwrap();
                }
                let mut f = interior(&s, &p);
                if direction == 0 {
                    let ta = TF + if frozen { -1. } else { 1. };
                    f.boundary_temperature = temp(ta).unwrap();
                    f.lw_down_w_m2 = SIGMA * ta.powi(4);
                }
                let r = stage_rates(&s, &p, &boundary(), &f, None).unwrap();
                let flux = r.faces[0] - r.faces.get(1).copied().unwrap_or(0.);
                assert_eq!(
                    flux.total_cmp(&0.),
                    match direction {
                        -1 => std::cmp::Ordering::Less,
                        0 => std::cmp::Ordering::Equal,
                        _ => std::cmp::Ordering::Greater,
                    }
                );
                let selected = wet_thermal_step_limit(&s, &p, &boundary(), &f, None, &r).unwrap();
                if direction < 0 {
                    assert_eq!(
                        selected,
                        if frozen {
                            WetThermalSupport::NotApplicable
                        } else {
                            WetThermalSupport::Rejected
                        }
                    );
                } else {
                    assert!(matches!(selected, WetThermalSupport::Limited(_)));
                    let next = checked_step(&s, &p, &f, 1e-4);
                    let next_rates = stage_rates(&next.0, &p, &boundary(), &f, None).unwrap();
                    let refreshed =
                        wet_thermal_step_limit(&next.0, &p, &boundary(), &f, None, &next_rates)
                            .unwrap();
                    if frozen && direction == 0 {
                        assert_eq!(refreshed, WetThermalSupport::NotApplicable);
                    }
                }
            }
        }
        fn norm(a: &NativeGroundState, b: &NativeGroundState) -> f64 {
            (a.litter.temperature.as_kelvin() - b.litter.temperature.as_kelvin())
                .abs()
                .max(
                    a.soil
                        .iter()
                        .zip(&b.soil)
                        .map(|(a, b)| (a.temperature.as_kelvin() - b.temperature.as_kelvin()).abs())
                        .fold(0., f64::max),
                )
        }
        #[test]
        fn sc46_physical_two_fresh_halves_both_sign_maxnorm() {
            let (p, origin) = column(272., 0.2, &[(280., 20.), (280., 20.)]);
            let f = interior(&origin, &p);
            let half = 0.125;
            for coordinate in 0..3 {
                let mut ends = Vec::new();
                let mut starts = Vec::new();
                let mut mids = Vec::new();
                for sign in [-1., 1.] {
                    let mut tl = 272.;
                    let mut ts = [280., 280.];
                    if coordinate == 0 {
                        tl += sign * 1e-6;
                    } else {
                        ts[coordinate - 1] += sign * 1e-6;
                    }
                    let (_, s) = column(tl, 0.2, &[(ts[0], 20.), (ts[1], 20.)]);
                    let first = checked_step(&s, &p, &f, half);
                    let second = checked_step(&first.0, &p, &f, half);
                    starts.push(s);
                    mids.push(first.0);
                    ends.push(second.0);
                }
                let initial = norm(&starts[0], &starts[1]);
                let first = norm(&mids[0], &mids[1]);
                let second = norm(&ends[0], &ends[1]);
                assert!(
                    first <= initial + 1e-12,
                    "coordinate={coordinate} first={first} initial={initial}"
                );
                assert!(
                    second <= initial + 1e-12,
                    "coordinate={coordinate} composed={second} initial={initial}"
                );
            }
        }
        #[test]
        fn sc46_physical_ice_deadband_endpoints_outside_and_exclusions() {
            let (p, s) = column(272., 0.2, &[(280., 20.)]);
            let qi = qsat(272., boundary().pressure_pa, true).unwrap();
            let a = 0.5 * (1. - (std::f64::consts::PI * 0.2 / (120. * p.litter_depth_m)).cos());
            let lower = a * qi;
            for q in [lower, qi] {
                let f = forcing(272., q);
                let r = stage_rates(&s, &p, &boundary(), &f, None).unwrap();
                assert_eq!(r.el, 0.);
                assert_eq!(r.ei, 0.);
                assert!(matches!(
                    wet_thermal_step_limit(&s, &p, &boundary(), &f, None, &r).unwrap(),
                    WetThermalSupport::Limited(_)
                ));
            }
            for q in [next_down_nonnegative(lower), next_up_nonnegative(qi)] {
                let f = forcing(272., q);
                let r = stage_rates(&s, &p, &boundary(), &f, None).unwrap();
                assert_ne!(r.ei, 0.);
                assert_eq!(
                    wet_thermal_step_limit(&s, &p, &boundary(), &f, None, &r).unwrap(),
                    WetThermalSupport::NotApplicable
                );
                let end = elementary(&s, &p, &boundary(), &f, None, 1e-6).unwrap();
                closure(&s, &end.0, &p, &end.1).unwrap();
            }
            for capacity in [false, true] {
                let m = if capacity {
                    120. * p.litter_depth_m
                } else {
                    0.
                };
                let (_, mut value) = column(272., m, &[(280., 20.)]);
                if capacity {
                    value.litter.capacity_state = NativeGroundCapacityState::CapacityActive;
                }
                let f = forcing(272., if capacity { qi } else { qi * 0.5 });
                let r = stage_rates(&value, &p, &boundary(), &f, None).unwrap();
                assert_eq!(
                    wet_thermal_step_limit(&value, &p, &boundary(), &f, None, &r).unwrap(),
                    WetThermalSupport::NotApplicable
                );
            }
        }
        #[test]
        fn sc46_physical_selected_failure_no_fallback_and_public_rollback() {
            let (p, s) = column(272., 0.2, &[(280., 20.)]);
            let upper = qsat(272., boundary().pressure_pa, true).unwrap();
            let mut f = forcing(250., next_down_nonnegative(upper));
            let h = 0.1;
            support(&s, &p, &f, h);
            let raw = elementary_with_rates(
                &s,
                &p,
                h,
                stage_rates(&s, &p, &boundary(), &f, None).unwrap(),
            )
            .unwrap();
            let saved = raw.clone();
            assert!(
                !wet_thermal_candidate_certificate(&s, &raw.0, &p, &boundary(), &f, None, h)
                    .unwrap()
            );
            assert_eq!(raw, saved);
            assert!(matches!(
                elementary(&s, &p, &boundary(), &f, None, h),
                Err(TrialFailure::NumericalSupportLimited)
            ));
            assert!(matches!(
                fine_probe(&s, &p, &boundary(), &f, None, h).unwrap(),
                FineOutcome::NumericalSupportLimited { .. }
            ));
            let mut state = s.clone();
            let mut trace = Vec::new();
            let result = advance_native_ground(
                &mut state,
                &p,
                &boundary(),
                &f,
                &interval(),
                h,
                Some(&mut trace),
            );
            assert!(
                matches!(result, Err(NativeGroundError::Numerical(_))),
                "{result:?}"
            );
            assert_eq!(state, s);
            assert!(trace.is_empty());
            f.lw_down_w_m2 = f64::NAN;
            assert!(matches!(
                elementary(&s, &p, &boundary(), &f, None, h),
                Err(TrialFailure::Guard(NativeGroundError::Numerical(
                    "surface flux domain"
                )))
            ));
            let before = state.clone();
            assert!(
                advance_native_ground(
                    &mut state,
                    &p,
                    &boundary(),
                    &f,
                    &interval(),
                    h,
                    Some(&mut trace)
                )
                .is_err()
            );
            assert_eq!(state, before);
            assert!(trace.is_empty());
        }
        #[test]
        fn sc46_physical_above_selected_ceiling_rejects_unchanged() {
            let (p, s) = column(272., 0.2, &[(280., 20.)]);
            let f = interior(&s, &p);
            let r = stage_rates(&s, &p, &boundary(), &f, None).unwrap();
            let WetThermalSupport::Limited(limit) =
                wet_thermal_step_limit(&s, &p, &boundary(), &f, None, &r).unwrap()
            else {
                panic!("selected fixture")
            };
            let original = s.clone();
            assert!(matches!(
                elementary(&s, &p, &boundary(), &f, None, next_up_nonnegative(limit)),
                Err(TrialFailure::NumericalSupportLimited)
            ));
            assert_eq!(s, original);
        }
    }
}
