//! Conservative cold evolution, warm-up and drainage of resolved ice.
use super::super::common_node::{
    CommonNodeIntegrals, CommonNodeProjection, CommonNodeState, project_contact, project_finite,
};
use super::super::{
    CPV, LF, NativeGroundConsumer, NativeGroundDrySnow, NativeGroundError as Error,
    NativeGroundRunRequest, NativeGroundState, TF, TrialFailure, cfl_limit, energy, litter_inverse,
    mass, qsat, soil_inverse, stage_rates, temp, validate_pretrial,
};

#[allow(clippy::large_types_passed_by_value)] // The integral is an immutable accepted common-node receipt.
fn common_node_ground_state(
    origin: &NativeGroundState,
    node: CommonNodeState,
    integrals: CommonNodeIntegrals,
    parameters: &super::super::NativeGroundParameters,
) -> Result<NativeGroundState, Error> {
    let mut state = origin.clone();
    let litter_enthalpy = node.enthalpy - 2100. * node.snow_ice * (node.temperature_k - TF);
    let litter = &mut state.litter;
    litter.total_water = mass(node.litter_total)?;
    litter.liquid = mass(node.litter_liquid)?;
    litter.ice = mass(node.litter_ice)?;
    litter.enthalpy = energy(litter_enthalpy)?;
    litter.temperature = temp(node.temperature_k)?;
    for (index, soil) in state.soil.iter_mut().enumerate() {
        let outgoing = integrals.soil_faces.get(index + 1).copied().unwrap_or(0.);
        let enthalpy = soil.enthalpy.as_j_m2() + integrals.soil_faces[index] - outgoing;
        let (temperature, _, ice) =
            soil_inverse(enthalpy, soil.total_water.as_kg_m2(), parameters, index)?;
        require_thawed_soil(temperature, ice)?;
        soil.enthalpy = energy(enthalpy)?;
        soil.temperature = temp(temperature)?;
    }
    state.validate(parameters)?;
    Ok(state)
}

struct CommonNodeSurface<'a> {
    origin: &'a NativeGroundState,
    parameters: &'a super::super::NativeGroundParameters,
    interval: &'a NativeGroundRunRequest,
    fraction: f64,
    thermal: &'a ColdThermalPrepared,
    solar: &'a ColdSolarPrepared,
}

impl CommonNodeSurface<'_> {
    #[allow(clippy::large_types_passed_by_value)] // Each stage owns an immutable cumulative receipt.
    #[allow(clippy::too_many_lines)] // Surface fluxes and their gross ledger receipt are one atomic physical stage.
    fn stage(
        &self,
        node: CommonNodeState,
        cumulative: CommonNodeIntegrals,
    ) -> Result<super::super::common_node::CommonNodeStage, Error> {
        let ground = common_node_ground_state(self.origin, node, cumulative, self.parameters)?;
        let rates = stage_rates(
            &ground,
            self.parameters,
            &self.interval.boundary,
            &self.interval.forcing,
            None,
        )
        .map_err(|_| Error::Unsupported("ordinary common-node ground rates"))?;
        let covered_mass = node.snow_ice / self.fraction;
        let [
            snow_shortwave,
            snow_longwave,
            floor_sw_delta,
            floor_longwave,
        ] = radiation_prepared(
            Optics::GenericCold,
            covered_mass,
            node.temperature_k,
            ground.litter.temperature.as_kelvin(),
            Some(self.thermal),
            Some(self.solar),
            node.temperature_k >= TF,
        )?;
        let air = self.interval.forcing.boundary_temperature.as_kelvin();
        let transfer = self.fraction * self.interval.boundary.pressure_pa / (287.05 * air)
            * self.interval.boundary.wind_m_s
            * (0.4 / 1000_f64.ln()).powi(2);
        let q_si = transfer
            * (self.interval.forcing.specific_humidity_kg_kg
                - qsat(node.temperature_k, self.interval.boundary.pressure_pa, true)?);
        let snow_sensible = transfer * 1004.64 * (air - node.temperature_k);
        let exposed = 1. - self.fraction;
        let q_lw = -exposed * rates.el;
        let litter_ice_vapor = -exposed * rates.ei;
        let ice_vapor_energy = q_si
            * (LF + 2.501e6 + CPV * ((if q_si >= 0. { air } else { node.temperature_k }) - TF));
        let liquid_vapor_energy = q_lw * rates.hv_l;
        let litter_ice_vapor_energy = litter_ice_vapor * rates.hv_i;
        let power = snow_shortwave + snow_longwave + rates.qsw + floor_sw_delta + floor_longwave
            - rates.faces[0]
            - exposed * rates.sensible
            + snow_sensible
            + ice_vapor_energy
            + liquid_vapor_energy
            + litter_ice_vapor_energy;
        if !power.is_finite()
            || !q_si.is_finite()
            || !q_lw.is_finite()
            || !litter_ice_vapor.is_finite()
        {
            return Err(Error::Numerical("ordinary common-node surface rates"));
        }
        let plateau =
            node.enthalpy >= 0. && node.enthalpy < LF * (node.snow_ice + node.litter_total);
        let phase = power / LF - q_lw;
        let (melt, freeze) = if plateau && phase >= 0. {
            (phase, 0.)
        } else if plateau && phase < 0. && node.litter_liquid > 0. {
            (0., -phase)
        } else {
            (0., 0.)
        };
        let faces: [f64; 10] = rates
            .faces
            .clone()
            .try_into()
            .map_err(|_| Error::Invalid("ordinary common-node soil faces"))?;
        Ok(super::super::common_node::CommonNodeStage {
            rates: super::super::common_node::CommonNodeRates {
                snow_ice_vapor: q_si,
                litter_liquid_vapor: q_lw,
                litter_ice_vapor,
                power_w_m2: power,
                integrals: CommonNodeIntegrals {
                    snow_ice_vapor_in: q_si.max(0.),
                    snow_ice_vapor_out: (-q_si).max(0.),
                    litter_liquid_vapor_in: q_lw.max(0.),
                    litter_liquid_vapor_out: (-q_lw).max(0.),
                    litter_ice_vapor_in: litter_ice_vapor.max(0.),
                    litter_ice_vapor_out: (-litter_ice_vapor).max(0.),
                    melt,
                    freeze,
                    snow_shortwave,
                    snow_longwave,
                    litter_shortwave: rates.qsw + floor_sw_delta,
                    litter_longwave: floor_longwave,
                    snow_sensible,
                    litter_sensible: -exposed * rates.sensible,
                    sensible: snow_sensible - exposed * rates.sensible,
                    soil_faces: faces,
                    soil_top_debit: rates.faces[0],
                    soil_top_credit: -rates.faces[0],
                    ice_vapor_in_energy: ice_vapor_energy.max(0.),
                    ice_vapor_out_energy: (-ice_vapor_energy).max(0.),
                    liquid_vapor_in_energy: liquid_vapor_energy.max(0.),
                    liquid_vapor_out_energy: (-liquid_vapor_energy).max(0.),
                    litter_ice_vapor_in_energy: litter_ice_vapor_energy.max(0.),
                    litter_ice_vapor_out_energy: (-litter_ice_vapor_energy).max(0.),
                },
            },
            max_step_s: cfl_limit(&ground, self.parameters)?.min(225. / 256.),
        })
    }
}
use super::{ColdSolarPrepared, ColdThermalPrepared};
use super::{
    GenericColdOutcome, NativeGroundPhaseReport, NativeGroundRemapReport,
    NativeGroundResolvedReport as Report,
    coefficients::{
        BOUNDARY, DARK_SKY, DAYLIGHT, NIGHT_SKY, PLANCK, SUNRISE, THIN_BOUNDARY, THIN_PLANCK,
    },
};
use openwepp_meteorology::snow_conduction::{
    PressurePascals, snow_effective_thermal_conductivity_snobal,
};
use openwepp_unit_boundary::TemperatureCelsius;

fn chebyshev<const N: usize>(rows: &[[f64; N]], x: f64) -> [f64; N] {
    let mut a = [0.; N];
    let mut b = [0.; N];
    for row in rows.iter().rev() {
        let next = std::array::from_fn(|i| row[i] + 2. * x * a[i] - b[i]);
        b = a;
        a = next;
    }
    std::array::from_fn(|i| a[i] - x * b[i])
}

#[derive(Clone, Copy)]
enum Optics {
    Arrival,
    Depletion(f64),
    MayNight(f64),
    MayNoon {
        fraction: f64,
        sky: usize,
    },
    MayDaylight {
        fraction: f64,
        ordinal: u64,
    },
    /// Actual-forcing cold response.  It deliberately has no calendar or
    /// historical-response selector; `Clock::prepared` owns the response.
    GenericCold,
}

impl Optics {
    fn accepts_cold_flux(self, vapor: f64, bare: f64, snow: f64, change: f64) -> bool {
        match self {
            Self::MayNight(_) => vapor < 0. && bare == 0.,
            Self::MayNoon { .. } => bare == 0.,
            Self::MayDaylight { ordinal: 24, .. } => {
                vapor > 0. && bare == 0. && snow == 0. && change == 0.
            }
            Self::MayDaylight { ordinal: 25, .. } => vapor > 0. && snow > 0. && bare + change > 0.,
            Self::MayDaylight {
                ordinal: 26..=31, ..
            } => vapor < 0. && snow > 0. && bare + change > 0.,
            Self::GenericCold => true,
            _ => false,
        }
    }
}

/// Test-only observation of the `GenericCold` canonical controller.  This does
/// not expose a production selector or alter the production 60-second cap.
#[cfg(test)]
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct GenericColdSupportStats {
    pub(super) accepted_pairs: usize,
    pub(super) rejected_pairs: usize,
    pub(super) accepted_support_min_s: Option<f64>,
    pub(super) accepted_support_max_s: Option<f64>,
    pub(super) clocks: std::collections::BTreeMap<u64, GenericColdClockSupportStats>,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct GenericColdClockSupportStats {
    pub(super) accepted_pairs: usize,
    pub(super) rejected_pairs: usize,
    pub(super) accepted_support_min_s: Option<f64>,
    pub(super) accepted_support_max_s: Option<f64>,
}

#[cfg(test)]
#[derive(Clone, Default)]
struct GenericColdTestState {
    stage_cap_s: Option<f64>,
    stats: GenericColdSupportStats,
}

#[cfg(test)]
thread_local! {
    static PERSISTENT_LITTER_SUSPICION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Failure-control injection only: never supplies a rate or accepted state.
#[cfg(test)]
struct PersistentLitterSuspicion {
    prior: bool,
    not_send: std::marker::PhantomData<std::rc::Rc<()>>,
}
#[cfg(test)]
impl PersistentLitterSuspicion {
    fn new() -> Self {
        Self {
            prior: PERSISTENT_LITTER_SUSPICION.with(|active| active.replace(true)),
            not_send: std::marker::PhantomData,
        }
    }
}
#[cfg(test)]
impl Drop for PersistentLitterSuspicion {
    fn drop(&mut self) {
        PERSISTENT_LITTER_SUSPICION.with(|active| active.set(self.prior));
    }
}

#[cfg(test)]
thread_local! {
    static GENERIC_COLD_TEST_STATE: std::cell::RefCell<GenericColdTestState> =
        std::cell::RefCell::new(GenericColdTestState::default());
}

/// Restores the prior thread-local test override and observations on drop.
/// Its only effect is a stricter `GenericCold` stage ceiling at the existing
/// `min(CFL, ordinary GenericCold cap)` selection point.
#[cfg(test)]
pub(super) struct GenericColdStageCapOverride {
    prior: GenericColdTestState,
    // A guard restores the thread-local state it replaced, so moving it to a
    // different thread would leak the originating override.
    not_send: std::marker::PhantomData<std::rc::Rc<()>>,
}

#[cfg(test)]
impl GenericColdStageCapOverride {
    pub(super) fn new(stage_cap_s: f64) -> Self {
        assert!(
            stage_cap_s.is_finite()
                && stage_cap_s > 0.
                && stage_cap_s <= ORDINARY_GENERIC_COLD_STAGE_CAP_S
        );
        let prior = GENERIC_COLD_TEST_STATE.with(|state| {
            let mut state = state.borrow_mut();
            let prior = state.clone();
            *state = GenericColdTestState {
                stage_cap_s: Some(stage_cap_s),
                stats: GenericColdSupportStats::default(),
            };
            prior
        });
        Self {
            prior,
            not_send: std::marker::PhantomData,
        }
    }

    pub(super) fn stats(&self) -> GenericColdSupportStats {
        let _ = self;
        GENERIC_COLD_TEST_STATE.with(|state| state.borrow().stats.clone())
    }
}

#[cfg(test)]
impl Drop for GenericColdStageCapOverride {
    fn drop(&mut self) {
        GENERIC_COLD_TEST_STATE.with(|state| *state.borrow_mut() = self.prior.clone());
    }
}

#[cfg(test)]
fn generic_cold_stage_cap_s() -> f64 {
    GENERIC_COLD_TEST_STATE.with(|state| {
        state
            .borrow()
            .stage_cap_s
            .unwrap_or(ORDINARY_GENERIC_COLD_STAGE_CAP_S)
    })
}

#[cfg(test)]
fn record_generic_cold_support(
    segment: Segment,
    start_time_s: f64,
    accepted: bool,
    support_s: f64,
) {
    if !matches!(
        segment,
        Segment::Cold {
            optics: Optics::GenericCold,
            ..
        }
    ) {
        return;
    }
    GENERIC_COLD_TEST_STATE.with(|state| {
        let mut state = state.borrow_mut();
        if state.stage_cap_s.is_none() {
            return;
        }
        if accepted {
            state.stats.accepted_pairs += 1;
            state.stats.accepted_support_min_s = Some(
                state
                    .stats
                    .accepted_support_min_s
                    .map_or(support_s, |value| value.min(support_s)),
            );
            state.stats.accepted_support_max_s = Some(
                state
                    .stats
                    .accepted_support_max_s
                    .map_or(support_s, |value| value.max(support_s)),
            );
            let clock = state
                .stats
                .clocks
                .entry(start_time_s.to_bits())
                .or_default();
            clock.accepted_pairs += 1;
            clock.accepted_support_min_s = Some(
                clock
                    .accepted_support_min_s
                    .map_or(support_s, |value| value.min(support_s)),
            );
            clock.accepted_support_max_s = Some(
                clock
                    .accepted_support_max_s
                    .map_or(support_s, |value| value.max(support_s)),
            );
        } else {
            state.stats.rejected_pairs += 1;
            let clock = state
                .stats
                .clocks
                .entry(start_time_s.to_bits())
                .or_default();
            clock.rejected_pairs += 1;
        }
    });
}

const ORDINARY_GENERIC_COLD_STAGE_CAP_S: f64 = 225. / 256.;

fn ordinary_stage_cap_s(optics: Optics) -> f64 {
    if matches!(optics, Optics::GenericCold) {
        ORDINARY_GENERIC_COLD_STAGE_CAP_S
    } else {
        60.
    }
}

fn capped_stage_support(optics: Optics, cfl_s: f64) -> f64 {
    let stage_cap = ordinary_stage_cap_s(optics);
    #[cfg(test)]
    let stage_cap = if matches!(optics, Optics::GenericCold) {
        stage_cap.min(generic_cold_stage_cap_s())
    } else {
        stage_cap
    };
    cfl_s.min(stage_cap)
}

fn require_thawed_soil(t: f64, ice: f64) -> Result<(), Error> {
    if t > TF && ice == 0. {
        Ok(())
    } else {
        Err(Error::Unsupported("resolved soil phase"))
    }
}

#[allow(
    clippy::float_cmp,
    reason = "The generic-cold fixed-floor selector is an exact admitted contract identity."
)]
fn generic_cold_fixed_floor(boundary: &super::super::NativeGroundBoundary) -> bool {
    boundary.pai == 0.
        && boundary.canopy_provider_id.is_none()
        && [
            boundary.vis_albedo,
            boundary.nir_albedo,
            boundary.emissivity,
        ] == [0.10, 0.18, 0.96]
}

// Return solar snow, thermal snow and the changes from bare litter.
// The c(Bl-Bs) exchange enters the two receivers with opposite signs.
#[cfg(test)]
fn radiation(optics: Optics, m: f64, snow: f64, litter: f64) -> Result<[f64; 4], Error> {
    radiation_prepared(optics, m, snow, litter, None, None, false)
}

#[allow(
    clippy::too_many_lines,
    reason = "Historical optics and the forcing-bound generic response share this exhaustive regime map."
)]
fn radiation_prepared(
    optics: Optics,
    m: f64,
    snow: f64,
    litter: f64,
    prepared: Option<&ColdThermalPrepared>,
    solar_prepared: Option<&ColdSolarPrepared>,
    isothermal: bool,
) -> Result<[f64; 4], Error> {
    if matches!(optics, Optics::GenericCold) {
        let response = prepared.ok_or(Error::Invalid("generic cold optical response"))?;
        let thermal = if isothermal {
            response.evaluate_isothermal(m, litter)
        } else {
            response.evaluate(m, snow, litter)
        }
        .map_err(|_| Error::Unsupported("generic cold optical response"))?;
        let (snow_shortwave, litter_shortwave_delta) = solar_prepared
            .ok_or(Error::Invalid("generic cold solar response"))?
            .evaluate(m)
            .map_err(|_| Error::Unsupported("generic cold solar response"))?;
        let operands = [
            snow_shortwave,
            thermal.snow_lw_w_m2,
            litter_shortwave_delta,
            thermal.litter_lw_w_m2,
        ];
        if operands.iter().any(|value| !value.is_finite()) || operands[0] < 0. {
            return Err(Error::Unsupported("generic cold optical response"));
        }
        return Ok(operands);
    }
    let (x, boundary, planck, scale) = match optics {
        Optics::Arrival if (4.0..=11.).contains(&m) => {
            let x = (m - 7.5) / 3.5;
            (x, chebyshev(&BOUNDARY, x), PLANCK.as_slice(), 1.)
        }
        Optics::Depletion(f) if (1.0..=3.).contains(&m) && f > 0. && f <= 0.04 => (
            m - 2.,
            chebyshev(&THIN_BOUNDARY, m - 2.),
            THIN_PLANCK.as_slice(),
            f / 0.0125_f64.tanh(),
        ),
        Optics::MayNight(f) if (4.0..=11.).contains(&m) && f > 0. && f <= 0.04 => {
            let x = (m - 7.5) / 3.5;
            let [sky, floor] = chebyshev(&NIGHT_SKY, x);
            (
                x,
                [0., 0., sky, floor],
                PLANCK.as_slice(),
                f / 0.0125_f64.tanh(),
            )
        }
        Optics::MayNoon { fraction, sky }
            if (4.0..=11.).contains(&m)
                && fraction > 0.
                && fraction <= 0.1
                && sky < DARK_SKY.len() =>
        {
            let x = (m - 7.5) / 3.5;
            let [sky_snow, sky_floor] = chebyshev(&DARK_SKY[sky], x);
            (
                x,
                [0., 0., sky_snow, sky_floor],
                PLANCK.as_slice(),
                fraction / 0.0125_f64.tanh(),
            )
        }
        Optics::MayDaylight { fraction, ordinal }
            if (4.0..=11.).contains(&m) && fraction > 0. && fraction <= 0.1 =>
        {
            let x = (m - 7.5) / 3.5;
            let table = match ordinal {
                24 | 25 => &SUNRISE,
                26 | 27 => &DAYLIGHT[0],
                28 | 29 => &DAYLIGHT[1],
                30 | 31 => &DAYLIGHT[2],
                _ => return Err(Error::Unsupported("May daylight optical clock")),
            };
            let illuminated = ordinal != 24;
            let [solar, change, sky_snow, sky_floor] = chebyshev(table, x);
            (
                x,
                [
                    if illuminated { solar } else { 0. },
                    if illuminated { change } else { 0. },
                    sky_snow,
                    sky_floor,
                ],
                PLANCK.as_slice(),
                fraction / 0.0125_f64.tanh(),
            )
        }
        _ => return Err(Error::Unsupported("resolved optical domain")),
    };
    let min_litter = if matches!(
        optics,
        Optics::MayNight(_) | Optics::MayNoon { .. } | Optics::MayDaylight { .. }
    ) {
        snow
    } else {
        TF
    };
    if !(265.0..=TF).contains(&snow) || !(min_litter..=320.).contains(&litter) {
        return Err(Error::Unsupported("resolved optical domain"));
    }
    let [solar, change, sky_snow, sky_floor] = boundary;
    let width = planck.len() / 11;
    let rows: [[f64; 3]; 11] =
        std::array::from_fn(|j| chebyshev(&planck[width * j..width * (j + 1)], x));
    let [out_snow, _, up] = chebyshev(&rows, (snow - 292.5) / 27.5);
    let [_, out_floor, down] = chebyshev(&rows, (litter - 292.5) / 27.5);
    let exchange = down - up;
    let result = [
        solar,
        sky_snow - out_snow + exchange,
        change,
        sky_floor - out_floor - exchange,
    ];
    if result.iter().any(|x| !x.is_finite()) || solar < 0. || change > 0. || exchange < 0. {
        return Err(Error::Numerical("resolved optical response"));
    }
    Ok(result.map(|power| power * scale))
}

#[derive(Clone, Copy, Default)]
struct Ledger {
    seconds: f64,
    // Signed ice vapor input, snow condensation, drainage, litter condensation, litter evaporation.
    water: [f64; 5],
    // Each surface retains shortwave, longwave, sensible and vapor heat.
    snow: [f64; 4],
    litter: [f64; 4],
    contact: f64,
    faces: [f64; 10],
    // Revision 32 retains gross, direction-specific ice exchange and the
    // increment of the diagnostic mean age independently of net vapor.
    frost: f64,
    sublimation: f64,
    vapor_in: f64,
    vapor_out: f64,
    phase_condensation: f64,
    phase_evaporation: f64,
    // Accepted-step integral of the independent phase-change rate
    // m = D - C + E. It must not be reconstructed from the published gross
    // drainage and vapor operands.
    phase_melt: f64,
    phase_condensation_energy: f64,
    phase_evaporation_energy: f64,
    litter_condensation_energy: f64,
    litter_evaporation_energy: f64,
    // Revision 56 retains the ice-vapor directions independently from the
    // historic liquid-vapor receipt and from the net litter vapor energy.
    litter_ice_vapor_in: f64,
    litter_ice_vapor_out: f64,
    litter_ice_vapor_in_energy: f64,
    litter_ice_vapor_out_energy: f64,
    litter_melt: f64,
    litter_freeze: f64,
    age_days: f64,
}

#[derive(Clone)]
struct LitterPhaseInterval {
    start_owner: [f64; 14],
    end_owner: [f64; 14],
    ledger: [f64; 43],
    snow_shortwave_j_m2: f64,
    litter_shortwave_j_m2: f64,
    snow_age_increment_days: f64,
}

#[derive(Clone)]
struct LitterPhaseSnapshot {
    elapsed_s: f64,
    coordinates: [f64; 43],
    mean_age_days: f64,
    gross_frost_kg_m2: f64,
}

#[derive(Clone)]
struct LitterPhaseCustody<'a> {
    owner: &'a NativeGroundConsumer,
    interval: &'a NativeGroundRunRequest,
    prepared: Option<&'a ColdThermalPrepared>,
    solar_prepared: Option<&'a ColdSolarPrepared>,
    fraction: f64,
    snow_mass: f64,
    snow_enthalpy: f64,
    age_days: f64,
    density_kg_m3: f64,
}

#[derive(Clone)]
struct LitterPhaseComponentResult<'a> {
    custody: LitterPhaseCustody<'a>,
    accepted_prefix: Ledger,
    accepted_lower: Option<Ledger>,
    accepted_end: Ledger,
    event_state: NativeGroundState,
    observation_state: NativeGroundState,
    lower_event_state: Option<NativeGroundState>,
    frame: LitterFrame,
    event: LitterPhaseSnapshot,
    lower_event: Option<LitterPhaseSnapshot>,
    observation: LitterPhaseSnapshot,
    prefix: LitterPhaseInterval,
    post_event: LitterPhaseInterval,
    cold: Option<LitterPhaseInterval>,
    whole: LitterPhaseInterval,
}

/// Owned solver-to-record handoff for Revision 58.  The controller's borrowed
/// custody remains private; publication receives only accepted snapshots and
/// disjoint raw intervals.
#[derive(Debug, Clone, PartialEq)]
pub struct LitterPhaseOutcome {
    pub(super) state: NativeGroundState,
    /// Only a physically crossed upper boundary is recorded. Initial
    /// plateau/cold admission must not synthesize an elapsed-zero event.
    pub(super) event: Option<(f64, [f64; 43])>,
    pub(super) lower_event: Option<(f64, [f64; 43])>,
    /// Complete owned R58 interval custody.  These values are copied from
    /// accepted controller ledgers; no exchange is inferred from endpoints.
    pub(super) history: LitterPhaseHistory,
}

impl LitterPhaseOutcome {
    fn validated(self) -> Result<Self, Error> {
        validate_litter_phase_history(&self.history)?;
        Ok(self)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct LitterPhaseHistory {
    pub(super) initial_regime: LitterPhaseRegime,
    pub(super) final_regime: LitterPhaseRegime,
    pub(super) intervals: Vec<LitterPhaseHistoryInterval>,
    pub(super) accepted_pairs: usize,
    pub(super) rejected_pairs: usize,
    pub(super) snapshots: Vec<(f64, LitterPhaseOwnerSnapshot)>,
    /// Whole-clock custody is deliberately reconstructed from the first and
    /// last owner snapshots plus the folded raw ledger, not interval residuals.
    pub(super) whole: LitterPhaseHistoryWhole,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct LitterPhaseOwnerSnapshot {
    pub(super) litter: LitterPhaseLitterSnapshot,
    pub(super) snow: LitterPhaseSnowSnapshot,
    pub(super) soil: [LitterPhaseSoilSnapshot; 10],
}
#[derive(Debug, Clone, PartialEq)]
pub(super) struct LitterPhaseLitterSnapshot {
    pub(super) total_kg_m2: f64,
    pub(super) liquid_kg_m2: f64,
    pub(super) ice_kg_m2: f64,
    pub(super) caloric_enthalpy_j_m2: f64,
    pub(super) physical_enthalpy_j_m2: f64,
    pub(super) temperature_k: f64,
    pub(super) capacity_state: super::super::NativeGroundCapacityState,
}
#[derive(Debug, Clone, PartialEq)]
pub(super) struct LitterPhaseSnowSnapshot {
    pub(super) mass_kg_m2: f64,
    pub(super) enthalpy_j_m2: f64,
    pub(super) temperature_k: f64,
    pub(super) age_days: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub(super) struct LitterPhaseSoilSnapshot {
    pub(super) total_water_kg_m2: f64,
    pub(super) enthalpy_j_m2: f64,
    pub(super) temperature_k: f64,
    pub(super) liquid_kg_m2: f64,
    pub(super) ice_kg_m2: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LitterPhaseRegime {
    Warm,
    Plateau,
    UpperBoundary,
    LowerBoundary,
    Cold,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct LitterPhaseHistoryInterval {
    pub(super) regime: LitterPhaseRegime,
    pub(super) start_elapsed_s: f64,
    pub(super) end_elapsed_s: f64,
    pub(super) start_owner: [f64; 14],
    pub(super) end_owner: [f64; 14],
    pub(super) raw: [f64; 43],
    pub(super) snow_sw_j_m2: f64,
    pub(super) litter_sw_j_m2: f64,
    pub(super) snow_age_increment_days: f64,
    pub(super) assertions: LitterPhaseAssertions,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct LitterPhaseHistoryWhole {
    pub(super) start_state: LitterPhaseOwnerSnapshot,
    pub(super) end_state: LitterPhaseOwnerSnapshot,
    pub(super) raw: [f64; 43],
    pub(super) snow_sw_j_m2: f64,
    pub(super) litter_sw_j_m2: f64,
    pub(super) snow_age_increment_days: f64,
    pub(super) assertions: LitterPhaseAssertions,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct LitterPhaseAssertions {
    pub(super) snow_mass_residual_kg_m2: f64,
    pub(super) litter_mass_residual_kg_m2: f64,
    pub(super) litter_liquid_residual_kg_m2: f64,
    pub(super) litter_ice_residual_kg_m2: f64,
    pub(super) soil_water_residual_kg_m2: [f64; 10],
    pub(super) column_water_residual_kg_m2: f64,
    pub(super) snow_energy_residual_j_m2: f64,
    pub(super) litter_physical_energy_residual_j_m2: f64,
    pub(super) soil_energy_residual_j_m2: [f64; 10],
    pub(super) column_energy_residual_j_m2: f64,
    pub(super) litter_caloric_projection_j_m2: f64,
    pub(super) snow_age_residual_days: f64,
}

impl Ledger {
    // Mixing zero-age frost dilutes mean age. Uniform sublimation exports
    // the existing mean, leaving only the ordinary passage of time.
    fn record_ice_exchange(&mut self, vapor: f64, ice: f64, age: f64) -> Result<(), Error> {
        if !age.is_finite() || age < 0. || !vapor.is_finite() || !ice.is_finite() || ice <= 0. {
            return Err(Error::Invalid("cold ice exchange"));
        }
        if vapor > 0. {
            self.frost = vapor;
            self.vapor_in = self.snow[3];
        } else {
            self.sublimation = -vapor;
            self.vapor_out = -self.snow[3];
        }
        self.age_days = 1. / 86_400. - self.frost * age / ice;
        Ok(())
    }
    fn crosses(self) -> bool {
        self.frost > 0. && self.sublimation > 0.
    }

    fn add(mut self, other: Self, factor: f64) -> Self {
        self.seconds += factor * other.seconds;
        self.contact += factor * other.contact;
        self.frost += factor * other.frost;
        self.sublimation += factor * other.sublimation;
        self.vapor_in += factor * other.vapor_in;
        self.vapor_out += factor * other.vapor_out;
        self.phase_condensation += factor * other.phase_condensation;
        self.phase_evaporation += factor * other.phase_evaporation;
        self.phase_melt += factor * other.phase_melt;
        self.phase_condensation_energy += factor * other.phase_condensation_energy;
        self.phase_evaporation_energy += factor * other.phase_evaporation_energy;
        self.litter_condensation_energy += factor * other.litter_condensation_energy;
        self.litter_evaporation_energy += factor * other.litter_evaporation_energy;
        self.litter_ice_vapor_in += factor * other.litter_ice_vapor_in;
        self.litter_ice_vapor_out += factor * other.litter_ice_vapor_out;
        self.litter_ice_vapor_in_energy += factor * other.litter_ice_vapor_in_energy;
        self.litter_ice_vapor_out_energy += factor * other.litter_ice_vapor_out_energy;
        self.litter_melt += factor * other.litter_melt;
        self.litter_freeze += factor * other.litter_freeze;
        self.age_days += factor * other.age_days;
        for (value, change) in self
            .water
            .iter_mut()
            .chain(&mut self.snow)
            .chain(&mut self.litter)
            .chain(&mut self.faces)
            .zip(
                other
                    .water
                    .into_iter()
                    .chain(other.snow)
                    .chain(other.litter)
                    .chain(other.faces),
            )
        {
            *value += factor * change;
        }
        self
    }
    fn agrees(self, other: Self, fraction: f64) -> bool {
        let d = self.add(other, -1.);
        d.seconds.abs() <= fraction * 1e-6
            && d.contact.abs() <= fraction * 1e-6
            && d.water.iter().all(|x| x.abs() <= fraction * 1e-9)
            && [d.frost, d.sublimation]
                .iter()
                .all(|x| x.abs() <= fraction * 1e-9)
            && [d.vapor_in, d.vapor_out]
                .iter()
                .all(|x| x.abs() <= fraction * 1e-6)
            && [d.phase_condensation, d.phase_evaporation, d.phase_melt]
                .iter()
                .all(|x| x.abs() <= fraction * 1e-9)
            && [
                d.phase_condensation_energy,
                d.phase_evaporation_energy,
                d.litter_condensation_energy,
                d.litter_evaporation_energy,
                d.litter_ice_vapor_in_energy,
                d.litter_ice_vapor_out_energy,
            ]
            .iter()
            .all(|x| x.abs() <= fraction * 1e-6)
            && [
                d.litter_ice_vapor_in,
                d.litter_ice_vapor_out,
                d.litter_melt,
                d.litter_freeze,
            ]
            .iter()
            .all(|x| x.abs() <= fraction * 1e-9)
            && d.age_days.abs() <= fraction * 1e-9
            && d.snow
                .iter()
                .chain(&d.litter)
                .chain(&d.faces)
                .all(|x| x.abs() <= fraction * 1e-6)
    }
    fn ice(&self, initial: f64) -> f64 {
        initial + self.water[0] + self.water[1] - self.water[2]
    }
    fn heat(&self) -> f64 {
        self.snow.iter().sum::<f64>() + self.contact
    }
}

/// A quantity advanced by the resolved controller's classical RK4 tableau.
///
/// The time component is deliberately part of the increment: the existing
/// per-stage support cap is evaluated against the same unscaled stage time as
/// before the tableau was factored.
trait Rk4Increment: Copy {
    fn zero() -> Self;
    fn add_scaled(self, other: Self, factor: f64) -> Self;
    fn seconds(self) -> f64;
}

impl Rk4Increment for Ledger {
    fn zero() -> Self {
        Self::default()
    }

    fn add_scaled(self, other: Self, factor: f64) -> Self {
        self.add(other, factor)
    }

    fn seconds(self) -> f64 {
        self.seconds
    }
}

struct Clock<'a> {
    owner: &'a NativeGroundConsumer,
    interval: &'a NativeGroundRunRequest,
    fraction: f64,
    initial_heat: f64,
    initial_ice: f64,
    initial_age: f64,
    density_kg_m3: f64,
    prepared: Option<&'a ColdThermalPrepared>,
    solar_prepared: Option<&'a ColdSolarPrepared>,
}

struct StageInput<'a> {
    ledger: &'a Ledger,
    segment: Segment,
    litter_branch: Option<LitterBranch>,
    cold: bool,
    state: NativeGroundState,
    ground: super::super::StageRates,
}

#[derive(Clone, Copy)]
struct StageFlux {
    ice: f64,
    optics: Optics,
    vapor: f64,
    snow: [f64; 4],
    contact: f64,
    power: f64,
    generic_phase: bool,
    temperature: f64,
    fraction: f64,
    thermal: f64,
    solar: f64,
    change: f64,
    infrared: f64,
}

#[derive(Clone, Copy)]
struct StagePhaseOperands {
    segment: Segment,
    optics: Optics,
    vapor: f64,
    ice: f64,
    age_days: f64,
    snow: [f64; 4],
    drain: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StageBoundary {
    ColdCrossing,
    Suspension,
    LitterWarm,
    LitterLower,
    CompetingLitter,
    ClockSupport,
}

#[derive(Clone, Copy)]
enum LitterBranch {
    Warm,
    Plateau,
    Cold,
}

#[derive(Clone, Copy)]
enum LitterPhaseTag {
    WarmInterior,
    IncomingWarmEndpoint,
    OutgoingPlateauStart,
    PlateauInterior,
    IncomingLowerEndpoint,
    OutgoingColdStart,
    ColdInterior,
}

#[derive(Clone, Copy)]
enum LitterFrame {
    /// Physical time before the event. The independent physical energy is
    /// also the caloric owner state in this frame.
    WarmTime,
    /// The directed event chart. `g_anchor` belongs to the immutable accepted
    /// left prefix; the physical energy remains in the cumulative ledger.
    WarmChart {
        g_anchor: f64,
    },
    /// Physical time after the accepted event. The offset preserves the
    /// chart-versus-physical-energy discrepancy rather than repairing it.
    PlateauTime {
        enthalpy_offset: f64,
    },
    LowerChart {
        h_anchor: f64,
    },
    ColdTime {
        enthalpy_offset: f64,
    },
}

#[derive(Clone, Copy)]
struct LitterController {
    frame: LitterFrame,
    chart_entered: bool,
    enter_on_suspicion: bool,
    event: Option<Ledger>,
    event_h: Option<f64>,
    lower_event: Option<Ledger>,
    lower_event_h: Option<f64>,
    stop_s: f64,
    observation_after_event_s: Option<f64>,
    observation_after_lower_s: Option<f64>,
    #[cfg(test)]
    lower_chart_entry: Option<(Ledger, f64)>,
}

#[derive(Clone, Copy)]
enum Segment {
    Cold {
        optics: Optics,
        initial_age: f64,
    },
    // The endpoint regime retains the optical response selected by its
    // enclosing clock.  In particular GenericCold must continue to use its
    // forcing-bound prepared response; `Arrival` is not a fallback.
    Warming {
        optics: Optics,
    },
    Draining {
        span: f64,
        optics: Optics,
    },
    Depleting {
        target: f64,
        lower_initial: Option<f64>,
    },
}

impl Clock<'_> {
    fn carries_wet_generic_litter(&self) -> bool {
        self.owner.state.litter.total_water.as_kg_m2() > 0.
    }

    fn ground(&self, y: &Ledger, cold: bool) -> Result<NativeGroundState, Error> {
        let p = &self.owner.parameters;
        let mut state = self.owner.state.clone();
        let l = &mut state.litter;
        let [_, _, drain, incoming, outgoing] = y.water;
        let total = l.total_water.as_kg_m2() + drain + incoming - outgoing;
        if !(0.0..1000. * 0.12 * p.litter_depth_m).contains(&total) {
            return Err(Error::Unsupported("resolved litter water"));
        }
        let h = l.enthalpy.as_j_m2() + y.litter.iter().sum::<f64>() + LF * drain
            - y.contact
            - y.faces[0];
        let (t, _, ice) = litter_inverse(h, total, 0., p)?;
        if ice != 0. || (cold && total != 0.) || (!cold && t <= TF) {
            return Err(Error::Unsupported("resolved litter phase"));
        }
        l.total_water = mass(total)?;
        l.liquid = l.total_water;
        l.enthalpy = energy(h)?;
        l.temperature = temp(t)?;
        for (i, soil) in state.soil.iter_mut().enumerate() {
            let outgoing = if i == 9 { 0. } else { y.faces[i + 1] };
            let h = soil.enthalpy.as_j_m2() + (y.faces[i] - outgoing);
            let (t, _, ice) = soil_inverse(h, soil.total_water.as_kg_m2(), p, i)?;
            require_thawed_soil(t, ice)?;
            soil.enthalpy = energy(h)?;
            soil.temperature = temp(t)?;
        }
        state.validate(p)?;
        Ok(state)
    }

    /// Revision 56's private component reconstruction.  The legacy ground
    /// path deliberately remains all-liquid; only this explicitly selected
    /// internal branch owns litter ice and the associated directional ledger.
    #[allow(clippy::float_cmp)] // Canonical owned endpoints and custody identities require exact equality.
    fn ground_with_litter_phase(
        &self,
        y: &Ledger,
        chart_litter: Option<(f64, f64)>,
        phase_tag: Option<LitterPhaseTag>,
    ) -> Result<NativeGroundState, Error> {
        let p = &self.owner.parameters;
        let mut state = self.owner.state.clone();
        let l = &mut state.litter;
        let [_, _, drain, incoming, outgoing] = y.water;
        let (total, h) = chart_litter.unwrap_or_else(|| {
            (
                l.total_water.as_kg_m2() + drain + incoming - outgoing + y.litter_ice_vapor_in
                    - y.litter_ice_vapor_out,
                l.enthalpy.as_j_m2() + y.litter.iter().sum::<f64>() + LF * drain
                    - y.contact
                    - y.faces[0],
            )
        });
        if !(total > 0. && total < 1000. * 0.12 * p.litter_depth_m) {
            return Err(Error::Unsupported("resolved litter water"));
        }
        let (t, liquid, ice) = if matches!(
            phase_tag,
            Some(LitterPhaseTag::IncomingWarmEndpoint | LitterPhaseTag::OutgoingPlateauStart)
        ) {
            if h != LF * total {
                return Err(Error::Unsupported("resolved litter endpoint ownership"));
            }
            (TF, total, 0.)
        } else {
            litter_inverse(h, total, 0., p)?
        };
        l.total_water = mass(total)?;
        l.liquid = mass(liquid)?;
        l.ice = mass(ice)?;
        l.enthalpy = energy(h)?;
        l.temperature = temp(t)?;
        for (i, soil) in state.soil.iter_mut().enumerate() {
            let outgoing = if i == 9 { 0. } else { y.faces[i + 1] };
            let h = soil.enthalpy.as_j_m2() + (y.faces[i] - outgoing);
            let (t, _, ice) = soil_inverse(h, soil.total_water.as_kg_m2(), p, i)?;
            require_thawed_soil(t, ice)?;
            soil.enthalpy = energy(h)?;
            soil.temperature = temp(t)?;
        }
        state.validate(p)?;
        Ok(state)
    }

    // Tile mass determines optical depth. Only the volume touching litter
    // contributes its half-depth to the conductive resistance.
    fn geometry(&self, y: &Ledger, segment: Segment, x: f64) -> (f64, f64, Optics) {
        let f = self.fraction;
        match segment {
            Segment::Depleting {
                target,
                lower_initial,
            } => {
                let ice = target + (self.initial_ice - target) * (1. - x);
                match lower_initial {
                    // Evaluate the incoming limit at exactly one covered kg/m².
                    Some(lower) => (ice, (f + (lower - f) * (1. - x)) / f, Optics::Arrival),
                    None => (ice, ice / f, Optics::Depletion(f)),
                }
            }
            Segment::Cold { optics, .. }
            | Segment::Warming { optics }
            | Segment::Draining { optics, .. } => {
                let ice = y.ice(self.initial_ice);
                (ice, ice / f, optics)
            }
        }
    }

    fn segment_rates(
        &self,
        segment: Segment,
        power: f64,
        vapor: f64,
    ) -> Result<(f64, f64, f64, f64), Error> {
        Ok(match segment {
            Segment::Cold { .. } => (self.interval.duration_s, vapor, 0., 0.),
            Segment::Warming { .. } => (-self.initial_heat / power, vapor, 0., 0.),
            Segment::Depleting { target, .. } => {
                let loss = power / LF - vapor;
                if loss <= 0. || !loss.is_finite() {
                    return Err(Error::Unsupported("resolved reverse melt"));
                }
                ((self.initial_ice - target) / loss, 0., vapor, power / LF)
            }
            Segment::Draining { span, .. } => {
                if power / LF <= vapor {
                    return Err(Error::Unsupported("resolved reverse melt"));
                }
                (span, 0., vapor, power / LF)
            }
        })
    }

    fn conductivity(&self, offset: f64) -> Result<f64, Error> {
        Ok(snow_effective_thermal_conductivity_snobal(
            self.density_kg_m3,
            TemperatureCelsius::try_new(offset)
                .map_err(|_| Error::Invalid("resolved snow temperature"))?,
            PressurePascals::try_new(self.interval.boundary.pressure_pa)
                .map_err(|_| Error::Invalid("resolved pressure"))?,
        )
        .map_err(|_| Error::Numerical("resolved conductivity"))?
        .as_watts_per_meter_kelvin())
    }

    fn stage_crosses_cold(&self, y: &Ledger, segment: Segment) -> bool {
        matches!(
            segment,
            Segment::Cold {
                optics: Optics::GenericCold,
                ..
            }
        ) && self.initial_heat + y.heat() >= 0.
    }

    fn cold_litter(&self, cold: bool, segment: Segment) -> bool {
        cold && !(matches!(
            segment,
            Segment::Cold {
                optics: Optics::GenericCold,
                ..
            }
        ) && self.carries_wet_generic_litter())
    }

    fn generic_isothermal(segment: Segment, x: f64) -> bool {
        matches!(
            segment,
            Segment::Draining {
                optics: Optics::GenericCold,
                ..
            }
        ) || matches!(
            segment,
            Segment::Warming {
                optics: Optics::GenericCold
            }
        ) && x.to_bits() == 1_f64.to_bits()
    }

    fn stage(
        &self,
        y: &Ledger,
        segment: Segment,
        x: f64,
        rates: &mut Ledger,
    ) -> Result<std::ops::ControlFlow<StageBoundary, f64>, Error> {
        self.stage_with_endpoint(y, segment, x, false, rates)
    }

    #[cfg(test)]
    fn stage_litter_phase(
        &self,
        y: &Ledger,
        segment: Segment,
        branch: LitterBranch,
        x: f64,
        rates: &mut Ledger,
    ) -> Result<std::ops::ControlFlow<StageBoundary, f64>, Error> {
        self.stage_with_endpoint_for_litter_branch(
            y,
            segment,
            Some(branch),
            Some(LitterPhaseTag::PlateauInterior),
            None,
            x,
            false,
            rates,
        )
    }

    #[allow(clippy::too_many_lines)] // Endpoint custody remains adjacent to the resolved stage's physical operands.
    fn stage_with_endpoint(
        &self,
        y: &Ledger,
        segment: Segment,
        x: f64,
        one_sided_suspension_endpoint: bool,
        rates: &mut Ledger,
    ) -> Result<std::ops::ControlFlow<StageBoundary, f64>, Error> {
        self.stage_with_endpoint_for_litter_branch(
            y,
            segment,
            None,
            None,
            None,
            x,
            one_sided_suspension_endpoint,
            rates,
        )
    }

    #[allow(clippy::too_many_lines)] // Endpoint custody remains adjacent to the resolved stage's physical operands.
    #[allow(clippy::float_cmp)] // Canonical owned endpoints and custody identities require exact equality.
    #[allow(clippy::too_many_arguments)] // Explicit physical and caloric endpoint ownership.
    fn stage_with_endpoint_for_litter_branch(
        &self,
        y: &Ledger,
        segment: Segment,
        litter_branch: Option<LitterBranch>,
        litter_phase_tag: Option<LitterPhaseTag>,
        chart_litter: Option<(f64, f64)>,
        x: f64,
        one_sided_suspension_endpoint: bool,
        rates: &mut Ledger,
    ) -> Result<std::ops::ControlFlow<StageBoundary, f64>, Error> {
        let cold = matches!(segment, Segment::Cold { .. });
        let cold_litter = self.cold_litter(cold, segment);
        if litter_branch.is_none()
            && let Some(boundary) = self.litter_entry_boundary(y, segment)?
        {
            return Ok(std::ops::ControlFlow::Break(boundary));
        }
        // A GenericCold RK proposal that reaches the isothermal boundary is
        // discarded whole and localized from the immutable accepted prefix.
        // This check deliberately precedes cold ground/optics evaluation: at
        // exact Hs=0, Ts==Tf is the phase boundary, not a cold-stage domain.
        if self.stage_crosses_cold(y, segment) {
            return Ok(std::ops::ControlFlow::Break(StageBoundary::ColdCrossing));
        }
        let (ice, contact_m, optics) = self.geometry(y, segment, x);
        let m = ice / self.fraction;
        // INV-SNOWENERGY-026 suspends the resolved representation before any
        // resolved stage operand is formed. The r45 localizer will replace this
        // typed seam with an accepted one-sided event; until then it is crucial
        // that a rejected RK stage cannot leak raw-optics work below support.
        if matches!(optics, Optics::GenericCold)
            && m <= 1.
            && !(one_sided_suspension_endpoint && m.to_bits() == 1_f64.to_bits())
        {
            return Ok(std::ops::ControlFlow::Break(StageBoundary::Suspension));
        }
        let state = if litter_branch.is_some() {
            self.ground_with_litter_phase(y, chart_litter, litter_phase_tag)?
        } else {
            self.ground(y, cold_litter)?
        };
        if let Some(branch) = litter_branch {
            let m = state.litter.total_water.as_kg_m2();
            let h = state.litter.enthalpy.as_j_m2();
            let admitted = match (branch, litter_phase_tag) {
                (LitterBranch::Warm, Some(LitterPhaseTag::WarmInterior)) => {
                    state.litter.ice.as_kg_m2() == 0. && h > LF * m
                }
                (LitterBranch::Warm, Some(LitterPhaseTag::IncomingWarmEndpoint))
                | (LitterBranch::Plateau, Some(LitterPhaseTag::OutgoingPlateauStart)) => {
                    h == LF * m && state.litter.ice.as_kg_m2() == 0.
                }
                (LitterBranch::Plateau, Some(LitterPhaseTag::PlateauInterior)) => {
                    h > 0. && h < LF * m
                }
                (LitterBranch::Plateau, Some(LitterPhaseTag::IncomingLowerEndpoint))
                | (LitterBranch::Cold, Some(LitterPhaseTag::OutgoingColdStart)) => {
                    h == 0.
                        && state.litter.liquid.as_kg_m2() == 0.
                        && state.litter.ice.as_kg_m2() == m
                }
                (LitterBranch::Cold, Some(LitterPhaseTag::ColdInterior)) => h < 0.,
                _ => false,
            };
            if !admitted {
                return Err(Error::Unsupported("resolved litter caloric branch"));
            }
        }
        let p = &self.owner.parameters;
        let b = &self.interval.boundary;
        let forcing = &self.interval.forcing;
        let r = stage_rates(&state, p, b, forcing, None).map_err(|err| match err {
            TrialFailure::Guard(e) => e,
            _ => Error::Unsupported("resolved ground rates"),
        })?;
        let input = StageInput {
            ledger: y,
            segment,
            litter_branch,
            cold,
            state,
            ground: r,
        };
        let state = &input.state;
        let r = &input.ground;
        let f = self.fraction;
        let warming = matches!(segment, Segment::Warming { .. });
        let offset = if cold {
            (self.initial_heat + y.heat()) / (2100. * ice)
        } else if warming {
            self.initial_heat * (1. - x) / (2100. * ice)
        } else {
            0.
        };
        let generic_phase = matches!(
            segment,
            Segment::Warming {
                optics: Optics::GenericCold
            } | Segment::Draining {
                optics: Optics::GenericCold,
                ..
            }
        );
        let ts = TF + offset;
        // Warming remains on the cold constitutive radiation law through its
        // strictly subfreezing enthalpy coordinate. Only the authoritative
        // x=1 endpoint (Hs=0), and the subsequent draining segment, use the
        // isothermal response. Temperature rounding must not choose a regime.
        let generic_isothermal = Self::generic_isothermal(segment, x);
        let tl = state.litter.temperature.as_kelvin();
        let [solar, thermal, change, infrared] = radiation_prepared(
            optics,
            m,
            ts,
            tl,
            self.prepared,
            self.solar_prepared,
            generic_isothermal,
        )?;
        if matches!(optics, Optics::GenericCold)
            && (!solar.is_finite() || !change.is_finite() || r.qsw + change < 0.)
        {
            return Err(Error::Unsupported("generic cold solar response"));
        }
        let ks = self.conductivity(offset)?;
        let kl = 0.1 + 0.03 * state.litter.liquid.as_kg_m2() / (1000. * p.litter_depth_m);
        let contact =
            2. * f * (tl - ts) / (contact_m / self.density_kg_m3 / ks + p.litter_depth_m / kl);
        let air = forcing.boundary_temperature.as_kelvin();
        let transfer =
            f * b.pressure_pa / (287.05 * air) * b.wind_m_s * (0.4 / 1000_f64.ln()).powi(2);
        let vapor = transfer
            * (forcing.specific_humidity_kg_kg - qsat(ts, b.pressure_pa, warming || cold)?);
        let donor = if (cold || generic_phase) && vapor < 0. {
            ts
        } else {
            air
        };
        let snow = [
            solar,
            thermal,
            transfer * 1004.64 * (air - ts),
            vapor * (LF + 2.501e6 + CPV * (donor - TF)),
        ];
        let power = snow.iter().sum::<f64>() + contact;
        self.finish_stage(
            input,
            StageFlux {
                ice,
                optics,
                vapor,
                snow,
                contact,
                power,
                generic_phase,
                temperature: ts,
                fraction: f,
                thermal,
                solar,
                change,
                infrared,
            },
            rates,
        )
    }

    #[allow(clippy::too_many_lines)] // Keep the atomic stage/controller or complete frozen witness together.
    fn finish_stage(
        &self,
        input: StageInput<'_>,
        flux: StageFlux,
        rates: &mut Ledger,
    ) -> Result<std::ops::ControlFlow<StageBoundary, f64>, Error> {
        let StageInput {
            ledger: y,
            segment,
            litter_branch,
            cold,
            state,
            ground: r,
        } = input;
        let StageFlux {
            ice,
            optics,
            vapor,
            snow,
            contact,
            power,
            generic_phase,
            temperature,
            fraction,
            thermal,
            solar,
            change,
            infrared,
        } = flux;
        if self.density_kg_m3.to_bits() == 25_f64.to_bits()
            && !(thermal >= 0.
                && snow[2] > 0.
                && vapor > 0.
                && contact > 0.
                && self.interval.forcing.lw_down_w_m2 > super::super::SIGMA * TF.powi(4))
        {
            return Err(Error::Unsupported("resolved isothermal heating"));
        }
        if !power.is_finite() || (r.ei != 0. && litter_branch.is_none()) {
            return Err(Error::Unsupported("resolved snow phase"));
        }
        let (seconds, snow_ice_vapor, condensation, drain) =
            self.segment_rates(segment, power, vapor)?;
        let exposed = 1. - fraction;
        let liquid_vapor = -exposed * r.el;
        let litter_ice_vapor = -exposed * r.ei;
        let (incoming, outgoing) = (liquid_vapor.max(0.), (-liquid_vapor).max(0.));
        let litter_lw = if matches!(optics, Optics::GenericCold) {
            infrared
        } else {
            r.qlw + infrared
        };
        let litter_vapor_energy = liquid_vapor * r.hv_l + litter_ice_vapor * r.hv_i;
        *rates = Ledger {
            seconds: 1.,
            water: [snow_ice_vapor, condensation, drain, incoming, outgoing],
            snow,
            litter: [
                r.qsw + change,
                litter_lw,
                -exposed * r.sensible,
                if litter_branch.is_some() {
                    litter_vapor_energy
                } else {
                    liquid_vapor * r.hv_l
                },
            ],
            contact,
            faces: r
                .faces
                .try_into()
                .map_err(|_| Error::Invalid("resolved soil faces"))?,
            ..Ledger::default()
        };
        if incoming > 0. {
            rates.litter_condensation_energy = liquid_vapor * r.hv_l;
        }
        if outgoing > 0. {
            rates.litter_evaporation_energy = -liquid_vapor * r.hv_l;
        }
        if let Some(branch) = litter_branch {
            if litter_ice_vapor > 0. {
                rates.litter_ice_vapor_in = litter_ice_vapor;
                rates.litter_ice_vapor_in_energy = litter_ice_vapor * r.hv_i;
            } else {
                rates.litter_ice_vapor_out = -litter_ice_vapor;
                rates.litter_ice_vapor_out_energy = -litter_ice_vapor * r.hv_i;
            }
            let litter_power = rates.litter.iter().sum::<f64>() - contact - rates.faces[0];
            let conversion = match branch {
                LitterBranch::Warm => litter_ice_vapor,
                LitterBranch::Plateau => litter_power / LF - liquid_vapor,
                // Revision 57 cold continuation has no liquid inventory to
                // convert: only liquid-vapor withdrawal can create phase work.
                LitterBranch::Cold => -liquid_vapor,
            };
            if !conversion.is_finite() {
                return Err(Error::Numerical("resolved litter phase rate"));
            }
            rates.litter_melt = conversion.max(0.);
            rates.litter_freeze = (-conversion).max(0.);
        }
        self.apply_stage_phase(
            StagePhaseOperands {
                segment,
                optics,
                vapor,
                ice,
                age_days: y.age_days,
                snow,
                drain,
            },
            rates,
        )?;
        *rates = Ledger::default().add(*rates, seconds);
        let phase_ok = if cold {
            temperature < TF
                && (r.el == 0.
                    || (matches!(optics, Optics::GenericCold) && self.carries_wet_generic_litter()))
                && optics.accepts_cold_flux(vapor, r.qsw, solar, change)
        } else if generic_phase {
            power > 0. && r.qsw + change >= 0.
        } else {
            power > 0. && vapor >= 0. && r.qsw + change >= 0.
        };
        if !phase_ok {
            return Err(Error::Unsupported("resolved snow phase"));
        }
        Ok(std::ops::ControlFlow::Continue(capped_stage_support(
            optics,
            cfl_limit(&state, &self.owner.parameters)?,
        )))
    }

    fn apply_stage_phase(
        &self,
        operands: StagePhaseOperands,
        rates: &mut Ledger,
    ) -> Result<(), Error> {
        let StagePhaseOperands {
            segment,
            optics,
            vapor,
            ice,
            age_days,
            snow,
            drain,
        } = operands;
        if let Segment::Cold { initial_age, .. } = segment
            && !matches!(optics, Optics::MayNight(_))
        {
            rates.record_ice_exchange(vapor, ice, initial_age + age_days)?;
        } else if matches!(
            segment,
            Segment::Warming {
                optics: Optics::GenericCold
            }
        ) {
            rates.record_ice_exchange(vapor, ice, self.initial_age + age_days)?;
        } else if matches!(
            segment,
            Segment::Draining {
                optics: Optics::GenericCold,
                ..
            }
        ) {
            rates.age_days = 1. / 86_400.;
            if vapor > 0. {
                rates.phase_condensation = vapor;
                rates.phase_condensation_energy = snow[3];
            } else {
                rates.phase_evaporation = -vapor;
                rates.phase_evaporation_energy = -snow[3];
            }
            rates.phase_melt = drain - rates.phase_condensation + rates.phase_evaporation;
        }
        Ok(())
    }

    fn historical_vapor_guard(segment: Segment) -> bool {
        !matches!(
            segment,
            Segment::Cold {
                optics: Optics::GenericCold,
                ..
            } | Segment::Warming {
                optics: Optics::GenericCold
            } | Segment::Draining {
                optics: Optics::GenericCold,
                ..
            }
        )
    }

    fn rk4_tableau<T, F>(
        start: &T,
        x: f64,
        dx: f64,
        result: &mut T,
        mut stage: F,
    ) -> Result<Option<std::ops::ControlFlow<StageBoundary>>, Error>
    where
        T: Rk4Increment,
        F: FnMut(&T, f64, &mut T) -> Result<std::ops::ControlFlow<StageBoundary, f64>, Error>,
    {
        let mut a = T::zero();
        let cap = match stage(start, x, &mut a)? {
            std::ops::ControlFlow::Continue(cap) => cap,
            std::ops::ControlFlow::Break(boundary) => {
                return Ok(Some(std::ops::ControlFlow::Break(boundary)));
            }
        };
        if a.seconds() * dx > cap {
            return Ok(None);
        }
        let mut b = T::zero();
        let cap = match stage(&start.add_scaled(a, dx / 2.), x + dx / 2., &mut b)? {
            std::ops::ControlFlow::Continue(cap) => cap,
            std::ops::ControlFlow::Break(boundary) => {
                return Ok(Some(std::ops::ControlFlow::Break(boundary)));
            }
        };
        if b.seconds() * dx > cap {
            return Ok(None);
        }
        let mut c = T::zero();
        let cap = match stage(&start.add_scaled(b, dx / 2.), x + dx / 2., &mut c)? {
            std::ops::ControlFlow::Continue(cap) => cap,
            std::ops::ControlFlow::Break(boundary) => {
                return Ok(Some(std::ops::ControlFlow::Break(boundary)));
            }
        };
        if c.seconds() * dx > cap {
            return Ok(None);
        }
        let mut d = T::zero();
        let cap = match stage(&start.add_scaled(c, dx), x + dx, &mut d)? {
            std::ops::ControlFlow::Continue(cap) => cap,
            std::ops::ControlFlow::Break(boundary) => {
                return Ok(Some(std::ops::ControlFlow::Break(boundary)));
            }
        };
        if d.seconds() * dx > cap {
            return Ok(None);
        }
        *result = T::zero()
            .add_scaled(a, dx / 6.)
            .add_scaled(b, dx / 3.)
            .add_scaled(c, dx / 3.)
            .add_scaled(d, dx / 6.);
        Ok(Some(std::ops::ControlFlow::Continue(())))
    }

    // Return an increment, so the error estimate never subtracts two
    // nearly equal large stored soil energies. None is a time-cap retry.
    fn rk4(
        &self,
        start: &Ledger,
        segment: Segment,
        x: f64,
        dx: f64,
        result: &mut Ledger,
    ) -> Result<Option<std::ops::ControlFlow<StageBoundary>>, Error> {
        Self::rk4_tableau(start, x, dx, result, |state, coordinate, rates| {
            self.stage(state, segment, coordinate, rates)
        })
    }

    fn litter_phase_stage(
        &self,
        accepted: &Ledger,
        segment: Segment,
        frame: LitterFrame,
        tag: LitterPhaseTag,
        coordinate: f64,
        rates: &mut Ledger,
    ) -> Result<std::ops::ControlFlow<StageBoundary, f64>, Error> {
        let mass = litter_phase_mass(&self.owner.state, *accepted);
        let physical_h = litter_phase_physical_enthalpy(&self.owner.state, *accepted);
        let (branch, mut h) = match frame {
            LitterFrame::WarmTime => (LitterBranch::Warm, physical_h),
            LitterFrame::WarmChart { g_anchor } => {
                (LitterBranch::Warm, LF * mass + g_anchor * (1. - coordinate))
            }
            LitterFrame::PlateauTime { enthalpy_offset } => {
                (LitterBranch::Plateau, physical_h + enthalpy_offset)
            }
            LitterFrame::LowerChart { h_anchor } => {
                (LitterBranch::Plateau, h_anchor * (1. - coordinate))
            }
            LitterFrame::ColdTime { enthalpy_offset } => {
                (LitterBranch::Cold, physical_h + enthalpy_offset)
            }
        };
        if matches!(
            tag,
            LitterPhaseTag::IncomingWarmEndpoint | LitterPhaseTag::OutgoingPlateauStart
        ) {
            h = LF * mass;
        }
        let mut physical = Ledger::default();
        let outcome = self.stage_with_endpoint_for_litter_branch(
            accepted,
            segment,
            Some(branch),
            Some(tag),
            Some((mass, h)),
            coordinate,
            false,
            &mut physical,
        )?;
        let std::ops::ControlFlow::Continue(cap) = outcome else {
            return Ok(outcome);
        };
        if let LitterFrame::WarmChart { g_anchor } = frame {
            let seconds = physical.seconds;
            if !(seconds.is_finite() && seconds > 0.) {
                return Err(Error::Numerical("resolved litter stage time"));
            }
            let a = litter_phase_net_mass(physical) / seconds;
            let power = litter_phase_power(physical) / seconds;
            let dt_dx = litter_chart_time_scale(g_anchor, power - LF * a)?;
            physical = Ledger::default().add(physical, dt_dx / seconds);
        }
        if let LitterFrame::LowerChart { h_anchor } = frame {
            let seconds = physical.seconds;
            if !(seconds.is_finite() && seconds > 0.) {
                return Err(Error::Numerical("resolved litter lower stage time"));
            }
            let power = litter_phase_power(physical) / seconds;
            let dt_dx = litter_chart_time_scale(h_anchor, power)?;
            physical = Ledger::default().add(physical, dt_dx / seconds);
        }
        *rates = physical;
        Ok(std::ops::ControlFlow::Continue(cap))
    }

    #[allow(clippy::too_many_arguments)] // The mass-coordinate stage explicitly names every canonical tableau operand.
    fn mass_stage(
        &self,
        start: &Ledger,
        segment: Segment,
        coordinate: f64,
        mass_span: f64,
        endpoint: bool,
        stage_cap_s: &mut f64,
        result: &mut Ledger,
    ) -> Result<Option<std::ops::ControlFlow<StageBoundary>>, Error> {
        let mut time_rates = Ledger::default();
        let cap = match self.stage_with_endpoint(
            start,
            segment,
            coordinate,
            endpoint,
            &mut time_rates,
        )? {
            std::ops::ControlFlow::Continue(cap) => cap,
            std::ops::ControlFlow::Break(boundary) => {
                return Ok(Some(std::ops::ControlFlow::Break(boundary)));
            }
        };
        let ice_rate = time_rates.water[0] + time_rates.water[1] - time_rates.water[2];
        if !ice_rate.is_finite() || ice_rate >= 0. {
            return Err(Error::Unsupported(
                "ordinary suspension nondepleting mass rate",
            ));
        }
        let scale = -mass_span / ice_rate;
        if !scale.is_finite() || scale <= 0. {
            return Err(Error::Numerical("ordinary suspension mass coordinate"));
        }
        *result = Ledger::default().add(time_rates, scale);
        *stage_cap_s = cap;
        Ok(Some(std::ops::ControlFlow::Continue(())))
    }

    fn rk4_suspension_mass(
        &self,
        start: &Ledger,
        segment: Segment,
        x: f64,
        dx: f64,
        mass_span: f64,
        result: &mut Ledger,
    ) -> Result<Option<std::ops::ControlFlow<StageBoundary>>, Error> {
        let mut a = Ledger::default();
        let mut a_cap = f64::INFINITY;
        let a_outcome = self.mass_stage(start, segment, x, mass_span, false, &mut a_cap, &mut a)?;
        if !matches!(a_outcome, Some(std::ops::ControlFlow::Continue(()))) {
            return Ok(a_outcome);
        }
        if a.seconds * dx > a_cap.min(225. / 256.) {
            return Ok(None);
        }
        let mut b = Ledger::default();
        let mut b_cap = f64::INFINITY;
        let b_outcome = self.mass_stage(
            &start.add(a, dx / 2.),
            segment,
            x + dx / 2.,
            mass_span,
            false,
            &mut b_cap,
            &mut b,
        )?;
        if !matches!(b_outcome, Some(std::ops::ControlFlow::Continue(()))) {
            return Ok(b_outcome);
        }
        if b.seconds * dx > b_cap.min(225. / 256.) {
            return Ok(None);
        }
        let mut c = Ledger::default();
        let mut c_cap = f64::INFINITY;
        let c_outcome = self.mass_stage(
            &start.add(b, dx / 2.),
            segment,
            x + dx / 2.,
            mass_span,
            false,
            &mut c_cap,
            &mut c,
        )?;
        if !matches!(c_outcome, Some(std::ops::ControlFlow::Continue(()))) {
            return Ok(c_outcome);
        }
        if c.seconds * dx > c_cap.min(225. / 256.) {
            return Ok(None);
        }
        let mut d = Ledger::default();
        let endpoint = (x + dx).to_bits() == 1_f64.to_bits();
        let mut d_cap = f64::INFINITY;
        let d_outcome = self.mass_stage(
            &start.add(c, dx),
            segment,
            x + dx,
            mass_span,
            endpoint,
            &mut d_cap,
            &mut d,
        )?;
        if !matches!(d_outcome, Some(std::ops::ControlFlow::Continue(()))) {
            return Ok(d_outcome);
        }
        if d.seconds * dx > d_cap.min(225. / 256.) {
            return Ok(None);
        }
        *result = Ledger::default()
            .add(a, dx / 6.)
            .add(b, dx / 3.)
            .add(c, dx / 3.)
            .add(d, dx / 6.);
        Ok(Some(std::ops::ControlFlow::Continue(())))
    }

    fn localize_suspension(
        &self,
        prefix: &Ledger,
        counts: &mut Counts,
    ) -> Result<SuspensionLocalization, Error> {
        let initial_ice = prefix.ice(self.initial_ice);
        let span = initial_ice - self.fraction;
        if !(initial_ice > self.fraction && span.is_finite()) {
            return Err(Error::Conservation("ordinary suspension prefix"));
        }
        let segment = Segment::Cold {
            optics: Optics::GenericCold,
            initial_age: self.initial_age + prefix.age_days,
        };
        let mut y = *prefix;
        let mut x = 0.;
        let mut dx = 1. / 64.;
        let mut streak = 0;
        while x < 1. {
            let mut coarse = Ledger::default();
            let coarse_outcome = self.rk4_suspension_mass(&y, segment, x, dx, span, &mut coarse)?;
            let mut first = Ledger::default();
            let first_outcome =
                self.rk4_suspension_mass(&y, segment, x, dx / 2., span, &mut first)?;
            let mut last = Ledger::default();
            let last_outcome = if matches!(first_outcome, Some(std::ops::ControlFlow::Continue(())))
            {
                self.rk4_suspension_mass(
                    &y.add(first, 1.),
                    segment,
                    x + dx / 2.,
                    dx / 2.,
                    span,
                    &mut last,
                )?
            } else {
                None
            };
            let accepted = matches!(coarse_outcome, Some(std::ops::ControlFlow::Continue(())))
                && matches!(first_outcome, Some(std::ops::ControlFlow::Continue(())))
                && matches!(last_outcome, Some(std::ops::ControlFlow::Continue(())))
                && first.add(last, 1.).agrees(coarse, dx);
            if !accepted {
                if matches!(
                    coarse_outcome,
                    Some(std::ops::ControlFlow::Break(StageBoundary::ColdCrossing))
                ) || matches!(
                    first_outcome,
                    Some(std::ops::ControlFlow::Break(StageBoundary::ColdCrossing))
                ) || matches!(
                    last_outcome,
                    Some(std::ops::ControlFlow::Break(StageBoundary::ColdCrossing))
                ) {
                    return Ok(SuspensionLocalization::ColdCrossing(y));
                }
                streak += 1;
                counts.rejected += 1;
                if streak > 64 {
                    return Err(Error::Numerical("ordinary suspension refinement"));
                }
                dx /= 2.;
                continue;
            }
            let fine = first.add(last, 1.);
            let candidate = y.add(fine, 1.);
            let expected_ice = initial_ice - span * (x + dx);
            if (candidate.ice(self.initial_ice) - expected_ice).abs() > 1e-9 {
                return Err(Error::Conservation("ordinary suspension mass geometry"));
            }
            y = candidate;
            x += dx;
            counts.accepted += 1;
            if streak == 0 {
                dx = (2. * dx).min(1. - x);
            } else {
                dx = dx.min(1. - x);
            }
            streak = 0;
        }
        if (y.ice(self.initial_ice) - self.fraction).abs() > 1e-9 {
            return Err(Error::Conservation("ordinary suspension endpoint"));
        }
        Ok(SuspensionLocalization::Event(y))
    }

    fn integrate(
        &self,
        segment: Segment,
        start: &Ledger,
        counts: &mut Counts,
    ) -> Result<Ledger, Error> {
        match self.integrate_outcome(segment, start, counts)? {
            IntegrateOutcome::Complete(value) => Ok(value),
            IntegrateOutcome::ColdCrossing(_) => {
                Err(Error::Conservation("unexpected cold crossing"))
            }
            IntegrateOutcome::Suspension(_) => Err(Error::Unsupported(
                "ordinary unresolved common-node response",
            )),
            IntegrateOutcome::LitterPhase(_, _) => Err(Error::Unsupported(
                "resolved litter phase outside ordinary segment",
            )),
        }
    }

    fn close(
        &self,
        y: &Ledger,
        state: &NativeGroundState,
        final_ice: f64,
        final_heat: f64,
    ) -> Result<(), Error> {
        let before = &self.owner.state;
        let dl = state.litter.enthalpy.as_j_m2() - before.litter.enthalpy.as_j_m2();
        let db = state.litter.total_water.as_kg_m2() - before.litter.total_water.as_kg_m2();
        let [frost, cond, drain, incoming, outgoing] = y.water;
        let heat = |v: f64| v.abs() <= 1e-6;
        let water = |v: f64| v.abs() <= 1e-9;
        let litter = y.litter.iter().sum::<f64>();
        let snow = y.snow.iter().sum::<f64>();
        if !heat(self.initial_heat + y.heat() - LF * drain - final_heat)
            || !heat(dl - litter - LF * drain + y.contact + y.faces[0])
            || !water(final_ice - self.initial_ice - frost - cond + drain)
            || !water(db - drain - incoming + outgoing)
            || !water(final_ice - self.initial_ice + db - frost - cond - incoming + outgoing)
        {
            return Err(Error::Conservation("resolved surface closure"));
        }
        let mut column = dl - self.initial_heat + final_heat;
        for (i, (a, b)) in before.soil.iter().zip(&state.soil).enumerate() {
            let delta = b.enthalpy.as_j_m2() - a.enthalpy.as_j_m2();
            let out = if i == 9 { 0. } else { y.faces[i + 1] };
            if !heat(delta - y.faces[i] + out) || a.total_water != b.total_water {
                return Err(Error::Conservation("resolved layer closure"));
            }
            column += delta;
        }
        if !heat(column - snow - litter) {
            return Err(Error::Conservation("resolved column closure"));
        }
        Ok(())
    }
}

fn phase56_owner_coordinates(
    state: &NativeGroundState,
    snow_mass: f64,
    snow_enthalpy: f64,
) -> [f64; 14] {
    let mut owner = [0.; 14];
    owner[0] = snow_mass;
    owner[1] = snow_enthalpy;
    owner[2] = state.litter.total_water.as_kg_m2();
    owner[3] = state.litter.enthalpy.as_j_m2();
    for (index, soil) in state.soil.iter().enumerate() {
        owner[4 + index] = soil.enthalpy.as_j_m2();
    }
    owner
}

fn litter_chart_time_scale(anchor: f64, derivative: f64) -> Result<f64, Error> {
    if !(anchor.is_finite() && anchor > 0. && derivative.is_finite() && derivative < 0.) {
        return Err(Error::Unsupported("resolved litter directed event"));
    }
    let scale = -anchor / derivative;
    if !(scale.is_finite() && scale > 0.) {
        return Err(Error::Unsupported("resolved litter directed event"));
    }
    Ok(scale)
}

#[allow(clippy::large_types_passed_by_value)] // Immutable value snapshots keep rejected probes isolated.
fn litter_phase_mass(initial: &NativeGroundState, ledger: Ledger) -> f64 {
    initial.litter.total_water.as_kg_m2() + ledger.water[2] + ledger.water[3] - ledger.water[4]
        + ledger.litter_ice_vapor_in
        - ledger.litter_ice_vapor_out
}

#[allow(clippy::large_types_passed_by_value)] // Immutable value snapshots keep rejected probes isolated.
fn litter_phase_power(ledger: Ledger) -> f64 {
    ledger.litter.iter().sum::<f64>() - ledger.contact - ledger.faces[0]
}

#[allow(clippy::large_types_passed_by_value)] // Immutable value snapshots keep rejected probes isolated.
fn litter_phase_physical_enthalpy(initial: &NativeGroundState, ledger: Ledger) -> f64 {
    initial.litter.enthalpy.as_j_m2() + litter_phase_power(ledger) + LF * ledger.water[2]
}

#[allow(clippy::large_types_passed_by_value)] // Immutable value snapshots keep rejected probes isolated.
fn litter_phase_net_mass(ledger: Ledger) -> f64 {
    ledger.water[2] + ledger.water[3] - ledger.water[4] + ledger.litter_ice_vapor_in
        - ledger.litter_ice_vapor_out
}

/// Agreement additions for the shared controller.  These are increment
/// comparisons only: no cumulative owner energy is subtracted here.
#[allow(clippy::large_types_passed_by_value)] // Immutable value snapshots keep rejected probes isolated.
fn litter_phase_agrees(
    fine: Ledger,
    coarse: Ledger,
    frame: LitterFrame,
    g_anchor: f64,
    dx: f64,
    w: f64,
) -> bool {
    if !(w.is_finite() && w > 0. && fine.agrees(coarse, w)) {
        return false;
    }
    let fine_mass = litter_phase_net_mass(fine);
    let coarse_mass = litter_phase_net_mass(coarse);
    if (fine_mass - coarse_mass).abs() > w * 1e-9 {
        return false;
    }
    let (fine_h, coarse_h) = match frame {
        LitterFrame::WarmChart { .. } => (
            LF * fine_mass - g_anchor * dx,
            LF * coarse_mass - g_anchor * dx,
        ),
        LitterFrame::LowerChart { .. } => (-g_anchor * dx, -g_anchor * dx),
        LitterFrame::WarmTime | LitterFrame::PlateauTime { .. } | LitterFrame::ColdTime { .. } => {
            (litter_phase_power(fine), litter_phase_power(coarse))
        }
    };
    (fine_h - coarse_h).abs() <= w * 1e-6
}

#[allow(clippy::large_types_passed_by_value)] // Immutable value snapshots keep rejected probes isolated.
fn phase56_ledger_coordinates(ledger: Ledger) -> [f64; 43] {
    let mut coordinates = [0.; 43];
    coordinates[14] = ledger.frost;
    coordinates[15] = ledger.sublimation;
    coordinates[16] = ledger.water[3];
    coordinates[17] = ledger.water[4];
    coordinates[18] = ledger.litter_ice_vapor_in;
    coordinates[19] = ledger.litter_ice_vapor_out;
    coordinates[20] = ledger.vapor_in;
    coordinates[21] = ledger.vapor_out;
    coordinates[22] = ledger.litter_condensation_energy;
    coordinates[23] = ledger.litter_evaporation_energy;
    coordinates[24] = ledger.litter_ice_vapor_in_energy;
    coordinates[25] = ledger.litter_ice_vapor_out_energy;
    coordinates[26] = ledger.snow[1];
    coordinates[27] = ledger.litter[1];
    coordinates[28] = ledger.snow[2];
    coordinates[29] = ledger.litter[2];
    coordinates[30] = ledger.contact;
    coordinates[31..41].copy_from_slice(&ledger.faces);
    coordinates[41] = ledger.litter_melt;
    coordinates[42] = ledger.litter_freeze;
    coordinates
}

#[allow(clippy::large_types_passed_by_value)] // Immutable value snapshots keep rejected probes isolated.
fn phase56_coordinates(owner: [f64; 14], ledger: Ledger) -> [f64; 43] {
    let mut coordinates = phase56_ledger_coordinates(ledger);
    coordinates[..14].copy_from_slice(&owner);
    coordinates
}

#[allow(clippy::large_types_passed_by_value)] // Immutable value snapshots keep rejected probes isolated.
fn phase56_interval(
    start_owner: [f64; 14],
    end_owner: [f64; 14],
    ledger: Ledger,
) -> LitterPhaseInterval {
    LitterPhaseInterval {
        start_owner,
        end_owner,
        ledger: phase56_ledger_coordinates(ledger),
        snow_shortwave_j_m2: ledger.snow[0],
        litter_shortwave_j_m2: ledger.litter[0],
        snow_age_increment_days: ledger.age_days,
    }
}

#[allow(clippy::too_many_arguments)] // Interval timing and snapshots are explicit custody joins.
fn phase_history_intervals(
    first: &LitterPhaseInterval,
    first_regime: LitterPhaseRegime,
    first_start_s: f64,
    first_end_s: f64,
    second: &LitterPhaseInterval,
    second_regime: LitterPhaseRegime,
    second_start_s: f64,
    second_end_s: f64,
    third: Option<&LitterPhaseInterval>,
    third_start_s: Option<f64>,
    third_end_s: f64,
    snapshots: &[(f64, LitterPhaseOwnerSnapshot)],
) -> Vec<LitterPhaseHistoryInterval> {
    let mut result = vec![
        history_interval(
            first,
            first_regime,
            first_start_s,
            first_end_s,
            &snapshots[0].1,
            &snapshots[1].1,
        ),
        history_interval(
            second,
            second_regime,
            second_start_s,
            second_end_s,
            &snapshots[1].1,
            &snapshots[2].1,
        ),
    ];
    if let (Some(interval), Some(start_s)) = (third, third_start_s) {
        result.push(history_interval(
            interval,
            LitterPhaseRegime::Cold,
            start_s,
            third_end_s,
            &snapshots[2].1,
            &snapshots[3].1,
        ));
    }
    result
}

fn history_interval(
    interval: &LitterPhaseInterval,
    regime: LitterPhaseRegime,
    start_elapsed_s: f64,
    end_elapsed_s: f64,
    start_state: &LitterPhaseOwnerSnapshot,
    end_state: &LitterPhaseOwnerSnapshot,
) -> LitterPhaseHistoryInterval {
    let assertions = assertions_from_snapshots(
        start_state,
        end_state,
        &interval.ledger,
        interval.snow_shortwave_j_m2,
        interval.litter_shortwave_j_m2,
        interval.snow_age_increment_days,
    );
    LitterPhaseHistoryInterval {
        regime,
        start_elapsed_s,
        end_elapsed_s,
        start_owner: interval.start_owner,
        end_owner: interval.end_owner,
        raw: interval.ledger,
        snow_sw_j_m2: interval.snow_shortwave_j_m2,
        litter_sw_j_m2: interval.litter_shortwave_j_m2,
        snow_age_increment_days: interval.snow_age_increment_days,
        assertions,
    }
}

/// Independently reconstruct the per-interval owner residuals from copied
/// endpoints and the directional raw ledger.  These residuals are audit
/// assertions, never inputs to a later whole-clock closure.
fn assertions_from_snapshots(
    a: &LitterPhaseOwnerSnapshot,
    b: &LitterPhaseOwnerSnapshot,
    q: &[f64; 43],
    snow_sw_j_m2: f64,
    litter_sw_j_m2: f64,
    snow_age_increment_days: f64,
) -> LitterPhaseAssertions {
    let soil_energy_residual_j_m2 = std::array::from_fn(|i| {
        b.soil[i].enthalpy_j_m2 - a.soil[i].enthalpy_j_m2 - q[31 + i]
            + if i == 9 { 0. } else { q[32 + i] }
    });
    let soil_water_residual_kg_m2 =
        std::array::from_fn(|i| b.soil[i].total_water_kg_m2 - a.soil[i].total_water_kg_m2);
    let delta_water = (b.snow.mass_kg_m2
        + b.litter.total_kg_m2
        + b.soil
            .iter()
            .map(|soil| soil.total_water_kg_m2)
            .sum::<f64>())
        - (a.snow.mass_kg_m2
            + a.litter.total_kg_m2
            + a.soil
                .iter()
                .map(|soil| soil.total_water_kg_m2)
                .sum::<f64>());
    let delta_energy = (b.snow.enthalpy_j_m2
        + b.litter.physical_enthalpy_j_m2
        + b.soil.iter().map(|soil| soil.enthalpy_j_m2).sum::<f64>())
        - (a.snow.enthalpy_j_m2
            + a.litter.physical_enthalpy_j_m2
            + a.soil.iter().map(|soil| soil.enthalpy_j_m2).sum::<f64>());
    LitterPhaseAssertions {
        snow_mass_residual_kg_m2: b.snow.mass_kg_m2 - a.snow.mass_kg_m2 - q[14] + q[15],
        litter_mass_residual_kg_m2: b.litter.total_kg_m2 - a.litter.total_kg_m2 - q[16] + q[17]
            - q[18]
            + q[19],
        litter_liquid_residual_kg_m2: b.litter.liquid_kg_m2 - a.litter.liquid_kg_m2 - q[16] + q[17]
            - q[41]
            + q[42],
        litter_ice_residual_kg_m2: b.litter.ice_kg_m2 - a.litter.ice_kg_m2 - q[18] + q[19] + q[41]
            - q[42],
        soil_water_residual_kg_m2,
        column_water_residual_kg_m2: delta_water - q[14] + q[15] - q[16] + q[17] - q[18] + q[19],
        snow_energy_residual_j_m2: b.snow.enthalpy_j_m2
            - a.snow.enthalpy_j_m2
            - snow_sw_j_m2
            - q[26]
            - q[28]
            - q[20]
            + q[21]
            - q[30],
        litter_physical_energy_residual_j_m2: b.litter.physical_enthalpy_j_m2
            - a.litter.physical_enthalpy_j_m2
            - litter_sw_j_m2
            - q[27]
            - q[29]
            - q[22]
            + q[23]
            - q[24]
            + q[25]
            + q[30]
            + q[31],
        soil_energy_residual_j_m2,
        column_energy_residual_j_m2: delta_energy
            - snow_sw_j_m2
            - litter_sw_j_m2
            - q[26]
            - q[27]
            - q[28]
            - q[29]
            - q[20]
            + q[21]
            - q[22]
            + q[23]
            - q[24]
            + q[25],
        litter_caloric_projection_j_m2: b.litter.caloric_enthalpy_j_m2
            - b.litter.physical_enthalpy_j_m2,
        snow_age_residual_days: b.snow.age_days - a.snow.age_days - snow_age_increment_days,
    }
}

fn history_whole(
    start_state: LitterPhaseOwnerSnapshot,
    end_state: LitterPhaseOwnerSnapshot,
    intervals: &[LitterPhaseHistoryInterval],
) -> Result<LitterPhaseHistoryWhole, Error> {
    let first = intervals
        .first()
        .ok_or(Error::Invalid("resolved litter history"))?;
    let mut raw = [0.; 43];
    let mut snow_sw_j_m2 = 0.;
    let mut litter_sw_j_m2 = 0.;
    let mut snow_age_increment_days = 0.;
    for interval in intervals {
        for (whole, value) in raw.iter_mut().zip(interval.raw) {
            *whole += value;
        }
        snow_sw_j_m2 += interval.snow_sw_j_m2;
        litter_sw_j_m2 += interval.litter_sw_j_m2;
        snow_age_increment_days += interval.snow_age_increment_days;
    }
    let assertions = assertions_from_snapshots(
        &start_state,
        &end_state,
        &raw,
        snow_sw_j_m2,
        litter_sw_j_m2,
        snow_age_increment_days,
    );
    if first.start_elapsed_s != 0. || intervals.last().map(|v| v.end_elapsed_s) != Some(1800.) {
        return Err(Error::Invalid("resolved litter history timing"));
    }
    Ok(LitterPhaseHistoryWhole {
        start_state,
        end_state,
        raw,
        snow_sw_j_m2,
        litter_sw_j_m2,
        snow_age_increment_days,
        assertions,
    })
}

fn validate_litter_phase_assertions(assertions: &LitterPhaseAssertions) -> Result<(), Error> {
    let mass = [
        assertions.snow_mass_residual_kg_m2,
        assertions.litter_mass_residual_kg_m2,
        assertions.litter_liquid_residual_kg_m2,
        assertions.litter_ice_residual_kg_m2,
        assertions.column_water_residual_kg_m2,
        assertions.snow_age_residual_days,
    ];
    let energy = [
        assertions.snow_energy_residual_j_m2,
        assertions.litter_physical_energy_residual_j_m2,
        assertions.column_energy_residual_j_m2,
    ];
    if mass
        .iter()
        .chain(assertions.soil_water_residual_kg_m2.iter())
        .any(|value| !value.is_finite())
        || energy
            .iter()
            .chain(assertions.soil_energy_residual_j_m2.iter())
            .any(|value| !value.is_finite())
        || !assertions.litter_caloric_projection_j_m2.is_finite()
    {
        return Err(Error::Numerical("resolved litter history assertions"));
    }
    if mass
        .iter()
        .chain(assertions.soil_water_residual_kg_m2.iter())
        .any(|value| value.abs() > 1e-9)
        || energy
            .iter()
            .chain(assertions.soil_energy_residual_j_m2.iter())
            .any(|value| value.abs() > 1e-6)
    {
        return Err(Error::Conservation("resolved litter history assertions"));
    }
    Ok(())
}

fn validate_litter_phase_history(history: &LitterPhaseHistory) -> Result<(), Error> {
    for interval in &history.intervals {
        validate_litter_phase_assertions(&interval.assertions)?;
    }
    validate_litter_phase_assertions(&history.whole.assertions)
}

fn owner_snapshot(
    state: &NativeGroundState,
    parameters: &super::super::NativeGroundParameters,
    snow_mass: f64,
    snow_enthalpy: f64,
    age_days: f64,
    caloric_enthalpy: f64,
    physical_enthalpy: f64,
) -> Result<LitterPhaseOwnerSnapshot, Error> {
    if !(snow_mass.is_finite()
        && snow_mass > 0.
        && snow_enthalpy.is_finite()
        && age_days.is_finite())
    {
        return Err(Error::Conservation("resolved litter snapshot snow"));
    }
    let soil: [LitterPhaseSoilSnapshot; 10] = state
        .soil
        .iter()
        .enumerate()
        .map(|(index, layer)| {
            let (_, liquid, ice) = soil_inverse(
                layer.enthalpy.as_j_m2(),
                layer.total_water.as_kg_m2(),
                parameters,
                index,
            )?;
            Ok(LitterPhaseSoilSnapshot {
                total_water_kg_m2: layer.total_water.as_kg_m2(),
                enthalpy_j_m2: layer.enthalpy.as_j_m2(),
                // The state cache has already passed NativeGroundState::validate;
                // preserve that exact accepted temperature while the canonical
                // inverse supplies only the phase witnesses.
                temperature_k: layer.temperature.as_kelvin(),
                liquid_kg_m2: liquid,
                ice_kg_m2: ice,
            })
        })
        .collect::<Result<Vec<_>, Error>>()?
        .try_into()
        .map_err(|_| Error::Conservation("resolved litter snapshot soil"))?;
    let litter = &state.litter;
    Ok(LitterPhaseOwnerSnapshot {
        litter: LitterPhaseLitterSnapshot {
            total_kg_m2: litter.total_water.as_kg_m2(),
            liquid_kg_m2: litter.liquid.as_kg_m2(),
            ice_kg_m2: litter.ice.as_kg_m2(),
            caloric_enthalpy_j_m2: caloric_enthalpy,
            physical_enthalpy_j_m2: physical_enthalpy,
            temperature_k: litter.temperature.as_kelvin(),
            capacity_state: litter.capacity_state,
        },
        snow: LitterPhaseSnowSnapshot {
            mass_kg_m2: snow_mass,
            enthalpy_j_m2: snow_enthalpy,
            temperature_k: TF + snow_enthalpy / (2100. * snow_mass),
            age_days,
        },
        soil,
    })
}

#[derive(Clone, Copy, Default)]
struct Counts {
    reversal_s: Option<f64>,
    accepted: usize,
    rejected: usize,
}

/// A `GenericCold` RK proposal may prove that its *trial* leaves the cold
/// enthalpy domain.  The proposal is deliberately not retained: only the
/// immutable accepted prefix can seed the phase continuation.
enum GenericColdPrefix {
    Complete(Ledger),
    LitterPhase(Ledger, Box<LitterPhaseOutcome>),
    Warming(Ledger),
    Suspension(Ledger),
    Isothermal,
}

enum IntegrateOutcome {
    Complete(Ledger),
    ColdCrossing(Ledger),
    Suspension(Ledger),
    LitterPhase(Ledger, Box<LitterPhaseOutcome>),
}

enum SuspensionLocalization {
    Event(Ledger),
    ColdCrossing(Ledger),
}

#[derive(Clone, Copy)]
struct GenericPhaseLedgers<'a> {
    prefix: &'a Ledger,
    warm: &'a Ledger,
    tail: &'a Ledger,
}

#[derive(Clone, Copy)]
struct GenericPhaseInitial {
    ice: f64,
    heat: f64,
    onset_ice: f64,
    remainder_s: f64,
    age: f64,
}

fn generic_phase_report(
    ledgers: GenericPhaseLedgers<'_>,
    initial: GenericPhaseInitial,
    counts: &Counts,
) -> Result<NativeGroundPhaseReport, Error> {
    let GenericPhaseLedgers { prefix, warm, tail } = ledgers;
    let GenericPhaseInitial {
        ice: initial_ice,
        heat: initial_heat,
        onset_ice,
        remainder_s,
        age: initial_age,
    } = initial;
    let y = prefix.add(*tail, 1.);
    let condensation = tail.phase_condensation;
    let evaporation = tail.phase_evaporation;
    let drainage = tail.water[2];
    let melt = tail.phase_melt;
    let exact_end = remainder_s == 0.;
    if !((exact_end && drainage == 0. && melt == 0. && condensation == 0. && evaporation == 0.)
        || (drainage > 0.
            && melt > 0.
            && (melt + condensation - evaporation - drainage).abs() <= 1e-9))
    {
        return Err(Error::Conservation("generic cold phase mass"));
    }
    Ok(NativeGroundPhaseReport {
        pre_mass_kg_m2: initial_ice,
        pre_enthalpy_j_m2: initial_heat,
        onset_mass_kg_m2: onset_ice,
        post_phase_mass_kg_m2: y.ice(initial_ice),
        onset_elapsed_s: prefix.seconds + warm.seconds,
        prefix_elapsed_s: prefix.seconds + warm.seconds,
        // This is the authoritative support from the exact clock end to the
        // accepted onset event. Reconstructing it from the accumulated tail
        // ledger loses the public clock partition to rounding.
        remainder_elapsed_s: remainder_s,
        frost_kg_m2: prefix.frost + warm.frost,
        sublimation_kg_m2: prefix.sublimation + warm.sublimation,
        condensation_kg_m2: condensation,
        evaporation_kg_m2: evaporation,
        melt_kg_m2: melt,
        drainage_kg_m2: drainage,
        drainage_enthalpy_j_m2: LF * drainage,
        phase_heat_j_m2: LF * melt,
        frost_vapor_in_j_m2: prefix.vapor_in + warm.vapor_in,
        sublimation_vapor_out_j_m2: prefix.vapor_out + warm.vapor_out,
        condensation_vapor_in_j_m2: tail.phase_condensation_energy,
        evaporation_vapor_out_j_m2: tail.phase_evaporation_energy,
        snow_sw_j_m2: y.snow[0],
        snow_lw_j_m2: y.snow[1],
        snow_sensible_j_m2: y.snow[2],
        litter_to_snow_j_m2: y.contact,
        litter_sw_j_m2: y.litter[0],
        litter_lw_j_m2: y.litter[1],
        litter_sensible_j_m2: y.litter[2],
        litter_condensation_kg_m2: y.water[3],
        litter_evaporation_kg_m2: y.water[4],
        litter_condensation_energy_j_m2: y.litter_condensation_energy,
        litter_evaporation_energy_j_m2: y.litter_evaporation_energy,
        soil_faces_j_m2: y.faces.to_vec(),
        accepted_pairs: counts.accepted,
        rejected_pairs: counts.rejected,
        pre_age_days: initial_age,
        onset_age_days: initial_age + prefix.age_days + warm.age_days,
        post_age_days: initial_age + y.age_days,
    })
}

impl Clock<'_> {
    #[allow(clippy::float_cmp)] // Canonical owned endpoints and custody identities require exact equality.
    #[cfg(test)]
    fn run_litter_clock(
        &self,
        observation_after_event_s: Option<f64>,
    ) -> Result<(Ledger, LitterController, Counts), Error> {
        self.run_litter_clock_with_observation(observation_after_event_s, None)
    }

    #[cfg(test)]
    fn run_litter_two_event_clock(
        &self,
        observation_after_lower_s: f64,
    ) -> Result<(Ledger, LitterController, Counts), Error> {
        self.run_litter_clock_with_observation(None, Some(observation_after_lower_s))
    }

    #[cfg(test)]
    #[allow(clippy::float_cmp)] // Canonical owned endpoints and custody identities require exact equality.
    fn run_litter_clock_with_observation(
        &self,
        observation_after_event_s: Option<f64>,
        observation_after_lower_s: Option<f64>,
    ) -> Result<(Ledger, LitterController, Counts), Error> {
        let initial = &self.owner.state;
        let litter = &initial.litter;
        let total = litter.total_water.as_kg_m2();
        if !(observation_after_event_s
            .is_none_or(|post| post.is_finite() && post > 0. && post < 1800.)
            && observation_after_lower_s
                .is_none_or(|post| post.is_finite() && (0. ..1800.).contains(&post))
            && self.interval.duration_s == 1800.
            && total > 0.
            && total < 1000. * 0.12 * self.owner.parameters.litter_depth_m
            && litter.ice.as_kg_m2() == 0.
            && litter.enthalpy.as_j_m2() > LF * total
            && matches!(
                litter.capacity_state,
                super::super::NativeGroundCapacityState::Free
            )
            && self.initial_heat < 0.
            && self.initial_ice / self.fraction > 1.
            && self.interval.forcing.rain_kg_m2_s == 0.
            && self.interval.forcing.ground_snow_kg_m2 == 0.
            && self.prepared.is_some()
            && self.solar_prepared.is_some())
        {
            return Err(Error::Unsupported("resolved litter component admission"));
        }
        initial.validate(&self.owner.parameters)?;
        let mut context = LitterController {
            frame: LitterFrame::WarmTime,
            chart_entered: false,
            enter_on_suspicion: true,
            event: None,
            event_h: None,
            lower_event: None,
            lower_event_h: None,
            stop_s: self.interval.duration_s,
            observation_after_event_s,
            observation_after_lower_s,
            #[cfg(test)]
            lower_chart_entry: None,
        };
        let mut counts = Counts::default();
        let outcome = self.integrate_outcome_controlled(
            Segment::Cold {
                optics: Optics::GenericCold,
                initial_age: self.initial_age,
            },
            &Ledger::default(),
            &mut counts,
            Some(&mut context),
        )?;
        let IntegrateOutcome::Complete(end) = outcome else {
            return Err(Error::Unsupported("resolved litter competing boundary"));
        };
        Ok((end, context, counts))
    }

    #[cfg(test)]
    fn resolved_litter_phase_component(
        &self,
        post_event_s: f64,
    ) -> Result<LitterPhaseComponentResult<'_>, Error> {
        let (end, context, _) = self.run_litter_clock(Some(post_event_s))?;
        self.litter_phase_result(end, context)
    }

    #[cfg(test)]
    fn resolved_litter_two_event_component(
        &self,
        post_lower_s: f64,
    ) -> Result<LitterPhaseComponentResult<'_>, Error> {
        let (end, context, _) = self.run_litter_two_event_clock(post_lower_s)?;
        self.litter_phase_result(end, context)
    }

    #[allow(clippy::float_cmp)] // Canonical owned endpoints and custody identities require exact equality.
    #[allow(clippy::large_types_passed_by_value)] // Immutable value snapshots keep rejected probes isolated.
    #[allow(clippy::too_many_lines)] // Dual-event private assembly preserves all custody joins together.
    fn litter_phase_result(
        &self,
        end: Ledger,
        context: LitterController,
    ) -> Result<LitterPhaseComponentResult<'_>, Error> {
        let initial = &self.owner.state;
        let event = context
            .event
            .ok_or(Error::Unsupported("resolved litter event not reached"))?;
        let event_h = context
            .event_h
            .ok_or(Error::Conservation("resolved litter event custody"))?;
        let event_state = self.ground_with_litter_phase(
            &event,
            Some((litter_phase_mass(initial, event), event_h)),
            Some(LitterPhaseTag::IncomingWarmEndpoint),
        )?;
        let (lower_event_state, observation_state) = match (context.lower_event, context.frame) {
            (None, LitterFrame::PlateauTime { enthalpy_offset }) => {
                let state = if end.seconds == event.seconds {
                    event_state.clone()
                } else {
                    self.ground_with_litter_phase(
                        &end,
                        Some((
                            litter_phase_mass(initial, end),
                            litter_phase_physical_enthalpy(initial, end) + enthalpy_offset,
                        )),
                        Some(LitterPhaseTag::PlateauInterior),
                    )?
                };
                (None, state)
            }
            (Some(lower), LitterFrame::ColdTime { enthalpy_offset }) => {
                if context.lower_event_h != Some(0.) || end.seconds < lower.seconds {
                    return Err(Error::Conservation("resolved litter lower custody"));
                }
                let lower_state = self.ground_with_litter_phase(
                    &lower,
                    Some((litter_phase_mass(initial, lower), 0.)),
                    Some(LitterPhaseTag::IncomingLowerEndpoint),
                )?;
                let state = if end.seconds == lower.seconds {
                    lower_state.clone()
                } else {
                    self.ground_with_litter_phase(
                        &end,
                        Some((
                            litter_phase_mass(initial, end),
                            litter_phase_physical_enthalpy(initial, end) + enthalpy_offset,
                        )),
                        Some(LitterPhaseTag::ColdInterior),
                    )?
                };
                (Some(lower_state), state)
            }
            _ => return Err(Error::Conservation("resolved litter event custody")),
        };
        let pre_owner = phase56_owner_coordinates(initial, self.initial_ice, self.initial_heat);
        let event_owner = phase56_owner_coordinates(
            &event_state,
            event.ice(self.initial_ice),
            self.initial_heat + event.heat(),
        );
        let observation_owner = phase56_owner_coordinates(
            &observation_state,
            end.ice(self.initial_ice),
            self.initial_heat + end.heat(),
        );
        let prefix = phase56_interval(pre_owner, event_owner, event);
        let (lower_event, post_event, cold) = if let (Some(lower), Some(lower_state)) =
            (context.lower_event, lower_event_state.as_ref())
        {
            let lower_owner = phase56_owner_coordinates(
                lower_state,
                lower.ice(self.initial_ice),
                self.initial_heat + lower.heat(),
            );
            let plateau = phase56_interval(event_owner, lower_owner, lower.add(event, -1.));
            let cold = phase56_interval(lower_owner, observation_owner, end.add(lower, -1.));
            (
                Some(LitterPhaseSnapshot {
                    elapsed_s: lower.seconds,
                    coordinates: phase56_coordinates(lower_owner, lower),
                    mean_age_days: self.initial_age + lower.age_days,
                    gross_frost_kg_m2: lower.frost,
                }),
                plateau,
                Some(cold),
            )
        } else {
            (
                None,
                phase56_interval(event_owner, observation_owner, end.add(event, -1.)),
                None,
            )
        };
        let whole = phase56_interval(pre_owner, observation_owner, end);
        prefix.validate_closure()?;
        post_event.validate_closure()?;
        if let Some(cold) = &cold {
            cold.validate_closure()?;
        }
        whole.validate_closure()?;
        Ok(LitterPhaseComponentResult {
            custody: LitterPhaseCustody {
                owner: self.owner,
                interval: self.interval,
                prepared: self.prepared,
                solar_prepared: self.solar_prepared,
                fraction: self.fraction,
                snow_mass: self.initial_ice,
                snow_enthalpy: self.initial_heat,
                age_days: self.initial_age,
                density_kg_m3: self.density_kg_m3,
            },
            accepted_prefix: event,
            accepted_lower: context.lower_event,
            accepted_end: end,
            event_state,
            observation_state,
            lower_event_state,
            frame: context.frame,
            event: LitterPhaseSnapshot {
                elapsed_s: event.seconds,
                coordinates: phase56_coordinates(event_owner, event),
                mean_age_days: self.initial_age + event.age_days,
                gross_frost_kg_m2: event.frost,
            },
            lower_event,
            observation: LitterPhaseSnapshot {
                elapsed_s: end.seconds,
                coordinates: phase56_coordinates(observation_owner, end),
                mean_age_days: self.initial_age + end.age_days,
                gross_frost_kg_m2: end.frost,
            },
            prefix,
            post_event,
            cold,
            whole,
        })
    }
}

impl LitterPhaseComponentResult<'_> {
    #[allow(clippy::too_many_lines)] // Complete owner-history construction remains atomic.
    fn into_outcome(self, counts: Counts) -> Result<LitterPhaseOutcome, Error> {
        LitterPhaseOutcome {
            state: self.observation_state.clone(),
            event: Some((self.event.elapsed_s, self.event.coordinates)),
            lower_event: self
                .lower_event
                .as_ref()
                .map(|value| (value.elapsed_s, value.coordinates)),
            history: {
                let custody = &self.custody;
                let mut snapshots = vec![
                    (
                        0.,
                        owner_snapshot(
                            &custody.owner.state,
                            &custody.owner.parameters,
                            custody.snow_mass,
                            custody.snow_enthalpy,
                            custody.age_days,
                            custody.owner.state.litter.enthalpy.as_j_m2(),
                            custody.owner.state.litter.enthalpy.as_j_m2(),
                        )?,
                    ),
                    (
                        self.event.elapsed_s,
                        owner_snapshot(
                            &self.event_state,
                            &custody.owner.parameters,
                            self.event.coordinates[0],
                            self.event.coordinates[1],
                            self.event.mean_age_days,
                            LF * self.event.coordinates[2],
                            litter_phase_physical_enthalpy(
                                &custody.owner.state,
                                self.accepted_prefix,
                            ),
                        )?,
                    ),
                ];
                if let (Some(lower), Some(state), Some(lower_ledger)) = (
                    &self.lower_event,
                    &self.lower_event_state,
                    self.accepted_lower,
                ) {
                    snapshots.push((
                        lower.elapsed_s,
                        owner_snapshot(
                            state,
                            &custody.owner.parameters,
                            lower.coordinates[0],
                            lower.coordinates[1],
                            lower.mean_age_days,
                            0.,
                            litter_phase_physical_enthalpy(&custody.owner.state, lower_ledger),
                        )?,
                    ));
                }
                let end_snapshot = owner_snapshot(
                    &self.observation_state,
                    &custody.owner.parameters,
                    self.observation.coordinates[0],
                    self.observation.coordinates[1],
                    self.observation.mean_age_days,
                    self.observation_state.litter.enthalpy.as_j_m2(),
                    litter_phase_physical_enthalpy(&custody.owner.state, self.accepted_end),
                )?;
                snapshots.push((self.observation.elapsed_s, end_snapshot.clone()));
                let intervals = phase_history_intervals(
                    &self.prefix,
                    LitterPhaseRegime::Warm,
                    0.,
                    self.event.elapsed_s,
                    &self.post_event,
                    LitterPhaseRegime::Plateau,
                    self.event.elapsed_s,
                    self.lower_event
                        .as_ref()
                        .map_or(self.observation.elapsed_s, |value| value.elapsed_s),
                    self.cold.as_ref(),
                    self.lower_event.as_ref().map(|value| value.elapsed_s),
                    self.observation.elapsed_s,
                    &snapshots,
                );
                let whole = history_whole(snapshots[0].1.clone(), end_snapshot, &intervals)?;
                LitterPhaseHistory {
                    initial_regime: LitterPhaseRegime::Warm,
                    final_regime: if self.lower_event.is_some() {
                        LitterPhaseRegime::Cold
                    } else {
                        LitterPhaseRegime::Plateau
                    },
                    intervals,
                    accepted_pairs: counts.accepted,
                    rejected_pairs: counts.rejected,
                    whole,
                    snapshots,
                }
            },
        }
        .validated()
    }

    #[allow(clippy::float_cmp)] // Canonical owned endpoints and custody identities require exact equality.
    #[allow(clippy::too_many_lines)] // Private publication custody must check every retained interval together.
    fn validate_publication(&self) -> Result<(), Error> {
        let custody = &self.custody;
        custody.owner.state.validate(&custody.owner.parameters)?;
        if !(custody.interval.duration_s == 1800.
            && custody
                .prepared
                .is_some_and(|p| p.cover_fraction() == custody.fraction)
            && custody
                .solar_prepared
                .is_some_and(|p| p.cover_fraction() == custody.fraction)
            && custody.snow_mass > custody.fraction
            && custody.snow_enthalpy < 0.
            && custody.density_kg_m3 == 100.
            && self.event.elapsed_s == self.accepted_prefix.seconds
            && self.observation.elapsed_s == self.accepted_end.seconds
            && self.observation.elapsed_s >= self.event.elapsed_s
            && self.observation.elapsed_s <= custody.interval.duration_s
            && self.event.mean_age_days == custody.age_days + self.accepted_prefix.age_days
            && self.observation.mean_age_days == custody.age_days + self.accepted_end.age_days
            && self.event.gross_frost_kg_m2 == self.accepted_prefix.frost
            && self.observation.gross_frost_kg_m2 == self.accepted_end.frost
            && matches!(
                self.frame,
                LitterFrame::PlateauTime { .. } | LitterFrame::ColdTime { .. }
            )
            && match (&self.lower_event, &self.lower_event_state, &self.cold) {
                (None, None, None) => matches!(self.frame, LitterFrame::PlateauTime { .. }),
                (Some(lower), Some(_), Some(_)) => {
                    lower.elapsed_s > self.event.elapsed_s
                        && lower.elapsed_s <= self.observation.elapsed_s
                }
                _ => false,
            })
        {
            return Err(Error::Conservation("resolved litter private custody"));
        }
        let event_owner = phase56_owner_coordinates(
            &self.event_state,
            self.accepted_prefix.ice(custody.snow_mass),
            custody.snow_enthalpy + self.accepted_prefix.heat(),
        );
        let end_owner = phase56_owner_coordinates(
            &self.observation_state,
            self.accepted_end.ice(custody.snow_mass),
            custody.snow_enthalpy + self.accepted_end.heat(),
        );
        if self.event.coordinates != phase56_coordinates(event_owner, self.accepted_prefix)
            || self.observation.coordinates != phase56_coordinates(end_owner, self.accepted_end)
            || self.prefix.start_owner
                != phase56_owner_coordinates(
                    &custody.owner.state,
                    custody.snow_mass,
                    custody.snow_enthalpy,
                )
        {
            return Err(Error::Conservation("resolved litter private custody"));
        }
        match (
            &self.lower_event,
            &self.lower_event_state,
            self.accepted_lower,
            &self.cold,
        ) {
            (None, None, None, None) => {}
            (Some(snapshot), Some(state), Some(lower), Some(cold)) => {
                if !matches!(self.frame, LitterFrame::ColdTime { .. })
                    || state.litter.enthalpy.as_j_m2() != 0.
                    || state.litter.liquid.as_kg_m2() != 0.
                    || state.litter.ice.as_kg_m2() != state.litter.total_water.as_kg_m2()
                    || state.litter.temperature.as_kelvin() != TF
                {
                    return Err(Error::Conservation("resolved litter private custody"));
                }
                let lower_owner = phase56_owner_coordinates(
                    state,
                    lower.ice(custody.snow_mass),
                    custody.snow_enthalpy + lower.heat(),
                );
                if snapshot.elapsed_s != lower.seconds
                    || snapshot.mean_age_days != custody.age_days + lower.age_days
                    || snapshot.gross_frost_kg_m2 != lower.frost
                    || snapshot.coordinates != phase56_coordinates(lower_owner, lower)
                    || self.post_event.start_owner != event_owner
                    || self.post_event.end_owner != lower_owner
                    || cold.start_owner != lower_owner
                    || cold.end_owner != end_owner
                    || self.prefix.end_owner != event_owner
                    || self.whole.start_owner != self.prefix.start_owner
                    || self.whole.end_owner != end_owner
                    || (self.whole.snow_shortwave_j_m2
                        - self.prefix.snow_shortwave_j_m2
                        - self.post_event.snow_shortwave_j_m2
                        - cold.snow_shortwave_j_m2)
                        .abs()
                        > 1e-6
                    || (self.whole.litter_shortwave_j_m2
                        - self.prefix.litter_shortwave_j_m2
                        - self.post_event.litter_shortwave_j_m2
                        - cold.litter_shortwave_j_m2)
                        .abs()
                        > 1e-6
                    || self
                        .whole
                        .ledger
                        .iter()
                        .zip(
                            self.prefix
                                .ledger
                                .iter()
                                .zip(self.post_event.ledger.iter().zip(cold.ledger.iter())),
                        )
                        .enumerate()
                        .any(|(i, (whole, (a, (b, c))))| {
                            (*whole - *a - *b - *c).abs()
                                > if matches!(i, 14..=19 | 41 | 42) {
                                    1e-9
                                } else {
                                    1e-6
                                }
                        })
                {
                    return Err(Error::Conservation("resolved litter private custody"));
                }
            }
            _ => return Err(Error::Conservation("resolved litter private custody")),
        }
        self.prefix.validate_closure()?;
        self.post_event.validate_closure()?;
        if let Some(cold) = &self.cold {
            cold.validate_closure()?;
        }
        self.whole.validate_closure()?;
        Ok(())
    }
}

impl LitterPhaseInterval {
    fn validate_closure(&self) -> Result<(), Error> {
        let a = &self.start_owner;
        let b = &self.end_owner;
        let q = &self.ledger;
        if a.iter().chain(b).chain(q).any(|v| !v.is_finite()) {
            return Err(Error::Conservation("resolved litter interval closure"));
        }
        let phases = |owner: &[f64; 14]| -> Result<(f64, f64), Error> {
            let mass = owner[2];
            let h = owner[3];
            if !(mass > 0. && h.is_finite()) {
                return Err(Error::Unsupported("resolved litter interval material"));
            }
            let liquid = if h >= LF * mass {
                mass
            } else if h > 0. {
                h / LF
            } else {
                0.
            };
            Ok((liquid, mass - liquid))
        };
        let (wa, ia) = phases(a)?;
        let (wb, ib) = phases(b)?;
        let mass = [
            b[0] - a[0] - q[14] + q[15],
            b[2] - a[2] - q[16] + q[17] - q[18] + q[19],
            wb - wa - q[16] + q[17] - q[41] + q[42],
            ib - ia - q[18] + q[19] + q[41] - q[42],
        ];
        if mass.iter().any(|v| !v.is_finite() || v.abs() > 1e-9) {
            return Err(Error::Conservation("resolved litter interval mass"));
        }
        let snow_h = b[1] - a[1] - self.snow_shortwave_j_m2 - q[26] - q[28] - q[20] + q[21] - q[30];
        let litter_h = b[3] - a[3] - self.litter_shortwave_j_m2 - q[27] - q[29] - q[22] + q[23]
            - q[24]
            + q[25]
            + q[30]
            + q[31];
        let heat_ok = |v: f64| v.is_finite() && v.abs() <= 1e-6;
        if !heat_ok(snow_h) || !heat_ok(litter_h) {
            return Err(Error::Conservation("resolved litter interval energy"));
        }
        let mut whole_delta = b[1] - a[1] + b[3] - a[3];
        for i in 0..10 {
            let delta = b[4 + i] - a[4 + i];
            let out = if i == 9 { 0. } else { q[32 + i] };
            if !heat_ok(delta - q[31 + i] + out) {
                return Err(Error::Conservation("resolved litter interval soil"));
            }
            whole_delta += delta;
        }
        if !heat_ok(
            whole_delta
                - self.snow_shortwave_j_m2
                - self.litter_shortwave_j_m2
                - q[26]
                - q[27]
                - q[28]
                - q[29]
                - q[20]
                + q[21]
                - q[22]
                + q[23]
                - q[24]
                + q[25],
        ) {
            return Err(Error::Conservation("resolved litter interval column"));
        }
        Ok(())
    }
}

impl Clock<'_> {
    #[allow(clippy::float_cmp)] // Exact persisted phase identities are contractual admission predicates.
    fn litter_chart_eligible(&self, segment: Segment) -> bool {
        let l = &self.owner.state.litter;
        matches!(
            segment,
            Segment::Cold {
                optics: Optics::GenericCold,
                ..
            }
        ) && self.initial_heat < 0.
            && self.interval.duration_s.to_bits() == 1800_f64.to_bits()
            && l.total_water.as_kg_m2() > 0.
            && l.total_water.as_kg_m2() < 1000. * 0.12 * self.owner.parameters.litter_depth_m
            && ((l.ice.as_kg_m2() == 0. && l.enthalpy.as_j_m2() >= LF * l.total_water.as_kg_m2())
                || (l.enthalpy.as_j_m2() > 0.
                    && l.enthalpy.as_j_m2() < LF * l.total_water.as_kg_m2())
                || (l.enthalpy.as_j_m2() <= 0.
                    && l.liquid.as_kg_m2() == 0.
                    && l.ice.as_kg_m2() == l.total_water.as_kg_m2()))
            && matches!(
                l.capacity_state,
                super::super::NativeGroundCapacityState::Free
            )
            && self.interval.forcing.rain_kg_m2_s == 0.
            && self.interval.forcing.ground_snow_kg_m2 == 0.
            && self.prepared.is_some()
            && self.solar_prepared.is_some()
    }

    #[allow(clippy::float_cmp)] // Exact persisted phase identities select the canonical frame.
    fn initial_litter_frame(&self) -> Result<LitterFrame, Error> {
        let litter = &self.owner.state.litter;
        let mass = litter.total_water.as_kg_m2();
        let h = litter.enthalpy.as_j_m2();
        if litter.ice.as_kg_m2() == 0. && h > LF * mass {
            return Ok(LitterFrame::WarmTime);
        }
        if h <= 0. && litter.liquid.as_kg_m2() == 0. && litter.ice.as_kg_m2() == mass {
            return Ok(LitterFrame::ColdTime {
                enthalpy_offset: 0.,
            });
        }
        if h >= 0. && h <= LF * mass {
            return Ok(LitterFrame::PlateauTime {
                enthalpy_offset: 0.,
            });
        }
        Err(Error::Unsupported("resolved litter initial regime"))
    }

    /// Exact initial phase boundaries have no event, but their outgoing
    /// direction is still an admission predicate.  Probe the real selected
    /// `GenericCold` stage before the controller can accept any proposal.
    fn require_initial_litter_direction(&self, frame: LitterFrame) -> Result<(), Error> {
        let regime = initial_litter_regime(self)?;
        if !matches!(
            regime,
            LitterPhaseRegime::UpperBoundary | LitterPhaseRegime::LowerBoundary
        ) {
            return Ok(());
        }
        let tag = match regime {
            LitterPhaseRegime::UpperBoundary => LitterPhaseTag::OutgoingPlateauStart,
            LitterPhaseRegime::LowerBoundary => LitterPhaseTag::OutgoingColdStart,
            _ => return Err(Error::Conservation("resolved litter initial boundary")),
        };
        let mut probe = Ledger::default();
        let outcome = self.litter_phase_stage(
            &Ledger::default(),
            Segment::Cold {
                optics: Optics::GenericCold,
                initial_age: self.initial_age,
            },
            frame,
            tag,
            0.,
            &mut probe,
        )?;
        if !matches!(outcome, std::ops::ControlFlow::Continue(_)) {
            return Err(Error::Unsupported("resolved litter initial direction"));
        }
        if !probe.seconds.is_finite() {
            return Err(Error::Numerical("resolved litter initial direction"));
        }
        if probe.seconds <= 0. {
            return Err(Error::Unsupported("resolved litter initial direction"));
        }
        let power = litter_phase_power(probe) / probe.seconds;
        let direction = match regime {
            LitterPhaseRegime::UpperBoundary => {
                power - LF * litter_phase_net_mass(probe) / probe.seconds
            }
            LitterPhaseRegime::LowerBoundary => power,
            _ => return Err(Error::Conservation("resolved litter initial boundary")),
        };
        initial_litter_direction(direction)
    }

    fn litter_entry_boundary(
        &self,
        y: &Ledger,
        segment: Segment,
    ) -> Result<Option<StageBoundary>, Error> {
        if !self.litter_chart_eligible(segment) || !self.litter_warm_suspicion(y)? {
            return Ok(None);
        }
        let snow_h = self.initial_heat + y.heat();
        let snow_mass = y.ice(self.initial_ice);
        if !(snow_h.is_finite() && snow_mass.is_finite()) {
            return Err(Error::Numerical("resolved litter snow stage"));
        }
        if self.stage_crosses_cold(y, segment) || snow_mass / self.fraction <= 1. {
            Ok(Some(StageBoundary::CompetingLitter))
        } else {
            Ok(Some(StageBoundary::LitterWarm))
        }
    }

    fn litter_warm_suspicion(&self, y: &Ledger) -> Result<bool, Error> {
        let l = &self.owner.state.litter;
        let [_, _, drain, incoming, outgoing] = y.water;
        // Identical to the inherited ground reconstruction, including parentheses.
        let total = l.total_water.as_kg_m2() + drain + incoming - outgoing;
        let h = l.enthalpy.as_j_m2() + y.litter.iter().sum::<f64>() + LF * drain
            - y.contact
            - y.faces[0];
        if !(total.is_finite() && h.is_finite()) {
            return Err(Error::Numerical("resolved litter stage state"));
        }
        if !(total > 0. && total < 1000. * 0.12 * self.owner.parameters.litter_depth_m) {
            return Err(Error::Unsupported("resolved litter water"));
        }
        if h <= LF * total {
            return Ok(true);
        }
        let (temperature, _, ice) = litter_inverse(h, total, 0., &self.owner.parameters)?;
        Ok(temperature <= TF || ice != 0.)
    }

    #[allow(clippy::large_types_passed_by_value)] // Immutable value snapshots keep rejected probes isolated.
    fn controller_probe(
        &self,
        left: &Ledger,
        segment: Segment,
        mode: Option<LitterController>,
        x: f64,
        dx: f64,
        result: &mut Ledger,
    ) -> Result<Option<std::ops::ControlFlow<StageBoundary>>, Error> {
        #[cfg(test)]
        if PERSISTENT_LITTER_SUSPICION.with(std::cell::Cell::get)
            && self.litter_chart_eligible(segment)
        {
            return Ok(Some(std::ops::ControlFlow::Break(
                StageBoundary::CompetingLitter,
            )));
        }
        let Some(mode) = mode else {
            let status = self.rk4(left, segment, x, dx, result)?;
            if matches!(status, Some(std::ops::ControlFlow::Continue(())))
                && let Some(boundary) =
                    self.litter_entry_boundary(&left.add(*result, 1.), segment)?
            {
                return Ok(Some(std::ops::ControlFlow::Break(boundary)));
            }
            return Ok(status);
        };
        if !(dx > 0. && x + dx / 2. > x) {
            return Err(Error::Numerical("resolved coordinate support"));
        }
        let status = Self::rk4_tableau(left, x, dx, result, |y, u, rates| {
            self.controller_phase_stage(y, segment, mode, u, rates)
        })?;
        if !matches!(status, Some(std::ops::ControlFlow::Continue(()))) {
            return Ok(status);
        }
        let candidate = left.add(*result, 1.);
        let mut ignored = Ledger::default();
        match self.controller_phase_stage(&candidate, segment, mode, x + dx, &mut ignored)? {
            std::ops::ControlFlow::Break(b) => Ok(Some(std::ops::ControlFlow::Break(b))),
            std::ops::ControlFlow::Continue(_) => Ok(status),
        }
    }

    #[allow(clippy::float_cmp)] // Canonical owned endpoints and custody identities require exact equality.
    #[allow(clippy::large_types_passed_by_value)] // Immutable value snapshots keep rejected probes isolated.
    fn controller_phase_stage(
        &self,
        y: &Ledger,
        segment: Segment,
        mode: LitterController,
        x: f64,
        rates: &mut Ledger,
    ) -> Result<std::ops::ControlFlow<StageBoundary, f64>, Error> {
        let mass = litter_phase_mass(&self.owner.state, *y);
        let hp = litter_phase_physical_enthalpy(&self.owner.state, *y);
        if !(mass.is_finite() && hp.is_finite() && y.seconds.is_finite()) {
            return Err(Error::Numerical("resolved litter stage state"));
        }
        if y.seconds > mode.stop_s || y.seconds > self.interval.duration_s {
            return Ok(std::ops::ControlFlow::Break(StageBoundary::ClockSupport));
        }
        let hs = self.initial_heat + y.heat();
        let snow = y.ice(self.initial_ice);
        if !(hs.is_finite() && snow.is_finite()) {
            return Err(Error::Numerical("resolved litter snow stage"));
        }
        if hs >= 0. || snow / self.fraction <= 1. {
            return Err(Error::Unsupported("resolved litter competing boundary"));
        }
        let tag = match mode.frame {
            LitterFrame::WarmTime => {
                if hp <= LF * mass {
                    return Ok(std::ops::ControlFlow::Break(StageBoundary::LitterWarm));
                }
                LitterPhaseTag::WarmInterior
            }
            LitterFrame::WarmChart { .. } => {
                if !(0. ..=1.).contains(&x) {
                    return Err(Error::Numerical("resolved litter chart support"));
                }
                if x == 1. {
                    LitterPhaseTag::IncomingWarmEndpoint
                } else {
                    LitterPhaseTag::WarmInterior
                }
            }
            LitterFrame::PlateauTime { enthalpy_offset } => {
                if hp + enthalpy_offset <= 0. {
                    return Ok(std::ops::ControlFlow::Break(StageBoundary::LitterLower));
                }
                if (mode
                    .event
                    .is_some_and(|e| x == e.seconds / 1800. && y.seconds == e.seconds))
                    || (mode.event.is_none()
                        && y.seconds == 0.
                        && self.owner.state.litter.enthalpy.as_j_m2()
                            == LF * self.owner.state.litter.total_water.as_kg_m2())
                {
                    LitterPhaseTag::OutgoingPlateauStart
                } else {
                    LitterPhaseTag::PlateauInterior
                }
            }
            LitterFrame::LowerChart { .. } => {
                if !(0. ..=1.).contains(&x) {
                    return Err(Error::Numerical("resolved litter lower chart support"));
                }
                if x == 1. {
                    LitterPhaseTag::IncomingLowerEndpoint
                } else {
                    LitterPhaseTag::PlateauInterior
                }
            }
            LitterFrame::ColdTime { .. } => {
                if (mode
                    .lower_event
                    .is_some_and(|e| x == e.seconds / 1800. && y.seconds == e.seconds))
                    || (mode.lower_event.is_none()
                        && y.seconds == 0.
                        && self.owner.state.litter.enthalpy.as_j_m2() == 0.)
                {
                    LitterPhaseTag::OutgoingColdStart
                } else {
                    LitterPhaseTag::ColdInterior
                }
            }
        };
        self.litter_phase_stage(y, segment, mode.frame, tag, x, rates)
    }
}

fn initial_litter_direction(direction: f64) -> Result<(), Error> {
    if !direction.is_finite() {
        return Err(Error::Numerical("resolved litter initial direction"));
    }
    if direction >= 0. {
        return Err(Error::Unsupported("resolved litter initial direction"));
    }
    Ok(())
}

impl Clock<'_> {
    #[allow(clippy::float_cmp)] // Canonical owned endpoints and custody identities require exact equality.
    fn phase_owner_closure(&self, y: &Ledger, frame: LitterFrame, x: f64) -> Result<(), Error> {
        let total = litter_phase_mass(&self.owner.state, *y);
        let physical_h = litter_phase_physical_enthalpy(&self.owner.state, *y);
        let (h, tag) = match frame {
            LitterFrame::WarmTime => (physical_h, LitterPhaseTag::WarmInterior),
            LitterFrame::WarmChart { g_anchor: _ } if x == 1. => {
                (LF * total, LitterPhaseTag::IncomingWarmEndpoint)
            }
            LitterFrame::WarmChart { g_anchor } => (
                LF * total + g_anchor * (1. - x),
                LitterPhaseTag::WarmInterior,
            ),
            LitterFrame::PlateauTime { enthalpy_offset } => (
                physical_h + enthalpy_offset,
                if x == 0.
                    && self.owner.state.litter.enthalpy.as_j_m2()
                        == LF * self.owner.state.litter.total_water.as_kg_m2()
                {
                    LitterPhaseTag::OutgoingPlateauStart
                } else {
                    LitterPhaseTag::PlateauInterior
                },
            ),
            LitterFrame::LowerChart { h_anchor: _ } if x == 1. => {
                (0., LitterPhaseTag::IncomingLowerEndpoint)
            }
            LitterFrame::LowerChart { h_anchor } => {
                (h_anchor * (1. - x), LitterPhaseTag::PlateauInterior)
            }
            LitterFrame::ColdTime { enthalpy_offset } => (
                physical_h + enthalpy_offset,
                if x == 0. && self.owner.state.litter.enthalpy.as_j_m2() == 0. {
                    LitterPhaseTag::OutgoingColdStart
                } else {
                    LitterPhaseTag::ColdInterior
                },
            ),
        };
        let state = self.ground_with_litter_phase(y, Some((total, h)), Some(tag))?;
        let heat_ok = |value: f64| value.is_finite() && value.abs() <= 1e-6;
        let mass_ok = |value: f64| value.is_finite() && value.abs() <= 1e-9;
        let initial = &self.owner.state;
        let liquid_delta = state.litter.liquid.as_kg_m2() - initial.litter.liquid.as_kg_m2();
        let ice_delta = state.litter.ice.as_kg_m2() - initial.litter.ice.as_kg_m2();
        let snow_mass = y.ice(self.initial_ice) - self.initial_ice;
        let snow_h = self.initial_heat + y.heat();
        let phase_event = matches!(tag, LitterPhaseTag::IncomingWarmEndpoint);
        if !mass_ok(
            state.litter.total_water.as_kg_m2()
                - initial.litter.total_water.as_kg_m2()
                - litter_phase_net_mass(*y),
        ) || !mass_ok(
            liquid_delta - (y.water[3] - y.water[4] + y.water[2] + y.litter_melt - y.litter_freeze),
        ) || !mass_ok(
            ice_delta
                - (y.litter_ice_vapor_in - y.litter_ice_vapor_out - y.litter_melt
                    + y.litter_freeze),
        ) || !heat_ok(
            state.litter.enthalpy.as_j_m2()
                - initial.litter.enthalpy.as_j_m2()
                - (litter_phase_power(*y) + LF * y.water[2]),
        ) || !mass_ok(snow_mass - (y.frost - y.sublimation + y.water[1] - y.water[2]))
            || !heat_ok(
                snow_h - self.initial_heat - y.snow[0] - y.snow[1] - y.snow[2] - y.vapor_in
                    + y.vapor_out
                    - y.contact,
            )
            || (phase_event && (y.litter_melt != 0. || y.litter_freeze != 0.))
        {
            return Err(Error::Conservation("resolved litter owner closure"));
        }
        for (index, (before, after)) in initial.soil.iter().zip(&state.soil).enumerate() {
            let outgoing = if index == 9 { 0. } else { y.faces[index + 1] };
            if !heat_ok(
                after.enthalpy.as_j_m2() - before.enthalpy.as_j_m2() - y.faces[index] + outgoing,
            ) {
                return Err(Error::Conservation("resolved litter owner closure"));
            }
        }
        Ok(())
    }

    fn integrate_outcome(
        &self,
        segment: Segment,
        start: &Ledger,
        counts: &mut Counts,
    ) -> Result<IntegrateOutcome, Error> {
        if !self.litter_chart_eligible(segment) {
            return self.integrate_outcome_controlled(segment, start, counts, None);
        }
        let initial_frame = self.initial_litter_frame()?;
        self.require_initial_litter_direction(initial_frame)?;
        let mut context = LitterController {
            frame: initial_frame,
            chart_entered: !matches!(initial_frame, LitterFrame::WarmTime),
            // Warm entry is still a named suspicion. A valid persisted
            // plateau/cold state is already the physical selection.
            enter_on_suspicion: matches!(initial_frame, LitterFrame::WarmTime),
            event: None,
            event_h: None,
            lower_event: None,
            lower_event_h: None,
            stop_s: self.interval.duration_s,
            observation_after_event_s: None,
            observation_after_lower_s: None,
            #[cfg(test)]
            lower_chart_entry: None,
        };
        let outcome =
            self.integrate_outcome_controlled(segment, start, counts, Some(&mut context))?;
        if context.chart_entered {
            let IntegrateOutcome::Complete(end) = outcome else {
                return Err(Error::Unsupported("resolved litter competing boundary"));
            };
            if context.event.is_none() {
                return Ok(IntegrateOutcome::LitterPhase(
                    end,
                    Box::new(litter_phase_initial_outcome(self, &end, &context, *counts)?),
                ));
            }
            let result = self.litter_phase_result(end, context)?;
            result.validate_publication()?;
            return Ok(IntegrateOutcome::LitterPhase(
                end,
                Box::new(result.into_outcome(*counts)?),
            ));
        }
        Ok(outcome)
    }

    #[allow(clippy::float_cmp)] // Canonical owned endpoints and custody identities require exact equality.
    #[allow(clippy::too_many_lines)] // Keep the atomic stage/controller or complete frozen witness together.
    fn integrate_outcome_controlled(
        &self,
        segment: Segment,
        start: &Ledger,
        counts: &mut Counts,
        mut litter: Option<&mut LitterController>,
    ) -> Result<IntegrateOutcome, Error> {
        let mut start = *start;
        let mut x = if litter.is_some() {
            start.seconds / 1800.
        } else {
            0.
        };
        let mut dx: f64 = if matches!(segment, Segment::Cold { .. }) {
            1. / 64.
        } else {
            1. / 32.
        };
        let mut streak = 0_usize;
        loop {
            let mut mode = litter.as_deref().copied().filter(|m| !m.enter_on_suspicion);
            let end = match mode {
                Some(LitterController {
                    frame: LitterFrame::WarmChart { .. } | LitterFrame::LowerChart { .. },
                    ..
                })
                | None => 1.,
                Some(m) => m.stop_s / 1800.,
            };
            let physical_end = mode.filter(|m| {
                !matches!(
                    m.frame,
                    LitterFrame::WarmChart { .. } | LitterFrame::LowerChart { .. }
                )
            });
            if let Some(m) = physical_end {
                // Physical time is owned by the immutable accepted ledger;
                // its normalized coordinate is not a second integrated state.
                x = start.seconds / 1800.;
                if start.seconds == m.stop_s {
                    return Ok(IntegrateOutcome::Complete(start));
                }
                dx = dx.min((m.stop_s - start.seconds) / 1800.);
            } else {
                if x >= end {
                    if let Some(m) = mode {
                        if m.event.is_none() && m.chart_entered {
                            return Err(Error::Unsupported("resolved litter event not reached"));
                        }
                    }
                    return Ok(IntegrateOutcome::Complete(start));
                }
                dx = dx.min(end - x);
            }
            if !(dx > 0. && x + dx / 2. > x) {
                return Err(Error::Numerical("resolved coordinate support"));
            }

            // Preserve the old coarse/first/last evaluation order, including
            // the independent first-half probe when coarse hit a cap.
            let (coarse, first, last, boundary) = 'pair: {
                macro_rules! probe {
                    ($left:expr, $px:expr, $width:expr) => {{
                        let mut inc = Ledger::default();
                        match self.controller_probe($left, segment, mode, $px, $width, &mut inc)? {
                            Some(std::ops::ControlFlow::Continue(())) => Some(inc),
                            Some(std::ops::ControlFlow::Break(b)) => {
                                break 'pair (None, None, None, Some(b));
                            }
                            None => None,
                        }
                    }};
                }
                let coarse = probe!(&start, x, dx);
                let first = probe!(&start, x, dx / 2.);
                let last = if let Some(first) = first {
                    probe!(&start.add(first, 1.), x + dx / 2., dx / 2.)
                } else {
                    None
                };
                (coarse, first, last, None)
            };

            if let Some(boundary) = boundary {
                if matches!(
                    boundary,
                    StageBoundary::CompetingLitter | StageBoundary::ClockSupport
                ) {
                    counts.rejected += 1;
                    streak += 1;
                    if streak > 64 {
                        return Err(Error::Unsupported("resolved litter competing boundary"));
                    }
                    dx /= 2.;
                    continue;
                }
                if matches!(boundary, StageBoundary::LitterWarm)
                    && mode.is_none()
                    && let Some(context) = litter.as_deref_mut()
                    && context.enter_on_suspicion
                {
                    context.enter_on_suspicion = false;
                    mode = Some(*context);
                }
                if mode.is_none() {
                    return match boundary {
                        StageBoundary::ColdCrossing => Ok(IntegrateOutcome::ColdCrossing(start)),
                        StageBoundary::Suspension => Ok(IntegrateOutcome::Suspension(start)),
                        _ => Err(Error::Unsupported("litter boundary outside component")),
                    };
                }
                // Every discarded phase proposal charges the same streak.
                counts.rejected += 1;
                streak += 1;
                if streak > 64 {
                    return Err(Error::Numerical("resolved refinement"));
                }
                match (boundary, mode.map(|m| m.frame)) {
                    (StageBoundary::LitterWarm, Some(LitterFrame::WarmTime)) => {
                        let accepted = self.ground(&start, false)?;
                        let mass = accepted.litter.total_water.as_kg_m2();
                        let h = accepted.litter.enthalpy.as_j_m2();
                        let g = h - LF * mass;
                        if !(g.is_finite() && g > 0.) {
                            return Err(Error::Unsupported("resolved litter warm anchor"));
                        }
                        let mut r = Ledger::default();
                        let outcome = self.litter_phase_stage(
                            &start,
                            segment,
                            LitterFrame::WarmTime,
                            LitterPhaseTag::WarmInterior,
                            x,
                            &mut r,
                        )?;
                        if !(matches!(outcome, std::ops::ControlFlow::Continue(_))
                            && r.seconds > 0.
                            && r.seconds.is_finite())
                        {
                            return Err(Error::Unsupported("resolved litter anchor support"));
                        }
                        let dg =
                            (litter_phase_power(r) - LF * litter_phase_net_mass(r)) / r.seconds;
                        if !(dg.is_finite() && dg < 0.) {
                            return Err(Error::Unsupported("resolved litter directed event"));
                        }
                        if let Some(m) = litter.as_deref_mut() {
                            m.frame = LitterFrame::WarmChart { g_anchor: g };
                            m.chart_entered = true;
                        }
                        x = 0.;
                        dx = (dx / 2.).min(1.);
                        continue;
                    }
                    (
                        StageBoundary::LitterLower,
                        Some(LitterFrame::PlateauTime { enthalpy_offset }),
                    ) => {
                        let anchor = litter_phase_physical_enthalpy(&self.owner.state, start)
                            + enthalpy_offset;
                        if !(anchor.is_finite() && anchor > 0.) {
                            return Err(Error::Unsupported("resolved litter lower anchor"));
                        }
                        let mut r = Ledger::default();
                        let outcome = self.litter_phase_stage(
                            &start,
                            segment,
                            LitterFrame::PlateauTime { enthalpy_offset },
                            LitterPhaseTag::PlateauInterior,
                            start.seconds / 1800.,
                            &mut r,
                        )?;
                        if !(matches!(outcome, std::ops::ControlFlow::Continue(_))
                            && r.seconds.is_finite()
                            && r.seconds > 0.)
                        {
                            return Err(Error::Unsupported("resolved litter lower support"));
                        }
                        if !((litter_phase_power(r) / r.seconds).is_finite()
                            && litter_phase_power(r) / r.seconds < 0.)
                        {
                            return Err(Error::Unsupported("resolved litter lower directed event"));
                        }
                        if let Some(c) = litter.as_deref_mut() {
                            c.frame = LitterFrame::LowerChart { h_anchor: anchor };
                            #[cfg(test)]
                            {
                                c.lower_chart_entry = Some((start, anchor));
                            }
                        }
                        x = 0.;
                        dx = (dx / 2.).min(1.);
                        continue;
                    }
                    _ => return Err(Error::Unsupported("resolved litter competing boundary")),
                }
            }

            let pair = match (coarse, first, last) {
                (Some(c), Some(a), Some(b)) => Some((c, a.add(b, 1.))),
                _ => None,
            };
            let mut accepted_pair = None;
            if let Some((coarse, fine)) = pair {
                let w = if mode.is_some() {
                    dx.min(coarse.seconds / 1800.).min(fine.seconds / 1800.)
                } else {
                    dx
                };
                let agrees = match mode {
                    Some(m) => litter_phase_agrees(
                        fine,
                        coarse,
                        m.frame,
                        match m.frame {
                            LitterFrame::WarmChart { g_anchor } => g_anchor,
                            LitterFrame::LowerChart { h_anchor } => h_anchor,
                            _ => 0.,
                        },
                        dx,
                        w,
                    ),
                    None => fine.agrees(coarse, dx),
                };
                if agrees && (!fine.crosses() || fine.seconds <= 5e-7) {
                    accepted_pair = Some((coarse, fine, w));
                }
            }
            if let Some((coarse, fine, w)) = accepted_pair {
                if fine.seconds < 1e-9 || !fine.seconds.is_finite() {
                    return Err(Error::Numerical("resolved time support"));
                }
                let candidate = start.add(fine, 1.);
                if let Some(m) = mode {
                    self.phase_owner_closure(&candidate, m.frame, x + dx)?;
                }
                let historical = Self::historical_vapor_guard(segment);
                if historical && fine.crosses() {
                    if counts.reversal_s.is_some() || start.frost > 0. {
                        return Err(Error::Unsupported("multiple cold vapor reversals"));
                    }
                    counts.reversal_s = Some(start.seconds + fine.seconds / 2.);
                }
                if historical && start.frost > 0. && fine.sublimation > 0. {
                    return Err(Error::Unsupported("reverse frost trajectory"));
                }
                let grow = streak == 0
                    && match mode {
                        Some(m) => litter_phase_agrees(
                            fine,
                            coarse,
                            m.frame,
                            match m.frame {
                                LitterFrame::WarmChart { g_anchor } => g_anchor,
                                LitterFrame::LowerChart { h_anchor } => h_anchor,
                                _ => 0.,
                            },
                            dx,
                            w / 32.,
                        ),
                        None => fine.agrees(coarse, dx / 32.),
                    };
                start = candidate;
                x += dx;
                counts.accepted += 1;
                #[cfg(test)]
                record_generic_cold_support(
                    segment,
                    self.interval.start_time_s,
                    true,
                    if mode.is_some() {
                        fine.seconds
                    } else {
                        dx * self.interval.duration_s
                    },
                );
                if grow {
                    dx *= 2.;
                }
                streak = 0;

                if let Some(m) = mode {
                    if matches!(m.frame, LitterFrame::WarmChart { .. }) && x == 1. {
                        let mass = litter_phase_mass(&self.owner.state, start);
                        let h_event = LF * mass;
                        let offset =
                            h_event - litter_phase_physical_enthalpy(&self.owner.state, start);
                        let stop = match m.observation_after_event_s {
                            Some(post) => start.seconds + post,
                            None => self.interval.duration_s,
                        };
                        if !(stop.is_finite()
                            && stop >= start.seconds
                            && stop <= self.interval.duration_s)
                        {
                            return Err(Error::Unsupported("resolved litter observation horizon"));
                        }
                        let next = LitterFrame::PlateauTime {
                            enthalpy_offset: offset,
                        };
                        if stop > start.seconds {
                            let mut r = Ledger::default();
                            let outgoing = self.litter_phase_stage(
                                &start,
                                segment,
                                next,
                                LitterPhaseTag::OutgoingPlateauStart,
                                start.seconds / 1800.,
                                &mut r,
                            )?;
                            if !(matches!(outgoing, std::ops::ControlFlow::Continue(_))
                                && r.seconds.is_finite()
                                && r.seconds > 0.)
                            {
                                return Err(Error::Unsupported("resolved litter outgoing plateau"));
                            }
                            let dg_out =
                                (litter_phase_power(r) - LF * litter_phase_net_mass(r)) / r.seconds;
                            if !(dg_out.is_finite() && dg_out < 0.) {
                                return Err(Error::Unsupported("resolved litter outgoing plateau"));
                            }
                        }
                        if let Some(c) = litter.as_deref_mut() {
                            c.event = Some(start);
                            c.event_h = Some(h_event);
                            c.frame = next;
                            c.stop_s = stop;
                        }
                        x = start.seconds / 1800.;
                        dx = (fine.seconds / 1800.) * if grow { 2. } else { 1. };
                    }
                    if matches!(m.frame, LitterFrame::LowerChart { .. }) && x == 1. {
                        let physical_h = litter_phase_physical_enthalpy(&self.owner.state, start);
                        let next = LitterFrame::ColdTime {
                            enthalpy_offset: -physical_h,
                        };
                        let stop = match m.observation_after_lower_s {
                            Some(post) => start.seconds + post,
                            None => m.stop_s,
                        };
                        if !(stop.is_finite()
                            && stop >= start.seconds
                            && stop <= self.interval.duration_s)
                        {
                            return Err(Error::Unsupported(
                                "resolved litter lower observation horizon",
                            ));
                        }
                        if stop > start.seconds {
                            let mut r = Ledger::default();
                            let outgoing = self.litter_phase_stage(
                                &start,
                                segment,
                                next,
                                LitterPhaseTag::OutgoingColdStart,
                                start.seconds / 1800.,
                                &mut r,
                            )?;
                            if !(matches!(outgoing, std::ops::ControlFlow::Continue(_))
                                && r.seconds.is_finite()
                                && r.seconds > 0.
                                && litter_phase_power(r) / r.seconds < 0.)
                            {
                                return Err(Error::Unsupported("resolved litter outgoing cold"));
                            }
                        }
                        if let Some(c) = litter.as_deref_mut() {
                            c.lower_event = Some(start);
                            c.lower_event_h = Some(0.);
                            c.frame = next;
                            c.stop_s = stop;
                        }
                        x = start.seconds / 1800.;
                        dx = (fine.seconds / 1800.) * if grow { 2. } else { 1. };
                    }
                }
            } else {
                streak += 1;
                counts.rejected += 1;
                #[cfg(test)]
                record_generic_cold_support(
                    segment,
                    self.interval.start_time_s,
                    false,
                    dx * self.interval.duration_s,
                );
                if streak > 64 {
                    return Err(Error::Numerical("resolved refinement"));
                }
                dx /= 2.;
            }
        }
    }
}

pub(super) fn advance(
    owner: &NativeGroundConsumer,
    interval: &NativeGroundRunRequest,
    deposit: &NativeGroundDrySnow,
    fraction: f64,
) -> Result<(NativeGroundState, Report), Error> {
    if let (Some(lower_mass), Some(lower_enthalpy)) =
        (deposit.lower_mass(), deposit.lower_enthalpy())
    {
        return advance_two_volume(
            owner,
            interval,
            deposit,
            fraction,
            lower_mass.as_kg_m2(),
            lower_enthalpy.as_j_m2(),
        );
    }
    let clock = Clock {
        owner,
        interval,
        fraction,
        initial_heat: deposit.upper_enthalpy().as_j_m2(),
        initial_ice: deposit.upper_mass().as_kg_m2(),
        initial_age: deposit.layer().settle_day_count,
        density_kg_m3: deposit.layer().density_kg_m3,
        prepared: None,
        solar_prepared: None,
    };
    let mut counts = Counts::default();
    let warm = clock.integrate(
        Segment::Warming {
            optics: Optics::Arrival,
        },
        &Ledger::default(),
        &mut counts,
    )?;
    if !(warm.seconds > 0.
        && warm.seconds < 1800.
        && (clock.initial_heat + warm.heat()).abs() <= 1e-6)
    {
        return Err(Error::Conservation("resolved melt onset"));
    }
    let y = clock.integrate(
        Segment::Draining {
            span: 1800. - warm.seconds,
            optics: Optics::Arrival,
        },
        &warm,
        &mut counts,
    )?;
    let state = clock.ground(&y, false)?;
    if (y.seconds - 1800.).abs() > 1e-6 || !y.seconds.is_finite() {
        return Err(Error::Conservation("resolved end time"));
    }
    let ice = y.ice(clock.initial_ice);
    if !(4.0..=11.).contains(&(ice / fraction)) {
        return Err(Error::Unsupported("resolved end mass"));
    }
    clock.close(&y, &state, ice, 0.)?;
    Ok((state, report(&y, &counts, warm.seconds, ice)?))
}

#[allow(
    clippy::float_cmp,
    reason = "Only the exact isothermal June deposit can enter."
)]
fn advance_two_volume(
    owner: &NativeGroundConsumer,
    interval: &NativeGroundRunRequest,
    deposit: &NativeGroundDrySnow,
    fraction: f64,
    lower_initial: f64,
    lower_heat: f64,
) -> Result<(NativeGroundState, Report), Error> {
    let initial_ice = deposit.upper_mass().as_kg_m2() + lower_initial;
    let density = deposit.layer().density_kg_m3;
    let upper = fraction * density * 0.25;
    let target = upper + fraction;
    if !(density == 25.
        && deposit.upper_enthalpy().as_j_m2() == 0.
        && lower_heat == 0.
        && initial_ice == 0.125
        && deposit.upper_mass().as_kg_m2() == upper
        && lower_initial > fraction
        && target > fraction
        && target < initial_ice)
    {
        return Err(Error::Unsupported("resolved split support"));
    }
    let clock = Clock {
        owner,
        interval,
        fraction,
        initial_heat: 0.,
        initial_ice,
        initial_age: deposit.layer().settle_day_count,
        density_kg_m3: density,
        prepared: None,
        solar_prepared: None,
    };
    let mut counts = Counts::default();
    let prefix = clock.integrate(
        Segment::Depleting {
            target,
            lower_initial: Some(lower_initial),
        },
        &Ledger::default(),
        &mut counts,
    )?;
    if !(prefix.seconds > 0. && prefix.seconds < 1800.)
        || (prefix.ice(initial_ice) - target).abs() > 1e-9
        || ((prefix.water[2] - prefix.water[1]) - (lower_initial - fraction)).abs() > 1e-9
    {
        return Err(Error::Conservation("resolved split remap"));
    }
    clock.close(&prefix, &clock.ground(&prefix, false)?, target, 0.)?;
    let remap = NativeGroundRemapReport {
        elapsed_s: prefix.seconds,
        upper_mass: mass(upper)?,
        lower_mass: mass(fraction)?,
        drainage: mass(prefix.water[2])?,
        condensation: mass(prefix.water[1])?,
        heat: energy(prefix.heat())?,
    };
    let y = clock.integrate(
        Segment::Draining {
            span: 1800. - prefix.seconds,
            optics: Optics::Arrival,
        },
        &prefix,
        &mut counts,
    )?;
    let state = clock.ground(&y, false)?;
    let ice = y.ice(initial_ice);
    if !((4.0..7.25).contains(&(ice / fraction)) && (y.seconds - 1800.).abs() <= 1e-6) {
        return Err(Error::Unsupported("resolved split end mass"));
    }
    clock.close(&y, &state, ice, 0.)?;
    let mut report = report(&y, &counts, 0., ice)?;
    report.remap = Some(remap);
    Ok((state, report))
}

pub(super) fn collapse(
    owner: &NativeGroundConsumer,
    interval: &NativeGroundRunRequest,
    deposit: &NativeGroundDrySnow,
    fraction: f64,
) -> Result<(NativeGroundState, Report, f64), Error> {
    let initial_ice = deposit.upper_mass().as_kg_m2();
    let initial_heat = deposit.upper_enthalpy().as_j_m2();
    if !(fraction > 0.
        && fraction <= 0.1
        && initial_ice > fraction
        && initial_ice / fraction <= 3.
        && initial_heat == 0.)
    {
        return Err(Error::Unsupported("resolved suspension support"));
    }
    let clock = Clock {
        owner,
        interval,
        fraction,
        initial_heat,
        initial_ice,
        initial_age: deposit.layer().settle_day_count,
        density_kg_m3: deposit.layer().density_kg_m3,
        prepared: None,
        solar_prepared: None,
    };
    let mut counts = Counts::default();
    let y = clock.integrate(
        Segment::Depleting {
            target: fraction,
            lower_initial: None,
        },
        &Ledger::default(),
        &mut counts,
    )?;
    if !(y.seconds > 0. && y.seconds < 1800.) {
        return Err(Error::Unsupported("resolved suspension time"));
    }
    let state = clock.ground(&y, false)?;
    clock.close(&y, &state, fraction, 0.)?;
    Ok((state, report(&y, &counts, 0., fraction)?, y.seconds))
}

fn generic_cold_admission(
    owner: &NativeGroundConsumer,
    interval: &NativeGroundRunRequest,
    deposit: &NativeGroundDrySnow,
    fraction: f64,
    prepared: &ColdThermalPrepared,
    solar_prepared: &ColdSolarPrepared,
) -> Result<(f64, f64), Error> {
    let forcing = &interval.forcing;
    let boundary = &interval.boundary;
    validate_pretrial(&owner.state, &owner.parameters, boundary, forcing)?;
    let initial_ice = deposit.upper_mass().as_kg_m2();
    let initial_heat = deposit.upper_enthalpy().as_j_m2();
    let snow_temperature = TF + initial_heat / (2100. * initial_ice);
    if interval.duration_s.partial_cmp(&1800.) != Some(std::cmp::Ordering::Equal)
        || [
            forcing.sw_direct_vis_w_m2,
            forcing.sw_diffuse_vis_w_m2,
            forcing.sw_direct_nir_w_m2,
            forcing.sw_diffuse_nir_w_m2,
        ]
        .into_iter()
        .zip(solar_prepared.groups())
        .any(|(actual, expected)| actual.partial_cmp(&expected) != Some(std::cmp::Ordering::Equal))
        || forcing.rain_kg_m2_s != 0.
        || forcing.ground_snow_kg_m2 != 0.
        || forcing.terminal_packet
        || !generic_cold_fixed_floor(boundary)
        || deposit.layer().density_kg_m3.partial_cmp(&100.) != Some(std::cmp::Ordering::Equal)
        || deposit.lower_mass().is_some()
        || deposit.lower_enthalpy().is_some()
        || !(fraction > 0. && fraction <= 0.1)
        || fraction.partial_cmp(&prepared.cover_fraction()) != Some(std::cmp::Ordering::Equal)
        || fraction.partial_cmp(&solar_prepared.cover_fraction()) != Some(std::cmp::Ordering::Equal)
        || ((solar_prepared.groups()[0] > 0. || solar_prepared.groups()[2] > 0.)
            && solar_prepared.effective_mu().is_none())
        || forcing.lw_down_w_m2.partial_cmp(&prepared.lw_down_w_m2())
            != Some(std::cmp::Ordering::Equal)
        || !prepared.supports(initial_ice / fraction)
        || !solar_prepared.supports(initial_ice / fraction)
        || !(initial_heat <= 0. && (265.0..=TF).contains(&snow_temperature))
    {
        return Err(Error::Unsupported("generic cold support"));
    }
    Ok((initial_ice, initial_heat))
}

fn generic_cold_complete(
    clock: &Clock<'_>,
    segment: Segment,
    y: &Ledger,
    counts: &Counts,
) -> Result<(Ledger, NativeGroundState, f64, GenericColdOutcome), Error> {
    let mut endpoint_rates = Ledger::default();
    let _ = clock.stage(y, segment, 1., &mut endpoint_rates)?;
    let state = clock.ground(y, !clock.carries_wet_generic_litter())?;
    let heat = clock.initial_heat + y.heat();
    Ok((
        *y,
        state,
        heat,
        GenericColdOutcome::Cold {
            report: generic_cold_report(clock, y, counts)?,
            litter_condensation_kg_m2: y.water[3],
            litter_evaporation_kg_m2: y.water[4],
            litter_condensation_energy_j_m2: y.litter_condensation_energy,
            litter_evaporation_energy_j_m2: y.litter_evaporation_energy,
        },
    ))
}

/// Build the no-upper-event R58 history from the selected initial physical
/// regime.  A real lower boundary is retained as an anchor and splits the
/// plateau and cold ledgers; it is never represented as an elapsed-zero
/// upper event.
#[allow(clippy::too_many_lines)] // Complete lower-anchor custody remains one atomic construction.
fn litter_phase_initial_outcome(
    clock: &Clock<'_>,
    end: &Ledger,
    context: &LitterController,
    counts: Counts,
) -> Result<LitterPhaseOutcome, Error> {
    let Some(lower) = context.lower_event else {
        let state = clock.ground_with_litter_phase(end, None, None)?;
        return litter_phase_zero_event_outcome(clock, end, &state, counts);
    };
    if context.lower_event_h != Some(0.) || !matches!(context.frame, LitterFrame::ColdTime { .. }) {
        return Err(Error::Conservation("resolved litter lower initial custody"));
    }
    let lower_state = clock.ground_with_litter_phase(
        &lower,
        Some((litter_phase_mass(&clock.owner.state, lower), 0.)),
        Some(LitterPhaseTag::IncomingLowerEndpoint),
    )?;
    let state = clock.ground_with_litter_phase(end, None, Some(LitterPhaseTag::ColdInterior))?;
    let start_owner =
        phase56_owner_coordinates(&clock.owner.state, clock.initial_ice, clock.initial_heat);
    let lower_owner = phase56_owner_coordinates(
        &lower_state,
        lower.ice(clock.initial_ice),
        clock.initial_heat + lower.heat(),
    );
    let end_owner = phase56_owner_coordinates(
        &state,
        end.ice(clock.initial_ice),
        clock.initial_heat + end.heat(),
    );
    let plateau = phase56_interval(start_owner, lower_owner, lower);
    let cold = phase56_interval(lower_owner, end_owner, end.add(lower, -1.));
    let whole = phase56_interval(start_owner, end_owner, *end);
    plateau.validate_closure()?;
    cold.validate_closure()?;
    whole.validate_closure()?;
    if whole
        .ledger
        .iter()
        .zip(plateau.ledger.iter().zip(cold.ledger.iter()))
        .enumerate()
        .any(|(index, (w, (a, b)))| {
            (w - a - b).abs()
                > if matches!(index, 14..=19 | 41 | 42) {
                    1e-9
                } else {
                    1e-6
                }
        })
    {
        return Err(Error::Conservation("resolved litter lower initial fold"));
    }
    LitterPhaseOutcome {
        state: state.clone(),
        event: None,
        lower_event: Some((lower.seconds, phase56_coordinates(lower_owner, lower))),
        history: {
            let snapshots = vec![
                (
                    0.,
                    owner_snapshot(
                        &clock.owner.state,
                        &clock.owner.parameters,
                        clock.initial_ice,
                        clock.initial_heat,
                        clock.initial_age,
                        clock.owner.state.litter.enthalpy.as_j_m2(),
                        clock.owner.state.litter.enthalpy.as_j_m2(),
                    )?,
                ),
                (
                    lower.seconds,
                    owner_snapshot(
                        &lower_state,
                        &clock.owner.parameters,
                        lower_owner[0],
                        lower_owner[1],
                        clock.initial_age + lower.age_days,
                        0.,
                        litter_phase_physical_enthalpy(&clock.owner.state, lower),
                    )?,
                ),
                (
                    end.seconds,
                    owner_snapshot(
                        &state,
                        &clock.owner.parameters,
                        end_owner[0],
                        end_owner[1],
                        clock.initial_age + end.age_days,
                        state.litter.enthalpy.as_j_m2(),
                        litter_phase_physical_enthalpy(&clock.owner.state, *end),
                    )?,
                ),
            ];
            let intervals = vec![
                history_interval(
                    &plateau,
                    LitterPhaseRegime::Plateau,
                    0.,
                    lower.seconds,
                    &snapshots[0].1,
                    &snapshots[1].1,
                ),
                history_interval(
                    &cold,
                    LitterPhaseRegime::Cold,
                    lower.seconds,
                    end.seconds,
                    &snapshots[1].1,
                    &snapshots[2].1,
                ),
            ];
            LitterPhaseHistory {
                initial_regime: initial_litter_regime(clock)?,
                final_regime: LitterPhaseRegime::Cold,
                intervals: intervals.clone(),
                accepted_pairs: counts.accepted,
                rejected_pairs: counts.rejected,
                whole: history_whole(snapshots[0].1.clone(), snapshots[2].1.clone(), &intervals)?,
                snapshots,
            }
        },
    }
    .validated()
}

/// R58 initial plateau/cold admission owns a complete one-interval history,
/// but it does not invent an elapsed-zero event.  The accepted controller
/// ledger supplies the raw terms; endpoint stores only supply snapshots.
fn litter_phase_zero_event_outcome(
    clock: &Clock<'_>,
    end: &Ledger,
    state: &NativeGroundState,
    counts: Counts,
) -> Result<LitterPhaseOutcome, Error> {
    let start_owner =
        phase56_owner_coordinates(&clock.owner.state, clock.initial_ice, clock.initial_heat);
    let end_owner = phase56_owner_coordinates(
        state,
        end.ice(clock.initial_ice),
        clock.initial_heat + end.heat(),
    );
    let whole = phase56_interval(start_owner, end_owner, *end);
    whole.validate_closure()?;
    let initial_regime = initial_litter_regime(clock)?;
    let interval_regime = match initial_regime {
        LitterPhaseRegime::UpperBoundary => LitterPhaseRegime::Plateau,
        LitterPhaseRegime::LowerBoundary => LitterPhaseRegime::Cold,
        regime => regime,
    };
    let final_regime = if state.litter.enthalpy.as_j_m2() < 0. {
        LitterPhaseRegime::Cold
    } else if state.litter.enthalpy.as_j_m2() < LF * state.litter.total_water.as_kg_m2() {
        LitterPhaseRegime::Plateau
    } else {
        LitterPhaseRegime::Warm
    };
    LitterPhaseOutcome {
        state: state.clone(),
        event: None,
        lower_event: None,
        history: {
            let snapshots = vec![
                (
                    0.,
                    owner_snapshot(
                        &clock.owner.state,
                        &clock.owner.parameters,
                        clock.initial_ice,
                        clock.initial_heat,
                        clock.initial_age,
                        clock.owner.state.litter.enthalpy.as_j_m2(),
                        clock.owner.state.litter.enthalpy.as_j_m2(),
                    )?,
                ),
                (
                    end.seconds,
                    owner_snapshot(
                        state,
                        &clock.owner.parameters,
                        end_owner[0],
                        end_owner[1],
                        clock.initial_age + end.age_days,
                        state.litter.enthalpy.as_j_m2(),
                        state.litter.enthalpy.as_j_m2(),
                    )?,
                ),
            ];
            let intervals = vec![history_interval(
                &whole,
                interval_regime,
                0.,
                end.seconds,
                &snapshots[0].1,
                &snapshots[1].1,
            )];
            LitterPhaseHistory {
                initial_regime,
                final_regime,
                intervals: intervals.clone(),
                accepted_pairs: counts.accepted,
                rejected_pairs: counts.rejected,
                whole: history_whole(snapshots[0].1.clone(), snapshots[1].1.clone(), &intervals)?,
                snapshots,
            }
        },
    }
    .validated()
}

#[allow(clippy::float_cmp)] // Exact owned upper/lower boundary identities are contractual.
fn initial_litter_regime(clock: &Clock<'_>) -> Result<LitterPhaseRegime, Error> {
    let litter = &clock.owner.state.litter;
    let mass = litter.total_water.as_kg_m2();
    let h = litter.enthalpy.as_j_m2();
    if h == LF * mass && litter.liquid.as_kg_m2() == mass && litter.ice.as_kg_m2() == 0. {
        return Ok(LitterPhaseRegime::UpperBoundary);
    }
    if h == 0. && litter.liquid.as_kg_m2() == 0. && litter.ice.as_kg_m2() == mass {
        return Ok(LitterPhaseRegime::LowerBoundary);
    }
    match clock.initial_litter_frame()? {
        LitterFrame::WarmTime => Ok(LitterPhaseRegime::Warm),
        LitterFrame::PlateauTime { .. } => Ok(LitterPhaseRegime::Plateau),
        LitterFrame::ColdTime { .. } => Ok(LitterPhaseRegime::Cold),
        LitterFrame::WarmChart { .. } | LitterFrame::LowerChart { .. } => {
            Err(Error::Conservation("resolved litter initial frame"))
        }
    }
}

/// Materialize the accepted resolved-snow vector without recovering any
/// operand from endpoint stores.  The common-node transaction needs this
/// exact prefix separately from its finite-slab and bare segments.
fn generic_cold_report(
    clock: &Clock<'_>,
    y: &Ledger,
    counts: &Counts,
) -> Result<super::NativeGroundNightReport, Error> {
    Ok(super::NativeGroundNightReport {
        sublimation: mass(y.sublimation)?,
        frost: mass(y.frost)?,
        vapor_in: energy(y.vapor_in)?,
        vapor_out: energy(y.vapor_out)?,
        age_days: clock.initial_age + y.age_days,
        reversal_s: counts.reversal_s,
        snow_sw: energy(y.snow[0])?,
        snow_lw: energy(y.snow[1])?,
        snow_sensible: energy(y.snow[2])?,
        snow_vapor: energy(y.snow[3])?,
        litter_sw: energy(y.litter[0])?,
        litter_lw: energy(y.litter[1])?,
        litter_sensible: energy(y.litter[2])?,
        litter_to_snow: energy(y.contact)?,
        soil_faces: y.faces.into_iter().map(energy).collect::<Result<_, _>>()?,
        accepted_pairs: counts.accepted,
        rejected_pairs: counts.rejected,
    })
}

fn generic_cold_isothermal(
    clock: &Clock<'_>,
    counts: &mut Counts,
) -> Result<(Ledger, NativeGroundState, f64, GenericColdOutcome), Error> {
    let tail = clock.integrate(
        Segment::Draining {
            span: clock.interval.duration_s,
            optics: Optics::GenericCold,
        },
        &Ledger::default(),
        counts,
    )?;
    let state = clock.ground(&tail, false)?;
    let empty = Ledger::default();
    let phase = generic_phase_report(
        GenericPhaseLedgers {
            prefix: &empty,
            warm: &empty,
            tail: &tail,
        },
        GenericPhaseInitial {
            ice: clock.initial_ice,
            heat: clock.initial_heat,
            onset_ice: clock.initial_ice,
            remainder_s: clock.interval.duration_s,
            age: clock.initial_age,
        },
        counts,
    )?;
    Ok((tail, state, 0., GenericColdOutcome::Phase(phase)))
}

fn close_generic_cold(
    clock: &Clock<'_>,
    y: &Ledger,
    state: NativeGroundState,
    heat: f64,
    outcome: GenericColdOutcome,
) -> Result<(NativeGroundState, f64, f64, GenericColdOutcome), Error> {
    let ice = y.ice(clock.initial_ice);
    if !y.seconds.is_finite()
        || (y.seconds - clock.interval.duration_s).abs() > 1e-6
        || ice.partial_cmp(&0.) != Some(std::cmp::Ordering::Greater)
        || !matches!(
            heat.partial_cmp(&0.),
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        )
    {
        return Err(Error::Conservation("generic cold endpoint"));
    }
    clock.close(y, &state, ice, heat)?;
    Ok((state, ice, heat, outcome))
}

/// Advance one actual-forcing, zero-shortwave occupied cold clock through the
/// canonical RK4 step-doubling solver.  This is intentionally separate from
/// the historical May diagnostics: no date, ordinal, sky-row, or flux-sign
/// witness is consulted here.
#[allow(
    clippy::float_cmp,
    reason = "the sealed 1800-s support, zero-SW domain, density, and forcing-bound response require exact custody"
)]
#[allow(clippy::too_many_lines)] // The cold-to-common-node seam is a single atomic custody and conservation transaction.
pub(super) fn generic_cold_clock(
    owner: &NativeGroundConsumer,
    interval: &NativeGroundRunRequest,
    deposit: &NativeGroundDrySnow,
    fraction: f64,
    prepared: &ColdThermalPrepared,
    solar_prepared: &ColdSolarPrepared,
) -> Result<(NativeGroundState, f64, f64, GenericColdOutcome), Error> {
    #[cfg(feature = "test-instrumentation")]
    crate::test_instrumentation::record_generic_cold_clock();
    let (initial_ice, initial_heat) =
        generic_cold_admission(owner, interval, deposit, fraction, prepared, solar_prepared)?;
    let initial_age = deposit.layer().settle_day_count;
    let clock = Clock {
        owner,
        interval,
        fraction,
        initial_heat,
        initial_ice,
        initial_age,
        density_kg_m3: 100.,
        prepared: Some(prepared),
        solar_prepared: Some(solar_prepared),
    };
    let mut counts = Counts::default();
    let segment = Segment::Cold {
        optics: Optics::GenericCold,
        initial_age,
    };
    let prefix = if initial_heat == 0. {
        GenericColdPrefix::Isothermal
    } else {
        match clock.integrate_outcome(segment, &Ledger::default(), &mut counts)? {
            IntegrateOutcome::Complete(value) => GenericColdPrefix::Complete(value),
            IntegrateOutcome::LitterPhase(value, history) => {
                GenericColdPrefix::LitterPhase(value, history)
            }
            IntegrateOutcome::ColdCrossing(prefix) => GenericColdPrefix::Warming(prefix),
            IntegrateOutcome::Suspension(prefix) => GenericColdPrefix::Suspension(prefix),
        }
    };
    let prefix = match prefix {
        GenericColdPrefix::Suspension(prefix) => {
            match clock.localize_suspension(&prefix, &mut counts)? {
                SuspensionLocalization::Event(event) => GenericColdPrefix::Suspension(event),
                SuspensionLocalization::ColdCrossing(prefix) => GenericColdPrefix::Warming(prefix),
            }
        }
        other => other,
    };
    let (y, state, heat, outcome) = match prefix {
        GenericColdPrefix::Complete(y) => generic_cold_complete(&clock, segment, &y, &counts)?,
        GenericColdPrefix::LitterPhase(y, history) => {
            let heat = initial_heat + y.heat();
            (
                y,
                history.state.clone(),
                heat,
                GenericColdOutcome::LitterPhaseV7(history),
            )
        }
        GenericColdPrefix::Suspension(event) => {
            let contact_ground = clock.ground(&event, false)?;
            let litter = contact_ground.litter.clone();
            let snow_enthalpy = initial_heat + event.heat();
            let contact = match project_contact(
                event.ice(initial_ice),
                litter.total_water.as_kg_m2(),
                litter.liquid.as_kg_m2(),
                litter.enthalpy.as_j_m2(),
                snow_enthalpy,
                &owner.parameters,
            )? {
                CommonNodeProjection::Surviving(state) if state.snow_ice > 0. => state,
                CommonNodeProjection::Exhausted(_) => {
                    return Err(Error::Unsupported("ordinary unresolved bare remainder"));
                }
                CommonNodeProjection::Surviving(_) => {
                    return Err(Error::Conservation("ordinary common-node contact"));
                }
            };
            let CommonNodeProjection::Surviving(_) =
                project_finite(contact, 0., 0., 0., 0., 0., &owner.parameters)?
            else {
                return Err(Error::Conservation(
                    "ordinary common-node zero-time projection",
                ));
            };
            let endpoint_snow = super::NativeGroundConsumer::generic_cold_store(
                deposit,
                event.ice(initial_ice),
                snow_enthalpy,
                initial_age + event.age_days,
            )?;
            let snow_to_litter_melt = event.ice(initial_ice) - contact.snow_ice;
            let litter_freeze = contact.litter_ice - litter.ice.as_kg_m2();
            if !snow_to_litter_melt.is_finite()
                || snow_to_litter_melt < 0.
                || !litter_freeze.is_finite()
                || litter_freeze < 0.
            {
                return Err(Error::Conservation("ordinary common-node contact operands"));
            }
            // `snow_enthalpy` is signed cold content.  The contact heat debit
            // therefore includes both latent melting and the energy needed to
            // bring cold snow to Tf; the liquid credit remains LF*M exactly
            // once.  Carry these gross operands rather than recovering them
            // from the projected litter endpoint.
            let contact_projection = super::NativeGroundCommonNodeContactProjection {
                snow_to_litter_melt_kg_m2: snow_to_litter_melt,
                litter_freeze_kg_m2: litter_freeze,
                litter_to_snow_heat_j_m2: LF * snow_to_litter_melt - snow_enthalpy,
                meltwater_enthalpy_to_litter_j_m2: LF * snow_to_litter_melt,
            };
            let event_ground = common_node_ground_state(
                &contact_ground,
                contact,
                CommonNodeIntegrals::default(),
                &owner.parameters,
            )?;
            // Validate the distinct [0,1] finite-slab custody before its
            // continuation is admitted. Its response preparation remains
            // gated on the independent fit qualification; V1/V2 cannot
            // cross this seam while that gate is closed.
            // Bind the same actual forcing to the distinct 0..1 slab before
            // any common-node stage can run.  A pending/rejected successor
            // basis remains an atomic typed failure; V1/V2 preparation is
            // never a fallback at this seam.
            let unresolved_thermal = ColdThermalPrepared::unresolved_actual_longwave(
                fraction,
                interval.forcing.lw_down_w_m2,
            )
            .map_err(|_| Error::Unsupported("ordinary unresolved common-node response"))?;
            let unresolved_solar = ColdSolarPrepared::unresolved_actual_shortwave(
                fraction,
                solar_prepared.groups(),
                solar_prepared.effective_mu(),
            )
            .map_err(|_| Error::Unsupported("ordinary unresolved common-node response"))?;
            let surface = CommonNodeSurface {
                origin: &contact_ground,
                parameters: &owner.parameters,
                interval,
                fraction,
                thermal: &unresolved_thermal,
                solar: &unresolved_solar,
            };
            let remaining_s = interval.duration_s - event.seconds;
            let continuation = super::super::common_node::advance_rk4_adaptive(
                contact,
                remaining_s,
                225. / 256.,
                &owner.parameters,
                |state, integrals| surface.stage(state, integrals),
            )?;
            let post_ground = common_node_ground_state(
                &contact_ground,
                continuation.state,
                continuation.integrals,
                &owner.parameters,
            )?;
            return Ok((
                post_ground.clone(),
                0.,
                0.,
                GenericColdOutcome::CommonNode {
                    prefix_ground: contact_ground.clone(),
                    contact_ground: event_ground,
                    contact_snow: endpoint_snow,
                    contact,
                    contact_projection,
                    prefix_snow: generic_cold_report(&clock, &event, &counts)?,
                    prefix_litter_condensation_kg_m2: event.water[3],
                    prefix_litter_evaporation_kg_m2: event.water[4],
                    prefix_litter_condensation_energy_j_m2: event.litter_condensation_energy,
                    prefix_litter_evaporation_energy_j_m2: event.litter_evaporation_energy,
                    post_ground,
                    node: continuation.state,
                    integrals: continuation.integrals,
                    prefix_elapsed_s: event.seconds,
                    common_elapsed_s: continuation.elapsed_s,
                    remainder_s: continuation.remainder_s,
                },
            ));
        }
        GenericColdPrefix::Warming(prefix) => {
            let prefix_state = clock.ground(&prefix, !clock.carries_wet_generic_litter())?;
            let prefix_heat = initial_heat + prefix.heat();
            let prefix_ice = prefix.ice(initial_ice);
            if !(prefix_heat < 0. && prefix_ice > 0. && prefix.seconds >= 0.) {
                return Err(Error::Conservation("generic cold phase prefix"));
            }
            let mut prefix_owner = owner.clone();
            prefix_owner.state = prefix_state;
            let continuation = Clock {
                owner: &prefix_owner,
                interval,
                fraction,
                initial_heat: prefix_heat,
                initial_ice: prefix_ice,
                initial_age: initial_age + prefix.age_days,
                density_kg_m3: 100.,
                prepared: Some(prepared),
                solar_prepared: Some(solar_prepared),
            };
            let warm = continuation.integrate(
                Segment::Warming {
                    optics: Optics::GenericCold,
                },
                &Ledger::default(),
                &mut counts,
            )?;
            if !(warm.seconds > 0.
                && warm.seconds + prefix.seconds <= interval.duration_s
                && (prefix_heat + warm.heat()).abs() <= 1e-6)
            {
                return Err(Error::Conservation("generic cold phase onset"));
            }
            let onset_elapsed_s = prefix.seconds + warm.seconds;
            let remainder = interval.duration_s - onset_elapsed_s;
            let tail = if remainder > 0. {
                continuation.integrate(
                    Segment::Draining {
                        span: remainder,
                        optics: Optics::GenericCold,
                    },
                    &warm,
                    &mut counts,
                )?
            } else {
                warm
            };
            let state = continuation.ground(&tail, false)?;
            let y = prefix.add(tail, 1.);
            let phase = generic_phase_report(
                GenericPhaseLedgers {
                    prefix: &prefix,
                    warm: &warm,
                    tail: &tail,
                },
                GenericPhaseInitial {
                    ice: initial_ice,
                    heat: initial_heat,
                    onset_ice: warm.ice(prefix_ice),
                    remainder_s: remainder,
                    age: initial_age,
                },
                &counts,
            )?;
            (y, state, 0., GenericColdOutcome::Phase(phase))
        }
        GenericColdPrefix::Isothermal => generic_cold_isothermal(&clock, &mut counts)?,
    };
    close_generic_cold(&clock, &y, state, heat, outcome)
}

pub(super) fn may_cold_clock(
    owner: &NativeGroundConsumer,
    interval: &NativeGroundRunRequest,
    deposit: &NativeGroundDrySnow,
    fraction: f64,
) -> Result<(NativeGroundState, f64, f64, super::NativeGroundNightReport), Error> {
    let clock = Clock {
        owner,
        interval,
        fraction,
        initial_heat: deposit.upper_enthalpy().as_j_m2(),
        initial_ice: deposit.upper_mass().as_kg_m2(),
        initial_age: deposit.layer().settle_day_count,
        density_kg_m3: deposit.layer().density_kg_m3,
        prepared: None,
        solar_prepared: None,
    };
    let mut counts = Counts::default();
    let optics = if interval.start_time_s >= 43_200. {
        Optics::MayDaylight {
            fraction,
            ordinal: daylight_ordinal(interval)?,
        }
    } else if interval.start_time_s >= 21_600. {
        Optics::MayNoon {
            fraction,
            sky: dark_sky_index(interval.forcing.lw_down_w_m2)?,
        }
    } else {
        Optics::MayNight(fraction)
    };
    let gross = !matches!(optics, Optics::MayNight(_));
    let initial_age = deposit.layer().settle_day_count;
    let segment = Segment::Cold {
        optics,
        initial_age,
    };
    let y = clock.integrate(segment, &Ledger::default(), &mut counts)?;
    // Verify the accepted endpoint as well as the four stages of each trial.
    let mut endpoint_rates = Ledger::default();
    let _ = clock.stage(&y, segment, 1., &mut endpoint_rates)?;
    let state = clock.ground(&y, true)?;
    let ice = y.ice(clock.initial_ice);
    let heat = clock.initial_heat + y.heat();
    if !y.seconds.is_finite() || (y.seconds - 1800.).abs() > 1e-6 || !(heat < 0. && ice > 0.) {
        return Err(Error::Conservation("cold resolved endpoint"));
    }
    clock.close(&y, &state, ice, heat)?;
    Ok((
        state,
        ice,
        heat,
        super::NativeGroundNightReport {
            sublimation: mass(if gross { y.sublimation } else { -y.water[0] })?,
            frost: mass(y.frost)?,
            vapor_in: energy(y.vapor_in)?,
            vapor_out: energy(if gross { y.vapor_out } else { -y.snow[3] })?,
            age_days: initial_age + if gross { y.age_days } else { 1800. / 86_400. },
            reversal_s: counts.reversal_s,
            snow_sw: energy(y.snow[0])?,
            snow_lw: energy(y.snow[1])?,
            snow_sensible: energy(y.snow[2])?,
            snow_vapor: energy(y.snow[3])?,
            litter_sw: energy(y.litter[0])?,
            litter_lw: energy(y.litter[1])?,
            litter_sensible: energy(y.litter[2])?,
            litter_to_snow: energy(y.contact)?,
            soil_faces: y.faces.into_iter().map(energy).collect::<Result<_, _>>()?,
            accepted_pairs: counts.accepted,
            rejected_pairs: counts.rejected,
        },
    ))
}

// The first sunrise clock has no direct or diffuse power. Its partner
// carries the full group energies. Later daylight clocks use hourly means.
#[allow(
    clippy::unreadable_literal,
    reason = "Exact binary64 values of the sealed point rows."
)]
fn daylight_ordinal(interval: &NativeGroundRunRequest) -> Result<u64, Error> {
    let invalid = Error::Unsupported("May daylight forcing");
    let id = interval.interval.interval_id;
    if !(54..=68).contains(&id) || id % 2 != 0 {
        return Err(invalid);
    }
    let k = (id - 54) / 2 + 24;
    let expected: [f64; 5] = match k {
        24 => [200., 0., 0., 0., 0.],
        25 => [
            200.0,
            0.0,
            1.9137311278977205,
            0.06188584649399739,
            2.324925624041075,
        ],
        26 | 27 => [
            201.2,
            7.250038311685556,
            32.971220909912844,
            23.51412552970429,
            29.648274029753253,
        ],
        28 | 29 => [
            203.3,
            66.80792319401785,
            64.6727467650649,
            122.10150678999895,
            38.04557368988206,
        ],
        30 | 31 => [
            209.5,
            136.8132214592054,
            90.9713073947885,
            207.48077611575854,
            56.181245855182475,
        ],
        _ => return Err(invalid),
    };
    let f = &interval.forcing;
    let actual = [
        f.lw_down_w_m2,
        f.sw_direct_vis_w_m2,
        f.sw_diffuse_vis_w_m2,
        f.sw_direct_nir_w_m2,
        f.sw_diffuse_nir_w_m2,
    ];
    let start = u32::try_from(k * 1800).map_err(|_| invalid.clone())?;
    if interval.start_time_s.to_bits() != f64::from(start).to_bits()
        || interval.duration_s.to_bits() != 1800_f64.to_bits()
        || actual.map(f64::to_bits) != expected.map(f64::to_bits)
    {
        return Err(invalid);
    }
    Ok(k)
}

fn dark_sky_index(lw_down_w_m2: f64) -> Result<usize, Error> {
    const DARK_LW: [f64; 6] = [204.9, 210.3, 203.4, 200.6, 199.8, 199.0];
    DARK_LW
        .iter()
        .position(|candidate| candidate.to_bits() == lw_down_w_m2.to_bits())
        .ok_or(Error::Unsupported("resolved dark-sky forcing"))
}

fn report(y: &Ledger, counts: &Counts, warming_s: f64, final_ice: f64) -> Result<Report, Error> {
    let [frost, cond, drain, incoming, outgoing] = y.water;
    Ok(Report {
        warming_s,
        final_ice: mass(final_ice)?,
        frost: mass(frost)?,
        condensation: mass(cond)?,
        melted: mass(drain - cond)?,
        drainage: mass(drain)?,
        snow_sw: energy(y.snow[0])?,
        snow_lw: energy(y.snow[1])?,
        snow_sensible: energy(y.snow[2])?,
        snow_vapor: energy(y.snow[3])?,
        litter_sw: energy(y.litter[0])?,
        litter_lw: energy(y.litter[1])?,
        litter_sensible: energy(y.litter[2])?,
        litter_vapor: energy(y.litter[3])?,
        litter_condensation: mass(incoming)?,
        litter_evaporation: mass(outgoing)?,
        litter_to_snow: energy(y.contact)?,
        soil_faces: y.faces.into_iter().map(energy).collect::<Result<_, _>>()?,
        accepted_pairs: counts.accepted,
        rejected_pairs: counts.rejected,
        remap: None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::{
        NativeGroundDirectSourceIdentity, NativeGroundHourlyRainReceipt, NativeGroundRadiationInput,
    };
    use super::{
        Clock, Counts, Error, GenericColdClockSupportStats, GenericColdStageCapOverride,
        GenericPhaseInitial, GenericPhaseLedgers, LF, Ledger, Optics, Segment, StageBoundary, TF,
        capped_stage_support, generic_cold_fixed_floor, generic_phase_report, radiation,
        radiation_prepared,
    };
    use crate::snow_cover::{
        SnowCoverClockIdentity, SnowCoverSiteIdentity, SnowCoverSourceRegime, SnowCoverState,
        SnowFraction, SnowMassKgM2, SnowReceiptIdentity,
    };
    use crate::supplied_native_contract::{
        Binding, ColdSnowClock, ColdSnowDayV1, ColdSnowRawSupportV1, DirectGenericColdRunInput,
        Provenance, SuppliedNativeDayEnvelope, SuppliedNativeEnvelopeDayIdentity,
        SuppliedNativeEnvelopeRainReceipt, SuppliedNativeEnvelopeRequest, admit_dry_snow_receipt,
    };
    use crate::{
        ColdRawBasis, NativeGroundBoundary, NativeGroundCapacityState, NativeGroundConsumer,
        NativeGroundDrySnow, NativeGroundForcing, NativeGroundGenericColdClockIdentity,
        NativeGroundGenericColdEndpoint, NativeGroundGenericColdEndpointSeal, NativeGroundIdentity,
        NativeGroundInterval, NativeGroundLitter, NativeGroundParameters, NativeGroundRunRequest,
        NativeGroundSeed, NativeGroundSoilLayer, produce_rme_modeled_native_initial_column,
        project_native_ground_seed,
    };
    use openwepp_meteorology::precipitation_caloric::{
        ActualVaporPressurePascals, HumidityConvention, PrecipitationCaloricInput,
        PrecipitationCaloricResult, PrescribedPrecipitationPhase, VaporPressureProvenance, produce,
    };
    use openwepp_unit_boundary::{AreaEnergy, AreaMass, TemperatureKelvin};
    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};

    const ORIGINAL_CLI_DIRECTORY: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/native-b-original-cli-r1"
    );

    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct PhaseChartIncrement {
        seconds: f64,
        mass: f64,
        energy: f64,
        liquid_vapor: f64,
        ice_vapor: f64,
        drainage: f64,
        melt: f64,
        freeze: f64,
    }

    impl PhaseChartIncrement {
        fn add_scaled(mut self, other: Self, factor: f64) -> Self {
            self.seconds += factor * other.seconds;
            self.mass += factor * other.mass;
            self.energy += factor * other.energy;
            self.liquid_vapor += factor * other.liquid_vapor;
            self.ice_vapor += factor * other.ice_vapor;
            self.drainage += factor * other.drainage;
            self.melt += factor * other.melt;
            self.freeze += factor * other.freeze;
            self
        }
    }

    impl super::Rk4Increment for PhaseChartIncrement {
        fn zero() -> Self {
            Self::default()
        }

        fn add_scaled(self, other: Self, factor: f64) -> Self {
            self.add_scaled(other, factor)
        }

        fn seconds(self) -> f64 {
            self.seconds
        }
    }

    #[derive(Clone, Copy)]
    enum PhaseChart {
        Warm,
        Plateau,
        Cold,
    }

    #[derive(Clone, Copy)]
    struct PhaseChartProvider<'a> {
        parameters: &'a NativeGroundParameters,
        chart: PhaseChart,
        mass0: f64,
        enthalpy0: f64,
        g0: f64,
        power: f64,
        power_slope: f64,
        cap_s: f64,
        energy_poison: f64,
        boundary: bool,
    }

    impl PhaseChartProvider<'_> {
        fn stage(
            self,
            accumulated: &PhaseChartIncrement,
            coordinate: f64,
            rate: &mut PhaseChartIncrement,
        ) -> Result<std::ops::ControlFlow<StageBoundary, f64>, Error> {
            if self.boundary {
                return Ok(std::ops::ControlFlow::Break(StageBoundary::ColdCrossing));
            }
            let mass = self.mass0 + accumulated.mass;
            let g = self.g0 * (1. - coordinate);
            let h = match self.chart {
                PhaseChart::Warm => LF * mass + g,
                PhaseChart::Plateau | PhaseChart::Cold => g,
            };
            let (temperature, liquid, ice) = super::litter_inverse(h, mass, 0., self.parameters)?;
            if !temperature.is_finite() || !liquid.is_finite() || !ice.is_finite() {
                return Err(Error::Numerical("phase-chart canonical inverse"));
            }
            let q_l = 0.;
            let q_i = 0.;
            let drainage = 0.;
            let a = q_l + q_i + drainage;
            let b = q_l + drainage;
            let power = self.power * (1. + self.power_slope * coordinate);
            let dot_g = match self.chart {
                PhaseChart::Warm => power - LF * a,
                PhaseChart::Plateau | PhaseChart::Cold => power,
            };
            let dt_dx = -self.g0 / dot_g;
            if !self.g0.is_finite()
                || self.g0 == 0.
                || !dot_g.is_finite()
                || dot_g == 0.
                || !dt_dx.is_finite()
                || dt_dx <= 0.
            {
                return Err(Error::Numerical("phase-chart directed root"));
            }
            let physical_h = self.enthalpy0 + accumulated.energy;
            if (physical_h - h).abs() > 1e-9 {
                return Err(Error::Conservation("phase-chart physical energy custody"));
            }
            let r = match self.chart {
                PhaseChart::Cold => -b,
                PhaseChart::Plateau => power / LF - b,
                PhaseChart::Warm => q_i,
            };
            *rate = PhaseChartIncrement {
                seconds: dt_dx,
                mass: a * dt_dx,
                energy: (power + self.energy_poison) * dt_dx,
                liquid_vapor: q_l * dt_dx,
                ice_vapor: q_i * dt_dx,
                drainage: drainage * dt_dx,
                melt: r.max(0.) * dt_dx,
                freeze: (-r).max(0.) * dt_dx,
            };
            Ok(std::ops::ControlFlow::Continue(self.cap_s))
        }

        fn state(self, increment: PhaseChartIncrement, coordinate: f64) -> (f64, f64, f64, f64) {
            let mass = self.mass0 + increment.mass;
            let g = self.g0 * (1. - coordinate);
            let h = match self.chart {
                PhaseChart::Warm => LF * mass + g,
                PhaseChart::Plateau | PhaseChart::Cold => g,
            };
            let (temperature, liquid, ice) =
                super::litter_inverse(h, mass, 0., self.parameters).expect("chart state");
            (h, temperature, liquid, ice)
        }
    }

    fn chart_step(
        provider: PhaseChartProvider<'_>,
        start: &PhaseChartIncrement,
        x: f64,
        dx: f64,
        result: &mut PhaseChartIncrement,
    ) -> Result<Option<std::ops::ControlFlow<StageBoundary>>, Error> {
        super::Clock::rk4_tableau(start, x, dx, result, |accumulated, coordinate, rate| {
            provider.stage(accumulated, coordinate, rate)
        })
    }

    fn assert_close(left: f64, right: f64) {
        assert!((left - right).abs() <= 1e-9, "{left} != {right}");
    }

    fn assert_exact(left: f64, right: f64) {
        assert_eq!(left.to_bits(), right.to_bits());
    }

    fn assert_phase_closure(
        provider: PhaseChartProvider<'_>,
        increment: PhaseChartIncrement,
        coordinate: f64,
    ) {
        let (h0, _, w0, i0) = provider.state(PhaseChartIncrement::default(), 0.);
        let (h, _, w, i) = provider.state(increment, coordinate);
        assert_close(h - h0, increment.energy);
        assert_close(
            w - w0 - increment.liquid_vapor - increment.drainage - increment.melt
                + increment.freeze,
            0.,
        );
        assert_close(
            i - i0 - increment.ice_vapor + increment.melt - increment.freeze,
            0.,
        );
    }

    #[test]
    fn resolved_litter_phase_chart_cooling_shares_rk4_and_canonical_inverse() {
        let (owner, _, _) = original_clock_ten_seed();
        let mass = 1e-6;
        let epsilon = 0.1;
        let power = -1.;
        let warm = PhaseChartProvider {
            parameters: &owner.parameters,
            chart: PhaseChart::Warm,
            mass0: mass,
            enthalpy0: LF * mass + epsilon,
            g0: epsilon,
            power,
            power_slope: 0.,
            cap_s: 225. / 256.,
            energy_poison: 0.,
            boundary: false,
        };
        let (_, initial_t, initial_w, initial_i) = warm.state(PhaseChartIncrement::default(), 0.);
        assert!(initial_t > TF);
        assert_exact(initial_w, mass);
        assert_exact(initial_i, 0.);
        let mut full = PhaseChartIncrement::default();
        assert!(matches!(
            chart_step(warm, &PhaseChartIncrement::default(), 0., 1., &mut full)
                .expect("warm chart"),
            Some(std::ops::ControlFlow::Continue(()))
        ));
        assert_close(full.seconds, epsilon / -power);
        let (_, warm_t, warm_w, warm_i) = warm.state(full, 1.);
        assert_exact(warm_t, TF);
        assert_exact(warm_w, mass);
        assert_exact(warm_i, 0.);
        assert_phase_closure(warm, full, 1.);

        let plateau = PhaseChartProvider {
            chart: PhaseChart::Plateau,
            enthalpy0: LF * mass,
            g0: LF * mass,
            ..warm
        };
        let mut plateau_full = PhaseChartIncrement::default();
        assert!(matches!(
            chart_step(
                plateau,
                &PhaseChartIncrement::default(),
                0.,
                1.,
                &mut plateau_full
            )
            .expect("plateau chart"),
            Some(std::ops::ControlFlow::Continue(()))
        ));
        assert_close(plateau_full.seconds, LF * mass / -power);
        assert_close(
            full.seconds + plateau_full.seconds,
            (epsilon + LF * mass) / -power,
        );
        let (_, plateau_t, plateau_w, plateau_i) = plateau.state(plateau_full, 1.);
        assert_exact(plateau_t, TF);
        assert_exact(plateau_w, 0.);
        assert_exact(plateau_i, mass);
        assert_close(plateau_full.freeze, mass);
        assert_phase_closure(plateau, plateau_full, 1.);

        let mut first = PhaseChartIncrement::default();
        let mut last = PhaseChartIncrement::default();
        let _ = chart_step(warm, &PhaseChartIncrement::default(), 0., 0.5, &mut first)
            .expect("first half")
            .expect("first cap");
        let _ = chart_step(warm, &first, 0.5, 0.5, &mut last)
            .expect("second half")
            .expect("second cap");
        let two_half = first.add_scaled(last, 1.);
        for (left, right) in [
            (full.seconds, two_half.seconds),
            (full.mass, two_half.mass),
            (full.energy, two_half.energy),
            (full.liquid_vapor, two_half.liquid_vapor),
            (full.ice_vapor, two_half.ice_vapor),
            (full.drainage, two_half.drainage),
            (full.melt, two_half.melt),
            (full.freeze, two_half.freeze),
        ] {
            assert_close(left, right);
        }
        let (_, full_t, full_w, full_i) = warm.state(full, 1.);
        let (_, half_t, half_w, half_i) = warm.state(two_half, 1.);
        assert_close(full_t, half_t);
        assert_close(full_w, half_w);
        assert_close(full_i, half_i);
    }

    #[test]
    fn resolved_litter_phase_chart_nonconstant_rate_observes_rk4_stages_and_weights() {
        let (owner, _, _) = original_clock_ten_seed();
        let provider = PhaseChartProvider {
            parameters: &owner.parameters,
            chart: PhaseChart::Warm,
            mass0: 1e-6,
            enthalpy0: LF * 1e-6 + 0.1,
            g0: 0.1,
            power: -1.,
            power_slope: 1.,
            cap_s: 225. / 256.,
            energy_poison: 0.,
            boundary: false,
        };
        let mut stages = Vec::new();
        let mut full = PhaseChartIncrement::default();
        assert!(matches!(
            super::Clock::rk4_tableau(
                &PhaseChartIncrement::default(),
                0.,
                1.,
                &mut full,
                |accumulated, coordinate, rate| {
                    stages.push(coordinate);
                    provider.stage(accumulated, coordinate, rate)
                },
            )
            .expect("nonconstant chart"),
            Some(std::ops::ControlFlow::Continue(()))
        ));
        assert_eq!(stages, vec![0., 0.5, 0.5, 1.]);
        // This is an independent direct evaluation of the four classical RK4
        // abscissae and weights, not the provider's accumulated result.
        let f = |x: f64| provider.g0 / (1. + x);
        let explicit_rk4 = |x: f64, dx: f64| {
            dx * (f(x) / 6. + f(x + dx / 2.) / 3. + f(x + dx / 2.) / 3. + f(x + dx) / 6.)
        };
        assert_close(full.seconds, explicit_rk4(0., 1.));
        assert_close(full.seconds, 5. / 72.);
        assert_close(full.energy, -provider.g0);
        assert_phase_closure(provider, full, 1.);
        let (_, endpoint_t, endpoint_w, endpoint_i) = provider.state(full, 1.);
        assert_exact(endpoint_t, TF);
        assert_exact(endpoint_w, provider.mass0);
        assert_exact(endpoint_i, 0.);

        let mut first = PhaseChartIncrement::default();
        let mut second = PhaseChartIncrement::default();
        let _ = chart_step(
            provider,
            &PhaseChartIncrement::default(),
            0.,
            0.5,
            &mut first,
        )
        .expect("first nonconstant half")
        .expect("first cap");
        let _ = chart_step(provider, &first, 0.5, 0.5, &mut second)
            .expect("second nonconstant half")
            .expect("second cap");
        let two_half = first.add_scaled(second, 1.);
        assert_close(
            two_half.seconds,
            explicit_rk4(0., 0.5) + explicit_rk4(0.5, 0.5),
        );
        let exact = provider.g0 * 2_f64.ln();
        assert!((two_half.seconds - exact).abs() < (full.seconds - exact).abs());
    }

    #[test]
    fn resolved_litter_phase_chart_nonconstant_plateau_uses_stage_local_phase_rate() {
        let (owner, _, _) = original_clock_ten_seed();
        let mass = 1e-6;
        let provider = PhaseChartProvider {
            parameters: &owner.parameters,
            chart: PhaseChart::Plateau,
            mass0: mass,
            enthalpy0: LF * mass,
            g0: LF * mass,
            power: -1.,
            power_slope: 1.,
            cap_s: 225. / 256.,
            energy_poison: 0.,
            boundary: false,
        };
        let mut result = PhaseChartIncrement::default();
        assert!(matches!(
            chart_step(
                provider,
                &PhaseChartIncrement::default(),
                0.,
                1.,
                &mut result
            )
            .expect("nonconstant plateau"),
            Some(std::ops::ControlFlow::Continue(()))
        ));
        // With the stage-local P(x), r*dt/dx=-g0/Lf at all four stages.
        // A stale constant self.power here would undercount this gross freeze.
        assert_close(result.freeze, mass);
        assert_close(result.melt, 0.);
        assert_close(result.energy, -LF * mass);
        assert_phase_closure(provider, result, 1.);
        let (_, endpoint_t, endpoint_w, endpoint_i) = provider.state(result, 1.);
        assert_exact(endpoint_t, TF);
        assert_exact(endpoint_w, 0.);
        assert_exact(endpoint_i, mass);
    }

    #[test]
    fn resolved_litter_phase_chart_rejections_are_typed_and_atomic() {
        let (owner, _, _) = original_clock_ten_seed();
        let base = PhaseChartProvider {
            parameters: &owner.parameters,
            chart: PhaseChart::Cold,
            mass0: 1e-6,
            enthalpy0: -0.1,
            g0: -0.1,
            power: 1.,
            power_slope: 0.,
            cap_s: 0.1,
            energy_poison: 0.,
            boundary: false,
        };
        let mut exact = PhaseChartIncrement::default();
        assert!(matches!(
            chart_step(base, &PhaseChartIncrement::default(), 0., 1., &mut exact)
                .expect("exact cap"),
            Some(std::ops::ControlFlow::Continue(()))
        ));
        assert_close(exact.seconds, 0.1);
        let (_, cold_t, _, cold_i) = base.state(PhaseChartIncrement::default(), 0.);
        assert!(cold_t < TF);
        assert_exact(cold_i, base.mass0);

        let sentinel = PhaseChartIncrement {
            energy: 7.,
            ..PhaseChartIncrement::default()
        };
        let reverse = PhaseChartProvider { power: -1., ..base };
        let mut result = sentinel;
        assert!(
            chart_step(
                reverse,
                &PhaseChartIncrement::default(),
                0.,
                1.,
                &mut result
            )
            .is_err()
        );
        assert_eq!(result, sentinel);
        let tangent = PhaseChartProvider { power: 0., ..base };
        assert!(
            chart_step(
                tangent,
                &PhaseChartIncrement::default(),
                0.,
                1.,
                &mut result
            )
            .is_err()
        );
        assert_eq!(result, sentinel);
        let cap = PhaseChartProvider {
            cap_s: 0.09,
            ..base
        };
        assert!(
            chart_step(cap, &PhaseChartIncrement::default(), 0., 1., &mut result)
                .expect("cap rejection")
                .is_none()
        );
        assert_eq!(result, sentinel);
        let boundary = PhaseChartProvider {
            boundary: true,
            ..base
        };
        assert!(matches!(
            chart_step(
                boundary,
                &PhaseChartIncrement::default(),
                0.,
                1.,
                &mut result
            )
            .expect("boundary"),
            Some(std::ops::ControlFlow::Break(StageBoundary::ColdCrossing))
        ));
        assert_eq!(result, sentinel);
        let poison = PhaseChartProvider {
            energy_poison: 1.,
            ..base
        };
        assert!(chart_step(poison, &PhaseChartIncrement::default(), 0., 1., &mut result).is_err());
        assert_eq!(result, sentinel);
    }

    #[derive(serde::Serialize)]
    struct Rk4RawClockReport {
        clock: u64,
        pre_mass_kg_m2: Option<f64>,
        post_mass_kg_m2: Option<f64>,
        pre_enthalpy_j_m2: Option<f64>,
        post_enthalpy_j_m2: Option<f64>,
        pre_age_days: Option<f64>,
        post_age_days: Option<f64>,
        pre_cover_fraction: f64,
        post_cover_fraction: f64,
        pre_cover_history_kg_m2: f64,
        post_cover_history_kg_m2: f64,
        pre_prior_drainage_kg_m2: f64,
        post_prior_drainage_kg_m2: f64,
        pre_shape_exponent: f64,
        shape_exponent: f64,
        pre_sigma_topo_m: f64,
        sigma_topo_m: f64,
        frost_kg_m2: f64,
        sublimation_kg_m2: f64,
        vapor_in_j_m2: f64,
        vapor_out_j_m2: f64,
        snow_sw_j_m2: f64,
        snow_lw_j_m2: f64,
        snow_sensible_j_m2: f64,
        snow_vapor_j_m2: f64,
        litter_lw_j_m2: f64,
        litter_sensible_j_m2: f64,
        contact_j_m2: f64,
        litter_enthalpy_j_m2: f64,
        soil_enthalpy_j_m2: Vec<f64>,
        endpoint_mass_kg_m2: Option<f64>,
        endpoint_enthalpy_j_m2: Option<f64>,
        endpoint_seal: &'static str,
        accepted_pairs: usize,
        rejected_pairs: usize,
        accepted_support_min_s: Option<f64>,
        accepted_support_max_s: Option<f64>,
    }

    fn frozen_json(path: &str) -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(path).expect("frozen native-B artifact"))
            .expect("frozen native-B JSON")
    }

    fn frozen_decode<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> T {
        serde_json::from_value(value).expect("frozen typed cold wire")
    }

    fn frozen_f64(value: &serde_json::Value, path: &[&str]) -> f64 {
        path.iter()
            .fold(value, |value, key| &value[*key])
            .as_f64()
            .expect("frozen f64")
    }

    fn frozen_f64s(value: &serde_json::Value, path: &[&str]) -> Vec<f64> {
        path.iter()
            .fold(value, |value, key| &value[*key])
            .as_array()
            .expect("frozen array")
            .iter()
            .map(|value| value.as_f64().expect("frozen f64"))
            .collect()
    }

    #[allow(
        clippy::too_many_lines,
        reason = "frozen seed custody is checked together"
    )]
    fn original_clock_ten_seed() -> (NativeGroundConsumer, SnowCoverState, serde_json::Value) {
        let input = frozen_json(&format!(
            "{ORIGINAL_CLI_DIRECTORY}/native-b-cold-control-v2-hydraulic-r3.json"
        ));
        let output = frozen_json(&format!(
            "{ORIGINAL_CLI_DIRECTORY}/native-days/20240501/lane-000/day-1.json"
        ));
        let parameters = &input["initial"]["native_parameters"];
        let parameters = NativeGroundParameters {
            litter_depth_m: frozen_f64(parameters, &["litter_depth_m"]),
            litter_dry_density_kg_m3: frozen_f64(parameters, &["litter_dry_density_kg_m3"]),
            litter_specific_heat_j_kg_k: frozen_f64(parameters, &["litter_specific_heat_j_kg_k"]),
            soil_depth_m: frozen_f64s(parameters, &["soil_depth_m"]),
            soil_porosity: frozen_f64s(parameters, &["soil_porosity"]),
            soil_solid_heat_capacity_j_m3_k: frozen_f64s(
                parameters,
                &["soil_solid_heat_capacity_j_m3_k"],
            ),
            soil_suction_m: frozen_f64s(parameters, &["soil_suction_m"]),
            soil_b: frozen_f64s(parameters, &["soil_b"]),
            soil_solid_k_w_m_k: frozen_f64s(parameters, &["soil_solid_k_w_m_k"]),
            soil_dry_k_w_m_k: frozen_f64s(parameters, &["soil_dry_k_w_m_k"]),
        };
        let clock = &output["cold_snow"]["clocks"][10];
        let pre = &clock["ground"]["pre_state"];
        let soil = pre["soil"].as_array().expect("ten frozen soil layers");
        let state = project_native_ground_seed(
            &parameters,
            &NativeGroundSeed {
                litter_enthalpy: AreaEnergy::try_new(frozen_f64(pre, &["litter", "enthalpy_j_m2"]))
                    .expect("litter H"),
                litter_raw_liquid: AreaMass::try_new(frozen_f64(pre, &["litter", "liquid_kg_m2"]))
                    .expect("litter liquid"),
                litter_raw_ice: AreaMass::try_new(frozen_f64(pre, &["litter", "ice_kg_m2"]))
                    .expect("litter ice"),
                soil_total_water: soil
                    .iter()
                    .map(|layer| {
                        AreaMass::try_new(frozen_f64(layer, &["total_water_kg_m2"]))
                            .expect("soil M")
                    })
                    .collect(),
                soil_enthalpy: soil
                    .iter()
                    .map(|layer| {
                        AreaEnergy::try_new(frozen_f64(layer, &["enthalpy_j_m2"])).expect("soil H")
                    })
                    .collect(),
            },
        )
        .expect("canonical frozen clock-ten seed projection");
        let cover = &clock["pre_cover"];
        let next = &cover["next_clock"];
        let cover = SnowCoverState::new(
            SnowFraction::new(frozen_f64(cover, &["fraction"])).expect("cover fraction"),
            SnowMassKgM2::new(frozen_f64(cover, &["history_kg_m2"])).expect("cover history"),
            SnowMassKgM2::new(frozen_f64(cover, &["prior_drainage_kg_m2"]))
                .expect("cover drainage"),
            SnowCoverSiteIdentity {
                tile: 0,
                provider: 0,
                sigma_topo_m: frozen_f64(cover, &["sigma_topo_m"]),
            },
            SnowCoverClockIdentity {
                tile: next["tile"].as_u64().expect("tile"),
                provider: next["provider"].as_u64().expect("provider"),
                ordinal: next["ordinal"].as_u64().expect("ordinal"),
                exact_start_seconds: next["exact_start_seconds"].as_u64().expect("start"),
                exact_end_seconds: next["exact_end_seconds"].as_u64().expect("end"),
            },
            SnowCoverSourceRegime::SelectedNonlakeNonurban,
        )
        .expect("frozen clock-ten cover");
        let mut owner = NativeGroundConsumer::new(parameters, state).expect("frozen owner");
        let prior_request = &input["days"][0]["requests"][4];
        owner.binding = Some(super::super::NativeGroundBinding {
            provider_id: prior_request["provider_id"]
                .as_str()
                .expect("prior provider")
                .into(),
            area_id: prior_request["area_id"]
                .as_str()
                .expect("prior area")
                .into(),
        });
        owner.last = Some(NativeGroundIdentity {
            interval_id: prior_request["interval_id"]
                .as_u64()
                .expect("prior interval"),
            provider_id: prior_request["provider_id"]
                .as_str()
                .expect("prior provider")
                .into(),
            area_id: prior_request["area_id"]
                .as_str()
                .expect("prior area")
                .into(),
        });
        owner.generic_cold_cover = Some(cover.clone());
        let input = frozen_json(&format!(
            "{ORIGINAL_CLI_DIRECTORY}/native-b-cold-control-v2-hydraulic-r3.json"
        ));
        let cold: ColdSnowDayV1 = frozen_decode(input["days"][0]["cold_snow"].clone());
        let arrival = &cold.clocks[9];
        let wire = arrival
            .right_endpoint_dry_snow
            .as_ref()
            .expect("clock-nine arrival");
        let receipt = admit_dry_snow_receipt(wire)
            .expect("canonical arrival admission")
            .expect("positive arrival");
        let arrival_clock = SnowCoverClockIdentity {
            tile: 0,
            provider: 0,
            ordinal: 9,
            exact_start_seconds: 16_200,
            exact_end_seconds: 18_000,
        };
        let source = SnowReceiptIdentity {
            clock: arrival_clock.clone(),
            receipt_id: wire.receipt_id.clone(),
        };
        let snow = super::super::super::generic_dry_snow_arrival_store(
            10,
            &source,
            &receipt,
            100.,
            &arrival_clock,
            cover.fraction().get(),
        )
        .expect("frozen occupied snow");
        owner.occupied_snow_event = Some(Box::new(
            super::super::super::NativeGroundOccupiedSnowEvent {
                snow,
                cover: cover.clone(),
                stage: super::super::super::OccupiedSnowStage::GenericCold,
            },
        ));
        owner.generic_cold_endpoint_ids.insert("event:10".into());
        owner
            .generic_cold_endpoint_ids
            .insert(format!("receipt:{}", source.receipt_id));
        owner.last_end_time_s = Some(18_000.);
        for prefix in output["cold_snow"]["clocks"]
            .as_array()
            .expect("clocks")
            .iter()
            .take(10)
        {
            for key in [
                "request_interval_id",
                "thermal_interval_id",
                "cover_proposal_id",
            ] {
                owner
                    .consumed_interval_ids
                    .insert(prefix[key].as_u64().expect("prior identity"));
            }
        }
        (owner, cover, output)
    }

    /// Reconstruct the retained actual pre-clock-52 owner without replaying
    /// its accepted prefix.  The day-two r9 output supplies the captured
    /// physical state; refreeze-v1 supplies the unchanged request and the
    /// canonical prior dry-snow receipt identity.
    #[allow(
        clippy::too_many_lines,
        reason = "actual R58 transaction custody is intentionally explicit"
    )]
    fn actual_clock_fifty_two_transaction_fixture() -> (
        NativeGroundConsumer,
        NativeGroundRunRequest,
        NativeGroundHourlyRainReceipt,
        [NativeGroundGenericColdClockIdentity; 2],
    ) {
        let input = frozen_json(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261223-native-release-domain-qualification-001/inputs/refreeze-v1/input.json"
        ));
        let output = frozen_json(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261218-native-snow-bare-return-001/artifacts/validation/v4-qualified-cli-r9/snow-uninterrupted/native-days/20240501/lane-000/day-2.json"
        ));
        let parameters = &input["initial"]["native_parameters"];
        let parameters = NativeGroundParameters {
            litter_depth_m: frozen_f64(parameters, &["litter_depth_m"]),
            litter_dry_density_kg_m3: frozen_f64(parameters, &["litter_dry_density_kg_m3"]),
            litter_specific_heat_j_kg_k: frozen_f64(parameters, &["litter_specific_heat_j_kg_k"]),
            soil_depth_m: frozen_f64s(parameters, &["soil_depth_m"]),
            soil_porosity: frozen_f64s(parameters, &["soil_porosity"]),
            soil_solid_heat_capacity_j_m3_k: frozen_f64s(
                parameters,
                &["soil_solid_heat_capacity_j_m3_k"],
            ),
            soil_suction_m: frozen_f64s(parameters, &["soil_suction_m"]),
            soil_b: frozen_f64s(parameters, &["soil_b"]),
            soil_solid_k_w_m_k: frozen_f64s(parameters, &["soil_solid_k_w_m_k"]),
            soil_dry_k_w_m_k: frozen_f64s(parameters, &["soil_dry_k_w_m_k"]),
        };
        let common = &output["cold_snow"]["clocks"][4]["common_node"];
        let pre = &common["ground"]["pre_state"];
        let soil = pre["soil"].as_array().expect("actual ten soil layers");
        let state = project_native_ground_seed(
            &parameters,
            &NativeGroundSeed {
                litter_enthalpy: AreaEnergy::try_new(frozen_f64(pre, &["litter", "enthalpy_j_m2"]))
                    .expect("actual litter H"),
                litter_raw_liquid: AreaMass::try_new(frozen_f64(pre, &["litter", "liquid_kg_m2"]))
                    .expect("actual litter liquid"),
                litter_raw_ice: AreaMass::try_new(frozen_f64(pre, &["litter", "ice_kg_m2"]))
                    .expect("actual litter ice"),
                soil_total_water: soil
                    .iter()
                    .map(|layer| {
                        AreaMass::try_new(frozen_f64(layer, &["total_water_kg_m2"]))
                            .expect("actual soil M")
                    })
                    .collect(),
                soil_enthalpy: soil
                    .iter()
                    .map(|layer| {
                        AreaEnergy::try_new(frozen_f64(layer, &["enthalpy_j_m2"]))
                            .expect("actual soil H")
                    })
                    .collect(),
            },
        )
        .expect("actual pre-clock-52 state");
        let cover_value = &common["pre_cover"];
        let next = &cover_value["next_clock"];
        let cover = SnowCoverState::new(
            SnowFraction::new(frozen_f64(cover_value, &["fraction"]))
                .expect("actual cover fraction"),
            SnowMassKgM2::new(frozen_f64(cover_value, &["history_kg_m2"]))
                .expect("actual cover history"),
            SnowMassKgM2::new(frozen_f64(cover_value, &["prior_drainage_kg_m2"]))
                .expect("actual cover drainage"),
            SnowCoverSiteIdentity {
                tile: 0,
                provider: 0,
                sigma_topo_m: frozen_f64(cover_value, &["sigma_topo_m"]),
            },
            SnowCoverClockIdentity {
                tile: next["tile"].as_u64().expect("tile"),
                provider: next["provider"].as_u64().expect("provider"),
                ordinal: next["ordinal"].as_u64().expect("ordinal"),
                exact_start_seconds: next["exact_start_seconds"].as_u64().expect("start"),
                exact_end_seconds: next["exact_end_seconds"].as_u64().expect("end"),
            },
            SnowCoverSourceRegime::SelectedNonlakeNonurban,
        )
        .expect("actual clock-52 cover");
        assert_eq!(
            cover.fraction().get().to_bits(),
            0.019_367_890_952_278_866_f64.to_bits()
        );
        assert_eq!(
            cover.history().get().to_bits(),
            2_020.512_218_382_663_f64.to_bits()
        );
        let mut owner = NativeGroundConsumer::new(parameters, state).expect("actual owner");
        let prior_request = &input["days"][1]["requests"][1];
        owner.binding = Some(super::super::NativeGroundBinding {
            provider_id: prior_request["provider_id"]
                .as_str()
                .expect("provider")
                .into(),
            area_id: prior_request["area_id"].as_str().expect("area").into(),
        });
        owner.last = Some(NativeGroundIdentity {
            interval_id: prior_request["interval_id"].as_u64().expect("request 26"),
            provider_id: prior_request["provider_id"]
                .as_str()
                .expect("provider")
                .into(),
            area_id: prior_request["area_id"].as_str().expect("area").into(),
        });
        owner.last_end_time_s = Some(93_600.);
        owner.generic_cold_cover = Some(cover.clone());

        let prior_day: ColdSnowDayV1 = frozen_decode(input["days"][0]["cold_snow"].clone());
        let arrival = &prior_day.clocks[47];
        let admitted = admit_dry_snow_receipt(
            arrival
                .right_endpoint_dry_snow
                .as_ref()
                .expect("actual endpoint"),
        )
        .expect("canonical actual endpoint admission")
        .expect("positive actual endpoint");
        let arrival_identity = original_clock_identity(arrival);
        let NativeGroundGenericColdEndpointSeal::Positive(endpoint) = arrival_identity.endpoint
        else {
            panic!("actual endpoint identity")
        };
        let arrival_snow = super::super::super::generic_dry_snow_arrival_store(
            endpoint.event_id,
            &endpoint.source,
            &admitted,
            100.,
            &arrival_identity.clock,
            cover.fraction().get(),
        )
        .expect("actual endpoint snow store");
        let snow = NativeGroundConsumer::generic_cold_store(
            &arrival_snow,
            frozen_f64(&common["pre"]["snow"], &["mass_kg_m2"]),
            frozen_f64(&common["pre"]["snow"], &["enthalpy_j_m2"]),
            frozen_f64(&common["pre"]["snow"], &["age_days"]),
        )
        .expect("actual captured snow store");
        owner.occupied_snow_event = Some(Box::new(
            crate::native_ground::NativeGroundOccupiedSnowEvent {
                snow,
                cover: cover.clone(),
                stage: crate::native_ground::OccupiedSnowStage::GenericCold,
            },
        ));
        for day in input["days"].as_array().expect("two days") {
            for request in day["requests"].as_array().expect("requests") {
                if request["interval_id"].as_u64().expect("interval") <= 26 {
                    owner
                        .consumed_interval_ids
                        .insert(request["interval_id"].as_u64().expect("interval"));
                }
            }
            let cold: ColdSnowDayV1 = frozen_decode(day["cold_snow"].clone());
            for clock in &cold.clocks {
                if clock.clock_ordinal <= 51 {
                    owner
                        .consumed_interval_ids
                        .insert(clock.thermal_interval_id);
                    owner.consumed_interval_ids.insert(clock.cover_proposal_id);
                    let identity = original_clock_identity(clock);
                    if let Some((event_id, source)) = identity.endpoint.identity() {
                        owner
                            .generic_cold_endpoint_ids
                            .insert(format!("event:{event_id}"));
                        owner
                            .generic_cold_endpoint_ids
                            .insert(format!("receipt:{}", source.receipt_id));
                    }
                }
            }
        }
        let request_wire: SuppliedNativeEnvelopeRequest =
            frozen_decode(input["days"][1]["requests"][2].clone());
        let rain_wire: SuppliedNativeEnvelopeRainReceipt =
            frozen_decode(input["days"][1]["rain_receipts"][2].clone());
        let clocks_day: ColdSnowDayV1 = frozen_decode(input["days"][1]["cold_snow"].clone());
        let clocks = [
            original_clock_identity(&clocks_day.clocks[4]),
            original_clock_identity(&clocks_day.clocks[5]),
        ];
        assert_eq!(clocks[0].clock.ordinal, 52);
        assert_eq!(clocks[1].clock.ordinal, 53);
        (
            owner,
            native_request(&request_wire),
            native_rain(&rain_wire),
            clocks,
        )
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "the actual two-clock rollback proof keeps custody and retry comparisons adjacent"
    )]
    fn actual_r58_typed_clock_transaction_rolls_back_late_alias_failure() {
        let (owner, request, rain, clocks) = actual_clock_fifty_two_transaction_fixture();
        let source = NativeGroundDirectSourceIdentity {
            source_id: "native-b-prescribed-20240501".into(),
            tile_id: "RME-DouglasFir-NRP1-native-ground".into(),
            day_index: 1,
        };
        let radiation = NativeGroundRadiationInput {
            latitude_deg: 43.068_584_402_488_334,
            longitude_deg: 243.241_106_655_292_16,
            utc_year: 2024,
            utc_day_of_year: 123,
            utc_hour: 2,
        };
        assert_eq!(request.interval.interval_id, 27);
        assert_eq!(request.start_time_s.to_bits(), 93_600_f64.to_bits());
        assert_eq!(rain.mass.as_kg_m2().to_bits(), 0_f64.to_bits());
        assert_eq!(rain.enthalpy.as_j_m2().to_bits(), 0_f64.to_bits());
        let before = owner.clone();
        let checkpoint = owner
            .serialize_checkpoint()
            .expect("actual pre-transaction checkpoint");
        let (control, control_records) = owner
            .propose_generic_cold_hour(&request, &rain, source.clone(), clocks.clone(), radiation)
            .expect("actual clock-52/53 control");
        assert!(
            control_records[0].litter_phase_history_json().is_some(),
            "clock 52 R58 history"
        );
        crate::native_energy_v4_typed::validate_thermal(&control_records[0], &before.parameters)
            .expect("clock 52 typed validation");
        crate::native_energy_v4_typed::validate_thermal(&control_records[1], &before.parameters)
            .expect("clock 53 typed validation");
        super::super::validate_litter_phase_cover_checkpoint(&control_records[0])
            .expect("actual R58 clock-52 cover custody");
        let mut wrong_post_cover = control_records[0].clone();
        wrong_post_cover.post_cover = wrong_post_cover.pre_cover.clone();
        assert!(super::super::validate_litter_phase_cover_checkpoint(&wrong_post_cover).is_err());
        let mut corrupted_frost = control_records[0].clone();
        corrupted_frost
            .litter_phase
            .as_deref_mut()
            .expect("actual R58 history")
            .history
            .whole
            .raw[14] += 1.0;
        assert!(super::super::validate_litter_phase_cover_checkpoint(&corrupted_frost).is_err());
        let mut foreign_endpoint = control_records[0].clone();
        match &mut foreign_endpoint.identity.endpoint {
            NativeGroundGenericColdEndpointSeal::Positive(endpoint) => {
                endpoint.source.clock.ordinal = endpoint.source.clock.ordinal.saturating_add(1);
            }
            NativeGroundGenericColdEndpointSeal::Zero { source, .. } => {
                source.clock.ordinal = source.clock.ordinal.saturating_add(1);
            }
            NativeGroundGenericColdEndpointSeal::Null => {
                foreign_endpoint.identity.clock.ordinal =
                    foreign_endpoint.identity.clock.ordinal.saturating_add(1);
            }
        }
        assert!(super::super::validate_litter_phase_cover_checkpoint(&foreign_endpoint).is_err());
        assert_eq!(owner, before, "proposal leaves live actual owner unchanged");

        let error = {
            let _corrupt = super::super::CorruptSecondGenericColdReceiptForRollbackTest::new();
            owner
                .propose_generic_cold_hour(
                    &request,
                    &rain,
                    source.clone(),
                    clocks.clone(),
                    radiation,
                )
                .expect_err("second completed record alias must fail typed validation")
        };
        assert_eq!(error, Error::Conservation("SC47 owner epochs"));
        assert_eq!(
            owner, before,
            "late typed failure rolls back the live owner"
        );
        assert_eq!(
            owner
                .serialize_checkpoint()
                .expect("post-failure checkpoint"),
            checkpoint
        );

        let (retry, retry_records) = owner
            .propose_generic_cold_hour(&request, &rain, source, clocks, radiation)
            .expect("same-owner retry after seam removal");
        assert_eq!(
            retry.consumer, control.consumer,
            "retry consumer equals uninterrupted control"
        );
        assert_eq!(
            retry.thermal_report(),
            control.thermal_report(),
            "retry report equals control"
        );
        assert_eq!(
            retry_records, control_records,
            "both completed records equal control"
        );
    }

    #[allow(clippy::large_stack_arrays, reason = "single frozen test envelope")]
    fn original_admitted_cold_wire() -> DirectGenericColdRunInput {
        let input = frozen_json(&format!(
            "{ORIGINAL_CLI_DIRECTORY}/native-b-cold-control-v2-hydraulic-r3.json"
        ));
        let binding: Binding = frozen_decode(input["initial"]["binding"].clone());
        let support: ColdSnowRawSupportV1 = frozen_decode(input["cold_support"].clone());
        let day = &input["days"][0];
        let cold: ColdSnowDayV1 = frozen_decode(day["cold_snow"].clone());
        let identity: SuppliedNativeEnvelopeDayIdentity = frozen_decode(day["identity"].clone());
        let forcing_source: Provenance = frozen_decode(day["forcing_source"].clone());
        let requests: Vec<SuppliedNativeEnvelopeRequest> = day["requests"]
            .as_array()
            .expect("requests")
            .iter()
            .cloned()
            .map(frozen_decode)
            .collect();
        let rain: Vec<SuppliedNativeEnvelopeRainReceipt> = day["rain_receipts"]
            .as_array()
            .expect("rain")
            .iter()
            .cloned()
            .map(frozen_decode)
            .collect();
        let envelope =
            SuppliedNativeDayEnvelope::try_new(binding, identity, forcing_source, requests, rain)
                .expect("frozen day envelope");
        DirectGenericColdRunInput::try_new(&support, &[cold], &[envelope])
            .expect("canonical cold admission")
    }

    fn original_cold_transactions() -> (SuppliedNativeDayEnvelope, ColdSnowDayV1) {
        let input = frozen_json(&format!(
            "{ORIGINAL_CLI_DIRECTORY}/native-b-cold-control-v2-hydraulic-r3.json"
        ));
        let day = &input["days"][0];
        let binding: Binding = frozen_decode(input["initial"]["binding"].clone());
        let cold: ColdSnowDayV1 = frozen_decode(day["cold_snow"].clone());
        let identity: SuppliedNativeEnvelopeDayIdentity = frozen_decode(day["identity"].clone());
        let forcing_source: Provenance = frozen_decode(day["forcing_source"].clone());
        let requests = day["requests"]
            .as_array()
            .expect("requests")
            .iter()
            .cloned()
            .map(frozen_decode)
            .collect();
        let rain = day["rain_receipts"]
            .as_array()
            .expect("rain")
            .iter()
            .cloned()
            .map(frozen_decode)
            .collect();
        (
            SuppliedNativeDayEnvelope::try_new(binding, identity, forcing_source, requests, rain)
                .expect("frozen day envelope"),
            cold,
        )
    }

    fn original_clock_identity(clock: &ColdSnowClock) -> NativeGroundGenericColdClockIdentity {
        let identity = SnowCoverClockIdentity {
            tile: 0,
            provider: 0,
            ordinal: clock.clock_ordinal,
            exact_start_seconds: clock.start_epoch_s,
            exact_end_seconds: clock.end_epoch_s,
        };
        let endpoint = match &clock.right_endpoint_dry_snow {
            None => NativeGroundGenericColdEndpointSeal::Null,
            Some(wire) => {
                let source = SnowReceiptIdentity {
                    clock: identity.clone(),
                    receipt_id: wire.receipt_id.clone(),
                };
                let event_id = clock.clock_ordinal + 1;
                match admit_dry_snow_receipt(wire).expect("canonical frozen endpoint admission") {
                    Some(receipt) => NativeGroundGenericColdEndpointSeal::Positive(Box::new(
                        NativeGroundGenericColdEndpoint {
                            event_id,
                            source,
                            receipt,
                        },
                    )),
                    None => NativeGroundGenericColdEndpointSeal::Zero { event_id, source },
                }
            }
        };
        NativeGroundGenericColdClockIdentity {
            run_id: 20_240_501,
            thermal_interval_id: clock.thermal_interval_id,
            cover_proposal_id: clock.cover_proposal_id,
            clock: identity,
            endpoint,
        }
    }

    #[allow(
        clippy::cast_precision_loss,
        reason = "frozen seconds are exactly representable"
    )]
    fn native_request(request: &SuppliedNativeEnvelopeRequest) -> NativeGroundRunRequest {
        NativeGroundRunRequest {
            interval: NativeGroundInterval {
                interval_id: request.interval_id,
                provider_id: request.provider_id.clone(),
                area_id: request.area_id.clone(),
            },
            start_time_s: request.start_epoch_s as f64,
            duration_s: request.duration_s as f64,
            forcing: NativeGroundForcing {
                boundary_temperature: TemperatureKelvin::try_new(
                    request.forcing.boundary_temperature_k,
                )
                .expect("admitted T"),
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
            boundary: NativeGroundBoundary {
                provider_id: request.boundary.provider_id.clone(),
                area_id: request.boundary.area_id.clone(),
                pai: request.boundary.pai_1,
                canopy_provider_id: request.boundary.canopy_provider_id.clone(),
                pressure_pa: request.boundary.pressure_pa,
                wind_m_s: request.boundary.wind_m_s,
                reference_height_m: request.boundary.reference_height_m,
                displacement_m: request.boundary.displacement_m,
                momentum_roughness_m: request.boundary.momentum_roughness_m,
                ground_roughness_m: request.boundary.ground_roughness_m,
                vis_albedo: request.boundary.vis_albedo_1,
                nir_albedo: request.boundary.nir_albedo_1,
                emissivity: request.boundary.emissivity_1,
                neutral: request.boundary.neutral,
            },
            trace: request.trace,
        }
    }

    fn native_rain(receipt: &SuppliedNativeEnvelopeRainReceipt) -> NativeGroundHourlyRainReceipt {
        NativeGroundHourlyRainReceipt {
            mass: AreaMass::try_new(receipt.mass_kg_m2).expect("admitted rain M"),
            enthalpy: AreaEnergy::try_new(receipt.enthalpy_j_m2).expect("admitted rain H"),
            temperature: TemperatureKelvin::try_new(receipt.temperature_k)
                .expect("admitted rain T"),
            receiver_lineage: receipt.receiver_lineage.clone(),
        }
    }

    fn raw_clock_report(
        record: &crate::NativeGroundGenericColdClock,
        mesh: &GenericColdClockSupportStats,
    ) -> Rk4RawClockReport {
        let report = record.report.as_ref().expect("occupied cold report");
        let snow = |snow: Option<&NativeGroundDrySnow>| {
            snow.map(|snow| {
                (
                    snow.upper_mass().as_kg_m2(),
                    snow.upper_enthalpy().as_j_m2(),
                    snow.layer().settle_day_count,
                )
            })
        };
        let (pre_mass_kg_m2, pre_enthalpy_j_m2, pre_age_days) = snow(record.pre_snow.as_ref())
            .map_or((None, None, None), |(m, h, a)| (Some(m), Some(h), Some(a)));
        let (post_mass_kg_m2, post_enthalpy_j_m2, post_age_days) = snow(record.post_snow.as_ref())
            .map_or((None, None, None), |(m, h, a)| (Some(m), Some(h), Some(a)));
        let (endpoint_mass_kg_m2, endpoint_enthalpy_j_m2, endpoint_seal) =
            match &record.identity.endpoint {
                NativeGroundGenericColdEndpointSeal::Positive(value) => (
                    Some(value.receipt.mass().as_kg_m2()),
                    Some(value.receipt.enthalpy().as_j_m2()),
                    "positive",
                ),
                NativeGroundGenericColdEndpointSeal::Null => (None, None, "null"),
                NativeGroundGenericColdEndpointSeal::Zero { .. } => (None, None, "zero"),
            };
        Rk4RawClockReport {
            clock: record.identity.clock.ordinal,
            pre_mass_kg_m2,
            post_mass_kg_m2,
            pre_enthalpy_j_m2,
            post_enthalpy_j_m2,
            pre_age_days,
            post_age_days,
            pre_cover_fraction: record.pre_cover.fraction().get(),
            post_cover_fraction: record.post_cover.fraction().get(),
            pre_cover_history_kg_m2: record.pre_cover.history().get(),
            post_cover_history_kg_m2: record.post_cover.history().get(),
            pre_prior_drainage_kg_m2: record.pre_cover.prior_drainage().get(),
            post_prior_drainage_kg_m2: record.post_cover.prior_drainage().get(),
            pre_shape_exponent: record.pre_cover.shape_exponent(),
            shape_exponent: record.post_cover.shape_exponent(),
            pre_sigma_topo_m: record.pre_cover.site().sigma_topo_m,
            sigma_topo_m: record.post_cover.site().sigma_topo_m,
            frost_kg_m2: report.frost.as_kg_m2(),
            sublimation_kg_m2: report.sublimation.as_kg_m2(),
            vapor_in_j_m2: report.vapor_in.as_j_m2(),
            vapor_out_j_m2: report.vapor_out.as_j_m2(),
            snow_sw_j_m2: report.snow_sw.as_j_m2(),
            snow_lw_j_m2: report.snow_lw.as_j_m2(),
            snow_sensible_j_m2: report.snow_sensible.as_j_m2(),
            snow_vapor_j_m2: report.snow_vapor.as_j_m2(),
            litter_lw_j_m2: report.litter_lw.as_j_m2(),
            litter_sensible_j_m2: report.litter_sensible.as_j_m2(),
            contact_j_m2: report.litter_to_snow.as_j_m2(),
            litter_enthalpy_j_m2: record.post_ground.litter.enthalpy.as_j_m2(),
            soil_enthalpy_j_m2: record
                .post_ground
                .soil
                .iter()
                .map(|layer| layer.enthalpy.as_j_m2())
                .collect(),
            endpoint_mass_kg_m2,
            endpoint_enthalpy_j_m2,
            endpoint_seal,
            accepted_pairs: mesh.accepted_pairs,
            rejected_pairs: mesh.rejected_pairs,
            accepted_support_min_s: mesh.accepted_support_min_s,
            accepted_support_max_s: mesh.accepted_support_max_s,
        }
    }

    fn assert_baseline_record(raw: &Rk4RawClockReport, frozen: &serde_json::Value) {
        let clock =
            &frozen["cold_snow"]["clocks"][usize::try_from(raw.clock).expect("clock index")];
        let exact = |actual: f64, expected: f64, label: &str| {
            assert_eq!(actual.to_bits(), expected.to_bits(), "baseline {label}");
        };
        exact(
            raw.post_mass_kg_m2.expect("post M"),
            frozen_f64(&clock["post_snow"], &["mass_kg_m2"]),
            "snow M",
        );
        exact(
            raw.post_enthalpy_j_m2.expect("post H"),
            frozen_f64(&clock["post_snow"], &["enthalpy_j_m2"]),
            "snow H",
        );
        exact(
            raw.post_cover_fraction,
            frozen_f64(&clock["post_cover"], &["fraction"]),
            "cover f",
        );
        exact(
            raw.post_cover_history_kg_m2,
            frozen_f64(&clock["post_cover"], &["history_kg_m2"]),
            "history",
        );
        exact(
            raw.litter_enthalpy_j_m2,
            frozen_f64(&clock["ground"]["post_state"], &["litter", "enthalpy_j_m2"]),
            "litter H",
        );
        for (index, value) in raw.soil_enthalpy_j_m2.iter().enumerate() {
            exact(
                *value,
                frozen_f64(
                    &clock["ground"]["post_state"]["soil"][index],
                    &["enthalpy_j_m2"],
                ),
                "soil H",
            );
        }
    }

    #[test]
    fn supplied_generic_cold_checkpoint_round_trips_occupied_custody_and_rejects_mutations() {
        let (owner, _, _) = original_clock_ten_seed();
        let checkpoint = owner.serialize_checkpoint().expect("checkpoint");
        let restored =
            NativeGroundConsumer::restore_checkpoint(owner.parameters.clone(), &checkpoint)
                .expect("restored supplied cold checkpoint");
        assert_eq!(restored, owner);

        for mutate in [
            |checkpoint: &mut serde_json::Value| {
                checkpoint["generic_cold_cover"]["shape_exponent"] = serde_json::json!(1.0);
            },
            |checkpoint: &mut serde_json::Value| {
                checkpoint["occupied_snow_event"]["receipt"]["evaluations"] = serde_json::json!(0);
            },
            |checkpoint: &mut serde_json::Value| {
                checkpoint["occupied_snow_event"]["upper_mass_kg_m2"] = serde_json::json!(0.0);
            },
            |checkpoint: &mut serde_json::Value| {
                checkpoint["generic_cold_endpoint_ids"] = serde_json::json!([]);
            },
            |checkpoint: &mut serde_json::Value| {
                checkpoint["generic_cold_endpoint_ids"]
                    .as_array_mut()
                    .expect("endpoint ids")
                    .push(serde_json::json!("event:10"));
            },
            |checkpoint: &mut serde_json::Value| {
                checkpoint["occupied_snow_event"]["receipt_id"] = serde_json::json!("foreign");
            },
            |checkpoint: &mut serde_json::Value| {
                checkpoint
                    .as_object_mut()
                    .expect("checkpoint object")
                    .remove("generic_cold_cover");
            },
        ] {
            let mut tampered: serde_json::Value =
                serde_json::from_slice(&checkpoint).expect("json");
            mutate(&mut tampered);
            assert!(
                NativeGroundConsumer::restore_checkpoint(
                    owner.parameters.clone(),
                    &serde_json::to_vec(&tampered).expect("bytes"),
                )
                .is_err()
            );
        }
    }

    fn generic_cold_fixture() -> (
        NativeGroundConsumer,
        NativeGroundRunRequest,
        NativeGroundDrySnow,
        f64,
    ) {
        let f = 0.02;
        let clock = SnowCoverClockIdentity {
            tile: 0,
            provider: 0,
            ordinal: 0,
            exact_start_seconds: 0,
            exact_end_seconds: 1800,
        };
        let source = SnowReceiptIdentity {
            clock: clock.clone(),
            receipt_id: "generic-cold-test".into(),
        };
        let PrecipitationCaloricResult::Receipt(receipt) = produce(PrecipitationCaloricInput {
            phase: PrescribedPrecipitationPhase::DrySnow,
            mass: AreaMass::try_new(0.16).expect("mass"),
            air_temperature: TemperatureKelvin::try_new(270.).expect("air"),
            actual_vapor_pressure: ActualVaporPressurePascals::try_new(321.).expect("vapor"),
            vapor_pressure_provenance: VaporPressureProvenance::try_new(
                HumidityConvention::DirectVaporPressure,
                "test",
                "test",
                source.receipt_id.clone(),
                "tile:0:provider:0:clock:0:end:1800:event:1:kg_m2_tile",
                "Pa",
            )
            .expect("provenance"),
        })
        .expect("receipt") else {
            panic!("dry snow receipt")
        };
        let snow =
            super::super::super::dry_snow_arrival_store(1, &source, &receipt, 100., &clock, f)
                .expect("snow");
        let column = produce_rme_modeled_native_initial_column().expect("column");
        let owner = NativeGroundConsumer::new(
            column.provider().parameters().clone(),
            column.state().clone(),
        )
        .expect("owner");
        let interval = NativeGroundRunRequest {
            interval: NativeGroundInterval {
                interval_id: 9_999,
                provider_id: "provider:0".into(),
                area_id: "tile:0".into(),
            },
            start_time_s: 1_234_567.,
            duration_s: 1800.,
            forcing: NativeGroundForcing {
                boundary_temperature: TemperatureKelvin::try_new(271.8).expect("air"),
                specific_humidity_kg_kg: 0.002_776_960_001,
                sw_direct_vis_w_m2: 0.,
                sw_diffuse_vis_w_m2: 0.,
                sw_direct_nir_w_m2: 0.,
                sw_diffuse_nir_w_m2: 0.,
                lw_down_w_m2: 213.7,
                rain_kg_m2_s: 0.,
                ground_snow_kg_m2: 0.,
                terminal_packet: false,
            },
            boundary: NativeGroundBoundary {
                provider_id: "provider:0".into(),
                area_id: "tile:0".into(),
                pai: 0.,
                canopy_provider_id: None,
                pressure_pa: 81_973.203_125,
                wind_m_s: 4.41_f64.hypot(-0.27),
                reference_height_m: 10.,
                displacement_m: 0.,
                momentum_roughness_m: 0.01,
                ground_roughness_m: 0.01,
                vis_albedo: 0.10,
                nir_albedo: 0.18,
                emissivity: 0.96,
                neutral: true,
            },
            trace: false,
        };
        (owner, interval, snow, f)
    }

    #[test]
    #[allow(clippy::too_many_lines)] // Keep the atomic stage/controller or complete frozen witness together.
    fn phase56_dc_actual_stages_match_all_frozen_operands() {
        // Frozen revision-56 D vector: an interior plateau state.  This is
        // not an ordinary-run seed; it proves the actual stage reaches
        // `stage_rates` before the caller is held from publication.
        let reference = frozen_json(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261223-native-release-domain-qualification-001/artifacts/reference-phase-v6/result.json"
        ));
        let manifest = &reference["manifest"];
        assert_eq!(
            manifest["thermal"]["sha256"].as_str(),
            Some("a6900d2ef80de17c857dbdeb319e71dac025e1e436c737706b5e26f0af662712"),
            "frozen reference thermal identity"
        );
        let (raw_v1_id, raw_v1_sha, _, _, _, _) =
            crate::native_ground::resolved::embedded_asset_identities();
        assert_eq!(raw_v1_id, "OPENWEPP_COLD_RAW_BASIS_V1");
        assert_eq!(
            raw_v1_sha, "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7",
            "production raw optics V1 identity"
        );
        let parameters = &manifest["parameters"];
        let parameters = NativeGroundParameters {
            litter_depth_m: frozen_f64(parameters, &["litter_depth_m"]),
            litter_dry_density_kg_m3: frozen_f64(parameters, &["litter_dry_density_kg_m3"]),
            litter_specific_heat_j_kg_k: frozen_f64(parameters, &["litter_specific_heat_j_kg_k"]),
            soil_depth_m: frozen_f64s(parameters, &["soil_depth_m"]),
            soil_porosity: frozen_f64s(parameters, &["soil_porosity"]),
            soil_solid_heat_capacity_j_m3_k: frozen_f64s(
                parameters,
                &["soil_solid_heat_capacity_j_m3_k"],
            ),
            soil_suction_m: frozen_f64s(parameters, &["soil_suction_m"]),
            soil_b: frozen_f64s(parameters, &["soil_b"]),
            soil_solid_k_w_m_k: frozen_f64s(parameters, &["soil_solid_k_w_m_k"]),
            soil_dry_k_w_m_k: frozen_f64s(parameters, &["soil_dry_k_w_m_k"]),
        };
        let seed = frozen_f64s(manifest, &["candidate", "initial_state"]);
        let water = frozen_f64s(manifest, &["candidate", "soil_water_kg_m2"]);
        let state = project_native_ground_seed(
            &parameters,
            &NativeGroundSeed {
                litter_enthalpy: AreaEnergy::try_new(seed[3]).expect("v6 litter H"),
                litter_raw_liquid: AreaMass::try_new(1.8).expect("v6 litter M"),
                litter_raw_ice: AreaMass::try_new(0.).expect("v6 litter I"),
                soil_total_water: water
                    .iter()
                    .copied()
                    .map(|value| AreaMass::try_new(value).expect("v6 soil M"))
                    .collect(),
                soil_enthalpy: seed[4..14]
                    .iter()
                    .copied()
                    .map(|value| AreaEnergy::try_new(value).expect("v6 soil H"))
                    .collect(),
            },
        )
        .expect("v6 seed");
        let mut owner = NativeGroundConsumer::new(parameters, state).expect("v6 owner");
        let (_, mut interval, _, _) = generic_cold_fixture();
        let f = frozen_f64(manifest, &["candidate", "cover"]);
        assert_eq!(f.to_bits(), 0.04_f64.to_bits(), "frozen v6 cover");
        let request = &manifest["request"];
        interval.interval.interval_id = request["interval_id"].as_u64().expect("v6 interval");
        interval.interval.provider_id = request["boundary"]["provider_id"]
            .as_str()
            .expect("v6 provider")
            .into();
        interval.interval.area_id = request["boundary"]["area_id"]
            .as_str()
            .expect("v6 area")
            .into();
        interval.start_time_s = request["start_epoch_s"].as_f64().expect("v6 start");
        interval.boundary.provider_id = interval.interval.provider_id.clone();
        interval.boundary.area_id = interval.interval.area_id.clone();
        owner.state.litter.total_water = AreaMass::try_new(1.8).expect("D M");
        owner.state.litter.liquid = AreaMass::try_new(0.9).expect("D W");
        owner.state.litter.ice = AreaMass::try_new(0.9).expect("D I");
        owner.state.litter.enthalpy = AreaEnergy::try_new(LF * 0.9).expect("D H");
        owner.state.litter.temperature = TemperatureKelvin::try_new(TF).expect("D Tf");
        owner.state.litter.capacity_state = NativeGroundCapacityState::Free;
        interval.duration_s = 1800.;
        interval.forcing.boundary_temperature = TemperatureKelvin::try_new(269.).expect("D air");
        interval.forcing.specific_humidity_kg_kg = 0.;
        interval.forcing.lw_down_w_m2 = 200.;
        interval.forcing.sw_direct_vis_w_m2 = 0.;
        interval.forcing.sw_diffuse_vis_w_m2 = 0.;
        interval.forcing.sw_direct_nir_w_m2 = 0.;
        interval.forcing.sw_diffuse_nir_w_m2 = 0.;
        interval.boundary.pressure_pa = 81_881.056_250_000_01;
        interval.boundary.wind_m_s = 7.853_725_230_742_415;
        let prepared = crate::ColdThermalPrepared::from_actual_longwave(
            ColdRawBasis::embedded().expect("D raw basis"),
            f,
            interval.forcing.lw_down_w_m2,
        )
        .expect("D prepared longwave");
        let solar = generic_cold_solar(f);
        let stage_reference = frozen_json(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261223-native-release-domain-qualification-001/artifacts/reference-phase-stage-v1/result.json"
        ));
        for name in ["D", "C"] {
            let vector = &stage_reference["vectors"][name];
            interval.forcing.boundary_temperature =
                TemperatureKelvin::try_new(vector["air_k"].as_f64().expect("air")).expect("air T");
            interval.forcing.specific_humidity_kg_kg = vector["specific_humidity_kg_kg"]
                .as_f64()
                .expect("humidity");
            let clock = Clock {
                owner: &owner,
                interval: &interval,
                fraction: f,
                initial_heat: 2100. * 0.24 * (270. - TF),
                initial_ice: 0.24,
                initial_age: 0.,
                density_kg_m3: 100.,
                prepared: Some(&prepared),
                solar_prepared: Some(&solar),
            };
            let mut rates = Ledger::default();
            let result = clock.stage_litter_phase(
                &Ledger::default(),
                Segment::Cold {
                    optics: Optics::GenericCold,
                    initial_age: 0.,
                },
                super::LitterBranch::Plateau,
                0.,
                &mut rates,
            );
            assert!(
                matches!(result, Ok(std::ops::ControlFlow::Continue(_))),
                "actual D/C stage: {result:?}"
            );
            assert_eq!(
                rates.snow[0].to_bits(),
                0_f64.to_bits(),
                "frozen zero snow SW"
            );
            assert_eq!(
                rates.litter[0].to_bits(),
                0_f64.to_bits(),
                "frozen zero litter SW"
            );
            let mut owner_rate = [0.; 14];
            owner_rate[0] = rates.water[0] + rates.water[1] - rates.water[2];
            owner_rate[1] = rates.heat();
            owner_rate[2] = super::litter_phase_net_mass(rates);
            owner_rate[3] = super::litter_phase_power(rates);
            for soil in 0..10 {
                owner_rate[4 + soil] =
                    rates.faces[soil] - if soil == 9 { 0. } else { rates.faces[soil + 1] };
            }
            let actual =
                super::phase56_coordinates(owner_rate, rates).map(|value| value / rates.seconds);
            let expected = vector["rates_per_second"].as_array().expect("43 rates");
            assert_eq!(expected.len(), 43);
            for (index, value) in actual.iter().enumerate() {
                let scale = frozen_f64(&stage_reference, &["comparison", "dimensional_support_s"]);
                let tolerance = if matches!(index, 0 | 2 | 14..=19 | 41 | 42) {
                    1e-9
                } else {
                    1e-6
                };
                let expected = expected[index].as_f64().expect("rate");
                assert!(
                    (value - expected).abs() * scale <= tolerance,
                    "stage coordinate {index}"
                );
                if expected.to_bits() == 0_f64.to_bits() {
                    assert_eq!(
                        value.to_bits(),
                        0_f64.to_bits(),
                        "zero stage coordinate {index}"
                    );
                }
                if expected > 0. {
                    assert!(*value > 0., "positive stage coordinate {index}");
                }
                if expected < 0. {
                    assert!(*value < 0., "negative stage coordinate {index}");
                }
            }
            let fields: [fn(&mut Ledger) -> &mut f64; 6] = [
                |q| &mut q.litter_ice_vapor_in,
                |q| &mut q.litter_ice_vapor_out,
                |q| &mut q.litter_ice_vapor_in_energy,
                |q| &mut q.litter_ice_vapor_out_energy,
                |q| &mut q.litter_melt,
                |q| &mut q.litter_freeze,
            ];
            for field in fields {
                let mut original = rates;
                let value = *field(&mut original);
                if value > 0. {
                    let mut omitted = rates;
                    *field(&mut omitted) = 0.;
                    assert!(!rates.agrees(omitted, 1.), "omitted active phase operand");
                    let mut half = Ledger::default().add(rates, 0.5);
                    assert_eq!(
                        field(&mut half).to_bits(),
                        (value * 0.5).to_bits(),
                        "tableau addition carries phase operand"
                    );
                }
            }
            let mut swapped = rates;
            std::mem::swap(
                &mut swapped.litter_ice_vapor_in,
                &mut swapped.litter_ice_vapor_out,
            );
            std::mem::swap(
                &mut swapped.litter_ice_vapor_in_energy,
                &mut swapped.litter_ice_vapor_out_energy,
            );
            assert!(!rates.agrees(swapped, 1.), "ice vapor direction swap");
            let donor = &vector["donor_energy_per_mass"];
            if actual[19] > 0. {
                assert_close(
                    actual[25] / actual[19],
                    donor["out"].as_f64().expect("out donor"),
                );
            }
            if actual[18] > 0. {
                assert_close(
                    actual[24] / actual[18],
                    donor["in"].as_f64().expect("in donor"),
                );
            }
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)] // Keep the atomic stage/controller or complete frozen witness together.
    fn phase56_v6_warm_to_plateau_component_matches_both_arms_through_post_event_history() {
        // This is deliberately a private-component test.  It freezes the v6
        // component input and asks for accepted history, rather than using an
        // old public outcome (which has no custody for this phase history).
        let reference = frozen_json(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261223-native-release-domain-qualification-001/artifacts/reference-phase-v6/result.json"
        ));
        let manifest = &reference["manifest"];
        assert_eq!(
            manifest["thermal"]["sha256"]
                .as_str()
                .expect("reference thermal identity"),
            "a6900d2ef80de17c857dbdeb319e71dac025e1e436c737706b5e26f0af662712"
        );
        let (basis_id, basis_sha, _, _, _, _) =
            super::super::raw_optics::embedded_asset_identities();
        assert_eq!(basis_id, "OPENWEPP_COLD_RAW_BASIS_V1");
        assert_eq!(
            basis_sha,
            "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7"
        );

        let parameters = &manifest["parameters"];
        let parameters = NativeGroundParameters {
            litter_depth_m: frozen_f64(parameters, &["litter_depth_m"]),
            litter_dry_density_kg_m3: frozen_f64(parameters, &["litter_dry_density_kg_m3"]),
            litter_specific_heat_j_kg_k: frozen_f64(parameters, &["litter_specific_heat_j_kg_k"]),
            soil_depth_m: frozen_f64s(parameters, &["soil_depth_m"]),
            soil_porosity: frozen_f64s(parameters, &["soil_porosity"]),
            soil_solid_heat_capacity_j_m3_k: frozen_f64s(
                parameters,
                &["soil_solid_heat_capacity_j_m3_k"],
            ),
            soil_suction_m: frozen_f64s(parameters, &["soil_suction_m"]),
            soil_b: frozen_f64s(parameters, &["soil_b"]),
            soil_solid_k_w_m_k: frozen_f64s(parameters, &["soil_solid_k_w_m_k"]),
            soil_dry_k_w_m_k: frozen_f64s(parameters, &["soil_dry_k_w_m_k"]),
        };
        let seed = frozen_f64s(manifest, &["candidate", "initial_state"]);
        let water = frozen_f64s(manifest, &["candidate", "soil_water_kg_m2"]);
        let state = project_native_ground_seed(
            &parameters,
            &NativeGroundSeed {
                litter_enthalpy: AreaEnergy::try_new(seed[3]).expect("v6 litter H"),
                litter_raw_liquid: AreaMass::try_new(1.8).expect("v6 litter M"),
                litter_raw_ice: AreaMass::try_new(0.).expect("v6 litter I"),
                soil_total_water: water
                    .iter()
                    .copied()
                    .map(|value| AreaMass::try_new(value).expect("v6 soil M"))
                    .collect(),
                soil_enthalpy: seed[4..14]
                    .iter()
                    .copied()
                    .map(|value| AreaEnergy::try_new(value).expect("v6 soil H"))
                    .collect(),
            },
        )
        .expect("v6 warm seed");
        let owner = NativeGroundConsumer::new(parameters, state).expect("v6 warm owner");
        let (_, mut interval, mut snow, _) = generic_cold_fixture();
        let f = 0.04;
        let request = &manifest["request"];
        interval.interval.interval_id = request["interval_id"].as_u64().expect("v6 interval");
        interval.interval.provider_id = request["boundary"]["provider_id"]
            .as_str()
            .expect("v6 provider")
            .into();
        interval.interval.area_id = request["boundary"]["area_id"]
            .as_str()
            .expect("v6 area")
            .into();
        interval.start_time_s = request["start_epoch_s"].as_f64().expect("v6 start");
        interval.boundary.provider_id = interval.interval.provider_id.clone();
        interval.boundary.area_id = interval.interval.area_id.clone();
        interval.duration_s = frozen_f64(manifest, &["clock_duration_s"]);
        let forcing = &request["forcing"];
        interval.forcing.boundary_temperature =
            TemperatureKelvin::try_new(frozen_f64(forcing, &["boundary_temperature_k"]))
                .expect("v6 air");
        interval.forcing.specific_humidity_kg_kg =
            frozen_f64(forcing, &["specific_humidity_kg_kg"]);
        interval.forcing.lw_down_w_m2 = frozen_f64(forcing, &["lw_down_w_m2"]);
        interval.forcing.sw_direct_vis_w_m2 = frozen_f64(forcing, &["sw_direct_vis_w_m2"]);
        interval.forcing.sw_diffuse_vis_w_m2 = frozen_f64(forcing, &["sw_diffuse_vis_w_m2"]);
        interval.forcing.sw_direct_nir_w_m2 = frozen_f64(forcing, &["sw_direct_nir_w_m2"]);
        interval.forcing.sw_diffuse_nir_w_m2 = frozen_f64(forcing, &["sw_diffuse_nir_w_m2"]);
        interval.forcing.rain_kg_m2_s = frozen_f64(forcing, &["rain_kg_m2_s"]);
        interval.forcing.ground_snow_kg_m2 = frozen_f64(forcing, &["ground_snow_kg_m2"]);
        let boundary = &request["boundary"];
        interval.boundary.pressure_pa = frozen_f64(boundary, &["pressure_pa"]);
        interval.boundary.wind_m_s = frozen_f64(boundary, &["wind_m_s"]);
        interval.boundary.reference_height_m = frozen_f64(boundary, &["reference_height_m"]);
        interval.boundary.displacement_m = frozen_f64(boundary, &["displacement_m"]);
        interval.boundary.momentum_roughness_m = frozen_f64(boundary, &["momentum_roughness_m"]);
        interval.boundary.ground_roughness_m = frozen_f64(boundary, &["ground_roughness_m"]);
        interval.boundary.pai = frozen_f64(boundary, &["pai_1"]);
        interval.boundary.vis_albedo = frozen_f64(boundary, &["vis_albedo_1"]);
        interval.boundary.nir_albedo = frozen_f64(boundary, &["nir_albedo_1"]);
        interval.boundary.emissivity = frozen_f64(boundary, &["emissivity_1"]);
        interval.boundary.neutral = boundary["neutral"].as_bool().expect("v6 neutral");
        snow.upper_mass =
            AreaMass::try_new(frozen_f64(manifest, &["candidate", "snow_tile_mass_kg_m2"]))
                .expect("v6 snow M");
        let snow_t = frozen_f64(manifest, &["candidate", "snow_temperature_k"]);
        snow.upper_enthalpy =
            AreaEnergy::try_new(2100. * snow.upper_mass.as_kg_m2() * (snow_t - TF))
                .expect("v6 snow H");
        snow.layer.settle_day_count = 0.;
        let prepared = crate::ColdThermalPrepared::from_actual_longwave(
            ColdRawBasis::embedded().expect("v6 raw basis"),
            f,
            interval.forcing.lw_down_w_m2,
        )
        .expect("v6 prepared longwave");
        let solar = generic_cold_solar(f);
        let clock = Clock {
            owner: &owner,
            interval: &interval,
            fraction: f,
            initial_heat: snow.upper_enthalpy.as_j_m2(),
            initial_ice: snow.upper_mass.as_kg_m2(),
            initial_age: 0.,
            density_kg_m3: 100.,
            prepared: Some(&prepared),
            solar_prepared: Some(&solar),
        };

        // Proposed private result API: this evaluator owns the complete
        // accepted component history and never constructs GenericColdOutcome.
        let result = clock
            .resolved_litter_phase_component(900.)
            .expect("v6 accepted private component");

        let mass_coordinate = |index| matches!(index, 0 | 2 | 14..=19 | 41 | 42);
        let assert_endpoint = |actual: &[f64; 43], expected: &serde_json::Value, label: &str| {
            let expected = expected.as_array().expect("frozen 43-coordinate endpoint");
            assert_eq!(expected.len(), 43, "{label} reference layout");
            for (index, value) in actual.iter().enumerate() {
                let tolerance = if mass_coordinate(index) { 1e-9 } else { 1e-6 };
                assert!(
                    (*value - expected[index].as_f64().expect("frozen coordinate")).abs()
                        <= tolerance,
                    "{label} coordinate {index}"
                );
            }
        };
        macro_rules! assert_interval_closure {
            ($interval:expr) => {{
                let interval = $interval;
                let start = &interval.start_owner;
                let end = &interval.end_owner;
                let ledger = &interval.ledger;
                let close_mass = |left: f64, right: f64, label: &str| {
                    assert!((left - right).abs() <= 1e-9, "{label}");
                };
                let close_energy = |left: f64, right: f64, label: &str| {
                    assert!((left - right).abs() <= 1e-6, "{label}");
                };
                close_mass(end[0] - start[0], ledger[14] - ledger[15], "snow mass");
                close_mass(
                    end[2] - start[2],
                    ledger[16] - ledger[17] + ledger[18] - ledger[19],
                    "litter mass",
                );
                close_mass(
                    end[2] - start[2] - (ledger[16] - ledger[17]),
                    ledger[18] - ledger[19],
                    "litter total vapor split",
                );
                let liquid = |mass: f64, enthalpy: f64| {
                    assert!(mass > 0. && enthalpy > 0., "supported litter inventory");
                    if enthalpy > LF * mass {
                        mass
                    } else {
                        enthalpy / LF
                    }
                };
                let start_liquid = liquid(start[2], start[3]);
                let end_liquid = liquid(end[2], end[3]);
                let start_ice = start[2] - start_liquid;
                let end_ice = end[2] - end_liquid;
                close_mass(
                    end_liquid - start_liquid,
                    ledger[16] - ledger[17] + ledger[41] - ledger[42],
                    "litter liquid",
                );
                close_mass(
                    end_ice - start_ice,
                    ledger[18] - ledger[19] - ledger[41] + ledger[42],
                    "litter ice",
                );
                close_energy(
                    end[1] - start[1],
                    ledger[26] + ledger[28] + ledger[20] - ledger[21] + ledger[30],
                    "snow energy",
                );
                close_energy(
                    end[3] - start[3],
                    ledger[27] + ledger[29] + ledger[22] - ledger[23] + ledger[24]
                        - ledger[25]
                        - ledger[30]
                        - ledger[31],
                    "litter energy",
                );
                for soil in 0..10 {
                    let outgoing = if soil == 9 { 0. } else { ledger[32 + soil] };
                    close_energy(
                        end[4 + soil] - start[4 + soil],
                        ledger[31 + soil] - outgoing,
                        "soil face closure",
                    );
                }
                close_energy(
                    (end[1] - start[1])
                        + (end[3] - start[3])
                        + (4..14).map(|soil| end[soil] - start[soil]).sum::<f64>(),
                    ledger[20] - ledger[21] + ledger[22] - ledger[23] + ledger[24] - ledger[25]
                        + ledger[26]
                        + ledger[27]
                        + ledger[28]
                        + ledger[29],
                    "whole column energy",
                );
                assert_eq!(
                    interval.snow_shortwave_j_m2.to_bits(),
                    0_f64.to_bits(),
                    "zero snow SW"
                );
                assert_eq!(
                    interval.litter_shortwave_j_m2.to_bits(),
                    0_f64.to_bits(),
                    "zero litter SW"
                );
            }};
        }

        for arm in reference["arms"].as_array().expect("two frozen arms") {
            assert!(
                (result.event.elapsed_s - arm["event_s"].as_f64().expect("event s")).abs() <= 1e-6
            );
            assert!(
                (result.observation.elapsed_s - arm["post_end_s"].as_f64().expect("post s")).abs()
                    <= 1e-6
            );
            assert_endpoint(&result.event.coordinates, &arm["event_state"], "event");
            assert_endpoint(
                &result.observation.coordinates,
                &arm["post_state"],
                "observation",
            );
        }
        assert_eq!(
            result.event.gross_frost_kg_m2.to_bits(),
            0_f64.to_bits(),
            "event frost"
        );
        assert_eq!(
            result.observation.gross_frost_kg_m2.to_bits(),
            0_f64.to_bits(),
            "observation frost"
        );
        assert!((result.event.mean_age_days - result.event.elapsed_s / 86_400.).abs() <= 1e-9);
        assert!(
            (result.observation.mean_age_days - result.observation.elapsed_s / 86_400.).abs()
                <= 1e-9
        );
        assert_eq!(
            result.event.coordinates[42].to_bits(),
            0_f64.to_bits(),
            "warm prefix freeze"
        );
        assert_eq!(
            result.event.coordinates[41].to_bits(),
            0_f64.to_bits(),
            "warm prefix melt"
        );
        assert!(result.post_event.ledger[42] > 0., "positive plateau freeze");
        assert_interval_closure!(&result.prefix);
        assert_interval_closure!(&result.post_event);
        assert_interval_closure!(&result.whole);
        let before = owner.state.clone();
        assert_eq!(result.validate_publication(), Ok(()));
        assert_eq!(
            owner.state, before,
            "accepted history hold leaves owner unchanged"
        );
        for index in [15, 17, 21, 23, 27, 29, 30, 31, 42] {
            let mut omitted = result.post_event.clone();
            assert!(
                omitted.ledger[index].abs()
                    > if matches!(index, 15 | 17 | 42) {
                        1e-9
                    } else {
                        1e-6
                    }
            );
            omitted.ledger[index] = 0.;
            assert!(
                omitted.validate_closure().is_err(),
                "omitted directional/phase operand {index}"
            );
        }
        let mut swapped = result.post_event.clone();
        swapped.ledger.swap(41, 42);
        assert!(swapped.validate_closure().is_err(), "melt/freeze swap");
        let mut incoming = Ledger::default();
        incoming.litter[2] =
            LF * owner.state.litter.total_water.as_kg_m2() - owner.state.litter.enthalpy.as_j_m2();
        let mut rates = Ledger {
            seconds: 42.,
            ..Ledger::default()
        };
        let suspicion = clock.stage(
            &incoming,
            Segment::Cold {
                optics: Optics::GenericCold,
                initial_age: 0.,
            },
            0.,
            &mut rates,
        );
        assert!(
            matches!(
                suspicion,
                Ok(std::ops::ControlFlow::Break(
                    super::StageBoundary::LitterWarm
                ))
            ),
            "named litter suspicion: {suspicion:?}"
        );
        assert_eq!(
            rates.seconds.to_bits(),
            42_f64.to_bits(),
            "rejected stage has no rate publication"
        );
        assert_eq!(owner.state, before);
        let mut both = incoming;
        both.snow[2] = -clock.initial_heat;
        let competition = clock.stage(
            &both,
            Segment::Cold {
                optics: Optics::GenericCold,
                initial_age: 0.,
            },
            0.,
            &mut Ledger::default(),
        );
        assert!(
            matches!(
                competition,
                Ok(std::ops::ControlFlow::Break(
                    super::StageBoundary::CompetingLitter
                ))
            ),
            "both predicates must be retained: {competition:?}"
        );
        let segment = Segment::Cold {
            optics: Optics::GenericCold,
            initial_age: 0.,
        };
        let context = super::LitterController {
            frame: super::LitterFrame::WarmChart { g_anchor: 0. },
            chart_entered: true,
            enter_on_suspicion: false,
            event: None,
            event_h: None,
            lower_event: None,
            lower_event_h: None,
            stop_s: 1800.,
            observation_after_event_s: None,
            observation_after_lower_s: None,
            lower_chart_entry: None,
        };
        for anchor in [0., -1., f64::NAN, f64::INFINITY] {
            let mode = super::LitterController {
                frame: super::LitterFrame::WarmChart { g_anchor: anchor },
                ..context
            };
            assert!(
                clock
                    .controller_phase_stage(
                        &Ledger::default(),
                        segment,
                        mode,
                        0.,
                        &mut Ledger::default()
                    )
                    .is_err(),
                "invalid chart anchor {anchor}"
            );
        }
        for derivative in [0., -0., 1., f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(
                super::litter_chart_time_scale(1., derivative).is_err(),
                "tangent/reverse/nonfinite derivative"
            );
        }
        assert!(
            super::litter_chart_time_scale(f64::MAX, -f64::MIN_POSITIVE).is_err(),
            "overflow chain rule"
        );
        assert!(
            super::litter_chart_time_scale(f64::from_bits(1), -f64::MAX).is_err(),
            "zero progress chain rule"
        );
        let anchor =
            owner.state.litter.enthalpy.as_j_m2() - LF * owner.state.litter.total_water.as_kg_m2();
        let mode = super::LitterController {
            frame: super::LitterFrame::WarmChart { g_anchor: anchor },
            ..context
        };
        for coordinate in [-0.1, 1.1, f64::NAN] {
            assert!(
                clock
                    .controller_phase_stage(
                        &Ledger::default(),
                        segment,
                        mode,
                        coordinate,
                        &mut Ledger::default()
                    )
                    .is_err(),
                "chart coordinate {coordinate}"
            );
        }
        let late = Ledger {
            seconds: 1800. + 1.,
            ..Ledger::default()
        };
        assert!(matches!(
            clock.controller_phase_stage(&late, segment, mode, 0., &mut Ledger::default()),
            Ok(std::ops::ControlFlow::Break(
                super::StageBoundary::ClockSupport
            ))
        ));
        let mut competing = Ledger::default();
        competing.snow[2] = -clock.initial_heat;
        assert_eq!(
            clock.controller_phase_stage(&competing, segment, mode, 0., &mut Ledger::default()),
            Err(Error::Unsupported("resolved litter competing boundary"))
        );
        let mut bad = Ledger::default();
        bad.litter[0] = f64::NAN;
        assert!(
            clock
                .controller_phase_stage(&bad, segment, mode, 0., &mut Ledger::default())
                .is_err()
        );
        let mut reverse_request = interval.clone();
        reverse_request.forcing.boundary_temperature =
            TemperatureKelvin::try_new(290.).expect("reverse air");
        reverse_request.forcing.specific_humidity_kg_kg = 0.01;
        let reverse_clock = Clock {
            interval: &reverse_request,
            ..clock
        };
        assert_eq!(
            reverse_clock.controller_phase_stage(
                &Ledger::default(),
                segment,
                mode,
                0.,
                &mut Ledger::default()
            ),
            Err(Error::Unsupported("resolved litter directed event"))
        );
        // The inherited dyadic physical-time tableau allocates exactly its
        // original-clock support; switching to the chart cannot renew it.
        for exponent in [16, 20, 24] {
            let dx = 2_f64.powi(-exponent);
            let mut whole = Ledger::default();
            let mut first = Ledger::default();
            let mut last = Ledger::default();
            assert!(matches!(
                clock.rk4(&Ledger::default(), segment, 0., dx, &mut whole),
                Ok(Some(std::ops::ControlFlow::Continue(())))
            ));
            assert!(matches!(
                clock.rk4(&Ledger::default(), segment, 0., dx / 2., &mut first),
                Ok(Some(std::ops::ControlFlow::Continue(())))
            ));
            assert!(matches!(
                clock.rk4(&first, segment, dx / 2., dx / 2., &mut last),
                Ok(Some(std::ops::ControlFlow::Continue(())))
            ));
            assert_eq!((whole.seconds / 1800.).to_bits(), dx.to_bits());
            assert_eq!(
                ((first.seconds + last.seconds) / 1800.).to_bits(),
                dx.to_bits()
            );
        }
        assert!(
            clock
                .litter_warm_suspicion(&incoming)
                .expect("weighted candidate predicate")
        );
        {
            let _cap = super::GenericColdStageCapOverride::new(1e-12);
            let mut counts = Counts::default();
            let failure = clock.integrate_outcome(segment, &Ledger::default(), &mut counts);
            assert!(matches!(
                failure,
                Err(Error::Numerical("resolved time support"))
            ));
            assert_eq!(
                counts.accepted, 0,
                "discarded half probes are not accepted prefixes"
            );
            assert!(counts.rejected > 0 && counts.rejected <= 65);
            assert_eq!(owner.state, before);
        }
        let mut coarse = Ledger {
            seconds: 0.001,
            ..Ledger::default()
        };
        let w = coarse.seconds / 1800.;
        let mut fine = coarse;
        fine.litter_ice_vapor_in_energy = 2. * w * 1e-6;
        assert!(!super::litter_phase_agrees(
            fine,
            coarse,
            super::LitterFrame::PlateauTime {
                enthalpy_offset: 0.
            },
            0.,
            0.001,
            w
        ));
        assert!(
            super::litter_phase_agrees(
                fine,
                coarse,
                super::LitterFrame::PlateauTime {
                    enthalpy_offset: 0.
                },
                0.,
                0.001,
                1.
            ),
            "renewed-budget negative control"
        );
        coarse.litter_ice_vapor_in_energy = f64::NAN;
        assert!(!fine.agrees(coarse, 1.));
        {
            let _cap = super::GenericColdStageCapOverride::new(0.125);
            let refined = clock
                .resolved_litter_phase_component(900.)
                .expect("subdivided production entrance");
            for arm in reference["arms"].as_array().expect("two frozen arms") {
                assert!(
                    (refined.event.elapsed_s - arm["event_s"].as_f64().expect("event")).abs()
                        <= 1e-6
                );
                assert!(
                    (refined.observation.elapsed_s
                        - arm["post_end_s"].as_f64().expect("observation"))
                    .abs()
                        <= 1e-6
                );
                assert_endpoint(
                    &refined.event.coordinates,
                    &arm["event_state"],
                    "subdivided event",
                );
                assert_endpoint(
                    &refined.observation.coordinates,
                    &arm["post_state"],
                    "subdivided observation",
                );
            }
            assert_interval_closure!(&refined.prefix);
            assert_interval_closure!(&refined.post_event);
            assert_interval_closure!(&refined.whole);
            assert_eq!(refined.validate_publication(), Ok(()));
        }
        // Actual accepted event, zero continuation at an imposed observation
        // horizon: this exercises completion/publication custody, not a claim
        // that the frozen physical event occurred at the original 1800s end.
        let mut zero_context = super::LitterController {
            frame: result.frame,
            chart_entered: true,
            enter_on_suspicion: false,
            event: Some(result.accepted_prefix),
            event_h: Some(result.event_state.litter.enthalpy.as_j_m2()),
            lower_event: None,
            lower_event_h: None,
            stop_s: result.event.elapsed_s,
            observation_after_event_s: None,
            observation_after_lower_s: None,
            lower_chart_entry: None,
        };
        let mut counts = Counts::default();
        let zero = clock
            .integrate_outcome_controlled(
                segment,
                &result.accepted_prefix,
                &mut counts,
                Some(&mut zero_context),
            )
            .expect("zero continuation");
        let super::IntegrateOutcome::Complete(end) = zero else {
            panic!("zero continuation completed")
        };
        let zero = clock
            .litter_phase_result(end, zero_context)
            .expect("retained event custody");
        assert_eq!(counts.accepted, 0);
        assert_eq!(counts.rejected, 0);
        assert!(zero.post_event.ledger.iter().all(|v| *v == 0.));
        assert_eq!(zero.validate_publication(), Ok(()));
        assert_eq!(owner.state, before);
        // Control-response evidence only; inject a named suspicion, never
        // rates or accepted history, through the real bounded controller.
        {
            let _fault = super::PersistentLitterSuspicion::new();
            let mut context = super::LitterController {
                frame: super::LitterFrame::WarmTime,
                chart_entered: false,
                enter_on_suspicion: true,
                event: None,
                event_h: None,
                lower_event: None,
                lower_event_h: None,
                stop_s: 1800.,
                observation_after_event_s: None,
                observation_after_lower_s: None,
                lower_chart_entry: None,
            };
            let prefix = Ledger::default();
            let before_owner = owner.clone();
            let mut counts = Counts::default();
            let outcome = clock.integrate_outcome_controlled(
                segment,
                &prefix,
                &mut counts,
                Some(&mut context),
            );
            assert!(matches!(
                outcome,
                Err(Error::Unsupported("resolved litter competing boundary"))
            ));
            assert_eq!(counts.rejected, 65);
            assert_eq!(counts.accepted, 0);
            assert_eq!(prefix.seconds.to_bits(), 0_f64.to_bits());
            assert!(
                super::phase56_ledger_coordinates(prefix)
                    .iter()
                    .all(|v| *v == 0.)
            );
            assert_eq!(owner, before_owner);
            assert!(matches!(context.frame, super::LitterFrame::WarmTime));
            assert!(!context.chart_entered && context.enter_on_suspicion);
            assert!(context.event.is_none() && context.event_h.is_none());
            assert_eq!(context.stop_s.to_bits(), 1800_f64.to_bits());
            assert!(context.observation_after_event_s.is_none());
        }
        assert!(
            !super::PERSISTENT_LITTER_SUSPICION.with(std::cell::Cell::get),
            "fault injection restored"
        );
        // Predeclared actual-forcing chronology guards. These are separate
        // physical witnesses, not alterations of the retained v6 comparison.
        for (name, snow_h, litter_gap, snow_first, snow_power, litter_gdot) in [
            (
                "snow-first",
                -0.01,
                100.,
                true,
                0.643_142_262_755_752_5,
                -47.494_994_961_922_28,
            ),
            (
                "litter-first",
                -10.,
                0.01,
                false,
                0.696_674_699_527_281_8,
                -46.366_580_212_625_3,
            ),
        ] {
            let mut guarded_owner = owner.clone();
            let total = guarded_owner.state.litter.total_water.as_kg_m2();
            let h = LF * total + litter_gap;
            let (temperature, liquid, ice) =
                super::litter_inverse(h, total, 0., &guarded_owner.parameters)
                    .expect("guard litter inverse");
            guarded_owner.state.litter.enthalpy = AreaEnergy::try_new(h).expect("guard H");
            guarded_owner.state.litter.temperature =
                TemperatureKelvin::try_new(temperature).expect("guard T");
            guarded_owner.state.litter.liquid = AreaMass::try_new(liquid).expect("guard W");
            guarded_owner.state.litter.ice = AreaMass::try_new(ice).expect("guard I");
            guarded_owner
                .state
                .validate(&guarded_owner.parameters)
                .expect("guard owner");
            let mut guarded_request = interval.clone();
            guarded_request.forcing.lw_down_w_m2 = 400.;
            guarded_request.forcing.boundary_temperature =
                TemperatureKelvin::try_new(272.).expect("independent guard air");
            guarded_request.forcing.specific_humidity_kg_kg = 0.0042;
            let guarded_thermal = crate::ColdThermalPrepared::from_actual_longwave(
                ColdRawBasis::embedded().expect("guard raw basis"),
                f,
                400.,
            )
            .expect("guard thermal");
            let guarded_clock = Clock {
                owner: &guarded_owner,
                interval: &guarded_request,
                initial_heat: snow_h,
                prepared: Some(&guarded_thermal),
                ..clock
            };
            let mut initial_rates = Ledger::default();
            assert!(matches!(
                guarded_clock.stage(&Ledger::default(), segment, 0., &mut initial_rates),
                Ok(std::ops::ControlFlow::Continue(_))
            ));
            assert!(initial_rates.heat() > 0., "{name} actual snow warming");
            assert!(
                super::litter_phase_power(initial_rates)
                    - LF * super::litter_phase_net_mass(initial_rates)
                    < 0.,
                "{name} actual litter cooling"
            );
            assert!(
                (initial_rates.heat() / initial_rates.seconds - snow_power).abs() <= 1e-6,
                "{name} independent snow power"
            );
            assert!(
                ((super::litter_phase_power(initial_rates)
                    - LF * super::litter_phase_net_mass(initial_rates))
                    / initial_rates.seconds
                    - litter_gdot)
                    .abs()
                    <= 1e-6,
                "{name} independent litter rate"
            );
            let guarded_before = guarded_owner.clone();
            let mut context = super::LitterController {
                frame: super::LitterFrame::WarmTime,
                chart_entered: false,
                enter_on_suspicion: true,
                event: None,
                event_h: None,
                lower_event: None,
                lower_event_h: None,
                stop_s: 1800.,
                observation_after_event_s: None,
                observation_after_lower_s: None,
                lower_chart_entry: None,
            };
            let mut counts = Counts::default();
            let outcome = guarded_clock.integrate_outcome_controlled(
                segment,
                &Ledger::default(),
                &mut counts,
                Some(&mut context),
            );
            if snow_first {
                assert!(
                    matches!(outcome, Ok(super::IntegrateOutcome::ColdCrossing(_))),
                    "snow-first named dispatch"
                );
                assert!(!context.chart_entered && context.event.is_none());
            } else {
                assert!(
                    matches!(
                        outcome,
                        Err(Error::Unsupported("resolved litter competing boundary"))
                    ),
                    "litter-first competing hold"
                );
                assert!(
                    context.chart_entered && context.event.is_some(),
                    "litter accepted before snow"
                );
            }
            assert_eq!(guarded_owner, guarded_before, "{name} immutable owner");
        }
    }

    /// NG40's independently reconstructed, already-isothermal vapor-arm fixture.
    ///
    /// The literals are the `zero`, `cap_s=3` row of
    /// `artifacts/physical-matrix-design/physical-arms-results.json`.  The
    /// fixture construction is kept here (rather than reading that report at
    /// test time) so this exercises the ordinary `GenericCold` seam with a
    /// physical state, not report construction.
    fn ng40_isothermal_vapor_fixture(
        specific_humidity_kg_kg: f64,
    ) -> (
        NativeGroundConsumer,
        NativeGroundRunRequest,
        NativeGroundDrySnow,
        f64,
    ) {
        let (mut owner, mut interval, mut snow, _) = generic_cold_fixture();
        let fraction = 0.016_f64.tanh();
        snow.upper_enthalpy = AreaEnergy::try_new(0.).expect("isothermal snow H");
        // The protocol's declared parameter vector, from the source control
        // consumed by `inverse_boundary.py`; it is intentionally not the RME
        // analysis column used by `generic_cold_fixture`.
        owner.parameters = NativeGroundParameters {
            litter_depth_m: 0.02,
            litter_dry_density_kg_m3: 100.,
            litter_specific_heat_j_kg_k: 1000.,
            soil_depth_m: vec![0.2; 10],
            soil_porosity: vec![0.45; 10],
            soil_solid_heat_capacity_j_m3_k: vec![2_000_000.; 10],
            soil_suction_m: vec![0.1; 10],
            soil_b: vec![4.; 10],
            soil_solid_k_w_m_k: vec![2.; 10],
            soil_dry_k_w_m_k: vec![0.2; 10],
        };

        interval.interval.interval_id = 48;
        interval.start_time_s = 169_200.;
        interval.duration_s = 1800.;
        interval.forcing = NativeGroundForcing {
            boundary_temperature: TemperatureKelvin::try_new(274.).expect("air"),
            specific_humidity_kg_kg,
            sw_direct_vis_w_m2: 0.,
            sw_diffuse_vis_w_m2: 0.,
            sw_direct_nir_w_m2: 0.,
            sw_diffuse_nir_w_m2: 0.,
            lw_down_w_m2: 330.,
            rain_kg_m2_s: 0.,
            ground_snow_kg_m2: 0.,
            terminal_packet: false,
        };
        interval.boundary = NativeGroundBoundary {
            provider_id: "provider".into(),
            area_id: "area".into(),
            pai: 0.,
            canopy_provider_id: None,
            pressure_pa: 90_000.,
            wind_m_s: 0.2,
            reference_height_m: 2.,
            displacement_m: 0.,
            momentum_roughness_m: 0.01,
            ground_roughness_m: 0.01,
            vis_albedo: 0.1,
            nir_albedo: 0.18,
            emissivity: 0.96,
            neutral: true,
        };
        owner.state.litter = NativeGroundLitter {
            total_water: AreaMass::try_new(0.).expect("litter water"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: AreaMass::try_new(0.).expect("litter liquid"),
            ice: AreaMass::try_new(0.).expect("litter ice"),
            enthalpy: AreaEnergy::try_new(3_300.000_000_000_068).expect("litter H"),
            temperature: TemperatureKelvin::try_new(274.8).expect("litter T"),
        };
        owner.state.soil = (0..10)
            .map(|_| NativeGroundSoilLayer {
                total_water: AreaMass::try_new(50.).expect("soil water"),
                enthalpy: AreaEnergy::try_new(19_631_665.000_000_01).expect("soil H"),
                temperature: TemperatureKelvin::try_new(280.).expect("soil T"),
            })
            .collect();
        (owner, interval, snow, fraction)
    }

    fn assert_ng40_oracle_absolute(label: &str, actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "{label}: actual={actual:.17e}, expected={expected:.17e}, tolerance={tolerance:.17e}"
        );
    }

    const NG40_PHYSICAL_VAPOR_ARMS: [(&str, f64, [f64; 46]); 3] = [
        (
            "outward",
            0.003_809_912_007_849_243,
            [
                0.157_126_021_836_368_95,
                0.,
                4_534.606_412_235_903,
                19_610_364.682_473_935,
                19_631_466.671_977_28,
                19_631_663.764_162_59,
                19_631_664.994_215_68,
                19_631_664.999_978_337,
                19_631_664.999_999_944,
                19_631_665.000_000_01,
                19_631_665.000_000_01,
                19_631_665.000_000_01,
                19_631_665.000_000_01,
                0.,
                0.,
                0.,
                0.,
                636.126_049_027_242_4,
                10_069.966_623_779_464,
                18.871_017_114_545_594,
                -30_963.614_677_368_783,
                327.257_819_845_044_8,
                -21_499.887_192_302_678,
                -199.569_666_224_958_64,
                -1.241_643_494_478_361_2,
                -0.005_806_074_013_220_058,
                -0.000_021_742_322_360_298_51,
                -0.000_000_067_883_963_365_751_25,
                -0.000_000_000_158_690_214_695_109_8,
                0.,
                0.,
                0.,
                0.003_273_458_788_257_693,
                0.,
                0.,
                0.,
                0.000_009_394_550_419_636_444,
                0.002_873_978_163_631_044,
                0.002_864_583_613_211_426_5,
                0.,
                26.629_792_619_501_554,
                0.002_864_583_613_211_426_5,
                0.,
                0.,
                0.,
                0.,
            ],
        ),
        (
            "zero",
            0.004_235_030_585_976_26,
            [
                0.157_055_523_744_394_63,
                0.,
                4_561.830_127_981_811,
                19_610_364.622_442_782,
                19_631_466.671_463_158,
                19_631_663.764_159_583,
                19_631_664.994_215_667,
                19_631_664.999_978_337,
                19_631_664.999_999_944,
                19_631_665.000_000_01,
                19_631_665.000_000_01,
                19_631_665.000_000_01,
                19_631_665.000_000_01,
                0.,
                0.,
                0.,
                0.,
                636.124_388_667_947_4,
                10_070.071_338_404_052,
                18.871_017_114_545_644,
                -30_963.184_356_805_363,
                327.281_873_087_917_75,
                -21_499.947_740_600_72,
                -199.570_183_369_866_36,
                -1.241_646_517_063_171_6,
                -0.005_806_087_400_161_958,
                -0.000_021_742_370_565_655_2,
                -0.000_000_067_883_715_749_564_2,
                -0.000_000_000_158_726_315_921_134_43,
                0.,
                0.,
                0.,
                0.003_271_990_078_008_225,
                0.,
                0.,
                0.,
                0.,
                0.002_944_476_255_606_776_3,
                0.002_944_476_255_606_776_3,
                0.,
                0.,
                0.002_944_476_255_606_776_3,
                0.,
                0.,
                0.,
                0.,
            ],
        ),
        (
            "inward",
            0.004_658_533_644_573_886,
            [
                0.156_985_249_478_280_96,
                0.,
                4_588.965_399_361_989,
                19_610_364.562_606_834,
                19_631_466.670_950_71,
                19_631_663.764_156_584,
                19_631_664.994_215_652,
                19_631_664.999_978_337,
                19_631_664.999_999_944,
                19_631_665.000_000_01,
                19_631_665.000_000_01,
                19_631_665.000_000_01,
                19_631_665.000_000_01,
                0.,
                0.,
                0.,
                0.,
                636.122_733_709_520_3,
                10_070.175_712_409_99,
                18.871_017_114_545_676,
                -30_962.755_435_940_01,
                327.305_855_389_160_7,
                -21_500.008_092_007_454,
                -199.570_698_830_712_67,
                -1.241_649_529_737_916_6,
                -0.005_806_100_772_596_514,
                -0.000_021_742_424_858_039_91,
                -0.000_000_067_883_950_876_075_75,
                -0.000_000_000_158_713_737_118_794_27,
                0.,
                0.,
                0.,
                0.003_270_526_030_797_508,
                0.,
                0.,
                0.000_009_358_849_604_725_873,
                0.,
                0.003_014_750_521_719_293,
                0.003_024_109_371_324_036,
                26.543_280_060_470_664,
                0.,
                0.003_024_109_371_324_036,
                0.,
                0.,
                0.,
                0.,
            ],
        ),
    ];

    macro_rules! assert_ng40_physical_arm_vector {
        ($name:expr, $state:expr, $ice:expr, $heat:expr, $report:expr, $expected:expr $(,)?) => {{
        let name = $name;
        let state = $state;
        let ice = $ice;
        let heat = $heat;
        let report = $report;
        let expected = $expected;
let actual = [
    ice,
    heat,
    state.litter.enthalpy.as_j_m2(),
    state.soil[0].enthalpy.as_j_m2(),
    state.soil[1].enthalpy.as_j_m2(),
    state.soil[2].enthalpy.as_j_m2(),
    state.soil[3].enthalpy.as_j_m2(),
    state.soil[4].enthalpy.as_j_m2(),
    state.soil[5].enthalpy.as_j_m2(),
    state.soil[6].enthalpy.as_j_m2(),
    state.soil[7].enthalpy.as_j_m2(),
    state.soil[8].enthalpy.as_j_m2(),
    state.soil[9].enthalpy.as_j_m2(),
    report.frost_kg_m2,
    report.sublimation_kg_m2,
    report.frost_vapor_in_j_m2,
    report.sublimation_vapor_out_j_m2,
    report.snow_lw_j_m2,
    report.litter_lw_j_m2,
    report.snow_sensible_j_m2,
    report.litter_sensible_j_m2,
    report.litter_to_snow_j_m2,
    report.soil_faces_j_m2[0],
    report.soil_faces_j_m2[1],
    report.soil_faces_j_m2[2],
    report.soil_faces_j_m2[3],
    report.soil_faces_j_m2[4],
    report.soil_faces_j_m2[5],
    report.soil_faces_j_m2[6],
    report.soil_faces_j_m2[7],
    report.soil_faces_j_m2[8],
    report.soil_faces_j_m2[9],
    report.post_age_days * ice,
    report.snow_sw_j_m2,
    report.litter_sw_j_m2,
    report.condensation_kg_m2,
    report.evaporation_kg_m2,
    report.melt_kg_m2,
    report.drainage_kg_m2,
    report.condensation_vapor_in_j_m2,
    report.evaporation_vapor_out_j_m2,
    state.litter.total_water.as_kg_m2(),
    report.litter_condensation_kg_m2,
    report.litter_evaporation_kg_m2,
    report.litter_condensation_energy_j_m2,
    report.litter_evaporation_energy_j_m2,
];
let mut maximum_mass_difference = 0_f64;
let mut maximum_energy_difference = 0_f64;
for (index, (actual, expected)) in actual.iter().zip(expected).enumerate() {
    let tolerance: f64 = if matches!(index, 1..=12 | 15..=31 | 33 | 34 | 39 | 40 | 44 | 45)
    {
        1e-6
    } else {
        1e-9
    };
    let difference = (*actual - expected).abs();
    if tolerance.to_bits() == 1e-6_f64.to_bits() {
        maximum_energy_difference = maximum_energy_difference.max(difference);
    } else {
        maximum_mass_difference = maximum_mass_difference.max(difference);
    }
    assert_ng40_oracle_absolute(
        &format!("{name}: final[{index}]"),
        *actual,
        expected,
        tolerance,
    );
}
assert_ng40_oracle_absolute(
    &format!("{name}: litter liquid"),
    state.litter.liquid.as_kg_m2(),
    expected[41],
    1e-9,
);
let litter_temperature =
    TF + (expected[2] - LF * expected[41]) / (2000. + 4218. * expected[41]);
assert_ng40_oracle_absolute(
    &format!("{name}: litter T"),
    state.litter.temperature.as_kelvin(),
    litter_temperature,
    1e-9,
);
let mut maximum_temperature_difference =
    (state.litter.temperature.as_kelvin() - litter_temperature).abs();
for (index, soil) in state.soil.iter().enumerate() {
    assert_ng40_oracle_absolute(
        &format!("{name}: soil {index} water"),
        soil.total_water.as_kg_m2(),
        50.,
        1e-9,
    );
    let temperature = TF + (expected[3 + index] - LF * 50.) / (220_000. + 4218. * 50.);
    let difference = (soil.temperature.as_kelvin() - temperature).abs();
    maximum_temperature_difference = maximum_temperature_difference.max(difference);
    assert_ng40_oracle_absolute(
        &format!("{name}: soil {index} T"),
        soil.temperature.as_kelvin(),
        temperature,
        1e-9,
    );
}
assert_ng40_oracle_absolute(
    &format!("{name}: phase mass identity"),
    report.melt_kg_m2 + report.condensation_kg_m2
        - report.evaporation_kg_m2
        - report.drainage_kg_m2,
    0.,
    1e-9,
);
println!(
    "{name}: max_abs_mass={maximum_mass_difference:.17e} kg_m2 max_abs_energy={maximum_energy_difference:.17e} J_m2 max_abs_temperature={maximum_temperature_difference:.17e} K"
);
    }};
}

    #[test]
    fn ng40_physical_isothermal_vapor_arms_match_independent_oracle() {
        // Independent rows are `case in {outward,zero,inward}`, `cap_s=3` in
        // physical-arms-results.json.  Each result is a 46-coordinate final
        // vector as mapped by ng40-physical-arm-full-vector-map-20261217.json.
        let arms = NG40_PHYSICAL_VAPOR_ARMS;
        for (name, humidity, expected) in arms {
            let (owner, interval, snow, fraction) = ng40_isothermal_vapor_fixture(humidity);
            let prepared = crate::ColdThermalPrepared::from_actual_longwave(
                ColdRawBasis::embedded().expect("basis"),
                fraction,
                interval.forcing.lw_down_w_m2,
            )
            .expect("prepared actual longwave");
            let solar = generic_cold_solar(fraction);
            let owner_before = owner.clone();
            let snow_before = snow.clone();
            let (state, ice, heat, outcome) =
                super::generic_cold_clock(&owner, &interval, &snow, fraction, &prepared, &solar)
                    .unwrap_or_else(|error| panic!("{name} NG40 isothermal clock: {error:?}"));
            let super::GenericColdOutcome::Phase(report) = outcome else {
                panic!("{name}: already-isothermal arm must enter phase continuation")
            };
            assert_eq!(owner, owner_before, "{name}: component seam owner mutation");
            assert_eq!(snow, snow_before, "{name}: component seam snow mutation");
            assert_eq!(
                report.prefix_elapsed_s.to_bits(),
                0_f64.to_bits(),
                "{name}: prefix"
            );
            assert_eq!(
                report.onset_elapsed_s.to_bits(),
                0_f64.to_bits(),
                "{name}: onset"
            );
            assert_eq!(
                report.remainder_elapsed_s.to_bits(),
                1800_f64.to_bits(),
                "{name}: remainder"
            );
            assert_eq!(state.soil.len(), 10, "{name}: soil cardinality");
            assert_eq!(report.soil_faces_j_m2.len(), 10, "{name}: face cardinality");
            assert_eq!(
                state.litter.capacity_state,
                NativeGroundCapacityState::Free,
                "{name}: litter capacity"
            );
            assert_eq!(
                state.litter.ice.as_kg_m2().to_bits(),
                0_f64.to_bits(),
                "{name}: litter ice"
            );
            assert_ng40_oracle_absolute(
                &format!("{name}: drainage enthalpy"),
                report.drainage_enthalpy_j_m2,
                LF * report.drainage_kg_m2,
                1e-6,
            );
            assert_ng40_oracle_absolute(
                &format!("{name}: phase heat"),
                report.phase_heat_j_m2,
                LF * report.melt_kg_m2,
                1e-6,
            );
            assert_ng40_oracle_absolute(
                &format!("{name}: report post phase mass"),
                report.post_phase_mass_kg_m2,
                ice,
                1e-9,
            );
            assert_ng40_oracle_absolute(
                &format!("{name}: report post phase oracle ice"),
                report.post_phase_mass_kg_m2,
                expected[0],
                1e-9,
            );
            assert_ng40_oracle_absolute(
                &format!("{name}: report post age"),
                report.post_age_days,
                expected[32] / expected[0],
                1e-9,
            );
            assert_eq!(heat.to_bits(), 0_f64.to_bits(), "{name}: returned heat");

            assert_ng40_physical_arm_vector!(name, &state, ice, heat, &report, expected,);
        }
    }

    fn assert_ng40_entry_negative(
        label: &str,
        owner: &NativeGroundConsumer,
        interval: &NativeGroundRunRequest,
        snow: &NativeGroundDrySnow,
        fraction: f64,
        expected: Error,
    ) {
        let prepared = crate::ColdThermalPrepared::from_actual_longwave(
            ColdRawBasis::embedded().expect("basis"),
            fraction,
            interval.forcing.lw_down_w_m2,
        )
        .expect("prepared");
        let solar = generic_cold_solar(fraction);
        let owner_before = owner.clone();
        let snow_before = snow.clone();
        let result = super::generic_cold_clock(owner, interval, snow, fraction, &prepared, &solar);
        assert_eq!(result, Err(expected), "{label}");
        assert_eq!(owner, &owner_before, "{label}: owner");
        assert_eq!(snow, &snow_before, "{label}: snow");
    }

    fn ng40_zero_ice_negative() {
        let (owner, interval, mut snow, fraction) =
            ng40_isothermal_vapor_fixture(0.004_235_030_585_976_26);
        snow.upper_mass = AreaMass::try_new(0.).expect("zero ice");
        assert_ng40_entry_negative(
            "zero ice",
            &owner,
            &interval,
            &snow,
            fraction,
            Error::Unsupported("generic cold support"),
        );
    }

    #[test]
    fn ng40_physical_entry_negatives_reject_atomically() {
        ng40_zero_ice_negative();

        let (mut owner, interval, snow, fraction) =
            ng40_isothermal_vapor_fixture(0.004_235_030_585_976_26);
        owner.state.litter.temperature = TemperatureKelvin::try_new(TF).expect("Tf");
        owner.state.litter.enthalpy = AreaEnergy::try_new(0.).expect("Tf enthalpy");
        assert_ng40_entry_negative(
            "cold receiver",
            &owner,
            &interval,
            &snow,
            fraction,
            Error::Unsupported("resolved litter phase"),
        );

        let (mut owner, mut interval, snow, fraction) =
            ng40_isothermal_vapor_fixture(0.004_235_030_585_976_26);
        owner.state.litter.temperature = TemperatureKelvin::try_new(320.).expect("warm litter");
        owner.state.litter.enthalpy = AreaEnergy::try_new(2000. * (320. - TF)).expect("warm H");
        interval.forcing.lw_down_w_m2 = 0.;
        assert_ng40_entry_negative(
            "reverse melt",
            &owner,
            &interval,
            &snow,
            fraction,
            Error::Unsupported("resolved reverse melt"),
        );

        let (owner, interval, mut snow, fraction) =
            ng40_isothermal_vapor_fixture(0.004_235_030_585_976_26);
        snow.upper_mass = AreaMass::try_new(fraction * 4.0001).expect("optical entry");
        assert_ng40_entry_negative(
            "optical exit",
            &owner,
            &interval,
            &snow,
            fraction,
            Error::Unsupported("generic cold optical response"),
        );

        let (mut owner, interval, snow, fraction) =
            ng40_isothermal_vapor_fixture(0.004_235_030_585_976_26);
        let water = 1000. * 0.12 * 0.02 - 1e-9;
        owner.state.litter.total_water = AreaMass::try_new(water).expect("near capacity water");
        owner.state.litter.liquid = AreaMass::try_new(water).expect("near capacity liquid");
        let near_capacity_temperature = TF + 0.01;
        owner.state.litter.enthalpy = AreaEnergy::try_new(
            LF * water + (2000. + 4218. * water) * (near_capacity_temperature - TF),
        )
        .expect("near capacity H");
        owner.state.litter.temperature =
            TemperatureKelvin::try_new(near_capacity_temperature).expect("near capacity T");
        let prepared = crate::ColdThermalPrepared::from_actual_longwave(
            ColdRawBasis::embedded().expect("basis"),
            fraction,
            interval.forcing.lw_down_w_m2,
        )
        .expect("actual prepared");
        let solar = generic_cold_solar(fraction);
        let clock = super::Clock {
            owner: &owner,
            interval: &interval,
            fraction,
            initial_heat: 0.,
            initial_ice: snow.upper_mass().as_kg_m2(),
            initial_age: snow.layer().settle_day_count,
            density_kg_m3: 100.,
            prepared: Some(&prepared),
            solar_prepared: Some(&solar),
        };
        let mut initial_rates = super::Ledger::default();
        assert!(matches!(
            clock
                .stage(
                    &super::Ledger::default(),
                    super::Segment::Draining {
                        span: 1800.,
                        optics: super::Optics::GenericCold,
                    },
                    0.,
                    &mut initial_rates,
                )
                .expect("actual initial stage"),
            std::ops::ControlFlow::Continue(_)
        ));
        assert!(initial_rates.water[2] > 0., "actual drainage");
        assert!(
            initial_rates.water[2] + initial_rates.water[3] - initial_rates.water[4] > 0.,
            "actual net litter water derivative"
        );
        assert_ng40_entry_negative(
            "near capacity over trial",
            &owner,
            &interval,
            &snow,
            fraction,
            Error::Unsupported("resolved litter water"),
        );
    }

    fn generic_cold_solar(
        fraction: f64,
    ) -> crate::native_ground::resolved::raw_optics::ColdSolarPrepared {
        crate::native_ground::resolved::raw_optics::ColdSolarPrepared::from_actual_shortwave(
            ColdRawBasis::embedded().expect("basis"),
            fraction,
            [0.; 4],
            None,
        )
        .expect("solar")
    }

    fn generic_cold_boundary() -> NativeGroundBoundary {
        NativeGroundBoundary {
            provider_id: "test-provider".to_string(),
            area_id: "test-area".to_string(),
            pai: 0.,
            canopy_provider_id: None,
            pressure_pa: 81_973.203_125,
            wind_m_s: 4.41_f64.hypot(-0.27),
            reference_height_m: 10.,
            displacement_m: 0.,
            momentum_roughness_m: 0.01,
            ground_roughness_m: 0.01,
            vis_albedo: 0.10,
            nir_albedo: 0.18,
            emissivity: 0.96,
            neutral: true,
        }
    }

    #[test]
    fn generic_cold_test_cap_is_scoped_to_generic_and_restores() {
        let baseline = capped_stage_support(Optics::GenericCold, f64::INFINITY);
        assert_eq!(baseline.to_bits(), (225_f64 / 256.).to_bits());
        let fine_cap = 225. / 512.;
        let guard = GenericColdStageCapOverride::new(fine_cap);
        assert_eq!(
            capped_stage_support(Optics::GenericCold, f64::INFINITY).to_bits(),
            fine_cap.to_bits()
        );
        assert_eq!(
            capped_stage_support(Optics::Arrival, f64::INFINITY).to_bits(),
            60_f64.to_bits(),
            "the test cap cannot affect a non-GenericCold regime"
        );
        assert_eq!(guard.stats().accepted_pairs, 0);
        assert_eq!(guard.stats().rejected_pairs, 0);
        drop(guard);
        assert_eq!(
            capped_stage_support(Optics::GenericCold, f64::INFINITY).to_bits(),
            baseline.to_bits(),
            "the RAII guard restores the default ceiling"
        );
    }

    #[test]
    #[allow(
        clippy::float_cmp,
        reason = "contract cap literals are exact binary values"
    )]
    fn contract_generic_cold_ordinary_cap_and_cfl_precedence() {
        assert_eq!(
            capped_stage_support(Optics::GenericCold, f64::INFINITY),
            225. / 256.,
            "SC-NATIVEGROUND-001 revision 38 ordinary GenericCold cap"
        );
        assert_eq!(
            capped_stage_support(Optics::GenericCold, 0.5),
            0.5,
            "soil CFL precedes ordinary cap"
        );
        assert_eq!(
            capped_stage_support(Optics::Arrival, f64::INFINITY),
            60.,
            "historical control remains 60 s"
        );
    }

    #[test]
    #[allow(clippy::float_cmp, reason = "exact test override ceilings")]
    fn generic_cold_test_cap_nests_unwinds_and_is_thread_local() {
        let baseline = capped_stage_support(Optics::GenericCold, f64::INFINITY);
        let outer = GenericColdStageCapOverride::new(0.5);
        {
            let _inner = GenericColdStageCapOverride::new(0.25);
            assert_eq!(
                capped_stage_support(Optics::GenericCold, f64::INFINITY),
                0.25
            );
        }
        assert_eq!(
            capped_stage_support(Optics::GenericCold, f64::INFINITY),
            0.5
        );
        drop(outer);
        assert_eq!(
            capped_stage_support(Optics::GenericCold, f64::INFINITY).to_bits(),
            baseline.to_bits()
        );
        let result = std::panic::catch_unwind(|| {
            let _guard = GenericColdStageCapOverride::new(0.25);
            panic!("test-only guard unwind");
        });
        assert!(result.is_err());
        assert_eq!(
            capped_stage_support(Optics::GenericCold, f64::INFINITY).to_bits(),
            baseline.to_bits()
        );
        std::thread::spawn(|| {
            let _guard = GenericColdStageCapOverride::new(0.25);
            assert_eq!(
                capped_stage_support(Optics::GenericCold, f64::INFINITY),
                0.25
            );
        })
        .join()
        .expect("test thread");
        assert_eq!(
            capped_stage_support(Optics::GenericCold, f64::INFINITY).to_bits(),
            baseline.to_bits()
        );
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "frozen seed custody is checked together"
    )]
    fn original_clock_ten_seed_is_exact_and_hydraulically_zero_through_clock_fifteen() {
        let (owner, cover, output) = original_clock_ten_seed();
        let admitted = original_admitted_cold_wire();
        assert_eq!(admitted.days().len(), 1);
        assert_eq!(admitted.binding().run_id, 20_240_501);
        let input = frozen_json(&format!(
            "{ORIGINAL_CLI_DIRECTORY}/native-b-cold-control-v2-hydraulic-r3.json"
        ));
        let cold: ColdSnowDayV1 = frozen_decode(input["days"][0]["cold_snow"].clone());
        for pair in cold.clocks[10..16].chunks_exact(2) {
            let first = original_clock_identity(&pair[0]);
            let second = original_clock_identity(&pair[1]);
            assert_eq!(
                first.clock.exact_end_seconds,
                second.clock.exact_start_seconds
            );
            assert_eq!(first.clock.ordinal + 1, second.clock.ordinal);
        }
        let clocks = output["cold_snow"]["clocks"]
            .as_array()
            .expect("frozen clocks");
        let ten = &clocks[10];
        let pre = &ten["ground"]["pre_state"];
        for (actual, field) in [
            (
                owner.state.litter.total_water.as_kg_m2(),
                "total_water_kg_m2",
            ),
            (owner.state.litter.liquid.as_kg_m2(), "liquid_kg_m2"),
            (owner.state.litter.ice.as_kg_m2(), "ice_kg_m2"),
            (owner.state.litter.enthalpy.as_j_m2(), "enthalpy_j_m2"),
            (owner.state.litter.temperature.as_kelvin(), "temperature_k"),
        ] {
            assert_eq!(
                actual.to_bits(),
                frozen_f64(pre, &["litter", field]).to_bits(),
                "litter {field}"
            );
        }
        for (index, (actual, frozen)) in owner
            .state
            .soil
            .iter()
            .zip(pre["soil"].as_array().expect("soil"))
            .enumerate()
        {
            for (actual, field) in [
                (actual.total_water.as_kg_m2(), "total_water_kg_m2"),
                (actual.enthalpy.as_j_m2(), "enthalpy_j_m2"),
                (actual.temperature.as_kelvin(), "temperature_k"),
            ] {
                assert_eq!(
                    actual.to_bits(),
                    frozen_f64(frozen, &[field]).to_bits(),
                    "soil {index} {field}"
                );
            }
        }
        for (actual, field) in [
            (cover.fraction().get(), "fraction"),
            (cover.history().get(), "history_kg_m2"),
            (cover.prior_drainage().get(), "prior_drainage_kg_m2"),
            (cover.shape_exponent(), "shape_exponent"),
        ] {
            assert_eq!(
                actual.to_bits(),
                frozen_f64(&ten["pre_cover"], &[field]).to_bits(),
                "cover {field}"
            );
        }
        assert_eq!(cover.next_clock().ordinal, 10);
        assert_eq!(cover.next_clock().exact_start_seconds, 18_000);
        assert_eq!(
            owner.last_end_time_s.unwrap().to_bits(),
            18_000_f64.to_bits()
        );
        let binding = owner.binding.as_ref().expect("prior binding");
        assert_eq!(
            binding.provider_id,
            "Saxton-Rawls-2006-Table-1-volume-gravel-random-inclusion-isotropic-v1"
        );
        assert_eq!(binding.area_id, "OFE-ground");
        let last = owner.last.as_ref().expect("prior hourly identity");
        assert_eq!(last.interval_id, 5);
        assert_eq!(last.provider_id, binding.provider_id);
        assert_eq!(last.area_id, binding.area_id);
        for id in [1_u64, 5, 1_018, 1_019] {
            assert!(
                owner.consumed_interval_ids.contains(&id),
                "prior identity {id}"
            );
        }
        let occupied = owner
            .occupied_snow_event
            .as_ref()
            .expect("occupied clock-ten seed");
        let frozen_snow = &ten["pre_snow"];
        assert_eq!(
            occupied.snow.upper_mass().as_kg_m2().to_bits(),
            frozen_f64(frozen_snow, &["mass_kg_m2"]).to_bits()
        );
        assert_eq!(
            occupied.snow.upper_enthalpy().as_j_m2().to_bits(),
            frozen_f64(frozen_snow, &["enthalpy_j_m2"]).to_bits()
        );
        assert_eq!(
            occupied.snow.layer().settle_day_count.to_bits(),
            frozen_f64(frozen_snow, &["age_days"]).to_bits()
        );
        assert_eq!(occupied.cover, cover);
        assert!(owner.generic_cold_endpoint_ids.contains("event:10"));
        assert!(
            owner
                .generic_cold_endpoint_ids
                .contains("receipt:native-b-dry-endpoint-9")
        );
        for hourly in &output["diagnostics"]["hourly"].as_array().expect("hourly")[5..8] {
            let ledger = &hourly["ledger"];
            for key in [
                "liquid_in_kg_m2",
                "liquid_out_kg_m2",
                "ice_in_kg_m2",
                "ice_out_kg_m2",
                "drain_mass_out_kg_m2",
            ] {
                assert_eq!(
                    frozen_f64(ledger, &[key]).to_bits(),
                    0_f64.to_bits(),
                    "hour {} {key}",
                    hourly["hour_ordinal"]
                );
            }
            assert!(
                hourly["edges"].as_array().expect("edges").is_empty(),
                "hour {} hydraulic edges",
                hourly["hour_ordinal"]
            );
        }
    }

    #[test]
    #[ignore = "review-gated bounded RK4 temporal-support diagnostic; do not dispatch before protocol review"]
    fn original_clock_ten_to_fifteen_three_arm_rk4_temporal_support_diagnostic() {
        for cap_s in [60., 1800. / 2048., 1800. / 4096.] {
            let guard = GenericColdStageCapOverride::new(cap_s);
            let (mut owner, _, frozen_output) = original_clock_ten_seed();
            let (envelope, cold) = original_cold_transactions();
            let mut raw = Vec::new();
            for hour in 5..8 {
                let expected_ground = owner.state.clone();
                let expected_cover = owner.generic_cold_cover.clone().expect("carried cover");
                let expected_snow = owner
                    .occupied_snow_event
                    .as_ref()
                    .map(|event| event.snow.clone());
                let request = native_request(&envelope.requests()[hour]);
                let rain = native_rain(&envelope.rain_receipts()[hour]);
                let clocks = [
                    original_clock_identity(&cold.clocks[2 * hour]),
                    original_clock_identity(&cold.clocks[2 * hour + 1]),
                ];
                let source = NativeGroundDirectSourceIdentity {
                    source_id: envelope.binding.source_id.clone(),
                    tile_id: envelope.binding.tile_id.clone(),
                    day_index: 0,
                };
                let (pending, records) = owner
                    .propose_generic_cold_hour(
                        &request,
                        &rain,
                        source,
                        clocks,
                        NativeGroundRadiationInput {
                            latitude_deg: 43.068_584_402_488_334,
                            longitude_deg: 243.241_106_655_292_16,
                            utc_year: 2024,
                            utc_day_of_year: 122,
                            utc_hour: u8::try_from(hour).expect("hour"),
                        },
                    )
                    .expect("real frozen generic-cold transaction");
                assert_eq!(records.len(), 2);
                assert_eq!(records[0].pre_ground, expected_ground);
                assert_eq!(records[0].pre_cover, expected_cover);
                assert_eq!(records[0].pre_snow, expected_snow);
                let stats = guard.stats();
                raw.extend(records.iter().map(|record| {
                    raw_clock_report(
                        record,
                        stats
                            .clocks
                            .get(
                                &f64::from(
                                    u32::try_from(record.identity.clock.exact_start_seconds)
                                        .expect("diagnostic clock start fits u32"),
                                )
                                .to_bits(),
                            )
                            .expect("per-clock mesh"),
                    )
                }));
                let reference = pending
                    .bind_thermal_reference_plan()
                    .expect("pending reference");
                (owner, _) = pending
                    .finish(reference)
                    .expect("zero-edge pending completion");
            }
            let stats = guard.stats();
            assert_eq!(stats.clocks.len(), 6);
            assert!(stats.clocks.values().all(|clock| clock.accepted_pairs > 0
                && clock.accepted_support_min_s.is_some()
                && clock.accepted_support_max_s.is_some()));
            if cap_s.to_bits() == 60_f64.to_bits() {
                for row in &raw {
                    assert_baseline_record(row, &frozen_output);
                }
            }
            println!(
                "RK4_TEMPORAL_SUPPORT_RAW={}",
                serde_json::to_string(&serde_json::json!({
                    "arm": if cap_s.to_bits() == 60_f64.to_bits() { "baseline_60s" } else if cap_s.to_bits() == (1800_f64 / 2048_f64).to_bits() { "dyadic_1800_2048" } else { "dyadic_1800_4096" },
                    "cap_s": cap_s,
                    "clocks": raw,
                    "qualification": "NOT_ASSESSED",
                }))
                .expect("raw report JSON")
            );
        }
    }

    #[test]
    fn generic_cold_test_cap_captures_actual_accepted_and_rejected_support() {
        let (owner, mut interval, snow, fraction) = generic_cold_fixture();
        interval.forcing.boundary_temperature = TemperatureKelvin::try_new(300.).expect("warm air");
        interval.forcing.specific_humidity_kg_kg = 0.003;
        interval.forcing.sw_direct_vis_w_m2 = 1_000.;
        let prepared = crate::ColdThermalPrepared::from_actual_longwave(
            ColdRawBasis::embedded().expect("basis"),
            fraction,
            interval.forcing.lw_down_w_m2,
        )
        .expect("prepared");
        let solar = super::super::ColdSolarPrepared::from_actual_shortwave(
            ColdRawBasis::embedded().expect("basis"),
            fraction,
            [1_000., 0., 0., 0.],
            Some(0.5),
        )
        .expect("solar");
        let guard = GenericColdStageCapOverride::new(225. / 512.);
        let (_, _, _, outcome) =
            super::generic_cold_clock(&owner, &interval, &snow, fraction, &prepared, &solar)
                .expect("supported generic cold clock");
        let phase_counts = match outcome {
            super::GenericColdOutcome::Phase(report) => {
                assert!(report.remainder_elapsed_s > 0., "warm fixture crosses");
                Some((report.accepted_pairs, report.rejected_pairs))
            }
            super::GenericColdOutcome::Cold { .. }
            | super::GenericColdOutcome::CommonNode { .. }
            | super::GenericColdOutcome::LitterPhaseV7(_) => None,
        };
        let stats = guard.stats();
        if let Some((accepted, rejected)) = phase_counts {
            // The phase report includes its draining remainder, while this
            // cap observer intentionally records the localized cold prefix.
            assert!(accepted >= stats.accepted_pairs);
            assert!(rejected >= stats.rejected_pairs);
        }
        let per_clock = stats
            .clocks
            .get(&interval.start_time_s.to_bits())
            .expect("actual GenericCold clock telemetry");
        assert_eq!(per_clock.accepted_pairs, stats.accepted_pairs);
        assert_eq!(per_clock.rejected_pairs, stats.rejected_pairs);
        assert_eq!(stats.clocks.len(), 1);
        assert!(stats.accepted_pairs > 0);
        assert!(stats.accepted_support_min_s.is_some());
        assert!(stats.accepted_support_max_s.is_some());
        assert!(
            stats.accepted_support_min_s.unwrap() <= stats.accepted_support_max_s.unwrap(),
            "actual accepted support extrema remain ordered"
        );
    }

    #[test]
    fn generic_cold_warming_crosses_to_isothermal_draining_without_cold_optics_overshoot() {
        let (owner, mut interval, mut snow, fraction) = generic_cold_fixture();
        // NG40 contract-derived RED: an immutable subfreezing start whose
        // accepted cold prefix reaches Hs=0 must enter the phase continuation,
        // rather than evaluate raw cold optics at Ts >= Tf.
        snow.upper_enthalpy = AreaEnergy::try_new(-0.01).expect("near-isothermal heat");
        interval.forcing.boundary_temperature = TemperatureKelvin::try_new(300.).expect("warm air");
        interval.forcing.specific_humidity_kg_kg = 0.003;
        interval.forcing.sw_direct_vis_w_m2 = 1_000.;
        let prepared = crate::ColdThermalPrepared::from_actual_longwave(
            ColdRawBasis::embedded().expect("basis"),
            fraction,
            interval.forcing.lw_down_w_m2,
        )
        .expect("prepared");
        let solar = super::super::ColdSolarPrepared::from_actual_shortwave(
            ColdRawBasis::embedded().expect("basis"),
            fraction,
            [1_000., 0., 0., 0.],
            Some(0.5),
        )
        .expect("solar");
        let (_, _, heat, outcome) =
            super::generic_cold_clock(&owner, &interval, &snow, fraction, &prepared, &solar)
                .expect("NG40 phase continuation");
        assert_eq!(heat.to_bits(), 0_f64.to_bits());
        assert!(matches!(outcome, super::GenericColdOutcome::Phase(_)));

        // A carried Hs=0 next clock must enter the liquid-facing continuation
        // directly.  It uses the non-cold ground path, so warm/wet litter is
        // not rejected by the cold-only litter guard.
        snow.upper_enthalpy = AreaEnergy::try_new(0.).expect("isothermal heat");
        let (_, _, next_heat, next) =
            super::generic_cold_clock(&owner, &interval, &snow, fraction, &prepared, &solar)
                .expect("already-isothermal next clock");
        assert_eq!(next_heat.to_bits(), 0_f64.to_bits());
        assert!(matches!(next, super::GenericColdOutcome::Phase(_)));
    }

    #[test]
    fn ordinary_cold_suspension_reaches_the_unresolved_common_node_boundary() {
        // NG45: ordinary GenericCold may enter V2 just above one covered
        // kg m^-2, but it never evaluates a resolved optical stage at or
        // below suspension.  The qualified finite-slab response carries the
        // crossing through an explicit common-node outcome.
        let (owner, mut interval, mut snow, fraction) = generic_cold_fixture();
        let initial_mass = fraction * 1.05;
        snow.upper_mass = AreaMass::try_new(initial_mass).expect("positive ice");
        snow.upper_enthalpy = AreaEnergy::try_new(-2100. * initial_mass * 4.).expect("cold ice");
        interval.forcing.boundary_temperature = TemperatureKelvin::try_new(275.).expect("cold air");
        interval.forcing.specific_humidity_kg_kg = 0.;
        interval.boundary.wind_m_s = 20.;
        let prepared = crate::ColdThermalPrepared::continuous_actual_longwave(
            fraction,
            interval.forcing.lw_down_w_m2,
        )
        .expect("prepared");
        let solar =
            super::super::ColdSolarPrepared::continuous_actual_shortwave(fraction, [0.; 4], None)
                .expect("solar");
        let result =
            super::generic_cold_clock(&owner, &interval, &snow, fraction, &prepared, &solar);
        let (_, mass, heat, outcome) = result.expect("NG45 common-node outcome");
        assert_eq!(mass.to_bits(), 0_f64.to_bits());
        assert_eq!(heat.to_bits(), 0_f64.to_bits());
        let super::GenericColdOutcome::CommonNode {
            node,
            prefix_elapsed_s,
            common_elapsed_s,
            remainder_s,
            ..
        } = outcome
        else {
            panic!("NG45 expected common-node outcome");
        };
        assert_eq!(node.snow_ice.to_bits(), 0_f64.to_bits());
        assert!(prefix_elapsed_s > 0. && common_elapsed_s > 0. && remainder_s > 0.);
        assert!(
            (prefix_elapsed_s + common_elapsed_s + remainder_s - interval.duration_s).abs() < 1e-6
        );
    }

    macro_rules! assert_generic_cold_warming_endpoint {
        ($clock:expr, $prepared:expr, $solar:expr, $fraction:expr, $state:expr $(,)?) => {{
            let clock = $clock;
            let prepared = $prepared;
            let solar = $solar;
            let fraction = $fraction;
            let state = $state;
            let near_endpoint_x = 0.999;
            let near_endpoint_ts =
                TF + clock.initial_heat * (1. - near_endpoint_x) / (2100. * clock.initial_ice);
            assert!(near_endpoint_ts < TF, "strictly subfreezing coordinate");
            let near_endpoint_cold = radiation_prepared(
                Optics::GenericCold,
                clock.initial_ice / fraction,
                near_endpoint_ts,
                state.litter.temperature.as_kelvin(),
                Some(&prepared),
                Some(&solar),
                false,
            )
            .expect("near-endpoint cold radiation");
            let mut near_endpoint = Ledger::default();
            assert!(matches!(
                clock
                    .stage(
                        &Ledger::default(),
                        Segment::Warming {
                            optics: Optics::GenericCold,
                        },
                        near_endpoint_x,
                        &mut near_endpoint,
                    )
                    .expect("strictly subfreezing warming stage"),
                std::ops::ControlFlow::Continue(_)
            ));
            assert_eq!(
                (near_endpoint.snow[1] / near_endpoint.seconds).to_bits(),
                near_endpoint_cold[1].to_bits(),
            );

            let just_before_endpoint = f64::from_bits(1_f64.to_bits() - 1);
            let rounded_endpoint_ts =
                TF + clock.initial_heat * (1. - just_before_endpoint) / (2100. * clock.initial_ice);
            assert_eq!(rounded_endpoint_ts.to_bits(), TF.to_bits());
            let mut rejected = Ledger::default();
            assert!(matches!(
                clock.stage(
                    &Ledger::default(),
                    Segment::Warming {
                        optics: Optics::GenericCold,
                    },
                    just_before_endpoint,
                    &mut rejected,
                ),
                Err(Error::Unsupported("generic cold optical response"))
            ));

            let mut endpoint = Ledger::default();
            assert!(matches!(
                clock
                    .stage(
                        &Ledger::default(),
                        Segment::Warming {
                            optics: Optics::GenericCold,
                        },
                        1.,
                        &mut endpoint,
                    )
                    .expect("authoritative warming endpoint"),
                std::ops::ControlFlow::Continue(_)
            ));
            let endpoint_lw = endpoint.snow[1] / endpoint.seconds;
            let endpoint_isothermal = radiation_prepared(
                Optics::GenericCold,
                clock.initial_ice / fraction,
                TF,
                state.litter.temperature.as_kelvin(),
                Some(&prepared),
                Some(&solar),
                true,
            )
            .expect("typed isothermal endpoint");
            assert_eq!(endpoint_lw.to_bits(), endpoint_isothermal[1].to_bits());
        }};
    }

    #[test]
    fn generic_cold_warming_stage_uses_subfreezing_radiation_until_onset() {
        let (owner, mut interval, snow, fraction) = generic_cold_fixture();
        interval.forcing.boundary_temperature = TemperatureKelvin::try_new(300.).expect("warm air");
        interval.forcing.specific_humidity_kg_kg = 0.003;
        interval.forcing.sw_direct_vis_w_m2 = 1_000.;
        let prepared = crate::ColdThermalPrepared::from_actual_longwave(
            ColdRawBasis::embedded().expect("basis"),
            fraction,
            interval.forcing.lw_down_w_m2,
        )
        .expect("prepared");
        let solar = super::super::ColdSolarPrepared::from_actual_shortwave(
            ColdRawBasis::embedded().expect("basis"),
            fraction,
            [1_000., 0., 0., 0.],
            Some(0.5),
        )
        .expect("solar");
        let clock = Clock {
            owner: &owner,
            interval: &interval,
            fraction,
            initial_heat: snow.upper_enthalpy.as_j_m2(),
            initial_ice: snow.upper_mass.as_kg_m2(),
            initial_age: snow.layer().settle_day_count,
            density_kg_m3: 100.,
            prepared: Some(&prepared),
            solar_prepared: Some(&solar),
        };
        let x = 0.0;
        let ts = TF + clock.initial_heat * (1. - x) / (2100. * clock.initial_ice);
        assert!(ts < TF);
        let state = clock.ground(&Ledger::default(), false).expect("ground");
        let cold = radiation_prepared(
            Optics::GenericCold,
            clock.initial_ice / fraction,
            ts,
            state.litter.temperature.as_kelvin(),
            Some(&prepared),
            Some(&solar),
            false,
        )
        .expect("subfreezing radiation");
        let isothermal = radiation_prepared(
            Optics::GenericCold,
            clock.initial_ice / fraction,
            ts,
            state.litter.temperature.as_kelvin(),
            Some(&prepared),
            Some(&solar),
            true,
        )
        .expect("isothermal radiation");
        assert_ne!(cold[1].to_bits(), isothermal[1].to_bits());
        let mut rates = Ledger::default();
        assert!(matches!(
            clock
                .stage(
                    &Ledger::default(),
                    Segment::Warming {
                        optics: Optics::GenericCold,
                    },
                    x,
                    &mut rates,
                )
                .expect("warming stage"),
            std::ops::ControlFlow::Continue(_)
        ));
        // `stage` is d(ledger)/dx for the normalized warming coordinate;
        // recover the emitted W m^-2 before comparing its radiation operand.
        let emitted_lw = rates.snow[1] / rates.seconds;
        assert_eq!(
            emitted_lw.to_bits(),
            cold[1].to_bits(),
            "emitted={} cold={} isothermal={} stage_seconds={} m={} ts={} tl={}",
            emitted_lw,
            cold[1],
            isothermal[1],
            rates.seconds,
            clock.initial_ice / fraction,
            ts,
            state.litter.temperature.as_kelvin(),
        );

        assert_generic_cold_warming_endpoint!(&clock, &prepared, &solar, fraction, &state,);
    }

    #[test]
    fn generic_cold_exact_zero_stage_is_discarded_to_the_crossing_boundary() {
        let (owner, interval, mut snow, fraction) = generic_cold_fixture();
        snow.upper_enthalpy = AreaEnergy::try_new(-0.01).expect("cold heat");
        let prepared = crate::ColdThermalPrepared::from_actual_longwave(
            ColdRawBasis::embedded().expect("basis"),
            fraction,
            interval.forcing.lw_down_w_m2,
        )
        .expect("prepared");
        let solar = generic_cold_solar(fraction);
        let clock = Clock {
            owner: &owner,
            interval: &interval,
            fraction,
            initial_heat: snow.upper_enthalpy.as_j_m2(),
            initial_ice: snow.upper_mass.as_kg_m2(),
            initial_age: snow.layer().settle_day_count,
            density_kg_m3: 100.,
            prepared: Some(&prepared),
            solar_prepared: Some(&solar),
        };
        let trial = Ledger {
            snow: [-clock.initial_heat, 0., 0., 0.],
            ..Ledger::default()
        };
        assert_eq!(
            (clock.initial_heat + trial.heat()).to_bits(),
            0_f64.to_bits()
        );
        let mut rejected = Ledger::default();
        assert!(matches!(
            clock
                .stage(
                    &trial,
                    Segment::Cold {
                        optics: Optics::GenericCold,
                        initial_age: clock.initial_age,
                    },
                    0.,
                    &mut rejected,
                )
                .expect("exact boundary dispatch"),
            std::ops::ControlFlow::Break(StageBoundary::ColdCrossing)
        ));
        assert_eq!(
            trial.heat().to_bits(),
            (-clock.initial_heat).to_bits(),
            "trial ledger remains uncommitted"
        );
    }

    #[test]
    fn generic_cold_warming_keeps_gross_frost_and_sublimation_without_historical_guard() {
        let (owner, mut interval, mut snow, fraction) = generic_cold_fixture();
        snow.upper_enthalpy = AreaEnergy::try_new(-20.).expect("near-isothermal cold heat");
        interval.forcing.boundary_temperature = TemperatureKelvin::try_new(300.).expect("warm air");
        interval.forcing.sw_direct_vis_w_m2 = 1_000.;
        let start_t = TF + snow.upper_enthalpy.as_j_m2() / (2100. * snow.upper_mass.as_kg_m2());
        let q0 = super::qsat(start_t, interval.boundary.pressure_pa, true).expect("cold qsat");
        let qf = super::qsat(TF, interval.boundary.pressure_pa, true).expect("warm qsat");
        interval.forcing.specific_humidity_kg_kg = f64::midpoint(q0, qf);
        let prepared = crate::ColdThermalPrepared::from_actual_longwave(
            ColdRawBasis::embedded().expect("basis"),
            fraction,
            interval.forcing.lw_down_w_m2,
        )
        .expect("prepared");
        let solar = super::super::ColdSolarPrepared::from_actual_shortwave(
            ColdRawBasis::embedded().expect("basis"),
            fraction,
            [1_000., 0., 0., 0.],
            Some(0.5),
        )
        .expect("solar");
        let (_, _, _, outcome) =
            super::generic_cold_clock(&owner, &interval, &snow, fraction, &prepared, &solar)
                .expect("canonical warming run");
        let super::GenericColdOutcome::Phase(report) = outcome else {
            panic!("warming fixture must cross");
        };
        assert!(report.frost_kg_m2 > 0. && report.sublimation_kg_m2 > 0.);
        assert!(report.onset_age_days.is_finite() && report.post_age_days.is_finite());
        assert!(report.accepted_pairs > 0);
    }

    #[test]
    fn generic_phase_report_exact_end_has_no_liquid_facing_receipt_operands() {
        // Component-level exact-end report construction: this does not claim
        // an independently qualified physical onset trajectory.
        let prefix = Ledger {
            seconds: 1800.,
            snow: [1., 0., 0., 0.],
            ..Ledger::default()
        };
        let empty = Ledger::default();
        let counts = Counts::default();
        let report = generic_phase_report(
            GenericPhaseLedgers {
                prefix: &prefix,
                warm: &empty,
                tail: &empty,
            },
            GenericPhaseInitial {
                ice: 8.,
                heat: -1.,
                onset_ice: 8.,
                remainder_s: 0.,
                age: 3.,
            },
            &counts,
        )
        .expect("exact-end phase report");
        assert_eq!(
            (report.pre_enthalpy_j_m2 + prefix.heat()).to_bits(),
            0_f64.to_bits()
        );
        assert_eq!(report.remainder_elapsed_s.to_bits(), 0_f64.to_bits());
        for value in [
            report.condensation_kg_m2,
            report.evaporation_kg_m2,
            report.melt_kg_m2,
            report.drainage_kg_m2,
            report.drainage_enthalpy_j_m2,
            report.phase_heat_j_m2,
        ] {
            assert_eq!(value.to_bits(), 0_f64.to_bits());
        }
    }

    #[test]
    fn generic_phase_report_keeps_authoritative_end_minus_event_support() {
        // This is the actual r3 onset scale. The integrated tail's rounded
        // duration must not be used to reconstruct remaining clock support.
        let prefix = Ledger {
            seconds: 120.,
            ..Ledger::default()
        };
        let warm = Ledger {
            seconds: 3.525_015_762_885_91,
            ..Ledger::default()
        };
        let event_time = prefix.seconds + warm.seconds;
        let remainder = 1800. - event_time;
        // A retained binary64 accumulation can be one ULP below the endpoint
        // clock support; it is deliberately not the authoritative remainder.
        let tail = Ledger {
            seconds: f64::from_bits(1800_f64.to_bits() - 1),
            water: [0., 0., 1., 0., 0.],
            phase_melt: 1.,
            ..Ledger::default()
        };
        assert_ne!(
            (tail.seconds - warm.seconds).to_bits(),
            remainder.to_bits(),
            "rounded ledger cancellation is not authoritative clock support"
        );
        let counts = Counts::default();
        let initial = GenericPhaseInitial {
            ice: 2.,
            heat: -1.,
            onset_ice: 2.,
            remainder_s: remainder,
            age: 0.,
        };
        let report = generic_phase_report(
            GenericPhaseLedgers {
                prefix: &prefix,
                warm: &warm,
                tail: &tail,
            },
            initial,
            &counts,
        )
        .expect("positive draining phase");
        assert_eq!(report.onset_elapsed_s.to_bits(), event_time.to_bits());
        assert_eq!(
            (report.prefix_elapsed_s + report.remainder_elapsed_s).to_bits(),
            1800_f64.to_bits()
        );

        let corrupt = Ledger {
            phase_melt: 0.9,
            ..tail
        };
        assert!(
            generic_phase_report(
                GenericPhaseLedgers {
                    prefix: &prefix,
                    warm: &warm,
                    tail: &corrupt,
                },
                initial,
                &counts,
            )
            .is_err()
        );
    }

    #[test]
    fn generic_cold_rejects_conflicting_fixed_floor_operands() {
        let boundary = generic_cold_boundary();
        assert!(generic_cold_fixed_floor(&boundary));
        for candidate in [
            NativeGroundBoundary {
                pai: 1.,
                ..boundary.clone()
            },
            NativeGroundBoundary {
                canopy_provider_id: Some("ignored-canopy".to_string()),
                ..boundary.clone()
            },
            NativeGroundBoundary {
                vis_albedo: 0.11,
                ..boundary.clone()
            },
            NativeGroundBoundary {
                nir_albedo: 0.17,
                ..boundary.clone()
            },
            NativeGroundBoundary {
                emissivity: 0.95,
                ..boundary.clone()
            },
        ] {
            assert!(
                !generic_cold_fixed_floor(&candidate),
                "a conflicting ignored GenericCold operand must reject"
            );
        }
    }

    #[test]
    fn generic_cold_seam_rejects_conflicting_fixed_floor_operands_atomically() {
        let (owner, interval, snow, f) = generic_cold_fixture();
        let prepared = crate::ColdThermalPrepared::from_actual_longwave(
            ColdRawBasis::embedded().expect("basis"),
            f,
            213.7,
        )
        .expect("prepared");
        let solar = generic_cold_solar(f);
        assert!(super::generic_cold_clock(&owner, &interval, &snow, f, &prepared, &solar).is_ok());
        for (label, boundary) in [
            (
                "pai",
                NativeGroundBoundary {
                    pai: 1.,
                    ..interval.boundary.clone()
                },
            ),
            (
                "canopy",
                NativeGroundBoundary {
                    canopy_provider_id: Some("canopy".into()),
                    ..interval.boundary.clone()
                },
            ),
            (
                "vis",
                NativeGroundBoundary {
                    vis_albedo: 0.11,
                    ..interval.boundary.clone()
                },
            ),
            (
                "nir",
                NativeGroundBoundary {
                    nir_albedo: 0.17,
                    ..interval.boundary.clone()
                },
            ),
            (
                "emissivity",
                NativeGroundBoundary {
                    emissivity: 0.95,
                    ..interval.boundary.clone()
                },
            ),
        ] {
            let mut candidate = interval.clone();
            candidate.boundary = boundary;
            let before_owner = owner.clone();
            let before_snow = snow.clone();
            let result = super::generic_cold_clock(&owner, &candidate, &snow, f, &prepared, &solar);
            let expected = if label == "pai" {
                Err(Error::Unsupported("missing external canopy provenance"))
            } else {
                Err(Error::Unsupported("generic cold support"))
            };
            assert_eq!(result, expected, "{label}");
            assert_eq!(owner, before_owner);
            assert_eq!(snow, before_snow);
        }
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        clippy::float_cmp,
        reason = "The signed-contact matrix deliberately compares exact prescribed thermal literals."
    )]
    fn generic_cold_stage_matrix_retains_signed_contact_and_reciprocal_lw() {
        for (snow_temperature, litter_temperature) in
            [(270.0, 269.0), (270.0, 270.0), (270.0, 271.0)]
        {
            // sigma*270^4 is about 301 W m-2: 205 is a colder actual sky,
            // while 340 is warmer than the initial snow surface.
            for sky in [205.0, 340.0] {
                let column = produce_rme_modeled_native_initial_column().expect("modeled column");
                let mut owner = NativeGroundConsumer::new(
                    column.provider().parameters().clone(),
                    column.state().clone(),
                )
                .expect("owner");
                let p = &owner.parameters;
                let dry_litter_heat = p.litter_depth_m
                    * p.litter_dry_density_kg_m3
                    * p.litter_specific_heat_j_kg_k
                    * (litter_temperature - TF);
                owner.state.litter.enthalpy =
                    AreaEnergy::try_new(dry_litter_heat).expect("litter H");
                owner.state.litter.temperature =
                    TemperatureKelvin::try_new(litter_temperature).expect("litter T");
                let interval = NativeGroundRunRequest {
                    interval: NativeGroundInterval {
                        interval_id: 1,
                        provider_id: "test-provider".to_string(),
                        area_id: "test-area".to_string(),
                    },
                    start_time_s: 0.0,
                    duration_s: 1800.0,
                    forcing: NativeGroundForcing {
                        boundary_temperature: TemperatureKelvin::try_new(271.8).expect("air"),
                        specific_humidity_kg_kg: 0.002_776_960_001,
                        sw_direct_vis_w_m2: 0.0,
                        sw_diffuse_vis_w_m2: 0.0,
                        sw_direct_nir_w_m2: 0.0,
                        sw_diffuse_nir_w_m2: 0.0,
                        lw_down_w_m2: sky,
                        rain_kg_m2_s: 0.0,
                        ground_snow_kg_m2: 0.0,
                        terminal_packet: false,
                    },
                    boundary: generic_cold_boundary(),
                    trace: false,
                };
                let prepared = crate::ColdThermalPrepared::from_actual_longwave(
                    ColdRawBasis::embedded().expect("basis"),
                    0.02,
                    sky,
                )
                .expect("prepared");
                let solar = generic_cold_solar(0.02);
                let clock = Clock {
                    owner: &owner,
                    interval: &interval,
                    fraction: 0.02,
                    initial_heat: 2100.0 * 0.16 * (snow_temperature - TF),
                    initial_ice: 0.16,
                    initial_age: 0.,
                    density_kg_m3: 100.0,
                    prepared: Some(&prepared),
                    solar_prepared: Some(&solar),
                };
                let mut rates = Ledger::default();
                assert!(matches!(
                    clock
                        .stage(
                            &Ledger::default(),
                            Segment::Cold {
                                optics: Optics::GenericCold,
                                initial_age: 0.0,
                            },
                            1.0,
                            &mut rates,
                        )
                        .expect("supported generic stage"),
                    std::ops::ControlFlow::Continue(_)
                ));
                let stage_snow_temperature = TF + clock.initial_heat / (2100.0 * clock.initial_ice);
                let response = prepared
                    .evaluate(
                        8.0,
                        stage_snow_temperature,
                        owner.state.litter.temperature.as_kelvin(),
                    )
                    .expect("raw LW");
                assert!(
                    response.snow_lw_w_m2.is_finite() && response.litter_lw_w_m2.is_finite(),
                    "independently evaluated raw LW receivers stay finite"
                );
                let seconds = rates.seconds;
                assert_eq!(seconds.to_bits(), 1800.0_f64.to_bits());
                let tolerance = 1e-9;
                assert!((rates.snow[1] / seconds - response.snow_lw_w_m2).abs() < tolerance);
                assert!((rates.litter[1] / seconds - response.litter_lw_w_m2).abs() < tolerance);
                let ks = clock
                    .conductivity(stage_snow_temperature - TF)
                    .expect("conductivity");
                let kl = 0.1
                    + 0.03 * owner.state.litter.liquid.as_kg_m2()
                        / (1000.0 * owner.parameters.litter_depth_m);
                let expected_contact = 2.0 * 0.02 * (litter_temperature - stage_snow_temperature)
                    / ((0.16 / 0.02) / 100.0 / ks + owner.parameters.litter_depth_m / kl);
                assert!((rates.contact / seconds - expected_contact).abs() < tolerance);
                if litter_temperature != snow_temperature {
                    assert!(
                        rates.contact != 0.0,
                        "unequal temperatures require nonzero contact"
                    );
                }
                let mut counts = super::Counts::default();
                let integrated = clock
                    .integrate(
                        Segment::Cold {
                            optics: Optics::GenericCold,
                            initial_age: 0.0,
                        },
                        &Ledger::default(),
                        &mut counts,
                    )
                    .expect("canonical RK4 integration");
                let final_state = clock.ground(&integrated, true).expect("final state");
                let final_ice = integrated.ice(clock.initial_ice);
                let final_heat = clock.initial_heat + integrated.heat();
                let heat_limit = 1e-6;
                let drainage = integrated.water[2];
                let snow_residual =
                    clock.initial_heat + integrated.snow.iter().sum::<f64>() + integrated.contact
                        - LF * drainage
                        - final_heat;
                let litter_delta =
                    final_state.litter.enthalpy.as_j_m2() - owner.state.litter.enthalpy.as_j_m2();
                let litter_residual =
                    litter_delta - integrated.litter.iter().sum::<f64>() - LF * drainage
                        + integrated.contact
                        + integrated.faces[0];
                assert!(
                    snow_residual.abs() <= heat_limit,
                    "independent snow closure"
                );
                assert!(
                    litter_residual.abs() <= heat_limit,
                    "independent litter closure"
                );
                for (layer, (before, after)) in
                    owner.state.soil.iter().zip(&final_state.soil).enumerate()
                {
                    let outgoing = if layer == 9 {
                        0.0
                    } else {
                        integrated.faces[layer + 1]
                    };
                    let residual = after.enthalpy.as_j_m2()
                        - before.enthalpy.as_j_m2()
                        - integrated.faces[layer]
                        + outgoing;
                    assert!(
                        residual.abs() <= heat_limit,
                        "independent soil layer {layer} closure"
                    );
                }
                let column_residual = litter_delta - clock.initial_heat
                    + final_heat
                    + owner
                        .state
                        .soil
                        .iter()
                        .zip(&final_state.soil)
                        .map(|(before, after)| after.enthalpy.as_j_m2() - before.enthalpy.as_j_m2())
                        .sum::<f64>()
                    - integrated.snow.iter().sum::<f64>()
                    - integrated.litter.iter().sum::<f64>();
                assert!(
                    column_residual.abs() <= heat_limit,
                    "independent column closure"
                );
                assert!(
                    (integrated.contact + -integrated.contact).abs() <= heat_limit,
                    "opposite contact postings"
                );
                clock
                    .close(&integrated, &final_state, final_ice, final_heat)
                    .expect("component closure");
                let mut corrupted = integrated;
                corrupted.contact = -corrupted.contact;
                if integrated.contact != 0.0 {
                    let corrupt_snow =
                        clock.initial_heat + corrupted.snow.iter().sum::<f64>() + corrupted.contact
                            - LF * drainage
                            - final_heat;
                    let corrupt_litter =
                        litter_delta - corrupted.litter.iter().sum::<f64>() - LF * drainage
                            + corrupted.contact
                            + corrupted.faces[0];
                    assert!(corrupt_snow.abs() > heat_limit || corrupt_litter.abs() > heat_limit);
                    assert!(
                        clock
                            .close(&corrupted, &final_state, final_ice, final_heat)
                            .is_err()
                    );
                }
            }
        }
    }
    #[test]
    fn depletion_response_checks_both_limits_and_tile_weight() {
        for m in [1.0_f64.next_down(), 3.0_f64.next_up(), f64::NAN] {
            assert!(radiation(Optics::Depletion(0.03), m, TF, 300.).is_err());
        }
        for f in [0., 0.04_f64.next_up(), f64::NAN] {
            assert!(radiation(Optics::Depletion(f), 2., TF, 300.).is_err());
        }
        for m in [1., 2., 3.] {
            let a = radiation(Optics::Depletion(0.02), m, TF, 300.).unwrap();
            let b = radiation(Optics::Depletion(0.04), m, TF, 300.).unwrap();
            assert_eq!(a.map(|v| (v * 2.).to_bits()), b.map(f64::to_bits));
        }
    }
    #[test]
    fn resolved_response_rejects_extrapolation() {
        for m in [4.0_f64.next_down(), 11.0_f64.next_up(), f64::NAN] {
            assert_eq!(
                radiation(Optics::Arrival, m, TF, 300.),
                Err(Error::Unsupported("resolved optical domain"))
            );
        }
        for (s, l) in [(264., 300.), (TF.next_up(), 300.), (TF, 321.), (TF, 272.)] {
            assert!(radiation(Optics::Arrival, 10., s, l).is_err());
        }
        for m in [4., 7.5, 11.] {
            let [solar, thermal, change, _] = radiation(Optics::Arrival, m, TF, 300.).unwrap();
            assert!(solar > 0. && thermal > 0. && change < 0.);
        }
    }
    #[test]
    fn resolved_soil_requires_strictly_thawed_state() {
        assert_eq!(
            super::require_thawed_soil(TF, 0.),
            Err(Error::Unsupported("resolved soil phase"))
        );
        assert!(super::require_thawed_soil(TF.next_up(), 0.).is_ok());
        assert!(super::require_thawed_soil(TF.next_up(), 1e-12).is_err());
    }

    #[test]
    fn may_dark_vapor_exchange_preserves_both_donors() {
        let mut frost = Ledger::default();
        frost.snow[3] = 3.;
        frost.record_ice_exchange(1e-6, 0.004, 0.2).unwrap();
        let mut loss = Ledger::default();
        loss.snow[3] = -3.;
        loss.record_ice_exchange(-1e-6, 0.004, 0.2).unwrap();
        assert!(loss.age_days > frost.age_days);
        let mixed = frost.add(loss, 1.);
        assert!(mixed.crosses());
        assert!(!mixed.agrees(Ledger::default(), 1.));
        assert!(frost.record_ice_exchange(1e-6, 0., 0.).is_err());
        assert!(super::dark_sky_index(199.0_f64.next_up()).is_err());
        assert_eq!(super::dark_sky_index(199.).unwrap(), 5);
    }

    #[test]
    fn phase_gross_cancellation_does_not_agree_as_net_zero() {
        let gross = Ledger {
            frost: 1.,
            sublimation: 1.,
            vapor_in: 2.,
            vapor_out: 2.,
            phase_condensation: 1.,
            phase_evaporation: 1.,
            phase_condensation_energy: 10.,
            phase_evaporation_energy: 10.,
            litter_condensation_energy: 7.,
            litter_evaporation_energy: 7.,
            ..Ledger::default()
        };
        assert!(!gross.agrees(Ledger::default(), 1.));
    }

    #[test]
    fn may_night_response_uses_the_sealed_sky_and_cover_scale() {
        let f = (0.00036_f64).tanh();
        let cold = radiation(Optics::MayNight(f), 7.5, 265., 280.).unwrap();
        let warm = radiation(Optics::MayNight(f), 7.5, 270., 280.).unwrap();
        assert_eq!(cold[0].to_bits(), 0.0_f64.to_bits());
        assert_eq!(cold[2].to_bits(), 0.0_f64.to_bits());
        assert!(cold[1] > warm[1]);
        assert!(cold[3] > 0.);
        assert!(radiation(Optics::MayNight(f), 10., 268., 271.).is_ok());
        for (m, s, l) in [(10., 268., 267.), (11.1, 268., 271.), (10., 264., 270.)] {
            assert_eq!(
                radiation(Optics::MayNight(f), m, s, l),
                Err(Error::Unsupported("resolved optical domain"))
            );
        }
        let double = radiation(Optics::MayNight(2. * f), 7.5, 265., 280.).unwrap();
        assert_eq!(double.map(f64::to_bits), cold.map(|v| (2. * v).to_bits()));
    }

    #[test]
    fn may_sunrise_response_keeps_the_dark_half_hour_shortwave_free() {
        let f = (0.000_36_f64).tanh();
        let dark = radiation(
            Optics::MayDaylight {
                fraction: f,
                ordinal: 24,
            },
            10.,
            266.,
            269.,
        )
        .unwrap();
        let light = radiation(
            Optics::MayDaylight {
                fraction: f,
                ordinal: 25,
            },
            10.,
            266.,
            269.,
        )
        .unwrap();
        assert_eq!(dark[0].to_bits(), 0_f64.to_bits());
        assert_eq!(dark[2].to_bits(), 0_f64.to_bits());
        assert!(light[0] > 0. && light[2] < 0.);
        assert_eq!(dark[1].to_bits(), light[1].to_bits());
        assert_eq!(dark[3].to_bits(), light[3].to_bits());
    }
    #[test]
    fn may_daylight_requires_the_new_vapor_donor_and_bounded_optics() {
        for ordinal in 26..=31 {
            let optics = Optics::MayDaylight {
                fraction: 0.0006,
                ordinal,
            };
            let [snow, _, change, _] = radiation(optics, 10., 270., 276.).unwrap();
            assert!(snow > 0. && change < 0.);
            assert!(optics.accepts_cold_flux(-1e-9, 80., snow, change));
            assert!(!optics.accepts_cold_flux(1e-9, 80., snow, change));
            assert!(!optics.accepts_cold_flux(0., 80., snow, change));
            assert!(radiation(optics, 11_f64.next_up(), 270., 276.).is_err());
        }
        assert!(
            radiation(
                Optics::MayDaylight {
                    fraction: 0.0006,
                    ordinal: 32
                },
                10.,
                270.,
                276.
            )
            .is_err()
        );
    }
    #[test]
    fn resolved_error_budget_checks_each_receipt() {
        let a = Ledger::default();
        let mut b = a;
        b.water[3] = 6e-10;
        b.water[4] = 6e-10;
        assert!(!b.agrees(a, 0.5));
        assert!(b.agrees(a, 1.));
        b.faces[9] = 2e-6;
        assert!(!b.agrees(a, 1.));
    }

    // Revision 57 contract-derived RED controls.  The helper is deliberately
    // introduced only with the private two-event implementation below: before
    // that work this must fail to compile rather than accidentally exercise a
    // fabricated endpoint or old one-event result.
    fn phase57_actual_component_fixture() -> (
        NativeGroundConsumer,
        NativeGroundRunRequest,
        f64,
        serde_json::Value,
    ) {
        let reference_path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261223-native-release-domain-qualification-001/artifacts/reference-lower-phase-v5/result.json"
        );
        let reference_bytes = std::fs::read(reference_path).expect("frozen r57 reference bytes");
        assert_eq!(
            format!("{:x}", Sha256::digest(&reference_bytes)),
            "acda162ce68af32dedef82069ede383155e7750f47815a76619a2fc16b2ca95e",
            "frozen r57 reference identity"
        );
        let reference: serde_json::Value =
            serde_json::from_slice(&reference_bytes).expect("frozen r57 reference JSON");
        let manifest = &reference["manifest"];
        let p = &manifest["parameters"];
        let parameters = NativeGroundParameters {
            litter_depth_m: frozen_f64(p, &["litter_depth_m"]),
            litter_dry_density_kg_m3: frozen_f64(p, &["litter_dry_density_kg_m3"]),
            litter_specific_heat_j_kg_k: frozen_f64(p, &["litter_specific_heat_j_kg_k"]),
            soil_depth_m: frozen_f64s(p, &["soil_depth_m"]),
            soil_porosity: frozen_f64s(p, &["soil_porosity"]),
            soil_solid_heat_capacity_j_m3_k: frozen_f64s(p, &["soil_solid_heat_capacity_j_m3_k"]),
            soil_suction_m: frozen_f64s(p, &["soil_suction_m"]),
            soil_b: frozen_f64s(p, &["soil_b"]),
            soil_solid_k_w_m_k: frozen_f64s(p, &["soil_solid_k_w_m_k"]),
            soil_dry_k_w_m_k: frozen_f64s(p, &["soil_dry_k_w_m_k"]),
        };
        let candidate = &manifest["candidate"];
        let state = project_native_ground_seed(
            &parameters,
            &NativeGroundSeed {
                litter_enthalpy: AreaEnergy::try_new(frozen_f64(candidate, &["litter_H_j_m2"]))
                    .expect("actual litter H"),
                litter_raw_liquid: AreaMass::try_new(frozen_f64(candidate, &["litter_mass_kg_m2"]))
                    .expect("actual litter M"),
                litter_raw_ice: AreaMass::try_new(0.).expect("actual litter I"),
                soil_total_water: frozen_f64s(candidate, &["soil_water_kg_m2"])
                    .into_iter()
                    .map(|v| AreaMass::try_new(v).expect("actual soil M"))
                    .collect(),
                soil_enthalpy: frozen_f64s(candidate, &["soil_H_j_m2"])
                    .into_iter()
                    .map(|v| AreaEnergy::try_new(v).expect("actual soil H"))
                    .collect(),
            },
        )
        .expect("actual extracted owner");
        let owner = NativeGroundConsumer::new(parameters, state).expect("actual owner");
        let (_, mut interval, _, _) = generic_cold_fixture();
        let request = &manifest["request"];
        interval.interval.interval_id = request["interval_id"].as_u64().expect("interval");
        interval.start_time_s = frozen_f64(request, &["start_time_s"]);
        interval.duration_s = frozen_f64(request, &["duration_s"]);
        let forcing = &request["forcing"];
        interval.forcing.boundary_temperature =
            TemperatureKelvin::try_new(frozen_f64(forcing, &["boundary_temperature_k"]))
                .expect("air");
        interval.forcing.specific_humidity_kg_kg =
            frozen_f64(forcing, &["specific_humidity_kg_kg"]);
        interval.forcing.lw_down_w_m2 = frozen_f64(forcing, &["lw_down_w_m2"]);
        interval.forcing.rain_kg_m2_s = frozen_f64(forcing, &["rain_kg_m2_s"]);
        interval.forcing.ground_snow_kg_m2 = frozen_f64(forcing, &["ground_snow_kg_m2"]);
        let b = &request["boundary"];
        interval.boundary.pressure_pa = frozen_f64(b, &["pressure_pa"]);
        interval.boundary.wind_m_s = frozen_f64(b, &["wind_m_s"]);
        interval.boundary.reference_height_m = frozen_f64(b, &["reference_height_m"]);
        interval.boundary.displacement_m = frozen_f64(b, &["displacement_m"]);
        interval.boundary.momentum_roughness_m = frozen_f64(b, &["momentum_roughness_m"]);
        interval.boundary.ground_roughness_m = frozen_f64(b, &["ground_roughness_m"]);
        interval.boundary.emissivity = frozen_f64(b, &["emissivity_1"]);
        (
            owner,
            interval,
            frozen_f64(candidate, &["cover"]),
            reference,
        )
    }

    #[allow(
        clippy::float_cmp,
        reason = "The frozen R58 snow-store readback is an exact custody check."
    )]
    fn phase58_actual_generic_fixture() -> (
        NativeGroundConsumer,
        NativeGroundRunRequest,
        NativeGroundDrySnow,
        f64,
    ) {
        let (owner, interval, f, reference) = phase57_actual_component_fixture();
        let candidate = &reference["manifest"]["candidate"];
        let (_, _, mut snow, _) = generic_cold_fixture();
        snow = super::NativeGroundConsumer::generic_cold_store(
            &snow,
            frozen_f64(candidate, &["snow_tile_mass_kg_m2"]),
            frozen_f64(candidate, &["snow_H_j_m2"]),
            frozen_f64(candidate, &["snow_age_days"]),
        )
        .expect("canonical actual snow store");
        assert_eq!(
            snow.upper_mass().as_kg_m2(),
            frozen_f64(candidate, &["snow_tile_mass_kg_m2"]),
            "actual snow mass readback"
        );
        assert_eq!(
            snow.upper_enthalpy().as_j_m2(),
            frozen_f64(candidate, &["snow_H_j_m2"]),
            "actual snow enthalpy readback"
        );
        assert_eq!(
            snow.layer().settle_day_count,
            frozen_f64(candidate, &["snow_age_days"])
        );
        (owner, interval, snow, f)
    }

    #[test]
    #[allow(
        clippy::float_cmp,
        clippy::too_many_lines,
        reason = "The qualified warm-wet witness preserves exact input custody and all frozen endpoints together."
    )]
    fn phase58_warm_wet_no_event_generic_cold_regression() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261223-native-release-domain-qualification-001/artifacts/warm-wet-noevent-v1.json"
        );
        let bytes = std::fs::read(path).expect("warm wet fixture bytes");
        assert_eq!(
            format!("{:x}", Sha256::digest(&bytes)),
            "e0f62a3fb5c97a8edb74a7866e7ed0102367a7da59c0a46facb34c4b43f25191",
            "warm wet fixture identity"
        );
        let fixture: serde_json::Value = serde_json::from_slice(&bytes).expect("fixture JSON");
        let (mut owner, mut interval, snow, _) = phase58_actual_generic_fixture();
        let fraction = frozen_f64(&fixture["clock"]["cold"]["pre_cover"], &["fraction"]);
        let parameters = &fixture["native_parameters"];
        let expected_parameters = NativeGroundParameters {
            litter_depth_m: frozen_f64(parameters, &["litter_depth_m"]),
            litter_dry_density_kg_m3: frozen_f64(parameters, &["litter_dry_density_kg_m3"]),
            litter_specific_heat_j_kg_k: frozen_f64(parameters, &["litter_specific_heat_j_kg_k"]),
            soil_depth_m: frozen_f64s(parameters, &["soil_depth_m"]),
            soil_porosity: frozen_f64s(parameters, &["soil_porosity"]),
            soil_solid_heat_capacity_j_m3_k: frozen_f64s(
                parameters,
                &["soil_solid_heat_capacity_j_m3_k"],
            ),
            soil_suction_m: frozen_f64s(parameters, &["soil_suction_m"]),
            soil_b: frozen_f64s(parameters, &["soil_b"]),
            soil_solid_k_w_m_k: frozen_f64s(parameters, &["soil_solid_k_w_m_k"]),
            soil_dry_k_w_m_k: frozen_f64s(parameters, &["soil_dry_k_w_m_k"]),
        };
        assert_eq!(
            owner.parameters, expected_parameters,
            "fixture parameter identity"
        );

        let request = &fixture["request"];
        interval.interval.interval_id = request["interval_id"].as_u64().expect("interval id");
        interval.interval.provider_id = request["provider_id"].as_str().expect("provider").into();
        interval.interval.area_id = request["area_id"].as_str().expect("area").into();
        interval.start_time_s = f64::from(
            u32::try_from(
                fixture["clock"]["cold"]["identity"]["exact_start_seconds"]
                    .as_u64()
                    .expect("clock start"),
            )
            .expect("clock start fits exact f64 timestamp range"),
        );
        interval.duration_s = 1800.;
        let forcing = &request["forcing"];
        interval.forcing.boundary_temperature =
            TemperatureKelvin::try_new(frozen_f64(forcing, &["boundary_temperature_k"]))
                .expect("boundary temperature");
        interval.forcing.specific_humidity_kg_kg =
            frozen_f64(forcing, &["specific_humidity_kg_kg"]);
        interval.forcing.lw_down_w_m2 = frozen_f64(forcing, &["lw_down_w_m2"]);
        interval.forcing.sw_direct_vis_w_m2 = frozen_f64(forcing, &["sw_direct_vis_w_m2"]);
        interval.forcing.sw_diffuse_vis_w_m2 = frozen_f64(forcing, &["sw_diffuse_vis_w_m2"]);
        interval.forcing.sw_direct_nir_w_m2 = frozen_f64(forcing, &["sw_direct_nir_w_m2"]);
        interval.forcing.sw_diffuse_nir_w_m2 = frozen_f64(forcing, &["sw_diffuse_nir_w_m2"]);
        interval.forcing.rain_kg_m2_s = frozen_f64(forcing, &["rain_kg_m2_s"]);
        interval.forcing.ground_snow_kg_m2 = frozen_f64(forcing, &["ground_snow_kg_m2"]);
        interval.forcing.terminal_packet = forcing["terminal_packet"].as_bool().expect("terminal");
        let boundary = &request["boundary"];
        interval.boundary.provider_id = request["provider_id"].as_str().expect("provider").into();
        interval.boundary.area_id = request["area_id"].as_str().expect("area").into();
        interval.boundary.canopy_provider_id =
            boundary["canopy_provider_id"].as_str().map(str::to_owned);
        interval.boundary.pai = frozen_f64(boundary, &["pai_1"]);
        interval.boundary.pressure_pa = frozen_f64(boundary, &["pressure_pa"]);
        interval.boundary.wind_m_s = frozen_f64(boundary, &["wind_m_s"]);
        interval.boundary.reference_height_m = frozen_f64(boundary, &["reference_height_m"]);
        interval.boundary.displacement_m = frozen_f64(boundary, &["displacement_m"]);
        interval.boundary.momentum_roughness_m = frozen_f64(boundary, &["momentum_roughness_m"]);
        interval.boundary.ground_roughness_m = frozen_f64(boundary, &["ground_roughness_m"]);
        interval.boundary.vis_albedo = frozen_f64(boundary, &["vis_albedo_1"]);
        interval.boundary.nir_albedo = frozen_f64(boundary, &["nir_albedo_1"]);
        interval.boundary.emissivity = frozen_f64(boundary, &["emissivity_1"]);
        interval.boundary.neutral = boundary["neutral"].as_bool().expect("neutral");

        let pre = &fixture["clock"]["cold"]["ground"]["pre_state"];
        let litter = &pre["litter"];
        let mut state = owner.state.clone();
        state.litter = NativeGroundLitter {
            total_water: AreaMass::try_new(frozen_f64(litter, &["total_water_kg_m2"]))
                .expect("litter M"),
            capacity_state: NativeGroundCapacityState::Free,
            liquid: AreaMass::try_new(frozen_f64(litter, &["liquid_kg_m2"])).expect("litter W"),
            ice: AreaMass::try_new(frozen_f64(litter, &["ice_kg_m2"])).expect("litter I"),
            enthalpy: AreaEnergy::try_new(frozen_f64(litter, &["enthalpy_j_m2"]))
                .expect("litter H"),
            temperature: TemperatureKelvin::try_new(frozen_f64(litter, &["temperature_k"]))
                .expect("litter T"),
        };
        state.soil = pre["soil"]
            .as_array()
            .expect("ten soil rows")
            .iter()
            .map(|soil| NativeGroundSoilLayer {
                total_water: AreaMass::try_new(frozen_f64(soil, &["total_water_kg_m2"]))
                    .expect("soil M"),
                enthalpy: AreaEnergy::try_new(frozen_f64(soil, &["enthalpy_j_m2"]))
                    .expect("soil H"),
                temperature: TemperatureKelvin::try_new(frozen_f64(soil, &["temperature_k"]))
                    .expect("soil T"),
            })
            .collect();
        assert_eq!(state.soil.len(), 10);
        state
            .validate(&owner.parameters)
            .expect("pre-state validation");
        owner.state = state;
        let pre_snow = &fixture["clock"]["cold"]["pre_snow"];
        let snow = NativeGroundConsumer::generic_cold_store(
            &snow,
            frozen_f64(pre_snow, &["mass_kg_m2"]),
            frozen_f64(pre_snow, &["enthalpy_j_m2"]),
            frozen_f64(pre_snow, &["age_days"]),
        )
        .expect("pre snow");
        let radiation = &fixture["clock"]["cold"]["radiation"];
        let prepared = crate::ColdThermalPrepared::continuous_actual_longwave(
            fraction,
            frozen_f64(radiation, &["lw_down_w_m2"]),
        )
        .expect("longwave");
        let groups = frozen_f64s(radiation, &["clock_sw_w_m2"]);
        let solar = crate::native_ground::resolved::raw_optics::ColdSolarPrepared::continuous_actual_shortwave(
            fraction,
            groups.try_into().expect("four SW groups"),
            Some(frozen_f64(radiation, &["effective_cosine"])),
        )
        .expect("solar");
        assert!(prepared.supports(snow.upper_mass().as_kg_m2() / fraction));
        assert!(solar.supports(snow.upper_mass().as_kg_m2() / fraction));
        assert!(
            snow.upper_enthalpy().as_j_m2() <= 0.
                && (265.0..=TF).contains(
                    &(TF + snow.upper_enthalpy().as_j_m2()
                        / (2100. * snow.upper_mass().as_kg_m2()))
                )
        );
        assert_eq!(prepared.cover_fraction().to_bits(), fraction.to_bits());
        assert_eq!(solar.cover_fraction().to_bits(), fraction.to_bits());
        assert!(generic_cold_fixed_floor(&interval.boundary));
        assert_eq!(
            [
                interval.forcing.sw_direct_vis_w_m2,
                interval.forcing.sw_diffuse_vis_w_m2,
                interval.forcing.sw_direct_nir_w_m2,
                interval.forcing.sw_diffuse_nir_w_m2,
            ],
            solar.groups()
        );
        let (post, snow_mass, snow_heat, outcome) =
            super::generic_cold_clock(&owner, &interval, &snow, fraction, &prepared, &solar)
                .expect("warm wet GenericCold");
        let super::GenericColdOutcome::Cold { report, .. } = outcome else {
            panic!("warm wet GenericCold changed outcome");
        };
        let expected = &fixture["clock"]["cold"];
        let expected_ground = &expected["ground"]["post_state"];
        assert_eq!(post.soil.len(), 10);
        for (actual, expected) in post
            .soil
            .iter()
            .zip(expected_ground["soil"].as_array().unwrap())
        {
            assert!(
                (actual.enthalpy.as_j_m2() - frozen_f64(expected, &["enthalpy_j_m2"])).abs()
                    <= 1e-6
            );
            assert!(
                (actual.total_water.as_kg_m2() - frozen_f64(expected, &["total_water_kg_m2"]))
                    .abs()
                    <= 1e-9
            );
            assert!(
                (actual.temperature.as_kelvin() - frozen_f64(expected, &["temperature_k"])).abs()
                    <= 1e-9
            );
        }
        let expected_litter = &expected_ground["litter"];
        assert!(
            (post.litter.enthalpy.as_j_m2() - frozen_f64(expected_litter, &["enthalpy_j_m2"]))
                .abs()
                <= 1e-6
        );
        assert!(
            (post.litter.total_water.as_kg_m2()
                - frozen_f64(expected_litter, &["total_water_kg_m2"]))
            .abs()
                <= 1e-9
        );
        assert!(
            (post.litter.liquid.as_kg_m2() - frozen_f64(expected_litter, &["liquid_kg_m2"])).abs()
                <= 1e-9
        );
        assert!(
            (post.litter.ice.as_kg_m2() - frozen_f64(expected_litter, &["ice_kg_m2"])).abs()
                <= 1e-9
        );
        assert!(
            (post.litter.temperature.as_kelvin() - frozen_f64(expected_litter, &["temperature_k"]))
                .abs()
                <= 1e-9
        );
        let expected_snow = &expected["post_snow"];
        assert_eq!(
            snow.layer().density_kg_m3,
            frozen_f64(expected_snow, &["density_kg_m3"])
        );
        assert_eq!(
            snow_mass.to_bits(),
            frozen_f64(expected_snow, &["mass_kg_m2"]).to_bits()
        );
        assert!((snow_heat - frozen_f64(&expected["post_snow"], &["enthalpy_j_m2"])).abs() <= 1e-6);
        assert!((report.age_days - frozen_f64(expected_snow, &["age_days"])).abs() <= 1e-9);
    }

    #[allow(
        unreachable_patterns,
        reason = "R58's new public outcome is intentionally absent while this behavioral RED is red."
    )]
    fn phase58_is_new_public_outcome(outcome: &super::GenericColdOutcome) -> bool {
        matches!(outcome, super::GenericColdOutcome::LitterPhaseV7(_))
    }

    /// Contract-derived R58 behavioral RED through the ordinary `GenericCold`
    /// entry. Current production reaches the R57 custody hold instead.
    #[test]
    #[allow(
        clippy::float_cmp,
        clippy::too_many_lines,
        reason = "The qualified R58 full-clock witness retains exact history joins and frozen custody values."
    )]
    fn phase58_actual_two_event_clock_publication_red() {
        let (owner, interval, snow, f) = phase58_actual_generic_fixture();
        let prepared = crate::ColdThermalPrepared::continuous_actual_longwave(
            f,
            interval.forcing.lw_down_w_m2,
        )
        .expect("actual longwave");
        let solar = crate::native_ground::resolved::raw_optics::ColdSolarPrepared::continuous_actual_shortwave(
            f,
            [0.; 4],
            None,
        )
        .expect("actual zero shortwave");
        let accepted = super::generic_cold_clock(&owner, &interval, &snow, f, &prepared, &solar)
            .expect("R58 requires accepted actual GenericCold publication result");
        assert!(
            phase58_is_new_public_outcome(&accepted.3),
            "R58 public history outcome"
        );
        let super::GenericColdOutcome::LitterPhaseV7(history) = &accepted.3 else {
            panic!("R58 owned history");
        };
        let receipt = super::super::NativeGroundConsumer::generic_litter_phase_receipt(history);
        let report = super::super::NativeGroundConsumer::generic_litter_phase_report(history)
            .expect("production report projection");
        assert_eq!(receipt.accepted_steps, history.history.accepted_pairs);
        assert_eq!(report.accepted_pairs, history.history.accepted_pairs);
        assert_eq!(report.rejected_pairs, history.history.rejected_pairs);
        assert_eq!(
            history.history.intervals.len(),
            3,
            "warm/plateau/cold intervals"
        );
        assert_eq!(history.history.intervals[0].start_elapsed_s, 0.);
        assert_eq!(history.history.intervals[2].end_elapsed_s, 1800.);
        assert!(history.event.is_some() && history.lower_event.is_some());
        for interval in &history.history.intervals {
            assert!(interval.raw.iter().all(|value| value.is_finite()));
            assert_eq!(interval.snow_sw_j_m2, 0., "frozen zero-SW forcing");
            assert!(interval.snow_age_increment_days.is_finite());
            assert!(interval.assertions.snow_mass_residual_kg_m2.abs() <= 1e-9);
            assert!(interval.assertions.litter_mass_residual_kg_m2.abs() <= 1e-9);
            assert!(interval.assertions.litter_liquid_residual_kg_m2.abs() <= 1e-9);
            assert!(interval.assertions.litter_ice_residual_kg_m2.abs() <= 1e-9);
            assert!(interval.assertions.snow_energy_residual_j_m2.abs() <= 1e-6);
            assert!(
                interval
                    .assertions
                    .litter_physical_energy_residual_j_m2
                    .abs()
                    <= 1e-6
            );
            assert!(
                interval
                    .assertions
                    .soil_energy_residual_j_m2
                    .iter()
                    .all(|v| v.abs() <= 1e-6)
            );
            assert!(
                interval
                    .assertions
                    .soil_water_residual_kg_m2
                    .iter()
                    .all(|v| v.abs() <= 1e-9)
            );
            assert!(interval.assertions.column_water_residual_kg_m2.abs() <= 1e-9);
            assert!(interval.assertions.column_energy_residual_j_m2.abs() <= 1e-6);
            assert!(interval.assertions.snow_age_residual_days.abs() <= 1e-9);
        }
        let whole = &history.history.whole;
        assert!(whole.assertions.snow_mass_residual_kg_m2.abs() <= 1e-9);
        assert!(whole.assertions.litter_mass_residual_kg_m2.abs() <= 1e-9);
        assert!(whole.assertions.litter_liquid_residual_kg_m2.abs() <= 1e-9);
        assert!(whole.assertions.litter_ice_residual_kg_m2.abs() <= 1e-9);
        assert!(
            whole
                .assertions
                .soil_water_residual_kg_m2
                .iter()
                .all(|v| v.abs() <= 1e-9)
        );
        assert!(whole.assertions.column_water_residual_kg_m2.abs() <= 1e-9);
        assert!(whole.assertions.snow_energy_residual_j_m2.abs() <= 1e-6);
        assert!(whole.assertions.litter_physical_energy_residual_j_m2.abs() <= 1e-6);
        assert!(
            whole
                .assertions
                .soil_energy_residual_j_m2
                .iter()
                .all(|v| v.abs() <= 1e-6)
        );
        assert!(whole.assertions.column_energy_residual_j_m2.abs() <= 1e-6);
        assert!(whole.assertions.snow_age_residual_days.abs() <= 1e-9);
        assert!(
            history
                .history
                .snapshots
                .windows(2)
                .all(|pair| pair[0].1.snow.age_days <= pair[1].1.snow.age_days),
            "absolute snapshot ages join in clock order"
        );
        assert!(
            history
                .history
                .snapshots
                .iter()
                .all(|(_, snapshot)| snapshot.soil.iter().all(|soil| soil.total_water_kg_m2 > 0.)),
            "actual nonzero soil-water snapshots"
        );
        assert_ne!(
            whole.assertions.litter_caloric_projection_j_m2, 0.,
            "lower continuation retains its caloric/physical offset"
        );
        let mut poisoned_end = whole.end_state.clone();
        poisoned_end.snow.age_days += 1e-4;
        let poisoned_age = super::assertions_from_snapshots(
            &whole.start_state,
            &poisoned_end,
            &whole.raw,
            whole.snow_sw_j_m2,
            whole.litter_sw_j_m2,
            whole.snow_age_increment_days,
        );
        assert!(
            poisoned_age.snow_age_residual_days.abs() > 1e-9,
            "age assertion uses absolute endpoints"
        );
        poisoned_end.litter.physical_enthalpy_j_m2 += 1.;
        let poisoned_energy = super::assertions_from_snapshots(
            &whole.start_state,
            &poisoned_end,
            &whole.raw,
            whole.snow_sw_j_m2,
            whole.litter_sw_j_m2,
            whole.snow_age_increment_days,
        );
        assert!(poisoned_energy.litter_physical_energy_residual_j_m2.abs() > 1e-6);
        assert_ne!(
            poisoned_energy.litter_caloric_projection_j_m2,
            whole.assertions.litter_caloric_projection_j_m2
        );
        let reference_path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261223-native-release-domain-qualification-001/artifacts/reference-full-clock-v2/result.json"
        );
        let bytes = std::fs::read(reference_path).expect("full-clock reference bytes");
        assert_eq!(
            format!("{:x}", Sha256::digest(&bytes)),
            "fb7b7b541c6742ec7f8748da1fef0f3cc1334ae133ab7c780cc39d7f8344664c",
            "full-clock reference identity"
        );
        let reference: serde_json::Value =
            serde_json::from_slice(&bytes).expect("full-clock reference JSON");
        for arm in reference["arms"].as_array().expect("full-clock arms") {
            for (label, actual, expected) in [
                (
                    "upper age",
                    history.history.snapshots[1].1.snow.age_days,
                    arm["age_days"]["upper"].as_f64().expect("upper age"),
                ),
                (
                    "lower age",
                    history.history.snapshots[2].1.snow.age_days,
                    arm["age_days"]["lower"].as_f64().expect("lower age"),
                ),
                (
                    "cold age",
                    history.history.snapshots[3].1.snow.age_days,
                    arm["age_days"]["cold"].as_f64().expect("cold age"),
                ),
            ] {
                assert!(
                    (actual - expected).abs() <= 1e-9,
                    "{label}: {actual} != {expected}"
                );
            }
            for (phase, interval) in [
                ("warm", &history.history.intervals[0]),
                ("plateau", &history.history.intervals[1]),
                ("cold", &history.history.intervals[2]),
            ] {
                let endpoint = &arm["intervals"][phase]["end_43"];
                let raw = &arm["intervals"][phase]["delta_43"];
                for index in 0..43 {
                    let actual = if index < 14 {
                        interval.end_owner[index]
                    } else {
                        interval.raw[index]
                    };
                    let expected = if index < 14 {
                        endpoint[index].as_f64()
                    } else {
                        raw[index].as_f64()
                    }
                    .expect("reference interval coordinate");
                    let tolerance = if matches!(index, 0 | 2 | 14..=19 | 41 | 42) {
                        1e-9
                    } else {
                        1e-6
                    };
                    assert!(
                        (actual - expected).abs() <= tolerance,
                        "{phase} raw {index}: {actual} != {expected}"
                    );
                }
            }
            let endpoint = arm["cold_endpoint_state"]
                .as_array()
                .expect("43 endpoint values");
            for (label, actual, expected, tolerance) in [
                (
                    "snow mass",
                    accepted.1,
                    endpoint[0].as_f64().expect("snow M"),
                    1e-9,
                ),
                (
                    "snow enthalpy",
                    accepted.2,
                    endpoint[1].as_f64().expect("snow H"),
                    1e-6,
                ),
                (
                    "litter mass",
                    accepted.0.litter.total_water.as_kg_m2(),
                    endpoint[2].as_f64().expect("litter M"),
                    1e-9,
                ),
                (
                    "litter enthalpy",
                    accepted.0.litter.enthalpy.as_j_m2(),
                    endpoint[3].as_f64().expect("litter H"),
                    1e-6,
                ),
            ] {
                assert!(
                    (actual - expected).abs() <= tolerance,
                    "{label}: {actual} != {expected}"
                );
            }
            for (index, soil) in accepted.0.soil.iter().enumerate() {
                let expected = endpoint[index + 4].as_f64().expect("soil H");
                assert!(
                    (soil.enthalpy.as_j_m2() - expected).abs() <= 1e-6,
                    "soil {index}"
                );
            }
        }
    }

    /// Canonical R58 owner snapshot for the shared thermal-reducer RED.  This
    /// is audit history, not the ordinary ground state: both caloric and
    /// physical litter coordinates remain explicit.
    fn phase58_owner_snapshot_value(snapshot: &super::LitterPhaseOwnerSnapshot) -> Value {
        json!({
            "litter": {
                "total_kg_m2": snapshot.litter.total_kg_m2,
                "liquid_kg_m2": snapshot.litter.liquid_kg_m2,
                "ice_kg_m2": snapshot.litter.ice_kg_m2,
                "caloric_enthalpy_j_m2": snapshot.litter.caloric_enthalpy_j_m2,
                "physical_enthalpy_j_m2": snapshot.litter.physical_enthalpy_j_m2,
                "temperature_k": snapshot.litter.temperature_k,
                "capacity_state": match snapshot.litter.capacity_state {
                    NativeGroundCapacityState::Free => "Free",
                    NativeGroundCapacityState::CapacityActive => "CapacityActive",
                },
            },
            "snow": {
                "mass_kg_m2": snapshot.snow.mass_kg_m2,
                "enthalpy_j_m2": snapshot.snow.enthalpy_j_m2,
                "temperature_k": snapshot.snow.temperature_k,
                "age_days": snapshot.snow.age_days,
            },
            "soil": snapshot.soil.iter().map(|soil| json!({
                "enthalpy_j_m2": soil.enthalpy_j_m2,
                "total_water_kg_m2": soil.total_water_kg_m2,
                "temperature_k": soil.temperature_k,
                "liquid_kg_m2": soil.liquid_kg_m2,
                "ice_kg_m2": soil.ice_kg_m2,
            })).collect::<Vec<_>>(),
        })
    }

    /// Existing ordinary ground grammar, retaining caloric H. Physical H is
    /// history-only and must never replace the committed ordinary coordinate.
    fn phase58_ground_state_value(snapshot: &super::LitterPhaseOwnerSnapshot) -> Value {
        json!({
            "litter": {
                "enthalpy_j_m2": snapshot.litter.caloric_enthalpy_j_m2,
                "total_water_kg_m2": snapshot.litter.total_kg_m2,
                "liquid_kg_m2": snapshot.litter.liquid_kg_m2,
                "ice_kg_m2": snapshot.litter.ice_kg_m2,
                "temperature_k": snapshot.litter.temperature_k,
                "capacity_state": match snapshot.litter.capacity_state {
                    NativeGroundCapacityState::Free => "Free",
                    NativeGroundCapacityState::CapacityActive => "CapacityActive",
                },
            },
            "soil": snapshot.soil.iter().map(|soil| json!({
                "enthalpy_j_m2": soil.enthalpy_j_m2,
                "total_water_kg_m2": soil.total_water_kg_m2,
                "temperature_k": soil.temperature_k,
                "liquid_kg_m2": soil.liquid_kg_m2,
                "ice_kg_m2": soil.ice_kg_m2,
            })).collect::<Vec<_>>(),
        })
    }

    /// The existing ground receipt carrier holds all R58 aliases exactly once.
    fn phase58_reducer_ground_value(
        start: &super::LitterPhaseOwnerSnapshot,
        end: &super::LitterPhaseOwnerSnapshot,
        receipt: &super::super::NativeGroundReceipt,
    ) -> Value {
        let ledger = &receipt.ledger;
        json!({
            "pre_state": phase58_ground_state_value(start),
            "post_state": phase58_ground_state_value(end),
            "ledger": {
                "liquid_in_kg_m2": ledger.liquid_in,
                "liquid_out_kg_m2": ledger.liquid_out,
                "ice_in_kg_m2": ledger.ice_in,
                "ice_out_kg_m2": ledger.ice_out,
                "rain_mass_in_kg_m2": ledger.rain_mass_in,
                "drain_mass_out_kg_m2": ledger.drain_mass_out,
                "litter_melt_kg_m2": ledger.melt,
                "litter_freeze_kg_m2": ledger.freeze,
                "q_sw_j_m2": receipt.q_sw,
                "q_lw_j_m2": receipt.q_lw,
                "sensible_j_m2": receipt.sensible,
                "liquid_energy_in_j_m2": ledger.liquid_energy_in,
                "liquid_energy_out_j_m2": ledger.liquid_energy_out,
                "ice_energy_in_j_m2": ledger.ice_energy_in,
                "ice_energy_out_j_m2": ledger.ice_energy_out,
                "rain_energy_in_j_m2": ledger.rain_energy_in,
                "drain_energy_out_j_m2": ledger.drain_energy_out,
                "vapor_energy_in_j_m2": ledger.vapor_energy_in,
                "vapor_energy_out_j_m2": ledger.vapor_energy_out,
            },
            "top_litter_debit_j_m2": receipt.top_litter_debit,
            "top_soil_credit_j_m2": receipt.top_soil_credit,
            "internal_owner_debits_j_m2": receipt.internal_owner_debits,
            "internal_receiver_credits_j_m2": receipt.internal_receiver_credits,
            "snow_contact_out_j_m2": receipt.snow_contact_out,
            "soil_melt_kg_m2": receipt.soil_melt,
            "soil_freeze_kg_m2": receipt.soil_freeze,
        })
    }

    fn phase58_raw_value(
        raw: &[f64; 43],
        snow_sw_j_m2: f64,
        litter_sw_j_m2: f64,
        age: f64,
    ) -> Value {
        json!({
            "snow_frost_in_kg_m2": raw[14],
            "snow_sublimation_out_kg_m2": raw[15],
            "snow_vapor_energy_in_j_m2": raw[20],
            "snow_vapor_energy_out_j_m2": raw[21],
            "litter_liquid_vapor_in_kg_m2": raw[16],
            "litter_liquid_vapor_out_kg_m2": raw[17],
            "litter_liquid_vapor_energy_in_j_m2": raw[22],
            "litter_liquid_vapor_energy_out_j_m2": raw[23],
            "litter_ice_vapor_in_kg_m2": raw[18],
            "litter_ice_vapor_out_kg_m2": raw[19],
            "litter_ice_vapor_energy_in_j_m2": raw[24],
            "litter_ice_vapor_energy_out_j_m2": raw[25],
            "litter_gross_melt_kg_m2": raw[41],
            "litter_gross_freeze_kg_m2": raw[42],
            "snow_sw_j_m2": snow_sw_j_m2,
            "snow_lw_j_m2": raw[26],
            "snow_sensible_in_j_m2": raw[28],
            "litter_sw_j_m2": litter_sw_j_m2,
            "litter_lw_j_m2": raw[27],
            "litter_sensible_in_j_m2": raw[29],
            "litter_to_snow_j_m2": raw[30],
            "soil_faces_down_j_m2": &raw[31..41],
            "snow_age_increment_days": age,
        })
    }

    fn phase58_assertions_value(assertions: &super::LitterPhaseAssertions) -> Value {
        json!({
            "snow_mass_kg_m2": assertions.snow_mass_residual_kg_m2,
            "litter_mass_kg_m2": assertions.litter_mass_residual_kg_m2,
            "litter_liquid_kg_m2": assertions.litter_liquid_residual_kg_m2,
            "litter_ice_kg_m2": assertions.litter_ice_residual_kg_m2,
            "soil_water_kg_m2": assertions.soil_water_residual_kg_m2,
            "column_water_kg_m2": assertions.column_water_residual_kg_m2,
            "snow_energy_j_m2": assertions.snow_energy_residual_j_m2,
            "litter_physical_energy_j_m2": assertions.litter_physical_energy_residual_j_m2,
            "soil_energy_j_m2": assertions.soil_energy_residual_j_m2,
            "column_energy_j_m2": assertions.column_energy_residual_j_m2,
            "litter_caloric_projection_j_m2": assertions.litter_caloric_projection_j_m2,
            "snow_age_days": assertions.snow_age_residual_days,
        })
    }

    fn phase58_regime_name(regime: super::LitterPhaseRegime) -> &'static str {
        match regime {
            super::LitterPhaseRegime::Warm => "warm",
            super::LitterPhaseRegime::Plateau => "plateau",
            super::LitterPhaseRegime::UpperBoundary => "upper_boundary",
            super::LitterPhaseRegime::LowerBoundary => "lower_boundary",
            super::LitterPhaseRegime::Cold => "cold",
        }
    }

    /// Behavioral RED for the shared thermal reducer only. This is one actual
    /// accepted R58 clock; it deliberately makes no 48-clock daily or public
    /// V7-body claim. The internal reducer projection abbreviates outer and
    /// snow custody, while retaining every history/receipt/report exchange.
    #[test]
    #[allow(
        clippy::float_cmp,
        clippy::too_many_lines,
        reason = "The one-clock RED binds exact frozen owner aliases before the shared V7 mapper exists."
    )]
    fn phase58_actual_history_is_admitted_by_shared_thermal_reducer_red() {
        let (owner, interval, snow, fraction) = phase58_actual_generic_fixture();
        let prepared = crate::ColdThermalPrepared::continuous_actual_longwave(
            fraction,
            interval.forcing.lw_down_w_m2,
        )
        .expect("actual longwave");
        let solar = crate::native_ground::resolved::raw_optics::ColdSolarPrepared::continuous_actual_shortwave(
            fraction,
            [0.; 4],
            None,
        )
        .expect("actual zero shortwave");
        let accepted =
            super::generic_cold_clock(&owner, &interval, &snow, fraction, &prepared, &solar)
                .expect("accepted R58 GenericCold outcome");
        let super::GenericColdOutcome::LitterPhaseV7(history) = &accepted.3 else {
            panic!("actual fixture must retain R58 history");
        };
        let receipt = super::super::NativeGroundConsumer::generic_litter_phase_receipt(history);
        let report = super::super::NativeGroundConsumer::generic_litter_phase_report(history)
            .expect("production report projection");
        let whole = &history.history.whole;
        let raw = &whole.raw;
        let mut ordered_raw = [0.; 43];
        let (mut ordered_snow_sw, mut ordered_litter_sw, mut ordered_age) = (0., 0., 0.);
        for interval in &history.history.intervals {
            for (whole, value) in ordered_raw.iter_mut().zip(interval.raw) {
                *whole += value;
            }
            ordered_snow_sw += interval.snow_sw_j_m2;
            ordered_litter_sw += interval.litter_sw_j_m2;
            ordered_age += interval.snow_age_increment_days;
        }
        assert_eq!(
            ordered_raw, whole.raw,
            "whole raw is the ordered interval fold"
        );
        assert_eq!(ordered_snow_sw, whole.snow_sw_j_m2);
        assert_eq!(ordered_litter_sw, whole.litter_sw_j_m2);
        assert_eq!(ordered_age, whole.snow_age_increment_days);
        assert_eq!(
            receipt.energy_ownership,
            crate::NativeGroundEnergyOwnership::SeparateLitter
        );
        assert_eq!(receipt.q_sw, whole.litter_sw_j_m2);
        assert_eq!(receipt.q_lw, raw[27]);
        assert_eq!(receipt.sensible, -raw[29]);
        assert_eq!(receipt.snow_contact_out, raw[30]);
        assert_eq!(receipt.ledger.liquid_in, raw[16]);
        assert_eq!(receipt.ledger.liquid_out, raw[17]);
        assert_eq!(receipt.ledger.ice_in, raw[18]);
        assert_eq!(receipt.ledger.ice_out, raw[19]);
        assert_eq!(receipt.ledger.vapor_energy_in, raw[22] + raw[24]);
        assert_eq!(receipt.ledger.vapor_energy_out, raw[23] + raw[25]);
        assert_eq!(receipt.ledger.melt, raw[41]);
        assert_eq!(receipt.ledger.freeze, raw[42]);
        assert_eq!(receipt.top_conduction, raw[31]);
        assert_eq!(receipt.top_litter_debit, raw[31]);
        assert_eq!(receipt.top_soil_credit, -raw[31]);
        assert_eq!(receipt.internal_conduction.as_slice(), &raw[32..41]);
        assert_eq!(receipt.internal_owner_debits.as_slice(), &raw[32..41]);
        assert_eq!(
            receipt.internal_receiver_credits,
            raw[32..41].iter().map(|value| -value).collect::<Vec<_>>(),
        );
        assert_eq!(report.frost.as_kg_m2(), raw[14]);
        assert_eq!(report.sublimation.as_kg_m2(), raw[15]);
        assert_eq!(report.snow_lw.as_j_m2(), raw[26]);
        assert_eq!(report.litter_to_snow.as_j_m2(), raw[30]);
        assert_eq!(report.age_days, whole.end_state.snow.age_days);
        assert!(
            (report.age_days - whole.start_state.snow.age_days - whole.snow_age_increment_days)
                .abs()
                <= 1e-9,
            "reported age preserves the whole raw age integral"
        );
        assert_eq!(report.accepted_pairs, history.history.accepted_pairs);
        assert_eq!(report.rejected_pairs, history.history.rejected_pairs);
        assert_eq!(receipt.ledger.rain_mass_in, 0.);
        assert_eq!(receipt.ledger.rain_energy_in, 0.);
        assert_eq!(receipt.ledger.drain_mass_out, 0.);
        assert_eq!(receipt.ledger.drain_energy_out, 0.);
        assert_eq!(receipt.ledger.inward_snow_drain_mass, 0.);
        assert_eq!(receipt.ledger.inward_snow_drain_energy, 0.);
        assert!(receipt.soil_melt.iter().all(|value| *value == 0.));
        assert!(receipt.soil_freeze.iter().all(|value| *value == 0.));
        assert!(receipt.capacity_contacts.is_empty());
        assert!(!receipt.warm_zero_ice_witness);

        // The fixture supplies the actual interval start/duration; this
        // reducer-only identity has no daily-continuation implication.
        assert_eq!(
            interval.start_time_s.to_bits(),
            f64::from(93_600_u32).to_bits()
        );
        assert_eq!(interval.duration_s.to_bits(), 1800_f64.to_bits());
        let events = [
            ("upper", history.event.as_ref()),
            ("lower", history.lower_event.as_ref()),
        ]
        .into_iter()
        .filter_map(|(kind, event)| {
            event.map(|(elapsed_s, _)| {
                let (_, state) = history
                    .history
                    .snapshots
                    .iter()
                    .find(|(time_s, _)| time_s.to_bits() == elapsed_s.to_bits())
                    .expect("event snapshot retained by accepted history");
                json!({
                    "kind": kind,
                    "elapsed_s": elapsed_s,
                    "state": phase58_owner_snapshot_value(state),
                })
            })
        })
        .collect::<Vec<_>>();
        let record = json!({
            "kind": "litter_phase_v7",
            "litter_phase": {
                "identity": {
                    "tile": 0_u64,
                    "provider": 0_u64,
                    "ordinal": 52_u64,
                    "exact_start_seconds": 93_600_u64,
                    "exact_end_seconds": 95_400_u64,
                },
                "ground": phase58_reducer_ground_value(
                    &whole.start_state,
                    &whole.end_state,
                    &receipt,
                ),
                "pre_snow": {
                    "mass_kg_m2": whole.start_state.snow.mass_kg_m2,
                    "enthalpy_j_m2": whole.start_state.snow.enthalpy_j_m2,
                    "temperature_k": whole.start_state.snow.temperature_k,
                    "thickness_m": whole.start_state.snow.mass_kg_m2 / 100.,
                    "density_kg_m3": 100.,
                    "age_days": whole.start_state.snow.age_days,
                },
                "post_snow": {
                    "mass_kg_m2": whole.end_state.snow.mass_kg_m2,
                    "enthalpy_j_m2": whole.end_state.snow.enthalpy_j_m2,
                    "temperature_k": whole.end_state.snow.temperature_k,
                    "thickness_m": whole.end_state.snow.mass_kg_m2 / 100.,
                    "density_kg_m3": 100.,
                    "age_days": whole.end_state.snow.age_days,
                },
                "endpoint_receipt": Value::Null,
                "snow": {
                    "frost_kg_m2": report.frost.as_kg_m2(),
                    "sublimation_kg_m2": report.sublimation.as_kg_m2(),
                    "vapor_in_j_m2": report.vapor_in.as_j_m2(),
                    "vapor_out_j_m2": report.vapor_out.as_j_m2(),
                    "sw_j_m2": report.snow_sw.as_j_m2(),
                    "lw_j_m2": report.snow_lw.as_j_m2(),
                    "sensible_in_j_m2": report.snow_sensible.as_j_m2(),
                    "contact_in_j_m2": report.litter_to_snow.as_j_m2(),
                },
                "phase_history": {
                    "initial_regime": phase58_regime_name(history.history.initial_regime),
                    "final_regime": phase58_regime_name(history.history.final_regime),
                    "events": events,
                    "intervals": history.history.intervals.iter().enumerate().map(|(index, part)| {
                        let phase = phase58_regime_name(part.regime);
                        assert!(matches!(phase, "warm" | "plateau" | "cold"));
                        let (_, start_state) = &history.history.snapshots[index];
                        let (_, end_state) = &history.history.snapshots[index + 1];
                        json!({
                            "phase": phase,
                            "start_elapsed_s": part.start_elapsed_s,
                            "end_elapsed_s": part.end_elapsed_s,
                            "start_state": phase58_owner_snapshot_value(start_state),
                            "end_state": phase58_owner_snapshot_value(end_state),
                            "raw": phase58_raw_value(
                                &part.raw,
                                part.snow_sw_j_m2,
                                part.litter_sw_j_m2,
                                part.snow_age_increment_days,
                            ),
                            "assertions": phase58_assertions_value(&part.assertions),
                        })
                    }).collect::<Vec<_>>(),
                    "whole": {
                        "start_state": phase58_owner_snapshot_value(&whole.start_state),
                        "end_state": phase58_owner_snapshot_value(&whole.end_state),
                        "raw": phase58_raw_value(
                            &whole.raw,
                            whole.snow_sw_j_m2,
                            whole.litter_sw_j_m2,
                            whole.snow_age_increment_days,
                        ),
                        "assertions": phase58_assertions_value(&whole.assertions),
                    },
                },
            },
        });

        // Each rejection mutates the same accepted GenericCold-derived record;
        // no synthetic thermal history is used for this decoder RED.
        for (label, mutate) in [
            (
                "face",
                Box::new(|value: &mut Value| {
                    value["litter_phase"]["phase_history"]["whole"]["raw"]["soil_faces_down_j_m2"]
                        [0] = json!(1.);
                }) as Box<dyn Fn(&mut Value)>,
            ),
            (
                "whole_fold",
                Box::new(|value: &mut Value| {
                    value["litter_phase"]["phase_history"]["whole"]["raw"]["litter_sensible_in_j_m2"] =
                        json!(1.);
                }),
            ),
            (
                "endpoint",
                Box::new(|value: &mut Value| {
                    value["litter_phase"]["endpoint_receipt"] =
                        json!({"mass_kg_m2": 1., "enthalpy_j_m2": 1.});
                }),
            ),
            (
                "assertion",
                Box::new(|value: &mut Value| {
                    value["litter_phase"]["phase_history"]["whole"]["assertions"]["snow_mass_kg_m2"] =
                        json!(1.);
                }),
            ),
            (
                "age",
                Box::new(|value: &mut Value| {
                    value["litter_phase"]["phase_history"]["whole"]["raw"]["snow_age_increment_days"] =
                        json!(1.);
                }),
            ),
            (
                "event",
                Box::new(|value: &mut Value| {
                    value["litter_phase"]["phase_history"]["events"][0]["elapsed_s"] = json!(1.);
                }),
            ),
            (
                "unknown",
                Box::new(|value: &mut Value| {
                    value["litter_phase"]["phase_history"]["whole"]["raw"]["poison"] = json!(0.);
                }),
            ),
            (
                "missing",
                Box::new(|value: &mut Value| {
                    value["litter_phase"]["phase_history"]["whole"]["raw"]
                        .as_object_mut()
                        .expect("fixture raw object")
                        .remove("snow_sw_j_m2");
                }),
            ),
        ] {
            let mut poisoned = record.clone();
            mutate(&mut poisoned);
            assert!(
                crate::native_energy_v4::validate_thermal_record(&poisoned).is_err(),
                "{label}"
            );
        }

        // These are direct public-history custody mutations, not inverse
        // probes: the raw physical exchange remains byte-identical while the
        // only altered aliases are the copied Hphys/Hcal projection fields.
        let mut zero_offset = record.clone();
        let history = &mut zero_offset["litter_phase"]["phase_history"];
        let raw_before = history["intervals"]
            .as_array()
            .expect("intervals")
            .iter()
            .map(|interval| interval["raw"].clone())
            .collect::<Vec<_>>();
        for interval in history["intervals"].as_array_mut().expect("intervals") {
            for endpoint in ["start_state", "end_state"] {
                let litter = &mut interval[endpoint]["litter"];
                litter["physical_enthalpy_j_m2"] = json!(
                    litter["physical_enthalpy_j_m2"]
                        .as_f64()
                        .expect("physical H")
                        + 1.
                );
            }
            let assertion = &mut interval["assertions"]["litter_caloric_projection_j_m2"];
            *assertion = json!(assertion.as_f64().expect("projection") - 1.);
        }
        for event in history["events"].as_array_mut().expect("events") {
            let litter = &mut event["state"]["litter"];
            litter["physical_enthalpy_j_m2"] =
                json!(litter["physical_enthalpy_j_m2"].as_f64().expect("event H") + 1.);
        }
        for endpoint in ["start_state", "end_state"] {
            let litter = &mut history["whole"][endpoint]["litter"];
            litter["physical_enthalpy_j_m2"] = json!(
                litter["physical_enthalpy_j_m2"]
                    .as_f64()
                    .expect("whole physical H")
                    + 1.
            );
        }
        let assertion = &mut history["whole"]["assertions"]["litter_caloric_projection_j_m2"];
        *assertion = json!(assertion.as_f64().expect("whole projection") - 1.);
        assert_eq!(
            raw_before,
            history["intervals"]
                .as_array()
                .expect("intervals")
                .iter()
                .map(|interval| interval["raw"].clone())
                .collect::<Vec<_>>(),
            "zero-offset mutation does not alter physical raw operands"
        );
        assert!(crate::native_energy_v4::validate_thermal_record(&zero_offset).is_err());

        let mut retained_lower_offset = record.clone();
        let history = &mut retained_lower_offset["litter_phase"]["phase_history"];
        let raw_before = history["whole"]["raw"].clone();
        let last = history["intervals"]
            .as_array_mut()
            .expect("intervals")
            .last_mut()
            .expect("last interval");
        let litter = &mut last["end_state"]["litter"];
        litter["caloric_enthalpy_j_m2"] = json!(
            litter["caloric_enthalpy_j_m2"]
                .as_f64()
                .expect("final Hcal")
                + 1.
        );
        let assertion = &mut last["assertions"]["litter_caloric_projection_j_m2"];
        *assertion = json!(assertion.as_f64().expect("final projection") + 1.);
        let litter = &mut history["whole"]["end_state"]["litter"];
        litter["caloric_enthalpy_j_m2"] = json!(
            litter["caloric_enthalpy_j_m2"]
                .as_f64()
                .expect("whole Hcal")
                + 1.
        );
        let assertion = &mut history["whole"]["assertions"]["litter_caloric_projection_j_m2"];
        *assertion = json!(assertion.as_f64().expect("whole projection") + 1.);
        assert_eq!(
            history["whole"]["raw"], raw_before,
            "retained-offset mutation keeps raw operands"
        );
        let ground = &mut retained_lower_offset["litter_phase"]["ground"]["post_state"]["litter"];
        ground["enthalpy_j_m2"] =
            json!(ground["enthalpy_j_m2"].as_f64().expect("ground Hcal") + 1.);
        assert!(crate::native_energy_v4::validate_thermal_record(&retained_lower_offset).is_err());
        crate::native_energy_v4::validate_litter_phase_history_snapshots(
            &record,
            &owner.parameters,
        )
        .expect("actual accepted R58 history passes canonical snapshot admission");
        crate::native_energy_v4::validate_litter_phase_record_snow_custody(&record)
            .expect("actual accepted R58 snow store custody");
        let mut pre_thickness = record.clone();
        pre_thickness["litter_phase"]["pre_snow"]["thickness_m"] = json!(0.125);
        assert!(
            crate::native_energy_v4::validate_litter_phase_record_snow_custody(&pre_thickness)
                .is_err()
        );
        let mut post_density = record.clone();
        post_density["litter_phase"]["post_snow"]["density_kg_m3"] = json!(99.);
        assert!(
            crate::native_energy_v4::validate_litter_phase_record_snow_custody(&post_density)
                .is_err()
        );
        let mut inverse_cache = record.clone();
        inverse_cache["litter_phase"]["phase_history"]["whole"]["start_state"]["litter"]["liquid_kg_m2"] =
            json!(0.125);
        assert!(
            crate::native_energy_v4::validate_litter_phase_history_snapshots(
                &inverse_cache,
                &owner.parameters,
            )
            .is_err(),
            "direct canonical validator rejects a copied litter cache without relying on raw closure"
        );
        let mut inverse_soil = record.clone();
        inverse_soil["litter_phase"]["phase_history"]["whole"]["start_state"]["soil"][0]["liquid_kg_m2"] =
            json!(0.125);
        assert!(
            crate::native_energy_v4::validate_litter_phase_history_snapshots(
                &inverse_soil,
                &owner.parameters,
            )
            .is_err(),
            "direct canonical validator rejects a copied soil phase witness without raw mutation"
        );
        let mut inverse_snow = record.clone();
        inverse_snow["litter_phase"]["phase_history"]["whole"]["start_state"]["snow"]["temperature_k"] =
            json!(273.15);
        assert!(
            crate::native_energy_v4::validate_litter_phase_history_snapshots(
                &inverse_snow,
                &owner.parameters,
            )
            .is_err(),
            "direct canonical snow snapshot validator rejects an altered thermal cache"
        );
        crate::native_energy_v4::validate_thermal_record(&record)
            .expect("V7 shared thermal reducer must accept the complete one-clock R58 history");
    }

    /// Contract-derived R58 admission RED.  These are valid persisted
    /// plateau/cold litter states and must enter the one existing `GenericCold`
    /// controller; current production refuses them before a candidate.
    #[allow(
        clippy::float_cmp,
        reason = "Initial R58 interval joins are exact persisted clock identities."
    )]
    fn phase58_initial_phase_admission_red(cold: bool) {
        let (owner, interval, snow, fraction) = phase58_actual_generic_fixture();
        let prepared = crate::ColdThermalPrepared::continuous_actual_longwave(
            fraction,
            interval.forcing.lw_down_w_m2,
        )
        .expect("prepared");
        let solar = crate::native_ground::resolved::raw_optics::ColdSolarPrepared::continuous_actual_shortwave(
            fraction,
            [0.; 4],
            None,
        )
        .expect("actual zero shortwave");
        let mut admitted = owner.clone();
        let mass = admitted.state.litter.total_water.as_kg_m2();
        assert!(mass > 0. && mass < 1000. * 0.12 * admitted.parameters.litter_depth_m);
        let enthalpy = if cold { -1. } else { LF * mass / 2. };
        let (temperature, liquid, ice) =
            super::litter_inverse(enthalpy, mass, 0., &admitted.parameters)
                .expect("canonical R58 litter inverse");
        admitted.state.litter.enthalpy = AreaEnergy::try_new(enthalpy).expect("canonical H");
        admitted.state.litter.temperature =
            TemperatureKelvin::try_new(temperature).expect("canonical T");
        admitted.state.litter.liquid = AreaMass::try_new(liquid).expect("canonical W");
        admitted.state.litter.ice = AreaMass::try_new(ice).expect("canonical I");
        admitted
            .state
            .validate(&admitted.parameters)
            .expect("valid persisted phase state");
        let outcome =
            super::generic_cold_clock(&admitted, &interval, &snow, fraction, &prepared, &solar)
                .unwrap_or_else(|error| panic!("R58 initial regime must be admitted: {error:?}"));
        assert!(
            phase58_is_new_public_outcome(&outcome.3),
            "R58 public history outcome"
        );
        let super::GenericColdOutcome::LitterPhaseV7(history) = &outcome.3 else {
            panic!("R58 owned history outcome");
        };
        assert_eq!(
            history.history.intervals.first().map(|v| v.start_elapsed_s),
            Some(0.)
        );
        assert_eq!(
            history.history.intervals.last().map(|v| v.end_elapsed_s),
            Some(1800.)
        );
        assert_eq!(
            history.history.intervals.len(),
            if cold { 1 } else { 2 },
            "initial history retains a real lower anchor when crossed"
        );
        assert_eq!(
            history.history.initial_regime,
            if cold {
                super::LitterPhaseRegime::Cold
            } else {
                super::LitterPhaseRegime::Plateau
            }
        );
        assert!(
            history.history.intervals[0]
                .raw
                .iter()
                .all(|value| value.is_finite())
        );
        assert!(
            history.history.intervals[0]
                .snow_age_increment_days
                .is_finite()
        );
        if cold {
            assert!(history.lower_event.is_none());
        } else {
            assert!(history.event.is_none(), "no fabricated upper event");
            assert!(history.lower_event.is_some(), "real lower anchor retained");
            assert_eq!(
                history.history.intervals[0].end_elapsed_s,
                history.history.intervals[1].start_elapsed_s
            );
        }
        assert!(outcome.0.litter.enthalpy.as_j_m2().is_finite());
        assert!(outcome.1.is_finite() && outcome.2.is_finite());
    }

    #[test]
    fn phase58_valid_initial_plateau_admission_red() {
        phase58_initial_phase_admission_red(false);
    }

    #[test]
    fn phase58_valid_initial_cold_admission_red() {
        phase58_initial_phase_admission_red(true);
    }

    fn phase58_initial_boundary_admission_red(lower: bool) {
        let (mut owner, interval, snow, fraction) = phase58_actual_generic_fixture();
        let mass = owner.state.litter.total_water.as_kg_m2();
        let enthalpy = if lower { 0. } else { LF * mass };
        let (temperature, liquid, ice) =
            super::litter_inverse(enthalpy, mass, 0., &owner.parameters).expect("boundary inverse");
        owner.state.litter.enthalpy = AreaEnergy::try_new(enthalpy).expect("boundary H");
        owner.state.litter.temperature =
            TemperatureKelvin::try_new(temperature).expect("boundary T");
        owner.state.litter.liquid = AreaMass::try_new(liquid).expect("boundary W");
        owner.state.litter.ice = AreaMass::try_new(ice).expect("boundary I");
        owner
            .state
            .validate(&owner.parameters)
            .expect("valid boundary state");
        let prepared = crate::ColdThermalPrepared::continuous_actual_longwave(
            fraction,
            interval.forcing.lw_down_w_m2,
        )
        .expect("prepared");
        let solar = crate::native_ground::resolved::raw_optics::ColdSolarPrepared::continuous_actual_shortwave(
            fraction, [0.; 4], None,
        ).expect("solar");
        let outcome =
            super::generic_cold_clock(&owner, &interval, &snow, fraction, &prepared, &solar)
                .expect("R58 boundary admission");
        let super::GenericColdOutcome::LitterPhaseV7(history) = outcome.3 else {
            panic!("R58 boundary history");
        };
        assert_eq!(history.event, None, "initial boundary is not an event");
        assert_eq!(
            history.history.initial_regime,
            if lower {
                super::LitterPhaseRegime::LowerBoundary
            } else {
                super::LitterPhaseRegime::UpperBoundary
            }
        );
        assert_eq!(
            history.history.intervals[0].regime,
            if lower {
                super::LitterPhaseRegime::Cold
            } else {
                super::LitterPhaseRegime::Plateau
            },
            "boundary names are header-only; intervals carry outgoing physical phase"
        );
    }

    #[test]
    fn phase58_valid_initial_upper_boundary_admission_red() {
        phase58_initial_boundary_admission_red(false);
    }

    #[test]
    fn phase58_valid_initial_lower_boundary_admission_red() {
        phase58_initial_boundary_admission_red(true);
    }

    fn phase58_initial_boundary_reverse_direction_rejected(lower: bool) {
        let (mut owner, mut interval, snow, fraction) = phase58_actual_generic_fixture();
        let mass = owner.state.litter.total_water.as_kg_m2();
        let enthalpy = if lower { 0. } else { LF * mass };
        let (temperature, liquid, ice) =
            super::litter_inverse(enthalpy, mass, 0., &owner.parameters).expect("boundary inverse");
        owner.state.litter.enthalpy = AreaEnergy::try_new(enthalpy).expect("boundary H");
        owner.state.litter.temperature =
            TemperatureKelvin::try_new(temperature).expect("boundary T");
        owner.state.litter.liquid = AreaMass::try_new(liquid).expect("boundary W");
        owner.state.litter.ice = AreaMass::try_new(ice).expect("boundary I");
        // An overwhelmingly warm radiative/air forcing reverses the required
        // outgoing cooling direction at either exact initial boundary.
        interval.forcing.boundary_temperature = TemperatureKelvin::try_new(310.).expect("warm air");
        interval.forcing.lw_down_w_m2 = 1_000.;
        let prepared = crate::ColdThermalPrepared::continuous_actual_longwave(
            fraction,
            interval.forcing.lw_down_w_m2,
        )
        .expect("prepared");
        let solar = crate::native_ground::resolved::raw_optics::ColdSolarPrepared::continuous_actual_shortwave(
            fraction, [0.; 4], None,
        ).expect("solar");
        assert_eq!(
            super::generic_cold_clock(&owner, &interval, &snow, fraction, &prepared, &solar),
            Err(super::Error::Unsupported(
                "resolved litter initial direction"
            )),
            "reverse initial direction must not enter the controller"
        );
    }

    #[test]
    fn phase58_initial_upper_boundary_reverse_direction_rejected() {
        phase58_initial_boundary_reverse_direction_rejected(false);
    }

    #[test]
    fn phase58_initial_lower_boundary_reverse_direction_rejected() {
        phase58_initial_boundary_reverse_direction_rejected(true);
    }

    #[test]
    fn phase58_initial_boundary_tangent_and_nonfinite_direction_precedence() {
        for boundary in ["upper", "lower"] {
            assert_eq!(
                super::initial_litter_direction(0.),
                Err(super::Error::Unsupported(
                    "resolved litter initial direction"
                )),
                "{boundary} tangent"
            );
            assert_eq!(
                super::initial_litter_direction(f64::NAN),
                Err(super::Error::Numerical("resolved litter initial direction")),
                "{boundary} nonfinite"
            );
        }
    }

    #[test]
    fn phase58_assertion_nonfinite_is_numerical() {
        let assertions = super::LitterPhaseAssertions {
            snow_mass_residual_kg_m2: f64::NAN,
            litter_mass_residual_kg_m2: 0.,
            litter_liquid_residual_kg_m2: 0.,
            litter_ice_residual_kg_m2: 0.,
            soil_water_residual_kg_m2: [0.; 10],
            column_water_residual_kg_m2: 0.,
            snow_energy_residual_j_m2: 0.,
            litter_physical_energy_residual_j_m2: 0.,
            soil_energy_residual_j_m2: [0.; 10],
            column_energy_residual_j_m2: 0.,
            litter_caloric_projection_j_m2: 1.,
            snow_age_residual_days: 0.,
        };
        assert_eq!(
            super::validate_litter_phase_assertions(&assertions),
            Err(super::Error::Numerical(
                "resolved litter history assertions"
            ))
        );
    }

    #[test]
    fn phase57_actual_two_event_component_matches_reference() {
        let (owner, interval, f, reference) = phase57_actual_component_fixture();
        let prepared = crate::ColdThermalPrepared::continuous_actual_longwave(
            f,
            interval.forcing.lw_down_w_m2,
        )
        .expect("prepared");
        let solar = crate::native_ground::resolved::raw_optics::ColdSolarPrepared::continuous_actual_shortwave(f, [0.; 4], None).expect("solar");
        let candidate = &reference["manifest"]["candidate"];
        let clock = Clock {
            owner: &owner,
            interval: &interval,
            fraction: f,
            initial_heat: frozen_f64(candidate, &["snow_H_j_m2"]),
            initial_ice: frozen_f64(candidate, &["snow_tile_mass_kg_m2"]),
            initial_age: frozen_f64(candidate, &["snow_age_days"]),
            density_kg_m3: 100.,
            prepared: Some(&prepared),
            solar_prepared: Some(&solar),
        };
        let result = clock
            .resolved_litter_two_event_component(1.)
            .expect("private two-event component");
        let lower = result.lower_event.as_ref().expect("lower accepted event");
        let cold = &result.observation;
        for arm in reference["arms"].as_array().expect("arms") {
            assert!(
                (result.event.elapsed_s - frozen_f64(arm, &["upper_event_s"])).abs() <= 1e-6,
                "upper event"
            );
            assert!(
                (lower.elapsed_s - frozen_f64(arm, &["lower_event_s"])).abs() <= 1e-6,
                "lower event"
            );
            assert!(
                (cold.elapsed_s - frozen_f64(arm, &["cold_end_s"])).abs() <= 1e-6,
                "cold end"
            );
            for (actual, expected, label) in [
                (
                    &result.event.coordinates,
                    &arm["upper_event_state"],
                    "upper",
                ),
                (&lower.coordinates, &arm["lower_event_state"], "lower"),
                (&cold.coordinates, &arm["cold_endpoint_state"], "cold"),
            ] {
                let expected = expected.as_array().expect("43 coordinates");
                for (i, value) in actual.iter().enumerate() {
                    let tolerance = if matches!(i, 0 | 2 | 14..=19 | 41 | 42) {
                        1e-9
                    } else {
                        1e-6
                    };
                    assert!(
                        (*value - expected[i].as_f64().expect("coordinate")).abs() <= tolerance,
                        "{label} coordinate {i}"
                    );
                }
            }
            assert!(
                (result.event.mean_age_days - frozen_f64(arm, &["age_days", "upper"])).abs()
                    <= 1e-12
            );
            assert!((lower.mean_age_days - frozen_f64(arm, &["age_days", "lower"])).abs() <= 1e-12);
            assert!((cold.mean_age_days - frozen_f64(arm, &["age_days", "cold"])).abs() <= 1e-12);
        }
    }

    #[test]
    fn phase57_actual_cold_stage_vectors_match_frozen_dc() {
        let (mut owner, mut interval, f, reference) = phase57_actual_component_fixture();
        let vectors = reference["raw_stage_vectors"]
            .as_array()
            .expect("frozen D/C vectors");
        let stage = &vectors[0]["state"];
        owner.state.litter.total_water =
            AreaMass::try_new(stage[2].as_f64().expect("M")).expect("M");
        owner.state.litter.enthalpy =
            AreaEnergy::try_new(stage[3].as_f64().expect("H")).expect("H");
        let (t, w, i) = super::litter_inverse(
            owner.state.litter.enthalpy.as_j_m2(),
            owner.state.litter.total_water.as_kg_m2(),
            0.,
            &owner.parameters,
        )
        .expect("cold inverse");
        owner.state.litter.temperature = TemperatureKelvin::try_new(t).expect("cold T");
        owner.state.litter.liquid = AreaMass::try_new(w).expect("cold W");
        owner.state.litter.ice = AreaMass::try_new(i).expect("cold I");
        for (soil, value) in owner
            .state
            .soil
            .iter_mut()
            .zip(stage.as_array().expect("state")[4..14].iter())
        {
            soil.enthalpy = AreaEnergy::try_new(value.as_f64().expect("soil H")).expect("soil H");
        }
        for (vector, air, humidity) in [
            (vectors[0].clone(), 269., 0.),
            (vectors[1].clone(), 290., 0.01),
        ] {
            interval.forcing.boundary_temperature = TemperatureKelvin::try_new(air).expect("air");
            interval.forcing.specific_humidity_kg_kg = humidity;
            interval.forcing.sw_direct_vis_w_m2 = 0.;
            interval.forcing.sw_diffuse_vis_w_m2 = 0.;
            interval.forcing.sw_direct_nir_w_m2 = 0.;
            interval.forcing.sw_diffuse_nir_w_m2 = 0.;
            let prepared = crate::ColdThermalPrepared::continuous_actual_longwave(
                f,
                interval.forcing.lw_down_w_m2,
            )
            .expect("LW");
            let solar = crate::native_ground::resolved::raw_optics::ColdSolarPrepared::continuous_actual_shortwave(f, [0.; 4], None).expect("SW");
            let clock = Clock {
                owner: &owner,
                interval: &interval,
                fraction: f,
                initial_heat: stage[1].as_f64().expect("Hs"),
                initial_ice: stage[0].as_f64().expect("S"),
                initial_age: frozen_f64(&reference["manifest"]["candidate"], &["snow_age_days"]),
                density_kg_m3: 100.,
                prepared: Some(&prepared),
                solar_prepared: Some(&solar),
            };
            let mut rates = Ledger::default();
            let outcome = clock
                .litter_phase_stage(
                    &Ledger::default(),
                    Segment::Cold {
                        optics: Optics::GenericCold,
                        initial_age: clock.initial_age,
                    },
                    super::LitterFrame::ColdTime {
                        enthalpy_offset: 0.,
                    },
                    super::LitterPhaseTag::ColdInterior,
                    0.,
                    &mut rates,
                )
                .expect("cold stage");
            assert!(matches!(outcome, std::ops::ControlFlow::Continue(_)));
            let mut owner_rate = [0.; 14];
            owner_rate[0] = rates.water[0] + rates.water[1] - rates.water[2];
            owner_rate[1] = rates.heat();
            owner_rate[2] = super::litter_phase_net_mass(rates);
            owner_rate[3] = super::litter_phase_power(rates);
            for soil in 0..10 {
                owner_rate[4 + soil] =
                    rates.faces[soil] - if soil == 9 { 0. } else { rates.faces[soil + 1] };
            }
            let actual = super::phase56_coordinates(owner_rate, rates).map(|v| v / rates.seconds);
            for (index, expected) in vector["rhs_43"].as_array().expect("rhs").iter().enumerate() {
                let tol = if matches!(index, 0 | 2 | 14..=19 | 41 | 42) {
                    1e-9
                } else {
                    1e-6
                };
                assert!(
                    (actual[index] - expected.as_f64().expect("rhs")).abs() * 0.001 <= tol,
                    "D/C rhs {index}"
                );
            }
            assert_eq!(rates.litter_melt.to_bits(), 0_f64.to_bits());
            assert_eq!(rates.litter_freeze.to_bits(), 0_f64.to_bits());
            let vin = vector["ice_vapor_in_kg_m2_s"].as_f64().expect("in");
            let vout = vector["ice_vapor_out_kg_m2_s"].as_f64().expect("out");
            assert!((rates.litter_ice_vapor_in / rates.seconds - vin).abs() <= 1e-9);
            assert!((rates.litter_ice_vapor_out / rates.seconds - vout).abs() <= 1e-9);
        }
    }

    #[test]
    #[allow(clippy::float_cmp)] // Exact endpoint custody is the contract predicate.
    fn phase57_lower_endpoint_direction_and_cold_receipts() {
        let (owner, interval, f, reference) = phase57_actual_component_fixture();
        let prepared = crate::ColdThermalPrepared::continuous_actual_longwave(
            f,
            interval.forcing.lw_down_w_m2,
        )
        .expect("prepared");
        let solar = crate::native_ground::resolved::raw_optics::ColdSolarPrepared::continuous_actual_shortwave(f, [0.; 4], None).expect("solar");
        let candidate = &reference["manifest"]["candidate"];
        let clock = Clock {
            owner: &owner,
            interval: &interval,
            fraction: f,
            initial_heat: frozen_f64(candidate, &["snow_H_j_m2"]),
            initial_ice: frozen_f64(candidate, &["snow_tile_mass_kg_m2"]),
            initial_age: frozen_f64(candidate, &["snow_age_days"]),
            density_kg_m3: 100.,
            prepared: Some(&prepared),
            solar_prepared: Some(&solar),
        };
        let result = clock
            .resolved_litter_two_event_component(1.)
            .expect("two-event component");
        let lower = result.lower_event.as_ref().expect("lower history");
        let lower_state = result.lower_event_state.as_ref().expect("lower state");
        assert_eq!(lower_state.litter.enthalpy.as_j_m2(), 0.);
        assert_eq!(lower_state.litter.liquid.as_kg_m2(), 0.);
        assert_eq!(
            lower_state.litter.ice.as_kg_m2(),
            lower_state.litter.total_water.as_kg_m2()
        );
        assert!(matches!(result.frame, super::LitterFrame::ColdTime { .. }));
        assert_eq!(
            result.event.coordinates[3],
            LF * result.event.coordinates[2]
        );
        assert!(result.observation.coordinates[3] < 0.);
        assert!(
            result.post_event.ledger[42].abs() > 0.,
            "plateau records gross freeze"
        );
        assert_eq!(
            result.cold.as_ref().expect("cold ledger").ledger[42],
            0.,
            "pure ice cold continuation has no fictitious freeze"
        );
        result.prefix.validate_closure().expect("warm closure");
        result
            .post_event
            .validate_closure()
            .expect("plateau closure");
        result
            .cold
            .as_ref()
            .expect("cold ledger")
            .validate_closure()
            .expect("cold closure");
        result.whole.validate_closure().expect("whole closure");
        assert!(lower.elapsed_s > result.event.elapsed_s);
    }

    #[test]
    #[allow(clippy::float_cmp)] // Exact endpoint and immutable-prefix custody are contract predicates.
    #[allow(clippy::too_many_lines)] // All private-history mutation controls share one frozen witness.
    fn phase57_lower_history_publication_and_competing_guards() {
        let (owner, interval, f, reference) = phase57_actual_component_fixture();
        let prepared = crate::ColdThermalPrepared::continuous_actual_longwave(
            f,
            interval.forcing.lw_down_w_m2,
        )
        .expect("prepared");
        let solar = crate::native_ground::resolved::raw_optics::ColdSolarPrepared::continuous_actual_shortwave(f, [0.; 4], None).expect("solar");
        let candidate = &reference["manifest"]["candidate"];
        let clock = Clock {
            owner: &owner,
            interval: &interval,
            fraction: f,
            initial_heat: frozen_f64(candidate, &["snow_H_j_m2"]),
            initial_ice: frozen_f64(candidate, &["snow_tile_mass_kg_m2"]),
            initial_age: frozen_f64(candidate, &["snow_age_days"]),
            density_kg_m3: 100.,
            prepared: Some(&prepared),
            solar_prepared: Some(&solar),
        };
        let result = clock
            .resolved_litter_two_event_component(1.)
            .expect("two-event component");
        let (full_end, full_context, full_counts) = clock
            .run_litter_clock(None)
            .expect("full-width litter clock");
        assert_eq!(
            full_end.seconds, 1800.,
            "outcome witness spans the full clock"
        );
        let full = clock
            .litter_phase_result(full_end, full_context)
            .expect("full-width litter outcome");
        full.clone()
            .into_outcome(full_counts)
            .expect("clean full-width outcome is the private-mutation control");
        let mut bad_physical = full.clone();
        bad_physical.accepted_end.litter[0] += 1.;
        assert_eq!(
            bad_physical.into_outcome(full_counts),
            Err(Error::Conservation("resolved litter history assertions")),
            "physical-H custody mutation rejects during outcome construction"
        );
        let mut bad_age = full.clone();
        bad_age.observation.mean_age_days += 1e-4;
        assert_eq!(
            bad_age.into_outcome(full_counts),
            Err(Error::Conservation("resolved litter history assertions")),
            "absolute-age custody mutation rejects during outcome construction"
        );
        assert_eq!(result.validate_publication(), Ok(()));
        let mut missing_lower = result.clone();
        missing_lower.lower_event = None;
        assert_eq!(
            missing_lower.validate_publication(),
            Err(Error::Conservation("resolved litter private custody"))
        );
        let mut wrong_frame = result.clone();
        wrong_frame.frame = super::LitterFrame::PlateauTime {
            enthalpy_offset: 0.,
        };
        assert_eq!(
            wrong_frame.validate_publication(),
            Err(Error::Conservation("resolved litter private custody"))
        );
        let mut broken_upper_join = result.clone();
        broken_upper_join.prefix.end_owner[0] += 1e-3;
        assert_eq!(
            broken_upper_join.validate_publication(),
            Err(Error::Conservation("resolved litter private custody"))
        );
        let mut broken_whole = result.clone();
        broken_whole.whole.ledger[26] += 1e-3;
        assert_eq!(
            broken_whole.validate_publication(),
            Err(Error::Conservation("resolved litter private custody"))
        );
        let mut broken_sw = result.clone();
        broken_sw.whole.snow_shortwave_j_m2 += 1e-3;
        assert_eq!(
            broken_sw.validate_publication(),
            Err(Error::Conservation("resolved litter private custody"))
        );
        let mut broken_whole_join = result.clone();
        broken_whole_join.whole.end_owner[0] += 1e-3;
        assert_eq!(
            broken_whole_join.validate_publication(),
            Err(Error::Conservation("resolved litter private custody"))
        );
        let mut broken_lower_phase = result.clone();
        broken_lower_phase
            .lower_event_state
            .as_mut()
            .expect("state")
            .litter
            .temperature = TemperatureKelvin::try_new(TF + 1.).expect("bad Tl");
        assert_eq!(
            broken_lower_phase.validate_publication(),
            Err(Error::Conservation("resolved litter private custody"))
        );
        let mut broken_lower_water = result.clone();
        broken_lower_water
            .lower_event_state
            .as_mut()
            .expect("state")
            .litter
            .liquid = AreaMass::try_new(1e-3).expect("bad W");
        assert_eq!(
            broken_lower_water.validate_publication(),
            Err(Error::Conservation("resolved litter private custody"))
        );
        let (_, history, _) = clock
            .run_litter_two_event_clock(1.)
            .expect("accepted lower endpoint");
        let segment = Segment::Cold {
            optics: Optics::GenericCold,
            initial_age: clock.initial_age,
        };
        let lower_ledger = history.lower_event.expect("lower endpoint");
        let (entry_prefix, entry_anchor) =
            history.lower_chart_entry.expect("actual lower chart entry");
        assert!(entry_anchor > 0. && entry_prefix.seconds < lower_ledger.seconds);
        let mut lower_entry_mode = history;
        lower_entry_mode.frame = super::LitterFrame::LowerChart {
            h_anchor: entry_anchor,
        };
        lower_entry_mode.enter_on_suspicion = false;
        lower_entry_mode.lower_event = None;
        lower_entry_mode.lower_event_h = None;
        lower_entry_mode.stop_s = interval.duration_s;
        let entry_before_s = entry_prefix.seconds;
        let entry_before = super::phase56_ledger_coordinates(entry_prefix);
        let mut entry_rates = Ledger::default();
        let cap = match clock
            .controller_phase_stage(
                &entry_prefix,
                segment,
                lower_entry_mode,
                0.,
                &mut entry_rates,
            )
            .expect("actual lower chart entry")
        {
            std::ops::ControlFlow::Continue(cap) => cap,
            std::ops::ControlFlow::Break(_) => panic!("actual lower chart entry stage"),
        };
        assert!(
            matches!(
                clock.controller_probe(
                    &entry_prefix,
                    segment,
                    Some(lower_entry_mode),
                    0.,
                    2. * cap / entry_rates.seconds,
                    &mut Ledger::default()
                ),
                Ok(None)
            ),
            "over-cap lower chart proposal is rejected before acceptance"
        );
        assert_eq!(
            entry_prefix.seconds, entry_before_s,
            "lower chart probe cannot mutate accepted prefix"
        );
        assert_eq!(
            super::phase56_ledger_coordinates(entry_prefix),
            entry_before,
            "lower chart probes retain every accepted ledger field"
        );
        let mut overclock_candidate = entry_prefix;
        overclock_candidate.seconds = lower_entry_mode.stop_s + 1.;
        assert!(
            matches!(
                clock.controller_phase_stage(
                    &overclock_candidate,
                    segment,
                    lower_entry_mode,
                    0.,
                    &mut Ledger::default()
                ),
                Ok(std::ops::ControlFlow::Break(
                    super::StageBoundary::ClockSupport
                ))
            ),
            "lower chart retains original clock guard"
        );
        let mut snow_candidate = entry_prefix;
        snow_candidate.snow[0] += -clock.initial_heat - entry_prefix.heat();
        assert_eq!(
            clock.controller_phase_stage(
                &snow_candidate,
                segment,
                lower_entry_mode,
                0.,
                &mut Ledger::default()
            ),
            Err(Error::Unsupported("resolved litter competing boundary"))
        );
        let mut suspension_candidate = entry_prefix;
        suspension_candidate.water[0] += clock.fraction - entry_prefix.ice(clock.initial_ice);
        assert_eq!(
            clock.controller_phase_stage(
                &suspension_candidate,
                segment,
                lower_entry_mode,
                0.,
                &mut Ledger::default()
            ),
            Err(Error::Unsupported("resolved litter competing boundary"))
        );
        let mut capacity_candidate = entry_prefix;
        capacity_candidate.water[3] += 1000.;
        assert_eq!(
            clock.controller_phase_stage(
                &capacity_candidate,
                segment,
                lower_entry_mode,
                0.,
                &mut Ledger::default()
            ),
            Err(Error::Unsupported("resolved litter water"))
        );
        let mut soil_candidate = entry_prefix;
        soil_candidate.faces[0] = (LF * owner.state.soil[0].total_water.as_kg_m2() - 1.)
            - owner.state.soil[0].enthalpy.as_j_m2()
            + soil_candidate.faces[1];
        assert_eq!(
            clock.controller_phase_stage(
                &soil_candidate,
                segment,
                lower_entry_mode,
                0.,
                &mut Ledger::default()
            ),
            Err(Error::Unsupported("resolved soil phase"))
        );
        assert_eq!(
            entry_prefix.seconds, entry_before_s,
            "all lower-chart probes retain accepted prefix"
        );
        let lower_mass = super::litter_phase_mass(&owner.state, lower_ledger);
        let mut incoming = Ledger::default();
        let mut outgoing = Ledger::default();
        assert!(matches!(
            clock.stage_with_endpoint_for_litter_branch(
                &lower_ledger,
                segment,
                Some(super::LitterBranch::Plateau),
                Some(super::LitterPhaseTag::IncomingLowerEndpoint),
                Some((lower_mass, 0.)),
                lower_ledger.seconds / 1800.,
                false,
                &mut incoming
            ),
            Ok(std::ops::ControlFlow::Continue(_))
        ));
        assert!(matches!(
            clock.stage_with_endpoint_for_litter_branch(
                &lower_ledger,
                segment,
                Some(super::LitterBranch::Cold),
                Some(super::LitterPhaseTag::OutgoingColdStart),
                Some((lower_mass, 0.)),
                lower_ledger.seconds / 1800.,
                false,
                &mut outgoing
            ),
            Ok(std::ops::ControlFlow::Continue(_))
        ));
        assert_eq!(outgoing.litter_melt.to_bits(), 0_f64.to_bits());
        assert_eq!(outgoing.litter_freeze.to_bits(), 0_f64.to_bits());
        let incoming_power = super::litter_phase_power(incoming) / incoming.seconds;
        let incoming_ql = (incoming.water[3] - incoming.water[4]) / incoming.seconds;
        assert!(
            ((incoming.litter_melt - incoming.litter_freeze) / incoming.seconds
                - (incoming_power / LF - incoming_ql))
                .abs()
                <= 1e-12
        );
        assert!(
            incoming.litter_freeze > 0.,
            "incoming plateau retains directed gross freeze"
        );
        let outgoing_ql = (outgoing.water[3] - outgoing.water[4]) / outgoing.seconds;
        assert!(
            ((outgoing.litter_melt - outgoing.litter_freeze) / outgoing.seconds + outgoing_ql)
                .abs()
                <= 1e-12
        );
        assert!(super::litter_phase_power(incoming) / incoming.seconds < 0.);
        assert!(super::litter_phase_power(outgoing) / outgoing.seconds < 0.);
        let zero = clock
            .resolved_litter_two_event_component(0.)
            .expect("zero post-lower private control");
        assert_eq!(
            zero.observation.elapsed_s,
            zero.lower_event.as_ref().expect("lower").elapsed_s
        );
        assert!(
            zero.cold
                .as_ref()
                .expect("zero cold ledger")
                .ledger
                .iter()
                .all(|v| *v == 0.)
        );
        assert_eq!(zero.validate_publication(), Ok(()));
        let lower = result.lower_event.as_ref().expect("lower history");
        assert!(
            result.event.elapsed_s < lower.elapsed_s
                && lower.elapsed_s < result.observation.elapsed_s
        );
        assert_eq!(result.observation.elapsed_s, lower.elapsed_s + 1.);
        assert_eq!(
            result.prefix.end_owner, result.post_event.start_owner,
            "immutable upper prefix"
        );
        assert_eq!(
            result.post_event.end_owner,
            result.cold.as_ref().expect("cold").start_owner,
            "immutable lower prefix"
        );
        assert_eq!(
            owner.state.litter.ice.as_kg_m2(),
            0.,
            "private evaluator does not mutate public owner"
        );
        assert!(matches!(
            super::litter_chart_time_scale(1., 0.),
            Err(Error::Unsupported("resolved litter directed event"))
        ));
        assert!(matches!(
            super::litter_chart_time_scale(1., 1.),
            Err(Error::Unsupported("resolved litter directed event"))
        ));
        let (_, context, _) = clock
            .run_litter_two_event_clock(1.)
            .expect("retained lower history");
        let lower_ledger = context.lower_event.expect("lower ledger");
        let offset = -super::litter_phase_physical_enthalpy(&owner.state, lower_ledger);
        let cold_return = clock.litter_phase_stage(
            &lower_ledger,
            Segment::Cold {
                optics: Optics::GenericCold,
                initial_age: clock.initial_age,
            },
            super::LitterFrame::ColdTime {
                enthalpy_offset: offset,
            },
            super::LitterPhaseTag::ColdInterior,
            lower_ledger.seconds / 1800.,
            &mut Ledger::default(),
        );
        assert!(
            matches!(
                cold_return,
                Err(Error::Unsupported("resolved litter caloric branch"))
            ),
            "cold return is a typed hold"
        );
    }
}
