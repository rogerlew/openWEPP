use std::sync::Arc;

fn same_v3_weather_binding_bits(
    left: &crate::direct_runtime::DirectNativeV3WeatherBinding,
    right: &crate::direct_runtime::DirectNativeV3WeatherBinding,
) -> bool {
    left.temperature_max_c.to_bits() == right.temperature_max_c.to_bits()
        && left.temperature_min_c.to_bits() == right.temperature_min_c.to_bits()
        && left.radiation_mj_m2.to_bits() == right.radiation_mj_m2.to_bits()
        && left.soil_depth_m.to_bits() == right.soil_depth_m.to_bits()
        && left
            .monthly_temperature_max_c
            .iter()
            .zip(right.monthly_temperature_max_c)
            .all(|(left, right)| left.to_bits() == right.to_bits())
        && left
            .monthly_temperature_min_c
            .iter()
            .zip(right.monthly_temperature_min_c)
            .all(|(left, right)| left.to_bits() == right.to_bits())
}

fn same_v3_weather_bits(
    left: &crate::runtime_inputs::DirectNativeAnnualGrowthWeather,
    right: &crate::runtime_inputs::DirectNativeAnnualGrowthWeather,
) -> bool {
    left.calendar_date == right.calendar_date
        && left.day_index == right.day_index
        && left.source_year == right.source_year
        && left.runtime_day_of_year == right.runtime_day_of_year
        && same_v3_weather_binding_bits(
            &crate::direct_runtime::DirectNativeV3WeatherBinding {
                temperature_max_c: left.temperature_max_c,
                temperature_min_c: left.temperature_min_c,
                radiation_mj_m2: left.radiation_mj_m2,
                monthly_temperature_max_c: left.monthly_temperature_max_c,
                monthly_temperature_min_c: left.monthly_temperature_min_c,
                soil_depth_m: left.soil_depth_m,
            },
            &crate::direct_runtime::DirectNativeV3WeatherBinding {
                temperature_max_c: right.temperature_max_c,
                temperature_min_c: right.temperature_min_c,
                radiation_mj_m2: right.radiation_mj_m2,
                monthly_temperature_max_c: right.monthly_temperature_max_c,
                monthly_temperature_min_c: right.monthly_temperature_min_c,
                soil_depth_m: right.soil_depth_m,
            },
        )
        && same_v3_pmet_source_bits(left.pmet_source.as_ref(), right.pmet_source.as_ref())
}

fn same_v3_pmet_source_bits(
    left: Option<&crate::runtime_inputs::DirectNativeV3PmetSource>,
    right: Option<&crate::runtime_inputs::DirectNativeV3PmetSource>,
) -> bool {
    match (left, right) {
        (Some(left), Some(right)) => {
            left.sidecar_sha256 == right.sidecar_sha256
                && left.sidecar_utf8 == right.sidecar_utf8
                && left.management_crop_name == right.management_crop_name
                && left.sidecar_crop_key == right.sidecar_crop_key
                && left.latitude_degrees.to_bits() == right.latitude_degrees.to_bits()
                && left.elevation_m.to_bits() == right.elevation_m.to_bits()
                && left.dew_point_c.to_bits() == right.dew_point_c.to_bits()
                && left.wind10m_m_s.to_bits() == right.wind10m_m_s.to_bits()
                && left.kcb.to_bits() == right.kcb.to_bits()
                && left.rawp.to_bits() == right.rawp.to_bits()
                && left.line_index == right.line_index
                && left.source_label == right.source_label
                && left.provenance_producer_id == right.provenance_producer_id
                && left.provenance_source_uri == right.provenance_source_uri
                && left.provenance_method == right.provenance_method
                && left.provenance_assumptions == right.provenance_assumptions
        }
        (None, None) => true,
        _ => false,
    }
}

/// Once-only custody joining retained management, dated weather, the exact
/// pre-day lane state, and the selected shared annual-growth result.
#[derive(Debug)]
pub struct DirectSuppliedNativeAnnualBiology {
    inputs: crate::direct_runtime::DirectGrowthInputs<crate::direct_runtime::DeferredEtDemand>,
    biology: crate::direct_runtime::DirectGrowthBiologicalResult,
    run_id: u64,
    lane_index: usize,
    day_index: usize,
    calendar_date: String,
    weather_binding: crate::direct_runtime::DirectNativeV3WeatherBinding,
    receipt: crate::direct_runtime::DirectNativeInitialBiologyReceipt,
    pmet_demand: Option<(f64, f64, f64, f64, String)>,
    pmet_source: crate::runtime_inputs::DirectNativeV3PmetSource,
    pmet_atmospheric: crate::direct_runtime::DirectPmetAtmosphericResult,
    qualified_weather: crate::runtime_inputs::DirectNativeAnnualGrowthWeather,
}

impl DirectSuppliedNativeAnnualBiology {
    #[must_use]
    pub const fn biology(&self) -> crate::direct_runtime::DirectGrowthBiologicalResult {
        self.biology
    }

    #[must_use]
    pub fn weather_binding(&self) -> crate::direct_runtime::DirectNativeV3WeatherBinding {
        self.weather_binding.clone()
    }

    #[must_use]
    pub const fn material_temperature_bounds_c(&self) -> (f64, f64) {
        (self.inputs.temperature_max_c, self.inputs.temperature_min_c)
    }

    #[must_use]
    pub const fn management_pltol(&self) -> f64 {
        self.inputs.plant_tolerance
    }

    #[must_use]
    pub fn pmet_demand(&self) -> Option<(f64, f64, f64, f64, &str)> {
        self.pmet_demand
            .as_ref()
            .map(|(eto, kcb, rawp, pltol, lineage)| (*eto, *kcb, *rawp, *pltol, lineage.as_str()))
    }
    #[must_use]
    pub const fn pmet_atmospheric(&self) -> crate::direct_runtime::DirectPmetAtmosphericResult {
        self.pmet_atmospheric
    }
    #[must_use]
    pub fn pmet_source(&self) -> &crate::runtime_inputs::DirectNativeV3PmetSource {
        &self.pmet_source
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct DirectExecutionCounters {
    spans: u64,
    entries: u64,
    computes: u64,
    mutations: u64,
    downstream_operands: u64,
    shadows: u64,
    compatibility_edges: u64,
    day_frame_commits: u64,
    phase_executed_counts: [u64; DIRECT_PHASE_COUNT],
    phase_hold_counts: [u64; DIRECT_PHASE_COUNT],
}

impl DirectExecutionCounters {
    fn record_span(
        &mut self,
        phase_entry_count: u64,
        direct_compute_count: u64,
        state_mutation_count: u64,
        downstream_operand_count: u64,
        shadow_projection_count: u64,
        compatibility_edge_invocation_count: u64,
    ) {
        self.spans += 1;
        self.entries += phase_entry_count;
        self.computes += direct_compute_count;
        self.mutations += state_mutation_count;
        self.downstream_operands += downstream_operand_count;
        self.shadows += shadow_projection_count;
        self.compatibility_edges += compatibility_edge_invocation_count;
    }

    fn record_phase_status(&mut self, phase: DirectPhaseKind, status: DirectPhaseLifecycleStatus) {
        match status {
            DirectPhaseLifecycleStatus::Executed => {
                self.phase_executed_counts[phase.rank()] += 1;
            }
            DirectPhaseLifecycleStatus::Hold => {
                self.phase_hold_counts[phase.rank()] += 1;
            }
        }
    }

    fn record_day_frame_commit(&mut self) {
        self.day_frame_commits += 1;
    }

    fn record_dynamic_transfer_publication(&mut self) {
        self.mutations += 1;
        self.downstream_operands += 1;
    }

    fn phase_status_counts(&self) -> Vec<DirectPhaseStatusCount> {
        let mut counts = Vec::with_capacity(DIRECT_PHASE_COUNT);
        for phase in DirectPhaseKind::ORDERED {
            let executed_count = self.phase_executed_counts[phase.rank()];
            let hold_count = self.phase_hold_counts[phase.rank()];
            if executed_count > 0 {
                counts.push(DirectPhaseStatusCount {
                    phase,
                    status: DirectPhaseLifecycleStatus::Executed,
                    count: executed_count,
                });
            }
            if hold_count > 0 {
                counts.push(DirectPhaseStatusCount {
                    phase,
                    status: DirectPhaseLifecycleStatus::Hold,
                    count: hold_count,
                });
            }
        }
        counts
    }
}

macro_rules! record_direct_span_report {
    ($counters:expr, $span:expr) => {{
        let report = $span?;
        $counters.record_span(
            report.phase_entry_count,
            report.direct_compute_count,
            report.state_mutation_count,
            report.downstream_operand_count,
            report.shadow_projection_count,
            report.compatibility_edge_invocation_count,
        );
    }};
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectFrameExecutor {
    mode: DirectExecutorMode,
}

/// Private-candidate result for the narrowly admitted May 2024 dry arrival.
/// Its reports retain thermal endpoints; `poststates` retain the actual
/// Direct-hydraulic endpoints that chained the prefix.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectMayArrival {
    sixth_hour: crate::NativeGroundRunRequest,
    initial_state: crate::NativeGroundState,
    snow: crate::NativeGroundDrySnow,
    cover: crate::snow_cover::SnowCoverState,
    hours: Vec<crate::NativeGroundRunReport>,
    poststates: Vec<crate::NativeGroundState>,
    owner: crate::NativeGroundConsumer,
}

/// Occupied successor at 05:30 UTC. The full sixth hour remains open.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectMayNight {
    snow: crate::NativeGroundDrySnow,
    cover: crate::snow_cover::SnowCoverState,
    report: crate::NativeGroundNightReport,
    owner: crate::NativeGroundConsumer,
}

type MayDeposit = openwepp_meteorology::precipitation_caloric::PrecipitationCaloricReceipt;

struct MayInputs<'a> {
    through_noon: bool,
    first: &'a MayDeposit,
    second: Option<&'a MayDeposit>,
    third: Option<&'a MayDeposit>,
    daylight: Option<[&'a MayDeposit; 3]>,
}

/// Sealed ordinary-V2 cold custody for one day.  It is supplied only after
/// runner preflight has admitted every external caloric receipt.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectGenericColdDayInput {
    cover: crate::snow_cover::SnowCoverState,
    clocks: Box<[crate::NativeGroundGenericColdClockIdentity]>,
    /// Original admitted V2 wire custody for NG37 publication; no runtime
    /// receipt is reverse-serialized as a substitute for this provenance.
    publication: DirectGenericColdPublicationCustody,
    binding: crate::supplied_native_contract::Binding,
    day_identity: crate::supplied_native_contract::SuppliedNativeEnvelopeDayIdentity,
    qualified_day_count: usize,
    run_seal: crate::supplied_native_contract::DirectGenericColdRunSeal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DirectGenericColdPublicationCustody {
    pub run_id: u64,
    pub day_ordinal: u64,
    pub raw_basis_sha256: String,
    pub latitude_deg: f64,
    pub longitude_deg: f64,
    pub utc_date: String,
    pub utc_year: i32,
    pub utc_day_of_year: u16,
    pub utc_hours: Box<[u8]>,
    pub endpoint_receipts_json: Box<[Option<String>]>,
}

/// Non-forgeable V2 publication join.  The daily result, detailed clocks, and
/// original admitted endpoint custody cross the renderer boundary together.
#[derive(Debug)]
pub struct DirectV2DailyResult {
    result: crate::direct_runtime::DirectSuppliedNativeDailyResult,
    clocks: Box<[crate::NativeGroundGenericColdClock]>,
    custody: DirectGenericColdPublicationCustody,
}
impl DirectV2DailyResult {
    #[must_use]
    pub fn result(&self) -> &crate::direct_runtime::DirectSuppliedNativeDailyResult {
        &self.result
    }
    #[must_use]
    pub fn clocks(&self) -> &[crate::NativeGroundGenericColdClock] {
        &self.clocks
    }
    #[must_use]
    pub fn custody(&self) -> &DirectGenericColdPublicationCustody {
        &self.custody
    }
    #[must_use]
    pub fn has_phase_continuation(&self) -> bool {
        self.clocks.iter().any(|clock| clock.phase().is_some())
    }
    #[must_use]
    pub fn has_common_node_continuation(&self) -> bool {
        self.clocks
            .iter()
            .any(|clock| clock.common_node().is_some())
    }
    /// True only when an accepted clock retains Revision-58 history custody.
    /// This cheap tag check deliberately does not serialize the history.
    #[must_use]
    pub fn has_litter_phase_continuation(&self) -> bool {
        self.clocks
            .iter()
            .any(crate::NativeGroundGenericColdClock::has_litter_phase_history)
    }
}

impl DirectGenericColdDayInput {
    /// Read-only original wire custody from the already-qualified cold run.
    /// This exposes no owner state and is used only to bind a retained public
    /// daily record to fresh V2 input during final-only retry admission.
    #[must_use]
    pub fn publication_custody(&self) -> &DirectGenericColdPublicationCustody {
        &self.publication
    }

    /// Project only the sealed right-endpoint store for a fresh, already
    /// qualified ordinary cold clock.  This is a read-only source join for
    /// public-record admission; it neither advances a clock nor installs an
    /// owner state.
    pub fn project_endpoint_snow(
        &self,
        clock_index: usize,
        pre_flux_fraction: f64,
    ) -> Result<Option<crate::NativeGroundDrySnow>, crate::NativeGroundError> {
        let clock = self.clocks.get(clock_index).ok_or(crate::NativeGroundError::Invalid(
            "ordinary endpoint clock",
        ))?;
        match clock.endpoint() {
            crate::NativeGroundGenericColdEndpointSeal::Null
            | crate::NativeGroundGenericColdEndpointSeal::Zero { .. } => Ok(None),
            crate::NativeGroundGenericColdEndpointSeal::Positive(endpoint) => {
                crate::native_ground::generic_dry_snow_arrival_store(
                    endpoint.event_id,
                    &endpoint.source,
                    &endpoint.receipt,
                    100.,
                    clock.clock(),
                    pre_flux_fraction,
                )
                .map(Some)
            }
        }
    }

    pub(crate) fn new_qualified(
        cover: crate::snow_cover::SnowCoverState,
        clocks: Box<[crate::NativeGroundGenericColdClockIdentity]>,
        publication: DirectGenericColdPublicationCustody,
        binding: crate::supplied_native_contract::Binding,
        day_identity: crate::supplied_native_contract::SuppliedNativeEnvelopeDayIdentity,
        qualified_day_count: usize,
        run_seal: crate::supplied_native_contract::DirectGenericColdRunSeal,
    ) -> Self {
        Self {
            cover,
            clocks,
            publication,
            binding,
            day_identity,
            qualified_day_count,
            run_seal,
        }
    }

    pub(crate) fn restart_seal(&self) -> crate::supplied_native_contract::DirectGenericColdRunSeal {
        self.run_seal.clone()
    }

    pub(crate) fn restart_day_identity(
        &self,
    ) -> &crate::supplied_native_contract::SuppliedNativeEnvelopeDayIdentity {
        &self.day_identity
    }

    pub(crate) fn restart_endpoint_ids(
        &self,
    ) -> impl Iterator<Item = (u64, &crate::snow_cover::SnowReceiptIdentity)> {
        self.clocks
            .iter()
            .filter_map(|clock| clock.endpoint().identity())
    }

    pub(crate) fn restart_auxiliary_interval_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.clocks
            .iter()
            .flat_map(|clock| [clock.thermal_interval_id(), clock.cover_proposal_id()])
    }
}

enum NativePrefix {
    Day,
    Generic(Box<[crate::NativeGroundGenericColdClock]>),
    Arrival(Box<DirectMayArrival>),
    Six(Box<DirectMaySix>),
    Noon(Box<DirectMayNoon>),
    Sunrise(Box<DirectMaySunrise>),
    Daylight(Box<DirectMayDaylight>),
}

/// Immutable hour-six endpoint. The actual hydraulic carrier remains private.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectMaySix {
    arrival: DirectMayArrival,
    night: DirectMayNight,
    snow: crate::NativeGroundDrySnow,
    cover: crate::snow_cover::SnowCoverState,
    report: crate::NativeGroundNightReport,
    owner: crate::NativeGroundConsumer,
    hour: Box<crate::direct_runtime::DirectNativeHourlyReceipt>,
}

/// Measured transport from the closed May dry plot.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectMayTransport {
    pub gross_edges: usize,
    pub edge_count: usize,
    pub accepted_lambda_steps: usize,
    pub ingress_kg_m2: f64,
    pub ingress_j_m2: f64,
    pub runoff_kg_m2: f64,
    pub runoff_j_m2: f64,
    pub soil_melt_kg_m2: Vec<f64>,
    pub soil_freeze_kg_m2: Vec<f64>,
    pub mass_residual_kg_m2: f64,
    pub energy_residual_j_m2: f64,
}

/// Reconstruct a full occupied hour independently of each half-hour balance.
fn validate_occupied_hour(
    (pre, old): (&crate::NativeGroundState, &crate::NativeGroundDrySnow),
    (post, new): (&crate::NativeGroundState, &crate::NativeGroundDrySnow),
    [first, second]: [&crate::NativeGroundNightReport; 2],
    ground: &crate::NativeGroundReceipt,
    deposit: Option<&MayDeposit>,
) -> Result<(), DirectRuntimeError> {
    let err = || {
        DirectRuntimeError::NativeGroundAdmission(crate::NativeGroundError::Conservation(
            "May occupied hour balance",
        ))
    };
    let check = |value: f64| value.is_finite() && value.abs() <= 1e-6;
    let contact = first.litter_to_snow.as_j_m2() + second.litter_to_snow.as_j_m2();
    let mut water = new.upper_mass().as_kg_m2() - old.upper_mass().as_kg_m2();
    let mut ice = new.upper_enthalpy().as_j_m2() - old.upper_enthalpy().as_j_m2();
    if let Some(input) = deposit {
        water -= input.mass().as_kg_m2();
        ice -= input.enthalpy().as_j_m2();
    }
    for clock in [first, second] {
        water += clock.sublimation.as_kg_m2() - clock.frost.as_kg_m2();
        ice -= clock.snow_sw.as_j_m2()
            + clock.snow_lw.as_j_m2()
            + clock.snow_sensible.as_j_m2()
            + clock.snow_vapor.as_j_m2();
    }
    let litter =
        post.litter.enthalpy.as_j_m2() - pre.litter.enthalpy.as_j_m2() - ground.q_sw - ground.q_lw
            + ground.sensible;
    if !check(ground.q_sw - (first.litter_sw.as_j_m2() + second.litter_sw.as_j_m2()))
        || !check(ground.snow_contact_out - contact)
        || !water.is_finite()
        || water.abs() > 1e-9
        || !check(ice - contact)
        || !check(litter + contact + ground.top_litter_debit)
        || pre.litter.total_water != post.litter.total_water
        || pre.soil.len() != 10
        || post.soil.len() != 10
        || ground.internal_owner_debits.len() != 9
        || ground.internal_receiver_credits.len() != 9
    {
        return Err(err());
    }
    let mut column = ice + litter;
    let mut credit = ground.top_soil_credit;
    for (i, (start, end)) in pre.soil.iter().zip(&post.soil).enumerate() {
        let delta = end.enthalpy.as_j_m2() - start.enthalpy.as_j_m2();
        let debit = if i == 9 {
            0.0
        } else {
            ground.internal_owner_debits[i]
        };
        if start.total_water != end.total_water || !check(delta + credit + debit) {
            return Err(err());
        }
        column += delta;
        if i < 9 {
            credit = ground.internal_receiver_credits[i];
        }
    }
    if !check(column) {
        return Err(err());
    }
    Ok(())
}

impl DirectMaySix {
    fn validate_balance(&self) -> Result<(), DirectRuntimeError> {
        validate_occupied_hour(
            (self.arrival.state(), self.arrival.snow()),
            (self.state(), self.snow()),
            [self.night.report(), self.report()],
            self.ground_receipt(),
            Some(self.deposit()),
        )
    }

    #[must_use]
    pub const fn arrival(&self) -> &DirectMayArrival {
        &self.arrival
    }
    #[must_use]
    pub const fn night(&self) -> &DirectMayNight {
        &self.night
    }
    #[must_use]
    pub const fn report(&self) -> &crate::NativeGroundNightReport {
        &self.report
    }
    #[must_use]
    pub const fn snow(&self) -> &crate::NativeGroundDrySnow {
        &self.snow
    }
    #[must_use]
    pub const fn cover(&self) -> &crate::snow_cover::SnowCoverState {
        &self.cover
    }
    #[must_use]
    pub fn deposit(&self) -> &MayDeposit {
        self.snow.receipt()
    }
    #[must_use]
    pub fn thermal_state(&self) -> &crate::NativeGroundState {
        &self.hour.completed.thermal.poststate
    }
    #[must_use]
    pub fn ground_receipt(&self) -> &crate::NativeGroundReceipt {
        &self.hour.completed.thermal.receipt
    }
    #[must_use]
    pub fn state(&self) -> &crate::NativeGroundState {
        self.owner.state()
    }
    #[must_use]
    pub fn transport(&self) -> DirectMayTransport {
        DirectMayTransport::from_hour(&self.hour)
    }
}

impl DirectMayTransport {
    fn from_hour(hour: &DirectNativeHourlyReceipt) -> Self {
        let t = &hour.completed.transport;
        DirectMayTransport {
            gross_edges: hour.gross_edges.len(),
            edge_count: t.edge_receipts.len(),
            accepted_lambda_steps: t.accepted_lambda_steps,
            ingress_kg_m2: hour.wb14_ingress_mass.as_kg_m2(),
            ingress_j_m2: hour.wb14_ingress_energy.as_j_m2(),
            runoff_kg_m2: hour.wb14_runoff_mass.as_kg_m2(),
            runoff_j_m2: hour.wb14_runoff_energy.as_j_m2(),
            soil_melt_kg_m2: t.soil_melt.iter().map(|m| m.as_kg_m2()).collect(),
            soil_freeze_kg_m2: t.soil_freeze.iter().map(|m| m.as_kg_m2()).collect(),
            mass_residual_kg_m2: t.closure.mass_residual,
            energy_residual_j_m2: t.closure.energy_residual,
        }
    }
}

/// One completed hydraulic hour with its two occupied thermal clocks.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectMayHour {
    clocks: [crate::NativeGroundMayClock; 2],
    hour: DirectNativeHourlyReceipt,
}

impl DirectMayHour {
    #[must_use]
    pub const fn clocks(&self) -> &[crate::NativeGroundMayClock; 2] {
        &self.clocks
    }
    #[must_use]
    pub fn transport(&self) -> DirectMayTransport {
        DirectMayTransport::from_hour(&self.hour)
    }
    #[must_use]
    pub const fn state(&self) -> &crate::NativeGroundState {
        &self.hour.completed.transport.poststate
    }
    #[must_use]
    pub const fn ground_receipt(&self) -> &crate::NativeGroundReceipt {
        &self.hour.completed.thermal.receipt
    }
}

/// Private-candidate prefix through twelve completed May hours.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectMayNoon {
    six: DirectMaySix,
    hours: Vec<DirectMayHour>,
    owner: crate::NativeGroundConsumer,
}

/// One completed sunrise hour following the sealed cold May prefix.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectMaySunrise {
    noon: DirectMayNoon,
    hour: DirectMayHour,
    deposit: MayDeposit,
    owner: crate::NativeGroundConsumer,
}

/// Three completed daylight hours after the first sunrise endpoint.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectMayDaylight {
    sunrise: DirectMaySunrise,
    hours: Vec<DirectMayHour>,
    deposits: [MayDeposit; 3],
    owner: crate::NativeGroundConsumer,
}

impl DirectMayDaylight {
    #[must_use]
    pub const fn sunrise(&self) -> &DirectMaySunrise {
        &self.sunrise
    }
    #[must_use]
    pub fn hours(&self) -> &[DirectMayHour] {
        &self.hours
    }
    #[must_use]
    pub const fn deposits(&self) -> &[MayDeposit; 3] {
        &self.deposits
    }
    #[must_use]
    pub fn state(&self) -> &crate::NativeGroundState {
        self.owner.state()
    }

    fn complete(
        sunrise: DirectMaySunrise,
        clocks: Vec<[crate::NativeGroundMayClock; 2]>,
        records: Vec<DirectNativeHourlyReceipt>,
        deposits: [&MayDeposit; 3],
        owner: crate::NativeGroundConsumer,
    ) -> Result<Self, DirectRuntimeError> {
        if clocks.len() != 3 || records.len() != 3 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_daylight.hour_count",
            });
        }
        let mut hours = Vec::with_capacity(3);
        for ((clocks, record), deposit) in clocks.into_iter().zip(records).zip(deposits) {
            let pre = hours.last().map_or(sunrise.state(), DirectMayHour::state);
            let old = hours
                .last()
                .map_or(sunrise.snow(), |hour| &hour.clocks[1].snow);
            validate_may_transport(&record, hours.len() + 13, pre, &clocks[1].state)?;
            validate_occupied_hour(
                (pre, old),
                (&clocks[1].state, &clocks[1].snow),
                [&clocks[0].report, &clocks[1].report],
                &record.completed.thermal.receipt,
                Some(deposit),
            )?;
            hours.push(DirectMayHour {
                clocks,
                hour: record,
            });
        }
        if hours
            .last()
            .is_none_or(|hour| hour.state() != owner.state())
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_daylight.owner",
            });
        }
        let prefix = hours.iter().zip(deposits).collect::<Vec<_>>();
        for count in 1..=prefix.len() {
            sunrise.validate_prefix(&prefix[..count])?;
        }
        Ok(Self {
            sunrise,
            hours,
            deposits: deposits.map(Clone::clone),
            owner,
        })
    }
}

impl DirectMaySunrise {
    #[must_use]
    pub const fn noon(&self) -> &DirectMayNoon {
        &self.noon
    }
    #[must_use]
    pub const fn hour(&self) -> &DirectMayHour {
        &self.hour
    }
    #[must_use]
    pub const fn deposit(&self) -> &MayDeposit {
        &self.deposit
    }
    #[must_use]
    pub const fn snow(&self) -> &crate::NativeGroundDrySnow {
        &self.hour.clocks[1].snow
    }
    #[must_use]
    pub const fn cover(&self) -> &crate::snow_cover::SnowCoverState {
        &self.hour.clocks[1].cover
    }
    #[must_use]
    pub fn state(&self) -> &crate::NativeGroundState {
        self.owner.state()
    }

    fn validate_prefix(
        &self,
        extra: &[(&DirectMayHour, &MayDeposit)],
    ) -> Result<(), DirectRuntimeError> {
        self.noon
            .validate_prefix(Some((&self.hour, &self.deposit)), extra)
    }

    fn complete(
        noon: DirectMayNoon,
        clocks: [crate::NativeGroundMayClock; 2],
        record: DirectNativeHourlyReceipt,
        deposit: &MayDeposit,
        owner: crate::NativeGroundConsumer,
    ) -> Result<Self, DirectRuntimeError> {
        validate_may_transport(&record, 12, noon.state(), &clocks[1].state)?;
        validate_occupied_hour(
            (
                noon.state(),
                &noon
                    .hours()
                    .last()
                    .ok_or(DirectRuntimeError::MissingDirectUpstream {
                        upstream: "May noon hour",
                    })?
                    .clocks[1]
                    .snow,
            ),
            (&clocks[1].state, &clocks[1].snow),
            [&clocks[0].report, &clocks[1].report],
            &record.completed.thermal.receipt,
            Some(deposit),
        )?;
        if clocks[1].state != *owner.state() {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_sunrise.owner",
            });
        }
        let hour = DirectMayHour {
            clocks,
            hour: record,
        };
        noon.validate_prefix(Some((&hour, deposit)), &[])?;
        Ok(Self {
            noon,
            hour,
            deposit: deposit.clone(),
            owner,
        })
    }
}

impl DirectMayNoon {
    #[must_use]
    pub const fn six(&self) -> &DirectMaySix {
        &self.six
    }
    #[must_use]
    pub fn hours(&self) -> &[DirectMayHour] {
        &self.hours
    }
    #[must_use]
    pub fn state(&self) -> &crate::NativeGroundState {
        self.owner.state()
    }

    fn complete(
        six: DirectMaySix,
        clocks: Vec<[crate::NativeGroundMayClock; 2]>,
        records: Vec<DirectNativeHourlyReceipt>,
        owner: crate::NativeGroundConsumer,
    ) -> Result<Self, DirectRuntimeError> {
        if records.len() != 6 || clocks.len() != 6 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_noon.hour_count",
            });
        }
        let mut hours = Vec::with_capacity(6);
        for (pair, hour) in clocks.into_iter().zip(records) {
            let pre = hours.last().map_or(six.state(), DirectMayHour::state);
            validate_may_transport(&hour, hours.len() + 6, pre, &pair[1].state)?;
            let old = hours.last().map_or(six.snow(), |last| &last.clocks[1].snow);
            validate_occupied_hour(
                (pre, old),
                (&pair[1].state, &pair[1].snow),
                [&pair[0].report, &pair[1].report],
                &hour.completed.thermal.receipt,
                None,
            )?;
            hours.push(DirectMayHour { clocks: pair, hour });
        }
        if hours
            .last()
            .is_none_or(|hour| hour.state() != owner.state())
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_noon.owner",
            });
        }
        let result = Self { six, hours, owner };
        result.validate_prefix(None, &[])?;
        Ok(result)
    }

    fn validate_prefix(
        &self,
        first_extra: Option<(&DirectMayHour, &MayDeposit)>,
        extra: &[(&DirectMayHour, &MayDeposit)],
    ) -> Result<(), DirectRuntimeError> {
        let arrival = self.six.arrival();
        let initial = arrival.initial_state();
        let last = extra
            .last()
            .map(|(hour, _)| *hour)
            .or_else(|| first_extra.map(|(hour, _)| hour))
            .or_else(|| self.hours.last())
            .ok_or(DirectRuntimeError::MissingDirectUpstream {
                upstream: "May noon hour",
            })?;
        let end = last.state();
        let snow = &last.clocks[1].snow;
        let mut water = snow.upper_mass().as_kg_m2();
        let mut heat = snow.upper_enthalpy().as_j_m2();
        for input in [arrival.snow().receipt(), self.six.deposit()]
            .into_iter()
            .chain(first_extra.map(|(_, deposit)| deposit))
            .chain(extra.iter().map(|(_, deposit)| *deposit))
        {
            water -= input.mass().as_kg_m2();
            heat -= input.enthalpy().as_j_m2();
        }
        for bare in arrival.hours() {
            let r = &bare.receipt;
            heat -= r.q_sw + r.q_lw - r.sensible;
        }
        for r in [self.six.night().report(), self.six.report()]
            .into_iter()
            .chain(
                self.hours
                    .iter()
                    .chain(first_extra.map(|(hour, _)| hour))
                    .chain(extra.iter().map(|(hour, _)| *hour))
                    .flat_map(|h| h.clocks.iter().map(|c| &c.report)),
            )
        {
            water += r.sublimation.as_kg_m2() - r.frost.as_kg_m2();
            heat -= r.snow_sw.as_j_m2()
                + r.snow_lw.as_j_m2()
                + r.snow_sensible.as_j_m2()
                + r.vapor_in.as_j_m2()
                - r.vapor_out.as_j_m2()
                + r.litter_sw.as_j_m2()
                + r.litter_lw.as_j_m2()
                + r.litter_sensible.as_j_m2();
        }
        water += end.litter.total_water.as_kg_m2() - initial.litter.total_water.as_kg_m2();
        heat += end.litter.enthalpy.as_j_m2() - initial.litter.enthalpy.as_j_m2();
        for (a, b) in initial.soil.iter().zip(&end.soil) {
            water += b.total_water.as_kg_m2() - a.total_water.as_kg_m2();
            heat += b.enthalpy.as_j_m2() - a.enthalpy.as_j_m2();
        }
        if initial.soil.len() != end.soil.len() || !(water.abs() <= 1e-9 && heat.abs() <= 1e-6) {
            return Err(DirectRuntimeError::NativeGroundAdmission(
                crate::NativeGroundError::Conservation("May cold prefix"),
            ));
        }
        Ok(())
    }
}

fn validate_may_transport(
    hour: &DirectNativeHourlyReceipt,
    index: usize,
    pre: &crate::NativeGroundState,
    post: &crate::NativeGroundState,
) -> Result<(), DirectRuntimeError> {
    if usize::from(hour.completed.hour_index) != index
        || hour.thermal_prestate != *pre
        || !hour.gross_edges.is_empty()
        || !hour.completed.transport.edge_receipts.is_empty()
        || hour.completed.thermal.poststate != hour.completed.transport.poststate
        || post != &hour.completed.transport.poststate
        || hour.wb14_ingress_mass.as_kg_m2() != 0.0
        || hour.wb14_ingress_energy.as_j_m2() != 0.0
        || hour.wb14_runoff_mass.as_kg_m2() != 0.0
        || hour.wb14_runoff_energy.as_j_m2() != 0.0
    {
        return Err(DirectRuntimeError::DirectDomainViolation {
            field: "may_occupied.transport",
        });
    }
    Ok(())
}

impl DirectMayNight {
    #[must_use]
    pub const fn snow(&self) -> &crate::NativeGroundDrySnow {
        &self.snow
    }

    #[must_use]
    pub const fn cover(&self) -> &crate::snow_cover::SnowCoverState {
        &self.cover
    }

    #[must_use]
    pub const fn report(&self) -> &crate::NativeGroundNightReport {
        &self.report
    }

    #[must_use]
    pub fn state(&self) -> &crate::NativeGroundState {
        self.owner.state()
    }
}

impl DirectMayArrival {
    /// Uses only the hour-six forcing sealed at Direct admission.
    /// No full-hour precipitation or hydraulic transaction is consumed here.
    pub fn advance_night(&self) -> Result<DirectMayNight, DirectRuntimeError> {
        let mut request = self.sixth_hour.clone();
        request.interval.interval_id = 26;
        request.duration_s = 1800.0;
        let mut owner = self.owner.clone();
        let mut snow = self.snow.clone();
        let mut cover = self.cover.clone();
        let report = owner
            .advance_may_night(&mut cover, &mut snow, &request)
            .map_err(DirectRuntimeError::NativeGroundAdmission)?;
        Ok(DirectMayNight {
            snow,
            cover,
            report,
            owner,
        })
    }

    #[must_use]
    pub const fn initial_state(&self) -> &crate::NativeGroundState {
        &self.initial_state
    }
    #[must_use]
    pub const fn snow(&self) -> &crate::NativeGroundDrySnow {
        &self.snow
    }
    #[must_use]
    pub const fn cover(&self) -> &crate::snow_cover::SnowCoverState {
        &self.cover
    }
    #[must_use]
    pub fn hours(&self) -> &[crate::NativeGroundRunReport] {
        &self.hours
    }
    #[must_use]
    pub fn poststates(&self) -> &[crate::NativeGroundState] {
        &self.poststates
    }
    #[must_use]
    pub fn state(&self) -> &crate::NativeGroundState {
        self.owner.state()
    }

    pub fn check_next_bare(
        &self,
        request: &crate::NativeGroundRunRequest,
    ) -> Result<(), DirectRuntimeError> {
        let mut candidate = self.owner.clone();
        candidate
            .consume(request)
            .map(|_| ())
            .map_err(DirectRuntimeError::NativeGroundAdmission)
    }
}

/// Private, non-cloneable actual-hydraulics operand bundle.  It is made only
/// after the hourly proposal has minted its capability and it owns copies of
/// every mutable-looking Direct source operand used after thermal admission.
/// Consequently the planner cannot accidentally read hour B's root/grid
/// inputs while completing origin A.
struct NativeDirectHydraulicHour {
    planner: crate::native_ground::NativeGroundHydraulicPlanner,
    percolation: crate::direct_runtime::subsurface::DirectPercolationInputs,
    subsurface: crate::direct_runtime::subsurface::DirectSubsurfaceComputeInputs,
    root_demand: crate::direct_runtime::DirectNativeGroundRootDemandWitness,
    depths_m: Vec<f64>,
    porosities: Vec<f64>,
    residuals_m: Vec<f64>,
    field_capacities_m: Vec<f64>,
    wb14: crate::direct_runtime::DirectNativeGroundWb14Witness,
}

struct NativeDirectActualSeal {
    sealed: crate::direct_runtime::subsurface::NativeIngressPercolationResult,
    carrier: NativeDirectSealedHydraulicHour,
    recorder_ingress_mass: openwepp_unit_boundary::AreaMass,
    audit: crate::direct_runtime::DirectNativeHydraulicAudit,
    demand_scratch_m: Vec<f64>,
    pre_swu_scratch_m: Option<Vec<f64>>,
}

/// Narrow post-loss hydraulic readback owner.  It owns exactly one daily
/// drainage/lateral run and cannot construct or mutate a Direct frame.
pub struct NativeHydraulicReadbackSession {
    run: crate::direct_runtime::subsurface::NativeDrainageLateralRun,
    layer_count: usize,
    next_hour: usize,
}

#[derive(Clone, Copy)]
pub struct NativeHydraulicReadbackInput<'a> {
    pub interval_id: u64,
    pub hour_index: usize,
    pub day_index: usize,
    pub lane_index: usize,
    pub phases: &'a [crate::NativeGroundSoilPhase],
    pub depths_m: &'a [f64],
    pub porosities: &'a [f64],
    pub residuals_m: &'a [f64],
    pub field_capacities_m: &'a [f64],
    pub percolation: &'a crate::direct_runtime::subsurface::DirectPercolationInputs,
    pub subsurface: &'a crate::direct_runtime::subsurface::DirectSubsurfaceComputeInputs,
    pub root_demand: &'a crate::direct_runtime::DirectNativeGroundRootDemandWitness,
    pub wb14_ingress_m: f64,
}

pub struct NativeHydraulicReadbackHour {
    pub demand_scratch_m: Vec<f64>,
    pub pre_swu_scratch_m: Option<Vec<f64>>,
    pub tile_drainage_after_m: f64,
    pub gross_edges: Vec<NativeHydraulicReadbackEdge>,
    pub pmet_demand_m: f64,
    pub audit: crate::direct_runtime::native_pmet::NativePmetSealedAudit,
}

/// Narrow public owner for the existing WB14 daily receiver.  This is a
/// readback adapter, not a second runoff implementation: it maps the public
/// V6 inputs onto the same private receiver used by the Direct transaction.
pub struct NativeWb14ReadbackSession {
    receiver: crate::direct_runtime::runoff::native_wb14_receiver::NativeWb14Receiver,
}

#[derive(Clone, Copy)]
pub struct NativeWb14ReadbackDay<'a> {
    pub conductivity: openwepp_unit_boundary::LinearRateMetersPerSecond,
    pub matric_potential: openwepp_unit_boundary::WaterDepthMeters,
    pub storage_capacity: openwepp_unit_boundary::WaterDepthMeters,
    pub depression_storage_capacity: openwepp_unit_boundary::WaterDepthMeters,
    pub start: openwepp_unit_boundary::ElapsedTimeSeconds,
    pub end: openwepp_unit_boundary::ElapsedTimeSeconds,
    pub provider: &'a str,
    pub tile: &'a str,
    pub area: &'a str,
    pub receiver_lineage: &'a str,
    pub day_index: usize,
}

#[derive(Clone, Copy)]
pub struct NativeWb14ReadbackHour<'a> {
    pub interval_id: u64,
    pub hour_index: usize,
    pub start: openwepp_unit_boundary::ElapsedTimeSeconds,
    pub end: openwepp_unit_boundary::ElapsedTimeSeconds,
    pub source_lineage: &'a str,
    pub drain_mass: openwepp_unit_boundary::AreaMass,
    pub drain_energy: openwepp_unit_boundary::AreaEnergy,
    /// Sealed upstream liquid receipts in the production pool order, after
    /// the local floor-drain receipt.
    pub inter_ofe_receipts: &'a [NativeWb14ReadbackInterOfeReceipt<'a>],
}

#[derive(Clone, Copy)]
pub struct NativeWb14ReadbackInterOfeReceipt<'a> {
    pub source_lineage: &'a str,
    pub mass: openwepp_unit_boundary::AreaMass,
    pub energy: openwepp_unit_boundary::AreaEnergy,
}

fn native_wb14_ordered_receipts(
    local: &crate::direct_runtime::runoff::native_wb14_receiver::NativeWb14HourlyReceipt,
    imports: &[NativeWb14ReadbackInterOfeReceipt<'_>],
    component_field: &'static str,
    hour_field: &'static str,
) -> Result<Vec<crate::direct_runtime::runoff::native_wb14_receiver::NativeWb14HourlyReceipt>, DirectRuntimeError> {
    use crate::direct_runtime::runoff::native_wb14_receiver::NativeWb14HourlyReceipt;
    let mut receipts = vec![local.clone()];
    for (component_index, receipt) in imports.iter().enumerate() {
        let component_offset = u64::try_from(component_index).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: component_field })?;
        let hour_offset = u64::try_from(local.hour).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: hour_field })?.checked_mul(3).and_then(|value| value.checked_add(component_offset)).ok_or(DirectRuntimeError::DirectDomainViolation { field: component_field })?;
        let id = u64::MAX.checked_sub(hour_offset).ok_or(DirectRuntimeError::DirectDomainViolation { field: component_field })?;
        receipts.push(NativeWb14HourlyReceipt { id, provider: local.provider.clone(), tile: local.tile.clone(), area: local.area.clone(), day: local.day, hour: local.hour, start: local.start, end: local.end, source_lineage: receipt.source_lineage.to_owned(), receiver_lineage: local.receiver_lineage.clone(), mass: receipt.mass, energy: receipt.energy });
    }
    Ok(receipts)
}

pub struct NativeWb14ReadbackProposal {
    pub ingress_m: f64,
    pub ingress_energy_j_m2: f64,
    pub infiltration_m: f64,
    pub retention_m: f64,
    pub runoff_m: f64,
    pub infiltration_energy_j_m2: f64,
    pub retention_energy_j_m2: f64,
    pub runoff_energy_j_m2: f64,
}

impl NativeWb14ReadbackSession {
    pub fn new(day: NativeWb14ReadbackDay<'_>) -> Result<Self, DirectRuntimeError> {
        use crate::direct_runtime::runoff::native_wb14_receiver::{NativeWb14DayOrigin, NativeWb14Receiver};
        Ok(Self { receiver: NativeWb14Receiver::new(day.conductivity, day.matric_potential, day.storage_capacity, day.depression_storage_capacity, NativeWb14DayOrigin::new(day.start, day.end)?)? })
    }

    pub fn propose_hour(
        &mut self,
        day: NativeWb14ReadbackDay<'_>,
        hour: NativeWb14ReadbackHour<'_>,
    ) -> Result<NativeWb14ReadbackProposal, DirectRuntimeError> {
        use crate::direct_runtime::runoff::native_wb14_receiver::{Binding, NativeWb14HourlyReceipt};
        let binding = Binding { provider: day.provider.to_owned(), tile: day.tile.to_owned(), area: day.area.to_owned(), day: day.day_index, receiver_lineage: day.receiver_lineage.to_owned() };
        let local = NativeWb14HourlyReceipt { id: hour.interval_id, provider: day.provider.to_owned(), tile: day.tile.to_owned(), area: day.area.to_owned(), day: day.day_index, hour: hour.hour_index, start: hour.start, end: hour.end, source_lineage: hour.source_lineage.to_owned(), receiver_lineage: day.receiver_lineage.to_owned(), mass: hour.drain_mass, energy: hour.drain_energy };
        let receipts = native_wb14_ordered_receipts(&local, hour.inter_ofe_receipts, "native_wb14_readback.component", "native_wb14_readback.hour")?;
        let (next, proposal) = self.receiver.propose_hour(binding, hour.hour_index, receipts)?;
        self.receiver = next;
        Ok(NativeWb14ReadbackProposal { ingress_m: proposal.infiltration.as_meters() + proposal.retention.as_meters(), ingress_energy_j_m2: proposal.infiltration_energy.as_j_m2() + proposal.retention_energy.as_j_m2(), infiltration_m: proposal.infiltration.as_meters(), retention_m: proposal.retention.as_meters(), runoff_m: proposal.runoff.as_meters(), infiltration_energy_j_m2: proposal.infiltration_energy.as_j_m2(), retention_energy_j_m2: proposal.retention_energy.as_j_m2(), runoff_energy_j_m2: proposal.runoff_energy.as_j_m2() })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum NativeHydraulicReadbackEdge {
    ExternalIngress { receiver_layer: usize, amount_m: f64 },
    Internal { donor_layer: usize, receiver_layer: usize, amount_m: f64, source: crate::direct_runtime::DirectNativeHydraulicInternalSource },
    ExternalEgress { donor_layer: usize, amount_m: f64, sink: &'static str },
}

impl NativeHydraulicReadbackSession {
    pub fn new(layer_count: usize) -> Result<Self, DirectRuntimeError> {
        Ok(Self { run: crate::direct_runtime::subsurface::NativeDrainageLateralRun::new(layer_count)?, layer_count, next_hour: 0 })
    }

    pub fn reconstruct_hour(
        &mut self,
        input: NativeHydraulicReadbackInput<'_>,
    ) -> Result<NativeHydraulicReadbackHour, DirectRuntimeError> {
        if input.hour_index != self.next_hour || input.hour_index >= 24 || input.interval_id == 0 || input.phases.len() != self.layer_count || input.phases.len() != input.depths_m.len()
            || input.phases.len() != input.porosities.len() || input.phases.len() != input.residuals_m.len()
            || input.phases.len() != input.field_capacities_m.len() || !input.wb14_ingress_m.is_finite()
            || input.wb14_ingress_m < 0.0 { return Err(DirectRuntimeError::DirectDomainViolation { field: "native_hydraulic_readback.input" }); }
        let id = crate::direct_runtime::native_pmet::NativePmetPlanId(input.interval_id);
        let anchor = crate::direct_runtime::native_pmet::anchor_native_pmet(id, u8::try_from(input.hour_index + 1).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "native_hydraulic_readback.hour" })?, input.phases, input.depths_m, input.porosities, input.residuals_m, input.field_capacities_m).map_err(DirectRuntimeError::NativePmetAdmission)?;
        let percolated = crate::direct_runtime::subsurface::run_native_ingress_percolation(anchor, id, input.percolation, input.wb14_ingress_m)?;
        let demand_scratch_m = percolated.plan.anchored_scratch_m(id).map_err(DirectRuntimeError::NativePmetAdmission)?.to_vec();
        let capped = crate::direct_runtime::subsurface::bind_native_demand_and_pore_cap(percolated, id, input.root_demand)?;
        let sealed = crate::direct_runtime::subsurface::seal_native_drainage_lateral_and_swu(capped, id, input.subsurface, input.day_index, input.lane_index, input.hour_index, &mut self.run)?;
        let audit = sealed.plan.sealed_audit(id).map_err(DirectRuntimeError::NativePmetAdmission)?;
        let gross_edges = sealed.recorder.edges.iter().map(|edge| match edge {
            crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalIngress { receiver_layer, amount_m } => NativeHydraulicReadbackEdge::ExternalIngress { receiver_layer: *receiver_layer, amount_m: *amount_m },
            crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::Internal { donor_layer, receiver_layer, amount_m, source } => NativeHydraulicReadbackEdge::Internal { donor_layer: *donor_layer, receiver_layer: *receiver_layer, amount_m: *amount_m, source: *source },
            crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalEgress { donor_layer, amount_m, sink } => NativeHydraulicReadbackEdge::ExternalEgress { donor_layer: *donor_layer, amount_m: *amount_m, sink: match sink { crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::BottomPercolation => "BottomPercolation", crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::TileDrain => "TileDrain", crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::Lateral => "Lateral", crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::TopSaturation => "TopSaturation", crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::Plant => "Plant" } } }).collect();
        self.next_hour += 1;
        Ok(NativeHydraulicReadbackHour { demand_scratch_m, pre_swu_scratch_m: sealed.pre_swu_scratch_m, tile_drainage_after_m: self.run.tile_drainage_m(), gross_edges, pmet_demand_m: audit.demand_m(), audit })
    }
}

struct NativeDirectIngressCustody {
    recorder_ingress_mass: openwepp_unit_boundary::AreaMass,
    transport_edges: Vec<crate::native_ground::NativeGroundLiquidTransfer>,
}

#[derive(Clone, Copy)]
struct NativeIngressAggregate {
    recorder_ingress_mass: f64,
    recorder_ingress_abs_mass: f64,
    ingress_count: usize,
}

/// Opaque actual Direct seal.  Its fields are private to this module: the
/// native owner can complete only this carrier, never an origin/raw-edge pair.
#[derive(Debug)]
pub(crate) struct NativeDirectSealedHydraulicHour {
    planner: crate::native_ground::NativeGroundHydraulicPlanner,
    seal_capability: Arc<()>,
    transport_edges: Vec<crate::native_ground::NativeGroundLiquidTransfer>,
}

impl NativeDirectSealedHydraulicHour {
    /// This is intentionally not a completion API: only the native planner's
    /// associated carrier completion consumes these opaque parts.  There is
    /// no public route which accepts independently supplied edges or planner.
    pub(crate) fn into_completion_parts(
        self,
    ) -> (
        crate::native_ground::NativeGroundHydraulicPlanner,
        Arc<()>,
        Vec<crate::native_ground::NativeGroundLiquidTransfer>,
    ) {
        (self.planner, self.seal_capability, self.transport_edges)
    }

    fn finish(
        self,
    ) -> Result<
        (
            crate::native_ground::NativeGroundConsumer,
            crate::native_ground::NativeGroundCompletedHourly,
        ),
        DirectRuntimeError,
    > {
        crate::native_ground::NativeGroundHydraulicPlanner::finish_sealed_direct_hour(self)
            .map_err(DirectRuntimeError::NativeGroundAdmission)
    }
}

impl NativeDirectHydraulicHour {
    fn audit(
        &self,
        selected_pmet: crate::direct_runtime::native_pmet::NativePmetSealedAudit,
    ) -> crate::direct_runtime::DirectNativeHydraulicAudit {
        crate::direct_runtime::DirectNativeHydraulicAudit {
            root_demand: self.root_demand.clone(),
            percolation: self.percolation.clone(),
            subsurface: self.subsurface.clone(),
            depths_m: self.depths_m.clone(),
            porosities: self.porosities.clone(),
            residuals_m: self.residuals_m.clone(),
            field_capacities_m: self.field_capacities_m.clone(),
            wb14: self.wb14.clone(),
            selected_pmet,
        }
    }

    fn advance_and_seal(
        self,
        native_ingress_m: openwepp_unit_boundary::WaterDepthMeters,
        wb14_ingress_energy: openwepp_unit_boundary::AreaEnergy,
        native_tail: &mut crate::direct_runtime::subsurface::NativeDrainageLateralRun,
    ) -> Result<NativeDirectActualSeal, DirectRuntimeError> {
        let context = self.planner.execution_context();
        let phases = self
            .planner
            .soil_phase_snapshot()
            .map_err(DirectRuntimeError::NativeGroundAdmission)?;
        let plan_id = crate::direct_runtime::native_pmet::NativePmetPlanId(
            context.request.interval.interval_id,
        );
        let anchor = crate::direct_runtime::native_pmet::anchor_native_pmet(
            plan_id,
            u8::try_from(context.hour_index + 1).map_err(|_| {
                DirectRuntimeError::DirectDomainViolation {
                    field: "native_pmet.hour",
                }
            })?,
            &phases,
            &self.depths_m,
            &self.porosities,
            &self.residuals_m,
            &self.field_capacities_m,
        )
        .map_err(DirectRuntimeError::NativePmetAdmission)?;
        let percolated = crate::direct_runtime::subsurface::run_native_ingress_percolation(
            anchor,
            plan_id,
            &self.percolation,
            native_ingress_m.as_meters(),
        )?;
        let demand_scratch_m = percolated
            .plan
            .anchored_scratch_m(plan_id)
            .map_err(DirectRuntimeError::NativePmetAdmission)?
            .to_vec();
        let capped = crate::direct_runtime::subsurface::bind_native_demand_and_pore_cap(
            percolated,
            plan_id,
            &self.root_demand,
        )?;
        let sealed = crate::direct_runtime::subsurface::seal_native_drainage_lateral_and_swu(
            capped,
            plan_id,
            &self.subsurface,
            context.day_index,
            context.lane_index,
            context.hour_index,
            native_tail,
        )?;
        sealed
            .plan
            .sealed_scratch_m(plan_id)
            .map_err(DirectRuntimeError::NativePmetAdmission)?;
        let wb14_ingress_mass = native_ingress_m.as_meters() * 1000.0;
        let custody = DirectFrameExecutor::admit_native_transport_edges(
            &sealed.recorder.edges,
            wb14_ingress_mass,
            wb14_ingress_energy.as_j_m2(),
        )?;
        let selected_pmet = sealed
            .plan
            .sealed_audit(plan_id)
            .map_err(DirectRuntimeError::NativePmetAdmission)?;
        let audit = self.audit(selected_pmet);
        let pre_swu_scratch_m = sealed.pre_swu_scratch_m.clone();
        Ok(NativeDirectActualSeal {
            carrier: NativeDirectSealedHydraulicHour {
                seal_capability: self.planner.capability(),
                planner: self.planner,
                transport_edges: custody.transport_edges,
            },
            sealed,
            recorder_ingress_mass: custody.recorder_ingress_mass,
            audit,
            demand_scratch_m,
            pre_swu_scratch_m,
        })
    }
}

fn v4_external_egress_edge_matches(
    edge: &crate::direct_runtime::DirectNativeTransportEdgeSnapshot<'_>,
    donor_layer: usize,
    sink: &str,
    expected_mass: f64,
) -> bool {
    let expected_receiver = format!("native-hydraulic-{sink}");
    matches!(edge.transfer(), crate::NativeGroundLiquidTransfer::ExternalEgress {
        donor_layer: actual_layer, donor_lineage, receiver_lineage, mass,
    } if *actual_layer == donor_layer
        && donor_lineage == &format!("soil-layer:{donor_layer}")
        && receiver_lineage == &expected_receiver
        && mass.as_kg_m2().to_bits() == expected_mass.to_bits()
        && edge.mass().as_kg_m2().to_bits() == expected_mass.to_bits()
        && edge.donor_debit_mass().is_some_and(|value| value.as_kg_m2().to_bits() == expected_mass.to_bits())
        && edge.donor_debit_enthalpy().is_some_and(|value| value.as_j_m2().to_bits() == edge.enthalpy().as_j_m2().to_bits())
        && edge.receiver_credit_mass().is_none()
        && edge.receiver_credit_enthalpy().is_none())
}

impl DirectFrameExecutor {
    #[must_use]
    pub fn new(mode: DirectExecutorMode) -> Self {
        DIRECT_AUDIT.record_executor_construction();
        Self { mode }
    }

    #[must_use]
    pub const fn mode(&self) -> DirectExecutorMode {
        self.mode
    }

    // INV-NATIVEGROUND-030. The lower operator has no file custody. Match
    // every numerical operand to the admitted projection before execution.
    #[allow(clippy::float_cmp, reason = "Closed, exact projection equality.")]
    fn validate_may_inputs(
        frame: &DirectRunFrame,
        day: &DirectPublicationDayInput,
    ) -> Result<(), DirectRuntimeError> {
        let invalid = || DirectRuntimeError::DirectDomainViolation {
            field: "may_arrival.initial_frame",
        };
        let model = crate::produce_rme_modeled_native_initial_column().map_err(|_| invalid())?;
        let column = model.direct_initial_column();
        let layers = model.direct_subsurface_layers();
        let water = column
            .state
            .soil
            .iter()
            .map(|l| l.total_water.as_kg_m2())
            .sum::<f64>()
            / 1000.0;
        let mut lane = DirectLaneConstructorInputs::from_topology(0, 1, 1)?;
        lane.water.soil_water_m = water;
        lane.subsurface_layers.clone_from(&layers);
        let expected = DirectRunFrame::from_typed_inputs_with_native(
            DirectRunConstructorInputs::new(frame.identity, vec![lane]),
            vec![Some(Box::new(column))],
        )?;
        if frame != &expected {
            return Err(invalid());
        }
        let invalid = || DirectRuntimeError::DirectDomainViolation {
            field: "may_arrival.hourly_packet",
        };
        let packet = day.native_ground_day_input.as_ref().ok_or_else(invalid)?;
        let mut expected = DirectPublicationDayInput::calendar_only(day.calendar);
        expected.initial_soil_water_m = Some(water);
        expected.percolation_inputs = Some(DirectPercolationInputs {
            water_balance_cadence: DirectWaterBalanceCadence::Hourly,
            soil_water_initial_m: water,
            lane_substeps: 24,
            layers: layers.clone(),
            ..DirectPercolationInputs::neutral()
        });
        expected.subsurface_compute_inputs = Some(DirectSubsurfaceComputeInputs {
            avg_slope: 13.2_f64.to_radians().tan(),
            slope_length_m: 1.0,
            lane_substeps: 24,
            soil_depth_m: 1.42,
            layers: layers.into_iter().map(Into::into).collect(),
            ..DirectSubsurfaceComputeInputs::neutral()
        });
        expected
            .native_ground_day_input
            .clone_from(&day.native_ground_day_input);
        let wb = &packet.wb14;
        let root = &packet.root_demand;
        if day != &expected
            || packet.identity.start.as_seconds() != 0.0
            || wb.effective_conductivity.as_meters_per_second() != 8.616_542_538_007_411e-6
            || wb.matric_potential.as_meters() != 0.006_648_492_597_523_755
            || wb.storage_capacity.as_meters() != 0.022_841_766_739_259_27
            || wb.depression_storage_capacity.as_meters() != 0.0
            || wb.receiver_lineage != "RME-plant-free-unadjusted"
            || root.source_lineage
                != "RME-owner-plant-free-v1;management-sha256=6f5556700c45f29a917f4a0a40339a9c1a60413485037e0ed9f4284cb3fb58e9"
            || root.root_depth_m.as_meters() != 0.0
            || root.lai.as_f64() != 0.0
            || root.management_pltol.is_some()
            || !matches!(&root.demand, DirectNativeGroundDemandWitness::Pt {eu_m} if eu_m.as_meters() == 0.005_004_554_742_927_971)
        {
            return Err(invalid());
        }
        Self::validate_may_point(packet)
    }

    #[allow(
        clippy::float_cmp,
        reason = "Frozen hourly inputs require exact agreement."
    )]
    fn validate_may_point(
        packet: &DirectNativeGroundHourlyDayInput,
    ) -> Result<(), DirectRuntimeError> {
        let invalid = || DirectRuntimeError::DirectDomainViolation {
            field: "may_arrival.hourly_packet",
        };
        let mut lines = include_str!("may_point.txt").lines();
        for (index, (request, rain)) in packet
            .requests
            .iter()
            .zip(&packet.rain_receipts)
            .enumerate()
        {
            let row = lines
                .next()
                .ok_or_else(invalid)?
                .split_ascii_whitespace()
                .map(str::parse::<f64>)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| invalid())?;
            let [air, q, east, north, p, _, lw, vb, vd, nb, nd] = row[..] else {
                return Err(invalid());
            };
            let b = &request.boundary;
            let f = &request.forcing;
            if request.interval.interval_id != index as u64 + 1
                || request.trace
                || b.pai != 0.0
                || b.canopy_provider_id.is_some()
                || !b.neutral
                || [
                    b.pressure_pa,
                    b.wind_m_s,
                    b.reference_height_m,
                    b.displacement_m,
                    b.momentum_roughness_m,
                    b.ground_roughness_m,
                    b.vis_albedo,
                    b.nir_albedo,
                    b.emissivity,
                ] != [
                    p,
                    east.hypot(north),
                    10.0,
                    0.0,
                    0.01,
                    0.01,
                    0.10,
                    0.18,
                    0.96,
                ]
                || [
                    f.boundary_temperature.as_kelvin(),
                    f.specific_humidity_kg_kg,
                    f.lw_down_w_m2,
                    f.sw_direct_vis_w_m2,
                    f.sw_diffuse_vis_w_m2,
                    f.sw_direct_nir_w_m2,
                    f.sw_diffuse_nir_w_m2,
                ] != [air, q, lw, vb, vd, nb, nd]
                || f.rain_kg_m2_s != 0.0
                || f.ground_snow_kg_m2 != 0.0
                || f.terminal_packet
                || rain.mass.as_kg_m2() != 0.0
                || rain.enthalpy.as_j_m2() != 0.0
                || rain.temperature.as_kelvin() != 273.15
                || rain.receiver_lineage != format!("RME-May-no-rain-{}", index + 1)
            {
                return Err(invalid());
            }
        }
        if lines.next().is_some() {
            return Err(invalid());
        }
        Ok(())
    }

    /// Executes only the authenticated five-hour May candidate prefix and
    /// installs its right-endpoint dry receipt.  The caller frame is borrowed
    /// immutably and therefore cannot receive a day commit from this route.
    pub fn run_rme_may_arrival(
        &self,
        frame: &DirectRunFrame,
        day: &DirectPublicationDayInput,
        receipt: &MayDeposit,
    ) -> Result<DirectMayArrival, DirectRuntimeError> {
        let inputs = MayInputs {
            first: receipt,
            second: None,
            third: None,
            daylight: None,
            through_noon: false,
        };
        match self.may_prefix(frame, day, &inputs)? {
            NativePrefix::Arrival(value) => Ok(*value),
            _ => Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_arrival.endpoint",
            }),
        }
    }

    /// Completes the sixth Direct hour on the original WB14 and hydraulic trajectory.
    pub fn run_rme_may_six(
        &self,
        frame: &DirectRunFrame,
        day: &DirectPublicationDayInput,
        first: &MayDeposit,
        second: &MayDeposit,
    ) -> Result<DirectMaySix, DirectRuntimeError> {
        let inputs = MayInputs {
            first,
            second: Some(second),
            third: None,
            daylight: None,
            through_noon: false,
        };
        match self.may_prefix(frame, day, &inputs)? {
            NativePrefix::Six(value) => Ok(*value),
            _ => Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_six.endpoint",
            }),
        }
    }

    /// Continue the sealed May candidate through the final dark hour.
    pub fn run_rme_may_noon(
        &self,
        frame: &DirectRunFrame,
        day: &DirectPublicationDayInput,
        first: &MayDeposit,
        second: &MayDeposit,
    ) -> Result<DirectMayNoon, DirectRuntimeError> {
        let inputs = MayInputs {
            first,
            second: Some(second),
            third: None,
            daylight: None,
            through_noon: true,
        };
        match self.may_prefix(frame, day, &inputs)? {
            NativePrefix::Noon(result) => Ok(*result),
            _ => Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_noon.endpoint",
            }),
        }
    }

    /// Continue the sealed May cold prefix through the first sunrise hour.
    pub fn run_rme_may_sunrise(
        &self,
        frame: &DirectRunFrame,
        day: &DirectPublicationDayInput,
        first: &MayDeposit,
        second: &MayDeposit,
        third: &MayDeposit,
    ) -> Result<DirectMaySunrise, DirectRuntimeError> {
        let inputs = MayInputs {
            first,
            second: Some(second),
            third: Some(third),
            daylight: None,
            through_noon: true,
        };
        match self.may_prefix(frame, day, &inputs)? {
            NativePrefix::Sunrise(result) => Ok(*result),
            _ => Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_sunrise.endpoint",
            }),
        }
    }

    /// Continue the authenticated May candidate through three daylight hours.
    pub fn run_rme_may_daylight(
        &self,
        frame: &DirectRunFrame,
        day: &DirectPublicationDayInput,
        first: &MayDeposit,
        second: &MayDeposit,
        third: &MayDeposit,
        later: [&MayDeposit; 3],
    ) -> Result<DirectMayDaylight, DirectRuntimeError> {
        let inputs = MayInputs {
            first,
            second: Some(second),
            third: Some(third),
            daylight: Some(later),
            through_noon: true,
        };
        match self.may_prefix(frame, day, &inputs)? {
            NativePrefix::Daylight(result) => Ok(*result),
            _ => Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_daylight.endpoint",
            }),
        }
    }

    fn may_prefix(
        &self,
        frame: &DirectRunFrame,
        day: &DirectPublicationDayInput,
        inputs: &MayInputs<'_>,
    ) -> Result<NativePrefix, DirectRuntimeError> {
        let receipt = inputs.first;
        if self.mode != DirectExecutorMode::ProductionDirect
            || frame.identity != DirectRunIdentity::new(20_240_501, 1, 1, 1)?
            || frame.laned_active.is_some()
            || day.calendar.year != 2024
            || day.calendar.month != 5
            || day.calendar.day_of_month != 1
            || day.calendar.julian_day != 122
            || day.calendar.water_year != 2024
        {
            return Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                source: "May arrival selector",
            });
        }
        let provenance = receipt.vapor_pressure_provenance();
        if provenance.convention()
            != openwepp_meteorology::precipitation_caloric::HumidityConvention::DirectVaporPressure
            || provenance.conversion_method() != "External e=PS*q/(0.622+0.378*q)"
            || provenance.conversion_reference() != "NOAA flux handbook PSD-311v3 specific humidity"
            || provenance.units() != "Pa"
            || receipt.mass().as_kg_m2().to_bits() != 0.0036_f64.to_bits()
            || receipt.enthalpy().as_j_m2().to_bits() != (-17.540_609_330_314_524_f64).to_bits()
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_arrival.receipt",
            });
        }
        Self::validate_may_inputs(frame, day)?;
        let mut day_frame = frame.seed_day_frame(0, 0)?;
        Self::apply_publication_day_input(&mut day_frame, day)?;
        Self::run_native_hour_prefix_hydrology_candidate(
            &mut day_frame,
            &mut DirectExecutionCounters::default(),
            Some(inputs),
            None,
        )
    }

    fn install_may_arrival(
        owner: &mut crate::NativeGroundConsumer,
        initial_state: crate::NativeGroundState,
        completed: &[crate::direct_runtime::DirectNativeHourlyReceipt],
        sixth_hour: crate::NativeGroundRunRequest,
        receipt: &MayDeposit,
    ) -> Result<DirectMayArrival, DirectRuntimeError> {
        use crate::snow_cover::{
            SnowCoverClockIdentity, SnowCoverMaterialObservation, SnowCoverSiteIdentity,
            SnowCoverSourceRegime, SnowCoverStartObservation, SnowCoverState, SnowFraction,
            SnowMassKgM2, SnowReceiptIdentity, SnowRepresentation, begin_cover_clock,
            complete_cover_clock,
        };
        let hours = completed
            .iter()
            .map(|h| h.completed.thermal.clone())
            .collect();
        let poststates = completed
            .iter()
            .map(|h| h.completed.transport.poststate.clone())
            .collect();
        let zero =
            SnowMassKgM2::new(0.0).map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "may_arrival.cover",
            })?;
        let mut cover = SnowCoverState::new(
            SnowFraction::new(0.0).map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "may_arrival.cover",
            })?,
            zero,
            zero,
            SnowCoverSiteIdentity {
                tile: 1,
                provider: 2,
                sigma_topo_m: 25.0,
            },
            SnowCoverClockIdentity {
                tile: 1,
                provider: 2,
                ordinal: 0,
                exact_start_seconds: 0,
                exact_end_seconds: 1800,
            },
            SnowCoverSourceRegime::SelectedNonlakeNonurban,
        )
        .map_err(|_| DirectRuntimeError::DirectDomainViolation {
            field: "may_arrival.cover",
        })?;
        for ordinal in 0..9_u64 {
            let clock = cover.next_clock().clone();
            let source = SnowReceiptIdentity {
                clock,
                receipt_id: format!("May absent cover clock {ordinal}"),
            };
            let proposal = begin_cover_clock(
                &cover,
                SnowCoverStartObservation {
                    representation: SnowRepresentation::Absent,
                    snow: zero,
                    snowfall: zero,
                    snowfall_id: source.clone(),
                },
                ordinal + 1,
            )
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "may_arrival.cover",
            })?;
            cover = complete_cover_clock(
                &proposal,
                SnowCoverMaterialObservation {
                    proposal_id: ordinal + 1,
                    end_representation: SnowRepresentation::Absent,
                    end_snow: zero,
                    current_drainage: zero,
                    snowfall_id: source,
                    snowfall: zero,
                    history_receipts: Vec::new(),
                },
            )
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "may_arrival.cover",
            })?
            .state;
        }
        let source = SnowReceiptIdentity {
            clock: cover.next_clock().clone(),
            receipt_id: "GFS-sflux-20240501T00Z-f005-RME-dry-endpoint".to_string(),
        };
        let mut snow = None;
        owner
            .install_snow_deposition_at_completed_clock(
                &mut cover, &mut snow, 25, source, receipt, 100.0,
            )
            .map_err(DirectRuntimeError::NativeGroundAdmission)?;
        let snow = snow.ok_or(DirectRuntimeError::DirectDomainViolation {
            field: "may_arrival.snow",
        })?;
        Ok(DirectMayArrival {
            sixth_hour,
            initial_state,
            snow,
            cover,
            hours,
            poststates,
            owner: owner.clone(),
        })
    }

    pub fn run_skeleton(
        &self,
        frame: &mut DirectRunFrame,
    ) -> Result<DirectExecutionReport, DirectRuntimeError> {
        if frame
            .lanes
            .iter()
            .any(|lane| lane.native_ground_owner.is_some())
        {
            return Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                source: "native lane column",
            });
        }
        DIRECT_AUDIT.record_skeleton_run();
        // D15A: the active owner is a publication-stream integration; a
        // skeleton run with the selector present would silently not route,
        // which is exactly the shadow-only-activation shape rev 27 forbids.
        if frame.laned_active.is_some() {
            return Err(DirectRuntimeError::DirectKernelGuardFailure {
                phase: "laned_active_selector",
                detail: "the skeleton executor does not support the active routing owner; use the publication stream".to_string(),
            });
        }
        let mut phase_view_count = 0_u64;
        let mut counters = DirectExecutionCounters::default();
        let phase_plan = *frame.phase_plan.phases();

        let transfer_span_report = frame.run_r3c_lane_transfer_span()?;
        counters.record_span(
            transfer_span_report.phase_entry_count,
            transfer_span_report.direct_compute_count,
            transfer_span_report.state_mutation_count,
            transfer_span_report.downstream_operand_count,
            transfer_span_report.shadow_projection_count,
            transfer_span_report.compatibility_edge_invocation_count,
        );

        for day_index in 0..frame.identity.day_count {
            for lane_index in 0..frame.identity.lane_count {
                let winter_frost_compute_inputs = frame
                    .lanes
                    .get(lane_index)
                    .and_then(|lane| lane.day_inputs.get(day_index))
                    .and_then(|day_inputs| day_inputs.winter_frost_compute_inputs.clone());
                let mut day_frame = frame.seed_day_frame(lane_index, day_index)?;
                Self::run_day_spans(
                    &mut day_frame,
                    &mut counters,
                    winter_frost_compute_inputs.as_ref(),
                )
                .map_err(|source| {
                    Self::day_execution_failure(&day_frame, lane_index, day_index, &source)
                })?;
                for phase in phase_plan {
                    let view = day_frame.phase_view(phase);
                    let _phase = view.phase();
                    phase_view_count += 1;
                    counters.record_phase_status(phase, Self::phase_lifecycle_status(phase));
                }
                if Self::publish_dynamic_transfer_to_downstream(frame, &day_frame)?.is_some() {
                    counters.record_dynamic_transfer_publication();
                }
                if Self::publish_erosion_inflow_to_downstream(frame, &day_frame)? {
                    counters.record_dynamic_transfer_publication();
                }
                frame.commit_day_frame(&day_frame)?;
                counters.record_day_frame_commit();
            }
        }

        Ok(DirectExecutionReport {
            mode: self.mode,
            lane_count: frame.lanes.len(),
            day_count: frame.identity.day_count,
            planned_phase_count: frame.phase_plan.len(),
            canonical_phase_entry_count: phase_view_count,
            phase_view_count,
            phase_status_counts: counters.phase_status_counts(),
            phase_span_run_count: counters.spans,
            direct_phase_entry_count: counters.entries,
            direct_compute_count: counters.computes,
            state_mutation_count: counters.mutations,
            downstream_operand_count: counters.downstream_operands,
            shadow_projection_count: counters.shadows,
            compatibility_edge_invocation_count: counters.compatibility_edges,
            day_frame_commit_count: counters.day_frame_commits,
        })
    }

    pub fn run_publication_capture(
        &self,
        frame: &mut DirectRunFrame,
        metadata: DirectPublicationRunMetadata,
        calendar_days: &[DirectPublicationCalendarDay],
    ) -> Result<DirectPublicationExecution, DirectRuntimeError> {
        let day_inputs = calendar_days
            .iter()
            .copied()
            .map(DirectPublicationDayInput::calendar_only)
            .collect::<Vec<_>>();
        self.run_publication_capture_with_day_inputs(frame, metadata, &day_inputs)
    }

    /// Capture the one committed native daily result without entering any
    /// legacy row, ET, erosion, routing, or output callback path.
    #[allow(
        clippy::too_many_lines,
        reason = "The closed native result boundary validates topology, committed cursor, calendar, and source before it can advance custody."
    )]
    pub fn run_rme_native_daily_audit_capture_with_interleaved_day_inputs<F>(
        &self,
        frame: &mut DirectRunFrame,
        mut build_day_input: F,
    ) -> Result<DirectNativeDailyAuditExecution, DirectRuntimeError>
    where
        F: FnMut(
            &DirectRunFrame,
            usize,
            usize,
        ) -> Result<DirectPublicationDayInput, DirectRuntimeError>,
    {
        let june_singleton = frame.identity.run_id == 20_240_630
            && frame.identity.hillslope_id == 1
            && frame.identity.lane_count == 1
            && frame.identity.day_count == 1;
        let june_2022_pair = frame.identity.run_id == 20_220_622
            && frame.identity.hillslope_id == 1
            && frame.identity.lane_count == 1
            && frame.identity.day_count == 2;
        if !june_singleton && !june_2022_pair {
            return Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                source: "native daily result topology",
            });
        }
        if self.mode != DirectExecutorMode::ProductionDirect || frame.laned_active.is_some() {
            return Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                source: "native daily audit mode",
            });
        }
        let before = frame.clone();
        let result = (|| {
            let lane = frame
                .lanes
                .first()
                .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                    lane_index: 0,
                    lane_count: 0,
                })?;
            let owner = lane.native_ground_owner.as_ref().ok_or(
                DirectRuntimeError::UnsupportedNativeGroundJoin {
                    source: "native daily result owner",
                },
            )?;
            if owner.supplied_binding().is_some() {
                return Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                    source: "native daily result supplied anchor",
                });
            }
            // The existing native owner is the sole cursor authority.  This
            // intentionally has no caller-controlled day argument: a pair
            // can advance only from no committed interval to 1--24, then
            // from its committed midnight to 25--48.
            let day_index = match owner.consumer.last_identity() {
                None if june_singleton || june_2022_pair => 0,
                Some(cursor)
                    if june_2022_pair
                        && cursor.interval_id == 24
                        && owner
                            .consumer
                            .last_end_time_s()
                            .is_some_and(|end| end.to_bits() == 86_400.0_f64.to_bits()) =>
                {
                    1
                }
                _ => {
                    return Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                        source: "native daily result cursor",
                    });
                }
            };
            let day_input = build_day_input(frame, day_index, 0)?;
            let expected = if june_singleton {
                (
                    2024,
                    182,
                    30,
                    2024,
                    "GFS-sflux-20240630T00Z-f000-diagnostic-only",
                )
            } else {
                match day_index {
                    0 => (
                        2022,
                        173,
                        22,
                        2022,
                        "GFS-sflux-20220622T00Z-f000-diagnostic-only",
                    ),
                    1 => (
                        2022,
                        174,
                        23,
                        2022,
                        "GFS-sflux-20220622T00Z-f000-diagnostic-only",
                    ),
                    _ => {
                        return Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                            source: "native daily result day",
                        });
                    }
                }
            };
            if day_input.calendar.year != expected.0
                || day_input.calendar.julian_day != expected.1
                || day_input.calendar.month != 6
                || day_input.calendar.day_of_month != expected.2
                || day_input.calendar.water_year != expected.3
                || day_input
                    .native_ground_day_input
                    .as_ref()
                    .is_none_or(|input| {
                        input.source_id != expected.4 || input.identity.day_index != day_index
                    })
            {
                return Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                    source: "native daily result input",
                });
            }
            let mut day_frame = frame.seed_day_frame(0, day_index)?;
            Self::apply_publication_day_input(&mut day_frame, &day_input)?;
            let mut counters = DirectExecutionCounters::default();
            Self::run_day_spans_hydrology(&mut day_frame, &mut counters, None)
                .map_err(|source| Self::day_execution_failure(&day_frame, 0, day_index, &source))?;
            let lane = frame
                .lanes
                .first()
                .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                    lane_index: 0,
                    lane_count: 0,
                })?;
            let native_audit =
                DirectNativeDailyAudit::from_committed_candidate(&day_frame, &day_input, lane)?;
            frame.commit_day_frame(&day_frame)?;
            counters.record_day_frame_commit();
            Ok(DirectNativeDailyAuditExecution {
                report: DirectExecutionReport {
                    mode: self.mode,
                    lane_count: 1,
                    day_count: 1,
                    planned_phase_count: frame.phase_plan.len(),
                    canonical_phase_entry_count: 0,
                    phase_view_count: 0,
                    phase_status_counts: counters.phase_status_counts(),
                    phase_span_run_count: counters.spans,
                    direct_phase_entry_count: counters.entries,
                    direct_compute_count: counters.computes,
                    state_mutation_count: counters.mutations,
                    downstream_operand_count: counters.downstream_operands,
                    shadow_projection_count: counters.shadows,
                    compatibility_edge_invocation_count: counters.compatibility_edges,
                    day_frame_commit_count: counters.day_frame_commits,
                },
                audits: vec![native_audit],
            })
        })();
        if result.is_err() {
            *frame = before;
        }
        result
    }

    /// Executes one source-owned packet.  The owner cursor derives its day;
    /// failed candidates restore the complete caller frame.
    // This is one ordered, rollback-safe owner transaction; splitting it
    // would obscure the fail-closed validation and commit ordering.
    #[allow(clippy::cast_precision_loss, clippy::float_cmp, clippy::too_many_lines)]
    pub fn run_supplied_native_daily_packet(
        &self,
        frame: &mut DirectRunFrame,
        packet: &DirectPublicationDayInput,
        plant_free: &crate::supplied_native_contract::QualifiedPlantFreeDay,
        envelope: &crate::supplied_native_contract::SuppliedNativeDayEnvelope,
    ) -> Result<crate::direct_runtime::DirectSuppliedNativeDailyResult, DirectRuntimeError> {
        self.run_supplied_native_daily_packet_inner(frame, packet, plant_free, envelope, None)
            .map(|(result, _)| result)
    }

    /// Runs the selected shared annual biology without attaching legacy ET,
    /// then proves the immutable native PMET witness is its exact output.
    /// This is deliberately pre-hydraulic and non-mutating.
    #[allow(
        clippy::too_many_lines,
        reason = "Authenticate source and prior state before the single shared growth call."
    )]
    pub fn prepare_supplied_native_annual_biology(
        frame: &DirectRunFrame,
        weather: crate::runtime_inputs::DirectNativeAnnualGrowthWeather,
    ) -> Result<DirectSuppliedNativeAnnualBiology, DirectRuntimeError> {
        Self::prepare_supplied_native_annual_biology_at_lane(frame, weather, 0, 1)
    }

    /// Builds one sealed V4 lane result only on the constructor-qualified,
    /// fixed two-lane frame.  The caller may select a member lane but cannot
    /// mint an arbitrary multi-lane topology or reuse this entry point on V3.
    pub fn prepare_supplied_native_v4_annual_biology(
        frame: &DirectRunFrame,
        weather: crate::runtime_inputs::DirectNativeAnnualGrowthWeather,
        lane_index: usize,
    ) -> Result<DirectSuppliedNativeAnnualBiology, DirectRuntimeError> {
        if !frame.is_closed_v4_connected() || frame.lanes.len() != 2 || lane_index >= 2 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v4.annual_biology_binding",
            });
        }
        Self::prepare_supplied_native_annual_biology_at_lane(frame, weather, lane_index, 2)
    }

    /// Shared private lane implementation for the fixed V3 and V4 wrappers.
    #[allow(clippy::too_many_lines)]
    fn prepare_supplied_native_annual_biology_at_lane(
        frame: &DirectRunFrame,
        weather: crate::runtime_inputs::DirectNativeAnnualGrowthWeather,
        lane_index: usize,
        expected_lane_count: usize,
    ) -> Result<DirectSuppliedNativeAnnualBiology, DirectRuntimeError> {
        if frame.lanes.len() != expected_lane_count || frame.laned_active.is_some() {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v4.annual_biology_binding",
            });
        }
        let receipt = frame.native_initial_biology_receipt(lane_index).ok_or(
            DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.management_receipt",
            },
        )?;
        if receipt.run_id() != Some(frame.identity.run_id)
            || receipt.lane_index() != Some(lane_index)
            || receipt.management_ofe_index() != 1
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.management_receipt",
            });
        }
        let batch = if frame.is_closed_v4_connected() {
            frame
                .v4_qualified_weather
                .as_ref()
                .and_then(|batches| batches.get(lane_index))
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v4.weather_batch",
                })?
        } else {
            frame.v3_qualified_weather.as_ref().ok_or(
                DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.weather_batch",
                },
            )?
        };
        if !batch
            .get(weather.day_index)
            .is_some_and(|qualified| same_v3_weather_bits(qualified, &weather))
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.weather_custody",
            });
        }
        if weather.day_index == 0
            && (receipt.state() != frame.lanes[lane_index].plant_growth_state.as_ref()
                || receipt.water_stress().to_bits() != frame.lanes[lane_index].plant_water_stress.to_bits())
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.initial_biology_custody",
            });
        }
        let (committed_state, committed_ws) =
            frame
                .native_biology_custody(lane_index)
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.biological_custody",
                })?;
        if committed_state != *frame.lanes[lane_index].plant_growth_state
            || committed_ws.to_bits() != frame.lanes[lane_index].plant_water_stress.to_bits()
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.biological_custody",
            });
        }
        let day_index = weather.day_index;
        let calendar_date = weather.calendar_date.clone();
        let inputs = receipt.annual_growth_inputs(
            *frame.lanes[lane_index].plant_growth_state,
            frame.lanes[lane_index].plant_water_stress,
            &weather,
        )?;
        let biology = inputs.compute_annual_biology()?;
        let pmet =
            weather
                .pmet_source
                .as_ref()
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.pmet_batch",
                })?;
        let atmospheric = crate::direct_runtime::derive_pmet_atmospheric(
            weather.runtime_day_of_year,
            weather.radiation_mj_m2 / 0.04184,
            pmet.wind10m_m_s,
            pmet.dew_point_c,
            weather.temperature_max_c,
            weather.temperature_min_c,
            pmet.latitude_degrees,
            pmet.elevation_m,
            pmet.kcb,
            biology.state_after().canopy_height_m,
            biology.state_after().leaf_area_index,
            biology.state_after().root_depth_m,
            None,
        )?;
        Ok(DirectSuppliedNativeAnnualBiology {
            inputs,
            biology,
            run_id: frame.identity.run_id,
            lane_index,
            day_index,
            calendar_date,
            weather_binding: crate::direct_runtime::DirectNativeV3WeatherBinding {
                temperature_max_c: inputs.temperature_max_c,
                temperature_min_c: inputs.temperature_min_c,
                radiation_mj_m2: inputs.radiation_mj_m2 * 0.04184,
                monthly_temperature_max_c: inputs.monthly_temperature_max_c,
                monthly_temperature_min_c: inputs.monthly_temperature_min_c,
                soil_depth_m: inputs.soil_depth_m,
            },
            receipt: receipt.clone(),
            pmet_demand: Some((
                atmospheric.eto_mm_day,
                atmospheric.kcb_adjusted,
                pmet.rawp,
                inputs.plant_tolerance,
                format!("v3-sidecar:{}", pmet.sidecar_sha256),
            )),
            pmet_source: pmet.clone(),
            pmet_atmospheric: atmospheric,
            qualified_weather: weather,
        })
    }

    /// Executes one vegetated supplied-native day.  Biology is computed by
    /// the caller exactly once from the sealed pre-day state; this transaction
    /// verifies that its post-growth root/LAI are the PMET witness, performs
    /// the native hourly solve, and commits state and stress together.
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the ordered biology, material, hourly, and atomic commit transaction explicit."
    )]
    pub fn run_supplied_native_v3_daily_packet(
        &self,
        frame: &mut DirectRunFrame,
        packet: &DirectPublicationDayInput,
        envelope: &crate::supplied_native_contract::SuppliedNativeDayEnvelope,
        biology_seal: &DirectSuppliedNativeAnnualBiology,
    ) -> Result<crate::direct_runtime::DirectVegetatedNativeDailyResult, DirectRuntimeError> {
        if packet
            .native_ground_day_input
            .as_deref()
            .is_some_and(|native| native.v4_transfer_capability.is_some() || native.inter_ofe_liquid_receipts.iter().any(|hour| !hour.is_empty()))
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.inter_ofe_receipt",
            });
        }
        self.run_supplied_native_vegetated_daily_packet_at_lane(
            frame,
            packet,
            envelope,
            biology_seal,
            0,
            1,
            "supplied_native_v3.topology",
        )
    }

    /// Executes one member of the closed V4 pair.  The ordinary V3 wrapper
    /// remains singleton; this route is available only on a constructor-bound
    /// V4 frame and always uses its fixed two-lane topology.
    pub fn run_supplied_native_v4_daily_packet(
        &self,
        frame: &mut DirectRunFrame,
        packet: &DirectPublicationDayInput,
        envelope: &crate::supplied_native_contract::SuppliedNativeDayEnvelope,
        biology_seal: &DirectSuppliedNativeAnnualBiology,
        lane_index: usize,
    ) -> Result<crate::direct_runtime::DirectVegetatedNativeDailyResult, DirectRuntimeError> {
        if !frame.is_closed_v4_connected() || frame.lanes.len() != 2 || lane_index >= 2 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v4.topology",
            });
        }
        if lane_index == 0 {
            if packet.native_ground_day_input.as_deref().is_some_and(|native| {
                native.v4_transfer_capability.is_some()
                    || native.inter_ofe_liquid_receipts.iter().any(|hour| !hour.is_empty())
            }) {
                return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.upstream_transfer" });
            }
        } else {
            let native = packet.native_ground_day_input.as_deref().ok_or(
                DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_capability" },
            )?;
            let capability = native.v4_transfer_capability.as_deref().ok_or(
                DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_capability" },
            )?;
            let upper_owner = frame.lanes[0].native_ground_owner.as_ref().ok_or(
                DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_capability" },
            )?;
            if capability.schema != "openwepp.native-inter-ofe-liquid-transfer" || capability.version != 1
                || capability.run_id != frame.identity.run_id || capability.donor_lane != 0
                || capability.receiver_lane != 1 || capability.day_index != native.identity.day_index
                || capability.day_ordinal != u64::try_from(native.identity.day_index).ok().unwrap_or(u64::MAX)
                || capability.day_interval_id != capability.day_ordinal.saturating_add(1)
                || capability.receiver_area_m2.to_bits() != frame.lanes[lane_index].area_m2.to_bits()
                || capability.receiver_source_id != native.source_id
                || capability.receiver_provider_id != native.provider_id
                || capability.receiver_tile_id != native.wb14.tile_id
                || capability.receiver_area_id != native.area_id
                || capability.donor_area_m2.to_bits() != frame.lanes[0].area_m2.to_bits()
                || capability.donor_source_id != upper_owner.binding.source_id
                || capability.donor_provider_id != upper_owner.binding.provider_id
                || capability.donor_tile_id != upper_owner.binding.tile_id
                || capability.donor_area_id != upper_owner.binding.area_id
                || capability.donor_final_state.as_ref() != upper_owner.consumer.state()
                || frame.lanes[0].native_daily_inventory.as_deref() != Some(capability.donor_inventory.as_ref())
                || capability.calendar_date != native.identity.calendar_date
                || capability.start_s.to_bits() != native.identity.start.as_seconds().to_bits()
                || capability.end_s.to_bits() != native.identity.end.as_seconds().to_bits()
                || native.inter_ofe_liquid_receipts.iter().any(|hour| hour.len() != 3)
            {
                return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_capability" });
            }
            let ratio = capability.donor_area_m2 / capability.receiver_area_m2;
            if !ratio.is_finite() || ratio <= 0.0 || capability.hours.iter().zip(&native.requests).zip(&native.inter_ofe_liquid_receipts).enumerate().any(|(hour_index, ((expected, request), actual))| {
                let expected_values = [
                    (crate::direct_runtime::DirectNativeGroundInterOfeLiquidComponent::Wb14Runoff, expected.wb14_mass.as_kg_m2() * ratio, expected.wb14_enthalpy.as_j_m2() * ratio, "wb14-runoff"),
                    (crate::direct_runtime::DirectNativeGroundInterOfeLiquidComponent::TopSaturation, expected.top_mass.as_kg_m2() * ratio, expected.top_enthalpy.as_j_m2() * ratio, "top-saturation"),
                    (crate::direct_runtime::DirectNativeGroundInterOfeLiquidComponent::Lateral, expected.lateral_mass.as_kg_m2() * ratio, expected.lateral_enthalpy.as_j_m2() * ratio, "lateral"),
                ];
                expected.hour_ordinal != u8::try_from(hour_index).unwrap_or(u8::MAX)
                    || (expected.wb14_depth_m.as_meters() * 1000.0).to_bits() != expected.wb14_mass.as_kg_m2().to_bits()
                    || (expected.top_depth_m.as_meters() * 1000.0).to_bits() != expected.top_mass.as_kg_m2().to_bits()
                    || (expected.lateral_depth_m.as_meters() * 1000.0).to_bits() != expected.lateral_mass.as_kg_m2().to_bits()
                    || expected.interval_id != request.interval.interval_id || actual.iter().zip(expected_values).any(|(receipt, (component, mass, enthalpy, label))|
                    receipt.component != component
                        || receipt.mass.as_kg_m2().to_bits() != mass.to_bits()
                        || receipt.enthalpy.as_j_m2().to_bits() != enthalpy.to_bits()
                        || receipt.receiver_lineage != format!("native-connected-v4:lane0-to-lane1:{label}:hour{hour_index}")
                )
            }) {
                return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_receipt_custody" });
            }
        }
        self.run_supplied_native_vegetated_daily_packet_at_lane(
            frame,
            packet,
            envelope,
            biology_seal,
            lane_index,
            2,
            "supplied_native_v4.topology",
        )
    }

    #[allow(
        clippy::too_many_lines,
        reason = "The sealed edge-to-transfer custody transaction is intentionally contiguous."
    )]
    pub fn mint_v4_transfer_capability(
        upper: &crate::direct_runtime::DirectVegetatedNativeDailyResult,
        lower: &crate::direct_runtime::DirectNativeGroundHourlyDayInput,
        receiver_area_m2: f64,
    ) -> Result<crate::direct_runtime::DirectNativeV4TransferCapability, DirectRuntimeError> {
        if upper.lane_id() != 0
            || lower.identity.day_index != upper.day_index()
            || lower.identity.calendar_date != upper.envelope().identity.utc_date
            || !receiver_area_m2.is_finite()
            || receiver_area_m2 <= 0.0
            || !lower.inter_ofe_liquid_receipts.iter().all(Vec::is_empty)
        {
            return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_capability" });
        }
        let hours = upper
            .inventory()
            .receipt_snapshots()
            .enumerate()
            .map(|(hour_ordinal, receipt)| {
                let partition = receipt.wb14_partition();
                let component = |sink: &'static str| -> Result<_, DirectRuntimeError> {
                    let mut total_mass = 0.0;
                    let mut total_enthalpy = 0.0;
                    let mut total_depth = 0.0;
                    let gross = receipt.gross_edges().collect::<Vec<_>>();
                    let transport = receipt.transport_edges().collect::<Vec<_>>();
                    let mut used = vec![false; transport.len()];
                    for edge in gross {
                        let crate::direct_runtime::DirectNativeGrossEdgeSnapshot::ExternalEgress {
                            donor_layer, amount_m, sink: edge_sink,
                        } = edge else { continue };
                        if edge_sink != sink { continue; }
                        let expected_mass = amount_m * 1000.0;
                        let found = transport.iter().enumerate().find(|(index, edge)| {
                            !used[*index]
                                && v4_external_egress_edge_matches(
                                    edge,
                                    donor_layer,
                                    sink,
                                    expected_mass,
                                )
                        });
                        let Some((index, edge)) = found else {
                            return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_edge_custody" });
                        };
                        used[index] = true;
                        total_mass += edge.mass().as_kg_m2();
                        total_enthalpy += edge.enthalpy().as_j_m2();
                        total_depth += amount_m;
                    }
                    if !total_mass.is_finite() || total_mass < 0.0 || !total_enthalpy.is_finite() {
                        return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_edge_custody" });
                    }
                    if (total_depth * 1000.0).to_bits() != total_mass.to_bits() {
                        return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_depth_mass" });
                    }
                    Ok((
                        openwepp_unit_boundary::WaterDepthMeters::try_new(total_depth).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_edge_custody" })?,
                        openwepp_unit_boundary::AreaMass::try_new(total_mass).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_edge_custody" })?,
                        openwepp_unit_boundary::AreaEnergy::try_new(total_enthalpy).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_edge_custody" })?,
                    ))
                };
                let (top_depth, top_mass, top_enthalpy) = component("TopSaturation")?;
                let (lateral_depth, lateral_mass, lateral_enthalpy) = component("Lateral")?;
                if !partition.runoff_mass.as_kg_m2().is_finite()
                    || partition.runoff_mass.as_kg_m2() < 0.0
                    || !partition.runoff_energy.as_j_m2().is_finite()
                    || (partition.runoff_depth_m.as_meters() * 1000.0).to_bits()
                        != partition.runoff_mass.as_kg_m2().to_bits()
                {
                    return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_wb14_custody" });
                }
                Ok(crate::direct_runtime::DirectNativeV4TransferHour {
                    hour_ordinal: u8::try_from(hour_ordinal).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_hour" })?,
                    interval_id: receipt.request().interval.interval_id,
                    wb14_depth_m: partition.runoff_depth_m,
                    wb14_mass: partition.runoff_mass,
                    wb14_enthalpy: partition.runoff_energy,
                    top_depth_m: top_depth,
                    top_mass,
                    top_enthalpy,
                    lateral_depth_m: lateral_depth,
                    lateral_mass,
                    lateral_enthalpy,
                })
            })
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_hour_count" })?;
        Ok(crate::direct_runtime::DirectNativeV4TransferCapability {
            schema: "openwepp.native-inter-ofe-liquid-transfer",
            version: 1,
            run_id: upper.run_id(), donor_lane: 0, receiver_lane: 1,
            day_index: upper.day_index(), day_ordinal: upper.envelope().identity.day_ordinal,
            day_interval_id: upper.envelope().identity.day_interval_id,
            donor_area_m2: upper.area_m2(), receiver_area_m2,
            donor_source_id: upper.packet().source_id.clone(),
            donor_provider_id: upper.packet().provider_id.clone(),
            donor_tile_id: upper.packet().wb14.tile_id.clone(),
            donor_area_id: upper.packet().area_id.clone(),
            receiver_source_id: lower.source_id.clone(),
            receiver_provider_id: lower.provider_id.clone(),
            receiver_tile_id: lower.wb14.tile_id.clone(),
            receiver_area_id: lower.area_id.clone(),
            calendar_date: lower.identity.calendar_date.clone(),
            start_s: lower.identity.start.as_seconds(),
            end_s: lower.identity.end.as_seconds(),
            donor_final_state: Box::new(upper.inventory().final_state().clone()),
            donor_inventory: Box::new(upper.inventory().clone()),
            hours,
        })
    }

    /// Materialize exactly the sealed donor result on the receiver basis.
    /// The caller receives no constructor for a V4 receipt; any later packet
    /// alteration is rejected again by `run_supplied_native_v4_daily_packet`.
    pub fn materialize_v4_transfer_receipts(
        capability: &crate::direct_runtime::DirectNativeV4TransferCapability,
        lower: &mut crate::direct_runtime::DirectNativeGroundHourlyDayInput,
    ) -> Result<(), DirectRuntimeError> {
        if lower.source_id != capability.receiver_source_id
            || lower.provider_id != capability.receiver_provider_id
            || lower.wb14.tile_id != capability.receiver_tile_id
            || lower.area_id != capability.receiver_area_id
            || lower.identity.calendar_date != capability.calendar_date
            || lower.identity.day_index != capability.day_index
            || lower.identity.start.as_seconds().to_bits() != capability.start_s.to_bits()
            || lower.identity.end.as_seconds().to_bits() != capability.end_s.to_bits()
            || !lower.inter_ofe_liquid_receipts.iter().all(Vec::is_empty)
        {
            return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_capability" });
        }
        let ratio = capability.donor_area_m2 / capability.receiver_area_m2;
        if !ratio.is_finite() || ratio <= 0.0 {
            return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.area_ratio" });
        }
        let mut staged = std::array::from_fn(|_| Vec::with_capacity(3));
        for (hour_index, (hour, request)) in capability.hours.iter().zip(&lower.requests).enumerate() {
            if hour.interval_id != request.interval.interval_id {
                return Err(DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_hour" });
            }
            for (component, mass, enthalpy, label) in [
                (crate::direct_runtime::DirectNativeGroundInterOfeLiquidComponent::Wb14Runoff, hour.wb14_mass, hour.wb14_enthalpy, "wb14-runoff"),
                (crate::direct_runtime::DirectNativeGroundInterOfeLiquidComponent::TopSaturation, hour.top_mass, hour.top_enthalpy, "top-saturation"),
                (crate::direct_runtime::DirectNativeGroundInterOfeLiquidComponent::Lateral, hour.lateral_mass, hour.lateral_enthalpy, "lateral"),
            ] {
                let mass = mass.as_kg_m2() * ratio;
                let enthalpy = enthalpy.as_j_m2() * ratio;
                staged[hour_index].push(
                    crate::direct_runtime::DirectNativeGroundInterOfeLiquidReceipt {
                        component,
                        mass: openwepp_unit_boundary::AreaMass::try_new(mass).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_receiver_basis" })?,
                        enthalpy: openwepp_unit_boundary::AreaEnergy::try_new(enthalpy).map_err(|_| DirectRuntimeError::DirectDomainViolation { field: "supplied_native_v4.transfer_receiver_basis" })?,
                        receiver_lineage: format!("native-connected-v4:lane0-to-lane1:{label}:hour{hour_index}"),
                    },
                );
            }
        }
        // All 24×3 conversions and identities are complete before the caller
        // packet receives any receipt; a late failure cannot leave a partial
        // lower candidate behind.
        lower.inter_ofe_liquid_receipts = staged;
        Ok(())
    }

    /// Shared private lane implementation for the fixed V3 and V4 wrappers.
    #[allow(
        clippy::too_many_lines,
        clippy::too_many_arguments,
        reason = "The shared V3/V4 lane transaction keeps topology witnesses explicit."
    )]
    fn run_supplied_native_vegetated_daily_packet_at_lane(
        &self,
        frame: &mut DirectRunFrame,
        packet: &DirectPublicationDayInput,
        envelope: &crate::supplied_native_contract::SuppliedNativeDayEnvelope,
        biology_seal: &DirectSuppliedNativeAnnualBiology,
        lane_index: usize,
        expected_lane_count: usize,
        topology_field: &'static str,
    ) -> Result<crate::direct_runtime::DirectVegetatedNativeDailyResult, DirectRuntimeError> {
        if self.mode != DirectExecutorMode::ProductionDirect
            || frame.lanes.len() != expected_lane_count
            || lane_index >= frame.lanes.len()
            || frame.laned_active.is_some()
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: topology_field,
            });
        }
        if biology_seal.run_id != frame.identity.run_id
            || biology_seal.lane_index != lane_index
            || biology_seal.inputs.state_before != *frame.lanes[lane_index].plant_growth_state
            || biology_seal.inputs.water_stress.to_bits()
                != frame.lanes[lane_index].plant_water_stress.to_bits()
            || biology_seal.biology.state_before() != biology_seal.inputs.state_before
            || biology_seal.biology.water_stress().to_bits()
                != biology_seal.inputs.water_stress.to_bits()
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.annual_biology_binding",
            });
        }
        if frame.native_initial_biology_receipt(lane_index) != Some(&biology_seal.receipt) {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.management_receipt",
            });
        }
        let supplied = packet.native_ground_day_input.as_ref().ok_or(
            DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.packet",
            },
        )?;
        envelope.validate_shape_vegetated().map_err(|_| {
            DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.envelope",
            }
        })?;
        if envelope.binding.run_id != frame.identity.run_id
            || usize::try_from(envelope.identity.day_ordinal).ok()
                != Some(supplied.identity.day_index)
            || envelope.identity.utc_date != supplied.identity.calendar_date
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.envelope_binding",
            });
        }
        if supplied.identity.day_index != biology_seal.day_index
            || supplied.identity.calendar_date != biology_seal.calendar_date
            || !matches!(
                biology_seal.inputs.active_context,
                crate::direct_runtime::DirectGrowthActiveContext::AnnualOrFallow {
                    runtime_day_of_year,
                    ..
                } if packet.calendar.julian_day == runtime_day_of_year
            )
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.annual_biology_date",
            });
        }
        if !supplied.v3_weather_binding.as_ref().is_some_and(|binding| {
            same_v3_weather_binding_bits(binding, &biology_seal.weather_binding)
        }) {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.weather_custody",
            });
        }
        let (eto, kcb, rawp, pltol, lineage) =
            biology_seal
                .pmet_demand()
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.pmet_custody",
                })?;
        let DirectNativeGroundDemandWitness::Pmet {
            eto_mm_day,
            kcb_adjusted,
            rawp: packet_rawp,
        } = &supplied.root_demand.demand
        else {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.pmet_custody",
            });
        };
        if eto_mm_day.as_millimeters_per_day().to_bits() != eto.to_bits()
            || kcb_adjusted.as_f64().to_bits() != kcb.to_bits()
            || packet_rawp.as_f64().to_bits() != rawp.to_bits()
            || supplied
                .root_demand
                .management_pltol
                .as_ref()
                .map(|value| value.as_f64().to_bits())
                != Some(pltol.to_bits())
            || supplied.root_demand.source_lineage != lineage
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.pmet_custody",
            });
        }
        if supplied.root_demand.root_depth_m.as_meters().to_bits()
            != biology_seal.biology.state_after().root_depth_m.to_bits()
            || supplied.root_demand.lai.as_f64().to_bits()
                != biology_seal.biology.state_after().leaf_area_index.to_bits()
            || supplied.root_demand.management_pltol.is_none()
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.post_growth_root_lai",
            });
        }
        let before = frame.clone();
        let result = (|| {
            let day_index = supplied.identity.day_index;
            if day_index >= frame.identity.day_count {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.day_cursor",
                });
            }
            let mut day_frame = frame.seed_day_frame(lane_index, day_index)?;
            Self::apply_publication_day_input(&mut day_frame, packet)?;
            let (temperature_max_c, temperature_min_c) =
                biology_seal.material_temperature_bounds_c();
            let identity = day_frame
                .native_ground_day_input
                .as_ref()
                .ok_or(DirectRuntimeError::MissingDirectUpstream {
                    upstream: "v3 native identity",
                })?
                .identity
                .clone();
            let owner = day_frame.native_ground_owner.as_mut().ok_or(
                DirectRuntimeError::MissingDirectUpstream {
                    upstream: "v3 native residue owner",
                },
            )?;
            if identity.day_index != owner.material_day_cursor()? {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.material_day_cursor",
                });
            }
            let retained_hydraulic = owner.material_hydraulic_references()?.to_vec();
            if retained_hydraulic.len() != day_frame.percolation_inputs.layers.len()
                || retained_hydraulic
                    .iter()
                    .zip(&day_frame.percolation_inputs.layers)
                    .any(|(retained, supplied)| {
                        retained.depth_m.to_bits() != supplied.depth_m.to_bits()
                            || retained.porosity.to_bits() != supplied.porosity.to_bits()
                            || retained.residual_theta.to_bits()
                                != supplied.residual_theta.to_bits()
                            || retained.field_capacity_m.to_bits()
                                != supplied.field_capacity_m.to_bits()
                            || retained.upper_limit_m.to_bits() != supplied.upper_limit_m.to_bits()
                    })
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.material_hydraulic_references",
                });
            }
            let parameters_before = owner.consumer.soil_parameters().clone();
            let genesis = owner.material_genesis()?.clone();
            let phases_before = owner
                .consumer
                .soil_phase_snapshot()
                .map_err(DirectRuntimeError::NativeGroundAdmission)?;
            let wcf = crate::direct_runtime::native_cropland_flat_residue_water_factor(
                &phases_before,
                &parameters_before,
                &retained_hydraulic,
            )?;
            let precipitation_m = supplied
                .rain_receipts
                .iter()
                .map(|receipt| receipt.mass.as_kg_m2())
                .sum::<f64>()
                / 1000.0;
            let environments = crate::direct_runtime::cropland_residue_environment_audit(
                temperature_max_c,
                temperature_min_c,
                precipitation_m,
                wcf.flat_water_factor,
            )?;
            let (report, transition) = owner.advance_cropland_residue_before_hourly(
                &identity,
                [
                    environments.standing_environment,
                    environments.flat_environment,
                    environments.flat_environment,
                    environments.flat_environment,
                    environments.flat_environment,
                ],
            )?;
            let parameters_after = owner.consumer.soil_parameters().clone();
            let post_soil_phases = owner
                .consumer
                .soil_phase_snapshot()
                .map_err(DirectRuntimeError::NativeGroundAdmission)?;
            let mut event = crate::direct_runtime::DirectNativeMaterialEvent {
                report,
                parameters_before,
                parameters_after,
                pre_soil_phases: phases_before.into_boxed_slice(),
                post_soil_phases: post_soil_phases.into_boxed_slice(),
                wcf,
                genesis,
                history: Vec::new(),
            };
            let pools_before = transition.operations.map(|operation| operation.before);
            let operations = transition.operations;
            let pools_after = transition.pools;
            let receivers = crate::direct_runtime::DirectNativeMaterialReceivers {
                flat: crate::direct_runtime::DirectNativeMaterialFlatReceiver {
                    receiver_id: event.report.flat_receiver.receiver_id.clone(),
                    receiver_lineage: event.report.flat_receiver.receiver_lineage.clone(),
                    source_pools: [
                        crate::direct_runtime::NativeMaterialPool::Ridge,
                        crate::direct_runtime::NativeMaterialPool::Rill,
                    ],
                    consumed_mass_kg_m2: event.report.flat_receiver.mass_kg_m2,
                    signed_enthalpy_j_m2: event.report.external_energy_j_m2,
                },
                root: crate::direct_runtime::DirectNativeMaterialMassReceiver {
                    receiver_id: event.report.root_receiver.receiver_id.clone(),
                    receiver_lineage: event.report.root_receiver.receiver_lineage.clone(),
                    source_pool: crate::direct_runtime::NativeMaterialPool::Root,
                    consumed_mass_kg_m2: event.report.root_receiver.mass_kg_m2,
                },
                buried: crate::direct_runtime::DirectNativeMaterialMassReceiver {
                    receiver_id: event.report.buried_receiver.receiver_id.clone(),
                    receiver_lineage: event.report.buried_receiver.receiver_lineage.clone(),
                    source_pool: crate::direct_runtime::NativeMaterialPool::Buried,
                    consumed_mass_kg_m2: event.report.buried_receiver.mass_kg_m2,
                },
            };
            owner.retain_material_day(crate::direct_runtime::DirectNativeMaterialDay {
                identity: identity.clone(),
                event: event.clone(),
                precipitation_m,
                temperature_max_c,
                temperature_min_c,
                temperature_factor: environments.temperature_factor,
                standing_water_factor: environments.standing_water_factor,
                flat_water_factor: environments.flat_water_factor,
                environment: [
                    environments.standing_environment,
                    environments.flat_environment,
                    environments.flat_environment,
                    environments.flat_environment,
                    environments.flat_environment,
                ],
                operations,
                pools_before,
                pools_after,
                receivers,
            })?;
            event.history = owner.material_history()?.to_vec();
            owner.native_material_event = Some(Box::new(event));
            day_frame.annual_growth_inputs = biology_seal.inputs.bind_et_demand(0.0)?;
            day_frame.annual_growth = biology_seal.biology.into_native_owner_state();
            let mut counters = DirectExecutionCounters::default();
            Self::run_day_spans_hydrology(&mut day_frame, &mut counters, None)
                .map_err(|source| Self::day_execution_failure(&day_frame, lane_index, day_index, &source))?;
            let inventory = day_frame.native_daily_inventory.clone().ok_or(
                DirectRuntimeError::MissingDirectUpstream {
                    upstream: "supplied native v3 daily inventory",
                },
            )?;
            let pmet_audit = inventory
                .receipts
                .last()
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v3.hour24_audit",
                })?
                .hydraulic_audit
                .selected_pmet
                .clone();
            // Retain the exact envelope identities in the tentative owner.
            // `commit_day_frame` makes them visible only with the completed
            // hourly/material transaction; a duplicate rejects before commit.
            let committed_owner = day_frame.native_ground_owner.as_mut().ok_or(
                DirectRuntimeError::MissingDirectUpstream {
                    upstream: "supplied native v3 receipt owner",
                },
            )?;
            for receipt in envelope.rain_receipts() {
                if !committed_owner.record_supplied_receipt_id(receipt.receipt_id.clone()) {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "supplied_native_v3.receipt_identity",
                    });
                }
            }
            frame.commit_day_frame(&day_frame)?;
            Ok(crate::direct_runtime::DirectVegetatedNativeDailyResult {
                run_id: frame.identity.run_id,
                lane_id: u32::try_from(lane_index).map_err(|_| DirectRuntimeError::LaneIdOverflow { lane_index })?,
                day_index,
                area_m2: frame.lanes[lane_index].area_m2,
                envelope: envelope.clone(),
                packet: supplied.clone(),
                biology: biology_seal.biology,
                pmet_audit,
                qualified_weather: biology_seal.qualified_weather.clone(),
                initial_biology: biology_seal.receipt.clone(),
                pmet_source: biology_seal.pmet_source.clone(),
                pmet_atmospheric: biology_seal.pmet_atmospheric,
                residue_partition: day_frame.residue_partition,
                inventory,
            })
        })();
        if result.is_err() {
            *frame = before;
        }
        result
    }

    /// Executes the ordinary V2 cold path and returns its immutable 48-clock
    /// transaction detail together with the sealed existing daily result.
    pub fn run_supplied_native_v2_daily_packet(
        &self,
        frame: &mut DirectRunFrame,
        packet: &DirectPublicationDayInput,
        plant_free: &crate::supplied_native_contract::QualifiedPlantFreeDay,
        envelope: &crate::supplied_native_contract::SuppliedNativeDayEnvelope,
        cold: &DirectGenericColdDayInput,
    ) -> Result<DirectV2DailyResult, DirectRuntimeError> {
        if cold.binding != envelope.binding
            || cold.day_identity != envelope.identity
            || usize::try_from(envelope.identity.day_ordinal)
                .ok()
                .is_none_or(|day| day >= cold.qualified_day_count)
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.generic_cold.binding",
            });
        }
        if !Self::has_v2_ten_layer_profile(frame, cold) {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.profile_dimensions",
            });
        }
        if frame
            .lanes
            .first()
            .and_then(|lane| lane.native_ground_owner.as_ref())
            .and_then(|owner| owner.generic_cold_run_seal())
            .is_some_and(|seal| !seal.same_qualification(&cold.run_seal))
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.run_seal",
            });
        }
        let (result, clocks) = self.run_supplied_native_daily_packet_inner(
            frame,
            packet,
            plant_free,
            envelope,
            Some(cold),
        )?;
        Ok(DirectV2DailyResult {
            result,
            clocks,
            custody: cold.publication.clone(),
        })
    }

    #[allow(
        clippy::too_many_lines,
        clippy::float_cmp,
        clippy::cast_precision_loss,
        reason = "The supplied-day transaction retains its exact identity, cursor, seal, candidate, and commit order in one atomic boundary; early qualified-support projections are linked to the day identity, while execution cursor casts are guarded <= 2^53 and the accepted path fails closed later; equality is exact custody, not numerical tolerance."
    )]
    fn run_supplied_native_daily_packet_inner(
        &self,
        frame: &mut DirectRunFrame,
        packet: &DirectPublicationDayInput,
        plant_free: &crate::supplied_native_contract::QualifiedPlantFreeDay,
        envelope: &crate::supplied_native_contract::SuppliedNativeDayEnvelope,
        cold: Option<&DirectGenericColdDayInput>,
    ) -> Result<
        (
            crate::direct_runtime::DirectSuppliedNativeDailyResult,
            Box<[crate::NativeGroundGenericColdClock]>,
        ),
        DirectRuntimeError,
    > {
        if self.mode != DirectExecutorMode::ProductionDirect
            || frame.laned_active.is_some()
            || frame.lanes.len() != 1
            || frame.identity.lane_count != 1
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v1.topology",
            });
        }
        let before = frame.clone();
        let result = (|| {
            envelope
                .validate_shape()
                .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.envelope",
                })?;
            if !envelope.validates_typed_packet(packet, plant_free) {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.envelope_packet",
                });
            }
            let supplied = packet.native_ground_day_input.as_ref().ok_or(
                DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.packet",
                },
            )?;
            let declaration = plant_free.declaration();
            let demand_kind_matches = matches!(
                (
                    &declaration.demand_witness.atmospheric_kind[..],
                    &supplied.root_demand.demand
                ),
                (
                    "pt",
                    crate::direct_runtime::DirectNativeGroundDemandWitness::Pt { .. }
                ) | (
                    "pmet",
                    crate::direct_runtime::DirectNativeGroundDemandWitness::Pmet { .. }
                )
            );
            if declaration.binding.run_id != frame.identity.run_id
                || declaration.binding.source_id != supplied.source_id
                || declaration.binding.provider_id != supplied.provider_id
                || declaration.binding.tile_id != supplied.wb14.tile_id
                || declaration.binding.area_id != supplied.area_id
                || declaration.binding.area_m2.to_bits() != frame.lanes[0].area_m2.to_bits()
                || declaration.day_ordinal != supplied.identity.day_index as u64
                || declaration.support_start_epoch_s as f64 != supplied.identity.start.as_seconds()
                || declaration.support_end_epoch_s as f64 != supplied.identity.end.as_seconds()
                || !plant_free.matches_calendar(
                    packet.calendar.year,
                    packet.calendar.month,
                    packet.calendar.day_of_month,
                )
                || supplied.root_demand.root_depth_m.as_meters() != 0.0
                || supplied.root_demand.lai.as_f64() != 0.0
                || supplied.root_demand.management_pltol.is_some()
                || supplied.requests.iter().any(|request| {
                    request.boundary.pai != 0.0
                        || request.boundary.canopy_provider_id.is_some()
                        || !request.boundary.neutral
                })
                || !demand_kind_matches
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.plant_free_binding",
                });
            }
            if frame.lanes[0].plant_water_stress.to_bits() != 1.0_f64.to_bits()
                || frame.lanes[0].plant_water_stress.to_bits() != declaration.carried_ws_1.to_bits()
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.prior_ws",
                });
            }
            let owner = frame.lanes[0].native_ground_owner.as_ref().ok_or(
                DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.owner",
                },
            )?;
            let anchor =
                owner
                    .supplied_binding()
                    .ok_or(DirectRuntimeError::DirectDomainViolation {
                        field: "supplied_native_v1.binding_anchor",
                    })?;
            if declaration.binding != *anchor
                || anchor.run_id != frame.identity.run_id
                || anchor.area_m2.to_bits() != frame.lanes[0].area_m2.to_bits()
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.binding_anchor",
                });
            }
            let litter_sources = owner.supplied_litter_sources().ok_or(
                DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.litter_anchor",
                },
            )?;
            if litter_sources
                != &[
                    declaration.litter.material_source_id.clone(),
                    declaration.litter.geometry_source_id.clone(),
                    declaration.litter.dry_capacity_source_id.clone(),
                ]
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.litter_anchor",
                });
            }
            if envelope
                .rain_receipts()
                .iter()
                .any(|receipt| owner.supplied_receipt_ids().contains(&receipt.receipt_id))
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.receipt_identity",
                });
            }
            let day_index = match owner.consumer.last_identity() {
                None => 0,
                Some(cursor) if cursor.interval_id > 0 && cursor.interval_id % 24 == 0 => {
                    let completed_u64 = cursor.interval_id / 24;
                    let completed = usize::try_from(completed_u64).map_err(|_| {
                        DirectRuntimeError::DirectDomainViolation {
                            field: "supplied_native_v1.cursor_overflow",
                        }
                    })?;
                    let expected_end_u64 = completed_u64.checked_mul(86_400).ok_or(
                        DirectRuntimeError::DirectDomainViolation {
                            field: "supplied_native_v1.cursor_overflow",
                        },
                    )?;
                    if expected_end_u64 > 9_007_199_254_740_992 {
                        return Err(DirectRuntimeError::DirectDomainViolation {
                            field: "supplied_native_v1.cursor_precision",
                        });
                    }
                    let expected_end = expected_end_u64 as f64;
                    if owner
                        .consumer
                        .last_end_time_s()
                        .is_none_or(|end| end.to_bits() != expected_end.to_bits())
                    {
                        return Err(DirectRuntimeError::DirectDomainViolation {
                            field: "supplied_native_v1.partial_cursor",
                        });
                    }
                    completed
                }
                Some(_) => {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "supplied_native_v1.partial_cursor",
                    });
                }
            };
            let day_u64 = u64::try_from(day_index).map_err(|_| {
                DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.cursor_overflow",
                }
            })?;
            let expected_start_u64 =
                day_u64
                    .checked_mul(86_400)
                    .ok_or(DirectRuntimeError::DirectDomainViolation {
                        field: "supplied_native_v1.cursor_overflow",
                    })?;
            let expected_end_u64 = expected_start_u64.checked_add(86_400).ok_or(
                DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.cursor_overflow",
                },
            )?;
            if expected_end_u64 > 9_007_199_254_740_992 {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.cursor_precision",
                });
            }
            let expected_start = expected_start_u64 as f64;
            if supplied.identity.day_index != day_index
                || day_index >= frame.identity.day_count
                || supplied.identity.start.as_seconds().to_bits() != expected_start.to_bits()
                || supplied.identity.end.as_seconds().to_bits()
                    != (expected_end_u64 as f64).to_bits()
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.day_cursor",
                });
            }
            let mut day_frame = frame.seed_day_frame(0, day_index)?;
            if cold.is_some() && !Self::has_v2_ten_layer_day_projection(&day_frame) {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v2.profile_dimensions",
                });
            }
            if let Some(cold) = cold {
                let owner = day_frame.native_ground_owner.as_mut().ok_or(
                    DirectRuntimeError::DirectDomainViolation {
                        field: "supplied_native_v2.run_seal",
                    },
                )?;
                if owner
                    .generic_cold_run_seal()
                    .is_some_and(|seal| !seal.same_qualification(&cold.run_seal))
                {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "supplied_native_v2.run_seal",
                    });
                }
                owner.install_generic_cold_run_seal(cold.run_seal.clone());
            }
            Self::apply_publication_day_input(&mut day_frame, packet)?;
            let mut counters = DirectExecutionCounters::default();
            let cold_records = if let Some(cold) = cold {
                match Self::run_native_hour_prefix_hydrology_candidate(
                    &mut day_frame,
                    &mut counters,
                    None,
                    Some(cold),
                )
                .map_err(|source| Self::day_execution_failure(&day_frame, 0, day_index, &source))?
                {
                    NativePrefix::Generic(records) => records,
                    _ => {
                        return Err(DirectRuntimeError::DirectDomainViolation {
                            field: "supplied_native_v2.generic_cold",
                        });
                    }
                }
            } else {
                Self::run_day_spans_hydrology(&mut day_frame, &mut counters, None).map_err(
                    |source| Self::day_execution_failure(&day_frame, 0, day_index, &source),
                )?;
                Box::new([])
            };
            let inventory = day_frame.native_daily_inventory.clone().ok_or(
                DirectRuntimeError::MissingDirectUpstream {
                    upstream: "supplied native daily inventory",
                },
            )?;
            if inventory.final_ep_m != 0.0
                || inventory.final_ws != 1.0
                || inventory.closure.plant_export_mass_debit != 0.0
                || inventory.closure.plant_export_mass_credit != 0.0
                || inventory.closure.plant_export_energy_debit != 0.0
                || inventory.closure.plant_export_energy_credit != 0.0
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.plant_free_result",
                });
            }
            frame.commit_day_frame(&day_frame)?;
            let committed_owner = frame.lanes[0].native_ground_owner.as_mut().ok_or(
                DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v1.owner",
                },
            )?;
            for receipt in envelope.rain_receipts() {
                let inserted =
                    committed_owner.record_supplied_receipt_id(receipt.receipt_id.clone());
                if !inserted {
                    return Err(DirectRuntimeError::DirectDomainViolation {
                        field: "supplied_native_v1.receipt_identity",
                    });
                }
            }
            Ok((
                crate::direct_runtime::DirectSuppliedNativeDailyResult {
                    run_id: frame.identity.run_id,
                    lane_id: 0,
                    day_index,
                    area_m2: declaration.binding.area_m2,
                    qualified_plant_free: plant_free.clone(),
                    envelope: envelope.clone(),
                    inventory,
                    origin: if cold.is_some() {
                        crate::direct_runtime::DirectSuppliedNativeDailyOrigin::V2Cold
                    } else {
                        crate::direct_runtime::DirectSuppliedNativeDailyOrigin::V1
                    },
                },
                cold_records,
            ))
        })();
        if result.is_err() {
            *frame = before;
        }
        result
    }

    /// V2 has one fixed ten-layer native profile.  This is a wire-admission
    /// cardinality check only; the owning constructors and per-operand
    /// validators retain responsibility for physical validity.
    fn has_v2_ten_layer_profile(frame: &DirectRunFrame, cold: &DirectGenericColdDayInput) -> bool {
        let Some(lane) = frame.lanes.first() else {
            return false;
        };
        let Some(owner) = lane.native_ground_owner.as_ref() else {
            return false;
        };
        let parameters = owner.consumer.soil_parameters();
        cold.clocks.len() == 48
            && parameters.soil_depth_m.len() == 10
            && parameters.soil_porosity.len() == 10
            && parameters.soil_solid_heat_capacity_j_m3_k.len() == 10
            && parameters.soil_suction_m.len() == 10
            && parameters.soil_b.len() == 10
            && parameters.soil_solid_k_w_m_k.len() == 10
            && parameters.soil_dry_k_w_m_k.len() == 10
            && owner.consumer.state().soil.len() == 10
            && lane.subsurface_layers.len() == 10
    }

    fn has_v2_ten_layer_day_projection(day_frame: &DirectDayFrame) -> bool {
        day_frame.percolation_inputs.layers.len() == 10
            && day_frame.subsurface_compute_inputs.layers.len() == 10
    }

    pub fn run_publication_capture_with_day_inputs(
        &self,
        frame: &mut DirectRunFrame,
        metadata: DirectPublicationRunMetadata,
        day_inputs: &[DirectPublicationDayInput],
    ) -> Result<DirectPublicationExecution, DirectRuntimeError> {
        Self::reject_unjoined_native_ground(frame, day_inputs)?;
        if day_inputs.len() != frame.identity.day_count {
            return Err(DirectRuntimeError::CalendarDayCountMismatch {
                identity_day_count: frame.identity.day_count,
                calendar_day_count: day_inputs.len(),
            });
        }
        let identity_day_count = frame.identity.day_count;
        let calendar_day_count = day_inputs.len();
        self.run_publication_capture_with_interleaved_day_inputs(
            frame,
            metadata,
            |_frame, day_index, _lane_index| {
                day_inputs.get(day_index).cloned().ok_or(
                    DirectRuntimeError::CalendarDayCountMismatch {
                        identity_day_count,
                        calendar_day_count,
                    },
                )
            },
        )
    }

    pub fn run_publication_capture_with_interleaved_day_inputs<F>(
        &self,
        frame: &mut DirectRunFrame,
        metadata: DirectPublicationRunMetadata,
        build_day_input: F,
    ) -> Result<DirectPublicationExecution, DirectRuntimeError>
    where
        F: FnMut(
            &DirectRunFrame,
            usize,
            usize,
        ) -> Result<DirectPublicationDayInput, DirectRuntimeError>,
    {
        let expected_row_count = frame
            .identity
            .lane_count
            .checked_mul(frame.identity.day_count)
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "publication.expected_row_count",
            })?;
        let mut publication_frame =
            DirectRunPublicationFrame::new(frame.identity, metadata.clone(), expected_row_count);
        let execution = self.run_publication_stream_with_interleaved_day_inputs(
            frame,
            metadata,
            build_day_input,
            |row| {
                publication_frame.rows.push(row.clone());
                Ok(())
            },
        )?;
        publication_frame.validate_complete()?;

        Ok(DirectPublicationExecution {
            report: execution.report,
            publication_frame,
        })
    }

    pub fn run_publication_stream_with_interleaved_day_inputs<F, S>(
        &self,
        frame: &mut DirectRunFrame,
        metadata: DirectPublicationRunMetadata,
        build_day_input: F,
        mut consume_row: S,
    ) -> Result<DirectStreamingPublicationExecution, DirectRuntimeError>
    where
        F: FnMut(
            &DirectRunFrame,
            usize,
            usize,
        ) -> Result<DirectPublicationDayInput, DirectRuntimeError>,
        S: FnMut(&DirectPublicationDayRow) -> Result<(), DirectRuntimeError>,
    {
        self.run_publication_stream_with_interleaved_day_inputs_and_day_frames(
            frame,
            metadata,
            build_day_input,
            |row, _day_frame| consume_row(row),
        )
    }

    #[allow(clippy::too_many_lines)]
    pub fn run_publication_stream_with_interleaved_day_inputs_and_day_frames<F, S>(
        &self,
        frame: &mut DirectRunFrame,
        metadata: DirectPublicationRunMetadata,
        build_day_input: F,
        consume_row: S,
    ) -> Result<DirectStreamingPublicationExecution, DirectRuntimeError>
    where
        F: FnMut(
            &DirectRunFrame,
            usize,
            usize,
        ) -> Result<DirectPublicationDayInput, DirectRuntimeError>,
        S: FnMut(&DirectPublicationDayRow, &DirectDayFrame) -> Result<(), DirectRuntimeError>,
    {
        self.run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
            frame,
            metadata,
            build_day_input,
            consume_row,
            |_frame, _day_index, _lane_index| {},
        )
    }

    /// Observe a day only after its normal frame commit succeeds.  This keeps
    /// narrow runner-owned receipts (which are not water stores) inside the
    /// same transaction boundary as the carried frame state.
    #[allow(clippy::too_many_lines)]
    pub fn run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer<
        F,
        S,
        C,
    >(
        &self,
        frame: &mut DirectRunFrame,
        metadata: DirectPublicationRunMetadata,
        mut build_day_input: F,
        mut consume_row: S,
        mut observe_commit: C,
    ) -> Result<DirectStreamingPublicationExecution, DirectRuntimeError>
    where
        F: FnMut(
            &DirectRunFrame,
            usize,
            usize,
        ) -> Result<DirectPublicationDayInput, DirectRuntimeError>,
        S: FnMut(&DirectPublicationDayRow, &DirectDayFrame) -> Result<(), DirectRuntimeError>,
        C: FnMut(&DirectRunFrame, usize, usize),
    {
        // D15A (rev 27): the opt-in ACTIVE owner takes the two-phase day
        // loop; the default path below is textually untouched
        // (`INV-OFEROUTE-010`).
        if frame.laned_active.is_some() {
            return self.run_laned_active_publication_stream(
                frame,
                metadata,
                build_day_input,
                consume_row,
            );
        }
        DIRECT_AUDIT.record_publication_capture_run();
        let expected_row_count = frame
            .identity
            .lane_count
            .checked_mul(frame.identity.day_count)
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "publication.expected_row_count",
            })?;
        let identity = frame.identity;
        let mut phase_view_count = 0_u64;
        let mut counters = DirectExecutionCounters::default();
        let phase_plan = *frame.phase_plan.phases();
        let mut row_count = 0_usize;

        let r3c_before = (
            frame.lane_transfer_ledger.clone(),
            frame.lane_transfer_downstream_operands,
            frame.lane_transfer_shadow_projection,
        );
        let mut committed_any = false;
        let restore_r3c_if_no_commit = |frame: &mut DirectRunFrame, committed_any: bool| {
            if !committed_any {
                frame.lane_transfer_ledger.clone_from(&r3c_before.0);
                frame.lane_transfer_downstream_operands = r3c_before.1;
                frame.lane_transfer_shadow_projection = r3c_before.2;
            }
        };
        let transfer_span_report = frame.run_r3c_lane_transfer_span()?;
        counters.record_span(
            transfer_span_report.phase_entry_count,
            transfer_span_report.direct_compute_count,
            transfer_span_report.state_mutation_count,
            transfer_span_report.downstream_operand_count,
            transfer_span_report.shadow_projection_count,
            transfer_span_report.compatibility_edge_invocation_count,
        );

        for day_index in 0..frame.identity.day_count {
            for lane_index in 0..frame.identity.lane_count {
                let day_input = match build_day_input(frame, day_index, lane_index) {
                    Ok(input) => input,
                    Err(error) => {
                        if frame.lanes[lane_index].native_ground_owner.is_some() {
                            restore_r3c_if_no_commit(frame, committed_any);
                        }
                        return Err(error);
                    }
                };
                if day_input.native_ground_day_input.is_some()
                    && frame.lanes[lane_index].native_ground_owner.is_none()
                {
                    restore_r3c_if_no_commit(frame, committed_any);
                    return Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                        source: "native hourly day packet",
                    });
                }
                let mut day_frame = match frame.seed_day_frame(lane_index, day_index) {
                    Ok(day_frame) => day_frame,
                    Err(error) => {
                        if day_input.native_ground_day_input.is_some()
                            || frame.lanes[lane_index].native_ground_owner.is_some()
                        {
                            restore_r3c_if_no_commit(frame, committed_any);
                        }
                        return Err(error);
                    }
                };
                let native_publication = day_frame.native_ground_owner.is_some()
                    || day_input.native_ground_day_input.is_some();
                let pre_day_raw_layer_liquid_m = if native_publication {
                    0.0
                } else {
                    Self::publication_pre_day_raw_liquid(
                        &frame.lanes[lane_index],
                        &day_input,
                        day_index,
                        &day_frame.percolation_inputs.layers,
                    )?
                };
                if let Err(error) = Self::apply_publication_day_input(&mut day_frame, &day_input) {
                    if native_publication {
                        restore_r3c_if_no_commit(frame, committed_any);
                    }
                    return Err(error);
                }
                if !native_publication {
                    Self::validate_publication_raw_pre_scalar(
                        &day_frame,
                        pre_day_raw_layer_liquid_m,
                    )?;
                }
                let raw_frost = day_frame.winter_frost_outcome.as_ref();
                let pre_day_water_balance = if native_publication {
                    None
                } else {
                    Some(DirectPublicationPreDayWaterBalance {
                        depths_m: DirectPublicationPreDayWaterDepths {
                            liquid: pre_day_raw_layer_liquid_m,
                            frozen: day_input.water_balance_pre_frozen_m.ok_or(
                                DirectRuntimeError::MissingDirectUpstream {
                                    upstream: "runner frost pre-day authority",
                                },
                            )?,
                            frost_net_liquid_delta: raw_frost
                                .map_or(0.0, |value| value.frwatc_net_liquid_delta_m),
                            frost_exchange_frozen_before: raw_frost
                                .map_or(0.0, |value| value.frwatc_frozen_water_before_m),
                            frost_exchange_frozen_after: raw_frost
                                .map_or(0.0, |value| value.frwatc_frozen_water_after_m),
                            watpdg: raw_frost.map_or(0.0, |value| value.watpdg_m),
                            watbtm: raw_frost.map_or(0.0, |value| value.watbtm_m),
                        },
                    })
                };
                let span_result = (if native_publication {
                    Self::run_day_spans_hydrology(
                        &mut day_frame,
                        &mut counters,
                        day_input.winter_frost_compute_inputs.as_ref(),
                    )
                } else {
                    Self::run_day_spans(
                        &mut day_frame,
                        &mut counters,
                        day_input.winter_frost_compute_inputs.as_ref(),
                    )
                })
                .map_err(|source| {
                    Self::day_execution_failure(&day_frame, lane_index, day_index, &source)
                });
                if let Err(error) = span_result {
                    if native_publication {
                        restore_r3c_if_no_commit(frame, committed_any);
                    }
                    return Err(error);
                }
                // Native audits are private.  Select and reject them before
                // any legacy phase, row, erosion, or downstream publisher.
                if native_publication {
                    let record =
                        match crate::direct_runtime::DirectPublicationRecord::from_native_day_frame(
                            &day_frame,
                        ) {
                            Ok(record) => record,
                            Err(error) => {
                                restore_r3c_if_no_commit(frame, committed_any);
                                return Err(error);
                            }
                        };
                    let Err(error) = record.reject_before_legacy_callback() else {
                        restore_r3c_if_no_commit(frame, committed_any);
                        return Err(DirectRuntimeError::DirectDomainViolation {
                            field: "native daily publication dispatch",
                        });
                    };
                    restore_r3c_if_no_commit(frame, committed_any);
                    return Err(error);
                }
                for phase in phase_plan {
                    let view = day_frame.phase_view(phase);
                    let _phase = view.phase();
                    phase_view_count += 1;
                    counters.record_phase_status(phase, Self::phase_lifecycle_status(phase));
                }
                let outgoing = Self::publish_dynamic_transfer_to_downstream(frame, &day_frame)?;
                if outgoing.is_some() {
                    counters.record_dynamic_transfer_publication();
                }
                let lane =
                    frame
                        .lanes
                        .get(lane_index)
                        .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                            lane_index,
                            lane_count: frame.lanes.len(),
                        })?;
                let record = crate::direct_runtime::DirectPublicationRecord::from_day_frame_with_water_balance(
                    &day_frame,
                    &day_input,
                    lane,
                    pre_day_water_balance.ok_or(DirectRuntimeError::MissingDirectUpstream {
                        upstream: "publication pre-day water balance",
                    })?,
                    outgoing,
                    None,
                )?;
                // The typed dispatch is intentionally before the legacy row
                // callback. Native records remain private until an authorized
                // public projection exists.
                let row = match record.reject_before_legacy_callback() {
                    Ok(row) => row,
                    Err(error) => {
                        frame.lane_transfer_ledger = r3c_before.0;
                        frame.lane_transfer_downstream_operands = r3c_before.1;
                        frame.lane_transfer_shadow_projection = r3c_before.2;
                        return Err(error);
                    }
                };
                consume_row(row, &day_frame)?;
                row_count =
                    row_count
                        .checked_add(1)
                        .ok_or(DirectRuntimeError::DirectDomainViolation {
                            field: "publication.row_count",
                        })?;
                if Self::publish_erosion_inflow_to_downstream(frame, &day_frame)? {
                    counters.record_dynamic_transfer_publication();
                }
                frame.commit_day_frame(&day_frame)?;
                counters.record_day_frame_commit();
                observe_commit(frame, day_index, lane_index);
                committed_any = true;
            }
        }
        if row_count != expected_row_count {
            return Err(DirectRuntimeError::PublicationRowCountMismatch {
                expected_row_count,
                actual_row_count: row_count,
            });
        }

        Ok(DirectStreamingPublicationExecution {
            report: DirectExecutionReport {
                mode: self.mode,
                lane_count: frame.lanes.len(),
                day_count: frame.identity.day_count,
                planned_phase_count: frame.phase_plan.len(),
                canonical_phase_entry_count: phase_view_count,
                phase_view_count,
                phase_status_counts: counters.phase_status_counts(),
                phase_span_run_count: counters.spans,
                direct_phase_entry_count: counters.entries,
                direct_compute_count: counters.computes,
                state_mutation_count: counters.mutations,
                downstream_operand_count: counters.downstream_operands,
                shadow_projection_count: counters.shadows,
                compatibility_edge_invocation_count: counters.compatibility_edges,
                day_frame_commit_count: counters.day_frame_commits,
            },
            identity,
            metadata,
            row_count,
        })
    }

    fn reject_unjoined_native_ground(
        frame: &DirectRunFrame,
        day_inputs: &[DirectPublicationDayInput],
    ) -> Result<(), DirectRuntimeError> {
        if frame
            .lanes
            .iter()
            .any(|lane| lane.native_ground_owner.is_some())
        {
            return Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                source: "native lane column",
            });
        }
        if day_inputs
            .iter()
            .any(|input| input.native_ground_day_input.is_some())
        {
            return Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                source: "native hourly day packet",
            });
        }
        Ok(())
    }

    /// D15A (rev 27): the ACTIVE publication stream — the two-phase day loop
    /// in which Lane D routing OWNS the surface-water path. Phase 1 runs
    /// every lane's hydrology (with the surface transfer suppressed — DC01
    /// disable) so the shared day window is derivable; phase 2 routes each
    /// lane in cascade order, flips the D13 erosion authority to the routed
    /// shape, runs the erosion/ledger tail, publishes rows, and enforces the
    /// day-closure hard-fails.
    fn validate_laned_active_topology(frame: &DirectRunFrame) -> Result<(), DirectRuntimeError> {
        for (lane_index, lane) in frame.lanes.iter().enumerate() {
            let expected_downstream = if lane_index + 1 < frame.lanes.len() {
                u32::try_from(lane_index + 2)
                    .map_err(|_| DirectRuntimeError::LaneIdOverflow { lane_index })?
            } else {
                0
            };
            if lane.downstream_lane_id != expected_downstream {
                return Err(DirectRuntimeError::InvalidLaneTopology {
                    lane_index,
                    lane_id: lane.lane_id,
                    upstream_lane_id: lane.upstream_lane_id,
                    downstream_lane_id: lane.downstream_lane_id,
                });
            }
        }
        Ok(())
    }

    fn run_laned_active_hydrology_day<F>(
        frame: &mut DirectRunFrame,
        day_index: usize,
        lane_count: usize,
        counters: &mut DirectExecutionCounters,
        build_day_input: &mut F,
        pre_day_water_balances: &mut Vec<DirectPublicationPreDayWaterBalance>,
        outgoing_transfers: &mut Vec<Option<DirectPublishedTransfer>>,
    ) -> Result<
        (
            Vec<DirectDayFrame>,
            Vec<DirectPublicationDayInput>,
            DirectGroundwaterDayOutput,
        ),
        DirectRuntimeError,
    >
    where
        F: FnMut(
            &DirectRunFrame,
            usize,
            usize,
        ) -> Result<DirectPublicationDayInput, DirectRuntimeError>,
    {
        let mut day_frames: Vec<DirectDayFrame> = Vec::with_capacity(lane_count);
        let mut day_inputs: Vec<DirectPublicationDayInput> = Vec::with_capacity(lane_count);
        pre_day_water_balances.clear();
        outgoing_transfers.clear();
        for lane_index in 0..lane_count {
            let day_input = build_day_input(frame, day_index, lane_index)?;
            Self::reject_unjoined_native_ground(frame, std::slice::from_ref(&day_input))?;
            let mut day_frame = frame.seed_day_frame(lane_index, day_index)?;
            let pre_day_raw_layer_liquid_m = Self::publication_pre_day_raw_liquid(
                &frame.lanes[lane_index],
                &day_input,
                day_index,
                &day_frame.percolation_inputs.layers,
            )?;
            Self::apply_publication_day_input(&mut day_frame, &day_input)?;
            Self::validate_publication_raw_pre_scalar(&day_frame, pre_day_raw_layer_liquid_m)?;
            let raw_frost = day_frame.winter_frost_outcome.as_ref();
            pre_day_water_balances.push(DirectPublicationPreDayWaterBalance {
                depths_m: DirectPublicationPreDayWaterDepths {
                    liquid: pre_day_raw_layer_liquid_m,
                    frozen: day_input.water_balance_pre_frozen_m.ok_or(
                        DirectRuntimeError::MissingDirectUpstream {
                            upstream: "runner frost pre-day authority",
                        },
                    )?,
                    frost_net_liquid_delta: raw_frost
                        .map_or(0.0, |value| value.frwatc_net_liquid_delta_m),
                    frost_exchange_frozen_before: raw_frost
                        .map_or(0.0, |value| value.frwatc_frozen_water_before_m),
                    frost_exchange_frozen_after: raw_frost
                        .map_or(0.0, |value| value.frwatc_frozen_water_after_m),
                    watpdg: raw_frost.map_or(0.0, |value| value.watpdg_m),
                    watbtm: raw_frost.map_or(0.0, |value| value.watbtm_m),
                },
            });
            Self::run_day_spans_hydrology(
                &mut day_frame,
                counters,
                day_input.winter_frost_compute_inputs.as_ref(),
            )
            .map_err(|source| {
                Self::day_execution_failure(&day_frame, lane_index, day_index, &source)
            })?;
            let outgoing = Self::publish_dynamic_transfer_to_downstream_with_ownership(
                frame, &day_frame, true,
            )?;
            if outgoing.is_some() {
                counters.record_dynamic_transfer_publication();
            }
            outgoing_transfers.push(outgoing);
            day_inputs.push(day_input);
            day_frames.push(day_frame);
        }

        let groundwater_output = frame
            .run_groundwater_day_from_lane_frames(day_index, &mut day_frames)
            .map_err(|source| {
                let day_frame = &day_frames[0];
                Self::day_execution_failure(day_frame, 0, day_index, &source)
            })?;
        Ok((day_frames, day_inputs, groundwater_output))
    }

    fn laned_active_lane_sources(
        day_frames: &[DirectDayFrame],
        day_index: usize,
    ) -> Result<(Vec<laned_active::LanedActiveLaneSource>, Option<f64>), DirectRuntimeError> {
        let mut last_active_hour: Option<usize> = None;
        let mut lane_sources = Vec::with_capacity(day_frames.len());
        for (lane_index, day_frame) in day_frames.iter().enumerate() {
            let source =
                laned_active::laned_active_lane_source(day_frame).map_err(|source_error| {
                    Self::day_execution_failure(day_frame, lane_index, day_index, &source_error)
                })?;
            for (hour, depth) in source.depths_m.iter().enumerate() {
                if *depth > 0.0 {
                    last_active_hour =
                        Some(last_active_hour.map_or(hour, |current| current.max(hour)));
                }
            }
            lane_sources.push(source);
        }
        Ok((
            lane_sources,
            last_active_hour.map(laned_active::laned_active_window_s),
        ))
    }

    fn mark_laned_active_zero_source_lane(
        day_frame: &mut DirectDayFrame,
        lane_index: usize,
        day_index: usize,
        lane_count: usize,
        area_m2: f64,
        trace_enabled: bool,
        books: &mut laned_active::DirectLanedActiveDayBooks,
    ) -> Result<(), DirectRuntimeError> {
        laned_active::laned_active_assert_no_dc01_surface_feed(day_frame).map_err(|source| {
            Self::day_execution_failure(day_frame, lane_index, day_index, &source)
        })?;
        day_frame.erosion_inputs.hydrograph_shape_authority =
            DirectErosionHydrographShapeAuthority::RoutedHydrograph;
        day_frame.erosion_inputs.routed_hydrograph_runoff_fraction = Some(Box::new([0.0; 24]));
        if trace_enabled {
            day_frame.laned_active_routing =
                Some(Box::new(laned_active::DirectLanedActiveDayRouting {
                    canopy_height_m_consumed: None,
                    source_m3: 0.0,
                    soil_release_m3: 0.0,
                    solver_injected_m3: 0.0,
                    solver_inflow_m3: 0.0,
                    outlet_m3: 0.0,
                    mesh_end_storage_m3: 0.0,
                    clamp_m3: 0.0,
                    tail_fold_m3: 0.0,
                    routed_weights: [0.0; 24],
                    uniform_shape: false,
                    erosion_source_shape_degenerate: false,
                    trace_detail: None,
                }));
        }
        if lane_index + 1 == lane_count {
            books.latqcc_outlet_m3 = day_frame
                .subsurface_compute_shadow_projection
                .as_ref()
                .map_or(0.0, |subsurface| subsurface.lateral_flow_m * area_m2);
        }
        Ok(())
    }

    fn route_laned_active_day(
        frame: &DirectRunFrame,
        config: &laned_active::DirectLanedActiveConfig,
        day_frames: &mut [DirectDayFrame],
        lane_sources: &[laned_active::LanedActiveLaneSource],
        day_index: usize,
        window_s: Option<f64>,
        routing_evidence: &mut Vec<DirectPublicationActiveRoutingEvidence>,
    ) -> Result<laned_active::DirectLanedActiveDayBooks, DirectRuntimeError> {
        let lane_count = frame.identity.lane_count;
        let mut books = laned_active::DirectLanedActiveDayBooks::default();
        routing_evidence.clear();
        let mut upstream: Option<crate::ofe_routing::cascade::UpstreamHandoff> = None;
        for lane_index in 0..lane_count {
            let area_m2 = frame
                .lanes
                .get(lane_index)
                .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                    lane_index,
                    lane_count: frame.lanes.len(),
                })?
                .area_m2;
            let day_frame = &mut day_frames[lane_index];
            if let Some(window_s) = window_s {
                let trace_detail = config
                    .trace_detail_filter
                    .is_some_and(|filter| filter.matches(day_index, lane_index));
                let trace_steps = trace_detail && config.step_trace_enabled;
                let handoff = laned_active::laned_active_route_lane(
                    day_frame,
                    &config.lanes[lane_index],
                    &config.mesh_policy,
                    area_m2,
                    upstream.as_ref(),
                    window_s,
                    &mut books,
                    &lane_sources[lane_index],
                    config.max_dt_s,
                    trace_detail,
                    trace_steps,
                )
                .map_err(|source| {
                    Self::day_execution_failure(day_frame, lane_index, day_index, &source)
                })?;
                upstream = Some(handoff);
                let routing = day_frame.laned_active_routing.as_deref().ok_or(
                    DirectRuntimeError::MissingDirectUpstream {
                        upstream: "active router solver ledger capture",
                    },
                )?;
                routing_evidence.push(DirectPublicationActiveRoutingEvidence {
                    active: true,
                    soil_release_m3: routing.soil_release_m3,
                    solver_injected_m3: routing.solver_injected_m3,
                    solver_inflow_m3: routing.solver_inflow_m3,
                    solver_outflow_m3: routing.outlet_m3,
                    mesh_storage_delta_m3: routing.mesh_end_storage_m3,
                    clamp_m3: routing.clamp_m3,
                });
            } else {
                Self::mark_laned_active_zero_source_lane(
                    day_frame,
                    lane_index,
                    day_index,
                    lane_count,
                    area_m2,
                    config.trace_enabled,
                    &mut books,
                )?;
                routing_evidence.push(DirectPublicationActiveRoutingEvidence {
                    active: true,
                    ..DirectPublicationActiveRoutingEvidence::default()
                });
            }
        }
        Ok(books)
    }

    #[allow(clippy::too_many_arguments)]
    fn publish_laned_active_day<S>(
        frame: &mut DirectRunFrame,
        day_frames: &mut [DirectDayFrame],
        day_inputs: &[DirectPublicationDayInput],
        pre_day_water_balances: &[DirectPublicationPreDayWaterBalance],
        outgoing_transfers: &[Option<DirectPublishedTransfer>],
        routing_evidence: &[DirectPublicationActiveRoutingEvidence],
        staged_rows: &mut Vec<DirectPublicationDayRow>,
        books: &laned_active::DirectLanedActiveDayBooks,
        summary: &mut laned_active::DirectLanedActiveRunSummary,
        phase_plan: [DirectPhaseKind; DIRECT_PHASE_COUNT],
        phase_view_count: &mut u64,
        counters: &mut DirectExecutionCounters,
        row_count: &mut usize,
        consume_row: &mut S,
    ) -> Result<(), DirectRuntimeError>
    where
        S: FnMut(&DirectPublicationDayRow, &DirectDayFrame) -> Result<(), DirectRuntimeError>,
    {
        let lane_count = frame.identity.lane_count;
        let day_index = day_frames[0].day_index;
        staged_rows.clear();
        for lane_index in 0..lane_count {
            let day_frame = &mut day_frames[lane_index];
            day_frame
                .erosion_inflow_intake
                .clone_from(&frame.lanes[lane_index].erosion_inflow_intake);
            Self::run_day_spans_erosion_and_ledger(day_frame, counters).map_err(|source| {
                Self::day_execution_failure(day_frame, lane_index, day_index, &source)
            })?;
            laned_active::laned_active_record_trace(
                summary,
                day_frame,
                lane_index + 1 == lane_count,
                books.terminal_outlet_m3,
            )
            .map_err(|source| {
                Self::day_execution_failure(day_frame, lane_index, day_index, &source)
            })?;
            for phase in phase_plan {
                let view = day_frame.phase_view(phase);
                let _phase = view.phase();
                *phase_view_count += 1;
                counters.record_phase_status(phase, Self::phase_lifecycle_status(phase));
            }
            let lane =
                frame
                    .lanes
                    .get(lane_index)
                    .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                        lane_index,
                        lane_count: frame.lanes.len(),
                    })?;
            let active_routing = *routing_evidence.get(lane_index).ok_or(
                DirectRuntimeError::MissingDirectUpstream {
                    upstream: "active router publication evidence",
                },
            )?;
            let row = DirectPublicationDayRow::from_day_frame_with_water_balance(
                day_frame,
                &day_inputs[lane_index],
                lane,
                *pre_day_water_balances.get(lane_index).ok_or(
                    DirectRuntimeError::LaneIndexOutOfRange {
                        lane_index,
                        lane_count: pre_day_water_balances.len(),
                    },
                )?,
                outgoing_transfers
                    .get(lane_index)
                    .ok_or(DirectRuntimeError::LaneIndexOutOfRange {
                        lane_index,
                        lane_count: outgoing_transfers.len(),
                    })?
                    .clone(),
                Some(active_routing),
            )?;
            staged_rows.push(row);
            // E.3 is a same-day, lane-ordered dependency: publish lane N's
            // completed erosion outflow before lane N+1 seeds and solves its
            // erosion intake. The enclosing day rollback restores this
            // provisional persistent mutation if later preflight fails.
            if Self::publish_erosion_inflow_to_downstream(frame, day_frame)? {
                counters.record_dynamic_transfer_publication();
            }
        }
        validate_active_publication_day_rows(staged_rows)?;
        // All fallible internal mutations finish before callbacks. The caller
        // owns any callback side effects; a callback error still rolls back
        // this day's persistent run state in the enclosing day transaction.
        for day_frame in day_frames.iter() {
            frame.commit_day_frame(day_frame)?;
            counters.record_day_frame_commit();
            *row_count =
                row_count
                    .checked_add(1)
                    .ok_or(DirectRuntimeError::DirectDomainViolation {
                        field: "publication.row_count",
                    })?;
        }
        for (row, day_frame) in staged_rows.iter().zip(day_frames.iter()) {
            consume_row(row, day_frame)?;
        }
        Ok(())
    }

    #[allow(clippy::too_many_lines)]
    fn run_laned_active_publication_stream<F, S>(
        &self,
        frame: &mut DirectRunFrame,
        metadata: DirectPublicationRunMetadata,
        mut build_day_input: F,
        mut consume_row: S,
    ) -> Result<DirectStreamingPublicationExecution, DirectRuntimeError>
    where
        F: FnMut(
            &DirectRunFrame,
            usize,
            usize,
        ) -> Result<DirectPublicationDayInput, DirectRuntimeError>,
        S: FnMut(&DirectPublicationDayRow, &DirectDayFrame) -> Result<(), DirectRuntimeError>,
    {
        DIRECT_AUDIT.record_publication_capture_run();
        let config =
            frame
                .laned_active
                .clone()
                .ok_or(DirectRuntimeError::MissingDirectUpstream {
                    upstream: "laned_active configuration",
                })?;
        config.validate(frame.identity.lane_count)?;
        // Active routing requires the linear MOFE chain in lane-index order
        // (the cascade handoff and the closure books assume it).
        Self::validate_laned_active_topology(frame)?;
        let expected_row_count = frame
            .identity
            .lane_count
            .checked_mul(frame.identity.day_count)
            .ok_or(DirectRuntimeError::DirectDomainViolation {
                field: "publication.expected_row_count",
            })?;
        let identity = frame.identity;
        let mut phase_view_count = 0_u64;
        let mut counters = DirectExecutionCounters::default();
        let phase_plan = *frame.phase_plan.phases();
        let mut row_count = 0_usize;
        let mut summary = laned_active::DirectLanedActiveRunSummary::for_mesh_policy(
            config.mesh_policy,
            config.max_dt_s,
            config.trace_enabled,
        );
        let lane_count = frame.identity.lane_count;
        // Reused run-scope vectors retain raw publication provenance without
        // enlarging the fixed `DirectDayFrame` or allocating trace records.
        let mut pre_day_water_balances = Vec::with_capacity(lane_count);
        let mut outgoing_transfers = Vec::with_capacity(lane_count);
        let mut routing_evidence = Vec::with_capacity(lane_count);
        let mut staged_rows = Vec::with_capacity(lane_count);

        let r3c_before = (
            frame.lane_transfer_ledger.clone(),
            frame.lane_transfer_downstream_operands,
            frame.lane_transfer_shadow_projection,
        );
        let transfer_span_report = frame.run_r3c_lane_transfer_span()?;
        counters.record_span(
            transfer_span_report.phase_entry_count,
            transfer_span_report.direct_compute_count,
            transfer_span_report.state_mutation_count,
            transfer_span_report.downstream_operand_count,
            transfer_span_report.shadow_projection_count,
            transfer_span_report.compatibility_edge_invocation_count,
        );

        for day_index in 0..frame.identity.day_count {
            // Hydrology transfer and erosion-inflow helpers mutate lane-owned
            // downstream operands before publication.  Retain the complete
            // day-start lane state so any later validation/callback failure
            // cannot expose a partial day through persistent run state.
            let lanes_before_day = frame.lanes.clone();
            let groundwater_before_day = frame.groundwater;
            let day_result = (|| -> Result<(), DirectRuntimeError> {
                // Phase 1: hydrology for every lane, in lane order, with the
                // SURFACE transfer suppressed (router ownership) and the LATERAL
                // transfer published unchanged.
                let (mut day_frames, day_inputs, groundwater_output) =
                    Self::run_laned_active_hydrology_day(
                        frame,
                        day_index,
                        lane_count,
                        &mut counters,
                        &mut build_day_input,
                        &mut pre_day_water_balances,
                        &mut outgoing_transfers,
                    )?;

                // The shared day window (rev-27 window row): last active source
                // hour over ALL lanes + the drain tail; `None` = zero-source day.
                let (lane_sources, window_s) =
                    Self::laned_active_lane_sources(&day_frames, day_index)?;

                // Phase 2a: route every lane into local day frames/books before
                // any row consumer or committed frame can observe active-routed
                // outputs. Rev 40's clamp-source guard lives in the closure below,
                // so publishing before this point would not be fail-closed.
                let books = Self::route_laned_active_day(
                    frame,
                    &config,
                    &mut day_frames,
                    &lane_sources,
                    day_index,
                    window_s,
                    &mut routing_evidence,
                )?;

                laned_active::laned_active_enforce_day_closure(day_index, &books, &mut summary)?;
                laned_active::laned_active_record_groundwater(&mut summary, groundwater_output);

                // Phase 2b: after active route books have passed their fail-closed
                // guards, run erosion/ledger, build rows, publish dynamic transfer
                // operands, and commit in lane order. The erosion-inflow refresh
                // remains here so lane N+1 sees lane N's same-day erosion output.
                Self::publish_laned_active_day(
                    frame,
                    &mut day_frames,
                    &day_inputs,
                    &pre_day_water_balances,
                    &outgoing_transfers,
                    &routing_evidence,
                    &mut staged_rows,
                    &books,
                    &mut summary,
                    phase_plan,
                    &mut phase_view_count,
                    &mut counters,
                    &mut row_count,
                    &mut consume_row,
                )?;
                Ok(())
            })();
            if let Err(error) = day_result {
                frame.lanes = lanes_before_day;
                frame.groundwater = groundwater_before_day;
                if day_index == 0 {
                    frame.lane_transfer_ledger = r3c_before.0;
                    frame.lane_transfer_downstream_operands = r3c_before.1;
                    frame.lane_transfer_shadow_projection = r3c_before.2;
                }
                return Err(error);
            }
        }
        if row_count != expected_row_count {
            return Err(DirectRuntimeError::PublicationRowCountMismatch {
                expected_row_count,
                actual_row_count: row_count,
            });
        }
        frame.laned_active_summary = Some(Box::new(summary));

        Ok(DirectStreamingPublicationExecution {
            report: DirectExecutionReport {
                mode: self.mode,
                lane_count: frame.lanes.len(),
                day_count: frame.identity.day_count,
                planned_phase_count: frame.phase_plan.len(),
                canonical_phase_entry_count: phase_view_count,
                phase_view_count,
                phase_status_counts: counters.phase_status_counts(),
                phase_span_run_count: counters.spans,
                direct_phase_entry_count: counters.entries,
                direct_compute_count: counters.computes,
                state_mutation_count: counters.mutations,
                downstream_operand_count: counters.downstream_operands,
                shadow_projection_count: counters.shadows,
                compatibility_edge_invocation_count: counters.compatibility_edges,
                day_frame_commit_count: counters.day_frame_commits,
            },
            identity,
            metadata,
            row_count,
        })
    }

    fn publication_pre_day_raw_liquid(
        lane: &DirectLaneFrame,
        day_input: &DirectPublicationDayInput,
        day_index: usize,
        seeded_layers: &[DirectSubsurfaceLayerState],
    ) -> Result<f64, DirectRuntimeError> {
        if day_input.initial_soil_water_m.is_some()
            && day_input.pre_builder_raw_layers.is_none()
            && day_input
                .percolation_inputs
                .as_ref()
                .is_none_or(|inputs| inputs.layers.is_empty())
        {
            return Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "raw pre-builder layer initialization",
            });
        }
        if day_index > 0
            && day_input.pre_builder_raw_layers.is_none()
            && (day_input
                .percolation_inputs
                .as_ref()
                .is_some_and(|inputs| !inputs.layers.is_empty())
                || day_input
                    .subsurface_compute_inputs
                    .as_ref()
                    .is_some_and(|inputs| !inputs.layers.is_empty()))
        {
            return Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "raw pre-builder snapshot for replacement layers",
            });
        }
        let layers = if let Some(layers) = day_input.pre_builder_raw_layers.as_deref() {
            layers
        } else if day_index == 0 {
            day_input
                .percolation_inputs
                .as_ref()
                .map_or(seeded_layers, |inputs| {
                    if inputs.layers.is_empty() {
                        seeded_layers
                    } else {
                        inputs.layers.as_slice()
                    }
                })
        } else {
            lane.subsurface_layers.as_slice()
        };
        let (liquid, _) = projection::aggregate_storage_from_layers(layers)?;
        Ok(liquid)
    }

    fn validate_publication_raw_pre_scalar(
        day_frame: &DirectDayFrame,
        raw_liquid_m: f64,
    ) -> Result<(), DirectRuntimeError> {
        let scalar = day_frame.water.soil_water_m;
        let tolerance = day_frame
            .hydrology_projection_inputs
            .aggregate_storage_tolerance_m;
        validate_nonnegative_direct_m("publication_input.raw_pre_scalar_m", scalar)?;
        validate_nonnegative_direct_m(
            "publication_input.raw_pre_aggregate_tolerance_m",
            tolerance,
        )?;
        if (scalar - raw_liquid_m).abs() > tolerance {
            return Err(DirectRuntimeError::DirectClosureToleranceExceeded {
                field: "publication_input.raw_pre_scalar_consistency",
            });
        }
        Ok(())
    }

    fn apply_publication_day_input(
        day_frame: &mut DirectDayFrame,
        day_input: &DirectPublicationDayInput,
    ) -> Result<(), DirectRuntimeError> {
        Self::validate_native_day_input(day_frame, day_input)?;
        validate_nonnegative_direct_m(
            "publication_input.precipitation_m",
            day_input.precipitation_m,
        )?;
        validate_finite(
            "publication_input.effective_temperature_c",
            day_input.effective_temperature_c,
        )?;
        if let Some(canopy_cover_fraction) = day_input.canopy_cover_fraction {
            validate_finite(
                "publication_input.canopy_cover_fraction",
                canopy_cover_fraction,
            )?;
            if !(0.0..=1.0).contains(&canopy_cover_fraction) {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "publication_input.canopy_cover_fraction",
                });
            }
        }
        day_frame.forcing.precipitation_m = day_input.precipitation_m;
        day_frame.forcing.effective_temperature_c = day_input.effective_temperature_c;
        day_frame.interception_m = day_input.interception_m;
        day_frame.wat5_subhourly_requested = day_input.wat5_subhourly_requested;
        day_frame
            .native_ground_day_input
            .clone_from(&day_input.native_ground_day_input);
        day_frame.storage_reconciliation_inputs.interception_m = day_input.interception_m;
        if let Some(initial_soil_water_m) = day_input.initial_soil_water_m {
            validate_nonnegative_direct_m(
                "publication_input.initial_soil_water_m",
                initial_soil_water_m,
            )?;
            day_frame.water.soil_water_m = initial_soil_water_m;
        }
        if let Some(storage_input_inputs) = day_input.storage_input_inputs {
            day_frame.storage_input_inputs = storage_input_inputs;
        }
        if let Some(liquid_input_inputs) = day_input.liquid_input_inputs {
            day_frame.liquid_input_inputs = liquid_input_inputs;
        } else {
            day_frame.liquid_input_inputs.liquid_input_handoff_m = day_input.precipitation_m;
        }
        Self::apply_publication_percolation_input(day_frame, day_input)?;
        if let Some(infiltration_depression_inputs) = &day_input.infiltration_depression_inputs {
            day_frame.infiltration_depression_inputs = infiltration_depression_inputs.clone();
        }
        Self::apply_publication_subsurface_input(day_frame, day_input)?;
        if let Some(evapotranspiration_compute_inputs) =
            day_input.evapotranspiration_compute_inputs.clone()
        {
            let mut evapotranspiration_compute_inputs = evapotranspiration_compute_inputs;
            if evapotranspiration_compute_inputs.stage_state.is_none() {
                evapotranspiration_compute_inputs.stage_state =
                    day_frame.evapotranspiration_compute_inputs.stage_state;
            }
            day_frame.evapotranspiration_compute_inputs = evapotranspiration_compute_inputs;
        }
        if let Some(decomposition_inputs) = day_input.decomposition_inputs {
            *day_frame.decomposition_inputs = decomposition_inputs;
        }
        if let Some(residue_partition_inputs) = day_input.residue_partition_inputs {
            day_frame.residue_partition_inputs = residue_partition_inputs;
        }
        if let Some(annual_growth_inputs) = day_input.annual_growth_inputs {
            day_frame.annual_growth_inputs = annual_growth_inputs;
        }
        if let Some(perennial_growth_inputs) = day_input.perennial_growth_inputs {
            day_frame.perennial_growth_inputs = perennial_growth_inputs;
        }
        if let Some(snow_coupling_inputs) = &day_input.snow_coupling_inputs {
            day_frame.snow_coupling_inputs = snow_coupling_inputs.clone();
        }
        if let Some(hydrology_projection_inputs) = day_input.hydrology_projection_inputs {
            day_frame.hydrology_projection_inputs = hydrology_projection_inputs;
        }
        if let Some(erosion_inputs) = &day_input.erosion_inputs {
            day_frame.erosion_inputs = erosion_inputs.clone();
        }
        day_frame
            .winter_frost_outcome
            .clone_from(&day_input.winter_frost_outcome);
        if let Some(frost_storage_liquid_delta_m) = day_input.frost_storage_liquid_delta_m {
            validate_finite(
                "publication_input.frost_storage_liquid_delta_m",
                frost_storage_liquid_delta_m,
            )?;
            day_frame.frost_storage_liquid_delta_m = Some(frost_storage_liquid_delta_m);
        }
        day_frame
            .frost_layer_carry_projection
            .clone_from(&day_input.frost_layer_carry_projection);
        if day_input.frost_runtime_carry.is_some() {
            day_frame
                .frost_runtime_carry
                .clone_from(&day_input.frost_runtime_carry);
        }
        day_frame.accept_strict_v1_source_receipt(day_input.strict_v1_source_receipt.clone())?;
        day_frame.accept_no_irs_proof(day_input.no_irs_cap_proof.clone())?;
        Ok(())
    }

    fn validate_native_day_input(
        day_frame: &DirectDayFrame,
        day_input: &DirectPublicationDayInput,
    ) -> Result<(), DirectRuntimeError> {
        if day_frame.native_daily_inventory.is_some()
            || day_frame
                .native_ground_owner
                .as_ref()
                .is_some_and(|owner| owner.restart.is_some())
        {
            let annual = day_frame.annual_growth_inputs.water_stress.to_bits();
            let perennial = day_frame.perennial_growth_inputs.water_stress.to_bits();
            if day_input
                .annual_growth_inputs
                .is_some_and(|input| input.water_stress.to_bits() != annual)
                || day_input
                    .perennial_growth_inputs
                    .is_some_and(|input| input.water_stress.to_bits() != perennial)
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.callback_stress",
                });
            }
        }
        let Some(native_day_input) = &day_input.native_ground_day_input else {
            return Ok(());
        };
        let owner = day_frame.native_ground_owner.as_ref().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "qualified native-ground initial column",
            },
        )?;
        native_day_input.validate_for_binding(&owner.binding, day_frame.day_index)
    }

    fn apply_publication_percolation_input(
        day_frame: &mut DirectDayFrame,
        day_input: &DirectPublicationDayInput,
    ) -> Result<(), DirectRuntimeError> {
        let Some(percolation_inputs) = &day_input.percolation_inputs else {
            return Ok(());
        };
        let mut percolation_inputs = percolation_inputs.clone();
        if day_frame.day_index > 0 && !day_frame.percolation_inputs.layers.is_empty() {
            if percolation_inputs.layers.is_empty() {
                percolation_inputs
                    .layers
                    .clone_from(&day_frame.percolation_inputs.layers);
                percolation_inputs.soil_water_initial_m = day_frame.water.soil_water_m;
            } else if percolation_inputs.layers.len() != day_frame.percolation_inputs.layers.len() {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "publication_input.percolation_layers",
                });
            }
        } else if percolation_inputs.layers.is_empty() {
            percolation_inputs
                .layers
                .clone_from(&day_frame.percolation_inputs.layers);
            percolation_inputs.soil_water_initial_m = day_frame.water.soil_water_m;
        }
        day_frame.percolation_inputs = percolation_inputs;
        Ok(())
    }

    fn apply_publication_subsurface_input(
        day_frame: &mut DirectDayFrame,
        day_input: &DirectPublicationDayInput,
    ) -> Result<(), DirectRuntimeError> {
        let Some(subsurface_compute_inputs) = &day_input.subsurface_compute_inputs else {
            return Ok(());
        };
        let mut subsurface_compute_inputs = subsurface_compute_inputs.clone();
        if day_frame.day_index > 0 && !day_frame.subsurface_compute_inputs.layers.is_empty() {
            if subsurface_compute_inputs.layers.is_empty() {
                subsurface_compute_inputs
                    .layers
                    .clone_from(&day_frame.subsurface_compute_inputs.layers);
            } else if subsurface_compute_inputs.layers.len()
                != day_frame.subsurface_compute_inputs.layers.len()
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "publication_input.subsurface_layers",
                });
            }
        } else if subsurface_compute_inputs.layers.is_empty() {
            subsurface_compute_inputs
                .layers
                .clone_from(&day_frame.subsurface_compute_inputs.layers);
        }
        day_frame.subsurface_compute_inputs = subsurface_compute_inputs;
        Ok(())
    }

    /// DC01: unit-normalized hourly distribution of the day's surface runoff
    /// (WB14 post-partition runoff + saturation carry). Positive runoff
    /// without a closing profile fails closed; all-zero when there is no runoff.
    /// Delegates to the shared shape authority
    /// (`runoff::dc01_surface_runoff_hourly_weights`, ADR-0036
    /// `REF-SED-DC01-SHAPE`) so the transfer publication and the
    /// hydrograph-resolved erosion substrate consume ONE hourly shape.
    fn dc01_surface_transfer_weights(
        q_runoff_m: f64,
        wb14_hourly_excess_m: &[f64; DIRECT_TRANSFER_HOUR_COUNT],
        hourly_saturation_carry_m: &[f64; DIRECT_TRANSFER_HOUR_COUNT],
    ) -> Result<[f64; DIRECT_TRANSFER_HOUR_COUNT], DirectRuntimeError> {
        crate::direct_runtime::runoff::dc01_surface_runoff_hourly_weights(
            q_runoff_m,
            wb14_hourly_excess_m,
            hourly_saturation_carry_m,
        )
    }

    /// E.3 (INV-SED-012): publish the inter-OFE erosion inflow to the
    /// downstream lane — the prior lane's hourly outflow discharge and
    /// sediment discharge (EROSION lineage: the Wave-1 solve's own
    /// surfaces, never water-transfer substitutes), its static slopes,
    /// solve-final coefficient sets, and exiting class fractions.
    fn publish_erosion_inflow_to_downstream(
        frame: &mut DirectRunFrame,
        day_frame: &DirectDayFrame,
    ) -> Result<bool, DirectRuntimeError> {
        if !day_frame.erosion_inputs.wave1_operand_seed.enabled
            || day_frame.wave1_hourly_plan.is_empty()
        {
            return Ok(false);
        }
        let (_, _, downstream_lane_id) = {
            let lane = frame.lanes.get(day_frame.lane_index).ok_or(
                DirectRuntimeError::LaneIndexOutOfRange {
                    lane_index: day_frame.lane_index,
                    lane_count: frame.lanes.len(),
                },
            )?;
            (lane.lane_id, lane.upstream_lane_id, lane.downstream_lane_id)
        };
        if downstream_lane_id == 0 {
            return Ok(false);
        }
        let downstream_index = usize::try_from(downstream_lane_id - 1).map_err(|_| {
            DirectRuntimeError::LaneIdOverflow {
                lane_index: day_frame.lane_index,
            }
        })?;

        let peak = day_frame.peak_runoff_shadow_projection.as_ref().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "E.3 erosion inflow publisher peak-runoff producer",
            },
        )?;
        let continuity = day_frame.erosion.wave1_continuity.as_deref().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "E.3 erosion inflow publisher continuity state",
            },
        )?;
        let publication = &day_frame.erosion_downstream_operands.publication;
        let hourly_sediment_kg = publication.hourly_sediment_mass_kg.ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "E.3 erosion inflow publisher hourly sediment surface",
            },
        )?;
        let seed = &day_frame.erosion_inputs.wave1_operand_seed;
        if seed.field_width_m <= 0.0 || seed.efflen_m <= 0.0 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "erosion.inflow_publisher.geometry",
            });
        }

        let mut hourly_qout_m2_s = [0.0_f64; 24];
        let mut hourly_qsout_kg_m_s = [0.0_f64; 24];
        for hour in 0..24 {
            hourly_qout_m2_s[hour] =
                peak.q_runoff_m * day_frame.wave1_hourly_weights[hour] / 3600.0 * seed.efflen_m;
            hourly_qsout_kg_m_s[hour] = hourly_sediment_kg[hour] / seed.field_width_m / 3600.0;
        }
        let sedcon = publication.sediment_concentration_kg_m3.unwrap_or([0.0; 5]);
        let sedcon_total: f64 = sedcon.iter().sum();
        let exit_fractions = if sedcon_total > 0.0 {
            core::array::from_fn(|index| sedcon[index] / sedcon_total)
        } else {
            // Legacy `route.for:158`: no exiting flow-load => zero fractions.
            [0.0; 5]
        };

        let intake = DirectErosionInflowIntake {
            hourly_qout_m2_s,
            hourly_qsout_kg_m_s,
            prior_slpend: seed.slpend,
            prior_cnslp: seed.avg_slope,
            prior_end_shear: continuity.end_shear_coefficients,
            prior_end_transport: continuity.end_transport_coefficients,
            exit_fractions,
        };
        let downstream_lane_count = frame.lanes.len();
        let downstream_lane = frame.lanes.get_mut(downstream_index).ok_or(
            DirectRuntimeError::LaneIndexOutOfRange {
                lane_index: downstream_index,
                lane_count: downstream_lane_count,
            },
        )?;
        downstream_lane.erosion_inflow_intake = Some(Box::new(intake));
        Ok(true)
    }

    fn publish_dynamic_transfer_to_downstream(
        frame: &mut DirectRunFrame,
        day_frame: &DirectDayFrame,
    ) -> Result<Option<DirectPublishedTransfer>, DirectRuntimeError> {
        Self::publish_dynamic_transfer_to_downstream_with_ownership(frame, day_frame, false)
    }

    /// D15A (rev 27, `INV-OFEROUTE-009`): when `router_owns_surface` the
    /// SURFACE portion of the dynamic transfer is NOT published — the active
    /// router carries the inter-OFE surface water as the routed hydrograph
    /// handoff, and DC01's daily-lump surface admission must see zero (the
    /// double-feed guard in the routing step enforces it). The LATERAL
    /// (`ui_LfCrf`-lineage) carry is published unchanged: the router
    /// supersedes surface runon only (`GAP-OFEROUTE-006`).
    fn publish_dynamic_transfer_to_downstream_with_ownership(
        frame: &mut DirectRunFrame,
        day_frame: &DirectDayFrame,
        router_owns_surface: bool,
    ) -> Result<Option<DirectPublishedTransfer>, DirectRuntimeError> {
        let (lane_id, upstream_lane_id, downstream_lane_id) = {
            let lane = frame.lanes.get(day_frame.lane_index).ok_or(
                DirectRuntimeError::LaneIndexOutOfRange {
                    lane_index: day_frame.lane_index,
                    lane_count: frame.lanes.len(),
                },
            )?;
            (lane.lane_id, lane.upstream_lane_id, lane.downstream_lane_id)
        };
        if downstream_lane_id == 0 {
            return Ok(None);
        }
        let downstream_index = usize::try_from(downstream_lane_id - 1).map_err(|_| {
            DirectRuntimeError::LaneIdOverflow {
                lane_index: day_frame.lane_index,
            }
        })?;
        let downstream_lane_count = frame.lanes.len();
        let downstream_lane = frame.lanes.get_mut(downstream_index).ok_or(
            DirectRuntimeError::LaneIndexOutOfRange {
                lane_index: downstream_index,
                lane_count: downstream_lane_count,
            },
        )?;
        if downstream_lane.upstream_lane_id != lane_id {
            return Err(DirectRuntimeError::InvalidLaneTopology {
                lane_index: day_frame.lane_index,
                lane_id,
                upstream_lane_id,
                downstream_lane_id,
            });
        }
        validate_nonnegative_direct_m(
            "dynamic_transfer.upstream_area_ratio",
            downstream_lane.upstream_area_ratio,
        )?;
        let subsurface = day_frame
            .subsurface_compute_shadow_projection
            .as_ref()
            .ok_or(DirectRuntimeError::MissingDirectUpstream {
                upstream: "R4O subsurface compute producer",
            })?;
        let runoff = day_frame.runoff_shadow_projection.as_ref().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "R4A runoff partition producer",
            },
        )?;
        let mut surface_carry_m = [0.0; DIRECT_TRANSFER_HOUR_COUNT];
        let mut lateral_carry_m = [0.0; DIRECT_TRANSFER_HOUR_COUNT];
        validate_nonnegative_direct_m("dynamic_transfer.surface_runoff_m", runoff.q_runoff_m)?;
        // DC01 (INV-RUNOFFPART-031 / M2): the transferred TOTAL stays the exact
        // slot-0 lump (bitwise-identical R4J totals); the hourly DISTRIBUTION
        // rides separately as unit-normalized weights shaped by the WB14
        // infiltration-excess profile plus the hourly saturation carry. Nothing
        // consumes the weights until M3 supply admission.
        // D15A: with `router_owns_surface` the surface lump and weights stay
        // zero — the routed hydrograph handoff is the surface carrier.
        let surface_hourly_weights = if router_owns_surface {
            [0.0; DIRECT_TRANSFER_HOUR_COUNT]
        } else {
            surface_carry_m[0] = runoff.q_runoff_m;
            Self::dc01_surface_transfer_weights(
                runoff.q_runoff_m,
                &day_frame.wb14_hourly_excess_m,
                &subsurface.hourly_saturation_carry_m,
            )?
        };
        for (target, source) in lateral_carry_m
            .iter_mut()
            .zip(subsurface.hourly_lateral_carry_m.iter())
        {
            validate_nonnegative_direct_m("dynamic_transfer.lateral_carry_m", *source)?;
            *target = *source;
        }
        downstream_lane.transfer.surface_carry_m = surface_carry_m;
        downstream_lane.transfer.surface_hourly_weights = surface_hourly_weights;
        downstream_lane.transfer.lateral_carry_m = lateral_carry_m;
        downstream_lane.transfer.upstream_flow_m = 0.0;
        downstream_lane.transfer.subsurface_input_m = 0.0;
        DIRECT_AUDIT.record_downstream_operand_production();
        DIRECT_AUDIT.record_direct_state_mutation();
        Ok(Some(DirectPublishedTransfer {
            surface_hourly_m: surface_carry_m,
            lateral_hourly_m: lateral_carry_m,
            recipient_area_m2: downstream_lane.area_m2,
        }))
    }

    fn day_execution_failure(
        day_frame: &DirectDayFrame,
        lane_index: usize,
        day_index: usize,
        source: &DirectRuntimeError,
    ) -> DirectRuntimeError {
        let mut detail = source.to_string();
        if matches!(
            source,
            DirectRuntimeError::DirectClosureToleranceExceeded {
                field: "hydrology_projection.aggregate_storage_delta_m"
                    | "hydrology_projection.frozen_layer_storage_m"
            }
        ) {
            if let (Some(storage), Some(evapotranspiration)) = (
                day_frame.storage_shadow_projection.as_ref(),
                day_frame
                    .evapotranspiration_compute_shadow_projection
                    .as_ref(),
            ) {
                if let Ok((aggregate_storage_from_layers_m, frozen_layer_storage_m)) =
                    projection::aggregate_storage_from_layers(
                        &evapotranspiration.layer_state_after_root_uptake,
                    )
                {
                    let aggregate_storage_delta_m =
                        aggregate_storage_from_layers_m - storage.storage_reconciled_m;
                    detail = format!(
                        "{detail}; aggregate_storage_from_layers_m={aggregate_storage_from_layers_m}; storage_reconciled_m={}; aggregate_storage_delta_m={aggregate_storage_delta_m}; frozen_layer_storage_m={frozen_layer_storage_m}; projected_frozen_soil_water_m={}; tolerance_m={}; storage_initial_m={}; precip_input_m={}; q_runoff_m={}; evapotranspiration_m={}; deep_seepage_m={}; subsurface_loss_m={}; frost_liquid_delta_m={}; liquid_input_m={}; cumulative_infiltration_m={}; depression_storage_delta_m={}; surface_saturation_runoff_m={}",
                        storage.storage_reconciled_m,
                        day_frame.hydrology_projection_inputs.frozen_soil_water_m,
                        day_frame
                            .hydrology_projection_inputs
                            .aggregate_storage_tolerance_m,
                        storage.storage_initial_m,
                        storage.precip_input_m,
                        storage.q_runoff_m,
                        storage.evapotranspiration_m,
                        storage.deep_seepage_m,
                        storage.subsurface_loss_m,
                        storage.frost_liquid_delta_m,
                        day_frame.liquid_input.liquid_input_m,
                        day_frame.infiltration_depression.cumulative_infiltration_m,
                        day_frame.infiltration_depression.depression_storage_delta_m,
                        day_frame.saturation_addback.surface_saturation_runoff_m
                    );
                }
            }
        } else if matches!(
            source,
            DirectRuntimeError::NegativeDirectValue {
                field: "runoff_partition.partition_runoff_m"
            }
        ) {
            detail = format!(
                "{detail}; liquid_input_m={}; runon_input_m={}; cumulative_infiltration_m={}; depression_storage_delta_m={}; surface_saturation_runoff_m={}; interception_m={}; storage_precip_input_m={}",
                day_frame.runoff_partition_inputs.liquid_input_m,
                day_frame.runoff_partition_inputs.runon_input_m,
                day_frame.runoff_partition_inputs.cumulative_infiltration_m,
                day_frame.runoff_partition_inputs.depression_storage_delta_m,
                day_frame
                    .runoff_partition_inputs
                    .surface_saturation_runoff_m,
                day_frame.interception_m,
                day_frame.storage_reconciliation_inputs.precip_input_m
            );
        }
        DirectRuntimeError::DirectDayExecutionFailure {
            lane_index,
            day_index,
            detail,
        }
    }

    #[must_use]
    const fn phase_lifecycle_status(phase: DirectPhaseKind) -> DirectPhaseLifecycleStatus {
        match phase {
            DirectPhaseKind::Normalization
            | DirectPhaseKind::StorageBounds
            | DirectPhaseKind::DecompositionTransition
            | DirectPhaseKind::ResiduePartitionTransition
            | DirectPhaseKind::AnnualGrowthTransition
            | DirectPhaseKind::PerennialGrowthTransition
            | DirectPhaseKind::PercolationDeepSeepage
            | DirectPhaseKind::Evapotranspiration
            | DirectPhaseKind::Drainage
            | DirectPhaseKind::LateralTransfer
            | DirectPhaseKind::PlantRootUptake
            | DirectPhaseKind::RunoffReconciliation
            | DirectPhaseKind::StorageReconciliation
            | DirectPhaseKind::ClosureDiagnostics => DirectPhaseLifecycleStatus::Executed,
        }
    }

    fn run_day_spans(
        day_frame: &mut DirectDayFrame,
        counters: &mut DirectExecutionCounters,
        winter_frost_compute_inputs: Option<&crate::hydrology::DirectWinterFrostComputeInputs>,
    ) -> Result<(), DirectRuntimeError> {
        Self::run_day_spans_hydrology(day_frame, counters, winter_frost_compute_inputs)?;
        // Native daily custody is private and must dispatch before legacy
        // erosion/water-ledger tail owners can observe or mutate it.
        if day_frame.native_ground_owner.is_some() || day_frame.native_ground_day_input.is_some() {
            return Ok(());
        }
        Self::run_day_spans_erosion_and_ledger(day_frame, counters)
    }

    /// The day pipeline through the hydrology projection (everything before
    /// the erosion span). D15A (rev 27): split point for the active owner —
    /// the routed source operands (`wb14_hourly_excess`, the R4O hourly
    /// carries, `q_runoff`) are all committed here, and the
    /// routing step must run after this half and before the erosion half so
    /// the D13 consumer sees the routed shape. The default path calls both
    /// halves back-to-back (identical span sequence).
    fn run_day_spans_hydrology(
        day_frame: &mut DirectDayFrame,
        counters: &mut DirectExecutionCounters,
        winter_frost_compute_inputs: Option<&crate::hydrology::DirectWinterFrostComputeInputs>,
    ) -> Result<(), DirectRuntimeError> {
        let diagnostics = HydrologyDiagnosticsGuard::begin()?;
        let mut candidate = day_frame.clone();
        let mut candidate_counters = *counters;
        Self::run_day_spans_hydrology_candidate(
            &mut candidate,
            &mut candidate_counters,
            winter_frost_compute_inputs,
        )?;
        *day_frame = candidate;
        *counters = candidate_counters;
        diagnostics.commit();
        Ok(())
    }

    fn run_day_spans_hydrology_candidate(
        day_frame: &mut DirectDayFrame,
        counters: &mut DirectExecutionCounters,
        winter_frost_compute_inputs: Option<&crate::hydrology::DirectWinterFrostComputeInputs>,
    ) -> Result<(), DirectRuntimeError> {
        if day_frame.native_ground_owner.is_some() || day_frame.native_ground_day_input.is_some() {
            return Self::run_native_day_spans_hydrology_candidate(day_frame, counters);
        }
        day_frame.frost_daily_consumers =
            winter_frost_compute_inputs.map(|inputs| DirectFrostDailyConsumers {
                residue_depth_m: inputs.thermal.residue_depth_m,
                canopy_height_m: inputs.thermal.canopy_height_m,
            });
        record_direct_span_report!(counters, day_frame.run_r5b_normalization_phase());
        record_direct_span_report!(counters, day_frame.run_r5b_storage_bounds_phase());
        record_direct_span_report!(counters, day_frame.run_r5c_decomposition_phase());
        record_direct_span_report!(counters, day_frame.run_r5c_residue_partition_phase());
        record_direct_span_report!(counters, day_frame.run_r5d_annual_growth_phase());
        record_direct_span_report!(counters, day_frame.run_r5d_perennial_growth_phase());
        record_direct_span_report!(counters, day_frame.run_r4c_storage_input_span());
        if day_frame.apply_r4w_winter_frost_ingress()? {
            counters.record_dynamic_transfer_publication();
        }
        record_direct_span_report!(counters, day_frame.run_r4i_liquid_input_span());
        record_direct_span_report!(counters, day_frame.run_r4j_runon_carry_span());
        record_direct_span_report!(counters, day_frame.run_r4k_infiltration_depression_span());
        if day_frame.percolation_inputs.water_balance_cadence
            == crate::DirectWaterBalanceCadence::Hourly
        {
            let (percolation, et, subsurface) =
                day_frame.run_hourly_hydrology_span(winter_frost_compute_inputs)?;
            record_direct_span_report!(counters, Ok::<_, DirectRuntimeError>(percolation));
            record_direct_span_report!(counters, Ok::<_, DirectRuntimeError>(et));
            record_direct_span_report!(counters, Ok::<_, DirectRuntimeError>(subsurface));
        } else {
            record_direct_span_report!(counters, day_frame.run_r4m_percolation_span());
            record_direct_span_report!(counters, day_frame.run_r4n_surface_et_span());
            day_frame
                .project_r4x_winter_local_liquid_before_saturation(winter_frost_compute_inputs)?;
            record_direct_span_report!(counters, day_frame.run_r4o_subsurface_compute_span());
        }
        record_direct_span_report!(counters, day_frame.run_r4n_root_uptake_span());
        record_direct_span_report!(counters, day_frame.run_r4g_snow_coupling_span());
        record_direct_span_report!(counters, day_frame.run_r4l_saturation_addback_span());
        record_direct_span_report!(
            counters,
            day_frame.run_r4a_runoff_partition_span_with_winter_frost(winter_frost_compute_inputs)
        );
        record_direct_span_report!(counters, day_frame.run_r7d6_peak_runoff_span());
        day_frame.run_wat5_subhourly_generation()?;
        record_direct_span_report!(counters, day_frame.run_r4b_storage_reconciliation_span());
        record_direct_span_report!(counters, day_frame.run_r4pqz_hydrology_projection_span());

        Ok(())
    }

    fn validate_native_hydraulic_source(
        consumer: &crate::NativeGroundConsumer,
        percolation_inputs: &DirectPercolationInputs,
        subsurface_inputs: &DirectSubsurfaceComputeInputs,
    ) -> Result<(), DirectRuntimeError> {
        let phase = consumer
            .soil_phase_snapshot()
            .map_err(DirectRuntimeError::NativeGroundAdmission)?;
        if phase.len() != percolation_inputs.layers.len()
            || phase.len() != subsurface_inputs.layers.len()
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.hydraulic_layer_identity",
            });
        }
        let native_parameters = consumer.soil_parameters();
        for (index, percolation) in percolation_inputs.layers.iter().enumerate() {
            let subsurface = &subsurface_inputs.layers[index];
            // Keep the producer's operation order: `phi*d - R0_depth`.
            // Reassociating it as `(phi-r)*d` changes the exact admission
            // value and would permit a differently rounded source geometry.
            let canonical_upper_limit_m = percolation.porosity * percolation.depth_m
                - percolation.residual_theta * percolation.depth_m;
            let canonical_field_capacity_m = (percolation.field_capacity_theta
                - percolation.residual_theta)
                * percolation.depth_m;
            if !percolation.depth_m.is_finite()
                || percolation.depth_m <= 0.0
                || !percolation.residual_theta.is_finite()
                || percolation.residual_theta < 0.0
                || !percolation.field_capacity_m.is_finite()
                || percolation.field_capacity_m < 0.0
                || percolation.field_capacity_m.to_bits() != canonical_field_capacity_m.to_bits()
                || !percolation.upper_limit_m.is_finite()
                || percolation.upper_limit_m < percolation.field_capacity_m
                || !percolation.porosity.is_finite()
                || !(0.0 < percolation.porosity && percolation.porosity < 1.0)
                || percolation.upper_limit_m.to_bits() != canonical_upper_limit_m.to_bits()
                || percolation.depth_m.to_bits() != native_parameters.soil_depth_m[index].to_bits()
                || percolation.porosity.to_bits()
                    != native_parameters.soil_porosity[index].to_bits()
                || subsurface.depth_m.to_bits() != percolation.depth_m.to_bits()
                || subsurface.porosity.to_bits() != percolation.porosity.to_bits()
                || subsurface.residual_theta.to_bits() != percolation.residual_theta.to_bits()
                || subsurface.field_capacity_m.to_bits() != percolation.field_capacity_m.to_bits()
                || subsurface.upper_limit_m.to_bits() != percolation.upper_limit_m.to_bits()
                || subsurface.conductivity_m_s.to_bits() != percolation.conductivity_m_s.to_bits()
                || subsurface.lateral_conductivity_m_s.to_bits()
                    != percolation.lateral_conductivity_m_s.to_bits()
                || subsurface.field_capacity_theta.to_bits()
                    != percolation.field_capacity_theta.to_bits()
                || subsurface.coca.to_bits() != percolation.coca.to_bits()
            {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_ground_day_input.hydraulic_source",
                });
            }
        }
        Ok(())
    }

    fn admit_native_transport_edges(
        edges: &[crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge],
        wb14_ingress_mass: f64,
        supplied_energy_j_m2: f64,
    ) -> Result<NativeDirectIngressCustody, DirectRuntimeError> {
        use crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge;

        let ingress = edges.iter().fold(
            NativeIngressAggregate {
                recorder_ingress_mass: 0.0,
                recorder_ingress_abs_mass: 0.0,
                ingress_count: 0,
            },
            |mut ingress, edge| {
                if let DirectNativeHydraulicGrossEdge::ExternalIngress { amount_m, .. } = edge {
                    let mass = amount_m * 1000.0;
                    ingress.recorder_ingress_mass += mass;
                    ingress.recorder_ingress_abs_mass += mass.abs();
                    ingress.ingress_count += 1;
                }
                ingress
            },
        );
        Self::native_ingress_recorder_closure(
            wb14_ingress_mass,
            ingress.recorder_ingress_mass,
            wb14_ingress_mass.abs() + ingress.recorder_ingress_abs_mass,
        )?;
        Ok(NativeDirectIngressCustody {
            recorder_ingress_mass: openwepp_unit_boundary::AreaMass::try_new(
                ingress.recorder_ingress_mass,
            )
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "native_transport.recorder_ingress_mass",
            })?,
            transport_edges: Self::native_hourly_transport_edges(
                edges,
                supplied_energy_j_m2,
                ingress,
            )?,
        })
    }

    /// Maps the sealed source hydraulic plan into the approved fixed-gross
    /// caloric transport plan.  Only the WB14 ingress has supplied H; all
    /// internal and egress H is owned by the transport operator's evolving
    /// donor state.
    #[allow(
        clippy::too_many_lines,
        reason = "The sealed-edge to caloric-plan mapping retains each source custody branch together."
    )]
    fn native_hourly_transport_edges(
        edges: &[crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge],
        supplied_energy_j_m2: f64,
        ingress: NativeIngressAggregate,
    ) -> Result<Vec<crate::native_ground::NativeGroundLiquidTransfer>, DirectRuntimeError> {
        use crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge;
        use crate::native_ground::{NativeGroundLiquidCaloricModel, NativeGroundLiquidTransfer};
        use openwepp_unit_boundary::{AreaEnergy, AreaMass};

        if !supplied_energy_j_m2.is_finite() {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_transport.wb14_supply",
            });
        }
        let ingress_mass = ingress.recorder_ingress_mass;
        let ingress_energy = if ingress_mass == 0.0 && supplied_energy_j_m2 == 0.0 {
            0.0
        } else if ingress_mass > 0.0 {
            supplied_energy_j_m2
        } else {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_transport.wb14_energy_without_receiver",
            });
        };
        if !ingress_energy.is_finite() {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_transport.wb14_ingress_energy",
            });
        }
        let mut seen_ingress = 0_usize;
        let mut remaining_energy = ingress_energy;
        let mut transfers = Vec::with_capacity(edges.len());
        for edge in edges {
            match *edge {
                DirectNativeHydraulicGrossEdge::ExternalIngress {
                    receiver_layer,
                    amount_m,
                } => {
                    let mass_kg_m2 = amount_m * 1000.0;
                    seen_ingress += 1;
                    let energy_j_m2 = if seen_ingress == ingress.ingress_count {
                        remaining_energy
                    } else {
                        ingress_energy * mass_kg_m2 / ingress_mass
                    };
                    remaining_energy -= energy_j_m2;
                    let donor_temperature =
                        crate::native_ground::native_liquid_temperature_from_supplied_enthalpy(
                            mass_kg_m2,
                            energy_j_m2,
                        )
                        .map_err(DirectRuntimeError::NativeGroundAdmission)?;
                    transfers.push(NativeGroundLiquidTransfer::ExternalIngress {
                        donor_lineage: "native-wb14-ingress".to_string(),
                        receiver_layer,
                        mass: AreaMass::try_new(mass_kg_m2).map_err(|_| {
                            DirectRuntimeError::DirectDomainViolation {
                                field: "native_transport.ingress_mass",
                            }
                        })?,
                        enthalpy: AreaEnergy::try_new(energy_j_m2).map_err(|_| {
                            DirectRuntimeError::DirectDomainViolation {
                                field: "native_transport.ingress_energy",
                            }
                        })?,
                        donor_temperature,
                        caloric_model: NativeGroundLiquidCaloricModel::V1,
                    });
                }
                DirectNativeHydraulicGrossEdge::Internal {
                    donor_layer,
                    receiver_layer,
                    amount_m,
                    source,
                } => transfers.push(NativeGroundLiquidTransfer::Internal {
                    donor_layer,
                    receiver_layer,
                    donor_lineage: format!("native-hydraulic-{source:?}-donor:{donor_layer}"),
                    receiver_lineage: format!(
                        "native-hydraulic-{source:?}-receiver:{receiver_layer}"
                    ),
                    mass: AreaMass::try_new(amount_m * 1000.0).map_err(|_| {
                        DirectRuntimeError::DirectDomainViolation {
                            field: "native_transport.internal_mass",
                        }
                    })?,
                }),
                DirectNativeHydraulicGrossEdge::ExternalEgress {
                    donor_layer,
                    amount_m,
                    sink,
                } => transfers.push(NativeGroundLiquidTransfer::ExternalEgress {
                    donor_layer,
                    donor_lineage: format!("soil-layer:{donor_layer}"),
                    receiver_lineage: format!("native-hydraulic-{sink:?}"),
                    mass: AreaMass::try_new(amount_m * 1000.0).map_err(|_| {
                        DirectRuntimeError::DirectDomainViolation {
                            field: "native_transport.egress_mass",
                        }
                    })?,
                }),
            }
        }
        Ok(transfers)
    }

    /// Native-owned hourly ingress for the admitted snow-free route.  This is
    /// intentionally before every legacy liquid/floor writer, and executes on
    /// the cloned day candidate, so an hour-23 failure cannot advance either
    /// the lane column or its interval cursor.
    #[allow(
        clippy::too_many_lines,
        reason = "The native candidate retains the authoritative 24-hour transaction chronology in one fail-closed scope."
    )]
    fn run_native_day_spans_hydrology_candidate(
        day_frame: &mut DirectDayFrame,
        counters: &mut DirectExecutionCounters,
    ) -> Result<(), DirectRuntimeError> {
        Self::run_native_hour_prefix_hydrology_candidate(day_frame, counters, None, None)
            .map(|_| ())
    }

    #[allow(
        clippy::too_many_lines,
        reason = "This is the existing one-pass Direct native hourly transaction with a bounded prefix endpoint."
    )]
    fn run_native_hour_prefix_hydrology_candidate(
        day_frame: &mut DirectDayFrame,
        counters: &mut DirectExecutionCounters,
        may: Option<&MayInputs<'_>>,
        generic_cold: Option<&DirectGenericColdDayInput>,
    ) -> Result<NativePrefix, DirectRuntimeError> {
        use crate::direct_runtime::runoff::native_wb14_receiver::{
            Binding, NativeWb14HourlyReceipt, NativeWb14Receiver,
        };
        use openwepp_unit_boundary::{AreaEnergy, AreaMass};

        let packet = day_frame.native_ground_day_input.as_ref().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "qualified native hourly day packet",
            },
        )?;
        let owner = day_frame.native_ground_owner.as_mut().ok_or(
            DirectRuntimeError::MissingDirectUpstream {
                upstream: "qualified native-ground initial column",
            },
        )?;
        if let Some(generic) = generic_cold {
            if generic.cover.next_clock().ordinal == 0 {
                owner
                    .consumer
                    .install_generic_cold_cover(generic.cover.clone())
                    .map_err(DirectRuntimeError::NativeGroundAdmission)?;
            }
        }
        let native_initial_state = owner.consumer.state().clone();
        packet.validate_for_binding(&owner.binding, day_frame.day_index)?;
        if let Some(prior_inventory) = &day_frame.native_daily_inventory {
            let prior_audit = prior_inventory.receipts.first().ok_or(
                DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.prior_receipts",
                },
            )?;
            if !crate::direct_runtime::native_qualified_hydraulic_inputs_match(
                &prior_audit.hydraulic_audit.percolation,
                &prior_audit.hydraulic_audit.subsurface,
                &day_frame.percolation_inputs,
                &day_frame.subsurface_compute_inputs,
            ) {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.qualified_hydraulic_references",
                });
            }
        } else if let Some(restart) = &owner.restart {
            if !crate::direct_runtime::native_qualified_hydraulic_inputs_match(
                &restart.percolation,
                &restart.subsurface,
                &day_frame.percolation_inputs,
                &day_frame.subsurface_compute_inputs,
            ) {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.qualified_hydraulic_references",
                });
            }
        }
        // This is intentionally only admission/projection custody. The next
        // adapter increment consumes these same Direct hydraulic operands and
        // post-thermal phase values to build the immutable gross plan.
        Self::validate_native_hydraulic_source(
            &owner.consumer,
            &day_frame.percolation_inputs,
            &day_frame.subsurface_compute_inputs,
        )?;
        if day_frame.percolation_inputs.water_balance_cadence
            != crate::direct_runtime::subsurface::DirectWaterBalanceCadence::Hourly
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_percolation.cadence",
            });
        }
        let witness = &packet.wb14;
        let mut wb14 = NativeWb14Receiver::new(
            witness.effective_conductivity,
            witness.matric_potential,
            witness.storage_capacity,
            witness.depression_storage_capacity,
            crate::direct_runtime::runoff::native_wb14_receiver::NativeWb14DayOrigin::new(
                packet.identity.start,
                packet.identity.end,
            )?,
        )?;
        let mut total_rain_m = 0.0;
        let mut total_infiltration_m = 0.0;
        let mut total_runoff_m = 0.0;
        let hour_count = match may {
            Some(inputs) if inputs.daylight.is_some() => 16,
            Some(inputs) if inputs.third.is_some() => 13,
            Some(inputs) if inputs.through_noon => 12,
            Some(_) => 6,
            None => 24,
        };
        let mut sixth_owner = None;
        let mut dark_clocks = Vec::new();
        let mut sunrise_clocks = None;
        let mut daylight_clocks = Vec::new();
        let mut noon_owner = None;
        let mut sunrise_owner = None;
        let mut arrival = None;
        let mut occupied = None;
        let mut sealed_native_hours = Vec::with_capacity(hour_count);
        let mut native_hourly_receipts = Vec::with_capacity(hour_count);
        let mut generic_clock_records =
            Vec::with_capacity(generic_cold.map_or(0, |input| input.clocks.len()));
        let mut native_tail = crate::direct_runtime::subsurface::NativeDrainageLateralRun::new(
            day_frame.subsurface_compute_inputs.layers.len(),
        )?;
        let source_depths_m: Vec<f64> = day_frame
            .percolation_inputs
            .layers
            .iter()
            .map(|layer| layer.depth_m)
            .collect();
        let source_porosities: Vec<f64> = day_frame
            .percolation_inputs
            .layers
            .iter()
            .map(|layer| layer.porosity)
            .collect();
        let source_residuals_m: Vec<f64> = day_frame
            .percolation_inputs
            .layers
            .iter()
            .map(|layer| layer.residual_theta * layer.depth_m)
            .collect();
        let source_field_capacities_m: Vec<f64> = day_frame
            .percolation_inputs
            .layers
            .iter()
            .map(|layer| layer.field_capacity_m)
            .collect();
        for hour in 0..hour_count {
            let request = &packet.requests[hour];
            if request.forcing.ground_snow_kg_m2 > 0.0 || request.forcing.terminal_packet {
                return Err(DirectRuntimeError::DirectKernelGuardFailure {
                    phase: "native_ground_admission",
                    detail: "native Direct hourly route admits snow-free non-terminal liquid packets only".to_string(),
                });
            }
            let rain = &packet.rain_receipts[hour];
            let thermal_prestate = owner.consumer.state().clone();
            let source = crate::native_ground::NativeGroundDirectSourceIdentity {
                source_id: packet.identity.source_id.clone(),
                tile_id: packet.identity.tile_id.clone(),
                day_index: packet.identity.day_index,
            };
            let pending = if let Some(generic) = generic_cold {
                let first =
                    hour.checked_mul(2)
                        .ok_or(DirectRuntimeError::DirectDomainViolation {
                            field: "supplied_native_v2.generic_cold",
                        })?;
                let clocks = [
                    generic.clocks[first].clone(),
                    generic.clocks[first + 1].clone(),
                ];
                let (pending, records) = owner
                    .consumer
                    .propose_generic_cold_hour(
                        request,
                        rain,
                        source,
                        clocks,
                        crate::NativeGroundRadiationInput {
                            latitude_deg: generic.publication.latitude_deg,
                            longitude_deg: generic.publication.longitude_deg,
                            utc_year: generic.publication.utc_year,
                            utc_day_of_year: generic.publication.utc_day_of_year,
                            utc_hour: generic.publication.utc_hours[first],
                        },
                    )
                    .map_err(DirectRuntimeError::NativeGroundAdmission)?;
                generic_clock_records.extend(records);
                pending
            } else if let Some(inputs) = may.filter(|_| hour >= 6) {
                if hour >= 12 {
                    let deposit = if hour == 12 {
                        noon_owner = Some((*owner.consumer).clone());
                        inputs.third
                    } else {
                        if hour == 13 {
                            sunrise_owner = Some((*owner.consumer).clone());
                        }
                        inputs
                            .daylight
                            .as_ref()
                            .and_then(|d| d.get(hour - 13))
                            .copied()
                    }
                    .ok_or(DirectRuntimeError::DirectDomainViolation {
                        field: "may_daylight.receipt",
                    })?;
                    let (pending, pair) = owner
                        .consumer
                        .propose_may_daylight_hour(request, rain, source, deposit)
                        .map_err(DirectRuntimeError::NativeGroundAdmission)?;
                    if hour == 12 {
                        sunrise_clocks = Some(pair);
                    } else {
                        daylight_clocks.push(pair);
                    }
                    pending
                } else {
                    let (pending, pair) = owner
                        .consumer
                        .propose_may_dark_hour(request, rain, source)
                        .map_err(DirectRuntimeError::NativeGroundAdmission)?;
                    dark_clocks.push(pair);
                    pending
                }
            } else if let Some((prior, second)) = arrival.take() {
                let prior: DirectMayArrival = prior;
                let night = prior.advance_night()?;
                let mut snow = night.snow.clone();
                let mut cover = night.cover.clone();
                let (pending, report) = night
                    .owner
                    .clone()
                    .consume_may_six_direct_hourly(
                        (&mut cover, &mut snow),
                        (request, prior.state()),
                        second,
                        &night.report,
                        rain,
                        source,
                    )
                    .map_err(DirectRuntimeError::NativeGroundAdmission)?;
                occupied = Some((prior, night, cover, snow, report));
                pending
            } else {
                owner
                    .consumer
                    .propose_direct_hourly(request, rain, source)
                    .map_err(DirectRuntimeError::NativeGroundAdmission)?
            };
            // This non-cloneable carrier is minted before any hydraulic
            // planning and remains attached through seal and caloric bind.
            // It captures the explicit day support/ordinal rather than
            // inferring the physical source hour from a timestamp.
            let planner = pending
                .into_hydraulic_planner(
                    packet.identity.start.as_seconds(),
                    packet.identity.end.as_seconds(),
                    u8::try_from(hour).map_err(|_| DirectRuntimeError::DirectDomainViolation {
                        field: "native_ground_day_input.hour_ordinal",
                    })?,
                    day_frame.lane_index,
                )
                .map_err(DirectRuntimeError::NativeGroundAdmission)?;
            let hydraulic = NativeDirectHydraulicHour {
                planner,
                percolation: day_frame.percolation_inputs.clone(),
                subsurface: day_frame.subsurface_compute_inputs.clone(),
                root_demand: packet.root_demand.clone(),
                depths_m: source_depths_m.clone(),
                porosities: source_porosities.clone(),
                residuals_m: source_residuals_m.clone(),
                field_capacities_m: source_field_capacities_m.clone(),
                wb14: witness.clone(),
            };
            let receipt = NativeWb14HourlyReceipt {
                id: request.interval.interval_id,
                provider: packet.provider_id.clone(),
                tile: witness.tile_id.clone(),
                area: packet.area_id.clone(),
                day: day_frame.day_index,
                hour,
                start: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(request.start_time_s)
                    .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                        field: "native_ground_day_input.start",
                    })?,
                end: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(
                    request.start_time_s + request.duration_s,
                )
                .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                    field: "native_ground_day_input.end",
                })?,
                source_lineage: rain.receiver_lineage.clone(),
                receiver_lineage: witness.receiver_lineage.clone(),
                mass: AreaMass::try_new(
                    hydraulic
                        .planner
                        .thermal_report()
                        .receipt
                        .ledger
                        .drain_mass_out,
                )
                .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                    field: "native_ground.floor_drain_mass",
                })?,
                energy: AreaEnergy::try_new(
                    hydraulic
                        .planner
                        .thermal_report()
                        .receipt
                        .ledger
                        .drain_energy_out,
                )
                .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                    field: "native_ground.floor_drain_energy",
                })?,
            };
            // The native receiver pools all same-support arrivals before its
            // single chronological WB14 segment.  Local precipitation remains
            // solely in `rain`; upstream components are separate hydraulic
            // receipts carrying their sealed donor enthalpy.
            let inter_ofe_runon_mass = packet.inter_ofe_liquid_receipts[hour]
                .iter()
                .map(|incoming| incoming.mass.as_kg_m2())
                .sum::<f64>();
            let inter_ofe_runon_energy = packet.inter_ofe_liquid_receipts[hour]
                .iter()
                .map(|incoming| incoming.enthalpy.as_j_m2())
                .sum::<f64>();
            let inter_ofe_receipts = packet.inter_ofe_liquid_receipts[hour].iter().map(|incoming| NativeWb14ReadbackInterOfeReceipt { source_lineage: &incoming.receiver_lineage, mass: incoming.mass, energy: incoming.enthalpy }).collect::<Vec<_>>();
            let wb14_receipts = native_wb14_ordered_receipts(&receipt, &inter_ofe_receipts, "native_ground_day_input.inter_ofe_liquid_receipt", "native_ground_day_input.inter_ofe_liquid_receipt")?;
            let (next_wb14, wb14_hour) = wb14.propose_hour(
                Binding {
                    provider: packet.provider_id.clone(),
                    tile: witness.tile_id.clone(),
                    area: packet.area_id.clone(),
                    day: day_frame.day_index,
                    receiver_lineage: witness.receiver_lineage.clone(),
                },
                hour,
                wb14_receipts,
            )?;
            let native_ingress_m = openwepp_unit_boundary::WaterDepthMeters::try_new(
                wb14_hour.infiltration.as_meters() + wb14_hour.retention.as_meters(),
            )
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "native_percolation.ingress",
            })?;
            let wb14_ingress_energy = AreaEnergy::try_new(
                wb14_hour.infiltration_energy.as_j_m2() + wb14_hour.retention_energy.as_j_m2(),
            )
            .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                field: "native_transport.wb14_ingress_energy",
            })?;
            let actual = hydraulic.advance_and_seal(
                native_ingress_m,
                wb14_ingress_energy,
                &mut native_tail,
            )?;
            let hydraulic_audit = actual.audit.clone();
            let gross_edges = actual.sealed.recorder.edges.clone();
            let demand_scratch_m = actual.demand_scratch_m.clone().into_boxed_slice();
            let pre_swu_scratch_m = actual.pre_swu_scratch_m.clone().map(Vec::into_boxed_slice);
            let tile_drainage_after_m = native_tail.tile_drainage_m();
            let wb14_ingress_mass = native_ingress_m.as_meters() * 1000.0;
            let recorder_ingress_mass = actual.recorder_ingress_mass;
            let (next_owner, completed) = actual.carrier.finish()?;
            sealed_native_hours.push(actual.sealed);
            *owner.consumer = next_owner;
            native_hourly_receipts.push(crate::direct_runtime::DirectNativeHourlyReceipt {
                request: request.clone(),
                thermal_prestate,
                gross_edges,
                completed,
                hydraulic_audit,
                wb14_ingress_mass: AreaMass::try_new(wb14_ingress_mass).map_err(|_| {
                    DirectRuntimeError::DirectDomainViolation {
                        field: "native_transport.wb14_ingress_mass",
                    }
                })?,
                wb14_ingress_energy,
                inter_ofe_runon_mass: AreaMass::try_new(inter_ofe_runon_mass).map_err(|_| {
                    DirectRuntimeError::DirectDomainViolation {
                        field: "native_transport.inter_ofe_runon_mass",
                    }
                })?,
                inter_ofe_runon_energy: AreaEnergy::try_new(inter_ofe_runon_energy).map_err(|_| {
                    DirectRuntimeError::DirectDomainViolation {
                        field: "native_transport.inter_ofe_runon_energy",
                    }
                })?,
                wb14_infiltration_mass: AreaMass::try_new(
                    wb14_hour.infiltration.as_meters() * 1000.0,
                )
                .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                    field: "native_transport.wb14_infiltration_mass",
                })?,
                wb14_infiltration_energy: wb14_hour.infiltration_energy,
                wb14_retention_mass: AreaMass::try_new(wb14_hour.retention.as_meters() * 1000.0)
                    .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                        field: "native_transport.wb14_retention_mass",
                    })?,
                wb14_retention_energy: wb14_hour.retention_energy,
                recorder_ingress_mass,
                wb14_runoff_depth_m: wb14_hour.runoff,
                wb14_runoff_mass: AreaMass::try_new(wb14_hour.runoff.as_meters() * 1000.0)
                    .map_err(|_| DirectRuntimeError::DirectDomainViolation {
                        field: "native_transport.wb14_runoff_mass",
                    })?,
                wb14_runoff_energy: wb14_hour.runoff_energy,
                demand_scratch_m: Some(demand_scratch_m),
                pre_swu_scratch_m,
                tile_drainage_after_m,
            });
            wb14 = next_wb14;
            let rain_m = rain.mass.as_kg_m2() / 1000.0;
            total_rain_m += rain_m;
            total_infiltration_m += wb14_hour.infiltration.as_meters();
            total_runoff_m += wb14_hour.runoff.as_meters();
            day_frame
                .wb14_hourly_infiltration_m
                .get_or_insert(Box::new([0.0; 24]))[hour] = wb14_hour.infiltration.as_meters();
            day_frame.wb14_hourly_excess_m[hour] = wb14_hour.runoff.as_meters();
            day_frame.wb14_hourly_rainfall_m[hour] = rain_m;
            if let Some(inputs) = may {
                if hour == 4 {
                    let prior = Self::install_may_arrival(
                        &mut owner.consumer,
                        native_initial_state.clone(),
                        &native_hourly_receipts,
                        packet.requests[5].clone(),
                        inputs.first,
                    )?;
                    let Some(second) = inputs.second else {
                        counters.mutations += 5;
                        counters.computes += 5;
                        return Ok(NativePrefix::Arrival(Box::new(prior)));
                    };
                    arrival = Some((prior, second));
                } else if hour == 5 {
                    sixth_owner = Some((*owner.consumer).clone());
                }
            }
        }
        if may.is_some() {
            let endpoint = sixth_owner.ok_or(DirectRuntimeError::MissingDirectUpstream {
                upstream: "May sixth owner",
            })?;
            let mut post_six_hours = native_hourly_receipts.split_off(6);
            let (arrival, night, cover, snow, report) =
                occupied.ok_or(DirectRuntimeError::MissingDirectUpstream {
                    upstream: "May sixth thermal hour",
                })?;
            let hour =
                native_hourly_receipts
                    .pop()
                    .ok_or(DirectRuntimeError::MissingDirectUpstream {
                        upstream: "May sixth hydraulic hour",
                    })?;
            validate_may_transport(&hour, 5, arrival.state(), endpoint.state())?;
            counters.mutations += hour_count as u64;
            counters.computes += hour_count as u64;
            let result = DirectMaySix {
                arrival,
                night,
                cover,
                snow,
                report,
                owner: endpoint,
                hour: Box::new(hour),
            };
            result.validate_balance()?;
            if hour_count >= 12 {
                let sunrise_record = if hour_count >= 13 {
                    if post_six_hours.len() <= 6 {
                        return Err(DirectRuntimeError::MissingDirectUpstream {
                            upstream: "May sunrise hydraulic hour",
                        });
                    }
                    Some(post_six_hours.remove(6))
                } else {
                    None
                };
                let daylight_records = if hour_count == 16 {
                    if post_six_hours.len() != 9 {
                        return Err(DirectRuntimeError::MissingDirectUpstream {
                            upstream: "May daylight hydraulic hours",
                        });
                    }
                    post_six_hours.split_off(6)
                } else {
                    Vec::new()
                };
                let noon = DirectMayNoon::complete(
                    result,
                    dark_clocks,
                    post_six_hours,
                    match hour_count {
                        13..=16 => noon_owner.ok_or(DirectRuntimeError::MissingDirectUpstream {
                            upstream: "May noon consumer",
                        })?,
                        _ => (*owner.consumer).clone(),
                    },
                )?;
                if hour_count >= 13 {
                    let record =
                        sunrise_record.ok_or(DirectRuntimeError::MissingDirectUpstream {
                            upstream: "May sunrise hydraulic hour",
                        })?;
                    let clocks =
                        sunrise_clocks.ok_or(DirectRuntimeError::MissingDirectUpstream {
                            upstream: "May sunrise thermal hour",
                        })?;
                    let third = may.and_then(|inputs| inputs.third).ok_or(
                        DirectRuntimeError::DirectDomainViolation {
                            field: "may_sunrise.receipt",
                        },
                    )?;
                    let sunrise = DirectMaySunrise::complete(
                        noon,
                        clocks,
                        record,
                        third,
                        if hour_count == 13 {
                            (*owner.consumer).clone()
                        } else {
                            sunrise_owner.ok_or(DirectRuntimeError::MissingDirectUpstream {
                                upstream: "May sunrise consumer",
                            })?
                        },
                    )?;
                    if hour_count == 13 {
                        return Ok(NativePrefix::Sunrise(Box::new(sunrise)));
                    }
                    let deposits = may.and_then(|inputs| inputs.daylight).ok_or(
                        DirectRuntimeError::DirectDomainViolation {
                            field: "may_daylight.receipts",
                        },
                    )?;
                    let daylight = DirectMayDaylight::complete(
                        sunrise,
                        daylight_clocks,
                        daylight_records,
                        deposits,
                        (*owner.consumer).clone(),
                    )?;
                    return Ok(NativePrefix::Daylight(Box::new(daylight)));
                }
                return Ok(NativePrefix::Noon(Box::new(noon)));
            }
            return Ok(NativePrefix::Six(Box::new(result)));
        }
        let mut native_drainage_m = 0.0;
        let mut native_lateral_m = 0.0;
        let mut native_top_saturation_m = 0.0;
        let mut native_root_uptake_m = 0.0;
        for sealed in &sealed_native_hours {
            for edge in &sealed.recorder.edges {
                if let crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalEgress {
                    amount_m,
                    sink,
                    ..
                } = edge
                {
                    match sink {
                        crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::BottomPercolation
                        | crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::TileDrain => {
                            native_drainage_m += amount_m;
                        }
                        crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::Lateral => {
                            native_lateral_m += amount_m;
                        }
                        crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::TopSaturation => {
                            native_top_saturation_m += amount_m;
                        }
                        crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::Plant => {
                            native_root_uptake_m += amount_m;
                        }
                    }
                }
            }
        }
        // The native floor drain is the only ingress admitted to WB14.  The
        // normal daily owners remain bypassed until the native post-M/H
        // publication adapter is selected in this same transaction.
        day_frame.publication.infiltration_m = total_infiltration_m;
        day_frame.publication.runoff_m = total_runoff_m + native_top_saturation_m;
        day_frame.publication.drainage_m = native_drainage_m;
        day_frame.publication.lateral_flow_m = native_lateral_m;
        day_frame.publication.evapotranspiration_m = native_root_uptake_m;
        day_frame.forcing.precipitation_m = total_rain_m;
        let native_hourly_receipts = native_hourly_receipts.into_boxed_slice();
        if generic_cold.is_some() && generic_clock_records.len() != 48 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.generic_clock_records",
            });
        }
        let material_event = owner.native_material_event.as_deref().cloned();
        let inventory_initial = material_event.as_ref().map_or_else(
            || native_initial_state.clone(),
            |event| event.report.prestate.clone(),
        );
        let native_daily_inventory =
            crate::direct_runtime::DirectNativeDailyInventory::from_receipts(
                inventory_initial,
                owner.consumer.state().clone(),
                native_hourly_receipts.clone(),
                owner.consumer.soil_parameters(),
                &generic_clock_records,
                generic_cold.is_some(),
                material_event,
            )?;
        day_frame.native_daily_inventory = Some(Box::new(native_daily_inventory));
        owner.native_material_event = None;
        counters.mutations += 24;
        counters.computes += 24;
        if generic_cold.is_some() {
            Ok(NativePrefix::Generic(
                generic_clock_records.into_boxed_slice(),
            ))
        } else {
            Ok(NativePrefix::Day)
        }
    }

    fn native_ingress_recorder_closure(
        wb14_ingress_mass: f64,
        recorder_ingress_mass: f64,
        uncancelled_scale: f64,
    ) -> Result<(), DirectRuntimeError> {
        if (recorder_ingress_mass - wb14_ingress_mass).abs() > 1.0e-9 + 1.0e-8 * uncancelled_scale {
            return Err(DirectRuntimeError::NativeGroundAdmission(
                crate::NativeGroundError::Conservation("native WB14 ingress recorder closure"),
            ));
        }
        Ok(())
    }

    /// The erosion span + the water-ledger span (the day pipeline tail after
    /// the D15A routing split point).
    fn run_day_spans_erosion_and_ledger(
        day_frame: &mut DirectDayFrame,
        counters: &mut DirectExecutionCounters,
    ) -> Result<(), DirectRuntimeError> {
        record_direct_span_report!(counters, day_frame.run_r7d6_erosion_span());
        record_direct_span_report!(counters, day_frame.run_r3b_water_ledger_span());

        Ok(())
    }
}

#[cfg(test)]
mod cqr_executor_tests {
    use super::*;
    use crate::{
        NativeGroundBoundary, NativeGroundCapacityState, NativeGroundConsumer, NativeGroundError,
        NativeGroundForcing, NativeGroundHourlyRainReceipt, NativeGroundInterval,
        NativeGroundLitter, NativeGroundMassTemperatureSeed, NativeGroundParameters,
        NativeGroundRunRequest, NativeGroundSoilLayer, NativeGroundState,
        project_native_ground_mass_temperature_seed,
    };
    use openwepp_unit_boundary::{AreaEnergy, AreaMass, TemperatureKelvin};
    use sha2::Digest;

    #[test]
    fn v4_external_egress_matcher_rejects_equal_mass_wrong_source_identity() {
        let mass = AreaMass::try_new(2.0).expect("positive mass");
        let enthalpy = AreaEnergy::try_new(6.0).expect("finite enthalpy");
        let receipt = crate::native_ground::hourly_transport::HourlySoilTransportEdgeReceipt {
            transfer: crate::NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer: 1,
                donor_lineage: "soil-layer:1".to_owned(),
                receiver_lineage: "native-hydraulic-TopSaturation".to_owned(),
                mass,
            },
            mass,
            enthalpy,
            donor_debit_mass: Some(mass),
            receiver_credit_mass: None,
            donor_debit_enthalpy: Some(enthalpy),
            receiver_credit_enthalpy: None,
        };
        let snapshot = crate::direct_runtime::DirectNativeTransportEdgeSnapshot { edge: &receipt };
        assert!(v4_external_egress_edge_matches(&snapshot, 1, "TopSaturation", 2.0));
        for transfer in [
            crate::NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer: 0,
                donor_lineage: "soil-layer:0".to_owned(),
                receiver_lineage: "native-hydraulic-TopSaturation".to_owned(),
                mass,
            },
            crate::NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer: 1,
                donor_lineage: "foreign-layer".to_owned(),
                receiver_lineage: "native-hydraulic-TopSaturation".to_owned(),
                mass,
            },
            crate::NativeGroundLiquidTransfer::ExternalEgress {
                donor_layer: 1,
                donor_lineage: "soil-layer:1".to_owned(),
                receiver_lineage: "native-hydraulic-Lateral".to_owned(),
                mass,
            },
        ] {
            let mut wrong = receipt.clone();
            wrong.transfer = transfer;
            let snapshot = crate::direct_runtime::DirectNativeTransportEdgeSnapshot { edge: &wrong };
            assert!(!v4_external_egress_edge_matches(&snapshot, 1, "TopSaturation", 2.0));
        }
    }

    fn native_parameters() -> NativeGroundParameters {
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

    fn native_two_layer_parameters() -> NativeGroundParameters {
        NativeGroundParameters {
            litter_depth_m: 0.02,
            litter_dry_density_kg_m3: 100.0,
            litter_specific_heat_j_kg_k: 1500.0,
            soil_depth_m: vec![0.1, 0.1],
            soil_porosity: vec![0.45, 0.45],
            soil_solid_heat_capacity_j_m3_k: vec![2.0e6, 2.0e6],
            soil_suction_m: vec![0.2, 0.2],
            soil_b: vec![4.0, 4.0],
            soil_solid_k_w_m_k: vec![2.5, 2.5],
            soil_dry_k_w_m_k: vec![0.2, 0.2],
        }
    }

    fn native_state() -> NativeGroundState {
        NativeGroundState {
            litter: NativeGroundLitter {
                total_water: AreaMass::try_new(0.0).expect("mass"),
                capacity_state: NativeGroundCapacityState::Free,
                liquid: AreaMass::try_new(0.0).expect("mass"),
                ice: AreaMass::try_new(0.0).expect("mass"),
                enthalpy: AreaEnergy::try_new(0.0).expect("energy"),
                temperature: TemperatureKelvin::try_new(273.15).expect("temperature"),
            },
            soil: vec![NativeGroundSoilLayer {
                total_water: AreaMass::try_new(0.0).expect("mass"),
                enthalpy: AreaEnergy::try_new(0.0).expect("energy"),
                temperature: TemperatureKelvin::try_new(273.15).expect("temperature"),
            }],
        }
    }

    fn test_insert_consumed_interval(day: &mut DirectDayFrame, interval_id: u64) {
        let owner = day.native_ground_owner.as_mut().expect("native owner");
        let parameters = owner.consumer.soil_parameters().clone();
        let mut checkpoint: serde_json::Value = serde_json::from_slice(
            &owner
                .consumer
                .serialize_checkpoint()
                .expect("serialized consumer"),
        )
        .expect("consumer checkpoint JSON");
        checkpoint["consumed_interval_ids"]
            .as_array_mut()
            .expect("history")
            .push(serde_json::json!(interval_id));
        *owner.consumer = NativeGroundConsumer::restore_checkpoint(
            parameters,
            &serde_json::to_vec(&checkpoint).expect("consumer checkpoint bytes"),
        )
        .expect("same final state/cursor with auxiliary lineage");
    }

    fn native_hour(hour: u64) -> (NativeGroundRunRequest, NativeGroundHourlyRainReceipt) {
        let provider_id = "qualified-provider".to_string();
        let area_id = "qualified-area".to_string();
        let request = NativeGroundRunRequest {
            interval: NativeGroundInterval {
                interval_id: hour + 1,
                provider_id: provider_id.clone(),
                area_id: area_id.clone(),
            },
            start_time_s: f64::from(u32::try_from(hour).expect("test hour")) * 3600.0,
            duration_s: 3600.0,
            forcing: NativeGroundForcing {
                boundary_temperature: TemperatureKelvin::try_new(273.15).expect("temperature"),
                specific_humidity_kg_kg: 0.001,
                sw_direct_vis_w_m2: 0.0,
                sw_diffuse_vis_w_m2: 0.0,
                sw_direct_nir_w_m2: 0.0,
                sw_diffuse_nir_w_m2: 0.0,
                lw_down_w_m2: 300.0,
                rain_kg_m2_s: 0.0,
                ground_snow_kg_m2: 0.0,
                terminal_packet: false,
            },
            boundary: NativeGroundBoundary {
                provider_id,
                area_id,
                pai: 0.0,
                canopy_provider_id: None,
                pressure_pa: 101_325.0,
                wind_m_s: 1.0,
                reference_height_m: 2.0,
                displacement_m: 0.0,
                momentum_roughness_m: 0.01,
                ground_roughness_m: 0.01,
                vis_albedo: 0.2,
                nir_albedo: 0.2,
                emissivity: 0.95,
                neutral: true,
            },
            trace: false,
        };
        let rain = NativeGroundHourlyRainReceipt {
            mass: AreaMass::try_new(0.0).expect("mass"),
            enthalpy: AreaEnergy::try_new(0.0).expect("energy"),
            temperature: TemperatureKelvin::try_new(273.15).expect("temperature"),
            receiver_lineage: "qualified-rain-receipt".to_string(),
        };
        (request, rain)
    }

    fn qualified_native_packet() -> DirectNativeGroundHourlyDayInput {
        let hours = std::array::from_fn(|hour| native_hour(hour as u64));
        DirectNativeGroundHourlyDayInput {
            identity: crate::direct_runtime::DirectNativeGroundDayIdentity {
                source_id: "qualified-native-source".to_string(),
                provider_id: "qualified-provider".to_string(),
                tile_id: "qualified-tile".to_string(),
                area_id: "qualified-area".to_string(),
                calendar_date: "2026-01-01".to_string(),
                day_index: 0,
                start: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(0.0).expect("start"),
                end: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(86_400.0).expect("end"),
            },
            source_id: "qualified-native-source".to_string(),
            provider_id: "qualified-provider".to_string(),
            area_id: "qualified-area".to_string(),
            requests: hours.clone().map(|(request, _)| request),
            rain_receipts: hours.map(|(_, rain)| rain),
            inter_ofe_liquid_receipts: std::array::from_fn(|_| Vec::new()),
            v4_transfer_capability: None,
            wb14: DirectNativeGroundWb14Witness {
                identity: crate::direct_runtime::DirectNativeGroundDayIdentity {
                    source_id: "qualified-native-source".to_string(),
                    provider_id: "qualified-provider".to_string(),
                    tile_id: "qualified-tile".to_string(),
                    area_id: "qualified-area".to_string(),
                    calendar_date: "2026-01-01".to_string(),
                    day_index: 0,
                    start: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(0.0).expect("start"),
                    end: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(86_400.0)
                        .expect("end"),
                },
                tile_id: "qualified-tile".to_string(),
                receiver_lineage: "qualified-wb14".to_string(),
                effective_conductivity: LinearRateMetersPerSecond::try_new(1.0e-6)
                    .expect("conductivity"),
                matric_potential: WaterDepthMeters::try_new(0.1).expect("psi"),
                storage_capacity: WaterDepthMeters::try_new(0.1).expect("storage"),
                depression_storage_capacity: WaterDepthMeters::try_new(0.0).expect("depression"),
            },
            root_demand: DirectNativeGroundRootDemandWitness {
                identity: crate::direct_runtime::DirectNativeGroundDayIdentity {
                    source_id: "qualified-native-source".to_string(),
                    provider_id: "qualified-provider".to_string(),
                    tile_id: "qualified-tile".to_string(),
                    area_id: "qualified-area".to_string(),
                    calendar_date: "2026-01-01".to_string(),
                    day_index: 0,
                    start: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(0.0).expect("start"),
                    end: openwepp_unit_boundary::ElapsedTimeSeconds::try_new(86_400.0)
                        .expect("end"),
                },
                source_lineage: "qualified-root-demand".to_string(),
                root_depth_m: WaterDepthMeters::try_new(0.1).expect("root depth"),
                lai: FiniteDimensionless::try_new(1.0).expect("LAI"),
                management_pltol: None,
                demand: DirectNativeGroundDemandWitness::Pmet {
                    eto_mm_day: SignedDailyDepthMillimeters::try_new(4.0).expect("ETo"),
                    kcb_adjusted: FiniteDimensionless::try_new(0.8).expect("Kcb"),
                    rawp: FiniteDimensionless::try_new(0.5).expect("rawp"),
                },
            },
            v3_weather_binding: None,
        }
    }

    fn v2_provenance() -> crate::supplied_native_contract::Provenance {
        crate::supplied_native_contract::Provenance {
            producer_id: "qualified-producer".to_string(),
            source_uri: "fixture://qualified".to_string(),
            method: "fixture".to_string(),
            assumptions: vec!["qualified".to_string()],
        }
    }

    fn v2_binding() -> crate::supplied_native_contract::Binding {
        crate::supplied_native_contract::Binding {
            run_id: 91,
            source_id: "qualified-native-source".to_string(),
            provider_id: "qualified-provider".to_string(),
            tile_id: "qualified-tile".to_string(),
            area_id: "qualified-area".to_string(),
            area_m2: 1.0,
            calendar: "proleptic_gregorian_utc".to_string(),
            epoch_utc: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "This test fixture derives exact nonnegative integral clock seconds from the qualified hourly packet."
    )]
    fn v2_qualified_envelope(
        packet: &DirectNativeGroundHourlyDayInput,
    ) -> crate::supplied_native_contract::SuppliedNativeDayEnvelope {
        use crate::supplied_native_contract::{
            SuppliedNativeEnvelopeBoundary as Boundary, SuppliedNativeEnvelopeForcing as Forcing,
            SuppliedNativeEnvelopeRainReceipt as Rain, SuppliedNativeEnvelopeRequest as Request,
        };

        let binding = v2_binding();
        let identity = crate::supplied_native_contract::SuppliedNativeEnvelopeDayIdentity {
            source_id: binding.source_id.clone(),
            provider_id: binding.provider_id.clone(),
            tile_id: binding.tile_id.clone(),
            area_id: binding.area_id.clone(),
            day_ordinal: 0,
            utc_date: "2026-01-01".to_string(),
            start_epoch_s: 0,
            end_epoch_s: 86_400,
            day_interval_id: 1,
        };
        let requests = packet
            .requests
            .iter()
            .map(|request| Request {
                interval_id: request.interval.interval_id,
                provider_id: request.interval.provider_id.clone(),
                area_id: request.interval.area_id.clone(),
                start_epoch_s: request.start_time_s as u64,
                duration_s: request.duration_s as u64,
                trace: request.trace,
                forcing: Forcing {
                    boundary_temperature_k: request.forcing.boundary_temperature.as_kelvin(),
                    specific_humidity_kg_kg: request.forcing.specific_humidity_kg_kg,
                    sw_direct_vis_w_m2: request.forcing.sw_direct_vis_w_m2,
                    sw_diffuse_vis_w_m2: request.forcing.sw_diffuse_vis_w_m2,
                    sw_direct_nir_w_m2: request.forcing.sw_direct_nir_w_m2,
                    sw_diffuse_nir_w_m2: request.forcing.sw_diffuse_nir_w_m2,
                    lw_down_w_m2: request.forcing.lw_down_w_m2,
                    rain_kg_m2_s: request.forcing.rain_kg_m2_s,
                    ground_snow_kg_m2: request.forcing.ground_snow_kg_m2,
                    terminal_packet: request.forcing.terminal_packet,
                },
                boundary: Boundary {
                    provider_id: request.boundary.provider_id.clone(),
                    area_id: request.boundary.area_id.clone(),
                    pai_1: request.boundary.pai,
                    canopy_provider_id: request.boundary.canopy_provider_id.clone(),
                    pressure_pa: request.boundary.pressure_pa,
                    wind_m_s: request.boundary.wind_m_s,
                    reference_height_m: request.boundary.reference_height_m,
                    displacement_m: request.boundary.displacement_m,
                    momentum_roughness_m: request.boundary.momentum_roughness_m,
                    ground_roughness_m: request.boundary.ground_roughness_m,
                    vis_albedo_1: request.boundary.vis_albedo,
                    nir_albedo_1: request.boundary.nir_albedo,
                    emissivity_1: request.boundary.emissivity,
                    neutral: request.boundary.neutral,
                },
                provenance: v2_provenance(),
            })
            .collect();
        let rain_receipts = packet
            .rain_receipts
            .iter()
            .enumerate()
            .map(|(hour, receipt)| Rain {
                receipt_id: format!("qualified-rain-{hour}"),
                run_id: binding.run_id,
                source_id: binding.source_id.clone(),
                provider_id: binding.provider_id.clone(),
                tile_id: binding.tile_id.clone(),
                area_id: binding.area_id.clone(),
                utc_date: identity.utc_date.clone(),
                day_ordinal: 0,
                hour_ordinal: hour as u64,
                interval_id: packet.requests[hour].interval.interval_id,
                start_epoch_s: packet.requests[hour].start_time_s as u64,
                end_epoch_s: packet.requests[hour].start_time_s as u64 + 3600,
                phase: "liquid_v1".to_string(),
                caloric_profile: "liquid_v1".to_string(),
                rain_rate_kg_m2_s: 0.0,
                mass_kg_m2: receipt.mass.as_kg_m2(),
                enthalpy_j_m2: receipt.enthalpy.as_j_m2(),
                temperature_k: receipt.temperature.as_kelvin(),
                receiver_lineage: receipt.receiver_lineage.clone(),
                provenance: v2_provenance(),
            })
            .collect();
        crate::supplied_native_contract::SuppliedNativeDayEnvelope::try_new(
            binding,
            identity,
            v2_provenance(),
            requests,
            rain_receipts,
        )
        .expect("qualified common envelope")
    }

    fn v2_qualified_plant_free() -> crate::supplied_native_contract::QualifiedPlantFreeDay {
        use crate::supplied_native_contract::{
            PlantDemandWitness, PlantFreeDay, PlantLitter, PlantOperations, PlantState,
            PlantTissues,
        };
        crate::supplied_native_contract::QualifiedPlantFreeDay::try_new(PlantFreeDay {
            binding: v2_binding(),
            utc_date: "2026-01-01".to_string(),
            day_ordinal: 0,
            support_start_epoch_s: 0,
            support_end_epoch_s: 86_400,
            state: PlantState {
                pai_1: 0.0,
                lai_1: 0.0,
                root_depth_m: 0.0,
                root_biomass_kg_m2: 0.0,
                live_biomass_kg_m2: 0.0,
                standing_biomass_kg_m2: 0.0,
                flat_biomass_kg_m2: 0.0,
                pending_leaf_kg_m2: 0.0,
                pending_needle_kg_m2: 0.0,
                pending_fine_woody_kg_m2: 0.0,
                growth_state_projection_1: 0.0,
            },
            operations: PlantOperations {
                allocation_kg_m2: 0.0,
                gross_senescence_kg_m2: 0.0,
                decomposition_kg_m2: 0.0,
                harvest_kg_m2: 0.0,
                cut_kg_m2: 0.0,
                graze_kg_m2: 0.0,
                burn_kg_m2: 0.0,
                removal_kg_m2: 0.0,
                management_transition: false,
            },
            tissues: PlantTissues {
                incoming_leaf_kg_m2: 0.0,
                outgoing_leaf_kg_m2: 0.0,
                incoming_needle_kg_m2: 0.0,
                outgoing_needle_kg_m2: 0.0,
                incoming_fine_woody_kg_m2: 0.0,
                outgoing_fine_woody_kg_m2: 0.0,
                status: "complete_zero".to_string(),
            },
            demand_witness: PlantDemandWitness {
                root_depth_m: 0.0,
                lai_1: 0.0,
                ep_m: 0.0,
                transpiration_m: 0.0,
                withdrawal_m: 0.0,
                atmospheric_kind: "pt".to_string(),
                provenance: v2_provenance(),
            },
            carried_ws_1: 1.0,
            litter: PlantLitter {
                material_source_id: "qualified-litter-material".to_string(),
                geometry_source_id: "qualified-litter-geometry".to_string(),
                dry_capacity_source_id: "qualified-litter-capacity".to_string(),
                unchanged: true,
                provenance: v2_provenance(),
            },
            provenance: v2_provenance(),
        })
        .expect("qualified plant-free declaration")
    }

    fn v2_qualified_cold_run(
        envelope: &crate::supplied_native_contract::SuppliedNativeDayEnvelope,
        terminal_receipt: Option<&crate::supplied_native_contract::DrySnowReceipt>,
    ) -> crate::supplied_native_contract::DirectGenericColdRunInput {
        use crate::supplied_native_contract::{
            ColdSnowClock, ColdSnowCover, ColdSnowDayV1, ColdSnowMaterial, ColdSnowRawBasis,
            ColdSnowRawSupportV1, ColdSnowSite,
        };
        let support = ColdSnowRawSupportV1 {
            support_id: "qualified-cold-support".to_string(),
            material: ColdSnowMaterial {
                density_kg_m3: 100.0,
                grain_radius_um: 100.0,
            },
            site: ColdSnowSite {
                area_id: "qualified-area".to_string(),
                provider_id: "qualified-provider".to_string(),
                latitude_deg: 45.0,
                longitude_deg: 120.0,
                elevation_m: 0.0,
                timezone: "UTC".to_string(),
            },
            cover: ColdSnowCover {
                sigma_topo_m: 25.0,
                provenance: v2_provenance(),
            },
            raw_basis: ColdSnowRawBasis {
                basis_id: "OPENWEPP_COLD_RAW_BASIS_V1".to_string(),
                sha256: "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7"
                    .to_string(),
                length_bytes: 9_227_603,
            },
        };
        let clocks = (0..48_u64)
            .map(|clock| ColdSnowClock {
                clock_ordinal: clock,
                start_epoch_s: clock * 1800,
                end_epoch_s: (clock + 1) * 1800,
                thermal_interval_id: 10_000 + clock,
                cover_proposal_id: 20_000 + clock,
                right_endpoint_dry_snow: (clock == 47).then(|| terminal_receipt.cloned()).flatten(),
            })
            .collect();
        crate::supplied_native_contract::DirectGenericColdRunInput::try_new(
            &support,
            &[ColdSnowDayV1 {
                control: "ASSUMED_FOR_EXECUTION".to_string(),
                support_id: support.support_id.clone(),
                clocks,
            }],
            std::slice::from_ref(envelope),
        )
        .expect("complete admitted cold batch")
    }

    fn v2_terminal_one_ulp_receipt() -> crate::supplied_native_contract::DrySnowReceipt {
        let mut input: serde_json::Value = serde_json::from_slice(include_bytes!(
            "../../../../docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/native-b-full-may-control-r1/full-may-control-v2.json"
        ))
        .expect("frozen May source");
        let receipt = &mut input["days"][0]["cold_snow"]["clocks"][47]["right_endpoint_dry_snow"];
        assert_eq!(receipt["mass_kg_m2"].as_f64(), Some(0.000_48));
        receipt["receipt_id"] = "qualified-terminal-47".into();
        receipt["run_id"] = 91.into();
        receipt["source_id"] = "qualified-native-source".into();
        receipt["provider_id"] = "qualified-provider".into();
        receipt["tile_id"] = "qualified-tile".into();
        receipt["area_id"] = "qualified-area".into();
        receipt["utc_date"] = "2026-01-01".into();
        receipt["provenance"]["source_identity"] = "qualified-terminal-47".into();
        serde_json::from_value(receipt.clone()).expect("qualified terminal receipt")
    }

    #[test]
    fn supplied_native_v2_rejects_one_layer_profile_before_cold_install_or_frame_mutation() {
        let identity = DirectRunIdentity::new(91, 501, 1, 1).expect("identity");
        let lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("lane");
        let column = DirectNativeGroundInitialColumn {
            source_id: "qualified-native-source".to_string(),
            provider_id: "qualified-provider".to_string(),
            tile_id: "qualified-tile".to_string(),
            area_id: "qualified-area".to_string(),
            parameters: native_parameters(),
            state: native_state(),
        };
        let mut frame = DirectRunFrame::from_typed_inputs_with_native(
            DirectRunConstructorInputs::new(identity, vec![lane]),
            vec![Some(Box::new(column))],
        )
        .expect("one-layer native frame");
        frame.lanes[0]
            .native_ground_owner
            .as_mut()
            .expect("native owner")
            .test_set_supplied_binding(v2_binding());
        let packet = qualified_native_packet();
        let envelope = v2_qualified_envelope(&packet);
        let cold_run = v2_qualified_cold_run(&envelope, None);
        let plant_free = v2_qualified_plant_free();
        let mut day_input = calendar_input();
        day_input.native_ground_day_input = Some(Box::new(packet));
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        let before = frame.clone();

        let profile_error = executor.run_supplied_native_v2_daily_packet(
            &mut frame,
            &day_input,
            &plant_free,
            &envelope,
            &cold_run.days()[0],
        );
        assert!(matches!(
            profile_error,
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.profile_dimensions"
            })
        ));
        assert_eq!(
            frame, before,
            "the rejected profile cannot install cold custody"
        );

        let mut wrong_day = cold_run.days()[0].clone();
        wrong_day.day_identity.day_ordinal = 1;
        let binding_error = executor.run_supplied_native_v2_daily_packet(
            &mut frame,
            &day_input,
            &plant_free,
            &envelope,
            &wrong_day,
        );
        assert!(matches!(
            binding_error,
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v2.generic_cold.binding"
            })
        ));
        assert_eq!(frame, before, "binding/day mismatch remains atomic");
    }

    #[test]
    fn v2_daily_audit_rejects_missing_displaced_and_contact_tampered_clock_records() {
        let mut day = native_day_with_packet(0, 1);
        let packet = qualified_native_packet();
        let envelope = v2_qualified_envelope(&packet);
        let cold = v2_qualified_cold_run(&envelope, None).days()[0].clone();
        day.native_ground_day_input = Some(Box::new(packet));
        DirectFrameExecutor::run_native_hour_prefix_hydrology_candidate(
            &mut day,
            &mut DirectExecutionCounters::default(),
            None,
            Some(&cold),
        )
        .expect("complete V2 candidate");
        let parameters = day
            .native_ground_owner
            .as_ref()
            .expect("V2 owner")
            .consumer
            .soil_parameters()
            .clone();
        let inventory = day.native_daily_inventory.as_ref().expect("V2 inventory");
        assert_eq!(inventory.generic_cold_records.len(), 48);
        let mut missing = (**inventory).clone();
        missing.generic_cold_records = Box::new([]);
        assert!(matches!(
            missing.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.v2_clocks"
            })
        ));
        let mut displaced = (**inventory).clone();
        displaced.generic_cold_records.swap(0, 2);
        assert!(matches!(
            displaced.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.v2_interval_custody"
                    | "native_daily_inventory.v2_clock_custody"
            })
        ));
        let mut contact_tamper = (**inventory).clone();
        contact_tamper.generic_cold_records[0]
            .ground_receipt
            .snow_contact_out += 1.0;
        assert!(matches!(
            contact_tamper.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.v2_clock_custody"
            })
        ));
        // Aggregate contact remains exactly zero, but V2 must still validate
        // both retained half-clocks rather than silently selecting V1.
        let mut cancelling_contacts = (**inventory).clone();
        cancelling_contacts.generic_cold_records[0]
            .ground_receipt
            .snow_contact_out += 1.0;
        cancelling_contacts.generic_cold_records[1]
            .ground_receipt
            .snow_contact_out -= 1.0;
        assert_eq!(
            (cancelling_contacts.generic_cold_records[0]
                .ground_receipt
                .snow_contact_out
                + cancelling_contacts.generic_cold_records[1]
                    .ground_receipt
                    .snow_contact_out)
                .to_bits(),
            cancelling_contacts.receipts[0]
                .completed
                .thermal
                .receipt
                .snow_contact_out
                .to_bits()
        );
        assert!(matches!(
            cancelling_contacts.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::NativeGroundAdmission(
                NativeGroundError::Conservation(_)
            ))
        ));
    }

    #[test]
    fn v2_daily_audit_accepts_coherent_opposite_halfclock_contacts() {
        let mut day = native_day_with_packet(0, 1);
        let packet = qualified_native_packet();
        let envelope = v2_qualified_envelope(&packet);
        let cold = v2_qualified_cold_run(&envelope, None).days()[0].clone();
        day.native_ground_day_input = Some(Box::new(packet));
        DirectFrameExecutor::run_native_hour_prefix_hydrology_candidate(
            &mut day,
            &mut DirectExecutionCounters::default(),
            None,
            Some(&cold),
        )
        .expect("complete V2 candidate");
        let parameters = day
            .native_ground_owner
            .as_ref()
            .expect("V2 owner")
            .consumer
            .soil_parameters()
            .clone();
        let mut inventory = (**day.native_daily_inventory.as_ref().expect("V2 inventory")).clone();
        assert_eq!(inventory.generic_cold_records.len(), 48);
        assert_eq!(
            inventory.generic_cold_records[0]
                .ground_receipt
                .snow_contact_out
                .to_bits(),
            0.0_f64.to_bits()
        );
        assert_eq!(
            inventory.generic_cold_records[1]
                .ground_receipt
                .snow_contact_out
                .to_bits(),
            0.0_f64.to_bits()
        );

        // Preserve both half-clock thermal closures: the first contact debits
        // its litter endpoint, and that endpoint is the second clock's start.
        // The opposite second contact returns the original hourly endpoint.
        inventory.generic_cold_records[0]
            .ground_receipt
            .snow_contact_out = 1.0;
        inventory.generic_cold_records[1]
            .ground_receipt
            .snow_contact_out = -1.0;
        let shifted = AreaEnergy::try_new(
            inventory.generic_cold_records[0]
                .post_ground
                .litter
                .enthalpy
                .as_j_m2()
                - 1.0,
        )
        .expect("shifted litter enthalpy");
        inventory.generic_cold_records[0]
            .post_ground
            .litter
            .enthalpy = shifted;
        inventory.generic_cold_records[1].pre_ground.litter.enthalpy = shifted;
        assert_eq!(
            (inventory.generic_cold_records[0]
                .ground_receipt
                .snow_contact_out
                + inventory.generic_cold_records[1]
                    .ground_receipt
                    .snow_contact_out)
                .to_bits(),
            inventory.receipts[0]
                .completed
                .thermal
                .receipt
                .snow_contact_out
                .to_bits()
        );
        crate::native_ground::thermal_closure(
            &inventory.generic_cold_records[0].pre_ground,
            &inventory.generic_cold_records[0].post_ground,
            &parameters,
            &inventory.generic_cold_records[0].ground_receipt,
        )
        .expect("positive first half closure");
        crate::native_ground::thermal_closure(
            &inventory.generic_cold_records[1].pre_ground,
            &inventory.generic_cold_records[1].post_ground,
            &parameters,
            &inventory.generic_cold_records[1].ground_receipt,
        )
        .expect("negative second half closure");
        inventory
            .reconstruct_daily_closure(&parameters)
            .expect("V2 daily audit retains uncancelled contact scale");
    }

    fn v2_owner_carry_frame() -> DirectRunFrame {
        let identity = DirectRunIdentity::new(91, 501, 1, 1).expect("identity");
        let lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("lane");
        let column = DirectNativeGroundInitialColumn {
            source_id: "qualified-native-source".to_string(),
            provider_id: "qualified-provider".to_string(),
            tile_id: "qualified-tile".to_string(),
            area_id: "qualified-area".to_string(),
            parameters: native_parameters(),
            state: native_state(),
        };
        let mut frame = DirectRunFrame::from_typed_inputs_with_native(
            DirectRunConstructorInputs::new(identity, vec![lane]),
            vec![Some(Box::new(column))],
        )
        .expect("native frame");
        frame.lanes[0]
            .native_ground_owner
            .as_mut()
            .expect("native owner")
            .test_set_supplied_binding(v2_binding());
        // The constructor requires one supplied packet per declared day.
        // This focused carry seam has only the sealed day-one packet, so
        // it expands the frame bound solely to exercise `seed_day_frame`
        // without fabricating a day-two physical packet.
        frame.identity.day_count = 2;
        frame
    }

    #[test]
    fn v2_late_failed_daily_audit_is_atomic_and_retry_matches_control() {
        let make_frame = v2_owner_carry_frame;
        let packet = qualified_native_packet();
        let envelope = v2_qualified_envelope(&packet);
        let cold = v2_qualified_cold_run(&envelope, Some(&v2_terminal_one_ulp_receipt())).days()[0]
            .clone();
        let candidate = |frame: &DirectRunFrame| {
            let template = native_day_with_packet(0, 1);
            let mut day = frame.seed_day_frame(0, 0).expect("seed V2 day");
            day.percolation_inputs = template.percolation_inputs;
            day.subsurface_compute_inputs = template.subsurface_compute_inputs;
            day.native_ground_day_input = Some(Box::new(packet.clone()));
            day.native_ground_owner
                .as_mut()
                .expect("V2 owner")
                .install_generic_cold_run_seal(cold.run_seal.clone());
            DirectFrameExecutor::run_native_hour_prefix_hydrology_candidate(
                &mut day,
                &mut DirectExecutionCounters::default(),
                None,
                Some(&cold),
            )
            .expect("complete V2 candidate");
            day
        };

        let mut retry_frame = make_frame();
        let before_failure = retry_frame.clone();
        let mut bad = candidate(&retry_frame);
        bad.native_daily_inventory
            .as_mut()
            .expect("V2 inventory")
            .receipts[23]
            .completed
            .thermal
            .receipt
            .q_lw += 1.0;
        let error = retry_frame
            .commit_day_frame(&bad)
            .expect_err("paired receipt custody rejects before closure");
        assert!(
            matches!(
                error,
                DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.owner_receipt_custody"
                }
            ),
            "{error:?}"
        );
        assert_eq!(
            retry_frame, before_failure,
            "late V2 audit failure is atomic"
        );

        let good = candidate(&retry_frame);
        let candidate_snapshot = good
            .native_ground_owner
            .as_ref()
            .expect("candidate owner")
            .consumer
            .occupied_dry_snow_snapshot()
            .expect("terminal receipt occupies candidate owner");
        retry_frame.commit_day_frame(&good).expect("valid V2 retry");
        let committed = retry_frame.lanes[0]
            .native_ground_owner
            .as_ref()
            .expect("committed owner")
            .consumer
            .occupied_dry_snow_snapshot()
            .expect("terminal receipt occupies committed owner");
        assert_eq!(
            committed, candidate_snapshot,
            "commit preserves every custody bit"
        );
        assert_eq!(committed.receipt_mass, 0.000_48_f64.to_bits());
        assert_eq!(
            (f64::from_bits(committed.layer_mass_swe) * 1000.0).to_bits(),
            0.000_48_f64.to_bits() + 1,
            "only the derived SWE cache is one representable value away"
        );
        let carried = retry_frame
            .seed_day_frame(0, 1)
            .expect("seed next-day owner")
            .native_ground_owner
            .expect("carried owner")
            .consumer
            .occupied_dry_snow_snapshot()
            .expect("occupied receipt survives seed");
        assert_eq!(
            carried, committed,
            "seed preserves receipt and partition bits"
        );
        let mut control_frame = make_frame();
        let control = candidate(&control_frame);
        control_frame
            .commit_day_frame(&control)
            .expect("uninterrupted V2 control");
        assert_eq!(
            retry_frame, control_frame,
            "retry equals uninterrupted V2 day"
        );
    }

    fn native_day_with_packet(day_index: usize, day_count: usize) -> DirectDayFrame {
        let mut day = day_frame(day_index, day_count);
        day.percolation_inputs.lane_substeps = 24;
        day.percolation_inputs.water_balance_cadence =
            crate::direct_runtime::subsurface::DirectWaterBalanceCadence::Hourly;
        day.subsurface_compute_inputs.lane_substeps = 24;
        // The native candidate consumes qualified Direct hydraulic source
        // operands; neutral test placeholders are deliberately not admitted.
        let source = &mut day.percolation_inputs.layers[0];
        source.theta_m = 0.01;
        source.conductivity_m_s = 1.0e-6;
        source.depth_m = 0.1;
        source.residual_theta = 0.05;
        source.frozen_water_m = 0.0;
        source.porosity = 0.45;
        source.field_capacity_theta = 0.25;
        source.coca = 1.0;
        source.lateral_conductivity_m_s = 1.0e-6;
        source.field_capacity_m =
            (source.field_capacity_theta - source.residual_theta) * source.depth_m;
        source.upper_limit_m =
            source.porosity * source.depth_m - source.residual_theta * source.depth_m;
        let tail = &mut day.subsurface_compute_inputs.layers[0];
        tail.theta_m = source.theta_m;
        tail.field_capacity_m = source.field_capacity_m;
        tail.upper_limit_m = source.upper_limit_m;
        tail.conductivity_m_s = source.conductivity_m_s;
        tail.depth_m = source.depth_m;
        tail.residual_theta = source.residual_theta;
        tail.frozen_water_m = source.frozen_water_m;
        tail.porosity = source.porosity;
        tail.field_capacity_theta = source.field_capacity_theta;
        tail.coca = source.coca;
        tail.lateral_conductivity_m_s = source.lateral_conductivity_m_s;
        day.native_ground_owner = Some(Box::new(DirectNativeGroundOwner {
            restart: None,
            consumer: Box::new(
                NativeGroundConsumer::new(native_parameters(), native_state()).expect("consumer"),
            ),
            binding: DirectNativeGroundBinding {
                source_id: "qualified-native-source".to_string(),
                provider_id: "qualified-provider".to_string(),
                tile_id: "qualified-tile".to_string(),
                area_id: "qualified-area".to_string(),
            },
            supplied_binding: None,
            generic_cold_run_seal: None,
            supplied_litter_sources: None,
            supplied_receipt_ids: std::collections::BTreeSet::new(),
            native_cropland_residue_custody: None,
            native_material_event: None,
        }));
        day.native_ground_day_input = Some(Box::new(qualified_native_packet()));
        day
    }

    /// A qualified two-layer profile whose warm upper liquid depth is above
    /// its fixed field-capacity anchor.  The ordinary native percolation path
    /// must therefore record an actual 0 -> 1 `Percolation` gross edge; this
    /// is deliberately not a mapper-only synthetic edge.
    fn native_two_layer_day_with_packet(day_index: usize, day_count: usize) -> DirectDayFrame {
        let mut day = native_day_with_packet(day_index, day_count);
        let parameters = native_two_layer_parameters();
        let wet = project_native_ground_mass_temperature_seed(
            &parameters,
            &NativeGroundMassTemperatureSeed {
                litter_total_water: AreaMass::try_new(0.0).expect("dry litter"),
                litter_temperature: TemperatureKelvin::try_new(280.0).expect("litter temperature"),
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: vec![
                    AreaMass::try_new(35.0).expect("wet upper mass"),
                    AreaMass::try_new(25.0).expect("wet lower mass"),
                ],
                soil_temperature: vec![
                    TemperatureKelvin::try_new(280.0).expect("upper temperature"),
                    TemperatureKelvin::try_new(280.0).expect("lower temperature"),
                ],
            },
        )
        .expect("canonical warm two-layer seed");
        *day.native_ground_owner.as_mut().expect("owner").consumer =
            NativeGroundConsumer::new(parameters, wet).expect("two-layer consumer");

        let upper = day.percolation_inputs.layers[0].clone();
        day.percolation_inputs.layers = vec![upper.clone(), upper];
        day.percolation_inputs.tillage_depth_m = 0.2;
        day.subsurface_compute_inputs.layers = day
            .percolation_inputs
            .layers
            .iter()
            .cloned()
            .map(Into::into)
            .collect();
        day.subsurface_compute_inputs.soil_depth_m = 0.2;
        for request in &mut day
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .requests
        {
            request.forcing.boundary_temperature =
                TemperatureKelvin::try_new(280.0).expect("boundary temperature");
            request.forcing.lw_down_w_m2 = 348.532_965_888;
        }
        let packet = day.native_ground_day_input.as_mut().expect("packet");
        for rain in &mut packet.rain_receipts[..2] {
            *rain = NativeGroundHourlyRainReceipt {
                mass: AreaMass::try_new(10.0).expect("rain mass"),
                enthalpy: AreaEnergy::try_new(10.0 * 333_600.0).expect("rain enthalpy"),
                temperature: TemperatureKelvin::try_new(273.15).expect("rain temperature"),
                receiver_lineage: "qualified-rain-receipt".to_string(),
            };
        }
        packet.wb14.storage_capacity =
            WaterDepthMeters::try_new(0.0001).expect("small WB14 storage");
        day
    }

    /// Mechanical Direct custody fixture only.  Unlike the pulse fixture it
    /// keeps real Tf rain ingress present for every hour, so cursor/export
    /// assertions do not cross the unsupported dry warm-active-vapor route.
    fn native_two_layer_day_with_continuous_rain(
        day_index: usize,
        day_count: usize,
    ) -> DirectDayFrame {
        let mut day = native_two_layer_day_with_packet(day_index, day_count);
        let packet = day.native_ground_day_input.as_mut().expect("packet");
        for rain in &mut packet.rain_receipts {
            *rain = NativeGroundHourlyRainReceipt {
                mass: AreaMass::try_new(10.0).expect("rain mass"),
                enthalpy: AreaEnergy::try_new(10.0 * 333_600.0).expect("rain enthalpy"),
                temperature: TemperatureKelvin::try_new(273.15).expect("rain temperature"),
                receiver_lineage: "qualified-rain-receipt".to_string(),
            };
        }
        for request in &mut packet.requests {
            request.forcing.specific_humidity_kg_kg = 0.001;
        }
        day
    }

    fn shift_native_packet_day_origin(
        day: &mut DirectDayFrame,
        day_index: usize,
        start_s: f64,
        first_interval_id: u64,
    ) {
        day.day_index = day_index;
        let packet = day.native_ground_day_input.as_mut().expect("packet");
        packet.identity.day_index = day_index;
        packet.identity.start =
            openwepp_unit_boundary::ElapsedTimeSeconds::try_new(start_s).expect("packet start");
        packet.identity.end =
            openwepp_unit_boundary::ElapsedTimeSeconds::try_new(start_s + 86_400.0)
                .expect("packet end");
        packet.wb14.identity = packet.identity.clone();
        packet.root_demand.identity = packet.identity.clone();
        for (hour, request) in packet.requests.iter_mut().enumerate() {
            request.start_time_s =
                start_s + f64::from(u32::try_from(hour).expect("test packet hour")) * 3600.0;
            request.interval.interval_id = first_interval_id + hour as u64;
        }
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "The prescribed thermal forcing remains beside the actual Direct execution and custody assertions."
    )]
    fn prescribed_two_layer_day_active_vapor_commits_atomically() {
        // Contract-derived prescribed regression forcing, not a measured input
        // and not a producer/provider qualification.  The first rainy hour
        // cools the surface while supersaturated warm air condenses; 0.005
        // remained undersaturated at this actual warmed surface, so the
        // physically admitted 0.008 value is used; later
        // dry, low-longwave hours retain the opposite vapor/LW directions.
        let identity = DirectRunIdentity::new(91, 501, 1, 1).expect("identity");
        let lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("lane");
        let mut template = native_two_layer_day_with_packet(0, 1);
        let initial_owner = template
            .native_ground_owner
            .as_ref()
            .expect("template owner");
        let column = DirectNativeGroundInitialColumn {
            source_id: "qualified-native-source".to_string(),
            provider_id: "qualified-provider".to_string(),
            tile_id: "qualified-tile".to_string(),
            area_id: "qualified-area".to_string(),
            parameters: initial_owner.consumer.soil_parameters().clone(),
            state: initial_owner.consumer.state().clone(),
        };
        let packet = template.native_ground_day_input.as_mut().expect("packet");
        for (hour, request) in packet.requests.iter_mut().enumerate() {
            if hour == 0 {
                request.forcing.boundary_temperature =
                    TemperatureKelvin::try_new(285.0).expect("warm boundary");
                request.forcing.specific_humidity_kg_kg = 0.008;
                request.forcing.lw_down_w_m2 = 450.0;
            } else {
                request.forcing.boundary_temperature =
                    TemperatureKelvin::try_new(280.0).expect("dry boundary");
                request.forcing.specific_humidity_kg_kg = 0.001;
                request.forcing.lw_down_w_m2 = 250.0;
            }
        }
        let mut frame = DirectRunFrame::from_typed_inputs_with_native(
            DirectRunConstructorInputs::new(identity, vec![lane]),
            vec![Some(Box::new(column))],
        )
        .expect("two-layer native frame");
        let mut day = frame.seed_day_frame(0, 0).expect("seed two-layer day");
        day.percolation_inputs = template.percolation_inputs.clone();
        day.subsurface_compute_inputs = template.subsurface_compute_inputs.clone();
        day.native_ground_day_input = template.native_ground_day_input.clone();
        let mut counters = DirectExecutionCounters::default();
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut day,
            &mut counters,
            None,
        )
        .expect("prescribed active-vapor day is admitted");
        let receipts = &day.native_daily_inventory.as_ref().expect("inventory").receipts;
        assert_eq!(receipts.len(), 24);
        assert_eq!(counters.computes, 24);
        assert!(receipts.iter().enumerate().all(|(hour, receipt)| {
            receipt.completed.hour_index == u8::try_from(hour).expect("hour fits u8")
                && receipt.request.start_time_s.to_bits()
                    == (f64::from(u32::try_from(hour).expect("hour fits u32")) * 3600.0)
                        .to_bits()
                && receipt.request.duration_s.to_bits() == 3600.0_f64.to_bits()
        }));
        assert_eq!(receipts[23].completed.day_end_s.to_bits(), 86_400.0_f64.to_bits());
        assert_eq!(receipts[0].completed.rain.mass.as_kg_m2().to_bits(), 10.0_f64.to_bits());
        assert_eq!(
            receipts[0].completed.rain.enthalpy.as_j_m2().to_bits(),
            3_336_000.0_f64.to_bits()
        );
        assert_eq!(receipts[1].completed.rain.mass.as_kg_m2().to_bits(), 10.0_f64.to_bits());
        assert_eq!(
            receipts[1].completed.rain.enthalpy.as_j_m2().to_bits(),
            3_336_000.0_f64.to_bits()
        );
        assert!(receipts[2..].iter().all(|receipt| receipt.completed.rain.mass.as_kg_m2() == 0.0));
        assert!(receipts.iter().any(|receipt| receipt.completed.thermal.receipt.ledger.liquid_out > 0.0));
        let rain_mass: f64 = receipts
            .iter()
            .map(|receipt| receipt.completed.thermal.receipt.ledger.rain_mass_in)
            .sum();
        let rain_energy: f64 = receipts
            .iter()
            .map(|receipt| receipt.completed.thermal.receipt.ledger.rain_energy_in)
            .sum();
        assert_eq!(rain_mass.to_bits(), 20.0_f64.to_bits());
        assert_eq!(rain_energy.to_bits(), 6_672_000.0_f64.to_bits());
        let parameters = day
            .native_ground_owner
            .as_ref()
            .expect("owner")
            .consumer
            .soil_parameters()
            .clone();
        let mut reconstructed = (**day.native_daily_inventory.as_ref().expect("inventory")).clone();
        reconstructed
            .reconstruct_daily_closure(&parameters)
            .expect("independent daily closure reconstruction");
        let raw_vapor: (f64, f64, f64, f64, f64) = receipts.iter().fold((0.0, 0.0, 0.0, 0.0, 0.0), |totals, receipt| {
            let ledger = &receipt.completed.thermal.receipt.ledger;
            (
                totals.0 + ledger.liquid_out,
                totals.1 + ledger.ice_out,
                totals.2 + ledger.vapor_energy_out,
                totals.3 + ledger.liquid_energy_out,
                totals.4 + ledger.ice_energy_out,
            )
        });
        assert_eq!(reconstructed.closure.vapor_liquid_mass_out.to_bits(), raw_vapor.0.to_bits());
        assert_eq!(reconstructed.closure.vapor_ice_mass_out.to_bits(), raw_vapor.1.to_bits());
        assert_eq!(reconstructed.closure.vapor_energy_out.to_bits(), raw_vapor.2.to_bits());
        assert_eq!(reconstructed.closure.liquid_energy_out.to_bits(), raw_vapor.3.to_bits());
        assert_eq!(reconstructed.closure.ice_energy_out.to_bits(), raw_vapor.4.to_bits());
        assert!(receipts[2..].iter().any(|receipt| {
            let ledger = &receipt.completed.thermal.receipt.ledger;
            ledger.liquid_out > 0.0 && ledger.vapor_energy_out > 0.0
        }));
        assert_eq!(
            day.native_ground_owner
                .as_ref()
                .expect("owner")
                .consumer
                .last_identity(),
            Some(&crate::native_ground::NativeGroundIdentity {
                interval_id: 24,
                provider_id: "qualified-provider".to_string(),
                area_id: "qualified-area".to_string(),
            }),
            "accepted candidate commits the final cursor"
        );
        let committed_owner = day.native_ground_owner.clone().expect("candidate owner");
        frame.commit_day_frame(&day).expect("candidate commits to frame");
        assert_eq!(
            frame.lanes[0].native_ground_owner.as_ref().expect("frame owner"),
            &committed_owner,
            "frame receives the exact accepted owner"
        );
        assert_eq!(
            frame.lanes[0].native_daily_inventory,
            day.native_daily_inventory,
            "frame receives the exact accepted inventory"
        );
    }

    #[test]
    fn native_candidate_executes_all_24_hours_and_commits_cursor_only_after_candidate_success() {
        let mut day = native_day_with_packet(0, 1);
        let mut counters = DirectExecutionCounters::default();
        DirectFrameExecutor::run_day_spans_hydrology(&mut day, &mut counters, None)
            .expect("native candidate");
        assert_eq!(
            day.native_ground_owner
                .as_ref()
                .expect("owner")
                .consumer
                .last_identity()
                .expect("hour 24 cursor")
                .interval_id,
            24
        );
        assert_eq!(counters.computes, 24);
        assert!(day.wb14_hourly_infiltration_m.is_some());
        let receipts = &day
            .native_daily_inventory
            .as_ref()
            .expect("inventory")
            .receipts;
        assert_eq!(receipts.len(), 24);
        let first = &receipts[0];
        let last = &receipts[23];
        assert_eq!(first.completed.day_start_s.to_bits(), 0.0_f64.to_bits());
        assert_eq!(first.completed.hour_index, 0);
        assert_eq!(last.completed.hour_index, 23);
        assert_eq!(first.hydraulic_audit.selected_pmet.hour, 1);
        assert_eq!(first.hydraulic_audit.selected_pmet.demand_branch, "none");
        assert_eq!(last.hydraulic_audit.selected_pmet.hour, 24);
        assert_eq!(last.hydraulic_audit.selected_pmet.demand_branch, "pmet");
        assert_eq!(last.hydraulic_audit.selected_pmet.eto_mm_day, Some(4.0));
        assert_eq!(last.hydraulic_audit.selected_pmet.kcb_adjusted, Some(0.8));
        assert_eq!(last.hydraulic_audit.selected_pmet.rawp, Some(0.5));
        assert_eq!(last.hydraulic_audit.selected_pmet.root_depth_m, Some(0.1));
        assert_eq!(last.hydraulic_audit.selected_pmet.lai, Some(1.0));
        assert!(last.hydraulic_audit.selected_pmet.ep_m.is_some());
        assert!(last.hydraulic_audit.selected_pmet.ws.is_some());
        assert_eq!(
            last.completed.day_end_s.to_bits(),
            (24.0 * 3600.0_f64).to_bits()
        );
        assert_eq!(
            first.completed.rain,
            day.native_ground_day_input
                .as_ref()
                .expect("packet")
                .rain_receipts[0]
        );
        assert_eq!(
            first.hydraulic_audit.root_demand,
            day.native_ground_day_input
                .as_ref()
                .expect("packet")
                .root_demand
        );
        assert_eq!(first.hydraulic_audit.percolation, day.percolation_inputs);
        assert_eq!(
            first.hydraulic_audit.subsurface,
            day.subsurface_compute_inputs
        );
    }

    #[test]
    fn native_candidate_admits_nonzero_absolute_packet_origin() {
        let mut day = native_day_with_packet(1, 2);
        shift_native_packet_day_origin(&mut day, 1, 86_400.0, 25);
        let mut counters = DirectExecutionCounters::default();
        DirectFrameExecutor::run_day_spans_hydrology(&mut day, &mut counters, None)
            .expect("nonzero-origin native candidate");
        let receipts = &day
            .native_daily_inventory
            .as_ref()
            .expect("inventory")
            .receipts;
        assert_eq!(receipts.len(), 24);
        assert_eq!(
            receipts[0].request.start_time_s.to_bits(),
            86_400.0_f64.to_bits()
        );
        assert_eq!(
            receipts[23].completed.day_end_s.to_bits(),
            172_800.0_f64.to_bits()
        );
        assert_eq!(receipts[0].completed.request.interval.interval_id, 25);
        assert_eq!(receipts[23].completed.request.interval.interval_id, 48);
    }

    fn native_direct_run_commit_then_seed_fixture()
    -> (DirectRunFrame, DirectDayFrame, DirectDayFrame) {
        let identity = DirectRunIdentity::new(91, 501, 1, 2).expect("identity");
        let lane = DirectLaneConstructorInputs::from_topology(0, 1, 2).expect("lane");
        let wet = project_native_ground_mass_temperature_seed(
            &native_parameters(),
            &NativeGroundMassTemperatureSeed {
                litter_total_water: AreaMass::try_new(0.0).expect("dry litter"),
                litter_temperature: TemperatureKelvin::try_new(280.0).expect("litter temperature"),
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: vec![AreaMass::try_new(35.0).expect("wet mass")],
                soil_temperature: vec![
                    TemperatureKelvin::try_new(280.0).expect("soil temperature"),
                ],
            },
        )
        .expect("canonical warm seed");
        let column = DirectNativeGroundInitialColumn {
            source_id: "qualified-native-source".to_string(),
            provider_id: "qualified-provider".to_string(),
            tile_id: "qualified-tile".to_string(),
            area_id: "qualified-area".to_string(),
            parameters: native_parameters(),
            state: wet,
        };
        let frame = DirectRunFrame::from_typed_inputs_with_native(
            DirectRunConstructorInputs::new(identity, vec![lane]),
            vec![Some(Box::new(column))],
        )
        .expect("native frame");
        let mut template = native_day_with_packet(0, 2);
        for request in &mut template
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .requests
        {
            request.forcing.boundary_temperature =
                TemperatureKelvin::try_new(280.0).expect("boundary temperature");
            request.forcing.specific_humidity_kg_kg = 0.001;
            request.forcing.lw_down_w_m2 = 348.532_965_888;
        }
        let packet = template.native_ground_day_input.as_mut().expect("packet");
        for rain in &mut packet.rain_receipts {
            *rain = NativeGroundHourlyRainReceipt {
                mass: AreaMass::try_new(10.0).expect("rain mass"),
                enthalpy: AreaEnergy::try_new(10.0 * 333_600.0).expect("rain enthalpy"),
                temperature: TemperatureKelvin::try_new(273.15).expect("rain temperature"),
                receiver_lineage: "qualified-rain-receipt".to_string(),
            };
        }
        packet.wb14.storage_capacity =
            WaterDepthMeters::try_new(0.0001).expect("small WB14 storage");
        let mut day_one = frame.seed_day_frame(0, 0).expect("seed day one");
        day_one.percolation_inputs = template.percolation_inputs.clone();
        day_one.subsurface_compute_inputs = template.subsurface_compute_inputs.clone();
        day_one.native_ground_day_input = template.native_ground_day_input.clone();
        (frame, day_one, template)
    }

    #[test]
    fn supplied_anchor_is_rejected_at_the_rme_checkpoint_and_daily_audit_boundaries() {
        use crate::native_parameters::{
            PROFILE_AREA_ID, RME_MODELED_HYDRAULIC_METHOD, RME_NATIVE_TILE_ID,
        };

        let (mut frame, mut day, _) = native_direct_run_commit_then_seed_fixture();
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut day,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .expect("real generic native day commits before scope retargeting");
        frame
            .commit_day_frame(&day)
            .expect("real generic native commit");
        frame.identity = DirectRunIdentity::new(20_220_622, 1, 1, 2).expect("RME pair identity");
        let owner = frame.lanes[0]
            .native_ground_owner
            .as_mut()
            .expect("native owner");
        owner.binding.source_id = "GFS-sflux-20220622T00Z-f000-diagnostic-only".into();
        owner.binding.provider_id = RME_MODELED_HYDRAULIC_METHOD.into();
        owner.binding.tile_id = RME_NATIVE_TILE_ID.into();
        owner.binding.area_id = PROFILE_AREA_ID.into();
        frame
            .check_rme_midnight_scope(0)
            .expect("unanchored RME scope");

        let mut callbacks = 0;
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        assert!(matches!(
            executor.run_rme_native_daily_audit_capture_with_interleaved_day_inputs(
                &mut frame,
                |_, _, _| {
                    callbacks += 1;
                    Err(DirectRuntimeError::DirectDomainViolation {
                        field: "test.rme_callback",
                    })
                },
            ),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "test.rme_callback"
            })
        ));
        assert_eq!(callbacks, 1, "unanchored control reaches the callback");

        let supplied_binding = crate::supplied_native_contract::Binding {
            run_id: 20_220_622,
            source_id: "GFS-sflux-20220622T00Z-f000-diagnostic-only".into(),
            provider_id: RME_MODELED_HYDRAULIC_METHOD.into(),
            tile_id: RME_NATIVE_TILE_ID.into(),
            area_id: PROFILE_AREA_ID.into(),
            area_m2: frame.lanes[0].area_m2,
            calendar: "proleptic_gregorian_utc".into(),
            epoch_utc: "2022-06-22T00:00:00Z".into(),
        };
        frame.lanes[0]
            .native_ground_owner
            .as_mut()
            .expect("native owner")
            .test_set_supplied_binding(supplied_binding);
        let before = frame.clone();
        assert!(matches!(
            frame.check_rme_midnight_scope(0),
            Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                source: "RME midnight checkpoint scope"
            })
        ));
        assert_eq!(frame, before);
        callbacks = 0;
        assert!(matches!(
            executor.run_rme_native_daily_audit_capture_with_interleaved_day_inputs(
                &mut frame,
                |_, _, _| {
                    callbacks += 1;
                    Err(DirectRuntimeError::DirectDomainViolation {
                        field: "test.rme_callback",
                    })
                },
            ),
            Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                source: "native daily result supplied anchor"
            })
        ));
        assert_eq!(callbacks, 0, "supplied anchor rejects before callback");
        assert_eq!(frame, before);
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "The real commit-to-seed control retains its qualified transport setup and custody assertions together."
    )]
    fn native_direct_run_commit_then_seed_preserves_column_cursor_and_sealed_ws() {
        let (mut frame, mut day_one, template) = native_direct_run_commit_then_seed_fixture();
        day_one.annual_growth_inputs.active_context =
            crate::direct_runtime::growth::DirectGrowthActiveContext::AnnualOrFallow {
                active_slot_index: 1,
                active_crop_slot_index: 1,
                runtime_day_of_year: 160,
            };
        day_one.annual_growth.state_after.root_depth_m = 0.35;
        day_one.annual_growth.state_after.leaf_area_index = 1.25;
        let expected_growth = day_one.annual_growth.state_after;
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut day_one,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .expect("native day one");
        assert!(
            day_one
                .native_daily_inventory
                .as_ref()
                .expect("day inventory")
                .receipts
                .iter()
                .flat_map(|receipt| receipt.gross_edges.iter())
                .any(|edge| matches!(
                    edge,
                    crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalIngress { amount_m, .. }
                        | crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalEgress { amount_m, .. }
                        if *amount_m > 0.0
                )),
            "commit-chain control requires an actual nonzero native transport edge"
        );
        let expected_state = day_one
            .native_ground_owner
            .as_ref()
            .expect("day owner")
            .consumer
            .state()
            .clone();
        let expected_cursor = day_one
            .native_ground_owner
            .as_ref()
            .expect("day owner")
            .consumer
            .last_identity()
            .expect("day one cursor")
            .clone();
        let expected_ws = day_one
            .native_daily_inventory
            .as_ref()
            .expect("day inventory")
            .final_ws;
        frame.commit_day_frame(&day_one).expect("native commit");
        let expected_audit = frame.lanes[0]
            .native_daily_inventory
            .as_ref()
            .expect("committed inventory")
            .receipts[0]
            .hydraulic_audit
            .clone();
        frame.lanes[0].subsurface_layers = expected_audit.percolation.layers.clone();
        frame.lanes[0].subsurface_layers[0].depth_m = 9.0;
        frame.lanes[0].subsurface_layers[0].porosity = 0.1;
        frame.lanes[0].subsurface_layers[0].residual_theta = 0.09;
        frame.lanes[0].subsurface_layers[0].field_capacity_m = 0.09;
        frame.lanes[0].subsurface_layers[0].upper_limit_m = 0.11;
        let mut day_two = frame.seed_day_frame(0, 1).expect("seed day two");
        assert_eq!(day_two.percolation_inputs, expected_audit.percolation);
        assert_eq!(day_two.subsurface_compute_inputs, expected_audit.subsurface);
        let carried = day_two.native_ground_owner.as_ref().expect("carried owner");
        assert_eq!(carried.consumer.state(), &expected_state);
        assert_eq!(carried.consumer.last_identity(), Some(&expected_cursor));
        assert_eq!(
            frame.lanes[0].plant_water_stress.to_bits(),
            expected_ws.to_bits()
        );
        assert_eq!(
            *frame.lanes[0].plant_growth_state, expected_growth,
            "native commit carries the same post-growth state as sealed Ws"
        );
        assert_eq!(
            day_two.annual_growth_inputs.state_before, expected_growth,
            "the next day seeds growth from the atomically committed native state"
        );
        assert_eq!(
            day_two.annual_growth_inputs.water_stress.to_bits(),
            expected_ws.to_bits(),
            "the next-day annual growth consumer receives sealed native Ws"
        );
        assert_eq!(
            day_two.perennial_growth_inputs.water_stress.to_bits(),
            expected_ws.to_bits(),
            "the next-day perennial growth consumer receives sealed native Ws"
        );
        assert_eq!(
            day_two.native_daily_inventory,
            frame.lanes[0].native_daily_inventory
        );
        assert_eq!(
            day_two
                .native_ground_owner
                .as_ref()
                .expect("seed owner")
                .consumer
                .state()
                .litter,
            expected_state.litter,
            "exact litter M/W/I/H custody crosses the actual lane boundary"
        );
        assert_eq!(
            day_two
                .native_ground_owner
                .as_ref()
                .expect("seed owner")
                .consumer
                .state()
                .soil,
            expected_state.soil,
            "exact layer M/W/I/H custody crosses the actual lane boundary"
        );
        // The publication callback may supply a fresh but internally mirrored
        // hydraulic bundle.  It must still be rejected against the committed
        // native qualification before the first thermal proposal is made.
        for drift in [
            |source: &mut DirectDayFrame| {
                source.percolation_inputs.layers[0].depth_m = 0.2;
                source.subsurface_compute_inputs.layers[0].depth_m = 0.2;
            },
            |source: &mut DirectDayFrame| {
                source.percolation_inputs.layers[0].conductivity_m_s = 2.0e-6;
                source.subsurface_compute_inputs.layers[0].conductivity_m_s = 2.0e-6;
            },
            |source: &mut DirectDayFrame| {
                source.percolation_inputs.layers[0].lateral_conductivity_m_s = 3.0e-6;
                source.subsurface_compute_inputs.layers[0].lateral_conductivity_m_s = 3.0e-6;
            },
            |source: &mut DirectDayFrame| {
                source.percolation_inputs.layers[0].coca = 0.8;
                source.subsurface_compute_inputs.layers[0].coca = 0.8;
            },
            |source: &mut DirectDayFrame| source.percolation_inputs.tillage_depth_m = 0.1,
        ] as [fn(&mut DirectDayFrame); 5]
        {
            let mut callback_changed = day_two.clone();
            let mut callback_source = native_day_with_packet(1, 2);
            shift_native_packet_day_origin(&mut callback_source, 1, 86_400.0, 25);
            drift(&mut callback_source);
            let mut callback_input = calendar_input();
            callback_input.percolation_inputs = Some(callback_source.percolation_inputs);
            callback_input.subsurface_compute_inputs =
                Some(callback_source.subsurface_compute_inputs);
            callback_input.native_ground_day_input = callback_source.native_ground_day_input;
            DirectFrameExecutor::apply_publication_day_input(
                &mut callback_changed,
                &callback_input,
            )
            .expect("the callback may supply a self-consistent hydraulic bundle");
            let before_thermal = callback_changed.clone();
            let mut drift_counters = DirectExecutionCounters::default();
            assert!(matches!(
                DirectFrameExecutor::run_day_spans_hydrology(
                    &mut callback_changed,
                    &mut drift_counters,
                    None,
                ),
                Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.qualified_hydraulic_references"
                })
            ));
            assert_eq!(
                callback_changed, before_thermal,
                "pre-thermal drift leaves no candidate state"
            );
            assert_eq!(drift_counters, DirectExecutionCounters::default());
        }
        day_two.native_ground_day_input = template.native_ground_day_input.clone();
        shift_native_packet_day_origin(&mut day_two, 1, 86_400.0, 25);
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut day_two,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .expect("actual day two consumes the committed owner and qualified references");
        frame
            .commit_day_frame(&day_two)
            .expect("actual day two commit retains the native lane cursor");
        assert_eq!(
            frame.lanes[0]
                .native_ground_owner
                .as_ref()
                .expect("committed second owner")
                .consumer
                .last_identity()
                .expect("second-day cursor")
                .interval_id,
            48
        );
    }

    fn assert_midnight_growth_stress(restored: &DirectRunFrame, day: &DirectDayFrame) {
        let stress = restored.lanes[0].plant_water_stress;
        assert_eq!(
            day.annual_growth_inputs.water_stress.to_bits(),
            stress.to_bits()
        );
        assert_eq!(
            day.perennial_growth_inputs.water_stress.to_bits(),
            stress.to_bits()
        );
    }

    fn check_midnight_callback(day: &mut DirectDayFrame) {
        let mut input = calendar_input();
        input.native_ground_day_input = day.native_ground_day_input.clone();
        input.percolation_inputs = Some(day.percolation_inputs.clone());
        input.subsurface_compute_inputs = Some(day.subsurface_compute_inputs.clone());
        input.annual_growth_inputs = Some(day.annual_growth_inputs);
        input.perennial_growth_inputs = Some(day.perennial_growth_inputs);
        for annual in [true, false] {
            let mut changed = input.clone();
            let stress = if annual {
                &mut changed
                    .annual_growth_inputs
                    .as_mut()
                    .expect("annual")
                    .water_stress
            } else {
                &mut changed
                    .perennial_growth_inputs
                    .as_mut()
                    .expect("perennial")
                    .water_stress
            };
            *stress = if *stress > 0.5 { 0.25 } else { 0.75 };
            let before = day.clone();
            assert!(matches!(
                DirectFrameExecutor::apply_publication_day_input(day, &changed),
                Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.callback_stress"
                })
            ));
            assert_eq!(*day, before);
        }
        DirectFrameExecutor::apply_publication_day_input(day, &input).expect("sealed callback");
    }

    fn assert_late_midnight_rollback(restored: &mut DirectRunFrame, retry: &DirectDayFrame) {
        let mut late_rejected = retry.clone();
        late_rejected
            .native_daily_inventory
            .as_mut()
            .expect("completed inventory")
            .receipts
            .last_mut()
            .expect("last receipt")
            .hydraulic_audit
            .selected_pmet
            .ws = Some(0.0);
        let before_late_rejection = restored.clone();
        assert!(matches!(
            restored.commit_day_frame(&late_rejected),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.sealed_pmet"
            })
        ));
        assert_eq!(
            *restored, before_late_rejection,
            "late commit failure rolls back the lane"
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)] // Explicit frozen V1 restore and day-two equivalence proof.
    fn native_midnight_checkpoint_restores_two_day_cursor_and_retries_after_preflight_rejection() {
        let (mut uninterrupted, mut day_one, template) =
            native_direct_run_commit_then_seed_fixture();
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut day_one,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .expect("day one");
        uninterrupted
            .commit_day_frame(&day_one)
            .expect("commit day one");
        assert!(matches!(
            uninterrupted.serialize_native_midnight_checkpoint(0),
            Err(DirectRuntimeError::UnsupportedNativeGroundJoin { .. })
        ));
        let checkpoint = uninterrupted
            .encode_first_midnight(0)
            .expect("committed midnight custody");
        // This is a pre-change, independently captured V1 consumer wire, not
        // a fixture produced by the current serializer.  Its bytes must still
        // traverse the real Direct/RME restore before day-two continuation.
        let frozen_v1 = include_bytes!(
            "../../../../docs/work-packages/20261217-native-snow-restart-001/artifacts/legacy-v1/native-ground-checkpoint-v1-rme-midnight.json"
        );
        assert_eq!(
            format!("{:x}", sha2::Sha256::digest(frozen_v1)),
            "57181f46945a149578b43678532d3a3fc55c7ed2229f768c39c218480401623b"
        );
        let mut frozen_dto: DirectNativeMidnightCheckpointDto =
            serde_json::from_slice(checkpoint.as_bytes()).expect("current RME outer checkpoint");
        // The mechanical continuous-ingress control has a distinct physical
        // checkpoint.  Preserve the immutable V1 wire as a separate restore
        // input; it is not a golden serialization of this new forcing.
        assert!(!frozen_dto.consumer_checkpoint.is_empty());
        frozen_dto.consumer_checkpoint = frozen_v1.to_vec();
        let checkpoint = DirectNativeMidnightCheckpoint {
            bytes: serde_json::to_vec(&frozen_dto).expect("historical RME outer checkpoint"),
        };

        let mut uninterrupted_day_two = uninterrupted
            .seed_day_frame(0, 1)
            .expect("seed uninterrupted day two");
        uninterrupted_day_two.native_ground_day_input = template.native_ground_day_input.clone();
        shift_native_packet_day_origin(&mut uninterrupted_day_two, 1, 86_400.0, 25);
        check_midnight_callback(&mut uninterrupted_day_two);
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut uninterrupted_day_two,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .expect("uninterrupted day two");
        uninterrupted
            .commit_day_frame(&uninterrupted_day_two)
            .expect("commit uninterrupted day two");

        let (mut restored, _, restored_template) = native_direct_run_commit_then_seed_fixture();
        restored
            .restore_first_midnight(
                0,
                checkpoint.as_bytes(),
                &restored_template.percolation_inputs,
                &restored_template.subsurface_compute_inputs,
            )
            .expect("restore committed custody");
        let mut retry = restored
            .seed_day_frame(0, 1)
            .expect("seed restored day two");
        assert_eq!(retry.percolation_inputs, template.percolation_inputs);
        assert_eq!(
            retry.subsurface_compute_inputs,
            template.subsurface_compute_inputs
        );
        assert_midnight_growth_stress(&restored, &retry);
        retry.native_ground_day_input = restored_template.native_ground_day_input.clone();
        shift_native_packet_day_origin(&mut retry, 1, 86_400.0, 25);
        check_midnight_callback(&mut retry);
        let before_rejection = retry.clone();
        retry.percolation_inputs.layers[0].conductivity_m_s = f64::from_bits(
            retry.percolation_inputs.layers[0]
                .conductivity_m_s
                .to_bits()
                ^ 1,
        );
        retry.subsurface_compute_inputs.layers[0].conductivity_m_s =
            retry.percolation_inputs.layers[0].conductivity_m_s;
        let mut counters = DirectExecutionCounters::default();
        assert!(matches!(
            DirectFrameExecutor::run_day_spans_hydrology(&mut retry, &mut counters, None),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.qualified_hydraulic_references"
            })
        ));
        assert_eq!(counters, DirectExecutionCounters::default());
        assert_eq!(
            retry.native_ground_owner,
            before_rejection.native_ground_owner
        );

        retry = before_rejection;
        DirectFrameExecutor::run_day_spans_hydrology(&mut retry, &mut counters, None)
            .expect("retry after preflight rejection");
        assert_late_midnight_rollback(&mut restored, &retry);
        restored
            .commit_day_frame(&retry)
            .expect("commit restored day two");
        let restored_owner = restored.lanes[0]
            .native_ground_owner
            .as_ref()
            .expect("legacy V1 continuation owner");
        assert_eq!(
            restored_owner
                .consumer
                .last_identity()
                .expect("cursor")
                .interval_id,
            48
        );
        assert_eq!(
            restored.lanes[0]
                .native_daily_inventory
                .as_ref()
                .expect("inventory")
                .receipts
                .len(),
            24,
            "legacy V1 restore completes the supported continuation"
        );
    }

    const NATIVE_PRE_GROWTH_MEASUREMENT_WARMUPS: usize = 5;
    const NATIVE_PRE_GROWTH_MEASUREMENT_SAMPLES: usize = 11;
    const NATIVE_PRE_GROWTH_CLOCK_OVERHEAD_READS: usize = 10_000;

    fn native_pre_growth_thread_cpu_ns() -> u64 {
        std::fs::read_to_string("/proc/thread-self/schedstat")
            .expect(
                "Linux /proc/thread-self/schedstat must be available for this release observation",
            )
            .split_whitespace()
            .next()
            .expect("schedstat runtime field")
            .parse::<u64>()
            .expect("schedstat runtime is an unsigned nanosecond count")
    }

    fn native_pre_growth_median_ns(samples: &mut [u64]) -> u64 {
        samples.sort_unstable();
        samples[samples.len() / 2]
    }

    fn assert_native_pre_growth_completed_day(
        frame: &DirectRunFrame,
        day_one: &DirectDayFrame,
        day_two: &DirectDayFrame,
    ) {
        let inventory = day_one
            .native_daily_inventory
            .as_ref()
            .expect("completed native inventory");
        assert_eq!(
            inventory.receipts.len(),
            24,
            "one completed OFE-day has 24 receipts"
        );
        assert!(
            inventory
                .receipts
                .iter()
                .flat_map(|receipt| receipt.gross_edges.iter())
                .any(|edge| matches!(
                    edge,
                    crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalIngress { amount_m, .. }
                        | crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalEgress { amount_m, .. }
                        if *amount_m > 0.0
                )),
            "the measured completed day retains an actual positive gross edge"
        );
        let completed_owner = day_one
            .native_ground_owner
            .as_ref()
            .expect("completed owner");
        let seeded_owner = day_two.native_ground_owner.as_ref().expect("seeded owner");
        assert_eq!(
            seeded_owner.consumer.state(),
            completed_owner.consumer.state()
        );
        assert_eq!(
            seeded_owner.consumer.last_identity(),
            completed_owner.consumer.last_identity()
        );
        let sealed_ws = inventory.final_ws;
        assert_eq!(
            frame.lanes[0].plant_water_stress.to_bits(),
            sealed_ws.to_bits()
        );
        assert_eq!(
            day_two.annual_growth_inputs.water_stress.to_bits(),
            sealed_ws.to_bits()
        );
        assert_eq!(
            day_two.perennial_growth_inputs.water_stress.to_bits(),
            sealed_ws.to_bits()
        );
        assert_eq!(
            frame.lanes[0].native_daily_inventory.as_ref(),
            Some(inventory),
            "the measured commit retains the completed inventory"
        );
        let committed_owner = frame.lanes[0]
            .native_ground_owner
            .as_ref()
            .expect("committed owner");
        assert_eq!(
            committed_owner.consumer.state(),
            completed_owner.consumer.state()
        );
        assert_eq!(
            committed_owner.consumer.last_identity(),
            completed_owner.consumer.last_identity()
        );
        assert_eq!(
            day_two.native_daily_inventory,
            frame.lanes[0].native_daily_inventory
        );
    }

    /// Release-only, pre-growth integration observation. The measured span is
    /// actual 24-hour execution, lane commit, and next-day seeding only.
    #[test]
    #[ignore = "explicit release pre-growth integration observation only"]
    fn native_pre_growth_integrated_release_observation() {
        let release_build = !cfg!(debug_assertions);
        assert!(release_build, "release build required");

        let mut clock_cpu_ns = Vec::with_capacity(NATIVE_PRE_GROWTH_CLOCK_OVERHEAD_READS);
        let mut clock_wall_ns = Vec::with_capacity(NATIVE_PRE_GROWTH_CLOCK_OVERHEAD_READS);
        for _ in 0..NATIVE_PRE_GROWTH_CLOCK_OVERHEAD_READS {
            let cpu_start = native_pre_growth_thread_cpu_ns();
            let wall_start = std::time::Instant::now();
            let wall_elapsed = wall_start.elapsed();
            let cpu_elapsed = native_pre_growth_thread_cpu_ns() - cpu_start;
            clock_cpu_ns.push(cpu_elapsed);
            clock_wall_ns
                .push(u64::try_from(wall_elapsed.as_nanos()).expect("clock overhead fits u64"));
        }
        println!(
            "native_pre_growth_clock_overhead reads={} cpu_median_ns={} wall_median_ns={} cpu_scope=linux_thread_schedstat wall_scope=Instant",
            NATIVE_PRE_GROWTH_CLOCK_OVERHEAD_READS,
            native_pre_growth_median_ns(&mut clock_cpu_ns),
            native_pre_growth_median_ns(&mut clock_wall_ns),
        );

        for _ in 0..NATIVE_PRE_GROWTH_MEASUREMENT_WARMUPS {
            let (mut frame, mut day_one, _) = native_direct_run_commit_then_seed_fixture();
            (frame, day_one) = std::hint::black_box((frame, day_one));
            DirectFrameExecutor::run_day_spans_hydrology(
                &mut day_one,
                &mut DirectExecutionCounters::default(),
                None,
            )
            .expect("warmup actual 24-hour execution");
            frame
                .commit_day_frame(&day_one)
                .expect("warmup actual lane commit");
            let day_two = frame
                .seed_day_frame(0, 1)
                .expect("warmup actual next-day seed");
            assert_native_pre_growth_completed_day(&frame, &day_one, &day_two);
            std::hint::black_box((frame, day_one, day_two));
        }

        for sample in 0..NATIVE_PRE_GROWTH_MEASUREMENT_SAMPLES {
            // Fixture construction and output remain outside the measured span.
            let (mut frame, mut day_one, _) = native_direct_run_commit_then_seed_fixture();
            (frame, day_one) = std::hint::black_box((frame, day_one));
            let cpu_start = native_pre_growth_thread_cpu_ns();
            let wall_start = std::time::Instant::now();
            DirectFrameExecutor::run_day_spans_hydrology(
                &mut day_one,
                &mut DirectExecutionCounters::default(),
                None,
            )
            .expect("measured actual 24-hour execution");
            frame
                .commit_day_frame(&day_one)
                .expect("measured actual lane commit");
            let day_two = frame
                .seed_day_frame(0, 1)
                .expect("measured actual next-day seed");
            let wall_ns = u64::try_from(wall_start.elapsed().as_nanos())
                .expect("measurement wall duration fits u64");
            let cpu_ns = native_pre_growth_thread_cpu_ns() - cpu_start;

            assert_native_pre_growth_completed_day(&frame, &day_one, &day_two);
            println!(
                "native_pre_growth_sample sample={sample} completed_ofe_days=1 cpu_ns={cpu_ns} wall_ns={wall_ns} cpu_us_floor_per_completed_ofe_day={} wall_us_floor_per_completed_ofe_day={} cpu_sample_within_500us={} reference_targets_us=750,1500,2500",
                cpu_ns / 1_000,
                wall_ns / 1_000,
                cpu_ns <= 500_000,
            );
            std::hint::black_box((frame, day_one, day_two));
        }
    }

    #[test]
    fn malformed_daily_receipt_rejects_lane_commit_without_mutation() {
        let identity = DirectRunIdentity::new(91, 501, 1, 1).expect("identity");
        let lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("lane");
        let column = DirectNativeGroundInitialColumn {
            source_id: "qualified-native-source".to_string(),
            provider_id: "qualified-provider".to_string(),
            tile_id: "qualified-tile".to_string(),
            area_id: "qualified-area".to_string(),
            parameters: native_parameters(),
            state: native_state(),
        };
        let mut frame = DirectRunFrame::from_typed_inputs_with_native(
            DirectRunConstructorInputs::new(identity, vec![lane]),
            vec![Some(Box::new(column))],
        )
        .expect("native frame");
        let template = native_day_with_packet(0, 1);
        let mut day = frame.seed_day_frame(0, 0).expect("seed day");
        day.percolation_inputs = template.percolation_inputs.clone();
        day.subsurface_compute_inputs = template.subsurface_compute_inputs.clone();
        day.native_ground_day_input = template.native_ground_day_input.clone();
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut day,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .expect("native candidate");
        day.native_daily_inventory
            .as_mut()
            .expect("inventory")
            .receipts[0]
            .completed
            .thermal
            .receipt
            .q_lw += 1.0;
        let before = frame.clone();
        let error = frame
            .commit_day_frame(&day)
            .expect_err("malformed receipt rejects");
        assert!(matches!(
            error,
            DirectRuntimeError::NativeGroundAdmission(crate::NativeGroundError::Conservation(
                "native ground uncancelled closure"
            ))
        ));
        assert_eq!(frame, before, "late daily failure must be fully atomic");
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "The atomic custody matrix keeps each tampered completed-day control beside its unchanged-lane assertion."
    )]
    fn native_commit_rejects_foreign_owner_source_and_missing_cursor_atomically() {
        let identity = DirectRunIdentity::new(91, 501, 1, 2).expect("identity");
        let lane = DirectLaneConstructorInputs::from_topology(0, 1, 2).expect("lane");
        let column = DirectNativeGroundInitialColumn {
            source_id: "qualified-native-source".to_string(),
            provider_id: "qualified-provider".to_string(),
            tile_id: "qualified-tile".to_string(),
            area_id: "qualified-area".to_string(),
            parameters: native_parameters(),
            state: native_state(),
        };
        let mut frame = DirectRunFrame::from_typed_inputs_with_native(
            DirectRunConstructorInputs::new(identity, vec![lane]),
            vec![Some(Box::new(column))],
        )
        .expect("native frame");
        let template = native_day_with_packet(0, 1);
        let mut completed = frame.seed_day_frame(0, 0).expect("seed day");
        completed.percolation_inputs = template.percolation_inputs.clone();
        completed.subsurface_compute_inputs = template.subsurface_compute_inputs.clone();
        completed.native_ground_day_input = template.native_ground_day_input.clone();
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut completed,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .expect("actual completed candidate");
        assert!(
            completed
                .native_daily_inventory
                .as_ref()
                .expect("inventory")
                .generic_cold_interval_ids
                .is_empty(),
            "V1 retains an empty V2 auxiliary lineage inventory"
        );

        let before = frame.clone();
        let mut packet_rain = completed.clone();
        packet_rain
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .rain_receipts[0]
            .receiver_lineage = "post-execution-rain-tamper".to_string();
        assert!(matches!(
            frame.commit_day_frame(&packet_rain),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.receipt_identity"
            })
        ));
        assert_eq!(frame, before);
        // V1 has no V2 auxiliary custody: any nonempty V2 ID set fails at
        // the explicit mode boundary, while owner-history tampering reaches
        // the successor-lineage guard. Every rejection remains atomic.
        for (auxiliary_ids, owner_ids, field, label) in [
            (
                vec![1_000_000],
                vec![],
                "native_daily_inventory.v1_cold_custody",
                "missing auxiliary",
            ),
            (
                vec![1_000_001],
                vec![1_000_000],
                "native_daily_inventory.v1_cold_custody",
                "foreign auxiliary",
            ),
            (
                vec![1_000_000, 1_000_000],
                vec![1_000_000],
                "native_daily_inventory.v1_cold_custody",
                "duplicate auxiliary",
            ),
            (
                vec![1],
                vec![],
                "native_daily_inventory.v1_cold_custody",
                "request-alias auxiliary",
            ),
            (
                vec![],
                vec![1_000_000],
                "native_daily_inventory.interval_lineage",
                "owner-set auxiliary",
            ),
        ] {
            let mut auxiliary_tamper = completed.clone();
            auxiliary_tamper
                .native_daily_inventory
                .as_mut()
                .expect("inventory")
                .generic_cold_interval_ids = auxiliary_ids.into_boxed_slice();
            for interval_id in owner_ids {
                test_insert_consumed_interval(&mut auxiliary_tamper, interval_id);
            }
            assert!(
                matches!(
                    frame.commit_day_frame(&auxiliary_tamper),
                    Err(DirectRuntimeError::DirectDomainViolation {
                        field: actual
                    }) if actual == field
                ),
                "{label}"
            );
            assert_eq!(frame, before, "{label} rejection is atomic");
        }
        let mut packet_root = completed.clone();
        packet_root
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .root_demand
            .source_lineage = "post-execution-root-tamper".to_string();
        assert!(matches!(
            frame.commit_day_frame(&packet_root),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.receipt_identity"
            })
        ));
        assert_eq!(frame, before);
        let mut packet_wb14 = completed.clone();
        packet_wb14
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .wb14
            .receiver_lineage = "post-execution-wb14-tamper".to_string();
        assert!(matches!(
            frame.commit_day_frame(&packet_wb14),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.receipt_identity"
            })
        ));
        assert_eq!(frame, before);
        let mut late_static = completed.clone();
        late_static
            .native_daily_inventory
            .as_mut()
            .expect("inventory")
            .receipts[23]
            .hydraulic_audit
            .percolation
            .layers[0]
            .conductivity_m_s = 9.0e-6;
        assert!(matches!(
            frame.commit_day_frame(&late_static),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.receipt_identity"
            })
        ));
        assert_eq!(frame, before);
        let mut packet_clock = completed.clone();
        let packet = packet_clock
            .native_ground_day_input
            .as_mut()
            .expect("packet");
        packet.identity.end =
            openwepp_unit_boundary::ElapsedTimeSeconds::try_new(86_401.0).expect("clock");
        packet.wb14.identity = packet.identity.clone();
        packet.root_demand.identity = packet.identity.clone();
        assert!(matches!(
            frame.commit_day_frame(&packet_clock),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.identity_clock"
            })
        ));
        assert_eq!(frame, before);
        let mut packet_day_index = completed.clone();
        let packet = packet_day_index
            .native_ground_day_input
            .as_mut()
            .expect("packet");
        packet.identity.day_index = 1;
        packet.wb14.identity = packet.identity.clone();
        packet.root_demand.identity = packet.identity.clone();
        assert!(matches!(
            frame.commit_day_frame(&packet_day_index),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.immutable_binding"
            })
        ));
        assert_eq!(frame, before);
        let mut foreign = completed.clone();
        foreign
            .native_ground_owner
            .as_mut()
            .expect("owner")
            .binding
            .source_id = "foreign-same-state-source".to_string();
        assert!(matches!(
            frame.commit_day_frame(&foreign),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.prior_owner"
            })
        ));
        assert_eq!(frame, before);

        let mut wrong_source = completed.clone();
        wrong_source
            .native_daily_inventory
            .as_mut()
            .expect("inventory")
            .receipts[0]
            .completed
            .source
            .source_id = "wrong-source".to_string();
        assert!(matches!(
            frame.commit_day_frame(&wrong_source),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.receipt_identity"
            })
        ));
        assert_eq!(frame, before);

        let mut wrong_day = completed.clone();
        wrong_day
            .native_daily_inventory
            .as_mut()
            .expect("inventory")
            .receipts[0]
            .completed
            .source
            .day_index = 99;
        assert!(matches!(
            frame.commit_day_frame(&wrong_day),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.receipt_identity"
            })
        ));
        assert_eq!(frame, before);

        let mut wrong_hour = completed.clone();
        wrong_hour
            .native_daily_inventory
            .as_mut()
            .expect("inventory")
            .receipts[0]
            .completed
            .hour_index = 1;
        assert!(matches!(
            frame.commit_day_frame(&wrong_hour),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.receipt_identity"
            })
        ));
        assert_eq!(frame, before);

        let mut missing_cursor = completed.clone();
        let owner = missing_cursor.native_ground_owner.as_mut().expect("owner");
        *owner.consumer = NativeGroundConsumer::new(
            owner.consumer.soil_parameters().clone(),
            owner.consumer.state().clone(),
        )
        .expect("fresh same-state consumer");
        assert!(matches!(
            frame.commit_day_frame(&missing_cursor),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.interval_lineage"
            })
        ));
        assert_eq!(frame, before);

        frame
            .commit_day_frame(&completed)
            .expect("valid day-one commit");
        let mut chained = frame.seed_day_frame(0, 1).expect("seed day two");
        chained.percolation_inputs = template.percolation_inputs.clone();
        chained.subsurface_compute_inputs = template.subsurface_compute_inputs.clone();
        chained.native_ground_day_input = template.native_ground_day_input.clone();
        shift_native_packet_day_origin(&mut chained, 1, 86_400.0, 25);
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut chained,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .expect("valid chained candidate");
        let committed_before_negative = frame.clone();
        for first_interval_id in [24, 26] {
            let mut discontinuous = chained.clone();
            discontinuous
                .native_ground_day_input
                .as_mut()
                .expect("packet")
                .requests[0]
                .interval
                .interval_id = first_interval_id;
            discontinuous
                .native_daily_inventory
                .as_mut()
                .expect("inventory")
                .receipts[0]
                .request
                .interval
                .interval_id = first_interval_id;
            discontinuous
                .native_daily_inventory
                .as_mut()
                .expect("inventory")
                .receipts[0]
                .completed
                .request
                .interval
                .interval_id = first_interval_id;
            assert!(matches!(
                frame.commit_day_frame(&discontinuous),
                Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.interval_lineage"
                })
            ));
            assert_eq!(
                frame, committed_before_negative,
                "replay/gap commit is atomic"
            );
        }
        for tamper in [
            |checkpoint: &mut serde_json::Value| {
                checkpoint["consumed_interval_ids"]
                    .as_array_mut()
                    .expect("history")
                    .retain(|id| id.as_u64() != Some(30));
            },
            |checkpoint: &mut serde_json::Value| {
                checkpoint["consumed_interval_ids"]
                    .as_array_mut()
                    .expect("history")
                    .push(serde_json::json!(99_999));
            },
        ] as [fn(&mut serde_json::Value); 2]
        {
            let mut lineage_tamper = chained.clone();
            let owner = lineage_tamper.native_ground_owner.as_mut().expect("owner");
            let parameters = owner.consumer.soil_parameters().clone();
            let mut checkpoint: serde_json::Value = serde_json::from_slice(
                &owner
                    .consumer
                    .serialize_checkpoint()
                    .expect("serialized consumer"),
            )
            .expect("consumer checkpoint JSON");
            tamper(&mut checkpoint);
            *owner.consumer = NativeGroundConsumer::restore_checkpoint(
                parameters,
                &serde_json::to_vec(&checkpoint).expect("consumer checkpoint bytes"),
            )
            .expect("same final state/cursor with tampered history");
            assert!(matches!(
                frame.commit_day_frame(&lineage_tamper),
                Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.interval_lineage"
                })
            ));
            assert_eq!(frame, committed_before_negative, "history tamper is atomic");
        }
        let mut wrong_final_clock = chained;
        let owner = wrong_final_clock
            .native_ground_owner
            .as_mut()
            .expect("owner");
        let parameters = owner.consumer.soil_parameters().clone();
        let mut checkpoint: serde_json::Value = serde_json::from_slice(
            &owner
                .consumer
                .serialize_checkpoint()
                .expect("serialized consumer"),
        )
        .expect("consumer checkpoint JSON");
        checkpoint["last_end_time_s"] = serde_json::json!(172_801.0);
        *owner.consumer = crate::NativeGroundConsumer::restore_checkpoint(
            parameters,
            &serde_json::to_vec(&checkpoint).expect("consumer checkpoint bytes"),
        )
        .expect("standalone consumer clock checkpoint");
        assert!(matches!(
            frame.commit_day_frame(&wrong_final_clock),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.final_cursor"
            })
        ));
        assert_eq!(
            frame, committed_before_negative,
            "final-clock commit is atomic"
        );
    }

    #[test]
    fn chained_native_candidates_preserve_prior_owner_clock_not_lane_commit_or_restart() {
        let mut day_one = native_day_with_packet(0, 2);
        let mut counters = DirectExecutionCounters::default();
        DirectFrameExecutor::run_day_spans_hydrology(&mut day_one, &mut counters, None)
            .expect("first candidate");
        let mut day_two = native_day_with_packet(1, 2);
        shift_native_packet_day_origin(&mut day_two, 1, 86_400.0, 25);
        *day_two
            .native_ground_owner
            .as_mut()
            .expect("second owner")
            .consumer = day_one
            .native_ground_owner
            .as_ref()
            .expect("first owner")
            .consumer
            .as_ref()
            .clone();
        DirectFrameExecutor::run_day_spans_hydrology(&mut day_two, &mut counters, None)
            .expect("second candidate retains prior owner cursor");
        assert_eq!(
            day_two
                .native_daily_inventory
                .as_ref()
                .expect("inventory")
                .receipts[0]
                .completed
                .request
                .interval
                .interval_id,
            25
        );
        assert_eq!(
            day_two
                .native_ground_owner
                .as_ref()
                .expect("second owner")
                .consumer
                .last_identity()
                .expect("second day cursor")
                .interval_id,
            48
        );
        // This exercises explicit owner transfer between isolated candidates;
        // it is not evidence of a lane.commit_day/public restart path.
    }

    #[test]
    fn actual_native_seal_rejects_mixed_embedded_planner_and_capability() {
        let day = native_day_with_packet(0, 1);
        let packet = day.native_ground_day_input.as_ref().expect("packet");
        let consumer = day
            .native_ground_owner
            .as_ref()
            .expect("owner")
            .consumer
            .as_ref()
            .clone();
        let source = crate::native_ground::NativeGroundDirectSourceIdentity {
            source_id: packet.identity.source_id.clone(),
            tile_id: packet.identity.tile_id.clone(),
            day_index: packet.identity.day_index,
        };
        let make_actual = |consumer: crate::NativeGroundConsumer| {
            let planner = consumer
                .propose_direct_hourly(
                    &packet.requests[0],
                    &packet.rain_receipts[0],
                    source.clone(),
                )
                .expect("proposal")
                .into_hydraulic_planner(
                    packet.identity.start.as_seconds(),
                    packet.identity.end.as_seconds(),
                    0,
                    day.lane_index,
                )
                .expect("planner");
            let hydraulic = NativeDirectHydraulicHour {
                planner,
                percolation: day.percolation_inputs.clone(),
                subsurface: day.subsurface_compute_inputs.clone(),
                root_demand: packet.root_demand.clone(),
                depths_m: day
                    .percolation_inputs
                    .layers
                    .iter()
                    .map(|layer| layer.depth_m)
                    .collect(),
                porosities: day
                    .percolation_inputs
                    .layers
                    .iter()
                    .map(|layer| layer.porosity)
                    .collect(),
                residuals_m: day
                    .percolation_inputs
                    .layers
                    .iter()
                    .map(|layer| layer.residual_theta * layer.depth_m)
                    .collect(),
                field_capacities_m: day
                    .percolation_inputs
                    .layers
                    .iter()
                    .map(|layer| layer.field_capacity_m)
                    .collect(),
                wb14: packet.wb14.clone(),
            };
            let mut tail = crate::direct_runtime::subsurface::NativeDrainageLateralRun::new(
                day.subsurface_compute_inputs.layers.len(),
            )
            .expect("tail");
            hydraulic
                .advance_and_seal(
                    WaterDepthMeters::try_new(0.0).expect("zero ingress"),
                    AreaEnergy::try_new(0.0).expect("zero ingress H"),
                    &mut tail,
                )
                .expect("actual seal")
        };
        let mut actual_a = make_actual(consumer.clone());
        let mut actual_b = make_actual(consumer.clone());
        std::mem::swap(&mut actual_a.carrier.planner, &mut actual_b.carrier.planner);
        assert!(matches!(
            actual_a.carrier.finish(),
            Err(DirectRuntimeError::NativeGroundAdmission(
                crate::NativeGroundError::Invalid("native Direct sealed carrier")
            ))
        ));

        let actual_a = make_actual(consumer.clone());
        let actual_b = make_actual(consumer);
        assert!(actual_a.carrier.finish().is_ok(), "matching A completion");
        assert!(actual_b.carrier.finish().is_ok(), "matching B completion");
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "The receipt reconstruction retains every independently checked transport operand."
    )]
    fn native_hydraulic_export_is_carried_into_the_next_native_hour() {
        let mut day = native_day_with_packet(0, 1);
        let wet = project_native_ground_mass_temperature_seed(
            &native_parameters(),
            &NativeGroundMassTemperatureSeed {
                litter_total_water: AreaMass::try_new(0.0).expect("dry litter"),
                litter_temperature: TemperatureKelvin::try_new(280.0).expect("litter temperature"),
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: vec![AreaMass::try_new(35.0).expect("wet mass")],
                soil_temperature: vec![
                    TemperatureKelvin::try_new(280.0).expect("soil temperature"),
                ],
            },
        )
        .expect("canonical warm seed");
        let thermal_only =
            NativeGroundConsumer::new(native_parameters(), wet.clone()).expect("consumer");
        let initial_thermal_prestate = thermal_only.state().clone();
        *day.native_ground_owner.as_mut().expect("owner").consumer =
            NativeGroundConsumer::new(native_parameters(), wet).expect("consumer");
        for request in &mut day
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .requests
        {
            request.forcing.boundary_temperature =
                TemperatureKelvin::try_new(280.0).expect("boundary temperature");
            request.forcing.specific_humidity_kg_kg = 0.001;
            request.forcing.lw_down_w_m2 = 348.532_965_888;
        }
        for rain in &mut day
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .rain_receipts
        {
            *rain = NativeGroundHourlyRainReceipt {
                mass: AreaMass::try_new(10.0).expect("rain mass"),
                enthalpy: AreaEnergy::try_new(10.0 * 333_600.0).expect("rain enthalpy"),
                temperature: TemperatureKelvin::try_new(273.15).expect("rain temperature"),
                receiver_lineage: "qualified-rain-receipt".to_string(),
            };
        }
        day.native_ground_day_input
            .as_mut()
            .expect("packet")
            .wb14
            .storage_capacity = WaterDepthMeters::try_new(0.0001).expect("small WB14 storage");
        let packet = day.native_ground_day_input.as_ref().expect("packet");
        let mut thermal = thermal_only;
        for (request, rain) in packet.requests.iter().zip(&packet.rain_receipts) {
            let pending = thermal
                .propose_direct_hourly(
                    request,
                    rain,
                    crate::native_ground::NativeGroundDirectSourceIdentity {
                        source_id: "test-source".to_string(),
                        tile_id: "test-tile".to_string(),
                        day_index: 0,
                    },
                )
                .expect("thermal");
            let plan = pending.bind_thermal_reference_plan().expect("thermal plan");
            thermal = pending.finish(plan).expect("thermal-only completion").0;
        }
        let thermal_mass = thermal.state().soil[0].total_water.as_kg_m2();
        let mut counters = DirectExecutionCounters::default();
        DirectFrameExecutor::run_day_spans_hydrology(&mut day, &mut counters, None)
            .expect("candidate");
        assert!(
            day.publication.drainage_m > 0.0,
            "fixture has positive hydraulic export"
        );
        let actual_mass = day
            .native_ground_owner
            .as_ref()
            .expect("owner")
            .consumer
            .state()
            .soil[0]
            .total_water
            .as_kg_m2();
        assert_ne!(
            actual_mass.to_bits(),
            thermal_mass.to_bits(),
            "sealed hydraulic export must be carried by caloric transport"
        );
        assert_eq!(
            day.native_daily_inventory
                .as_ref()
                .expect("inventory")
                .receipts
                .len(),
            24
        );
        let mut positive_ingress = false;
        let mut positive_plant_hours = Vec::new();
        let mut positive_runoff = false;
        for (hour, receipt) in day
            .native_daily_inventory
            .as_ref()
            .expect("inventory")
            .receipts
            .iter()
            .enumerate()
        {
            assert_eq!(
                receipt.request,
                day.native_ground_day_input
                    .as_ref()
                    .expect("packet")
                    .requests[hour]
            );
            assert_eq!(receipt.request.interval.interval_id, (hour + 1) as u64);
            assert_eq!(
                receipt.request.start_time_s.to_bits(),
                (f64::from(u32::try_from(hour).expect("hour fits u32")) * 3600.0).to_bits()
            );
            assert_eq!(receipt.request.duration_s.to_bits(), 3600.0_f64.to_bits());
            assert_eq!(receipt.request.interval.provider_id, "qualified-provider");
            assert_eq!(receipt.request.interval.area_id, "qualified-area");
            if hour > 0 {
                assert_eq!(
                    receipt.thermal_prestate,
                    day.native_daily_inventory
                        .as_ref()
                        .expect("inventory")
                        .receipts[hour - 1]
                        .completed
                        .transport
                        .poststate,
                    "hour {hour} thermal prestate follows the prior caloric poststate"
                );
            }
            if hour == 0 {
                assert_eq!(receipt.thermal_prestate, initial_thermal_prestate);
            }
            assert_eq!(
                receipt.gross_edges.len(),
                receipt.completed.transport.edge_receipts.len()
            );
            let ingress_h = receipt
                .completed
                .transport
                .edge_receipts
                .iter()
                .filter_map(|edge| match &edge.transfer {
                    crate::NativeGroundLiquidTransfer::ExternalIngress { .. } => {
                        positive_ingress |= edge.mass.as_kg_m2() > 0.0;
                        Some(edge.enthalpy.as_j_m2())
                    }
                    _ => None,
                })
                .sum::<f64>();
            assert!(
                (ingress_h - receipt.wb14_ingress_energy.as_j_m2()).abs()
                    <= 1e-6
                        + 1e-8 * (ingress_h.abs() + receipt.wb14_ingress_energy.as_j_m2().abs())
            );
            let floor_m = receipt.completed.thermal.receipt.ledger.drain_mass_out;
            let floor_h = receipt.completed.thermal.receipt.ledger.drain_energy_out;
            let wb_m = receipt.wb14_ingress_mass.as_kg_m2() + receipt.wb14_runoff_mass.as_kg_m2();
            let wb_h = receipt.wb14_ingress_energy.as_j_m2() + receipt.wb14_runoff_energy.as_j_m2();
            assert_eq!(
                receipt.wb14_ingress_mass.as_kg_m2().to_bits(),
                (receipt.wb14_infiltration_mass.as_kg_m2()
                    + receipt.wb14_retention_mass.as_kg_m2())
                .to_bits(),
                "WB14 ingress M retains its separate infiltration and retention receipts"
            );
            assert_eq!(
                receipt.wb14_ingress_energy.as_j_m2().to_bits(),
                (receipt.wb14_infiltration_energy.as_j_m2()
                    + receipt.wb14_retention_energy.as_j_m2())
                .to_bits(),
                "WB14 ingress H retains its separate infiltration and retention receipts"
            );
            positive_runoff |= receipt.wb14_runoff_mass.as_kg_m2() > 0.0
                && receipt.wb14_runoff_energy.as_j_m2() > 0.0;
            assert!((floor_m - wb_m).abs() <= 1e-9 + 1e-8 * (floor_m.abs() + wb_m.abs()));
            assert!((floor_h - wb_h).abs() <= 1e-6 + 1e-8 * (floor_h.abs() + wb_h.abs()));
            let pre = &receipt.completed.thermal.poststate;
            let post = &receipt.completed.transport.poststate;
            let mut mass = pre
                .soil
                .iter()
                .map(|layer| layer.total_water.as_kg_m2())
                .collect::<Vec<_>>();
            let mut energy = pre
                .soil
                .iter()
                .map(|layer| layer.enthalpy.as_j_m2())
                .collect::<Vec<_>>();
            for (source, transported) in receipt
                .gross_edges
                .iter()
                .zip(&receipt.completed.transport.edge_receipts)
            {
                assert_eq!(transported.mass.as_kg_m2().to_bits(), match source {
                    crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalIngress { amount_m, .. }
                    | crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::Internal { amount_m, .. }
                    | crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalEgress { amount_m, .. } => (amount_m * 1000.0).to_bits(),
                });
                match (source, &transported.transfer) {
                    (
                        crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalIngress { receiver_layer, .. },
                        crate::NativeGroundLiquidTransfer::ExternalIngress { donor_lineage, receiver_layer: transport_receiver, .. },
                    ) => {
                        assert_eq!(receiver_layer, transport_receiver);
                        assert_eq!(donor_lineage, "native-wb14-ingress");
                        assert!(transported.donor_debit_mass.is_none() && transported.donor_debit_enthalpy.is_none());
                        assert_eq!(transported.receiver_credit_mass.as_ref().expect("ingress credit"), &transported.mass);
                        assert_eq!(transported.receiver_credit_enthalpy.as_ref().expect("ingress H credit"), &transported.enthalpy);
                    }
                    (
                        crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::Internal { donor_layer, receiver_layer, .. },
                        crate::NativeGroundLiquidTransfer::Internal { donor_layer: transport_donor, receiver_layer: transport_receiver, .. },
                    ) => {
                        assert_eq!(donor_layer, transport_donor);
                        assert_eq!(receiver_layer, transport_receiver);
                        assert_eq!(transported.donor_debit_mass.as_ref().expect("internal debit"), &transported.mass);
                        assert_eq!(transported.receiver_credit_mass.as_ref().expect("internal credit"), &transported.mass);
                        assert_eq!(transported.donor_debit_enthalpy.as_ref().expect("internal H debit"), &transported.enthalpy);
                        assert_eq!(transported.receiver_credit_enthalpy.as_ref().expect("internal H credit"), &transported.enthalpy);
                    }
                    (
                        crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalEgress { donor_layer, sink, amount_m },
                        crate::NativeGroundLiquidTransfer::ExternalEgress { donor_layer: transport_donor, receiver_lineage, .. },
                    ) => {
                        assert_eq!(donor_layer, transport_donor);
                        assert_eq!(receiver_lineage, &format!("native-hydraulic-{sink:?}"));
                        if matches!(sink, crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::Plant)
                            && *amount_m > 0.0
                        {
                            positive_plant_hours.push(receipt.completed.hour_index);
                        }
                        assert!(transported.receiver_credit_mass.is_none() && transported.receiver_credit_enthalpy.is_none());
                        assert_eq!(transported.donor_debit_mass.as_ref().expect("egress debit"), &transported.mass);
                        assert_eq!(transported.donor_debit_enthalpy.as_ref().expect("egress H debit"), &transported.enthalpy);
                    }
                    _ => panic!("source/transport edge variant mismatch"),
                }
                match &transported.transfer {
                    crate::NativeGroundLiquidTransfer::ExternalIngress {
                        receiver_layer, ..
                    } => {
                        mass[*receiver_layer] += transported
                            .receiver_credit_mass
                            .as_ref()
                            .expect("ingress credit")
                            .as_kg_m2();
                        energy[*receiver_layer] += transported
                            .receiver_credit_enthalpy
                            .as_ref()
                            .expect("ingress H credit")
                            .as_j_m2();
                    }
                    crate::NativeGroundLiquidTransfer::Internal {
                        donor_layer,
                        receiver_layer,
                        ..
                    } => {
                        mass[*donor_layer] -= transported
                            .donor_debit_mass
                            .as_ref()
                            .expect("internal debit")
                            .as_kg_m2();
                        energy[*donor_layer] -= transported
                            .donor_debit_enthalpy
                            .as_ref()
                            .expect("internal H debit")
                            .as_j_m2();
                        mass[*receiver_layer] += transported
                            .receiver_credit_mass
                            .as_ref()
                            .expect("internal credit")
                            .as_kg_m2();
                        energy[*receiver_layer] += transported
                            .receiver_credit_enthalpy
                            .as_ref()
                            .expect("internal H credit")
                            .as_j_m2();
                    }
                    crate::NativeGroundLiquidTransfer::ExternalEgress { donor_layer, .. } => {
                        mass[*donor_layer] -= transported
                            .donor_debit_mass
                            .as_ref()
                            .expect("egress debit")
                            .as_kg_m2();
                        energy[*donor_layer] -= transported
                            .donor_debit_enthalpy
                            .as_ref()
                            .expect("egress H debit")
                            .as_j_m2();
                    }
                }
            }
            for layer in 0..mass.len() {
                assert!(
                    (mass[layer] - post.soil[layer].total_water.as_kg_m2()).abs()
                        <= receipt.completed.transport.closure.layer_mass_tolerances[layer]
                );
                assert!(
                    (energy[layer] - post.soil[layer].enthalpy.as_j_m2()).abs()
                        <= receipt.completed.transport.closure.layer_energy_tolerances[layer]
                );
            }
            assert!(
                (mass.iter().sum::<f64>()
                    - post
                        .soil
                        .iter()
                        .map(|layer| layer.total_water.as_kg_m2())
                        .sum::<f64>())
                .abs()
                    <= receipt.completed.transport.closure.mass_tolerance
            );
            assert!(
                (energy.iter().sum::<f64>()
                    - post
                        .soil
                        .iter()
                        .map(|layer| layer.enthalpy.as_j_m2())
                        .sum::<f64>())
                .abs()
                    <= receipt.completed.transport.closure.energy_tolerance
            );
        }
        assert!(positive_ingress, "actual WB14 ingress is positive");
        assert_eq!(
            positive_plant_hours,
            vec![23],
            "actual positive plant edges are possible only at the hour-23 SWU stage"
        );
        assert!(positive_runoff, "actual WB14 runoff M/H is positive");

        let parameters = day
            .native_ground_owner
            .as_ref()
            .expect("owner")
            .consumer
            .soil_parameters()
            .clone();
        let inventory = day.native_daily_inventory.as_ref().expect("inventory");
        let mut compensating = (**inventory).clone();
        let mut changed_ingress = false;
        let mut changed_plant = false;
        for receipt in &mut compensating.receipts {
            for edge in &mut receipt.gross_edges {
                match edge {
                    crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalIngress { amount_m, .. }
                        if !changed_ingress => { *amount_m += 0.001; changed_ingress = true; }
                    crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalEgress { amount_m, sink: crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::Plant, .. }
                        if !changed_plant => { *amount_m += 0.001; changed_plant = true; }
                    _ => {}
                }
            }
        }
        assert!(changed_ingress && changed_plant);
        assert!(matches!(
            compensating.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.gross_edge_parity"
            })
        ));
        let mut plant_pair = (**inventory).clone();
        let plant_receipt = plant_pair.receipts.iter_mut().find_map(|receipt| receipt.completed.transport.edge_receipts.iter_mut().find(|edge| matches!(edge.transfer, crate::NativeGroundLiquidTransfer::ExternalEgress { receiver_lineage: ref lineage, .. } if lineage == "native-hydraulic-Plant"))).expect("positive plant receipt");
        plant_receipt.donor_debit_mass = Some(
            AreaMass::try_new(plant_receipt.mass.as_kg_m2() + 0.001).expect("tampered plant debit"),
        );
        assert!(matches!(
            plant_pair.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.gross_edge_parity"
            })
        ));
        let mut bad_index = (**inventory).clone();
        let ingress = bad_index
            .receipts
            .iter_mut()
            .find_map(|receipt| {
                receipt
                    .completed
                    .transport
                    .edge_receipts
                    .iter_mut()
                    .find(|edge| {
                        matches!(
                            edge.transfer,
                            crate::NativeGroundLiquidTransfer::ExternalIngress { .. }
                        )
                    })
            })
            .expect("ingress receipt");
        if let crate::NativeGroundLiquidTransfer::ExternalIngress { receiver_layer, .. } =
            &mut ingress.transfer
        {
            *receiver_layer = usize::MAX;
        }
        assert!(matches!(
            bad_index.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.transport_edge_index"
            })
        ));
        let mut bad_donor = (**inventory).clone();
        let egress = bad_donor
            .receipts
            .iter_mut()
            .find_map(|receipt| {
                receipt
                    .completed
                    .transport
                    .edge_receipts
                    .iter_mut()
                    .find(|edge| {
                        matches!(
                            edge.transfer,
                            crate::NativeGroundLiquidTransfer::ExternalEgress { .. }
                        )
                    })
            })
            .expect("egress receipt");
        if let crate::NativeGroundLiquidTransfer::ExternalEgress { donor_layer, .. } =
            &mut egress.transfer
        {
            *donor_layer = usize::MAX;
        }
        assert!(matches!(
            bad_donor.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.transport_edge_index"
            })
        ));
        let mut bad_freeze = (**inventory).clone();
        bad_freeze.receipts[0]
            .completed
            .transport
            .soil_freeze
            .clear();
        assert!(matches!(
            bad_freeze.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.transport_layers"
            })
        ));
        let mut bad_melt = (**inventory).clone();
        bad_melt.receipts[0].completed.transport.soil_melt.clear();
        assert!(matches!(
            bad_melt.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.transport_layers"
            })
        ));
        let mut bad_ingress_payload = (**inventory).clone();
        let ingress_payload = bad_ingress_payload
            .receipts
            .iter_mut()
            .find_map(|receipt| {
                receipt
                    .completed
                    .transport
                    .edge_receipts
                    .iter_mut()
                    .find(|edge| {
                        matches!(
                            edge.transfer,
                            crate::NativeGroundLiquidTransfer::ExternalIngress { .. }
                        )
                    })
            })
            .expect("ingress payload");
        if let crate::NativeGroundLiquidTransfer::ExternalIngress { mass, .. } =
            &mut ingress_payload.transfer
        {
            *mass = AreaMass::try_new(mass.as_kg_m2() + 0.001).expect("tampered transfer mass");
        }
        assert!(
            bad_ingress_payload
                .reconstruct_daily_closure(&parameters)
                .is_err()
        );
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "The candidate, receipt, tamper, and lane-commit assertions are one custody regression."
    )]
    fn native_two_layer_day_carries_positive_internal_percolation_into_receipt_and_commit() {
        let identity = DirectRunIdentity::new(91, 501, 1, 1).expect("identity");
        let lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("lane");
        let template = native_two_layer_day_with_continuous_rain(0, 1);
        let initial_owner = template
            .native_ground_owner
            .as_ref()
            .expect("template owner");
        let column = DirectNativeGroundInitialColumn {
            source_id: "qualified-native-source".to_string(),
            provider_id: "qualified-provider".to_string(),
            tile_id: "qualified-tile".to_string(),
            area_id: "qualified-area".to_string(),
            parameters: initial_owner.consumer.soil_parameters().clone(),
            state: initial_owner.consumer.state().clone(),
        };
        let mut frame = DirectRunFrame::from_typed_inputs_with_native(
            DirectRunConstructorInputs::new(identity, vec![lane]),
            vec![Some(Box::new(column))],
        )
        .expect("two-layer native frame");
        let mut day = frame.seed_day_frame(0, 0).expect("seed two-layer day");
        day.percolation_inputs = template.percolation_inputs.clone();
        day.subsurface_compute_inputs = template.subsurface_compute_inputs.clone();
        day.native_ground_day_input = template.native_ground_day_input.clone();
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut day,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .expect("actual two-layer native candidate");

        let parameters = day
            .native_ground_owner
            .as_ref()
            .expect("two-layer owner")
            .consumer
            .soil_parameters()
            .clone();
        let inventory = day
            .native_daily_inventory
            .as_ref()
            .expect("daily inventory");
        assert_eq!(
            inventory.receipts.len(),
            24,
            "actual fixture retains every hourly receipt"
        );
        let mut reconstructed = (**inventory).clone();
        reconstructed
            .reconstruct_daily_closure(&parameters)
            .expect("independent two-layer daily reconstruction");

        let raw_phase_totals =
            inventory
                .receipts
                .iter()
                .fold((0.0, 0.0, 0.0, 0.0, 0.0, 0.0), |totals, receipt| {
                    let ledger = &receipt.completed.thermal.receipt.ledger;
                    (
                        totals.0 + ledger.vapor_energy_in,
                        totals.1 + ledger.vapor_energy_out,
                        totals.2 + ledger.liquid_energy_in,
                        totals.3 + ledger.liquid_energy_out,
                        totals.4 + ledger.ice_energy_in,
                        totals.5 + ledger.ice_energy_out,
                    )
                });
        assert_eq!(
            (
                reconstructed.closure.vapor_energy_in.to_bits(),
                reconstructed.closure.vapor_energy_out.to_bits(),
                reconstructed.closure.liquid_energy_in.to_bits(),
                reconstructed.closure.liquid_energy_out.to_bits(),
                reconstructed.closure.ice_energy_in.to_bits(),
                reconstructed.closure.ice_energy_out.to_bits(),
            ),
            (
                raw_phase_totals.0.to_bits(),
                raw_phase_totals.1.to_bits(),
                raw_phase_totals.2.to_bits(),
                raw_phase_totals.3.to_bits(),
                raw_phase_totals.4.to_bits(),
                raw_phase_totals.5.to_bits(),
            ),
            "daily phase/direction H totals retain all 24 canonical receipts"
        );
        assert!(
            inventory
                .receipts
                .iter()
                .any(|receipt| { receipt.completed.thermal.receipt.ledger.vapor_energy_out > 0.0 }),
            "actual qualified two-layer forcing retains vapor-out energy"
        );
        assert_ne!(
            reconstructed.closure.q_lw.to_bits(),
            0.0_f64.to_bits(),
            "actual qualified two-layer forcing retains signed longwave energy"
        );
        assert!(
            inventory.receipts.iter().any(|receipt| {
                let thermal = &receipt.completed.thermal.receipt;
                thermal.top_litter_debit != 0.0
                    || thermal.top_soil_credit != 0.0
                    || thermal
                        .internal_owner_debits
                        .iter()
                        .any(|value| *value != 0.0)
                    || thermal
                        .internal_receiver_credits
                        .iter()
                        .any(|value| *value != 0.0)
            }),
            "actual two-layer fixture retains nonzero canonical conductive faces"
        );
        let (face_residual, face_scale) =
            inventory
                .receipts
                .iter()
                .fold((0.0, 0.0), |(residual, scale), receipt| {
                    let thermal = &receipt.completed.thermal.receipt;
                    let faces = thermal
                        .internal_owner_debits
                        .iter()
                        .chain(thermal.internal_receiver_credits.iter());
                    (
                        residual
                            + thermal.top_litter_debit
                            + thermal.top_soil_credit
                            + faces.clone().sum::<f64>(),
                        scale
                            + thermal.top_litter_debit.abs()
                            + thermal.top_soil_credit.abs()
                            + faces.map(|value| value.abs()).sum::<f64>(),
                    )
                });
        assert!(
            face_residual.abs() <= 1.0e-6 + 1.0e-8 * face_scale,
            "opposing thermal faces use their individual absolute operands for represented-roundoff scale"
        );

        let mut thermal_shape_tamper = (**inventory).clone();
        thermal_shape_tamper.receipts[0]
            .completed
            .thermal
            .receipt
            .soil_melt
            .pop();
        assert!(matches!(
            thermal_shape_tamper.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.thermal_receipt_shape"
            })
        ));

        let mut aggregate_vapor_tamper = (**inventory).clone();
        aggregate_vapor_tamper.receipts[0]
            .completed
            .thermal
            .receipt
            .ledger
            .vapor_energy_in += 1.0;
        assert!(matches!(
            aggregate_vapor_tamper.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::NativeGroundAdmission(
                NativeGroundError::Conservation(_)
            ))
        ));

        let mut top_face_tamper = (**inventory).clone();
        top_face_tamper.receipts[0]
            .completed
            .thermal
            .receipt
            .top_litter_debit += 1.0;
        assert!(matches!(
            top_face_tamper.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::NativeGroundAdmission(
                NativeGroundError::Conservation(_)
            ))
        ));

        let mut internal_face_tamper = (**inventory).clone();
        internal_face_tamper.receipts[0]
            .completed
            .thermal
            .receipt
            .internal_owner_debits[0] += 1.0;
        assert!(matches!(
            internal_face_tamper.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::NativeGroundAdmission(
                NativeGroundError::Conservation(_)
            ))
        ));

        let mut cross_hour_face_tamper = (**inventory).clone();
        cross_hour_face_tamper.receipts[0]
            .completed
            .thermal
            .receipt
            .top_litter_debit += 1.0;
        cross_hour_face_tamper.receipts[1]
            .completed
            .thermal
            .receipt
            .top_litter_debit -= 1.0;
        assert!(matches!(
            cross_hour_face_tamper.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::NativeGroundAdmission(
                NativeGroundError::Conservation(_)
            ))
        ));

        let mut redistributed_ingress = (**inventory).clone();
        let (receipt_index, ingress_slots) = redistributed_ingress
            .receipts
            .iter()
            .enumerate()
            .find_map(|(receipt_index, receipt)| {
                let mut slots = [None; 2];
                for (edge_index, edge) in
                    receipt.completed.transport.edge_receipts.iter().enumerate()
                {
                    if let crate::NativeGroundLiquidTransfer::ExternalIngress {
                        receiver_layer,
                        ..
                    } = edge.transfer
                    {
                        if edge.mass.as_kg_m2() > 0.0 && receiver_layer < slots.len() {
                            slots[receiver_layer] = Some(edge_index);
                        }
                    }
                }
                slots
                    .into_iter()
                    .collect::<Option<Vec<_>>>()
                    .map(|slots| (receipt_index, [slots[0], slots[1]]))
            })
            .expect("actual tillage-depth ingress reaches both layers in one hourly receipt");
        let receipt = &mut redistributed_ingress.receipts[receipt_index];
        let [first_slot, second_slot] = ingress_slots;
        let (first, second) = if first_slot < second_slot {
            let (before_second, from_second) = receipt
                .completed
                .transport
                .edge_receipts
                .split_at_mut(second_slot);
            (&mut before_second[first_slot], &mut from_second[0])
        } else {
            let (before_first, from_first) = receipt
                .completed
                .transport
                .edge_receipts
                .split_at_mut(first_slot);
            (&mut from_first[0], &mut before_first[second_slot])
        };
        let first_h = first.enthalpy.as_j_m2();
        let second_h = second.enthalpy.as_j_m2();
        let delta_h = first_h.min(second_h) * 0.25;
        assert!(
            delta_h > 0.0,
            "both canonical ingress partitions carry positive H"
        );
        let rewrite_ingress_share =
            |edge: &mut crate::native_ground::hourly_transport::HourlySoilTransportEdgeReceipt,
             energy_j_m2: f64| {
                let enthalpy = AreaEnergy::try_new(energy_j_m2).expect("tampered ingress H");
                let donor_temperature =
                    crate::native_ground::native_liquid_temperature_from_supplied_enthalpy(
                        edge.mass.as_kg_m2(),
                        energy_j_m2,
                    )
                    .expect("tampered ingress diagnostic temperature");
                edge.enthalpy = enthalpy;
                edge.receiver_credit_enthalpy = Some(enthalpy);
                if let crate::NativeGroundLiquidTransfer::ExternalIngress {
                    enthalpy: transfer_enthalpy,
                    donor_temperature: transfer_temperature,
                    ..
                } = &mut edge.transfer
                {
                    *transfer_enthalpy = enthalpy;
                    *transfer_temperature = donor_temperature;
                } else {
                    panic!("selected ingress receipt changed variant");
                }
            };
        rewrite_ingress_share(first, first_h + delta_h);
        rewrite_ingress_share(second, second_h - delta_h);
        assert_eq!(
            (first.enthalpy.as_j_m2() + second.enthalpy.as_j_m2()).to_bits(),
            (first_h + second_h).to_bits(),
            "coordinated ingress-H redistribution retains the hourly total"
        );
        let redistributed_result = redistributed_ingress.reconstruct_daily_closure(&parameters);
        assert!(
            matches!(
                redistributed_result,
                Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.canonical_ingress_partition"
                })
            ),
            "{redistributed_result:?}"
        );

        let mut cross_layer_state = (**inventory).clone();
        let poststate = &mut cross_layer_state.receipts[0].completed.transport.poststate;
        let mass_delta = 0.001;
        let before_mass = poststate
            .soil
            .iter()
            .map(|soil| soil.total_water.as_kg_m2())
            .sum::<f64>();
        let before_energy = poststate
            .soil
            .iter()
            .map(|soil| soil.enthalpy.as_j_m2())
            .sum::<f64>();
        let replacement = project_native_ground_mass_temperature_seed(
            &parameters,
            &NativeGroundMassTemperatureSeed {
                litter_total_water: poststate.litter.total_water,
                litter_temperature: poststate.litter.temperature,
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: vec![
                    AreaMass::try_new(poststate.soil[0].total_water.as_kg_m2() + mass_delta)
                        .expect("tampered upper mass"),
                    AreaMass::try_new(poststate.soil[1].total_water.as_kg_m2() - mass_delta)
                        .expect("tampered lower mass"),
                ],
                soil_temperature: vec![
                    poststate.soil[0].temperature,
                    poststate.soil[1].temperature,
                ],
            },
        )
        .expect("calorically admissible cross-layer state");
        poststate.soil = replacement.soil;
        let after_mass = poststate
            .soil
            .iter()
            .map(|soil| soil.total_water.as_kg_m2())
            .sum::<f64>();
        let after_energy = poststate
            .soil
            .iter()
            .map(|soil| soil.enthalpy.as_j_m2())
            .sum::<f64>();
        assert!(
            (before_mass - after_mass).abs() <= f64::EPSILON * before_mass.abs(),
            "cross-layer M tamper preserves the column total to represented summation roundoff"
        );
        assert_ne!(
            before_energy.to_bits(),
            after_energy.to_bits(),
            "caloric M/H state tamper is admissible but changes per-layer H"
        );
        let cross_layer_result = cross_layer_state.reconstruct_daily_closure(&parameters);
        assert!(
            matches!(
                cross_layer_result,
                Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_daily_inventory.transport_layer_closure"
                })
            ),
            "{cross_layer_result:?}"
        );

        let mut roundoff_partition = (**inventory).clone();
        roundoff_partition.receipts[0].wb14_infiltration_mass = AreaMass::try_new(
            roundoff_partition.receipts[0]
                .wb14_infiltration_mass
                .as_kg_m2()
                + 1.0e-12,
        )
        .expect("roundoff mass");
        roundoff_partition.receipts[0].wb14_infiltration_energy = AreaEnergy::try_new(
            roundoff_partition.receipts[0]
                .wb14_infiltration_energy
                .as_j_m2()
                + 1.0e-8,
        )
        .expect("roundoff energy");
        roundoff_partition
            .reconstruct_daily_closure(&parameters)
            .expect("per-hour WB14 closure admits represented roundoff");

        let mut cross_hour_partition = (**inventory).clone();
        let mass_delta = cross_hour_partition.receipts[0]
            .wb14_infiltration_mass
            .as_kg_m2()
            * 0.5;
        let energy_delta = cross_hour_partition.receipts[0]
            .wb14_infiltration_energy
            .as_j_m2()
            * 0.5;
        assert!(
            mass_delta > 0.0 && energy_delta > 0.0,
            "hour zero has actual WB14 infiltration"
        );
        cross_hour_partition.receipts[0].wb14_infiltration_mass = AreaMass::try_new(
            cross_hour_partition.receipts[0]
                .wb14_infiltration_mass
                .as_kg_m2()
                - mass_delta,
        )
        .expect("nonnegative hour-zero mass");
        cross_hour_partition.receipts[0].wb14_infiltration_energy = AreaEnergy::try_new(
            cross_hour_partition.receipts[0]
                .wb14_infiltration_energy
                .as_j_m2()
                - energy_delta,
        )
        .expect("nonnegative hour-zero energy");
        cross_hour_partition.receipts[1].wb14_infiltration_mass = AreaMass::try_new(
            cross_hour_partition.receipts[1]
                .wb14_infiltration_mass
                .as_kg_m2()
                + mass_delta,
        )
        .expect("later-hour mass");
        cross_hour_partition.receipts[1].wb14_infiltration_energy = AreaEnergy::try_new(
            cross_hour_partition.receipts[1]
                .wb14_infiltration_energy
                .as_j_m2()
                + energy_delta,
        )
        .expect("later-hour energy");
        assert!(matches!(
            cross_hour_partition.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.wb14_hour_partition"
            })
        ));

        let mut positive_internal = false;
        for receipt in &inventory.receipts {
            for (source, transported) in receipt
                .gross_edges
                .iter()
                .zip(&receipt.completed.transport.edge_receipts)
            {
                if let (
                    crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::Internal {
                        donor_layer,
                        receiver_layer,
                        amount_m,
                        source:
                            crate::direct_runtime::subsurface::DirectNativeHydraulicInternalSource::Percolation,
                    },
                    crate::NativeGroundLiquidTransfer::Internal {
                        donor_layer: transport_donor,
                        receiver_layer: transport_receiver,
                        donor_lineage,
                        receiver_lineage,
                        ..
                    },
                ) = (source, &transported.transfer)
                {
                    assert_eq!((*donor_layer, *receiver_layer), (0, 1));
                    assert_eq!(transport_donor, donor_layer);
                    assert_eq!(transport_receiver, receiver_layer);
                    assert_eq!(donor_lineage, "native-hydraulic-Percolation-donor:0");
                    assert_eq!(receiver_lineage, "native-hydraulic-Percolation-receiver:1");
                    positive_internal |= *amount_m > 0.0;
                }
            }
        }
        assert!(
            positive_internal,
            "actual two-layer native source percolation produces a positive internal receipt"
        );
        let (internal_debit_m, internal_credit_m, internal_debit_h, internal_credit_h) = inventory
            .receipts
            .iter()
            .flat_map(|receipt| receipt.completed.transport.edge_receipts.iter())
            .filter_map(|edge| match &edge.transfer {
                crate::NativeGroundLiquidTransfer::Internal { .. } => Some((
                    edge.donor_debit_mass
                        .as_ref()
                        .expect("internal M debit")
                        .as_kg_m2(),
                    edge.receiver_credit_mass
                        .as_ref()
                        .expect("internal M credit")
                        .as_kg_m2(),
                    edge.donor_debit_enthalpy
                        .as_ref()
                        .expect("internal H debit")
                        .as_j_m2(),
                    edge.receiver_credit_enthalpy
                        .as_ref()
                        .expect("internal H credit")
                        .as_j_m2(),
                )),
                _ => None,
            })
            .fold((0.0, 0.0, 0.0, 0.0), |totals, edge| {
                (
                    totals.0 + edge.0,
                    totals.1 + edge.1,
                    totals.2 + edge.2,
                    totals.3 + edge.3,
                )
            });
        assert_eq!(internal_debit_m.to_bits(), internal_credit_m.to_bits());
        assert_eq!(internal_debit_h.to_bits(), internal_credit_h.to_bits());
        assert!(
            internal_debit_m.abs() + internal_credit_m.abs() > 0.0
                && internal_debit_h.abs() + internal_credit_h.abs() > 0.0,
            "INV005 scale retains gross paired internal M/H despite zero net column transfer"
        );

        let mut recorder_tamper = (**inventory).clone();
        recorder_tamper.receipts[0].recorder_ingress_mass =
            AreaMass::try_new(recorder_tamper.receipts[0].recorder_ingress_mass.as_kg_m2() + 0.001)
                .expect("tampered recorder ingress");
        assert!(matches!(
            recorder_tamper.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.hourly_ingress_custody"
            })
        ));

        let mut source_relabel = (**inventory).clone();
        let source = source_relabel
            .receipts
            .iter_mut()
            .flat_map(|receipt| receipt.gross_edges.iter_mut())
            .find(|edge| matches!(
                edge,
                crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::Internal {
                    source: crate::direct_runtime::subsurface::DirectNativeHydraulicInternalSource::Percolation,
                    amount_m,
                    ..
                } if *amount_m > 0.0
            ))
            .expect("positive source percolation edge");
        if let crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::Internal {
            source,
            ..
        } = source
        {
            *source = crate::direct_runtime::subsurface::DirectNativeHydraulicInternalSource::NativePoreCap;
        }
        assert!(matches!(
            source_relabel.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.gross_edge_topology"
            })
        ));

        let mut coordinated_topology_relabel = (**inventory).clone();
        let receipt = coordinated_topology_relabel
            .receipts
            .iter_mut()
            .find(|receipt| receipt.gross_edges.iter().any(|edge| matches!(
                edge,
                crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::Internal {
                    source: crate::direct_runtime::subsurface::DirectNativeHydraulicInternalSource::Percolation,
                    amount_m,
                    ..
                } if *amount_m > 0.0
            )))
            .expect("positive percolation receipt");
        let edge_index = receipt
            .gross_edges
            .iter()
            .position(|edge| matches!(
                edge,
                crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::Internal {
                    source: crate::direct_runtime::subsurface::DirectNativeHydraulicInternalSource::Percolation,
                    amount_m,
                    ..
                } if *amount_m > 0.0
            ))
            .expect("positive percolation source");
        if let crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::Internal {
            donor_layer,
            receiver_layer,
            ..
        } = &mut receipt.gross_edges[edge_index]
        {
            *donor_layer = 1;
            *receiver_layer = 0;
        }
        if let crate::NativeGroundLiquidTransfer::Internal {
            donor_layer,
            receiver_layer,
            donor_lineage,
            receiver_lineage,
            ..
        } = &mut receipt.completed.transport.edge_receipts[edge_index].transfer
        {
            *donor_layer = 1;
            *receiver_layer = 0;
            *donor_lineage = "native-hydraulic-Percolation-donor:1".to_string();
            *receiver_lineage = "native-hydraulic-Percolation-receiver:0".to_string();
        } else {
            panic!("selected source/transport edge changed variant");
        }
        assert!(matches!(
            coordinated_topology_relabel.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.gross_edge_topology"
            })
        ));

        let mut zero_internal = (**inventory).clone();
        let internal_source = zero_internal
            .receipts
            .iter_mut()
            .flat_map(|receipt| receipt.gross_edges.iter_mut())
            .find(|edge| matches!(edge, crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::Internal { amount_m, .. } if *amount_m > 0.0))
            .expect("positive internal source edge");
        if let crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::Internal {
            amount_m,
            ..
        } = internal_source
        {
            *amount_m = 0.0;
        }
        assert!(matches!(
            zero_internal.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.gross_internal_amount"
            })
        ));

        let mut zero_egress = (**inventory).clone();
        let egress_source = zero_egress
            .receipts
            .iter_mut()
            .flat_map(|receipt| receipt.gross_edges.iter_mut())
            .find(|edge| matches!(edge, crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalEgress { amount_m, .. } if *amount_m > 0.0))
            .expect("positive egress source edge");
        if let crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalEgress {
            amount_m,
            ..
        } = egress_source
        {
            *amount_m = 0.0;
        }
        assert!(matches!(
            zero_egress.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.gross_egress_amount"
            })
        ));

        let mut lineage_relabel = (**inventory).clone();
        let transport = lineage_relabel
            .receipts
            .iter_mut()
            .flat_map(|receipt| receipt.completed.transport.edge_receipts.iter_mut())
            .find(|edge| {
                matches!(
                    edge.transfer,
                    crate::NativeGroundLiquidTransfer::Internal {
                        donor_layer: 0,
                        receiver_layer: 1,
                        ..
                    }
                )
            })
            .expect("positive internal transport receipt");
        if let crate::NativeGroundLiquidTransfer::Internal { donor_lineage, .. } =
            &mut transport.transfer
        {
            *donor_lineage = "tampered-internal-donor-lineage".to_string();
        }
        assert!(matches!(
            lineage_relabel.reconstruct_daily_closure(&parameters),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.gross_edge_parity"
            })
        ));

        let gross_plant = inventory
            .receipts
            .iter()
            .flat_map(|receipt| {
                receipt
                    .gross_edges
                    .iter()
                    .zip(&receipt.completed.transport.edge_receipts)
                    .filter_map(|(source, edge)| match source {
                        crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::ExternalEgress {
                            sink: crate::direct_runtime::subsurface::DirectNativeHydraulicExternalSink::Plant,
                            ..
                        } => Some((edge.mass.as_kg_m2(), edge.enthalpy.as_j_m2())),
                        _ => None,
                    })
            })
            .fold((0.0, 0.0), |totals, plant| {
                (totals.0 + plant.0, totals.1 + plant.1)
            });
        assert_eq!(
            (
                reconstructed.closure.plant_export_mass_credit.to_bits(),
                reconstructed.closure.plant_export_energy_credit.to_bits(),
            ),
            (gross_plant.0.to_bits(), gross_plant.1.to_bits()),
            "typed Plant external credits retain validated actual gross exports"
        );
        assert_eq!(
            reconstructed.closure.plant_export_mass_debit.to_bits(),
            reconstructed.closure.plant_export_mass_credit.to_bits()
        );
        assert_eq!(
            reconstructed.closure.plant_export_energy_debit.to_bits(),
            reconstructed.closure.plant_export_energy_credit.to_bits()
        );
        assert!(
            reconstructed
                .closure
                .plant_external_credits
                .iter()
                .all(|credit| credit.accepted_hour_index == 23),
            "only accepted hour-23 Plant exports mint typed credits"
        );

        frame
            .commit_day_frame(&day)
            .expect("two-layer native commit");
        assert!(
            frame.lanes[0].native_daily_inventory.is_some(),
            "the independently reconstructed two-layer inventory commits to the lane"
        );
    }

    #[test]
    #[allow(
        clippy::float_cmp,
        reason = "The mapper vector asserts the exact SI mass representation supplied to transport."
    )]
    fn native_internal_mapper_retains_source_lineage_for_two_layer_transfer() {
        let edges = vec![
            crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge::Internal {
                donor_layer: 0,
                receiver_layer: 1,
                amount_m: 0.001,
                source: crate::direct_runtime::subsurface::DirectNativeHydraulicInternalSource::Percolation,
            },
        ];
        let mapped = DirectFrameExecutor::native_hourly_transport_edges(
            &edges,
            0.0,
            NativeIngressAggregate {
                recorder_ingress_mass: 0.0,
                recorder_ingress_abs_mass: 0.0,
                ingress_count: 0,
            },
        )
        .expect("mapped internal transfer");
        match &mapped[0] {
            crate::NativeGroundLiquidTransfer::Internal {
                donor_lineage,
                receiver_lineage,
                mass,
                ..
            } => {
                assert_eq!(donor_lineage, "native-hydraulic-Percolation-donor:0");
                assert_eq!(receiver_lineage, "native-hydraulic-Percolation-receiver:1");
                assert_eq!(mass.as_kg_m2(), 1.0);
            }
            _ => panic!("internal mapper changed transfer kind"),
        }
    }

    #[test]
    #[allow(
        clippy::float_cmp,
        reason = "The opposing-owner fixture uses exactly represented integer J m^-2 operands."
    )]
    fn native_daily_energy_scale_retains_opposing_owner_operands() {
        let mut initial = native_state();
        initial.litter.enthalpy = AreaEnergy::try_new(-200.0).expect("initial litter H");
        initial.soil[0].enthalpy = AreaEnergy::try_new(200.0).expect("initial soil H");
        let mut final_state = native_state();
        final_state.litter.enthalpy = AreaEnergy::try_new(-100.0).expect("final litter H");
        final_state.soil[0].enthalpy = AreaEnergy::try_new(100.0).expect("final soil H");

        let ownerwise =
            DirectNativeDailyInventory::ownerwise_daily_energy_scale(&initial, &final_state);
        let aggregate = (initial.litter.enthalpy.as_j_m2() + initial.soil[0].enthalpy.as_j_m2())
            .abs()
            + (final_state.litter.enthalpy.as_j_m2() + final_state.soil[0].enthalpy.as_j_m2())
                .abs();
        let residual = (final_state.litter.enthalpy.as_j_m2()
            + final_state.soil[0].enthalpy.as_j_m2())
            - (initial.litter.enthalpy.as_j_m2() + initial.soil[0].enthalpy.as_j_m2());

        assert_eq!(residual, 0.0, "aggregate energy residual remains zero");
        assert_eq!(aggregate, 0.0, "aggregate endpoint sums cancel");
        assert_eq!(ownerwise, 600.0, "daily scale retains each endpoint owner");
    }

    #[test]
    fn native_daily_plant_external_credit_rejects_uncancelled_debit() {
        let credit = crate::direct_runtime::DirectNativePlantExternalCredit {
            accepted_hour_index: 23,
            donor_layer: 0,
            mass: AreaMass::try_new(1.0).expect("credit M"),
            enthalpy: AreaEnergy::try_new(10.0).expect("credit H"),
        };
        assert!(matches!(
            DirectNativeDailyInventory::validate_plant_external_credits(1.001, 10.0, &[credit]),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_daily_inventory.plant_external_credit"
            })
        ));
    }

    #[test]
    fn native_daily_gross_topology_admits_canonical_percolation_and_pore_cap() {
        use crate::direct_runtime::subsurface::{
            DirectNativeHydraulicGrossEdge as Gross, DirectNativeHydraulicInternalSource as Source,
        };

        for edge in [
            Gross::Internal {
                donor_layer: 0,
                receiver_layer: 1,
                amount_m: 0.001,
                source: Source::Percolation,
            },
            Gross::Internal {
                donor_layer: 1,
                receiver_layer: 0,
                amount_m: 0.001,
                source: Source::NativePoreCap,
            },
            Gross::ExternalIngress {
                receiver_layer: 0,
                amount_m: 0.0,
            },
        ] {
            DirectNativeDailyInventory::validate_native_gross_edge_topology(&edge, 2, 0)
                .expect("canonical two-layer gross topology");
        }
    }

    #[test]
    fn native_packet_admission_rejection_rolls_back_day_candidate() {
        let mut day = native_day_with_packet(0, 1);
        day.native_ground_day_input
            .as_mut()
            .expect("packet")
            .requests[23]
            .interval
            .interval_id = 1;
        let before = day.clone();
        let mut counters = DirectExecutionCounters::default();
        assert!(
            DirectFrameExecutor::run_day_spans_hydrology(&mut day, &mut counters, None).is_err()
        );
        assert_eq!(day, before);
        assert_eq!(counters, DirectExecutionCounters::default());
    }

    #[test]
    fn native_ingress_recorder_mismatch_fails_typed_conservation_guard() {
        assert!(matches!(
            DirectFrameExecutor::native_ingress_recorder_closure(1.0, 1.01, 2.01),
            Err(DirectRuntimeError::NativeGroundAdmission(
                crate::NativeGroundError::Conservation("native WB14 ingress recorder closure")
            ))
        ));
    }

    #[test]
    fn native_transport_admission_rejects_recorder_mismatch_before_donor_temperature_mapping() {
        use crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge;
        let edges = vec![DirectNativeHydraulicGrossEdge::ExternalIngress {
            receiver_layer: 0,
            amount_m: 0.001,
        }];
        assert!(matches!(
            DirectFrameExecutor::admit_native_transport_edges(&edges, 2.0, 1.0e9),
            Err(DirectRuntimeError::NativeGroundAdmission(
                crate::NativeGroundError::Conservation("native WB14 ingress recorder closure")
            ))
        ));
    }

    #[test]
    #[allow(
        clippy::float_cmp,
        reason = "The last-edge remainder is exact binary custody."
    )]
    fn native_mapper_partitions_supplied_h_over_unequal_ingress_receivers() {
        use crate::direct_runtime::subsurface::DirectNativeHydraulicGrossEdge;
        let supplied_h = 900_000.0;
        let edges = vec![
            DirectNativeHydraulicGrossEdge::ExternalIngress {
                receiver_layer: 0,
                amount_m: 0.002,
            },
            DirectNativeHydraulicGrossEdge::ExternalIngress {
                receiver_layer: 1,
                amount_m: 0.001,
            },
        ];
        let mapped = DirectFrameExecutor::admit_native_transport_edges(&edges, 3.0, supplied_h)
            .expect("canonical ingress admission")
            .transport_edges;
        assert_eq!(mapped.len(), 2);
        match &mapped[0] {
            crate::NativeGroundLiquidTransfer::ExternalIngress {
                receiver_layer,
                enthalpy,
                ..
            } => {
                assert_eq!(*receiver_layer, 0);
                assert_eq!(enthalpy.as_j_m2(), 600_000.0);
            }
            _ => panic!("first ingress"),
        }
        match &mapped[1] {
            crate::NativeGroundLiquidTransfer::ExternalIngress {
                receiver_layer,
                enthalpy,
                ..
            } => {
                assert_eq!(*receiver_layer, 1);
                assert_eq!(enthalpy.as_j_m2(), supplied_h - 600_000.0);
            }
            _ => panic!("second ingress"),
        }
        let total = mapped
            .iter()
            .map(|edge| match edge {
                crate::NativeGroundLiquidTransfer::ExternalIngress { enthalpy, .. } => {
                    enthalpy.as_j_m2()
                }
                _ => 0.0,
            })
            .sum::<f64>();
        assert_eq!(total, supplied_h);
    }

    #[test]
    fn native_hour23_thermal_failure_rolls_back_completed_prefix_and_day_candidate() {
        let mut valid_day = native_day_with_packet(0, 1);
        let mut valid_counters = DirectExecutionCounters::default();
        DirectFrameExecutor::run_day_spans_hydrology(&mut valid_day, &mut valid_counters, None)
            .expect("otherwise identical native day succeeds");
        let inventory = valid_day
            .native_daily_inventory
            .as_deref()
            .expect("inventory");
        assert_eq!(inventory.receipts.len(), 24);
        let record =
            crate::direct_runtime::DirectPublicationRecord::from_native_day_frame(&valid_day)
                .expect("native audit");
        let crate::direct_runtime::DirectPublicationRecord::Native(audit) = &record else {
            panic!("native day selected a legacy row");
        };
        assert!(std::ptr::eq(*audit, inventory));
        let mut day = native_day_with_packet(0, 1);
        day.native_ground_day_input
            .as_mut()
            .expect("packet")
            .requests[23]
            .forcing
            .specific_humidity_kg_kg = -1.0;
        let before = day.clone();
        let mut counters = DirectExecutionCounters::default();
        assert!(matches!(
            DirectFrameExecutor::run_day_spans_hydrology(&mut day, &mut counters, None),
            Err(DirectRuntimeError::NativeGroundAdmission(
                crate::NativeGroundError::Invalid("pretrial forcing domain")
            ))
        ));
        assert_eq!(
            day, before,
            "hour-23 failure must discard all candidate receipts/state"
        );
        assert_eq!(counters, DirectExecutionCounters::default());
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "The source-parity controls share one qualified native fixture."
    )]
    fn native_candidate_requires_qualified_root_demand_and_matching_direct_hydraulic_source() {
        let mut bad_demand = native_day_with_packet(0, 1);
        let before_demand = bad_demand.clone();
        bad_demand
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .root_demand
            .lai = FiniteDimensionless::try_new(-1.0).expect("finite but invalid LAI");
        let mut counters = DirectExecutionCounters::default();
        assert!(matches!(
            DirectFrameExecutor::run_day_spans_hydrology(&mut bad_demand, &mut counters, None),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.root_demand"
            })
        ));
        assert_eq!(
            bad_demand.native_ground_owner,
            before_demand.native_ground_owner
        );

        let mut bad_hydraulic = native_day_with_packet(0, 1);
        bad_hydraulic.percolation_inputs.layers[0].depth_m = 0.2;
        assert!(matches!(
            DirectFrameExecutor::run_day_spans_hydrology(
                &mut bad_hydraulic,
                &mut DirectExecutionCounters::default(),
                None,
            ),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.hydraulic_source"
            })
        ));

        let mut noncanonical_upper = native_day_with_packet(0, 1);
        noncanonical_upper.percolation_inputs.layers[0].upper_limit_m = 0.039;
        assert!(matches!(
            DirectFrameExecutor::run_day_spans_hydrology(
                &mut noncanonical_upper,
                &mut DirectExecutionCounters::default(),
                None,
            ),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.hydraulic_source"
            })
        ));

        let mut noncanonical_fc = native_day_with_packet(0, 1);
        noncanonical_fc.percolation_inputs.layers[0].field_capacity_m = 0.019;
        assert!(matches!(
            DirectFrameExecutor::run_day_spans_hydrology(
                &mut noncanonical_fc,
                &mut DirectExecutionCounters::default(),
                None,
            ),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.hydraulic_source"
            })
        ));

        let mut divergent_tail = native_day_with_packet(0, 1);
        divergent_tail.subsurface_compute_inputs.layers[0].field_capacity_m = 0.021;
        assert!(matches!(
            DirectFrameExecutor::run_day_spans_hydrology(
                &mut divergent_tail,
                &mut DirectExecutionCounters::default(),
                None,
            ),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.hydraulic_source"
            })
        ));

        for divergent in [
            |day: &mut DirectDayFrame| {
                day.subsurface_compute_inputs.layers[0].lateral_conductivity_m_s = 2.0e-6;
            },
            |day: &mut DirectDayFrame| {
                day.subsurface_compute_inputs.layers[0].field_capacity_theta = 0.3;
            },
            |day: &mut DirectDayFrame| {
                day.subsurface_compute_inputs.layers[0].coca = 0.8;
            },
        ] as [fn(&mut DirectDayFrame); 3]
        {
            let mut day = native_day_with_packet(0, 1);
            divergent(&mut day);
            assert!(matches!(
                DirectFrameExecutor::run_day_spans_hydrology(
                    &mut day,
                    &mut DirectExecutionCounters::default(),
                    None,
                ),
                Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_ground_day_input.hydraulic_source"
                })
            ));
        }

        let mut daily_cadence = native_day_with_packet(0, 1);
        daily_cadence.percolation_inputs.water_balance_cadence =
            crate::direct_runtime::subsurface::DirectWaterBalanceCadence::Daily;
        let daily_error = DirectFrameExecutor::run_day_spans_hydrology(
            &mut daily_cadence,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .expect_err("daily cadence rejected");
        assert!(
            matches!(
                daily_error,
                DirectRuntimeError::DirectDomainViolation {
                    field: "native_percolation.cadence"
                }
            ),
            "{daily_error:?}"
        );
    }

    #[test]
    fn qualified_native_initial_column_constructs_lane_consumer_and_day_packet_is_custodied() {
        let identity = DirectRunIdentity::new(91, 501, 1, 1).expect("identity");
        let lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("lane");
        let column = DirectNativeGroundInitialColumn {
            source_id: "qualified-native-source".to_string(),
            provider_id: "qualified-provider".to_string(),
            tile_id: "qualified-tile".to_string(),
            area_id: "qualified-area".to_string(),
            parameters: native_parameters(),
            state: native_state(),
        };
        let frame = DirectRunFrame::from_typed_inputs_with_native(
            DirectRunConstructorInputs::new(identity, vec![lane]),
            vec![Some(Box::new(column))],
        )
        .expect("qualified native column");
        assert!(frame.lanes[0].native_ground_owner.is_some());
        assert_eq!(
            frame.lanes[0]
                .native_ground_owner
                .as_ref()
                .expect("binding")
                .binding
                .source_id,
            "qualified-native-source"
        );

        let mut day = frame.seed_day_frame(0, 0).expect("seeded native day");
        assert_eq!(day.native_ground_owner, frame.lanes[0].native_ground_owner);
        let mut input = calendar_input();
        input.native_ground_day_input = Some(Box::new(qualified_native_packet()));
        DirectFrameExecutor::apply_publication_day_input(&mut day, &input)
            .expect("qualified packet");
        assert_eq!(
            day.native_ground_day_input
                .as_ref()
                .expect("custody")
                .requests
                .len(),
            24
        );
    }

    #[test]
    fn native_factory_rejects_cardinality_and_invalid_columns() {
        let identity = DirectRunIdentity::new(91, 501, 1, 1).expect("identity");
        let lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("lane");
        assert!(matches!(
            DirectRunFrame::from_typed_inputs_with_native(
                DirectRunConstructorInputs::new(identity, vec![lane.clone()]),
                Vec::new(),
            ),
            Err(DirectRuntimeError::FrameLaneCountMismatch {
                identity_lane_count: 1,
                actual_lane_count: 0,
            })
        ));

        let invalid_column = DirectNativeGroundInitialColumn {
            source_id: String::new(),
            provider_id: "qualified-provider".to_string(),
            tile_id: "qualified-tile".to_string(),
            area_id: "qualified-area".to_string(),
            parameters: native_parameters(),
            state: native_state(),
        };
        assert!(matches!(
            DirectRunFrame::from_typed_inputs_with_native(
                DirectRunConstructorInputs::new(identity, vec![lane]),
                vec![Some(Box::new(invalid_column))],
            ),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_initial_column"
            })
        ));

        let mut numerically_invalid_state = native_state();
        numerically_invalid_state.litter.liquid = AreaMass::try_new(1.0).expect("mass");
        let numerical_column = DirectNativeGroundInitialColumn {
            source_id: "qualified-native-source".to_string(),
            provider_id: "qualified-provider".to_string(),
            tile_id: "qualified-tile".to_string(),
            area_id: "qualified-area".to_string(),
            parameters: native_parameters(),
            state: numerically_invalid_state,
        };
        assert!(matches!(
            DirectRunFrame::from_typed_inputs_with_native(
                DirectRunConstructorInputs::new(
                    identity,
                    vec![DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("lane")],
                ),
                vec![Some(Box::new(numerical_column))],
            ),
            Err(DirectRuntimeError::NativeGroundAdmission(
                NativeGroundError::Numerical("litter cache certificate")
            ))
        ));
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "Binding and clock rejection controls share one atomic fixture."
    )]
    fn native_packet_rejects_wrong_binding_or_clock_before_day_mutation() {
        let mut day = day_frame(0, 1);
        let before = day.clone();
        let mut input = calendar_input();
        input.precipitation_m = 0.2;
        input.native_ground_day_input = Some(Box::new(qualified_native_packet()));
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &input),
            Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "qualified native-ground initial column"
            })
        ));
        assert_eq!(day, before);

        day.native_ground_owner = Some(Box::new(DirectNativeGroundOwner {
            restart: None,
            consumer: Box::new(
                NativeGroundConsumer::new(native_parameters(), native_state()).expect("consumer"),
            ),
            binding: DirectNativeGroundBinding {
                source_id: "qualified-native-source".to_string(),
                provider_id: "qualified-provider".to_string(),
                tile_id: "qualified-tile".to_string(),
                area_id: "qualified-area".to_string(),
            },
            supplied_binding: None,
            generic_cold_run_seal: None,
            supplied_litter_sources: None,
            supplied_receipt_ids: std::collections::BTreeSet::new(),
            native_cropland_residue_custody: None,
            native_material_event: None,
        }));
        let before_binding = day.clone();
        input
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .area_id = "wrong-area".to_string();
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &input),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.immutable_binding"
            })
        ));
        assert_eq!(day, before_binding);
        input
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .area_id = "qualified-area".to_string();
        macro_rules! reject_root_identity {
            ($identity:expr) => {{
                let mut candidate = input.clone();
                candidate
                    .native_ground_day_input
                    .as_mut()
                    .expect("packet")
                    .root_demand
                    .identity = $identity;
                let before = day.clone();
                assert!(matches!(
                    DirectFrameExecutor::apply_publication_day_input(&mut day, &candidate),
                    Err(DirectRuntimeError::DirectDomainViolation {
                        field: "native_ground_day_input.root_demand"
                    })
                ));
                assert_eq!(day, before);
            }};
        }
        let root_identity = input
            .native_ground_day_input
            .as_ref()
            .expect("packet")
            .identity
            .clone();
        let mut mismatch = root_identity.clone();
        mismatch.provider_id = "wrong-provider".to_string();
        reject_root_identity!(mismatch);
        let mut mismatch = root_identity.clone();
        mismatch.tile_id = "wrong-tile".to_string();
        reject_root_identity!(mismatch);
        let mut mismatch = root_identity.clone();
        mismatch.area_id = "wrong-area".to_string();
        reject_root_identity!(mismatch);
        let mut mismatch = root_identity.clone();
        mismatch.day_index = 1;
        reject_root_identity!(mismatch);
        let mut mismatch = root_identity.clone();
        mismatch.start = openwepp_unit_boundary::ElapsedTimeSeconds::try_new(1.0).expect("start");
        reject_root_identity!(mismatch);
        let mut mismatch = root_identity.clone();
        mismatch.end = openwepp_unit_boundary::ElapsedTimeSeconds::try_new(86_401.0).expect("end");
        reject_root_identity!(mismatch);
        input
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .wb14
            .tile_id = "qualified-tile".to_string();
        let before_tile = day.clone();
        input
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .wb14
            .tile_id = "wrong-tile".to_string();
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &input),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.wb14_identity"
            })
        ));
        assert_eq!(day, before_tile);
        input
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .area_id = "qualified-area".to_string();
        input
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .wb14
            .tile_id = "qualified-tile".to_string();
        let before_wb14_identity = day.clone();
        input
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .wb14
            .identity
            .day_index = 1;
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &input),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.wb14_identity"
            })
        ));
        assert_eq!(day, before_wb14_identity);
        input
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .wb14
            .identity
            .day_index = 0;
        let before_clock = day.clone();
        input
            .native_ground_day_input
            .as_mut()
            .expect("packet")
            .requests[4]
            .start_time_s += 1.0;
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &input),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "native_ground_day_input.chronology"
            })
        ));
        assert_eq!(day, before_clock);
    }

    fn publication_metadata() -> DirectPublicationRunMetadata {
        DirectPublicationRunMetadata {
            run_name: "native-join-guard".to_string(),
            runtime_selection: "direct".to_string(),
            output_policy: "test".to_string(),
        }
    }

    fn native_stream_frame() -> DirectRunFrame {
        let identity = DirectRunIdentity::new(91, 501, 1, 1).expect("identity");
        let lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("lane");
        let column = DirectNativeGroundInitialColumn {
            source_id: "qualified-native-source".to_string(),
            provider_id: "qualified-provider".to_string(),
            tile_id: "qualified-tile".to_string(),
            area_id: "qualified-area".to_string(),
            parameters: native_parameters(),
            state: native_state(),
        };
        let mut frame = DirectRunFrame::from_typed_inputs_with_native(
            DirectRunConstructorInputs::new(identity, vec![lane]),
            vec![Some(Box::new(column))],
        )
        .expect("native frame");
        let native_day = native_day_with_packet(0, 1);
        frame.lanes[0].subsurface_layers = native_day.percolation_inputs.layers;
        frame.lanes[0].water.soil_water_m = 0.015;
        frame
    }

    fn native_stream_input() -> DirectPublicationDayInput {
        let native_day = native_day_with_packet(0, 1);
        let mut input = calendar_input();
        input.water_balance_pre_frozen_m = Some(0.0);
        input.initial_soil_water_m = Some(0.015);
        input.percolation_inputs = Some(native_day.percolation_inputs);
        input.subsurface_compute_inputs = Some(native_day.subsurface_compute_inputs);
        input.native_ground_day_input = native_day.native_ground_day_input;
        input
    }

    fn legacy_then_native_stream_frame() -> DirectRunFrame {
        let identity = DirectRunIdentity::new(91, 501, 2, 1).expect("identity");
        let lanes = vec![
            DirectLaneConstructorInputs::from_topology(0, 2, 1).expect("legacy lane"),
            DirectLaneConstructorInputs::from_topology(1, 2, 1).expect("native lane"),
        ];
        let column = DirectNativeGroundInitialColumn {
            source_id: "qualified-native-source".to_string(),
            provider_id: "qualified-provider".to_string(),
            tile_id: "qualified-tile".to_string(),
            area_id: "qualified-area".to_string(),
            parameters: native_parameters(),
            state: native_state(),
        };
        let mut frame = DirectRunFrame::from_typed_inputs_with_native(
            DirectRunConstructorInputs::new(identity, lanes),
            vec![None, Some(Box::new(column))],
        )
        .expect("two-lane frame");
        let native_day = native_day_with_packet(0, 1);
        frame.lanes[1].subsurface_layers = native_day.percolation_inputs.layers;
        frame.lanes[1].water.soil_water_m = 0.015;
        frame
    }

    #[test]
    fn native_stream_apply_failure_rolls_back_frame_and_callbacks() {
        let mut frame = native_stream_frame();
        let before = frame.clone();
        let mut rows = 0_usize;
        let mut observed = 0_usize;
        let result = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
                &mut frame,
                publication_metadata(),
                |_, _, _| {
                    let mut input = native_stream_input();
                    input
                        .native_ground_day_input
                        .as_mut()
                        .expect("packet")
                        .area_id = "wrong-area".to_string();
                    Ok(input)
                },
                |_, _| {
                    rows += 1;
                    Ok(())
                },
                |_, _, _| observed += 1,
            );
        assert!(result.is_err());
        assert_eq!(rows, 0);
        assert_eq!(observed, 0);
        assert_eq!(frame, before);
    }

    #[test]
    fn native_stream_builder_failure_rolls_back_r3c_without_callbacks() {
        let mut frame = native_stream_frame();
        let before = frame.clone();
        let mut rows = 0_usize;
        let mut observed = 0_usize;
        let result = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
                &mut frame,
                publication_metadata(),
                |_, _, _| {
                    Err(DirectRuntimeError::DirectDomainViolation {
                        field: "test.native_builder",
                    })
                },
                |_, _| {
                    rows += 1;
                    Ok(())
                },
                |_, _, _| observed += 1,
            );
        assert!(matches!(
            result,
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "test.native_builder"
            })
        ));
        assert_eq!(rows, 0);
        assert_eq!(observed, 0);
        assert_eq!(frame, before);
    }

    #[test]
    fn native_stream_seed_failure_rolls_back_r3c_without_callbacks() {
        let mut frame = native_stream_frame();
        frame.lanes[0].day_inputs[0].forcing.precipitation_m = -1.0;
        let before = frame.clone();
        let mut rows = 0_usize;
        let mut observed = 0_usize;
        let result = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
                &mut frame,
                publication_metadata(),
                |_, _, _| Ok(native_stream_input()),
                |_, _| {
                    rows += 1;
                    Ok(())
                },
                |_, _, _| observed += 1,
            );
        assert!(
            matches!(
                result,
                Err(DirectRuntimeError::NegativeDirectValue {
                    field: "constructor.forcing.precipitation_m"
                })
            ),
            "{result:?}"
        );
        assert_eq!(rows, 0);
        assert_eq!(observed, 0);
        assert_eq!(frame, before);
    }

    #[test]
    fn native_stream_late_thermal_failure_rolls_back_frame_and_callbacks() {
        let mut frame = native_stream_frame();
        let before = frame.clone();
        let mut rows = 0_usize;
        let mut observed = 0_usize;
        let result = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
                &mut frame,
                publication_metadata(),
                |_, _, _| {
                    let mut input = native_stream_input();
                    input
                        .native_ground_day_input
                        .as_mut()
                        .expect("packet")
                        .requests[23]
                        .forcing
                        .specific_humidity_kg_kg = -1.0;
                    Ok(input)
                },
                |_, _| {
                    rows += 1;
                    Ok(())
                },
                |_, _, _| observed += 1,
            );
        assert!(matches!(
            result,
            Err(DirectRuntimeError::DirectDayExecutionFailure { .. })
        ));
        assert_eq!(rows, 0);
        assert_eq!(observed, 0);
        assert_eq!(frame, before);
    }

    #[test]
    fn native_record_construction_rejects_missing_audit_before_legacy_row() {
        let frame = native_stream_frame();
        let before = frame.clone();
        let mut day = frame.seed_day_frame(0, 0).expect("native seed");
        let input = native_stream_input();
        DirectFrameExecutor::apply_publication_day_input(&mut day, &input).expect("bound input");
        let pre_day = DirectPublicationPreDayWaterBalance {
            depths_m: DirectPublicationPreDayWaterDepths {
                liquid: 0.0,
                frozen: 0.0,
                frost_net_liquid_delta: 0.0,
                frost_exchange_frozen_before: 0.0,
                frost_exchange_frozen_after: 0.0,
                watpdg: 0.0,
                watbtm: 0.0,
            },
        };
        assert!(matches!(
            crate::direct_runtime::DirectPublicationRecord::from_day_frame_with_water_balance(
                &day,
                &input,
                &frame.lanes[0],
                pre_day,
                None,
                None,
            ),
            Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "native daily receipt inventory"
            })
        ));
        assert_eq!(frame, before);
    }

    #[test]
    fn public_executor_routes_reject_unjoined_native_custody_before_mutation_or_callbacks() {
        let identity = DirectRunIdentity::new(91, 501, 1, 1).expect("identity");
        let lane = DirectLaneConstructorInputs::from_topology(0, 1, 1).expect("lane");
        let column = DirectNativeGroundInitialColumn {
            source_id: "qualified-native-source".to_string(),
            provider_id: "qualified-provider".to_string(),
            tile_id: "qualified-tile".to_string(),
            area_id: "qualified-area".to_string(),
            parameters: native_parameters(),
            state: native_state(),
        };
        let mut native_frame = DirectRunFrame::from_typed_inputs_with_native(
            DirectRunConstructorInputs::new(identity, vec![lane]),
            vec![Some(Box::new(column))],
        )
        .expect("native frame");
        let before_native = native_frame.clone();
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        assert!(matches!(
            executor.run_skeleton(&mut native_frame),
            Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                source: "native lane column"
            })
        ));
        assert_eq!(native_frame, before_native);
        assert!(
            native_frame.lanes[0]
                .native_ground_owner
                .as_ref()
                .expect("consumer")
                .consumer
                .last_identity()
                .is_none()
        );

        let mut packet_frame = DirectRunFrame::skeleton(identity).expect("packet frame");
        let before_packet = packet_frame.clone();
        let mut packet_input = calendar_input();
        packet_input.native_ground_day_input = Some(Box::new(qualified_native_packet()));
        assert!(matches!(
            executor.run_publication_capture_with_day_inputs(
                &mut packet_frame,
                publication_metadata(),
                &[packet_input],
            ),
            Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                source: "native hourly day packet"
            })
        ));
        assert_eq!(packet_frame, before_packet);

        let mut rows = 0_usize;
        let mut observed = 0_usize;
        let mut built = 0_usize;
        let native_hydraulic_day = native_day_with_packet(0, 1);
        native_frame.lanes[0].subsurface_layers =
            native_hydraulic_day.percolation_inputs.layers.clone();
        native_frame.lanes[0].water.soil_water_m = 0.015;
        let before_native_publication = native_frame.clone();
        let native_publication_result = executor
            .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
                &mut native_frame,
                publication_metadata(),
                |_, _, _| {
                    built += 1;
                    let mut input = calendar_input();
                    input.water_balance_pre_frozen_m = Some(0.0);
                    input.initial_soil_water_m = Some(0.015);
                    input.percolation_inputs =
                        Some(native_hydraulic_day.percolation_inputs.clone());
                    input.subsurface_compute_inputs =
                        Some(native_hydraulic_day.subsurface_compute_inputs.clone());
                    input.native_ground_day_input = Some(Box::new(qualified_native_packet()));
                    Ok(input)
                },
                |_, _| {
                    rows += 1;
                    Ok(())
                },
                |_, _, _| observed += 1,
            );
        assert!(
            matches!(
                native_publication_result,
                Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                    source: "native daily publication record"
                })
            ),
            "native publication result: {native_publication_result:?}"
        );
        // The publication module consumed the typed native record, then
        // rejected it before the legacy callback/commit boundary.
        assert_eq!(built, 1);
        assert_eq!(rows, 0);
        assert_eq!(observed, 0);
        assert_eq!(native_frame, before_native_publication);
    }

    #[test]
    fn dynamic_packet_callback_rejects_before_r3c_persistence_or_observation() {
        let identity = DirectRunIdentity::new(91, 501, 1, 1).expect("identity");
        let mut frame = DirectRunFrame::skeleton(identity).expect("frame");
        frame.lanes[0].area_m2 = 1.0;
        let before = frame.clone();
        let mut rows = 0_usize;
        let mut observed = 0_usize;
        let result = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
                &mut frame,
                publication_metadata(),
                |_, _, _| {
                    let mut input = calendar_input();
                    input.native_ground_day_input = Some(Box::new(qualified_native_packet()));
                    Ok(input)
                },
                |_, _| {
                    rows += 1;
                    Ok(())
                },
                |_, _, _| observed += 1,
            );
        assert!(
            matches!(
                result,
                Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                    source: "native hourly day packet"
                })
            ),
            "{result:?}"
        );
        assert_eq!(rows, 0);
        assert_eq!(observed, 0);
        assert_eq!(frame, before);
    }

    #[test]
    fn committed_legacy_lane_survives_later_dynamic_native_packet_rejection() {
        let identity = DirectRunIdentity::new(91, 501, 2, 1).expect("identity");
        let lanes = vec![
            DirectLaneConstructorInputs::from_topology(0, 2, 1).expect("lane zero"),
            DirectLaneConstructorInputs::from_topology(1, 2, 1).expect("lane one"),
        ];
        let mut frame = DirectRunFrame::from_constructor_inputs(DirectRunConstructorInputs::new(
            identity, lanes,
        ))
        .expect("two-lane frame");
        let mut rows = 0_usize;
        let mut observed = 0_usize;
        let mut post_lane_zero = None;
        let result = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
                &mut frame,
                publication_metadata(),
                |current, _, lane_index| {
                    let mut input = calendar_input();
                    input.water_balance_pre_frozen_m = Some(
                        current.lanes[lane_index]
                            .winter_column
                            .frost
                            .frwatc_frozen_water_after_m,
                    );
                    if lane_index == 1 {
                        input.native_ground_day_input = Some(Box::new(qualified_native_packet()));
                    }
                    Ok(input)
                },
                |_, _| {
                    rows += 1;
                    Ok(())
                },
                |committed, _, lane_index| {
                    observed += 1;
                    if lane_index == 0 {
                        post_lane_zero = Some(committed.clone());
                    }
                },
            );
        assert!(
            matches!(
                result,
                Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                    source: "native hourly day packet"
                })
            ),
            "{result:?}"
        );
        assert_eq!(rows, 1);
        assert_eq!(observed, 1);
        assert_eq!(frame, post_lane_zero.expect("lane zero checkpoint"));
    }

    #[test]
    fn committed_legacy_lane_survives_later_native_owned_apply_rejection() {
        let mut frame = legacy_then_native_stream_frame();
        let mut rows = 0_usize;
        let mut observed = 0_usize;
        let mut post_lane_zero = None;
        let result = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
                &mut frame,
                publication_metadata(),
                |current, _, lane_index| {
                    if lane_index == 1 {
                        let mut input = native_stream_input();
                        input
                            .native_ground_day_input
                            .as_mut()
                            .expect("packet")
                            .area_id = "wrong-area".to_string();
                        Ok(input)
                    } else {
                        let mut input = calendar_input();
                        input.water_balance_pre_frozen_m = Some(
                            current.lanes[lane_index]
                                .winter_column
                                .frost
                                .frwatc_frozen_water_after_m,
                        );
                        Ok(input)
                    }
                },
                |_, _| {
                    rows += 1;
                    Ok(())
                },
                |committed, _, lane_index| {
                    observed += 1;
                    if lane_index == 0 {
                        post_lane_zero = Some(committed.clone());
                    }
                },
            );
        assert!(
            matches!(
                result,
                Err(DirectRuntimeError::DirectDomainViolation {
                    field: "native_ground_day_input.immutable_binding"
                })
            ),
            "{result:?}"
        );
        assert_eq!(rows, 1);
        assert_eq!(observed, 1);
        assert_eq!(frame, post_lane_zero.expect("lane zero checkpoint"));
    }

    #[test]
    fn active_dynamic_packet_callback_rejects_before_r3c_persistence_or_observation() {
        let identity = DirectRunIdentity::new(91, 501, 1, 1).expect("identity");
        let mut frame = DirectRunFrame::skeleton(identity).expect("frame");
        frame.laned_active = Some(Box::new(laned_active::DirectLanedActiveConfig {
            lanes: vec![laned_active::DirectLanedActiveLaneConfig {
                slplen_m: 10.0,
                width_m: 10.0,
                mean_gradient: 0.01,
                skin_friction_coefficient_ko: 500.0,
                form_drag_coefficient: 0.0,
                roughness_element_height_m: 0.0,
                roughness_concentration: 0.0,
                vegetation_drag_coefficient: 0.0,
                canopy_height_m: None,
            }],
            mesh_policy: laned_active::DirectLanedActiveMeshPolicy::FixedCells { cells: 10 },
            max_dt_s: 300.0,
            trace_enabled: false,
            trace_detail_filter: None,
            step_trace_enabled: false,
        }));
        let before = frame.clone();
        let mut rows = 0_usize;
        let mut observed = 0_usize;
        let result = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_publication_stream_with_interleaved_day_inputs_day_frames_and_commit_observer(
                &mut frame,
                publication_metadata(),
                |_, _, _| {
                    let mut input = calendar_input();
                    input.native_ground_day_input = Some(Box::new(qualified_native_packet()));
                    Ok(input)
                },
                |_, _| {
                    rows += 1;
                    Ok(())
                },
                |_, _, _| observed += 1,
            );
        assert!(matches!(
            result,
            Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                source: "native hourly day packet"
            })
        ));
        assert_eq!(rows, 0);
        assert_eq!(observed, 0);
        assert_eq!(frame, before);
    }

    fn day_frame(day_index: usize, day_count: usize) -> DirectDayFrame {
        let identity = DirectRunIdentity::new(91, 501, 2, day_count)
            .expect("valid executor characterization identity");
        DirectDayFrame::seed(identity, 0, day_index).expect("valid executor day frame")
    }

    #[test]
    fn direct_day_candidate_has_no_native_column_until_a_qualified_input_binds_one() {
        let day = day_frame(0, 1);
        // SC-NATIVEGROUND-001 v9 825--849: a Direct day candidate, rather
        // than a campaign request, owns the normal caller's native state.
        assert!(day.native_ground_owner.is_none());
    }

    fn calendar_input() -> DirectPublicationDayInput {
        let mut input = DirectPublicationDayInput::calendar_only(DirectPublicationCalendarDay {
            year: 2026,
            julian_day: 1,
            month: 1,
            day_of_month: 1,
            water_year: 2026,
        });
        let mut evapotranspiration = DirectEvapotranspirationComputeInputs::zero();
        evapotranspiration.residue_mass_kg_m2 = 0.0;
        evapotranspiration.residue_mass_snapshot_day = Some(0);
        input.evapotranspiration_compute_inputs = Some(evapotranspiration);
        input
    }

    #[test]
    fn raw_pre_liquid_separates_initial_carried_and_post_frost_sources() {
        let identity = DirectRunIdentity::new(91, 501, 1, 2).expect("identity");
        let mut frame = DirectRunFrame::skeleton(identity).expect("frame");
        let lane = &mut frame.lanes[0];
        let mut layer = DirectSubsurfaceLayerState::neutral();
        layer.theta_m = 0.12;
        layer.residual_theta = 0.05;
        layer.depth_m = 0.4;
        layer.frozen_depth_m = 0.1;
        layer.frozen_water_m = 0.005;
        let raw_liquid_m = 0.12 + 0.05 * (0.4 - 0.1);
        let mut input = calendar_input();
        input.initial_soil_water_m = Some(raw_liquid_m);
        assert!(matches!(
            DirectFrameExecutor::publication_pre_day_raw_liquid(lane, &input, 0, &[]),
            Err(DirectRuntimeError::MissingDirectUpstream { .. })
        ));
        let mut initial = DirectPercolationInputs::neutral();
        initial.layers = vec![layer.clone()];
        input.percolation_inputs = Some(initial);
        assert_eq!(
            DirectFrameExecutor::publication_pre_day_raw_liquid(lane, &input, 0, &[])
                .expect("initialized raw")
                .to_bits(),
            raw_liquid_m.to_bits()
        );
        let mut selected = day_frame(0, 2);
        selected.water.soil_water_m = raw_liquid_m + 1.0e-5;
        selected
            .hydrology_projection_inputs
            .aggregate_storage_tolerance_m = 1.0e-9;
        assert!(matches!(
            DirectFrameExecutor::validate_publication_raw_pre_scalar(&selected, raw_liquid_m),
            Err(DirectRuntimeError::DirectClosureToleranceExceeded {
                field: "publication_input.raw_pre_scalar_consistency"
            })
        ));
        selected.water.soil_water_m = raw_liquid_m + 1.0e-12;
        DirectFrameExecutor::validate_publication_raw_pre_scalar(&selected, raw_liquid_m)
            .expect("existing projection tolerance only, not raw identity acceptance");
        input.initial_soil_water_m = Some(raw_liquid_m);
        assert!(matches!(
            DirectFrameExecutor::publication_pre_day_raw_liquid(lane, &input, 1, &[]),
            Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "raw pre-builder snapshot for replacement layers"
            })
        ));
        lane.subsurface_layers = vec![layer.clone()];
        lane.water.soil_water_m = raw_liquid_m + 1.0e-12;
        input.initial_soil_water_m = None;
        input.percolation_inputs = None;
        let carried = DirectFrameExecutor::publication_pre_day_raw_liquid(lane, &input, 1, &[])
            .expect("carried raw");
        assert_eq!(carried.to_bits(), raw_liquid_m.to_bits());
        assert_ne!(carried.to_bits(), lane.water.soil_water_m.to_bits());
        // The builder preserves the pre-exchange inventory even when its
        // hydrology payload already contains a thawed/adjusted layer vector.
        input.pre_builder_raw_layers = Some(vec![layer]);
        input.water_balance_pre_frozen_m = Some(0.005);
        let mut post_frost = DirectPercolationInputs::neutral();
        post_frost.layers[0].theta_m = raw_liquid_m + 0.005;
        post_frost.layers[0].residual_theta = 0.0;
        post_frost.layers[0].frozen_water_m = 0.0;
        input.percolation_inputs = Some(post_frost);
        assert_eq!(
            DirectFrameExecutor::publication_pre_day_raw_liquid(lane, &input, 0, &[])
                .expect("pre-frost snapshot")
                .to_bits(),
            raw_liquid_m.to_bits()
        );
        assert_eq!(input.water_balance_pre_frozen_m, Some(0.005));
    }

    #[test]
    fn cqr_apply_publication_input_covers_optional_payloads_and_guard_priority() {
        let mut day = day_frame(0, 1);
        let mut input = calendar_input();
        input.precipitation_m = 0.01;
        input.effective_temperature_c = 2.0;
        input.interception_m = 0.001;
        input.canopy_cover_fraction = Some(0.5);
        input.initial_soil_water_m = Some(0.2);
        input.storage_input_inputs = Some(day.storage_input_inputs);
        input.liquid_input_inputs = Some(day.liquid_input_inputs);
        input.percolation_inputs = Some(DirectPercolationInputs::neutral());
        input.infiltration_depression_inputs = Some(day.infiltration_depression_inputs.clone());
        input.subsurface_compute_inputs = Some(DirectSubsurfaceComputeInputs::neutral());
        input.decomposition_inputs = Some(*day.decomposition_inputs);
        input.residue_partition_inputs = Some(day.residue_partition_inputs);
        input.annual_growth_inputs = Some(day.annual_growth_inputs);
        input.perennial_growth_inputs = Some(day.perennial_growth_inputs);
        let mut et = day.evapotranspiration_compute_inputs.clone();
        et.stage_state = None;
        input.evapotranspiration_compute_inputs = Some(et);
        input.snow_coupling_inputs = Some(day.snow_coupling_inputs.clone());
        input.hydrology_projection_inputs = Some(day.hydrology_projection_inputs);
        input.erosion_inputs = Some(day.erosion_inputs.clone());
        input.frost_storage_liquid_delta_m = Some(-0.001);
        input.frost_layer_carry_projection = Some(Vec::new());
        DirectFrameExecutor::apply_publication_day_input(&mut day, &input)
            .expect("complete optional publication payload");
        assert!((day.forcing.precipitation_m - 0.01).abs() < f64::EPSILON);
        assert!((day.water.soil_water_m - 0.2).abs() < f64::EPSILON);
        assert_eq!(day.frost_storage_liquid_delta_m, Some(-0.001));

        let mut fallback = calendar_input();
        fallback.precipitation_m = 0.02;
        DirectFrameExecutor::apply_publication_day_input(&mut day, &fallback)
            .expect("precipitation fallback liquid handoff");
        assert!((day.liquid_input_inputs.liquid_input_handoff_m - 0.02).abs() < f64::EPSILON);

        let mut invalid = calendar_input();
        invalid.precipitation_m = -1.0;
        invalid.effective_temperature_c = f64::NAN;
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &invalid),
            Err(DirectRuntimeError::NegativeDirectValue {
                field: "publication_input.precipitation_m"
            })
        ));
        invalid.precipitation_m = 0.0;
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &invalid),
            Err(DirectRuntimeError::NonFiniteDirectValue {
                field: "publication_input.effective_temperature_c"
            })
        ));
        invalid.effective_temperature_c = 0.0;
        invalid.canopy_cover_fraction = Some(1.1);
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &invalid),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "publication_input.canopy_cover_fraction"
            })
        ));
        invalid.canopy_cover_fraction = Some(f64::NAN);
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &invalid),
            Err(DirectRuntimeError::NonFiniteDirectValue {
                field: "publication_input.canopy_cover_fraction"
            })
        ));
        invalid.canopy_cover_fraction = None;
        invalid.initial_soil_water_m = Some(-0.1);
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &invalid),
            Err(DirectRuntimeError::NegativeDirectValue {
                field: "publication_input.initial_soil_water_m"
            })
        ));
        invalid.initial_soil_water_m = None;
        invalid.frost_storage_liquid_delta_m = Some(f64::NAN);
        assert!(matches!(
            DirectFrameExecutor::apply_publication_day_input(&mut day, &invalid),
            Err(DirectRuntimeError::NonFiniteDirectValue {
                field: "publication_input.frost_storage_liquid_delta_m"
            })
        ));
    }

    #[test]
    fn cqr_executor_mode_and_phase_status_cover_both_lifecycle_arms() {
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        assert_eq!(executor.mode(), DirectExecutorMode::ProductionDirect);

        let mut counters = DirectExecutionCounters::default();
        counters.record_phase_status(
            DirectPhaseKind::Normalization,
            DirectPhaseLifecycleStatus::Executed,
        );
        counters.record_phase_status(
            DirectPhaseKind::StorageBounds,
            DirectPhaseLifecycleStatus::Hold,
        );
        let counts = counters.phase_status_counts();
        assert!(counts.iter().any(|count| {
            count.phase == DirectPhaseKind::Normalization
                && count.status == DirectPhaseLifecycleStatus::Executed
                && count.count == 1
        }));
        assert!(counts.iter().any(|count| {
            count.phase == DirectPhaseKind::StorageBounds
                && count.status == DirectPhaseLifecycleStatus::Hold
                && count.count == 1
        }));
    }

    #[test]
    fn cqr_active_selector_and_first_day_empty_layer_payloads_take_guarded_branches() {
        let identity = DirectRunIdentity::new(94, 501, 1, 1)
            .expect("valid selector characterization identity");
        let mut frame = DirectRunFrame::skeleton(identity).expect("selector frame");
        frame.laned_active = Some(Box::new(laned_active::DirectLanedActiveConfig {
            lanes: vec![laned_active::DirectLanedActiveLaneConfig {
                slplen_m: 10.0,
                width_m: 10.0,
                mean_gradient: 0.01,
                skin_friction_coefficient_ko: 500.0,
                form_drag_coefficient: 0.0,
                roughness_element_height_m: 0.0,
                roughness_concentration: 0.0,
                vegetation_drag_coefficient: 0.0,
                canopy_height_m: None,
            }],
            mesh_policy: laned_active::DirectLanedActiveMeshPolicy::FixedCells { cells: 10 },
            max_dt_s: 300.0,
            trace_enabled: false,
            trace_detail_filter: None,
            step_trace_enabled: false,
        }));
        assert!(matches!(
            DirectFrameExecutor::new(DirectExecutorMode::ShadowOnly).run_skeleton(&mut frame),
            Err(DirectRuntimeError::DirectKernelGuardFailure {
                phase: "laned_active_selector",
                ..
            })
        ));

        let mut day = day_frame(0, 1);
        day.percolation_inputs = DirectPercolationInputs::neutral();
        day.subsurface_compute_inputs = DirectSubsurfaceComputeInputs::neutral();
        let mut input = calendar_input();
        let mut percolation = DirectPercolationInputs::neutral();
        percolation.layers.clear();
        input.percolation_inputs = Some(percolation);
        let mut subsurface = DirectSubsurfaceComputeInputs::neutral();
        subsurface.layers.clear();
        input.subsurface_compute_inputs = Some(subsurface);
        DirectFrameExecutor::apply_publication_day_input(&mut day, &input)
            .expect("first-day empty layers inherit seeded layers");
        assert_eq!(day.percolation_inputs.layers.len(), 1);
        assert_eq!(day.subsurface_compute_inputs.layers.len(), 1);
    }

    #[test]
    fn cqr_publication_layer_inputs_cover_carry_forward_and_cardinality_guards() {
        let mut day = day_frame(1, 2);
        day.percolation_inputs = DirectPercolationInputs::neutral();
        day.subsurface_compute_inputs = DirectSubsurfaceComputeInputs::neutral();
        day.water.soil_water_m = 0.25;

        let mut input = calendar_input();
        let mut percolation = DirectPercolationInputs::neutral();
        percolation.layers.clear();
        input.percolation_inputs = Some(percolation);
        let mut subsurface = DirectSubsurfaceComputeInputs::neutral();
        subsurface.layers.clear();
        input.subsurface_compute_inputs = Some(subsurface);
        DirectFrameExecutor::apply_publication_day_input(&mut day, &input)
            .expect("empty later-day layer payloads carry forward");
        assert_eq!(day.percolation_inputs.layers.len(), 1);
        assert!((day.percolation_inputs.soil_water_initial_m - 0.25).abs() < f64::EPSILON);
        assert_eq!(day.subsurface_compute_inputs.layers.len(), 1);

        let mut bad_percolation = DirectPercolationInputs::neutral();
        bad_percolation
            .layers
            .push(DirectSubsurfaceLayerState::neutral());
        input.percolation_inputs = Some(bad_percolation);
        assert!(matches!(
            DirectFrameExecutor::apply_publication_percolation_input(&mut day, &input),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "publication_input.percolation_layers"
            })
        ));

        let mut bad_subsurface = DirectSubsurfaceComputeInputs::neutral();
        bad_subsurface
            .layers
            .push(DirectSubsurfaceLayerInputs::neutral());
        input.subsurface_compute_inputs = Some(bad_subsurface);
        assert!(matches!(
            DirectFrameExecutor::apply_publication_subsurface_input(&mut day, &input),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "publication_input.subsurface_layers"
            })
        ));
    }

    fn erosion_publisher_fixture() -> (DirectRunFrame, DirectDayFrame) {
        let identity =
            DirectRunIdentity::new(92, 501, 2, 1).expect("valid erosion publisher identity");
        let frame = DirectRunFrame::skeleton(identity).expect("erosion publisher frame");
        let mut day = DirectDayFrame::seed(identity, 0, 0).expect("erosion publisher day");
        day.erosion_inputs.wave1_operand_seed.enabled = true;
        day.erosion_inputs.wave1_operand_seed.efflen_m = 2.0;
        day.erosion_inputs.wave1_operand_seed.field_width_m = 4.0;
        day.wave1_hourly_plan
            .push((0, DirectWave1ContinuityInputs::zero()));
        (frame, day)
    }

    #[test]
    fn cqr_erosion_inflow_publisher_covers_errors_and_downstream_publication() {
        let (mut frame, mut day) = erosion_publisher_fixture();
        let mut inactive = day.clone();
        inactive.erosion_inputs.wave1_operand_seed.enabled = false;
        assert!(
            !DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &inactive)
                .expect("inactive erosion lane")
        );
        let downstream_lane_id = frame.lanes[0].downstream_lane_id;
        frame.lanes[0].downstream_lane_id = 0;
        assert!(
            !DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &day)
                .expect("terminal erosion lane")
        );
        frame.lanes[0].downstream_lane_id = downstream_lane_id;
        assert!(matches!(
            DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &day),
            Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "E.3 erosion inflow publisher peak-runoff producer"
            })
        ));
        day.peak_runoff_shadow_projection = Some(DirectPeakRunoffShadowProjection {
            lane_index: 0,
            day_index: 0,
            q_runoff_m: 0.024,
            peak_runoff_rate_m_s: 1.0,
            runoff_duration_s: 3600.0,
            peak_hour_index: Some(0),
            method_branch: 1.0,
            tstar: 0.0,
            qpstar: 0.0,
            vstar: 0.0,
        });
        assert!(matches!(
            DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &day),
            Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "E.3 erosion inflow publisher continuity state"
            })
        ));
        day.erosion.wave1_continuity = Some(Box::new(DirectWave1ContinuityState::inactive()));
        assert!(matches!(
            DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &day),
            Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "E.3 erosion inflow publisher hourly sediment surface"
            })
        ));
        day.erosion_downstream_operands
            .publication
            .hourly_sediment_mass_kg = Some([3.6; 24]);
        day.wave1_hourly_weights = [1.0 / 24.0; 24];
        assert!(
            DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &day)
                .expect("erosion inflow publication")
        );
        let intake = frame.lanes[1]
            .erosion_inflow_intake
            .as_ref()
            .expect("downstream erosion intake");
        assert!((intake.hourly_qsout_kg_m_s[0] - 0.00025).abs() < f64::EPSILON);
        assert!(
            intake
                .exit_fractions
                .iter()
                .all(|value| value.abs() < f64::EPSILON)
        );

        day.erosion_downstream_operands
            .publication
            .sediment_concentration_kg_m3 = Some([1.0, 1.0, 2.0, 0.0, 0.0]);
        DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &day)
            .expect("positive concentration publication");
        let expected = [0.25, 0.25, 0.5, 0.0, 0.0];
        let actual = frame.lanes[1]
            .erosion_inflow_intake
            .as_ref()
            .expect("updated intake")
            .exit_fractions;
        assert!(
            actual
                .iter()
                .zip(expected)
                .all(|(actual, expected)| (actual - expected).abs() < f64::EPSILON)
        );

        day.erosion_inputs.wave1_operand_seed.field_width_m = 0.0;
        assert!(matches!(
            DirectFrameExecutor::publish_erosion_inflow_to_downstream(&mut frame, &day),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "erosion.inflow_publisher.geometry"
            })
        ));
    }

    #[test]
    fn cqr_day_execution_failure_preserves_context_and_runoff_diagnostics() {
        let mut day = day_frame(0, 1);
        let ordinary = DirectFrameExecutor::day_execution_failure(
            &day,
            1,
            2,
            &DirectRuntimeError::DirectDomainViolation { field: "ordinary" },
        );
        assert!(matches!(
            ordinary,
            DirectRuntimeError::DirectDayExecutionFailure {
                lane_index: 1,
                day_index: 2,
                ..
            }
        ));

        day.runoff_partition_inputs.liquid_input_m = 0.1;
        day.runoff_partition_inputs.runon_input_m = 0.2;
        day.storage_reconciliation_inputs.precip_input_m = 0.3;
        let detailed = DirectFrameExecutor::day_execution_failure(
            &day,
            0,
            0,
            &DirectRuntimeError::NegativeDirectValue {
                field: "runoff_partition.partition_runoff_m",
            },
        );
        let DirectRuntimeError::DirectDayExecutionFailure { detail, .. } = detailed else {
            panic!("expected wrapped day failure")
        };
        assert!(detail.contains("liquid_input_m=0.1"));
        assert!(detail.contains("runon_input_m=0.2"));
        assert!(detail.contains("storage_precip_input_m=0.3"));
    }

    #[test]
    fn cqr_day_execution_failure_enriches_aggregate_storage_context() {
        let identity =
            DirectRunIdentity::new(93, 501, 1, 1).expect("valid aggregate diagnostic identity");
        let mut frame = DirectRunFrame::skeleton(identity).expect("aggregate diagnostic frame");
        frame.lanes[0].area_m2 = 100.0;
        // This skeleton fixture explicitly has no frozen store; bind the
        // required evidence operand from that fixture state rather than
        // weakening the production missing-authority guard.
        let frozen_pre_day_m = frame.lanes[0]
            .winter_column
            .frost
            .frwatc_frozen_water_after_m;
        assert_eq!(frozen_pre_day_m.to_bits(), 0.0_f64.to_bits());
        let mut input = calendar_input();
        input.water_balance_pre_frozen_m = Some(frozen_pre_day_m);
        let mut enriched = false;
        DirectFrameExecutor::new(DirectExecutorMode::ShadowOnly)
            .run_publication_stream_with_interleaved_day_inputs_and_day_frames(
                &mut frame,
                DirectPublicationRunMetadata {
                    run_name: "cqr_aggregate_diagnostic".to_string(),
                    runtime_selection: "direct".to_string(),
                    output_policy: "test".to_string(),
                },
                |_, _, _| Ok(input.clone()),
                |_, day_frame| {
                    let wrapped = DirectFrameExecutor::day_execution_failure(
                        day_frame,
                        0,
                        0,
                        &DirectRuntimeError::DirectClosureToleranceExceeded {
                            field: "hydrology_projection.aggregate_storage_delta_m",
                        },
                    );
                    let DirectRuntimeError::DirectDayExecutionFailure { detail, .. } = wrapped
                    else {
                        panic!("expected wrapped aggregate diagnostic")
                    };
                    enriched = detail.contains("aggregate_storage_from_layers_m=")
                        && detail.contains("frozen_layer_storage_m=");
                    Ok(())
                },
            )
            .expect("aggregate diagnostic publication stream");
        assert!(enriched);
    }
}

#[cfg(test)]
// Exact comparisons assert custody and branch equivalence, not numerical fit.
#[allow(clippy::float_cmp)]
mod hourly_coupling_tests {
    use super::*;

    fn timed_day(hour: usize) -> DirectDayFrame {
        let mut day =
            DirectDayFrame::seed(DirectRunIdentity::new(7, 2637, 1, 1).unwrap(), 0, 0).unwrap();
        let layer = DirectSubsurfaceLayerInputs {
            theta_m: 0.0,
            field_capacity_m: 0.005,
            upper_limit_m: 0.1,
            conductivity_m_s: 1e-8,
            depth_m: 0.2,
            residual_theta: 0.0,
            frozen_depth_m: 0.0,
            frozen_water_m: 0.0,
            porosity: 0.5,
            field_capacity_theta: 0.025,
            coca: 1.0,
            lateral_conductivity_m_s: 1e-8,
        };
        day.water.soil_water_m = 0.0;
        day.normalization_inputs.storage_initial_m = 0.0;
        day.normalization_inputs.precipitation_m = 0.02;
        day.forcing.precipitation_m = 0.02;
        day.storage_input_inputs.precip_input_handoff_m = Some(0.02);
        day.storage_reconciliation_inputs.closure_tolerance_m = 1e-12;
        day.hydrology_projection_inputs
            .aggregate_storage_tolerance_m = 1e-12;
        day.liquid_input_inputs.liquid_input_handoff_m = 0.02;
        day.percolation_inputs.soil_water_initial_m = 0.0;
        day.percolation_inputs.layers = vec![DirectSubsurfaceLayerState::from(layer.clone())];
        day.percolation_inputs.lane_substeps = 24;
        day.percolation_inputs.water_balance_cadence = crate::DirectWaterBalanceCadence::Hourly;
        day.percolation_inputs.restrictive_layer_enabled = false;
        day.subsurface_compute_inputs.layers = vec![layer];
        day.subsurface_compute_inputs.lane_substeps = 24;
        day.subsurface_compute_inputs.avg_slope = 0.0;
        day.subsurface_compute_inputs.soil_depth_m = 0.2;
        day.subsurface_compute_inputs.drain_enabled = false;
        day.evapotranspiration_compute_inputs
            .residue_mass_snapshot_day = Some(0);
        day.evapotranspiration_compute_inputs.et_demand_m = 0.0;
        let start_s = f64::from(u32::try_from(hour).unwrap()) * 3600.0;
        day.infiltration_depression_inputs.producer_inputs =
            Some(DirectWb14InfiltrationProducerInputs {
                hyetograph: vec![DirectWb14HyetographInterval {
                    start_s,
                    end_s: start_s + 3600.0,
                    intensity_m_s: 0.02 / 3600.0,
                }],
                hourly_additional_supply_m: [0.0; 24],
                effective_conductivity_m_s: 1.0,
                matric_potential_m: 0.01,
                storage_capacity_m: 0.1,
                depression_storage_capacity_m: 0.0,
            });
        day
    }

    #[test]
    fn hphys0321_real_hourly_consumer_preserves_early_vs_late_ingress() {
        let _guard = crate::tests::direct_runtime_test_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut early = timed_day(0);
        let mut late = timed_day(23);
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut early,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .unwrap_or_else(|e| {
            panic!(
                "{e:?}; storage={:?}; water={:?}; perc={:?}; et={:?}; sub={:?}",
                early.storage_reconciliation_inputs,
                early.water,
                early.percolation,
                early.evapotranspiration_compute,
                early.subsurface_compute
            )
        });
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut late,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .unwrap();
        // No lateral/ET loss: early ingress permits 24 bottom seepage steps;
        // hour24 ingress permits one. A uniform daily scalar split aliases both.
        assert!((early.percolation.deep_seepage_m - 0.000_864).abs() < 1e-12);
        assert!((late.percolation.deep_seepage_m - 0.000_036).abs() < 1e-12);
        assert!((early.water.soil_water_m + early.percolation.deep_seepage_m - 0.02).abs() < 1e-12);
        assert!((late.water.soil_water_m + late.percolation.deep_seepage_m - 0.02).abs() < 1e-12);
    }
    #[test]
    fn hphys0321_source_bins_close_and_depression_enters_soil_once() {
        let _guard = crate::tests::direct_runtime_test_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(0);
        day.forcing.precipitation_m = 0.04;
        day.normalization_inputs.precipitation_m = 0.04;
        day.storage_input_inputs.precip_input_handoff_m = Some(0.04);
        day.liquid_input_inputs.liquid_input_handoff_m = 0.04;
        let producer = day
            .infiltration_depression_inputs
            .producer_inputs
            .as_mut()
            .unwrap();
        producer.storage_capacity_m = 0.005;
        producer.depression_storage_capacity_m = 0.003;
        producer.hyetograph.push(DirectWb14HyetographInterval {
            start_s: 82800.0,
            end_s: 86400.0,
            intensity_m_s: 0.02 / 3600.0,
        });
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut day,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .unwrap();
        let infiltration = day.wb14_hourly_infiltration_m.unwrap();
        let retention = day.wb14_hourly_depression_retention_m.unwrap();
        for h in 0..24 {
            let supplied = if h == 0 || h == 23 { 0.02 } else { 0.0 };
            assert!(
                (supplied - infiltration[h] - retention[h] - day.wb14_hourly_excess_m[h]).abs()
                    < 1e-12
            );
        }
        assert!((infiltration[0] - 0.005).abs() < 1e-12);
        assert!((retention[0] - 0.003).abs() < 1e-12);
        assert_eq!(infiltration[23], 0.0);
        assert_eq!(retention[23], 0.0);
        assert!((day.water.soil_water_m + day.deep_seepage.deep_seepage_m - 0.008).abs() < 1e-12);
        assert!((day.water.runoff_m - 0.032).abs() < 1e-12);
    }

    #[test]
    fn hphys0321_daily_regime_remains_a_single_pass() {
        let _guard = crate::tests::direct_runtime_test_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(23);
        day.percolation_inputs.water_balance_cadence = crate::DirectWaterBalanceCadence::Daily;
        day.percolation_inputs.lane_substeps = 1;
        day.subsurface_compute_inputs.lane_substeps = 1;
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut day,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .unwrap();
        let exponent = -2.655 / (0.005_f64 / 0.1).log10();
        let expected = 86400.0 * 1e-8 * (0.02_f64 / 0.1).powf(exponent).max(0.002);
        assert!((day.percolation.deep_seepage_m - expected).abs() < 1e-12);
        assert!((day.water.soil_water_m + expected - 0.02).abs() < 1e-12);
    }

    #[test]
    fn hphys0321_hour24_missing_selector_rolls_back_complete_day() {
        let _guard = crate::tests::direct_runtime_test_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(23);
        let mut top = day.percolation_inputs.layers[0].clone();
        top.field_capacity_m = 0.0;
        top.conductivity_m_s = 1.0;
        let mut lower = top.clone();
        lower.theta_m = 0.00599;
        lower.field_capacity_m = 0.01;
        lower.upper_limit_m = 0.01;
        lower.frozen_water_m = 0.004;
        day.percolation_inputs.layers = vec![top, lower];
        day.percolation_inputs.soil_water_initial_m = 0.00599;
        day.water.soil_water_m = 0.00599;
        day.normalization_inputs.storage_initial_m = 0.00599;
        day.percolation_inputs.restrictive_layer_enabled = true;
        day.percolation_inputs.restrictive_layer_conductivity_m_s = 0.0;
        day.percolation_inputs.restrictive_layer_thickness_m = 0.2;
        day.subsurface_compute_inputs.layers = day
            .percolation_inputs
            .layers
            .iter()
            .map(|l| DirectSubsurfaceLayerInputs {
                theta_m: l.theta_m,
                field_capacity_m: l.field_capacity_m,
                upper_limit_m: l.upper_limit_m,
                conductivity_m_s: l.conductivity_m_s,
                depth_m: l.depth_m,
                residual_theta: l.residual_theta,
                frozen_depth_m: l.frozen_depth_m,
                frozen_water_m: l.frozen_water_m,
                porosity: l.porosity,
                field_capacity_theta: l.field_capacity_theta,
                coca: l.coca,
                lateral_conductivity_m_s: l.lateral_conductivity_m_s,
            })
            .collect();
        day.subsurface_compute_inputs.soil_depth_m = 0.4;
        day.hydrology_projection_inputs.frozen_soil_water_m = 0.004;
        let before = day.clone();
        let mut counters = DirectExecutionCounters::default();
        let before_counters = counters;
        let audit_before = direct_runtime_audit_snapshot();
        let trace_path = std::env::var_os("OPENWEPP_R7H_SUBSURFACE_SATURATION_TRACE_PATH")
            .map(std::path::PathBuf::from);
        let trace_before = trace_path
            .as_ref()
            .and_then(|path| std::fs::read(path).ok());
        let result = DirectFrameExecutor::run_day_spans_hydrology(&mut day, &mut counters, None);
        assert!(
            matches!(
                result,
                Err(DirectRuntimeError::MissingDirectUpstream {
                    upstream: "baseline fin selector"
                })
            ),
            "{result:?}"
        );
        assert_eq!(day, before);
        assert_eq!(counters, before_counters);
        assert_eq!(direct_runtime_audit_snapshot(), audit_before);
        if let Some(path) = &trace_path {
            assert_eq!(std::fs::read(path).ok(), trace_before);
        }
        let mut inactive = before.clone();
        inactive.evapotranspiration_compute_inputs.baseline_fin =
            Some(crate::direct_runtime::DirectBaselineFin::diagnostic(0.0));
        DirectFrameExecutor::run_day_spans_hydrology(&mut inactive, &mut counters, None).unwrap();
        let mut active = before;
        active.evapotranspiration_compute_inputs.baseline_fin =
            Some(crate::direct_runtime::DirectBaselineFin::diagnostic(2e-6));
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut active,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .unwrap();
        assert!(inactive.subsurface_compute.layer_state_after[1].theta_m > 0.006);
        assert!((active.subsurface_compute.layer_state_after[1].theta_m - 0.006).abs() < 1e-12);
        for candidate in [&inactive, &active] {
            assert!((candidate.water.soil_water_m - 0.02599).abs() < 1e-12);
        }
    }

    #[test]
    fn hphys0321_manual_wetting_includes_retention() {
        let _guard = crate::tests::direct_runtime_test_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(0);
        let producer = day
            .infiltration_depression_inputs
            .producer_inputs
            .as_mut()
            .unwrap();
        producer.storage_capacity_m = 0.005;
        producer.depression_storage_capacity_m = 0.003;
        day.run_r4k_infiltration_depression_span().unwrap();
        assert!(
            (day.evapotranspiration_compute_inputs
                .same_pass_infiltration_m
                - 0.008)
                .abs()
                < 1e-12
        );
        day.infiltration_depression_inputs.producer_inputs = None;
        day.run_r4k_infiltration_depression_span().unwrap();
        assert!(day.wb14_hourly_infiltration_m.is_none());
        assert!(day.wb14_hourly_depression_retention_m.is_none());
    }

    #[test]
    fn hphys0321_cross_hour_infiltration_matches_explicit_segments() {
        let _guard = crate::tests::direct_runtime_test_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut whole = timed_day(0);
        let producer = whole
            .infiltration_depression_inputs
            .producer_inputs
            .as_mut()
            .unwrap();
        producer.effective_conductivity_m_s = 1e-6;
        producer.matric_potential_m = 0.02;
        producer.hyetograph = vec![DirectWb14HyetographInterval {
            start_s: 1800.0,
            end_s: 5400.0,
            intensity_m_s: 0.02 / 3600.0,
        }];
        let mut split = whole.clone();
        split
            .infiltration_depression_inputs
            .producer_inputs
            .as_mut()
            .unwrap()
            .hyetograph = vec![
            DirectWb14HyetographInterval {
                start_s: 1800.0,
                end_s: 3600.0,
                intensity_m_s: 0.02 / 3600.0,
            },
            DirectWb14HyetographInterval {
                start_s: 3600.0,
                end_s: 5400.0,
                intensity_m_s: 0.02 / 3600.0,
            },
        ];
        whole.run_r4k_infiltration_depression_span().unwrap();
        split.run_r4k_infiltration_depression_span().unwrap();
        assert_eq!(
            whole.wb14_hourly_infiltration_m,
            split.wb14_hourly_infiltration_m
        );
        assert_eq!(whole.wb14_hourly_excess_m, split.wb14_hourly_excess_m);
    }

    #[test]
    fn hphys0321_daily_mofe_bins_do_not_select_hourly_cadence() {
        let _guard = crate::tests::direct_runtime_test_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut early = timed_day(0);
        early.percolation_inputs.water_balance_cadence = crate::DirectWaterBalanceCadence::Daily;
        early
            .subsurface_compute_inputs
            .mofe_hourly_carry_arrays_enabled = true;
        let mut late = timed_day(23);
        late.percolation_inputs.water_balance_cadence = crate::DirectWaterBalanceCadence::Daily;
        late.subsurface_compute_inputs
            .mofe_hourly_carry_arrays_enabled = true;
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut early,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .unwrap();
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut late,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .unwrap();
        assert_eq!(
            early.percolation.deep_seepage_m,
            late.percolation.deep_seepage_m
        );
        assert_eq!(early.water.soil_water_m, late.water.soil_water_m);
    }

    #[test]
    fn hphys0321_shared_layer_basis_mismatch_is_transactional() {
        let _guard = crate::tests::direct_runtime_test_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(0);
        day.subsurface_compute_inputs.layers[0].residual_theta = 0.01;
        let before = day.clone();
        let result = DirectFrameExecutor::run_day_spans_hydrology(
            &mut day,
            &mut DirectExecutionCounters::default(),
            None,
        );
        assert!(
            matches!(
                result,
                Err(DirectRuntimeError::DirectDomainViolation {
                    field: "hourly_hydrology.layer_parameter_identity"
                })
            ),
            "{result:?}"
        );
        assert_eq!(day, before);
    }

    #[test]
    fn hphys0321_single_ofe_hourly_saturation_is_source_timed() {
        let _guard = crate::tests::direct_runtime_test_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(0);
        day.percolation_inputs.layers[0].upper_limit_m = 0.01;
        day.subsurface_compute_inputs.layers[0].upper_limit_m = 0.01;
        DirectFrameExecutor::run_day_spans_hydrology(
            &mut day,
            &mut DirectExecutionCounters::default(),
            None,
        )
        .unwrap();
        let saturation = day.subsurface_compute.hourly_saturation_carry_m;
        assert!((saturation[0] - 0.009_964).abs() < 1e-12);
        assert!(saturation[1..].iter().all(|s| *s == 0.0));
        assert!((day.water.runoff_m - saturation[0]).abs() < 1e-12);
        assert!(
            (day.water.soil_water_m + day.water.runoff_m + day.deep_seepage.deep_seepage_m - 0.02)
                .abs()
                < 1e-12
        );
    }

    #[test]
    fn hphys0321_diagnostic_trace_transaction_discards_failure() {
        let path = std::env::temp_dir().join(format!(
            "openwepp-hphys0321-trace-{}.jsonl",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let _candidate = HydrologyDiagnosticsGuard::begin().unwrap();
            append_direct_trace(&path, "failed candidate\n");
            assert!(!path.exists());
        }
        assert!(!path.exists());
        let candidate = HydrologyDiagnosticsGuard::begin().unwrap();
        append_direct_trace(&path, "successful hydrology\n");
        candidate.commit();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "successful hydrology\n"
        );
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn hphys0321_interleaved_reports_reconstruct_storage() {
        let _guard = crate::tests::direct_runtime_test_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(0);
        day.percolation_inputs.layers[0].upper_limit_m = 0.01;
        day.subsurface_compute_inputs.layers[0].upper_limit_m = 0.01;
        day.subsurface_compute_inputs.avg_slope = 0.05;
        day.evapotranspiration_compute_inputs.et_demand_m = 0.001;
        DirectFrameExecutor::run_day_spans(&mut day, &mut DirectExecutionCounters::default(), None)
            .unwrap();
        let p = &day.percolation;
        let u = &day.subsurface_compute;
        let before_et = p.interleaved_ledger.unwrap();
        let after_tail = u.interleaved_ledger.unwrap();
        assert_eq!(before_et.completed_tail_hours, 23);
        assert_eq!(after_tail.completed_tail_hours, 24);
        assert_eq!(before_et.soil_evaporation_m, 0.0);
        assert!(after_tail.soil_evaporation_m > 0.0);
        for (initial, final_storage, ledger) in [
            (p.soil_water_before_m, p.soil_water_after_m, before_et),
            (u.soil_water_before_m, u.soil_water_after_m, after_tail),
        ] {
            let reconstructed = initial
                + ledger.infiltration_m
                + ledger.depression_retention_m
                + ledger.surface_storage_return_m
                + ledger.frost_local_projection_m
                - ledger.deep_seepage_m
                - ledger.soil_evaporation_m
                - ledger.tile_drainage_m
                - ledger.lateral_flow_m
                - ledger.saturation_runoff_m;
            assert!((reconstructed - final_storage).abs() < 1e-14);
        }
        assert_eq!(
            after_tail.saturation_runoff_m,
            u.hourly_saturation_carry_m.iter().sum::<f64>()
        );
        assert_eq!(
            after_tail.lateral_flow_m,
            u.lateral_layer_withdrawal_m.iter().sum::<f64>()
        );
        assert_eq!(after_tail.deep_seepage_m, p.per_layer_flux_m[0]);
        let raw_final: f64 = u
            .layer_state_after
            .iter()
            .map(|l| l.theta_m + l.residual_theta * (l.depth_m - l.frozen_depth_m))
            .sum();
        assert_eq!(raw_final, u.soil_water_after_m);
        assert_eq!(
            day.percolation_downstream_operands.interleaved_ledger,
            Some(before_et)
        );
        assert_eq!(
            day.percolation_shadow_projection
                .as_ref()
                .unwrap()
                .interleaved_ledger,
            Some(before_et)
        );
        assert_eq!(
            day.subsurface_compute_downstream_operands
                .interleaved_ledger,
            Some(after_tail)
        );
        assert_eq!(
            day.subsurface_compute_shadow_projection
                .as_ref()
                .unwrap()
                .interleaved_ledger,
            Some(after_tail)
        );
    }

    /// Frozen synthetic cost protocol: one warmup, five batches of 2000 full
    /// day pipelines. External process CPU includes startup and warmup.
    #[test]
    #[ignore = "explicit frozen release cost measurement only"]
    #[allow(clippy::assertions_on_constants)] // Ignored debug test must refuse measurement at runtime.
    fn hphys0321_fixed_release_cost() {
        assert!(!cfg!(debug_assertions), "release build required");
        let fixture = timed_day(0);
        let run = || {
            let mut day = fixture.clone();
            DirectFrameExecutor::run_day_spans(
                &mut day,
                &mut DirectExecutionCounters::default(),
                None,
            )
            .unwrap();
            std::hint::black_box(day);
        };
        run();
        for batch in 0..5 {
            let start = std::time::Instant::now();
            for _ in 0..2000 {
                run();
            }
            println!(
                "batch={batch} completed_ofe_days=2000 wall_ns={}",
                start.elapsed().as_nanos()
            );
        }
    }

    #[test]
    fn hphys0321_consumer_rejects_hourly_mass_moved_between_bins() {
        let _guard = crate::tests::direct_runtime_test_lock()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut day = timed_day(0);
        day.run_r4k_infiltration_depression_span().unwrap();
        let infiltration = day.wb14_hourly_infiltration_m.as_mut().unwrap();
        infiltration[0] -= 0.001;
        infiltration[1] += 0.001; // Daily total still closes.
        let result = day.run_hourly_hydrology_span(None);
        assert!(matches!(
            result,
            Err(DirectRuntimeError::DirectClosureToleranceExceeded {
                field: "hourly_hydrology.source_closure_m"
            })
        ));
    }

    #[test]
    fn supplied_native_v3_requires_retained_management_receipt_before_growth() {
        let frame = DirectRunFrame::skeleton(
            DirectRunIdentity::new(91, 501, 1, 1).expect("valid single-lane identity"),
        )
        .expect("single-lane frame");
        let weather = crate::runtime_inputs::DirectNativeAnnualGrowthWeather {
            calendar_date: "2026-06-06".to_owned(),
            day_index: 0,
            source_year: 0,
            runtime_day_of_year: 157,
            temperature_max_c: 24.0,
            temperature_min_c: 12.0,
            radiation_mj_m2: 402.0,
            monthly_temperature_max_c: [24.0; 12],
            monthly_temperature_min_c: [12.0; 12],
            soil_depth_m: 1.0,
            pmet_source: None,
        };
        assert!(matches!(
            DirectFrameExecutor::prepare_supplied_native_annual_biology(&frame, weather),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "supplied_native_v3.management_receipt"
            })
        ));
    }
}
