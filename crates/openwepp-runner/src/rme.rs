//! Authenticated, immutable RME diagnostic inputs.

use std::error::Error;
use std::fmt;

use openwepp_hillslope_orchestrator::{
    NativeGroundBoundary, NativeGroundForcing, NativeGroundHourlyRainReceipt, NativeGroundInterval,
    NativeGroundRunRequest, NativeParameterError, RmeModeledNativeColumn,
    produce_rme_modeled_native_initial_column_for_analysis,
};
use openwepp_meteorology::precipitation_caloric::{
    ActualVaporPressurePascals, HumidityConvention, PrecipitationCaloricError,
    PrecipitationCaloricInput, PrecipitationCaloricResult, PrescribedPrecipitationPhase,
    VaporPressureProvenance, produce,
};
use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};
use sha2::{Digest, Sha256};

const ANALYSIS_SHA256: &str = "1f1bcdafa9e57e84fdf0cb9f71afe640bd0b72ae799e9820adb887d34a28d6f1";
const FORCING_SHA256: &str = "780b2ab912b1c76eb578e7aa8406dab5167a6b069164cdc21d30b5c5df13cc0c";
const CYCLE_UTC: &str = "20240630T00Z";

const MAY_ANALYSIS_SHA256: &str =
    "40b03e93cfc5ff96d4d97271cdf4ec9e5f7f42b3409554ff822494b25f2e50b8";
const MAY_FORCING_SHA256: &str = "17f7711f39fb9fe9c41d1a2c0d654a19b96c97bfa070bb26d78aecd9070f051c";
const MAY_CYCLE_UTC: &str = "20240501T00Z";

/// Typed rejection from the closed June native input boundary.
#[derive(Debug)]
pub enum RmeJuneInputError {
    /// The supplied retained analysis does not match the adopted column digest.
    AnalysisDigest,
    /// The supplied point product does not match its adopted digest.
    ForcingDigest,
    /// A matched point-product record did not have exactly eleven ASCII fields.
    Format { hour: usize },
    /// A matched point-product value violated its declared units or domain.
    Unit { hour: usize, field: &'static str },
    /// The frozen modeled-column producer rejected its closed analysis selection.
    Model(NativeParameterError),
    /// The canonical prescribed-phase H&P producer rejected one hourly input.
    Caloric {
        hour: usize,
        source: PrecipitationCaloricError,
    },
}

impl fmt::Display for RmeJuneInputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl Error for RmeJuneInputError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Model(source) => Some(source),
            Self::Caloric { source, .. } => Some(source),
            Self::AnalysisDigest
            | Self::ForcingDigest
            | Self::Format { .. }
            | Self::Unit { .. } => None,
        }
    }
}

/// Paired, authenticated input for the closed June RME diagnostic.
#[derive(Debug, Clone, PartialEq)]
pub struct RmeJuneNativeInputs {
    model: RmeModeledNativeColumn,
    analysis_digest: &'static str,
    forcing_digest: &'static str,
    requests: [NativeGroundRunRequest; 24],
    rain_receipts: [NativeGroundHourlyRainReceipt; 24],
    caloric_results: [PrecipitationCaloricResult; 24],
}

/// Typed rejection from the closed May solid-arrival input boundary.
#[derive(Debug)]
pub enum RmeMayInputError {
    /// The supplied retained analysis does not match the adopted column digest.
    AnalysisDigest,
    /// The supplied point product does not match its adopted digest.
    ForcingDigest,
    /// The shared RME column, forcing or caloric producer rejected this source.
    Input(RmeJuneInputError),
    /// The closed first-arrival predicate did not hold.
    Arrival { field: &'static str },
}

impl fmt::Display for RmeMayInputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl Error for RmeMayInputError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Input(source) => Some(source),
            Self::AnalysisDigest | Self::ForcingDigest | Self::Arrival { .. } => None,
        }
    }
}

/// Closed May native inputs.  The entire dry caloric transcript and daily
/// forcing are retained, while only the five completed intervals may be
/// consumed by the arrival candidate.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RmeMayNativeInputs {
    model: RmeModeledNativeColumn,
    requests: [NativeGroundRunRequest; 24],
    caloric_results: [PrecipitationCaloricResult; 24],
}

impl RmeMayNativeInputs {
    /// Immutable modeled column selected by the authenticated analysis bytes.
    #[must_use]
    pub(crate) const fn model(&self) -> &RmeModeledNativeColumn {
        &self.model
    }

    /// The full authenticated daily forcing, whose first five intervals form
    /// the admitted candidate prefix.
    #[must_use]
    pub(crate) const fn requests(&self) -> &[NativeGroundRunRequest; 24] {
        &self.requests
    }

    /// The unique positive fifth-hour dry caloric receipt.
    pub(crate) fn fifth_hour_receipt(
        &self,
    ) -> Result<
        &openwepp_meteorology::precipitation_caloric::PrecipitationCaloricReceipt,
        RmeMayInputError,
    > {
        match &self.caloric_results[4] {
            PrecipitationCaloricResult::Receipt(receipt) => Ok(receipt),
            PrecipitationCaloricResult::ZeroMass(_) => Err(RmeMayInputError::Arrival {
                field: "fifth_hour_dry_receipt",
            }),
        }
    }

    /// The unique positive sixth-hour dry caloric receipt.
    pub(crate) fn sixth_hour_receipt(
        &self,
    ) -> Result<
        &openwepp_meteorology::precipitation_caloric::PrecipitationCaloricReceipt,
        RmeMayInputError,
    > {
        match &self.caloric_results[5] {
            PrecipitationCaloricResult::Receipt(receipt) => Ok(receipt),
            PrecipitationCaloricResult::ZeroMass(_) => Err(RmeMayInputError::Arrival {
                field: "sixth_hour_dry_receipt",
            }),
        }
    }

    /// The unique positive thirteenth-hour dry caloric receipt.
    pub(crate) fn thirteenth_hour_receipt(
        &self,
    ) -> Result<
        &openwepp_meteorology::precipitation_caloric::PrecipitationCaloricReceipt,
        RmeMayInputError,
    > {
        match &self.caloric_results[12] {
            PrecipitationCaloricResult::Receipt(receipt) => Ok(receipt),
            PrecipitationCaloricResult::ZeroMass(_) => Err(RmeMayInputError::Arrival {
                field: "thirteenth_hour_dry_receipt",
            }),
        }
    }

    /// The three positive dry caloric receipts following the sunrise endpoint.
    pub(crate) fn daylight_receipts(
        &self,
    ) -> Result<
        [&openwepp_meteorology::precipitation_caloric::PrecipitationCaloricReceipt; 3],
        RmeMayInputError,
    > {
        let receipt = |index: usize, field| match &self.caloric_results[index] {
            PrecipitationCaloricResult::Receipt(receipt) => Ok(receipt),
            PrecipitationCaloricResult::ZeroMass(_) => Err(RmeMayInputError::Arrival { field }),
        };
        Ok([
            receipt(13, "fourteenth_hour_dry_receipt")?,
            receipt(14, "fifteenth_hour_dry_receipt")?,
            receipt(15, "sixteenth_hour_dry_receipt")?,
        ])
    }
}

impl RmeJuneNativeInputs {
    /// Immutable modeled column selected by the authenticated analysis bytes.
    #[must_use]
    pub const fn model(&self) -> &RmeModeledNativeColumn {
        &self.model
    }

    /// The SHA-256 authenticated analysis identity.
    #[must_use]
    pub const fn analysis_sha256(&self) -> &'static str {
        self.analysis_digest
    }

    /// The SHA-256 authenticated point-product identity.
    #[must_use]
    pub const fn forcing_sha256(&self) -> &'static str {
        self.forcing_digest
    }

    /// Exactly 24 ordered, snow-free native requests.
    #[must_use]
    pub const fn requests(&self) -> &[NativeGroundRunRequest; 24] {
        &self.requests
    }

    /// Exactly 24 source-qualified liquid-rain receiver receipts.
    #[must_use]
    pub const fn rain_receipts(&self) -> &[NativeGroundHourlyRainReceipt; 24] {
        &self.rain_receipts
    }

    /// Original H&P results, retaining provenance and positive-mass convergence.
    #[must_use]
    pub const fn caloric_results(&self) -> &[PrecipitationCaloricResult; 24] {
        &self.caloric_results
    }
}

/// Authenticates and prepares the one admitted June RME external point product.
///
/// # Errors
///
/// Returns a typed digest, format, unit, modeled-column, or caloric failure.
/// No partial result is emitted on failure.
#[allow(clippy::too_many_lines)] // The atomic boundary keeps the paired construction auditable.
pub fn prepare_rme_june_native_inputs(
    analysis: &[u8],
    forcing: &[u8],
) -> Result<RmeJuneNativeInputs, RmeJuneInputError> {
    if digest_hex(analysis) != ANALYSIS_SHA256 {
        return Err(RmeJuneInputError::AnalysisDigest);
    }
    if digest_hex(forcing) != FORCING_SHA256 {
        return Err(RmeJuneInputError::ForcingDigest);
    }
    let model = produce_rme_modeled_native_initial_column_for_analysis(CYCLE_UTC, ANALYSIS_SHA256)
        .map_err(RmeJuneInputError::Model)?;
    assemble(model, forcing, 0, "GFS sflux 2024063000 point 1230876")
}

/// Authenticates the May source packet and constructs its closed first-arrival
/// prefix.  Hourly forcing retains no rain receipt: the separately sealed
/// fifth-hour dry receipt is the sole material event.
///
/// # Errors
///
/// Returns a typed authentication, source-format, unit, caloric, or arrival
/// predicate failure before a partial packet can be returned.
#[allow(clippy::too_many_lines)]
pub(crate) fn prepare_rme_may_native_inputs(
    analysis: &[u8],
    forcing: &[u8],
) -> Result<RmeMayNativeInputs, RmeMayInputError> {
    if digest_hex(analysis) != MAY_ANALYSIS_SHA256 {
        return Err(RmeMayInputError::AnalysisDigest);
    }
    if digest_hex(forcing) != MAY_FORCING_SHA256 {
        return Err(RmeMayInputError::ForcingDigest);
    }
    let model =
        produce_rme_modeled_native_initial_column_for_analysis(MAY_CYCLE_UTC, MAY_ANALYSIS_SHA256)
            .map_err(|e| RmeMayInputError::Input(RmeJuneInputError::Model(e)))?;
    let text = std::str::from_utf8(forcing)
        .map_err(|_| RmeMayInputError::Input(RmeJuneInputError::Format { hour: 0 }))?;
    let mut requests = Vec::with_capacity(24);
    let mut calorics = Vec::with_capacity(24);
    let mut total_mass = 0.0;
    let column = model.direct_initial_column();
    for (index, line) in text.lines().enumerate() {
        let (request, result, mass) = point_hour(&column, line, index + 1, PointSource::May)
            .map_err(RmeMayInputError::Input)?;
        total_mass += mass.as_kg_m2();
        requests.push(request);
        calorics.push(result);
    }
    let format = |_| RmeMayInputError::Input(RmeJuneInputError::Format { hour: 25 });
    let requests: [NativeGroundRunRequest; 24] = requests.try_into().map_err(format)?;
    let caloric_results: [PrecipitationCaloricResult; 24] = calorics
        .try_into()
        .map_err(|_| RmeMayInputError::Input(RmeJuneInputError::Format { hour: 25 }))?;
    if requests[..4]
        .iter()
        .any(|request| request.forcing.rain_kg_m2_s != 0.0)
        || requests[4].forcing.rain_kg_m2_s != 0.0
        || requests[5].forcing.rain_kg_m2_s != 0.0
        || caloric_results[..4]
            .iter()
            .any(|result| !matches!(result, PrecipitationCaloricResult::ZeroMass(_)))
        || !matches!(caloric_results[4], PrecipitationCaloricResult::Receipt(_))
        || !matches!(caloric_results[5], PrecipitationCaloricResult::Receipt(_))
        || !matches!(
            &caloric_results[5],
            PrecipitationCaloricResult::Receipt(receipt)
                if receipt.mass().as_kg_m2().to_bits() == 0.000_719_999_999_999_999_9_f64.to_bits()
                    && receipt.temperature().as_kelvin().to_bits() == 269.834_926_908_870_67_f64.to_bits()
                    && receipt.enthalpy().as_j_m2().to_bits() == (-5.026_711_629_541_189_6_f64).to_bits()
                    && receipt.vapor_pressure_provenance().support()
                        == "tile:1:provider:2:clock:11:end:21600:event:29:kg_m2_tile"
        )
        // Chronological binary64 sum of the authenticated 24 hourly masses.
        || total_mass.to_bits() != 0.220_320_000_000_000_02_f64.to_bits()
    {
        return Err(RmeMayInputError::Arrival {
            field: "first_dry_arrival",
        });
    }
    Ok(RmeMayNativeInputs {
        model,
        requests,
        caloric_results,
    })
}

const PAIR_COLUMN: &str = "2066a15fa92ee51cb2987815f4c1629789b1cd27948a3b31ebf1ebb0683a3929";
const PAIR_FORCING: &str = "a29ea616a743269c49e98f0aea872ad245fb1e5f91322b85a9b1130b41a54e35";

type PairDay<'a> = (Box<RmeJuneNativeInputs>, &'a [u8]);

pub(crate) fn pair_inputs<'a>(
    analysis: &[u8],
    forcing: &'a [u8],
) -> Result<[PairDay<'a>; 2], RmeJuneInputError> {
    if digest_hex(analysis) != PAIR_COLUMN {
        return Err(RmeJuneInputError::AnalysisDigest);
    }
    if digest_hex(forcing) != PAIR_FORCING {
        return Err(RmeJuneInputError::ForcingDigest);
    }
    let model = produce_rme_modeled_native_initial_column_for_analysis("20220622T00Z", PAIR_COLUMN)
        .map_err(RmeJuneInputError::Model)?;
    let (end, _) = forcing
        .iter()
        .enumerate()
        .filter(|(_, byte)| **byte == b'\n')
        .nth(23)
        .ok_or(RmeJuneInputError::Format { hour: 24 })?;
    let (first, second) = forcing.split_at(end + 1);
    let provenance = "GFS sflux 2022062200 point 1230876";
    Ok([
        (
            Box::new(assemble(model.clone(), first, 0, provenance)?),
            first,
        ),
        (Box::new(assemble(model, second, 24, provenance)?), second),
    ])
}

#[allow(
    clippy::too_many_lines,
    reason = "One complete authenticated day of matched source and caloric receipts."
)]
fn assemble(
    model: RmeModeledNativeColumn,
    forcing: &[u8],
    offset: usize,
    provenance: &'static str,
) -> Result<RmeJuneNativeInputs, RmeJuneInputError> {
    let column = model.direct_initial_column();
    let text = std::str::from_utf8(forcing).map_err(|_| RmeJuneInputError::Format { hour: 0 })?;
    let mut requests = Vec::with_capacity(24);
    let mut receipts = Vec::with_capacity(24);
    let mut calorics = Vec::with_capacity(24);
    for (index, line) in text.lines().enumerate() {
        let hour = offset + index + 1;
        let source = if model.analysis_sha256() == PAIR_COLUMN {
            PointSource::DryPair(provenance)
        } else {
            PointSource::Rain(provenance)
        };
        let (request, result, mass) = point_hour(&column, line, hour, source)?;
        let (receipt_temperature, receipt_enthalpy) = match &result {
            PrecipitationCaloricResult::ZeroMass(receipt) => (
                TemperatureKelvin::try_new(273.15).map_err(|_| RmeJuneInputError::Unit {
                    hour,
                    field: "zero_mass_reference_temperature_k",
                })?,
                receipt.enthalpy(),
            ),
            PrecipitationCaloricResult::Receipt(receipt) => {
                (receipt.temperature(), receipt.enthalpy())
            }
        };
        requests.push(request);
        receipts.push(NativeGroundHourlyRainReceipt {
            mass,
            enthalpy: receipt_enthalpy,
            temperature: receipt_temperature,
            receiver_lineage: format!("GFS-RME-H&P-{hour}"),
        });
        calorics.push(result);
    }
    let requests = requests
        .try_into()
        .map_err(|_| RmeJuneInputError::Format { hour: 25 })?;
    let rain_receipts = receipts
        .try_into()
        .map_err(|_| RmeJuneInputError::Format { hour: 25 })?;
    let caloric_results = calorics
        .try_into()
        .map_err(|_| RmeJuneInputError::Format { hour: 25 })?;
    let pair = model.analysis_sha256() == PAIR_COLUMN;
    Ok(RmeJuneNativeInputs {
        analysis_digest: if pair { PAIR_COLUMN } else { ANALYSIS_SHA256 },
        forcing_digest: if pair { PAIR_FORCING } else { FORCING_SHA256 },
        model,
        requests,
        rain_receipts,
        caloric_results,
    })
}

fn digest_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[allow(clippy::too_many_arguments)]
fn validate_hour(
    hour: usize,
    temperature: f64,
    humidity: f64,
    east_wind: f64,
    north_wind: f64,
    pressure: f64,
    rain: f64,
    longwave: f64,
    vis_beam: f64,
    vis_diffuse: f64,
    nir_beam: f64,
    nir_diffuse: f64,
) -> Result<(), RmeJuneInputError> {
    for (field, value) in [
        ("temperature_k", temperature),
        ("specific_humidity_kg_kg", humidity),
        ("eastward_wind_m_s", east_wind),
        ("northward_wind_m_s", north_wind),
        ("pressure_pa", pressure),
        ("rain_kg_m2_s", rain),
        ("lw_down_w_m2", longwave),
        ("vis_beam_w_m2", vis_beam),
        ("vis_diffuse_w_m2", vis_diffuse),
        ("nir_beam_w_m2", nir_beam),
        ("nir_diffuse_w_m2", nir_diffuse),
    ] {
        if !value.is_finite() {
            return Err(RmeJuneInputError::Unit { hour, field });
        }
    }
    if !(250.0..=320.0).contains(&temperature) {
        return Err(RmeJuneInputError::Unit {
            hour,
            field: "temperature_k",
        });
    }
    if !(0.0..1.0).contains(&humidity) {
        return Err(RmeJuneInputError::Unit {
            hour,
            field: "specific_humidity_kg_kg",
        });
    }
    if pressure <= 0.0 || rain < 0.0 {
        return Err(RmeJuneInputError::Unit {
            hour,
            field: if pressure <= 0.0 {
                "pressure_pa"
            } else {
                "rain_kg_m2_s"
            },
        });
    }
    let wind_speed = east_wind.hypot(north_wind);
    if !wind_speed.is_finite() || wind_speed <= 0.0 {
        return Err(RmeJuneInputError::Unit {
            hour,
            field: "wind_m_s",
        });
    }
    for (field, value) in [
        ("lw_down_w_m2", longwave),
        ("vis_beam_w_m2", vis_beam),
        ("vis_diffuse_w_m2", vis_diffuse),
        ("nir_beam_w_m2", nir_beam),
        ("nir_diffuse_w_m2", nir_diffuse),
    ] {
        if value < 0.0 {
            return Err(RmeJuneInputError::Unit { hour, field });
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum PointSource {
    Rain(&'static str),
    DryPair(&'static str),
    May,
}

#[allow(
    clippy::too_many_lines,
    reason = "One authenticated point record binds the caloric and atmospheric operands together."
)]
fn point_hour(
    column: &openwepp_hillslope_orchestrator::DirectNativeGroundInitialColumn,
    line: &str,
    hour: usize,
    source: PointSource,
) -> Result<(NativeGroundRunRequest, PrecipitationCaloricResult, AreaMass), RmeJuneInputError> {
    let values = line
        .split_ascii_whitespace()
        .map(str::parse::<f64>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| RmeJuneInputError::Format { hour })?;
    let [
        temperature,
        humidity,
        east_wind,
        north_wind,
        pressure,
        precipitation,
        longwave,
        vis_beam,
        vis_diffuse,
        nir_beam,
        nir_diffuse,
    ] = values[..]
    else {
        return Err(RmeJuneInputError::Format { hour });
    };
    if matches!(source, PointSource::DryPair(_)) && precipitation != 0.0 {
        return Err(RmeJuneInputError::Unit {
            hour,
            field: "dry_pair_precipitation",
        });
    }
    validate_hour(
        hour,
        temperature,
        humidity,
        east_wind,
        north_wind,
        pressure,
        precipitation,
        longwave,
        vis_beam,
        vis_diffuse,
        nir_beam,
        nir_diffuse,
    )?;
    let boundary_temperature =
        TemperatureKelvin::try_new(temperature).map_err(|_| RmeJuneInputError::Unit {
            hour,
            field: "temperature_k",
        })?;
    let mass = AreaMass::try_new(precipitation * 3600.0).map_err(|_| RmeJuneInputError::Unit {
        hour,
        field: "rain_kg_m2_s",
    })?;
    let vapor_pressure = pressure * humidity / (0.622 + 0.378 * humidity);
    if !vapor_pressure.is_finite() || vapor_pressure < 0.0 || vapor_pressure >= pressure {
        return Err(RmeJuneInputError::Unit {
            hour,
            field: "actual_vapor_pressure_pa",
        });
    }
    let support = format!("UTC hour ending {hour} prescribed right endpoint");
    let (phase, provenance, support) = match source {
        PointSource::Rain(id) | PointSource::DryPair(id) => {
            (PrescribedPrecipitationPhase::Rain, id.to_owned(), support)
        }
        PointSource::May if hour == 5 => (
            PrescribedPrecipitationPhase::DrySnow,
            "GFS-sflux-20240501T00Z-f005-RME-dry-endpoint".to_owned(),
            "tile:1:provider:2:clock:9:end:18000:event:25:kg_m2_tile".to_owned(),
        ),
        PointSource::May if hour == 6 => (
            PrescribedPrecipitationPhase::DrySnow,
            "GFS-sflux-20240501T00Z-f006-RME-dry-endpoint".to_owned(),
            "tile:1:provider:2:clock:11:end:21600:event:29:kg_m2_tile".to_owned(),
        ),
        PointSource::May if (13..=16).contains(&hour) => (
            PrescribedPrecipitationPhase::DrySnow,
            format!("GFS-sflux-20240501T00Z-f{hour:03}-RME-dry-endpoint"),
            format!(
                "tile:1:provider:2:clock:{}:end:{}:event:{}:kg_m2_tile",
                2 * hour - 1,
                3600 * hour,
                4 * hour + 5
            ),
        ),
        PointSource::May => (
            PrescribedPrecipitationPhase::DrySnow,
            format!("GFS-sflux-20240501T00Z-f{hour:03}"),
            format!("UTC hour ending {hour} phase diagnostic"),
        ),
    };
    let result = produce(PrecipitationCaloricInput {
        phase,
        mass,
        air_temperature: boundary_temperature,
        actual_vapor_pressure: ActualVaporPressurePascals::try_new(vapor_pressure).map_err(
            |_| RmeJuneInputError::Unit {
                hour,
                field: "actual_vapor_pressure_pa",
            },
        )?,
        vapor_pressure_provenance: VaporPressureProvenance::try_new(
            HumidityConvention::DirectVaporPressure,
            "External e=PS*q/(0.622+0.378*q)",
            "NOAA flux handbook PSD-311v3 specific humidity",
            provenance,
            support,
            "Pa",
        )
        .map_err(|source| RmeJuneInputError::Caloric { hour, source })?,
    })
    .map_err(|source| RmeJuneInputError::Caloric { hour, source })?;
    let request = NativeGroundRunRequest {
        interval: NativeGroundInterval {
            interval_id: hour as u64,
            provider_id: column.provider_id.clone(),
            area_id: column.area_id.clone(),
        },
        start_time_s: f64::from(
            u32::try_from(hour - 1).map_err(|_| RmeJuneInputError::Format { hour })?,
        ) * 3600.0,
        duration_s: 3600.0,
        trace: false,
        boundary: NativeGroundBoundary {
            provider_id: column.provider_id.clone(),
            area_id: column.area_id.clone(),
            pai: 0.0,
            canopy_provider_id: None,
            pressure_pa: pressure,
            wind_m_s: east_wind.hypot(north_wind),
            reference_height_m: 10.0,
            displacement_m: 0.0,
            momentum_roughness_m: 0.01,
            ground_roughness_m: 0.01,
            vis_albedo: 0.10,
            nir_albedo: 0.18,
            emissivity: 0.96,
            neutral: true,
        },
        forcing: NativeGroundForcing {
            boundary_temperature,
            specific_humidity_kg_kg: humidity,
            sw_direct_vis_w_m2: vis_beam,
            sw_diffuse_vis_w_m2: vis_diffuse,
            sw_direct_nir_w_m2: nir_beam,
            sw_diffuse_nir_w_m2: nir_diffuse,
            lw_down_w_m2: longwave,
            rain_kg_m2_s: 0.0,
            ground_snow_kg_m2: 0.0,
            terminal_packet: false,
        },
    };
    Ok((request, result, mass))
}
