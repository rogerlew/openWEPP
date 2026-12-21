//! Closed, owner-prescribed plant-free RME diagnostics.

use crate::HillslopeCliError;
use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};

use openwepp_hillslope_orchestrator::runtime_inputs::HillslopeDirectClimateDayForcing;
use openwepp_hillslope_orchestrator::{
    DirectExecutorMode, DirectFrameExecutor, DirectNativeGroundDayIdentity,
    DirectNativeGroundDemandWitness, DirectNativeGroundHourlyDayInput,
    DirectNativeGroundRootDemandWitness, DirectNativeGroundWb14Witness, DirectPercolationInputs,
    DirectPublicationCalendarDay, DirectPublicationDayInput, DirectRunConstructorInputs,
    DirectRunFrame, DirectRunIdentity, DirectRuntimeError, DirectSubsurfaceComputeInputs,
};
use openwepp_meteorology::psychrometrics::{
    dew_point_from_relative_humidity, saturation_vapor_pressure_water_kpa,
};
use openwepp_unit_boundary::{
    AreaEnergy, AreaMass, ElapsedTimeSeconds, FiniteDimensionless, FractionUnitInterval,
    LinearRateMetersPerSecond, TemperatureCelsius, TemperatureKelvin, WaterDepthMeters,
};
use sha2::{Digest, Sha256};

use crate::rme::{RmeMayInputError, RmeMayNativeInputs, prepare_rme_may_native_inputs};
use crate::{RmeJuneInputError, RmeJuneNativeInputs, prepare_rme_june_native_inputs};

use super::{DirectProductionInfiltrationAuthority, DirectProductionPriestleyTaylorAuthority};

const MANAGEMENT_SHA256: &str = "dbc78c7960a989a4a1bde1c8af9b4dbe173106aaac44bd0036322bf9e3f368a3";
const MAY_MANAGEMENT_SHA256: &str =
    "6f5556700c45f29a917f4a0a40339a9c1a60413485037e0ed9f4284cb3fb58e9";
const MAY_EXTREMA: [(&str, f64); 8] = [
    (
        "034669e40f0a027daa07e55b421bc0cbdb6e868543b597829cb0dbce625b0f37",
        277.4,
    ),
    (
        "4d79de9f12b476bce6776592b7c6e0a1bdffdc309d2b585ee7a811dfe3c3f66d",
        271.85,
    ),
    (
        "242ac98a21c93657518d93907a7cc800dc8687c6239e47ff81edde62f12123da",
        271.8,
    ),
    (
        "8e5bb412536e984f1f03785836ddf4668edcb648d479dc934050ee5cfc3b45f3",
        269.0,
    ),
    (
        "9e5ed55ff8ab227ff316ef7d4d6d7fdce817c58ddebc50e8106a82f32ef0824a",
        275.6,
    ),
    (
        "36ab8af640cc78bc5e9843ea411a139e684a473c5a131059d6f9decff7f07268",
        269.0,
    ),
    (
        "a6c2d736f963492a88c1c1045b8485ba84f6d1bfabd255c0b08cdde290e7b74a",
        278.3,
    ),
    (
        "420d6e12f0574d3bceaa2afb7920cc0d01ac58cc845b8cebd0b886e71d7033dc",
        275.7,
    ),
];
const EXTREMA: [(&str, f64); 8] = [
    (
        "032bd8a9586f0ac60bb7a0d8c16887608309f7a3c8b716b04d25891613d39c77",
        299.1,
    ),
    (
        "acdad2b2b5eb72f3dfd5751bd42f9ff62839150886eb2dd64eef437d92f26500",
        291.2,
    ),
    (
        "f24878f36f8f941d72ddd5a9173cd55d7130a570deeef57c10fefa6a37621cc0",
        291.6,
    ),
    (
        "4f4ce8fb9b2ae3aa9bcea45ff9a9c1d3f1be9a4bc4148de4ed47ab78173692cb",
        286.7,
    ),
    (
        "47ad4b1a28f88f0a32e808e0dde33705f55f0080cfeddb6c87222df90b4a7eaf",
        291.7,
    ),
    (
        "37a8f5203998fba6a50a12efc1027c06ffecc0d26c25a423a548f449c0411230",
        286.0,
    ),
    (
        "323443d9abc2fdfa339dbe5a8a149cfd4c54da48e4a641fe75dcccb082b60334",
        294.7,
    ),
    (
        "6ae6ca57b57a91a4bc4cad5e16ba849ab95087e7369e6a49d76e14d3a0791e48",
        291.9,
    ),
];

const PAIR_MANAGEMENT: &str = "3fce1463e6371098baac92e05edc5273411178d16311a97d49257146f7443d7d";
const PAIR_EXTREMA: [(&str, f64); 16] = [
    (
        "43ccc8e98aafccc03edc5065bdd9a5305fc44468794f15ae67585f0b0e6c4602",
        291.6,
    ),
    (
        "ba241600ef25ecda878de3c61da6a2ef66c59fd13b9878cbd8393279d11af9a5",
        285.12,
    ),
    (
        "6271364b209e238663c2ecc5b29f25bea5d502e0dc232b72b72e357e3bfe7d0c",
        285.1,
    ),
    (
        "0686fb854523a7d846e10449dec9da3fe7f1dcb10813c8fcb901a1c1362b8466",
        283.9,
    ),
    (
        "79f85c3f776cca3907a4c143860efc80a3f4e5e993fbb6c83c23138d435bc058",
        293.5,
    ),
    (
        "f9c80edc9b7fdf8d84ca20eeb102709a813b00955ff28643cc79cd1aad163ca4",
        284.1,
    ),
    (
        "1954c5fe6bcbbc626c0e369d50a536a3a831027af8d46b4aee36d1b41f1640a2",
        297.6,
    ),
    (
        "13d9fa0af6a78c384cd6fd33c5a5bbd8ecf3710334c87b7587430db959b2a412",
        293.5,
    ),
    (
        "4916d7eab7b479bad18b24a142cf14955be03386ad44b549f3f1f60e76c1a6d6",
        297.3,
    ),
    (
        "91e7bfbe194174c0ea35a91af396ef63ee177931945dc6e1ec8ce4ef9695fea4",
        290.4,
    ),
    (
        "f5cf528e1f326269230b928e5d8b9a4d5d35ece4331c6b3f9d7f24352966308a",
        290.9,
    ),
    (
        "77f950870e2041ed826168b04fcc6f95876f009e4705f33f698aaee150d7fb22",
        288.0,
    ),
    (
        "f7d5850dcbbf43bb7790d740f556855bdd2b6eb80a8c7bc13c39935f97f9f617",
        295.0,
    ),
    (
        "32a067fd79e7d8ea34e29ec8a96b67657f43c84a22b47ef7f94b998afe70b536",
        287.6,
    ),
    (
        "4fb45498f3df9c663c20a0ff9c1b2a3609a5af27c3510949634201f807afdf2b",
        296.5,
    ),
    (
        "705a0220baef1ec747117b6d9b2943db08b6977d01b2ac7461e1324dd848f20a",
        294.9,
    ),
];

#[derive(Clone, Copy)]
enum RmeDate {
    MayArrival,
    JuneControl,
    First,
    Second,
}

impl RmeDate {
    fn calendar(self) -> DirectPublicationCalendarDay {
        let (year, julian_day, day_of_month) = match self {
            Self::MayArrival => (2024, 122, 1),
            Self::JuneControl => (2024, 182, 30),
            Self::First => (2022, 173, 22),
            Self::Second => (2022, 174, 23),
        };
        DirectPublicationCalendarDay {
            year: i32::from(year),
            julian_day,
            month: if matches!(self, Self::MayArrival) {
                5
            } else {
                6
            },
            day_of_month,
            water_year: year,
        }
    }
    fn index(self) -> usize {
        usize::from(matches!(self, Self::Second))
    }
    fn management(self) -> &'static str {
        match self {
            Self::MayArrival => MAY_MANAGEMENT_SHA256,
            Self::JuneControl => MANAGEMENT_SHA256,
            Self::First | Self::Second => PAIR_MANAGEMENT,
        }
    }
}

/// Typed rejection at the closed RME plant-free boundary.
#[derive(Debug)]
pub enum RmePlantFreeError {
    /// The paired June input source did not authenticate.
    Paired(RmeJuneInputError),
    /// The closed May source packet did not authenticate or qualify.
    May(RmeMayInputError),
    /// The owner-prescribed management record did not authenticate.
    ManagementDigest,
    /// A registered source message was missing or foreign.
    ExtremaDigest { index: usize },
    /// The authenticated scenario violates an immutable empty-plant operand.
    Scenario(&'static str),
    /// Existing PT authority rejected the closed scalar operands.
    Pt(crate::HillslopeCliError),
    /// Existing WB14 authority rejected the closed soil operands.
    Wb14(crate::HillslopeCliError),
    /// Authenticated hourly forcing could not form the required private daily carrier.
    Carrier(&'static str),
    /// Existing Direct construction rejected the immutable daily packet.
    Direct(DirectRuntimeError),
}

impl fmt::Display for RmePlantFreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl Error for RmePlantFreeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Paired(source) => Some(source),
            Self::May(source) => Some(source),
            Self::Pt(source) | Self::Wb14(source) => Some(source),
            Self::Direct(source) => Some(source),
            Self::ManagementDigest
            | Self::ExtremaDigest { .. }
            | Self::Scenario(_)
            | Self::Carrier(_) => None,
        }
    }
}

/// Immutable one-day plant-free RME job. It has no caller mutation surface.
#[derive(Debug, Clone, PartialEq)]
pub struct RmePlantFreeJob {
    pt_demand_m: f64,
    frame: DirectRunFrame,
    day: DirectPublicationDayInput,
}

/// Sealed receipt-derived RME result. Only the authenticated closed job can
/// mint it from an untrusted orchestrator audit.
///
/// ```compile_fail
/// let _ = openwepp_runner::RmeNativeDailyResult { audit: unreachable!() };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct RmeNativeDailyResult {
    audit: openwepp_hillslope_orchestrator::DirectNativeDailyAudit,
}

/// SHA-authenticated opaque midnight custody exported by the closed RME job.
#[derive(Debug, Clone, PartialEq)]
pub struct RmeNativeMidnightCheckpoint {
    bytes: Vec<u8>,
}

impl RmeNativeMidnightCheckpoint {
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// Read-only proof that the closed job restored authenticated native custody.
#[derive(Debug, Clone, PartialEq)]
pub struct RmePlantFreeRestoredCheckpoint {
    frame: DirectRunFrame,
}

impl RmePlantFreeRestoredCheckpoint {
    /// Reprojects custody from the retained private Direct frame.
    pub fn checkpoint(&self) -> Result<RmeNativeMidnightCheckpoint, DirectRuntimeError> {
        let checkpoint = self.frame.serialize_native_midnight_checkpoint(0)?;
        Ok(RmeNativeMidnightCheckpoint {
            bytes: checkpoint.as_bytes().to_vec(),
        })
    }
}

impl RmeNativeDailyResult {
    /// Serialize this sealed result with the same schema as the CLI.
    pub fn to_json(&self) -> Result<String, crate::HillslopeCliError> {
        super::rme_runfile::result_json(self)
    }

    fn seal(
        audit: openwepp_hillslope_orchestrator::DirectNativeDailyAudit,
    ) -> Result<Self, DirectRuntimeError> {
        let date = match (audit.run_id, audit.day_index, audit.source_id.as_str()) {
            (20_240_630, 0, "GFS-sflux-20240630T00Z-f000-diagnostic-only") => RmeDate::JuneControl,
            (20_220_622, 0, "GFS-sflux-20220622T00Z-f000-diagnostic-only") => RmeDate::First,
            (20_220_622, 1, "GFS-sflux-20220622T00Z-f000-diagnostic-only") => RmeDate::Second,
            _ => {
                return Err(DirectRuntimeError::DirectDomainViolation {
                    field: "rme_plant_free.native_result_seal",
                });
            }
        };
        if audit.hillslope_id != 1
            || audit.lane_id != 1
            || audit.lane_index != 0
            || audit.calendar != date.calendar()
            || audit.receipt_count != 24
            || audit.vapor_liquid_mass_in_kg_m2 != 0.0
            || audit.vapor_liquid_mass_out_kg_m2 != 0.0
            || audit.vapor_ice_mass_in_kg_m2 != 0.0
            || audit.vapor_ice_mass_out_kg_m2 != 0.0
            || audit.vapor_energy_in_j_m2 != 0.0
            || audit.vapor_energy_out_j_m2 != 0.0
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "rme_plant_free.native_result_seal",
            });
        }
        Ok(Self { audit })
    }

    #[must_use]
    pub fn audit(&self) -> &openwepp_hillslope_orchestrator::DirectNativeDailyAudit {
        &self.audit
    }
}

impl RmePlantFreeJob {
    /// The authenticated owner-prescribed management identity.
    #[must_use]
    pub const fn management_sha256(&self) -> &'static str {
        MANAGEMENT_SHA256
    }

    /// Bare-soil Priestley--Taylor potential demand in m for this one day.
    #[must_use]
    pub const fn pt_demand_m(&self) -> f64 {
        self.pt_demand_m
    }

    /// Runs the immutable frame and returns its sole committed native daily result.
    ///
    /// # Errors
    ///
    /// Returns the normal Direct error without publishing a legacy row.
    pub fn execute(&self) -> Result<RmeNativeDailyResult, DirectRuntimeError> {
        let mut frame = self.frame.clone();
        self.run(&mut frame)
    }

    /// Runs the closed day and returns the matching opaque custody record.
    pub fn execute_with_checkpoint(
        &self,
    ) -> Result<(RmeNativeDailyResult, RmeNativeMidnightCheckpoint), DirectRuntimeError> {
        let mut frame = self.frame.clone();
        let result = self.run(&mut frame)?;
        let checkpoint = frame.serialize_native_midnight_checkpoint(0)?;
        Ok((
            result,
            RmeNativeMidnightCheckpoint {
                bytes: checkpoint.as_bytes().to_vec(),
            },
        ))
    }

    /// Authenticates externally retained custody and restores it into the
    /// closed preconstructed RME Direct frame.  It exposes no daily-result
    /// fabrication surface.
    pub fn restore_checkpoint(
        &self,
        bytes: &[u8],
        trusted_sha256: &[u8; 32],
    ) -> Result<RmePlantFreeRestoredCheckpoint, DirectRuntimeError> {
        let observed: [u8; 32] = Sha256::digest(bytes).into();
        if &observed != trusted_sha256 {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "rme_plant_free.checkpoint_digest",
            });
        }
        let mut frame = self.frame.clone();
        let (Some(percolation), Some(subsurface)) = (
            &self.day.percolation_inputs,
            &self.day.subsurface_compute_inputs,
        ) else {
            return Err(DirectRuntimeError::MissingDirectUpstream {
                upstream: "midnight hydraulic inputs",
            });
        };
        frame.restore_native_midnight_checkpoint_bytes(0, bytes, percolation, subsurface)?;
        if frame
            .lanes
            .first()
            .is_none_or(|lane| lane.plant_water_stress.to_bits() != 1.0_f64.to_bits())
        {
            return Err(DirectRuntimeError::DirectDomainViolation {
                field: "rme_plant_free.checkpoint_stress",
            });
        }
        Ok(RmePlantFreeRestoredCheckpoint { frame })
    }

    fn run(&self, frame: &mut DirectRunFrame) -> Result<RmeNativeDailyResult, DirectRuntimeError> {
        run_day(frame, &self.day)
    }

    #[cfg(test)]
    fn test_packet(&self) -> (&DirectRunFrame, &DirectPublicationDayInput) {
        (&self.frame, &self.day)
    }
}

fn run_day(
    frame: &mut DirectRunFrame,
    day: &DirectPublicationDayInput,
) -> Result<RmeNativeDailyResult, DirectRuntimeError> {
    DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
        .run_rme_native_daily_audit_capture_with_interleaved_day_inputs(frame, |_, _, _| {
            Ok(day.clone())
        })
        .and_then(|execution| {
            execution
                .audits
                .into_iter()
                .next()
                .ok_or(DirectRuntimeError::DirectDomainViolation {
                    field: "rme_plant_free.native_result",
                })
        })
        .and_then(RmeNativeDailyResult::seal)
}

fn initial_frame(
    native: &RmeJuneNativeInputs,
    run_id: u64,
    count: usize,
) -> Result<DirectRunFrame, RmePlantFreeError> {
    initial_frame_from_model(native.model(), run_id, count)
}

fn initial_frame_from_model(
    model: &openwepp_hillslope_orchestrator::RmeModeledNativeColumn,
    run_id: u64,
    count: usize,
) -> Result<DirectRunFrame, RmePlantFreeError> {
    let column = model.direct_initial_column();
    let layers = model.direct_subsurface_layers();
    let soil_water = column
        .state
        .soil
        .iter()
        .map(|layer| layer.total_water.as_kg_m2())
        .sum::<f64>()
        / 1000.0;
    let mut lane =
        openwepp_hillslope_orchestrator::DirectLaneConstructorInputs::from_topology(0, 1, count)
            .map_err(RmePlantFreeError::Direct)?;
    lane.subsurface_layers.clone_from(&layers);
    lane.water.soil_water_m = soil_water;
    DirectRunFrame::from_typed_inputs_with_native(
        DirectRunConstructorInputs::new(
            DirectRunIdentity::new(run_id, 1, 1, count).map_err(RmePlantFreeError::Direct)?,
            vec![lane],
        ),
        vec![Some(Box::new(column))],
    )
    .map_err(RmePlantFreeError::Direct)
}

fn make_packet(
    native: &RmeJuneNativeInputs,
    pt_demand_m: f64,
    date: RmeDate,
) -> Result<DirectPublicationDayInput, RmePlantFreeError> {
    packet_from_sources(
        native.model(),
        native.requests(),
        native.rain_receipts().clone(),
        pt_demand_m,
        date,
    )
}

fn packet_from_sources(
    model: &openwepp_hillslope_orchestrator::RmeModeledNativeColumn,
    requests: &[openwepp_hillslope_orchestrator::NativeGroundRunRequest; 24],
    rain_receipts: [openwepp_hillslope_orchestrator::NativeGroundHourlyRainReceipt; 24],
    pt_demand_m: f64,
    date: RmeDate,
) -> Result<DirectPublicationDayInput, RmePlantFreeError> {
    let column = model.direct_initial_column();
    let layers = model.direct_subsurface_layers();
    let start = if matches!(date, RmeDate::Second) {
        86_400.0
    } else {
        0.0
    };
    let identity = DirectNativeGroundDayIdentity {
        source_id: column.source_id.clone(),
        provider_id: column.provider_id.clone(),
        area_id: column.area_id.clone(),
        tile_id: column.tile_id.clone(),
        calendar_date: "rme-plant-free".to_string(),
        day_index: date.index(),
        start: ElapsedTimeSeconds::try_new(start)
            .map_err(|_| RmePlantFreeError::Scenario("clock"))?,
        end: ElapsedTimeSeconds::try_new(start + 86_400.0)
            .map_err(|_| RmePlantFreeError::Scenario("clock"))?,
    };
    let wb = DirectProductionInfiltrationAuthority {
        effective_conductivity_m_s: None,
        ksatadj_policy: None,
        matric_potential_m: None,
        depression_storage_capacity_m: 0.0,
    }
    .inputs(0, &layers, vec![], [0.0; 24], None)
    .map_err(RmePlantFreeError::Wb14)?
    .producer_inputs
    .ok_or(RmePlantFreeError::Scenario("wb14"))?;
    let mut day = DirectPublicationDayInput::calendar_only(date.calendar());
    day.precipitation_m = rain_receipts
        .iter()
        .map(|receipt| receipt.mass.as_kg_m2())
        .sum::<f64>()
        / 1000.0;
    // Day two must use the actual inputs carried by the committed lane.
    if date.index() == 0 {
        let soil_water = column
            .state
            .soil
            .iter()
            .map(|layer| layer.total_water.as_kg_m2())
            .sum::<f64>()
            / 1000.0;
        day.initial_soil_water_m = Some(soil_water);
        day.percolation_inputs = Some(DirectPercolationInputs {
            water_balance_cadence:
                openwepp_hillslope_orchestrator::DirectWaterBalanceCadence::Hourly,
            soil_water_initial_m: soil_water,
            lane_substeps: 24,
            layers: layers.clone(),
            ..DirectPercolationInputs::neutral()
        });
        day.subsurface_compute_inputs = Some(DirectSubsurfaceComputeInputs {
            avg_slope: 13.2_f64.to_radians().tan(),
            slope_length_m: 1.0,
            lane_substeps: 24,
            soil_depth_m: 1.42,
            layers: layers.iter().cloned().map(Into::into).collect(),
            ..DirectSubsurfaceComputeInputs::neutral()
        });
    }
    day.native_ground_day_input = Some(Box::new(DirectNativeGroundHourlyDayInput {
        identity: identity.clone(),
        source_id: column.source_id.clone(),
        provider_id: column.provider_id.clone(),
        area_id: column.area_id.clone(),
        requests: requests.clone(),
        rain_receipts,
        inter_ofe_liquid_receipts: std::array::from_fn(|_| Vec::new()),
        v4_transfer_capability: None,
        wb14: DirectNativeGroundWb14Witness {
            identity: identity.clone(),
            tile_id: column.tile_id,
            receiver_lineage: "RME-plant-free-unadjusted".into(),
            effective_conductivity: LinearRateMetersPerSecond::try_new(
                wb.effective_conductivity_m_s,
            )
            .map_err(|_| RmePlantFreeError::Scenario("conductivity"))?,
            matric_potential: depth(wb.matric_potential_m)?,
            storage_capacity: depth(wb.storage_capacity_m)?,
            depression_storage_capacity: depth(wb.depression_storage_capacity_m)?,
        },
        root_demand: DirectNativeGroundRootDemandWitness {
            identity,
            source_lineage: format!(
                "RME-owner-plant-free-v1;management-sha256={}",
                date.management()
            ),
            root_depth_m: depth(0.0)?,
            lai: FiniteDimensionless::try_new(0.0)
                .map_err(|_| RmePlantFreeError::Scenario("lai"))?,
            management_pltol: None,
            demand: DirectNativeGroundDemandWitness::Pt {
                eu_m: depth(pt_demand_m)?,
            },
        },
        v3_weather_binding: None,
    }));
    Ok(day)
}

/// Authenticates and constructs the one admitted RME plant-free June job.
pub fn prepare_rme_june_plant_free_job(
    analysis: &[u8],
    forcing: &[u8],
    management: &[u8],
    extrema: [&[u8]; 8],
) -> Result<RmePlantFreeJob, RmePlantFreeError> {
    if digest_hex(management) != MANAGEMENT_SHA256 {
        return Err(RmePlantFreeError::ManagementDigest);
    }
    for (index, (bytes, (digest, _))) in extrema.iter().zip(EXTREMA).enumerate() {
        if digest_hex(bytes) != digest {
            return Err(RmePlantFreeError::ExtremaDigest { index });
        }
    }
    let native =
        prepare_rme_june_native_inputs(analysis, forcing).map_err(RmePlantFreeError::Paired)?;
    let pt_demand_m = daily_pt(forcing, &native, &EXTREMA)?;
    let frame = initial_frame(&native, 20_240_630, 1)?;
    let day = make_packet(&native, pt_demand_m, RmeDate::JuneControl)?;
    if frame.identity.lane_count != 1 || frame.identity.day_count != 1 || frame.lanes.len() != 1 {
        return Err(RmePlantFreeError::Scenario("unit plant-free topology"));
    }
    Ok(RmePlantFreeJob {
        pt_demand_m,
        frame,
        day,
    })
}

/// Runs the sole authenticated May first-arrival candidate.  This function
/// returns a private prefix result only; it never publishes a daily outcome.
///
/// # Errors
///
/// Returns typed source, scenario, PT, WB14, or Direct rejection before any
/// caller-owned frame can mutate.
pub fn run_rme_may_arrival(
    analysis: &[u8],
    forcing: &[u8],
    management: &[u8],
    extrema: [&[u8]; 8],
) -> Result<openwepp_hillslope_orchestrator::DirectMayArrival, RmePlantFreeError> {
    let (native, frame, day) = prepare_rme_may_execution(analysis, forcing, management, extrema)?;
    let receipt = native
        .fifth_hour_receipt()
        .map_err(RmePlantFreeError::May)?;
    DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
        .run_rme_may_arrival(&frame, &day, receipt)
        .map_err(RmePlantFreeError::Direct)
}

/// Runs the authenticated May occupied-hour-six candidate. This private
/// prefix retains both sealed dry receipts and never publishes a daily result.
///
/// # Errors
///
/// Returns typed source, scenario, PT, WB14, or Direct rejection before any
/// caller-owned frame can mutate.
pub fn run_rme_may_six(
    analysis: &[u8],
    forcing: &[u8],
    management: &[u8],
    extrema: [&[u8]; 8],
) -> Result<openwepp_hillslope_orchestrator::DirectMaySix, RmePlantFreeError> {
    let (native, frame, day) = prepare_rme_may_execution(analysis, forcing, management, extrema)?;
    let first = native
        .fifth_hour_receipt()
        .map_err(RmePlantFreeError::May)?;
    let second = native
        .sixth_hour_receipt()
        .map_err(RmePlantFreeError::May)?;
    DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
        .run_rme_may_six(&frame, &day, first, second)
        .map_err(RmePlantFreeError::Direct)
}

/// Runs the authenticated May sequence through noon. This private
/// prefix retains both sealed dry receipts and never publishes a daily result.
///
/// # Errors
///
/// Returns typed source, scenario, PT, WB14, or Direct rejection before any
/// caller-owned frame can mutate.
pub fn run_rme_may_noon(
    analysis: &[u8],
    forcing: &[u8],
    management: &[u8],
    extrema: [&[u8]; 8],
) -> Result<openwepp_hillslope_orchestrator::DirectMayNoon, RmePlantFreeError> {
    let (native, frame, day) = prepare_rme_may_execution(analysis, forcing, management, extrema)?;
    let first = native
        .fifth_hour_receipt()
        .map_err(RmePlantFreeError::May)?;
    let second = native
        .sixth_hour_receipt()
        .map_err(RmePlantFreeError::May)?;
    DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
        .run_rme_may_noon(&frame, &day, first, second)
        .map_err(RmePlantFreeError::Direct)
}

/// Runs the authenticated May sequence through sunrise. This private
/// prefix retains three sealed dry receipts and never publishes a daily result.
///
/// # Errors
///
/// Returns typed source, scenario, PT, WB14, or Direct rejection before any
/// caller-owned frame can mutate.
pub fn run_rme_may_sunrise(
    analysis: &[u8],
    forcing: &[u8],
    management: &[u8],
    extrema: [&[u8]; 8],
) -> Result<openwepp_hillslope_orchestrator::DirectMaySunrise, RmePlantFreeError> {
    let (native, frame, day) = prepare_rme_may_execution(analysis, forcing, management, extrema)?;
    let first = native
        .fifth_hour_receipt()
        .map_err(RmePlantFreeError::May)?;
    let second = native
        .sixth_hour_receipt()
        .map_err(RmePlantFreeError::May)?;
    let third = native
        .thirteenth_hour_receipt()
        .map_err(RmePlantFreeError::May)?;
    DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
        .run_rme_may_sunrise(&frame, &day, first, second, third)
        .map_err(RmePlantFreeError::Direct)
}

/// Runs the authenticated May daylight sequence through 16 UTC. This private
/// prefix retains the six sealed dry receipts and never publishes a daily result.
///
/// # Errors
///
/// Returns typed source, scenario, PT, WB14, or Direct rejection before any
/// caller-owned frame can mutate.
pub fn run_rme_may_daylight(
    analysis: &[u8],
    forcing: &[u8],
    management: &[u8],
    extrema: [&[u8]; 8],
) -> Result<openwepp_hillslope_orchestrator::DirectMayDaylight, RmePlantFreeError> {
    let (native, frame, day) = prepare_rme_may_execution(analysis, forcing, management, extrema)?;
    let first = native
        .fifth_hour_receipt()
        .map_err(RmePlantFreeError::May)?;
    let second = native
        .sixth_hour_receipt()
        .map_err(RmePlantFreeError::May)?;
    let third = native
        .thirteenth_hour_receipt()
        .map_err(RmePlantFreeError::May)?;
    let later = native.daylight_receipts().map_err(RmePlantFreeError::May)?;
    DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
        .run_rme_may_daylight(&frame, &day, first, second, third, later)
        .map_err(RmePlantFreeError::Direct)
}

fn prepare_rme_may_execution(
    analysis: &[u8],
    forcing: &[u8],
    management: &[u8],
    extrema: [&[u8]; 8],
) -> Result<
    (
        RmeMayNativeInputs,
        DirectRunFrame,
        DirectPublicationDayInput,
    ),
    RmePlantFreeError,
> {
    if digest_hex(management) != MAY_MANAGEMENT_SHA256 {
        return Err(RmePlantFreeError::ManagementDigest);
    }
    for (index, (bytes, (digest, _))) in extrema.iter().zip(MAY_EXTREMA).enumerate() {
        if digest_hex(bytes) != digest {
            return Err(RmePlantFreeError::ExtremaDigest { index });
        }
    }
    let native =
        prepare_rme_may_native_inputs(analysis, forcing).map_err(RmePlantFreeError::May)?;
    let pt_demand_m = may_daily_pt(forcing, &native, &MAY_EXTREMA)?;
    let frame = may_initial_frame(&native)?;
    let day = may_packet(&native, pt_demand_m)?;
    Ok((native, frame, day))
}

fn may_initial_frame(native: &RmeMayNativeInputs) -> Result<DirectRunFrame, RmePlantFreeError> {
    initial_frame_from_model(native.model(), 20_240_501, 1)
}

fn may_packet(
    native: &RmeMayNativeInputs,
    pt_demand_m: f64,
) -> Result<DirectPublicationDayInput, RmePlantFreeError> {
    let zero_mass =
        AreaMass::try_new(0.0).map_err(|_| RmePlantFreeError::Scenario("zero rain mass"))?;
    let zero_energy =
        AreaEnergy::try_new(0.0).map_err(|_| RmePlantFreeError::Scenario("zero rain energy"))?;
    let zero_temperature = TemperatureKelvin::try_new(273.15)
        .map_err(|_| RmePlantFreeError::Scenario("zero rain temperature"))?;
    // Only the PT carrier uses the daily precipitation. Direct receives
    // the single solid receipt separately at the end of hour five.
    let rain = std::array::from_fn(|hour| {
        openwepp_hillslope_orchestrator::NativeGroundHourlyRainReceipt {
            mass: zero_mass,
            enthalpy: zero_energy,
            temperature: zero_temperature,
            receiver_lineage: format!("RME-May-no-rain-{}", hour + 1),
        }
    });
    packet_from_sources(
        native.model(),
        native.requests(),
        rain,
        pt_demand_m,
        RmeDate::MayArrival,
    )
}

fn may_daily_pt(
    forcing: &[u8],
    native: &RmeMayNativeInputs,
    extrema: &[(&str, f64)],
) -> Result<f64, RmePlantFreeError> {
    pt_from_sources(forcing, native.requests(), extrema, 0.000_220_32)
}

fn daily_pt(
    forcing: &[u8],
    native: &RmeJuneNativeInputs,
    extrema: &[(&str, f64)],
) -> Result<f64, RmePlantFreeError> {
    let precipitation_m = native
        .rain_receipts()
        .iter()
        .map(|receipt| receipt.mass.as_kg_m2())
        .sum::<f64>()
        / 1000.0;
    pt_from_sources(forcing, native.requests(), extrema, precipitation_m)
}

fn pt_from_sources(
    forcing: &[u8],
    requests: &[openwepp_hillslope_orchestrator::NativeGroundRunRequest; 24],
    extrema: &[(&str, f64)],
    precipitation_m: f64,
) -> Result<f64, RmePlantFreeError> {
    let (vis, nir) = requests.iter().fold((0.0, 0.0), |(vis, nir), request| {
        let forcing = &request.forcing;
        (
            vis + 3600.0 * (forcing.sw_direct_vis_w_m2 + forcing.sw_diffuse_vis_w_m2),
            nir + 3600.0 * (forcing.sw_direct_nir_w_m2 + forcing.sw_diffuse_nir_w_m2),
        )
    });
    let max = extrema
        .iter()
        .step_by(2)
        .map(|(_, value)| *value)
        .fold(f64::NEG_INFINITY, f64::max);
    let min = extrema
        .iter()
        .skip(1)
        .step_by(2)
        .map(|(_, value)| *value)
        .fold(f64::INFINITY, f64::min);
    let carrier = authenticated_daily_carrier(forcing, vis, nir, max, min, precipitation_m)?;
    let pt_demand_m = DirectProductionPriestleyTaylorAuthority {
        salb: (0.10 * vis + 0.18 * nir) / (vis + nir),
    }
    .compute_demand(&carrier, 0.0, 1.35)
    .map_err(RmePlantFreeError::Pt)?;
    if !pt_demand_m.is_finite() || pt_demand_m <= 0.0 {
        return Err(RmePlantFreeError::Scenario("positive pt"));
    }
    Ok(pt_demand_m)
}

/// Immutable two-day diagnostic. There is no caller-supplied packet.
pub struct RmePairJob {
    first: RmePlantFreeJob,
    second: DirectPublicationDayInput,
}

/// The only public continuation is day two of the same authenticated pair.
pub struct RmePairMidnight {
    state: RmePlantFreeRestoredCheckpoint,
    second: DirectPublicationDayInput,
    output: PathBuf,
    commit: [u8; 32],
}

fn pair_error(error: impl fmt::Display) -> HillslopeCliError {
    HillslopeCliError::RuntimeSurfaceFailure {
        surface: "RME pair custody",
        detail: error.to_string(),
    }
}

fn commit_hash(output: &Path) -> Result<[u8; 32], HillslopeCliError> {
    let mut hash = Sha256::new();
    for name in ["rme-20220622.json", "rme-20220622.manifest.json"] {
        let path = output.join(name);
        if !path.symlink_metadata().map_err(pair_error)?.is_file() {
            return Err(pair_error("expected regular committed file"));
        }
        hash.update(Sha256::digest(std::fs::read(path).map_err(pair_error)?));
    }
    Ok(hash.finalize().into())
}

impl RmePairJob {
    /// Commit the first result and manifest into an existing output directory.
    pub fn start(&self, output: &Path) -> Result<RmePairMidnight, HillslopeCliError> {
        self.start_for_worker(output, None)
    }

    pub(super) fn start_for_worker(
        &self,
        output: &Path,
        worker: Option<u32>,
    ) -> Result<RmePairMidnight, HillslopeCliError> {
        let mut frame = self.first.frame.clone();
        let first = self.first.run(&mut frame).map_err(pair_error)?;
        let commit = super::rme_runfile::publish_native_result(
            &output.join("rme-20220622.json"),
            &output.join("rme-20220622.manifest.json"),
            &first,
            worker,
        )?;
        Ok(RmePairMidnight {
            state: RmePlantFreeRestoredCheckpoint { frame },
            second: self.second.clone(),
            output: output.to_owned(),
            commit,
        })
    }

    /// The independently retained digest covers both Direct state and
    /// the hashes of the dated result and manifest from the first commit.
    pub fn restore(
        &self,
        output: &Path,
        bytes: &[u8],
        trusted_sha256: &[u8; 32],
    ) -> Result<RmePairMidnight, HillslopeCliError> {
        if Sha256::digest(bytes)[..] != trusted_sha256[..] || bytes.len() <= 32 {
            return Err(pair_error("invalid pair checkpoint"));
        }
        let (binding, direct) = bytes.split_at(32);
        let commit = commit_hash(output)?;
        if binding != commit {
            return Err(pair_error("changed first-day commit"));
        }
        let state = self
            .first
            .restore_checkpoint(direct, &Sha256::digest(direct).into())
            .map_err(pair_error)?;
        Ok(RmePairMidnight {
            state,
            second: self.second.clone(),
            output: output.to_owned(),
            commit,
        })
    }
}

impl RmePairMidnight {
    /// Retry the ordinary second-day publication without touching the first commit.
    pub fn publish_second(&self) -> Result<RmeNativeDailyResult, HillslopeCliError> {
        let result = self.finish()?;
        super::rme_runfile::publish_native_result(
            &self.output.join("rme-native-daily-result-v1.json"),
            &self.output.join("openwepp_hillslope_run_manifest.json"),
            &result,
            None,
        )?;
        Ok(result)
    }

    pub fn checkpoint(&self) -> Result<RmeNativeMidnightCheckpoint, DirectRuntimeError> {
        let mut bytes = self.commit.to_vec();
        bytes.extend_from_slice(self.state.checkpoint()?.as_bytes());
        Ok(RmeNativeMidnightCheckpoint { bytes })
    }

    pub(super) fn finish(&self) -> Result<RmeNativeDailyResult, HillslopeCliError> {
        if commit_hash(&self.output)? != self.commit {
            return Err(pair_error("changed first-day commit"));
        }
        run_day(&mut self.state.frame.clone(), &self.second).map_err(pair_error)
    }
}

/// Accept only the complete matched June 2022 analysis, forcing, empty
/// management and 16 GRIB messages in chronological max/min order.
pub fn prepare_rme_pair(
    analysis: &[u8],
    forcing: &[u8],
    management: &[u8],
    extrema: [&[u8]; 16],
) -> Result<RmePairJob, RmePlantFreeError> {
    if digest_hex(management) != PAIR_MANAGEMENT {
        return Err(RmePlantFreeError::ManagementDigest);
    }
    for (index, (bytes, (digest, _))) in extrema.iter().zip(PAIR_EXTREMA).enumerate() {
        if digest_hex(bytes) != digest {
            return Err(RmePlantFreeError::ExtremaDigest { index });
        }
    }
    let [(first, a), (second, b)] =
        crate::rme::pair_inputs(analysis, forcing).map_err(RmePlantFreeError::Paired)?;
    let pt_demand_m = daily_pt(a, &first, &PAIR_EXTREMA[..8])?;
    let pt_two = daily_pt(b, &second, &PAIR_EXTREMA[8..])?;
    let frame = initial_frame(&first, 20_220_622, 2)?;
    let day = make_packet(&first, pt_demand_m, RmeDate::First)?;
    Ok(RmePairJob {
        first: RmePlantFreeJob {
            pt_demand_m,
            frame,
            day,
        },
        second: make_packet(&second, pt_two, RmeDate::Second)?,
    })
}

fn authenticated_daily_carrier(
    forcing: &[u8],
    vis: f64,
    nir: f64,
    maximum_temperature_k: f64,
    minimum_temperature_k: f64,
    precipitation_m: f64,
) -> Result<HillslopeDirectClimateDayForcing, RmePlantFreeError> {
    let text =
        std::str::from_utf8(forcing).map_err(|_| RmePlantFreeError::Carrier("forcing utf8"))?;
    let mut wind_speed_sum = 0.0;
    let mut east_sum = 0.0;
    let mut north_sum = 0.0;
    let mut dew_sum = 0.0;
    for (index, line) in text.lines().enumerate() {
        let values = line
            .split_ascii_whitespace()
            .map(str::parse::<f64>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| RmePlantFreeError::Carrier("forcing scalar"))?;
        let [temperature_k, humidity, east, north, pressure_pa, ..] = values[..] else {
            return Err(RmePlantFreeError::Carrier("forcing field count"));
        };
        let temperature_c = TemperatureCelsius::try_new(temperature_k - 273.15)
            .map_err(|_| RmePlantFreeError::Carrier("air temperature"))?;
        let saturation = saturation_vapor_pressure_water_kpa(temperature_c)
            .map_err(|_| RmePlantFreeError::Carrier("saturation pressure"))?
            .as_kilopascals();
        let vapor_pressure_kpa = pressure_pa * humidity / (0.622 + 0.378 * humidity) / 1000.0;
        let rh = FractionUnitInterval::try_new(vapor_pressure_kpa / saturation)
            .map_err(|_| RmePlantFreeError::Carrier("relative humidity"))?;
        dew_sum += dew_point_from_relative_humidity(temperature_c, rh)
            .map_err(|_| RmePlantFreeError::Carrier("dew point"))?
            .as_celsius();
        wind_speed_sum += east.hypot(north);
        east_sum += east;
        north_sum += north;
        if index >= 24 {
            return Err(RmePlantFreeError::Carrier("forcing hour count"));
        }
    }
    if text.lines().count() != 24 || !vis.is_finite() || !nir.is_finite() || vis + nir <= 0.0 {
        return Err(RmePlantFreeError::Carrier("forcing support"));
    }
    if east_sum.hypot(north_sum) <= 0.0 {
        return Err(RmePlantFreeError::Carrier("mean wind direction"));
    }
    let wind_deg = (-east_sum).atan2(-north_sum).to_degrees().rem_euclid(360.0);
    let carrier = HillslopeDirectClimateDayForcing {
        prcp_m: precipitation_m,
        tmax_c: maximum_temperature_k - 273.15,
        tmin_c: minimum_temperature_k - 273.15,
        rad_ly: (vis + nir) / 41_840.0,
        vwind_m_s: wind_speed_sum / 24.0,
        wind_deg,
        tdpt_c: dew_sum / 24.0,
        timem_s: Vec::new(),
        intsty_m_s: Vec::new(),
    };
    if !carrier.prcp_m.is_finite()
        || !carrier.vwind_m_s.is_finite()
        || !carrier.wind_deg.is_finite()
        || !carrier.tdpt_c.is_finite()
    {
        return Err(RmePlantFreeError::Carrier("daily carrier"));
    }
    Ok(carrier)
}

fn depth(value: f64) -> Result<WaterDepthMeters, RmePlantFreeError> {
    WaterDepthMeters::try_new(value).map_err(|_| RmePlantFreeError::Scenario("depth"))
}

fn digest_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(path: &str) -> Vec<u8> {
        std::fs::read(format!(
            "{}/../../docs/work-packages/20261212-native-inputs-snow-composition-001/{path}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("package evidence")
    }

    fn inputs() -> (Vec<u8>, Vec<u8>, Vec<u8>, [Vec<u8>; 8]) {
        let analysis = package("inputs/summer/20240630/column.grib2");
        let forcing = include_bytes!("tests03/rme_june.txt").to_vec();
        let management = package("artifacts/history/management.txt");
        let extrema = [
            package("artifacts/history/extrema/6-max.grib2"),
            package("artifacts/history/extrema/6-min.grib2"),
            package("artifacts/history/extrema/12-max.grib2"),
            package("artifacts/history/extrema/12-min.grib2"),
            package("artifacts/history/extrema/18-max.grib2"),
            package("artifacts/history/extrema/18-min.grib2"),
            package("artifacts/history/extrema/24-max.grib2"),
            package("artifacts/history/extrema/24-min.grib2"),
        ];
        (analysis, forcing, management, extrema)
    }

    fn prepare(
        analysis: &[u8],
        forcing: &[u8],
        management: &[u8],
        extrema: &[Vec<u8>; 8],
    ) -> Result<RmePlantFreeJob, RmePlantFreeError> {
        prepare_rme_june_plant_free_job(
            analysis,
            forcing,
            management,
            std::array::from_fn(|index| extrema[index].as_slice()),
        )
    }

    fn may_inputs() -> (Vec<u8>, Vec<u8>, Vec<u8>, [Vec<u8>; 8]) {
        let analysis = package("inputs/initial/column.grib2");
        let forcing = package("artifacts/snow-input/point.txt");
        let management = package("artifacts/may/management.txt");
        let extrema = [
            package("artifacts/may/6-max.grib2"),
            package("artifacts/may/6-min.grib2"),
            package("artifacts/may/12-max.grib2"),
            package("artifacts/may/12-min.grib2"),
            package("artifacts/may/18-max.grib2"),
            package("artifacts/may/18-min.grib2"),
            package("artifacts/may/24-max.grib2"),
            package("artifacts/may/24-min.grib2"),
        ];
        (analysis, forcing, management, extrema)
    }

    #[test]
    fn rme_may_arrival_authenticates_and_blocks_bare_continuation() {
        let (analysis, forcing, management, extrema) = may_inputs();
        let messages = extrema.each_ref().map(Vec::as_slice);
        let mut bad_forcing = forcing.clone();
        bad_forcing[0] ^= 1;
        assert!(matches!(
            run_rme_may_arrival(&analysis, &bad_forcing, &management, messages),
            Err(RmePlantFreeError::May(RmeMayInputError::ForcingDigest))
        ));
        let mut crossed = messages;
        crossed.swap(0, 1);
        assert!(matches!(
            run_rme_may_arrival(&analysis, &forcing, &management, crossed),
            Err(RmePlantFreeError::ExtremaDigest { index: 0 })
        ));
        let result = run_rme_may_arrival(&analysis, &forcing, &management, messages)
            .expect("authenticated May first arrival");
        assert_eq!(result.hours().len(), 5);
        assert_eq!(result.poststates().len(), 5);
        assert_eq!(result.cover().next_clock().ordinal, 10);
        let native = prepare_rme_may_native_inputs(&analysis, &forcing).expect("May inputs");
        assert!(matches!(
            result.check_next_bare(&native.requests()[5]),
            Err(DirectRuntimeError::NativeGroundAdmission(
                openwepp_hillslope_orchestrator::NativeGroundError::Unsupported(
                    "occupied snow clock"
                )
            ))
        ));
    }

    #[test]
    fn may_night_advances_only_the_sealed_half_hour() {
        let (analysis, forcing, management, extrema) = may_inputs();
        let arrival = run_rme_may_arrival(
            &analysis,
            &forcing,
            &management,
            extrema.each_ref().map(Vec::as_slice),
        )
        .unwrap();
        let before = arrival.clone();
        let night = arrival.advance_night().unwrap();
        let report = night.report();
        let ice = night.snow().upper_mass().as_kg_m2();
        let h = night.snow().upper_enthalpy().as_j_m2();
        // Independent time-domain DOP853 on the retained spectral factors.
        assert!((ice - 0.003_595_578_424_407_042).abs() <= 1e-9);
        assert!((h + 38.941_124_780_159_775).abs() <= 1e-6);
        assert!((night.state().litter.enthalpy.as_j_m2() + 5_603.275_248_387_536_5).abs() <= 1e-6);
        assert_eq!(night.cover().next_clock().exact_start_seconds, 19_800);
        assert_eq!(night.cover().history(), arrival.cover().history());
        assert_eq!(night.cover().fraction(), arrival.cover().fraction());
        assert_eq!(night.snow().receipt(), arrival.snow().receipt());
        assert!(report.snow_vapor.as_j_m2() < 0.);
        assert!(
            (ice + report.sublimation.as_kg_m2() - arrival.snow().upper_mass().as_kg_m2()).abs()
                <= 1e-9
        );
        assert_eq!(arrival, before);
        assert_eq!(arrival.advance_night().unwrap(), night);
    }

    #[test]
    fn may_direct_rejects_crossed_inputs_and_discards_occupied_candidate() {
        let (analysis, forcing, _, _) = may_inputs();
        let native = prepare_rme_may_native_inputs(&analysis, &forcing).unwrap();
        let frame = may_initial_frame(&native).unwrap();
        let day = may_packet(
            &native,
            may_daily_pt(&forcing, &native, &MAY_EXTREMA).unwrap(),
        )
        .unwrap();
        let receipt = native.fifth_hour_receipt().unwrap();
        let second = native.sixth_hour_receipt().unwrap();
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        let mut crossed = frame.clone();
        crossed.lanes[0].water.soil_water_m += 0.001;
        assert!(matches!(
            executor.run_rme_may_arrival(&crossed, &day, receipt),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_arrival.initial_frame"
            })
        ));
        let before = frame.clone();
        let mut altered = day.clone();
        altered.native_ground_day_input.as_mut().unwrap().requests[2]
            .forcing
            .lw_down_w_m2 += 1.0;
        assert!(matches!(
            executor.run_rme_may_arrival(&frame, &altered, receipt),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_arrival.hourly_packet"
            })
        ));
        let mut daylight = day.clone();
        daylight.native_ground_day_input.as_mut().unwrap().requests[5]
            .forcing
            .sw_direct_vis_w_m2 = 0.1;
        assert!(matches!(
            executor.run_rme_may_arrival(&frame, &daylight, receipt),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_arrival.hourly_packet"
            })
        ));
        let mut duplicate = day.clone();
        duplicate.native_ground_day_input.as_mut().unwrap().requests[4]
            .forcing
            .ground_snow_kg_m2 = receipt.mass().as_kg_m2();
        assert!(
            executor
                .run_rme_may_arrival(&frame, &duplicate, receipt)
                .is_err()
        );
        let occupied = executor.run_rme_may_arrival(&frame, &day, receipt).unwrap();
        assert!(occupied.check_next_bare(&native.requests()[5]).is_err());
        assert_eq!(before, frame);
        assert_eq!(
            executor.run_rme_may_arrival(&frame, &day, receipt).unwrap(),
            occupied
        );
        assert!(
            executor
                .run_rme_may_six(&frame, &day, second, receipt)
                .is_err()
        );
        assert!(matches!(
            executor.run_rme_may_six(&frame, &day, receipt, receipt),
            Err(DirectRuntimeError::NativeGroundAdmission(
                openwepp_hillslope_orchestrator::NativeGroundError::Invalid("May six lineage")
            ))
        ));
        assert_eq!(before, frame);
        let six = executor
            .run_rme_may_six(&frame, &day, receipt, second)
            .unwrap();
        assert_eq!(six.deposit(), second);
        assert_eq!(six.transport().edge_count, 0);
        assert_eq!(six.state(), six.thermal_state());
    }

    #[test]
    fn may_sunrise_preserves_clock_support_and_rejects_crossed_deposits() {
        let (analysis, forcing, management, extrema) = may_inputs();
        let (native, frame, day) = prepare_rme_may_execution(
            &analysis,
            &forcing,
            &management,
            extrema.each_ref().map(Vec::as_slice),
        )
        .unwrap();
        let before = frame.clone();
        let first = native.fifth_hour_receipt().unwrap();
        let second = native.sixth_hour_receipt().unwrap();
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        let third = native.thirteenth_hour_receipt().unwrap();
        let mut crossed = day.clone();
        crossed.native_ground_day_input.as_mut().unwrap().requests[12]
            .forcing
            .sw_direct_nir_w_m2 = 0.;
        assert!(matches!(
            executor.run_rme_may_sunrise(&frame, &crossed, first, second, third),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_arrival.hourly_packet"
            })
        ));
        assert!(matches!(
            executor.run_rme_may_sunrise(&frame, &day, first, second, second),
            Err(DirectRuntimeError::NativeGroundAdmission(
                openwepp_hillslope_orchestrator::NativeGroundError::Invalid("May sunrise endpoint")
            ))
        ));
        let result = executor
            .run_rme_may_sunrise(&frame, &day, first, second, third)
            .unwrap();
        assert_eq!(before, frame);
        assert_eq!(result.deposit(), third);
        let [dark, light] = result.hour().clocks();
        assert_eq!(dark.report.snow_sw.as_j_m2().to_bits(), 0_f64.to_bits());
        assert_eq!(dark.report.litter_sw.as_j_m2().to_bits(), 0_f64.to_bits());
        assert_eq!(dark.snow.event_id(), 29);
        assert_eq!(light.snow.event_id(), 57);
        assert_eq!(light.cover.next_clock().exact_start_seconds, 46_800);
        assert!((light.report.snow_sw.as_j_m2() - 0.442_712_015_955_177_2).abs() < 1e-6);
        assert!((light.report.litter_sw.as_j_m2() - 6_620.443_952_250_384).abs() < 1e-6);
        assert!((light.snow.upper_mass().as_kg_m2() - 0.005_753_742_842_407_773).abs() < 1e-9);
        assert!((light.snow.upper_enthalpy().as_j_m2() + 76.083_546_012_597_42).abs() < 1e-6);
    }

    #[test]
    fn may_daylight_keeps_the_sunrise_prefix_and_rejects_later_crossing() {
        let (analysis, forcing, management, extrema) = may_inputs();
        let (native, frame, day) = prepare_rme_may_execution(
            &analysis,
            &forcing,
            &management,
            extrema.each_ref().map(Vec::as_slice),
        )
        .unwrap();
        let before = frame.clone();
        let first = native.fifth_hour_receipt().unwrap();
        let second = native.sixth_hour_receipt().unwrap();
        let third = native.thirteenth_hour_receipt().unwrap();
        let later = native.daylight_receipts().unwrap();
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        let mut crossed = day.clone();
        crossed.native_ground_day_input.as_mut().unwrap().requests[14]
            .forcing
            .sw_diffuse_nir_w_m2 = 0.;
        assert!(matches!(
            executor.run_rme_may_daylight(&frame, &crossed, first, second, third, later),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_arrival.hourly_packet"
            })
        ));
        assert!(matches!(
            executor.run_rme_may_daylight(
                &frame,
                &day,
                first,
                second,
                third,
                [later[0], later[0], later[2]],
            ),
            Err(DirectRuntimeError::NativeGroundAdmission(
                openwepp_hillslope_orchestrator::NativeGroundError::Invalid(
                    "May daylight endpoint"
                )
            ))
        ));
        let result = executor
            .run_rme_may_daylight(&frame, &day, first, second, third, later)
            .unwrap();
        assert_eq!(before, frame);
        assert_eq!(result.hours().len(), 3);
        assert_eq!(result.deposits(), &later.map(Clone::clone));
        assert_eq!(
            result.sunrise(),
            &executor
                .run_rme_may_sunrise(&frame, &day, first, second, third)
                .unwrap()
        );
        let mut prior = result.sunrise().hour().clocks()[1]
            .snow
            .upper_mass()
            .as_kg_m2();
        for (index, (hour, deposit)) in result.hours().iter().zip(result.deposits()).enumerate() {
            let [first_clock, last_clock] = hour.clocks();
            assert!(first_clock.report.sublimation.as_kg_m2() > 0.);
            assert!(last_clock.report.sublimation.as_kg_m2() > 0.);
            assert_eq!(
                first_clock.report.frost.as_kg_m2().to_bits(),
                0_f64.to_bits()
            );
            assert_eq!(
                last_clock.report.frost.as_kg_m2().to_bits(),
                0_f64.to_bits()
            );
            assert_eq!(last_clock.snow.event_id(), 61 + 4 * index as u64);
            prior += deposit.mass().as_kg_m2()
                - first_clock.report.sublimation.as_kg_m2()
                - last_clock.report.sublimation.as_kg_m2();
            assert!((prior - last_clock.snow.upper_mass().as_kg_m2()).abs() <= 1e-9);
            assert_eq!(hour.transport().gross_edges, 0);
        }
        assert_eq!(
            result.hours()[2].clocks()[1]
                .cover
                .next_clock()
                .exact_start_seconds,
            57_600
        );
        assert_eq!(result.state(), result.hours()[2].state());
    }

    #[test]
    fn may_noon_tracks_frost_without_replaying_the_sixth_hour() {
        let (analysis, forcing, management, extrema) = may_inputs();
        let (native, frame, day) = prepare_rme_may_execution(
            &analysis,
            &forcing,
            &management,
            extrema.each_ref().map(Vec::as_slice),
        )
        .unwrap();
        let before = frame.clone();
        let first = native.fifth_hour_receipt().unwrap();
        let second = native.sixth_hour_receipt().unwrap();
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        let mut crossed = day.clone();
        crossed.native_ground_day_input.as_mut().unwrap().requests[9]
            .forcing
            .lw_down_w_m2 = 199.;
        assert!(matches!(
            executor.run_rme_may_noon(&frame, &crossed, first, second),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "may_arrival.hourly_packet"
            })
        ));
        assert!(
            executor
                .run_rme_may_noon(&frame, &day, first, first)
                .is_err()
        );
        let result = executor
            .run_rme_may_noon(&frame, &day, first, second)
            .unwrap();
        assert_eq!(before, frame);
        assert_eq!(result.hours().len(), 6);
        let crossing = &result.hours()[3].clocks()[0];
        let report = &crossing.report;
        assert!((report.reversal_s.unwrap() - 360.902_341_698_13).abs() <= 1e-6);
        assert!(
            report.frost.as_kg_m2() > report.sublimation.as_kg_m2()
                && report.sublimation.as_kg_m2() > 0.
        );
        let history = result.hours()[2].clocks()[1].cover.history().get();
        assert_eq!(
            crossing.cover.history().get().to_bits(),
            (history + report.frost.as_kg_m2()).to_bits()
        );
        assert!(report.vapor_in.as_j_m2() > 0. && report.vapor_out.as_j_m2() > 0.);
        assert_eq!(result.hours()[5].clocks()[1].cover.next_clock().ordinal, 24);
        assert_eq!(
            result.six(),
            &executor
                .run_rme_may_six(&frame, &day, first, second)
                .unwrap()
        );
    }

    #[test]
    fn may_six_rejects_equal_heat_from_another_clock() {
        use openwepp_meteorology::precipitation_caloric::{
            ActualVaporPressurePascals, PrecipitationCaloricInput, PrecipitationCaloricResult,
            VaporPressureProvenance, produce,
        };
        let (analysis, forcing, _, _) = may_inputs();
        let native = prepare_rme_may_native_inputs(&analysis, &forcing).unwrap();
        let frame = may_initial_frame(&native).unwrap();
        let day = may_packet(
            &native,
            may_daily_pt(&forcing, &native, &MAY_EXTREMA).unwrap(),
        )
        .unwrap();
        let first = native.fifth_hour_receipt().unwrap();
        let second = native.sixth_hour_receipt().unwrap();
        let real = second.vapor_pressure_provenance();
        let air = &native.requests()[5];
        let q = air.forcing.specific_humidity_kg_kg;
        let pressure = air.boundary.pressure_pa * q / (0.622 + 0.378 * q);
        let PrecipitationCaloricResult::Receipt(crossed) = produce(PrecipitationCaloricInput {
            phase: second.phase(),
            mass: second.mass(),
            air_temperature: air.forcing.boundary_temperature,
            actual_vapor_pressure: ActualVaporPressurePascals::try_new(pressure).unwrap(),
            vapor_pressure_provenance: VaporPressureProvenance::try_new(
                real.convention(),
                real.conversion_method(),
                real.conversion_reference(),
                real.source_identity(),
                first.vapor_pressure_provenance().support(),
                real.units(),
            )
            .unwrap(),
        })
        .unwrap() else {
            panic!("positive dry input")
        };
        assert_eq!(second.enthalpy(), crossed.enthalpy());
        let before = frame.clone();
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        assert!(matches!(
            executor.run_rme_may_six(&frame, &day, first, &crossed),
            Err(DirectRuntimeError::NativeGroundAdmission(
                openwepp_hillslope_orchestrator::NativeGroundError::Invalid("May six lineage")
            ))
        ));
        assert_eq!(before, frame);
        let retry = executor
            .run_rme_may_six(&frame, &day, first, second)
            .unwrap();
        assert_eq!(retry.deposit(), second);
        assert_eq!(before, frame);
    }

    #[test]
    #[allow(clippy::too_many_lines)] // Exercises all three retained May publication prefixes and atomic retry.
    fn may_selector_publishes_only_a_prefix_and_rejects_bad_inputs() {
        use crate::{
            HillslopeRunRequest, HillslopeRuntimeSelection, HillslopeRuntimeSelectionPolicy,
            SidecarPolicy,
        };
        use std::fs;
        let (analysis, forcing, management, extrema) = may_inputs();
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("rme-may-{}-{stamp}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let out = root.join("out");
        fs::create_dir(&out).unwrap();
        fs::create_dir(root.join("extrema")).unwrap();
        fs::write(
            root.join("test.rme-plant-free"),
            b"schema = \"openwepp-rme-may-arrival-v1\"\n",
        )
        .unwrap();
        fs::write(root.join("column.grib2"), analysis).unwrap();
        fs::write(root.join("management.txt"), management).unwrap();
        for (i, bytes) in extrema.iter().enumerate() {
            let h = 6 * (1 + i / 2);
            let kind = ["max", "min"][i % 2];
            fs::write(root.join(format!("extrema/{h}-{kind}.grib2")), bytes).unwrap();
        }
        let request = HillslopeRunRequest {
            run_dir: root.clone(),
            run_file: "test.rme-plant-free".into(),
            output_dir: out.clone(),
            sidecar_policy: SidecarPolicy::Compat,
            legacy_sidecar_discovery: false,
            manifest_path: None,
        };
        let policy = HillslopeRuntimeSelectionPolicy::new(
            HillslopeRuntimeSelection::DirectProductionExecutor,
            crate::HillslopeDefaultRuntimeActivation::default(),
        );
        let run = || super::super::rme_runfile::execute(&request, policy);
        fs::write(root.join("forcing.txt"), &forcing[1..]).unwrap();
        assert!(matches!(run(), Err(HillslopeCliError::ParseFailure { .. })));
        assert_eq!(fs::read_dir(&out).unwrap().count(), 0);
        fs::write(root.join("forcing.txt"), forcing).unwrap();
        let report = run().unwrap();
        assert!(report.native_daily_result.is_none());
        assert_eq!(
            report.optional_outputs,
            vec![out.join("rme-may-arrival-v1.json")]
        );
        let bytes = fs::read(&report.optional_outputs[0]).unwrap();
        let data: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(report.manifest_path).unwrap()).unwrap();
        assert_eq!(data["completed_day"], false);
        assert_eq!(data["end_s"], 18000);
        assert_eq!(manifest["schema"], "openwepp-rme-arrival-manifest-v1");
        assert_eq!(manifest["result_sha256"], digest_hex(&bytes));
        assert_eq!(fs::read_dir(&out).unwrap().count(), 2);
        fs::write(
            root.join("test.rme-plant-free"),
            b"schema = \"openwepp-rme-may-night-v1\"\n",
        )
        .unwrap();
        // A prior manifest must survive, including when a second selector is used.
        assert!(run().is_err());
        assert_eq!(fs::read_dir(&out).unwrap().count(), 2);
        fs::remove_file(out.join("openwepp_hillslope_run_manifest.json")).unwrap();
        let night = run().unwrap();
        assert!(night.native_daily_result.is_none());
        assert_eq!(
            night.optional_outputs,
            vec![out.join("rme-may-night-v1.json")]
        );
        let result: serde_json::Value =
            serde_json::from_slice(&fs::read(&night.optional_outputs[0]).unwrap()).unwrap();
        assert_eq!(result["arrival"], data);
        assert_eq!(result["next_clock"], 11);
        assert_eq!(result["end_s"], 19_800);
        assert_eq!(result["completed_day"], false);
        assert!(result["sublimation_kg_m2"].as_f64().unwrap() > 0.);
        assert_eq!(fs::read(&report.optional_outputs[0]).unwrap(), bytes);
        let night_bytes = fs::read(&night.optional_outputs[0]).unwrap();
        fs::write(
            root.join("test.rme-plant-free"),
            b"schema = \"openwepp-rme-may-six-v1\"\n",
        )
        .unwrap();
        // Existing manifest blocks the pair atomically; neither sixth result
        // nor either prior prefix may be changed by the failed attempt.
        assert!(run().is_err());
        assert!(!out.join("rme-may-six-v1.json").exists());
        assert_eq!(fs::read(&report.optional_outputs[0]).unwrap(), bytes);
        assert_eq!(fs::read(&night.optional_outputs[0]).unwrap(), night_bytes);
        fs::remove_file(out.join("openwepp_hillslope_run_manifest.json")).unwrap();
        let six = run().unwrap();
        assert_eq!(six.optional_outputs, vec![out.join("rme-may-six-v1.json")]);
        let six_bytes = fs::read(&six.optional_outputs[0]).unwrap();
        let six_result: serde_json::Value = serde_json::from_slice(&six_bytes).unwrap();
        let six_manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(&six.manifest_path).unwrap()).unwrap();
        assert_eq!(six_result["schema"], "openwepp-rme-may-six-v1");
        assert_eq!(six_result["night"], result);
        assert_eq!(six_result["transport"]["edge_count"], 0);
        assert_eq!(six_manifest["schema"], "openwepp-rme-six-manifest-v1");
        assert_eq!(six_manifest["result_sha256"], digest_hex(&six_bytes));
        assert!(run().is_err());
        assert_eq!(fs::read(&six.optional_outputs[0]).unwrap(), six_bytes);
        assert_eq!(fs::read(&report.optional_outputs[0]).unwrap(), bytes);
        assert_eq!(fs::read(&night.optional_outputs[0]).unwrap(), night_bytes);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rme_pair_authentication_commit_and_restart() {
        use std::fs;
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../../docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/spatial/20220622",
        );
        let analysis = fs::read(source.join("column.grib2")).unwrap();
        let mut forcing = fs::read(source.join("point.txt")).unwrap();
        let management = fs::read(source.join("management.txt")).unwrap();
        let extrema: [Vec<u8>; 16] = std::array::from_fn(|i| {
            let end = 6 * (i / 2 + 1);
            let field = ["max", "min"][i % 2];
            fs::read(source.join(format!("{end}-{field}.grib2"))).unwrap()
        });
        let messages = extrema.each_ref().map(Vec::as_slice);
        let mut crossed = messages;
        crossed.swap(0, 8);
        assert!(matches!(
            prepare_rme_pair(&analysis, &forcing, &management, crossed),
            Err(RmePlantFreeError::ExtremaDigest { index: 0 })
        ));
        let job = prepare_rme_pair(&analysis, &forcing, &management, messages).unwrap();
        forcing.pop();
        assert!(matches!(
            prepare_rme_pair(&analysis, &forcing, &management, messages),
            Err(RmePlantFreeError::Paired(
                crate::RmeJuneInputError::ForcingDigest
            ))
        ));
        for (day, packet) in [&job.first.day, &job.second].into_iter().enumerate() {
            assert_eq!(
                usize::try_from(packet.calendar.day_of_month).unwrap(),
                22 + day
            );
            let input = packet.native_ground_day_input.as_ref().unwrap();
            for (index, req) in input.requests.iter().enumerate() {
                let hour = 24 * day + index;
                assert_eq!(req.interval.interval_id, hour as u64 + 1);
                assert_eq!(
                    req.start_time_s.to_bits(),
                    (f64::from(u32::try_from(hour).unwrap()) * 3600.0).to_bits()
                );
            }
        }
        assert!(job.second.initial_soil_water_m.is_none());
        let output = std::env::temp_dir().join(format!("rme-pair-{}", std::process::id()));
        fs::create_dir(&output).unwrap();
        let manifest = output.join("rme-20220622.manifest.json");
        fs::write(&manifest, b"occupied").unwrap();
        assert!(job.start(&output).is_err());
        assert!(!output.join("rme-20220622.json").exists());
        fs::remove_file(&manifest).unwrap();
        let midnight = job.start(&output).unwrap();
        let checkpoint = midnight.checkpoint().unwrap();
        let bytes = checkpoint.as_bytes();
        let digest = Sha256::digest(bytes).into();
        let saved = fs::read(&manifest).unwrap();
        fs::write(&manifest, b"changed").unwrap();
        assert!(job.restore(&output, bytes, &digest).is_err());
        assert!(midnight.publish_second().is_err());
        fs::write(&manifest, saved).unwrap();
        let restored = job.restore(&output, bytes, &digest).unwrap();
        assert_eq!(restored.checkpoint().unwrap(), checkpoint);
        let continuous = midnight.finish().unwrap();
        let replay = restored.publish_second().unwrap();
        assert_eq!(replay, continuous);
        assert_eq!(replay.audit().day_index, 1);
        assert_eq!(replay.audit().calendar.day_of_month, 23);
        assert!(restored.publish_second().is_err());
        assert_eq!(restored.checkpoint().unwrap(), checkpoint);
        fs::remove_dir_all(output).unwrap();
    }

    #[test]
    fn rme_checkpoint_rejects_uncommitted_and_out_of_scope_frames() {
        let (analysis, forcing, management, extrema) = inputs();
        let job = prepare(&analysis, &forcing, &management, &extrema).expect("job");
        assert!(matches!(
            job.frame.serialize_native_midnight_checkpoint(0),
            Err(DirectRuntimeError::MissingDirectUpstream { .. })
        ));
        let (_, checkpoint) = job.execute_with_checkpoint().expect("day");
        let digest: [u8; 32] = Sha256::digest(checkpoint.as_bytes()).into();
        for change in [
            |frame: &mut DirectRunFrame| {
                frame.identity = DirectRunIdentity::new(20_220_622, 1, 1, 2).expect("pair");
            },
            |frame: &mut DirectRunFrame| {
                frame.lanes[0]
                    .native_ground_owner
                    .as_mut()
                    .expect("owner")
                    .binding
                    .source_id = "GFS-sflux-20220622T00Z-f000-diagnostic-only".to_owned();
            },
            |frame: &mut DirectRunFrame| frame.identity.run_id += 1,
            |frame: &mut DirectRunFrame| frame.identity.day_count += 1,
            |frame: &mut DirectRunFrame| {
                frame.lanes[0]
                    .native_ground_owner
                    .as_mut()
                    .expect("owner")
                    .binding
                    .source_id
                    .push('x');
            },
        ] {
            let mut crossed = prepare(&analysis, &forcing, &management, &extrema).expect("job");
            change(&mut crossed.frame);
            assert!(matches!(
                crossed.frame.serialize_native_midnight_checkpoint(0),
                Err(DirectRuntimeError::UnsupportedNativeGroundJoin { .. })
            ));
            assert!(matches!(
                crossed.restore_checkpoint(checkpoint.as_bytes(), &digest),
                Err(DirectRuntimeError::UnsupportedNativeGroundJoin { .. })
            ));
        }
    }

    #[test]
    fn rme_checkpoint_roundtrip_requires_retained_digest() {
        let (analysis, forcing, management, extrema) = inputs();
        let job = prepare(&analysis, &forcing, &management, &extrema).expect("job");
        let (_daily, checkpoint) = job.execute_with_checkpoint().expect("checkpoint");
        let digest: [u8; 32] = Sha256::digest(checkpoint.as_bytes()).into();
        let restored = job
            .restore_checkpoint(checkpoint.as_bytes(), &digest)
            .expect("restore");
        assert_eq!(
            restored.checkpoint().expect("recapture").as_bytes(),
            checkpoint.as_bytes()
        );
        let mut wrong = digest;
        wrong[0] ^= 1;
        assert!(matches!(
            job.restore_checkpoint(checkpoint.as_bytes(), &wrong),
            Err(DirectRuntimeError::DirectDomainViolation {
                field: "rme_plant_free.checkpoint_digest"
            })
        ));
    }

    #[test]
    #[allow(clippy::float_cmp)] // Closed receipt values are exact contract controls.
    #[allow(clippy::too_many_lines)]
    fn rme_plant_free_captures_only_native_result() {
        let (analysis, forcing, management, extrema) = inputs();
        let mut bad_analysis = analysis.clone();
        bad_analysis[0] ^= 1;
        assert!(matches!(
            prepare(&bad_analysis, &forcing, &management, &extrema),
            Err(RmePlantFreeError::Paired(RmeJuneInputError::AnalysisDigest))
        ));
        let mut bad_forcing = forcing.clone();
        bad_forcing[0] ^= 1;
        assert!(matches!(
            prepare(&analysis, &bad_forcing, &management, &extrema),
            Err(RmePlantFreeError::Paired(RmeJuneInputError::ForcingDigest))
        ));
        for replacement in [
            b"root_depth_m=1".as_slice(),
            b"needle_input_kg_m2=1".as_slice(),
            b"fine_woody_input_kg_m2=1".as_slice(),
        ] {
            let mut bad_management = management.clone();
            bad_management.extend_from_slice(replacement);
            assert!(matches!(
                prepare(&analysis, &forcing, &bad_management, &extrema),
                Err(RmePlantFreeError::ManagementDigest)
            ));
        }
        for index in 0..8 {
            let mut bad_extrema = extrema.clone();
            bad_extrema[index][0] ^= 1;
            assert!(
                matches!(prepare(&analysis, &forcing, &management, &bad_extrema),
                Err(RmePlantFreeError::ExtremaDigest { index: observed }) if observed == index)
            );
        }

        let job =
            prepare(&analysis, &forcing, &management, &extrema).expect("admitted plant-free job");
        assert_eq!(job.management_sha256(), MANAGEMENT_SHA256);
        assert!((job.pt_demand_m() - 0.008_046_640_491_237_031).abs() < 1e-16);
        let (frame, day) = job.test_packet();
        assert_eq!(frame.identity.lane_count, 1);
        assert_eq!(frame.identity.day_count, 1);
        let packet = day
            .native_ground_day_input
            .as_ref()
            .expect("native day input");
        assert_eq!(
            packet.root_demand.root_depth_m.as_meters().to_bits(),
            0.0_f64.to_bits()
        );
        assert_eq!(packet.root_demand.lai.as_f64().to_bits(), 0.0_f64.to_bits());
        assert!(packet.root_demand.management_pltol.is_none());
        assert!(
            packet
                .root_demand
                .source_lineage
                .contains(MANAGEMENT_SHA256)
        );
        let layers = &frame.lanes[0].subsurface_layers;
        assert_eq!(
            packet
                .wb14
                .effective_conductivity
                .as_meters_per_second()
                .to_bits(),
            layers[0].conductivity_m_s.to_bits()
        );
        assert_eq!(
            packet.wb14.matric_potential.as_meters().to_bits(),
            layers[0].field_capacity_m.to_bits()
        );
        assert_eq!(
            packet.wb14.storage_capacity.as_meters().to_bits(),
            layers
                .iter()
                .take(2)
                .map(|layer| layer.upper_limit_m - layer.theta_m)
                .sum::<f64>()
                .to_bits()
        );
        let mut trial = frame.clone();
        let result = job.run(&mut trial).expect("native daily result");
        let audit = result.audit();
        assert_eq!(audit.run_id, 20_240_630);
        assert_eq!(audit.hillslope_id, 1);
        assert_eq!(audit.receipt_count, 24);
        assert!(audit.initial_total_water_kg_m2 > 0.0);
        assert!(audit.final_total_water_kg_m2 > 0.0);
        assert_eq!(audit.vapor_liquid_mass_in_kg_m2, 0.0);
        assert_eq!(audit.vapor_liquid_mass_out_kg_m2, 0.0);
        assert_eq!(audit.vapor_ice_mass_in_kg_m2, 0.0);
        assert_eq!(audit.vapor_ice_mass_out_kg_m2, 0.0);
        assert_eq!(audit.sealed_ws, 1.0);

        let mut forged = frame.clone();
        forged.identity.hillslope_id = 2;
        let before = forged.clone();
        assert!(matches!(
            job.run(&mut forged),
            Err(DirectRuntimeError::UnsupportedNativeGroundJoin {
                source: "native daily result topology"
            })
        ));
        assert_eq!(forged, before);
    }
}
