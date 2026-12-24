//! One-day, create-only publication for supplied-native daily sinks.
//!
//! This module deliberately has no executor dependency: the caller owns the
//! private candidate and may install it only after this function succeeds.

use std::cell::RefCell;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use openwepp_unit_boundary::{
    AreaEnergy, AreaMass, ElapsedTimeSeconds, LinearRateMetersPerSecond, TemperatureKelvin,
    WaterDepthMeters,
};
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use sha2::{Digest, Sha256};

const SCHEMA: &str = "openwepp-native-day-manifest-v1";
type V5Number<'a> = dyn Fn(&serde_json::Map<String, serde_json::Value>, &str) -> Result<f64, NativeDayPublicationError>
    + 'a;

#[derive(Debug, Clone, Copy)]
struct V5BiologyReadback {
    post: openwepp_hillslope_orchestrator::DirectGrowthStateSurface,
    pltol: f64,
    eto_mm_day: f64,
    kcb_adjusted: f64,
    rawp: f64,
}

/// Private semantic custody for the connected-lane-only import table.  The
/// legacy V5/V6 wire body is validated unchanged after this context is held.
#[derive(Clone)]
struct ConnectedImportContext {
    hours: [Vec<ConnectedImport>; 24],
    previous_lane_bodies: Vec<Vec<u8>>,
    authenticated_depths: RefCell<[Option<ConnectedTransferDepths>; 24]>,
}

#[derive(Clone, Copy)]
#[allow(
    clippy::struct_field_names,
    reason = "The explicit unit suffix is part of the publication wire vocabulary."
)]
pub(crate) struct ConnectedTransferDepths {
    pub wb14_runoff_m: f64,
    pub top_saturation_m: f64,
    pub lateral_m: f64,
}

#[derive(Clone)]
struct ConnectedImport {
    mass_kg_m2: f64,
    enthalpy_j_m2: f64,
    source_lineage: String,
}

/// The already-admitted identities and raw-input digests binding one sink.
#[derive(Debug, Clone)]
pub(crate) struct NativeDayPublication<'a> {
    pub(crate) native_daily: &'a Path,
    pub(crate) run_id: u64,
    pub(crate) day_ordinal: u64,
    pub(crate) day_interval_id: u64,
    pub(crate) utc_date: &'a str,
    pub(crate) supplied_json_sha256: &'a str,
    pub(crate) runfile_sha256: &'a str,
    pub(crate) supplied_pointer: &'a str,
    pub(crate) sink_bytes: &'a [u8],
    /// Internal admitted context for the V4 joint common-node inverse.  It is
    /// never serialized and V1--V3 readers remain byte-only.
    pub(crate) v4_parameters: Option<&'a openwepp_hillslope_orchestrator::NativeGroundParameters>,
    /// Fresh admitted V3 input for V5 source-to-sink identity checks.
    pub(crate) v5_source: Option<&'a crate::hillslope::supplied_native::SuppliedNativeGroundRunV3>,
    /// Fresh V2 source and already-qualified cold custody for V2--V4 public
    /// records.  This is read-only final-only admission context, never a
    /// serializer input or a solver replay path.
    pub(crate) v2_source: Option<NativeDayV2Source<'a>>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct NativeDayV2Source<'a> {
    pub(crate) common: &'a crate::hillslope::supplied_native::SuppliedNativeGroundRunV1,
    pub(crate) cold_source:
        &'a openwepp_hillslope_orchestrator::supplied_native_contract::ColdSnowDayV1,
    pub(crate) cold_day: &'a openwepp_hillslope_orchestrator::DirectGenericColdDayInput,
    pub(crate) initial_state: &'a openwepp_hillslope_orchestrator::NativeGroundState,
    pub(crate) parameters: &'a openwepp_hillslope_orchestrator::NativeGroundParameters,
}

#[derive(Debug)]
pub(crate) enum NativeDayPublicationError {
    InvalidRequest(&'static str),
    Io {
        operation: &'static str,
        path: PathBuf,
        source: std::io::Error,
    },
    Existing(&'static str),
    Manifest(&'static str),
    Conflict(&'static str),
    Cleanup {
        primary: Box<Self>,
        cleanup: Box<Self>,
    },
    #[cfg(not(unix))]
    UnsupportedPlatform,
}

impl fmt::Display for NativeDayPublicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRequest(field) => {
                write!(f, "invalid native daily publication request: {field}")
            }
            Self::Io {
                operation,
                path,
                source,
            } => write!(
                f,
                "native daily publication {operation} {}: {source}",
                path.display()
            ),
            Self::Existing(kind) => {
                write!(f, "native daily publication has invalid existing {kind}")
            }
            Self::Manifest(field) => {
                write!(f, "native daily publication manifest invalid: {field}")
            }
            Self::Conflict(kind) => write!(f, "native daily publication conflict: {kind}"),
            Self::Cleanup { primary, cleanup } => write!(
                f,
                "native daily publication failed ({primary}) and cleanup failed ({cleanup})"
            ),
            #[cfg(not(unix))]
            Self::UnsupportedPlatform => write!(
                f,
                "native daily publication requires identity-safe Unix cleanup"
            ),
        }
    }
}
impl std::error::Error for NativeDayPublicationError {}

#[derive(Debug, Serialize)]
struct DayManifest<'a> {
    schema: &'static str,
    run_id: u64,
    lane_id: u8,
    day_ordinal: u64,
    day_interval_id: u64,
    utc_date: &'a str,
    sink_filename: String,
    sink_sha256: String,
    supplied_json_sha256: &'a str,
    runfile_sha256: &'a str,
    supplied_pointer: &'a str,
}

#[derive(Debug)]
struct ParsedManifest {
    schema: String,
    run_id: u64,
    lane_id: u64,
    day_ordinal: u64,
    day_interval_id: u64,
    utc_date: String,
    sink_filename: String,
    sink_sha256: String,
    supplied_json_sha256: String,
    runfile_sha256: String,
    supplied_pointer: String,
}

#[derive(Debug)]
#[allow(clippy::struct_excessive_bools)] // Independent wire-field presence flags can coexist in mixed-version bodies.
struct SinkHeader {
    schema: String,
    version: u64,
    run_id: u64,
    lane_id: u64,
    day_ordinal: u64,
    day_interval_id: u64,
    utc_date: String,
    has_cold_snow: bool,
    has_phase_continuation: bool,
    has_common_node_continuation: bool,
    has_litter_phase_continuation: bool,
}

const SINK_FIELDS: &[&str] = &[
    "schema",
    "version",
    "sink_id",
    "binding",
    "identity",
    "requests",
    "rain_receipts",
    "initial_state",
    "final_state",
    "authoritative",
    "diagnostics",
    "residuals",
    "plant_free",
    "cold_snow",
    "phase_continuation",
    "common_node_continuation",
    "litter_phase_continuation",
    "energy_accounting",
];

#[allow(
    dead_code,
    reason = "Fields enforce the closed V2 cold-snow grammar during deserialization."
)]
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ColdSnowHeader {
    control: serde_json::Value,
    raw_basis_sha256: serde_json::Value,
    initial_snow: serde_json::Value,
    final_snow: serde_json::Value,
    initial_cover: serde_json::Value,
    final_cover: serde_json::Value,
    clocks: serde_json::Value,
    snow_residuals: serde_json::Value,
    combined_residuals: serde_json::Value,
}

impl<'de> Deserialize<'de> for SinkHeader {
    #[allow(clippy::too_many_lines)] // Keep the closed header visitor and duplicate-field checks together.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = SinkHeader;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a strict native daily sink")
            }
            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut schema = None;
                let mut version = None;
                let mut sink = None;
                let mut identity = None;
                let mut cold_snow = None;
                let mut phase_continuation = None;
                let mut common_node_continuation = None;
                let mut litter_phase_continuation = None;
                let mut seen = std::collections::BTreeSet::new();
                while let Some(key) = map.next_key::<String>()? {
                    if !seen.insert(key.clone()) {
                        return Err(de::Error::custom(format!("duplicate field {key}")));
                    }
                    match key.as_str() {
                        "schema" => {
                            if schema.is_some() {
                                return Err(de::Error::duplicate_field("schema"));
                            }
                            schema = Some(map.next_value()?);
                        }
                        "version" => {
                            if version.is_some() {
                                return Err(de::Error::duplicate_field("version"));
                            }
                            version = Some(map.next_value()?);
                        }
                        "sink_id" => {
                            if sink.is_some() {
                                return Err(de::Error::duplicate_field("sink_id"));
                            }
                            sink = Some(map.next_value::<SinkId>()?);
                        }
                        "identity" => {
                            if identity.is_some() {
                                return Err(de::Error::duplicate_field("identity"));
                            }
                            identity = Some(map.next_value::<SinkIdentity>()?);
                        }
                        "binding" | "requests" | "rain_receipts" | "initial_state"
                        | "final_state" | "authoritative" | "diagnostics" | "residuals"
                        | "plant_free" | "energy_accounting" => {
                            let _: de::IgnoredAny = map.next_value()?;
                        }
                        "cold_snow" => {
                            if cold_snow.is_some() {
                                return Err(de::Error::duplicate_field("cold_snow"));
                            }
                            // The V3 cold container retains the V2 top-level
                            // members; parse it regardless of key order.
                            let _: ColdSnowHeader = map.next_value()?;
                            cold_snow = Some(());
                        }
                        "phase_continuation" => {
                            if phase_continuation.is_some() {
                                return Err(de::Error::duplicate_field("phase_continuation"));
                            }
                            let _: de::IgnoredAny = map.next_value()?;
                            phase_continuation = Some(());
                        }
                        "common_node_continuation" => {
                            if common_node_continuation.is_some() {
                                return Err(de::Error::duplicate_field("common_node_continuation"));
                            }
                            let _: de::IgnoredAny = map.next_value()?;
                            common_node_continuation = Some(());
                        }
                        "litter_phase_continuation" => {
                            if litter_phase_continuation.is_some() {
                                return Err(de::Error::duplicate_field(
                                    "litter_phase_continuation",
                                ));
                            }
                            let _: de::IgnoredAny = map.next_value()?;
                            litter_phase_continuation = Some(());
                        }
                        _ => return Err(de::Error::unknown_field(&key, SINK_FIELDS)),
                    }
                }
                let sink = sink.ok_or_else(|| de::Error::missing_field("sink_id"))?;
                let identity = identity.ok_or_else(|| de::Error::missing_field("identity"))?;
                Ok(SinkHeader {
                    schema: schema.ok_or_else(|| de::Error::missing_field("schema"))?,
                    version: version.ok_or_else(|| de::Error::missing_field("version"))?,
                    run_id: sink.run_id,
                    lane_id: sink.lane_id,
                    day_ordinal: sink.day_ordinal,
                    day_interval_id: sink.day_interval_id,
                    utc_date: identity.utc_date,
                    has_cold_snow: cold_snow.is_some(),
                    has_phase_continuation: phase_continuation.is_some(),
                    has_common_node_continuation: common_node_continuation.is_some(),
                    has_litter_phase_continuation: litter_phase_continuation.is_some(),
                })
            }
        }
        deserializer.deserialize_map(V)
    }
}
struct SinkId {
    run_id: u64,
    lane_id: u64,
    day_ordinal: u64,
    day_interval_id: u64,
}
struct SinkIdentity {
    utc_date: String,
}
impl<'de> Deserialize<'de> for SinkId {
    fn deserialize<D>(d: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct X {
            run_id: u64,
            lane_id: u64,
            day_ordinal: u64,
            day_interval_id: u64,
        }
        let x = X::deserialize(d)?;
        Ok(Self {
            run_id: x.run_id,
            lane_id: x.lane_id,
            day_ordinal: x.day_ordinal,
            day_interval_id: x.day_interval_id,
        })
    }
}
impl<'de> Deserialize<'de> for SinkIdentity {
    fn deserialize<D>(d: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct X {
            utc_date: String,
        }
        let x = X::deserialize(d)?;
        Ok(Self {
            utc_date: x.utc_date,
        })
    }
}

impl<'de> Deserialize<'de> for ParsedManifest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ManifestVisitor;
        impl<'de> Visitor<'de> for ManifestVisitor {
            type Value = ParsedManifest;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a strict native day manifest")
            }
            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut schema = None;
                let mut run_id = None;
                let mut lane_id = None;
                let mut day_ordinal = None;
                let mut day_interval_id = None;
                let mut utc_date = None;
                let mut sink_filename = None;
                let mut sink_sha256 = None;
                let mut supplied_json_sha256 = None;
                let mut runfile_sha256 = None;
                let mut supplied_pointer = None;
                while let Some(key) = map.next_key::<String>()? {
                    macro_rules! put {
                        ($name:literal, $slot:ident, $ty:ty) => {
                            if key == $name {
                                if $slot.is_some() {
                                    return Err(de::Error::duplicate_field($name));
                                }
                                $slot = Some(map.next_value::<$ty>()?);
                                continue;
                            }
                        };
                    }
                    put!("schema", schema, String);
                    put!("run_id", run_id, u64);
                    put!("lane_id", lane_id, u64);
                    put!("day_ordinal", day_ordinal, u64);
                    put!("day_interval_id", day_interval_id, u64);
                    put!("utc_date", utc_date, String);
                    put!("sink_filename", sink_filename, String);
                    put!("sink_sha256", sink_sha256, String);
                    put!("supplied_json_sha256", supplied_json_sha256, String);
                    put!("runfile_sha256", runfile_sha256, String);
                    put!("supplied_pointer", supplied_pointer, String);
                    return Err(de::Error::unknown_field(&key, FIELDS));
                }
                macro_rules! required {
                    ($slot:ident, $name:literal) => {
                        $slot.ok_or_else(|| de::Error::missing_field($name))?
                    };
                }
                Ok(ParsedManifest {
                    schema: required!(schema, "schema"),
                    run_id: required!(run_id, "run_id"),
                    lane_id: required!(lane_id, "lane_id"),
                    day_ordinal: required!(day_ordinal, "day_ordinal"),
                    day_interval_id: required!(day_interval_id, "day_interval_id"),
                    utc_date: required!(utc_date, "utc_date"),
                    sink_filename: required!(sink_filename, "sink_filename"),
                    sink_sha256: required!(sink_sha256, "sink_sha256"),
                    supplied_json_sha256: required!(supplied_json_sha256, "supplied_json_sha256"),
                    runfile_sha256: required!(runfile_sha256, "runfile_sha256"),
                    supplied_pointer: required!(supplied_pointer, "supplied_pointer"),
                })
            }
        }
        const FIELDS: &[&str] = &[
            "schema",
            "run_id",
            "lane_id",
            "day_ordinal",
            "day_interval_id",
            "utc_date",
            "sink_filename",
            "sink_sha256",
            "supplied_json_sha256",
            "runfile_sha256",
            "supplied_pointer",
        ];
        deserializer.deserialize_map(ManifestVisitor)
    }
}

/// Publishes one result then its manifest commit marker, or validates an exact retry.
pub(crate) fn publish_native_day(
    request: &NativeDayPublication<'_>,
) -> Result<(), NativeDayPublicationError> {
    validate_request(request)?;
    #[cfg(not(unix))]
    {
        let _ = request;
        return Err(NativeDayPublicationError::UnsupportedPlatform);
    }
    #[cfg(unix)]
    publish_native_day_unix(request, false)
}

/// Completes the sole authenticated orphan-result recovery transition. Callers
/// must have already authenticated restart custody before reaching this entry.
pub(crate) fn recover_authenticated_native_day(
    request: &NativeDayPublication<'_>,
) -> Result<(), NativeDayPublicationError> {
    validate_request(request)?;
    #[cfg(not(unix))]
    {
        let _ = request;
        return Err(NativeDayPublicationError::UnsupportedPlatform);
    }
    #[cfg(unix)]
    publish_native_day_unix(request, true)
}

#[cfg(unix)]
fn publish_native_day_unix(
    request: &NativeDayPublication<'_>,
    allow_authenticated_orphan_recovery: bool,
) -> Result<(), NativeDayPublicationError> {
    let day_dir = request
        .native_daily
        .join(request.run_id.to_string())
        .join("lane-000");
    fs::create_dir_all(&day_dir).map_err(|source| io("create day directory", &day_dir, source))?;
    let stem = format!("day-{}", request.day_interval_id);
    let result = day_dir.join(format!("{stem}.json"));
    let manifest = day_dir.join(format!("{stem}.manifest.json"));
    match (path_state(&result)?, path_state(&manifest)?) {
        (PathState::Missing, PathState::Missing) => publish_new(request, &result, &manifest),
        (PathState::Regular, PathState::Regular) => validate_retry(request, &result, &manifest),
        // A process can die after the create-only sink link and before the
        // manifest link. Recover only the exact authenticated candidate; a
        // foreign or changed sink remains fail-closed.
        (PathState::Regular, PathState::Missing) if allow_authenticated_orphan_recovery => {
            recover_result_manifest(request, &result, &manifest)
        }
        (PathState::Regular, PathState::Missing) | (PathState::Missing, _) => Err(
            NativeDayPublicationError::Existing("orphaned result/manifest pair"),
        ),
        _ => Err(NativeDayPublicationError::Existing(
            "nonregular result/manifest target",
        )),
    }
}

#[cfg(unix)]
fn recover_result_manifest(
    request: &NativeDayPublication<'_>,
    result: &Path,
    manifest: &Path,
) -> Result<(), NativeDayPublicationError> {
    if read_regular(result)? != request.sink_bytes {
        return Err(NativeDayPublicationError::Conflict(
            "result bytes differ from candidate",
        ));
    }
    let bytes = manifest_bytes(request)?;
    let staged = stage_bytes(manifest, &bytes, request.day_ordinal)?;
    let outcome = create_link(&staged.path, manifest);
    let cleanup = remove_owned_file(&staged);
    cleanup?;
    match outcome {
        Ok(()) => validate_retry(request, result, manifest),
        Err(error) => Err(error),
    }
}

#[cfg(unix)]
fn publish_new(
    request: &NativeDayPublication<'_>,
    result: &Path,
    manifest: &Path,
) -> Result<(), NativeDayPublicationError> {
    let manifest_bytes = manifest_bytes(request)?;
    let staged_result = stage_bytes(result, request.sink_bytes, request.day_ordinal)?;
    let staged_manifest = match stage_bytes(manifest, &manifest_bytes, request.day_ordinal) {
        Ok(path) => path,
        Err(error) => {
            return combine_cleanup(error, remove_owned_file(&staged_result));
        }
    };
    let mut made_result = false;
    let mut made_manifest = false;
    let outcome = (|| {
        #[cfg(test)]
        if test_day_publication_failure(request.day_ordinal, DayPublicationFault::ResultLink) {
            return Err(NativeDayPublicationError::Conflict(
                "injected result link failure",
            ));
        }
        create_link(&staged_result.path, result)?;
        made_result = true;
        #[cfg(test)]
        if test_manifest_publication_failure()
            || test_day_publication_failure(request.day_ordinal, DayPublicationFault::ManifestLink)
        {
            return Err(NativeDayPublicationError::Conflict(
                "injected manifest publication failure",
            ));
        }
        create_link(&staged_manifest.path, manifest)?;
        made_manifest = true;
        validate_retry(request, result, manifest)
    })();
    #[cfg(test)]
    if outcome.is_err() {
        test_replace_result_before_cleanup(result);
    }
    let mut cleanup_error = None;
    if outcome.is_err() {
        if made_manifest {
            record_cleanup_error(
                &mut cleanup_error,
                remove_link_if_same_file(manifest, &staged_manifest),
            );
        }
        if made_result {
            record_cleanup_error(
                &mut cleanup_error,
                remove_link_if_same_file(result, &staged_result),
            );
        }
    }
    record_cleanup_error(&mut cleanup_error, remove_owned_file(&staged_result));
    record_cleanup_error(&mut cleanup_error, remove_owned_file(&staged_manifest));
    match outcome {
        Ok(()) => cleanup_error.map_or(Ok(()), Err),
        Err(primary) => combine_cleanup(primary, cleanup_error.map_or(Ok(()), Err)),
    }
}

fn validate_retry(
    request: &NativeDayPublication<'_>,
    result: &Path,
    manifest: &Path,
) -> Result<(), NativeDayPublicationError> {
    let result_bytes = read_regular(result)?;
    if result_bytes != request.sink_bytes {
        return Err(NativeDayPublicationError::Conflict(
            "result bytes differ from candidate",
        ));
    }
    let manifest_bytes = read_regular(manifest)?;
    let parsed: ParsedManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|_| NativeDayPublicationError::Manifest("JSON grammar"))?;
    let expected_filename = result
        .file_name()
        .and_then(|x| x.to_str())
        .ok_or(NativeDayPublicationError::Manifest("sink_filename"))?;
    if parsed.schema != SCHEMA
        || parsed.run_id != request.run_id
        || parsed.lane_id != 0
        || parsed.day_ordinal != request.day_ordinal
        || parsed.day_interval_id != request.day_interval_id
        || parsed.utc_date != request.utc_date
        || parsed.sink_filename != expected_filename
        || parsed.sink_sha256 != sha256_hex(&result_bytes)
        || parsed.supplied_json_sha256 != request.supplied_json_sha256
        || parsed.runfile_sha256 != request.runfile_sha256
        || parsed.supplied_pointer != request.supplied_pointer
    {
        return Err(NativeDayPublicationError::Conflict(
            "manifest identity or digest differs",
        ));
    }
    if !is_digest(&parsed.sink_sha256)
        || !is_digest(&parsed.supplied_json_sha256)
        || !is_digest(&parsed.runfile_sha256)
    {
        return Err(NativeDayPublicationError::Manifest("digest grammar"));
    }
    Ok(())
}

fn v5_object<'a>(
    value: &'a serde_json::Value,
    fields: &[&str],
) -> Result<&'a serde_json::Map<String, serde_json::Value>, NativeDayPublicationError> {
    let object = value
        .as_object()
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V5 nested grammar",
        ))?;
    if object.len() != fields.len() || fields.iter().any(|field| !object.contains_key(*field)) {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V5 nested grammar",
        ));
    }
    Ok(object)
}

fn v5_number(value: &serde_json::Value, nonnegative: bool, fraction: bool) -> bool {
    value.as_f64().is_some_and(|number| {
        number.is_finite() && (!nonnegative || number >= 0.0) && (!fraction || number <= 1.0)
    })
}

fn v5_numbers(
    object: &serde_json::Map<String, serde_json::Value>,
    fields: &[&str],
    nonnegative: bool,
) -> bool {
    fields.iter().all(|field| {
        object
            .get(*field)
            .is_some_and(|value| v5_number(value, nonnegative, false))
    })
}

fn validate_v5_bio(value: &serde_json::Value) -> Result<(), NativeDayPublicationError> {
    let bio = v5_object(
        value,
        &[
            "sumgdd",
            "live_biomass_kg_m2",
            "interception_live_biomass_kg_m2",
            "canopy_height_m",
            "canopy_cover_fraction",
            "leaf_area_index",
            "root_mass_kg_m2",
            "root_depth_m",
            "harvest_index",
        ],
    )?;
    if !v5_number(&bio["sumgdd"], false, false)
        || !v5_numbers(
            bio,
            &[
                "live_biomass_kg_m2",
                "interception_live_biomass_kg_m2",
                "canopy_height_m",
                "leaf_area_index",
                "root_mass_kg_m2",
                "root_depth_m",
            ],
            true,
        )
        || !v5_number(&bio["canopy_cover_fraction"], true, true)
        || !v5_number(&bio["harvest_index"], true, true)
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V5 biology domain",
        ));
    }
    Ok(())
}

#[allow(clippy::too_many_lines)] // Closed V5 nested grammar matrix.
fn validate_v5_nested(
    vegetation: &serde_json::Map<String, serde_json::Value>,
    material: &serde_json::Map<String, serde_json::Value>,
    before: Option<&serde_json::Value>,
    after: Option<&serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    const PARAMETERS: &[&str] = &[
        "litter_depth_m",
        "litter_dry_density_kg_m3",
        "litter_specific_heat_j_kg_k",
        "soil_b",
        "soil_depth_m",
        "soil_dry_k_w_m_k",
        "soil_porosity",
        "soil_solid_heat_capacity_j_m3_k",
        "soil_solid_k_w_m_k",
        "soil_suction_m",
    ];
    for parameter in [before, after] {
        let values = v5_object(
            parameter.ok_or(NativeDayPublicationError::InvalidRequest(
                "sink V5 parameters",
            ))?,
            PARAMETERS,
        )?;
        let scalars = [
            "litter_depth_m",
            "litter_dry_density_kg_m3",
            "litter_specific_heat_j_kg_k",
        ];
        let layer_count = values["soil_depth_m"].as_array().map(Vec::len);
        if !v5_numbers(values, &scalars, true)
            || values["litter_depth_m"]
                .as_f64()
                .is_none_or(|value| value <= 0.0)
            || values["litter_dry_density_kg_m3"]
                .as_f64()
                .is_none_or(|value| value <= 0.0)
            || values["litter_specific_heat_j_kg_k"]
                .as_f64()
                .is_none_or(|value| value <= 0.0)
            || layer_count.is_none_or(|count| count == 0)
            || PARAMETERS[3..].iter().any(|field| {
                values[*field].as_array().is_none_or(|items| {
                    Some(items.len()) != layer_count
                        || items
                            .iter()
                            .any(|item| !v5_number(item, true, *field == "soil_porosity"))
                })
            })
            || values["soil_depth_m"].as_array().is_some_and(|items| {
                items
                    .iter()
                    .any(|item| item.as_f64().is_none_or(|value| value <= 0.0))
            })
        {
            return Err(NativeDayPublicationError::InvalidRequest(
                "sink V5 parameters",
            ));
        }
    }
    for key in ["prior", "post"] {
        validate_v5_bio(&vegetation[key])?;
    }
    let weather = v5_object(
        &vegetation["weather"],
        &[
            "temperature_max_c",
            "temperature_min_c",
            "radiation_mj_m2",
            "monthly_temperature_max_c",
            "monthly_temperature_min_c",
        ],
    )?;
    if !v5_number(&weather["temperature_max_c"], false, false)
        || !v5_number(&weather["temperature_min_c"], false, false)
        || !v5_number(&weather["radiation_mj_m2"], true, false)
        || ["monthly_temperature_max_c", "monthly_temperature_min_c"]
            .iter()
            .any(|key| {
                weather[*key].as_array().is_none_or(|values| {
                    values.len() != 12 || values.iter().any(|value| !v5_number(value, false, false))
                })
            })
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V5 growth weather",
        ));
    }
    let initial = v5_object(
        &vegetation["initial_source"],
        &[
            "mode",
            "binding",
            "date",
            "management_sha256",
            "management_ofe_index",
            "management_crop_name",
            "state",
            "water_stress",
        ],
    )?;
    if initial["mode"].as_str() != Some("MODELED_COLD_START")
        || initial["management_ofe_index"].as_u64() != Some(1)
        || !is_digest(initial["management_sha256"].as_str().unwrap_or_default())
        || !v5_number(&initial["water_stress"], true, true)
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V5 initial biology",
        ));
    }
    validate_v5_bio(&initial["state"])?;
    validate_v5_pmet(&vegetation["pmet"])?;
    validate_v5_uptake(&vegetation["uptake"])?;
    validate_v5_material(material)
}

fn validate_v5_pmet(value: &serde_json::Value) -> Result<(), NativeDayPublicationError> {
    let pmet = v5_object(
        value,
        &[
            "source",
            "line_index",
            "source_kcb",
            "source_rawp",
            "source_label",
            "radiation_ly",
            "radpot_ly",
            "pressure_kpa",
            "vapor_pressure_kpa",
            "relative_humidity_pct",
            "reference_wind_m_s",
            "eto_mm_day",
            "kcb_adjusted",
            "potential_demand_m",
            "actual_transpiration_m",
            "management_pltol",
            "witness_id",
        ],
    )?;
    if pmet["line_index"].as_u64().is_none()
        || !v5_numbers(
            pmet,
            &[
                "source_kcb",
                "radiation_ly",
                "radpot_ly",
                "pressure_kpa",
                "vapor_pressure_kpa",
                "reference_wind_m_s",
                "eto_mm_day",
                "kcb_adjusted",
                "potential_demand_m",
                "actual_transpiration_m",
            ],
            true,
        )
        || !v5_number(&pmet["source_rawp"], true, true)
        || !v5_number(&pmet["relative_humidity_pct"], false, false)
        || !v5_number(&pmet["management_pltol"], false, false)
        || pmet["actual_transpiration_m"].as_f64() > pmet["potential_demand_m"].as_f64()
    {
        return Err(NativeDayPublicationError::InvalidRequest("sink V5 pmet"));
    }
    let source = v5_object(
        &pmet["source"],
        &[
            "sidecar_sha256",
            "sidecar_utf8",
            "management_crop_name",
            "sidecar_crop_key",
            "latitude_degrees",
            "elevation_m",
            "dew_point_c",
            "wind10m_m_s",
            "provenance",
        ],
    )?;
    if !is_digest(source["sidecar_sha256"].as_str().unwrap_or_default())
        || !v5_numbers(
            source,
            &[
                "latitude_degrees",
                "elevation_m",
                "dew_point_c",
                "wind10m_m_s",
            ],
            false,
        )
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V5 pmet source",
        ));
    }
    let provenance = v5_object(
        &source["provenance"],
        &["producer_id", "source_uri", "method", "assumptions"],
    )?;
    if ["producer_id", "source_uri", "method"]
        .iter()
        .any(|key| provenance[*key].as_str().is_none_or(str::is_empty))
        || provenance["assumptions"].as_array().is_none()
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V5 pmet source",
        ));
    }
    Ok(())
}

fn validate_v5_uptake(value: &serde_json::Value) -> Result<(), NativeDayPublicationError> {
    let uptake = value
        .as_array()
        .ok_or(NativeDayPublicationError::InvalidRequest("sink V5 uptake"))?;
    for (index, layer) in uptake.iter().enumerate() {
        let layer = v5_object(
            layer,
            &[
                "layer_index",
                "root_overlap_m",
                "pre_liquid_kg_m2",
                "pre_ice_kg_m2",
                "residual_water_m",
                "field_capacity_m",
                "upper_limit_m",
                "potential_uptake_m",
                "actual_uptake_m",
                "plant_enthalpy_j_m2",
                "donor_id",
                "receiver_id",
            ],
        )?;
        if layer["layer_index"].as_u64() != u64::try_from(index).ok()
            || !v5_numbers(
                layer,
                &[
                    "root_overlap_m",
                    "pre_liquid_kg_m2",
                    "pre_ice_kg_m2",
                    "residual_water_m",
                    "field_capacity_m",
                    "upper_limit_m",
                    "potential_uptake_m",
                    "actual_uptake_m",
                ],
                true,
            )
            || !v5_number(&layer["plant_enthalpy_j_m2"], false, false)
            || layer["actual_uptake_m"].as_f64() > layer["potential_uptake_m"].as_f64()
            || layer["donor_id"].as_str().is_none_or(str::is_empty)
            || layer["receiver_id"].as_str().is_none_or(str::is_empty)
        {
            return Err(NativeDayPublicationError::InvalidRequest("sink V5 uptake"));
        }
    }
    Ok(())
}

#[allow(clippy::too_many_lines)] // Closed material-history grammar matrix.
fn validate_v5_material(
    material: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    const POOLS: [&str; 5] = ["standing", "rill", "ridge", "buried", "root"];

    let genesis = v5_object(
        &material["genesis"],
        &[
            "management_sha256",
            "management_ofe_index",
            "initial_source_index",
            "source_residue_index",
            "imodel",
            "rtyp",
            "raw_rspace_m",
            "raw_width_m",
            "raw_ridge_cover",
            "raw_rill_cover",
            "cover_coefficient",
            "oratea_per_day",
            "orater_per_day",
            "fact",
            "raw_dead_root_kg_m2",
            "raw_buried_kg_m2",
            "rspace_m",
            "width_m",
            "ridge_cover",
            "rill_cover",
            "interrill_weight",
            "dry_density_kg_m3",
            "initial_pools",
        ],
    )?;
    if genesis["management_ofe_index"].as_u64() != Some(1)
        || genesis["imodel"].as_u64() != Some(1)
        || !matches!(genesis["rtyp"].as_u64(), Some(1 | 2))
        || !is_digest(genesis["management_sha256"].as_str().unwrap_or_default())
        || genesis["initial_pools"]
            .as_array()
            .is_none_or(|pools| pools.len() != 5)
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V5 material genesis",
        ));
    }
    let days = material["days"]
        .as_array()
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V5 material history",
        ))?;
    for day in days {
        let day = v5_object(
            day,
            &[
                "identity",
                "math_implementation_id",
                "tave_c",
                "precipitation_m",
                "temperature_factor",
                "standing_water_factor",
                "wcf_cells",
                "wcf_support_m",
                "flat_water_factor",
                "operations",
                "before",
                "after",
                "pre_native",
                "post_native",
                "donor_temperature_k",
                "reference_temperature_k",
                "flat_receiver",
                "buried_receiver",
                "root_receiver",
                "mass_residual_kg_m2",
                "energy_residual_j_m2",
            ],
        )?;
        let operations =
            day["operations"]
                .as_array()
                .ok_or(NativeDayPublicationError::InvalidRequest(
                    "sink V5 material operations",
                ))?;
        if operations.len() != POOLS.len()
            || operations.iter().zip(POOLS).any(|(operation, pool)| {
                operation.get("pool").and_then(serde_json::Value::as_str) != Some(pool)
                    || (pool != "standing"
                        && operation.get("fact").and_then(serde_json::Value::as_f64) != Some(1.0))
            })
        {
            return Err(NativeDayPublicationError::InvalidRequest(
                "sink V5 material operations",
            ));
        }
        let flat = v5_object(
            &day["flat_receiver"],
            &[
                "kind",
                "receiver_id",
                "source_pool_ids",
                "date",
                "area_id",
                "support_id",
                "mass_kg_m2",
                "enthalpy_j_m2",
                "consumed",
            ],
        )?;
        if flat["kind"].as_str() != Some("flat_mass_and_sensible_heat")
            || flat["source_pool_ids"] != serde_json::json!(["rill", "ridge"])
            || flat["consumed"].as_bool() != Some(true)
        {
            return Err(NativeDayPublicationError::InvalidRequest(
                "sink V5 material receiver",
            ));
        }
        // This is a public, source-independent reconstruction of the dry
        // geometry primitive.  A checkpoint's private material pool may
        // provide an additional comparison, but a daily public record must
        // not admit a coherent rehash that changes its dry mass while leaving
        // the retained capacity witness unchanged.
        for geometry in [&day["before"], &day["after"]] {
            let geometry = v5_object(
                geometry,
                &[
                    "physical_flat_mass_kg_m2",
                    "depth_m",
                    "dry_mass_kg_m2",
                    "dry_capacity_j_m2_k",
                    "density_kg_m3",
                    "specific_heat_j_kg_k",
                    "projection_residual_kg_m2",
                ],
            )?;
            let dry_mass = geometry["dry_mass_kg_m2"]
                .as_f64()
                .filter(|value| value.is_finite() && *value >= 0.0)
                .ok_or(NativeDayPublicationError::InvalidRequest(
                    "sink V5 material geometry",
                ))?;
            let capacity = geometry["dry_capacity_j_m2_k"]
                .as_f64()
                .filter(|value| value.is_finite() && *value >= 0.0)
                .ok_or(NativeDayPublicationError::InvalidRequest(
                    "sink V5 material geometry",
                ))?;
            let specific_heat = geometry["specific_heat_j_kg_k"]
                .as_f64()
                .filter(|value| value.is_finite() && *value > 0.0)
                .ok_or(NativeDayPublicationError::InvalidRequest(
                    "sink V5 material geometry",
                ))?;
            if capacity.to_bits() != (dry_mass * specific_heat).to_bits() {
                return Err(NativeDayPublicationError::InvalidRequest(
                    "sink V5 material geometry",
                ));
            }
        }
    }
    Ok(())
}

fn manifest_bytes(
    request: &NativeDayPublication<'_>,
) -> Result<Vec<u8>, NativeDayPublicationError> {
    let value = DayManifest {
        schema: SCHEMA,
        run_id: request.run_id,
        lane_id: 0,
        day_ordinal: request.day_ordinal,
        day_interval_id: request.day_interval_id,
        utc_date: request.utc_date,
        sink_filename: format!("day-{}.json", request.day_interval_id),
        sink_sha256: sha256_hex(request.sink_bytes),
        supplied_json_sha256: request.supplied_json_sha256,
        runfile_sha256: request.runfile_sha256,
        supplied_pointer: request.supplied_pointer,
    };
    serde_json::to_vec(&value).map_err(|_| NativeDayPublicationError::Manifest("serialize"))
}

/// Deterministic bytes for checkpoint custody before either day object is
/// visible. Publication reuses this same canonical manifest representation.
pub(crate) fn preview_native_day_manifest(
    request: &NativeDayPublication<'_>,
) -> Result<Vec<u8>, NativeDayPublicationError> {
    validate_request(request)?;
    manifest_bytes(request)
}

fn validate_request(request: &NativeDayPublication<'_>) -> Result<(), NativeDayPublicationError> {
    validate_sink_header(request)?;
    if !is_digest(request.supplied_json_sha256) {
        return Err(NativeDayPublicationError::InvalidRequest(
            "supplied_json_sha256",
        ));
    }
    if !is_digest(request.runfile_sha256) {
        return Err(NativeDayPublicationError::InvalidRequest("runfile_sha256"));
    }
    if !valid_date(request.utc_date) {
        return Err(NativeDayPublicationError::InvalidRequest("utc_date"));
    }
    if request.day_ordinal.checked_add(1) != Some(request.day_interval_id) {
        return Err(NativeDayPublicationError::InvalidRequest("day_interval_id"));
    }
    Ok(())
}
#[allow(
    clippy::items_after_statements,
    reason = "V2 key-order constants are intentionally local to the version-gated grammar branch."
)]
#[allow(clippy::too_many_lines)] // Header identity and version-gated field custody remain one fail-closed grammar transaction.
fn validate_sink_header(
    request: &NativeDayPublication<'_>,
) -> Result<(), NativeDayPublicationError> {
    let checked = duplicate_free_json(request.sink_bytes)
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink JSON grammar"))?;
    if checked.get("schema").and_then(serde_json::Value::as_str)
        == Some("openwepp.native-daily-sink")
        && checked.get("version").and_then(serde_json::Value::as_u64) == Some(5)
    {
        return validate_v5_vegetated_sink(&checked, request);
    }
    if checked.get("schema").and_then(serde_json::Value::as_str)
        == Some("openwepp.native-daily-sink")
        && checked.get("version").and_then(serde_json::Value::as_u64) == Some(6)
    {
        return validate_v6_vegetated_sink(&checked, request);
    }
    let sink: SinkHeader = serde_json::from_value(checked.clone())
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink JSON grammar"))?;
    if sink.schema != "openwepp.native-daily-sink"
        || !matches!(sink.version, 1..=4 | 7)
        || (sink.version == 1 && sink.has_cold_snow)
        || (sink.version == 2 && !sink.has_cold_snow)
        || (sink.version == 3 && (!sink.has_cold_snow || !sink.has_phase_continuation))
        || (sink.version == 4 && (!sink.has_cold_snow || !sink.has_common_node_continuation))
        || (sink.version == 7 && (!sink.has_cold_snow || !sink.has_litter_phase_continuation))
        || (matches!(sink.version, 1..=2) && sink.has_phase_continuation)
        || (!matches!(sink.version, 4 | 7) && sink.has_common_node_continuation)
        || (sink.version != 7 && sink.has_litter_phase_continuation)
        || sink.run_id != request.run_id
        || sink.lane_id != 0
        || sink.day_ordinal != request.day_ordinal
        || sink.day_interval_id != request.day_interval_id
        || sink.utc_date != request.utc_date
    {
        return Err(NativeDayPublicationError::InvalidRequest("sink identity"));
    }
    if matches!(sink.version, 2..=4 | 7) {
        let value = checked.clone();
        let top = value
            .as_object()
            .ok_or(NativeDayPublicationError::InvalidRequest(
                "sink JSON grammar",
            ))?;
        const V2_TOP: &[&str] = &[
            "schema",
            "version",
            "sink_id",
            "binding",
            "identity",
            "requests",
            "rain_receipts",
            "initial_state",
            "final_state",
            "authoritative",
            "diagnostics",
            "residuals",
            "plant_free",
            "cold_snow",
            "phase_continuation",
            "common_node_continuation",
        ];
        const V2_LEN: usize = 14;
        const V4_TOP: &[&str] = &[
            "schema",
            "version",
            "sink_id",
            "binding",
            "identity",
            "requests",
            "rain_receipts",
            "initial_state",
            "final_state",
            "authoritative",
            "diagnostics",
            "residuals",
            "plant_free",
            "cold_snow",
            "common_node_continuation",
            "energy_accounting",
        ];
        const V7_TOP: &[&str] = &[
            "schema",
            "version",
            "sink_id",
            "binding",
            "identity",
            "requests",
            "rain_receipts",
            "initial_state",
            "final_state",
            "authoritative",
            "diagnostics",
            "residuals",
            "plant_free",
            "cold_snow",
            "common_node_continuation",
            "energy_accounting",
            "litter_phase_continuation",
        ];
        let expected = match sink.version {
            2 => &V2_TOP[..V2_LEN],
            3 => &V2_TOP[..15],
            4 => V4_TOP,
            7 => V7_TOP,
            _ => unreachable!(),
        };
        if top.len() != expected.len() || expected.iter().any(|key| !top.contains_key(*key)) {
            return Err(NativeDayPublicationError::InvalidRequest(
                "sink JSON grammar",
            ));
        }
        let cold = top
            .get("cold_snow")
            .and_then(serde_json::Value::as_object)
            .ok_or(NativeDayPublicationError::InvalidRequest(
                "sink JSON grammar",
            ))?;
        const V2_COLD: &[&str] = &[
            "control",
            "raw_basis_sha256",
            "initial_snow",
            "final_snow",
            "initial_cover",
            "final_cover",
            "clocks",
            "snow_residuals",
            "combined_residuals",
        ];
        if cold.len() != V2_COLD.len() || V2_COLD.iter().any(|key| !cold.contains_key(*key)) {
            return Err(NativeDayPublicationError::InvalidRequest(
                "sink JSON grammar",
            ));
        }
    }
    if sink.version == 2 {
        validate_v2_cold_body(&checked)?;
    }
    if sink.version == 3 {
        validate_v3_phase_body(&checked)?;
        validate_v3_wire_bindings(&checked)?;
    }
    if sink.version == 4 {
        validate_v4_common_node_body(
            &checked,
            request
                .v4_parameters
                .ok_or(NativeDayPublicationError::InvalidRequest(
                    "sink V4 admitted parameters",
                ))?,
        )?;
    }
    if sink.version == 7 {
        validate_v7_litter_phase_body(
            &checked,
            request
                .v4_parameters
                .ok_or(NativeDayPublicationError::InvalidRequest(
                    "sink V7 admitted parameters",
                ))?,
        )?;
    }
    if matches!(sink.version, 2..=4 | 7) {
        validate_v2_fresh_source_bindings(&checked, request)?;
    }
    Ok(())
}

/// Bind every V2/V3/V4 public daily record to the fresh V2 projection before
/// it can participate in ordinary final-only recovery.  The structural V2--V4
/// readers above prove that a candidate is internally coherent; this route
/// additionally proves its envelope, plant-free declaration, 48 cold clocks,
/// original endpoint receipts, and radiation geometry belong to this input.
fn validate_v2_fresh_source_bindings(
    value: &serde_json::Value,
    request: &NativeDayPublication<'_>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V2 fresh source");
    let source = request.v2_source.ok_or_else(bad)?;
    let index = usize::try_from(request.day_ordinal).map_err(|_| bad())?;
    let day = source.common.days.get(index).ok_or_else(bad)?;
    let envelope = super::supplied_native::day_envelope(source.common, index).map_err(|_| bad())?;
    let plant =
        super::supplied_native::qualified_plant_free(&day.plant_free_day).map_err(|_| bad())?;
    let expected_envelope = serde_json::to_value((
        &envelope.binding,
        &envelope.identity,
        envelope.requests(),
        envelope.rain_receipts(),
    ))
    .map_err(|_| bad())?;
    let actual_envelope = serde_json::to_value((
        value.get("binding").ok_or_else(bad)?,
        value.get("identity").ok_or_else(bad)?,
        value.get("requests").ok_or_else(bad)?,
        value.get("rain_receipts").ok_or_else(bad)?,
    ))
    .map_err(|_| bad())?;
    if !v5_json_bits_eq(Some(&expected_envelope), Some(&actual_envelope))
        || !v5_json_bits_eq(
            Some(&serde_json::to_value(plant.declaration()).map_err(|_| bad())?),
            value.get("plant_free"),
        )
    {
        return Err(bad());
    }
    validate_v2_fresh_cold_records(value, request, source)?;
    Ok(())
}

fn validate_v2_fresh_cold_records(
    value: &serde_json::Value,
    request: &NativeDayPublication<'_>,
    source: NativeDayV2Source<'_>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V2 fresh source");
    let index = usize::try_from(request.day_ordinal).map_err(|_| bad())?;
    let day = source.common.days.get(index).ok_or_else(bad)?;
    let envelope = super::supplied_native::day_envelope(source.common, index).map_err(|_| bad())?;
    let cold = source.cold_day.publication_custody();
    let records = validate_v2_fresh_cold_header(value, request, cold)?;
    validate_v2_fresh_initial_seed(value, request, source)?;
    for (index, record) in records.iter().enumerate() {
        validate_v2_fresh_source_clock(
            record,
            index,
            request,
            source,
            &day.requests[index / 2].forcing,
            &envelope,
            cold,
        )?;
    }
    if matches!(
        value.get("version").and_then(serde_json::Value::as_u64),
        Some(4 | 7)
    ) {
        validate_v4_source_clock_joins(value, source)?;
    }
    Ok(())
}

fn validate_v2_fresh_cold_header<'a>(
    value: &'a serde_json::Value,
    request: &NativeDayPublication<'_>,
    cold: &openwepp_hillslope_orchestrator::DirectGenericColdPublicationCustody,
) -> Result<&'a [serde_json::Value], NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V2 fresh source");
    if cold.run_id != request.run_id
        || cold.day_ordinal != request.day_ordinal
        || cold.utc_date != request.utc_date
        || value
            .get("cold_snow")
            .and_then(|cold_snow| cold_snow.get("control"))
            .and_then(serde_json::Value::as_str)
            != Some("ASSUMED_FOR_EXECUTION")
        || value
            .get("cold_snow")
            .and_then(|cold_snow| cold_snow.get("raw_basis_sha256"))
            .and_then(serde_json::Value::as_str)
            != Some(cold.raw_basis_sha256.as_str())
    {
        return Err(bad());
    }
    let records = value
        .get("cold_snow")
        .and_then(|cold_snow| cold_snow.get("clocks"))
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if records.len() != 48 || cold.utc_hours.len() != 48 || cold.endpoint_receipts_json.len() != 48
    {
        return Err(bad());
    }
    Ok(records)
}

#[allow(clippy::too_many_lines)] // Source identities, endpoint operands and radiation form one clock admission boundary.
fn validate_v2_fresh_source_clock(
    record: &serde_json::Value,
    index: usize,
    request: &NativeDayPublication<'_>,
    source: NativeDayV2Source<'_>,
    forcing: &crate::hillslope::supplied_native::Forcing,
    envelope: &openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeDayEnvelope,
    cold: &openwepp_hillslope_orchestrator::DirectGenericColdPublicationCustody,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V2 fresh source");
    let clock = v2_public_cold_clock(record);
    let source_clock = source.cold_source.clocks.get(index).ok_or_else(bad)?;
    let identity = clock
        .get("identity")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let index_u64 = u64::try_from(index).map_err(|_| bad())?;
    let ordinal = request
        .day_ordinal
        .checked_mul(48)
        .and_then(|base| base.checked_add(index_u64))
        .ok_or_else(bad)?;
    let start = envelope
        .identity
        .start_epoch_s
        .checked_add(index_u64.checked_mul(1800).ok_or_else(bad)?)
        .ok_or_else(bad)?;
    if identity.get("tile").and_then(serde_json::Value::as_u64) != Some(0)
        || identity.get("provider").and_then(serde_json::Value::as_u64) != Some(0)
        || identity.get("ordinal").and_then(serde_json::Value::as_u64) != Some(ordinal)
        || identity
            .get("exact_start_seconds")
            .and_then(serde_json::Value::as_u64)
            != Some(start)
        || identity
            .get("exact_end_seconds")
            .and_then(serde_json::Value::as_u64)
            != start.checked_add(1800)
        || clock
            .get("request_interval_id")
            .and_then(serde_json::Value::as_u64)
            != envelope
                .requests()
                .get(index / 2)
                .map(|item| item.interval_id)
        || clock
            .get("thermal_interval_id")
            .and_then(serde_json::Value::as_u64)
            != Some(source_clock.thermal_interval_id)
        || clock
            .get("cover_proposal_id")
            .and_then(serde_json::Value::as_u64)
            != Some(source_clock.cover_proposal_id)
    {
        return Err(bad());
    }
    let expected_endpoint = cold.endpoint_receipts_json[index]
        .as_ref()
        .map(|raw| serde_json::from_str::<serde_json::Value>(raw).map_err(|_| bad()))
        .transpose()?
        .unwrap_or(serde_json::Value::Null);
    if !v5_json_bits_eq(clock.get("endpoint_receipt"), Some(&expected_endpoint)) {
        return Err(bad());
    }
    if record.get("kind").and_then(serde_json::Value::as_str) == Some("litter_phase_v7")
        && expected_endpoint
            .get("mass_kg_m2")
            .and_then(serde_json::Value::as_f64)
            .is_some_and(|mass| mass.is_finite() && mass > 0.)
    {
        let number = |value: &serde_json::Value, key: &str| {
            value
                .get(key)
                .and_then(serde_json::Value::as_f64)
                .filter(|number| number.is_finite())
                .ok_or_else(bad)
        };
        let fraction = clock
            .get("pre_cover")
            .and_then(|cover| cover.get("fraction"))
            .and_then(serde_json::Value::as_f64)
            .filter(|fraction| fraction.is_finite() && *fraction > 0.)
            .ok_or_else(bad)?;
        let survivor = clock
            .pointer("/phase_history/whole/end_state/snow")
            .ok_or_else(bad)?;
        let post = clock.get("post_snow").ok_or_else(bad)?;
        openwepp_hillslope_orchestrator::validate_generic_endpoint_snapshot(
            number(survivor, "mass_kg_m2")?,
            number(survivor, "enthalpy_j_m2")?,
            number(survivor, "age_days")?,
            number(&expected_endpoint, "mass_kg_m2")?,
            number(&expected_endpoint, "enthalpy_j_m2")?,
            fraction,
            number(post, "mass_kg_m2")?,
            number(post, "enthalpy_j_m2")?,
            number(post, "temperature_k")?,
            number(post, "thickness_m")?,
            number(post, "density_kg_m3")?,
            number(post, "age_days")?,
        )
        .map_err(|_| bad())?;
    }
    validate_v2_public_radiation(
        clock,
        cold,
        index,
        forcing,
        source_clock
            .start_epoch_s
            .checked_sub(
                u64::try_from(index % 2)
                    .map_err(|_| bad())?
                    .checked_mul(1800)
                    .ok_or_else(bad)?,
            )
            .ok_or_else(bad)?,
    )?;
    Ok(())
}

fn validate_v2_fresh_initial_seed(
    value: &serde_json::Value,
    request: &NativeDayPublication<'_>,
    source: NativeDayV2Source<'_>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V2 fresh source");
    if request.day_ordinal != 0 {
        return Ok(());
    }
    let initial = v2_source_state(source.initial_state, source.parameters)?;
    if !v5_json_bits_eq(value.get("initial_state"), Some(&initial)) {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V2 fresh initial state",
        ));
    }
    let first = source.cold_source.clocks.first().ok_or_else(bad)?;
    let initial_cover = serde_json::json!({
        "fraction":0.0,"history_kg_m2":0.0,"prior_drainage_kg_m2":0.0,
        "shape_exponent":8.0,"sigma_topo_m":25.0,
        "next_clock":{"tile":0,"provider":0,"ordinal":first.clock_ordinal,
            "exact_start_seconds":first.start_epoch_s,"exact_end_seconds":first.end_epoch_s}
    });
    let cold_snow = value.get("cold_snow").ok_or_else(bad)?;
    if !cold_snow
        .get("initial_snow")
        .is_some_and(serde_json::Value::is_null)
        || !v5_json_bits_eq(cold_snow.get("initial_cover"), Some(&initial_cover))
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V2 fresh cold seed",
        ));
    }
    Ok(())
}

/// Validate the complete V2 cold-clock public record before fresh-source
/// binding.  V2 has only ordinary cold clocks (unlike V3's phase extension),
/// but its ground, snow, cover, hourly and daily joins are the same closed
/// evidence and must not be inferred from the source envelope alone.
fn validate_v2_cold_body(value: &serde_json::Value) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V2 cold grammar");
    let cold = value
        .get("cold_snow")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let clocks = cold
        .get("clocks")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if clocks.len() != 48 {
        return Err(bad());
    }
    let mut previous_end = None;
    let mut previous_post_snow: Option<&serde_json::Value> = None;
    let mut previous_post_cover: Option<&serde_json::Value> = None;
    for (clock_index, clock) in clocks.iter().enumerate() {
        let body = clock.as_object().ok_or_else(bad)?;
        validate_v3_ordinary_cold_clock(
            value,
            body,
            clock_index,
            &mut previous_end,
            previous_post_snow,
            previous_post_cover,
        )
        .map_err(|_| bad())?;
        previous_post_snow = body.get("post_snow");
        previous_post_cover = body.get("post_cover");
    }
    validate_v2_cold_summaries(cold, clocks)?;
    validate_native_raw_ground_daily(value, clocks, RawGroundEnergyScope::Separate)
        .map_err(|_| bad())?;
    validate_v3_all_clock_snow_closure(value, clocks).map_err(|_| bad())?;
    Ok(())
}

fn validate_v2_cold_summaries(
    cold: &serde_json::Map<String, serde_json::Value>,
    clocks: &[serde_json::Value],
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V2 cold grammar");
    let first = clocks
        .first()
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let last = clocks
        .last()
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    for (summary, member) in [
        ("initial_snow", first.get("pre_snow")),
        ("final_snow", last.get("post_snow")),
        ("initial_cover", first.get("pre_cover")),
        ("final_cover", last.get("post_cover")),
    ] {
        if !v5_json_bits_eq(cold.get(summary), member) {
            return Err(bad());
        }
    }
    Ok(())
}

fn v2_source_state(
    state: &openwepp_hillslope_orchestrator::NativeGroundState,
    parameters: &openwepp_hillslope_orchestrator::NativeGroundParameters,
) -> Result<serde_json::Value, NativeDayPublicationError> {
    let phases =
        openwepp_hillslope_orchestrator::project_native_ground_soil_phases(state, parameters)
            .map_err(|_| {
                NativeDayPublicationError::InvalidRequest("sink V2 fresh initial state")
            })?;
    if phases.len() != state.soil.len() {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V2 fresh initial state",
        ));
    }
    let capacity = match state.litter.capacity_state {
        openwepp_hillslope_orchestrator::NativeGroundCapacityState::Free => "Free",
        openwepp_hillslope_orchestrator::NativeGroundCapacityState::CapacityActive => {
            "CapacityActive"
        }
    };
    Ok(serde_json::json!({"litter":{
        "total_water_kg_m2":state.litter.total_water.as_kg_m2(),"capacity_state":capacity,
        "liquid_kg_m2":state.litter.liquid.as_kg_m2(),"ice_kg_m2":state.litter.ice.as_kg_m2(),
        "enthalpy_j_m2":state.litter.enthalpy.as_j_m2(),"temperature_k":state.litter.temperature.as_kelvin()},
        "soil":state.soil.iter().zip(phases).map(|(soil, phase)| serde_json::json!({
            "total_water_kg_m2":soil.total_water.as_kg_m2(),"liquid_kg_m2":phase.liquid.as_kg_m2(),
            "ice_kg_m2":phase.ice.as_kg_m2(),"enthalpy_j_m2":soil.enthalpy.as_j_m2(),
            "temperature_k":soil.temperature.as_kelvin()})).collect::<Vec<_>>() }))
}

fn v2_public_cold_clock(record: &serde_json::Value) -> &serde_json::Value {
    for key in ["cold", "phase", "common_node", "litter_phase"] {
        if let Some(value) = record.get(key) {
            return value;
        }
    }
    record
}

/// Source-bind the V4 wrapper's clock joins.  Unlike the established V3
/// records, a common-node clock records its resolved left snow under `pre`
/// and its pre-endpoint common state under `post`; its right-endpoint store is
/// therefore projected from the fresh sealed ordinary source, not inferred
/// from an age or a reconstructed snow trajectory.
fn validate_v4_source_clock_joins(
    value: &serde_json::Value,
    source: NativeDayV2Source<'_>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V4 fresh source join");
    let cold = value
        .get("cold_snow")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let clocks = cold
        .get("clocks")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let mut previous_snow = None;
    let mut previous_cover = None;
    for (index, record) in clocks.iter().enumerate() {
        let body = v2_public_cold_clock(record);
        let is_common =
            record.get("kind").and_then(serde_json::Value::as_str) == Some("common_node_v4");
        let (pre_snow, pre_cover, post_snow, post_cover) = if is_common {
            let pre = body
                .get("pre")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            let pre_snow = pre.get("snow").cloned().ok_or_else(bad)?;
            let pre_cover = body.get("pre_cover").cloned().ok_or_else(bad)?;
            let fraction = pre_cover
                .get("fraction")
                .and_then(serde_json::Value::as_f64)
                .filter(|fraction| fraction.is_finite() && *fraction > 0.)
                .ok_or_else(bad)?;
            let expected = source
                .cold_day
                .project_endpoint_snow(index, fraction)
                .map_err(|_| bad())?;
            (
                pre_snow,
                pre_cover,
                openwepp_hillslope_output::native_daily_sink::project_native_daily_snow_state(
                    expected.as_ref(),
                ),
                body.get("post_cover").cloned().ok_or_else(bad)?,
            )
        } else {
            (
                body.get("pre_snow").cloned().ok_or_else(bad)?,
                body.get("pre_cover").cloned().ok_or_else(bad)?,
                body.get("post_snow").cloned().ok_or_else(bad)?,
                body.get("post_cover").cloned().ok_or_else(bad)?,
            )
        };
        if previous_snow
            .as_ref()
            .is_some_and(|prior| !v5_json_bits_eq(Some(prior), Some(&pre_snow)))
            || previous_cover
                .as_ref()
                .is_some_and(|prior| !v3_same_cover_material(prior, &pre_cover))
        {
            return Err(bad());
        }
        if index == 0
            && (!v5_json_bits_eq(cold.get("initial_snow"), Some(&pre_snow))
                || !v5_json_bits_eq(cold.get("initial_cover"), Some(&pre_cover)))
        {
            return Err(bad());
        }
        previous_snow = Some(post_snow);
        previous_cover = Some(post_cover);
    }
    if !v5_json_bits_eq(cold.get("final_snow"), previous_snow.as_ref())
        || previous_cover
            .as_ref()
            .is_none_or(|last| !v5_json_bits_eq(cold.get("final_cover"), Some(last)))
    {
        return Err(bad());
    }
    Ok(())
}

fn validate_v2_public_radiation(
    clock: &serde_json::Value,
    custody: &openwepp_hillslope_orchestrator::DirectGenericColdPublicationCustody,
    index: usize,
    forcing: &crate::hillslope::supplied_native::Forcing,
    hour_start_epoch_s: u64,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V2 fresh radiation");
    // The complete source forcing (including all four SW components and LW)
    // is already bit-bound through the fresh envelope above. A null radiation
    // projection is the canonical bare-arrival branch only; occupied snow
    // clocks retain radiation even when their geometry is dark.
    let Some(radiation) = clock
        .get("radiation")
        .and_then(serde_json::Value::as_object)
    else {
        return if clock
            .get("pre_snow")
            .or_else(|| clock.get("pre").and_then(|pre| pre.get("snow")))
            .is_some_and(serde_json::Value::is_null)
        {
            Ok(())
        } else {
            Err(bad())
        };
    };
    let hourly = radiation
        .get("hourly_sw_w_m2")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let shortwave = hourly
        .iter()
        .map(|value| value.as_f64().ok_or_else(bad))
        .collect::<Result<Vec<_>, _>>()?;
    let shortwave: [f64; 4] = shortwave.try_into().map_err(|_| bad())?;
    let geometry = openwepp_hillslope_orchestrator::prepare_cold_radiation_geometry(
        custody.latitude_deg,
        custody.longitude_deg,
        custody.utc_year,
        custody.utc_day_of_year,
        *custody.utc_hours.get(index).ok_or_else(bad)?,
        shortwave,
    )
    .map_err(|_| bad())?;
    let expected_clock = geometry.clock_shortwave_w_m2()[index % 2];
    validate_v2_public_radiation_metadata(radiation, custody, hour_start_epoch_s)?;
    if !v5_json_bits_eq(
        radiation.get("hourly_sw_w_m2"),
        Some(&serde_json::json!([
            forcing.sw_direct_vis_w_m2,
            forcing.sw_diffuse_vis_w_m2,
            forcing.sw_direct_nir_w_m2,
            forcing.sw_diffuse_nir_w_m2,
        ])),
    ) || radiation
        .get("lw_down_w_m2")
        .and_then(serde_json::Value::as_f64)
        .is_none_or(|value| value.to_bits() != forcing.lw_down_w_m2.to_bits())
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V2 fresh radiation forcing",
        ));
    }
    if radiation.get("daylight_clock_mask")
        != Some(&serde_json::json!(geometry.daylight_clock_mask()))
        || !v5_json_bits_eq(
            radiation.get("effective_cosine"),
            Some(&serde_json::json!(geometry.effective_cosine())),
        )
        || !v5_json_bits_eq(
            radiation.get("clock_sw_w_m2"),
            Some(&serde_json::json!(expected_clock)),
        )
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V2 fresh radiation geometry",
        ));
    }
    let carried_fraction = clock
        .get("pre_cover")
        .and_then(serde_json::Value::as_object)
        .and_then(|cover| cover.get("fraction"))
        .and_then(serde_json::Value::as_f64)
        .ok_or_else(bad)?;
    if radiation
        .get("carried_fraction")
        .and_then(serde_json::Value::as_f64)
        .is_none_or(|value| value.to_bits() != carried_fraction.to_bits())
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V2 fresh radiation cover",
        ));
    }
    Ok(())
}

fn validate_v2_public_radiation_metadata(
    radiation: &serde_json::Map<String, serde_json::Value>,
    custody: &openwepp_hillslope_orchestrator::DirectGenericColdPublicationCustody,
    hour_start_epoch_s: u64,
) -> Result<(), NativeDayPublicationError> {
    if radiation
        .get("raw_basis_sha256")
        .and_then(serde_json::Value::as_str)
        != Some(custody.raw_basis_sha256.as_str())
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V2 fresh radiation basis",
        ));
    }
    if radiation
        .get("latitude_deg")
        .and_then(serde_json::Value::as_f64)
        .is_none_or(|value| value.to_bits() != custody.latitude_deg.to_bits())
        || radiation
            .get("longitude_deg")
            .and_then(serde_json::Value::as_f64)
            .is_none_or(|value| value.to_bits() != custody.longitude_deg.to_bits())
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V2 fresh radiation site",
        ));
    }
    if radiation
        .get("utc_year")
        .and_then(serde_json::Value::as_i64)
        != Some(i64::from(custody.utc_year))
        || radiation
            .get("utc_day_of_year")
            .and_then(serde_json::Value::as_u64)
            != Some(u64::from(custody.utc_day_of_year))
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V2 fresh radiation date",
        ));
    }
    if radiation
        .get("hour_start_epoch_s")
        .and_then(serde_json::Value::as_u64)
        != Some(hour_start_epoch_s)
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V2 fresh radiation hour",
        ));
    }
    Ok(())
}

#[allow(clippy::too_many_lines, clippy::items_after_statements)] // Closed V5 envelope and source binding matrix.
fn validate_v5_vegetated_sink(
    value: &serde_json::Value,
    request: &NativeDayPublication<'_>,
) -> Result<(), NativeDayPublicationError> {
    validate_v5_vegetated_sink_inner(value, request, 0, None)
}

#[allow(
    clippy::too_many_lines,
    clippy::items_after_statements,
    reason = "The versioned sink validator keeps exact wire keys next to their admission checks."
)]
fn validate_v5_vegetated_sink_inner(
    value: &serde_json::Value,
    request: &NativeDayPublication<'_>,
    expected_lane: u64,
    imports: Option<&ConnectedImportContext>,
) -> Result<(), NativeDayPublicationError> {
    let source = request
        .v5_source
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V5 fresh source",
        ))?;
    let source_day = usize::try_from(request.day_ordinal)
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V5 fresh source"))?;
    let day = source
        .days
        .get(source_day)
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V5 fresh source",
        ))?;
    let source_envelope = super::supplied_native::v3_day_envelope_at_lane(
        source,
        source_day,
        u32::try_from(expected_lane)
            .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V5 fresh source"))?,
    )
    .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V5 fresh source"))?;
    if day.identity.utc_date != request.utc_date || source.run_binding.run_id != request.run_id {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V5 fresh source",
        ));
    }
    const FIELDS: &[&str] = &[
        "schema",
        "version",
        "sink_id",
        "binding",
        "identity",
        "requests",
        "rain_receipts",
        "initial_state",
        "final_state",
        "authoritative",
        "diagnostics",
        "residuals",
        "parameters_before",
        "parameters_after",
        "vegetation",
        "material",
        "next_day_seed",
    ];
    let top = value
        .as_object()
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink JSON grammar",
        ))?;
    if top.get("schema").and_then(serde_json::Value::as_str) != Some("openwepp.native-daily-sink")
        || top.get("version").and_then(serde_json::Value::as_u64) != Some(5)
    {
        return Err(NativeDayPublicationError::InvalidRequest("sink identity"));
    }
    if top.len() != FIELDS.len() || FIELDS.iter().any(|key| !top.contains_key(*key)) {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink JSON grammar",
        ));
    }
    if top.contains_key("plant_free") {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink JSON grammar",
        ));
    }
    let sink = top
        .get("sink_id")
        .and_then(serde_json::Value::as_object)
        .ok_or(NativeDayPublicationError::InvalidRequest("sink identity"))?;
    let number = |key: &str| sink.get(key).and_then(serde_json::Value::as_u64);
    if number("run_id") != Some(request.run_id)
        || number("lane_id") != Some(expected_lane)
        || number("day_ordinal") != Some(request.day_ordinal)
        || number("day_interval_id") != Some(request.day_interval_id)
    {
        return Err(NativeDayPublicationError::InvalidRequest("sink identity"));
    }
    if top
        .get("identity")
        .and_then(serde_json::Value::as_object)
        .and_then(|identity| identity.get("utc_date"))
        .and_then(serde_json::Value::as_str)
        != Some(request.utc_date)
    {
        return Err(NativeDayPublicationError::InvalidRequest("sink identity"));
    }
    for key in [
        "binding",
        "identity",
        "initial_state",
        "final_state",
        "authoritative",
        "diagnostics",
        "residuals",
        "parameters_before",
        "parameters_after",
        "vegetation",
        "material",
        "next_day_seed",
    ] {
        if !top.get(key).is_some_and(serde_json::Value::is_object) {
            return Err(NativeDayPublicationError::InvalidRequest("sink V5 grammar"));
        }
    }
    for key in ["requests", "rain_receipts"] {
        if top
            .get(key)
            .and_then(serde_json::Value::as_array)
            .is_none_or(|items| items.len() != 24)
        {
            return Err(NativeDayPublicationError::InvalidRequest("sink V5 clocks"));
        }
    }
    validate_v5_inherited_envelope(value, &source_envelope)?;
    validate_v5_native_accounting(value, request.day_ordinal, imports)?;
    let vegetation = top
        .get("vegetation")
        .and_then(serde_json::Value::as_object)
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V5 vegetation",
        ))?;
    const VEGETATION: &[&str] = &[
        "initial_source",
        "prior",
        "post",
        "weather",
        "par_mj_m2",
        "potential_biomass_increment_kg_m2",
        "actual_biomass_delta_kg_m2",
        "senescence_kg_m2",
        "prior_water_stress",
        "temperature_stress",
        "growth_regulator",
        "pmet",
        "uptake",
        "final_water_stress",
    ];
    if vegetation.len() != VEGETATION.len()
        || VEGETATION.iter().any(|key| !vegetation.contains_key(*key))
        || vegetation
            .get("uptake")
            .and_then(serde_json::Value::as_array)
            .is_none()
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V5 vegetation",
        ));
    }
    let seed = top
        .get("next_day_seed")
        .and_then(serde_json::Value::as_object)
        .ok_or(NativeDayPublicationError::InvalidRequest("sink V5 seed"))?;
    if seed.len() != 3
        || !seed.contains_key("state")
        || !seed.contains_key("water_stress")
        || !seed.contains_key("next_date")
        || seed.get("state") != vegetation.get("post")
        || seed.get("water_stress") != vegetation.get("final_water_stress")
    {
        return Err(NativeDayPublicationError::InvalidRequest("sink V5 seed"));
    }
    let material = top
        .get("material")
        .and_then(serde_json::Value::as_object)
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V5 material",
        ))?;
    let material_day_count = usize::try_from(request.day_ordinal)
        .ok()
        .and_then(|day| day.checked_add(1));
    if material.len() != 2
        || !material.contains_key("genesis")
        || material
            .get("days")
            .and_then(serde_json::Value::as_array)
            .is_none_or(|days| Some(days.len()) != material_day_count)
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V5 material",
        ));
    }
    validate_v5_nested(
        vegetation,
        material,
        top.get("parameters_before"),
        top.get("parameters_after"),
    )?;
    validate_v5_material_source_genesis(material, source, expected_lane)?;
    validate_v5_material_history_readback(
        value,
        material,
        request,
        source,
        expected_lane,
        imports,
    )?;
    let _ =
        validate_v5_biology_readback(value, request, source, source_day, expected_lane, imports)?;
    Ok(())
}

const V6_FIELDS: &[&str] = &[
    "schema",
    "version",
    "sink_id",
    "binding",
    "identity",
    "requests",
    "rain_receipts",
    "initial_state",
    "final_state",
    "authoritative",
    "diagnostics",
    "residuals",
    "parameters_before",
    "parameters_after",
    "vegetation",
    "material",
    "next_day_seed",
    "hydraulic_witness",
];
const V6_WITNESS_FIELDS: &[&str] = &["hours", "uptake"];
const V6_HOUR_FIELDS: &[&str] = &[
    "hour_ordinal",
    "interval_id",
    "thermal_post_state",
    "receipt_extra",
    "tile_drainage_after_m",
];
const V6_EXTRA_FIELDS: &[&str] = &[
    "energy_ownership",
    "inward_snow_drain_mass_kg_m2",
    "inward_snow_drain_energy_j_m2",
];
const V6_UPTAKE_FIELDS: &[&str] = &[
    "hour_ordinal",
    "interval_id",
    "demand_scratch_m",
    "pre_swu_scratch_m",
];

/// V6 has the exact V5 source/material/biology route plus a closed, original
/// hydraulic witness.  Validate the new grammar before delegating unchanged
/// source-bound V5 admission; the witness is never silently discarded by a
/// V5 parser on the wire.
fn validate_v6_vegetated_sink(
    value: &serde_json::Value,
    request: &NativeDayPublication<'_>,
) -> Result<(), NativeDayPublicationError> {
    validate_v6_vegetated_sink_inner(value, request, 0, None)
}

fn validate_v6_vegetated_sink_inner(
    value: &serde_json::Value,
    request: &NativeDayPublication<'_>,
    expected_lane: u64,
    imports: Option<&ConnectedImportContext>,
) -> Result<(), NativeDayPublicationError> {
    let top = value
        .as_object()
        .ok_or(NativeDayPublicationError::InvalidRequest("sink V6 grammar"))?;
    if top.len() != V6_FIELDS.len() || V6_FIELDS.iter().any(|key| !top.contains_key(*key)) {
        return Err(NativeDayPublicationError::InvalidRequest("sink V6 grammar"));
    }
    let witness = top
        .get("hydraulic_witness")
        .and_then(serde_json::Value::as_object)
        .ok_or(NativeDayPublicationError::InvalidRequest("sink V6 witness"))?;
    if witness.len() != V6_WITNESS_FIELDS.len()
        || V6_WITNESS_FIELDS
            .iter()
            .any(|key| !witness.contains_key(*key))
    {
        return Err(NativeDayPublicationError::InvalidRequest("sink V6 witness"));
    }
    let hours = witness
        .get("hours")
        .and_then(serde_json::Value::as_array)
        .ok_or(NativeDayPublicationError::InvalidRequest("sink V6 hours"))?;
    if hours.len() != 24 {
        return Err(NativeDayPublicationError::InvalidRequest("sink V6 hours"));
    }
    // Global precedence is intentional: validate all hourly identities before
    // inspecting any V6 supplement, so a later bad identity cannot be masked
    // by an earlier malformed supplement.
    for (ordinal, hour) in hours.iter().enumerate() {
        let h = hour
            .as_object()
            .ok_or(NativeDayPublicationError::InvalidRequest("sink V6 hour"))?;
        if h.len() != V6_HOUR_FIELDS.len()
            || V6_HOUR_FIELDS.iter().any(|key| !h.contains_key(*key))
            || h.get("hour_ordinal").and_then(serde_json::Value::as_u64) != Some(ordinal as u64)
            || h.get("interval_id")
                .and_then(serde_json::Value::as_u64)
                .is_none()
        {
            return Err(NativeDayPublicationError::InvalidRequest("sink V6 hour"));
        }
    }
    let uptake = witness
        .get("uptake")
        .and_then(serde_json::Value::as_object)
        .ok_or(NativeDayPublicationError::InvalidRequest("sink V6 uptake"))?;
    if uptake.len() != V6_UPTAKE_FIELDS.len()
        || V6_UPTAKE_FIELDS
            .iter()
            .any(|key| !uptake.contains_key(*key))
        || uptake
            .get("hour_ordinal")
            .and_then(serde_json::Value::as_u64)
            != Some(23)
        || uptake.get("interval_id") != hours[23].get("interval_id")
    {
        return Err(NativeDayPublicationError::InvalidRequest("sink V6 uptake"));
    }
    validate_v6_hourly_identity_joins(value, hours)?;
    validate_v6_receipt_extras(hours)?;
    if uptake
        .get("demand_scratch_m")
        .and_then(serde_json::Value::as_array)
        .is_none()
        || uptake
            .get("pre_swu_scratch_m")
            .and_then(serde_json::Value::as_array)
            .is_none()
    {
        return Err(NativeDayPublicationError::InvalidRequest("sink V6 uptake"));
    }
    for hour in hours {
        if !hour
            .get("tile_drainage_after_m")
            .and_then(serde_json::Value::as_f64)
            .is_some_and(|value| value.is_finite() && value >= 0.0)
        {
            return Err(NativeDayPublicationError::InvalidRequest("sink V6 hour"));
        }
    }
    let mut inherited = value.clone();
    let inherited_top = inherited
        .as_object_mut()
        .ok_or(NativeDayPublicationError::InvalidRequest("sink V6 grammar"))?;
    inherited_top.remove("hydraulic_witness");
    inherited_top.insert("version".to_owned(), serde_json::json!(5));
    validate_v5_vegetated_sink_inner(&inherited, request, expected_lane, imports)?;
    validate_v6_forward_hydraulic_readback(value, request, hours, uptake, expected_lane, imports)
}

fn validate_v6_receipt_extras(
    hours: &[serde_json::Value],
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V6 receipt");
    for hour in hours {
        let extra = hour
            .get("receipt_extra")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        if extra.len() != V6_EXTRA_FIELDS.len()
            || V6_EXTRA_FIELDS.iter().any(|key| !extra.contains_key(*key))
            || extra
                .get("energy_ownership")
                .and_then(serde_json::Value::as_str)
                != Some("SeparateLitter")
            || extra
                .get("inward_snow_drain_mass_kg_m2")
                .and_then(serde_json::Value::as_f64)
                .is_none_or(|value| value.to_bits() != 0.0_f64.to_bits())
            || extra
                .get("inward_snow_drain_energy_j_m2")
                .and_then(serde_json::Value::as_f64)
                .is_none_or(|value| value.to_bits() != 0.0_f64.to_bits())
        {
            return Err(bad());
        }
    }
    Ok(())
}

fn validate_v6_hourly_identity_joins(
    value: &serde_json::Value,
    hours: &[serde_json::Value],
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V6 hourly join");
    let requests = value
        .get("requests")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let rain = value
        .get("rain_receipts")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let diagnostics = value
        .pointer("/diagnostics/hourly")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if [hours.len(), requests.len(), rain.len(), diagnostics.len()] != [24; 4] {
        return Err(bad());
    }
    for (index, hour) in hours.iter().enumerate() {
        let interval = hour.get("interval_id");
        if interval != requests[index].get("interval_id")
            || interval != rain[index].get("interval_id")
            || interval != diagnostics[index].get("interval_id")
        {
            return Err(bad());
        }
    }
    Ok(())
}

/// Reconstruct the V6 hydraulic route from public source, thermal endpoints,
/// and the inherited V5 thermal ledger.  No thermal solver or frame owner is
/// reachable here.
#[allow(clippy::too_many_lines)]
fn validate_v6_forward_hydraulic_readback(
    value: &serde_json::Value,
    request: &NativeDayPublication<'_>,
    hours: &[serde_json::Value],
    uptake: &serde_json::Map<String, serde_json::Value>,
    expected_lane: u64,
    imports: Option<&ConnectedImportContext>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V6 hydraulic readback");
    let source = request.v5_source.ok_or_else(bad)?;
    let day_index = usize::try_from(request.day_ordinal).map_err(|_| bad())?;
    let day = source.days.get(day_index).ok_or_else(bad)?;
    let biology =
        validate_v5_biology_readback(value, request, source, day_index, expected_lane, imports)
            .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V6 biology readback"))?;
    let root = crate::hillslope::supplied_native::v3_root_demand_witness(
        source,
        day_index,
        biology.post,
        biology.pltol,
        biology.eto_mm_day,
        biology.kcb_adjusted,
        biology.rawp,
    )
    .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V6 root demand"))?;
    let (percolation, subsurface) = crate::hillslope::supplied_native::v3_hydraulic_inputs_at_lane(
        source,
        u32::try_from(expected_lane).map_err(|_| bad())?,
    )
    .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V6 hydraulic source"))?;
    let parameters = v5_parameters(value.get("parameters_after").ok_or_else(bad)?)?;
    let depths: Vec<f64> = percolation.layers.iter().map(|x| x.depth_m).collect();
    let porosity: Vec<f64> = percolation.layers.iter().map(|x| x.porosity).collect();
    let residual: Vec<f64> = percolation
        .layers
        .iter()
        .map(|x| x.residual_theta * x.depth_m)
        .collect();
    let field_capacity: Vec<f64> = percolation
        .layers
        .iter()
        .map(|x| x.field_capacity_m)
        .collect();
    if depths.len() != parameters.soil_depth_m.len() {
        return Err(bad());
    }
    let start = ElapsedTimeSeconds::try_new(f64::from(
        u32::try_from(day.identity.start_epoch_s).map_err(|_| bad())?,
    ))
    .map_err(|_| bad())?;
    let end = ElapsedTimeSeconds::try_new(f64::from(
        u32::try_from(day.identity.end_epoch_s).map_err(|_| bad())?,
    ))
    .map_err(|_| bad())?;
    let wb_day = openwepp_hillslope_orchestrator::NativeWb14ReadbackDay {
        conductivity: LinearRateMetersPerSecond::try_new(day.wb14.effective_conductivity_m_s)
            .map_err(|_| bad())?,
        matric_potential: WaterDepthMeters::try_new(day.wb14.matric_potential_m)
            .map_err(|_| bad())?,
        storage_capacity: WaterDepthMeters::try_new(day.wb14.storage_capacity_m)
            .map_err(|_| bad())?,
        depression_storage_capacity: WaterDepthMeters::try_new(
            day.wb14.depression_storage_capacity_m,
        )
        .map_err(|_| bad())?,
        start,
        end,
        provider: &day.identity.provider_id,
        tile: &day.wb14.tile_id,
        area: &day.identity.area_id,
        receiver_lineage: &day.wb14.receiver_lineage,
        day_index,
    };
    let mut wb14 = openwepp_hillslope_orchestrator::NativeWb14ReadbackSession::new(wb_day)
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V6 WB14 source"))?;
    let mut hydraulic =
        openwepp_hillslope_orchestrator::NativeHydraulicReadbackSession::new(depths.len())
            .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V6 hydraulic session"))?;
    let diagnostic_hours = value
        .pointer("/diagnostics/hourly")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let wb14_partitions = value
        .pointer("/diagnostics/wb14_partitions")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if diagnostic_hours.len() != 24 {
        return Err(bad());
    }
    for (index, hour) in hours.iter().enumerate() {
        let published = hour.as_object().ok_or_else(bad)?;
        let diagnostic = diagnostic_hours
            .get(index)
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        let source_request = day.requests.get(index).ok_or_else(bad)?;
        let source_rain = day.rain_receipts.get(index).ok_or_else(bad)?;
        if published
            .get("interval_id")
            .and_then(serde_json::Value::as_u64)
            != Some(source_request.interval_id)
            || diagnostic
                .get("interval_id")
                .and_then(serde_json::Value::as_u64)
                != Some(source_request.interval_id)
        {
            return Err(NativeDayPublicationError::InvalidRequest(
                "sink V6 hourly join",
            ));
        }
        let thermal_state = v5_decode_state(
            published.get("thermal_post_state").ok_or_else(bad)?,
            &parameters,
        )
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V6 state"))?;
        let prestate = v5_decode_state(diagnostic.get("pre_state").ok_or_else(bad)?, &parameters)
            .map_err(|_| {
            NativeDayPublicationError::InvalidRequest("sink V6 thermal prestate")
        })?;
        let transport_state =
            v5_decode_state(diagnostic.get("post_state").ok_or_else(bad)?, &parameters).map_err(
                |_| NativeDayPublicationError::InvalidRequest("sink V6 transport poststate"),
            )?;
        if !v6_same_litter_bits(&thermal_state, &transport_state) {
            return Err(NativeDayPublicationError::InvalidRequest(
                "sink V6 transport litter copy",
            ));
        }
        let phases = openwepp_hillslope_orchestrator::project_native_ground_soil_phases(
            &thermal_state,
            &parameters,
        )
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V6 phases"))?;
        let ledger = diagnostic
            .get("ledger")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        let number = |map: &serde_json::Map<String, serde_json::Value>, key| {
            map.get(key)
                .and_then(serde_json::Value::as_f64)
                .filter(|x| x.is_finite())
                .ok_or_else(bad)
        };
        let array = |key| -> Result<Vec<f64>, NativeDayPublicationError> {
            diagnostic
                .get(key)
                .and_then(serde_json::Value::as_array)
                .ok_or_else(bad)?
                .iter()
                .map(|x| x.as_f64().filter(|x| x.is_finite()).ok_or_else(bad))
                .collect()
        };
        let receipt_extra = published
            .get("receipt_extra")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        let inward_mass = number(receipt_extra, "inward_snow_drain_mass_kg_m2")?;
        let inward_energy = number(receipt_extra, "inward_snow_drain_energy_j_m2")?;
        let closure_ledger = openwepp_hillslope_orchestrator::NativeGroundLedger {
            liquid_in: number(ledger, "liquid_in_kg_m2")?,
            liquid_out: number(ledger, "liquid_out_kg_m2")?,
            rain_mass_in: number(ledger, "rain_mass_in_kg_m2")?,
            ice_in: number(ledger, "ice_in_kg_m2")?,
            ice_out: number(ledger, "ice_out_kg_m2")?,
            melt: number(ledger, "litter_melt_kg_m2")?
                + array("soil_melt_kg_m2")?.iter().sum::<f64>(),
            freeze: number(ledger, "litter_freeze_kg_m2")?
                + array("soil_freeze_kg_m2")?.iter().sum::<f64>(),
            vapor_energy_in: number(ledger, "vapor_energy_in_j_m2")?,
            vapor_energy_out: number(ledger, "vapor_energy_out_j_m2")?,
            liquid_energy_in: number(ledger, "liquid_energy_in_j_m2")?,
            liquid_energy_out: number(ledger, "liquid_energy_out_j_m2")?,
            rain_energy_in: number(ledger, "rain_energy_in_j_m2")?,
            ice_energy_in: number(ledger, "ice_energy_in_j_m2")?,
            ice_energy_out: number(ledger, "ice_energy_out_j_m2")?,
            drain_mass_out: number(ledger, "drain_mass_out_kg_m2")?,
            drain_energy_out: number(ledger, "drain_energy_out_j_m2")?,
            inward_snow_drain_mass: inward_mass,
            inward_snow_drain_energy: inward_energy,
        };
        let internal_owner = array("internal_owner_debits_j_m2")?;
        let internal_credit = array("internal_receiver_credits_j_m2")?;
        let soil_melt = array("soil_melt_kg_m2")?;
        let soil_freeze = array("soil_freeze_kg_m2")?;
        let physical = openwepp_hillslope_orchestrator::NativeGroundPhysicalOperandView {
            energy_ownership:
                openwepp_hillslope_orchestrator::NativeGroundEnergyOwnership::SeparateLitter,
            snow_contact_out: number(diagnostic, "snow_contact_out_j_m2")?,
            q_sw: number(ledger, "q_sw_j_m2")?,
            q_lw: number(ledger, "q_lw_j_m2")?,
            sensible: number(ledger, "sensible_j_m2")?,
            top_litter_debit: number(diagnostic, "top_litter_debit_j_m2")?,
            top_soil_credit: number(diagnostic, "top_soil_credit_j_m2")?,
            internal_owner_debits: &internal_owner,
            internal_receiver_credits: &internal_credit,
            soil_melt: &soil_melt,
            soil_freeze: &soil_freeze,
            ledger: &closure_ledger,
        };
        openwepp_hillslope_orchestrator::validate_v6_bare_physical_closure(
            &prestate,
            &thermal_state,
            &parameters,
            physical,
        )
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V6 physical closure"))?;
        let transport_melt = array("transport_soil_melt_kg_m2")?;
        let transport_freeze = array("transport_soil_freeze_kg_m2")?;
        let transport_edges = v6_transport_closure_edges(diagnostic.get("edges").ok_or_else(bad)?)?;
        let transport_empty = transport_edges.is_empty();
        let transport_closure = openwepp_hillslope_orchestrator::transport_closure_view(
            &thermal_state,
            &transport_state,
            &parameters,
            &transport_edges,
            &transport_melt,
            &transport_freeze,
        )
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V6 transport closure"))?;
        openwepp_hillslope_orchestrator::validate_transport_closure(&transport_closure)
            .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V6 transport closure"))?;
        let drain_mass = ledger
            .get("drain_mass_out_kg_m2")
            .and_then(serde_json::Value::as_f64)
            .filter(|x| x.is_finite())
            .ok_or_else(bad)?;
        let drain_energy = ledger
            .get("drain_energy_out_j_m2")
            .and_then(serde_json::Value::as_f64)
            .filter(|x| x.is_finite())
            .ok_or_else(bad)?;
        let inter_ofe_receipts =
            imports.map_or_else(
                || Ok(Vec::new()),
                |context| {
                    context.hours[index]
                        .iter()
                        .map(|receipt| {
                            Ok(openwepp_hillslope_orchestrator::NativeWb14ReadbackInterOfeReceipt {
                            source_lineage: &receipt.source_lineage,
                            mass: AreaMass::try_new(receipt.mass_kg_m2).map_err(|_| bad())?,
                            energy: AreaEnergy::try_new(receipt.enthalpy_j_m2).map_err(|_| bad())?,
                        })
                        })
                        .collect::<Result<Vec<_>, NativeDayPublicationError>>()
                },
            )?;
        let proposal = wb14
            .propose_hour(
                wb_day,
                openwepp_hillslope_orchestrator::NativeWb14ReadbackHour {
                    interval_id: source_request.interval_id,
                    hour_index: index,
                    start: ElapsedTimeSeconds::try_new(f64::from(
                        u32::try_from(source_request.start_epoch_s).map_err(|_| bad())?,
                    ))
                    .map_err(|_| bad())?,
                    end: ElapsedTimeSeconds::try_new(f64::from(
                        u32::try_from(
                            source_request
                                .start_epoch_s
                                .checked_add(source_request.duration_s)
                                .ok_or_else(bad)?,
                        )
                        .map_err(|_| bad())?,
                    ))
                    .map_err(|_| bad())?,
                    source_lineage: &source_rain.receiver_lineage,
                    drain_mass: AreaMass::try_new(drain_mass).map_err(|_| bad())?,
                    drain_energy: AreaEnergy::try_new(drain_energy).map_err(|_| bad())?,
                    inter_ofe_receipts: &inter_ofe_receipts,
                },
            )
            .map_err(|_| {
                NativeDayPublicationError::InvalidRequest("sink V6 WB14 reconstruction")
            })?;
        let partition = wb14_partitions
            .get(index)
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        let same = |key: &str, expected: f64| {
            partition
                .get(key)
                .and_then(serde_json::Value::as_f64)
                .is_some_and(|actual| actual.to_bits() == expected.to_bits())
        };
        if partition
            .get("hour_ordinal")
            .and_then(serde_json::Value::as_u64)
            != Some(index as u64)
            || !same("ingress_kg_m2", proposal.ingress_m * 1000.0)
            || !same("infiltration_kg_m2", proposal.infiltration_m * 1000.0)
            || !same("retention_kg_m2", proposal.retention_m * 1000.0)
            || !same("runoff_kg_m2", proposal.runoff_m * 1000.0)
            || !same("ingress_j_m2", proposal.ingress_energy_j_m2)
            || !same("infiltration_j_m2", proposal.infiltration_energy_j_m2)
            || !same("retention_j_m2", proposal.retention_energy_j_m2)
            || !same("runoff_j_m2", proposal.runoff_energy_j_m2)
        {
            return Err(NativeDayPublicationError::InvalidRequest(
                "sink V6 WB14 partition",
            ));
        }
        let rebuilt = hydraulic
            .reconstruct_hour(
                openwepp_hillslope_orchestrator::NativeHydraulicReadbackInput {
                    interval_id: source_request.interval_id,
                    hour_index: index,
                    day_index,
                    lane_index: usize::try_from(expected_lane).map_err(|_| bad())?,
                    phases: &phases,
                    depths_m: &depths,
                    porosities: &porosity,
                    residuals_m: &residual,
                    field_capacities_m: &field_capacity,
                    percolation: &percolation,
                    subsurface: &subsurface,
                    root_demand: &root,
                    wb14_ingress_m: proposal.ingress_m,
                },
            )
            .map_err(|_| {
                NativeDayPublicationError::InvalidRequest("sink V6 hydraulic reconstruction")
            })?;
        let published_edges = diagnostic
            .get("edges")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(bad)?;
        if let Some(context) = imports {
            let mut top_saturation_m = 0.0;
            let mut lateral_m = 0.0;
            for edge in &rebuilt.gross_edges {
                if let openwepp_hillslope_orchestrator::NativeHydraulicReadbackEdge::ExternalEgress { amount_m, sink, .. } = edge {
                    match *sink {
                        "TopSaturation" => top_saturation_m += amount_m,
                        "Lateral" => lateral_m += amount_m,
                        _ => {}
                    }
                }
            }
            if !(proposal.runoff_m.is_finite()
                && top_saturation_m.is_finite()
                && lateral_m.is_finite())
            {
                return Err(bad());
            }
            context.authenticated_depths.borrow_mut()[index] = Some(ConnectedTransferDepths {
                wb14_runoff_m: proposal.runoff_m,
                top_saturation_m,
                lateral_m,
            });
        }
        if published_edges.len() != rebuilt.gross_edges.len() {
            return Err(NativeDayPublicationError::InvalidRequest(
                "sink V6 hydraulic edge count",
            ));
        }
        for (edge, published_edge) in rebuilt.gross_edges.iter().zip(published_edges) {
            let e = published_edge.as_object().ok_or_else(bad)?;
            let mass = |amount_m: f64| {
                e.get("mass_kg_m2")
                    .and_then(serde_json::Value::as_f64)
                    .is_some_and(|actual| actual.to_bits() == (amount_m * 1000.0).to_bits())
            };
            let valid = match edge {
                openwepp_hillslope_orchestrator::NativeHydraulicReadbackEdge::ExternalIngress {
                    receiver_layer,
                    amount_m,
                } => {
                    e.get("kind").and_then(serde_json::Value::as_str) == Some("external_ingress")
                        && e.get("receiver_layer").and_then(serde_json::Value::as_u64)
                            == Some(*receiver_layer as u64)
                        && e.get("donor_lineage").and_then(serde_json::Value::as_str)
                            == Some("native-wb14-ingress")
                        && mass(*amount_m)
                }
                openwepp_hillslope_orchestrator::NativeHydraulicReadbackEdge::ExternalEgress {
                    donor_layer,
                    amount_m,
                    sink,
                } => {
                    e.get("kind").and_then(serde_json::Value::as_str) == Some("external_egress")
                        && e.get("donor_layer").and_then(serde_json::Value::as_u64)
                            == Some(*donor_layer as u64)
                        && e.get("donor_lineage").and_then(serde_json::Value::as_str)
                            == Some(format!("soil-layer:{donor_layer}").as_str())
                        && e.get("receiver_lineage")
                            .and_then(serde_json::Value::as_str)
                            == Some(format!("native-hydraulic-{sink}").as_str())
                        && mass(*amount_m)
                }
                openwepp_hillslope_orchestrator::NativeHydraulicReadbackEdge::Internal {
                    donor_layer,
                    receiver_layer,
                    amount_m,
                    source,
                } => {
                    let source = format!("{source:?}");
                    e.get("kind").and_then(serde_json::Value::as_str) == Some("internal")
                        && e.get("donor_layer").and_then(serde_json::Value::as_u64)
                            == Some(*donor_layer as u64)
                        && e.get("receiver_layer").and_then(serde_json::Value::as_u64)
                            == Some(*receiver_layer as u64)
                        && e.get("donor_lineage").and_then(serde_json::Value::as_str)
                            == Some(
                                format!("native-hydraulic-{source}-donor:{donor_layer}").as_str(),
                            )
                        && e.get("receiver_lineage")
                            .and_then(serde_json::Value::as_str)
                            == Some(
                                format!("native-hydraulic-{source}-receiver:{receiver_layer}")
                                    .as_str(),
                            )
                        && mass(*amount_m)
                }
            };
            if !valid {
                return Err(NativeDayPublicationError::InvalidRequest(
                    "sink V6 hydraulic edge",
                ));
            }
        }
        if transport_empty
            && (!v6_same_state_bits(&thermal_state, &transport_state)
                || transport_melt
                    .iter()
                    .chain(&transport_freeze)
                    .any(|value| value.to_bits() != 0.0_f64.to_bits()))
        {
            return Err(NativeDayPublicationError::InvalidRequest(
                "sink V6 empty transport endpoint",
            ));
        }
        let tile = published
            .get("tile_drainage_after_m")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(bad)?;
        if tile.to_bits() != rebuilt.tile_drainage_after_m.to_bits() {
            return Err(NativeDayPublicationError::InvalidRequest(
                "sink V6 tile carry",
            ));
        }
        if index == 23 {
            let demand = uptake
                .get("demand_scratch_m")
                .and_then(serde_json::Value::as_array)
                .ok_or_else(bad)?;
            let pre = uptake
                .get("pre_swu_scratch_m")
                .and_then(serde_json::Value::as_array)
                .ok_or_else(bad)?;
            if demand.len() != rebuilt.demand_scratch_m.len()
                || pre.len() != rebuilt.pre_swu_scratch_m.as_ref().map_or(0, Vec::len)
                || demand
                    .iter()
                    .zip(&rebuilt.demand_scratch_m)
                    .any(|(x, y)| x.as_f64().is_none_or(|x| x.to_bits() != y.to_bits()))
                || pre
                    .iter()
                    .zip(rebuilt.pre_swu_scratch_m.as_ref().ok_or_else(bad)?)
                    .any(|(x, y)| x.as_f64().is_none_or(|x| x.to_bits() != y.to_bits()))
            {
                return Err(NativeDayPublicationError::InvalidRequest(
                    "sink V6 uptake readback",
                ));
            }
            let vegetation = value
                .pointer("/vegetation")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            let pmet = vegetation
                .get("pmet")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            let bits =
                |map: &serde_json::Map<String, serde_json::Value>, key: &str, expected: f64| {
                    map.get(key)
                        .and_then(serde_json::Value::as_f64)
                        .is_some_and(|actual| actual.to_bits() == expected.to_bits())
                };
            if !bits(pmet, "potential_demand_m", rebuilt.audit.demand_m())
                || !bits(
                    pmet,
                    "actual_transpiration_m",
                    rebuilt.audit.ep_m().ok_or_else(bad)?,
                )
                || !bits(
                    vegetation,
                    "final_water_stress",
                    rebuilt.audit.water_stress().ok_or_else(bad)?,
                )
            {
                return Err(NativeDayPublicationError::InvalidRequest(
                    "sink V6 PMET audit",
                ));
            }
            let uptake = vegetation
                .get("uptake")
                .and_then(serde_json::Value::as_array)
                .ok_or_else(bad)?;
            if uptake.len() != rebuilt.audit.uptake().len() {
                return Err(NativeDayPublicationError::InvalidRequest(
                    "sink V6 uptake audit",
                ));
            }
            for (published, actual) in uptake.iter().zip(rebuilt.audit.uptake()) {
                let published = published.as_object().ok_or_else(bad)?;
                if published
                    .get("layer_index")
                    .and_then(serde_json::Value::as_u64)
                    != Some(actual.layer_index() as u64)
                    || !bits(published, "root_overlap_m", actual.root_overlap_m())
                    || !bits(published, "pre_liquid_kg_m2", actual.pre_liquid_kg_m2())
                    || !bits(published, "pre_ice_kg_m2", actual.pre_ice_kg_m2())
                    || !bits(published, "residual_water_m", actual.residual_water_m())
                    || !bits(published, "field_capacity_m", actual.field_capacity_m())
                    || !bits(published, "upper_limit_m", actual.upper_limit_m())
                    || !bits(published, "potential_uptake_m", actual.potential_uptake_m())
                    || !bits(published, "actual_uptake_m", actual.actual_uptake_m())
                {
                    return Err(NativeDayPublicationError::InvalidRequest(
                        "sink V6 uptake audit",
                    ));
                }
            }
        }
    }
    Ok(())
}

fn v6_same_litter_bits(
    left: &openwepp_hillslope_orchestrator::NativeGroundState,
    right: &openwepp_hillslope_orchestrator::NativeGroundState,
) -> bool {
    left.litter.capacity_state == right.litter.capacity_state
        && left.litter.total_water.as_kg_m2().to_bits()
            == right.litter.total_water.as_kg_m2().to_bits()
        && left.litter.liquid.as_kg_m2().to_bits() == right.litter.liquid.as_kg_m2().to_bits()
        && left.litter.ice.as_kg_m2().to_bits() == right.litter.ice.as_kg_m2().to_bits()
        && left.litter.enthalpy.as_j_m2().to_bits() == right.litter.enthalpy.as_j_m2().to_bits()
        && left.litter.temperature.as_kelvin().to_bits()
            == right.litter.temperature.as_kelvin().to_bits()
}

fn v6_same_state_bits(
    left: &openwepp_hillslope_orchestrator::NativeGroundState,
    right: &openwepp_hillslope_orchestrator::NativeGroundState,
) -> bool {
    v6_same_litter_bits(left, right)
        && left.soil.len() == right.soil.len()
        && left.soil.iter().zip(&right.soil).all(|(left, right)| {
            left.total_water.as_kg_m2().to_bits() == right.total_water.as_kg_m2().to_bits()
                && left.enthalpy.as_j_m2().to_bits() == right.enthalpy.as_j_m2().to_bits()
                && left.temperature.as_kelvin().to_bits() == right.temperature.as_kelvin().to_bits()
        })
}

fn v6_transport_closure_edges(
    value: &serde_json::Value,
) -> Result<Vec<openwepp_hillslope_orchestrator::TransportClosureEdgeView>, NativeDayPublicationError>
{
    let bad = || NativeDayPublicationError::InvalidRequest("sink V6 transport edge");
    let edges = value.as_array().ok_or_else(bad)?;
    edges
        .iter()
        .map(|value| {
            let edge = value.as_object().ok_or_else(bad)?;
            let number = |key: &str| {
                edge.get(key)
                    .and_then(serde_json::Value::as_f64)
                    .filter(|value| value.is_finite())
                    .ok_or_else(bad)
            };
            let endpoint = |key: &str| -> Result<Option<f64>, NativeDayPublicationError> {
                match edge.get(key) {
                    Some(serde_json::Value::Null) => Ok(None),
                    Some(value) => value
                        .as_f64()
                        .filter(|value| value.is_finite())
                        .map(Some)
                        .ok_or_else(bad),
                    None => Err(bad()),
                }
            };
            let layer = |key: &str| {
                edge.get(key)
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|value| usize::try_from(value).ok())
                    .ok_or_else(bad)
            };
            let (donor, receiver) = match edge.get("kind").and_then(serde_json::Value::as_str) {
                Some("external_ingress") => (None, Some(layer("receiver_layer")?)),
                Some("external_egress") => (Some(layer("donor_layer")?), None),
                Some("internal") => (Some(layer("donor_layer")?), Some(layer("receiver_layer")?)),
                _ => return Err(bad()),
            };
            Ok(openwepp_hillslope_orchestrator::TransportClosureEdgeView {
                donor,
                receiver,
                gross_mass_kg_m2: number("mass_kg_m2")?,
                receipt_mass_kg_m2: number("mass_kg_m2")?,
                enthalpy_j_m2: number("enthalpy_j_m2")?,
                donor_debit_enthalpy_j_m2: endpoint("donor_debit_enthalpy_j_m2")?,
                receiver_credit_enthalpy_j_m2: endpoint("receiver_credit_enthalpy_j_m2")?,
            })
        })
        .collect()
}

/// Reconstruct the immutable day-zero material genesis directly from the
/// qualified management source and actual initial column.  This deliberately
/// does not construct a frame or inspect private checkpoint custody.
fn validate_v5_material_source_genesis(
    material: &serde_json::Map<String, serde_json::Value>,
    source: &crate::hillslope::supplied_native::SuppliedNativeGroundRunV3,
    expected_lane: u64,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V5 material source");
    let lane = u32::try_from(expected_lane).map_err(|_| bad())?;
    let receipt =
        crate::hillslope::supplied_native::initial_biology_receipt_v3_at_lane(source, lane)
            .map_err(|_| bad())?;
    let seed = receipt.native_cropland_residue_seed().map_err(|_| bad())?;
    let column = crate::hillslope::supplied_native::initial_column_v3_at_lane(source, &seed, lane)
        .map_err(|_| bad())?;
    let projection = openwepp_hillslope_orchestrator::project_native_cropland_material_genesis(
        &seed,
        source.vegetated.management_sha256.clone(),
        source.vegetated.management_ofe_index,
        column.parameters.litter_dry_density_kg_m3,
    )
    .map_err(|_| bad())?;
    let actual = material
        .get("genesis")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let expected = &projection.genesis;
    let same = |key: &str, value: f64| {
        actual
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .is_some_and(|x| x.to_bits() == value.to_bits())
    };
    if actual
        .get("management_sha256")
        .and_then(serde_json::Value::as_str)
        != Some(expected.management_sha256.as_str())
        || actual
            .get("management_ofe_index")
            .and_then(serde_json::Value::as_u64)
            != u64::try_from(expected.management_ofe_index).ok()
        || actual
            .get("initial_source_index")
            .and_then(serde_json::Value::as_u64)
            != u64::try_from(expected.initial_source_index).ok()
        || actual
            .get("source_residue_index")
            .and_then(serde_json::Value::as_u64)
            != Some(u64::from(expected.residue_id))
        || actual.get("imodel").and_then(serde_json::Value::as_u64) != Some(1)
        || actual.get("rtyp").and_then(serde_json::Value::as_u64)
            != u64::try_from(expected.rtyp).ok()
        || ![
            ("raw_rspace_m", expected.raw_rspace_m),
            ("raw_width_m", expected.raw_width_m),
            ("raw_ridge_cover", expected.raw_ridge_cover),
            ("raw_rill_cover", expected.raw_rill_cover),
            ("cover_coefficient", expected.cover_coefficient),
            ("oratea_per_day", expected.oratea_per_day),
            ("orater_per_day", expected.orater_per_day),
            ("fact", expected.fact),
            ("raw_dead_root_kg_m2", expected.raw_dead_root_kg_m2),
            ("raw_buried_kg_m2", expected.raw_buried_kg_m2),
            ("rspace_m", expected.rspace_m),
            ("width_m", expected.width_m),
            ("ridge_cover", expected.ridge_cover),
            ("rill_cover", expected.rill_cover),
            ("interrill_weight", expected.interrill_weight),
            ("dry_density_kg_m3", expected.dry_density_kg_m3),
        ]
        .into_iter()
        .all(|(key, value)| same(key, value))
    {
        return Err(bad());
    }
    let pools = actual
        .get("initial_pools")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if pools.len() != expected.initial_pools.len()
        || pools
            .iter()
            .zip(expected.initial_pools)
            .any(|(actual, expected)| {
                actual
                    .get("total_kg_m2")
                    .and_then(serde_json::Value::as_f64)
                    .is_none_or(|x| x.to_bits() != expected.total_kg_m2.to_bits())
                    || actual
                        .get("physical_kg_m2")
                        .and_then(serde_json::Value::as_f64)
                        .is_none_or(|x| x.to_bits() != expected.physical_kg_m2.to_bits())
                    || actual
                        .get("numerical_kg_m2")
                        .and_then(serde_json::Value::as_f64)
                        .is_none_or(|x| x.to_bits() != expected.numerical_kg_m2.to_bits())
            })
    {
        return Err(bad());
    }
    Ok(())
}

/// Public-only material-history replay.  It starts from the qualified initial
/// column, then from each already validated immutable daily final state; it
/// never opens a frame, checkpoint, owner, or thermal solver.
#[allow(clippy::too_many_lines)]
fn validate_v5_material_history_readback(
    value: &serde_json::Value,
    material: &serde_json::Map<String, serde_json::Value>,
    request: &NativeDayPublication<'_>,
    source: &crate::hillslope::supplied_native::SuppliedNativeGroundRunV3,
    expected_lane: u64,
    imports: Option<&ConnectedImportContext>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V5 material history readback");
    let lane = u32::try_from(expected_lane).map_err(|_| bad())?;
    let receipt =
        crate::hillslope::supplied_native::initial_biology_receipt_v3_at_lane(source, lane)
            .map_err(|_| bad())?;
    let seed = receipt.native_cropland_residue_seed().map_err(|_| bad())?;
    let column = crate::hillslope::supplied_native::initial_column_v3_at_lane(source, &seed, lane)
        .map_err(|_| bad())?;
    let genesis = openwepp_hillslope_orchestrator::project_native_cropland_material_genesis(
        &seed,
        source.vegetated.management_sha256.clone(),
        source.vegetated.management_ofe_index,
        column.parameters.litter_dry_density_kg_m3,
    )
    .map_err(|_| bad())?
    .genesis;
    let actual = serde_json::from_value::<openwepp_hillslope_orchestrator::MaterialHistoryV5>(
        serde_json::Value::Object(material.clone()),
    )
    .map_err(|_| bad())?;
    let hydraulic =
        crate::hillslope::supplied_native::material_hydraulic_references_v3_at_lane(source, lane)
            .map_err(|_| bad())?;
    let expected_day_count = usize::try_from(request.day_ordinal)
        .ok()
        .and_then(|x| x.checked_add(1))
        .ok_or_else(bad)?;
    if actual.days.len() != expected_day_count {
        return Err(bad());
    }
    let mut history = Vec::with_capacity(actual.days.len());
    let mut pools = genesis.initial_pools;
    for index in 0..actual.days.len() {
        let day = source.days.get(index).ok_or_else(bad)?;
        let (parameters_before, prestate) = if index == 0 {
            (column.parameters.clone(), column.state.clone())
        } else {
            let prior = source.days.get(index - 1).ok_or_else(bad)?;
            let prior_value = if let Some(imports) = imports {
                connected_previous_lane_value(imports, source, prior.identity.day_ordinal)?
            } else {
                let base = request
                    .native_daily
                    .join(request.run_id.to_string())
                    .join("lane-000");
                let stem = format!("day-{}", prior.identity.day_interval_id);
                let result = base.join(format!("{stem}.json"));
                let manifest = base.join(format!("{stem}.manifest.json"));
                let bytes = read_regular(&result)?;
                let prior_request = NativeDayPublication {
                    native_daily: request.native_daily,
                    run_id: request.run_id,
                    day_ordinal: prior.identity.day_ordinal,
                    day_interval_id: prior.identity.day_interval_id,
                    utc_date: &prior.identity.utc_date,
                    supplied_json_sha256: request.supplied_json_sha256,
                    runfile_sha256: request.runfile_sha256,
                    supplied_pointer: request.supplied_pointer,
                    sink_bytes: &bytes,
                    v4_parameters: None,
                    v5_source: Some(source),
                    v2_source: None,
                };
                validate_retry(&prior_request, &result, &manifest)?;
                duplicate_free_json(&bytes).map_err(|_| bad())?
            };
            let parameters = v5_parameters(prior_value.get("parameters_after").ok_or_else(bad)?)?;
            let state =
                v5_decode_state(prior_value.get("final_state").ok_or_else(bad)?, &parameters)?;
            (parameters, state)
        };
        let phases = openwepp_hillslope_orchestrator::project_native_ground_soil_phases(
            &prestate,
            &parameters_before,
        )
        .map_err(|_| bad())?;
        let wcf = openwepp_hillslope_orchestrator::native_cropland_flat_residue_water_factor(
            &phases,
            &parameters_before,
            &hydraulic,
        )
        .map_err(|_| bad())?;
        let precipitation_m = day.rain_receipts.iter().map(|x| x.mass_kg_m2).sum::<f64>() / 1000.0;
        let environment = openwepp_hillslope_orchestrator::cropland_residue_environment_audit(
            day.growth_weather.temperature_max_c,
            day.growth_weather.temperature_min_c,
            precipitation_m,
            wcf.flat_water_factor,
        )
        .map_err(|_| bad())?;
        let transition = openwepp_hillslope_orchestrator::native_material_transition(
            openwepp_hillslope_orchestrator::NativeMaterialTransitionInput {
                pools,
                environment: [
                    environment.standing_environment,
                    environment.flat_environment,
                    environment.flat_environment,
                    environment.flat_environment,
                    environment.flat_environment,
                ],
                oratea_per_day: genesis.oratea_per_day,
                orater_per_day: genesis.orater_per_day,
                fact: genesis.fact,
                source_residue_index: genesis.residue_id,
            },
        )
        .map_err(|_| bad())?;
        let identity = openwepp_hillslope_orchestrator::DirectNativeGroundDayIdentity {
            source_id: day.identity.source_id.clone(),
            provider_id: day.identity.provider_id.clone(),
            tile_id: day.identity.tile_id.clone(),
            area_id: day.identity.area_id.clone(),
            calendar_date: day.identity.utc_date.clone(),
            day_index: index,
            start: ElapsedTimeSeconds::try_new(
                day.identity
                    .start_epoch_s
                    .to_string()
                    .parse()
                    .map_err(|_| bad())?,
            )
            .map_err(|_| bad())?,
            end: ElapsedTimeSeconds::try_new(
                day.identity
                    .end_epoch_s
                    .to_string()
                    .parse()
                    .map_err(|_| bad())?,
            )
            .map_err(|_| bad())?,
        };
        let event = openwepp_hillslope_orchestrator::native_material_dry_event(
            &identity,
            genesis.residue_id,
            genesis.interrill_weight,
            parameters_before.litter_depth_m * parameters_before.litter_dry_density_kg_m3,
            &transition.pools,
            &transition.operations,
        );
        let (parameters_after, report) =
            openwepp_hillslope_orchestrator::calculate_dry_residue_event(
                &prestate,
                &parameters_before,
                &event,
            )
            .map_err(|_| bad())?;
        let post_phases = openwepp_hillslope_orchestrator::project_native_ground_soil_phases(
            &report.poststate,
            &parameters_after,
        )
        .map_err(|_| bad())?;
        let receivers = openwepp_hillslope_orchestrator::DirectNativeMaterialReceivers {
            flat: openwepp_hillslope_orchestrator::DirectNativeMaterialFlatReceiver {
                receiver_id: report.flat_receiver.receiver_id.clone(),
                receiver_lineage: report.flat_receiver.receiver_lineage.clone(),
                source_pools: [
                    openwepp_hillslope_orchestrator::NativeMaterialPool::Ridge,
                    openwepp_hillslope_orchestrator::NativeMaterialPool::Rill,
                ],
                consumed_mass_kg_m2: report.flat_receiver.mass_kg_m2,
                signed_enthalpy_j_m2: report.external_energy_j_m2,
            },
            root: openwepp_hillslope_orchestrator::DirectNativeMaterialMassReceiver {
                receiver_id: report.root_receiver.receiver_id.clone(),
                receiver_lineage: report.root_receiver.receiver_lineage.clone(),
                source_pool: openwepp_hillslope_orchestrator::NativeMaterialPool::Root,
                consumed_mass_kg_m2: report.root_receiver.mass_kg_m2,
            },
            buried: openwepp_hillslope_orchestrator::DirectNativeMaterialMassReceiver {
                receiver_id: report.buried_receiver.receiver_id.clone(),
                receiver_lineage: report.buried_receiver.receiver_lineage.clone(),
                source_pool: openwepp_hillslope_orchestrator::NativeMaterialPool::Buried,
                consumed_mass_kg_m2: report.buried_receiver.mass_kg_m2,
            },
        };
        history.push(openwepp_hillslope_orchestrator::DirectNativeMaterialDay {
            identity,
            event: openwepp_hillslope_orchestrator::DirectNativeMaterialEvent::from_public_replay(
                report,
                parameters_before,
                parameters_after,
                phases.into_boxed_slice(),
                post_phases.into_boxed_slice(),
                wcf,
                genesis.clone(),
            ),
            precipitation_m,
            temperature_max_c: day.growth_weather.temperature_max_c,
            temperature_min_c: day.growth_weather.temperature_min_c,
            temperature_factor: environment.temperature_factor,
            standing_water_factor: environment.standing_water_factor,
            flat_water_factor: environment.flat_water_factor,
            environment: [
                environment.standing_environment,
                environment.flat_environment,
                environment.flat_environment,
                environment.flat_environment,
                environment.flat_environment,
            ],
            operations: transition.operations,
            pools_before: pools,
            pools_after: transition.pools,
            receivers,
        });
        pools = transition.pools;
    }
    let expected = openwepp_hillslope_orchestrator::project_material_history_v5(&genesis, &history)
        .map_err(|_| bad())?;
    if !v5_json_bits_eq(
        Some(&serde_json::to_value(expected).map_err(|_| bad())?),
        Some(&serde_json::Value::Object(material.clone())),
    ) {
        return Err(bad());
    }
    // Bind the current record's full immutable daily-final endpoint too.  This
    // prevents a valid material prefix from being attached to a foreign day.
    let current_parameters_before = v5_parameters(value.get("parameters_before").ok_or_else(bad)?)?;
    let current_parameters = v5_parameters(value.get("parameters_after").ok_or_else(bad)?)?;
    let current_material = history.last().ok_or_else(bad)?;
    if !same_native_parameters(
        &current_parameters_before,
        &current_material.event.parameters_before,
    ) || !same_native_parameters(
        &current_parameters,
        &current_material.event.parameters_after,
    ) {
        return Err(bad());
    }
    let initial_state = v5_decode_state(
        value.get("initial_state").ok_or_else(bad)?,
        &current_material.event.parameters_before,
    )?;
    if !same_native_state(&initial_state, &current_material.event.report.prestate) {
        return Err(bad());
    }
    let _ = v5_decode_state(
        value.get("final_state").ok_or_else(bad)?,
        &current_parameters,
    )?;
    Ok(())
}

fn same_native_state(
    left: &openwepp_hillslope_orchestrator::NativeGroundState,
    right: &openwepp_hillslope_orchestrator::NativeGroundState,
) -> bool {
    left.litter.total_water.as_kg_m2().to_bits() == right.litter.total_water.as_kg_m2().to_bits()
        && left.litter.capacity_state == right.litter.capacity_state
        && left.litter.liquid.as_kg_m2().to_bits() == right.litter.liquid.as_kg_m2().to_bits()
        && left.litter.ice.as_kg_m2().to_bits() == right.litter.ice.as_kg_m2().to_bits()
        && left.litter.enthalpy.as_j_m2().to_bits() == right.litter.enthalpy.as_j_m2().to_bits()
        && left.litter.temperature.as_kelvin().to_bits()
            == right.litter.temperature.as_kelvin().to_bits()
        && left.soil.len() == right.soil.len()
        && left.soil.iter().zip(&right.soil).all(|(left, right)| {
            left.total_water.as_kg_m2().to_bits() == right.total_water.as_kg_m2().to_bits()
                && left.enthalpy.as_j_m2().to_bits() == right.enthalpy.as_j_m2().to_bits()
                && left.temperature.as_kelvin().to_bits() == right.temperature.as_kelvin().to_bits()
        })
}

fn same_native_parameters(
    left: &openwepp_hillslope_orchestrator::NativeGroundParameters,
    right: &openwepp_hillslope_orchestrator::NativeGroundParameters,
) -> bool {
    left.litter_depth_m.to_bits() == right.litter_depth_m.to_bits()
        && left.litter_dry_density_kg_m3.to_bits() == right.litter_dry_density_kg_m3.to_bits()
        && left.litter_specific_heat_j_kg_k.to_bits() == right.litter_specific_heat_j_kg_k.to_bits()
        && [
            (&left.soil_depth_m, &right.soil_depth_m),
            (&left.soil_porosity, &right.soil_porosity),
            (
                &left.soil_solid_heat_capacity_j_m3_k,
                &right.soil_solid_heat_capacity_j_m3_k,
            ),
            (&left.soil_suction_m, &right.soil_suction_m),
            (&left.soil_b, &right.soil_b),
            (&left.soil_solid_k_w_m_k, &right.soil_solid_k_w_m_k),
            (&left.soil_dry_k_w_m_k, &right.soil_dry_k_w_m_k),
        ]
        .iter()
        .all(|(left, right)| {
            left.len() == right.len()
                && left
                    .iter()
                    .zip(right.iter())
                    .all(|(left, right)| left.to_bits() == right.to_bits())
        })
}

fn v5_decode_state(
    value: &serde_json::Value,
    parameters: &openwepp_hillslope_orchestrator::NativeGroundParameters,
) -> Result<openwepp_hillslope_orchestrator::NativeGroundState, NativeDayPublicationError> {
    v5_state(value, parameters)?;
    let bad = || NativeDayPublicationError::InvalidRequest("sink V5 material history readback");
    let litter = value
        .get("litter")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let number = |map: &serde_json::Map<String, serde_json::Value>, key| {
        map.get(key)
            .and_then(serde_json::Value::as_f64)
            .filter(|x| x.is_finite())
            .ok_or_else(bad)
    };
    let capacity_state = match litter
        .get("capacity_state")
        .and_then(serde_json::Value::as_str)
    {
        Some("Free") => openwepp_hillslope_orchestrator::NativeGroundCapacityState::Free,
        Some("CapacityActive") => {
            openwepp_hillslope_orchestrator::NativeGroundCapacityState::CapacityActive
        }
        _ => return Err(bad()),
    };
    let soil = value
        .get("soil")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?
        .iter()
        .map(|x| {
            let x = x.as_object().ok_or_else(bad)?;
            Ok(openwepp_hillslope_orchestrator::NativeGroundSoilLayer {
                total_water: AreaMass::try_new(number(x, "total_water_kg_m2")?)
                    .map_err(|_| bad())?,
                enthalpy: AreaEnergy::try_new(number(x, "enthalpy_j_m2")?).map_err(|_| bad())?,
                temperature: TemperatureKelvin::try_new(number(x, "temperature_k")?)
                    .map_err(|_| bad())?,
            })
        })
        .collect::<Result<Vec<_>, NativeDayPublicationError>>()?;
    Ok(openwepp_hillslope_orchestrator::NativeGroundState {
        litter: openwepp_hillslope_orchestrator::NativeGroundLitter {
            total_water: AreaMass::try_new(number(litter, "total_water_kg_m2")?)
                .map_err(|_| bad())?,
            capacity_state,
            liquid: AreaMass::try_new(number(litter, "liquid_kg_m2")?).map_err(|_| bad())?,
            ice: AreaMass::try_new(number(litter, "ice_kg_m2")?).map_err(|_| bad())?,
            enthalpy: AreaEnergy::try_new(number(litter, "enthalpy_j_m2")?).map_err(|_| bad())?,
            temperature: TemperatureKelvin::try_new(number(litter, "temperature_k")?)
                .map_err(|_| bad())?,
        },
        soil,
    })
}

/// Recomputes only source-owned pure biology and atmosphere.  It deliberately
/// has no frame, owner, seal, checkpoint, or hydraulic-plan entrypoint.
#[allow(
    clippy::too_many_lines,
    reason = "Pure source-to-wire verification keeps the complete ordered custody field comparisons together."
)]
fn validate_v5_biology_readback(
    value: &serde_json::Value,
    request: &NativeDayPublication<'_>,
    source: &crate::hillslope::supplied_native::SuppliedNativeGroundRunV3,
    day_index: usize,
    expected_lane: u64,
    imports: Option<&ConnectedImportContext>,
) -> Result<V5BiologyReadback, NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V5 biology readback");
    let vegetation = value
        .pointer("/vegetation")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let day = source.days.get(day_index).ok_or_else(bad)?;
    let receipt = crate::hillslope::supplied_native::initial_biology_receipt_v3_at_lane(
        source,
        u32::try_from(expected_lane).map_err(|_| bad())?,
    )
    .map_err(|_| bad())?;
    let prior_seed = if day_index == 0 {
        None
    } else {
        let prior_index = day_index.checked_sub(1).ok_or_else(bad)?;
        let prior_day = source.days.get(prior_index).ok_or_else(bad)?;
        if let Some(imports) = imports {
            Some(connected_previous_lane_witness(
                imports,
                source,
                prior_day.identity.day_ordinal,
            )?)
        } else {
            let base = request
                .native_daily
                .join(request.run_id.to_string())
                .join("lane-000");
            let stem = format!("day-{}", prior_day.identity.day_interval_id);
            let result = base.join(format!("{stem}.json"));
            let manifest = base.join(format!("{stem}.manifest.json"));
            let bytes = read_regular(&result)?;
            let prior_request = NativeDayPublication {
                native_daily: request.native_daily,
                run_id: request.run_id,
                day_ordinal: prior_day.identity.day_ordinal,
                day_interval_id: prior_day.identity.day_interval_id,
                utc_date: &prior_day.identity.utc_date,
                supplied_json_sha256: request.supplied_json_sha256,
                runfile_sha256: request.runfile_sha256,
                supplied_pointer: request.supplied_pointer,
                sink_bytes: &bytes,
                v4_parameters: None,
                v5_source: Some(source),
                v2_source: None,
            };
            validate_retry(&prior_request, &result, &manifest)?;
            Some(authenticated_v5_checkpoint_witness(
                &bytes,
                &sha256_hex(&bytes),
                &prior_request,
            )?)
        }
    };
    let initial = vegetation
        .get("initial_source")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    if initial.get("binding") != value.get("binding")
        || initial.get("date").and_then(serde_json::Value::as_str)
            != source.days.first().map(|x| x.identity.utc_date.as_str())
        || initial
            .get("management_sha256")
            .and_then(serde_json::Value::as_str)
            != Some(source.vegetated.management_sha256.as_str())
        || initial
            .get("management_ofe_index")
            .and_then(serde_json::Value::as_u64)
            != Some(u64::try_from(source.vegetated.management_ofe_index).map_err(|_| bad())?)
        || initial
            .get("management_crop_name")
            .and_then(serde_json::Value::as_str)
            != Some(day.pmet_atmosphere.management_crop_name.as_str())
        || !v5_bio_bits(initial.get("state"), receipt.state())
        || !same_bits(initial.get("water_stress"), receipt.water_stress())
    {
        return Err(bad());
    }
    let (prior_state, prior_ws) = match prior_seed {
        Some(ref predecessor) => {
            if predecessor.next_date != day.identity.utc_date {
                return Err(bad());
            }
            (predecessor.post_biology, predecessor.final_water_stress)
        }
        None => (*receipt.state(), receipt.water_stress()),
    };
    if !v5_bio_bits(vegetation.get("prior"), &prior_state)
        || !same_bits(vegetation.get("prior_water_stress"), prior_ws)
    {
        return Err(bad());
    }
    let published_weather = vegetation
        .get("weather")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    if !same_bits(
        published_weather.get("temperature_max_c"),
        day.growth_weather.temperature_max_c,
    ) || !same_bits(
        published_weather.get("temperature_min_c"),
        day.growth_weather.temperature_min_c,
    ) || !same_bits(
        published_weather.get("radiation_mj_m2"),
        day.growth_weather.radiation_mj_m2,
    ) || published_weather
        .get("monthly_temperature_max_c")
        .and_then(serde_json::Value::as_array)
        .is_none_or(|x| {
            x.len() != 12
                || x.iter()
                    .zip(day.growth_weather.monthly_temperature_max_c)
                    .any(|(x, expected)| !same_bits(Some(x), expected))
        })
        || published_weather
            .get("monthly_temperature_min_c")
            .and_then(serde_json::Value::as_array)
            .is_none_or(|x| {
                x.len() != 12
                    || x.iter()
                        .zip(day.growth_weather.monthly_temperature_min_c)
                        .any(|(x, expected)| !same_bits(Some(x), expected))
            })
    {
        return Err(bad());
    }
    let weather =
        openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeAnnualGrowthWeather {
            calendar_date: day.identity.utc_date.clone(),
            day_index,
            source_year: crate::hillslope::supplied_native::v3_source_year(
                &source.days[0].identity.utc_date,
                &day.identity.utc_date,
            )
            .map_err(|_| bad())?,
            runtime_day_of_year: crate::hillslope::supplied_native::calendar(
                &day.identity.utc_date,
            )
            .map_err(|_| bad())?
            .julian_day,
            temperature_max_c: day.growth_weather.temperature_max_c,
            temperature_min_c: day.growth_weather.temperature_min_c,
            radiation_mj_m2: day.growth_weather.radiation_mj_m2,
            monthly_temperature_max_c: day.growth_weather.monthly_temperature_max_c,
            monthly_temperature_min_c: day.growth_weather.monthly_temperature_min_c,
            soil_depth_m: source.hydraulics.subsurface.soil_depth_m,
            pmet_source: Some(
                crate::hillslope::supplied_native::v3_pmet_source(&day.pmet_atmosphere)
                    .map_err(|_| bad())?,
            ),
        };
    let inputs = receipt
        .annual_growth_inputs(prior_state, prior_ws, &weather)
        .map_err(|_| bad())?;
    let pltol = inputs.plant_tolerance;
    let biology = inputs.compute_annual_biology().map_err(|_| bad())?;
    let post = biology.state_after();
    if !v5_bio_bits(vegetation.get("post"), &post)
        || !same_bits(vegetation.get("par_mj_m2"), biology.par())
        || !same_bits(
            vegetation.get("potential_biomass_increment_kg_m2"),
            biology.daily_biomass_increment_kg_m2(),
        )
        || !same_bits(
            vegetation.get("actual_biomass_delta_kg_m2"),
            post.live_biomass_kg_m2 - prior_state.live_biomass_kg_m2,
        )
        || !same_bits(
            vegetation.get("temperature_stress"),
            biology.temperature_stress(),
        )
        || !same_bits(
            vegetation.get("growth_regulator"),
            biology.regulation_factor(),
        )
        || !same_bits(vegetation.get("senescence_kg_m2"), 0.0)
    {
        return Err(bad());
    }
    let p = weather.pmet_source.as_ref().ok_or_else(bad)?;
    let atmospheric = openwepp_hillslope_orchestrator::derive_pmet_atmospheric(
        weather.runtime_day_of_year,
        weather.radiation_mj_m2 / 0.04184,
        p.wind10m_m_s,
        p.dew_point_c,
        weather.temperature_max_c,
        weather.temperature_min_c,
        p.latitude_degrees,
        p.elevation_m,
        p.kcb,
        post.canopy_height_m,
        post.leaf_area_index,
        post.root_depth_m,
        None,
    )
    .map_err(|_| bad())?;
    let pmet = vegetation
        .get("pmet")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    if pmet
        .get("source")
        .and_then(serde_json::Value::as_object)
        .is_none_or(|x| {
            x.get("sidecar_sha256").and_then(serde_json::Value::as_str)
                != Some(p.sidecar_sha256.as_str())
                || x.get("sidecar_utf8").and_then(serde_json::Value::as_str)
                    != Some(p.sidecar_utf8.as_str())
                || !same_bits(x.get("latitude_degrees"), p.latitude_degrees)
                || !same_bits(x.get("elevation_m"), p.elevation_m)
                || !same_bits(x.get("dew_point_c"), p.dew_point_c)
                || !same_bits(x.get("wind10m_m_s"), p.wind10m_m_s)
                || x.get("management_crop_name")
                    .and_then(serde_json::Value::as_str)
                    != Some(p.management_crop_name.as_str())
                || x.get("sidecar_crop_key")
                    .and_then(serde_json::Value::as_str)
                    != Some(p.sidecar_crop_key.as_str())
                || x.get("provenance")
                    .and_then(serde_json::Value::as_object)
                    .is_none_or(|provenance| {
                        provenance
                            .get("producer_id")
                            .and_then(serde_json::Value::as_str)
                            != Some(p.provenance_producer_id.as_str())
                            || provenance
                                .get("source_uri")
                                .and_then(serde_json::Value::as_str)
                                != Some(p.provenance_source_uri.as_str())
                            || provenance.get("method").and_then(serde_json::Value::as_str)
                                != Some(p.provenance_method.as_str())
                            || provenance.get("assumptions")
                                != Some(&serde_json::json!(p.provenance_assumptions))
                    })
        })
        || pmet.get("witness_id").and_then(serde_json::Value::as_str)
            != Some(format!("v3-sidecar:{}", p.sidecar_sha256).as_str())
        || pmet.get("line_index").and_then(serde_json::Value::as_u64)
            != Some(u64::from(p.line_index))
        || pmet.get("source_label").and_then(serde_json::Value::as_str)
            != Some(p.source_label.as_str())
        || !same_bits(pmet.get("source_kcb"), p.kcb)
        || !same_bits(pmet.get("source_rawp"), p.rawp)
        || !same_bits(pmet.get("radiation_ly"), weather.radiation_mj_m2 / 0.04184)
        || !same_bits(pmet.get("radpot_ly"), atmospheric.radpot_ly)
        || !same_bits(pmet.get("pressure_kpa"), atmospheric.pressure_kpa)
        || !same_bits(
            pmet.get("vapor_pressure_kpa"),
            atmospheric.vapor_pressure_kpa,
        )
        || !same_bits(
            pmet.get("relative_humidity_pct"),
            atmospheric.relative_humidity_pct,
        )
        || !same_bits(
            pmet.get("reference_wind_m_s"),
            atmospheric.reference_wind_m_s,
        )
        || !same_bits(pmet.get("eto_mm_day"), atmospheric.eto_mm_day)
        || !same_bits(pmet.get("kcb_adjusted"), atmospheric.kcb_adjusted)
        || !same_bits(pmet.get("management_pltol"), pltol)
    {
        return Err(bad());
    }
    let seed = value
        .pointer("/next_day_seed")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    if !v5_bio_bits(seed.get("state"), &post)
        || seed.get("water_stress") != vegetation.get("final_water_stress")
        || seed.get("next_date").and_then(serde_json::Value::as_str)
            != crate::hillslope::supplied_native::v3_next_date(&day.identity.utc_date).as_deref()
    {
        return Err(bad());
    }
    Ok(V5BiologyReadback {
        post,
        pltol,
        eto_mm_day: atmospheric.eto_mm_day,
        kcb_adjusted: atmospheric.kcb_adjusted,
        rawp: p.rawp,
    })
}

fn same_bits(value: Option<&serde_json::Value>, expected: f64) -> bool {
    value
        .and_then(serde_json::Value::as_f64)
        .is_some_and(|actual| actual.to_bits() == expected.to_bits())
}

fn v5_bio_bits(
    value: Option<&serde_json::Value>,
    expected: &openwepp_hillslope_orchestrator::DirectGrowthStateSurface,
) -> bool {
    let Some(value) = value.and_then(serde_json::Value::as_object) else {
        return false;
    };
    [
        ("sumgdd", expected.sumgdd),
        ("live_biomass_kg_m2", expected.live_biomass_kg_m2),
        (
            "interception_live_biomass_kg_m2",
            expected.interception_live_biomass_kg_m2,
        ),
        ("canopy_height_m", expected.canopy_height_m),
        ("canopy_cover_fraction", expected.canopy_cover_fraction),
        ("leaf_area_index", expected.leaf_area_index),
        ("root_mass_kg_m2", expected.root_mass_kg_m2),
        ("root_depth_m", expected.root_depth_m),
        ("harvest_index", expected.harvest_index),
    ]
    .into_iter()
    .all(|(key, expected)| same_bits(value.get(key), expected))
}

/// V5 owns a native 24-hour audit directly (rather than V3's snow-clock
/// container).  Re-admission still closes every inherited accounting object,
/// receipt association, hourly identity, and state chronology.
#[allow(clippy::too_many_lines, clippy::items_after_statements)] // Ordered native accounting reconstruction.
fn validate_v5_native_accounting(
    value: &serde_json::Value,
    day_ordinal: u64,
    imports: Option<&ConnectedImportContext>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V5 native accounting");
    let diagnostics = value
        .get("diagnostics")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    v3_wire_exact_object(diagnostics, V3_DIAGNOSTICS_FIELDS).map_err(|_| bad())?;
    let authoritative = value
        .get("authoritative")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    const V5_AUTH: &[&str] = &[
        "external_egress_energy_j_m2",
        "external_egress_mass_kg_m2",
        "external_ingress_energy_j_m2",
        "external_ingress_mass_kg_m2",
        "floor_drain_energy_out_j_m2",
        "floor_drain_mass_out_kg_m2",
        "ice_energy_in_j_m2",
        "ice_energy_out_j_m2",
        "internal_credit_energy_j_m2",
        "internal_credit_mass_kg_m2",
        "internal_debit_energy_j_m2",
        "internal_debit_mass_kg_m2",
        "liquid_energy_in_j_m2",
        "liquid_energy_out_j_m2",
        "material_product_enthalpy_out_j_m2",
        "plant_export_energy_credit_j_m2",
        "plant_export_energy_debit_j_m2",
        "plant_export_mass_credit_kg_m2",
        "plant_export_mass_debit_kg_m2",
        "q_lw_j_m2",
        "q_sw_j_m2",
        "rain_energy_in_j_m2",
        "rain_mass_in_kg_m2",
        "sensible_j_m2",
        "vapor_ice_mass_in_kg_m2",
        "vapor_ice_mass_out_kg_m2",
        "vapor_liquid_mass_in_kg_m2",
        "vapor_liquid_mass_out_kg_m2",
    ];
    v3_wire_exact_object(authoritative, V5_AUTH).map_err(|_| bad())?;
    v3_wire_exact_object(
        value
            .get("residuals")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?,
        V3_RESIDUAL_FIELDS,
    )
    .map_err(|_| bad())?;
    let requests = value
        .get("requests")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let receipts = value
        .get("rain_receipts")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let hours = diagnostics
        .get("hourly")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let partitions = diagnostics
        .get("wb14_partitions")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if [
        requests.len(),
        receipts.len(),
        hours.len(),
        partitions.len(),
    ]
    .iter()
    .any(|n| *n != 24)
    {
        return Err(bad());
    }
    let before = v5_parameters(value.get("parameters_before").ok_or_else(bad)?)?;
    let after = v5_parameters(value.get("parameters_after").ok_or_else(bad)?)?;
    v5_state(value.get("initial_state").ok_or_else(bad)?, &before)?;
    v5_state(value.get("final_state").ok_or_else(bad)?, &after)?;
    let material_index = usize::try_from(day_ordinal).map_err(|_| bad())?;
    let mut prior = value
        .get("material")
        .and_then(|x| x.get("days"))
        .and_then(serde_json::Value::as_array)
        .and_then(|days| days.get(material_index))
        .and_then(|day| day.get("post_native"))
        .ok_or_else(bad)?;
    v5_state(prior, &after)?;
    for hour_index in 0..24 {
        let request = requests[hour_index].as_object().ok_or_else(bad)?;
        let receipt = receipts[hour_index].as_object().ok_or_else(bad)?;
        let hour = hours[hour_index].as_object().ok_or_else(bad)?;
        let partition = partitions[hour_index].as_object().ok_or_else(bad)?;
        v3_wire_exact_object(hour, V3_HOUR_FIELDS).map_err(|_| bad())?;
        v3_wire_exact_object(
            hour.get("ledger")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?,
            V3_LEDGER_FIELDS,
        )
        .map_err(|_| bad())?;
        v3_wire_exact_object(partition, V3_PARTITION_FIELDS).map_err(|_| bad())?;
        let ordinal = u64::try_from(hour_index).map_err(|_| bad())?;
        let interval = request
            .get("interval_id")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(bad)?;
        if hour.get("hour_ordinal").and_then(serde_json::Value::as_u64) != Some(ordinal)
            || receipt
                .get("hour_ordinal")
                .and_then(serde_json::Value::as_u64)
                != Some(ordinal)
            || partition
                .get("hour_ordinal")
                .and_then(serde_json::Value::as_u64)
                != Some(ordinal)
            || hour.get("interval_id").and_then(serde_json::Value::as_u64) != Some(interval)
            || receipt
                .get("interval_id")
                .and_then(serde_json::Value::as_u64)
                != Some(interval)
            || hour.get("receipt_id") != receipt.get("receipt_id")
            || !v5_json_bits_eq(hour.get("pre_state"), Some(prior))
            || hour.get("ledger").and_then(|x| x.get("rain_mass_in_kg_m2"))
                != receipt.get("mass_kg_m2")
            || hour
                .get("ledger")
                .and_then(|x| x.get("rain_energy_in_j_m2"))
                != receipt.get("enthalpy_j_m2")
        {
            return Err(bad());
        }
        // The retained material event owns the first pre-hour state and its
        // geometry/thermal update is already reflected in every hourly phase.
        v5_state(hour.get("post_state").ok_or_else(bad)?, &after)?;
        validate_v5_edges(
            hour.get("edges").ok_or_else(bad)?,
            before.soil_depth_m.len(),
            hour_index,
        )?;
        validate_v5_hour_transport(hour, before.soil_depth_m.len())?;
        prior = hour.get("post_state").ok_or_else(bad)?;
    }
    if !v5_json_bits_eq(Some(prior), value.get("final_state")) {
        return Err(bad());
    }
    validate_v5_plant_readback(value, before.soil_depth_m.len())?;
    validate_v5_numeric_accounting(value, imports)?;
    Ok(())
}

/// NG005 local bounds retain every gross operand and fail on arithmetic overflow.
/// This predicate is independent of the thermal/transport stage being checked.
fn native_local_balance_is_closed(residual: f64, operands: &[f64], absolute: f64) -> bool {
    let scale = operands.iter().map(|value| value.abs()).sum::<f64>();
    residual.is_finite()
        && operands.iter().all(|value| value.is_finite())
        && scale.is_finite()
        && residual.abs() <= absolute + 1e-8 * scale
}

#[allow(clippy::too_many_lines)] // Per-hour closed transport grammar and reconstruction.
fn validate_v5_hour_transport(
    hour: &serde_json::Map<String, serde_json::Value>,
    layers: usize,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V5 native accounting");
    let number = |object: &serde_json::Map<String, serde_json::Value>, key: &str| {
        object
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .filter(|number| number.is_finite())
            .ok_or_else(bad)
    };
    let ledger = hour
        .get("ledger")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    if number(hour, "snow_contact_out_j_m2")? != 0. {
        return Err(bad());
    }
    for key in [
        "liquid_in_kg_m2",
        "liquid_out_kg_m2",
        "ice_in_kg_m2",
        "ice_out_kg_m2",
        "rain_mass_in_kg_m2",
        "drain_mass_out_kg_m2",
        "litter_melt_kg_m2",
        "litter_freeze_kg_m2",
    ] {
        if number(ledger, key)? < 0. {
            return Err(bad());
        }
    }
    let arrays = |key: &str| {
        hour.get(key)
            .and_then(serde_json::Value::as_array)
            .filter(|items| {
                items.len() == layers
                    && items.iter().all(|item| {
                        item.as_f64()
                            .is_some_and(|number| number.is_finite() && number >= 0.)
                    })
            })
            .ok_or_else(bad)
    };
    let melt = arrays("soil_melt_kg_m2")?;
    let freeze = arrays("soil_freeze_kg_m2")?;
    let transport_melt = arrays("transport_soil_melt_kg_m2")?;
    let transport_freeze = arrays("transport_soil_freeze_kg_m2")?;
    for key in [
        "internal_owner_debits_j_m2",
        "internal_receiver_credits_j_m2",
    ] {
        let expected = layers.checked_sub(1).ok_or_else(bad)?;
        if hour
            .get(key)
            .and_then(serde_json::Value::as_array)
            .is_none_or(|items| {
                items.len() != expected
                    || items
                        .iter()
                        .any(|item| item.as_f64().is_none_or(|number| !number.is_finite()))
            })
        {
            return Err(bad());
        }
    }
    let pre = hour
        .get("pre_state")
        .and_then(|state| state.get("soil"))
        .and_then(serde_json::Value::as_array)
        .filter(|soil| soil.len() == layers)
        .ok_or_else(bad)?;
    let post = hour
        .get("post_state")
        .and_then(|state| state.get("soil"))
        .and_then(serde_json::Value::as_array)
        .filter(|soil| soil.len() == layers)
        .ok_or_else(bad)?;
    let litter_pre = hour
        .get("pre_state")
        .and_then(|state| state.get("litter"))
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let litter_post = hour
        .get("post_state")
        .and_then(|state| state.get("litter"))
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let mass_ok =
        |residual: f64, operands: &[f64]| native_local_balance_is_closed(residual, operands, 1e-9);
    let energy_ok =
        |residual: f64, operands: &[f64]| native_local_balance_is_closed(residual, operands, 1e-6);
    let lm = number(litter_post, "total_water_kg_m2")?
        - number(litter_pre, "total_water_kg_m2")?
        - number(ledger, "liquid_in_kg_m2")?
        - number(ledger, "rain_mass_in_kg_m2")?
        - number(ledger, "ice_in_kg_m2")?
        + number(ledger, "liquid_out_kg_m2")?
        + number(ledger, "ice_out_kg_m2")?
        + number(ledger, "drain_mass_out_kg_m2")?;
    let lw = number(litter_post, "liquid_kg_m2")?
        - number(litter_pre, "liquid_kg_m2")?
        - number(ledger, "liquid_in_kg_m2")?
        - number(ledger, "rain_mass_in_kg_m2")?
        + number(ledger, "liquid_out_kg_m2")?
        + number(ledger, "drain_mass_out_kg_m2")?
        - number(ledger, "litter_melt_kg_m2")?
        + number(ledger, "litter_freeze_kg_m2")?;
    let li = number(litter_post, "ice_kg_m2")?
        - number(litter_pre, "ice_kg_m2")?
        - number(ledger, "ice_in_kg_m2")?
        + number(ledger, "ice_out_kg_m2")?
        + number(ledger, "litter_melt_kg_m2")?
        - number(ledger, "litter_freeze_kg_m2")?;
    let lh = number(litter_post, "enthalpy_j_m2")?
        - number(litter_pre, "enthalpy_j_m2")?
        - number(ledger, "q_sw_j_m2")?
        - number(ledger, "q_lw_j_m2")?
        + number(ledger, "sensible_j_m2")?
        + number(hour, "top_litter_debit_j_m2")?
        - number(ledger, "liquid_energy_in_j_m2")?
        - number(ledger, "rain_energy_in_j_m2")?
        + number(ledger, "liquid_energy_out_j_m2")?
        - number(ledger, "ice_energy_in_j_m2")?
        + number(ledger, "ice_energy_out_j_m2")?
        + number(ledger, "drain_energy_out_j_m2")?;
    if !mass_ok(
        lm,
        &[
            number(litter_post, "total_water_kg_m2")?,
            number(litter_pre, "total_water_kg_m2")?,
            number(ledger, "liquid_in_kg_m2")?,
            number(ledger, "rain_mass_in_kg_m2")?,
            number(ledger, "ice_in_kg_m2")?,
            number(ledger, "liquid_out_kg_m2")?,
            number(ledger, "ice_out_kg_m2")?,
            number(ledger, "drain_mass_out_kg_m2")?,
        ],
    ) || !mass_ok(
        lw,
        &[
            number(litter_post, "liquid_kg_m2")?,
            number(litter_pre, "liquid_kg_m2")?,
            number(ledger, "liquid_in_kg_m2")?,
            number(ledger, "rain_mass_in_kg_m2")?,
            number(ledger, "liquid_out_kg_m2")?,
            number(ledger, "drain_mass_out_kg_m2")?,
            number(ledger, "litter_melt_kg_m2")?,
            number(ledger, "litter_freeze_kg_m2")?,
        ],
    ) || !mass_ok(
        li,
        &[
            number(litter_post, "ice_kg_m2")?,
            number(litter_pre, "ice_kg_m2")?,
            number(ledger, "ice_in_kg_m2")?,
            number(ledger, "ice_out_kg_m2")?,
            number(ledger, "litter_melt_kg_m2")?,
            number(ledger, "litter_freeze_kg_m2")?,
        ],
    ) || !energy_ok(
        lh,
        &[
            number(litter_post, "enthalpy_j_m2")?,
            number(litter_pre, "enthalpy_j_m2")?,
            number(ledger, "q_sw_j_m2")?,
            number(ledger, "q_lw_j_m2")?,
            number(ledger, "sensible_j_m2")?,
            number(hour, "top_litter_debit_j_m2")?,
            number(ledger, "liquid_energy_in_j_m2")?,
            number(ledger, "rain_energy_in_j_m2")?,
            number(ledger, "liquid_energy_out_j_m2")?,
            number(ledger, "ice_energy_in_j_m2")?,
            number(ledger, "ice_energy_out_j_m2")?,
            number(ledger, "drain_energy_out_j_m2")?,
        ],
    ) || !energy_ok(
        number(hour, "top_litter_debit_j_m2")? + number(hour, "top_soil_credit_j_m2")?,
        &[
            number(hour, "top_litter_debit_j_m2")?,
            number(hour, "top_soil_credit_j_m2")?,
        ],
    ) {
        return Err(bad());
    }
    let mut bridge = vec![[0.; 4]; layers];
    // Preserve gross operands separately: opposing packets may cancel in bridge.
    let mut gross_bridge = vec![[0.; 4]; layers];
    for edge in hour
        .get("edges")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?
    {
        let edge = edge.as_object().ok_or_else(bad)?;
        let mass = number(edge, "mass_kg_m2")?;
        let energy = number(edge, "enthalpy_j_m2")?;
        let apply = |index: usize, sign: f64, bridge: &mut [[f64; 4]], gross: &mut [[f64; 4]]| {
            bridge[index][0] += sign * mass;
            bridge[index][1] += sign * mass;
            bridge[index][3] += sign * energy;
            gross[index][0] += mass.abs();
            gross[index][1] += mass.abs();
            gross[index][3] += energy.abs();
        };
        match edge.get("kind").and_then(serde_json::Value::as_str) {
            Some("external_ingress") => apply(
                usize::try_from(
                    edge.get("receiver_layer")
                        .and_then(serde_json::Value::as_u64)
                        .ok_or_else(bad)?,
                )
                .map_err(|_| bad())?,
                1.,
                &mut bridge,
                &mut gross_bridge,
            ),
            Some("external_egress") => apply(
                usize::try_from(
                    edge.get("donor_layer")
                        .and_then(serde_json::Value::as_u64)
                        .ok_or_else(bad)?,
                )
                .map_err(|_| bad())?,
                -1.,
                &mut bridge,
                &mut gross_bridge,
            ),
            Some("internal") => {
                apply(
                    usize::try_from(
                        edge.get("donor_layer")
                            .and_then(serde_json::Value::as_u64)
                            .ok_or_else(bad)?,
                    )
                    .map_err(|_| bad())?,
                    -1.,
                    &mut bridge,
                    &mut gross_bridge,
                );
                apply(
                    usize::try_from(
                        edge.get("receiver_layer")
                            .and_then(serde_json::Value::as_u64)
                            .ok_or_else(bad)?,
                    )
                    .map_err(|_| bad())?,
                    1.,
                    &mut bridge,
                    &mut gross_bridge,
                );
            }
            _ => return Err(bad()),
        }
    }
    for index in 0..layers {
        let pre = pre[index].as_object().ok_or_else(bad)?;
        let post = post[index].as_object().ok_or_else(bad)?;
        let thermal_melt = melt[index].as_f64().ok_or_else(bad)?;
        let thermal_freeze = freeze[index].as_f64().ok_or_else(bad)?;
        let transport_melt = transport_melt[index].as_f64().ok_or_else(bad)?;
        let transport_freeze = transport_freeze[index].as_f64().ok_or_else(bad)?;
        let credit = if index == 0 {
            number(hour, "top_soil_credit_j_m2")?
        } else {
            hour.get("internal_receiver_credits_j_m2")
                .and_then(serde_json::Value::as_array)
                .and_then(|items| items.get(index - 1))
                .and_then(serde_json::Value::as_f64)
                .ok_or_else(bad)?
        };
        let debit = if index + 1 < layers {
            hour.get("internal_owner_debits_j_m2")
                .and_then(serde_json::Value::as_array)
                .and_then(|items| items.get(index))
                .and_then(serde_json::Value::as_f64)
                .ok_or_else(bad)?
        } else {
            0.
        };
        let mass_ok = |residual: f64, operands: &[f64]| {
            native_local_balance_is_closed(residual, operands, 1e-9)
        };
        let energy_ok = |residual: f64, operands: &[f64]| {
            native_local_balance_is_closed(residual, operands, 1e-6)
        };
        let total_pre = number(pre, "total_water_kg_m2")?;
        let total_post = number(post, "total_water_kg_m2")?;
        let liquid_pre = number(pre, "liquid_kg_m2")?;
        let liquid_post = number(post, "liquid_kg_m2")?;
        let ice_pre = number(pre, "ice_kg_m2")?;
        let ice_post = number(post, "ice_kg_m2")?;
        let energy_pre = number(pre, "enthalpy_j_m2")?;
        let energy_post = number(post, "enthalpy_j_m2")?;
        if !mass_ok(
            total_post - total_pre - bridge[index][0],
            &[total_post, total_pre, gross_bridge[index][0]],
        ) || !mass_ok(
            liquid_post - liquid_pre - bridge[index][1] - thermal_melt + thermal_freeze
                - transport_melt
                + transport_freeze,
            &[
                liquid_post,
                liquid_pre,
                gross_bridge[index][1],
                thermal_melt,
                thermal_freeze,
                transport_melt,
                transport_freeze,
            ],
        ) || !mass_ok(
            ice_post - ice_pre + thermal_melt - thermal_freeze + transport_melt - transport_freeze,
            &[
                ice_post,
                ice_pre,
                thermal_melt,
                thermal_freeze,
                transport_melt,
                transport_freeze,
            ],
        ) || !energy_ok(
            energy_post - energy_pre + credit + debit - bridge[index][3],
            &[
                energy_post,
                energy_pre,
                credit,
                debit,
                gross_bridge[index][3],
            ],
        ) {
            return Err(bad());
        }
    }
    let owners = hour
        .get("internal_owner_debits_j_m2")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let receivers = hour
        .get("internal_receiver_credits_j_m2")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    for (owner, receiver) in owners.iter().zip(receivers) {
        let owner = owner.as_f64().ok_or_else(bad)?;
        let receiver = receiver.as_f64().ok_or_else(bad)?;
        if !energy_ok(owner + receiver, &[owner, receiver]) {
            return Err(bad());
        }
    }
    Ok(())
}

#[allow(clippy::too_many_lines)] // Plant-edge/uptake correspondence matrix.
fn validate_v5_plant_readback(
    value: &serde_json::Value,
    layers: usize,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V5 native accounting");
    let uptake = value
        .get("vegetation")
        .and_then(|vegetation| vegetation.get("uptake"))
        .and_then(serde_json::Value::as_array)
        .filter(|uptake| uptake.len() == layers)
        .ok_or_else(bad)?;
    let hours = value
        .get("diagnostics")
        .and_then(|diagnostics| diagnostics.get("hourly"))
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let edges = hours
        .get(23)
        .and_then(|hour| hour.get("edges"))
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let mut credits = [0.; 2];
    let mut actual_transpiration_m = 0.;
    for (index, row) in uptake.iter().enumerate() {
        let row = row.as_object().ok_or_else(bad)?;
        let actual = row
            .get("actual_uptake_m")
            .and_then(serde_json::Value::as_f64)
            .filter(|number| number.is_finite() && *number >= 0.)
            .ok_or_else(bad)?;
        actual_transpiration_m += actual;
        if row.get("layer_index").and_then(serde_json::Value::as_u64) != u64::try_from(index).ok()
            || row.get("donor_id").and_then(serde_json::Value::as_str)
                != Some(&format!("soil-layer:{index}"))
            || row.get("receiver_id").and_then(serde_json::Value::as_str)
                != Some("native-hydraulic-Plant")
        {
            return Err(bad());
        }
        let found = edges
            .iter()
            .filter(|edge| {
                edge.get("kind").and_then(serde_json::Value::as_str) == Some("external_egress")
                    && edge.get("sink").and_then(serde_json::Value::as_str) == Some("Plant")
                    && edge.get("donor_layer").and_then(serde_json::Value::as_u64)
                        == u64::try_from(index).ok()
            })
            .collect::<Vec<_>>();
        if actual == 0. {
            if actual.to_bits() != 0.0_f64.to_bits()
                || !found.is_empty()
                || row
                    .get("plant_enthalpy_j_m2")
                    .and_then(serde_json::Value::as_f64)
                    .is_none_or(|value| value.to_bits() != 0f64.to_bits())
            {
                return Err(bad());
            }
            continue;
        }
        if found.len() != 1 {
            return Err(bad());
        }
        let edge = found[0].as_object().ok_or_else(bad)?;
        let mass = edge
            .get("mass_kg_m2")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(bad)?;
        let enthalpy = edge
            .get("enthalpy_j_m2")
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(bad)?;
        if mass.to_bits() != (actual * 1000.).to_bits()
            || row
                .get("plant_enthalpy_j_m2")
                .and_then(serde_json::Value::as_f64)
                .is_none_or(|value| value.to_bits() != enthalpy.to_bits())
        {
            return Err(bad());
        }
        credits[0] += mass;
        credits[1] += enthalpy;
    }
    let auth = value
        .get("authoritative")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let pmet_actual = value
        .get("vegetation")
        .and_then(|vegetation| vegetation.get("pmet"))
        .and_then(|pmet| pmet.get("actual_transpiration_m"))
        .and_then(serde_json::Value::as_f64)
        .filter(|number| number.is_finite())
        .ok_or_else(bad)?;
    if actual_transpiration_m.to_bits() != pmet_actual.to_bits() {
        return Err(bad());
    }
    for (key, credit) in [
        ("plant_export_mass_credit_kg_m2", credits[0]),
        ("plant_export_energy_credit_j_m2", credits[1]),
    ] {
        if auth
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .is_none_or(|value| value.to_bits() != credit.to_bits())
        {
            return Err(bad());
        }
    }
    Ok(())
}

/// JSON's `Value` equality deliberately treats `-0.0 == 0.0`.  Published
/// state and receipt custody is binary64 custody, so every number joins by
/// bits while objects/arrays retain their closed-order-independent shape.
pub(crate) fn v5_json_bits_eq(
    left: Option<&serde_json::Value>,
    right: Option<&serde_json::Value>,
) -> bool {
    match (left, right) {
        (Some(serde_json::Value::Number(left)), Some(serde_json::Value::Number(right))) => left
            .as_f64()
            .zip(right.as_f64())
            .is_some_and(|(left, right)| left.to_bits() == right.to_bits()),
        (Some(serde_json::Value::Array(left)), Some(serde_json::Value::Array(right))) => {
            left.len() == right.len()
                && left
                    .iter()
                    .zip(right)
                    .all(|(left, right)| v5_json_bits_eq(Some(left), Some(right)))
        }
        (Some(serde_json::Value::Object(left)), Some(serde_json::Value::Object(right))) => {
            left.len() == right.len()
                && left
                    .iter()
                    .all(|(key, value)| v5_json_bits_eq(Some(value), right.get(key)))
        }
        (left, right) => left == right,
    }
}

/// Reconstruct the V5 public accounting from its retained hourly receipts.
/// This is intentionally a readback fold: it neither replays the hydraulic
/// solver nor invents an alternate tolerance/physics path.
#[allow(clippy::too_many_lines)] // Exact retained numeric accounting fold.
fn validate_v5_numeric_accounting(
    value: &serde_json::Value,
    imports: Option<&ConnectedImportContext>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V5 native accounting");
    let diagnostics = value
        .get("diagnostics")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let hours = diagnostics
        .get("hourly")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let partitions = diagnostics
        .get("wb14_partitions")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let auth = value
        .get("authoritative")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let residuals = value
        .get("residuals")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let number = |object: &serde_json::Map<String, serde_json::Value>, key: &str| {
        object
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .filter(|number| number.is_finite())
            .ok_or_else(bad)
    };
    let mut ledger_totals = std::collections::BTreeMap::<&str, f64>::new();
    for key in V5_LEDGER_AUTH_KEYS {
        ledger_totals.insert(*key, 0.);
    }
    let mut edge_totals = [0.; 8]; // ingress M/H, egress M/H, internal debit M/H, internal credit M/H
    let mut plant_debit = [0.; 2];
    let mut melt = 0.;
    let mut freeze = 0.;
    let mut vapor_in = 0.;
    let mut vapor_out = 0.;
    let mut top_conductive = 0.;
    let mut internal_conductive = 0.;
    let mut snow_contact = 0.;
    let mut scale = [0.; 4];
    for (hour_index, (hour, partition)) in hours.iter().zip(partitions).enumerate() {
        let hour = hour.as_object().ok_or_else(bad)?;
        let ledger = hour
            .get("ledger")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        let partition = partition.as_object().ok_or_else(bad)?;
        let (runon_mass, runon_energy) = imports.map_or((0.0, 0.0), |context| {
            context.hours[hour_index]
                .iter()
                .fold((0.0, 0.0), |(mass, energy), receipt| {
                    (mass + receipt.mass_kg_m2, energy + receipt.enthalpy_j_m2)
                })
        });
        for (ledger_key, auth_key) in V5_LEDGER_AUTH_MAP {
            *ledger_totals.get_mut(auth_key).ok_or_else(bad)? += number(ledger, ledger_key)?;
        }
        let vapor_energy_in = number(ledger, "vapor_energy_in_j_m2")?;
        let vapor_energy_out = number(ledger, "vapor_energy_out_j_m2")?;
        if (vapor_energy_in
            - number(ledger, "liquid_energy_in_j_m2")?
            - number(ledger, "ice_energy_in_j_m2")?)
        .abs()
            > 1e-6
            || (vapor_energy_out
                - number(ledger, "liquid_energy_out_j_m2")?
                - number(ledger, "ice_energy_out_j_m2")?)
            .abs()
                > 1e-6
        {
            return Err(bad());
        }
        vapor_in += vapor_energy_in;
        vapor_out += vapor_energy_out;
        for (axis, unit, drain, tolerance) in [
            (0usize, "kg_m2", "drain_mass_out_kg_m2", 1e-9),
            (1usize, "j_m2", "drain_energy_out_j_m2", 1e-6),
        ] {
            let ingress = number(partition, &format!("ingress_{unit}"))?;
            let infiltration = number(partition, &format!("infiltration_{unit}"))?;
            let retention = number(partition, &format!("retention_{unit}"))?;
            let runoff = number(partition, &format!("runoff_{unit}"))?;
            if (ingress - infiltration - retention).abs()
                > tolerance + 1e-8 * (ingress.abs() + infiltration.abs() + retention.abs())
                || (number(ledger, drain)? + if axis == 0 { runon_mass } else { runon_energy }
                    - ingress
                    - runoff)
                    .abs()
                    > tolerance
                        + 1e-8
                            * (number(ledger, drain)?.abs()
                                + if axis == 0 {
                                    runon_mass.abs()
                                } else {
                                    runon_energy.abs()
                                }
                                + ingress.abs()
                                + runoff.abs())
            {
                return Err(bad());
            }
            if axis == 0
                && [ingress, infiltration, retention, runoff]
                    .iter()
                    .any(|number| *number < 0.)
            {
                return Err(bad());
            }
        }
        scale[0] += [
            "liquid_in_kg_m2",
            "liquid_out_kg_m2",
            "ice_in_kg_m2",
            "ice_out_kg_m2",
            "rain_mass_in_kg_m2",
            "drain_mass_out_kg_m2",
        ]
        .iter()
        .map(|key| number(ledger, key).map(f64::abs))
        .collect::<Result<Vec<_>, _>>()?
        .iter()
        .sum::<f64>();
        scale[1] += [
            "liquid_in_kg_m2",
            "liquid_out_kg_m2",
            "rain_mass_in_kg_m2",
            "drain_mass_out_kg_m2",
        ]
        .iter()
        .map(|key| number(ledger, key).map(f64::abs))
        .collect::<Result<Vec<_>, _>>()?
        .iter()
        .sum::<f64>();
        scale[2] += number(ledger, "ice_in_kg_m2")?.abs() + number(ledger, "ice_out_kg_m2")?.abs();
        for phase in ["melt", "freeze"] {
            let total = number(ledger, &format!("litter_{phase}_kg_m2"))?
                + v5_nonnegative_sum(hour.get(&format!("soil_{phase}_kg_m2")), &bad)?
                + v5_nonnegative_sum(hour.get(&format!("transport_soil_{phase}_kg_m2")), &bad)?;
            if phase == "melt" {
                melt += total;
            } else {
                freeze += total;
            }
        }
        top_conductive +=
            number(hour, "top_litter_debit_j_m2")? + number(hour, "top_soil_credit_j_m2")?;
        snow_contact += number(hour, "snow_contact_out_j_m2")?;
        let internal_owner = v5_finite_sum(hour.get("internal_owner_debits_j_m2"), &bad)?;
        let internal_receiver = v5_finite_sum(hour.get("internal_receiver_credits_j_m2"), &bad)?;
        internal_conductive += internal_owner + internal_receiver;
        // Preserve native_daily_sink::add's single, ordered hourly RHS.
        scale[3] += number(ledger, "q_sw_j_m2")?.abs()
            + number(ledger, "q_lw_j_m2")?.abs()
            + number(ledger, "sensible_j_m2")?.abs()
            + number(ledger, "liquid_energy_in_j_m2")?.abs()
            + number(ledger, "liquid_energy_out_j_m2")?.abs()
            + number(ledger, "ice_energy_in_j_m2")?.abs()
            + number(ledger, "ice_energy_out_j_m2")?.abs()
            + number(ledger, "rain_energy_in_j_m2")?.abs()
            + number(ledger, "drain_energy_out_j_m2")?.abs()
            + number(hour, "top_litter_debit_j_m2")?.abs()
            + number(hour, "top_soil_credit_j_m2")?.abs()
            + v5_finite_abs_sum(hour.get("internal_owner_debits_j_m2"), &bad)?
            + v5_finite_abs_sum(hour.get("internal_receiver_credits_j_m2"), &bad)?
            + number(hour, "snow_contact_out_j_m2")?.abs();
        let mut ingress = [0.; 2];
        for edge in hour
            .get("edges")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(bad)?
        {
            let edge = edge.as_object().ok_or_else(bad)?;
            let mass = number(edge, "mass_kg_m2")?;
            let energy = number(edge, "enthalpy_j_m2")?;
            let (mass_slot, energy_slot, internal) =
                match edge.get("kind").and_then(serde_json::Value::as_str) {
                    Some("external_ingress") => {
                        ingress[0] += mass;
                        ingress[1] += energy;
                        (0, 1, false)
                    }
                    Some("external_egress") => {
                        if edge.get("sink").and_then(serde_json::Value::as_str) == Some("Plant") {
                            plant_debit[0] += mass;
                            plant_debit[1] += energy;
                        }
                        (2, 3, false)
                    }
                    Some("internal") => {
                        edge_totals[6] += mass;
                        edge_totals[7] += energy;
                        (4, 5, true)
                    }
                    _ => return Err(bad()),
                };
            edge_totals[mass_slot] += mass;
            edge_totals[energy_slot] += energy;
            if internal {
                scale[0] += mass.abs() + mass.abs();
                scale[1] += mass.abs() + mass.abs();
                scale[3] += energy.abs() + energy.abs();
            } else {
                scale[0] += mass.abs();
                scale[1] += mass.abs();
                scale[3] += energy.abs();
            }
        }
        if number(partition, "ingress_kg_m2")?.to_bits() != ingress[0].to_bits()
            || number(partition, "ingress_j_m2")?.to_bits() != ingress[1].to_bits()
        {
            return Err(bad());
        }
    }
    for (key, sum) in ledger_totals {
        if number(auth, key)?.to_bits() != sum.to_bits() {
            return Err(bad());
        }
    }
    for (key, sum) in [
        ("external_ingress_mass_kg_m2", edge_totals[0]),
        ("external_ingress_energy_j_m2", edge_totals[1]),
        ("external_egress_mass_kg_m2", edge_totals[2]),
        ("external_egress_energy_j_m2", edge_totals[3]),
        ("internal_debit_mass_kg_m2", edge_totals[4]),
        ("internal_debit_energy_j_m2", edge_totals[5]),
        ("internal_credit_mass_kg_m2", edge_totals[6]),
        ("internal_credit_energy_j_m2", edge_totals[7]),
        ("plant_export_mass_debit_kg_m2", plant_debit[0]),
        ("plant_export_energy_debit_j_m2", plant_debit[1]),
    ] {
        if number(auth, key)?.to_bits() != sum.to_bits() {
            return Err(bad());
        }
    }
    for (key, debit) in [
        ("plant_export_mass_credit_kg_m2", plant_debit[0]),
        ("plant_export_energy_credit_j_m2", plant_debit[1]),
    ] {
        if number(auth, key)?.to_bits() != debit.to_bits() {
            return Err(bad());
        }
    }
    for (key, sum) in [
        ("gross_melt_kg_m2", melt),
        ("gross_freeze_kg_m2", freeze),
        ("vapor_energy_in_j_m2", vapor_in),
        ("vapor_energy_out_j_m2", vapor_out),
    ] {
        if number(diagnostics, key)?.to_bits() != sum.to_bits() {
            return Err(bad());
        }
    }
    let q_flat = value
        .get("material")
        .and_then(|material| material.get("days"))
        .and_then(serde_json::Value::as_array)
        .and_then(|days| days.last())
        .and_then(|day| day.get("flat_receiver"))
        .and_then(|receiver| receiver.get("enthalpy_j_m2"))
        .and_then(serde_json::Value::as_f64)
        .filter(|number| number.is_finite())
        .ok_or_else(bad)?;
    if number(auth, "material_product_enthalpy_out_j_m2")?.to_bits() != q_flat.to_bits() {
        return Err(bad());
    }
    let start = v5_state_totals(value.get("initial_state").ok_or_else(bad)?, &number)?;
    let end = v5_state_totals(value.get("final_state").ok_or_else(bad)?, &number)?;
    let residual = [
        end[0]
            - start[0]
            - number(auth, "vapor_liquid_mass_in_kg_m2")?
            - number(auth, "rain_mass_in_kg_m2")?
            - number(auth, "vapor_ice_mass_in_kg_m2")?
            + number(auth, "vapor_liquid_mass_out_kg_m2")?
            + number(auth, "vapor_ice_mass_out_kg_m2")?
            + number(auth, "floor_drain_mass_out_kg_m2")?
            - edge_totals[0]
            + edge_totals[2]
            + edge_totals[4]
            - edge_totals[6],
        end[1]
            - start[1]
            - number(auth, "vapor_liquid_mass_in_kg_m2")?
            - number(auth, "rain_mass_in_kg_m2")?
            + number(auth, "vapor_liquid_mass_out_kg_m2")?
            + number(auth, "floor_drain_mass_out_kg_m2")?
            - edge_totals[0]
            + edge_totals[2]
            + edge_totals[4]
            - edge_totals[6]
            - melt
            + freeze,
        end[2] - start[2] - number(auth, "vapor_ice_mass_in_kg_m2")?
            + number(auth, "vapor_ice_mass_out_kg_m2")?
            + melt
            - freeze,
        end[3] - start[3] - number(auth, "q_sw_j_m2")? - number(auth, "q_lw_j_m2")?
            + number(auth, "sensible_j_m2")?
            - number(auth, "liquid_energy_in_j_m2")?
            - number(auth, "rain_energy_in_j_m2")?
            + number(auth, "liquid_energy_out_j_m2")?
            - number(auth, "ice_energy_in_j_m2")?
            + number(auth, "ice_energy_out_j_m2")?
            + number(auth, "floor_drain_energy_out_j_m2")?
            + top_conductive
            + internal_conductive
            + snow_contact
            - edge_totals[1]
            + edge_totals[3]
            + edge_totals[5]
            - edge_totals[7]
            + q_flat,
    ];
    let mut scales = scale;
    scales[0] += start[0].abs() + end[0].abs();
    scales[1] += start[1].abs() + end[1].abs() + melt.abs() + freeze.abs();
    scales[2] += start[2].abs() + end[2].abs() + melt.abs() + freeze.abs();
    let (initial_litter_scale, initial_soil_scale) =
        v5_energy_owner_operands(value.get("initial_state").ok_or_else(bad)?, &number)?;
    let (final_litter_scale, final_soil_scale) =
        v5_energy_owner_operands(value.get("final_state").ok_or_else(bad)?, &number)?;
    // Preserve closure_scoped's uncancelled endpoints and one ordered RHS.
    scales[3] += initial_litter_scale
        + initial_soil_scale
        + final_litter_scale
        + final_soil_scale
        + 0.0
        + q_flat.abs();
    for ((axis, unit, absolute), index) in [
        ("mass", "kg_m2", 1e-9),
        ("liquid", "kg_m2", 1e-9),
        ("ice", "kg_m2", 1e-9),
        ("energy", "j_m2", 1e-6),
    ]
    .iter()
    .zip(0..4)
    {
        let actual = number(residuals, &format!("{axis}_{unit}"))?;
        let actual_scale = number(residuals, &format!("{axis}_scale_{unit}"))?;
        if residual[index].abs() > *absolute + 1e-8 * scales[index] {
            return Err(bad());
        }
        if actual.to_bits() != residual[index].to_bits()
            || actual_scale.to_bits() != scales[index].to_bits()
        {
            return Err(bad());
        }
    }
    Ok(())
}

const V5_LEDGER_AUTH_KEYS: &[&str] = &[
    "vapor_liquid_mass_in_kg_m2",
    "vapor_liquid_mass_out_kg_m2",
    "vapor_ice_mass_in_kg_m2",
    "vapor_ice_mass_out_kg_m2",
    "rain_mass_in_kg_m2",
    "floor_drain_mass_out_kg_m2",
    "liquid_energy_in_j_m2",
    "liquid_energy_out_j_m2",
    "ice_energy_in_j_m2",
    "ice_energy_out_j_m2",
    "rain_energy_in_j_m2",
    "floor_drain_energy_out_j_m2",
    "q_sw_j_m2",
    "q_lw_j_m2",
    "sensible_j_m2",
];
const V5_LEDGER_AUTH_MAP: &[(&str, &str)] = &[
    ("liquid_in_kg_m2", "vapor_liquid_mass_in_kg_m2"),
    ("liquid_out_kg_m2", "vapor_liquid_mass_out_kg_m2"),
    ("ice_in_kg_m2", "vapor_ice_mass_in_kg_m2"),
    ("ice_out_kg_m2", "vapor_ice_mass_out_kg_m2"),
    ("rain_mass_in_kg_m2", "rain_mass_in_kg_m2"),
    ("drain_mass_out_kg_m2", "floor_drain_mass_out_kg_m2"),
    ("liquid_energy_in_j_m2", "liquid_energy_in_j_m2"),
    ("liquid_energy_out_j_m2", "liquid_energy_out_j_m2"),
    ("ice_energy_in_j_m2", "ice_energy_in_j_m2"),
    ("ice_energy_out_j_m2", "ice_energy_out_j_m2"),
    ("rain_energy_in_j_m2", "rain_energy_in_j_m2"),
    ("drain_energy_out_j_m2", "floor_drain_energy_out_j_m2"),
    ("q_sw_j_m2", "q_sw_j_m2"),
    ("q_lw_j_m2", "q_lw_j_m2"),
    ("sensible_j_m2", "sensible_j_m2"),
];

fn v5_finite_sum(
    value: Option<&serde_json::Value>,
    bad: &dyn Fn() -> NativeDayPublicationError,
) -> Result<f64, NativeDayPublicationError> {
    value
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?
        .iter()
        .map(serde_json::Value::as_f64)
        .collect::<Option<Vec<_>>>()
        .filter(|values| values.iter().all(|number| number.is_finite()))
        .map(|values| values.into_iter().sum())
        .ok_or_else(bad)
}
fn v5_finite_abs_sum(
    value: Option<&serde_json::Value>,
    bad: &dyn Fn() -> NativeDayPublicationError,
) -> Result<f64, NativeDayPublicationError> {
    value
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?
        .iter()
        .map(serde_json::Value::as_f64)
        .collect::<Option<Vec<_>>>()
        .filter(|values| values.iter().all(|number| number.is_finite()))
        .map(|values| values.into_iter().map(f64::abs).sum())
        .ok_or_else(bad)
}
fn v5_nonnegative_sum(
    value: Option<&serde_json::Value>,
    bad: &dyn Fn() -> NativeDayPublicationError,
) -> Result<f64, NativeDayPublicationError> {
    value
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?
        .iter()
        .map(serde_json::Value::as_f64)
        .collect::<Option<Vec<_>>>()
        .filter(|values| {
            values
                .iter()
                .all(|number| number.is_finite() && *number >= 0.)
        })
        .map(|values| values.into_iter().sum())
        .ok_or_else(bad)
}
fn v5_energy_owner_operands(
    value: &serde_json::Value,
    number: &V5Number<'_>,
) -> Result<(f64, f64), NativeDayPublicationError> {
    let state = value
        .as_object()
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V5 native accounting",
        ))?;
    let litter = state
        .get("litter")
        .and_then(serde_json::Value::as_object)
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V5 native accounting",
        ))?;
    let soil = state
        .get("soil")
        .and_then(serde_json::Value::as_array)
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V5 native accounting",
        ))?;
    Ok((
        number(litter, "enthalpy_j_m2")?.abs(),
        soil.iter()
            .map(|layer| {
                layer
                    .as_object()
                    .ok_or({
                        NativeDayPublicationError::InvalidRequest("sink V5 native accounting")
                    })
                    .and_then(|layer| number(layer, "enthalpy_j_m2").map(f64::abs))
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .sum::<f64>(),
    ))
}
fn v5_state_totals(
    value: &serde_json::Value,
    number: &V5Number<'_>,
) -> Result<[f64; 4], NativeDayPublicationError> {
    let state = value
        .as_object()
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V5 native accounting",
        ))?;
    let litter = state
        .get("litter")
        .and_then(serde_json::Value::as_object)
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V5 native accounting",
        ))?;
    let soil = state
        .get("soil")
        .and_then(serde_json::Value::as_array)
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V5 native accounting",
        ))?;
    let mut total = [0.; 4];
    for (index, field) in [
        (0, "total_water_kg_m2"),
        (1, "liquid_kg_m2"),
        (2, "ice_kg_m2"),
        (3, "enthalpy_j_m2"),
    ] {
        total[index] = number(litter, field)?
            + soil
                .iter()
                .map(|layer| {
                    layer
                        .as_object()
                        .ok_or({
                            NativeDayPublicationError::InvalidRequest("sink V5 native accounting")
                        })
                        .and_then(|layer| number(layer, field))
                })
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .sum::<f64>();
    }
    Ok(total)
}

#[allow(clippy::too_many_lines)] // Closed edge grammar and gross closure.
fn validate_v5_edges(
    value: &serde_json::Value,
    layers: usize,
    hour_index: usize,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V5 native accounting");
    for value in value.as_array().ok_or_else(bad)? {
        let edge = value.as_object().ok_or_else(bad)?;
        let number = |key| {
            edge.get(key)
                .and_then(serde_json::Value::as_f64)
                .filter(|x| x.is_finite())
                .ok_or_else(bad)
        };
        let kind = edge
            .get("kind")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(bad)?;
        let mass = number("mass_kg_m2")?;
        if mass < 0. {
            return Err(bad());
        }
        let energy = number("enthalpy_j_m2")?;
        let layer = |key| {
            edge.get(key)
                .and_then(serde_json::Value::as_u64)
                .and_then(|x| usize::try_from(x).ok())
                .filter(|x| *x < layers)
                .ok_or_else(bad)
        };
        match kind {
            "external_ingress" => {
                const FIELDS: &[&str] = &[
                    "kind",
                    "receiver_layer",
                    "donor_lineage",
                    "mass_kg_m2",
                    "enthalpy_j_m2",
                    "donor_debit_mass_kg_m2",
                    "donor_debit_enthalpy_j_m2",
                    "receiver_credit_mass_kg_m2",
                    "receiver_credit_enthalpy_j_m2",
                ];
                v3_wire_exact_object(edge, FIELDS).map_err(|_| bad())?;
                if layer("receiver_layer")?.checked_add(1).is_none()
                    || edge
                        .get("donor_lineage")
                        .and_then(serde_json::Value::as_str)
                        != Some("native-wb14-ingress")
                    || edge.get("donor_debit_mass_kg_m2") != Some(&serde_json::Value::Null)
                    || edge.get("donor_debit_enthalpy_j_m2") != Some(&serde_json::Value::Null)
                    || number("receiver_credit_mass_kg_m2")?.to_bits() != mass.to_bits()
                    || number("receiver_credit_enthalpy_j_m2")?.to_bits() != energy.to_bits()
                {
                    return Err(bad());
                }
            }
            "external_egress" => {
                const FIELDS: &[&str] = &[
                    "kind",
                    "donor_layer",
                    "donor_lineage",
                    "receiver_lineage",
                    "sink",
                    "mass_kg_m2",
                    "enthalpy_j_m2",
                    "donor_debit_mass_kg_m2",
                    "donor_debit_enthalpy_j_m2",
                    "receiver_credit_mass_kg_m2",
                    "receiver_credit_enthalpy_j_m2",
                ];
                v3_wire_exact_object(edge, FIELDS).map_err(|_| bad())?;
                let donor = layer("donor_layer")?;
                if mass <= 0. {
                    return Err(bad());
                }
                let sink = edge
                    .get("sink")
                    .and_then(serde_json::Value::as_str)
                    .filter(|x| {
                        matches!(
                            *x,
                            "BottomPercolation"
                                | "TileDrain"
                                | "Lateral"
                                | "TopSaturation"
                                | "Plant"
                        )
                    })
                    .ok_or_else(bad)?;
                if sink == "Plant" && hour_index != 23 {
                    return Err(bad());
                }
                if (sink == "TopSaturation" && donor != 0)
                    || (sink == "BottomPercolation" && donor + 1 != layers)
                {
                    return Err(bad());
                }
                if edge
                    .get("donor_lineage")
                    .and_then(serde_json::Value::as_str)
                    != Some(&format!("soil-layer:{donor}"))
                    || edge
                        .get("receiver_lineage")
                        .and_then(serde_json::Value::as_str)
                        != Some(&format!("native-hydraulic-{sink}"))
                    || edge.get("receiver_credit_mass_kg_m2") != Some(&serde_json::Value::Null)
                    || edge.get("receiver_credit_enthalpy_j_m2") != Some(&serde_json::Value::Null)
                    || number("donor_debit_mass_kg_m2")?.to_bits() != mass.to_bits()
                    || number("donor_debit_enthalpy_j_m2")?.to_bits() != energy.to_bits()
                {
                    return Err(bad());
                }
            }
            "internal" => {
                const FIELDS: &[&str] = &[
                    "kind",
                    "donor_layer",
                    "receiver_layer",
                    "donor_lineage",
                    "receiver_lineage",
                    "source",
                    "mass_kg_m2",
                    "enthalpy_j_m2",
                    "donor_debit_mass_kg_m2",
                    "receiver_credit_mass_kg_m2",
                    "donor_debit_enthalpy_j_m2",
                    "receiver_credit_enthalpy_j_m2",
                ];
                v3_wire_exact_object(edge, FIELDS).map_err(|_| bad())?;
                let donor = layer("donor_layer")?;
                let receiver = layer("receiver_layer")?;
                if mass <= 0. {
                    return Err(bad());
                }
                let source = edge
                    .get("source")
                    .and_then(serde_json::Value::as_str)
                    .filter(|x| matches!(*x, "Percolation" | "NativePoreCap"))
                    .ok_or_else(bad)?;
                let source_kind = match source {
                    "Percolation" => openwepp_hillslope_orchestrator::DirectNativeHydraulicInternalSource::Percolation,
                    "NativePoreCap" => openwepp_hillslope_orchestrator::DirectNativeHydraulicInternalSource::NativePoreCap,
                    _ => return Err(bad()),
                };
                if !source_kind.permits_layer_pair(donor, receiver, layers)
                    || edge
                        .get("donor_lineage")
                        .and_then(serde_json::Value::as_str)
                        != Some(&format!("native-hydraulic-{source}-donor:{donor}"))
                    || edge
                        .get("receiver_lineage")
                        .and_then(serde_json::Value::as_str)
                        != Some(&format!("native-hydraulic-{source}-receiver:{receiver}"))
                    || ["donor_debit_mass_kg_m2", "receiver_credit_mass_kg_m2"]
                        .iter()
                        .any(|key| {
                            number(key)
                                .ok()
                                .is_none_or(|x| x.to_bits() != mass.to_bits())
                        })
                    || ["donor_debit_enthalpy_j_m2", "receiver_credit_enthalpy_j_m2"]
                        .iter()
                        .any(|key| {
                            number(key)
                                .ok()
                                .is_none_or(|x| x.to_bits() != energy.to_bits())
                        })
                {
                    return Err(bad());
                }
            }
            _ => return Err(bad()),
        }
    }
    Ok(())
}

fn v5_parameters(
    value: &serde_json::Value,
) -> Result<openwepp_hillslope_orchestrator::NativeGroundParameters, NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V5 native accounting");
    let p = value.as_object().ok_or_else(bad)?;
    let scalar = |key| {
        p.get(key)
            .and_then(serde_json::Value::as_f64)
            .filter(|x| x.is_finite())
            .ok_or_else(bad)
    };
    let vector = |key| -> Result<Vec<f64>, NativeDayPublicationError> {
        p.get(key)
            .and_then(serde_json::Value::as_array)
            .ok_or_else(bad)?
            .iter()
            .map(|x| x.as_f64().filter(|x| x.is_finite()).ok_or_else(bad))
            .collect()
    };
    Ok(openwepp_hillslope_orchestrator::NativeGroundParameters {
        litter_depth_m: scalar("litter_depth_m")?,
        litter_dry_density_kg_m3: scalar("litter_dry_density_kg_m3")?,
        litter_specific_heat_j_kg_k: scalar("litter_specific_heat_j_kg_k")?,
        soil_depth_m: vector("soil_depth_m")?,
        soil_porosity: vector("soil_porosity")?,
        soil_solid_heat_capacity_j_m3_k: vector("soil_solid_heat_capacity_j_m3_k")?,
        soil_suction_m: vector("soil_suction_m")?,
        soil_b: vector("soil_b")?,
        soil_solid_k_w_m_k: vector("soil_solid_k_w_m_k")?,
        soil_dry_k_w_m_k: vector("soil_dry_k_w_m_k")?,
    })
}

fn v5_state(
    value: &serde_json::Value,
    parameters: &openwepp_hillslope_orchestrator::NativeGroundParameters,
) -> Result<(), NativeDayPublicationError> {
    const LITTER: &[&str] = &[
        "total_water_kg_m2",
        "capacity_state",
        "liquid_kg_m2",
        "ice_kg_m2",
        "enthalpy_j_m2",
        "temperature_k",
    ];
    const SOIL: &[&str] = &[
        "total_water_kg_m2",
        "liquid_kg_m2",
        "ice_kg_m2",
        "enthalpy_j_m2",
        "temperature_k",
    ];

    let bad = || NativeDayPublicationError::InvalidRequest("sink V5 native accounting");
    let state = value.as_object().ok_or_else(bad)?;
    if state.len() != 2 || !state.contains_key("litter") || !state.contains_key("soil") {
        return Err(bad());
    }
    let number = |map: &serde_json::Map<String, serde_json::Value>, key| {
        map.get(key)
            .and_then(serde_json::Value::as_f64)
            .filter(|x| x.is_finite())
            .ok_or_else(bad)
    };
    let litter_value = state
        .get("litter")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    v3_wire_exact_object(litter_value, LITTER).map_err(|_| bad())?;
    let capacity_state = match litter_value
        .get("capacity_state")
        .and_then(serde_json::Value::as_str)
    {
        Some("Free") => openwepp_hillslope_orchestrator::NativeGroundCapacityState::Free,
        Some("CapacityActive") => {
            openwepp_hillslope_orchestrator::NativeGroundCapacityState::CapacityActive
        }
        _ => return Err(bad()),
    };
    let litter = openwepp_hillslope_orchestrator::NativeGroundLitter {
        total_water: AreaMass::try_new(number(litter_value, "total_water_kg_m2")?)
            .map_err(|_| bad())?,
        capacity_state,
        liquid: AreaMass::try_new(number(litter_value, "liquid_kg_m2")?).map_err(|_| bad())?,
        ice: AreaMass::try_new(number(litter_value, "ice_kg_m2")?).map_err(|_| bad())?,
        enthalpy: AreaEnergy::try_new(number(litter_value, "enthalpy_j_m2")?).map_err(|_| bad())?,
        temperature: TemperatureKelvin::try_new(number(litter_value, "temperature_k")?)
            .map_err(|_| bad())?,
    };
    let soil_values = state
        .get("soil")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if soil_values.len() != parameters.soil_depth_m.len() {
        return Err(bad());
    }
    let soil = soil_values
        .iter()
        .map(|value| {
            let map = value.as_object().ok_or_else(bad)?;
            v3_wire_exact_object(map, SOIL).map_err(|_| bad())?;
            Ok(openwepp_hillslope_orchestrator::NativeGroundSoilLayer {
                total_water: AreaMass::try_new(number(map, "total_water_kg_m2")?)
                    .map_err(|_| bad())?,
                enthalpy: AreaEnergy::try_new(number(map, "enthalpy_j_m2")?).map_err(|_| bad())?,
                temperature: TemperatureKelvin::try_new(number(map, "temperature_k")?)
                    .map_err(|_| bad())?,
            })
        })
        .collect::<Result<Vec<_>, NativeDayPublicationError>>()?;
    let state = openwepp_hillslope_orchestrator::NativeGroundState { litter, soil };
    state.validate(parameters).map_err(|_| bad())?;
    let phases =
        openwepp_hillslope_orchestrator::project_native_ground_soil_phases(&state, parameters)
            .map_err(|_| bad())?;
    if phases.iter().zip(soil_values).any(|(phase, value)| {
        value.as_object().is_none_or(|map| {
            number(map, "liquid_kg_m2")
                .ok()
                .is_none_or(|x| x.to_bits() != phase.liquid.as_kg_m2().to_bits())
                || number(map, "ice_kg_m2")
                    .ok()
                    .is_none_or(|x| x.to_bits() != phase.ice.as_kg_m2().to_bits())
        })
    }) {
        return Err(bad());
    }
    Ok(())
}

/// V5 inherits the closed supplied envelope grammar without the V1--V4
/// plant-free declaration.  Decode through the public contract types rather
/// than accepting JSON shapes alone.
fn validate_v5_inherited_envelope(
    value: &serde_json::Value,
    source: &openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeDayEnvelope,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V5 envelope");
    let binding = serde_json::from_value::<
        openwepp_hillslope_orchestrator::supplied_native_contract::Binding,
    >(value.get("binding").cloned().ok_or_else(bad)?)
    .map_err(|_| bad())?;
    let identity = serde_json::from_value::<openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeEnvelopeDayIdentity>(value.get("identity").cloned().ok_or_else(bad)?).map_err(|_| bad())?;
    let requests = serde_json::from_value::<Vec<openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeEnvelopeRequest>>(value.get("requests").cloned().ok_or_else(bad)?).map_err(|_| bad())?;
    let rain = serde_json::from_value::<Vec<openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeEnvelopeRainReceipt>>(value.get("rain_receipts").cloned().ok_or_else(bad)?).map_err(|_| bad())?;
    // V5 is the positive-canopy wire.  Its authenticated boundary carries a
    // canopy provider, which the plant-free published-parts predicate rejects.
    // Keep the same closed envelope validation, but select its vegetated mode.
    openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeDayEnvelope::validate_published_vegetated_parts(&binding, &identity, &requests, &rain).map_err(|_| bad())?;
    if Some(binding.run_id) != value["sink_id"]["run_id"].as_u64()
        || Some(identity.day_ordinal) != value["sink_id"]["day_ordinal"].as_u64()
        || Some(identity.day_interval_id) != value["sink_id"]["day_interval_id"].as_u64()
    {
        return Err(bad());
    }
    let parsed = serde_json::to_vec(&(&binding, &identity, &requests, &rain))
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V5 source envelope"))?;
    let expected = serde_json::to_vec(&(
        &source.binding,
        &source.identity,
        source.requests(),
        source.rain_receipts(),
    ))
    .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V5 source envelope"))?;
    if parsed != expected {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V5 source envelope",
        ));
    }
    Ok(())
}

/// Re-admit the retained V5 bytes and expose the complete terminal record to
/// Direct's typed restore boundary.  The V3 checkpoint is never a source for
/// this witness.
pub(crate) fn authenticated_v5_checkpoint_witness(
    sink_bytes: &[u8],
    expected_sha256: &str,
    request: &NativeDayPublication<'_>,
) -> Result<
    openwepp_hillslope_orchestrator::DirectSuppliedNativeV3ExpectedV5,
    NativeDayPublicationError,
> {
    if sha256_hex(sink_bytes) != expected_sha256 {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink checkpoint digest",
        ));
    }
    let value = duplicate_free_json(sink_bytes)
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink JSON grammar"))?;
    match value.get("version").and_then(serde_json::Value::as_u64) {
        Some(5) => validate_v5_vegetated_sink(&value, request)?,
        Some(6) => validate_v6_vegetated_sink(&value, request)?,
        _ => {
            return Err(NativeDayPublicationError::InvalidRequest(
                "sink checkpoint version",
            ));
        }
    }
    let mut terminal = value;
    if terminal.get("version").and_then(serde_json::Value::as_u64) == Some(6) {
        let top = terminal
            .as_object_mut()
            .ok_or(NativeDayPublicationError::InvalidRequest("sink V6 grammar"))?;
        top.remove("hydraulic_witness");
        top.insert("version".to_owned(), serde_json::json!(5));
    }
    v5_terminal_witness_from_value(&terminal, expected_sha256)
}

/// The ordinary complete-set retry has a stronger requirement than the
/// established V5-compatible checkpoint reader: its public history must carry
/// the adopted V6 physical witness.  Keep the compatibility reader unchanged
/// for existing checkpoint restoration callers.
pub(crate) fn authenticated_v6_checkpoint_witness(
    sink_bytes: &[u8],
    expected_sha256: &str,
    request: &NativeDayPublication<'_>,
) -> Result<
    openwepp_hillslope_orchestrator::DirectSuppliedNativeV3ExpectedV5,
    NativeDayPublicationError,
> {
    let value = duplicate_free_json(sink_bytes)
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink JSON grammar"))?;
    if value.get("version").and_then(serde_json::Value::as_u64) != Some(6) {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V6 checkpoint version",
        ));
    }
    authenticated_v5_checkpoint_witness(sink_bytes, expected_sha256, request)
}

fn connected_import_context(
    value: &serde_json::Value,
    source: &crate::hillslope::supplied_native::SuppliedNativeGroundRunV3,
    day_ordinal: u64,
    previous_lane_bodies: Vec<Vec<u8>>,
) -> Result<ConnectedImportContext, NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("connected imports");
    let day = source
        .days
        .get(usize::try_from(day_ordinal).map_err(|_| bad())?)
        .ok_or_else(bad)?;
    let lane = source.lane.lane_id;
    let imports = value
        .get("inter_ofe_liquid_receipts")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if imports.len() != 24 {
        return Err(bad());
    }
    let mut hours: [Vec<ConnectedImport>; 24] = std::array::from_fn(|_| Vec::new());
    for (hour, row) in imports.iter().enumerate() {
        let row = row.as_object().ok_or_else(bad)?;
        if row.len() != 3
            || row.get("hour_ordinal").and_then(serde_json::Value::as_u64) != Some(hour as u64)
            || row.get("interval_id").and_then(serde_json::Value::as_u64)
                != Some(day.requests[hour].interval_id)
        {
            return Err(bad());
        }
        let components = row
            .get("components")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(bad)?;
        let expected = if lane == 0 {
            &[][..]
        } else if lane == 1 {
            &["wb14_runoff", "top_saturation", "lateral"][..]
        } else {
            return Err(bad());
        };
        if components.len() != expected.len() {
            return Err(bad());
        }
        for (item, component) in components.iter().zip(expected) {
            let item = item.as_object().ok_or_else(bad)?;
            let label = match *component {
                "wb14_runoff" => "wb14-runoff",
                "top_saturation" => "top-saturation",
                "lateral" => "lateral",
                _ => return Err(bad()),
            };
            let lineage = format!("native-connected-v4:lane0-to-lane1:{label}:hour{hour}");
            let mass = item
                .get("mass_kg_m2")
                .and_then(serde_json::Value::as_f64)
                .filter(|value| value.is_finite() && *value >= 0.0)
                .ok_or_else(bad)?;
            let enthalpy = item
                .get("enthalpy_j_m2")
                .and_then(serde_json::Value::as_f64)
                .filter(|value| value.is_finite())
                .ok_or_else(bad)?;
            if item.len() != 4
                || item.get("component").and_then(serde_json::Value::as_str) != Some(*component)
                || item
                    .get("receiver_lineage")
                    .and_then(serde_json::Value::as_str)
                    != Some(lineage.as_str())
            {
                return Err(bad());
            }
            hours[hour].push(ConnectedImport {
                mass_kg_m2: mass,
                enthalpy_j_m2: enthalpy,
                source_lineage: lineage,
            });
        }
    }
    Ok(ConnectedImportContext {
        hours,
        previous_lane_bodies,
        authenticated_depths: RefCell::new([None; 24]),
    })
}

fn connected_previous_lane_value(
    imports: &ConnectedImportContext,
    source: &crate::hillslope::supplied_native::SuppliedNativeGroundRunV3,
    day_ordinal: u64,
) -> Result<serde_json::Value, NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("connected prior lane");
    let index = usize::try_from(day_ordinal).map_err(|_| bad())?;
    let bytes = imports.previous_lane_bodies.get(index).ok_or_else(bad)?;
    validate_connected_lane_body(
        bytes,
        source,
        day_ordinal,
        imports.previous_lane_bodies[..index].to_vec(),
    )?;
    let mut value = duplicate_free_json(bytes).map_err(|_| bad())?;
    let top = value.as_object_mut().ok_or_else(bad)?;
    top.insert(
        "schema".to_owned(),
        serde_json::json!("openwepp.native-daily-sink"),
    );
    top.insert("version".to_owned(), serde_json::json!(6));
    top.remove("inter_ofe_liquid_receipts");
    Ok(value)
}

fn connected_previous_lane_witness(
    imports: &ConnectedImportContext,
    source: &crate::hillslope::supplied_native::SuppliedNativeGroundRunV3,
    day_ordinal: u64,
) -> Result<
    openwepp_hillslope_orchestrator::DirectSuppliedNativeV3ExpectedV5,
    NativeDayPublicationError,
> {
    let value = connected_previous_lane_value(imports, source, day_ordinal)?;
    v5_terminal_witness_from_value(&value, "connected-prior")
}

/// Closed semantic admission for a connected-pair lane body. It uses the
/// established V6 reader after translating only the new outer wrapper, and
/// never renders, solves, or observes live state.
pub(crate) fn validate_connected_lane_body(
    bytes: &[u8],
    source: &crate::hillslope::supplied_native::SuppliedNativeGroundRunV3,
    day_ordinal: u64,
    previous_lane_bodies: Vec<Vec<u8>>,
) -> Result<[ConnectedTransferDepths; 24], NativeDayPublicationError> {
    let mut value = duplicate_free_json(bytes)
        .map_err(|_| NativeDayPublicationError::InvalidRequest("connected lane JSON grammar"))?;
    if value.get("schema").and_then(serde_json::Value::as_str)
        != Some("openwepp.native-connected-lane")
        || value.get("version").and_then(serde_json::Value::as_u64) != Some(1)
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "connected lane header",
        ));
    }
    let imports = connected_import_context(&value, source, day_ordinal, previous_lane_bodies)?;
    let day = source
        .days
        .get(
            usize::try_from(day_ordinal)
                .map_err(|_| NativeDayPublicationError::InvalidRequest("connected lane day"))?,
        )
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "connected lane day",
        ))?;
    let top = value
        .as_object_mut()
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "connected lane JSON grammar",
        ))?;
    top.insert(
        "schema".into(),
        serde_json::json!("openwepp.native-daily-sink"),
    );
    top.insert("version".into(), serde_json::json!(6));
    top.remove("inter_ofe_liquid_receipts");
    let request = NativeDayPublication {
        native_daily: Path::new("connected-lane"),
        run_id: source.run_binding.run_id,
        day_ordinal,
        day_interval_id: day.identity.day_interval_id,
        utc_date: &day.identity.utc_date,
        supplied_json_sha256: "",
        runfile_sha256: "",
        supplied_pointer: "connected",
        sink_bytes: &[],
        v4_parameters: None,
        v5_source: Some(source),
        v2_source: None,
    };
    validate_v6_vegetated_sink_inner(
        &value,
        &request,
        u64::from(source.lane.lane_id),
        Some(&imports),
    )?;
    imports
        .authenticated_depths
        .into_inner()
        .into_iter()
        .collect::<Option<Vec<_>>>()
        .and_then(|values| values.try_into().ok())
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "connected lane transfer depths",
        ))
}

pub(crate) fn connected_lane_terminal_witness(
    bytes: &[u8],
    digest: &str,
) -> Result<
    openwepp_hillslope_orchestrator::DirectSuppliedNativeV3ExpectedV5,
    NativeDayPublicationError,
> {
    let value = duplicate_free_json(bytes)
        .map_err(|_| NativeDayPublicationError::InvalidRequest("connected lane JSON grammar"))?;
    v5_terminal_witness_from_value(&value, digest)
}

#[allow(clippy::too_many_lines)] // Full typed terminal witness decoding.
fn v5_terminal_witness_from_value(
    value: &serde_json::Value,
    digest: &str,
) -> Result<
    openwepp_hillslope_orchestrator::DirectSuppliedNativeV3ExpectedV5,
    NativeDayPublicationError,
> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V5 terminal witness");
    // `validate_v5_vegetated_sink` has already enforced the outer closed
    // grammar. Deserialize the full material projection into the shared typed
    // wire model; it is a witness only and never selects restore state.
    let material_history = serde_json::from_value::<
        openwepp_hillslope_orchestrator::MaterialHistoryV5,
    >(value.get("material").cloned().ok_or_else(bad)?)
    .map_err(|_| bad())?;
    let p = value
        .get("parameters_after")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let vector = |name: &str| -> Result<Vec<f64>, NativeDayPublicationError> {
        p.get(name)
            .and_then(serde_json::Value::as_array)
            .ok_or_else(bad)?
            .iter()
            .map(|v| v.as_f64().filter(|x| x.is_finite()).ok_or_else(bad))
            .collect()
    };
    let scalar = |name: &str| {
        p.get(name)
            .and_then(serde_json::Value::as_f64)
            .filter(|x| x.is_finite())
            .ok_or_else(bad)
    };
    let parameters_after = openwepp_hillslope_orchestrator::NativeGroundParameters {
        litter_depth_m: scalar("litter_depth_m")?,
        litter_dry_density_kg_m3: scalar("litter_dry_density_kg_m3")?,
        litter_specific_heat_j_kg_k: scalar("litter_specific_heat_j_kg_k")?,
        soil_depth_m: vector("soil_depth_m")?,
        soil_porosity: vector("soil_porosity")?,
        soil_solid_heat_capacity_j_m3_k: vector("soil_solid_heat_capacity_j_m3_k")?,
        soil_suction_m: vector("soil_suction_m")?,
        soil_b: vector("soil_b")?,
        soil_solid_k_w_m_k: vector("soil_solid_k_w_m_k")?,
        soil_dry_k_w_m_k: vector("soil_dry_k_w_m_k")?,
    };
    let state = value
        .get("final_state")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let litter = state
        .get("litter")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let num = |map: &serde_json::Map<String, serde_json::Value>, key: &str| {
        map.get(key)
            .and_then(serde_json::Value::as_f64)
            .filter(|x| x.is_finite())
            .ok_or_else(bad)
    };
    let capacity_state = match litter
        .get("capacity_state")
        .and_then(serde_json::Value::as_str)
    {
        Some("Free") => openwepp_hillslope_orchestrator::NativeGroundCapacityState::Free,
        Some("CapacityActive") => {
            openwepp_hillslope_orchestrator::NativeGroundCapacityState::CapacityActive
        }
        _ => return Err(bad()),
    };
    let litter = openwepp_hillslope_orchestrator::NativeGroundLitter {
        total_water: AreaMass::try_new(num(litter, "total_water_kg_m2")?).map_err(|_| bad())?,
        capacity_state,
        liquid: AreaMass::try_new(num(litter, "liquid_kg_m2")?).map_err(|_| bad())?,
        ice: AreaMass::try_new(num(litter, "ice_kg_m2")?).map_err(|_| bad())?,
        enthalpy: AreaEnergy::try_new(num(litter, "enthalpy_j_m2")?).map_err(|_| bad())?,
        temperature: TemperatureKelvin::try_new(num(litter, "temperature_k")?)
            .map_err(|_| bad())?,
    };
    let soil_source = state
        .get("soil")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let soil = soil_source
        .iter()
        .map(|v| {
            let x = v.as_object().ok_or_else(bad)?;
            Ok(openwepp_hillslope_orchestrator::NativeGroundSoilLayer {
                total_water: AreaMass::try_new(num(x, "total_water_kg_m2")?).map_err(|_| bad())?,
                enthalpy: AreaEnergy::try_new(num(x, "enthalpy_j_m2")?).map_err(|_| bad())?,
                temperature: TemperatureKelvin::try_new(num(x, "temperature_k")?)
                    .map_err(|_| bad())?,
            })
        })
        .collect::<Result<Vec<_>, NativeDayPublicationError>>()?;
    let final_state = openwepp_hillslope_orchestrator::NativeGroundState { litter, soil };
    final_state.validate(&parameters_after).map_err(|_| bad())?;
    let phases = openwepp_hillslope_orchestrator::project_native_ground_soil_phases(
        &final_state,
        &parameters_after,
    )
    .map_err(|_| bad())?;
    if phases.iter().zip(soil_source).any(|(phase, source)| {
        source.as_object().is_none_or(|x| {
            num(x, "liquid_kg_m2").is_err_and(|_| true)
                || num(x, "ice_kg_m2").is_err_and(|_| true)
                || num(x, "liquid_kg_m2")
                    .ok()
                    .is_none_or(|v| v.to_bits() != phase.liquid.as_kg_m2().to_bits())
                || num(x, "ice_kg_m2")
                    .ok()
                    .is_none_or(|v| v.to_bits() != phase.ice.as_kg_m2().to_bits())
        })
    }) {
        return Err(bad());
    }
    let post = value
        .pointer("/vegetation/post")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let bio = |key| {
        post.get(key)
            .and_then(serde_json::Value::as_f64)
            .filter(|x| x.is_finite())
            .ok_or_else(bad)
    };
    let post_biology = openwepp_hillslope_orchestrator::DirectGrowthStateSurface {
        sumgdd: bio("sumgdd")?,
        live_biomass_kg_m2: bio("live_biomass_kg_m2")?,
        interception_live_biomass_kg_m2: bio("interception_live_biomass_kg_m2")?,
        canopy_height_m: bio("canopy_height_m")?,
        canopy_cover_fraction: bio("canopy_cover_fraction")?,
        leaf_area_index: bio("leaf_area_index")?,
        root_mass_kg_m2: bio("root_mass_kg_m2")?,
        root_depth_m: bio("root_depth_m")?,
        harvest_index: bio("harvest_index")?,
    };
    let material_days = value
        .pointer("/material/days")
        .and_then(serde_json::Value::as_array)
        .filter(|days| days.len() == material_history.days.len())
        .ok_or_else(bad)?;
    let day = material_days
        .last()
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let terminal_identity = day
        .get("identity")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let sink_identity = value
        .get("identity")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    for key in ["source_id", "provider_id", "tile_id", "area_id", "utc_date"] {
        if terminal_identity.get(key) != sink_identity.get(key) {
            return Err(bad());
        }
    }
    for key in ["day_ordinal", "day_interval_id"] {
        if terminal_identity
            .get(key)
            .and_then(serde_json::Value::as_u64)
            != sink_identity.get(key).and_then(serde_json::Value::as_u64)
        {
            return Err(bad());
        }
    }
    for key in ["start_epoch_s", "end_epoch_s"] {
        if terminal_identity
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .zip(sink_identity.get(key).and_then(serde_json::Value::as_f64))
            .is_none_or(|(left, right)| left.to_bits() != right.to_bits())
        {
            return Err(bad());
        }
    }
    let id = |receiver: &str| {
        day.get(receiver)
            .and_then(serde_json::Value::as_object)
            .and_then(|x| x.get("receiver_id"))
            .and_then(serde_json::Value::as_str)
            .filter(|x| !x.is_empty())
            .map(str::to_owned)
            .ok_or_else(bad)
    };
    Ok(
        openwepp_hillslope_orchestrator::DirectSuppliedNativeV3ExpectedV5 {
            sink_sha256: digest.into(),
            parameters_after,
            final_state,
            post_biology,
            final_water_stress: value
                .pointer("/next_day_seed/water_stress")
                .and_then(serde_json::Value::as_f64)
                .filter(|x| x.is_finite())
                .ok_or_else(bad)?,
            management_sha256: value
                .pointer("/material/genesis/management_sha256")
                .and_then(serde_json::Value::as_str)
                .filter(|x| !x.is_empty())
                .map(str::to_owned)
                .ok_or_else(bad)?,
            material_history,
            flat_receiver_id: id("flat_receiver")?,
            root_receiver_id: id("root_receiver")?,
            buried_receiver_id: id("buried_receiver")?,
            next_date: value
                .pointer("/next_day_seed/next_date")
                .and_then(serde_json::Value::as_str)
                .filter(|x| !x.is_empty())
                .map(str::to_owned)
                .ok_or_else(bad)?,
        },
    )
}

/// Re-admit an already authenticated V4 sink and extract only the immutable
/// retired-event custody Direct needs for its pre-mutation restore check.
/// The caller supplies freshly qualified parameters; checkpoint bytes never
/// select them.
fn authenticated_r49_projection(
    value: &serde_json::Value,
) -> Result<
    Option<(serde_json::Value, serde_json::Value, serde_json::Value)>,
    NativeDayPublicationError,
> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink R49 common-node grammar");
    let clocks = value
        .get("cold_snow")
        .and_then(|cold| cold.get("clocks"))
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let Some(last) = clocks
        .iter()
        .rev()
        .find_map(|clock| clock.get("common_node"))
    else {
        return Ok(None);
    };
    let continuation = value
        .get("common_node_continuation")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let basis = continuation.get("basis").cloned().ok_or_else(bad)?;
    let ids = continuation.get("clock_ids").cloned().ok_or_else(bad)?;
    let post = last.get("post").cloned().ok_or_else(bad)?;
    if post
        .get("snow_ice_kg_m2")
        .and_then(serde_json::Value::as_f64)
        != Some(0.0)
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink R49 retirement",
        ));
    }
    Ok(Some((basis, post, ids)))
}

pub(crate) fn authenticated_v4_checkpoint_witness(
    sink_bytes: &[u8],
    expected_sha256: &str,
    parameters: &openwepp_hillslope_orchestrator::NativeGroundParameters,
    clock_cursor: u64,
) -> Result<
    Option<openwepp_hillslope_orchestrator::DirectSuppliedNativeV2ExpectedV4>,
    NativeDayPublicationError,
> {
    if sha256_hex(sink_bytes) != expected_sha256 {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink checkpoint digest",
        ));
    }
    let value = duplicate_free_json(sink_bytes)
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink JSON grammar"))?;
    let header: SinkHeader = serde_json::from_value(value.clone())
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink JSON grammar"))?;
    if header.version != 4 {
        return Ok(None);
    }
    validate_v4_common_node_body(&value, parameters)?;
    let (basis, common_node, ids) = authenticated_r49_projection(&value)?.ok_or(
        NativeDayPublicationError::InvalidRequest("sink V4 common-node grammar"),
    )?;
    let cold = value
        .get("cold_snow")
        .and_then(serde_json::Value::as_object)
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V4 common-node grammar",
        ))?;
    let terminal_ground =
        value
            .get("final_state")
            .cloned()
            .ok_or(NativeDayPublicationError::InvalidRequest(
                "sink V4 terminal ground",
            ))?;
    let terminal_snow =
        cold.get("final_snow")
            .cloned()
            .ok_or(NativeDayPublicationError::InvalidRequest(
                "sink V4 terminal snow",
            ))?;
    let terminal_cover =
        cold.get("final_cover")
            .cloned()
            .ok_or(NativeDayPublicationError::InvalidRequest(
                "sink V4 terminal cover",
            ))?;
    Ok(Some(
        openwepp_hillslope_orchestrator::DirectSuppliedNativeV2ExpectedV4 {
            sink_sha256: expected_sha256.into(),
            v4_basis: basis,
            common_node,
            event_clock_ids: ids,
            clock_cursor,
            terminal_ground,
            terminal_snow,
            terminal_cover,
        },
    ))
}

/// Authenticate the complete V7 day before projecting its restart witness.
/// This is intentionally a reader-side projection; no checkpoint data chooses
/// source, terminal owners, or retired-clock history.
pub(crate) fn authenticated_v7_checkpoint_witness(
    sink_bytes: &[u8],
    expected_sha256: &str,
    parameters: &openwepp_hillslope_orchestrator::NativeGroundParameters,
    committed_day_ordinal: u64,
    committed_day_interval_id: u64,
    clock_cursor: u64,
) -> Result<
    Option<openwepp_hillslope_orchestrator::DirectSuppliedNativeV2ExpectedV7>,
    NativeDayPublicationError,
> {
    if sha256_hex(sink_bytes) != expected_sha256 {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink checkpoint digest",
        ));
    }
    let value = duplicate_free_json(sink_bytes)
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink JSON grammar"))?;
    let header: SinkHeader = serde_json::from_value(value.clone())
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink JSON grammar"))?;
    if header.version != 7 {
        return Ok(None);
    }
    validate_v7_litter_phase_body(&value, parameters)?;
    let cold = value
        .get("cold_snow")
        .and_then(serde_json::Value::as_object)
        .ok_or(NativeDayPublicationError::InvalidRequest("sink V7 grammar"))?;
    let litter_clock_ids = value
        .pointer("/litter_phase_continuation/clock_ids")
        .cloned()
        .ok_or(NativeDayPublicationError::InvalidRequest("sink V7 grammar"))?;
    let (v4_basis, common_node, event_clock_ids) =
        authenticated_r49_projection(&value)?.unwrap_or((
            serde_json::Value::Null,
            serde_json::Value::Null,
            serde_json::Value::Array(Vec::new()),
        ));
    Ok(Some(
        openwepp_hillslope_orchestrator::DirectSuppliedNativeV2ExpectedV7 {
            sink_sha256: expected_sha256.into(),
            committed_day_ordinal,
            committed_day_interval_id,
            next_clock_ordinal: clock_cursor,
            terminal_ground: value.get("final_state").cloned().ok_or(
                NativeDayPublicationError::InvalidRequest("sink V7 terminal"),
            )?,
            terminal_snow: cold.get("final_snow").cloned().ok_or(
                NativeDayPublicationError::InvalidRequest("sink V7 terminal"),
            )?,
            terminal_cover: cold.get("final_cover").cloned().ok_or(
                NativeDayPublicationError::InvalidRequest("sink V7 terminal"),
            )?,
            litter_clock_ids,
            v4_basis,
            common_node,
            event_clock_ids,
            clock_cursor,
        },
    ))
}

fn v3_wire_object(
    v: Option<&serde_json::Value>,
) -> Result<&serde_json::Map<String, serde_json::Value>, NativeDayPublicationError> {
    v.and_then(serde_json::Value::as_object)
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V3 wire bindings",
        ))
}

#[allow(clippy::too_many_lines)] // Closed V7 admission keeps inherited bodies and retained history custody together.
/// Revision-58 closed public grammar.  It deliberately reuses the established
/// V4 reducer; this function adds no conservation path and only admits the
/// extra retained history/tag/summary custody before that reducer runs.
fn validate_v7_litter_phase_body(
    value: &serde_json::Value,
    parameters: &openwepp_hillslope_orchestrator::NativeGroundParameters,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V7 litter-phase grammar");
    let cold = value
        .get("cold_snow")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let clocks = cold
        .get("clocks")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if clocks.len() != 48 {
        return Err(bad());
    }
    let continuation = value
        .get("litter_phase_continuation")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    v3_wire_exact_object(continuation, &["clock_ids"])?;
    let ids = continuation
        .get("clock_ids")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if ids.is_empty() || ids.len() > 48 {
        return Err(bad());
    }
    let mut history_ids = Vec::new();
    for record in clocks {
        let kind = record
            .get("kind")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(bad)?;
        if kind == "litter_phase_v7" {
            v3_wire_exact_object(
                record.as_object().ok_or_else(bad)?,
                &["kind", "litter_phase"],
            )?;
            let history = record
                .get("litter_phase")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            v3_wire_exact_object(
                history,
                &[
                    "identity",
                    "request_interval_id",
                    "thermal_interval_id",
                    "cover_proposal_id",
                    "pre_snow",
                    "post_snow",
                    "pre_cover",
                    "post_cover",
                    "endpoint_receipt",
                    "ground",
                    "snow",
                    "radiation",
                    "phase_history",
                ],
            )?;
            openwepp_hillslope_orchestrator::native_energy_v4::validate_thermal_record(record)
                .map_err(|_| bad())?;
            openwepp_hillslope_orchestrator::native_energy_v4::validate_litter_phase_history_snapshots(record, parameters)
                .map_err(|_| bad())?;
            openwepp_hillslope_orchestrator::native_energy_v4::validate_litter_phase_record_snow_custody(record)
                .map_err(|_| bad())?;
            validate_v7_litter_phase_cover_checkpoint(history).map_err(|_| bad())?;
            history_ids.push(history.get("identity").cloned().ok_or_else(bad)?);
        } else if !matches!(kind, "cold_v2" | "phase_v3" | "common_node_v4") {
            return Err(bad());
        }
    }
    if history_ids != *ids {
        return Err(bad());
    }
    let common = value.get("common_node_continuation").ok_or_else(bad)?;
    let has_common = clocks
        .iter()
        .any(|record| record.get("kind") == Some(&serde_json::json!("common_node_v4")));
    if (has_common && common.is_null()) || (!has_common && !common.is_null()) {
        return Err(bad());
    }
    // Retain the exact V4 dispatcher for every inherited body.  V7 only
    // adds the litter envelope; it must not turn common-node custody into a
    // shallow tag/nullable check.
    if has_common {
        validate_v4_common_node_body(value, parameters)?;
    } else {
        v4_validate_non_common_clocks(value, clocks)?;
    }
    validate_v4_material_hourly_tail(value, cold, clocks)?;
    // The shared reducer rechecks old/new tag joins, raw history, SC47 aliases,
    // hourly bridges, material, and daily accounting under the admitted parameters.
    let accounting =
        openwepp_hillslope_output::native_daily_sink::reduce_native_daily_energy_v4(value)
            .map_err(|_| bad())?;
    let advertised: openwepp_hillslope_output::native_daily_sink::EnergyAccountingV4 =
        serde_json::from_value(value.get("energy_accounting").ok_or_else(bad)?.clone())
            .map_err(|_| bad())?;
    if accounting != advertised {
        return Err(bad());
    }
    Ok(())
}

/// Reconstruct the Revision-58 cover transaction from the public pre-cover
/// checkpoint, raw-history frost, and sealed endpoint operand.  Source binding
/// subsequently authenticates that operand; this check proves the rendered
/// post-cover checkpoint is the canonical `RightEndpoint` completion, rather
/// than an unrelated projected cover state.
#[allow(clippy::too_many_lines)] // Parse the complete wire checkpoint once before the shared typed replay.
fn validate_v7_litter_phase_cover_checkpoint(
    clock: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    use openwepp_hillslope_orchestrator::snow_cover::{
        SnowCoverCheckpointV1, SnowCoverClockIdentity, SnowCoverState, SnowMassKgM2,
        SnowReceiptIdentity,
    };
    let bad = || NativeDayPublicationError::InvalidRequest("sink V7 cover checkpoint");
    let number = |value: &serde_json::Value, key: &str| {
        value
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .filter(|value| value.is_finite())
            .ok_or_else(bad)
    };
    let integer = |value: &serde_json::Value, key: &str| {
        value
            .get(key)
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(bad)
    };
    let identity = clock.get("identity").ok_or_else(bad)?;
    let source_clock = SnowCoverClockIdentity {
        tile: integer(identity, "tile")?,
        provider: integer(identity, "provider")?,
        ordinal: integer(identity, "ordinal")?,
        exact_start_seconds: integer(identity, "exact_start_seconds")?,
        exact_end_seconds: integer(identity, "exact_end_seconds")?,
    };
    let cover = |key: &str| -> Result<SnowCoverState, NativeDayPublicationError> {
        let value = clock.get(key).ok_or_else(bad)?;
        let next = value.get("next_clock").ok_or_else(bad)?;
        SnowCoverState::restore_checkpoint_v1(&SnowCoverCheckpointV1 {
            version: 1,
            fraction: number(value, "fraction")?,
            history_kg_m2: number(value, "history_kg_m2")?,
            prior_drainage_kg_m2: number(value, "prior_drainage_kg_m2")?,
            shape_exponent: number(value, "shape_exponent")?,
            tile: integer(next, "tile")?,
            provider: integer(next, "provider")?,
            sigma_topo_m: number(value, "sigma_topo_m")?,
            clock_ordinal: integer(next, "ordinal")?,
            exact_start_seconds: integer(next, "exact_start_seconds")?,
            exact_end_seconds: integer(next, "exact_end_seconds")?,
            regime: "selected".into(),
        })
        .map_err(|_| bad())
    };
    let pre_cover = cover("pre_cover")?;
    let post_cover = cover("post_cover")?;
    if pre_cover.next_clock() != &source_clock {
        return Err(bad());
    }
    let snow_mass = |key: &str| {
        clock
            .get(key)
            .and_then(serde_json::Value::as_object)
            .and_then(|value| value.get("mass_kg_m2"))
            .and_then(serde_json::Value::as_f64)
            .filter(|value| value.is_finite())
            .ok_or_else(bad)
    };
    let pre_snow = SnowMassKgM2::new(snow_mass("pre_snow")?).map_err(|_| bad())?;
    let post_snow = SnowMassKgM2::new(snow_mass("post_snow")?).map_err(|_| bad())?;
    let endpoint = clock.get("endpoint_receipt").ok_or_else(bad)?;
    let endpoint = if endpoint.is_null() {
        None
    } else {
        let receipt_id = endpoint
            .get("receipt_id")
            .and_then(serde_json::Value::as_str)
            .filter(|id| !id.is_empty())
            .ok_or_else(bad)?
            .to_owned();
        Some((
            SnowReceiptIdentity {
                clock: source_clock.clone(),
                receipt_id,
            },
            SnowMassKgM2::new(number(endpoint, "mass_kg_m2")?).map_err(|_| bad())?,
        ))
    };
    let proposal_id = clock
        .get("cover_proposal_id")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(bad)?;
    let raw = clock
        .get("phase_history")
        .and_then(|history| history.get("whole"))
        .and_then(|whole| whole.get("raw"))
        .ok_or_else(bad)?;
    let frost = number(raw, "snow_frost_in_kg_m2")?;
    openwepp_hillslope_orchestrator::replay_litter_phase_cover(
        &openwepp_hillslope_orchestrator::LitterPhaseCoverReplay {
            pre_cover,
            post_cover,
            clock: source_clock,
            proposal_id,
            pre_snow,
            post_snow,
            endpoint,
            frost_kg_m2: frost,
        },
    )
    .map_err(|_| bad())?;
    Ok(())
}

#[allow(clippy::too_many_lines)] // V4 body admission keeps clock chronology and common-node custody together.
#[allow(clippy::items_after_statements)] // Version-gated wire-field constants remain beside the admitting branch.
fn validate_v4_common_node_body(
    value: &serde_json::Value,
    parameters: &openwepp_hillslope_orchestrator::NativeGroundParameters,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V4 common-node grammar");
    let cold = value
        .get("cold_snow")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let clocks = cold
        .get("clocks")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if clocks.len() != 48 {
        return Err(bad());
    }
    // Do not let the V4 wrapper bypass the established cold-clock grammar:
    // the common-node record replaces only its own clock, not the remaining
    // raw cold custody.  Validate every non-common clock before selecting the
    // common-node subset below.
    v4_validate_non_common_clocks(value, clocks)?;
    let continuation = value
        .get("common_node_continuation")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    const CONTINUATION: &[&str] = &[
        "clock_ids",
        "basis",
        "mass_residual_kg_m2",
        "mass_scale_kg_m2",
        "energy_residual_j_m2",
        "energy_scale_j_m2",
    ];
    v3_wire_exact_object(continuation, CONTINUATION)?;
    let ids = continuation
        .get("clock_ids")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if ids.is_empty() || ids.len() > 48 {
        return Err(bad());
    }
    let basis = continuation.get("basis").ok_or_else(bad)?;
    v4_basis(basis)?;
    if basis
        != &serde_json::json!({
            "id":"OPENWEPP_COLD_RAW_BASIS_V3",
            "sha256":"620907c850a6f374c59727c9fc144eefd6a4c12e7cd48c5f0aed057205fa8dfa",
            "primitive_sha256":"e13171a0aca3034e624acd28f860cd41c92d015cc86e5e932ffe64e7c4021464",
            "factor_sha256":"b7d2058a677ea46d7b83276ff590bc36db767ed9f0500c9c100ea1118e6571fb",
            "source_sha256":"03e2d0957ce3212c8f46b0325c28386ed92ce13d998059cef9ee767526b547a1"
        })
    {
        return Err(bad());
    }
    let mass_residual = v4_number(continuation, "mass_residual_kg_m2")?;
    let mass_scale = v4_number(continuation, "mass_scale_kg_m2")?;
    let energy_residual = v4_number(continuation, "energy_residual_j_m2")?;
    let energy_scale = v4_number(continuation, "energy_scale_j_m2")?;
    if mass_scale < 0.
        || energy_scale < 0.
        || mass_residual.abs() > 1e-9 + 1e-8 * mass_scale
        || energy_residual.abs() > 1e-6 + 1e-8 * energy_scale
    {
        return Err(bad());
    }
    let common = clocks
        .iter()
        .filter(|clock| {
            clock.get("kind") == Some(&serde_json::Value::String("common_node_v4".into()))
        })
        .collect::<Vec<_>>();
    if common.len() != ids.len() {
        return Err(bad());
    }
    let mut prior_ordinal = None;
    for (clock, id) in common.into_iter().zip(ids) {
        let ordinal = v4_clock_id(id)?;
        if prior_ordinal.is_some_and(|previous| ordinal <= previous) {
            return Err(bad());
        }
        prior_ordinal = Some(ordinal);
        let node = clock
            .get("common_node")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        const NODE: &[&str] = &[
            "identity",
            "request_interval_id",
            "thermal_interval_id",
            "cover_proposal_id",
            "prefix_elapsed_s",
            "common_elapsed_s",
            "remainder_elapsed_s",
            "pre",
            "event",
            "post",
            "basis",
            "integrals",
            "litter_drainage",
            "ground",
            "prefix_ground",
            "prefix_snow",
            "contact_snow",
            "event_ground",
            "contact_projection",
            "common_ground",
            "bare_remainder",
            "radiation",
            "endpoint_receipt",
            "pre_cover",
            "post_cover",
        ];
        v3_wire_exact_object(node, NODE)?;
        let elapsed = [
            "prefix_elapsed_s",
            "common_elapsed_s",
            "remainder_elapsed_s",
        ]
        .iter()
        .map(|key| v4_number(node, key))
        .collect::<Result<Vec<_>, _>>()?;
        if !elapsed.iter().all(|v| v.is_finite() && *v >= 0.0)
            || (elapsed.iter().sum::<f64>() - 1800.0).abs() > 1e-6
        {
            return Err(bad());
        }
        if node.get("identity") != Some(id) || node.get("basis") != Some(basis) {
            return Err(bad());
        }
        v4_common_node_state(node.get("event"), parameters)?;
        v4_common_node_state(node.get("post"), parameters)?;
        let event = v3_raw_object(node.get("event").ok_or_else(bad)?)?;
        let prefix = v3_raw_object(
            node.get("prefix_ground")
                .and_then(|g| g.get("post_state"))
                .and_then(|s| s.get("litter"))
                .ok_or_else(bad)?,
        )?;
        let snow = v3_raw_object(node.get("contact_snow").ok_or_else(bad)?)?;
        openwepp_hillslope_orchestrator::validate_native_ground_common_node_contact_report(
            &openwepp_hillslope_orchestrator::NativeGroundCommonNodeStateReport {
                snow_ice_kg_m2: v4_number(event, "snow_ice_kg_m2")?,
                litter_total_kg_m2: v4_number(event, "litter_total_kg_m2")?,
                litter_liquid_kg_m2: v4_number(event, "litter_liquid_kg_m2")?,
                litter_ice_kg_m2: v4_number(event, "litter_ice_kg_m2")?,
                enthalpy_j_m2: v4_number(event, "enthalpy_j_m2")?,
                temperature_k: v4_number(event, "temperature_k")?,
            },
            openwepp_hillslope_orchestrator::NativeGroundCommonNodeContactOperands {
                snow_mass_kg_m2: v4_number(snow, "mass_kg_m2")?,
                snow_enthalpy_j_m2: v4_number(snow, "enthalpy_j_m2")?,
                litter_total_kg_m2: v4_number(prefix, "total_water_kg_m2")?,
                litter_liquid_kg_m2: v4_number(prefix, "liquid_kg_m2")?,
                litter_enthalpy_j_m2: v4_number(prefix, "enthalpy_j_m2")?,
            },
            parameters,
        )
        .map_err(|_| bad())?;

        v4_integrals(node.get("integrals"))?;
        v4_common_gross_closure(node)?;
        v4_segment_physical(node)?;
        v4_segment_joins(node)?;
    }
    validate_v4_material_hourly_tail(value, cold, clocks)
}

/// Shared V4/V7 daily custody tail.  Version 7 changes neither SC47 owner
/// accounting nor `MaterialResidualsV4`; it only adds a clock body which the
/// existing output reducers unwrap before reconstructing these operands.
#[allow(clippy::float_cmp)] // Preserve the existing V4 exact source arithmetic for published material assertions.
fn validate_v4_material_hourly_tail(
    value: &serde_json::Value,
    cold: &serde_json::Map<String, serde_json::Value>,
    clocks: &[serde_json::Value],
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V4/V7 material/hourly custody");
    let accounting =
        openwepp_hillslope_output::native_daily_sink::reduce_native_daily_energy_v4(value)
            .map_err(|_| bad())?;
    let advertised: openwepp_hillslope_output::native_daily_sink::EnergyAccountingV4 =
        serde_json::from_value(value.get("energy_accounting").ok_or_else(bad)?.clone())
            .map_err(|_| bad())?;
    if advertised != accounting {
        return Err(bad());
    }
    for residual in [
        value.get("residuals"),
        cold.get("snow_residuals"),
        cold.get("combined_residuals"),
    ] {
        let _: openwepp_hillslope_output::native_daily_sink::MaterialResidualsV4 =
            serde_json::from_value(residual.ok_or_else(bad)?.clone()).map_err(|_| bad())?;
    }
    let material =
        openwepp_hillslope_output::native_daily_sink::reduce_native_daily_snow_material_v4(clocks)
            .map_err(|_| bad())?;
    let advertised: openwepp_hillslope_output::native_daily_sink::MaterialResidualsV4 =
        serde_json::from_value(cold.get("snow_residuals").ok_or_else(bad)?.clone())
            .map_err(|_| bad())?;
    if material != advertised {
        return Err(bad());
    }
    for key in [
        "mass_kg_m2",
        "liquid_kg_m2",
        "ice_kg_m2",
        "mass_scale_kg_m2",
        "liquid_scale_kg_m2",
        "ice_scale_kg_m2",
    ] {
        let operand = |v: &serde_json::Value| {
            v.get(key)
                .and_then(serde_json::Value::as_f64)
                .filter(|x| x.is_finite())
                .ok_or_else(bad)
        };
        if operand(cold.get("combined_residuals").ok_or_else(bad)?)?
            != operand(value.get("residuals").ok_or_else(bad)?)?
                + operand(cold.get("snow_residuals").ok_or_else(bad)?)?
        {
            return Err(bad());
        }
    }
    validate_native_raw_ground_daily(value, clocks, RawGroundEnergyScope::OwnerEpochs)
}

/// Reconstruct the three positive-duration ledgers and the one zero-duration
/// contact transformation.  In particular, `common_ground` is deliberately
/// not passed through the ordinary ground-clock closure: its litter enthalpy
/// belongs to the joint snow/litter owner for this segment.
#[allow(clippy::too_many_lines)]
#[allow(clippy::items_after_statements)] // Closed grammar constants remain adjacent to their checks.
fn v4_segment_physical(
    node: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V4 common-node grammar");
    let ground = node
        .get("ground")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let prefix = node
        .get("prefix_ground")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let common = node
        .get("common_ground")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let integrals = node
        .get("integrals")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let projection = node
        .get("contact_projection")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    if !v4_ground_shape(ground, Some("composite_surface_epochs"))
        || !v4_ground_shape(prefix, None)
        || !v4_ground_shape(common, Some("joint_surface"))
        || !valid_ground_clock_physical(prefix, 0., 0.)
    {
        return Err(bad());
    }
    let bare = match node.get("bare_remainder") {
        Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::Object(value)) => {
            let segment = value
                .get("ground")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            if !v4_ground_shape(segment, None) || !valid_ground_clock_physical(segment, 0., 0.) {
                return Err(bad());
            }
            Some(segment)
        }
        _ => return Err(bad()),
    };
    const PROJECTION: &[&str] = [
        "snow_to_litter_melt_kg_m2",
        "litter_freeze_kg_m2",
        "litter_to_snow_heat_j_m2",
        "meltwater_enthalpy_to_litter_j_m2",
    ]
    .as_slice();
    v3_wire_exact_object(projection, PROJECTION)?;
    let melt = v4_number(projection, "snow_to_litter_melt_kg_m2")?;
    let freeze = v4_number(projection, "litter_freeze_kg_m2")?;
    let contact_heat = v4_number(projection, "litter_to_snow_heat_j_m2")?;
    let melt_enthalpy = v4_number(projection, "meltwater_enthalpy_to_litter_j_m2")?;
    if melt < 0. || freeze < 0. || (melt_enthalpy - 333_600. * melt).abs() > 1e-6 {
        return Err(bad());
    }
    let pre = node
        .get("pre")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let contact_snow = node
        .get("contact_snow")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let prefix_snow = node
        .get("prefix_snow")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    const SNOW: &[&str] = [
        "mass_kg_m2",
        "enthalpy_j_m2",
        "temperature_k",
        "thickness_m",
        "density_kg_m3",
        "age_days",
    ]
    .as_slice();
    v3_wire_exact_object(contact_snow, SNOW)?;
    const PREFIX_SNOW: &[&str] = [
        "frost_kg_m2",
        "sublimation_kg_m2",
        "vapor_in_j_m2",
        "vapor_out_j_m2",
        "sw_j_m2",
        "lw_j_m2",
        "sensible_in_j_m2",
        "contact_in_j_m2",
    ]
    .as_slice();
    v3_wire_exact_object(prefix_snow, PREFIX_SNOW)?;
    for key in PREFIX_SNOW {
        let _ = v4_number(prefix_snow, key)?;
    }
    for key in [
        "mass_kg_m2",
        "enthalpy_j_m2",
        "temperature_k",
        "thickness_m",
        "density_kg_m3",
        "age_days",
    ] {
        let _ = v4_number(contact_snow, key)?;
    }
    if v4_number(contact_snow, "mass_kg_m2")? < 0.
        || v4_number(contact_snow, "temperature_k")? <= 0.
        || v4_number(contact_snow, "density_kg_m3")? <= 0.
    {
        return Err(bad());
    }
    let pre_snow = pre
        .get("snow")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    if (v4_number(contact_snow, "mass_kg_m2")?
        - (v4_number(pre_snow, "mass_kg_m2")? + v4_number(prefix_snow, "frost_kg_m2")?
            - v4_number(prefix_snow, "sublimation_kg_m2")?))
    .abs()
        > 1e-9
    {
        return Err(bad());
    }
    let event = node
        .get("event")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let post = node
        .get("post")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    // Complete literal receipt aliases are admitted by the shared SC48 reducer.
    let event_ground = node
        .get("event_ground")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    if event_ground
        .get("litter")
        .and_then(serde_json::Value::as_object)
        .is_none_or(|l| {
            [
                "total_water_kg_m2",
                "liquid_kg_m2",
                "ice_kg_m2",
                "enthalpy_j_m2",
                "temperature_k",
            ]
            .iter()
            .any(|k| v4_number(l, k).is_err())
                || (v4_number(l, "total_water_kg_m2").ok()
                    != v4_number(event, "litter_total_kg_m2").ok())
                || (v4_number(l, "liquid_kg_m2").ok()
                    != v4_number(event, "litter_liquid_kg_m2").ok())
                || (v4_number(l, "ice_kg_m2").ok() != v4_number(event, "litter_ice_kg_m2").ok())
                || (v4_number(l, "enthalpy_j_m2").ok() != v4_number(event, "enthalpy_j_m2").ok())
        })
    {
        return Err(bad());
    }
    // Keep the mass fold explicit; the split avoids trusting the aggregate melt.
    let expected_post = v4_number(pre_snow, "mass_kg_m2")?
        + v4_number(prefix_snow, "frost_kg_m2")?
        + v4_number(integrals, "snow_ice_vapor_in_kg_m2")?
        - v4_number(prefix_snow, "sublimation_kg_m2")?
        - v4_number(integrals, "snow_ice_vapor_out_kg_m2")?
        - melt
        - v4_number(integrals, "melt_kg_m2")?;
    if (expected_post - v4_number(post, "snow_ice_kg_m2")?).abs() > 1e-9 {
        return Err(bad());
    }
    v4_sum_ground_segments(ground, prefix, common, bare, contact_heat, freeze)?;
    Ok(())
}

fn v4_ground_shape(
    ground: &serde_json::Map<String, serde_json::Value>,
    owner: Option<&str>,
) -> bool {
    match (owner, ground.get("energy_owner")) {
        (Some(expected), Some(serde_json::Value::String(actual))) if actual == expected => {
            let mut ordinary = ground.clone();
            ordinary.remove("energy_owner");
            valid_ground_clock_shape(&ordinary)
        }
        (None, None) => valid_ground_clock_shape(ground),
        _ => false,
    }
}

fn v4_sum_ground_segments(
    whole: &serde_json::Map<String, serde_json::Value>,
    prefix: &serde_json::Map<String, serde_json::Value>,
    common: &serde_json::Map<String, serde_json::Value>,
    bare: Option<&serde_json::Map<String, serde_json::Value>>,
    projection_heat: f64,
    projection_freeze: f64,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V4 common-node grammar");
    let segments = [Some(prefix), Some(common), bare];
    for key in ["top_litter_debit_j_m2", "top_soil_credit_j_m2"] {
        let sum = segments
            .iter()
            .flatten()
            .map(|s| ground_clock_number(s, key).ok_or_else(bad))
            .collect::<Result<Vec<_>, _>>()?
            .iter()
            .sum::<f64>();
        if (ground_clock_number(whole, key).ok_or_else(bad)? - sum).abs() > 1e-6 {
            return Err(bad());
        }
    }
    if (ground_clock_number(whole, "snow_contact_out_j_m2").ok_or_else(bad)?
        - (segments
            .iter()
            .flatten()
            .map(|s| ground_clock_number(s, "snow_contact_out_j_m2").unwrap_or(f64::NAN))
            .sum::<f64>()
            + projection_heat))
        .abs()
        > 1e-6
    {
        return Err(bad());
    }
    for key in V3_LEDGER_FIELDS {
        let sum = segments
            .iter()
            .flatten()
            .map(|s| {
                ground_clock_number(
                    s.get("ledger")
                        .and_then(serde_json::Value::as_object)
                        .unwrap_or(&serde_json::Map::new()),
                    key,
                )
                .unwrap_or(f64::NAN)
            })
            .sum::<f64>();
        if (ground_clock_number(
            whole
                .get("ledger")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?,
            key,
        )
        .ok_or_else(bad)?
            - (sum
                + if *key == "litter_freeze_kg_m2" {
                    projection_freeze
                } else {
                    0.
                }))
        .abs()
            > 1e-6
        {
            return Err(bad());
        }
    }
    for key in [
        "internal_owner_debits_j_m2",
        "internal_receiver_credits_j_m2",
        "soil_melt_kg_m2",
        "soil_freeze_kg_m2",
    ] {
        let total = whole
            .get(key)
            .and_then(serde_json::Value::as_array)
            .ok_or_else(bad)?;
        for (index, item) in total.iter().enumerate() {
            let sum = segments
                .iter()
                .flatten()
                .map(|s| {
                    s.get(key)
                        .and_then(serde_json::Value::as_array)
                        .and_then(|v| v.get(index))
                        .and_then(serde_json::Value::as_f64)
                        .unwrap_or(f64::NAN)
                })
                .sum::<f64>();
            if (item.as_f64().unwrap_or(f64::NAN) - sum).abs() > 1e-6 {
                return Err(bad());
            }
        }
    }
    Ok(())
}

#[allow(clippy::items_after_statements)] // Wire-field constants remain adjacent to their version-gated grammar branch.
#[allow(clippy::float_cmp)] // V4 gross receipt equality is an exact serialized custody predicate.
fn v4_common_gross_closure(
    node: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V4 common-node grammar");
    let event = node
        .get("event")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let post = node
        .get("post")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let integrals = node
        .get("integrals")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let drainage = node.get("litter_drainage").ok_or_else(bad)?;
    let mass = v4_number(integrals, "drainage_kg_m2")?;
    let energy = v4_number(integrals, "drainage_enthalpy_j_m2")?;
    if mass != v4_number(integrals, "melt_kg_m2")?
        || energy != v4_number(integrals, "melt_kg_m2")? * 333_600.0
    {
        return Err(bad());
    }
    if drainage.is_null() {
        if mass != 0. || energy != 0. {
            return Err(bad());
        }
    } else {
        let drainage = drainage.as_object().ok_or_else(bad)?;
        if drainage
            .get("receiver_id")
            .and_then(serde_json::Value::as_str)
            != Some("litter")
            || v4_number(drainage, "mass_kg_m2")? != mass
            || v4_number(drainage, "enthalpy_j_m2")? != energy
        {
            return Err(bad());
        }
    }
    let snow_residual = v4_number(post, "snow_ice_kg_m2")?
        - v4_number(event, "snow_ice_kg_m2")?
        - (v4_number(integrals, "snow_ice_vapor_in_kg_m2")?
            - v4_number(integrals, "snow_ice_vapor_out_kg_m2")?
            - v4_number(integrals, "melt_kg_m2")?);
    let scale = v4_number(event, "snow_ice_kg_m2")?.abs()
        + v4_number(post, "snow_ice_kg_m2")?.abs()
        + v4_number(integrals, "snow_ice_vapor_in_kg_m2")?.abs()
        + v4_number(integrals, "snow_ice_vapor_out_kg_m2")?.abs()
        + v4_number(integrals, "melt_kg_m2")?.abs();
    if snow_residual.abs() > 1e-9 + 1e-8 * scale {
        return Err(bad());
    }
    Ok(())
}

#[allow(clippy::items_after_statements)] // Wire-field constants remain adjacent to their version-gated grammar branch.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Exact JSON clock seconds are range-checked by the enclosing V4 grammar.
#[allow(clippy::too_many_lines)] // Existing cold and phase admission remain together in chronological order.
fn v4_validate_non_common_clocks(
    value: &serde_json::Value,
    clocks: &[serde_json::Value],
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V4 common-node grammar");
    let mut previous_end = None;
    let mut previous_post_snow: Option<&serde_json::Value> = None;
    let mut previous_post_cover: Option<&serde_json::Value> = None;
    for (index, clock) in clocks.iter().enumerate() {
        let object = clock.as_object().ok_or_else(bad)?;
        let kind = object
            .get("kind")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(bad)?;
        if kind == "litter_phase_v7"
            && value.get("version").and_then(serde_json::Value::as_u64) != Some(7)
        {
            return Err(bad());
        }
        if kind == "common_node_v4" {
            v3_wire_exact_object(object, &["kind", "common_node"])?;
            // The common record has its own joined-clock checks below.  It
            // still participates in chronology, so retain its endpoint.
            let node = object
                .get("common_node")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            let identity = node
                .get("identity")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            let start = v4_number(identity, "exact_start_seconds")? as u64;
            let end = v4_number(identity, "exact_end_seconds")? as u64;
            if end.checked_sub(start) != Some(1800)
                || previous_end.is_some_and(|prior| prior != start)
            {
                return Err(bad());
            }
            previous_end = Some(end);
            previous_post_snow = None;
            previous_post_cover = None;
            continue;
        }
        if kind == "phase_v3" {
            let header = validate_v3_phase_clock_header(
                value,
                clock,
                index,
                &mut previous_end,
                previous_post_snow,
                previous_post_cover,
            )?;
            let ordinal = header.ordinal;
            let identity_fields = V3_CLOCK_IDENTITY_FIELDS;

            let phase = object
                .get("phase")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            let remainder = validate_v3_phase_timing(phase)?;
            let integrals = phase
                .get("integrals")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            validate_v3_phase_integral_fields(integrals)?;
            let (drainage_mass, drainage_enthalpy) =
                validate_v3_phase_integral_physics(integrals, remainder)?;
            validate_v3_phase_snow_states(phase)?;
            let identity = phase
                .get("identity")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            if identity.len() != identity_fields.len()
                || identity_fields.iter().any(|k| !identity.contains_key(*k))
            {
                return Err(bad());
            }

            validate_v3_phase_age_history(value, phase, identity, ordinal, integrals)?;
            validate_v3_phase_drainage(phase, drainage_mass, drainage_enthalpy)?;
            let ground = phase
                .get("ground")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            if !valid_ground_clock_physical(ground, drainage_mass, drainage_enthalpy) {
                return Err(bad());
            }
            validate_v3_phase_ground_states(ground)?;
            let ledger = ground["ledger"].as_object().ok_or_else(bad)?;
            validate_v3_phase_ground_ledger(ground, ledger)?;
            validate_v3_phase_ground_receivers(ground, ledger, drainage_mass, drainage_enthalpy)?;
            validate_v3_phase_cover(phase, identity, ordinal, identity_fields)?;
            if phase["post_cover"]["prior_drainage_kg_m2"].as_f64() != Some(drainage_mass) {
                return Err(bad());
            }
            validate_v3_phase_radiation(value, phase, identity, ordinal)?;
            validate_v3_phase_endpoint(value, phase, identity, ordinal)?;

            previous_post_snow = header.body.get("post_snow");
            previous_post_cover = header.body.get("post_cover");
            continue;
        }
        if !matches!(kind, "cold_v2" | "litter_phase_v7") {
            return Err(bad());
        }
        let header = validate_v3_phase_clock_header(
            value,
            clock,
            index,
            &mut previous_end,
            previous_post_snow,
            previous_post_cover,
        )
        .map_err(|_| bad())?;
        let fields = V3_COLD_CLOCK_FIELDS;
        if header.body.len() != fields.len() + usize::from(kind == "litter_phase_v7")
            || fields.iter().any(|key| !header.body.contains_key(*key))
            || (kind == "litter_phase_v7" && !header.body.contains_key("phase_history"))
        {
            return Err(bad());
        }
        validate_v3_cold_snow_states(header.body).map_err(|_| bad())?;
        validate_v3_cold_fluxes(header.body).map_err(|_| bad())?;
        validate_v3_cold_cover(
            header.body,
            header.identity,
            header.ordinal,
            header.end,
            V3_CLOCK_IDENTITY_FIELDS,
        )
        .map_err(|_| bad())?;
        validate_v3_cold_radiation_endpoint(
            value,
            header.body,
            header.identity,
            header.ordinal,
            header.start,
            header.end,
        )
        .map_err(|_| bad())?;
        previous_post_snow = header.body.get("post_snow");
        previous_post_cover = header.body.get("post_cover");
    }
    Ok(())
}

fn v4_number(
    object: &serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Result<f64, NativeDayPublicationError> {
    object
        .get(key)
        .and_then(serde_json::Value::as_f64)
        .filter(|value| value.is_finite())
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V4 common-node grammar",
        ))
}

#[allow(clippy::items_after_statements)] // Wire-field constants remain adjacent to their version-gated grammar branch.
fn v4_basis(value: &serde_json::Value) -> Result<(), NativeDayPublicationError> {
    let object = value
        .as_object()
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V4 common-node grammar",
        ))?;
    const FIELDS: &[&str] = &[
        "id",
        "sha256",
        "primitive_sha256",
        "factor_sha256",
        "source_sha256",
    ];
    v3_wire_exact_object(object, FIELDS)?;
    if object
        .get("id")
        .and_then(serde_json::Value::as_str)
        .is_none_or(str::is_empty)
        || [
            "sha256",
            "primitive_sha256",
            "factor_sha256",
            "source_sha256",
        ]
        .iter()
        .any(|key| {
            !object
                .get(*key)
                .and_then(serde_json::Value::as_str)
                .is_some_and(is_digest)
        })
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V4 common-node grammar",
        ));
    }
    Ok(())
}

#[allow(clippy::float_cmp)] // Exact 1800-s duration is a serialized clock-custody identity.
fn v4_clock_id(value: &serde_json::Value) -> Result<u64, NativeDayPublicationError> {
    let object = value
        .as_object()
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V4 common-node grammar",
        ))?;
    v3_wire_exact_object(
        object,
        &[
            "tile",
            "provider",
            "ordinal",
            "exact_start_seconds",
            "exact_end_seconds",
        ],
    )?;
    if object
        .get("tile")
        .and_then(serde_json::Value::as_u64)
        .is_none()
        || object
            .get("provider")
            .and_then(serde_json::Value::as_u64)
            .is_none()
    {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V4 common-node grammar",
        ));
    }
    let start = v4_number(object, "exact_start_seconds")?;
    let end = v4_number(object, "exact_end_seconds")?;
    if end - start != 1800. {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V4 common-node grammar",
        ));
    }
    object
        .get("ordinal")
        .and_then(serde_json::Value::as_u64)
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V4 common-node grammar",
        ))
}

#[allow(clippy::items_after_statements)] // Wire-field constants remain adjacent to their version-gated grammar branch.
fn v4_common_node_state(
    value: Option<&serde_json::Value>,
    parameters: &openwepp_hillslope_orchestrator::NativeGroundParameters,
) -> Result<(), NativeDayPublicationError> {
    let object = value.and_then(serde_json::Value::as_object).ok_or(
        NativeDayPublicationError::InvalidRequest("sink V4 common-node grammar"),
    )?;
    const FIELDS: &[&str] = &[
        "snow_ice_kg_m2",
        "litter_total_kg_m2",
        "litter_liquid_kg_m2",
        "litter_ice_kg_m2",
        "enthalpy_j_m2",
        "temperature_k",
    ];
    v3_wire_exact_object(object, FIELDS)?;
    let report = openwepp_hillslope_orchestrator::NativeGroundCommonNodeStateReport {
        snow_ice_kg_m2: v4_number(object, "snow_ice_kg_m2")?,
        litter_total_kg_m2: v4_number(object, "litter_total_kg_m2")?,
        litter_liquid_kg_m2: v4_number(object, "litter_liquid_kg_m2")?,
        litter_ice_kg_m2: v4_number(object, "litter_ice_kg_m2")?,
        enthalpy_j_m2: v4_number(object, "enthalpy_j_m2")?,
        temperature_k: v4_number(object, "temperature_k")?,
    };
    openwepp_hillslope_orchestrator::validate_native_ground_common_node_state_report(
        &report, parameters,
    )
    .map_err(|_| NativeDayPublicationError::InvalidRequest("sink V4 common-node grammar"))
}

#[allow(clippy::items_after_statements)] // Wire-field constants remain adjacent to their version-gated grammar branch.
fn v4_integrals(value: Option<&serde_json::Value>) -> Result<(), NativeDayPublicationError> {
    let object = value.and_then(serde_json::Value::as_object).ok_or(
        NativeDayPublicationError::InvalidRequest("sink V4 common-node grammar"),
    )?;
    const FIELDS: &[&str] = &[
        "snow_ice_vapor_in_kg_m2",
        "snow_ice_vapor_out_kg_m2",
        "litter_liquid_vapor_in_kg_m2",
        "litter_liquid_vapor_out_kg_m2",
        "litter_ice_vapor_in_kg_m2",
        "litter_ice_vapor_out_kg_m2",
        "melt_kg_m2",
        "freeze_kg_m2",
        "drainage_kg_m2",
        "drainage_enthalpy_j_m2",
        "snow_sw_j_m2",
        "snow_lw_j_m2",
        "litter_sw_j_m2",
        "litter_lw_j_m2",
        "sensible_j_m2",
        "snow_sensible_j_m2",
        "litter_sensible_j_m2",
        "soil_top_debit_j_m2",
        "soil_top_credit_j_m2",
        "ice_vapor_in_j_m2",
        "ice_vapor_out_j_m2",
        "liquid_vapor_in_j_m2",
        "liquid_vapor_out_j_m2",
        "litter_ice_vapor_in_j_m2",
        "litter_ice_vapor_out_j_m2",
    ];
    v3_wire_exact_object(object, FIELDS)?;
    for key in FIELDS {
        let _ = v4_number(object, key)?;
    }
    for key in [
        "snow_ice_vapor_in_kg_m2",
        "snow_ice_vapor_out_kg_m2",
        "litter_liquid_vapor_in_kg_m2",
        "litter_liquid_vapor_out_kg_m2",
        "litter_ice_vapor_in_kg_m2",
        "litter_ice_vapor_out_kg_m2",
        "melt_kg_m2",
        "freeze_kg_m2",
        "drainage_kg_m2",
        "ice_vapor_in_j_m2",
        "ice_vapor_out_j_m2",
        "liquid_vapor_in_j_m2",
        "liquid_vapor_out_j_m2",
        "litter_ice_vapor_in_j_m2",
        "litter_ice_vapor_out_j_m2",
    ] {
        if v4_number(object, key)? < 0. {
            return Err(NativeDayPublicationError::InvalidRequest(
                "sink V4 common-node grammar",
            ));
        }
    }
    Ok(())
}

#[allow(clippy::float_cmp)] // Serialized remainder duration is an exact V4 clock-custody identity.
fn v4_segment_joins(
    node: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V4 common-node grammar");
    let ground = node
        .get("ground")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let prefix = node
        .get("prefix_ground")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let common = node
        .get("common_ground")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    if prefix.get("pre_state") != ground.get("pre_state")
        || common.get("pre_state") != node.get("event_ground")
    {
        return Err(bad());
    }
    match node.get("bare_remainder") {
        Some(serde_json::Value::Null) => {
            if common.get("post_state") != ground.get("post_state") {
                return Err(bad());
            }
        }
        Some(serde_json::Value::Object(bare)) => {
            const BARE: &[&str] = &["elapsed_s", "ground"];
            v3_wire_exact_object(bare, BARE)?;
            if v4_number(bare, "elapsed_s")? != v4_number(node, "remainder_elapsed_s")? {
                return Err(bad());
            }
            let bare_ground = bare
                .get("ground")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            if bare_ground.get("pre_state") != common.get("post_state")
                || bare_ground.get("post_state") != ground.get("post_state")
            {
                return Err(bad());
            }
        }
        _ => return Err(bad()),
    }
    Ok(())
}

fn v3_wire_array(
    v: Option<&serde_json::Value>,
) -> Result<&Vec<serde_json::Value>, NativeDayPublicationError> {
    v.and_then(serde_json::Value::as_array)
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V3 wire bindings",
        ))
}

fn v3_wire_exact_object(
    object: &serde_json::Map<String, serde_json::Value>,
    expected: &[&str],
) -> Result<(), NativeDayPublicationError> {
    if object.len() != expected.len() || expected.iter().any(|key| !object.contains_key(*key)) {
        return Err(NativeDayPublicationError::InvalidRequest(
            "sink V3 wire bindings",
        ));
    }
    Ok(())
}

fn same_f64(left: f64, right: f64) -> bool {
    left.partial_cmp(&right) == Some(std::cmp::Ordering::Equal)
}

fn v3_raw_object(
    value: &serde_json::Value,
) -> Result<&serde_json::Map<String, serde_json::Value>, NativeDayPublicationError> {
    value
        .as_object()
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V3 raw ground daily closure",
        ))
}

const V3_DIAGNOSTICS_FIELDS: &[&str] = &[
    "gross_freeze_kg_m2",
    "gross_melt_kg_m2",
    "hourly",
    "vapor_energy_in_j_m2",
    "vapor_energy_out_j_m2",
    "wb14_partitions",
];
const V3_HOUR_FIELDS: &[&str] = &[
    "edges",
    "hour_ordinal",
    "internal_owner_debits_j_m2",
    "internal_receiver_credits_j_m2",
    "interval_id",
    "ledger",
    "post_state",
    "pre_state",
    "receipt_id",
    "snow_contact_out_j_m2",
    "soil_freeze_kg_m2",
    "soil_melt_kg_m2",
    "top_litter_debit_j_m2",
    "top_soil_credit_j_m2",
    "transport_soil_freeze_kg_m2",
    "transport_soil_melt_kg_m2",
];
const V3_LEDGER_FIELDS: &[&str] = &[
    "drain_energy_out_j_m2",
    "drain_mass_out_kg_m2",
    "ice_energy_in_j_m2",
    "ice_energy_out_j_m2",
    "ice_in_kg_m2",
    "ice_out_kg_m2",
    "liquid_energy_in_j_m2",
    "liquid_energy_out_j_m2",
    "liquid_in_kg_m2",
    "liquid_out_kg_m2",
    "litter_freeze_kg_m2",
    "litter_melt_kg_m2",
    "q_lw_j_m2",
    "q_sw_j_m2",
    "rain_energy_in_j_m2",
    "rain_mass_in_kg_m2",
    "sensible_j_m2",
    "vapor_energy_in_j_m2",
    "vapor_energy_out_j_m2",
];
const V3_PARTITION_FIELDS: &[&str] = &[
    "hour_ordinal",
    "infiltration_j_m2",
    "infiltration_kg_m2",
    "ingress_j_m2",
    "ingress_kg_m2",
    "retention_j_m2",
    "retention_kg_m2",
    "runoff_j_m2",
    "runoff_kg_m2",
];
const V3_AUTHORITATIVE_FIELDS: &[&str] = &[
    "external_egress_energy_j_m2",
    "external_egress_mass_kg_m2",
    "external_ingress_energy_j_m2",
    "external_ingress_mass_kg_m2",
    "floor_drain_energy_out_j_m2",
    "floor_drain_mass_out_kg_m2",
    "ice_energy_in_j_m2",
    "ice_energy_out_j_m2",
    "internal_credit_energy_j_m2",
    "internal_credit_mass_kg_m2",
    "internal_debit_energy_j_m2",
    "internal_debit_mass_kg_m2",
    "liquid_energy_in_j_m2",
    "liquid_energy_out_j_m2",
    "plant_export_energy_credit_j_m2",
    "plant_export_energy_debit_j_m2",
    "plant_export_mass_credit_kg_m2",
    "plant_export_mass_debit_kg_m2",
    "q_lw_j_m2",
    "q_sw_j_m2",
    "rain_energy_in_j_m2",
    "rain_mass_in_kg_m2",
    "sensible_j_m2",
    "vapor_ice_mass_in_kg_m2",
    "vapor_ice_mass_out_kg_m2",
    "vapor_liquid_mass_in_kg_m2",
    "vapor_liquid_mass_out_kg_m2",
];
const V3_RESIDUAL_FIELDS: &[&str] = &[
    "energy_j_m2",
    "energy_scale_j_m2",
    "ice_kg_m2",
    "ice_scale_kg_m2",
    "liquid_kg_m2",
    "liquid_scale_kg_m2",
    "mass_kg_m2",
    "mass_scale_kg_m2",
];

fn validate_v3_wire_bindings(value: &serde_json::Value) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 wire bindings");
    let diagnostics = v3_wire_object(value.get("diagnostics"))?;
    v3_wire_exact_object(diagnostics, V3_DIAGNOSTICS_FIELDS)?;
    v3_wire_exact_object(
        v3_wire_object(value.get("authoritative"))?,
        V3_AUTHORITATIVE_FIELDS,
    )?;
    v3_wire_exact_object(v3_wire_object(value.get("residuals"))?, V3_RESIDUAL_FIELDS)?;
    let requests = v3_wire_array(value.get("requests"))?;
    let rain = v3_wire_array(value.get("rain_receipts"))?;
    for request in requests {
        if !v3_wire_object(Some(request))?
            .get("boundary")
            .and_then(serde_json::Value::as_object)
            .is_some_and(|boundary| boundary.contains_key("canopy_provider_id"))
        {
            return Err(bad());
        }
    }
    let hourly = diagnostics
        .get("hourly")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let partitions = diagnostics
        .get("wb14_partitions")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if [requests.len(), rain.len(), hourly.len(), partitions.len()]
        .iter()
        .any(|n| *n != 24)
    {
        return Err(bad());
    }
    validate_v3_wire_typed_and_hourly(value, requests, rain, hourly, partitions)
}

fn validate_v3_wire_typed_and_hourly(
    value: &serde_json::Value,
    requests: &[serde_json::Value],
    rain: &[serde_json::Value],
    hourly: &[serde_json::Value],
    partitions: &[serde_json::Value],
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 wire bindings");
    // These public wire declarations own the recursive request/rain/binding
    // and plant-free grammar, including their provenance children.
    let decode = |field: &str| value.get(field).cloned().ok_or_else(bad);
    let binding = serde_json::from_value::<
        openwepp_hillslope_orchestrator::supplied_native_contract::Binding,
    >(decode("binding")?)
    .map_err(|_| bad())?;
    let identity = serde_json::from_value::<openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeEnvelopeDayIdentity>(decode("identity")?)
        .map_err(|_| bad())?;
    let plant = serde_json::from_value::<
        openwepp_hillslope_orchestrator::supplied_native_contract::PlantFreeDay,
    >(decode("plant_free")?)
    .map_err(|_| bad())?;
    let requests_typed = serde_json::from_value::<Vec<openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeEnvelopeRequest>>(decode("requests")?)
        .map_err(|_| bad())?;
    let rain_typed = serde_json::from_value::<Vec<openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeEnvelopeRainReceipt>>(decode("rain_receipts")?)
        .map_err(|_| bad())?;
    openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeDayEnvelope::validate_published_parts(
        &binding,
        &identity,
        &requests_typed,
        &rain_typed,
    )
    .map_err(|_| bad())?;
    let qualified_plant =
        openwepp_hillslope_orchestrator::supplied_native_contract::QualifiedPlantFreeDay::try_new(
            plant,
        )
        .map_err(|_| bad())?;
    let plant = qualified_plant.declaration();
    if Some(binding.run_id) != value["sink_id"]["run_id"].as_u64()
        || Some(identity.day_ordinal) != value["sink_id"]["day_ordinal"].as_u64()
        || Some(identity.day_interval_id) != value["sink_id"]["day_interval_id"].as_u64()
        || identity.utc_date != value["identity"]["utc_date"].as_str().unwrap_or_default()
        || plant.binding != binding
        || plant.day_ordinal != identity.day_ordinal
        || plant.utc_date != identity.utc_date
        || plant.support_start_epoch_s != identity.start_epoch_s
        || plant.support_end_epoch_s != identity.end_epoch_s
    {
        return Err(bad());
    }
    for h in 0..24 {
        let request = v3_wire_object(requests.get(h))?;
        let receipt = v3_wire_object(rain.get(h))?;
        let hour = v3_wire_object(hourly.get(h))?;
        let partition = v3_wire_object(partitions.get(h))?;
        v3_wire_exact_object(hour, V3_HOUR_FIELDS)?;
        let ledger = v3_wire_object(hour.get("ledger"))?;
        v3_wire_exact_object(ledger, V3_LEDGER_FIELDS)?;
        v3_wire_exact_object(partition, V3_PARTITION_FIELDS)?;
        let ordinal = u64::try_from(h).map_err(|_| bad())?;
        let interval = request
            .get("interval_id")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(bad)?;
        if hour.get("hour_ordinal").and_then(serde_json::Value::as_u64) != Some(ordinal)
            || receipt
                .get("hour_ordinal")
                .and_then(serde_json::Value::as_u64)
                != Some(ordinal)
            || partition
                .get("hour_ordinal")
                .and_then(serde_json::Value::as_u64)
                != Some(ordinal)
            || hour.get("interval_id").and_then(serde_json::Value::as_u64) != Some(interval)
            || receipt
                .get("interval_id")
                .and_then(serde_json::Value::as_u64)
                != Some(interval)
            || hour.get("receipt_id") != receipt.get("receipt_id")
            || ledger.get("rain_mass_in_kg_m2") != receipt.get("mass_kg_m2")
            || ledger.get("rain_energy_in_j_m2") != receipt.get("enthalpy_j_m2")
        {
            return Err(bad());
        }
    }
    Ok(())
}

pub(crate) fn duplicate_free_json(bytes: &[u8]) -> Result<serde_json::Value, serde_json::Error> {
    struct Strict;
    impl<'de> de::DeserializeSeed<'de> for Strict {
        type Value = serde_json::Value;
        fn deserialize<D>(self, d: D) -> Result<Self::Value, D::Error>
        where
            D: Deserializer<'de>,
        {
            d.deserialize_any(Strict)
        }
    }
    impl<'de> serde::de::Visitor<'de> for Strict {
        type Value = serde_json::Value;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("duplicate-free JSON")
        }
        fn visit_bool<E>(self, v: bool) -> Result<Self::Value, E> {
            Ok(serde_json::Value::Bool(v))
        }
        fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            Ok(serde_json::Value::Number(v.into()))
        }
        fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            Ok(serde_json::Value::Number(v.into()))
        }
        fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            serde_json::Number::from_f64(v)
                .map(serde_json::Value::Number)
                .ok_or_else(|| E::custom("nonfinite"))
        }
        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E> {
            Ok(serde_json::Value::String(v.into()))
        }
        fn visit_string<E>(self, v: String) -> Result<Self::Value, E> {
            Ok(serde_json::Value::String(v))
        }
        fn visit_unit<E>(self) -> Result<Self::Value, E> {
            Ok(serde_json::Value::Null)
        }
        fn visit_none<E>(self) -> Result<Self::Value, E> {
            Ok(serde_json::Value::Null)
        }
        fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
        where
            A: de::SeqAccess<'de>,
        {
            let mut out = Vec::new();
            while let Some(v) = seq.next_element_seed(Strict)? {
                out.push(v);
            }
            Ok(serde_json::Value::Array(out))
        }
        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
            A: de::MapAccess<'de>,
        {
            let mut out = serde_json::Map::new();
            while let Some(k) = map.next_key::<String>()? {
                let v = map.next_value_seed(Strict)?;
                if out.insert(k, v).is_some() {
                    return Err(de::Error::custom("duplicate JSON key"));
                }
            }
            Ok(serde_json::Value::Object(out))
        }
    }
    let mut de = serde_json::Deserializer::from_slice(bytes);
    de.deserialize_any(Strict)
}

fn valid_ground_clock_shape(ground: &serde_json::Map<String, serde_json::Value>) -> bool {
    const GROUND: &[&str] = &[
        "pre_state",
        "post_state",
        "ledger",
        "top_litter_debit_j_m2",
        "top_soil_credit_j_m2",
        "internal_owner_debits_j_m2",
        "internal_receiver_credits_j_m2",
        "soil_melt_kg_m2",
        "soil_freeze_kg_m2",
        "snow_contact_out_j_m2",
    ];
    if ground.len() != GROUND.len() || GROUND.iter().any(|key| !ground.contains_key(*key)) {
        return false;
    }
    let finite = |value: &serde_json::Value| value.as_f64().is_some_and(f64::is_finite);
    for name in ["pre_state", "post_state"] {
        let Some(state) = ground.get(name).and_then(serde_json::Value::as_object) else {
            return false;
        };
        if !valid_ground_clock_state_shape(state) {
            return false;
        }
    }
    if !valid_ground_clock_ledger_shape(ground) {
        return false;
    }
    for key in [
        "top_litter_debit_j_m2",
        "top_soil_credit_j_m2",
        "snow_contact_out_j_m2",
    ] {
        if !ground.get(key).is_some_and(finite) {
            return false;
        }
    }
    for key in [
        "internal_owner_debits_j_m2",
        "internal_receiver_credits_j_m2",
    ] {
        if ground
            .get(key)
            .and_then(serde_json::Value::as_array)
            .is_none_or(|v| v.len() != 9 || v.iter().any(|x| !finite(x)))
        {
            return false;
        }
    }
    for key in ["soil_melt_kg_m2", "soil_freeze_kg_m2"] {
        if ground
            .get(key)
            .and_then(serde_json::Value::as_array)
            .is_none_or(|v| {
                v.len() != 10
                    || v.iter()
                        .any(|x| x.as_f64().is_none_or(|n| !n.is_finite() || n < 0.))
            })
        {
            return false;
        }
    }
    true
}

fn valid_ground_clock_state_shape(state: &serde_json::Map<String, serde_json::Value>) -> bool {
    const LITTER: &[&str] = &[
        "total_water_kg_m2",
        "capacity_state",
        "liquid_kg_m2",
        "ice_kg_m2",
        "enthalpy_j_m2",
        "temperature_k",
    ];
    const SOIL: &[&str] = &[
        "total_water_kg_m2",
        "liquid_kg_m2",
        "ice_kg_m2",
        "enthalpy_j_m2",
        "temperature_k",
    ];
    let finite = |value: &serde_json::Value| value.as_f64().is_some_and(f64::is_finite);
    if state.len() != 2 || !state.contains_key("litter") || !state.contains_key("soil") {
        return false;
    }
    let Some(litter) = state.get("litter").and_then(serde_json::Value::as_object) else {
        return false;
    };
    if litter.len() != LITTER.len()
        || LITTER.iter().any(|key| !litter.contains_key(*key))
        || !matches!(
            litter
                .get("capacity_state")
                .and_then(serde_json::Value::as_str),
            Some("Free" | "CapacityActive")
        )
    {
        return false;
    }
    for key in ["total_water_kg_m2", "liquid_kg_m2", "ice_kg_m2"] {
        if litter
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .is_none_or(|x| !x.is_finite() || x < 0.)
        {
            return false;
        }
    }
    if !finite(&litter["enthalpy_j_m2"])
        || litter["temperature_k"]
            .as_f64()
            .is_none_or(|x| !x.is_finite() || x <= 0.)
    {
        return false;
    }
    let Some(soil) = state.get("soil").and_then(serde_json::Value::as_array) else {
        return false;
    };
    if soil.len() != 10 {
        return false;
    }
    for layer in soil {
        let Some(layer) = layer.as_object() else {
            return false;
        };
        if layer.len() != SOIL.len() || SOIL.iter().any(|key| !layer.contains_key(*key)) {
            return false;
        }
        for key in ["total_water_kg_m2", "liquid_kg_m2", "ice_kg_m2"] {
            if layer
                .get(key)
                .and_then(serde_json::Value::as_f64)
                .is_none_or(|x| !x.is_finite() || x < 0.)
            {
                return false;
            }
        }
        if !finite(&layer["enthalpy_j_m2"])
            || layer["temperature_k"]
                .as_f64()
                .is_none_or(|x| !x.is_finite() || x <= 0.)
        {
            return false;
        }
    }
    true
}

fn valid_ground_clock_ledger_shape(ground: &serde_json::Map<String, serde_json::Value>) -> bool {
    const LEDGER: &[&str] = &[
        "liquid_in_kg_m2",
        "liquid_out_kg_m2",
        "ice_in_kg_m2",
        "ice_out_kg_m2",
        "rain_mass_in_kg_m2",
        "drain_mass_out_kg_m2",
        "liquid_energy_in_j_m2",
        "liquid_energy_out_j_m2",
        "ice_energy_in_j_m2",
        "ice_energy_out_j_m2",
        "rain_energy_in_j_m2",
        "drain_energy_out_j_m2",
        "vapor_energy_in_j_m2",
        "vapor_energy_out_j_m2",
        "litter_melt_kg_m2",
        "litter_freeze_kg_m2",
        "q_sw_j_m2",
        "q_lw_j_m2",
        "sensible_j_m2",
    ];
    let finite = |value: &serde_json::Value| value.as_f64().is_some_and(f64::is_finite);
    let Some(ledger) = ground.get("ledger").and_then(serde_json::Value::as_object) else {
        return false;
    };
    if ledger.len() != LEDGER.len()
        || LEDGER
            .iter()
            .any(|key| !ledger.get(*key).is_some_and(finite))
    {
        return false;
    }
    // Only gross material magnitudes are nonnegative.  Every enthalpy
    // receipt/storage term has the NG signed convention, including liquid
    // and ice donor/receiver values.
    if [
        "liquid_in_kg_m2",
        "liquid_out_kg_m2",
        "ice_in_kg_m2",
        "ice_out_kg_m2",
        "rain_mass_in_kg_m2",
        "drain_mass_out_kg_m2",
        "litter_melt_kg_m2",
        "litter_freeze_kg_m2",
    ]
    .iter()
    .any(|key| ledger[*key].as_f64().is_none_or(|value| value < 0.))
    {
        return false;
    }
    true
}

/// Reconstruct one `GroundClock` at its receiver supports. `ColdV2` uses the
/// same grammar with no V3 drainage receipt (`d = hd = 0`).
fn valid_ground_clock_physical(
    ground: &serde_json::Map<String, serde_json::Value>,
    d: f64,
    hd: f64,
) -> bool {
    let check = || -> Option<()> {
        let pre = ground.get("pre_state")?.as_object()?;
        let post = ground.get("post_state")?.as_object()?;
        let ledger = ground.get("ledger")?.as_object()?;
        let pre_litter = pre.get("litter")?.as_object()?;
        let post_litter = post.get("litter")?.as_object()?;
        if ground_clock_water_is_partitioned(pre_litter) != Some(true)
            || ground_clock_water_is_partitioned(post_litter) != Some(true)
        {
            return None;
        }
        let li = ground_clock_number(ledger, "liquid_in_kg_m2")?;
        let lo = ground_clock_number(ledger, "liquid_out_kg_m2")?;
        let ii = ground_clock_number(ledger, "ice_in_kg_m2")?;
        let io = ground_clock_number(ledger, "ice_out_kg_m2")?;
        let rm = ground_clock_number(ledger, "rain_mass_in_kg_m2")?;
        let dm = ground_clock_number(ledger, "drain_mass_out_kg_m2")?;
        let melt = ground_clock_number(ledger, "litter_melt_kg_m2")?;
        let freeze = ground_clock_number(ledger, "litter_freeze_kg_m2")?;
        if ((ground_clock_number(post_litter, "total_water_kg_m2")?
            - ground_clock_number(pre_litter, "total_water_kg_m2")?)
            - (li + ii + rm + d - lo - io - dm))
            .abs()
            > 1e-9
            || ((ground_clock_number(post_litter, "liquid_kg_m2")?
                - ground_clock_number(pre_litter, "liquid_kg_m2")?)
                - (li - lo + rm - dm + d + melt - freeze))
                .abs()
                > 1e-9
            || ((ground_clock_number(post_litter, "ice_kg_m2")?
                - ground_clock_number(pre_litter, "ice_kg_m2")?)
                - (ii - io - melt + freeze))
                .abs()
                > 1e-9
        {
            return None;
        }
        if (ground_clock_number(ledger, "vapor_energy_in_j_m2")?
            - ground_clock_number(ledger, "liquid_energy_in_j_m2")?
            - ground_clock_number(ledger, "ice_energy_in_j_m2")?)
        .abs()
            > 1e-6
            || (ground_clock_number(ledger, "vapor_energy_out_j_m2")?
                - ground_clock_number(ledger, "liquid_energy_out_j_m2")?
                - ground_clock_number(ledger, "ice_energy_out_j_m2")?)
            .abs()
                > 1e-6
        {
            return None;
        }
        let energy = ground_clock_number(ledger, "liquid_energy_in_j_m2")?
            - ground_clock_number(ledger, "liquid_energy_out_j_m2")?
            + ground_clock_number(ledger, "ice_energy_in_j_m2")?
            - ground_clock_number(ledger, "ice_energy_out_j_m2")?
            + ground_clock_number(ledger, "rain_energy_in_j_m2")?
            - ground_clock_number(ledger, "drain_energy_out_j_m2")?
            + ground_clock_number(ledger, "q_sw_j_m2")?
            + ground_clock_number(ledger, "q_lw_j_m2")?
            - ground_clock_number(ledger, "sensible_j_m2")?
            - ground_clock_number(ground, "top_litter_debit_j_m2")?
            - ground_clock_number(ground, "snow_contact_out_j_m2")?
            + hd;
        if ((ground_clock_number(post_litter, "enthalpy_j_m2")?
            - ground_clock_number(pre_litter, "enthalpy_j_m2")?)
            - energy)
            .abs()
            > 1e-6
        {
            return None;
        }
        valid_ground_clock_soil_physical(ground, pre, post)?;
        Some(())
    };
    check().is_some()
}

fn ground_clock_number(
    object: &serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Option<f64> {
    object.get(key)?.as_f64().filter(|value| value.is_finite())
}

fn ground_clock_water_is_partitioned(
    state: &serde_json::Map<String, serde_json::Value>,
) -> Option<bool> {
    Some(
        (ground_clock_number(state, "total_water_kg_m2")?
            - ground_clock_number(state, "liquid_kg_m2")?
            - ground_clock_number(state, "ice_kg_m2")?)
        .abs()
            <= 1e-9,
    )
}

fn valid_ground_clock_soil_physical(
    ground: &serde_json::Map<String, serde_json::Value>,
    pre: &serde_json::Map<String, serde_json::Value>,
    post: &serde_json::Map<String, serde_json::Value>,
) -> Option<()> {
    let owners = ground.get("internal_owner_debits_j_m2")?.as_array()?;
    let receivers = ground.get("internal_receiver_credits_j_m2")?.as_array()?;
    if owners.len() != 9
        || receivers.len() != 9
        || (ground_clock_number(ground, "top_litter_debit_j_m2")?
            + ground_clock_number(ground, "top_soil_credit_j_m2")?)
        .abs()
            > 1e-6
        || owners.iter().zip(receivers).any(|(owner, receiver)| {
            owner
                .as_f64()
                .zip(receiver.as_f64())
                .is_none_or(|(owner, receiver)| (owner + receiver).abs() > 1e-6)
        })
    {
        return None;
    }
    let pre_soil = pre.get("soil")?.as_array()?;
    let post_soil = post.get("soil")?.as_array()?;
    let melts = ground.get("soil_melt_kg_m2")?.as_array()?;
    let freezes = ground.get("soil_freeze_kg_m2")?.as_array()?;
    if pre_soil.len() != 10 || post_soil.len() != 10 || melts.len() != 10 || freezes.len() != 10 {
        return None;
    }
    for index in 0..10 {
        let before = pre_soil[index].as_object()?;
        let after = post_soil[index].as_object()?;
        let m = melts[index].as_f64()?;
        let f = freezes[index].as_f64()?;
        if ground_clock_water_is_partitioned(before) != Some(true)
            || ground_clock_water_is_partitioned(after) != Some(true)
            || (ground_clock_number(after, "total_water_kg_m2")?
                - ground_clock_number(before, "total_water_kg_m2")?)
            .abs()
                > 1e-9
            || ((ground_clock_number(after, "liquid_kg_m2")?
                - ground_clock_number(before, "liquid_kg_m2")?)
                - (m - f))
                .abs()
                > 1e-9
            || ((ground_clock_number(after, "ice_kg_m2")?
                - ground_clock_number(before, "ice_kg_m2")?)
                + m
                - f)
                .abs()
                > 1e-9
        {
            return None;
        }
        let face = if index == 0 {
            -ground_clock_number(ground, "top_soil_credit_j_m2")? - owners[0].as_f64()?
        } else if index == 9 {
            -receivers[8].as_f64()?
        } else {
            -receivers[index - 1].as_f64()? - owners[index].as_f64()?
        };
        if ((ground_clock_number(after, "enthalpy_j_m2")?
            - ground_clock_number(before, "enthalpy_j_m2")?)
            - face)
            .abs()
            > 1e-6
        {
            return None;
        }
    }
    Some(())
}

fn valid_radiation_custody(
    radiation: &serde_json::Map<String, serde_json::Value>,
    identity: &serde_json::Map<String, serde_json::Value>,
    ordinal: u64,
    raw_basis: Option<&str>,
) -> bool {
    const FIELDS: &[&str] = &[
        "raw_basis_sha256",
        "latitude_deg",
        "longitude_deg",
        "utc_year",
        "utc_day_of_year",
        "hour_start_epoch_s",
        "daylight_clock_mask",
        "effective_cosine",
        "hourly_sw_w_m2",
        "clock_sw_w_m2",
        "lw_down_w_m2",
        "carried_fraction",
    ];
    if radiation.len() != FIELDS.len()
        || FIELDS.iter().any(|key| !radiation.contains_key(*key))
        || !radiation["raw_basis_sha256"]
            .as_str()
            .is_some_and(is_digest)
    {
        return false;
    }
    if raw_basis.is_some_and(|raw| radiation["raw_basis_sha256"].as_str() != Some(raw)) {
        return false;
    }
    let bounded = |key: &str, lo: f64, hi: f64| {
        radiation[key]
            .as_f64()
            .is_some_and(|x| x.is_finite() && (lo..=hi).contains(&x))
    };
    if !bounded("latitude_deg", -90., 90.)
        || !bounded("longitude_deg", 0., 360.)
        || !bounded("lw_down_w_m2", 0., f64::INFINITY)
        || !bounded("carried_fraction", 0., 1.)
        || radiation["utc_year"]
            .as_u64()
            .is_none_or(|x| x > u64::from(u32::MAX))
        || radiation["utc_day_of_year"]
            .as_u64()
            .is_none_or(|x| !(1..=366).contains(&x))
    {
        return false;
    }
    match radiation.get("effective_cosine") {
        Some(serde_json::Value::Null) => {}
        Some(value)
            if value
                .as_f64()
                .is_some_and(|x| x.is_finite() && (0. ..=1.).contains(&x)) => {}
        _ => return false,
    }
    for key in ["hourly_sw_w_m2", "clock_sw_w_m2"] {
        if radiation[key].as_array().is_none_or(|v| {
            v.len() != 4
                || v.iter()
                    .any(|x| x.as_f64().is_none_or(|n| !n.is_finite() || n < 0.))
        }) {
            return false;
        }
    }
    if radiation["daylight_clock_mask"]
        .as_array()
        .is_none_or(|v| v.len() != 2 || v.iter().any(|x| !x.is_boolean()))
    {
        return false;
    }
    let (Some(start), Some(hour)) = (
        identity["exact_start_seconds"].as_u64(),
        radiation["hour_start_epoch_s"].as_u64(),
    ) else {
        return false;
    };
    start >= hour && start - hour == (ordinal % 2) * 1800
}

const V3_PHASE_DAILY_GRAMMAR_FIELDS: &[&str] = &[
    "phase_clock_ids",
    "frost_kg_m2",
    "sublimation_kg_m2",
    "condensation_kg_m2",
    "evaporation_kg_m2",
    "melt_kg_m2",
    "drainage_kg_m2",
    "drainage_enthalpy_j_m2",
    "phase_heat_j_m2",
    "mass_residual_kg_m2",
    "mass_scale_kg_m2",
    "frost_vapor_in_j_m2",
    "sublimation_vapor_out_j_m2",
    "condensation_vapor_in_j_m2",
    "evaporation_vapor_out_j_m2",
    "snow_sw_j_m2",
    "snow_lw_j_m2",
    "snow_sensible_j_m2",
    "litter_to_snow_j_m2",
    "snow_energy_residual_j_m2",
    "snow_energy_scale_j_m2",
];

const V3_CLOCK_IDENTITY_FIELDS: &[&str] = &[
    "tile",
    "provider",
    "ordinal",
    "exact_start_seconds",
    "exact_end_seconds",
];

struct V3PhaseClockHeader<'a> {
    object: &'a serde_json::Map<String, serde_json::Value>,
    kind: Option<&'a str>,
    body: &'a serde_json::Map<String, serde_json::Value>,
    identity: &'a serde_json::Map<String, serde_json::Value>,
    ordinal: u64,
    start: u64,
    end: u64,
}

struct V3ClockChronology<'a> {
    identity: &'a serde_json::Map<String, serde_json::Value>,
    ordinal: u64,
    start: u64,
    end: u64,
}

fn validate_v3_phase_body(value: &serde_json::Value) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let cold = value
        .get("cold_snow")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let clocks = cold
        .get("clocks")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if clocks.len() != 48 {
        return Err(bad());
    }
    let continuation = value
        .get("phase_continuation")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let ids = continuation
        .get("phase_clocks")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let daily = continuation
        .get("daily")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let daily_fields = V3_PHASE_DAILY_GRAMMAR_FIELDS;
    if daily.len() != daily_fields.len() || daily_fields.iter().any(|k| !daily.contains_key(*k)) {
        return Err(bad());
    }
    let daily_ids = daily
        .get("phase_clock_ids")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if ids != daily_ids || ids.is_empty() || ids.len() > 48 {
        return Err(bad());
    }
    let (phase_count, actual_phase_ids) = validate_v3_phase_sequence(value, clocks)?;
    let first = clocks
        .first()
        .and_then(|clock| clock.get("cold").or_else(|| clock.get("phase")))
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let last = clocks
        .last()
        .and_then(|clock| clock.get("cold").or_else(|| clock.get("phase")))
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    for (summary, member) in [
        ("initial_snow", first.get("pre_snow")),
        ("final_snow", last.get("post_snow")),
        ("initial_cover", first.get("pre_cover")),
        ("final_cover", last.get("post_cover")),
    ] {
        if !v5_json_bits_eq(cold.get(summary), member) {
            return Err(bad());
        }
    }
    if phase_count != ids.len() || ids != actual_phase_ids.as_slice() {
        return Err(bad());
    }
    validate_v3_raw_ground_daily(value, clocks)?;
    validate_v3_all_clock_snow_closure(value, clocks)?;
    validate_v3_phase_daily(clocks, daily)?;
    Ok(())
}

/// Rebuild V3's 24 hourly native-ground postings from the 48 thermal clocks.
/// This is deliberately before the combined footer: ground residuals/scales
/// are evidence to check, never inputs to the V3 snow/ground sum.
fn validate_v3_phase_sequence(
    value: &serde_json::Value,
    clocks: &[serde_json::Value],
) -> Result<(usize, Vec<serde_json::Value>), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let mut phase_count = 0;
    let mut actual_phase_ids = Vec::new();
    let mut previous_end = None;
    let mut previous_post_snow: Option<&serde_json::Value> = None;
    let mut previous_post_cover: Option<&serde_json::Value> = None;
    for (clock_index, clock) in clocks.iter().enumerate() {
        let V3PhaseClockHeader {
            object,
            kind,
            body,
            identity,
            ordinal,
            start,
            end,
        } = validate_v3_phase_clock_header(
            value,
            clock,
            clock_index,
            &mut previous_end,
            previous_post_snow,
            previous_post_cover,
        )?;
        let identity_fields = V3_CLOCK_IDENTITY_FIELDS;
        match kind {
            Some("cold_v2") => {
                validate_v3_ordinary_cold_clock_body(value, body, identity, ordinal, start, end)?;
            }
            Some("phase_v3") => {
                let phase = object
                    .get("phase")
                    .and_then(serde_json::Value::as_object)
                    .ok_or_else(bad)?;
                let remainder = validate_v3_phase_timing(phase)?;
                let integrals = phase
                    .get("integrals")
                    .and_then(serde_json::Value::as_object)
                    .ok_or_else(bad)?;
                validate_v3_phase_integral_fields(integrals)?;
                let (drainage_mass, drainage_enthalpy) =
                    validate_v3_phase_integral_physics(integrals, remainder)?;
                validate_v3_phase_snow_states(phase)?;
                let identity = phase
                    .get("identity")
                    .and_then(serde_json::Value::as_object)
                    .ok_or_else(bad)?;
                if identity.len() != identity_fields.len()
                    || identity_fields.iter().any(|k| !identity.contains_key(*k))
                {
                    return Err(bad());
                }
                actual_phase_ids.push(serde_json::Value::Object(identity.clone()));
                validate_v3_phase_age_history(value, phase, identity, ordinal, integrals)?;
                validate_v3_phase_drainage(phase, drainage_mass, drainage_enthalpy)?;
                let ground = phase
                    .get("ground")
                    .and_then(serde_json::Value::as_object)
                    .ok_or_else(bad)?;
                if !valid_ground_clock_physical(ground, drainage_mass, drainage_enthalpy) {
                    return Err(bad());
                }
                validate_v3_phase_ground_states(ground)?;
                let ledger = ground["ledger"].as_object().ok_or_else(bad)?;
                validate_v3_phase_ground_ledger(ground, ledger)?;
                validate_v3_phase_ground_receivers(
                    ground,
                    ledger,
                    drainage_mass,
                    drainage_enthalpy,
                )?;
                validate_v3_phase_cover(phase, identity, ordinal, identity_fields)?;
                if phase["post_cover"]["prior_drainage_kg_m2"].as_f64() != Some(drainage_mass) {
                    return Err(bad());
                }
                validate_v3_phase_radiation(value, phase, identity, ordinal)?;
                validate_v3_phase_endpoint(value, phase, identity, ordinal)?;
                phase_count += 1;
            }
            _ => return Err(bad()),
        }
        previous_post_snow = body.get("post_snow");
        previous_post_cover = body.get("post_cover");
    }
    Ok((phase_count, actual_phase_ids))
}

fn validate_v3_phase_clock_header<'a>(
    value: &serde_json::Value,
    clock: &'a serde_json::Value,
    clock_index: usize,
    previous_end: &mut Option<u64>,
    previous_post_snow: Option<&serde_json::Value>,
    previous_post_cover: Option<&serde_json::Value>,
) -> Result<V3PhaseClockHeader<'a>, NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let object = clock.as_object().ok_or_else(bad)?;
    if object.len() != 2 {
        return Err(bad());
    }
    let kind = object.get("kind").and_then(serde_json::Value::as_str);
    let body = match kind {
        Some("cold_v2") => object.get("cold"),
        Some("phase_v3") => object.get("phase"),
        Some("litter_phase_v7")
            if value.get("version").and_then(serde_json::Value::as_u64) == Some(7) =>
        {
            object.get("litter_phase")
        }
        _ => None,
    }
    .and_then(serde_json::Value::as_object)
    .ok_or_else(bad)?;
    let V3ClockChronology {
        identity,
        ordinal,
        start,
        end,
    } = validate_v3_clock_chronology(
        value,
        body,
        clock_index,
        previous_end,
        previous_post_snow,
        previous_post_cover,
    )?;
    Ok(V3PhaseClockHeader {
        object,
        kind,
        body,
        identity,
        ordinal,
        start,
        end,
    })
}

/// Common chronology for the V2 flat ordinary-clock body and the V3 wrapped
/// ordinary/phase body.  Grammar ownership remains version-specific: callers
/// must decode their own enclosing representation before this shared join.
fn validate_v3_clock_chronology<'a>(
    value: &serde_json::Value,
    body: &'a serde_json::Map<String, serde_json::Value>,
    clock_index: usize,
    previous_end: &mut Option<u64>,
    previous_post_snow: Option<&serde_json::Value>,
    previous_post_cover: Option<&serde_json::Value>,
) -> Result<V3ClockChronology<'a>, NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let identity = body
        .get("identity")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    if identity.len() != V3_CLOCK_IDENTITY_FIELDS.len()
        || V3_CLOCK_IDENTITY_FIELDS
            .iter()
            .any(|key| !identity.contains_key(*key))
    {
        return Err(bad());
    }
    let ordinal = identity
        .get("ordinal")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(bad)?;
    let start = identity
        .get("exact_start_seconds")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(bad)?;
    let end = identity
        .get("exact_end_seconds")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(bad)?;
    let day_ordinal = value
        .get("identity")
        .and_then(serde_json::Value::as_object)
        .and_then(|identity| identity.get("day_ordinal"))
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(bad)?;
    let expected_ordinal = day_ordinal
        .checked_mul(48)
        .and_then(|base| base.checked_add(u64::try_from(clock_index).ok()?))
        .ok_or_else(bad)?;
    if ordinal != expected_ordinal
        || end.checked_sub(start) != Some(1800)
        || previous_end.is_some_and(|prior| prior != start)
        || previous_post_snow
            .is_some_and(|previous| !v5_json_bits_eq(Some(previous), body.get("pre_snow")))
        || previous_post_cover.is_some_and(|previous| {
            !v3_same_cover_material(
                previous,
                body.get("pre_cover").unwrap_or(&serde_json::Value::Null),
            )
        })
    {
        return Err(bad());
    }
    *previous_end = Some(end);
    Ok(V3ClockChronology {
        identity,
        ordinal,
        start,
        end,
    })
}

fn validate_v3_ordinary_cold_clock(
    value: &serde_json::Value,
    body: &serde_json::Map<String, serde_json::Value>,
    clock_index: usize,
    previous_end: &mut Option<u64>,
    previous_post_snow: Option<&serde_json::Value>,
    previous_post_cover: Option<&serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let V3ClockChronology {
        identity,
        ordinal,
        start,
        end,
    } = validate_v3_clock_chronology(
        value,
        body,
        clock_index,
        previous_end,
        previous_post_snow,
        previous_post_cover,
    )?;
    validate_v3_ordinary_cold_clock_body(value, body, identity, ordinal, start, end)
}

fn validate_v3_ordinary_cold_clock_body(
    value: &serde_json::Value,
    body: &serde_json::Map<String, serde_json::Value>,
    identity: &serde_json::Map<String, serde_json::Value>,
    ordinal: u64,
    start: u64,
    end: u64,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    if body.len() != V3_COLD_CLOCK_FIELDS.len()
        || V3_COLD_CLOCK_FIELDS
            .iter()
            .any(|key| !body.contains_key(*key))
    {
        return Err(bad());
    }
    validate_v3_cold_snow_states(body)?;
    validate_v3_cold_fluxes(body)?;
    validate_v3_cold_cover(body, identity, ordinal, end, V3_CLOCK_IDENTITY_FIELDS)?;
    validate_v3_cold_radiation_endpoint(value, body, identity, ordinal, start, end)
}

fn v3_same_cover_material(left: &serde_json::Value, right: &serde_json::Value) -> bool {
    let (Some(left), Some(right)) = (left.as_object(), right.as_object()) else {
        return false;
    };
    [
        "fraction",
        "history_kg_m2",
        "prior_drainage_kg_m2",
        "shape_exponent",
        "sigma_topo_m",
    ]
    .iter()
    .all(|key| v5_json_bits_eq(left.get(*key), right.get(*key)))
}

const V3_PHASE_DAILY_FIELDS: [&str; 16] = [
    "frost_kg_m2",
    "sublimation_kg_m2",
    "condensation_kg_m2",
    "evaporation_kg_m2",
    "melt_kg_m2",
    "drainage_kg_m2",
    "drainage_enthalpy_j_m2",
    "phase_heat_j_m2",
    "frost_vapor_in_j_m2",
    "sublimation_vapor_out_j_m2",
    "condensation_vapor_in_j_m2",
    "evaporation_vapor_out_j_m2",
    "snow_sw_j_m2",
    "snow_lw_j_m2",
    "snow_sensible_j_m2",
    "litter_to_snow_j_m2",
];

fn v3_phase_finite_number(
    object: &serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Result<f64, NativeDayPublicationError> {
    object
        .get(key)
        .and_then(serde_json::Value::as_f64)
        .filter(|number| number.is_finite())
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V3 phase grammar",
        ))
}

fn v3_phase_snow_mass_energy(
    phase: &serde_json::Map<String, serde_json::Value>,
    name: &str,
) -> Result<(f64, f64), NativeDayPublicationError> {
    let snow = phase
        .get(name)
        .and_then(serde_json::Value::as_object)
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V3 phase grammar",
        ))?;
    Ok((
        v3_phase_finite_number(snow, "mass_kg_m2")?,
        v3_phase_finite_number(snow, "enthalpy_j_m2")?,
    ))
}

fn validate_v3_phase_daily(
    clocks: &[serde_json::Value],
    daily: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    // The phase daily record is not a reporting convenience: it is the
    // ordered, gross (never net-vapour) reduction of the actual phase subset.
    // Rebuild it from the accepted clock members before a create-only write
    // can make the V3 bytes visible.
    let mut totals = [0.0_f64; 16];
    let (mut mass_residual, mut mass_scale) = (0.0_f64, 0.0_f64);
    let (mut energy_residual, mut energy_scale) = (0.0_f64, 0.0_f64);
    for clock in clocks {
        accumulate_v3_phase_daily(
            clock,
            &mut totals,
            &mut mass_residual,
            &mut mass_scale,
            &mut energy_residual,
            &mut energy_scale,
        )?;
    }
    let daily_fields = V3_PHASE_DAILY_FIELDS;
    for (field, expected) in daily_fields.into_iter().zip(totals) {
        if daily.get(field).and_then(serde_json::Value::as_f64) != Some(expected) {
            return Err(bad());
        }
    }
    for (field, expected) in [
        ("mass_residual_kg_m2", mass_residual),
        ("mass_scale_kg_m2", mass_scale),
        ("snow_energy_residual_j_m2", energy_residual),
        ("snow_energy_scale_j_m2", energy_scale),
    ] {
        if daily.get(field).and_then(serde_json::Value::as_f64) != Some(expected) {
            return Err(bad());
        }
    }
    Ok(())
}

fn accumulate_v3_phase_daily(
    clock: &serde_json::Value,
    totals: &mut [f64; 16],
    mass_residual: &mut f64,
    mass_scale: &mut f64,
    energy_residual: &mut f64,
    energy_scale: &mut f64,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let Some(phase) = clock.get("phase").and_then(serde_json::Value::as_object) else {
        return Ok(());
    };
    let integrals = phase
        .get("integrals")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let fields = V3_PHASE_DAILY_FIELDS;
    let values = fields.map(|field| v3_phase_finite_number(integrals, field));
    let values: [f64; 16] = values
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| bad())?;
    for (total, value) in totals.iter_mut().zip(values) {
        *total += value;
    }
    let (pre_mass, pre_energy) = v3_phase_snow_mass_energy(phase, "pre_snow")?;
    let (post_mass, post_energy) = v3_phase_snow_mass_energy(phase, "post_snow")?;
    let (endpoint_mass, endpoint_energy) = match phase.get("endpoint_receipt") {
        Some(serde_json::Value::Null) => (0., 0.),
        Some(endpoint) => {
            let endpoint = endpoint.as_object().ok_or_else(bad)?;
            (
                v3_phase_finite_number(endpoint, "mass_kg_m2")?,
                v3_phase_finite_number(endpoint, "enthalpy_j_m2")?,
            )
        }
        None => return Err(bad()),
    };
    *mass_residual += (post_mass - pre_mass) - (endpoint_mass + values[0] - values[1] - values[4]);
    *energy_residual += (post_energy - pre_energy)
        - (endpoint_energy + values[8] - values[9] + values[10] - values[11]
            + values[12]
            + values[13]
            + values[14]
            + values[15]
            - values[6]);
    *mass_scale += pre_mass.abs()
        + post_mass.abs()
        + endpoint_mass.abs()
        + values[0].abs()
        + values[1].abs()
        + values[4].abs();
    *energy_scale += pre_energy.abs()
        + post_energy.abs()
        + endpoint_energy.abs()
        + values[8].abs()
        + values[9].abs()
        + values[10].abs()
        + values[11].abs()
        + values[12].abs()
        + values[13].abs()
        + values[14].abs()
        + values[15].abs()
        + values[6].abs();
    Ok(())
}

fn validate_v3_cold_snow_states(
    body: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    for name in ["pre_snow", "post_snow"] {
        if let Some(snow) = body.get(name).filter(|value| !value.is_null()) {
            let snow = snow.as_object().ok_or_else(bad)?;
            let snow_fields: &[&str] = &[
                "mass_kg_m2",
                "enthalpy_j_m2",
                "temperature_k",
                "thickness_m",
                "density_kg_m3",
                "age_days",
            ];
            if snow.len() != snow_fields.len()
                || snow_fields.iter().any(|key| !snow.contains_key(*key))
            {
                return Err(bad());
            }
            for key in snow_fields {
                if snow
                    .get(*key)
                    .and_then(serde_json::Value::as_f64)
                    .is_none_or(|number| !number.is_finite())
                {
                    return Err(bad());
                }
            }
            if snow["mass_kg_m2"].as_f64().ok_or_else(bad)? <= 0.
                || snow["enthalpy_j_m2"].as_f64().ok_or_else(bad)? >= 0.
                || snow["temperature_k"].as_f64().ok_or_else(bad)? >= 273.15
            {
                return Err(bad());
            }
        }
    }
    Ok(())
}

fn validate_v3_cold_fluxes(
    body: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let snow = body
        .get("snow")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let snow_flux_fields: &[&str] = &[
        "frost_kg_m2",
        "sublimation_kg_m2",
        "vapor_in_j_m2",
        "vapor_out_j_m2",
        "sw_j_m2",
        "lw_j_m2",
        "sensible_in_j_m2",
        "contact_in_j_m2",
    ];
    if snow.len() != snow_flux_fields.len()
        || snow_flux_fields.iter().any(|key| !snow.contains_key(*key))
    {
        return Err(bad());
    }
    for key in [
        "frost_kg_m2",
        "sublimation_kg_m2",
        "vapor_in_j_m2",
        "vapor_out_j_m2",
    ] {
        if snow
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .is_none_or(|number| !number.is_finite() || number < 0.)
        {
            return Err(bad());
        }
    }
    for key in ["sw_j_m2", "lw_j_m2", "sensible_in_j_m2", "contact_in_j_m2"] {
        if snow
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .is_none_or(|number| !number.is_finite())
        {
            return Err(bad());
        }
    }
    let ground = body
        .get("ground")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    if !valid_ground_clock_shape(ground)
        || !valid_ground_clock_physical(ground, 0., 0.)
        || ground
            .get("snow_contact_out_j_m2")
            .and_then(serde_json::Value::as_f64)
            != snow
                .get("contact_in_j_m2")
                .and_then(serde_json::Value::as_f64)
    {
        return Err(bad());
    }
    Ok(())
}

fn validate_v3_cold_cover(
    body: &serde_json::Map<String, serde_json::Value>,
    identity: &serde_json::Map<String, serde_json::Value>,
    ordinal: u64,
    end: u64,
    identity_fields: &[&str],
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    for (name, pre) in [("pre_cover", true), ("post_cover", false)] {
        let cover = body
            .get(name)
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        let cover_fields: &[&str] = &[
            "fraction",
            "history_kg_m2",
            "prior_drainage_kg_m2",
            "shape_exponent",
            "sigma_topo_m",
            "next_clock",
        ];
        if cover.len() != cover_fields.len()
            || cover_fields.iter().any(|key| !cover.contains_key(*key))
        {
            return Err(bad());
        }
        if cover["fraction"]
            .as_f64()
            .is_none_or(|x| !x.is_finite() || !(0. ..=1.).contains(&x))
            || cover["history_kg_m2"]
                .as_f64()
                .is_none_or(|x| !x.is_finite() || x < 0.)
            || cover["prior_drainage_kg_m2"]
                .as_f64()
                .is_none_or(|x| !x.is_finite() || x < 0.)
            || cover["shape_exponent"]
                .as_f64()
                .is_none_or(|x| !x.is_finite() || x <= 0.)
            || cover["sigma_topo_m"]
                .as_f64()
                .is_none_or(|x| !x.is_finite() || x < 0.)
        {
            return Err(bad());
        }
        let cursor = cover["next_clock"].as_object().ok_or_else(bad)?;
        if cursor.len() != identity_fields.len()
            || identity_fields.iter().any(|key| !cursor.contains_key(*key))
            || cursor.get("tile") != identity.get("tile")
            || cursor.get("provider") != identity.get("provider")
            || (pre
                && (cursor.get("ordinal") != Some(&serde_json::json!(ordinal))
                    || cursor.get("exact_start_seconds") != identity.get("exact_start_seconds")
                    || cursor.get("exact_end_seconds") != identity.get("exact_end_seconds")))
            || (!pre
                && (cursor.get("ordinal") != Some(&serde_json::json!(ordinal + 1))
                    || cursor.get("exact_start_seconds") != identity.get("exact_end_seconds")
                    || cursor
                        .get("exact_end_seconds")
                        .and_then(serde_json::Value::as_u64)
                        != end.checked_add(1800)))
        {
            return Err(bad());
        }
    }
    Ok(())
}

fn validate_v3_cold_radiation_endpoint(
    value: &serde_json::Value,
    body: &serde_json::Map<String, serde_json::Value>,
    identity: &serde_json::Map<String, serde_json::Value>,
    ordinal: u64,
    start: u64,
    end: u64,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    match body.get("radiation") {
        Some(serde_json::Value::Null) if body["pre_snow"].is_null() => {}
        Some(radiation_value) if radiation_value.is_object() => {
            let radiation = radiation_value.as_object().ok_or_else(bad)?;
            let raw_basis = value
                .get("cold_snow")
                .and_then(serde_json::Value::as_object)
                .and_then(|cold| cold.get("raw_basis_sha256"))
                .and_then(serde_json::Value::as_str);
            if !valid_radiation_custody(radiation, identity, ordinal, raw_basis) {
                return Err(bad());
            }
            let radiation_fields: &[&str] = &[
                "raw_basis_sha256",
                "latitude_deg",
                "longitude_deg",
                "utc_year",
                "utc_day_of_year",
                "hour_start_epoch_s",
                "daylight_clock_mask",
                "effective_cosine",
                "hourly_sw_w_m2",
                "clock_sw_w_m2",
                "lw_down_w_m2",
                "carried_fraction",
            ];
            if radiation.len() != radiation_fields.len()
                || radiation_fields
                    .iter()
                    .any(|key| !radiation.contains_key(*key))
                || !radiation["raw_basis_sha256"]
                    .as_str()
                    .is_some_and(is_digest)
            {
                return Err(bad());
            }
            if radiation["hour_start_epoch_s"]
                .as_u64()
                .is_none_or(|hour| start < hour || start - hour != (ordinal % 2) * 1800)
            {
                return Err(bad());
            }
        }
        _ => return Err(bad()),
    }
    if let Some(receipt) = body.get("endpoint_receipt").filter(|x| !x.is_null()) {
        let receipt: openwepp_hillslope_orchestrator::supplied_native_contract::DrySnowReceipt =
            serde_json::from_value(receipt.clone()).map_err(|_| bad())?;
        if receipt.clock_ordinal != ordinal
            || receipt.start_epoch_s != start
            || receipt.end_epoch_s != end
            || receipt.phase != "dry_snow_v1"
            || !receipt.mass_kg_m2.is_finite()
            || receipt.mass_kg_m2 < 0.
            || !receipt.enthalpy_j_m2.is_finite()
        {
            return Err(bad());
        }
    }
    Ok(())
}

fn validate_v3_phase_timing(
    phase: &serde_json::Map<String, serde_json::Value>,
) -> Result<f64, NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let phase_fields: &[&str] = &[
        "identity",
        "request_interval_id",
        "thermal_interval_id",
        "cover_proposal_id",
        "phase_onset_elapsed_s",
        "prefix_elapsed_s",
        "remainder_elapsed_s",
        "pre_snow",
        "onset_snow",
        "post_snow",
        "integrals",
        "litter_drainage",
        "age_history",
        "ground",
        "radiation",
        "endpoint_receipt",
        "pre_cover",
        "post_cover",
    ];
    if phase.len() != phase_fields.len() || phase_fields.iter().any(|key| !phase.contains_key(*key))
    {
        return Err(bad());
    }
    let onset = phase["phase_onset_elapsed_s"].as_f64().ok_or_else(bad)?;
    let prefix = phase["prefix_elapsed_s"].as_f64().ok_or_else(bad)?;
    let remainder = phase["remainder_elapsed_s"].as_f64().ok_or_else(bad)?;
    if [onset, prefix, remainder]
        .iter()
        .any(|x| !x.is_finite() || *x < 0.)
        || onset.to_bits() != prefix.to_bits()
        || (prefix + remainder).to_bits() != 1800.0f64.to_bits()
    {
        return Err(bad());
    }
    Ok(remainder)
}

fn validate_v3_phase_integral_fields(
    integrals: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let integral_fields: &[&str] = &[
        "frost_kg_m2",
        "sublimation_kg_m2",
        "condensation_kg_m2",
        "evaporation_kg_m2",
        "melt_kg_m2",
        "drainage_kg_m2",
        "frost_vapor_in_j_m2",
        "sublimation_vapor_out_j_m2",
        "condensation_vapor_in_j_m2",
        "evaporation_vapor_out_j_m2",
        "drainage_enthalpy_j_m2",
        "phase_heat_j_m2",
        "snow_sw_j_m2",
        "snow_lw_j_m2",
        "snow_sensible_j_m2",
        "litter_to_snow_j_m2",
    ];
    if integrals.len() != integral_fields.len()
        || integral_fields.iter().any(|key| {
            integrals
                .get(*key)
                .and_then(serde_json::Value::as_f64)
                .is_none_or(|x| !x.is_finite())
        })
    {
        return Err(bad());
    }
    for key in [
        "frost_kg_m2",
        "sublimation_kg_m2",
        "condensation_kg_m2",
        "evaporation_kg_m2",
        "melt_kg_m2",
        "drainage_kg_m2",
        "frost_vapor_in_j_m2",
        "sublimation_vapor_out_j_m2",
        "condensation_vapor_in_j_m2",
        "evaporation_vapor_out_j_m2",
        "drainage_enthalpy_j_m2",
        "phase_heat_j_m2",
    ] {
        if integrals[key].as_f64().ok_or_else(bad)? < 0. {
            return Err(bad());
        }
    }
    Ok(())
}

fn validate_v3_phase_integral_physics(
    integrals: &serde_json::Map<String, serde_json::Value>,
    remainder: f64,
) -> Result<(f64, f64), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let drainage_mass = integrals["drainage_kg_m2"].as_f64().ok_or_else(bad)?;
    let drainage_enthalpy = integrals["drainage_enthalpy_j_m2"]
        .as_f64()
        .ok_or_else(bad)?;
    let melt = integrals["melt_kg_m2"].as_f64().ok_or_else(bad)?;
    let condensation = integrals["condensation_kg_m2"].as_f64().ok_or_else(bad)?;
    let evaporation = integrals["evaporation_kg_m2"].as_f64().ok_or_else(bad)?;
    if drainage_enthalpy.to_bits() != (333_600. * drainage_mass).to_bits() {
        return Err(bad());
    }
    if (melt + condensation - evaporation - drainage_mass).abs() > 1e-9
        || integrals["phase_heat_j_m2"]
            .as_f64()
            .ok_or_else(bad)?
            .to_bits()
            != (333_600. * melt).to_bits()
    {
        return Err(bad());
    }
    if remainder == 0.
        && [
            "condensation_kg_m2",
            "evaporation_kg_m2",
            "melt_kg_m2",
            "drainage_kg_m2",
            "drainage_enthalpy_j_m2",
            "phase_heat_j_m2",
        ]
        .iter()
        .any(|key| integrals[*key].as_f64() != Some(0.))
    {
        return Err(bad());
    }
    Ok((drainage_mass, drainage_enthalpy))
}

fn validate_v3_phase_snow_states(
    phase: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    for (name, onset) in [
        ("pre_snow", false),
        ("onset_snow", true),
        ("post_snow", false),
    ] {
        let snow = phase
            .get(name)
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        let snow_fields: &[&str] = &[
            "mass_kg_m2",
            "enthalpy_j_m2",
            "temperature_k",
            "thickness_m",
            "density_kg_m3",
            "age_days",
        ];
        if snow.len() != snow_fields.len() || snow_fields.iter().any(|k| !snow.contains_key(*k)) {
            return Err(bad());
        }
        let m = snow["mass_kg_m2"].as_f64().ok_or_else(bad)?;
        let h = snow["enthalpy_j_m2"].as_f64().ok_or_else(bad)?;
        let t = snow["temperature_k"].as_f64().ok_or_else(bad)?;
        if !m.is_finite() || !h.is_finite() || !t.is_finite() || m <= 0. {
            return Err(bad());
        }
        if onset {
            if !same_f64(h, 0.) || !same_f64(t, 273.15) {
                return Err(bad());
            }
        } else if !((h < 0. && t < 273.15) || (same_f64(h, 0.) && same_f64(t, 273.15))) {
            return Err(bad());
        }
    }
    Ok(())
}

fn validate_v3_phase_age_history(
    value: &serde_json::Value,
    phase: &serde_json::Map<String, serde_json::Value>,
    identity: &serde_json::Map<String, serde_json::Value>,
    ordinal: u64,
    integrals: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let age = phase
        .get("age_history")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let age_fields: &[&str] = &[
        "pre_age_days",
        "onset_age_days",
        "post_age_days",
        "history_receipts",
        "prior_drainage_next_clock_kg_m2",
    ];
    if age.len() != age_fields.len() || age_fields.iter().any(|key| !age.contains_key(*key)) {
        return Err(bad());
    }
    let histories = age["history_receipts"].as_array().ok_or_else(bad)?;
    if histories.len() > 2 {
        return Err(bad());
    }
    let mut prior_kind = "";
    let mut saw_frost = false;
    let mut saw_condensation = false;
    for receipt in histories {
        let receipt = receipt.as_object().ok_or_else(bad)?;
        let kind = receipt
            .get("kind")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(bad)?;
        if !matches!(kind, "frost" | "condensation")
            || (kind == "frost" && !prior_kind.is_empty())
            || (kind == "condensation" && prior_kind == "condensation")
        {
            return Err(bad());
        }
        prior_kind = kind;
        saw_frost |= kind == "frost";
        saw_condensation |= kind == "condensation";
        validate_v3_phase_history_receipt(value, identity, ordinal, kind, receipt, integrals)?;
    }
    if (integrals["frost_kg_m2"].as_f64().ok_or_else(bad)? > 0.) != saw_frost
        || (integrals["condensation_kg_m2"].as_f64().ok_or_else(bad)? > 0.) != saw_condensation
    {
        return Err(bad());
    }
    Ok(())
}

fn validate_v3_phase_drainage(
    phase: &serde_json::Map<String, serde_json::Value>,
    drainage_mass: f64,
    drainage_enthalpy: f64,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let drainage = phase.get("litter_drainage");
    if drainage_mass == 0. && drainage_enthalpy == 0. {
        if !drainage.is_some_and(serde_json::Value::is_null) {
            return Err(bad());
        }
    } else {
        let drainage = drainage
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        if drainage
            .get("receiver_id")
            .and_then(serde_json::Value::as_str)
            != Some("litter")
            || drainage
                .get("mass_kg_m2")
                .and_then(serde_json::Value::as_f64)
                != Some(drainage_mass)
            || drainage
                .get("enthalpy_j_m2")
                .and_then(serde_json::Value::as_f64)
                != Some(drainage_enthalpy)
        {
            return Err(bad());
        }
    }
    Ok(())
}

fn validate_v3_phase_ground_states(
    ground: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let ground_fields = V3_PHASE_GROUND_FIELDS;
    if ground.len() != ground_fields.len() || ground_fields.iter().any(|k| !ground.contains_key(*k))
    {
        return Err(bad());
    }
    for state_name in ["pre_state", "post_state"] {
        let state = ground[state_name].as_object().ok_or_else(bad)?;
        let state_fields = V3_PHASE_GROUND_STATE_FIELDS;
        if state.len() != state_fields.len() || state_fields.iter().any(|k| !state.contains_key(*k))
        {
            return Err(bad());
        }
        let litter = state
            .get("litter")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        let litter_fields = V3_PHASE_LITTER_FIELDS;
        if litter.len() != litter_fields.len()
            || litter_fields.iter().any(|k| !litter.contains_key(*k))
        {
            return Err(bad());
        }
        if !matches!(
            litter
                .get("capacity_state")
                .and_then(serde_json::Value::as_str),
            Some("Free" | "CapacityActive")
        ) {
            return Err(bad());
        }
        for key in ["total_water_kg_m2", "liquid_kg_m2", "ice_kg_m2"] {
            if litter
                .get(key)
                .and_then(serde_json::Value::as_f64)
                .is_none_or(|x| !x.is_finite() || x < 0.)
            {
                return Err(bad());
            }
        }
        if litter
            .get("enthalpy_j_m2")
            .and_then(serde_json::Value::as_f64)
            .is_none_or(|x| !x.is_finite())
            || litter
                .get("temperature_k")
                .and_then(serde_json::Value::as_f64)
                .is_none_or(|x| !x.is_finite() || x <= 0.)
        {
            return Err(bad());
        }
        let soil = state
            .get("soil")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(bad)?;
        if soil.len() != 10 {
            return Err(bad());
        }
        let soil_fields = V3_PHASE_SOIL_FIELDS;
        for layer in soil {
            let layer = layer.as_object().ok_or_else(bad)?;
            if layer.len() != soil_fields.len()
                || soil_fields.iter().any(|k| !layer.contains_key(*k))
            {
                return Err(bad());
            }
            for key in ["total_water_kg_m2", "liquid_kg_m2", "ice_kg_m2"] {
                if layer
                    .get(key)
                    .and_then(serde_json::Value::as_f64)
                    .is_none_or(|x| !x.is_finite() || x < 0.)
                {
                    return Err(bad());
                }
            }
            if layer
                .get("enthalpy_j_m2")
                .and_then(serde_json::Value::as_f64)
                .is_none_or(|x| !x.is_finite())
                || layer
                    .get("temperature_k")
                    .and_then(serde_json::Value::as_f64)
                    .is_none_or(|x| !x.is_finite() || x <= 0.)
            {
                return Err(bad());
            }
        }
    }
    Ok(())
}

fn validate_v3_phase_ground_ledger(
    ground: &serde_json::Map<String, serde_json::Value>,
    ledger: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let ledger_fields: &[&str] = &[
        "liquid_in_kg_m2",
        "liquid_out_kg_m2",
        "ice_in_kg_m2",
        "ice_out_kg_m2",
        "rain_mass_in_kg_m2",
        "drain_mass_out_kg_m2",
        "liquid_energy_in_j_m2",
        "liquid_energy_out_j_m2",
        "ice_energy_in_j_m2",
        "ice_energy_out_j_m2",
        "rain_energy_in_j_m2",
        "drain_energy_out_j_m2",
        "vapor_energy_in_j_m2",
        "vapor_energy_out_j_m2",
        "litter_melt_kg_m2",
        "litter_freeze_kg_m2",
        "q_sw_j_m2",
        "q_lw_j_m2",
        "sensible_j_m2",
    ];
    if ledger.len() != ledger_fields.len() || ledger_fields.iter().any(|k| !ledger.contains_key(*k))
    {
        return Err(bad());
    }
    for key in ledger_fields {
        // NG ledger enthalpy postings are signed quantities. The
        // material and phase magnitudes below are the only fields
        // with a nonnegative domain; rejecting a negative energy
        // posting here conflicts with the receiver closure.
        let signed = key.ends_with("_j_m2");
        if ledger
            .get(*key)
            .and_then(serde_json::Value::as_f64)
            .is_none_or(|x| !x.is_finite() || (!signed && x < 0.))
        {
            return Err(bad());
        }
    }
    for key in [
        "top_litter_debit_j_m2",
        "top_soil_credit_j_m2",
        "snow_contact_out_j_m2",
    ] {
        if ground
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .is_none_or(|x| !x.is_finite())
        {
            return Err(bad());
        }
    }
    for key in [
        "internal_owner_debits_j_m2",
        "internal_receiver_credits_j_m2",
    ] {
        if ground
            .get(key)
            .and_then(serde_json::Value::as_array)
            .is_none_or(|values| {
                values.len() != 9
                    || values
                        .iter()
                        .any(|value| value.as_f64().is_none_or(|number| !number.is_finite()))
            })
        {
            return Err(bad());
        }
    }
    for key in ["soil_melt_kg_m2", "soil_freeze_kg_m2"] {
        if ground
            .get(key)
            .and_then(serde_json::Value::as_array)
            .is_none_or(|values| {
                values.len() != 10
                    || values.iter().any(|value| {
                        value
                            .as_f64()
                            .is_none_or(|number| !number.is_finite() || number < 0.)
                    })
            })
        {
            return Err(bad());
        }
    }
    Ok(())
}

fn validate_v3_phase_ground_receivers(
    ground: &serde_json::Map<String, serde_json::Value>,
    ledger: &serde_json::Map<String, serde_json::Value>,
    drainage_mass: f64,
    drainage_enthalpy: f64,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    // The phase drainage receipt is deliberately V3-only rather
    // than a generic ledger edge. Reconstruct its complete litter
    // material effect here before accepting publication bytes.
    let number = |object: &serde_json::Map<String, serde_json::Value>, key| {
        object
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(bad)
    };
    let pre_state = ground["pre_state"].as_object().ok_or_else(bad)?;
    let post_state = ground["post_state"].as_object().ok_or_else(bad)?;
    let pre_litter = pre_state["litter"].as_object().ok_or_else(bad)?;
    let post_litter = post_state["litter"].as_object().ok_or_else(bad)?;
    for litter in [pre_litter, post_litter] {
        if (number(litter, "total_water_kg_m2")?
            - number(litter, "liquid_kg_m2")?
            - number(litter, "ice_kg_m2")?)
        .abs()
            > 1e-9
        {
            return Err(bad());
        }
    }
    let mass_in = number(ledger, "liquid_in_kg_m2")?
        + number(ledger, "ice_in_kg_m2")?
        + number(ledger, "rain_mass_in_kg_m2")?
        + drainage_mass;
    let mass_out = number(ledger, "liquid_out_kg_m2")?
        + number(ledger, "ice_out_kg_m2")?
        + number(ledger, "drain_mass_out_kg_m2")?;
    if ((number(post_litter, "total_water_kg_m2")? - number(pre_litter, "total_water_kg_m2")?)
        - (mass_in - mass_out))
        .abs()
        > 1e-9
        || ((number(post_litter, "liquid_kg_m2")? - number(pre_litter, "liquid_kg_m2")?)
            - (number(ledger, "liquid_in_kg_m2")? - number(ledger, "liquid_out_kg_m2")?
                + number(ledger, "rain_mass_in_kg_m2")?
                - number(ledger, "drain_mass_out_kg_m2")?
                + drainage_mass
                + number(ledger, "litter_melt_kg_m2")?
                - number(ledger, "litter_freeze_kg_m2")?))
        .abs()
            > 1e-9
        || ((number(post_litter, "ice_kg_m2")? - number(pre_litter, "ice_kg_m2")?)
            - (number(ledger, "ice_in_kg_m2")?
                - number(ledger, "ice_out_kg_m2")?
                - number(ledger, "litter_melt_kg_m2")?
                + number(ledger, "litter_freeze_kg_m2")?))
        .abs()
            > 1e-9
    {
        return Err(bad());
    }
    if number(ledger, "rain_mass_in_kg_m2")? != 0.
        || number(ledger, "drain_mass_out_kg_m2")? != 0.
        || number(ledger, "rain_energy_in_j_m2")? != 0.
        || number(ledger, "drain_energy_out_j_m2")? != 0.
        || (number(post_litter, "enthalpy_j_m2")?
            - number(pre_litter, "enthalpy_j_m2")?
            - (number(ledger, "liquid_energy_in_j_m2")?
                - number(ledger, "liquid_energy_out_j_m2")?
                + number(ledger, "ice_energy_in_j_m2")?
                - number(ledger, "ice_energy_out_j_m2")?
                + number(ledger, "q_sw_j_m2")?
                + number(ledger, "q_lw_j_m2")?
                - number(ledger, "sensible_j_m2")?
                - number(ground, "top_litter_debit_j_m2")?
                - number(ground, "snow_contact_out_j_m2")?
                + drainage_enthalpy))
            .abs()
            > 1e-6
    {
        return Err(bad());
    }
    validate_v3_phase_soil_receivers(ground, pre_state, post_state)?;
    Ok(())
}

fn validate_v3_phase_cover(
    phase: &serde_json::Map<String, serde_json::Value>,
    identity: &serde_json::Map<String, serde_json::Value>,
    ordinal: u64,
    identity_fields: &[&str],
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    for (name, is_pre) in [("pre_cover", true), ("post_cover", false)] {
        let cover = phase
            .get(name)
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        let cover_fields: &[&str] = &[
            "fraction",
            "history_kg_m2",
            "prior_drainage_kg_m2",
            "shape_exponent",
            "sigma_topo_m",
            "next_clock",
        ];
        if cover.len() != cover_fields.len()
            || cover_fields.iter().any(|key| !cover.contains_key(*key))
        {
            return Err(bad());
        }
        for key in ["history_kg_m2", "prior_drainage_kg_m2", "sigma_topo_m"] {
            if cover
                .get(key)
                .and_then(serde_json::Value::as_f64)
                .is_none_or(|x| !x.is_finite() || x < 0.)
            {
                return Err(bad());
            }
        }
        if cover
            .get("fraction")
            .and_then(serde_json::Value::as_f64)
            .is_none_or(|x| !x.is_finite() || !(0. ..=1.).contains(&x))
            || cover
                .get("shape_exponent")
                .and_then(serde_json::Value::as_f64)
                .is_none_or(|x| !x.is_finite() || x <= 0.)
        {
            return Err(bad());
        }
        let cursor = cover
            .get("next_clock")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        if cursor.len() != identity_fields.len()
            || identity_fields.iter().any(|key| !cursor.contains_key(*key))
        {
            return Err(bad());
        }
        let cursor_tile = cursor.get("tile").and_then(serde_json::Value::as_u64);
        let cursor_provider = cursor.get("provider").and_then(serde_json::Value::as_u64);
        let cursor_ordinal = cursor.get("ordinal").and_then(serde_json::Value::as_u64);
        let cursor_start = cursor
            .get("exact_start_seconds")
            .and_then(serde_json::Value::as_u64);
        let cursor_end = cursor
            .get("exact_end_seconds")
            .and_then(serde_json::Value::as_u64);
        let identity_tile = identity.get("tile").and_then(serde_json::Value::as_u64);
        let identity_provider = identity.get("provider").and_then(serde_json::Value::as_u64);
        let identity_start = identity
            .get("exact_start_seconds")
            .and_then(serde_json::Value::as_u64);
        let identity_end = identity
            .get("exact_end_seconds")
            .and_then(serde_json::Value::as_u64);
        if cursor_tile != identity_tile
            || cursor_provider != identity_provider
            || cursor_start.is_none_or(|start| cursor_end.is_none_or(|end| end <= start))
            || (is_pre
                && (cursor_ordinal != Some(ordinal)
                    || cursor_start != identity_start
                    || cursor_end != identity_end))
            || (!is_pre
                && (cursor_ordinal != ordinal.checked_add(1)
                    || cursor_start != identity_end
                    || cursor_end != identity_end.and_then(|end| end.checked_add(1800))))
        {
            return Err(bad());
        }
    }
    Ok(())
}

fn validate_v3_phase_radiation(
    value: &serde_json::Value,
    phase: &serde_json::Map<String, serde_json::Value>,
    identity: &serde_json::Map<String, serde_json::Value>,
    ordinal: u64,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let radiation = phase.get("radiation");
    if !radiation.is_some_and(serde_json::Value::is_null) {
        let radiation = radiation
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        let raw_basis = value
            .get("cold_snow")
            .and_then(serde_json::Value::as_object)
            .and_then(|cold| cold.get("raw_basis_sha256"))
            .and_then(serde_json::Value::as_str);
        if !valid_radiation_custody(radiation, identity, ordinal, raw_basis) {
            return Err(bad());
        }
        validate_v3_phase_radiation_shape(radiation)?;
        let hour_start = radiation
            .get("hour_start_epoch_s")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(bad)?;
        let start = identity
            .get("exact_start_seconds")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(bad)?;
        if start < hour_start || start - hour_start != (ordinal % 2) * 1800 {
            return Err(bad());
        }
        if let Some(raw_basis) = value
            .get("cold_snow")
            .and_then(serde_json::Value::as_object)
            .and_then(|cold| cold.get("raw_basis_sha256"))
            .and_then(serde_json::Value::as_str)
        {
            if radiation
                .get("raw_basis_sha256")
                .and_then(serde_json::Value::as_str)
                != Some(raw_basis)
            {
                return Err(bad());
            }
        }
    }
    Ok(())
}

fn validate_v3_phase_endpoint(
    value: &serde_json::Value,
    phase: &serde_json::Map<String, serde_json::Value>,
    identity: &serde_json::Map<String, serde_json::Value>,
    ordinal: u64,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    if let Some(receipt) = phase
        .get("endpoint_receipt")
        .filter(|value| !value.is_null())
    {
        let receipt: openwepp_hillslope_orchestrator::supplied_native_contract::DrySnowReceipt =
            serde_json::from_value(receipt.clone()).map_err(|_| bad())?;
        let start = identity
            .get("exact_start_seconds")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(bad)?;
        let end = identity
            .get("exact_end_seconds")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(bad)?;
        if receipt.phase != "dry_snow_v1"
            || receipt.clock_ordinal != ordinal
            || receipt.start_epoch_s != start
            || receipt.end_epoch_s != end
            || !receipt.mass_kg_m2.is_finite()
            || receipt.mass_kg_m2 < 0.
            || !receipt.enthalpy_j_m2.is_finite()
            || (receipt.mass_kg_m2 == 0.
                && (receipt.enthalpy_j_m2 != 0.
                    || receipt.temperature_k.is_some()
                    || receipt.solver_witness.is_some()))
        {
            return Err(bad());
        }
        if let Some(sink_run) = value
            .get("sink_id")
            .and_then(serde_json::Value::as_object)
            .and_then(|sink| sink.get("run_id"))
            .and_then(serde_json::Value::as_u64)
        {
            if receipt.run_id != sink_run {
                return Err(bad());
            }
        }
        if let Some(binding) = value.get("binding").and_then(serde_json::Value::as_object) {
            for (binding_key, receipt_value) in [
                ("source_id", receipt.source_id.as_str()),
                ("provider_id", receipt.provider_id.as_str()),
                ("tile_id", receipt.tile_id.as_str()),
                ("area_id", receipt.area_id.as_str()),
            ] {
                if binding.get(binding_key).and_then(serde_json::Value::as_str)
                    != Some(receipt_value)
                {
                    return Err(bad());
                }
            }
        }
        if let Some(day) = value.get("identity").and_then(serde_json::Value::as_object) {
            if day
                .get("utc_date")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|date| date != receipt.utc_date)
                || day
                    .get("day_ordinal")
                    .and_then(serde_json::Value::as_u64)
                    .is_some_and(|ordinal| ordinal != receipt.day_ordinal)
            {
                return Err(bad());
            }
        }
    }
    Ok(())
}

const V3_COLD_CLOCK_FIELDS: &[&str] = &[
    "identity",
    "request_interval_id",
    "thermal_interval_id",
    "cover_proposal_id",
    "pre_snow",
    "post_snow",
    "pre_cover",
    "post_cover",
    "endpoint_receipt",
    "ground",
    "snow",
    "radiation",
];

const V3_PHASE_GROUND_FIELDS: &[&str] = &[
    "pre_state",
    "post_state",
    "ledger",
    "top_litter_debit_j_m2",
    "top_soil_credit_j_m2",
    "internal_owner_debits_j_m2",
    "internal_receiver_credits_j_m2",
    "soil_melt_kg_m2",
    "soil_freeze_kg_m2",
    "snow_contact_out_j_m2",
];

const V3_PHASE_GROUND_STATE_FIELDS: &[&str] = &["litter", "soil"];

const V3_PHASE_LITTER_FIELDS: &[&str] = &[
    "total_water_kg_m2",
    "capacity_state",
    "liquid_kg_m2",
    "ice_kg_m2",
    "enthalpy_j_m2",
    "temperature_k",
];

const V3_PHASE_SOIL_FIELDS: &[&str] = &[
    "total_water_kg_m2",
    "liquid_kg_m2",
    "ice_kg_m2",
    "enthalpy_j_m2",
    "temperature_k",
];

fn validate_v3_phase_history_receipt(
    value: &serde_json::Value,
    identity: &serde_json::Map<String, serde_json::Value>,
    ordinal: u64,
    kind: &str,
    receipt: &serde_json::Map<String, serde_json::Value>,
    integrals: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let run = receipt
        .get("run_id")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(bad)?;
    let tile = receipt
        .get("tile")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(bad)?;
    let provider = receipt
        .get("provider")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(bad)?;
    let sink_run = value
        .get("sink_id")
        .and_then(serde_json::Value::as_object)
        .and_then(|sink| sink.get("run_id"))
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(bad)?;
    if run != sink_run
        || tile
            != identity
                .get("tile")
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(bad)?
        || provider
            != identity
                .get("provider")
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(bad)?
        || receipt
            .get("clock_ordinal")
            .and_then(serde_json::Value::as_u64)
            != Some(ordinal)
        || receipt
            .get("receipt_id")
            .and_then(serde_json::Value::as_str)
            != Some(&format!(
                "phase-history:{run}:{tile}:{provider}:{ordinal}:{kind}"
            ))
    {
        return Err(bad());
    }
    let expected = if kind == "frost" {
        integrals["frost_kg_m2"].as_f64()
    } else {
        integrals["condensation_kg_m2"].as_f64()
    };
    if receipt
        .get("mass_kg_m2")
        .and_then(serde_json::Value::as_f64)
        != expected
    {
        return Err(bad());
    }
    Ok(())
}

fn validate_v3_phase_soil_receivers(
    ground: &serde_json::Map<String, serde_json::Value>,
    pre_state: &serde_json::Map<String, serde_json::Value>,
    post_state: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let number = |object: &serde_json::Map<String, serde_json::Value>, key| {
        object
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(bad)
    };
    let owner_faces = ground["internal_owner_debits_j_m2"]
        .as_array()
        .ok_or_else(bad)?;
    let receiver_faces = ground["internal_receiver_credits_j_m2"]
        .as_array()
        .ok_or_else(bad)?;
    if (number(ground, "top_litter_debit_j_m2")? + number(ground, "top_soil_credit_j_m2")?).abs()
        > 1e-6
        || owner_faces
            .iter()
            .zip(receiver_faces)
            .any(|(owner, receiver)| {
                owner
                    .as_f64()
                    .zip(receiver.as_f64())
                    .is_none_or(|(owner, receiver)| (owner + receiver).abs() > 1e-6)
            })
    {
        return Err(bad());
    }
    let pre_soil = pre_state["soil"].as_array().ok_or_else(bad)?;
    let post_soil = post_state["soil"].as_array().ok_or_else(bad)?;
    let soil_melt = ground["soil_melt_kg_m2"].as_array().ok_or_else(bad)?;
    let soil_freeze = ground["soil_freeze_kg_m2"].as_array().ok_or_else(bad)?;
    for index in 0..10 {
        let pre = pre_soil[index].as_object().ok_or_else(bad)?;
        let post = post_soil[index].as_object().ok_or_else(bad)?;
        let melt = soil_melt[index].as_f64().ok_or_else(bad)?;
        let freeze = soil_freeze[index].as_f64().ok_or_else(bad)?;
        if (number(pre, "total_water_kg_m2")?
            - number(pre, "liquid_kg_m2")?
            - number(pre, "ice_kg_m2")?)
        .abs()
            > 1e-9
            || (number(post, "total_water_kg_m2")?
                - number(post, "liquid_kg_m2")?
                - number(post, "ice_kg_m2")?)
            .abs()
                > 1e-9
            || (number(post, "total_water_kg_m2")? - number(pre, "total_water_kg_m2")?).abs() > 1e-9
            || ((number(post, "liquid_kg_m2")? - number(pre, "liquid_kg_m2")?) - (melt - freeze))
                .abs()
                > 1e-9
            || ((number(post, "ice_kg_m2")? - number(pre, "ice_kg_m2")?) + melt - freeze).abs()
                > 1e-9
        {
            return Err(bad());
        }
        let face_delta = if index == 0 {
            -number(ground, "top_soil_credit_j_m2")? - owner_faces[0].as_f64().ok_or_else(bad)?
        } else if index == 9 {
            -receiver_faces[8].as_f64().ok_or_else(bad)?
        } else {
            -receiver_faces[index - 1].as_f64().ok_or_else(bad)?
                - owner_faces[index].as_f64().ok_or_else(bad)?
        };
        if ((number(post, "enthalpy_j_m2")? - number(pre, "enthalpy_j_m2")?) - face_delta).abs()
            > 1e-6
        {
            return Err(bad());
        }
    }
    Ok(())
}

fn validate_v3_phase_radiation_shape(
    radiation: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
    let radiation_fields: &[&str] = &[
        "raw_basis_sha256",
        "latitude_deg",
        "longitude_deg",
        "utc_year",
        "utc_day_of_year",
        "hour_start_epoch_s",
        "daylight_clock_mask",
        "effective_cosine",
        "hourly_sw_w_m2",
        "clock_sw_w_m2",
        "lw_down_w_m2",
        "carried_fraction",
    ];
    if radiation.len() != radiation_fields.len()
        || radiation_fields
            .iter()
            .any(|key| !radiation.contains_key(*key))
        || !radiation
            .get("raw_basis_sha256")
            .and_then(serde_json::Value::as_str)
            .is_some_and(is_digest)
    {
        return Err(bad());
    }
    let finite_in = |key: &str, lower: f64, upper: f64| {
        radiation
            .get(key)
            .and_then(serde_json::Value::as_f64)
            .is_some_and(|x| x.is_finite() && (lower..=upper).contains(&x))
    };
    if !finite_in("latitude_deg", -90., 90.)
        || !finite_in("longitude_deg", 0., 360.)
        || !finite_in("lw_down_w_m2", 0., f64::INFINITY)
        || !finite_in("carried_fraction", 0., 1.)
        || radiation
            .get("utc_day_of_year")
            .and_then(serde_json::Value::as_u64)
            .is_none_or(|day| !(1..=366).contains(&day))
        || radiation
            .get("utc_year")
            .and_then(serde_json::Value::as_u64)
            .is_none_or(|year| year > u64::from(u32::MAX))
    {
        return Err(bad());
    }
    match radiation.get("effective_cosine") {
        Some(serde_json::Value::Null) => {}
        Some(value)
            if value
                .as_f64()
                .is_some_and(|x| x.is_finite() && (0. ..=1.).contains(&x)) => {}
        _ => return Err(bad()),
    }
    for key in ["hourly_sw_w_m2", "clock_sw_w_m2"] {
        if radiation
            .get(key)
            .and_then(serde_json::Value::as_array)
            .is_none_or(|values| {
                values.len() != 4
                    || values
                        .iter()
                        .any(|value| value.as_f64().is_none_or(|x| !x.is_finite() || x < 0.))
            })
        {
            return Err(bad());
        }
    }
    if radiation
        .get("daylight_clock_mask")
        .and_then(serde_json::Value::as_array)
        .is_none_or(|values| values.len() != 2 || values.iter().any(|value| !value.is_boolean()))
    {
        return Err(bad());
    }
    Ok(())
}

fn validate_v3_tagged_edge(
    edge: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let kind = edge
        .get("kind")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(bad)?;
    let expected: &[&str] = match kind {
        "external_ingress" => &[
            "kind",
            "receiver_layer",
            "donor_lineage",
            "mass_kg_m2",
            "enthalpy_j_m2",
            "donor_debit_mass_kg_m2",
            "donor_debit_enthalpy_j_m2",
            "receiver_credit_mass_kg_m2",
            "receiver_credit_enthalpy_j_m2",
        ],
        "external_egress" => &[
            "kind",
            "donor_layer",
            "donor_lineage",
            "receiver_lineage",
            "sink",
            "mass_kg_m2",
            "enthalpy_j_m2",
            "donor_debit_mass_kg_m2",
            "donor_debit_enthalpy_j_m2",
            "receiver_credit_mass_kg_m2",
            "receiver_credit_enthalpy_j_m2",
        ],
        "internal" => &[
            "kind",
            "donor_layer",
            "receiver_layer",
            "donor_lineage",
            "receiver_lineage",
            "source",
            "mass_kg_m2",
            "enthalpy_j_m2",
            "donor_debit_mass_kg_m2",
            "receiver_credit_mass_kg_m2",
            "donor_debit_enthalpy_j_m2",
            "receiver_credit_enthalpy_j_m2",
        ],
        _ => return Err(bad()),
    };
    if edge.len() != expected.len() || expected.iter().any(|key| !edge.contains_key(*key)) {
        return Err(bad());
    }
    match kind {
        "external_ingress"
            if edge
                .get("donor_debit_mass_kg_m2")
                .is_some_and(serde_json::Value::is_null)
                && edge
                    .get("donor_debit_enthalpy_j_m2")
                    .is_some_and(serde_json::Value::is_null) =>
        {
            Ok(())
        }
        "external_egress"
            if edge
                .get("receiver_credit_mass_kg_m2")
                .is_some_and(serde_json::Value::is_null)
                && edge
                    .get("receiver_credit_enthalpy_j_m2")
                    .is_some_and(serde_json::Value::is_null) =>
        {
            Ok(())
        }
        "internal"
            if expected[6..]
                .iter()
                .all(|key| !edge.get(*key).is_some_and(serde_json::Value::is_null)) =>
        {
            Ok(())
        }
        _ => Err(bad()),
    }
}

/// Preserve the renderer's two-clock receipt addition tree.  This must not be
/// regrouped with a later daily accumulator: finite binary addition is not
/// associative.
fn v3_two_clock_receipt_sum(left: f64, right: f64) -> f64 {
    left + right
}

/// WB14 publishes two independent balances.  A large runoff term belongs only
/// to the drain balance and must never dilute the ingress/infiltration test.
fn v3_wb14_partition_is_closed(
    ingress: f64,
    infiltration: f64,
    retention: f64,
    runoff: f64,
    drain: f64,
    absolute: f64,
) -> bool {
    let ingress_scale = ingress.abs() + infiltration.abs() + retention.abs();
    let floor_scale = drain.abs() + ingress.abs() + runoff.abs();
    (ingress - infiltration - retention).abs() <= absolute + 1e-8 * ingress_scale
        && (drain - ingress - runoff).abs() <= absolute + 1e-8 * floor_scale
}

/// The combined-energy scale is the sum of magnitudes of each carried owner,
/// not the magnitude after litter/soil or layer aggregation.
fn v3_energy_owner_scale(
    state: &serde_json::Value,
) -> Result<(f64, f64), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let state = state.as_object().ok_or_else(bad)?;
    let litter = state
        .get("litter")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let litter = litter
        .get("enthalpy_j_m2")
        .and_then(serde_json::Value::as_f64)
        .filter(|value| value.is_finite())
        .ok_or_else(bad)?
        .abs();
    let soil = state
        .get("soil")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?
        .iter()
        .map(|layer| {
            layer
                .as_object()
                .and_then(|layer| layer.get("enthalpy_j_m2"))
                .and_then(serde_json::Value::as_f64)
                .filter(|value| value.is_finite())
                .map(f64::abs)
                .ok_or_else(bad)
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .sum::<f64>();
    Ok((litter, soil))
}

fn v3_endpoint_energy_scale(
    renderer_scale: f64,
    initial: (f64, f64),
    final_: (f64, f64),
    inward_energy: f64,
) -> f64 {
    renderer_scale + initial.0 + initial.1 + final_.0 + final_.1 + inward_energy.abs()
}

fn v3_gross_phase_total(litter: f64, soil: &[f64], transport: &[f64]) -> Option<f64> {
    if !litter.is_finite()
        || litter < 0.
        || soil
            .iter()
            .chain(transport)
            .any(|value| !value.is_finite() || *value < 0.)
    {
        return None;
    }
    Some(litter + soil.iter().sum::<f64>() + transport.iter().sum::<f64>())
}

/// Require the closed hourly V3 ground record before inspecting its receipts.
///
/// This is deliberately called before the paired-clock and partition joins so
/// malformed records retain the validator's original rejection precedence.
fn validate_v3_raw_ground_hour_shape(
    hour: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let hour_fields: &[&str] = &[
        "hour_ordinal",
        "interval_id",
        "receipt_id",
        "pre_state",
        "post_state",
        "ledger",
        "top_litter_debit_j_m2",
        "top_soil_credit_j_m2",
        "internal_owner_debits_j_m2",
        "internal_receiver_credits_j_m2",
        "soil_melt_kg_m2",
        "soil_freeze_kg_m2",
        "transport_soil_melt_kg_m2",
        "transport_soil_freeze_kg_m2",
        "snow_contact_out_j_m2",
        "edges",
    ];
    if hour.len() != hour_fields.len()
        || hour_fields.iter().any(|key| !hour.contains_key(*key))
        || hour
            .get("receipt_id")
            .and_then(serde_json::Value::as_str)
            .is_none_or(str::is_empty)
    {
        return Err(bad());
    }
    Ok(())
}

type V3RawGroundClockPair<'a> = (
    &'a serde_json::Map<String, serde_json::Value>,
    &'a serde_json::Map<String, serde_json::Value>,
);

/// Resolve and join the two thermal receipts for one hourly V3 record.
///
/// Keep this join ahead of ledger decoding: it is the established order for
/// malformed paired-clock rejection and for the final-state handoff.
fn v3_raw_ground_hour_clocks<'a>(
    value: &'a serde_json::Value,
    clocks: &'a [serde_json::Value],
    hour: &serde_json::Map<String, serde_json::Value>,
    hour_index: usize,
) -> Result<V3RawGroundClockPair<'a>, NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let first = v3_clock_body(&clocks[hour_index * 2])?;
    let second = v3_clock_body(&clocks[hour_index * 2 + 1])?;
    let first_ground = v3_raw_object(first.get("ground").ok_or_else(bad)?)?;
    let second_ground = v3_raw_object(second.get("ground").ok_or_else(bad)?)?;
    if hour.get("interval_id").and_then(serde_json::Value::as_u64)
        != first
            .get("request_interval_id")
            .and_then(serde_json::Value::as_u64)
        || first.get("request_interval_id") != second.get("request_interval_id")
    {
        return Err(bad());
    }
    let next = if hour_index == 23 {
        value.get("final_state")
    } else {
        v3_clock_body(&clocks[hour_index * 2 + 2])?
            .get("ground")
            .and_then(|ground| ground.get("pre_state"))
    };
    if !v5_json_bits_eq(first_ground.get("pre_state"), hour.get("pre_state"))
        || (hour_index == 0
            && !v5_json_bits_eq(first_ground.get("pre_state"), value.get("initial_state")))
        || !v5_json_bits_eq(
            first_ground.get("post_state"),
            second_ground.get("pre_state"),
        )
        || !v5_json_bits_eq(
            second_ground
                .get("post_state")
                .and_then(|state| state.get("litter")),
            hour.get("post_state").and_then(|state| state.get("litter")),
        )
        || !v5_json_bits_eq(hour.get("post_state"), next)
    {
        return Err(bad());
    }
    Ok((first_ground, second_ground))
}

/// Fold one hour's native WB14 receipts into the renderer's scale tree.
fn validate_v3_raw_ground_hour_partition<F>(
    partition: &serde_json::Map<String, serde_json::Value>,
    ledger: &serde_json::Map<String, serde_json::Value>,
    number: &F,
    renderer_scale: &mut [f64; 4],
    ingress_mass: &mut f64,
    ingress_energy: &mut f64,
) -> Result<(), NativeDayPublicationError>
where
    F: Fn(
        &serde_json::Map<String, serde_json::Value>,
        &str,
    ) -> Result<f64, NativeDayPublicationError>,
{
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    // Preserve the renderer's one-receipt `add` tree.
    renderer_scale[0] += number(ledger, "liquid_in_kg_m2")?.abs()
        + number(ledger, "liquid_out_kg_m2")?.abs()
        + number(ledger, "ice_in_kg_m2")?.abs()
        + number(ledger, "ice_out_kg_m2")?.abs()
        + number(ledger, "rain_mass_in_kg_m2")?.abs()
        + number(ledger, "drain_mass_out_kg_m2")?.abs();
    renderer_scale[1] += number(ledger, "liquid_in_kg_m2")?.abs()
        + number(ledger, "liquid_out_kg_m2")?.abs()
        + number(ledger, "rain_mass_in_kg_m2")?.abs()
        + number(ledger, "drain_mass_out_kg_m2")?.abs();
    renderer_scale[2] +=
        number(ledger, "ice_in_kg_m2")?.abs() + number(ledger, "ice_out_kg_m2")?.abs();
    for (unit, drain, absolute, total) in [
        ("kg_m2", "drain_mass_out_kg_m2", 1e-9, ingress_mass),
        ("j_m2", "drain_energy_out_j_m2", 1e-6, ingress_energy),
    ] {
        let ingress = number(partition, &format!("ingress_{unit}"))?;
        let infiltration = number(partition, &format!("infiltration_{unit}"))?;
        let retention = number(partition, &format!("retention_{unit}"))?;
        let runoff = number(partition, &format!("runoff_{unit}"))?;
        if unit == "kg_m2"
            && [ingress, infiltration, retention, runoff]
                .iter()
                .any(|value| *value < 0.)
        {
            return Err(bad());
        }
        if !v3_wb14_partition_is_closed(
            ingress,
            infiltration,
            retention,
            runoff,
            number(ledger, drain)?,
            absolute,
        ) {
            return Err(bad());
        }
        *total += ingress;
    }
    Ok(())
}

/// Join each hour's declared ground receipts to its two thermal-clock halves.
fn validate_v3_raw_ground_hour_receipts<F>(
    hour: &serde_json::Map<String, serde_json::Value>,
    first_ground: &serde_json::Map<String, serde_json::Value>,
    second_ground: &serde_json::Map<String, serde_json::Value>,
    ledger: &serde_json::Map<String, serde_json::Value>,
    ledger_map: &[(&str, &str, f64, u8)],
    totals: &mut std::collections::BTreeMap<&str, f64>,
    number: &F,
) -> Result<(), NativeDayPublicationError>
where
    F: Fn(
        &serde_json::Map<String, serde_json::Value>,
        &str,
    ) -> Result<f64, NativeDayPublicationError>,
{
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let left = v3_raw_object(first_ground.get("ledger").ok_or_else(bad)?)?;
    let right = v3_raw_object(second_ground.get("ledger").ok_or_else(bad)?)?;
    for &(source, target, _sign, _mask) in ledger_map {
        let value = number(ledger, source)?;
        if !same_f64(
            value,
            v3_two_clock_receipt_sum(number(left, source)?, number(right, source)?),
        ) {
            return Err(bad());
        }
        *totals.get_mut(target).ok_or_else(bad)? += value;
    }
    for key in [
        "top_litter_debit_j_m2",
        "top_soil_credit_j_m2",
        "snow_contact_out_j_m2",
    ] {
        if !same_f64(
            number(hour, key)?,
            v3_two_clock_receipt_sum(number(first_ground, key)?, number(second_ground, key)?),
        ) {
            return Err(bad());
        }
    }
    for key in [
        "internal_owner_debits_j_m2",
        "internal_receiver_credits_j_m2",
        "soil_melt_kg_m2",
        "soil_freeze_kg_m2",
    ] {
        let hourly = hour
            .get(key)
            .and_then(serde_json::Value::as_array)
            .ok_or_else(bad)?;
        let left = first_ground
            .get(key)
            .and_then(serde_json::Value::as_array)
            .ok_or_else(bad)?;
        let right = second_ground
            .get(key)
            .and_then(serde_json::Value::as_array)
            .ok_or_else(bad)?;
        if hourly.len() != left.len() || hourly.len() != right.len() {
            return Err(bad());
        }
        for ((hourly, left), right) in hourly.iter().zip(left).zip(right) {
            if hourly.as_f64().filter(|value| value.is_finite())
                != left
                    .as_f64()
                    .filter(|value| value.is_finite())
                    .zip(right.as_f64().filter(|value| value.is_finite()))
                    .map(|(left, right)| v3_two_clock_receipt_sum(left, right))
            {
                return Err(bad());
            }
        }
    }
    Ok(())
}

fn validate_v3_raw_ground_hour_vapor<F>(
    ledger: &serde_json::Map<String, serde_json::Value>,
    number: &F,
    vapor_in: &mut f64,
    vapor_out: &mut f64,
) -> Result<(), NativeDayPublicationError>
where
    F: Fn(
        &serde_json::Map<String, serde_json::Value>,
        &str,
    ) -> Result<f64, NativeDayPublicationError>,
{
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    for direction in ["in", "out"] {
        if (number(ledger, &format!("vapor_energy_{direction}_j_m2"))?
            - number(ledger, &format!("liquid_energy_{direction}_j_m2"))?
            - number(ledger, &format!("ice_energy_{direction}_j_m2"))?)
        .abs()
            > 1e-6
        {
            return Err(bad());
        }
    }
    *vapor_in += number(ledger, "vapor_energy_in_j_m2")?;
    *vapor_out += number(ledger, "vapor_energy_out_j_m2")?;
    Ok(())
}

fn v3_raw_ground_hour_litter_drainage<F>(
    clocks: &[serde_json::Value],
    hour_index: usize,
    number: &F,
    inward: &mut [(f64, f64); 24],
) -> Result<(), NativeDayPublicationError>
where
    F: Fn(
        &serde_json::Map<String, serde_json::Value>,
        &str,
    ) -> Result<f64, NativeDayPublicationError>,
{
    for phase in [
        clocks[hour_index * 2].get("phase"),
        clocks[hour_index * 2 + 1].get("phase"),
    ]
    .into_iter()
    .flatten()
    {
        if let Some(drain) = phase
            .get("litter_drainage")
            .filter(|value| !value.is_null())
        {
            let drainage = v3_raw_object(drain)?;
            let mass = number(drainage, "mass_kg_m2")?;
            let energy = number(drainage, "enthalpy_j_m2")?;
            inward[hour_index].0 += mass;
            inward[hour_index].1 += energy;
        }
    }
    for common in [
        clocks[hour_index * 2].get("common_node"),
        clocks[hour_index * 2 + 1].get("common_node"),
    ]
    .into_iter()
    .flatten()
    {
        let integrals = v3_raw_object(common.get("integrals").ok_or(
            NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure"),
        )?)?;
        let projection = v3_raw_object(common.get("contact_projection").ok_or(
            NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure"),
        )?)?;
        inward[hour_index].0 +=
            number(projection, "snow_to_litter_melt_kg_m2")? + number(integrals, "melt_kg_m2")?;
        inward[hour_index].1 += number(projection, "meltwater_enthalpy_to_litter_j_m2")?
            + 333_600. * number(integrals, "melt_kg_m2")?;
    }
    Ok(())
}

const V3_RAW_LEDGER_MAP: &[(&str, &str, f64, u8)] = &[
    ("liquid_in_kg_m2", "vapor_liquid_mass_in_kg_m2", 1., 3),
    ("liquid_out_kg_m2", "vapor_liquid_mass_out_kg_m2", -1., 3),
    ("ice_in_kg_m2", "vapor_ice_mass_in_kg_m2", 1., 5),
    ("ice_out_kg_m2", "vapor_ice_mass_out_kg_m2", -1., 5),
    ("rain_mass_in_kg_m2", "rain_mass_in_kg_m2", 1., 3),
    ("drain_mass_out_kg_m2", "floor_drain_mass_out_kg_m2", -1., 3),
    ("liquid_energy_in_j_m2", "liquid_energy_in_j_m2", 1., 8),
    ("liquid_energy_out_j_m2", "liquid_energy_out_j_m2", -1., 8),
    ("ice_energy_in_j_m2", "ice_energy_in_j_m2", 1., 8),
    ("ice_energy_out_j_m2", "ice_energy_out_j_m2", -1., 8),
    ("rain_energy_in_j_m2", "rain_energy_in_j_m2", 1., 8),
    (
        "drain_energy_out_j_m2",
        "floor_drain_energy_out_j_m2",
        -1.,
        8,
    ),
    ("q_sw_j_m2", "q_sw_j_m2", 1., 8),
    ("q_lw_j_m2", "q_lw_j_m2", 1., 8),
    ("sensible_j_m2", "sensible_j_m2", -1., 8),
];

struct V3RawGroundTotals<'a> {
    totals: std::collections::BTreeMap<&'a str, f64>,
    melt: f64,
    freeze: f64,
    vin: f64,
    vout: f64,
    ingress_m: f64,
    ingress_h: f64,
    top_conductive: f64,
    internal_conductive: f64,
    snow_contact: f64,
    renderer_scale: [f64; 4],
    inward: [(f64, f64); 24],
}

impl<'a> V3RawGroundTotals<'a> {
    fn new(authoritative: &'a serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            totals: authoritative
                .keys()
                .map(String::as_str)
                .map(|key| (key, 0.))
                .collect(),
            melt: 0.,
            freeze: 0.,
            vin: 0.,
            vout: 0.,
            ingress_m: 0.,
            ingress_h: 0.,
            top_conductive: 0.,
            internal_conductive: 0.,
            snow_contact: 0.,
            renderer_scale: [0.; 4],
            inward: [(0., 0.); 24],
        }
    }
}

fn v3_raw_ground_number(
    object: &serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Result<f64, NativeDayPublicationError> {
    object
        .get(key)
        .and_then(serde_json::Value::as_f64)
        .filter(|value| value.is_finite())
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V3 raw ground daily closure",
        ))
}

#[derive(Clone, Copy)]
enum RawGroundEnergyScope {
    Separate,
    OwnerEpochs,
}
fn validate_v3_raw_ground_daily(
    value: &serde_json::Value,
    clocks: &[serde_json::Value],
) -> Result<(), NativeDayPublicationError> {
    validate_native_raw_ground_daily(value, clocks, RawGroundEnergyScope::Separate)
}
fn validate_native_raw_ground_daily(
    value: &serde_json::Value,
    clocks: &[serde_json::Value],
    scope: RawGroundEnergyScope,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let diagnostics = v3_raw_object(value.get("diagnostics").ok_or_else(bad)?)?;
    let hours = diagnostics
        .get("hourly")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let partitions = diagnostics
        .get("wb14_partitions")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let auth = v3_raw_object(value.get("authoritative").ok_or_else(bad)?)?;
    let footer = v3_raw_object(value.get("residuals").ok_or_else(bad)?)?;
    if clocks.len() != 48 || hours.len() != 24 || partitions.len() != 24 {
        return Err(bad());
    }
    let mut accum = V3RawGroundTotals::new(auth);
    for hour_index in 0..24 {
        let hour = v3_raw_object(&hours[hour_index])?;
        let partition = v3_raw_object(&partitions[hour_index])?;
        fold_v3_raw_ground_hour(
            value, clocks, hour, partition, hour_index, &mut accum, scope,
        )?;
    }
    validate_v3_raw_ground_footer(value, diagnostics, auth, footer, &accum, scope)?;
    Ok(())
}

fn fold_v3_raw_ground_hour(
    value: &serde_json::Value,
    clocks: &[serde_json::Value],
    hour: &serde_json::Map<String, serde_json::Value>,
    partition: &serde_json::Map<String, serde_json::Value>,
    hour_index: usize,
    accum: &mut V3RawGroundTotals<'_>,
    scope: RawGroundEnergyScope,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let number = v3_raw_ground_number;
    match scope {
        RawGroundEnergyScope::Separate => validate_v3_raw_ground_hour_shape(hour)?,
        RawGroundEnergyScope::OwnerEpochs => {
            let mut ordinary = hour.clone();
            ordinary.remove("energy_scope");
            validate_v3_raw_ground_hour_shape(&ordinary)?;
        }
    }
    if partition
        .get("hour_ordinal")
        .and_then(serde_json::Value::as_u64)
        != Some(hour_index as u64)
    {
        return Err(bad());
    }
    let (first_ground, second_ground) = v3_raw_ground_hour_clocks(value, clocks, hour, hour_index)?;
    let ledger = v3_raw_object(hour.get("ledger").ok_or_else(bad)?)?;
    validate_v3_raw_ground_hour_partition(
        partition,
        ledger,
        &number,
        &mut accum.renderer_scale,
        &mut accum.ingress_m,
        &mut accum.ingress_h,
    )?;
    validate_v3_raw_ground_hour_receipts(
        hour,
        first_ground,
        second_ground,
        ledger,
        V3_RAW_LEDGER_MAP,
        &mut accum.totals,
        &number,
    )?;
    fold_v3_raw_ground_contact(hour, first_ground, second_ground, ledger, accum)?;
    fold_v3_raw_ground_phase(hour, ledger, accum)?;
    validate_v3_raw_ground_hour_vapor(ledger, &number, &mut accum.vin, &mut accum.vout)?;
    v3_raw_ground_hour_litter_drainage(clocks, hour_index, &number, &mut accum.inward)?;
    let mut bridge = [[0.; 4]; 10];
    let mut hourly_ingress = [0.; 2];
    for edge in hour
        .get("edges")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?
    {
        fold_v3_raw_ground_edge(edge, &mut bridge, &mut hourly_ingress, accum)?;
    }
    if !same_f64(hourly_ingress[0], number(partition, "ingress_kg_m2")?)
        || !same_f64(hourly_ingress[1], number(partition, "ingress_j_m2")?)
    {
        return Err(bad());
    }
    validate_v3_raw_ground_transport_soil(hour, second_ground, &bridge)?;
    Ok(())
}

fn validate_v3_raw_ground_footer(
    value: &serde_json::Value,
    diagnostics: &serde_json::Map<String, serde_json::Value>,
    auth: &serde_json::Map<String, serde_json::Value>,
    footer: &serde_json::Map<String, serde_json::Value>,
    accum: &V3RawGroundTotals<'_>,
    scope: RawGroundEnergyScope,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let totals = &accum.totals;
    let melt = accum.melt;
    let freeze = accum.freeze;
    let vin = accum.vin;
    let vout = accum.vout;
    let ingress_m = accum.ingress_m;
    let ingress_h = accum.ingress_h;
    let inward = accum.inward;
    if totals.get("external_ingress_mass_kg_m2") != Some(&ingress_m)
        || totals.get("external_ingress_energy_j_m2") != Some(&ingress_h)
    {
        return Err(bad());
    }
    for (key, sum) in totals {
        if auth.get(*key).and_then(serde_json::Value::as_f64) != Some(*sum) {
            return Err(bad());
        }
    }
    for (key, sum) in [
        ("gross_melt_kg_m2", melt),
        ("gross_freeze_kg_m2", freeze),
        ("vapor_energy_in_j_m2", vin),
        ("vapor_energy_out_j_m2", vout),
    ] {
        if diagnostics.get(key).and_then(serde_json::Value::as_f64) != Some(sum) {
            return Err(bad());
        }
    }
    let inward = inward.iter().fold((0., 0.), |total, hourly| {
        (total.0 + hourly.0, total.1 + hourly.1)
    });
    for (i, axis, field, unit) in [
        (0, "mass", "total_water_kg_m2", "kg_m2"),
        (1, "liquid", "liquid_kg_m2", "kg_m2"),
        (2, "ice", "ice_kg_m2", "kg_m2"),
        (3, "energy", "enthalpy_j_m2", "j_m2"),
    ] {
        if i == 3 && matches!(scope, RawGroundEnergyScope::OwnerEpochs) {
            continue;
        }
        let start = v3_raw_ground_state_total(value.get("initial_state").ok_or_else(bad)?, field)?;
        let end = v3_raw_ground_state_total(value.get("final_state").ok_or_else(bad)?, field)?;
        let (r, scale) = v3_raw_ground_axis(value, accum, inward, start, end, i)?;
        let absolute = if i == 3 { 1e-6 } else { 1e-9 };
        let actual = footer
            .get(&format!("{axis}_{unit}"))
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(bad)?;
        let actual_scale = footer
            .get(&format!("{axis}_scale_{unit}"))
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(bad)?;
        if r.abs() > absolute + 1e-8 * scale
            || actual.to_bits() != r.to_bits()
            || actual_scale.to_bits() != scale.to_bits()
        {
            return Err(bad());
        }
    }
    Ok(())
}

fn fold_v3_raw_ground_contact(
    hour: &serde_json::Map<String, serde_json::Value>,
    first_ground: &serde_json::Map<String, serde_json::Value>,
    second_ground: &serde_json::Map<String, serde_json::Value>,
    ledger: &serde_json::Map<String, serde_json::Value>,
    accum: &mut V3RawGroundTotals<'_>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let number = v3_raw_ground_number;
    let first_contact = number(first_ground, "snow_contact_out_j_m2")?;
    let second_contact = number(second_ground, "snow_contact_out_j_m2")?;
    let contact = number(hour, "snow_contact_out_j_m2")?;
    if !same_f64(
        contact,
        v3_two_clock_receipt_sum(first_contact, second_contact),
    ) {
        return Err(bad());
    }
    let contact_scale = first_contact.abs() + second_contact.abs();
    accum.renderer_scale[3] += number(ledger, "q_sw_j_m2")?.abs()
        + number(ledger, "q_lw_j_m2")?.abs()
        + number(ledger, "sensible_j_m2")?.abs()
        + number(ledger, "liquid_energy_in_j_m2")?.abs()
        + number(ledger, "liquid_energy_out_j_m2")?.abs()
        + number(ledger, "ice_energy_in_j_m2")?.abs()
        + number(ledger, "ice_energy_out_j_m2")?.abs()
        + number(ledger, "rain_energy_in_j_m2")?.abs()
        + number(ledger, "drain_energy_out_j_m2")?.abs()
        + number(hour, "top_litter_debit_j_m2")?.abs()
        + number(hour, "top_soil_credit_j_m2")?.abs()
        + hour["internal_owner_debits_j_m2"]
            .as_array()
            .ok_or_else(bad)?
            .iter()
            .map(serde_json::Value::as_f64)
            .collect::<Option<Vec<_>>>()
            .ok_or_else(bad)?
            .iter()
            .map(|x| x.abs())
            .sum::<f64>()
        + hour["internal_receiver_credits_j_m2"]
            .as_array()
            .ok_or_else(bad)?
            .iter()
            .map(serde_json::Value::as_f64)
            .collect::<Option<Vec<_>>>()
            .ok_or_else(bad)?
            .iter()
            .map(|x| x.abs())
            .sum::<f64>()
        + contact_scale;
    accum.top_conductive +=
        number(hour, "top_litter_debit_j_m2")? + number(hour, "top_soil_credit_j_m2")?;
    accum.internal_conductive += hour["internal_owner_debits_j_m2"]
        .as_array()
        .ok_or_else(bad)?
        .iter()
        .map(serde_json::Value::as_f64)
        .collect::<Option<Vec<_>>>()
        .ok_or_else(bad)?
        .iter()
        .sum::<f64>()
        + hour["internal_receiver_credits_j_m2"]
            .as_array()
            .ok_or_else(bad)?
            .iter()
            .map(serde_json::Value::as_f64)
            .collect::<Option<Vec<_>>>()
            .ok_or_else(bad)?
            .iter()
            .sum::<f64>();
    accum.snow_contact += contact;
    Ok(())
}

fn fold_v3_raw_ground_phase(
    hour: &serde_json::Map<String, serde_json::Value>,
    ledger: &serde_json::Map<String, serde_json::Value>,
    accum: &mut V3RawGroundTotals<'_>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let number = v3_raw_ground_number;
    for (name, total) in [("melt", &mut accum.melt), ("freeze", &mut accum.freeze)] {
        let components = |key: String| {
            hour.get(&key)
                .and_then(serde_json::Value::as_array)
                .ok_or_else(bad)?
                .iter()
                .map(serde_json::Value::as_f64)
                .collect::<Option<Vec<_>>>()
                .filter(|values| values.iter().all(|x| x.is_finite() && *x >= 0.))
                .ok_or_else(bad)
        };
        *total += v3_gross_phase_total(
            number(ledger, &format!("litter_{name}_kg_m2"))?,
            &components(format!("soil_{name}_kg_m2"))?,
            &components(format!("transport_soil_{name}_kg_m2"))?,
        )
        .ok_or_else(bad)?;
    }
    Ok(())
}

fn validate_v3_raw_ground_edge_lineage(
    edge: &serde_json::Map<String, serde_json::Value>,
    kind: &str,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    match kind {
        "external_ingress"
            if edge
                .get("donor_lineage")
                .and_then(serde_json::Value::as_str)
                == Some("native-wb14-ingress") => {}
        "external_egress" => {
            let donor = edge
                .get("donor_layer")
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(bad)?;
            let sink = edge
                .get("sink")
                .and_then(serde_json::Value::as_str)
                .filter(|sink| {
                    matches!(
                        *sink,
                        "BottomPercolation" | "TileDrain" | "Lateral" | "TopSaturation" | "Plant"
                    )
                })
                .ok_or_else(bad)?;
            if edge
                .get("donor_lineage")
                .and_then(serde_json::Value::as_str)
                != Some(&format!("soil-layer:{donor}"))
                || edge
                    .get("receiver_lineage")
                    .and_then(serde_json::Value::as_str)
                    != Some(&format!("native-hydraulic-{sink}"))
            {
                return Err(bad());
            }
        }
        "internal" => {
            let donor = edge
                .get("donor_layer")
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(bad)?;
            let receiver = edge
                .get("receiver_layer")
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(bad)?;
            let source = edge
                .get("source")
                .and_then(serde_json::Value::as_str)
                .filter(|s| matches!(*s, "Percolation" | "NativePoreCap"))
                .ok_or_else(bad)?;
            if donor == receiver
                || edge
                    .get("donor_lineage")
                    .and_then(serde_json::Value::as_str)
                    != Some(&format!("native-hydraulic-{source}-donor:{donor}"))
                || edge
                    .get("receiver_lineage")
                    .and_then(serde_json::Value::as_str)
                    != Some(&format!("native-hydraulic-{source}-receiver:{receiver}"))
            {
                return Err(bad());
            }
        }
        _ => return Err(bad()),
    }
    Ok(())
}

fn fold_v3_raw_ground_edge_sides(
    edge: &serde_json::Map<String, serde_json::Value>,
    kind: &str,
    bridge: &mut [[f64; 4]; 10],
    hourly_ingress: &mut [f64; 2],
    accum: &mut V3RawGroundTotals<'_>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let number = v3_raw_ground_number;
    let sides: &[(&str, &str, f64, &str)] = match kind {
        "external_ingress" => &[("receiver_credit", "external_ingress", 1., "receiver_layer")],
        "external_egress" => &[("donor_debit", "external_egress", -1., "donor_layer")],
        "internal" => &[
            ("donor_debit", "internal_debit", -1., "donor_layer"),
            ("receiver_credit", "internal_credit", 1., "receiver_layer"),
        ],
        _ => return Err(bad()),
    };
    for (side, aggregate, sign, layer) in sides {
        let layer = usize::try_from(
            edge.get(*layer)
                .and_then(serde_json::Value::as_u64)
                .filter(|x| *x < 10)
                .ok_or_else(bad)?,
        )
        .map_err(|_| bad())?;
        for (field, authority, axis) in [("mass", "mass", 0usize), ("enthalpy", "energy", 3usize)] {
            let unit = if axis == 0 { "kg_m2" } else { "j_m2" };
            let gross = number(edge, &format!("{field}_{unit}"))?;
            if !same_f64(gross, number(edge, &format!("{side}_{field}_{unit}"))?) {
                return Err(bad());
            }
            let authority_key = format!("{aggregate}_{authority}_{unit}");
            *accum
                .totals
                .get_mut(authority_key.as_str())
                .ok_or_else(bad)? += gross;
            bridge[layer][axis] += sign * gross;
            if axis == 0 {
                bridge[layer][1] += sign * gross;
            }
            if kind == "external_ingress" {
                hourly_ingress[axis / 3] += gross;
            }
        }
    }
    Ok(())
}

fn fold_v3_raw_ground_edge(
    edge: &serde_json::Value,
    bridge: &mut [[f64; 4]; 10],
    hourly_ingress: &mut [f64; 2],
    accum: &mut V3RawGroundTotals<'_>,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let number = v3_raw_ground_number;
    let edge = v3_raw_object(edge)?;
    let kind = edge
        .get("kind")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(bad)?;
    validate_v3_tagged_edge(edge)?;
    validate_v3_raw_ground_edge_lineage(edge, kind)?;
    let edge_mass = number(edge, "mass_kg_m2")?;
    let edge_energy = number(edge, "enthalpy_j_m2")?;
    if edge_mass < 0. {
        return Err(bad());
    }
    if kind == "external_egress"
        && edge.get("sink").and_then(serde_json::Value::as_str) == Some("Plant")
    {
        *accum
            .totals
            .get_mut("plant_export_mass_debit_kg_m2")
            .ok_or_else(bad)? += edge_mass;
        *accum
            .totals
            .get_mut("plant_export_energy_debit_j_m2")
            .ok_or_else(bad)? += edge_energy;
    }
    match kind {
        "external_ingress" | "external_egress" => {
            accum.renderer_scale[0] += edge_mass.abs();
            accum.renderer_scale[1] += edge_mass.abs();
            accum.renderer_scale[3] += edge_energy.abs();
        }
        "internal" => {
            accum.renderer_scale[0] += edge_mass.abs() + edge_mass.abs();
            accum.renderer_scale[1] += edge_mass.abs() + edge_mass.abs();
            accum.renderer_scale[3] += edge_energy.abs() + edge_energy.abs();
        }
        _ => return Err(bad()),
    }
    fold_v3_raw_ground_edge_sides(edge, kind, bridge, hourly_ingress, accum)?;
    Ok(())
}

fn validate_v3_raw_ground_transport_soil(
    hour: &serde_json::Map<String, serde_json::Value>,
    second_ground: &serde_json::Map<String, serde_json::Value>,
    bridge: &[[f64; 4]; 10],
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let number = v3_raw_ground_number;
    let thermal_soil = second_ground
        .get("post_state")
        .and_then(|state| state.get("soil"))
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let hourly_soil = hour
        .get("post_state")
        .and_then(|state| state.get("soil"))
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let transport_melt = hour
        .get("transport_soil_melt_kg_m2")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let transport_freeze = hour
        .get("transport_soil_freeze_kg_m2")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if thermal_soil.len() != 10
        || hourly_soil.len() != 10
        || transport_melt.len() != 10
        || transport_freeze.len() != 10
    {
        return Err(bad());
    }
    for layer in 0..10 {
        let pre = v3_raw_object(&thermal_soil[layer])?;
        let post = v3_raw_object(&hourly_soil[layer])?;
        let melt = transport_melt[layer]
            .as_f64()
            .filter(|x| x.is_finite() && *x >= 0.)
            .ok_or_else(bad)?;
        let freeze = transport_freeze[layer]
            .as_f64()
            .filter(|x| x.is_finite() && *x >= 0.)
            .ok_or_else(bad)?;
        for (field, expected, limit) in [
            (
                "total_water_kg_m2",
                number(pre, "total_water_kg_m2")? + bridge[layer][0],
                1e-9,
            ),
            (
                "liquid_kg_m2",
                number(pre, "liquid_kg_m2")? + bridge[layer][1] + melt - freeze,
                1e-9,
            ),
            (
                "ice_kg_m2",
                number(pre, "ice_kg_m2")? + bridge[layer][2] - melt + freeze,
                1e-9,
            ),
            (
                "enthalpy_j_m2",
                number(pre, "enthalpy_j_m2")? + bridge[layer][3],
                1e-6,
            ),
        ] {
            if (number(post, field)? - expected).abs() > limit {
                return Err(bad());
            }
        }
    }
    Ok(())
}

fn v3_raw_ground_state_total(
    state: &serde_json::Value,
    field: &str,
) -> Result<f64, NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let number = v3_raw_ground_number;
    let s = v3_raw_object(state)?;
    let soil = s
        .get("soil")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?
        .iter()
        .map(|layer| number(v3_raw_object(layer)?, field))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .sum::<f64>();
    Ok(number(v3_raw_object(s.get("litter").ok_or_else(bad)?)?, field)? + soil)
}

fn v3_raw_ground_axis(
    value: &serde_json::Value,
    accum: &V3RawGroundTotals<'_>,
    inward: (f64, f64),
    start: f64,
    end: f64,
    i: usize,
) -> Result<(f64, f64), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let totals = &accum.totals;
    let renderer_scale = accum.renderer_scale;
    let melt = accum.melt;
    let freeze = accum.freeze;
    let top_conductive = accum.top_conductive;
    let internal_conductive = accum.internal_conductive;
    let snow_contact = accum.snow_contact;
    let t = |key| totals.get(key).copied().ok_or_else(bad);
    let (r, scale) = match i {
        0 => (
            end - start
                - t("vapor_liquid_mass_in_kg_m2")?
                - t("rain_mass_in_kg_m2")?
                - t("vapor_ice_mass_in_kg_m2")?
                + t("vapor_liquid_mass_out_kg_m2")?
                + t("vapor_ice_mass_out_kg_m2")?
                + t("floor_drain_mass_out_kg_m2")?
                - t("external_ingress_mass_kg_m2")?
                + t("external_egress_mass_kg_m2")?
                + t("internal_debit_mass_kg_m2")?
                - t("internal_credit_mass_kg_m2")?
                - inward.0,
            renderer_scale[0] + (start.abs() + end.abs() + inward.0.abs()),
        ),
        1 => (
            end - start - t("vapor_liquid_mass_in_kg_m2")? - t("rain_mass_in_kg_m2")? - inward.0
                + t("vapor_liquid_mass_out_kg_m2")?
                + t("floor_drain_mass_out_kg_m2")?
                - t("external_ingress_mass_kg_m2")?
                + t("external_egress_mass_kg_m2")?
                + t("internal_debit_mass_kg_m2")?
                - t("internal_credit_mass_kg_m2")?
                - melt
                + freeze,
            renderer_scale[1]
                + (start.abs() + end.abs() + melt.abs() + freeze.abs() + inward.0.abs()),
        ),
        2 => (
            end - start - t("vapor_ice_mass_in_kg_m2")? + t("vapor_ice_mass_out_kg_m2")? + melt
                - freeze,
            renderer_scale[2] + (start.abs() + end.abs() + melt.abs() + freeze.abs()),
        ),
        3 => {
            let (initial_litter, initial_soil) =
                v3_energy_owner_scale(value.get("initial_state").ok_or_else(bad)?)?;
            let (final_litter, final_soil) =
                v3_energy_owner_scale(value.get("final_state").ok_or_else(bad)?)?;
            (
                end - start - t("q_sw_j_m2")? - t("q_lw_j_m2")? + t("sensible_j_m2")?
                    - inward.1
                    - t("liquid_energy_in_j_m2")?
                    - t("rain_energy_in_j_m2")?
                    + t("liquid_energy_out_j_m2")?
                    - t("ice_energy_in_j_m2")?
                    + t("ice_energy_out_j_m2")?
                    + t("floor_drain_energy_out_j_m2")?
                    + top_conductive
                    + internal_conductive
                    + snow_contact
                    - t("external_ingress_energy_j_m2")?
                    + t("external_egress_energy_j_m2")?
                    + t("internal_debit_energy_j_m2")?
                    - t("internal_credit_energy_j_m2")?,
                renderer_scale[3]
                    + v3_endpoint_energy_scale(
                        0.,
                        (initial_litter, initial_soil),
                        (final_litter, final_soil),
                        inward.1,
                    ),
            )
        }
        _ => return Err(bad()),
    };
    Ok((r, scale))
}

/// Rebuild the V3 all-clock snow and combined records.  `PhaseDailyV3` below
/// deliberately has a phase-subset basis; this check is the separate NG40
/// all-48-clock fold, including cold members and every prefix.
fn v3_all_clock_number(
    object: &serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Result<f64, NativeDayPublicationError> {
    object
        .get(key)
        .and_then(serde_json::Value::as_f64)
        .filter(|number| number.is_finite())
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V3 all-clock closure",
        ))
}

fn v3_all_clock_snow(
    body: &serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Result<(f64, f64), NativeDayPublicationError> {
    match body.get(key) {
        Some(serde_json::Value::Null) => Ok((0., 0.)),
        Some(value) => {
            let value = value
                .as_object()
                .ok_or(NativeDayPublicationError::InvalidRequest(
                    "sink V3 all-clock closure",
                ))?;
            Ok((
                v3_all_clock_number(value, "mass_kg_m2")?,
                v3_all_clock_number(value, "enthalpy_j_m2")?,
            ))
        }
        None => Err(NativeDayPublicationError::InvalidRequest(
            "sink V3 all-clock closure",
        )),
    }
}

fn validate_v3_all_clock_snow_closure(
    value: &serde_json::Value,
    clocks: &[serde_json::Value],
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 all-clock closure");
    let number = v3_all_clock_number;
    let snow = v3_all_clock_snow;
    let first = v3_clock_body(clocks.first().ok_or_else(bad)?)?;
    let last = v3_clock_body(clocks.last().ok_or_else(bad)?)?;
    let (initial_mass, initial_energy) = snow(first, "pre_snow")?;
    let (final_mass, final_energy) = snow(last, "post_snow")?;
    let (mut mass_terms, mut energy_terms) = (Vec::new(), Vec::new());
    let (mut prefix_mass, mut prefix_energy) = (Vec::new(), Vec::new());
    for clock in clocks {
        let body = v3_clock_body(clock)?;
        let (pre_mass, pre_energy) = snow(body, "pre_snow")?;
        let (post_mass, post_energy) = snow(body, "post_snow")?;
        let endpoint = match body.get("endpoint_receipt") {
            Some(serde_json::Value::Null) => (0., 0.),
            Some(value) => {
                let value = value.as_object().ok_or_else(bad)?;
                (
                    number(value, "mass_kg_m2")?,
                    number(value, "enthalpy_j_m2")?,
                )
            }
            None => return Err(bad()),
        };
        let (mut mass, mut energy) = (vec![-endpoint.0], vec![-endpoint.1]);
        if let Some(phase) = clock.get("phase").and_then(serde_json::Value::as_object) {
            let flux = phase
                .get("integrals")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            mass.extend([
                -number(flux, "frost_kg_m2")?,
                number(flux, "sublimation_kg_m2")?,
                number(flux, "melt_kg_m2")?,
            ]);
            energy.extend([
                -number(flux, "frost_vapor_in_j_m2")? - number(flux, "condensation_vapor_in_j_m2")?,
                number(flux, "sublimation_vapor_out_j_m2")?
                    + number(flux, "evaporation_vapor_out_j_m2")?,
                -number(flux, "snow_sw_j_m2")?,
                -number(flux, "snow_lw_j_m2")?,
                -number(flux, "snow_sensible_j_m2")?,
                -number(flux, "litter_to_snow_j_m2")?,
                number(flux, "drainage_enthalpy_j_m2")?,
            ]);
        } else {
            let flux = body
                .get("snow")
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            mass.extend([
                -number(flux, "frost_kg_m2")?,
                number(flux, "sublimation_kg_m2")?,
            ]);
            energy.extend([
                -number(flux, "vapor_in_j_m2")?,
                number(flux, "vapor_out_j_m2")?,
                -number(flux, "sw_j_m2")?,
                -number(flux, "lw_j_m2")?,
                -number(flux, "sensible_in_j_m2")?,
                -number(flux, "contact_in_j_m2")?,
            ]);
        }
        let clock_mass = post_mass - pre_mass + mass.iter().sum::<f64>();
        let clock_energy = post_energy - pre_energy + energy.iter().sum::<f64>();
        if clock_mass.abs() > 1e-9 || clock_energy.abs() > 1e-6 {
            return Err(bad());
        }
        mass_terms.extend(&mass);
        energy_terms.extend(&energy);
        prefix_mass.extend(&mass);
        prefix_energy.extend(&energy);
        if (post_mass - initial_mass + prefix_mass.iter().sum::<f64>()).abs() > 1e-9
            || (post_energy - initial_energy + prefix_energy.iter().sum::<f64>()).abs() > 1e-6
        {
            return Err(bad());
        }
    }
    let mass = final_mass - initial_mass + mass_terms.iter().sum::<f64>();
    let energy = final_energy - initial_energy + energy_terms.iter().sum::<f64>();
    let mass_scale = initial_mass.abs()
        + final_mass.abs()
        + mass_terms.iter().map(|term| term.abs()).sum::<f64>();
    let energy_scale = initial_energy.abs()
        + final_energy.abs()
        + energy_terms.iter().map(|term| term.abs()).sum::<f64>();
    if mass.abs() > 1e-9 + 1e-8 * mass_scale || energy.abs() > 1e-6 + 1e-8 * energy_scale {
        return Err(bad());
    }
    validate_v3_all_clock_publication(value, mass, energy, mass_scale, energy_scale)
}

fn validate_v3_all_clock_publication(
    value: &serde_json::Value,
    mass: f64,
    energy: f64,
    mass_scale: f64,
    energy_scale: f64,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 all-clock closure");
    let cold = value
        .get("cold_snow")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let snow_residuals = cold
        .get("snow_residuals")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let expected_snow = [
        ("mass_kg_m2", mass),
        ("liquid_kg_m2", 0.),
        ("ice_kg_m2", mass),
        ("energy_j_m2", energy),
        ("mass_scale_kg_m2", mass_scale),
        ("liquid_scale_kg_m2", 0.),
        ("ice_scale_kg_m2", mass_scale),
        ("energy_scale_j_m2", energy_scale),
    ];
    if snow_residuals.len() != expected_snow.len()
        || expected_snow.iter().any(|(key, expected)| {
            !v5_json_bits_eq(snow_residuals.get(*key), Some(&serde_json::json!(expected)))
        })
    {
        return Err(bad());
    }
    let ground = value
        .get("residuals")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    let combined = cold
        .get("combined_residuals")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    for (residual, scale) in [
        ("mass_kg_m2", "mass_scale_kg_m2"),
        ("liquid_kg_m2", "liquid_scale_kg_m2"),
        ("ice_kg_m2", "ice_scale_kg_m2"),
        ("energy_j_m2", "energy_scale_j_m2"),
    ] {
        let expected_residual =
            v3_all_clock_number(ground, residual)? + v3_all_clock_number(snow_residuals, residual)?;
        let expected_scale =
            v3_all_clock_number(ground, scale)? + v3_all_clock_number(snow_residuals, scale)?;
        if !v5_json_bits_eq(
            combined.get(residual),
            Some(&serde_json::json!(expected_residual)),
        ) || !v5_json_bits_eq(
            combined.get(scale),
            Some(&serde_json::json!(expected_scale)),
        ) {
            return Err(bad());
        }
    }
    Ok(())
}

fn v3_clock_body(
    clock: &serde_json::Value,
) -> Result<&serde_json::Map<String, serde_json::Value>, NativeDayPublicationError> {
    clock
        .get("cold")
        .or_else(|| clock.get("phase"))
        .or_else(|| clock.get("common_node"))
        .or_else(|| clock.get("litter_phase"))
        .or(Some(clock))
        .and_then(serde_json::Value::as_object)
        .ok_or(NativeDayPublicationError::InvalidRequest(
            "sink V3 all-clock closure",
        ))
}
fn valid_date(s: &str) -> bool {
    let bytes = s.as_bytes();
    if s.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(i, c)| matches!(i, 4 | 7) || c.is_ascii_digit())
    {
        return false;
    }
    let number = |start: usize, end: usize| -> u32 {
        bytes[start..end]
            .iter()
            .fold(0, |value, digit| value * 10 + u32::from(*digit - b'0'))
    };
    let year = number(0, 4);
    let month = number(5, 7);
    let day = number(8, 10);
    let month_days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 400 == 0 || (year % 4 == 0 && year % 100 != 0) => 29,
        2 => 28,
        _ => return false,
    };
    day > 0 && day <= month_days
}
fn is_digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

enum PathState {
    Missing,
    Regular,
    Other,
}

/// Result of an identity-safe, create-only publication attempt.
///
/// The caller must validate an existing target itself: this primitive never
/// follows or replaces it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AtomicCreateOnly {
    Created,
    AlreadyExists,
}

/// Stages bytes beside `final_path`, syncs them, then installs the final name
/// with a create-only hard link.  The open staging file remains owned through
/// cleanup so a raced replacement cannot be removed accidentally.
#[cfg(unix)]
pub(crate) fn atomic_create_only(
    final_path: &Path,
    bytes: &[u8],
) -> Result<AtomicCreateOnly, NativeDayPublicationError> {
    #[cfg(test)]
    if test_final_manifest_stage_failure(final_path) {
        return Err(NativeDayPublicationError::Conflict(
            "injected final-manifest staging failure",
        ));
    }
    let staged = stage_bytes_with_prefix(final_path, bytes, ".native-final", None)?;
    #[cfg(test)]
    if test_final_manifest_install_failure(final_path) {
        return combine_cleanup(
            NativeDayPublicationError::Conflict("injected final-manifest install failure"),
            remove_owned_file(&staged),
        )
        .map(|()| AtomicCreateOnly::Created);
    }
    match fs::hard_link(&staged.path, final_path) {
        Ok(()) => match remove_owned_file(&staged) {
            Ok(()) => Ok(AtomicCreateOnly::Created),
            Err(cleanup) => Err(cleanup),
        },
        Err(source) if source.kind() == std::io::ErrorKind::AlreadyExists => {
            match remove_owned_file(&staged) {
                Ok(()) => Ok(AtomicCreateOnly::AlreadyExists),
                Err(cleanup) => Err(cleanup),
            }
        }
        Err(source) => combine_cleanup(
            io("create final link", final_path, source),
            remove_owned_file(&staged),
        )
        .map(|()| AtomicCreateOnly::Created),
    }
}

#[cfg(not(unix))]
pub(crate) fn atomic_create_only(
    _final_path: &Path,
    _bytes: &[u8],
) -> Result<AtomicCreateOnly, NativeDayPublicationError> {
    Err(NativeDayPublicationError::UnsupportedPlatform)
}
fn path_state(path: &Path) -> Result<PathState, NativeDayPublicationError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_file() => Ok(PathState::Regular),
        Ok(_) => Ok(PathState::Other),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(PathState::Missing),
        Err(source) => Err(io("inspect target", path, source)),
    }
}
pub(crate) fn read_regular(path: &Path) -> Result<Vec<u8>, NativeDayPublicationError> {
    if !matches!(path_state(path)?, PathState::Regular) {
        return Err(NativeDayPublicationError::Existing("nonregular target"));
    }
    fs::read(path).map_err(|source| io("read target", path, source))
}
#[cfg(unix)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct FileIdentity {
    dev: u64,
    ino: u64,
}
#[cfg(unix)]
struct StagedFile {
    path: PathBuf,
    identity: FileIdentity,
    _file: std::fs::File,
}
#[cfg(unix)]
fn stage_bytes(
    final_path: &Path,
    bytes: &[u8],
    day_ordinal: u64,
) -> Result<StagedFile, NativeDayPublicationError> {
    stage_bytes_with_prefix(final_path, bytes, ".native-day", Some(day_ordinal))
}
#[cfg(unix)]
fn stage_bytes_with_prefix(
    final_path: &Path,
    bytes: &[u8],
    prefix: &str,
    day_ordinal: Option<u64>,
) -> Result<StagedFile, NativeDayPublicationError> {
    #[cfg(not(test))]
    let _ = day_ordinal;
    let parent = final_path
        .parent()
        .ok_or(NativeDayPublicationError::InvalidRequest("output parent"))?;
    for attempt in 0..32_u32 {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| NativeDayPublicationError::InvalidRequest("clock"))?
            .as_nanos();
        let path = parent.join(format!(
            "{prefix}-{}-{}-{attempt}.stage",
            std::process::id(),
            stamp
        ));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                #[cfg(test)]
                let write_result = if test_stage_write_failure(day_ordinal, final_path, prefix) {
                    file.write_all(b"partial-stage")
                        .and(Err(std::io::Error::other("injected staging write failure")))
                } else {
                    file.write_all(bytes).and_then(|()| file.sync_all())
                };
                #[cfg(not(test))]
                let write_result = file.write_all(bytes).and_then(|()| file.sync_all());
                if let Err(source) = write_result {
                    let primary = io("write stage", &path, source);
                    return Err(match fs::remove_file(&path) {
                        Ok(()) => primary,
                        Err(cleanup) => NativeDayPublicationError::Cleanup {
                            primary: Box::new(primary),
                            cleanup: Box::new(io("remove incomplete stage", &path, cleanup)),
                        },
                    });
                }
                return Ok(StagedFile {
                    identity: file_identity_from_metadata(
                        &file
                            .metadata()
                            .map_err(|source| io("inspect stage", &path, source))?,
                    )?,
                    path,
                    _file: file,
                });
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(source) => return Err(io("create stage", &path, source)),
        }
    }
    Err(NativeDayPublicationError::Conflict(
        "staging name exhaustion",
    ))
}
#[cfg(unix)]
fn create_link(stage: &Path, final_path: &Path) -> Result<(), NativeDayPublicationError> {
    fs::hard_link(stage, final_path).map_err(|source| io("create final link", final_path, source))
}
#[cfg(unix)]
fn remove_link_if_same_file(
    path: &Path,
    stage: &StagedFile,
) -> Result<(), NativeDayPublicationError> {
    let same = match fs::symlink_metadata(path) {
        Ok(target) => file_identity_from_metadata(&target)? == stage.identity,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(source) => return Err(io("inspect rollback target", path, source)),
    };
    if same {
        remove_owned_path(path, stage.identity)?;
    }
    Ok(())
}
#[cfg(unix)]
fn file_identity_from_metadata(
    metadata: &fs::Metadata,
) -> Result<FileIdentity, NativeDayPublicationError> {
    use std::os::unix::fs::MetadataExt;
    if !metadata.file_type().is_file() {
        return Err(NativeDayPublicationError::Existing(
            "nonregular cleanup target",
        ));
    }
    Ok(FileIdentity {
        dev: metadata.dev(),
        ino: metadata.ino(),
    })
}
#[cfg(unix)]
fn remove_owned_file(stage: &StagedFile) -> Result<(), NativeDayPublicationError> {
    #[cfg(test)]
    test_replace_stage_before_cleanup(stage);
    remove_owned_path(&stage.path, stage.identity)
}
#[cfg(unix)]
fn remove_owned_path(path: &Path, expected: FileIdentity) -> Result<(), NativeDayPublicationError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if file_identity_from_metadata(&meta)? == expected => {
            #[cfg(test)]
            if test_cleanup_failure() {
                return Err(NativeDayPublicationError::Io {
                    operation: "remove owned file",
                    path: path.to_path_buf(),
                    source: std::io::Error::other("injected cleanup failure"),
                });
            }
            fs::remove_file(path).map_err(|source| io("remove owned file", path, source))
        }
        Ok(_) => Err(NativeDayPublicationError::Existing(
            "cleanup target replaced",
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(io("inspect cleanup target", path, source)),
    }
}
#[cfg(unix)]
fn combine_cleanup(
    primary: NativeDayPublicationError,
    cleanup: Result<(), NativeDayPublicationError>,
) -> Result<(), NativeDayPublicationError> {
    match cleanup {
        Ok(()) => Err(primary),
        Err(cleanup) => Err(NativeDayPublicationError::Cleanup {
            primary: Box::new(primary),
            cleanup: Box::new(cleanup),
        }),
    }
}
#[cfg(unix)]
fn record_cleanup_error(
    slot: &mut Option<NativeDayPublicationError>,
    result: Result<(), NativeDayPublicationError>,
) {
    if let Err(error) = result {
        *slot = Some(match slot.take() {
            None => error,
            Some(prior) => NativeDayPublicationError::Cleanup {
                primary: Box::new(prior),
                cleanup: Box::new(error),
            },
        });
    }
}
fn io(operation: &'static str, path: &Path, source: std::io::Error) -> NativeDayPublicationError {
    NativeDayPublicationError::Io {
        operation,
        path: path.to_path_buf(),
        source,
    }
}

#[cfg(test)]
thread_local! {
    static FAIL_MANIFEST_PUBLICATION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FAIL_CLEANUP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static REPLACE_RESULT_BEFORE_CLEANUP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static REPLACE_STAGE_BEFORE_CLEANUP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FAIL_FINAL_MANIFEST_STAGE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FAIL_FINAL_MANIFEST_INSTALL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FINAL_MANIFEST_FAILURE_TARGET: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    static DAY_PUBLICATION_FAILURE: std::cell::Cell<Option<DayPublicationFault>> = const { std::cell::Cell::new(None) };
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DayPublicationFault {
    ResultStageWrite,
    ResultLink,
    ManifestStageWrite,
    ManifestLink,
}
#[cfg(test)]
pub(crate) fn set_test_day_publication_failure(fault: Option<DayPublicationFault>) {
    DAY_PUBLICATION_FAILURE.with(|value| value.set(fault));
}
#[cfg(test)]
pub(crate) fn set_test_final_manifest_failure(stage: bool, install: bool) {
    FAIL_FINAL_MANIFEST_STAGE.with(|value| value.set(stage));
    FAIL_FINAL_MANIFEST_INSTALL.with(|value| value.set(install));
    FINAL_MANIFEST_FAILURE_TARGET.with(|value| *value.borrow_mut() = None);
}
#[cfg(test)]
pub(crate) fn set_test_final_manifest_failure_for_path(
    path: Option<PathBuf>,
    stage: bool,
    install: bool,
) {
    FAIL_FINAL_MANIFEST_STAGE.with(|value| value.set(stage));
    FAIL_FINAL_MANIFEST_INSTALL.with(|value| value.set(install));
    FINAL_MANIFEST_FAILURE_TARGET.with(|value| *value.borrow_mut() = path);
}
#[cfg(test)]
pub(crate) fn set_test_day_manifest_publication_failure(enabled: bool) {
    set_test_day_publication_failure(enabled.then_some(DayPublicationFault::ManifestLink));
}
#[cfg(test)]
fn test_final_manifest_stage_failure(path: &Path) -> bool {
    FAIL_FINAL_MANIFEST_STAGE.with(std::cell::Cell::get)
        && FINAL_MANIFEST_FAILURE_TARGET
            .with(|target| target.borrow().as_ref().is_none_or(|value| value == path))
}
#[cfg(test)]
fn test_final_manifest_install_failure(path: &Path) -> bool {
    FAIL_FINAL_MANIFEST_INSTALL.with(std::cell::Cell::get)
        && FINAL_MANIFEST_FAILURE_TARGET
            .with(|target| target.borrow().as_ref().is_none_or(|value| value == path))
}
#[cfg(test)]
fn test_manifest_publication_failure() -> bool {
    FAIL_MANIFEST_PUBLICATION.with(std::cell::Cell::get)
}
#[cfg(test)]
fn test_day_publication_failure(day_ordinal: u64, fault: DayPublicationFault) -> bool {
    day_ordinal == 1 && DAY_PUBLICATION_FAILURE.with(std::cell::Cell::get) == Some(fault)
}
#[cfg(test)]
fn test_stage_write_failure(day_ordinal: Option<u64>, final_path: &Path, prefix: &str) -> bool {
    let Some(name) = final_path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let Some(fault) = DAY_PUBLICATION_FAILURE.with(std::cell::Cell::get) else {
        return false;
    };
    day_ordinal == Some(1)
        && name.starts_with("day-2")
        && matches!(
            (fault, name.ends_with(".manifest.json"), prefix),
            (DayPublicationFault::ResultStageWrite, false, ".native-day")
                | (DayPublicationFault::ManifestStageWrite, true, ".native-day")
        )
}
#[cfg(test)]
fn test_cleanup_failure() -> bool {
    FAIL_CLEANUP.with(std::cell::Cell::get)
}
#[cfg(test)]
fn test_replace_result_before_cleanup(path: &Path) {
    REPLACE_RESULT_BEFORE_CLEANUP.with(|flag| {
        if flag.get() {
            fs::remove_file(path).expect("remove linked result for race test");
            fs::write(path, b"raced replacement").expect("replace result for race test");
        }
    });
}
#[cfg(test)]
fn test_replace_stage_before_cleanup(stage: &StagedFile) {
    REPLACE_STAGE_BEFORE_CLEANUP.with(|flag| {
        if flag.replace(false) {
            fs::remove_file(&stage.path).expect("remove stage for race test");
            fs::write(&stage.path, b"raced stage replacement")
                .expect("replace stage for race test");
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn v5_json_bits_eq_distinguishes_positive_and_negative_zero() {
        let positive = serde_json::json!(0.0_f64);
        let negative = serde_json::json!(-0.0_f64);
        assert!(v5_json_bits_eq(Some(&positive), Some(&positive)));
        assert!(!v5_json_bits_eq(Some(&positive), Some(&negative)));
    }

    #[test]
    fn r49_projection_rejects_unretired_common_snow() {
        let value = serde_json::json!({
            "cold_snow":{"clocks":[{"common_node":{"post":{"snow_ice_kg_m2":0.001}}}]},
            "common_node_continuation":{"basis":{},"clock_ids":[]}
        });
        assert!(authenticated_r49_projection(&value).is_err());
    }

    #[test]
    fn r49_projection_preserves_retired_common_custody() {
        let value = serde_json::json!({
            "cold_snow":{"clocks":[{"common_node":{"post":{"snow_ice_kg_m2":0.0,"keep":"post"}}}]},
            "common_node_continuation":{"basis":{"keep":"basis"},"clock_ids":[{"ordinal":1}]}
        });
        let (basis, post, ids) = authenticated_r49_projection(&value)
            .expect("projection")
            .expect("common");
        assert_eq!(basis, serde_json::json!({"keep":"basis"}));
        assert_eq!(
            post,
            serde_json::json!({"snow_ice_kg_m2":0.0,"keep":"post"})
        );
        assert_eq!(ids, serde_json::json!([{"ordinal":1}]));
    }

    use super::*;
    use openwepp_hillslope_orchestrator::supplied_native_contract::{
        Binding, DirectGenericColdRunInput, SuppliedNativeDayEnvelope,
        SuppliedNativeEnvelopeDayIdentity, SuppliedNativeEnvelopeRainReceipt,
        SuppliedNativeEnvelopeRequest,
    };
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static ROOT_ID: AtomicUsize = AtomicUsize::new(0);

    const SINK_ONE: &[u8] = br#"{"schema":"openwepp.native-daily-sink","version":1,"sink_id":{"run_id":42,"lane_id":0,"day_ordinal":7,"day_interval_id":8},"identity":{"utc_date":"2026-12-16"},"binding":null}"#;
    const SINK_TWO: &[u8] = br#"{"schema":"openwepp.native-daily-sink","version":1,"sink_id":{"run_id":42,"lane_id":0,"day_ordinal":7,"day_interval_id":8},"identity":{"utc_date":"2026-12-16"},"binding":"different"}"#;
    const SINK_NEXT: &[u8] = br#"{"schema":"openwepp.native-daily-sink","version":1,"sink_id":{"run_id":42,"lane_id":0,"day_ordinal":8,"day_interval_id":9},"identity":{"utc_date":"2026-12-16"},"binding":null}"#;
    const ACTUAL_V3_DAY_TWO: &[u8] = include_bytes!(
        "../../../../docs/work-packages/20261217-native-phase-publication-001/artifacts/functional-r7/r3/native-days/2026121701/lane-000/day-2.json"
    );
    const ACTUAL_V4_R3_DAY_TWO: &[u8] = include_bytes!(
        "../../../../docs/work-packages/20261218-native-snow-bare-return-001/artifacts/v4-r3-day-2-golden.json"
    );
    const ACTUAL_V4_R6_DAY_TWO: &[u8] = include_bytes!(
        "../../../../docs/work-packages/20261218-native-snow-bare-return-001/artifacts/validation/v4-owner-accounting-candidate-r6/run/native-days/20240501/lane-000/day-2.json"
    );
    const ACTUAL_V4_R8_DAY_TWO: &[u8] = include_bytes!(
        "../../../../docs/work-packages/20261218-native-snow-bare-return-001/artifacts/continuation-2/v4-restart-fixture/r8-chain/checkpoint-A/native-days/20240501/lane-000/day-2.json"
    );
    const ACTUAL_V5_DAY_ONE: &[u8] = include_bytes!(
        "../../../../docs/work-packages/20261218-native-vegetated-hillslope-001/runs/native-full-v5-r1/limited/native-days/2026121801/lane-000/day-1.json"
    );
    const ACTUAL_V2_DAY_ONE: &[u8] = include_bytes!(
        "../../../../docs/work-packages/20261218-native-vegetated-hillslope-001/artifacts/validation/native-physical-controls-r1/dry-uninterrupted/native-days/2026121701/lane-000/day-1.json"
    );
    fn v2_sink() -> Vec<u8> {
        serde_json::json!({"schema":"openwepp.native-daily-sink","version":2,"sink_id":{"run_id":42,"lane_id":0,"day_ordinal":7,"day_interval_id":8},"identity":{"utc_date":"2026-12-16"},"binding":null,"requests":[],"rain_receipts":[],"initial_state":{},"final_state":{},"authoritative":{},"diagnostics":{},"residuals":{},"plant_free":{},"cold_snow":{"control":"ASSUMED_FOR_EXECUTION","raw_basis_sha256":"x","initial_snow":{},"final_snow":{},"initial_cover":{},"final_cover":{},"clocks":[],"snow_residuals":{},"combined_residuals":{}}}).to_string().into_bytes()
    }

    fn root() -> PathBuf {
        let id = ROOT_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "openwepp-native-day-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos(),
            id,
        ));
        fs::create_dir(&path).expect("temp root");
        path
    }
    fn request<'a>(root: &'a Path, bytes: &'a [u8]) -> NativeDayPublication<'a> {
        NativeDayPublication {
            native_daily: root,
            run_id: 42,
            day_ordinal: 7,
            day_interval_id: 8,
            utc_date: "2026-12-16",
            supplied_json_sha256: "a4b34c7d3f202d7b306ae1f29a08f218c9f4fdb53268a8be4eef7c37df123456",
            runfile_sha256: "b4b34c7d3f202d7b306ae1f29a08f218c9f4fdb53268a8be4eef7c37df123456",
            supplied_pointer: "supplied.json",
            sink_bytes: bytes,
            v5_source: None,
            v2_source: None,
            v4_parameters: None,
        }
    }
    fn actual_v3_request(bytes: &[u8]) -> NativeDayPublication<'_> {
        NativeDayPublication {
            native_daily: Path::new("unused"),
            run_id: 2_026_121_701,
            day_ordinal: 1,
            day_interval_id: 2,
            utc_date: "2026-01-02",
            supplied_json_sha256: "a4b34c7d3f202d7b306ae1f29a08f218c9f4fdb53268a8be4eef7c37df123456",
            runfile_sha256: "b4b34c7d3f202d7b306ae1f29a08f218c9f4fdb53268a8be4eef7c37df123456",
            supplied_pointer: "supplied.json",
            sink_bytes: bytes,
            v5_source: None,
            v2_source: None,
            v4_parameters: None,
        }
    }

    fn with_fresh_v2_source<T>(
        input_bytes: &[u8],
        day_index: usize,
        action: impl FnOnce(NativeDayV2Source<'_>) -> T,
    ) -> T {
        let input = super::super::supplied_native::decode_v2(input_bytes)
            .expect("actual qualified V2 source");
        let projection = input.into_v1_projection();
        let column = super::super::supplied_native::initial_column(&projection.common)
            .expect("actual qualified V2 parameters");
        let envelopes = projection
            .common
            .days
            .iter()
            .enumerate()
            .map(|(index, _)| {
                super::super::supplied_native::day_envelope(&projection.common, index)
                    .expect("actual qualified V2 envelope")
            })
            .collect::<Vec<_>>();
        let cold = DirectGenericColdRunInput::try_new(
            &projection.cold_support,
            &projection.cold_days,
            &envelopes,
        )
        .expect("actual qualified cold source");
        action(NativeDayV2Source {
            common: &projection.common,
            cold_source: projection
                .cold_days
                .get(day_index)
                .expect("cold source day"),
            cold_day: cold.days().get(day_index).expect("cold admitted day"),
            initial_state: &column.state,
            parameters: &column.parameters,
        })
    }
    fn actual_v5_request(bytes: &[u8]) -> NativeDayPublication<'_> {
        NativeDayPublication {
            native_daily: Path::new("unused"),
            run_id: 2_026_121_801,
            day_ordinal: 0,
            day_interval_id: 1,
            utc_date: "1990-05-05",
            supplied_json_sha256: "a4b34c7d3f202d7b306ae1f29a08f218c9f4fdb53268a8be4eef7c37df123456",
            runfile_sha256: "b4b34c7d3f202d7b306ae1f29a08f218c9f4fdb53268a8be4eef7c37df123456",
            supplied_pointer: "supplied.json",
            sink_bytes: bytes,
            v5_source: None,
            v2_source: None,
            v4_parameters: None,
        }
    }

    fn sc47_r5_candidate() -> serde_json::Value {
        let mut raw:serde_json::Value=serde_json::from_slice(include_bytes!("../../../../docs/work-packages/20261218-native-snow-bare-return-001/artifacts/validation/v4-cold-support-candidate-r5/run/native-days/20240501/lane-000/day-2.json")).unwrap();
        for k in 0..48 {
            if let Some(c) = raw["cold_snow"]["clocks"][k].get_mut("common_node") {
                // TEST FIXTURE ONLY: algebraic enrichment; R6 must publish original quadrature.
                let litter = -c["common_ground"]["ledger"]["sensible_j_m2"]
                    .as_f64()
                    .unwrap();
                let total = c["integrals"]["sensible_j_m2"].as_f64().unwrap();
                c["integrals"]["litter_sensible_j_m2"] = serde_json::json!(litter);
                c["integrals"]["snow_sensible_j_m2"] = serde_json::json!(total - litter);
                c["common_ground"]["snow_contact_out_j_m2"] = serde_json::json!(0.);
                c["common_ground"]["energy_owner"] = serde_json::json!("joint_surface");
                c["ground"]["energy_owner"] = serde_json::json!("composite_surface_epochs");
                c["ground"]["snow_contact_out_j_m2"] = serde_json::json!(
                    c["prefix_ground"]["snow_contact_out_j_m2"]
                        .as_f64()
                        .unwrap()
                        + c["contact_projection"]["litter_to_snow_heat_j_m2"]
                            .as_f64()
                            .unwrap()
                );
            }
        }
        for h in 0..24 {
            let pair = &raw["cold_snow"]["clocks"].as_array().unwrap()[h * 2..h * 2 + 2];
            let composite = pair.iter().any(|c| c.get("common_node").is_some());
            let contact = pair
                .iter()
                .map(|c| {
                    c.get("common_node")
                        .or_else(|| c.get("cold"))
                        .or_else(|| c.get("phase"))
                        .unwrap()["ground"]["snow_contact_out_j_m2"]
                        .as_f64()
                        .unwrap()
                })
                .sum::<f64>();
            raw["diagnostics"]["hourly"][h]["energy_scope"] = serde_json::json!(if composite {
                "composite_surface_epochs"
            } else {
                "separate_litter"
            });
            raw["diagnostics"]["hourly"][h]["snow_contact_out_j_m2"] = serde_json::json!(contact);
        }
        for path in [
            "/residuals",
            "/cold_snow/snow_residuals",
            "/cold_snow/combined_residuals",
        ] {
            let r = raw.pointer_mut(path).unwrap().as_object_mut().unwrap();
            r.remove("energy_j_m2");
            r.remove("energy_scale_j_m2");
        }
        raw["energy_accounting"] = serde_json::to_value(
            openwepp_hillslope_output::native_daily_sink::reduce_native_daily_energy_v4(&raw)
                .unwrap(),
        )
        .unwrap();
        raw
    }

    #[test]
    fn actual_r8_v4_sink_rejects_missing_fresh_parameters_before_publication() {
        let request = NativeDayPublication {
            native_daily: Path::new("unused"),
            run_id: 20_240_501,
            day_ordinal: 1,
            day_interval_id: 2,
            utc_date: "2024-05-02",
            supplied_json_sha256: "a4b34c7d3f202d7b306ae1f29a08f218c9f4fdb53268a8be4eef7c37df123456",
            runfile_sha256: "b4b34c7d3f202d7b306ae1f29a08f218c9f4fdb53268a8be4eef7c37df123456",
            supplied_pointer: "four-day-dry-restart-v2.json",
            sink_bytes: ACTUAL_V4_R8_DAY_TWO,
            v5_source: None,
            v2_source: None,
            v4_parameters: None,
        };
        assert!(matches!(
            preview_native_day_manifest(&request),
            Err(NativeDayPublicationError::InvalidRequest(
                "sink V4 admitted parameters"
            ))
        ));
    }

    #[test]
    fn actual_r8_v4_sink_rejects_absent_retirement_before_checkpoint_witness() {
        let input = super::super::supplied_native::decode_v2(include_bytes!(
            "../../../../docs/work-packages/20261218-native-snow-bare-return-001/artifacts/continuation-2/v4-restart-fixture/r8-chain/checkpoint-A/four-day-dry-restart-v2.json"
        ))
        .expect("R8 input");
        let projection = input.into_v1_projection();
        let column = super::super::supplied_native::initial_column(&projection.common)
            .expect("R8 parameters");
        let mut sink: serde_json::Value =
            serde_json::from_slice(ACTUAL_V4_R8_DAY_TWO).expect("R8 sink");
        let transfers = sink["energy_accounting"]["ownership_transfers"]
            .as_array_mut()
            .expect("ownership transfers");
        let retirement = transfers
            .iter()
            .position(|entry| entry["kind"] == "retire_joint")
            .expect("retirement entry");
        transfers.remove(retirement);
        let bytes = serde_json::to_vec(&sink).expect("poisoned sink");
        assert!(matches!(
            authenticated_v4_checkpoint_witness(
                &bytes,
                &sha256_hex(&bytes),
                &column.parameters,
                96,
            ),
            Err(NativeDayPublicationError::InvalidRequest(_))
        ));
    }

    #[test]
    fn actual_r6_v4_sink_yields_authenticated_checkpoint_witness() {
        let modeled = include_bytes!(
            "../../../../docs/work-packages/20261218-native-snow-bare-return-001/artifacts/validation/v4-owner-accounting-candidate-r6/run/two-day-modeled-v2.json"
        );
        let input = super::super::supplied_native::decode_v2(modeled).expect("R6 input");
        let projection = input.into_v1_projection();
        let column = super::super::supplied_native::initial_column(&projection.common)
            .expect("R6 parameters");
        let digest = sha256_hex(ACTUAL_V4_R6_DAY_TWO);
        let witness = authenticated_v4_checkpoint_witness(
            ACTUAL_V4_R6_DAY_TWO,
            &digest,
            &column.parameters,
            96,
        )
        .expect("actual R6 reader admission")
        .expect("V4 witness");
        assert_eq!(witness.sink_sha256, digest);
        assert_eq!(witness.clock_cursor, 96);
        assert!(!witness.event_clock_ids.as_array().expect("IDs").is_empty());
        assert_eq!(
            witness.terminal_ground,
            serde_json::from_slice::<serde_json::Value>(ACTUAL_V4_R6_DAY_TWO).expect("R6 JSON")["final_state"],
            "current ground custody is independent of the retired node"
        );
        assert!(witness.terminal_snow.is_null());
        assert!(witness.terminal_cover.is_object());
        assert_eq!(
            witness.common_node["snow_ice_kg_m2"].as_f64(),
            Some(0.0),
            "retired historical state, not midnight state"
        );
        let mut terminal_poison: serde_json::Value =
            serde_json::from_slice(ACTUAL_V4_R6_DAY_TWO).expect("R6 JSON");
        terminal_poison["final_state"]["litter"]["enthalpy_j_m2"] = serde_json::json!(1.0);
        let terminal_poison = serde_json::to_vec(&terminal_poison).expect("poison JSON");
        assert!(
            authenticated_v4_checkpoint_witness(
                &terminal_poison,
                &sha256_hex(&terminal_poison),
                &column.parameters,
                96,
            )
            .is_err()
        );
    }

    #[test]
    fn actual_r6_v4_reader_rejects_all_frozen_sc48_poison_recipes() {
        let modeled = include_bytes!(
            "../../../../docs/work-packages/20261218-native-snow-bare-return-001/artifacts/validation/v4-owner-accounting-candidate-r6/run/two-day-modeled-v2.json"
        );
        let input = super::super::supplied_native::decode_v2(modeled).expect("R6 input");
        let projection = input.into_v1_projection();
        let column = super::super::supplied_native::initial_column(&projection.common)
            .expect("R6 parameters");
        let recipes: Vec<serde_json::Value> = serde_json::from_slice(include_bytes!(
            "../../../../docs/work-packages/20261218-native-snow-bare-return-001/artifacts/continuation-2/production-comparison/r6-sc48-v1/poison-protocol.json"
        ))
        .expect("frozen poison protocol");
        assert_eq!(recipes.len(), 45, "actual R6 protocol identity");
        for recipe in recipes {
            let mut poisoned: serde_json::Value =
                serde_json::from_slice(ACTUAL_V4_R6_DAY_TWO).expect("R6 JSON");
            for change in recipe["changes"].as_array().expect("recipe changes") {
                apply_r6_poison(&mut poisoned, change);
            }
            let bytes = serde_json::to_vec(&poisoned).expect("poison bytes");
            assert!(
                authenticated_v4_checkpoint_witness(
                    &bytes,
                    &sha256_hex(&bytes),
                    &column.parameters,
                    96,
                )
                .is_err(),
                "{}",
                recipe["name"].as_str().unwrap_or("unnamed poison")
            );
        }
    }

    fn apply_r6_poison(root: &mut serde_json::Value, change: &serde_json::Value) {
        let path = change["path"].as_array().expect("path");
        assert_eq!(path.first().and_then(serde_json::Value::as_u64), Some(1));
        let leaf = path.last().expect("leaf");
        let mut parent = root;
        for step in &path[1..path.len() - 1] {
            parent = match step {
                serde_json::Value::String(key) => parent.get_mut(key).expect("object path"),
                serde_json::Value::Number(index) => parent
                    .as_array_mut()
                    .expect("array path")
                    .get_mut(usize::try_from(index.as_u64().expect("index")).expect("usize index"))
                    .expect("array element"),
                _ => panic!("invalid frozen recipe path"),
            };
        }
        let value = change["value"].clone();
        match change["operation"].as_str().expect("operation") {
            "add" => match leaf {
                serde_json::Value::String(key) => {
                    let prior = parent[key].as_f64().expect("numeric add target");
                    parent[key] = serde_json::json!(prior + value.as_f64().expect("add value"));
                }
                _ => panic!("add requires object key"),
            },
            "set" => match leaf {
                serde_json::Value::String(key) => parent[key] = value,
                serde_json::Value::Number(index) => {
                    parent.as_array_mut().expect("set array")
                        [usize::try_from(index.as_u64().expect("index")).expect("usize index")] =
                        value;
                }
                _ => panic!("invalid set leaf"),
            },
            "delete" => match leaf {
                serde_json::Value::String(key) => {
                    parent.as_object_mut().expect("delete object").remove(key);
                }
                serde_json::Value::Number(index) => {
                    parent.as_array_mut().expect("delete array").remove(
                        usize::try_from(index.as_u64().expect("index")).expect("usize index"),
                    );
                }
                _ => panic!("invalid delete leaf"),
            },
            "insert" => match leaf {
                serde_json::Value::Number(index) => {
                    parent.as_array_mut().expect("insert array").insert(
                        usize::try_from(index.as_u64().expect("index")).expect("usize index"),
                        value,
                    );
                }
                _ => panic!("insert requires array index"),
            },
            _ => panic!("unsupported frozen recipe operation"),
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)] // One admitted reader fixture anchors all coordinated mutation assertions.
    fn sc47_v4_reader_accepts_reconstructed_r5_and_rejects_poison() {
        let modeled = include_bytes!(
            "../../../../docs/work-packages/20261218-native-snow-bare-return-001/artifacts/validation/v4-cold-support-candidate-r5/run/two-day-modeled-v2.json"
        );
        super::super::supplied_native::validate_v2_required_nullable_presence(modeled)
            .expect("qualified V2 nullable grammar");
        let input =
            super::super::supplied_native::decode_v2(modeled).expect("qualified V2 modeled input");
        super::super::supplied_native::validate_v2_header(&input).expect("qualified V2 header");
        let projection = input.into_v1_projection();
        let column = super::super::supplied_native::initial_column(&projection.common)
            .expect("admitted V2 native parameters");
        let envelopes = projection
            .common
            .days
            .iter()
            .enumerate()
            .map(|(index, _)| {
                super::super::supplied_native::day_envelope(&projection.common, index)
                    .expect("R5 envelope")
            })
            .collect::<Vec<_>>();
        let cold = DirectGenericColdRunInput::try_new(
            &projection.cold_support,
            &projection.cold_days,
            &envelopes,
        )
        .expect("R5 cold source");
        let candidate = sc47_r5_candidate();
        let candidate_bytes = serde_json::to_vec(&candidate).unwrap();
        let request = NativeDayPublication {
            native_daily: Path::new("unused"),
            run_id: 20_240_501,
            day_ordinal: 1,
            day_interval_id: 2,
            utc_date: "2024-05-02",
            supplied_json_sha256: "a4b34c7d3f202d7b306ae1f29a08f218c9f4fdb53268a8be4eef7c37df123456",
            runfile_sha256: "b4b34c7d3f202d7b306ae1f29a08f218c9f4fdb53268a8be4eef7c37df123456",
            supplied_pointer: "supplied.json",
            sink_bytes: &candidate_bytes,
            v5_source: None,
            v2_source: Some(NativeDayV2Source {
                common: &projection.common,
                cold_source: &projection.cold_days[1],
                cold_day: &cold.days()[1],
                initial_state: &column.state,
                parameters: &column.parameters,
            }),
            v4_parameters: Some(&column.parameters),
        };
        let raw_clocks = candidate["cold_snow"]["clocks"].as_array().unwrap();
        v4_validate_non_common_clocks(&candidate, raw_clocks).expect("SC47 noncommon");
        for clock in raw_clocks {
            if let Some(node) = clock
                .get("common_node")
                .and_then(serde_json::Value::as_object)
            {
                v4_common_gross_closure(node).expect("SC47 gross");
                v4_segment_physical(node).expect("SC47 physical");
                v4_segment_joins(node).expect("SC47 joins");
            }
        }
        validate_native_raw_ground_daily(&candidate, raw_clocks, RawGroundEnergyScope::OwnerEpochs)
            .expect("SC47 material daily");
        validate_sink_header(&request).expect("SC47 corrected-receipt R5 candidate");
        assert!(
            validate_sink_header(&NativeDayPublication {
                sink_bytes: ACTUAL_V4_R3_DAY_TWO,
                ..request
            })
            .is_err(),
            "historical V4 without SC47 is rejected"
        );
        let duplicate = String::from_utf8(candidate_bytes.clone())
            .expect("fixture UTF-8")
            .replacen("\"melt_kg_m2\":", "\"melt_kg_m2\":0,\"melt_kg_m2\":", 1);
        let duplicate_request = NativeDayPublication {
            sink_bytes: duplicate.as_bytes(),
            ..request
        };
        assert!(validate_sink_header(&duplicate_request).is_err());
        let reject = |poisoned: serde_json::Value| {
            let bytes = serde_json::to_vec(&poisoned).expect("poison JSON");
            let poison_request = NativeDayPublication {
                sink_bytes: &bytes,
                ..request
            };
            assert!(validate_sink_header(&poison_request).is_err());
        };
        let reject_source_join = |poisoned: serde_json::Value| {
            assert!(
                validate_v4_source_clock_joins(&poisoned, request.v2_source.expect("R5 source"))
                    .is_err()
            );
        };
        // These are lineage-only poisons.  They keep the retained V4 physics
        // records intact and exercise the top/adjacent source joins directly.
        let mut initial_snow = candidate.clone();
        initial_snow["cold_snow"]["initial_snow"]["mass_kg_m2"] = 0.5.into();
        reject_source_join(initial_snow);
        let mut initial_cover = candidate.clone();
        initial_cover["cold_snow"]["initial_cover"]["fraction"] = 0.5.into();
        reject_source_join(initial_cover);
        let mut initial_cover_cursor = candidate.clone();
        initial_cover_cursor["cold_snow"]["initial_cover"]["next_clock"]["ordinal"] = 7.into();
        reject_source_join(initial_cover_cursor);
        let common_index = candidate["cold_snow"]["clocks"]
            .as_array()
            .expect("clocks")
            .iter()
            .position(|clock| clock["kind"] == "common_node_v4")
            .expect("common clock");
        let mut previous_to_common = candidate.clone();
        previous_to_common["cold_snow"]["clocks"][common_index - 1]["cold"]["post_snow"]["mass_kg_m2"] =
            0.5.into();
        reject_source_join(previous_to_common);
        let mut common_to_next = candidate.clone();
        common_to_next["cold_snow"]["clocks"][common_index]["common_node"]["post_cover"]["fraction"] =
            0.5.into();
        reject_source_join(common_to_next);
        let mut final_snow = candidate.clone();
        final_snow["cold_snow"]["final_snow"] = candidate["cold_snow"]["initial_snow"].clone();
        reject_source_join(final_snow);
        let mut final_cover_cursor = candidate.clone();
        final_cover_cursor["cold_snow"]["final_cover"]["next_clock"]["ordinal"] = 7.into();
        reject_source_join(final_cover_cursor);
        // Coordinated alias poison: all literal aggregate copies agree while
        // the primary joint integral is unchanged. The alias guard must reject.
        let mut alias = candidate.clone();
        let common_index = alias["cold_snow"]["clocks"]
            .as_array()
            .unwrap()
            .iter()
            .position(|c| c.get("common_node").is_some())
            .unwrap();
        let c = &mut alias["cold_snow"]["clocks"][common_index]["common_node"];
        let changed = c["common_ground"]["ledger"]["q_sw_j_m2"].as_f64().unwrap() + 100.;
        c["common_ground"]["ledger"]["q_sw_j_m2"] = serde_json::json!(changed);
        let bare = c["bare_remainder"]
            .get("ground")
            .map_or(0., |g| g["ledger"]["q_sw_j_m2"].as_f64().unwrap());
        c["ground"]["ledger"]["q_sw_j_m2"] = serde_json::json!(
            c["prefix_ground"]["ledger"]["q_sw_j_m2"].as_f64().unwrap() + changed + bare
        );
        let hour = common_index / 2;
        let total = alias["cold_snow"]["clocks"].as_array().unwrap()[hour * 2..hour * 2 + 2]
            .iter()
            .map(|c| {
                c.get("common_node")
                    .or_else(|| c.get("cold"))
                    .or_else(|| c.get("phase"))
                    .unwrap()["ground"]["ledger"]["q_sw_j_m2"]
                    .as_f64()
                    .unwrap()
            })
            .sum::<f64>();
        alias["diagnostics"]["hourly"][hour]["ledger"]["q_sw_j_m2"] = serde_json::json!(total);
        let total = alias["diagnostics"]["hourly"]
            .as_array()
            .unwrap()
            .iter()
            .fold(0., |sum, h| {
                sum + h["ledger"]["q_sw_j_m2"].as_f64().unwrap()
            });
        alias["authoritative"]["q_sw_j_m2"] = serde_json::json!(total);
        reject(alias);
        for mutation in 0..5 {
            let mut poison = candidate.clone();
            match mutation {
                0 => {
                    poison["energy_accounting"]["ownership_transfers"]
                        .as_array_mut()
                        .unwrap()
                        .reverse();
                }
                1 => {
                    poison["energy_accounting"]["ownership_transfers"]
                        .as_array_mut()
                        .unwrap()
                        .remove(0);
                }
                2 => {
                    poison["energy_accounting"]["ownership_transfers"][0]["elapsed_s"] =
                        serde_json::json!(-1.);
                }
                3 => {
                    poison["energy_accounting"]["clocks"][0]["balances"]["snow"] =
                        serde_json::Value::Null;
                }
                _ => {
                    poison["energy_accounting"]["daily"]["system"]["scale_j_m2"] =
                        serde_json::json!(0.);
                }
            }
            reject(poison);
        }
        let mut missing_integral: serde_json::Value =
            serde_json::from_slice(&candidate_bytes).expect("fixture JSON");
        missing_integral["cold_snow"]["clocks"]
            .as_array_mut()
            .expect("clocks")
            .iter_mut()
            .find(|clock| clock["kind"] == "common_node_v4")
            .expect("common clock")["common_node"]["integrals"]
            .as_object_mut()
            .expect("integrals")
            .remove("melt_kg_m2");
        reject(missing_integral);
        let mut bad_basis: serde_json::Value =
            serde_json::from_slice(&candidate_bytes).expect("fixture JSON");
        bad_basis["cold_snow"]["clocks"]
            .as_array_mut()
            .expect("clocks")
            .iter_mut()
            .find(|clock| clock["kind"] == "common_node_v4")
            .expect("common clock")["common_node"]["basis"]["sha256"] = "bad".into();
        reject(bad_basis);
        let mut gross_melt: serde_json::Value =
            serde_json::from_slice(&candidate_bytes).expect("fixture JSON");
        gross_melt["cold_snow"]["clocks"]
            .as_array_mut()
            .expect("clocks")
            .iter_mut()
            .find(|clock| clock["kind"] == "common_node_v4")
            .expect("common clock")["common_node"]["integrals"]["melt_kg_m2"] = 0.25.into();
        reject(gross_melt);
        let mut paired_drainage: serde_json::Value =
            serde_json::from_slice(&candidate_bytes).expect("fixture JSON");
        let paired_node = paired_drainage["cold_snow"]["clocks"]
            .as_array_mut()
            .expect("clocks")
            .iter_mut()
            .find(|clock| clock["kind"] == "common_node_v4")
            .expect("common clock");
        paired_node["common_node"]["integrals"]["drainage_kg_m2"] = 0.25.into();
        paired_node["common_node"]["litter_drainage"]["mass_kg_m2"] = 0.25.into();
        paired_node["common_node"]["integrals"]["drainage_enthalpy_j_m2"] = 83_400.0.into();
        paired_node["common_node"]["litter_drainage"]["enthalpy_j_m2"] = 83_400.0.into();
        reject(paired_drainage);
        let mut altered_prefix: serde_json::Value =
            serde_json::from_slice(&candidate_bytes).expect("fixture JSON");
        altered_prefix["cold_snow"]["clocks"]
            .as_array_mut()
            .expect("clocks")
            .iter_mut()
            .find(|clock| clock["kind"] == "common_node_v4")
            .expect("common clock")["common_node"]["prefix_ground"]["ledger"]["q_sw_j_m2"] =
            0.0.into();
        reject(altered_prefix);
        let mut altered_face: serde_json::Value =
            serde_json::from_slice(&candidate_bytes).expect("fixture JSON");
        let altered_node = altered_face["cold_snow"]["clocks"]
            .as_array_mut()
            .expect("clocks")
            .iter_mut()
            .find(|clock| clock["kind"] == "common_node_v4")
            .expect("common clock");
        altered_node["common_node"]["bare_remainder"]["ground"]["internal_owner_debits_j_m2"][0] =
            0.0.into();
        altered_node["common_node"]["bare_remainder"]["ground"]["internal_receiver_credits_j_m2"]
            [0] = 0.0.into();
        reject(altered_face);
        let mut altered_soil: serde_json::Value =
            serde_json::from_slice(&candidate_bytes).expect("fixture JSON");
        altered_soil["cold_snow"]["clocks"]
            .as_array_mut()
            .expect("clocks")
            .iter_mut()
            .find(|clock| clock["kind"] == "common_node_v4")
            .expect("common clock")["common_node"]["common_ground"]["post_state"]["soil"][0]["enthalpy_j_m2"] =
            0.0.into();
        reject(altered_soil);
        let mut duplicate_projection: serde_json::Value =
            serde_json::from_slice(&candidate_bytes).expect("fixture JSON");
        duplicate_projection["cold_snow"]["clocks"]
            .as_array_mut()
            .expect("clocks")
            .iter_mut()
            .find(|clock| clock["kind"] == "common_node_v4")
            .expect("common clock")["common_node"]["contact_projection"]["litter_to_snow_heat_j_m2"] =
            0.0.into();
        reject(duplicate_projection);
        let mut foreign_basis: serde_json::Value =
            serde_json::from_slice(&candidate_bytes).expect("fixture JSON");
        let foreign = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        foreign_basis["common_node_continuation"]["basis"]["sha256"] = foreign.into();
        foreign_basis["cold_snow"]["clocks"]
            .as_array_mut()
            .expect("clocks")
            .iter_mut()
            .find(|clock| clock["kind"] == "common_node_v4")
            .expect("common clock")["common_node"]["basis"]["sha256"] = foreign.into();
        reject(foreign_basis);
    }
    fn paths(root: &Path) -> (PathBuf, PathBuf) {
        let dir = root.join("42/lane-000");
        (dir.join("day-8.json"), dir.join("day-8.manifest.json"))
    }
    #[test]
    fn sparse_sink_header_rejects_each_nonmatching_identity_before_writing() {
        let root = root();
        let base_request = request(&root, SINK_ONE);
        validate_sink_header(&base_request).expect("serializer-shaped sink header");
        for (from, to) in [
            ("openwepp.native-daily-sink", "wrong-schema"),
            ("\"version\":1", "\"version\":2"),
            ("\"run_id\":42", "\"run_id\":43"),
            ("\"lane_id\":0", "\"lane_id\":1"),
            ("\"day_ordinal\":7", "\"day_ordinal\":8"),
            ("\"day_interval_id\":8", "\"day_interval_id\":9"),
            ("2026-12-16", "2026-12-17"),
        ] {
            let changed = String::from_utf8(SINK_ONE.to_vec())
                .expect("sink UTF-8")
                .replacen(from, to, 1)
                .into_bytes();
            let changed_request = request(&root, &changed);
            assert!(matches!(
                publish_native_day(&changed_request),
                Err(NativeDayPublicationError::InvalidRequest("sink identity"))
            ));
            assert!(!root.join("42/lane-000").exists());
        }
        fs::remove_dir_all(root).expect("remove");
    }

    #[test]
    fn v5_internal_transport_direction_uses_owner_predicate() {
        use openwepp_hillslope_orchestrator::DirectNativeHydraulicInternalSource as Source;
        assert!(Source::Percolation.permits_layer_pair(0, 1, 2));
        assert!(!Source::Percolation.permits_layer_pair(1, 0, 2));
        assert!(Source::NativePoreCap.permits_layer_pair(1, 0, 2));
        assert!(!Source::NativePoreCap.permits_layer_pair(0, 1, 2));
        assert!(!Source::NativePoreCap.permits_layer_pair(2, 1, 2));
        assert!(!Source::Percolation.permits_layer_pair(usize::MAX, 0, 2));
    }

    #[test]
    fn v5_hourly_reader_accepts_existing_internal_transfer_control() {
        let fixture: serde_json::Value = serde_json::from_slice(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261217-native-phase-publication-001/artifacts/hydraulic-positive-fixture/internal-transfer-melt.json"
        ))).expect("existing analytical transfer fixture");
        let hour = fixture["diagnostics"]["hourly"][23]
            .as_object()
            .expect("hour 24");
        super::validate_v5_edges(&hour["edges"], 10, 23).expect("canonical nonzero edge");
        // This retained analytic fixture proves the isolated soil transfer
        // grammar only. Its simultaneous unledgered litter/enthalpy jump is
        // deliberately not a whole-hour producer record.
        assert!(super::validate_v5_hour_transport(hour, 10).is_err());
        let mut poisoned = hour.clone();
        let edge = poisoned["edges"][0].as_object_mut().expect("internal edge");
        for key in [
            "enthalpy_j_m2",
            "donor_debit_enthalpy_j_m2",
            "receiver_credit_enthalpy_j_m2",
        ] {
            let changed = edge[key].as_f64().expect("energy") + 1000.0;
            edge.insert(key.into(), serde_json::json!(changed));
        }
        super::validate_v5_edges(&poisoned["edges"], 10, 23).expect("poison retains side parity");
        assert!(super::validate_v5_hour_transport(&poisoned, 10).is_err());

        let produced: serde_json::Value = serde_json::from_slice(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/native_supplied/v5_internal_transfer_hour.json"
        )))
        .expect("R2-produced internal-transfer control");
        let hour = produced.as_object().expect("produced hour zero");
        super::validate_v5_edges(&hour["edges"], 4, 0).expect("three canonical internal edges");
        super::validate_v5_hour_transport(hour, 4).expect("produced whole-hour transport closes");
        let mut poisoned = hour.clone();
        let edge = poisoned["edges"][1]
            .as_object_mut()
            .expect("first internal edge");
        for key in [
            "enthalpy_j_m2",
            "donor_debit_enthalpy_j_m2",
            "receiver_credit_enthalpy_j_m2",
        ] {
            edge.insert(
                key.into(),
                serde_json::json!(edge[key].as_f64().expect("energy") + 1000.0),
            );
        }
        super::validate_v5_edges(&poisoned["edges"], 4, 0).expect("poison retains edge grammar");
        assert!(super::validate_v5_hour_transport(&poisoned, 4).is_err());
    }

    #[test]
    fn v5_local_balance_keeps_gross_operands_and_rejects_nonfinite() {
        let closed = super::native_local_balance_is_closed;
        assert!(closed(1.0, &[1e16, -1e16], 1e-9));
        assert!(!closed(1.0, &[0.0], 1e-9));
        assert!(!closed(0.0, &[f64::MAX, f64::MAX], 1e-9));
        assert!(!closed(0.0, &[f64::INFINITY], 1e-6));
        assert!(!closed(0.0, &[f64::NAN], 1e-6));
        assert!(!closed(f64::INFINITY, &[1.0], 1e-6));
        assert!(!closed(f64::NAN, &[1.0], 1e-6));
    }

    #[test]
    fn v5_reader_rejects_missing_source_and_unmodified_historical_output() {
        let mut request = actual_v5_request(ACTUAL_V5_DAY_ONE);
        assert!(matches!(
            validate_sink_header(&request),
            Err(NativeDayPublicationError::InvalidRequest(
                "sink V5 fresh source"
            ))
        ));
        let source = crate::hillslope::supplied_native::decode_v3(include_bytes!(
            "../../../../docs/work-packages/20261218-native-vegetated-hillslope-001/inputs/limited/input.json"
        )).expect("qualified input schema");
        request.v5_source = Some(&source);
        // This retained early artifact predates the adopted operation/receiver
        // grammar. Never rewrite it into an alleged accepted producer output.
        // Actual emitted positive bytes and semantic negatives are exercised
        // for both arms by the supplied-native owner roundtrip test.
        assert!(validate_sink_header(&request).is_err());
    }

    #[test]
    fn v2_sink_closed_grammar_rejects_malformed_variants_before_filesystem_mutation() {
        let valid = v2_sink();
        assert!(validate_sink_header(&request(Path::new("unused"), &valid)).is_err());
        let cases = [
            ("missing top", {
                let mut value: serde_json::Value = serde_json::from_slice(&valid).expect("JSON");
                value.as_object_mut().expect("object").remove("diagnostics");
                serde_json::to_vec(&value).expect("JSON")
            }),
            ("unknown top", {
                let mut value: serde_json::Value = serde_json::from_slice(&valid).expect("JSON");
                value["unknown"] = true.into();
                serde_json::to_vec(&value).expect("JSON")
            }),
            ("missing cold", {
                let mut value: serde_json::Value = serde_json::from_slice(&valid).expect("JSON");
                value.as_object_mut().expect("object").remove("cold_snow");
                serde_json::to_vec(&value).expect("JSON")
            }),
            ("unknown cold", {
                let mut value: serde_json::Value = serde_json::from_slice(&valid).expect("JSON");
                value["cold_snow"]["unknown"] = true.into();
                serde_json::to_vec(&value).expect("JSON")
            }),
            ("missing cold inner", {
                let mut value: serde_json::Value = serde_json::from_slice(&valid).expect("JSON");
                value["cold_snow"].as_object_mut().expect("cold").remove("clocks");
                serde_json::to_vec(&value).expect("JSON")
            }),
            ("duplicate top", String::from_utf8(valid.clone()).expect("UTF-8").replacen(",\"requests\":[]", ",\"requests\":[],\"binding\":null", 1).into_bytes()),
            ("duplicate cold", String::from_utf8(valid.clone()).expect("UTF-8").replacen("\"control\":\"ASSUMED_FOR_EXECUTION\"", "\"control\":\"ASSUMED_FOR_EXECUTION\",\"control\":\"ASSUMED_FOR_EXECUTION\"", 1).into_bytes()),
            ("V1 cold crossover", String::from_utf8(valid.clone()).expect("UTF-8").replacen("\"version\":2", "\"version\":1", 1).into_bytes()),
            ("V2 without cold", String::from_utf8(valid.clone()).expect("UTF-8").replacen(",\"cold_snow\":{", ",\"removed_cold\":{", 1).into_bytes()),
            ("unsupported version", String::from_utf8(valid).expect("UTF-8").replacen("\"version\":2", "\"version\":3", 1).into_bytes()),
        ];
        for (label, bytes) in cases {
            let root = root();
            let result = publish_native_day(&request(&root, &bytes));
            assert!(
                matches!(result, Err(NativeDayPublicationError::InvalidRequest(_))),
                "{label}: {result:?}"
            );
            assert!(!root.join("42").exists(), "{label} touched output");
            fs::remove_dir_all(root).expect("remove");
        }
    }

    #[test]
    fn v2_semantic_reader_binds_daily_endpoints_and_shared_hour_zero_prestate() {
        let baseline: serde_json::Value =
            serde_json::from_slice(ACTUAL_V2_DAY_ONE).expect("actual V2 producer fixture");
        validate_v2_cold_body(&baseline).expect("actual V2 semantic body");

        let mut previous_end = None;
        let flat = baseline["cold_snow"]["clocks"][0]
            .as_object()
            .expect("flat V2 ordinary clock");
        validate_v3_ordinary_cold_clock(&baseline, flat, 0, &mut previous_end, None, None)
            .expect("shared flat V2 clock path");
        let wrapped = serde_json::json!({"kind":"cold_v2","cold":flat});
        let header = validate_v3_phase_clock_header(&baseline, &wrapped, 0, &mut None, None, None)
            .expect("test-only V3 wrapper adapter");
        validate_v3_ordinary_cold_clock_body(
            &baseline,
            header.body,
            header.identity,
            header.ordinal,
            header.start,
            header.end,
        )
        .expect("shared wrapped V3 ordinary clock path");

        let mut altered_final = baseline.clone();
        altered_final["final_state"] = altered_final["initial_state"].clone();
        assert!(validate_v2_cold_body(&altered_final).is_err());

        let mut altered_initial = baseline.clone();
        altered_initial["initial_state"]["litter"]["ice_kg_m2"] = (-0.0_f64).into();
        assert!(validate_v2_cold_body(&altered_initial).is_err());

        let mut altered_ground = baseline.clone();
        altered_ground["cold_snow"]["clocks"][0]["ground"]["ledger"]["q_lw_j_m2"] =
            serde_json::json!(1.0);
        assert!(validate_v2_cold_body(&altered_ground).is_err());

        let mut altered_clock_closure = baseline.clone();
        altered_clock_closure["cold_snow"]["clocks"][0]["snow"]["frost_kg_m2"] =
            serde_json::json!(1.0);
        assert!(validate_v2_cold_body(&altered_clock_closure).is_err());

        let mut altered_cover = baseline.clone();
        altered_cover["cold_snow"]["clocks"][1]["pre_cover"]["fraction"] = (-0.0_f64).into();
        assert!(validate_v2_cold_body(&altered_cover).is_err());

        let mut altered_snow = baseline.clone();
        altered_snow["cold_snow"]["snow_residuals"]["ice_kg_m2"] = (-0.0_f64).into();
        assert!(validate_v2_cold_body(&altered_snow).is_err());

        let mut altered_litter = baseline.clone();
        altered_litter["cold_snow"]["clocks"][1]["ground"]["post_state"]["litter"]["ice_kg_m2"] =
            (-0.0_f64).into();
        assert!(validate_v2_cold_body(&altered_litter).is_err());

        let mut altered_v3_initial: serde_json::Value =
            serde_json::from_slice(ACTUAL_V3_DAY_TWO).expect("actual V3 producer fixture");
        altered_v3_initial["initial_state"]["litter"]["ice_kg_m2"] = (-0.0_f64).into();
        assert!(validate_v3_phase_body(&altered_v3_initial).is_err());
    }

    #[test]
    fn actual_v3_sink_header_closes_public_accounting_object_grammar() {
        let baseline: serde_json::Value =
            serde_json::from_slice(ACTUAL_V3_DAY_TWO).expect("immutable V3 day two JSON");
        with_fresh_v2_source(
            include_bytes!(
                "../../../../docs/work-packages/20261217-native-phase-publication-001/artifacts/functional-r7/r3/input.json"
            ),
            1,
            |source| {
                let mut request = actual_v3_request(ACTUAL_V3_DAY_TWO);
                request.v2_source = Some(source);
                validate_sink_header(&request).expect("immutable actual V3 header");
                let families = [
                    ("diagnostics", "/diagnostics", "gross_melt_kg_m2"),
                    ("hour", "/diagnostics/hourly/0", "edges"),
                    ("ledger", "/diagnostics/hourly/0/ledger", "q_lw_j_m2"),
                    ("partition", "/diagnostics/wb14_partitions/0", "runoff_j_m2"),
                    ("authoritative", "/authoritative", "q_lw_j_m2"),
                    ("residuals", "/residuals", "energy_scale_j_m2"),
                ];
                for (family, pointer, required) in families {
                    for mutation in ["extra", "missing", "wrong type"] {
                        let mut value = baseline.clone();
                        let object = value
                            .pointer_mut(pointer)
                            .and_then(serde_json::Value::as_object_mut)
                            .expect("actual accounting object");
                        match mutation {
                            "extra" => {
                                object.insert("unexpected".into(), true.into());
                            }
                            "missing" => {
                                assert!(
                                    object.remove(required).is_some(),
                                    "{family} required field"
                                );
                            }
                            "wrong type" => {
                                object.insert(required.into(), true.into());
                            }
                            _ => unreachable!("fixed mutation set"),
                        }
                        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
                        let mut request = actual_v3_request(&bytes);
                        request.v2_source = Some(source);
                        let result = validate_sink_header(&request);
                        assert!(result.is_err(), "{family} {mutation}: {result:?}");
                    }
                }
            },
        );
    }

    #[test]
    fn actual_v3_sink_header_closes_recursive_public_metadata_grammar() {
        let baseline: serde_json::Value =
            serde_json::from_slice(ACTUAL_V3_DAY_TWO).expect("immutable V3 day two JSON");
        with_fresh_v2_source(
            include_bytes!(
                "../../../../docs/work-packages/20261217-native-phase-publication-001/artifacts/functional-r7/r3/input.json"
            ),
            1,
            |source| {
                let mut request = actual_v3_request(ACTUAL_V3_DAY_TWO);
                request.v2_source = Some(source);
                validate_sink_header(&request).expect("immutable actual V3 header");
                let maps = [
                    ("binding", "/binding", "run_id"),
                    ("identity", "/identity", "source_id"),
                    ("plant free", "/plant_free", "utc_date"),
                    ("plant free binding", "/plant_free/binding", "run_id"),
                    ("request", "/requests/0", "interval_id"),
                    ("forcing", "/requests/0/forcing", "boundary_temperature_k"),
                    ("boundary", "/requests/0/boundary", "pressure_pa"),
                    (
                        "request provenance",
                        "/requests/0/provenance",
                        "producer_id",
                    ),
                    ("rain", "/rain_receipts/0", "receipt_id"),
                    (
                        "rain provenance",
                        "/rain_receipts/0/provenance",
                        "producer_id",
                    ),
                ];
                for (map, pointer, required) in maps {
                    for mutation in ["extra", "missing", "wrong type"] {
                        let mut value = baseline.clone();
                        let object = value
                            .pointer_mut(pointer)
                            .and_then(serde_json::Value::as_object_mut)
                            .expect("actual metadata object");
                        match mutation {
                            "extra" => {
                                object.insert("unexpected".into(), true.into());
                            }
                            "missing" => {
                                assert!(object.remove(required).is_some(), "{map} required field");
                            }
                            "wrong type" => {
                                object.insert(required.into(), true.into());
                            }
                            _ => unreachable!("fixed mutation set"),
                        }
                        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
                        let mut request = actual_v3_request(&bytes);
                        request.v2_source = Some(source);
                        let result = validate_sink_header(&request);
                        assert!(result.is_err(), "{map} {mutation}: {result:?}");
                    }
                }
            },
        );
    }

    #[test]
    fn actual_v3_sink_header_binds_canonical_identity_domains_and_receipts() {
        let baseline: serde_json::Value =
            serde_json::from_slice(ACTUAL_V3_DAY_TWO).expect("immutable V3 day two JSON");
        with_fresh_v2_source(
            include_bytes!(
                "../../../../docs/work-packages/20261217-native-phase-publication-001/artifacts/functional-r7/r3/input.json"
            ),
            1,
            |source| {
                let mut request = actual_v3_request(ACTUAL_V3_DAY_TWO);
                request.v2_source = Some(source);
                validate_sink_header(&request).expect("actual baseline");
                let mut mutations = Vec::new();
                let mut foreign_binding = baseline.clone();
                foreign_binding["binding"]["run_id"] = 7.into();
                mutations.push(foreign_binding);
                let mut zero_wind = baseline.clone();
                zero_wind["requests"][0]["boundary"]["wind_m_s"] = 0.0.into();
                mutations.push(zero_wind);
                let mut zero_emissivity = baseline.clone();
                zero_emissivity["requests"][0]["boundary"]["emissivity_1"] = 0.0.into();
                mutations.push(zero_emissivity);
                let mut foreign_boundary = baseline.clone();
                foreign_boundary["requests"][0]["boundary"]["area_id"] = "foreign".into();
                mutations.push(foreign_boundary);
                let mut missing_nullable = baseline.clone();
                missing_nullable["requests"][0]["boundary"]
                    .as_object_mut()
                    .expect("boundary")
                    .remove("canopy_provider_id");
                mutations.push(missing_nullable);
                let mut detached_rain = baseline;
                detached_rain["rain_receipts"][0]["rain_rate_kg_m2_s"] = 1.0.into();
                detached_rain["rain_receipts"][0]["mass_kg_m2"] = 3600.0.into();
                detached_rain["rain_receipts"][0]["enthalpy_j_m2"] = 1.0.into();
                mutations.push(detached_rain);
                let mut cold_rain: serde_json::Value =
                    serde_json::from_slice(ACTUAL_V3_DAY_TWO).expect("actual JSON");
                cold_rain["rain_receipts"][0]["temperature_k"] = 200.0.into();
                mutations.push(cold_rain);
                let mut zero_mass_heat: serde_json::Value =
                    serde_json::from_slice(ACTUAL_V3_DAY_TWO).expect("actual JSON");
                zero_mass_heat["rain_receipts"][0]["enthalpy_j_m2"] = 1.0.into();
                mutations.push(zero_mass_heat);
                for mutated in mutations {
                    let bytes = serde_json::to_vec(&mutated).expect("mutated JSON");
                    let mut request = actual_v3_request(&bytes);
                    request.v2_source = Some(source);
                    assert!(validate_sink_header(&request).is_err());
                }
            },
        );
    }

    #[test]
    fn published_parts_apply_canonical_rain_calorics_without_sink_ledger() {
        let value: serde_json::Value =
            serde_json::from_slice(ACTUAL_V3_DAY_TWO).expect("immutable V3 day two JSON");
        let binding: Binding = serde_json::from_value(value["binding"].clone()).expect("binding");
        let identity: SuppliedNativeEnvelopeDayIdentity =
            serde_json::from_value(value["identity"].clone()).expect("identity");
        let requests: Vec<SuppliedNativeEnvelopeRequest> =
            serde_json::from_value(value["requests"].clone()).expect("requests");
        let rain: Vec<SuppliedNativeEnvelopeRainReceipt> =
            serde_json::from_value(value["rain_receipts"].clone()).expect("rain");
        let mut valid = rain.clone();
        valid[0].rain_rate_kg_m2_s = 1.0 / 3600.0;
        valid[0].mass_kg_m2 = 1.0;
        valid[0].temperature_k = 273.15;
        valid[0].enthalpy_j_m2 = 333_600.0;
        assert!(
            SuppliedNativeDayEnvelope::validate_published_parts(
                &binding, &identity, &requests, &valid
            )
            .is_ok()
        );
        let mut wrong_heat = valid.clone();
        wrong_heat[0].enthalpy_j_m2 = 1.0;
        assert!(
            SuppliedNativeDayEnvelope::validate_published_parts(
                &binding,
                &identity,
                &requests,
                &wrong_heat
            )
            .is_err()
        );
        let mut zero_mass_heat = rain;
        zero_mass_heat[0].enthalpy_j_m2 = 1.0;
        assert!(
            SuppliedNativeDayEnvelope::validate_published_parts(
                &binding,
                &identity,
                &requests,
                &zero_mass_heat,
            )
            .is_err()
        );
    }
    #[test]
    fn real_native_daily_serializer_sink_publishes_with_exact_identity() {
        use openwepp_hillslope_orchestrator::{DirectExecutorMode, DirectFrameExecutor};

        let input = super::super::supplied_native::decode(include_bytes!(
            "../../../../tests/fixtures/native_supplied/two_days.json"
        ))
        .expect("fixture");
        super::super::supplied_native::validate_warm_bare_semantics(&input).expect("preflight");
        let packet = super::super::supplied_native::day_packet(&input, 0).expect("packet");
        let envelope = super::super::supplied_native::day_envelope(&input, 0).expect("envelope");
        let plant =
            super::super::supplied_native::qualified_plant_free(&input.days[0].plant_free_day)
                .expect("plant");
        let mut frame = super::super::supplied_native::initial_frame(&input).expect("frame");
        let result = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect)
            .run_supplied_native_daily_packet(&mut frame, &packet, &plant, &envelope)
            .expect("sealed day");
        let sink = openwepp_hillslope_output::native_daily_sink::render_native_daily_sink(&result)
            .expect("serializer sink");
        let top = serde_json::from_slice::<serde_json::Value>(&sink).expect("sink JSON");
        let keys = top
            .as_object()
            .expect("sink object")
            .keys()
            .map(String::as_str)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            keys,
            std::collections::BTreeSet::from([
                "authoritative",
                "binding",
                "diagnostics",
                "final_state",
                "identity",
                "initial_state",
                "plant_free",
                "rain_receipts",
                "requests",
                "residuals",
                "schema",
                "sink_id",
                "version",
            ])
        );
        let root = root();
        let request = NativeDayPublication {
            native_daily: &root,
            run_id: input.run_binding.run_id,
            day_ordinal: input.days[0].identity.day_ordinal,
            day_interval_id: input.days[0].identity.day_interval_id,
            utc_date: &input.days[0].identity.utc_date,
            supplied_json_sha256: "a4b34c7d3f202d7b306ae1f29a08f218c9f4fdb53268a8be4eef7c37df123456",
            runfile_sha256: "b4b34c7d3f202d7b306ae1f29a08f218c9f4fdb53268a8be4eef7c37df123456",
            supplied_pointer: "supplied.json",
            sink_bytes: &sink,
            v5_source: None,
            v2_source: None,
            v4_parameters: None,
        };
        publish_native_day(&request).expect("publish real serializer sink");
        assert_eq!(
            fs::read(root.join("42/lane-000/day-1.json")).expect("sink"),
            sink
        );
        fs::remove_dir_all(root).expect("remove");
    }
    #[test]
    fn first_publish_and_identical_retry_leave_bytes_unchanged() {
        let root = root();
        let bytes = SINK_ONE;
        let request = request(&root, bytes);
        publish_native_day(&request).expect("first");
        let (result, manifest) = paths(&root);
        let before = (
            fs::read(&result).expect("result"),
            fs::read(&manifest).expect("manifest"),
        );
        publish_native_day(&request).expect("retry");
        assert_eq!(
            before,
            (
                fs::read(result).expect("result"),
                fs::read(manifest).expect("manifest")
            )
        );
        fs::remove_dir_all(root).expect("remove");
    }
    #[test]
    fn conflicting_or_orphaned_targets_reject() {
        let root = root();
        let first = request(&root, SINK_ONE);
        publish_native_day(&first).expect("first");
        let changed = request(&root, SINK_TWO);
        assert!(matches!(
            publish_native_day(&changed),
            Err(NativeDayPublicationError::Conflict(_))
        ));
        let orphan = root.join("43/lane-000");
        fs::create_dir_all(&orphan).expect("dir");
        fs::write(orphan.join("day-8.json"), b"x").expect("orphan");
        let other_sink = String::from_utf8(SINK_ONE.to_vec())
            .expect("sink UTF-8")
            .replacen("\"run_id\":42", "\"run_id\":43", 1)
            .into_bytes();
        let mut other = request(&root, &other_sink);
        other.run_id = 43;
        assert!(matches!(
            publish_native_day(&other),
            Err(NativeDayPublicationError::Existing(_))
        ));
        fs::remove_dir_all(root).expect("remove");
    }
    #[test]
    fn malformed_duplicate_and_nonregular_targets_preserve_sentinel() {
        let root = root();
        let request = request(&root, SINK_ONE);
        publish_native_day(&request).expect("first");
        let (result, manifest) = paths(&root);
        let original = fs::read(&result).expect("result");
        fs::write(
            &manifest,
            br#"{"schema":"openwepp-native-day-manifest-v1","schema":"x"}"#,
        )
        .expect("duplicate");
        assert!(publish_native_day(&request).is_err());
        assert_eq!(fs::read(&result).expect("result"), original);
        fs::write(&manifest, b"{").expect("malformed");
        assert!(publish_native_day(&request).is_err());
        assert_eq!(fs::read(&result).expect("result"), original);
        fs::remove_file(&manifest).expect("remove manifest");
        fs::create_dir(&manifest).expect("nonregular");
        let sentinel = manifest.join("sentinel");
        fs::write(&sentinel, b"keep").expect("sentinel");
        assert!(publish_native_day(&request).is_err());
        assert_eq!(fs::read(&result).expect("result"), original);
        assert_eq!(fs::read(sentinel).expect("sentinel"), b"keep");
        fs::remove_dir_all(root).expect("remove");
    }
    #[test]
    fn unknown_manifest_field_rejects_without_touching_result() {
        let root = root();
        let request = request(&root, SINK_ONE);
        publish_native_day(&request).expect("first");
        let (result, manifest) = paths(&root);
        let original = fs::read(&result).expect("result");
        let valid = fs::read_to_string(&manifest).expect("manifest");
        let changed = valid.strip_suffix('}').expect("object").to_owned() + ",\"unexpected\":0}";
        fs::write(&manifest, changed).expect("unknown");
        assert!(publish_native_day(&request).is_err());
        assert_eq!(fs::read(&result).expect("result"), original);
        fs::remove_dir_all(root).expect("remove");
    }
    #[test]
    fn impossible_interval_or_calendar_identity_is_rejected_before_writing() {
        let root = root();
        let interval_sink = String::from_utf8(SINK_ONE.to_vec())
            .expect("sink UTF-8")
            .replacen("\"day_interval_id\":8", "\"day_interval_id\":10", 1)
            .into_bytes();
        let mut publication = request(&root, &interval_sink);
        publication.day_interval_id = 10;
        assert!(matches!(
            publish_native_day(&publication),
            Err(NativeDayPublicationError::InvalidRequest("day_interval_id"))
        ));
        let calendar_sink = String::from_utf8(SINK_ONE.to_vec())
            .expect("sink UTF-8")
            .replacen("2026-12-16", "2026-02-29", 1)
            .into_bytes();
        publication = request(&root, &calendar_sink);
        publication.utc_date = "2026-02-29";
        assert!(matches!(
            publish_native_day(&publication),
            Err(NativeDayPublicationError::InvalidRequest("utc_date"))
        ));
        assert!(!root.join("42/lane-000/day-8.json").exists());
        fs::remove_dir_all(root).expect("remove");
    }
    #[cfg(unix)]
    #[test]
    fn symlink_target_preserves_sentinel() {
        use std::os::unix::fs::symlink;
        let root = root();
        let sentinel = root.join("sentinel");
        fs::write(&sentinel, b"keep").expect("sentinel");
        let dir = root.join("42/lane-000");
        fs::create_dir_all(&dir).expect("dir");
        symlink(&sentinel, dir.join("day-8.json")).expect("link");
        assert!(publish_native_day(&request(&root, SINK_ONE)).is_err());
        assert_eq!(fs::read(&sentinel).expect("sentinel"), b"keep");
        fs::remove_dir_all(root).expect("remove");
    }
    #[test]
    fn late_failure_cleans_only_new_result_and_keeps_earlier_day() {
        let root = root();
        let earlier = request(&root, SINK_ONE);
        publish_native_day(&earlier).expect("earlier");
        let mut next = request(&root, SINK_NEXT);
        next.day_ordinal = 8;
        next.day_interval_id = 9;
        next.sink_bytes = SINK_NEXT;
        FAIL_MANIFEST_PUBLICATION.with(|flag| flag.set(true));
        assert!(publish_native_day(&next).is_err());
        FAIL_MANIFEST_PUBLICATION.with(|flag| flag.set(false));
        let dir = root.join("42/lane-000");
        assert!(dir.join("day-8.json").is_file());
        assert!(!dir.join("day-9.json").exists());
        publish_native_day(&next).expect("retry");
        fs::remove_dir_all(root).expect("remove");
    }
    #[test]
    fn cleanup_failure_retains_primary_and_cleanup_context() {
        let root = root();
        let mut request = request(&root, SINK_NEXT);
        request.day_ordinal = 8;
        request.day_interval_id = 9;
        request.sink_bytes = SINK_NEXT;
        FAIL_MANIFEST_PUBLICATION.with(|flag| flag.set(true));
        FAIL_CLEANUP.with(|flag| flag.set(true));
        let error = publish_native_day(&request).expect_err("injected cleanup failure");
        FAIL_CLEANUP.with(|flag| flag.set(false));
        FAIL_MANIFEST_PUBLICATION.with(|flag| flag.set(false));
        let detail = error.to_string();
        assert!(matches!(error, NativeDayPublicationError::Cleanup { .. }));
        assert!(detail.contains("injected manifest publication failure"));
        assert!(detail.contains("injected cleanup failure"));
        fs::remove_dir_all(root).expect("remove");
    }
    #[cfg(unix)]
    #[test]
    fn raced_stage_replacement_is_not_unlinked() {
        let root = root();
        let mut request = request(&root, SINK_NEXT);
        request.day_ordinal = 8;
        request.day_interval_id = 9;
        FAIL_MANIFEST_PUBLICATION.with(|flag| flag.set(true));
        REPLACE_STAGE_BEFORE_CLEANUP.with(|flag| flag.set(true));
        assert!(publish_native_day(&request).is_err());
        FAIL_MANIFEST_PUBLICATION.with(|flag| flag.set(false));
        let staged = fs::read_dir(root.join("42/lane-000"))
            .expect("day directory")
            .map(|entry| entry.expect("entry").path())
            .find(|path| path.extension().and_then(|x| x.to_str()) == Some("stage"))
            .expect("replaced stage retained");
        assert_eq!(fs::read(staged).expect("stage"), b"raced stage replacement");
        fs::remove_dir_all(root).expect("remove");
    }
    #[cfg(unix)]
    #[test]
    fn raced_result_replacement_is_preserved_during_rollback() {
        let root = root();
        let mut request = request(&root, SINK_NEXT);
        request.day_ordinal = 8;
        request.day_interval_id = 9;
        request.sink_bytes = SINK_NEXT;
        FAIL_MANIFEST_PUBLICATION.with(|flag| flag.set(true));
        REPLACE_RESULT_BEFORE_CLEANUP.with(|flag| flag.set(true));
        let error = publish_native_day(&request).expect_err("injected manifest failure");
        REPLACE_RESULT_BEFORE_CLEANUP.with(|flag| flag.set(false));
        FAIL_MANIFEST_PUBLICATION.with(|flag| flag.set(false));
        assert!(matches!(
            error,
            NativeDayPublicationError::Conflict("injected manifest publication failure")
        ));
        let result = root.join("42/lane-000/day-9.json");
        assert_eq!(
            fs::read(result).expect("raced result"),
            b"raced replacement"
        );
        fs::remove_dir_all(root).expect("remove");
    }

    fn v3_phase_fixture() -> serde_json::Value {
        let pre_snow = serde_json::json!({"mass_kg_m2":2.0,"enthalpy_j_m2":-100.0,"temperature_k":272.15,"thickness_m":0.02,"density_kg_m3":100.0,"age_days":4.0});
        let onset_snow = serde_json::json!({"mass_kg_m2":2.0,"enthalpy_j_m2":0.0,"temperature_k":273.15,"thickness_m":0.02,"density_kg_m3":100.0,"age_days":4.0});
        let post_snow = serde_json::json!({"mass_kg_m2":2.0,"enthalpy_j_m2":0.0,"temperature_k":273.15,"thickness_m":0.02,"density_kg_m3":100.0,"age_days":4.0});
        let integrals = serde_json::json!({"frost_kg_m2":0.2,"sublimation_kg_m2":0.0,"condensation_kg_m2":0.3,"evaporation_kg_m2":0.0,"melt_kg_m2":0.2,"drainage_kg_m2":0.5,"frost_vapor_in_j_m2":1.0,"sublimation_vapor_out_j_m2":0.0,"condensation_vapor_in_j_m2":2.0,"evaporation_vapor_out_j_m2":0.0,"drainage_enthalpy_j_m2":166_800.0,"phase_heat_j_m2":66720.0,"snow_sw_j_m2":0.0,"snow_lw_j_m2":166_897.0,"snow_sensible_j_m2":0.0,"litter_to_snow_j_m2":0.0});
        let id = serde_json::json!({"tile":0,"provider":0,"ordinal":0,"exact_start_seconds":0,"exact_end_seconds":1800});
        let history = serde_json::json!([
            {"kind":"frost","run_id":20_240_501,"tile":0,"provider":0,"clock_ordinal":0,"mass_kg_m2":0.2,"receipt_id":"phase-history:20240501:0:0:0:frost"},
            {"kind":"condensation","run_id":20_240_501,"tile":0,"provider":0,"clock_ordinal":0,"mass_kg_m2":0.3,"receipt_id":"phase-history:20240501:0:0:0:condensation"}
        ]);
        let litter = serde_json::json!({"total_water_kg_m2":0.0,"capacity_state":"Free","liquid_kg_m2":0.0,"ice_kg_m2":0.0,"enthalpy_j_m2":0.0,"temperature_k":273.15});
        let soil = serde_json::json!({"total_water_kg_m2":0.0,"liquid_kg_m2":0.0,"ice_kg_m2":0.0,"enthalpy_j_m2":0.0,"temperature_k":273.15});
        let state = serde_json::json!({"litter":litter,"soil":vec![soil;10]});
        let ledger = serde_json::json!({"liquid_in_kg_m2":0.0,"liquid_out_kg_m2":0.0,"ice_in_kg_m2":0.0,"ice_out_kg_m2":0.0,"rain_mass_in_kg_m2":0.0,"drain_mass_out_kg_m2":0.0,"liquid_energy_in_j_m2":0.0,"liquid_energy_out_j_m2":0.0,"ice_energy_in_j_m2":0.0,"ice_energy_out_j_m2":0.0,"rain_energy_in_j_m2":0.0,"drain_energy_out_j_m2":0.0,"vapor_energy_in_j_m2":0.0,"vapor_energy_out_j_m2":0.0,"litter_melt_kg_m2":0.0,"litter_freeze_kg_m2":0.0,"q_sw_j_m2":0.0,"q_lw_j_m2":0.0,"sensible_j_m2":0.0});
        let mut ground = serde_json::json!({"pre_state":state,"post_state":state,"ledger":ledger,"top_litter_debit_j_m2":0.0,"top_soil_credit_j_m2":0.0,"internal_owner_debits_j_m2":vec![0.0;9],"internal_receiver_credits_j_m2":vec![0.0;9],"soil_melt_kg_m2":vec![0.0;10],"soil_freeze_kg_m2":vec![0.0;10],"snow_contact_out_j_m2":0.0});
        ground["post_state"]["litter"]["total_water_kg_m2"] = 0.5.into();
        ground["post_state"]["litter"]["liquid_kg_m2"] = 0.5.into();
        ground["post_state"]["litter"]["enthalpy_j_m2"] = 166_800.0.into();
        let pre_cover = serde_json::json!({"fraction":0.5,"history_kg_m2":0.0,"prior_drainage_kg_m2":0.0,"shape_exponent":1.0,"sigma_topo_m":0.0,"next_clock":{"tile":0,"provider":0,"ordinal":0,"exact_start_seconds":0,"exact_end_seconds":1800}});
        let post_cover = serde_json::json!({"fraction":0.5,"history_kg_m2":0.0,"prior_drainage_kg_m2":0.5,"shape_exponent":1.0,"sigma_topo_m":0.0,"next_clock":{"tile":0,"provider":0,"ordinal":1,"exact_start_seconds":1800,"exact_end_seconds":3600}});
        let radiation = serde_json::json!({"raw_basis_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","latitude_deg":45.0,"longitude_deg":240.0,"utc_year":2024,"utc_day_of_year":1,"hour_start_epoch_s":0,"daylight_clock_mask":[true,true],"effective_cosine":0.5,"hourly_sw_w_m2":[1.0,1.0,1.0,1.0],"clock_sw_w_m2":[1.0,1.0,1.0,1.0],"lw_down_w_m2":1.0,"carried_fraction":0.5});
        let endpoint = serde_json::json!({"receipt_id":"endpoint:20240501:0","run_id":20_240_501,"source_id":"source","provider_id":"provider","tile_id":"tile","area_id":"area","utc_date":"2026-12-16","day_ordinal":0,"clock_ordinal":0,"start_epoch_s":0,"end_epoch_s":1800,"phase":"dry_snow_v1","producer_profile":"EXTERNAL_HP_CALORIC_V1","caloric_model_id":"EXTERNAL_DRY_SNOW_V1","mass_kg_m2":0.0,"enthalpy_j_m2":0.0,"temperature_k":null,"receiver_lineage":"receiver","provenance":{"humidity_convention":"specific_humidity","conversion_method":"canonical","conversion_reference":"SC-NATIVEPARAM-001","source_identity":"source","support":"point","units":"Pa"},"solver_witness":null});
        let mut phase = serde_json::json!({"identity":id,"request_interval_id":1,"thermal_interval_id":2,"cover_proposal_id":3,"phase_onset_elapsed_s":0.0,"prefix_elapsed_s":0.0,"remainder_elapsed_s":1800.0,"pre_snow":pre_snow,"onset_snow":onset_snow,"post_snow":post_snow,"integrals":integrals,"litter_drainage":{"receiver_id":"litter","mass_kg_m2":0.5,"enthalpy_j_m2":166_800.0},"age_history":{"pre_age_days":4.0,"onset_age_days":4.0,"post_age_days":4.0,"history_receipts":history,"prior_drainage_next_clock_kg_m2":0.0},"ground":ground,"radiation":radiation,"endpoint_receipt":endpoint,"pre_cover":pre_cover,"post_cover":post_cover});
        phase["identity"] = serde_json::json!({"tile":0,"provider":0,"ordinal":47,"exact_start_seconds":84600,"exact_end_seconds":86400});
        for receipt in phase["age_history"]["history_receipts"]
            .as_array_mut()
            .expect("history")
        {
            receipt["clock_ordinal"] = 47.into();
            let kind = receipt["kind"].as_str().expect("kind");
            receipt["receipt_id"] = format!("phase-history:20240501:0:0:47:{kind}").into();
        }
        phase["pre_cover"]["next_clock"] = phase["identity"].clone();
        phase["post_cover"]["next_clock"] = serde_json::json!({"tile":0,"provider":0,"ordinal":48,"exact_start_seconds":86400,"exact_end_seconds":88200});
        phase["radiation"]["hour_start_epoch_s"] = 82800.into();
        phase["endpoint_receipt"]["clock_ordinal"] = 47.into();
        phase["endpoint_receipt"]["start_epoch_s"] = 84600.into();
        phase["endpoint_receipt"]["end_epoch_s"] = 86400.into();
        let endpoint_arrival = serde_json::json!({"receipt_id":"endpoint:20240501:46","run_id":20_240_501,"source_id":"source","provider_id":"provider","tile_id":"tile","area_id":"area","utc_date":"2026-12-16","day_ordinal":0,"clock_ordinal":46,"start_epoch_s":82800,"end_epoch_s":84600,"phase":"dry_snow_v1","producer_profile":"EXTERNAL_HP_CALORIC_V1","caloric_model_id":"EXTERNAL_DRY_SNOW_V1","mass_kg_m2":2.0,"enthalpy_j_m2":-100.0,"temperature_k":272.0,"receiver_lineage":"receiver","provenance":{"humidity_convention":"specific_humidity","conversion_method":"canonical","conversion_reference":"SC-NATIVEPARAM-001","source_identity":"source","support":"point","units":"Pa"},"solver_witness":{"air_temperature_k":272.0,"actual_vapor_pressure_pa":500.0,"evaluations":2,"midpoint_evaluations":0,"half_width_k":11.575,"absolute_residual_kg_m3":0.0}});
        let mut cold_ground = phase["ground"].clone();
        cold_ground["post_state"]["litter"]["total_water_kg_m2"] = 0.0.into();
        cold_ground["post_state"]["litter"]["liquid_kg_m2"] = 0.0.into();
        cold_ground["post_state"]["litter"]["enthalpy_j_m2"] = 0.0.into();
        let mut clocks: Vec<serde_json::Value> = (0..47).map(|ordinal| {
            let start = ordinal * 1800;
            let end = start + 1800;
            serde_json::json!({"kind":"cold_v2","cold":{
                "identity":{"tile":0,"provider":0,"ordinal":ordinal,"exact_start_seconds":start,"exact_end_seconds":end},
                "request_interval_id":1,"thermal_interval_id":2,"cover_proposal_id":3,
                "pre_snow":null,"post_snow":if ordinal == 46 { phase["pre_snow"].clone() } else { serde_json::Value::Null },
                "pre_cover":{"fraction":0.5,"history_kg_m2":0.0,"prior_drainage_kg_m2":0.0,"shape_exponent":1.0,"sigma_topo_m":0.0,"next_clock":{"tile":0,"provider":0,"ordinal":ordinal,"exact_start_seconds":start,"exact_end_seconds":end}},
                "post_cover":{"fraction":0.5,"history_kg_m2":0.0,"prior_drainage_kg_m2":0.0,"shape_exponent":1.0,"sigma_topo_m":0.0,"next_clock":{"tile":0,"provider":0,"ordinal":ordinal+1,"exact_start_seconds":end,"exact_end_seconds":end+1800}},
                "endpoint_receipt":if ordinal == 46 { endpoint_arrival.clone() } else { serde_json::Value::Null },
                "ground":cold_ground.clone(),
                "snow":{"frost_kg_m2":0.0,"sublimation_kg_m2":0.0,"vapor_in_j_m2":0.0,"vapor_out_j_m2":0.0,"sw_j_m2":0.0,"lw_j_m2":0.0,"sensible_in_j_m2":0.0,"contact_in_j_m2":0.0},
                "radiation":null
            }})
        }).collect();
        clocks.push(serde_json::json!({"kind":"phase_v3","phase":phase}));
        assert!(valid_ground_clock_physical(
            clocks[47]["phase"]["ground"]
                .as_object()
                .expect("phase ground"),
            0.5,
            166_800.0,
        ));
        v3_phase_fixture_with_clocks(&clocks)
    }

    fn v3_phase_fixture_with_clocks(clocks: &[serde_json::Value]) -> serde_json::Value {
        let daily_keys = [
            "frost_kg_m2",
            "sublimation_kg_m2",
            "condensation_kg_m2",
            "evaporation_kg_m2",
            "melt_kg_m2",
            "drainage_kg_m2",
            "drainage_enthalpy_j_m2",
            "phase_heat_j_m2",
            "mass_residual_kg_m2",
            "mass_scale_kg_m2",
            "frost_vapor_in_j_m2",
            "sublimation_vapor_out_j_m2",
            "condensation_vapor_in_j_m2",
            "evaporation_vapor_out_j_m2",
            "snow_sw_j_m2",
            "snow_lw_j_m2",
            "snow_sensible_j_m2",
            "litter_to_snow_j_m2",
            "snow_energy_residual_j_m2",
            "snow_energy_scale_j_m2",
        ];
        let mut daily = serde_json::Map::new();
        daily.insert("phase_clock_ids".into(),serde_json::json!([{"tile":0,"provider":0,"ordinal":47,"exact_start_seconds":84600,"exact_end_seconds":86400}]));
        for k in daily_keys {
            let value = match k {
                "condensation_kg_m2" => 0.3,
                "frost_kg_m2" | "melt_kg_m2" => 0.2,
                "drainage_kg_m2" => 0.5,
                "drainage_enthalpy_j_m2" => 166_800.0,
                "phase_heat_j_m2" => 66_720.0,
                "frost_vapor_in_j_m2" => 1.0,
                "condensation_vapor_in_j_m2" => 2.0,
                "snow_lw_j_m2" => 166_897.0,
                "mass_scale_kg_m2" => 4.4,
                "snow_energy_scale_j_m2" => 333_800.0,
                _ => 0.0,
            };
            daily.insert(k.into(), serde_json::json!(value));
        }
        let snow_residuals = serde_json::json!({"mass_kg_m2":0.0,"liquid_kg_m2":0.0,"ice_kg_m2":0.0,"energy_j_m2":0.0,"mass_scale_kg_m2":4.4,"liquid_scale_kg_m2":0.0,"ice_scale_kg_m2":4.4,"energy_scale_j_m2":333_800.0});
        let mut hourly = Vec::new();
        for hour in 0..24 {
            let first = &clocks[2 * hour]["cold"]
                .as_object()
                .unwrap_or_else(|| unreachable!())["ground"];
            let second = if hour == 23 {
                &clocks[47]["phase"]["ground"]
            } else {
                &clocks[2 * hour + 1]["cold"]["ground"]
            };
            let mut receipt = serde_json::json!({"hour_ordinal":hour,"interval_id":1,"receipt_id":format!("analytic-rain-{hour}"),"ledger": first["ledger"],"pre_state":first["pre_state"],"post_state":second["post_state"],"snow_contact_out_j_m2":0.0,"top_litter_debit_j_m2":0.0,"top_soil_credit_j_m2":0.0,"internal_owner_debits_j_m2":vec![0.0;9],"internal_receiver_credits_j_m2":vec![0.0;9],"soil_melt_kg_m2":vec![0.0;10],"soil_freeze_kg_m2":vec![0.0;10],"transport_soil_melt_kg_m2":vec![0.0;10],"transport_soil_freeze_kg_m2":vec![0.0;10],"edges":[]});
            if hour == 23 {
                receipt["post_state"] = second["post_state"].clone();
            }
            hourly.push(receipt);
        }
        let initial_state = clocks[0]["cold"]["ground"]["pre_state"].clone();
        let final_state = clocks[47]["phase"]["ground"]["post_state"].clone();
        let authoritative = serde_json::json!({"vapor_liquid_mass_in_kg_m2":0.0,"vapor_liquid_mass_out_kg_m2":0.0,"vapor_ice_mass_in_kg_m2":0.0,"vapor_ice_mass_out_kg_m2":0.0,"rain_mass_in_kg_m2":0.0,"floor_drain_mass_out_kg_m2":0.0,"liquid_energy_in_j_m2":0.0,"liquid_energy_out_j_m2":0.0,"ice_energy_in_j_m2":0.0,"ice_energy_out_j_m2":0.0,"rain_energy_in_j_m2":0.0,"floor_drain_energy_out_j_m2":0.0,"q_sw_j_m2":0.0,"q_lw_j_m2":0.0,"sensible_j_m2":0.0,"external_egress_energy_j_m2":0.0,"external_egress_mass_kg_m2":0.0,"external_ingress_energy_j_m2":0.0,"external_ingress_mass_kg_m2":0.0,"internal_credit_energy_j_m2":0.0,"internal_credit_mass_kg_m2":0.0,"internal_debit_energy_j_m2":0.0,"internal_debit_mass_kg_m2":0.0,"plant_export_energy_credit_j_m2":0.0,"plant_export_energy_debit_j_m2":0.0,"plant_export_mass_credit_kg_m2":0.0,"plant_export_mass_debit_kg_m2":0.0});
        let mut fixture = serde_json::json!({"sink_id":{"run_id":20_240_501},"binding":{"source_id":"source","provider_id":"provider","tile_id":"tile","area_id":"area"},"identity":{"utc_date":"2026-12-16","day_ordinal":0},"initial_state":initial_state,"final_state":final_state,"authoritative":authoritative,"diagnostics":{"hourly":hourly,"gross_melt_kg_m2":0.0,"gross_freeze_kg_m2":0.0,"vapor_energy_in_j_m2":0.0,"vapor_energy_out_j_m2":0.0},"residuals":{"mass_kg_m2":0.0,"liquid_kg_m2":0.0,"ice_kg_m2":0.0,"energy_j_m2":0.0,"mass_scale_kg_m2":1.0,"liquid_scale_kg_m2":1.0,"ice_scale_kg_m2":0.0,"energy_scale_j_m2":333_600.0},"cold_snow":{"clocks":clocks,"snow_residuals":snow_residuals,"combined_residuals":{"mass_kg_m2":0.0,"liquid_kg_m2":0.0,"ice_kg_m2":0.0,"energy_j_m2":0.0,"mass_scale_kg_m2":5.4,"liquid_scale_kg_m2":1.0,"ice_scale_kg_m2":4.4,"energy_scale_j_m2":667_400.0}},"phase_continuation":{"phase_clocks":[{"tile":0,"provider":0,"ordinal":47,"exact_start_seconds":84600,"exact_end_seconds":86400}],"daily":daily}});
        fixture["cold_snow"]["initial_snow"] = serde_json::Value::Null;
        fixture["diagnostics"]["wb14_partitions"] = serde_json::Value::Array((0..24).map(|hour_ordinal| serde_json::json!({"hour_ordinal":hour_ordinal,"ingress_kg_m2":0.0,"infiltration_kg_m2":0.0,"retention_kg_m2":0.0,"runoff_kg_m2":0.0,"ingress_j_m2":0.0,"infiltration_j_m2":0.0,"retention_j_m2":0.0,"runoff_j_m2":0.0})).collect());
        fixture["cold_snow"]["final_snow"] =
            fixture["cold_snow"]["clocks"][47]["phase"]["post_snow"].clone();
        fixture["cold_snow"]["initial_cover"] =
            fixture["cold_snow"]["clocks"][0]["cold"]["pre_cover"].clone();
        fixture["cold_snow"]["final_cover"] =
            fixture["cold_snow"]["clocks"][47]["phase"]["post_cover"].clone();
        fixture
    }

    #[test]
    fn v3_phase_clock_integrals_and_times_are_closed() {
        let valid = v3_phase_fixture();
        assert!(validate_v3_phase_body(&valid).is_ok());
        let mut daily_total = valid.clone();
        daily_total["phase_continuation"]["daily"]["melt_kg_m2"] = 0.3.into();
        assert!(validate_v3_phase_body(&daily_total).is_err());
        let mut all_clock_scale = valid.clone();
        all_clock_scale["cold_snow"]["snow_residuals"]["energy_scale_j_m2"] = 1.0.into();
        assert!(validate_v3_phase_body(&all_clock_scale).is_err());
        let mut missing = valid.clone();
        missing["cold_snow"]["clocks"][47]["phase"]
            .as_object_mut()
            .expect("phase")
            .remove("integrals");
        assert!(validate_v3_phase_body(&missing).is_err());
        let mut extra = valid.clone();
        extra["cold_snow"]["clocks"][47]["phase"]["extra"] = true.into();
        assert!(validate_v3_phase_body(&extra).is_err());
        let mut negative = valid.clone();
        negative["cold_snow"]["clocks"][47]["phase"]["integrals"]["melt_kg_m2"] = (-1.0).into();
        assert!(validate_v3_phase_body(&negative).is_err());
        let mut time = valid.clone();
        time["cold_snow"]["clocks"][47]["phase"]["remainder_elapsed_s"] = 1.0.into();
        assert!(validate_v3_phase_body(&time).is_err());
        let mut exact_end = valid.clone();
        let phase = &mut exact_end["cold_snow"]["clocks"][47]["phase"];
        phase["phase_onset_elapsed_s"] = 1800.0.into();
        phase["prefix_elapsed_s"] = 1800.0.into();
        phase["remainder_elapsed_s"] = 0.0.into();
        phase["integrals"]["drainage_kg_m2"] = 0.0.into();
        phase["integrals"]["drainage_enthalpy_j_m2"] = 0.0.into();
        phase["integrals"]["melt_kg_m2"] = 0.0.into();
        phase["integrals"]["phase_heat_j_m2"] = 0.0.into();
        phase["integrals"]["condensation_kg_m2"] = 0.0.into();
        phase["integrals"]["condensation_vapor_in_j_m2"] = 0.0.into();
        phase["integrals"]["snow_lw_j_m2"] = 99.0.into();
        phase["post_snow"]["mass_kg_m2"] = 2.2.into();
        phase["post_snow"]["thickness_m"] = 0.022.into();
        phase["age_history"]["history_receipts"]
            .as_array_mut()
            .expect("history")
            .pop();
        phase["litter_drainage"] = serde_json::Value::Null;
        phase["post_cover"]["prior_drainage_kg_m2"] = 0.0.into();
        phase["ground"]["post_state"]["litter"]["total_water_kg_m2"] = 0.0.into();
        phase["ground"]["post_state"]["litter"]["liquid_kg_m2"] = 0.0.into();
        phase["ground"]["post_state"]["litter"]["enthalpy_j_m2"] = 0.0.into();
        let final_snow = phase["post_snow"].clone();
        let final_cover = phase["post_cover"].clone();
        let _ = phase;
        exact_end["cold_snow"]["final_snow"] = final_snow;
        exact_end["cold_snow"]["final_cover"] = final_cover;
        exact_end["final_state"] =
            exact_end["cold_snow"]["clocks"][47]["phase"]["ground"]["post_state"].clone();
        exact_end["diagnostics"]["hourly"][23]["post_state"] = exact_end["final_state"].clone();
        exact_end["residuals"] = serde_json::json!({"mass_kg_m2":0.0,"liquid_kg_m2":0.0,"ice_kg_m2":0.0,"energy_j_m2":0.0,"mass_scale_kg_m2":0.0,"liquid_scale_kg_m2":0.0,"ice_scale_kg_m2":0.0,"energy_scale_j_m2":0.0});
        exact_end["cold_snow"]["combined_residuals"]["mass_scale_kg_m2"] = 4.4.into();
        exact_end["cold_snow"]["combined_residuals"]["liquid_scale_kg_m2"] = 0.0.into();
        exact_end["cold_snow"]["combined_residuals"]["ice_scale_kg_m2"] = 4.4.into();
        let daily = &mut exact_end["phase_continuation"]["daily"];
        daily["condensation_kg_m2"] = 0.0.into();
        daily["melt_kg_m2"] = 0.0.into();
        daily["drainage_kg_m2"] = 0.0.into();
        daily["drainage_enthalpy_j_m2"] = 0.0.into();
        daily["phase_heat_j_m2"] = 0.0.into();
        daily["condensation_vapor_in_j_m2"] = 0.0.into();
        daily["snow_lw_j_m2"] = 99.0.into();
        daily["mass_residual_kg_m2"] = ((2.2_f64 - 2.0) - 0.2).into();
        daily["mass_scale_kg_m2"] = 4.4.into();
        daily["snow_energy_scale_j_m2"] = 200.0.into();
        exact_end["cold_snow"]["snow_residuals"]["energy_scale_j_m2"] = 200.0.into();
        exact_end["cold_snow"]["combined_residuals"]["energy_scale_j_m2"] = 200.0.into();
        assert!(validate_v3_phase_body(&exact_end).is_ok());
        let mut exact_end_with_drain = exact_end;
        exact_end_with_drain["cold_snow"]["clocks"][47]["phase"]["integrals"]["drainage_kg_m2"] =
            0.1.into();
        exact_end_with_drain["cold_snow"]["clocks"][47]["phase"]["integrals"]["drainage_enthalpy_j_m2"] =
            33360.0.into();
        assert!(validate_v3_phase_body(&exact_end_with_drain).is_err());
    }

    #[test]
    fn v3_ground_clock_is_closed_cardinal_and_physical() {
        let valid = v3_phase_fixture();
        assert!(validate_v3_phase_body(&valid).is_ok());
        macro_rules! ground {
            ($value:expr) => {
                &mut $value["cold_snow"]["clocks"][47]["phase"]["ground"]
            };
        }
        let mut accepted = Vec::new();
        let mut reject = |label: &'static str, mutated: serde_json::Value| {
            if validate_v3_phase_body(&mutated).is_ok() {
                accepted.push(label);
            }
        };
        let mut missing = valid.clone();
        ground!(&mut missing)
            .as_object_mut()
            .expect("ground")
            .remove("ledger");
        reject("missing ground field", missing);

        let mut extra = valid.clone();
        ground!(&mut extra)["extra"] = 0.into();
        reject("extra ground field", extra);

        let mut wrong_soil_cardinality = valid.clone();
        ground!(&mut wrong_soil_cardinality)["pre_state"]["soil"]
            .as_array_mut()
            .expect("soil")
            .pop();
        reject("wrong soil cardinality", wrong_soil_cardinality);

        let mut wrong_face_cardinality = valid.clone();
        ground!(&mut wrong_face_cardinality)["internal_owner_debits_j_m2"]
            .as_array_mut()
            .expect("faces")
            .pop();
        reject("wrong internal face cardinality", wrong_face_cardinality);

        let mut wrong_phase_cardinality = valid.clone();
        ground!(&mut wrong_phase_cardinality)["soil_freeze_kg_m2"]
            .as_array_mut()
            .expect("phase vector")
            .pop();
        reject("wrong soil phase cardinality", wrong_phase_cardinality);

        let mut extra_layer_field = valid.clone();
        ground!(&mut extra_layer_field)["post_state"]["soil"][0]["extra"] = 0.into();
        reject("extra soil field", extra_layer_field);

        let mut negative_litter = valid.clone();
        ground!(&mut negative_litter)["pre_state"]["litter"]["liquid_kg_m2"] = (-1.0).into();
        reject("negative litter liquid", negative_litter);

        let mut invalid_temperature = valid.clone();
        ground!(&mut invalid_temperature)["post_state"]["soil"][0]["temperature_k"] = 0.0.into();
        reject("nonpositive soil temperature", invalid_temperature);

        let mut negative_phase = valid.clone();
        ground!(&mut negative_phase)["soil_melt_kg_m2"][0] = (-1.0).into();
        reject("negative soil melt", negative_phase);

        let mut compensated_litter_phase = valid.clone();
        ground!(&mut compensated_litter_phase)["ledger"]["litter_melt_kg_m2"] = (-1.0).into();
        ground!(&mut compensated_litter_phase)["ledger"]["litter_freeze_kg_m2"] = (-1.0).into();
        reject(
            "compensating negative litter melt/freeze",
            compensated_litter_phase,
        );

        let mut compensated_soil_phase = valid.clone();
        ground!(&mut compensated_soil_phase)["soil_melt_kg_m2"][0] = (-1.0).into();
        ground!(&mut compensated_soil_phase)["soil_freeze_kg_m2"][0] = (-1.0).into();
        reject(
            "compensating negative soil melt/freeze",
            compensated_soil_phase,
        );

        let mut wrong_sensible_sign = valid.clone();
        ground!(&mut wrong_sensible_sign)["ledger"]["sensible_j_m2"] = 1.0.into();
        ground!(&mut wrong_sensible_sign)["post_state"]["litter"]["enthalpy_j_m2"] =
            166_801.0.into();
        reject("outward sensible cannot be credited", wrong_sensible_sign);

        let mut invalid_ledger = valid.clone();
        ground!(&mut invalid_ledger)["ledger"]["rain_mass_in_kg_m2"] = (-1.0).into();
        reject("negative ledger ingress", invalid_ledger);

        let mut invalid_number = valid;
        ground!(&mut invalid_number)["top_soil_credit_j_m2"] = "not-a-number".into();
        reject("invalid paired top face", invalid_number);
        assert!(accepted.is_empty(), "accepted mutations: {accepted:?}");
    }

    #[test]
    fn v3_radiation_cover_and_endpoint_custody_are_closed_and_joined() {
        let valid = v3_phase_fixture();
        assert!(validate_v3_phase_body(&valid).is_ok());
        macro_rules! phase {
            ($value:expr) => {
                &mut $value["cold_snow"]["clocks"][47]["phase"]
            };
        }
        let mut accepted = Vec::new();
        let mut reject = |label: &'static str, mutated: serde_json::Value| {
            if validate_v3_phase_body(&mutated).is_ok() {
                accepted.push(label);
            }
        };

        let mut radiation_missing = valid.clone();
        phase!(&mut radiation_missing)["radiation"]
            .as_object_mut()
            .expect("radiation")
            .remove("clock_sw_w_m2");
        reject("missing radiation", radiation_missing);
        let mut radiation_extra = valid.clone();
        phase!(&mut radiation_extra)["radiation"]["opaque_response"] = true.into();
        reject("extra radiation", radiation_extra);
        let mut radiation_foreign_clock = valid.clone();
        phase!(&mut radiation_foreign_clock)["radiation"]["hour_start_epoch_s"] = 1800.into();
        reject("foreign radiation clock", radiation_foreign_clock);

        let mut cover_missing = valid.clone();
        phase!(&mut cover_missing)["pre_cover"]
            .as_object_mut()
            .expect("cover")
            .remove("next_clock");
        reject("missing cover cursor", cover_missing);
        let mut cover_extra = valid.clone();
        phase!(&mut cover_extra)["post_cover"]["extra"] = 0.into();
        reject("extra cover", cover_extra);
        let mut cover_foreign = valid.clone();
        phase!(&mut cover_foreign)["pre_cover"]["next_clock"]["provider"] = 1.into();
        reject("foreign pre-cover cursor", cover_foreign);
        let mut cover_bad_domain = valid.clone();
        phase!(&mut cover_bad_domain)["post_cover"]["fraction"] = 2.0.into();
        reject("cover fraction domain", cover_bad_domain);

        let mut endpoint_extra = valid.clone();
        phase!(&mut endpoint_extra)["endpoint_receipt"]["extra"] = 0.into();
        reject("extra endpoint field", endpoint_extra);
        let mut endpoint_foreign = valid.clone();
        phase!(&mut endpoint_foreign)["endpoint_receipt"]["clock_ordinal"] = 1.into();
        reject("foreign endpoint clock", endpoint_foreign);
        let mut endpoint_time = valid.clone();
        phase!(&mut endpoint_time)["endpoint_receipt"]["end_epoch_s"] = 3600.into();
        reject("foreign endpoint end", endpoint_time);
        let mut endpoint_foreign_run = valid.clone();
        phase!(&mut endpoint_foreign_run)["endpoint_receipt"]["run_id"] = 7.into();
        reject("foreign endpoint run", endpoint_foreign_run);
        let mut endpoint_foreign_tile = valid.clone();
        phase!(&mut endpoint_foreign_tile)["endpoint_receipt"]["tile_id"] = "other".into();
        reject("foreign endpoint tile", endpoint_foreign_tile);
        let mut endpoint_zero_domain = valid;
        phase!(&mut endpoint_zero_domain)["endpoint_receipt"]["enthalpy_j_m2"] = 1.0.into();
        reject("zero receipt enthalpy", endpoint_zero_domain);
        assert!(accepted.is_empty(), "accepted mutations: {accepted:?}");
    }

    #[test]
    fn v3_mixed_cold_clocks_are_closed_ordered_and_bare() {
        let valid = v3_phase_fixture();
        assert!(validate_v3_phase_body(&valid).is_ok());
        macro_rules! cold {
            ($value:expr, $index:expr) => {
                &mut $value["cold_snow"]["clocks"][$index]["cold"]
            };
        }
        let mut accepted = Vec::new();
        let mut reject = |label: &'static str, mutated: serde_json::Value| {
            if validate_v3_phase_body(&mutated).is_ok() {
                accepted.push(label);
            }
        };
        let mut missing = valid.clone();
        cold!(&mut missing, 1)
            .as_object_mut()
            .expect("cold")
            .remove("ground");
        reject("missing cold field", missing);
        let mut extra = valid.clone();
        cold!(&mut extra, 1)["extra"] = 0.into();
        reject("extra cold field", extra);
        let mut crossed_identity = valid.clone();
        cold!(&mut crossed_identity, 1)["identity"]["ordinal"] = 2.into();
        reject("crossed ordinal", crossed_identity);
        let mut reordered = valid.clone();
        reordered["cold_snow"]["clocks"]
            .as_array_mut()
            .expect("clocks")
            .swap(1, 2);
        reject("reordered cold clocks", reordered);
        let mut bad_bare = valid.clone();
        cold!(&mut bad_bare, 1)["pre_snow"] = serde_json::json!({"mass_kg_m2":0.0,"enthalpy_j_m2":0.0,"temperature_k":273.15,"thickness_m":0.0,"density_kg_m3":0.0,"age_days":0.0});
        reject("invalid non-null bare state", bad_bare);
        let mut contact = valid;
        cold!(&mut contact, 1)["snow"]["contact_in_j_m2"] = 1.0.into();
        reject("unpaired cold contact", contact);
        let mut discontinuous_snow = v3_phase_fixture();
        discontinuous_snow["cold_snow"]["clocks"][47]["phase"]["pre_snow"]["enthalpy_j_m2"] =
            (-99.0).into();
        reject("snow discontinuity", discontinuous_snow);
        let mut discontinuous_cover = v3_phase_fixture();
        discontinuous_cover["cold_snow"]["clocks"][47]["phase"]["pre_cover"]["fraction"] =
            0.4.into();
        reject("cover discontinuity", discontinuous_cover);
        let mut cold_cover_extra = v3_phase_fixture();
        cold!(&mut cold_cover_extra, 1)["pre_cover"]["extra"] = 1.into();
        reject("cold cover extra", cold_cover_extra);
        let mut cold_cursor_foreign = v3_phase_fixture();
        cold!(&mut cold_cursor_foreign, 1)["pre_cover"]["next_clock"]["provider"] = 1.into();
        reject("cold foreign cursor", cold_cursor_foreign);
        let mut cold_endpoint_foreign = v3_phase_fixture();
        cold!(&mut cold_endpoint_foreign, 46)["endpoint_receipt"]["clock_ordinal"] = 45.into();
        reject("cold foreign receipt", cold_endpoint_foreign);
        for (label, field, value) in [
            (
                "cold radiation array",
                "hourly_sw_w_m2",
                serde_json::json!([0.0, -1.0, 0.0, 0.0]),
            ),
            (
                "cold radiation calendar",
                "utc_day_of_year",
                serde_json::json!(0),
            ),
            (
                "cold radiation raw hash",
                "raw_basis_sha256",
                serde_json::json!("bad"),
            ),
            (
                "cold radiation fraction",
                "carried_fraction",
                serde_json::json!(2.0),
            ),
            (
                "cold radiation hour",
                "hour_start_epoch_s",
                serde_json::json!(1800),
            ),
        ] {
            let mut invalid = v3_phase_fixture();
            cold!(&mut invalid, 1)["radiation"] =
                invalid["cold_snow"]["clocks"][47]["phase"]["radiation"].clone();
            cold!(&mut invalid, 1)["radiation"][field] = value;
            reject(label, invalid);
        }
        assert!(accepted.is_empty(), "accepted mutations: {accepted:?}");
    }

    #[test]
    fn duplicate_free_json_rejects_nested_duplicate_and_accepts_reordered_header() {
        assert!(
            duplicate_free_json(
                br#"{"schema":"x","cold_snow":{"integrals":{"melt_kg_m2":0,"melt_kg_m2":1}}}"#
            )
            .is_err()
        );
        assert!(
            duplicate_free_json(br#"{"version":3,"schema":"openwepp.native-daily-sink"}"#).is_ok()
        );
    }

    #[test]
    fn v3_phase_history_and_receipt_identity_mutations_reject() {
        let valid = v3_phase_fixture();
        assert!(validate_v3_phase_body(&valid).is_ok());
        let mut accepted = Vec::new();
        let mut reject = |label: &'static str, mutated: serde_json::Value| {
            if validate_v3_phase_body(&mutated).is_ok() {
                accepted.push(label);
            }
        };

        let mut foreign_run = valid.clone();
        foreign_run["cold_snow"]["clocks"][47]["phase"]["age_history"]["history_receipts"][0]["run_id"] =
            99.into();
        reject("foreign run", foreign_run);
        let mut foreign_provider = valid.clone();
        foreign_provider["cold_snow"]["clocks"][47]["phase"]["age_history"]["history_receipts"]
            [0]["provider"] = 7.into();
        reject("foreign provider", foreign_provider);
        let mut foreign_clock = valid.clone();
        foreign_clock["cold_snow"]["clocks"][47]["phase"]["age_history"]["history_receipts"][0]["clock_ordinal"] =
            1.into();
        reject("foreign clock", foreign_clock);
        let mut reversed = valid.clone();
        reversed["cold_snow"]["clocks"][47]["phase"]["age_history"]["history_receipts"] = serde_json::json!([
            {"kind":"condensation","run_id":20_240_501,"tile":0,"provider":0,"clock_ordinal":0,"mass_kg_m2":0.3,"receipt_id":"phase-history:20240501:0:0:0:condensation"},
            {"kind":"frost","run_id":20_240_501,"tile":0,"provider":0,"clock_ordinal":0,"mass_kg_m2":0.2,"receipt_id":"phase-history:20240501:0:0:0:frost"}
        ]);
        reject("reversed history", reversed);
        let mut duplicate_kind = valid.clone();
        duplicate_kind["cold_snow"]["clocks"][47]["phase"]["age_history"]["history_receipts"][1]
            ["kind"] = "frost".into();
        reject("duplicate kind", duplicate_kind);
        let mut omitted = valid.clone();
        omitted["cold_snow"]["clocks"][47]["phase"]["age_history"]["history_receipts"]
            .as_array_mut()
            .expect("receipts")
            .remove(0);
        reject("omitted receipt", omitted);
        let mut wrong_mass = valid.clone();
        wrong_mass["cold_snow"]["clocks"][47]["phase"]["age_history"]["history_receipts"][0]["mass_kg_m2"] =
            0.9.into();
        reject("wrong receipt mass", wrong_mass);
        for (field, value) in [("mass_kg_m2", 0.2), ("enthalpy_j_m2", 1.0)] {
            let mut wrong_drainage = valid.clone();
            wrong_drainage["cold_snow"]["clocks"][47]["phase"]["litter_drainage"][field] =
                value.into();
            reject(field, wrong_drainage);
        }
        let mut wrong_receiver = valid.clone();
        wrong_receiver["cold_snow"]["clocks"][47]["phase"]["litter_drainage"]["receiver_id"] =
            "ground".into();
        reject("wrong receiver", wrong_receiver);
        let mut null_drainage = valid.clone();
        null_drainage["cold_snow"]["clocks"][47]["phase"]["litter_drainage"] =
            serde_json::Value::Null;
        reject("null drainage", null_drainage);
        let mut crossed_ids = valid;
        crossed_ids["phase_continuation"]["daily"]["phase_clock_ids"][0]["ordinal"] = 1.into();
        reject("crossed clock ids", crossed_ids);
        assert!(accepted.is_empty(), "accepted mutations: {accepted:?}");
    }

    #[test]
    fn v3_raw_ground_rejects_hourly_vapor_and_wb14_aliases() {
        let valid = v3_phase_fixture();
        let mut vapor = valid.clone();
        vapor["diagnostics"]["hourly"][0]["ledger"]["vapor_energy_in_j_m2"] = 1.0.into();
        vapor["diagnostics"]["vapor_energy_in_j_m2"] = 1.0.into();
        assert!(validate_v3_phase_body(&vapor).is_err());
        let mut partition = valid;
        partition["diagnostics"]["wb14_partitions"][0]["ingress_kg_m2"] = 0.1.into();
        assert!(validate_v3_phase_body(&partition).is_err());
    }

    #[test]
    fn v3_raw_ground_rejects_internal_edge_and_bridge_aliases() {
        let valid = v3_phase_fixture();
        let mut edge_alias = valid.clone();
        edge_alias["diagnostics"]["hourly"][0]["edges"] = serde_json::json!([{
            "kind":"internal","mass_kg_m2":0.25,"enthalpy_j_m2":2.0,
            "donor_debit_mass_kg_m2":0.25,"donor_debit_enthalpy_j_m2":2.0,
            "receiver_credit_mass_kg_m2":0.24,"receiver_credit_enthalpy_j_m2":2.0,
            "donor_layer":0,"receiver_layer":1,"donor_lineage":"d","receiver_lineage":"r","source":"Percolation"
        }]);
        assert!(validate_v3_phase_body(&edge_alias).is_err());
        let mut detached = valid;
        detached["diagnostics"]["hourly"][0]["post_state"]["soil"][0]["enthalpy_j_m2"] = 0.1.into();
        assert!(validate_v3_phase_body(&detached).is_err());
    }

    #[test]
    fn v3_raw_ground_plant_export_fixture_closes_tagged_egress_shape() {
        let valid: serde_json::Value = serde_json::from_slice(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261217-native-phase-publication-001/artifacts/hydraulic-positive-fixture/plant-export.json"
        )))
        .expect("independent plant export fixture JSON");
        assert!(validate_v3_phase_body(&valid).is_ok());
        let edge = "/diagnostics/hourly/23/edges/0";
        let reject = |field: &str, value: serde_json::Value| {
            let mut mutated = valid.clone();
            *mutated.pointer_mut(field).expect("plant edge field") = value;
            assert!(validate_v3_phase_body(&mutated).is_err(), "{field}");
        };
        reject(
            "/diagnostics/hourly/23/edges/0/donor_debit_mass_kg_m2",
            0.24.into(),
        );
        reject(
            "/diagnostics/hourly/23/edges/0/receiver_credit_mass_kg_m2",
            0.0.into(),
        );
        reject(
            "/diagnostics/hourly/23/edges/0/donor_lineage",
            "soil-layer:1".into(),
        );
        reject(
            "/diagnostics/hourly/23/edges/0/receiver_credit_enthalpy_j_m2",
            0.0.into(),
        );
        reject("/diagnostics/hourly/23/edges/0/mass_kg_m2", 0.24.into());
        let mut missing = valid.clone();
        missing
            .pointer_mut(edge)
            .expect("plant edge")
            .as_object_mut()
            .expect("edge")
            .remove("sink");
        assert!(validate_v3_phase_body(&missing).is_err());
        let mut extra = valid;
        extra.pointer_mut(edge).expect("plant edge")["unexpected"] = true.into();
        assert!(validate_v3_phase_body(&extra).is_err());
    }

    #[test]
    fn v3_owner_energy_scale_keeps_mixed_sign_owners_on_one_canonical_rhs() {
        // Analytic scale discriminator, deliberately not a physical trajectory.
        let state = serde_json::json!({
            "litter":{"enthalpy_j_m2":-3.0},
            "soil":[
                {"enthalpy_j_m2":-11.0},
                {"enthalpy_j_m2":7.0}
            ]
        });
        let (litter, soil) = v3_energy_owner_scale(&state).expect("finite owners");
        let canonical_one_rhs = litter + soil;
        let wrong_endpoint_regrouping = (-3.0_f64 - 11.0 + 7.0).abs();
        assert_eq!(canonical_one_rhs.to_bits(), 21.0_f64.to_bits());
        assert_eq!(wrong_endpoint_regrouping.to_bits(), 7.0_f64.to_bits());
        assert_ne!(
            canonical_one_rhs.to_bits(),
            wrong_endpoint_regrouping.to_bits()
        );
    }

    #[test]
    fn v3_endpoint_energy_scale_keeps_owner_endpoints_on_one_rhs() {
        let canonical = v3_endpoint_energy_scale(0.0, (1e16, 0.0), (1.0, 1.0), 0.0);
        let wrong_endpoint_regrouping = 1e16_f64 + (0.0 + 1.0 + 1.0);
        assert_eq!(canonical.to_bits(), 1e16_f64.to_bits());
        assert_eq!(
            wrong_endpoint_regrouping.to_bits(),
            10_000_000_000_000_002.0_f64.to_bits()
        );
    }

    #[test]
    fn v3_gross_phase_total_groups_nonnegative_soil_before_litter() {
        let canonical = v3_gross_phase_total(1e16, &[1.0, 1.0], &[0.0]).expect("nonnegative");
        let flat = 1e16_f64 + 1.0 + 1.0 + 0.0;
        assert_eq!(canonical.to_bits(), 10_000_000_000_000_002.0_f64.to_bits());
        assert_eq!(flat.to_bits(), 1e16_f64.to_bits());
    }

    #[test]
    fn v3_wb14_partition_uses_uncancelled_three_term_ingress_scale() {
        assert!(v3_wb14_partition_is_closed(1.0, 0.6, 0.4, 10.0, 11.0, 1e-9));
        let ingress = 1.0_f64;
        let infiltration = 1.0_f64 - 1e-5;
        let retention = 0.0_f64;
        let runoff = 1e12_f64;
        let drain = ingress + runoff;
        let old_combined_bound =
            ((ingress - infiltration - retention) + (drain - ingress - runoff)).abs()
                <= 1e-9
                    + 1e-8
                        * (ingress.abs()
                            + infiltration.abs()
                            + retention.abs()
                            + runoff.abs()
                            + drain.abs());
        assert!(old_combined_bound, "historical combined bound admits drift");
        assert!(!v3_wb14_partition_is_closed(
            ingress,
            infiltration,
            retention,
            runoff,
            drain,
            1e-9,
        ));
    }

    #[test]
    fn v3_two_clock_receipt_pairing_does_not_regroup_two_layer_melt_freeze_terms() {
        // Analytic binary64 discriminator for the renderer's two-clock M/F pair.
        let layer_melt = 1e16;
        let layer_freeze = -1e16;
        let carried_phase = 1.0;
        let canonical = v3_two_clock_receipt_sum(layer_melt, layer_freeze) + carried_phase;
        let regrouped = layer_melt + v3_two_clock_receipt_sum(layer_freeze, carried_phase);
        assert_eq!(canonical.to_bits(), 1.0_f64.to_bits());
        assert_eq!(regrouped.to_bits(), 0.0_f64.to_bits());
        assert_ne!(canonical.to_bits(), regrouped.to_bits());
    }

    #[test]
    fn v3_raw_ground_admits_independent_internal_transfer_melt_fixture() {
        let valid: serde_json::Value = serde_json::from_slice(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/work-packages/20261217-native-phase-publication-001/artifacts/hydraulic-positive-fixture/internal-transfer-melt.json"))).expect("analytic fixture JSON");
        assert!(validate_v3_phase_body(&valid).is_ok());
        let mut one_ulp_scale = valid.clone();
        let scale = one_ulp_scale["residuals"]["liquid_scale_kg_m2"]
            .as_f64()
            .expect("fixture liquid scale");
        one_ulp_scale["residuals"]["liquid_scale_kg_m2"] =
            f64::from_bits(scale.to_bits() + 1).into();
        assert!(validate_v3_phase_body(&one_ulp_scale).is_err());
        let mut energy_ulp_scale = valid.clone();
        let scale = energy_ulp_scale["residuals"]["energy_scale_j_m2"]
            .as_f64()
            .expect("fixture energy scale");
        energy_ulp_scale["residuals"]["energy_scale_j_m2"] =
            f64::from_bits(scale.to_bits() + 1).into();
        assert!(validate_v3_phase_body(&energy_ulp_scale).is_err());
        let mut bridge = valid.clone();
        bridge["diagnostics"]["hourly"][23]["post_state"]["soil"][1]["liquid_kg_m2"] = 1.21.into();
        assert!(validate_v3_phase_body(&bridge).is_err());
        let mut gross = valid.clone();
        gross["diagnostics"]["hourly"][23]["edges"][0]["receiver_credit_mass_kg_m2"] = 0.24.into();
        assert!(validate_v3_phase_body(&gross).is_err());
        let mut footer = valid;
        footer["residuals"]["energy_j_m2"] = 0.1.into();
        footer["cold_snow"]["combined_residuals"]["energy_j_m2"] = 0.1.into();
        assert!(validate_v3_phase_body(&footer).is_err());
    }
}
