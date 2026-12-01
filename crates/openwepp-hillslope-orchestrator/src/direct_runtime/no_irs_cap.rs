//! Narrow no-IRS predicate; this module never constructs numerical baseline fin.
use super::{
    DirectDayFrame, DirectEvapotranspirationComputeInputs, DirectLaneFrame,
    DirectPublicationDayInput, DirectRunFrame, DirectRunIdentity, DirectRuntimeError,
    DirectSnowCouplingInputs, DirectSubsurfaceLayerState, DirectTransferBuffers,
    DirectWaterBalanceCadence, WB11_ZERO_THRESHOLD, sum_nonnegative_direct_m, validate_finite,
    validate_nonnegative_direct_m,
};
use openwepp_input_contract::parsers::management::{ManagementParseOutput, YearlyScenarioData};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectNoIrsDiscoveryMode {
    DirectRunfile,
    LegacyDiscovery,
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
        let cap = source_cap(snow, self.interception_m, liquid.liquid_input_handoff_m)?;
        if let Some(active) = cap {
            self.no_irs_cap_proof = Some(Box::new(DirectNoIrsCapProof {
                bound: bound.clone(),
                day_index,
                lane_index,
                prior_pmet_day: prior_day,
                snow: Box::new(snow.clone()),
                liquid_handoff_m: liquid.liquid_input_handoff_m,
                active,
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

impl DirectDayFrame {
    pub(super) fn record_no_irs_pmet_cleanup(&mut self) {
        if let Some(context) = self.no_irs_context.as_mut() {
            context.pmet_cleanup_completed = actual_pmet(&self.evapotranspiration_compute_inputs)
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
        if source_cap(
            &self.snow_coupling_inputs,
            self.interception_m,
            self.liquid_input_inputs.liquid_input_handoff_m,
        )? != Some(proof.active)
        {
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
