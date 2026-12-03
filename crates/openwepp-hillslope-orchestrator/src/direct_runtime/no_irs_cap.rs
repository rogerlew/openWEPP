//! Narrow no-IRS predicate; this module never constructs numerical baseline fin.
use super::{
    DirectCanopyInterceptionInputs, DirectCanopyInterceptionState, DirectDayFrame,
    DirectEvapotranspirationComputeInputs, DirectLaneFrame, DirectPublicationDayInput,
    DirectRunFrame, DirectRunIdentity, DirectRuntimeError, DirectSnowCouplingInputs,
    DirectSubsurfaceLayerState, DirectTransferBuffers, DirectWaterBalanceCadence,
    WB11_ZERO_THRESHOLD, compute_direct_canopy_interception,
    direct_canopy_interception_plant_capacity_m, sum_nonnegative_direct_m,
    validate_direct_pmet_capture_inputs, validate_finite, validate_nonnegative_direct_m,
};
use openwepp_input_contract::parsers::management::{ManagementParseOutput, YearlyScenarioData};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectNoIrsDiscoveryMode {
    DirectRunfile,
    LegacyDiscovery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectNoIrsInterceptionBiomassMode {
    CompatibilityVdmt,
    BaselineIdatTlive,
}

/// Concrete intake facts, collected by the runner after strict v1 parsing.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNoIrsRunAudit {
    pub schema: String,
    pub source_path: PathBuf,
    pub discovery_mode: DirectNoIrsDiscoveryMode,
    pub resolved_binding_ids: Vec<String>,
    pub irrigation_paths: [(PathBuf, bool); 2],
    pub climate_itemp: i32,
    pub cadence: DirectWaterBalanceCadence,
    pub interception_biomass_mode: DirectNoIrsInterceptionBiomassMode,
}

/// Validated input scope, not a numerical fin or a claim about other v1 runs.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNoIrsRunScope {
    audit: DirectNoIrsRunAudit,
}

impl DirectNoIrsRunScope {
    pub fn validate(
        audit: DirectNoIrsRunAudit,
        management: &ManagementParseOutput,
    ) -> Result<Option<Self>, DirectRuntimeError> {
        if audit.schema != "openwepp-hillslope-runfile-v1"
            || audit.source_path.as_os_str().is_empty()
        {
            return Err(invalid("no_irs.intake_identity"));
        }
        for ((path, _), expected) in audit
            .irrigation_paths
            .iter()
            .zip(["irrigation_depletion.txt", "irrigation_fixeddate.ifd"])
        {
            if path.file_name().and_then(|name| name.to_str()) != Some(expected) {
                return Err(invalid("no_irs.irrigation_path_audit"));
            }
        }
        if audit.discovery_mode != DirectNoIrsDiscoveryMode::DirectRunfile
            || audit.climate_itemp != 1
            || !matches!(
                audit.cadence,
                DirectWaterBalanceCadence::Daily | DirectWaterBalanceCadence::Hourly
            )
            || audit.irrigation_paths.iter().any(|(_, present)| *present)
            || audit
                .resolved_binding_ids
                .iter()
                .any(|id| matches!(id.as_str(), "irrigation_depletion" | "irrigation_fixeddate"))
            || management.topology_count != 1
            || !management.registries.contours.is_empty()
            || management.registries.yearlies.iter().any(
                |year| matches!(&year.data, YearlyScenarioData::Cropland(data) if data.conset != 0),
            )
        {
            return Ok(None);
        }
        Ok(Some(Self { audit }))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct BoundNoIrsScope {
    generation: u64,
    identity: DirectRunIdentity,
    scope: DirectNoIrsRunScope,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct NoIrsDayContext {
    bound: BoundNoIrsScope,
    day_index: usize,
    prior_pmet_day: Option<usize>,
    pmet_cleanup_completed: bool,
    proof: Option<Box<DirectNoIrsCapProof>>,
    strict_v1_source_receipt: Option<Box<DirectStrictV1SourceReceipt>>,
}

/// Sealed current-source predicate, minted only against a configured run frame.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectNoIrsCapProof {
    bound: BoundNoIrsScope,
    day_index: usize,
    lane_index: usize,
    prior_pmet_day: usize,
    snow: Box<DirectSnowCouplingInputs>,
    liquid_handoff_m: f64,
    active: bool,
    strict_zero_k: bool,
}

impl DirectNoIrsCapProof {
    /// Test-diagnostic access to the already selected branch. This never
    /// reconstructs the predicate or changes proof custody.
    #[must_use]
    pub const fn diagnostic_decision(&self) -> bool {
        self.active
    }

    /// Test-diagnostic access to the already selected strict branch. This
    /// exposes no operands and never reconstructs or alters the predicate.
    #[must_use]
    pub const fn strict_v1_diagnostic_decision(&self) -> Option<bool> {
        if self.strict_zero_k {
            Some(self.active)
        } else {
            None
        }
    }
}

/// Opaque identity for the two actual Daily producers.  It is minted from the
/// configured frame, never from a numerical canopy/ET payload.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectStrictV1DayBinding {
    bound: BoundNoIrsScope,
    day_index: usize,
    lane_index: usize,
}

#[derive(Debug)]
pub enum DirectSourceCaptureError<E> {
    Producer(E),
    Runtime(DirectRuntimeError),
}

/// Canonical WB15 result plus a source-audited producer identity. The receipt
/// remains private: callers may use the canonical result but cannot mint one.
pub struct DirectStrictV1Wb15Computation {
    state: DirectCanopyInterceptionState,
    inputs: DirectCanopyInterceptionInputs,
    plant_capacity_k64: f64,
    plant_capacity_k32: f32,
    binding: DirectStrictV1DayBinding,
}

#[derive(Clone, Debug, PartialEq)]
struct DirectStrictV1PmetReceipt {
    pmet: super::DirectEvapotranspirationPmetInputs,
    residue_mass_snapshot_day: usize,
    residue_mass_bits: u64,
    residue_interception_bits: u64,
    leaf_area_index_bits: u64,
    canopy_cover_fraction_bits: u64,
    canopy_height_bits: u64,
    et_demand_bits: u64,
}

/// Actual PMET producer result plus a private immutable-payload receipt.
/// Mutable growth/stage ET fields are intentionally not part of that receipt.
pub struct DirectStrictV1PmetComputation {
    inputs: DirectEvapotranspirationComputeInputs,
    receipt: DirectStrictV1PmetReceipt,
    binding: DirectStrictV1DayBinding,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct DirectStrictV1SourceReceipt {
    binding: DirectStrictV1DayBinding,
    wb15_inputs: DirectCanopyInterceptionInputs,
    wb15_state: DirectCanopyInterceptionState,
    plant_capacity_k64_bits: u64,
    plant_capacity_k32_bits: u32,
    pmet: DirectStrictV1PmetReceipt,
}

impl DirectStrictV1Wb15Computation {
    #[must_use]
    pub const fn state(&self) -> DirectCanopyInterceptionState {
        self.state
    }

    #[must_use]
    pub const fn inputs(&self) -> DirectCanopyInterceptionInputs {
        self.inputs
    }

    #[must_use]
    pub const fn plant_capacity_k64(&self) -> f64 {
        self.plant_capacity_k64
    }
    #[must_use]
    pub const fn plant_capacity_k32(&self) -> f32 {
        self.plant_capacity_k32
    }
}

impl DirectStrictV1DayBinding {
    #[must_use]
    pub const fn day_index(&self) -> usize {
        self.day_index
    }
    #[must_use]
    pub const fn lane_index(&self) -> usize {
        self.lane_index
    }
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.bound.generation
    }
}

impl DirectStrictV1PmetComputation {
    #[must_use]
    pub fn inputs(&self) -> &DirectEvapotranspirationComputeInputs {
        &self.inputs
    }
}
impl DirectRunFrame {
    pub fn strict_v1_day_binding(
        &self,
        day_index: usize,
        lane_index: usize,
    ) -> Result<Option<DirectStrictV1DayBinding>, DirectRuntimeError> {
        let Some(bound) = self.no_irs_scope.as_deref() else {
            return Ok(None);
        };
        if bound.identity != self.identity {
            return Err(invalid("no_irs.strict_v1_binding_identity"));
        }
        if bound.scope.audit.cadence != DirectWaterBalanceCadence::Daily {
            return Err(invalid("no_irs.strict_v1_binding_cadence"));
        }
        if bound.scope.audit.interception_biomass_mode
            != DirectNoIrsInterceptionBiomassMode::BaselineIdatTlive
        {
            return Err(invalid("no_irs.strict_v1_binding_mode"));
        }
        if self.identity.lane_count != 1
            || self.lanes.len() != 1
            || self.lanes[0].lane_id != 1
            || self.lanes[0].upstream_lane_id != 0
            || self.lanes[0].downstream_lane_id != 0
        {
            return Err(invalid("no_irs.strict_v1_binding_topology"));
        }
        if lane_index != 0 || day_index >= self.identity.day_count {
            return Err(invalid("no_irs.strict_v1_binding_day_lane"));
        }
        Ok(Some(DirectStrictV1DayBinding {
            bound: bound.clone(),
            day_index,
            lane_index,
        }))
    }
}
#[allow(clippy::cast_possible_truncation)] // Required independent pinned REAL*4 evaluation.
pub fn compute_strict_v1_wb15<E>(
    binding: &DirectStrictV1DayBinding,
    producer: impl FnOnce() -> Result<DirectCanopyInterceptionInputs, E>,
) -> Result<DirectStrictV1Wb15Computation, DirectSourceCaptureError<E>> {
    let inputs = producer().map_err(DirectSourceCaptureError::Producer)?;
    let state =
        compute_direct_canopy_interception(inputs).map_err(DirectSourceCaptureError::Runtime)?;
    // This mirrors the complete IDAT plant-only capacity arithmetic in each
    // representation. It is retained at the actual WB15 boundary, not
    // reconstructed from interception or aliased to TLIVE.
    let plant_capacity_k64 = direct_canopy_interception_plant_capacity_m(inputs)
        .map_err(DirectSourceCaptureError::Runtime)?;
    let livems32 =
        ((inputs.interception_live_biomass_kg_m2 as f32) * 10_000.0_f32).min(8_000.0_f32);
    let plant_capacity_k32 = (inputs.canopy_cover_fraction as f32)
        * (0.000_627_f32 * livems32 - 3.733_49e-8_f32 * livems32 * livems32)
        / 1_000.0_f32;
    if !plant_capacity_k64.is_finite() || !plant_capacity_k32.is_finite() {
        return Err(DirectSourceCaptureError::Runtime(invalid(
            "no_irs.strict_v1_wb15_capacity",
        )));
    }
    Ok(DirectStrictV1Wb15Computation {
        state,
        inputs,
        plant_capacity_k64,
        plant_capacity_k32,
        binding: binding.clone(),
    })
}
pub fn capture_strict_v1_pmet<E>(
    binding: &DirectStrictV1DayBinding,
    producer: impl FnOnce() -> Result<DirectEvapotranspirationComputeInputs, E>,
) -> Result<DirectStrictV1PmetComputation, DirectSourceCaptureError<E>> {
    let inputs = producer().map_err(DirectSourceCaptureError::Producer)?;
    validate_direct_pmet_capture_inputs(&inputs).map_err(DirectSourceCaptureError::Runtime)?;
    let Some(pmet) = inputs.pmet else {
        return Err(DirectSourceCaptureError::Runtime(invalid(
            "no_irs.strict_v1_pmet_payload",
        )));
    };
    if inputs.pmet_compute.is_some() || inputs.residue_mass_snapshot_day != Some(binding.day_index)
    {
        return Err(DirectSourceCaptureError::Runtime(invalid(
            "no_irs.strict_v1_pmet_payload",
        )));
    }
    Ok(DirectStrictV1PmetComputation {
        receipt: DirectStrictV1PmetReceipt {
            pmet,
            residue_mass_snapshot_day: binding.day_index,
            et_demand_bits: inputs.et_demand_m.to_bits(),
            residue_mass_bits: inputs.residue_mass_kg_m2.to_bits(),
            residue_interception_bits: inputs.residue_interception_m.to_bits(),
            leaf_area_index_bits: inputs.leaf_area_index.to_bits(),
            canopy_cover_fraction_bits: inputs.canopy_cover_fraction.to_bits(),
            canopy_height_bits: inputs.canopy_height_m.to_bits(),
        },
        inputs,
        binding: binding.clone(),
    })
}

impl DirectPublicationDayInput {
    /// Joins the two independently captured actual producers.  This is the
    /// only place their opaque identities become a publication-day receipt.
    /// It deliberately compares only PMET fields that are immutable after the
    /// producer; the ordinary ET pipeline owns later stage/growth projection.
    #[allow(clippy::needless_pass_by_value)] // Consuming opaque computations prevents raw receipt reuse.
    pub fn bind_strict_v1_zero_k_sources(
        &mut self,
        binding: DirectStrictV1DayBinding,
        wb15: DirectStrictV1Wb15Computation,
        pmet: DirectStrictV1PmetComputation,
    ) -> Result<f64, DirectRuntimeError> {
        self.strict_v1_source_receipt = None;
        if binding != wb15.binding
            || binding != pmet.binding
            || self.interception_m.to_bits() != wb15.state.interception_m.to_bits()
            || wb15.inputs.interception_live_biomass_kg_m2.to_bits() != 0.0_f64.to_bits()
            || wb15.plant_capacity_k64.to_bits() != 0.0_f64.to_bits()
            || wb15.plant_capacity_k32.to_bits() != 0.0_f32.to_bits()
        {
            return Err(invalid("no_irs.strict_v1_source_identity"));
        }
        let Some(actual_et) = self.evapotranspiration_compute_inputs.as_ref() else {
            return Err(invalid("no_irs.strict_v1_missing_pmet"));
        };
        if actual_et.pmet.is_none() {
            return Err(invalid("no_irs.strict_v1_pmet_payload"));
        }
        if actual_et.pmet_compute.is_some()
            || actual_et.residue_mass_snapshot_day != Some(binding.day_index)
            || !strict_receipt_matches_initial_et(actual_et, &pmet.receipt)
            || pmet.receipt.residue_mass_snapshot_day != binding.day_index
        {
            return Err(invalid("no_irs.strict_v1_pmet_payload"));
        }
        self.strict_v1_source_receipt = Some(Box::new(DirectStrictV1SourceReceipt {
            binding,
            wb15_inputs: wb15.inputs,
            wb15_state: wb15.state,
            plant_capacity_k64_bits: wb15.plant_capacity_k64.to_bits(),
            plant_capacity_k32_bits: wb15.plant_capacity_k32.to_bits(),
            pmet: pmet.receipt,
        }));
        Ok(actual_et.et_demand_m)
    }
}

fn same_pmet_bits(
    left: super::DirectEvapotranspirationPmetInputs,
    right: super::DirectEvapotranspirationPmetInputs,
) -> bool {
    left.soil_evaporation_m.to_bits() == right.soil_evaporation_m.to_bits()
        && left.plant_transpiration_m.to_bits() == right.plant_transpiration_m.to_bits()
        && left.soil_evaporation_storage_return_m.to_bits()
            == right.soil_evaporation_storage_return_m.to_bits()
}

fn invalid(field: &'static str) -> DirectRuntimeError {
    DirectRuntimeError::DirectDomainViolation { field }
}

static NEXT_SCOPE_GENERATION: AtomicU64 = AtomicU64::new(1);

impl DirectRunFrame {
    pub fn configure_no_irs_scope(
        &mut self,
        scope: DirectNoIrsRunScope,
    ) -> Result<(), DirectRuntimeError> {
        if self.no_irs_scope.is_some()
            || self
                .lanes
                .iter()
                .any(|lane| lane.last_successful_pmet_day.is_some())
            || self.identity.lane_count != 1
            || self.lanes.len() != 1
            || self.lanes[0].lane_id != 1
            || self.lanes[0].upstream_lane_id != 0
            || self.lanes[0].downstream_lane_id != 0
        {
            return Err(invalid("no_irs.run_topology_or_reconfiguration"));
        }
        let generation = NEXT_SCOPE_GENERATION
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                value.checked_add(1)
            })
            .map_err(|_| invalid("no_irs.run_generation_exhausted"))?;
        self.no_irs_scope = Some(Box::new(BoundNoIrsScope {
            generation,
            identity: self.identity,
            scope,
        }));
        Ok(())
    }
}

pub(super) fn day_context(
    frame: &DirectRunFrame,
    lane: &DirectLaneFrame,
    day_index: usize,
) -> Option<Box<NoIrsDayContext>> {
    frame.no_irs_scope.as_deref().map(|bound| {
        Box::new(NoIrsDayContext {
            bound: bound.clone(),
            day_index,
            prior_pmet_day: lane.last_successful_pmet_day,
            proof: None,
            strict_v1_source_receipt: None,
            pmet_cleanup_completed: false,
        })
    })
}

impl DirectPublicationDayInput {
    pub fn bind_no_irs_cap_source(
        &mut self,
        frame: &DirectRunFrame,
        day_index: usize,
        lane_index: usize,
    ) -> Result<(), DirectRuntimeError> {
        self.no_irs_cap_proof = None;
        let Some(bound) = frame.no_irs_scope.as_deref() else {
            return Ok(());
        };
        let strict_zero_k = bound.scope.audit.interception_biomass_mode
            == DirectNoIrsInterceptionBiomassMode::BaselineIdatTlive;
        if strict_zero_k != self.strict_v1_source_receipt.is_some() {
            return Err(invalid("no_irs.strict_v1_source_receipt_mode"));
        }
        if bound.identity != frame.identity
            || frame.identity.lane_count != 1
            || lane_index != 0
            || day_index >= frame.identity.day_count
            || frame.lanes.len() != 1
        {
            return Err(invalid("no_irs.run_day_lane"));
        }
        let lane = &frame.lanes[0];
        if lane.upstream_lane_id != 0 || lane.downstream_lane_id != 0 || lane.lane_id != 1 {
            return Err(invalid("no_irs.topology"));
        }
        let Some(prior_day) = lane.last_successful_pmet_day else {
            return Ok(());
        };
        if prior_day.checked_add(1) != Some(day_index) {
            return Ok(());
        }
        let (Some(snow), Some(et), Some(perc), Some(liquid)) = (
            self.snow_coupling_inputs.as_ref(),
            self.evapotranspiration_compute_inputs.as_ref(),
            self.percolation_inputs.as_ref(),
            self.liquid_input_inputs.as_ref(),
        ) else {
            return Ok(());
        };
        if !actual_pmet(et)
            || et.residue_mass_snapshot_day != Some(day_index)
            || perc.water_balance_cadence != bound.scope.audit.cadence
            || !zero_transfers(&lane.transfer)?
        {
            return Ok(());
        }
        let cap = if strict_zero_k && snow.post_winter_rain_m != 0.0 {
            strict_zero_k_source_cap(snow, self.interception_m, liquid.liquid_input_handoff_m)?
        } else {
            source_cap(snow, self.interception_m, liquid.liquid_input_handoff_m)?
        };
        if let Some(active) = cap {
            self.no_irs_cap_proof = Some(Box::new(DirectNoIrsCapProof {
                bound: bound.clone(),
                day_index,
                lane_index,
                prior_pmet_day: prior_day,
                snow: Box::new(snow.clone()),
                liquid_handoff_m: liquid.liquid_input_handoff_m,
                active,
                strict_zero_k: strict_zero_k && snow.post_winter_rain_m != 0.0,
            }));
        }
        Ok(())
    }
}

pub(super) fn actual_pmet(et: &DirectEvapotranspirationComputeInputs) -> bool {
    et.pmet_compute.is_some() || et.pmet.is_some()
}

fn zero_transfers(transfer: &DirectTransferBuffers) -> Result<bool, DirectRuntimeError> {
    let mut zero = true;
    for value in transfer
        .surface_carry_m
        .iter()
        .chain(&transfer.lateral_carry_m)
        .chain([&transfer.upstream_flow_m, &transfer.subsurface_input_m])
    {
        validate_nonnegative_direct_m("no_irs.upstream_supply_m", *value)?;
        zero &= *value == 0.0;
    }
    Ok(zero)
}

fn source_cap(
    snow: &DirectSnowCouplingInputs,
    interception: f64,
    liquid: f64,
) -> Result<Option<bool>, DirectRuntimeError> {
    snow.mass_transition_ledgers
        .validate()
        .map_err(DirectRuntimeError::SnowMassTransitionLedger)?;
    let melt = snow
        .mass_transition_ledgers
        .solid_to_liquid()
        .liquid_handoff_m;
    validate_nonnegative_direct_m("no_irs.post_winter_rain_m", snow.post_winter_rain_m)?;
    validate_nonnegative_direct_m("no_irs.interception_m", interception)?;
    validate_nonnegative_direct_m("no_irs.liquid_handoff_m", liquid)?;
    let hourly =
        sum_nonnegative_direct_m("no_irs.hourly_routed_melt_m", &snow.hourly_routed_melt_m)?;
    if (hourly - melt).abs() > WB11_ZERO_THRESHOLD {
        return Err(invalid("no_irs.hourly_melt_closure"));
    }
    let cap = melt_cap(melt)?;
    if snow.post_winter_rain_m != 0.0 || interception != 0.0 {
        return Ok(None);
    }
    if (liquid - melt).abs() > WB11_ZERO_THRESHOLD {
        return Err(invalid("no_irs.liquid_melt_closure"));
    }
    // Closure tolerance cannot decide a strict branch near either threshold.
    // All representations must establish the same predicate independently.
    if cap != melt_cap(liquid)? || cap != melt_cap(hourly)? {
        return Ok(None);
    }
    Ok(cap)
}

fn strict_zero_k_source_cap(
    snow: &DirectSnowCouplingInputs,
    interception: f64,
    liquid: f64,
) -> Result<Option<bool>, DirectRuntimeError> {
    snow.mass_transition_ledgers
        .validate()
        .map_err(DirectRuntimeError::SnowMassTransitionLedger)?;
    let rain = snow.post_winter_rain_m;
    let melt = snow
        .mass_transition_ledgers
        .solid_to_liquid()
        .liquid_handoff_m;
    validate_nonnegative_direct_m("no_irs.strict_zero_k_rain_m", rain)?;
    validate_nonnegative_direct_m("no_irs.strict_zero_k_melt_m", melt)?;
    validate_nonnegative_direct_m("no_irs.strict_zero_k_interception_m", interception)?;
    validate_nonnegative_direct_m("no_irs.strict_zero_k_liquid_m", liquid)?;
    let hourly = sum_nonnegative_direct_m(
        "no_irs.strict_zero_k_hourly_routed_melt_m",
        &snow.hourly_routed_melt_m,
    )?;
    if (hourly - melt).abs() > WB11_ZERO_THRESHOLD {
        return Err(invalid("no_irs.strict_zero_k_hourly_melt_closure"));
    }
    if interception.to_bits() != 0.0_f64.to_bits() {
        return Err(invalid("no_irs.strict_zero_k_plant_interception"));
    }
    let expected_liquid = (rain - interception) + melt;
    if liquid.to_bits() != expected_liquid.to_bits() {
        return Err(invalid("no_irs.strict_zero_k_liquid_handoff"));
    }
    let ledger_inactive = strict_zero_k_inactive_threshold(rain, melt)?;
    let hourly_inactive = strict_zero_k_inactive_threshold(rain, hourly)?;
    // A tolerance-closed melt ledger does not decide a strict threshold
    // branch. Both independent producer representations must prove inactive.
    if ledger_inactive != hourly_inactive {
        return Ok(None);
    }
    if ledger_inactive {
        Ok(Some(false))
    } else {
        Ok(None)
    }
}

#[allow(clippy::cast_possible_truncation)] // Required independent pinned REAL*4 threshold.
fn strict_zero_k_inactive_threshold(rain: f64, melt: f64) -> Result<bool, DirectRuntimeError> {
    let u64 = (rain + 1.0e-8_f64) + melt;
    let u32 = ((rain as f32) + 1.0e-8_f32) + (melt as f32);
    if !u64.is_finite() || !u32.is_finite() {
        return Err(invalid("no_irs.strict_zero_k_threshold"));
    }
    Ok(u64 <= 1.0e-6_f64 && u32 <= 1.0e-6_f32)
}

impl DirectDayFrame {
    pub(super) fn accept_strict_v1_source_receipt(
        &mut self,
        receipt: Option<Box<DirectStrictV1SourceReceipt>>,
    ) -> Result<(), DirectRuntimeError> {
        let Some(context) = self.no_irs_context.as_deref() else {
            return receipt
                .is_none()
                .then_some(())
                .ok_or_else(|| invalid("no_irs.strict_v1_missing_run_scope"));
        };
        let strict_zero_k = context.bound.scope.audit.interception_biomass_mode
            == DirectNoIrsInterceptionBiomassMode::BaselineIdatTlive;
        if strict_zero_k != receipt.is_some() {
            return Err(invalid("no_irs.strict_v1_source_receipt_mode"));
        }
        if let Some(receipt) = receipt.as_deref()
            && (receipt.binding.bound != context.bound
                || receipt.binding.day_index != context.day_index
                || receipt.binding.lane_index != self.lane_index
                || receipt
                    .wb15_inputs
                    .interception_live_biomass_kg_m2
                    .to_bits()
                    != 0.0_f64.to_bits()
                || receipt.plant_capacity_k64_bits != 0.0_f64.to_bits()
                || receipt.plant_capacity_k32_bits != 0.0_f32.to_bits())
        {
            return Err(invalid("no_irs.strict_v1_stale_source_receipt"));
        }
        if let Some(receipt) = receipt.as_deref() {
            validate_direct_pmet_capture_inputs(&self.evapotranspiration_compute_inputs)?;
            if !strict_receipt_matches_initial_et(
                &self.evapotranspiration_compute_inputs,
                &receipt.pmet,
            ) {
                return Err(invalid("no_irs.strict_v1_stale_source_receipt"));
            }
        }
        let Some(context) = self.no_irs_context.as_mut() else {
            return Err(invalid("no_irs.strict_v1_missing_run_scope"));
        };
        context.strict_v1_source_receipt = receipt;
        Ok(())
    }

    pub(super) fn record_no_irs_pmet_cleanup(&mut self) {
        if let Some(context) = self.no_irs_context.as_mut() {
            let strict_receipt_valid =
                context
                    .strict_v1_source_receipt
                    .as_deref()
                    .is_none_or(|receipt| {
                        self.interception_m.to_bits() == receipt.wb15_state.interception_m.to_bits()
                            && self
                                .evapotranspiration_compute_inputs
                                .pmet_compute
                                .is_none()
                            && self
                                .evapotranspiration_compute_inputs
                                .residue_mass_snapshot_day
                                == Some(receipt.pmet.residue_mass_snapshot_day)
                            && self
                                .evapotranspiration_compute_inputs
                                .residue_mass_kg_m2
                                .to_bits()
                                == receipt.pmet.residue_mass_bits
                            && self
                                .evapotranspiration_compute_inputs
                                .residue_interception_m
                                .to_bits()
                                == receipt.pmet.residue_interception_bits
                            && self.evapotranspiration_compute_inputs.et_demand_m.to_bits()
                                == receipt.pmet.et_demand_bits
                            && self
                                .evapotranspiration_compute_inputs
                                .pmet
                                .is_some_and(|pmet| same_pmet_bits(pmet, receipt.pmet.pmet))
                    });
            context.pmet_cleanup_completed = strict_receipt_valid
                && actual_pmet(&self.evapotranspiration_compute_inputs)
                && self.percolation_inputs.water_balance_cadence
                    == context.bound.scope.audit.cadence
                && self.evapotranspiration_surface.residue_interception_after_m == 0.0;
        }
    }

    pub(super) fn no_irs_pmet_cleanup_complete(&self) -> bool {
        self.no_irs_context.as_deref().is_some_and(|context| {
            context.pmet_cleanup_completed
                && context.day_index == self.day_index
                && context.bound.identity == self.identity
        })
    }

    /// Test-diagnostic access to the recorded cleanup status; no validation
    /// or receipt state is recomputed through this surface.
    #[must_use]
    pub fn strict_v1_diagnostic_pmet_cleanup_complete(&self) -> Option<bool> {
        self.no_irs_context.as_deref().and_then(|context| {
            (context.bound.scope.audit.interception_biomass_mode
                == DirectNoIrsInterceptionBiomassMode::BaselineIdatTlive)
                .then_some(context.pmet_cleanup_completed)
        })
    }

    pub(super) fn accept_no_irs_proof(
        &mut self,
        proof: Option<Box<DirectNoIrsCapProof>>,
    ) -> Result<(), DirectRuntimeError> {
        if let Some(context) = self.no_irs_context.as_mut() {
            context.proof = proof;
        } else if proof.is_some() {
            return Err(invalid("no_irs.missing_run_scope"));
        }
        self.validated_no_irs_cap()?;
        Ok(())
    }

    fn validated_no_irs_cap(&self) -> Result<Option<bool>, DirectRuntimeError> {
        let Some(context) = self.no_irs_context.as_deref() else {
            return Ok(None);
        };
        let Some(proof) = context.proof.as_deref() else {
            return Ok(None);
        };
        if context.bound.scope.audit.interception_biomass_mode
            == DirectNoIrsInterceptionBiomassMode::BaselineIdatTlive
        {
            let Some(receipt) = context.strict_v1_source_receipt.as_deref() else {
                return Err(invalid("no_irs.strict_v1_missing_source_receipt"));
            };
            validate_direct_pmet_capture_inputs(&self.evapotranspiration_compute_inputs)?;
            if !strict_receipt_matches_frame(self, receipt) {
                return Err(invalid("no_irs.strict_v1_stale_source_receipt"));
            }
        }
        if context.bound != proof.bound
            || context.bound.identity != self.identity
            || context.day_index != self.day_index
            || proof.day_index != self.day_index
            || proof.lane_index != self.lane_index
            || self.lane_index != 0
            || context.prior_pmet_day != Some(proof.prior_pmet_day)
            || proof.prior_pmet_day.checked_add(1) != Some(self.day_index)
            || !actual_pmet(&self.evapotranspiration_compute_inputs)
            || self
                .evapotranspiration_compute_inputs
                .residue_mass_snapshot_day
                != Some(self.day_index)
            || self.percolation_inputs.water_balance_cadence != context.bound.scope.audit.cadence
            || *proof.snow != self.snow_coupling_inputs
            || proof.liquid_handoff_m.to_bits()
                != self.liquid_input_inputs.liquid_input_handoff_m.to_bits()
            || !zero_transfers(&self.transfer)?
        {
            return Err(invalid("no_irs.stale_or_conflicted_proof"));
        }
        let source = if proof.strict_zero_k {
            if context.strict_v1_source_receipt.is_none() {
                return Err(invalid("no_irs.strict_zero_k_missing_receipt"));
            }
            strict_zero_k_source_cap(
                &self.snow_coupling_inputs,
                self.interception_m,
                self.liquid_input_inputs.liquid_input_handoff_m,
            )?
        } else {
            source_cap(
                &self.snow_coupling_inputs,
                self.interception_m,
                self.liquid_input_inputs.liquid_input_handoff_m,
            )?
        };
        if source != Some(proof.active) {
            return Err(invalid("no_irs.source_predicate"));
        }
        Ok(Some(proof.active))
    }

    pub(super) fn apply_cap_with_custody(
        &self,
        layers: &mut [DirectSubsurfaceLayerState],
    ) -> Result<(), DirectRuntimeError> {
        let proven = self.validated_no_irs_cap()?;
        if let Some(fin) = self.evapotranspiration_compute_inputs.baseline_fin {
            validate_finite("no_irs.baseline_fin", fin.metres())?;
            if proven.is_some_and(|active| active != (fin.metres() > 1e-6)) {
                return Err(invalid("no_irs.conflicting_fin"));
            }
        }
        if let Some(active) = proven {
            return super::evapotranspiration::apply_post_et_upper_limit_redistribution(
                layers, active,
            );
        }
        super::evapotranspiration::apply_upper_limit_with_selector(
            layers,
            self.evapotranspiration_compute_inputs.baseline_fin,
        )
    }
}

fn strict_receipt_matches_frame(
    frame: &DirectDayFrame,
    receipt: &DirectStrictV1SourceReceipt,
) -> bool {
    frame.interception_m.to_bits() == receipt.wb15_state.interception_m.to_bits()
        && frame
            .evapotranspiration_compute_inputs
            .pmet_compute
            .is_none()
        && frame
            .evapotranspiration_compute_inputs
            .residue_mass_snapshot_day
            == Some(receipt.pmet.residue_mass_snapshot_day)
        && frame
            .evapotranspiration_compute_inputs
            .residue_mass_kg_m2
            .to_bits()
            == receipt.pmet.residue_mass_bits
        && frame
            .evapotranspiration_compute_inputs
            .residue_interception_m
            .to_bits()
            == receipt.pmet.residue_interception_bits
        && frame
            .evapotranspiration_compute_inputs
            .et_demand_m
            .to_bits()
            == receipt.pmet.et_demand_bits
        && frame
            .evapotranspiration_compute_inputs
            .pmet
            .is_some_and(|pmet| same_pmet_bits(pmet, receipt.pmet.pmet))
}

fn strict_receipt_matches_initial_et(
    et: &DirectEvapotranspirationComputeInputs,
    receipt: &DirectStrictV1PmetReceipt,
) -> bool {
    et.pmet_compute.is_none()
        && et.residue_mass_snapshot_day == Some(receipt.residue_mass_snapshot_day)
        && et.residue_mass_kg_m2.to_bits() == receipt.residue_mass_bits
        && et.residue_interception_m.to_bits() == receipt.residue_interception_bits
        && et.et_demand_m.to_bits() == receipt.et_demand_bits
        && et.leaf_area_index.to_bits() == receipt.leaf_area_index_bits
        && et.canopy_cover_fraction.to_bits() == receipt.canopy_cover_fraction_bits
        && et.canopy_height_m.to_bits() == receipt.canopy_height_bits
        && et
            .pmet
            .is_some_and(|pmet| same_pmet_bits(pmet, receipt.pmet))
}

#[allow(clippy::cast_possible_truncation)] // Deliberate comparison with pinned baseline REAL*4.
fn melt_cap(melt_m: f64) -> Result<Option<bool>, DirectRuntimeError> {
    validate_nonnegative_direct_m("no_irs.routed_melt_m", melt_m)?;
    let real4 = melt_m as f32;
    if melt_m > 1e-4 || real4 > 1e-4_f32 {
        return Ok(None);
    }
    if melt_m + 1e-8 <= 1e-6 && real4 + 1e-8_f32 <= 1e-6_f32 {
        return Ok(Some(false));
    }
    Ok((melt_m > 1e-6 && real4 > 1e-6_f32).then_some(true))
}

#[cfg(test)]
mod tests {
    use super::super::{
        DirectEvapotranspirationPmetInputs, DirectExecutorMode, DirectFrameExecutor,
        DirectLiquidInputInputs, DirectPercolationInputs, DirectPublicationCalendarDay,
        DirectPublicationRunMetadata, DirectSnowLiquidDispositionLedger,
        DirectSnowMassTransitionLedgers, DirectSnowSolidToLiquidLedger, DirectSnowStage3Outcome,
        DirectWb14HyetographInterval, DirectWb14InfiltrationProducerInputs,
    };
    use super::*;

    #[test]
    fn no_irs_cap_conservative_thresholds_and_invalid_domains() {
        assert_eq!(melt_cap(0.0).unwrap(), Some(false));
        assert_eq!(melt_cap(1.030_444_645_596e-5).unwrap(), Some(true));
        for value in [
            1e-6,
            f64::from_bits(1e-6_f64.to_bits() + 1),
            f64::from_bits(1e-4_f64.to_bits() + 1),
            0.01,
        ] {
            assert_eq!(melt_cap(value).unwrap(), None, "{value}");
        }
        assert_eq!(melt_cap(1e-4).unwrap(), Some(true));
        assert!(melt_cap(-1.0).is_err());
        assert!(melt_cap(f64::NAN).is_err());
        assert!(melt_cap(f64::INFINITY).is_err());
    }
    #[test]
    fn no_irs_inactive_upper_bound_includes_tiny_melt_and_preserves_uncertainty() {
        for value in [0.0, 1e-12, 1.498_476_3e-10, 9.9e-7] {
            assert_eq!(melt_cap(value).unwrap(), Some(false), "{value}");
        }
        assert_eq!(
            melt_cap(f64::from_bits(9.9e-7_f64.to_bits() + 1)).unwrap(),
            None
        );
        assert_eq!(melt_cap(1e-6).unwrap(), None);
    }

    #[test]
    fn strict_zero_k_threshold_requires_dual_representation_and_exact_handoff() {
        let mut snow = DirectSnowCouplingInputs::zero();
        snow.post_winter_rain_m = 9.8e-7;
        *snow.mass_transition_ledgers = DirectSnowMassTransitionLedgers::default();
        assert_eq!(
            strict_zero_k_source_cap(&snow, 0.0, 9.8e-7).unwrap(),
            Some(false)
        );
        assert!(strict_zero_k_source_cap(&snow, 0.0, 0.0).is_err());
        assert!(strict_zero_k_source_cap(&snow, -0.0, 9.8e-7).is_err());
        snow.post_winter_rain_m = 1.0e-6;
        assert_eq!(strict_zero_k_source_cap(&snow, 0.0, 1.0e-6).unwrap(), None);
    }

    #[test]
    fn canopy_cutoff_preserves_compatibility_positive_zero_against_negative_zero_rain() {
        let state = compute_direct_canopy_interception(DirectCanopyInterceptionInputs {
            hyetograph_rainfall_m: -0.0,
            interception_rainfall_input_m: -0.0,
            canopy_cover_fraction: 0.0,
            leaf_area_index: 0.0,
            interception_live_biomass_kg_m2: 0.0,
        })
        .unwrap();
        assert_eq!(state.interception_m.to_bits(), 0.0_f64.to_bits());

        let ordinary_zero_capacity =
            compute_direct_canopy_interception(DirectCanopyInterceptionInputs {
                hyetograph_rainfall_m: -0.0,
                interception_rainfall_input_m: -0.0,
                canopy_cover_fraction: 0.5,
                leaf_area_index: 1.0,
                interception_live_biomass_kg_m2: 0.0,
            })
            .unwrap();
        assert_eq!(
            ordinary_zero_capacity.interception_m.to_bits(),
            0.0_f64.min(-0.0).to_bits(),
            "non-cutoff zero capacity retains the original rainfall minimum"
        );
    }

    fn management() -> ManagementParseOutput {
        openwepp_input_contract::parsers::management::parse_management_from_path(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../tests/fixtures/disturbed_burn/forest_high_severity_loam/p313.man"
            ),
            openwepp_input_contract::parsers::management::ParseMode::Compatibility,
        )
        .unwrap()
    }

    fn audit() -> DirectNoIrsRunAudit {
        DirectNoIrsRunAudit {
            schema: "openwepp-hillslope-runfile-v1".into(),
            source_path: "p313.run.toml".into(),
            discovery_mode: DirectNoIrsDiscoveryMode::DirectRunfile,
            resolved_binding_ids: vec!["pmetpara".into()],
            irrigation_paths: [
                ("irrigation_depletion.txt".into(), false),
                ("irrigation_fixeddate.ifd".into(), false),
            ],
            climate_itemp: 1,
            cadence: DirectWaterBalanceCadence::Hourly,
            interception_biomass_mode: DirectNoIrsInterceptionBiomassMode::CompatibilityVdmt,
        }
    }

    fn frame() -> DirectRunFrame {
        let mut frame =
            DirectRunFrame::skeleton(DirectRunIdentity::new(7, 313, 1, 3).unwrap()).unwrap();
        frame
            .configure_no_irs_scope(
                DirectNoIrsRunScope::validate(audit(), &management())
                    .unwrap()
                    .unwrap(),
            )
            .unwrap();
        frame
    }

    fn strict_frame() -> DirectRunFrame {
        let mut audit = audit();
        audit.cadence = DirectWaterBalanceCadence::Daily;
        audit.interception_biomass_mode = DirectNoIrsInterceptionBiomassMode::BaselineIdatTlive;
        let mut frame =
            DirectRunFrame::skeleton(DirectRunIdentity::new(7, 313, 1, 3).unwrap()).unwrap();
        frame
            .configure_no_irs_scope(
                DirectNoIrsRunScope::validate(audit, &management())
                    .unwrap()
                    .unwrap(),
            )
            .unwrap();
        frame
    }

    fn strict_pmet(day: usize) -> DirectEvapotranspirationComputeInputs {
        let mut inputs = DirectEvapotranspirationComputeInputs::zero();
        inputs.et_demand_m = 0.001;
        inputs.residue_mass_snapshot_day = Some(day);
        inputs.pmet = Some(DirectEvapotranspirationPmetInputs {
            soil_evaporation_m: 0.0002,
            plant_transpiration_m: 0.0008,
            soil_evaporation_storage_return_m: 0.0,
        });
        inputs
    }

    fn strict_input(
        frame: &mut DirectRunFrame,
        day: usize,
        rain: f64,
        melt: f64,
    ) -> DirectPublicationDayInput {
        frame.lanes[0].last_successful_pmet_day = day.checked_sub(1);
        let binding = frame.strict_v1_day_binding(day, 0).unwrap().unwrap();
        let canopy = DirectCanopyInterceptionInputs {
            hyetograph_rainfall_m: rain,
            interception_rainfall_input_m: rain,
            canopy_cover_fraction: 0.5,
            leaf_area_index: 2.0,
            interception_live_biomass_kg_m2: 0.0,
        };
        let wb15 = compute_strict_v1_wb15(&binding, || Ok::<_, ()>(canopy)).unwrap();
        let pmet = capture_strict_v1_pmet(&binding, || Ok::<_, ()>(strict_pmet(day))).unwrap();
        let mut result = input(melt, day);
        result
            .percolation_inputs
            .as_mut()
            .unwrap()
            .water_balance_cadence = DirectWaterBalanceCadence::Daily;
        result
            .snow_coupling_inputs
            .as_mut()
            .unwrap()
            .post_winter_rain_m = rain;
        result
            .liquid_input_inputs
            .as_mut()
            .unwrap()
            .liquid_input_handoff_m = rain + melt;
        result.interception_m = wb15.state().interception_m;
        result.evapotranspiration_compute_inputs = Some(pmet.inputs().clone());
        result
            .bind_strict_v1_zero_k_sources(binding, wb15, pmet)
            .unwrap();
        result.bind_no_irs_cap_source(frame, day, 0).unwrap();
        result
    }

    fn strict_day(frame: &mut DirectRunFrame, day: usize, rain: f64, melt: f64) -> DirectDayFrame {
        let input = strict_input(frame, day, rain, melt);
        let mut result = frame.seed_day_frame(0, day).unwrap();
        DirectFrameExecutor::apply_publication_day_input(&mut result, &input).unwrap();
        result
    }

    #[test]
    fn strict_v1_callbacks_bind_only_audited_daily_producer_payloads() {
        assert!(frame().strict_v1_day_binding(1, 0).is_err());
        let frame = strict_frame();
        let binding = frame.strict_v1_day_binding(1, 0).unwrap().unwrap();
        let canopy = DirectCanopyInterceptionInputs {
            hyetograph_rainfall_m: 0.002,
            interception_rainfall_input_m: 0.002,
            canopy_cover_fraction: 0.5,
            leaf_area_index: 2.0,
            interception_live_biomass_kg_m2: 0.0,
        };
        let wb15 = compute_strict_v1_wb15(&binding, || Ok::<_, ()>(canopy)).unwrap();
        assert_eq!(wb15.plant_capacity_k64.to_bits(), 0.0_f64.to_bits());
        assert_eq!(wb15.plant_capacity_k32.to_bits(), 0.0_f32.to_bits());

        let pmet = capture_strict_v1_pmet(&binding, || Ok::<_, ()>(strict_pmet(1))).unwrap();
        let mut day = DirectPublicationDayInput::calendar_only(DirectPublicationCalendarDay {
            year: 2026,
            julian_day: 2,
            month: 1,
            day_of_month: 2,
            water_year: 2026,
        });
        day.interception_m = wb15.state().interception_m;
        let mut stale = pmet.inputs().clone();
        stale.pmet.as_mut().unwrap().plant_transpiration_m = -0.0;
        day.evapotranspiration_compute_inputs = Some(stale);
        assert!(
            day.bind_strict_v1_zero_k_sources(binding.clone(), wb15, pmet)
                .is_err()
        );

        let invalid = capture_strict_v1_pmet(&binding, || {
            let mut inputs = strict_pmet(1);
            inputs.pmet.as_mut().unwrap().plant_transpiration_m = f64::NAN;
            Ok::<_, ()>(inputs)
        });
        assert!(matches!(invalid, Err(DirectSourceCaptureError::Runtime(_))));

        assert!(matches!(
            capture_strict_v1_pmet(
                &binding,
                || Err::<DirectEvapotranspirationComputeInputs, _>("producer")
            ),
            Err(DirectSourceCaptureError::Producer("producer"))
        ));
        let residue_nan = capture_strict_v1_pmet(&binding, || {
            let mut inputs = strict_pmet(1);
            inputs.residue_mass_kg_m2 = f64::NAN;
            Ok::<_, ()>(inputs)
        });
        assert!(matches!(
            residue_nan,
            Err(DirectSourceCaptureError::Runtime(_))
        ));
        let residue_negative = capture_strict_v1_pmet(&binding, || {
            let mut inputs = strict_pmet(1);
            inputs.residue_interception_m = -1.0;
            Ok::<_, ()>(inputs)
        });
        assert!(matches!(
            residue_negative,
            Err(DirectSourceCaptureError::Runtime(_))
        ));
        let nonzero = DirectCanopyInterceptionInputs {
            interception_live_biomass_kg_m2: 0.1,
            ..canopy
        };
        let nonzero_wb15 = compute_strict_v1_wb15(&binding, || Ok::<_, ()>(nonzero)).unwrap();
        let pmet = capture_strict_v1_pmet(&binding, || Ok::<_, ()>(strict_pmet(1))).unwrap();
        day.interception_m = nonzero_wb15.state().interception_m;
        day.evapotranspiration_compute_inputs = Some(pmet.inputs().clone());
        assert!(
            day.bind_strict_v1_zero_k_sources(binding, nonzero_wb15, pmet)
                .is_err()
        );
        let binding = frame.strict_v1_day_binding(1, 0).unwrap().unwrap();
        let wb15 = compute_strict_v1_wb15(&binding, || Ok::<_, ()>(canopy)).unwrap();
        let pmet = capture_strict_v1_pmet(&binding, || Ok::<_, ()>(strict_pmet(1))).unwrap();
        day.interception_m = wb15.state().interception_m;
        let mut canopy_tampered = pmet.inputs().clone();
        canopy_tampered.leaf_area_index = 99.0;
        day.evapotranspiration_compute_inputs = Some(canopy_tampered);
        assert!(
            day.bind_strict_v1_zero_k_sources(binding, wb15, pmet)
                .is_err()
        );
    }

    #[test]
    fn strict_v1_receipt_is_required_and_revalidated_at_acceptance_and_consumption() {
        let mut frame = strict_frame();
        let mut missing = input(0.0, 1);
        missing
            .percolation_inputs
            .as_mut()
            .unwrap()
            .water_balance_cadence = DirectWaterBalanceCadence::Daily;
        missing.evapotranspiration_compute_inputs = Some(strict_pmet(1));
        let mut missing_day = frame.seed_day_frame(0, 1).unwrap();
        assert!(
            DirectFrameExecutor::apply_publication_day_input(&mut missing_day, &missing).is_err()
        );

        let mut tampered = strict_input(&mut frame, 1, 9.8e-7, 0.0);
        tampered
            .evapotranspiration_compute_inputs
            .as_mut()
            .unwrap()
            .pmet
            .as_mut()
            .unwrap()
            .soil_evaporation_m = 0.0003;
        let mut day = frame.seed_day_frame(0, 1).unwrap();
        assert!(DirectFrameExecutor::apply_publication_day_input(&mut day, &tampered).is_err());

        let mut day = strict_day(&mut frame, 1, 9.8e-7, 0.0);
        day.evapotranspiration_compute_inputs.residue_interception_m = 0.0001;
        day.record_no_irs_pmet_cleanup();
        assert!(!day.no_irs_pmet_cleanup_complete());
        assert!(day.validated_no_irs_cap().is_err());
    }

    #[test]
    fn strict_v1_initial_canopy_is_sealed_but_late_growth_projection_is_allowed() {
        let mut frame = strict_frame();
        let mut input = strict_input(&mut frame, 1, 9.8e-7, 0.0);
        input
            .evapotranspiration_compute_inputs
            .as_mut()
            .unwrap()
            .canopy_height_m = 3.0;
        let mut rejected = frame.seed_day_frame(0, 1).unwrap();
        assert!(DirectFrameExecutor::apply_publication_day_input(&mut rejected, &input).is_err());

        let mut accepted = strict_day(&mut frame, 1, 9.8e-7, 0.0);
        accepted.evapotranspiration_compute_inputs.leaf_area_index = 4.0;
        accepted
            .evapotranspiration_compute_inputs
            .canopy_cover_fraction = 0.75;
        accepted.evapotranspiration_compute_inputs.canopy_height_m = 3.0;
        accepted.record_no_irs_pmet_cleanup();
        assert!(accepted.no_irs_pmet_cleanup_complete());
        assert_eq!(accepted.validated_no_irs_cap().unwrap(), Some(false));
    }

    #[test]
    fn strict_v1_binding_rejects_replay_day_lane_and_scope_variants() {
        let mut first = strict_frame();
        let input = strict_input(&mut first, 1, 9.8e-7, 0.0);
        let mut replay = strict_frame();
        replay.lanes[0].last_successful_pmet_day = Some(0);
        let mut day = replay.seed_day_frame(0, 1).unwrap();
        assert!(DirectFrameExecutor::apply_publication_day_input(&mut day, &input).is_err());

        let mut frame = strict_frame();
        let mut wrong_day = strict_input(&mut frame, 1, 9.8e-7, 0.0);
        wrong_day
            .strict_v1_source_receipt
            .as_mut()
            .unwrap()
            .binding
            .day_index = 2;
        let mut day = frame.seed_day_frame(0, 1).unwrap();
        assert!(DirectFrameExecutor::apply_publication_day_input(&mut day, &wrong_day).is_err());
        let mut wrong_lane = strict_input(&mut frame, 1, 9.8e-7, 0.0);
        wrong_lane
            .strict_v1_source_receipt
            .as_mut()
            .unwrap()
            .binding
            .lane_index = 1;
        let mut day = frame.seed_day_frame(0, 1).unwrap();
        assert!(DirectFrameExecutor::apply_publication_day_input(&mut day, &wrong_lane).is_err());
    }

    #[test]
    fn strict_v1_binding_admission_rejects_cadence_mode_and_topology() {
        let mut cadence = strict_frame();
        cadence.no_irs_scope.as_mut().unwrap().scope.audit.cadence =
            DirectWaterBalanceCadence::Hourly;
        assert!(cadence.strict_v1_day_binding(1, 0).is_err());

        let mut mode = strict_frame();
        mode.no_irs_scope
            .as_mut()
            .unwrap()
            .scope
            .audit
            .interception_biomass_mode = DirectNoIrsInterceptionBiomassMode::CompatibilityVdmt;
        assert!(mode.strict_v1_day_binding(1, 0).is_err());

        let mut topology = strict_frame();
        topology.lanes[0].downstream_lane_id = 1;
        assert!(topology.strict_v1_day_binding(1, 0).is_err());
    }

    #[test]
    fn strict_v1_thresholds_keep_representation_and_zero_rain_rules_distinct() {
        let disagreement = 9.900_000_000_000_003e-7;
        assert!(!strict_zero_k_inactive_threshold(disagreement, 0.0).unwrap());
        assert!(strict_zero_k_inactive_threshold(f64::MAX, 0.0).is_err());
        assert!(strict_zero_k_inactive_threshold(3.0e38, 3.0e38).is_err());
        assert_eq!(
            strict_zero_k_source_cap(&DirectSnowCouplingInputs::zero(), 0.0, 0.0).unwrap(),
            Some(false)
        );
        let mut source_disagreement = input(0.0, 1).snow_coupling_inputs.unwrap();
        source_disagreement.post_winter_rain_m = 9.899_995e-7;
        source_disagreement.hourly_routed_melt_m[7] = 1.0e-12;
        assert_eq!(
            strict_zero_k_source_cap(&source_disagreement, 0.0, 9.899_995e-7).unwrap(),
            None
        );
        let mut frame = strict_frame();
        let active = strict_input(&mut frame, 1, 0.0, 1e-5);
        assert_eq!(
            active.no_irs_cap_proof.as_deref().map(|proof| proof.active),
            Some(true)
        );
        let unknown = strict_input(&mut frame, 1, 0.0, 0.006_127_975_461_352_157);
        assert!(unknown.no_irs_cap_proof.is_none());
    }

    #[test]
    fn strict_v1_cleanup_commits_only_after_a_successful_day_transaction() {
        let mut frame = strict_frame();
        let mut day = strict_day(&mut frame, 1, 9.8e-7, 0.0);
        day.run_r4m_percolation_span().unwrap();
        day.run_r4n_surface_et_span().unwrap();
        assert!(day.no_irs_pmet_cleanup_complete());
        let mut failed = day.clone();
        failed.storage_reconciliation.storage_reconciled_m = f64::NAN;
        assert!(frame.commit_day_frame(&failed).is_err());
        assert_eq!(frame.lanes[0].last_successful_pmet_day, Some(0));
        frame.commit_day_frame(&day).unwrap();
        assert_eq!(frame.lanes[0].last_successful_pmet_day, Some(1));
    }

    fn input(melt: f64, day: usize) -> DirectPublicationDayInput {
        let mut input = DirectPublicationDayInput::calendar_only(DirectPublicationCalendarDay {
            year: 2026,
            julian_day: 2,
            month: 1,
            day_of_month: 2,
            water_year: 2026,
        });
        let mut snow = DirectSnowCouplingInputs::zero();
        snow.mass_transition_ledgers = Box::new(
            DirectSnowMassTransitionLedgers::try_from_parts(
                DirectSnowSolidToLiquidLedger {
                    raw_signed_melt_m: melt,
                    redistributed_positive_melt_m: melt,
                    snowpack_swe_loss_m: melt,
                    rain_released_m: 0.0,
                    liquid_handoff_m: melt,
                },
                DirectSnowLiquidDispositionLedger::default(),
                DirectSnowStage3Outcome::default(),
            )
            .unwrap(),
        );
        snow.hourly_routed_melt_m[7] = melt;
        input.snow_coupling_inputs = Some(snow);
        input.liquid_input_inputs = Some(DirectLiquidInputInputs {
            liquid_input_handoff_m: melt,
        });
        let mut et = DirectEvapotranspirationComputeInputs::zero();
        et.residue_mass_snapshot_day = Some(day);
        et.pmet = Some(DirectEvapotranspirationPmetInputs {
            soil_evaporation_m: 0.0,
            plant_transpiration_m: 0.0,
            soil_evaporation_storage_return_m: 0.0,
        });
        input.evapotranspiration_compute_inputs = Some(et);
        let mut perc = DirectPercolationInputs::neutral();
        perc.water_balance_cadence = DirectWaterBalanceCadence::Hourly;
        input.percolation_inputs = Some(perc);
        input
    }

    #[test]
    fn no_irs_scope_excludes_irrigation_modes_contour_and_multiple_ofes() {
        let man = management();
        assert!(
            DirectNoIrsRunScope::validate(audit(), &man)
                .unwrap()
                .is_some()
        );
        for index in 0..2 {
            let mut audit = audit();
            audit.irrigation_paths[index].1 = true;
            assert!(
                DirectNoIrsRunScope::validate(audit, &man)
                    .unwrap()
                    .is_none()
            );
        }
        for binding in ["irrigation_depletion", "irrigation_fixeddate"] {
            let mut audit = audit();
            audit.resolved_binding_ids.push(binding.into());
            assert!(
                DirectNoIrsRunScope::validate(audit, &man)
                    .unwrap()
                    .is_none()
            );
        }
        let mut legacy = audit();
        legacy.discovery_mode = DirectNoIrsDiscoveryMode::LegacyDiscovery;
        assert!(
            DirectNoIrsRunScope::validate(legacy, &man)
                .unwrap()
                .is_none()
        );
        let mut daily = audit();
        daily.cadence = DirectWaterBalanceCadence::Daily;
        assert!(
            DirectNoIrsRunScope::validate(daily, &man)
                .unwrap()
                .is_some()
        );
        let mut storm = audit();
        storm.climate_itemp = 2;
        assert!(
            DirectNoIrsRunScope::validate(storm, &man)
                .unwrap()
                .is_none()
        );
        let mut multiple = man.clone();
        multiple.topology_count = 2;
        assert!(
            DirectNoIrsRunScope::validate(audit(), &multiple)
                .unwrap()
                .is_none()
        );
        let mut contour = man;
        for yearly in &mut contour.registries.yearlies {
            if let YearlyScenarioData::Cropland(data) = &mut yearly.data {
                data.conset = 1;
            }
        }
        assert!(
            DirectNoIrsRunScope::validate(audit(), &contour)
                .unwrap()
                .is_none()
        );
        let mut malformed = audit();
        malformed.schema = "v2".into();
        assert!(DirectNoIrsRunScope::validate(malformed, &management()).is_err());
    }

    #[test]
    fn no_irs_proof_requires_prior_pmet_and_exact_current_source_custody() {
        let mut frame = frame();
        let mut input = input(1e-5, 1);
        input.bind_no_irs_cap_source(&frame, 1, 0).unwrap();
        assert!(input.no_irs_cap_proof.is_none());
        // Test-only committed-state setup; production can set this only at commit.
        frame.lanes[0].last_successful_pmet_day = Some(0);
        input.bind_no_irs_cap_source(&frame, 1, 0).unwrap();
        assert!(input.no_irs_cap_proof.is_some());
        let mut day = frame.seed_day_frame(0, 1).unwrap();
        DirectFrameExecutor::apply_publication_day_input(&mut day, &input).unwrap();
        assert_eq!(day.validated_no_irs_cap().unwrap(), Some(true));
        for mutation in 0..7 {
            let mut changed = day.clone();
            match mutation {
                0 => changed.identity.run_id += 1,
                1 => changed.day_index += 1,
                2 => changed.lane_index += 1,
                3 => changed.snow_coupling_inputs.hourly_routed_melt_m[7] *= 2.0,
                4 => changed.evapotranspiration_compute_inputs.pmet = None,
                5 => changed.transfer.surface_carry_m[0] = 0.001,
                _ => changed.interception_m = 1e-6,
            }
            assert!(
                changed.validated_no_irs_cap().is_err(),
                "mutation {mutation}"
            );
        }
        let mut unbound = DirectDayFrame::seed(frame.identity, 0, 1).unwrap();
        assert!(DirectFrameExecutor::apply_publication_day_input(&mut unbound, &input).is_err());
        let mut pt = input.clone();
        pt.evapotranspiration_compute_inputs.as_mut().unwrap().pmet = None;
        pt.bind_no_irs_cap_source(&frame, 1, 0).unwrap();
        assert!(pt.no_irs_cap_proof.is_none());
    }

    #[test]
    fn no_irs_source_checks_rain_and_ledger_sum_without_bit_equality() {
        let mut frame = frame();
        frame.lanes[0].last_successful_pmet_day = Some(0);
        let mut daily = input(1e-5, 1);
        daily
            .snow_coupling_inputs
            .as_mut()
            .unwrap()
            .hourly_routed_melt_m[7] += 1e-18;
        daily.bind_no_irs_cap_source(&frame, 1, 0).unwrap();
        assert!(daily.no_irs_cap_proof.is_some());
        daily
            .snow_coupling_inputs
            .as_mut()
            .unwrap()
            .post_winter_rain_m = 0.002;
        daily.interception_m = 0.002;
        daily.bind_no_irs_cap_source(&frame, 1, 0).unwrap();
        assert!(
            daily.no_irs_cap_proof.is_none(),
            "zero net rain does not prove no IRS"
        );
        daily
            .snow_coupling_inputs
            .as_mut()
            .unwrap()
            .hourly_routed_melt_m[7] = 0.001;
        assert!(daily.bind_no_irs_cap_source(&frame, 1, 0).is_err());
        assert!(daily.no_irs_cap_proof.is_none());
    }

    #[test]
    fn no_irs_threshold_disagreement_within_closure_tolerance_stays_unknown() {
        for (ledger, liquid) in [(1e-6 + 1e-13, 1e-6 - 1e-13), (1e-4 - 1e-13, 1e-4 + 1e-13)] {
            let input = input(ledger, 1);
            let snow = input.snow_coupling_inputs.unwrap();
            assert_eq!(source_cap(&snow, 0.0, liquid).unwrap(), None);
        }
        let mut input = input(1e-4 - 1e-13, 1);
        let snow = input.snow_coupling_inputs.as_mut().unwrap();
        snow.hourly_routed_melt_m[7] = 1e-4 + 1e-13;
        assert_eq!(source_cap(snow, 0.0, 1e-4 - 1e-13).unwrap(), None);
    }

    #[test]
    fn no_irs_equal_public_identity_cannot_replay_between_run_instances() {
        let mut first = frame();
        first.lanes[0].last_successful_pmet_day = Some(0);
        let mut second = frame();
        second.lanes[0].last_successful_pmet_day = Some(0);
        assert_eq!(first.identity, second.identity);
        let mut input = input(1e-5, 1);
        input.bind_no_irs_cap_source(&first, 1, 0).unwrap();
        let mut day = second.seed_day_frame(0, 1).unwrap();
        assert!(DirectFrameExecutor::apply_publication_day_input(&mut day, &input).is_err());
    }

    /// Measures sealed-proof custody costs, not completed simulation days.
    #[test]
    #[ignore = "explicit frozen release proof cost measurement only"]
    #[allow(clippy::assertions_on_constants)]
    fn no_irs_fixed_release_proof_cost() {
        assert!(!cfg!(debug_assertions), "release build required");
        for (cadence, calls, scenario) in [
            (DirectWaterBalanceCadence::Daily, 1, "daily_proof_cap"),
            (DirectWaterBalanceCadence::Hourly, 24, "hourly_24_cap"),
        ] {
            let mut audit = audit();
            audit.cadence = cadence;
            let mut frame =
                DirectRunFrame::skeleton(DirectRunIdentity::new(9, 313, 1, 3).unwrap()).unwrap();
            frame
                .configure_no_irs_scope(
                    DirectNoIrsRunScope::validate(audit, &management())
                        .unwrap()
                        .unwrap(),
                )
                .unwrap();
            frame.lanes[0].last_successful_pmet_day = Some(0);
            let mut fixture = input(1e-5, 1);
            fixture
                .percolation_inputs
                .as_mut()
                .unwrap()
                .water_balance_cadence = cadence;
            let mut layers = vec![DirectSubsurfaceLayerState::neutral(); 2];
            layers[0].theta_m = 0.01;
            layers[1].theta_m = 0.09;
            layers[1].upper_limit_m = 0.1;
            layers[1].frozen_water_m = 0.03;
            let run = || {
                let mut input = fixture.clone();
                input.bind_no_irs_cap_source(&frame, 1, 0).unwrap();
                assert!(input.no_irs_cap_proof.is_some());
                let mut day = frame.seed_day_frame(0, 1).unwrap();
                DirectFrameExecutor::apply_publication_day_input(&mut day, &input).unwrap();
                for _ in 0..calls {
                    let mut candidate = layers.clone();
                    day.apply_cap_with_custody(&mut candidate).unwrap();
                    assert!((candidate[1].theta_m - 0.07).abs() < 1e-15);
                    std::hint::black_box(candidate);
                }
                std::hint::black_box(day);
            };
            run();
            for batch in 0..5 {
                let start = std::time::Instant::now();
                for _ in 0..2000 {
                    run();
                }
                println!(
                    "scenario={scenario} batch={batch} transactions=2000 wall_ns={}",
                    start.elapsed().as_nanos()
                );
            }
        }
    }

    #[test]
    fn no_irs_active_cap_moves_frozen_lower_excess_without_water_loss() {
        let mut frame = frame();
        frame.lanes[0].last_successful_pmet_day = Some(0);
        let mut input = input(1e-5, 1);
        input.bind_no_irs_cap_source(&frame, 1, 0).unwrap();
        let mut day = frame.seed_day_frame(0, 1).unwrap();
        DirectFrameExecutor::apply_publication_day_input(&mut day, &input).unwrap();
        let mut layers = vec![DirectSubsurfaceLayerState::neutral(); 2];
        layers[0].theta_m = 0.01;
        layers[1].theta_m = 0.09;
        layers[1].upper_limit_m = 0.1;
        layers[1].frozen_water_m = 0.03;
        day.apply_cap_with_custody(&mut layers).unwrap();
        assert!((layers[1].theta_m - 0.07).abs() < 1e-15);
        assert!((layers[0].theta_m - 0.03).abs() < 1e-15);
        assert!((layers.iter().map(|layer| layer.theta_m).sum::<f64>() - 0.1).abs() < 1e-15);
    }

    #[test]
    fn no_irs_cleanup_is_actual_phase_and_commit_owned() {
        let mut frame = frame();
        let mut day = frame.seed_day_frame(0, 0).unwrap();
        let input = input(0.0, 0);
        DirectFrameExecutor::apply_publication_day_input(&mut day, &input).unwrap();
        frame.commit_day_frame(&day).unwrap();
        assert!(
            frame.lanes[0].last_successful_pmet_day.is_none(),
            "PMET input alone is not executed cleanup"
        );
        day.evapotranspiration_compute_inputs
            .residue_mass_snapshot_day = Some(0);
        day.run_r4m_percolation_span().unwrap();
        day.run_r4n_surface_et_span().unwrap();
        assert!(day.no_irs_pmet_cleanup_complete());
        assert!(
            frame.lanes[0].last_successful_pmet_day.is_none(),
            "candidate is not committed"
        );
        let mut bad = day.clone();
        bad.storage_reconciliation.storage_reconciled_m = f64::NAN;
        assert!(frame.commit_day_frame(&bad).is_err());
        assert!(frame.lanes[0].last_successful_pmet_day.is_none());
        frame.commit_day_frame(&day).unwrap();
        assert_eq!(frame.lanes[0].last_successful_pmet_day, Some(0));
    }

    #[test]
    fn no_irs_real_daily_et_and_hourly_cap_paths_preserve_water_and_cadence() {
        for cadence in [
            DirectWaterBalanceCadence::Daily,
            DirectWaterBalanceCadence::Hourly,
        ] {
            let mut audit = audit();
            audit.cadence = cadence;
            let mut run =
                DirectRunFrame::skeleton(DirectRunIdentity::new(8, 313, 1, 3).unwrap()).unwrap();
            run.configure_no_irs_scope(
                DirectNoIrsRunScope::validate(audit, &management())
                    .unwrap()
                    .unwrap(),
            )
            .unwrap();
            run.lanes[0].last_successful_pmet_day = Some(0);
            let mut input = input(1e-5, 1);
            input
                .percolation_inputs
                .as_mut()
                .unwrap()
                .water_balance_cadence = cadence;
            input.bind_no_irs_cap_source(&run, 1, 0).unwrap();
            let mut day = run.seed_day_frame(0, 1).unwrap();
            DirectFrameExecutor::apply_publication_day_input(&mut day, &input).unwrap();
            let mut layers = vec![DirectSubsurfaceLayerState::neutral(); 2];
            for layer in &mut layers {
                layer.depth_m = 0.2;
                layer.upper_limit_m = 0.1;
                layer.field_capacity_m = 0.095;
                layer.field_capacity_theta = 0.475;
                layer.porosity = 0.5;
                layer.conductivity_m_s = 1e-6;
                layer.lateral_conductivity_m_s = 1e-6;
            }
            layers[0].theta_m = 0.01;
            layers[1].theta_m = 0.09;
            layers[1].frozen_water_m = 0.03;
            day.percolation_inputs.layers = layers.clone();
            day.percolation_inputs.soil_water_initial_m = 0.1;
            day.percolation_inputs.restrictive_layer_enabled = true;
            day.percolation_inputs.restrictive_layer_conductivity_m_s = 0.0;
            day.percolation_inputs.restrictive_layer_thickness_m = 0.2;
            day.subsurface_compute_inputs.layers = layers.into_iter().map(Into::into).collect();
            day.subsurface_compute_inputs.soil_depth_m = 0.4;
            day.subsurface_compute_inputs.drain_enabled = false;
            day.subsurface_compute_inputs.avg_slope = 0.0;
            day.water.soil_water_m = 0.1;
            let mut additional = [0.0; 24];
            additional[7] = 1e-5;
            day.infiltration_depression_inputs.producer_inputs =
                Some(DirectWb14InfiltrationProducerInputs {
                    hyetograph: vec![DirectWb14HyetographInterval {
                        start_s: 0.0,
                        end_s: 86400.0,
                        intensity_m_s: 0.0,
                    }],
                    hourly_additional_supply_m: additional,
                    effective_conductivity_m_s: 1.0,
                    matric_potential_m: 0.01,
                    storage_capacity_m: 1.0,
                    depression_storage_capacity_m: 0.0,
                });
            day.run_r4k_infiltration_depression_span().unwrap();
            match cadence {
                DirectWaterBalanceCadence::Daily => {
                    day.percolation_inputs.lane_substeps = 1;
                    day.run_r4m_percolation_span().unwrap();
                    day.run_r4n_surface_et_span().unwrap();
                }
                DirectWaterBalanceCadence::Hourly => {
                    day.percolation_inputs.lane_substeps = 24;
                    day.subsurface_compute_inputs.lane_substeps = 24;
                    day.run_hourly_hydrology_span(None).unwrap();
                }
            }
            let after = &day.evapotranspiration_surface.layer_state_after_soil_evap;
            assert!((after[1].theta_m - 0.07).abs() < 1e-12);
            assert!((after.iter().map(|layer| layer.theta_m).sum::<f64>() - 0.10001).abs() < 1e-12);
            let opposite = match cadence {
                DirectWaterBalanceCadence::Daily => DirectWaterBalanceCadence::Hourly,
                DirectWaterBalanceCadence::Hourly => DirectWaterBalanceCadence::Daily,
            };
            day.percolation_inputs.water_balance_cadence = opposite;
            assert!(day.validated_no_irs_cap().is_err());
            day.record_no_irs_pmet_cleanup();
            assert!(!day.no_irs_pmet_cleanup_complete());
            input
                .percolation_inputs
                .as_mut()
                .unwrap()
                .water_balance_cadence = opposite;
            input.bind_no_irs_cap_source(&run, 1, 0).unwrap();
            assert!(input.no_irs_cap_proof.is_none());
        }
    }

    #[test]
    fn no_irs_full_executor_later_publication_failure_does_not_commit_cleanup() {
        let mut scope_audit = audit();
        scope_audit.cadence = DirectWaterBalanceCadence::Daily;
        let mut run =
            DirectRunFrame::skeleton(DirectRunIdentity::new(8, 313, 1, 3).unwrap()).unwrap();
        run.configure_no_irs_scope(
            DirectNoIrsRunScope::validate(scope_audit, &management())
                .unwrap()
                .unwrap(),
        )
        .unwrap();
        run.lanes[0].area_m2 = 100.0;
        run.lanes[0].subsurface_layers = vec![DirectSubsurfaceLayerState::neutral()];
        let mut published = 0;
        let result = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_publication_stream_with_interleaved_day_inputs_and_day_frames(
                &mut run,
                DirectPublicationRunMetadata {
                    run_name: "no-irs-commit".into(),
                    runtime_selection: "direct".into(),
                    output_policy: "test".into(),
                },
                |frame, day, lane| {
                    let mut input = input(0.0, day);
                    input
                        .percolation_inputs
                        .as_mut()
                        .unwrap()
                        .water_balance_cadence = DirectWaterBalanceCadence::Daily;
                    input.water_balance_pre_frozen_m = Some(0.0);
                    input.pre_builder_raw_layers =
                        Some(frame.lanes[lane].subsurface_layers.clone());
                    input.bind_no_irs_cap_source(frame, day, lane)?;
                    if day == 1 {
                        assert!(input.no_irs_cap_proof.is_some());
                    }
                    Ok(input)
                },
                |_, day| {
                    assert!(day.no_irs_pmet_cleanup_complete());
                    if day.day_index == 1 {
                        return Err(DirectRuntimeError::PublicationSinkFailure {
                            detail: "injected after completed day phases".into(),
                        });
                    }
                    published += 1;
                    Ok(())
                },
            );
        assert!(
            matches!(
                result,
                Err(DirectRuntimeError::PublicationSinkFailure { .. })
            ),
            "{result:?}"
        );
        assert_eq!(published, 1);
        assert_eq!(run.lanes[0].last_successful_pmet_day, Some(0));
    }

    #[test]
    #[allow(clippy::cast_possible_truncation)] // Reconstruct pinned REAL*4 arithmetic separately.
    fn no_irs_predicate_matches_both_baseline_carry_branches_at_precision_boundaries() {
        let threshold32 = 9.9e-7_f32;
        let values = [
            0.0,
            1.498_476_3e-10,
            f64::from_bits(9.9e-7_f64.to_bits() - 1),
            9.9e-7,
            f64::from_bits(9.9e-7_f64.to_bits() + 1),
            f64::from(f32::from_bits(threshold32.to_bits() - 1)),
            f64::from(threshold32),
            f64::from(f32::from_bits(threshold32.to_bits() + 1)),
            1e-6,
            1.030_444_645_596e-5,
            1e-4,
        ];
        for melt in values {
            for foliage in [false, true] {
                for carry in [0.0, 1e-8, f64::from_bits(1e-8_f64.to_bits() + 1), 0.1] {
                    let (plant, residue) = if carry > 1e-8 {
                        if foliage { (carry, 0.0) } else { (0.0, carry) }
                    } else {
                        (0.0, 0.0)
                    };
                    let fin = 0.0 - (plant - carry + residue) + melt;
                    if let Some(active) = melt_cap(melt).unwrap() {
                        assert_eq!(fin > 1e-6, active);
                    }
                }
                for carry in [
                    0.0_f32,
                    1e-8_f32,
                    f32::from_bits(1e-8_f32.to_bits() + 1),
                    0.1_f32,
                ] {
                    let (plant, residue) = if carry > 1e-8_f32 {
                        if foliage {
                            (carry, 0.0_f32)
                        } else {
                            (0.0_f32, carry)
                        }
                    } else {
                        (0.0_f32, 0.0_f32)
                    };
                    let fin = 0.0_f32 - (plant - carry + residue) + melt as f32;
                    if let Some(active) = melt_cap(melt).unwrap() {
                        assert_eq!(fin > 1e-6_f32, active);
                    }
                }
            }
        }
    }
}
