//! Closed, owner-prescribed plant-free RME June diagnostic.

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
    ElapsedTimeSeconds, FiniteDimensionless, FractionUnitInterval, LinearRateMetersPerSecond,
    TemperatureCelsius, WaterDepthMeters,
};
use sha2::{Digest, Sha256};

use crate::{RmeJuneInputError, RmeJuneNativeInputs, prepare_rme_june_native_inputs};

use super::{DirectProductionInfiltrationAuthority, DirectProductionPriestleyTaylorAuthority};

const MANAGEMENT_SHA256: &str = "dbc78c7960a989a4a1bde1c8af9b4dbe173106aaac44bd0036322bf9e3f368a3";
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
    JuneControl,
    First,
    Second,
}

impl RmeDate {
    fn calendar(self) -> DirectPublicationCalendarDay {
        let (year, julian_day, day_of_month) = match self {
            Self::JuneControl => (2024, 182, 30),
            Self::First => (2022, 173, 22),
            Self::Second => (2022, 174, 23),
        };
        DirectPublicationCalendarDay {
            year: i32::from(year),
            julian_day,
            month: 6,
            day_of_month,
            water_year: year,
        }
    }
    fn index(self) -> usize {
        usize::from(matches!(self, Self::Second))
    }
    fn management(self) -> &'static str {
        match self {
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
    let model = native.model();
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
    let model = native.model();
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
    day.precipitation_m = native
        .rain_receipts()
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
        requests: native.requests().clone(),
        rain_receipts: native.rain_receipts().clone(),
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

fn daily_pt(
    forcing: &[u8],
    native: &RmeJuneNativeInputs,
    extrema: &[(&str, f64)],
) -> Result<f64, RmePlantFreeError> {
    let (vis, nir) = native
        .requests()
        .iter()
        .fold((0.0, 0.0), |(vis, nir), request| {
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
    let carrier = authenticated_daily_carrier(forcing, native, vis, nir, max, min)?;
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
    native: &RmeJuneNativeInputs,
    vis: f64,
    nir: f64,
    maximum_temperature_k: f64,
    minimum_temperature_k: f64,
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
    let precipitation_m = native
        .rain_receipts()
        .iter()
        .map(|receipt| receipt.mass.as_kg_m2())
        .sum::<f64>()
        / 1000.0;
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
