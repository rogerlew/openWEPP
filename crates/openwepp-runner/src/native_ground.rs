//! Public, default-off owner for the SC-NATIVEGROUND-001 column.

use std::collections::BTreeSet;

use openwepp_hillslope_orchestrator::{
    NativeGroundBoundary, NativeGroundError, NativeGroundForcing, NativeGroundInterval,
    NativeGroundNumericalProfile, NativeGroundParameters, NativeGroundReceipt, NativeGroundState,
    NativeGroundStepTrace, advance_native_ground_with_profile,
};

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
#[derive(Debug, Clone, PartialEq)]
pub struct NativeGroundConsumer {
    parameters: NativeGroundParameters,
    profile: NativeGroundNumericalProfile,
    state: NativeGroundState,
    binding: Option<NativeGroundBinding>,
    last: Option<NativeGroundIdentity>,
    last_end_time_s: Option<f64>,
    consumed_interval_ids: BTreeSet<u64>,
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
        })
    }
    #[must_use]
    pub fn state(&self) -> &NativeGroundState {
        &self.state
    }
    #[must_use]
    pub fn last_identity(&self) -> Option<&NativeGroundIdentity> {
        self.last.as_ref()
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

#[cfg(test)]
mod tests {
    use super::*;
    use openwepp_hillslope_orchestrator::{NativeGroundSeed, project_native_ground_seed};
    use openwepp_unit_boundary::{AreaEnergy, AreaMass, TemperatureKelvin};

    fn parameters() -> NativeGroundParameters {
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
    fn state() -> NativeGroundState {
        project_native_ground_seed(
            &parameters(),
            &NativeGroundSeed {
                litter_enthalpy: AreaEnergy::try_new(0.0).expect("energy"),
                litter_raw_liquid: AreaMass::try_new(0.0).expect("mass"),
                litter_raw_ice: AreaMass::try_new(0.0).expect("mass"),
                soil_total_water: vec![AreaMass::try_new(0.0).expect("mass")],
                soil_enthalpy: vec![AreaEnergy::try_new(0.0).expect("energy")],
            },
        )
        .expect("canonical seed")
    }
    fn request(id: u64, start_time_s: f64) -> NativeGroundRunRequest {
        NativeGroundRunRequest {
            interval: NativeGroundInterval {
                interval_id: id,
                provider_id: "provider-a".into(),
                area_id: "area-a".into(),
            },
            start_time_s,
            duration_s: 1.0,
            forcing: NativeGroundForcing {
                boundary_temperature: TemperatureKelvin::try_new(273.15).expect("temperature"),
                specific_humidity_kg_kg: 0.0,
                sw_direct_vis_w_m2: 0.0,
                sw_diffuse_vis_w_m2: 0.0,
                sw_direct_nir_w_m2: 0.0,
                sw_diffuse_nir_w_m2: 0.0,
                lw_down_w_m2: 500.0,
                rain_kg_m2_s: 0.0,
                ground_snow_kg_m2: 0.0,
                terminal_packet: false,
            },
            boundary: NativeGroundBoundary {
                provider_id: "provider-a".into(),
                area_id: "area-a".into(),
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
            },
            trace: false,
        }
    }
    #[test]
    fn constructor_rejects_invalid_caloric_seed() {
        let mut invalid = state();
        invalid.litter.enthalpy = AreaEnergy::try_new(1.0).expect("energy");
        assert!(matches!(
            NativeGroundConsumer::new(parameters(), invalid),
            Err(NativeGroundError::Invalid(_))
        ));
    }

    #[test]
    fn profile_constructor_rejects_looser_than_practical_admission() {
        let mut loose = NativeGroundNumericalProfile::practical();
        loose.mass_abs *= 2.0;
        assert!(matches!(
            NativeGroundConsumer::new_with_profile(parameters(), state(), loose),
            Err(NativeGroundError::Invalid(_))
        ));
    }
    #[test]
    fn committed_state_persists_across_contiguous_requests() {
        let mut consumer = NativeGroundConsumer::new(parameters(), state()).expect("consumer");
        let first = consumer.consume(&request(1, 10.0)).expect("first");
        let mut second_request = request(2, 11.0);
        second_request.trace = true;
        let second = consumer.consume(&second_request).expect("second");
        assert_eq!(consumer.state(), &second.poststate);
        assert_eq!(consumer.last_identity().expect("identity").interval_id, 2);
        assert_ne!(first.poststate, state());
        assert_eq!(second.trace.first().expect("trace").pre, first.poststate);
    }
    #[test]
    fn replay_gap_and_provider_changes_are_rejected_without_mutation() {
        let mut consumer = NativeGroundConsumer::new(parameters(), state()).expect("consumer");
        consumer.consume(&request(1, 0.0)).expect("first");
        let before = consumer.state().clone();
        assert!(matches!(
            consumer.consume(&request(1, 1.0)),
            Err(NativeGroundError::Invalid(_))
        ));
        assert_eq!(consumer.state(), &before);
        assert!(matches!(
            consumer.consume(&request(2, 3.0)),
            Err(NativeGroundError::Invalid(_))
        ));
        let mut changed_provider = request(2, 1.0);
        changed_provider.interval.provider_id = "provider-b".into();
        changed_provider.boundary.provider_id = "provider-b".into();
        assert!(matches!(
            consumer.consume(&changed_provider),
            Err(NativeGroundError::Invalid(_))
        ));
        assert_eq!(consumer.state(), &before);
    }
    #[test]
    fn batch_failure_rolls_back_state_identity_and_replay_history() {
        let mut consumer = NativeGroundConsumer::new(parameters(), state()).expect("consumer");
        let before = consumer.state().clone();
        let mut first = request(1, 0.0);
        first.trace = true;
        let mut bad = request(2, 1.0);
        bad.forcing.terminal_packet = true;
        assert!(consumer.consume_batch(&[first, bad]).is_err());
        assert_eq!(consumer.state(), &before);
        assert!(consumer.last_identity().is_none());
        let mut reset_provider = request(1, 0.0);
        reset_provider.interval.provider_id = "provider-b".into();
        reset_provider.boundary.provider_id = "provider-b".into();
        reset_provider.trace = true;
        let report = consumer
            .consume(&reset_provider)
            .expect("history rolled back");
        assert!(!report.trace.is_empty());
        assert_eq!(report.trace.first().expect("trace").pre, before);
    }
    fn negative_fixture() -> (
        NativeGroundParameters,
        NativeGroundState,
        NativeGroundRunRequest,
    ) {
        use openwepp_hillslope_orchestrator::{
            NativeGroundMassTemperatureSeed, project_native_ground_mass_temperature_seed,
        };
        let mut params = parameters();
        params.soil_depth_m = vec![0.1, 0.2, 0.4];
        params.soil_porosity = vec![0.45; 3];
        params.soil_solid_heat_capacity_j_m3_k = vec![2.0e6; 3];
        params.soil_suction_m = vec![0.2; 3];
        params.soil_b = vec![4.0; 3];
        params.soil_solid_k_w_m_k = vec![2.5; 3];
        params.soil_dry_k_w_m_k = vec![0.2; 3];
        let seed = project_native_ground_mass_temperature_seed(
            &params,
            &NativeGroundMassTemperatureSeed {
                litter_total_water: AreaMass::try_new(0.0).expect("mass"),
                litter_temperature: TemperatureKelvin::try_new(283.0).expect("temperature"),
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: [20.0, 40.0, 80.0]
                    .into_iter()
                    .map(|mass| AreaMass::try_new(mass).expect("mass"))
                    .collect(),
                soil_temperature: vec![TemperatureKelvin::try_new(283.0).expect("temperature"); 3],
            },
        )
        .expect("canonical seed");
        let mut first = request(1, 0.0);
        first.trace = true;
        first.forcing.boundary_temperature =
            TemperatureKelvin::try_new(281.152_240_934_977_44).expect("temperature");
        first.forcing.specific_humidity_kg_kg = 0.003;
        first.forcing.lw_down_w_m2 = 354.305_532_816_672_1;
        (params, seed, first)
    }

    #[test]
    fn negative_matrix_atomic_batches_discard_state_lineage_and_traces() {
        for (case, expected) in [
            ("terminal", "NG-E-003"),
            ("snow", "NG-E-003"),
            ("rain", "NG-E-003"),
            ("missing_canopy", "NG-E-003"),
            ("lineage_mismatch", "NG-E-001"),
            ("replay", "NG-E-001"),
            ("gap", "NG-E-001"),
        ] {
            let (params, seed, first) = negative_fixture();
            let mut consumer = NativeGroundConsumer::new(params, seed).expect("consumer");
            let before = consumer.clone();
            let mut bad = first.clone();
            bad.interval.interval_id = 2;
            bad.start_time_s = 1.0;
            match case {
                "terminal" => bad.forcing.terminal_packet = true,
                "snow" => bad.forcing.ground_snow_kg_m2 = 0.01,
                "rain" => bad.forcing.rain_kg_m2_s = 0.0001,
                "missing_canopy" => bad.boundary.pai = 1.0,
                "lineage_mismatch" => bad.interval.provider_id = "wrong".into(),
                "replay" => bad.interval.interval_id = 1,
                "gap" => bad.start_time_s = 2.0,
                _ => unreachable!("fixed test matrix"),
            }
            let error = consumer
                .consume_batch(&[first.clone(), bad])
                .expect_err(case);
            assert_eq!(error.code(), expected, "{case}");
            assert_eq!(
                consumer, before,
                "all persistent custody restored for {case}"
            );
            let mut rebound = first;
            rebound.interval.provider_id = "provider-b".into();
            rebound.boundary.provider_id = "provider-b".into();
            let mut clean = before;
            let expected_report = clean.consume(&rebound).expect("clean call");
            let report = consumer.consume(&rebound).expect("rebound call");
            assert!(!report.trace.is_empty());
            assert_eq!(
                report, expected_report,
                "no leaked reports or traces for {case}"
            );
            assert_eq!(consumer, clean);
        }
    }

    #[test]
    fn negative_matrix_capacity_without_receiver_is_atomic() {
        use openwepp_hillslope_orchestrator::{
            NativeGroundMassTemperatureSeed, project_native_ground_mass_temperature_seed,
        };
        let (params, initial, mut call) = negative_fixture();
        let seed = project_native_ground_mass_temperature_seed(
            &params,
            &NativeGroundMassTemperatureSeed {
                litter_total_water: AreaMass::try_new(2.4).expect("capacity"),
                litter_temperature: TemperatureKelvin::try_new(280.0).expect("temperature"),
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: initial.soil.iter().map(|layer| layer.total_water).collect(),
                soil_temperature: initial.soil.iter().map(|layer| layer.temperature).collect(),
            },
        )
        .expect("full litter seed");
        call.forcing.boundary_temperature = TemperatureKelvin::try_new(280.0).expect("temperature");
        call.forcing.specific_humidity_kg_kg = 0.02;
        let mut consumer = NativeGroundConsumer::new(params, seed).expect("consumer");
        let before = consumer.clone();
        let error = consumer.consume(&call).expect_err("receiverless overflow");
        assert_eq!(error.code(), "NG-E-003");
        assert_eq!(consumer, before);
    }
}
