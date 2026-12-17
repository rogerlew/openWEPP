//! One-day, create-only publication for supplied-native daily sinks.
//!
//! This module deliberately has no executor dependency: the caller owns the
//! private candidate and may install it only after this function succeeds.

use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use sha2::{Digest, Sha256};

const SCHEMA: &str = "openwepp-native-day-manifest-v1";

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
struct SinkHeader {
    schema: String,
    version: u64,
    run_id: u64,
    lane_id: u64,
    day_ordinal: u64,
    day_interval_id: u64,
    utc_date: String,
    has_cold_snow: bool,
}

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
                        | "plant_free" => {
                            let _: de::IgnoredAny = map.next_value()?;
                        }
                        "cold_snow" => {
                            if cold_snow.is_some() {
                                return Err(de::Error::duplicate_field("cold_snow"));
                            }
                            let _: ColdSnowHeader = map.next_value()?;
                            cold_snow = Some(());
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
                })
            }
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
        ];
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
    publish_native_day_unix(request)
}

#[cfg(unix)]
fn publish_native_day_unix(
    request: &NativeDayPublication<'_>,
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
        (PathState::Missing, _) | (_, PathState::Missing) => Err(
            NativeDayPublicationError::Existing("orphaned result/manifest pair"),
        ),
        _ => Err(NativeDayPublicationError::Existing(
            "nonregular result/manifest target",
        )),
    }
}

#[cfg(unix)]
fn publish_new(
    request: &NativeDayPublication<'_>,
    result: &Path,
    manifest: &Path,
) -> Result<(), NativeDayPublicationError> {
    let manifest_bytes = manifest_bytes(request)?;
    let staged_result = stage_bytes(result, request.sink_bytes)?;
    let staged_manifest = match stage_bytes(manifest, &manifest_bytes) {
        Ok(path) => path,
        Err(error) => {
            return combine_cleanup(error, remove_owned_file(&staged_result));
        }
    };
    let mut made_result = false;
    let mut made_manifest = false;
    let outcome = (|| {
        create_link(&staged_result.path, result)?;
        made_result = true;
        #[cfg(test)]
        if test_manifest_publication_failure()
            || (request.day_ordinal > 0 && test_day_two_manifest_publication_failure())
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
fn validate_sink_header(
    request: &NativeDayPublication<'_>,
) -> Result<(), NativeDayPublicationError> {
    let sink: SinkHeader = serde_json::from_slice(request.sink_bytes)
        .map_err(|_| NativeDayPublicationError::InvalidRequest("sink JSON grammar"))?;
    if sink.schema != "openwepp.native-daily-sink"
        || !matches!(sink.version, 1 | 2)
        || (sink.version == 1 && sink.has_cold_snow)
        || (sink.version == 2 && !sink.has_cold_snow)
        || sink.run_id != request.run_id
        || sink.lane_id != 0
        || sink.day_ordinal != request.day_ordinal
        || sink.day_interval_id != request.day_interval_id
        || sink.utc_date != request.utc_date
    {
        return Err(NativeDayPublicationError::InvalidRequest("sink identity"));
    }
    if sink.version == 2 {
        let value: serde_json::Value = serde_json::from_slice(request.sink_bytes)
            .map_err(|_| NativeDayPublicationError::InvalidRequest("sink JSON grammar"))?;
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
        ];
        if top.len() != V2_TOP.len() || V2_TOP.iter().any(|key| !top.contains_key(*key)) {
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
    Ok(())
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
    if test_final_manifest_stage_failure() {
        return Err(NativeDayPublicationError::Conflict(
            "injected final-manifest staging failure",
        ));
    }
    let staged = stage_bytes_with_prefix(final_path, bytes, ".native-final")?;
    #[cfg(test)]
    if test_final_manifest_install_failure() {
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
fn read_regular(path: &Path) -> Result<Vec<u8>, NativeDayPublicationError> {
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
fn stage_bytes(final_path: &Path, bytes: &[u8]) -> Result<StagedFile, NativeDayPublicationError> {
    stage_bytes_with_prefix(final_path, bytes, ".native-day")
}
#[cfg(unix)]
fn stage_bytes_with_prefix(
    final_path: &Path,
    bytes: &[u8],
    prefix: &str,
) -> Result<StagedFile, NativeDayPublicationError> {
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
                if let Err(source) = file.write_all(bytes).and_then(|()| file.sync_all()) {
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
    static FAIL_DAY_TWO_MANIFEST_PUBLICATION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
#[cfg(test)]
pub(crate) fn set_test_final_manifest_failure(stage: bool, install: bool) {
    FAIL_FINAL_MANIFEST_STAGE.with(|value| value.set(stage));
    FAIL_FINAL_MANIFEST_INSTALL.with(|value| value.set(install));
}
#[cfg(test)]
pub(crate) fn set_test_day_manifest_publication_failure(enabled: bool) {
    FAIL_DAY_TWO_MANIFEST_PUBLICATION.with(|value| value.set(enabled));
}
#[cfg(test)]
fn test_final_manifest_stage_failure() -> bool {
    FAIL_FINAL_MANIFEST_STAGE.with(std::cell::Cell::get)
}
#[cfg(test)]
fn test_final_manifest_install_failure() -> bool {
    FAIL_FINAL_MANIFEST_INSTALL.with(std::cell::Cell::get)
}
#[cfg(test)]
fn test_manifest_publication_failure() -> bool {
    FAIL_MANIFEST_PUBLICATION.with(std::cell::Cell::get)
}
#[cfg(test)]
fn test_day_two_manifest_publication_failure() -> bool {
    FAIL_DAY_TWO_MANIFEST_PUBLICATION.with(std::cell::Cell::get)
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
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static ROOT_ID: AtomicUsize = AtomicUsize::new(0);

    const SINK_ONE: &[u8] = br#"{"schema":"openwepp.native-daily-sink","version":1,"sink_id":{"run_id":42,"lane_id":0,"day_ordinal":7,"day_interval_id":8},"identity":{"utc_date":"2026-12-16"},"binding":null}"#;
    const SINK_TWO: &[u8] = br#"{"schema":"openwepp.native-daily-sink","version":1,"sink_id":{"run_id":42,"lane_id":0,"day_ordinal":7,"day_interval_id":8},"identity":{"utc_date":"2026-12-16"},"binding":"different"}"#;
    const SINK_NEXT: &[u8] = br#"{"schema":"openwepp.native-daily-sink","version":1,"sink_id":{"run_id":42,"lane_id":0,"day_ordinal":8,"day_interval_id":9},"identity":{"utc_date":"2026-12-16"},"binding":null}"#;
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
        }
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
    fn v2_sink_closed_grammar_rejects_malformed_variants_before_filesystem_mutation() {
        let valid = v2_sink();
        validate_sink_header(&request(Path::new("unused"), &valid)).expect("valid V2 header");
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
}
