//! Ordinary supplied-native runfile selection, preflight, execution and sink publication.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use openwepp_hillslope_orchestrator::{
    DirectExecutorMode, DirectFrameExecutor, DirectSuppliedNativeV2RestartContext,
    DirectSuppliedNativeV2RestoreInputs, DirectSuppliedNativeV3RestartContext,
    DirectSuppliedNativeV3RestoreInputs, supplied_native_contract::DirectGenericColdRunInput,
};
use serde::{Deserialize, Serialize};

use crate::api::{HillslopeRunReport, HillslopeRunRequest};
use crate::constants::HILLSLOPE_RUNFILE_SCHEMA_ID;
use crate::errors::HillslopeCliError;
use crate::release::write_release_sidecar_for_binary;
use crate::role::BinaryRole;
use crate::shared::{
    git_source_commit_or_unknown, sha256_bytes_hex, sha256_file_hex, utc_now_rfc3339,
};

use super::supplied_native::{self, SuppliedNativeGroundRunV1};
use super::supplied_native_publication::{
    AtomicCreateOnly, NativeDayPublication, NativeDayV2Source, atomic_create_only,
    authenticated_v4_checkpoint_witness, authenticated_v5_checkpoint_witness,
    authenticated_v6_checkpoint_witness, authenticated_v7_checkpoint_witness,
    preview_native_day_manifest, publish_native_day, read_regular,
    recover_authenticated_native_day,
};

const NATIVE_KEY: &str = "supplied_native_ground_v1";
const NATIVE_V2_KEY: &str = "supplied_native_ground_v2";
const NATIVE_V3_KEY: &str = "supplied_native_ground_v3";
const NATIVE_V4_KEY: &str = "supplied_native_ground_v4";
const NATIVE_WATERSHED_EROSION_HANDOFF_KEY: &str = "native_watershed_erosion_handoff";
const NATIVE_WATERSHED_RECEIVER_PROFILE_KEY: &str = "native_watershed_receiver_profile";

struct NativeRunfile {
    run_name: String,
    supplied_pointer: String,
    supplied_path: PathBuf,
    native_daily: PathBuf,
    watershed_erosion_handoff: Option<PathBuf>,
    watershed_receiver_profile: Option<PathBuf>,
    watershed_receiver_profile_uri: Option<String>,
    native_hbp: Option<PathBuf>,
}

/// Opt-in source custody only; it deliberately does not widen the closed V4
/// supplied-native wire document.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeWatershedErosionHandoffV1 {
    schema: String,
    version: u8,
    supplied_v4_sha256: String,
    hillslope_id: u32,
    lanes: [NativeWatershedErosionLaneV1; 2],
    #[serde(skip)]
    descriptor_path: PathBuf,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeWatershedErosionLaneV1 {
    binding: supplied_native::Binding,
    soil_path: String,
    soil_sha256: String,
    slope_path: String,
    slope_sha256: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeFinalManifest {
    schema: String,
    engine: String,
    binary_path: String,
    binary_sha256: String,
    binary_sidecar_path: String,
    binary_sidecar_sha256: String,
    source_commit: String,
    invoked_utc: String,
    argv: Vec<String>,
    run_dir: String,
    run_file: String,
    input_checksums: BTreeMap<String, String>,
    output_checksums: BTreeMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuppliedNativeRestartMarker {
    schema: String,
    checkpoint_sha256: String,
    context: RestartContextWire,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuppliedNativeRestartTransaction {
    schema: String,
    checkpoint_sha256: String,
    sink_sha256: String,
    manifest_sha256: String,
    context: RestartContextWire,
}

/// One self-contained pre-visibility custody object.  It is created before
/// any checkpoint/stage component so abrupt loss cannot leave unrecoverable
/// partial restart debris.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuppliedNativeRestartEnvelope {
    schema: String,
    checkpoint: Vec<u8>,
    sink: Vec<u8>,
    manifest: Vec<u8>,
    transaction: SuppliedNativeRestartTransaction,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// V4 is a closed wrapper around the unchanged native-midnight V3 codec.
/// It differs only in its public committed V6 daily grammar.
struct SuppliedNativeV4Checkpoint {
    schema: String,
    version: u8,
    binding: supplied_native::Binding,
    runfile_sha256: String,
    supplied_json_sha256: String,
    management_sha256: String,
    sidecar_sha256: String,
    hydraulics: supplied_native::Hydraulics,
    committed_day: supplied_native::DayIdentity,
    native_midnight_bytes: Vec<u8>,
    committed_daily: serde_json::Value,
    published: Vec<SuppliedNativeV3PublishedDay>,
    next_day_seed: serde_json::Value,
    committed: bool,
}

/// Closed connected-native custody wrapper.  The opaque lane bytes remain the
/// shared V3 midnight codec; V5 only binds the two-lane transaction around it.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuppliedNativeV5Checkpoint {
    schema: String,
    version: u8,
    runfile_sha256: String,
    supplied_json_sha256: String,
    topology: supplied_native::SuppliedNativeTopologyV4,
    lanes: [SuppliedNativeV5CheckpointLane; 2],
    committed_pair: Vec<u8>,
    committed_pair_sha256: String,
    committed_day: supplied_native::DayIdentity,
    pending_transfer: [(); 0],
    committed: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuppliedNativeV5CheckpointLane {
    binding: supplied_native::Binding,
    hydraulics: supplied_native::Hydraulics,
    management_sha256: String,
    sidecar_sha256: String,
    native_midnight_bytes: Vec<u8>,
}

/// Lossless, checkpoint-only Wave-1 carry.  Scientific floats are persisted
/// as their IEEE bits so the JSON boundary cannot round a committed carry.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeWave1CarryWire {
    rfcum_bits: u64,
    daydis_bits: u64,
    ifrost: u8,
    rill_width_bits: u64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuppliedNativeWave1CompositeCheckpoint {
    schema: String,
    version: u8,
    hydraulic_v5: Vec<u8>,
    hydraulic_v5_sha256: String,
    carries: [NativeWave1CarryWire; 2],
    erosion_day: Vec<u8>,
    erosion_day_sha256: String,
    hbp_prefix: Vec<u8>,
    hbp_prefix_sha256: String,
    created_utc: String,
    committed: bool,
    pending_transfer: [(); 0],
}

/// Private, recoverable custody for the final native transaction.  This is
/// deliberately not a V5 checkpoint: final publication has no successor
/// hydraulic state to manufacture.  The bytes are retained exactly so a
/// later repair can publish only authenticated objects without rerunning a
/// solver.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuppliedNativeWave1TerminalCapsule {
    schema: String,
    version: u8,
    runfile_sha256: String,
    supplied_sha256: String,
    created_utc: String,
    final_pair: Vec<u8>,
    final_pair_sha256: String,
    final_erosion: Vec<u8>,
    final_erosion_sha256: String,
    native_hbp: Vec<u8>,
    native_hbp_sha256: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuppliedNativeWave1TerminalMarker {
    schema: String,
    version: u8,
    capsule_sha256: String,
}

fn native_wave1_carry_wire(
    value: openwepp_hillslope_orchestrator::DirectErosionRuntimeCarry,
) -> NativeWave1CarryWire {
    NativeWave1CarryWire {
        rfcum_bits: value.consolidation.rfcum_m.to_bits(),
        daydis_bits: value.consolidation.daydis.to_bits(),
        ifrost: value.ifrost.0,
        rill_width_bits: value.rill_width_m.to_bits(),
    }
}

fn native_wave1_carry_from_wire(
    value: &NativeWave1CarryWire,
) -> Result<openwepp_hillslope_orchestrator::DirectErosionRuntimeCarry, HillslopeCliError> {
    let rfcum_m = f64::from_bits(value.rfcum_bits);
    let daydis = f64::from_bits(value.daydis_bits);
    let rill_width_m = f64::from_bits(value.rill_width_bits);
    if !rfcum_m.is_finite()
        || !daydis.is_finite()
        || !rill_width_m.is_finite()
        || rfcum_m < 0.0
        || daydis < 0.0
        || rill_width_m < 0.0
        || value.ifrost > 2
    {
        return Err(admission("supplied_native_v4.composite.carry"));
    }
    Ok(openwepp_hillslope_orchestrator::DirectErosionRuntimeCarry {
        consolidation: openwepp_hillslope_orchestrator::DirectErosionConsolidationCarry {
            rfcum_m,
            daydis,
        },
        ifrost: openwepp_hillslope_orchestrator::ErosionIfrostCarry(value.ifrost),
        rill_width_m,
    })
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuppliedNativeV3PublishedDay {
    identity: supplied_native::DayIdentity,
    sink_sha256: String,
    manifest_sha256: String,
}

/// V3 retains its externally supplied NP24 wrapper exactly as-is.  This
/// separate envelope is solely the pre-visibility custody record for that
/// wrapper and the immutable day pair it authenticates.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuppliedNativeV3RestartTransaction {
    schema: String,
    checkpoint_sha256: String,
    sink_sha256: String,
    manifest_sha256: String,
    context: RestartContextV3Wire,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuppliedNativeV3RestartEnvelope {
    schema: String,
    checkpoint: Vec<u8>,
    sink: Vec<u8>,
    manifest: Vec<u8>,
    transaction: SuppliedNativeV3RestartTransaction,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuppliedNativeV3RestartMarker {
    schema: String,
    checkpoint_sha256: String,
    context: RestartContextV3Wire,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RestartContextV3Wire {
    runfile_sha256: String,
    supplied_sha256: String,
    management_sha256: String,
    sidecar_sha256: String,
    committed_day_ordinal: u64,
    committed_day_interval_id: u64,
    committed_sink_sha256: String,
    committed_day_manifest_sha256: String,
}

impl From<&DirectSuppliedNativeV3RestartContext> for RestartContextV3Wire {
    fn from(value: &DirectSuppliedNativeV3RestartContext) -> Self {
        Self {
            runfile_sha256: value.runfile_sha256.clone(),
            supplied_sha256: value.supplied_sha256.clone(),
            management_sha256: value.management_sha256.clone(),
            sidecar_sha256: value.sidecar_sha256.clone(),
            committed_day_ordinal: value.committed_day_ordinal,
            committed_day_interval_id: value.committed_day_interval_id,
            committed_sink_sha256: value.committed_sink_sha256.clone(),
            committed_day_manifest_sha256: value.committed_day_manifest_sha256.clone(),
        }
    }
}

impl From<RestartContextV3Wire> for DirectSuppliedNativeV3RestartContext {
    fn from(value: RestartContextV3Wire) -> Self {
        Self {
            runfile_sha256: value.runfile_sha256,
            supplied_sha256: value.supplied_sha256,
            management_sha256: value.management_sha256,
            sidecar_sha256: value.sidecar_sha256,
            committed_day_ordinal: value.committed_day_ordinal,
            committed_day_interval_id: value.committed_day_interval_id,
            committed_sink_sha256: value.committed_sink_sha256,
            committed_day_manifest_sha256: value.committed_day_manifest_sha256,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RestartContextWire {
    runfile_sha256: String,
    supplied_sha256: String,
    committed_day_ordinal: u64,
    committed_day_interval_id: u64,
    committed_sink_sha256: String,
    committed_day_manifest_sha256: String,
}

#[derive(Clone, Copy)]
enum SuppliedRestartProtocol {
    V2,
    V3,
    V4,
}

impl SuppliedRestartProtocol {
    const fn restart_existing(self) -> &'static str {
        match self {
            Self::V2 => "supplied_native_v2.restart_existing",
            Self::V3 => "supplied_native_v3.restart_existing",
            Self::V4 => "supplied_native_v4.restart_existing",
        }
    }

    #[cfg(test)]
    const fn restart_interrupted(self) -> &'static str {
        match self {
            Self::V2 => "supplied_native_v2.restart_interrupted",
            Self::V3 => "supplied_native_v3.restart_interrupted",
            Self::V4 => "supplied_native_v4.restart_interrupted",
        }
    }

    const fn sink_wire(self) -> &'static str {
        match self {
            Self::V2 => "supplied_native_v2",
            Self::V3 => "supplied_native_v3",
            Self::V4 => "supplied_native_v4",
        }
    }

    const fn public_set(self) -> &'static str {
        match self {
            Self::V2 => "supplied_native_v2.completed_set",
            Self::V3 => "supplied_native_v3.completed_set",
            Self::V4 => "supplied_native_v4.completed_set",
        }
    }
}

enum PublicDaySet {
    Empty,
    ValidConsecutivePrefix(ValidatedPublicOutputsSnapshot),
    ValidComplete(ValidatedPublicOutputsSnapshot),
}

/// The scanner's source-qualified daily bytes.  The final manifest may name
/// only these retained digests; it must not bless a later path reread.
#[derive(Default)]
struct ValidatedPublicOutputsSnapshot {
    files: BTreeMap<PathBuf, ValidatedPublicOutput>,
    external_files: BTreeMap<PathBuf, ValidatedPublicOutput>,
    required_auxiliary_files: BTreeMap<PathBuf, ValidatedPublicOutput>,
    auxiliary_paths: BTreeSet<PathBuf>,
}

#[derive(Clone, Debug)]
struct ValidatedPublicOutput {
    digest: String,
}

fn require_regular_public_output(
    path: &Path,
    field: &'static str,
) -> Result<(), HillslopeCliError> {
    let mut ancestor = path.parent();
    while let Some(directory) = ancestor {
        let metadata = fs::symlink_metadata(directory).map_err(|source| HillslopeCliError::Io {
            path: directory.to_path_buf(),
            source,
        })?;
        if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() {
            return Err(admission(field));
        }
        ancestor = directory.parent();
    }
    let metadata = fs::symlink_metadata(path).map_err(|source| HillslopeCliError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    if !metadata.file_type().is_file() {
        return Err(admission(field));
    }
    Ok(())
}

/// Read one regular public output while proving that the pathname did not
/// switch objects around the read.  The byte digest is retained with that
/// expected logical pathname for the immediately preceding final-publication
/// check. Byte-identical replacement is harmless; digest equality, not inode
/// identity, is the custody predicate.
fn capture_public_output(
    path: &Path,
    field: &'static str,
) -> Result<(Vec<u8>, ValidatedPublicOutput), HillslopeCliError> {
    require_regular_public_output(path, field)?;
    let bytes = read_regular(path).map_err(|_| admission(field))?;
    require_regular_public_output(path, field)?;
    Ok((
        bytes.clone(),
        ValidatedPublicOutput {
            digest: sha256_bytes_hex(&bytes),
        },
    ))
}

/// The only permitted final-publication reread: it proves the exact retained
/// object and bytes are still present, but deliberately returns no new digest
/// for manifest assembly.
fn recheck_validated_public_outputs(
    outputs: &ValidatedPublicOutputsSnapshot,
    field: &'static str,
) -> Result<(), HillslopeCliError> {
    let mut expected_names = BTreeMap::<PathBuf, BTreeSet<String>>::new();
    for (path, expected) in &outputs.files {
        let parent = path.parent().ok_or_else(|| admission(field))?;
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| admission(field))?;
        expected_names
            .entry(parent.to_path_buf())
            .or_default()
            .insert(name.to_owned());
        require_regular_public_output(path, field)?;
        let bytes = read_regular(path).map_err(|_| admission(field))?;
        require_regular_public_output(path, field)?;
        if sha256_bytes_hex(&bytes) != expected.digest {
            return Err(admission(field));
        }
    }
    for (path, expected) in &outputs.external_files {
        require_regular_public_output(path, field)?;
        let bytes = read_regular(path).map_err(|_| admission(field))?;
        require_regular_public_output(path, field)?;
        if sha256_bytes_hex(&bytes) != expected.digest {
            return Err(admission(field));
        }
    }
    for (path, expected) in &outputs.required_auxiliary_files {
        let parent = path.parent().ok_or_else(|| admission(field))?;
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| admission(field))?;
        // Required auxiliary objects are part of the exact retained public
        // namespace.  Their digest alone is insufficient: omitting their
        // names here would make the subsequent directory closure reject the
        // very capsule/candidate/marker that was authenticated above.
        expected_names
            .entry(parent.to_path_buf())
            .or_default()
            .insert(name.to_owned());
        require_regular_public_output(path, field)?;
        let bytes = read_regular(path).map_err(|_| admission(field))?;
        require_regular_public_output(path, field)?;
        if sha256_bytes_hex(&bytes) != expected.digest {
            return Err(admission(field));
        }
    }
    for path in &outputs.auxiliary_paths {
        let parent = path.parent().ok_or_else(|| admission(field))?;
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| admission(field))?;
        expected_names
            .entry(parent.to_path_buf())
            .or_default()
            .insert(name.to_owned());
        match fs::symlink_metadata(path) {
            Ok(_) => require_regular_public_output(path, field)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(source) => {
                return Err(HillslopeCliError::Io {
                    path: path.clone(),
                    source,
                });
            }
        }
    }
    for (directory, expected) in expected_names {
        for entry in fs::read_dir(&directory).map_err(|source| HillslopeCliError::Io {
            path: directory.clone(),
            source,
        })? {
            let name = entry
                .map_err(|source| HillslopeCliError::Io {
                    path: directory.clone(),
                    source,
                })?
                .file_name()
                .into_string()
                .map_err(|_| admission(field))?;
            if !expected.contains(&name) {
                return Err(admission(field));
            }
        }
    }
    Ok(())
}

fn retain_validated_public_output(
    outputs: &mut ValidatedPublicOutputsSnapshot,
    path: PathBuf,
    digest: String,
) {
    outputs.files.insert(path, ValidatedPublicOutput { digest });
}

fn retain_validated_external_output(
    outputs: &mut ValidatedPublicOutputsSnapshot,
    path: PathBuf,
    digest: String,
) {
    outputs
        .external_files
        .insert(path, ValidatedPublicOutput { digest });
}

fn retain_validated_auxiliary_output(
    outputs: &mut ValidatedPublicOutputsSnapshot,
    path: PathBuf,
    field: &'static str,
) -> Result<(), HillslopeCliError> {
    let (_, snapshot) = capture_public_output(&path, field)?;
    outputs.required_auxiliary_files.insert(path, snapshot);
    Ok(())
}

/// A terminal repair may only fill an absent object.  Existing public names
/// are authenticated before *any* repair write, including a marker name.
fn preflight_exact_terminal_target(
    path: &Path,
    expected: &[u8],
    field: &'static str,
) -> Result<bool, HillslopeCliError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() => {
            let actual = read_regular(path).map_err(|_| admission(field))?;
            if actual != expected {
                return Err(admission(field));
            }
            Ok(true)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Ok(_) | Err(_) => Err(admission(field)),
    }
}

fn create_missing_terminal_target(
    path: &Path,
    expected: &[u8],
    field: &'static str,
) -> Result<(), HillslopeCliError> {
    if !preflight_exact_terminal_target(path, expected, field)? {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|_| admission(field))?;
        }
        match atomic_create_only(path, expected).map_err(|_| admission(field))? {
            AtomicCreateOnly::Created => {}
            AtomicCreateOnly::AlreadyExists
                if preflight_exact_terminal_target(path, expected, field)? => {}
            AtomicCreateOnly::AlreadyExists => return Err(admission(field)),
        }
    }
    Ok(())
}

fn retain_existing_auxiliary_path(
    outputs: &mut ValidatedPublicOutputsSnapshot,
    path: PathBuf,
    field: &'static str,
) -> Result<(), HillslopeCliError> {
    match fs::symlink_metadata(&path) {
        Ok(_) => {
            require_regular_public_output(&path, field)?;
            outputs.auxiliary_paths.insert(path);
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(HillslopeCliError::Io { path, source }),
    }
}

fn merge_validated_public_outputs(
    target: &mut ValidatedPublicOutputsSnapshot,
    source: ValidatedPublicOutputsSnapshot,
    field: &'static str,
) -> Result<(), HillslopeCliError> {
    for (path, output) in source.files {
        if let Some(existing) = target.files.get(&path) {
            if existing.digest != output.digest {
                return Err(admission(field));
            }
        } else {
            target.files.insert(path, output);
        }
    }
    target.auxiliary_paths.extend(source.auxiliary_paths);
    Ok(())
}

struct RestartPaths {
    checkpoint: PathBuf,
    envelope: PathBuf,
    sink_stage: PathBuf,
    manifest_stage: PathBuf,
    transaction: PathBuf,
    marker: PathBuf,
}

struct StagedRestartBytes {
    envelope: Vec<u8>,
    checkpoint: Vec<u8>,
    sink: Vec<u8>,
    manifest: Vec<u8>,
    transaction: Vec<u8>,
}

struct CheckpointReady {
    checkpoint_sha256: String,
    committed_day_ordinal: u64,
    committed_day_interval_id: u64,
    receipt_field: &'static str,
}

#[derive(Clone, Copy)]
enum RestartStageBoundary {
    Envelope,
    Checkpoint,
    SinkStage,
    ManifestStage,
    Transaction,
}

impl From<RestartContextWire> for DirectSuppliedNativeV2RestartContext {
    fn from(value: RestartContextWire) -> Self {
        Self {
            runfile_sha256: value.runfile_sha256,
            supplied_sha256: value.supplied_sha256,
            committed_day_ordinal: value.committed_day_ordinal,
            committed_day_interval_id: value.committed_day_interval_id,
            committed_sink_sha256: value.committed_sink_sha256,
            committed_day_manifest_sha256: value.committed_day_manifest_sha256,
        }
    }
}

impl From<&DirectSuppliedNativeV2RestartContext> for RestartContextWire {
    fn from(value: &DirectSuppliedNativeV2RestartContext) -> Self {
        Self {
            runfile_sha256: value.runfile_sha256.clone(),
            supplied_sha256: value.supplied_sha256.clone(),
            committed_day_ordinal: value.committed_day_ordinal,
            committed_day_interval_id: value.committed_day_interval_id,
            committed_sink_sha256: value.committed_sink_sha256.clone(),
            committed_day_manifest_sha256: value.committed_day_manifest_sha256.clone(),
        }
    }
}

fn is_canonical_sha256(value: &str) -> bool {
    value.len() == 64
        && value.bytes().all(|byte| {
            byte.is_ascii_digit() || (byte.is_ascii_lowercase() && byte.is_ascii_hexdigit())
        })
}

/// The shared reader intentionally treats both missing and nonregular paths as
/// publication errors.  Restart recovery additionally needs one narrow
/// distinction: only a metadata-level missing optional custody component may
/// fall back to its authenticated envelope; symlinks and all other failures
/// remain terminal.
fn read_v3_optional_regular(
    path: &Path,
    field: &'static str,
) -> Result<Option<Vec<u8>>, HillslopeCliError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() => {
            read_regular(path).map(Some).map_err(|_| admission(field))
        }
        Ok(_) => Err(admission(field)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(HillslopeCliError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

fn validate_restart_envelope(
    envelope: SuppliedNativeRestartEnvelope,
) -> Result<SuppliedNativeRestartEnvelope, HillslopeCliError> {
    let transaction = &envelope.transaction;
    if envelope.schema != "openwepp.supplied-native-v2-restart-envelope-v1"
        || transaction.schema != "openwepp.supplied-native-v2-restart-transaction-v1"
        || !is_canonical_sha256(&transaction.checkpoint_sha256)
        || !is_canonical_sha256(&transaction.sink_sha256)
        || !is_canonical_sha256(&transaction.manifest_sha256)
        || sha256_bytes_hex(&envelope.checkpoint) != transaction.checkpoint_sha256
        || sha256_bytes_hex(&envelope.sink) != transaction.sink_sha256
        || sha256_bytes_hex(&envelope.manifest) != transaction.manifest_sha256
        || transaction.context.committed_sink_sha256 != transaction.sink_sha256
        || transaction.context.committed_day_manifest_sha256 != transaction.manifest_sha256
    {
        return Err(admission("supplied_native_v2.restart_envelope"));
    }
    Ok(envelope)
}

fn validate_v3_restart_envelope(
    envelope: SuppliedNativeV3RestartEnvelope,
) -> Result<SuppliedNativeV3RestartEnvelope, HillslopeCliError> {
    let transaction = &envelope.transaction;
    if envelope.schema != "openwepp.supplied-native-v3-restart-envelope-v1"
        || transaction.schema != "openwepp.supplied-native-v3-restart-transaction-v1"
        || !is_canonical_sha256(&transaction.checkpoint_sha256)
        || !is_canonical_sha256(&transaction.sink_sha256)
        || !is_canonical_sha256(&transaction.manifest_sha256)
        || sha256_bytes_hex(&envelope.checkpoint) != transaction.checkpoint_sha256
        || sha256_bytes_hex(&envelope.sink) != transaction.sink_sha256
        || sha256_bytes_hex(&envelope.manifest) != transaction.manifest_sha256
        || transaction.context.committed_sink_sha256 != transaction.sink_sha256
        || transaction.context.committed_day_manifest_sha256 != transaction.manifest_sha256
    {
        return Err(admission("supplied_native_v3.restart_envelope"));
    }
    Ok(envelope)
}

/// V4 connected restart reuses the staged custody transaction.  Its checkpoint
/// supplies the two-lane state binding; the generic transaction authenticates
/// the one visible connected-pair record before either lane owner is restored.
fn validate_v4_restart_envelope(
    envelope: SuppliedNativeRestartEnvelope,
) -> Result<SuppliedNativeRestartEnvelope, HillslopeCliError> {
    let transaction = &envelope.transaction;
    if envelope.schema != "openwepp.supplied-native-v4-restart-envelope-v1"
        || transaction.schema != "openwepp.supplied-native-v4-restart-transaction-v1"
        || !is_canonical_sha256(&transaction.checkpoint_sha256)
        || !is_canonical_sha256(&transaction.sink_sha256)
        || !is_canonical_sha256(&transaction.manifest_sha256)
        || sha256_bytes_hex(&envelope.checkpoint) != transaction.checkpoint_sha256
        || sha256_bytes_hex(&envelope.sink) != transaction.sink_sha256
        || sha256_bytes_hex(&envelope.manifest) != transaction.manifest_sha256
        || transaction.sink_sha256 != transaction.manifest_sha256
        || envelope.sink != envelope.manifest
        || transaction.context.committed_sink_sha256 != transaction.sink_sha256
        || transaction.context.committed_day_manifest_sha256 != transaction.manifest_sha256
    {
        return Err(admission("supplied_native_v4.restart_envelope"));
    }
    Ok(envelope)
}

/// Reconstruct the only admissible pre-restart receipt and request prefixes
/// from freshly qualified input. Both markerless recovery and marker-present
/// restore use this one path so their history admission cannot diverge.
fn qualified_restart_prefix_ids(
    common: &supplied_native::SuppliedNativeGroundRunV1,
    committed_day_ordinal: u64,
) -> Result<
    (
        std::collections::BTreeSet<String>,
        std::collections::BTreeSet<u64>,
    ),
    HillslopeCliError,
> {
    let end = usize::try_from(committed_day_ordinal)
        .map_err(|_| admission("supplied_native_v2.restart_cursor"))?
        .checked_add(1)
        .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?;
    let prefix = common
        .days
        .get(..end)
        .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?;
    Ok((
        prefix
            .iter()
            .flat_map(|day| day.rain_receipts.iter())
            .map(|receipt| receipt.receipt_id.clone())
            .collect(),
        prefix
            .iter()
            .flat_map(|day| day.requests.iter())
            .map(|request| request.interval_id)
            .collect(),
    ))
}

fn emit_checkpoint_ready_to(
    receipt: &CheckpointReady,
    receipt_field: &'static str,
    writer: &mut impl Write,
) -> Result<(), HillslopeCliError> {
    let receipt = serde_json::json!({
        "schema": "openwepp.supplied-native-checkpoint-ready-v1",
        "checkpoint_sha256": receipt.checkpoint_sha256,
        "committed_day_ordinal": receipt.committed_day_ordinal,
        "committed_day_interval_id": receipt.committed_day_interval_id,
    });
    let bytes = serde_json::to_vec(&receipt).map_err(|_| admission(receipt_field))?;
    writer
        .write_all(&bytes)
        .and_then(|()| writer.write_all(b"\n"))
        .and_then(|()| writer.flush())
        .map_err(|_| admission(receipt_field))
}

fn emit_checkpoint_ready(
    receipt: &CheckpointReady,
    receipt_field: &'static str,
) -> Result<(), HillslopeCliError> {
    #[cfg(test)]
    if let Some(mode) = TEST_RECEIPT_FAILURE.with(|fault| (fault.get() != 0).then_some(fault.get()))
    {
        let mut writer = FailingReceiptWriter { mode };
        return emit_checkpoint_ready_to(receipt, receipt_field, &mut writer);
    }
    let stderr = std::io::stderr();
    emit_checkpoint_ready_to(receipt, receipt_field, &mut stderr.lock())
}

fn publish_visible_then_install_marker(
    protocol: SuppliedRestartProtocol,
    marker_path: &Path,
    publish_visible_pair: impl FnOnce() -> Result<(), HillslopeCliError>,
    verify_visible_pair: impl FnOnce() -> Result<(), HillslopeCliError>,
    marker_after_visibility: impl FnOnce() -> Result<Vec<u8>, HillslopeCliError>,
) -> Result<(), HillslopeCliError> {
    publish_visible_pair()?;
    #[cfg(test)]
    if test_restart_interrupt(TEST_RESTART_INTERRUPT_AFTER_SINK_LINK) {
        return Err(admission(protocol.restart_interrupted()));
    }
    verify_visible_pair()?;
    let marker = marker_after_visibility()?;
    #[cfg(test)]
    if test_restart_interrupt(TEST_RESTART_INTERRUPT_BEFORE_MARKER) {
        return Err(admission(protocol.restart_interrupted()));
    }
    if !matches!(
        atomic_create_only(marker_path, &marker)
            .map_err(|error| sink_commit_wire(error, protocol.sink_wire()))?,
        AtomicCreateOnly::Created
    ) {
        return Err(admission(protocol.restart_existing()));
    }
    Ok(())
}

fn stage_then_publish_stopped_prefix(
    protocol: SuppliedRestartProtocol,
    paths: &RestartPaths,
    staged: &StagedRestartBytes,
    receipt: &CheckpointReady,
    publish_visible_pair: impl FnOnce() -> Result<(), HillslopeCliError>,
    verify_visible_pair: impl FnOnce() -> Result<(), HillslopeCliError>,
    marker_after_visibility: impl FnOnce() -> Result<Vec<u8>, HillslopeCliError>,
) -> Result<(), HillslopeCliError> {
    emit_checkpoint_ready(receipt, receipt.receipt_field)?;
    persist_restart_component(
        protocol,
        &paths.envelope,
        &staged.envelope,
        RestartStageBoundary::Envelope,
    )?;
    persist_restart_component(
        protocol,
        &paths.checkpoint,
        &staged.checkpoint,
        RestartStageBoundary::Checkpoint,
    )?;
    persist_restart_component(
        protocol,
        &paths.sink_stage,
        &staged.sink,
        RestartStageBoundary::SinkStage,
    )?;
    persist_restart_component(
        protocol,
        &paths.manifest_stage,
        &staged.manifest,
        RestartStageBoundary::ManifestStage,
    )?;
    persist_restart_component(
        protocol,
        &paths.transaction,
        &staged.transaction,
        RestartStageBoundary::Transaction,
    )?;
    publish_visible_then_install_marker(
        protocol,
        &paths.marker,
        publish_visible_pair,
        verify_visible_pair,
        marker_after_visibility,
    )
}

fn persist_restart_component(
    protocol: SuppliedRestartProtocol,
    path: &Path,
    bytes: &[u8],
    boundary: RestartStageBoundary,
) -> Result<(), HillslopeCliError> {
    match atomic_create_only(path, bytes)
        .map_err(|error| sink_commit_wire(error, protocol.sink_wire()))?
    {
        AtomicCreateOnly::Created => {}
        AtomicCreateOnly::AlreadyExists => {
            // A retained component is admissible only when it is the exact
            // staged byte custody object.  In particular, a stale checkpoint
            // may not be overwritten or silently adopted.
            if read_regular(path).map_err(|_| admission(protocol.restart_existing()))? != bytes {
                return Err(admission(protocol.restart_existing()));
            }
        }
    }
    #[cfg(not(test))]
    let _ = boundary;
    #[cfg(test)]
    {
        let interrupt = match boundary {
            RestartStageBoundary::Envelope => TEST_RESTART_INTERRUPT_AFTER_ENVELOPE,
            RestartStageBoundary::Checkpoint => TEST_RESTART_INTERRUPT_AFTER_CHECKPOINT,
            RestartStageBoundary::SinkStage => TEST_RESTART_INTERRUPT_AFTER_SINK_STAGE,
            RestartStageBoundary::ManifestStage => TEST_RESTART_INTERRUPT_AFTER_MANIFEST_STAGE,
            RestartStageBoundary::Transaction => TEST_RESTART_INTERRUPT_AFTER_STAGE,
        };
        if test_restart_interrupt(interrupt) {
            return Err(admission(protocol.restart_interrupted()));
        }
    }
    Ok(())
}

/// Read-only public custody scan for an ordinary (no-checkpoint) retry. A
/// valid prefix remains untrusted and follows normal execution from day zero;
/// only a complete, source-qualified set may skip daily execution.
#[allow(clippy::too_many_lines)] // One fail-closed set-admission transaction.
fn scan_completed_public_days<T>(
    protocol: SuppliedRestartProtocol,
    day_dir: &Path,
    expected: &[T],
    allow_restart_auxiliaries: bool,
    mut interval_id: impl FnMut(&T) -> u64,
    mut validate_pair: impl FnMut(&T, &[u8], &[u8]) -> Result<(), HillslopeCliError>,
) -> Result<PublicDaySet, HillslopeCliError> {
    let mut ancestor = Some(day_dir);
    while let Some(path) = ancestor {
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() => {
                return Err(admission(protocol.public_set()));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(source) => {
                return Err(HillslopeCliError::Io {
                    path: path.to_path_buf(),
                    source,
                });
            }
        }
        ancestor = path.parent();
    }
    let entries = match fs::read_dir(day_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(PublicDaySet::Empty);
        }
        Err(source) => {
            return Err(HillslopeCliError::Io {
                path: day_dir.to_path_buf(),
                source,
            });
        }
    };
    let mut names = BTreeSet::new();
    for entry in entries {
        let entry = entry.map_err(|source| HillslopeCliError::Io {
            path: day_dir.to_path_buf(),
            source,
        })?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| admission(protocol.public_set()))?;
        if !names.insert(name) {
            return Err(admission(protocol.public_set()));
        }
    }
    let expected_names = expected
        .iter()
        .flat_map(|day| {
            let id = interval_id(day);
            [format!("day-{id}.json"), format!("day-{id}.manifest.json")]
        })
        .collect::<BTreeSet<_>>();
    let mut restart_auxiliary = |name: &str| {
        allow_restart_auxiliaries
            && expected.iter().any(|day| {
                let stem = format!("day-{}", interval_id(day));
                [
                    ".restart.json",
                    ".restart.marker.json",
                    ".restart.envelope.json",
                    ".restart.transaction.json",
                    ".restart.sink.stage",
                    ".restart.manifest.stage",
                ]
                .iter()
                .any(|suffix| name == format!("{stem}{suffix}"))
            })
    };
    if names
        .iter()
        .any(|name| !expected_names.contains(name) && !restart_auxiliary(name))
    {
        return Err(admission(protocol.public_set()));
    }
    let mut seen = false;
    let mut validated = ValidatedPublicOutputsSnapshot::default();
    validated.auxiliary_paths.extend(
        names
            .iter()
            .filter(|name| !expected_names.contains(*name))
            .map(|name| day_dir.join(name)),
    );
    let mut missing = false;
    for day in expected {
        let id = interval_id(day);
        let sink_path = day_dir.join(format!("day-{id}.json"));
        let manifest_path = day_dir.join(format!("day-{id}.manifest.json"));
        let sink = match fs::symlink_metadata(&sink_path) {
            Ok(_) => Some(capture_public_output(&sink_path, protocol.public_set())?),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(source) => {
                return Err(HillslopeCliError::Io {
                    path: sink_path.clone(),
                    source,
                });
            }
        };
        let manifest = match fs::symlink_metadata(&manifest_path) {
            Ok(_) => Some(capture_public_output(
                &manifest_path,
                protocol.public_set(),
            )?),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(source) => {
                return Err(HillslopeCliError::Io {
                    path: manifest_path.clone(),
                    source,
                });
            }
        };
        match (sink, manifest) {
            (None, None) => missing = true,
            (Some((sink, sink_snapshot)), Some((manifest, manifest_snapshot))) if !missing => {
                seen = true;
                validate_pair(day, &sink, &manifest)?;
                validated.files.insert(sink_path, sink_snapshot);
                validated.files.insert(manifest_path, manifest_snapshot);
            }
            (Some(_) | None, Some(_)) | (Some(_), None) => {
                return Err(admission(protocol.public_set()));
            }
        }
    }
    Ok(if !seen {
        PublicDaySet::Empty
    } else if missing {
        PublicDaySet::ValidConsecutivePrefix(validated)
    } else {
        PublicDaySet::ValidComplete(validated)
    })
}

fn supplied_restart_option(
    argv: &[String],
    surface: &'static str,
) -> Result<(bool, Option<(PathBuf, String)>), HillslopeCliError> {
    let mut stop = false;
    let mut resume = None;
    let mut expected_digest = None;
    let mut index = 0;
    while index < argv.len() {
        match argv[index].as_str() {
            "--supplied-native-stop-after-commit" => stop = true,
            "--supplied-native-resume" => {
                index += 1;
                let path = argv.get(index).ok_or_else(|| admission(surface))?;
                if resume.replace(PathBuf::from(path)).is_some() {
                    return Err(admission(surface));
                }
            }
            "--supplied-native-checkpoint-sha256" => {
                index += 1;
                let digest = argv.get(index).ok_or_else(|| admission(surface))?.clone();
                if expected_digest.replace(digest).is_some() {
                    return Err(admission(surface));
                }
            }
            _ => {}
        }
        index += 1;
    }
    let resume = match (resume, expected_digest) {
        (Some(path), Some(digest)) if is_canonical_sha256(&digest) => Some((path, digest)),
        (None, None) => None,
        _ => return Err(admission(surface)),
    };
    Ok((stop, resume))
}

/// Returns `None` only when the runfile is a legacy candidate. Native-key
/// presence makes all syntax failures terminal native admission errors.
#[allow(clippy::too_many_lines)]
pub(super) fn select_and_execute(
    request: &HillslopeRunRequest,
    argv: &[String],
) -> Result<Option<HillslopeRunReport>, HillslopeCliError> {
    let runfile_path =
        super::intake_lane_setup::resolve_run_file(&request.run_dir, &request.run_file);
    // This is only a selector probe. Preserve legacy error constructors until a
    // readable TOML document establishes that the native key is present.
    let Ok(runfile_bytes) = fs::read(&runfile_path) else {
        return Ok(None);
    };
    let Ok(text) = std::str::from_utf8(&runfile_bytes) else {
        return Ok(None);
    };
    let Ok(doc) = toml::from_str::<toml::Value>(text) else {
        return Ok(None);
    };
    let Some(inputs) = doc.get("inputs").and_then(toml::Value::as_table) else {
        return Ok(None);
    };
    let v1 = inputs.contains_key(NATIVE_KEY);
    let v2 = inputs.contains_key(NATIVE_V2_KEY);
    let v3 = inputs.contains_key(NATIVE_V3_KEY);
    let v4 = inputs.contains_key(NATIVE_V4_KEY);
    if !v1 && !v2 && !v3 && !v4 {
        return Ok(None);
    }
    if v1 && v2 {
        return Err(admission("supplied_native_v2.both_pointers"));
    }
    if usize::from(v1) + usize::from(v2) + usize::from(v3) + usize::from(v4) != 1 {
        return Err(admission("supplied_native_v3.pointer_selection"));
    }
    if request.legacy_sidecar_discovery {
        return Err(if v4 {
            parse_for(
                "--legacy-sidecar-discovery is forbidden for supplied native runs",
                "supplied_native_v4",
            )
        } else if v3 {
            parse_for(
                "--legacy-sidecar-discovery is forbidden for supplied native runs",
                "supplied_native_v3",
            )
        } else if v2 {
            parse_for(
                "--legacy-sidecar-discovery is forbidden for supplied native runs",
                "supplied_native_v2",
            )
        } else {
            parse("--legacy-sidecar-discovery is forbidden for supplied native runs")
        });
    }
    let config = parse_native_runfile(
        &doc,
        &runfile_path,
        if v4 {
            NATIVE_V4_KEY
        } else if v3 {
            NATIVE_V3_KEY
        } else if v2 {
            NATIVE_V2_KEY
        } else {
            NATIVE_KEY
        },
    )
    .map_err(|error| {
        if v4 {
            relabel_parse(error, "supplied_native_v4")
        } else if v3 {
            relabel_parse(error, "supplied_native_v3")
        } else if v2 {
            relabel_parse(error, "supplied_native_v2")
        } else {
            error
        }
    })?;
    let supplied_bytes =
        fs::read(&config.supplied_path).map_err(|source| HillslopeCliError::Io {
            path: config.supplied_path.clone(),
            source,
        })?;
    if v4 {
        return execute_v4_connected(
            request,
            argv,
            &runfile_path,
            &runfile_bytes,
            &config,
            &supplied_bytes,
        );
    }
    if v3 {
        let input = supplied_native::decode_v3(&supplied_bytes)
            .map_err(|_| admission("supplied_native_v3.schema"))?;
        supplied_native::validate_v3_header(&input)
            .map_err(|_| admission("supplied_native_v3.header"))?;
        let (stop_after_commit, resume) =
            supplied_restart_option(argv, "supplied_native_v3.restart_argument")?;
        let ordinary_no_resume = resume.is_none();
        let final_manifest_path = request.manifest_path.clone().unwrap_or_else(|| {
            request
                .output_dir
                .join("openwepp_hillslope_run_manifest.json")
        });
        if stop_after_commit && (resume.is_some() || input.days.len() < 2) {
            return Err(admission("supplied_native_v3.restart_first_midnight"));
        }
        if resume.is_some() && final_manifest_path.exists() {
            read_regular(&final_manifest_path)
                .map_err(|_| admission("supplied_native_v3.restart_completed"))?;
            return Err(admission("supplied_native_v3.restart_completed"));
        }
        // Admit every common hourly request/rain identity before frame
        // construction or day-zero mutation.  V3 uses its positive-canopy
        // envelope; it never projects a plant-free declaration.
        let v3_envelopes = (0..input.days.len())
            .map(|index| supplied_native::v3_day_envelope(&input, index).map_err(convert))
            .collect::<Result<Vec<_>, _>>()?;
        // Receipt IDs are run-level custody identities.  Per-day uniqueness
        // is insufficient because reusing a prior-day receipt would splice a
        // valid hourly envelope into a different daily transaction.
        let mut receipt_ids = BTreeSet::new();
        if v3_envelopes
            .iter()
            .flat_map(
                openwepp_hillslope_orchestrator::supplied_native_contract::SuppliedNativeDayEnvelope::rain_receipts,
            )
            .any(|receipt| !receipt_ids.insert(receipt.receipt_id.as_str()))
        {
            return Err(admission("supplied_native_v3.receipt_identity"));
        }
        // V3 deliberately has no plant-free projection.  The managed state
        // and dated weather are bound before the ordinary native owner exists;
        // the owner then receives only the resulting immutable root/LAI PMET
        // witness.  Keep this separate from the V1/V2 plant-free branch.
        let (mut frame, surfaces) = supplied_native::initial_frame_v3(&input).map_err(convert)?;
        let run_digest = sha256_bytes_hex(&runfile_bytes);
        let supplied_digest = sha256_bytes_hex(&supplied_bytes);
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        let mut start_index = 0_usize;
        let mut final_outputs = None;
        if let Some((resume_path, expected_digest)) = resume {
            let envelope_path = resume_path.with_extension("envelope.json");
            let custody = match read_v3_optional_regular(
                &envelope_path,
                "supplied_native_v3.restart_envelope",
            )? {
                Some(bytes) => Some(validate_v3_restart_envelope(
                    serde_json::from_slice(&bytes)
                        .map_err(|_| admission("supplied_native_v3.restart_envelope"))?,
                )?),
                None => None,
            };
            let raw =
                match read_v3_optional_regular(&resume_path, "supplied_native_v3.restart_wrapper")?
                {
                    Some(bytes) => bytes,
                    None => custody
                        .as_ref()
                        .map(|value| value.checkpoint.clone())
                        .ok_or_else(|| admission("supplied_native_v3.restart_wrapper"))?,
                };
            if sha256_bytes_hex(&raw) != expected_digest {
                return Err(admission("supplied_native_v3.restart_digest"));
            }
            let envelope: SuppliedNativeV4Checkpoint = serde_json::from_slice(&raw)
                .map_err(|_| admission("supplied_native_v3.restart_wrapper"))?;
            let published = envelope
                .published
                .first()
                .ok_or_else(|| admission("supplied_native_v3.restart_custody"))?;
            let committed_sink = serde_json::to_vec(&envelope.committed_daily)
                .map_err(|_| admission("supplied_native_v3.restart_daily"))?;
            let binding_matches = serde_json::to_vec(&envelope.binding)
                .map_err(|_| admission("supplied_native_v3.restart_binding"))?
                == serde_json::to_vec(&input.run_binding)
                    .map_err(|_| admission("supplied_native_v3.restart_binding"))?;
            let hydraulics_match = serde_json::to_vec(&envelope.hydraulics)
                .map_err(|_| admission("supplied_native_v3.restart_hydraulics"))?
                == serde_json::to_vec(&input.hydraulics)
                    .map_err(|_| admission("supplied_native_v3.restart_hydraulics"))?;
            let day_matches = serde_json::to_vec(&envelope.committed_day)
                .map_err(|_| admission("supplied_native_v3.restart_day"))?
                == serde_json::to_vec(&input.days[0].identity)
                    .map_err(|_| admission("supplied_native_v3.restart_day"))?;
            let published_day_matches = serde_json::to_vec(&published.identity)
                .map_err(|_| admission("supplied_native_v3.restart_day"))?
                == serde_json::to_vec(&input.days[0].identity)
                    .map_err(|_| admission("supplied_native_v3.restart_day"))?;
            let context = DirectSuppliedNativeV3RestartContext {
                runfile_sha256: envelope.runfile_sha256.clone(),
                supplied_sha256: envelope.supplied_json_sha256.clone(),
                management_sha256: envelope.management_sha256.clone(),
                sidecar_sha256: envelope.sidecar_sha256.clone(),
                committed_day_ordinal: 0,
                committed_day_interval_id: input.days[0].identity.day_interval_id,
                committed_sink_sha256: published.sink_sha256.clone(),
                committed_day_manifest_sha256: published.manifest_sha256.clone(),
            };
            let transaction_path = resume_path.with_extension("transaction.json");
            let transaction = match fs::symlink_metadata(&transaction_path) {
                Ok(metadata) if metadata.file_type().is_file() => {
                    serde_json::from_slice(&fs::read(&transaction_path).map_err(|source| {
                        HillslopeCliError::Io {
                            path: transaction_path.clone(),
                            source,
                        }
                    })?)
                    .map_err(|_| admission("supplied_native_v3.restart_marker"))?
                }
                Ok(_) => return Err(admission("supplied_native_v3.restart_marker")),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => custody
                    .as_ref()
                    .map(|value| value.transaction.clone())
                    .ok_or_else(|| admission("supplied_native_v3.restart_marker"))?,
                Err(source) => {
                    return Err(HillslopeCliError::Io {
                        path: transaction_path,
                        source,
                    });
                }
            };
            if transaction.checkpoint_sha256 != expected_digest
                || transaction.schema != "openwepp.supplied-native-v3-restart-transaction-v1"
                || DirectSuppliedNativeV3RestartContext::from(transaction.context.clone())
                    != context
                || custody.as_ref().is_some_and(|value| {
                    value.transaction.schema != transaction.schema
                        || value.transaction.checkpoint_sha256 != transaction.checkpoint_sha256
                        || value.transaction.sink_sha256 != transaction.sink_sha256
                        || value.transaction.manifest_sha256 != transaction.manifest_sha256
                        || value.transaction.context.committed_day_ordinal
                            != transaction.context.committed_day_ordinal
                        || value.transaction.context.committed_day_interval_id
                            != transaction.context.committed_day_interval_id
                        || value.transaction.context.runfile_sha256
                            != transaction.context.runfile_sha256
                        || value.transaction.context.supplied_sha256
                            != transaction.context.supplied_sha256
                        || value.transaction.context.management_sha256
                            != transaction.context.management_sha256
                        || value.transaction.context.sidecar_sha256
                            != transaction.context.sidecar_sha256
                        || value.transaction.context.committed_sink_sha256
                            != transaction.context.committed_sink_sha256
                        || value.transaction.context.committed_day_manifest_sha256
                            != transaction.context.committed_day_manifest_sha256
                })
            {
                return Err(admission("supplied_native_v3.restart_marker"));
            }
            let sink_stage = resume_path.with_extension("sink.stage");
            let sink =
                match read_v3_optional_regular(&sink_stage, "supplied_native_v3.restart_prefix")? {
                    Some(bytes) => bytes,
                    None => custody
                        .as_ref()
                        .map(|value| value.sink.clone())
                        .ok_or_else(|| admission("supplied_native_v3.restart_prefix"))?,
                };
            let manifest_stage = resume_path.with_extension("manifest.stage");
            let staged_manifest = match read_v3_optional_regular(
                &manifest_stage,
                "supplied_native_v3.restart_prefix",
            )? {
                Some(bytes) => bytes,
                None => custody
                    .as_ref()
                    .map(|value| value.manifest.clone())
                    .ok_or_else(|| admission("supplied_native_v3.restart_prefix"))?,
            };
            if sha256_bytes_hex(&sink) != context.committed_sink_sha256
                || sink != committed_sink
                || sha256_bytes_hex(&staged_manifest) != context.committed_day_manifest_sha256
                || sha256_bytes_hex(&sink) != transaction.sink_sha256
                || sha256_bytes_hex(&staged_manifest) != transaction.manifest_sha256
            {
                return Err(admission("supplied_native_v3.restart_prefix"));
            }
            let seed_matches = serde_json::to_vec(&envelope.next_day_seed)
                .map_err(|_| admission("supplied_native_v3.restart_seed"))?
                == serde_json::to_vec(
                    envelope
                        .committed_daily
                        .get("next_day_seed")
                        .ok_or_else(|| admission("supplied_native_v3.restart_seed"))?,
                )
                .map_err(|_| admission("supplied_native_v3.restart_seed"))?;
            if envelope.schema != "openwepp.supplied-native-ground.checkpoint"
                || envelope.version != 4
                || !envelope.committed
                || !binding_matches
                || !hydraulics_match
                || !day_matches
                || !published_day_matches
                || envelope.published.len() != 1
                || context.runfile_sha256 != run_digest
                || context.supplied_sha256 != supplied_digest
                || context.management_sha256 != input.vegetated.management_sha256
                || context.sidecar_sha256 != input.days[0].pmet_atmosphere.sidecar_sha256
                || envelope.native_midnight_bytes.is_empty()
                || sha256_bytes_hex(&sink) != context.committed_sink_sha256
                || !seed_matches
            {
                return Err(admission("supplied_native_v3.restart_custody"));
            }
            let day_dir = config
                .native_daily
                .join(input.run_binding.run_id.to_string())
                .join("lane-000");
            let sink_path = day_dir.join(format!("day-{}.json", context.committed_day_interval_id));
            let manifest_path = day_dir.join(format!(
                "day-{}.manifest.json",
                context.committed_day_interval_id
            ));
            let marker_path = resume_path.with_extension("marker.json");
            let marker = match fs::symlink_metadata(&marker_path) {
                Ok(metadata) if metadata.file_type().is_file() => Some(
                    serde_json::from_slice::<SuppliedNativeV3RestartMarker>(
                        &fs::read(&marker_path).map_err(|source| HillslopeCliError::Io {
                            path: marker_path.clone(),
                            source,
                        })?,
                    )
                    .map_err(|_| admission("supplied_native_v3.restart_marker"))?,
                ),
                Ok(_) => return Err(admission("supplied_native_v3.restart_marker")),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(source) => {
                    return Err(HillslopeCliError::Io {
                        path: marker_path.clone(),
                        source,
                    });
                }
            };
            if marker.as_ref().is_some_and(|value| {
                value.schema != "openwepp.supplied-native-v3-restart-marker-v1"
                    || value.checkpoint_sha256 != expected_digest
                    || DirectSuppliedNativeV3RestartContext::from(value.context.clone()) != context
            }) {
                return Err(admission("supplied_native_v3.restart_marker"));
            }
            if marker.is_some()
                && (read_regular(&sink_path).ok() != Some(sink.clone())
                    || read_regular(&manifest_path)
                        .map(|bytes| sha256_bytes_hex(&bytes))
                        .ok()
                        .as_deref()
                        != Some(context.committed_day_manifest_sha256.as_str()))
            {
                return Err(admission("supplied_native_v3.restart_prefix"));
            }
            let (percolation, subsurface) =
                supplied_native::v3_hydraulic_inputs(&input).map_err(convert)?;
            let witness_request = NativeDayPublication {
                native_daily: &config.native_daily,
                run_id: input.run_binding.run_id,
                day_ordinal: 0,
                day_interval_id: input.days[0].identity.day_interval_id,
                utc_date: &input.days[0].identity.utc_date,
                supplied_json_sha256: &supplied_digest,
                runfile_sha256: &run_digest,
                supplied_pointer: &config.supplied_pointer,
                sink_bytes: &sink,
                v5_source: Some(&input),
                v2_source: None,
                v4_parameters: None,
            };
            if preview_native_day_manifest(&witness_request)
                .map_err(|error| sink_commit_wire(error, "supplied_native_v3"))?
                != staged_manifest
            {
                return Err(admission("supplied_native_v3.restart_prefix"));
            }
            let expected_v5 = authenticated_v5_checkpoint_witness(
                &sink,
                &context.committed_sink_sha256,
                &witness_request,
            )
            .map_err(|_| admission("supplied_native_v3.restart_daily"))?;
            let residue_seed = surfaces
                .native_cropland_residue_seed
                .as_ref()
                .ok_or_else(|| admission("supplied_native_v3.restart_source_material"))?;
            let expected_supplied_receipt_ids = input.days[0]
                .rain_receipts
                .iter()
                .map(|receipt| receipt.receipt_id.clone())
                .collect::<std::collections::BTreeSet<_>>();
            let expected_precipitation_m = input.days[0]
                .rain_receipts
                .iter()
                .map(|receipt| receipt.mass_kg_m2)
                .sum::<f64>()
                / 1000.0;
            frame
                .restore_supplied_native_v3_checkpoint_bytes(
                    0,
                    &envelope.native_midnight_bytes,
                    &context,
                    &DirectSuppliedNativeV3RestoreInputs {
                        percolation: &percolation,
                        subsurface: &subsurface,
                        expected_v5: &expected_v5,
                        expected_supplied_receipt_ids: &expected_supplied_receipt_ids,
                        expected_precipitation_m,
                        next_day_date: &input.days[1].identity.utc_date,
                        residue_seed,
                    },
                )
                .map_err(
                    |error| HillslopeCliError::SuppliedNativeGroundDirectRuntime { source: error },
                )?;
            let mut retained = final_outputs.take().unwrap_or_default();
            retain_validated_public_output(
                &mut retained,
                sink_path.clone(),
                context.committed_sink_sha256.clone(),
            );
            retain_validated_public_output(
                &mut retained,
                manifest_path.clone(),
                context.committed_day_manifest_sha256.clone(),
            );
            for path in [
                resume_path.clone(),
                envelope_path.clone(),
                resume_path.with_extension("sink.stage"),
                resume_path.with_extension("manifest.stage"),
                resume_path.with_extension("transaction.json"),
                marker_path.clone(),
            ] {
                retain_existing_auxiliary_path(
                    &mut retained,
                    path,
                    "supplied_native_v3.restart_auxiliary",
                )?;
            }
            final_outputs = Some(retained);
            if marker.is_none() {
                #[cfg(test)]
                test_mutate_before_markerless_recovery(&runfile_path, &config.supplied_path);
                recheck_snapshot(
                    &runfile_path,
                    &run_digest,
                    &config.supplied_path,
                    &supplied_digest,
                    "supplied_native_v3.binding_snapshot",
                )?;
                publish_visible_then_install_marker(
                    SuppliedRestartProtocol::V3,
                    &marker_path,
                    || {
                        recover_authenticated_native_day(&witness_request)
                            .map_err(|error| sink_commit_wire(error, "supplied_native_v3"))
                    },
                    || {
                        if read_regular(&sink_path)
                            .map_err(|_| admission("supplied_native_v3.restart_prefix"))?
                            != sink
                            || read_regular(&manifest_path)
                                .map_err(|_| admission("supplied_native_v3.restart_prefix"))?
                                != staged_manifest
                        {
                            return Err(admission("supplied_native_v3.restart_prefix"));
                        }
                        Ok(())
                    },
                    || {
                        serde_json::to_vec(&SuppliedNativeV3RestartMarker {
                            schema: "openwepp.supplied-native-v3-restart-marker-v1".into(),
                            checkpoint_sha256: expected_digest.clone(),
                            context: RestartContextV3Wire::from(&context),
                        })
                        .map_err(|_| admission("supplied_native_v3.restart_marker"))
                    },
                )?;
                let retained = final_outputs
                    .as_mut()
                    .ok_or_else(|| admission("supplied_native_v3.restart_auxiliary"))?;
                retain_existing_auxiliary_path(
                    retained,
                    marker_path.clone(),
                    "supplied_native_v3.restart_auxiliary",
                )?;
            }
            start_index = 1;
        }
        if ordinary_no_resume {
            let day_dir = config
                .native_daily
                .join(input.run_binding.run_id.to_string())
                .join("lane-000");
            if let PublicDaySet::ValidComplete(outputs) = scan_completed_public_days(
                SuppliedRestartProtocol::V3,
                &day_dir,
                &input.days,
                false,
                |day| day.identity.day_interval_id,
                |day, sink, manifest| {
                    let publication = NativeDayPublication {
                        native_daily: &config.native_daily,
                        run_id: input.run_binding.run_id,
                        day_ordinal: day.identity.day_ordinal,
                        day_interval_id: day.identity.day_interval_id,
                        utc_date: &day.identity.utc_date,
                        supplied_json_sha256: &supplied_digest,
                        runfile_sha256: &run_digest,
                        supplied_pointer: &config.supplied_pointer,
                        sink_bytes: sink,
                        v5_source: Some(&input),
                        v2_source: None,
                        v4_parameters: None,
                    };
                    if preview_native_day_manifest(&publication)
                        .map_err(|error| sink_commit_wire(error, "supplied_native_v3"))?
                        != manifest
                    {
                        return Err(admission("supplied_native_v3.completed_set"));
                    }
                    authenticated_v6_checkpoint_witness(
                        sink,
                        &sha256_bytes_hex(sink),
                        &publication,
                    )
                    .map_err(|_| admission("supplied_native_v3.restart_daily"))?;
                    Ok(())
                },
            )? {
                start_index = input.days.len();
                final_outputs = Some(outputs);
            }
        }
        // A late final-manifest failure leaves an already authenticated daily
        // suffix.  Reconstruct its manifests from the freshly qualified input
        // before declaring completion; never replay a solver day merely to
        // retry the final run-level publication.
        if start_index != 0 {
            let day_dir = config
                .native_daily
                .join(input.run_binding.run_id.to_string())
                .join("lane-000");
            let mut complete_suffix = true;
            for day in input.days.iter().skip(start_index) {
                let sink_path = day_dir.join(format!("day-{}.json", day.identity.day_interval_id));
                let manifest_path = day_dir.join(format!(
                    "day-{}.manifest.json",
                    day.identity.day_interval_id
                ));
                let sink =
                    read_v3_optional_regular(&sink_path, "supplied_native_v3.restart_prefix")?;
                let manifest =
                    read_v3_optional_regular(&manifest_path, "supplied_native_v3.restart_prefix")?;
                let (sink, manifest) = match (sink, manifest) {
                    (None, None) => {
                        complete_suffix = false;
                        break;
                    }
                    (Some(sink), Some(manifest)) => (sink, manifest),
                    _ => return Err(admission("supplied_native_v3.restart_prefix")),
                };
                let publication = NativeDayPublication {
                    native_daily: &config.native_daily,
                    run_id: input.run_binding.run_id,
                    day_ordinal: day.identity.day_ordinal,
                    day_interval_id: day.identity.day_interval_id,
                    utc_date: &day.identity.utc_date,
                    supplied_json_sha256: &supplied_digest,
                    runfile_sha256: &run_digest,
                    supplied_pointer: &config.supplied_pointer,
                    sink_bytes: &sink,
                    v5_source: Some(&input),
                    v2_source: None,
                    v4_parameters: None,
                };
                if preview_native_day_manifest(&publication)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v3"))?
                    != manifest
                {
                    return Err(admission("supplied_native_v3.restart_prefix"));
                }
                authenticated_v5_checkpoint_witness(&sink, &sha256_bytes_hex(&sink), &publication)
                    .map_err(|_| admission("supplied_native_v3.restart_daily"))?;
                let mut retained = final_outputs.take().unwrap_or_default();
                retain_validated_public_output(&mut retained, sink_path, sha256_bytes_hex(&sink));
                retain_validated_public_output(
                    &mut retained,
                    manifest_path,
                    sha256_bytes_hex(&manifest),
                );
                final_outputs = Some(retained);
            }
            if complete_suffix {
                start_index = input.days.len();
            }
        }
        for (index, day) in input.days.iter().enumerate().skip(start_index) {
            recheck_snapshot(
                &runfile_path,
                &run_digest,
                &config.supplied_path,
                &supplied_digest,
                "supplied_native_v3.binding_snapshot",
            )?;
            let runtime_day_of_year = supplied_native::calendar(&day.identity.utc_date)
                .map_err(convert)?
                .julian_day;
            let soil_depth_m = input.hydraulics.subsurface.soil_depth_m;
            let weather =
                openwepp_hillslope_orchestrator::runtime_inputs::DirectNativeAnnualGrowthWeather {
                    calendar_date: day.identity.utc_date.clone(),
                    day_index: index,
                    source_year: supplied_native::v3_source_year(
                        &input.days[0].identity.utc_date,
                        &day.identity.utc_date,
                    )
                    .map_err(convert)?,
                    runtime_day_of_year,
                    temperature_max_c: day.growth_weather.temperature_max_c,
                    temperature_min_c: day.growth_weather.temperature_min_c,
                    // The shared annual kernel retains the pinned legacy
                    // `radly` operand despite its historical field name.
                    radiation_mj_m2: day.growth_weather.radiation_mj_m2,
                    monthly_temperature_max_c: day.growth_weather.monthly_temperature_max_c,
                    monthly_temperature_min_c: day.growth_weather.monthly_temperature_min_c,
                    soil_depth_m,
                    pmet_source: Some(
                        supplied_native::v3_pmet_source(&day.pmet_atmosphere).map_err(convert)?,
                    ),
                };
            let biology_seal =
                DirectFrameExecutor::prepare_supplied_native_annual_biology(&frame, weather)
                    .map_err(
                        |error| HillslopeCliError::SuppliedNativeGroundDirectRuntime {
                            source: error,
                        },
                    )?;
            let residue = surfaces
                .native_cropland_residue_seed
                .clone()
                .ok_or_else(|| admission("supplied_native_v3.cropland_residue_seed"))?;
            let packet = supplied_native::v3_day_packet(&input, index, &biology_seal, &residue)
                .map_err(convert)?;
            let mut candidate = frame.clone();
            let result = executor
                .run_supplied_native_v3_daily_packet(
                    &mut candidate,
                    &packet,
                    &v3_envelopes[index],
                    &biology_seal,
                )
                .map_err(
                    |error| HillslopeCliError::SuppliedNativeGroundDirectRuntime { source: error },
                )?;
            #[cfg(test)]
            test_observe_solver_invocation(index);
            #[cfg(test)]
            test_observe_endpoint_consumption(index);
            recheck_snapshot(
                &runfile_path,
                &run_digest,
                &config.supplied_path,
                &supplied_digest,
                "supplied_native_v3.binding_snapshot",
            )?;
            let sink = openwepp_hillslope_output::native_daily_sink::render_native_vegetated_daily_sink_v6(&result)
                .map_err(|error| sink_commit_wire(error, "supplied_native_v3"))?;
            let publication = NativeDayPublication {
                native_daily: &config.native_daily,
                run_id: input.run_binding.run_id,
                day_ordinal: day.identity.day_ordinal,
                day_interval_id: day.identity.day_interval_id,
                utc_date: &day.identity.utc_date,
                supplied_json_sha256: &supplied_digest,
                runfile_sha256: &run_digest,
                supplied_pointer: &config.supplied_pointer,
                sink_bytes: &sink,
                v5_source: Some(&input),
                v2_source: None,
                v4_parameters: None,
            };
            if stop_after_commit {
                if index != 0 || input.days.len() < 2 {
                    return Err(admission("supplied_native_v3.restart_first_midnight"));
                }
                let day_dir = config
                    .native_daily
                    .join(input.run_binding.run_id.to_string())
                    .join("lane-000");
                fs::create_dir_all(&day_dir).map_err(|source| HillslopeCliError::Io {
                    path: day_dir.clone(),
                    source,
                })?;
                let manifest = preview_native_day_manifest(&publication)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v3"))?;
                let context = DirectSuppliedNativeV3RestartContext {
                    runfile_sha256: run_digest.clone(),
                    supplied_sha256: supplied_digest.clone(),
                    management_sha256: input.vegetated.management_sha256.clone(),
                    sidecar_sha256: input.days[0].pmet_atmosphere.sidecar_sha256.clone(),
                    committed_day_ordinal: 0,
                    committed_day_interval_id: day.identity.day_interval_id,
                    committed_sink_sha256: sha256_bytes_hex(&sink),
                    committed_day_manifest_sha256: sha256_bytes_hex(&manifest),
                };
                let native = candidate
                    .serialize_supplied_native_v3_checkpoint(0, &context)
                    .map_err(
                        |source| HillslopeCliError::SuppliedNativeGroundDirectRuntime { source },
                    )?;
                let daily: serde_json::Value = serde_json::from_slice(&sink)
                    .map_err(|_| admission("supplied_native_v3.restart_daily"))?;
                let wrapper = SuppliedNativeV4Checkpoint {
                    schema: "openwepp.supplied-native-ground.checkpoint".into(),
                    version: 4,
                    binding: input.run_binding.clone(),
                    runfile_sha256: context.runfile_sha256.clone(),
                    supplied_json_sha256: context.supplied_sha256.clone(),
                    management_sha256: context.management_sha256.clone(),
                    sidecar_sha256: context.sidecar_sha256.clone(),
                    hydraulics: input.hydraulics.clone(),
                    committed_day: day.identity.clone(),
                    native_midnight_bytes: native.as_bytes().to_vec(),
                    committed_daily: daily.clone(),
                    published: vec![SuppliedNativeV3PublishedDay {
                        identity: day.identity.clone(),
                        sink_sha256: context.committed_sink_sha256.clone(),
                        manifest_sha256: context.committed_day_manifest_sha256.clone(),
                    }],
                    next_day_seed: daily
                        .get("next_day_seed")
                        .cloned()
                        .ok_or_else(|| admission("supplied_native_v3.restart_daily"))?,
                    committed: true,
                };
                let checkpoint = serde_json::to_vec(&wrapper)
                    .map_err(|_| admission("supplied_native_v3.restart_wrapper"))?;
                let checkpoint_path =
                    day_dir.join(format!("day-{}.restart.json", day.identity.day_interval_id));
                let transaction = SuppliedNativeV3RestartTransaction {
                    schema: "openwepp.supplied-native-v3-restart-transaction-v1".into(),
                    checkpoint_sha256: sha256_bytes_hex(&checkpoint),
                    sink_sha256: sha256_bytes_hex(&sink),
                    manifest_sha256: sha256_bytes_hex(&manifest),
                    context: RestartContextV3Wire::from(&context),
                };
                let custody = SuppliedNativeV3RestartEnvelope {
                    schema: "openwepp.supplied-native-v3-restart-envelope-v1".into(),
                    checkpoint: checkpoint.clone(),
                    sink: sink.clone(),
                    manifest: manifest.clone(),
                    transaction: transaction.clone(),
                };
                let envelope_bytes = serde_json::to_vec(&custody)
                    .map_err(|_| admission("supplied_native_v3.restart_envelope"))?;
                let transaction_bytes = serde_json::to_vec(&transaction)
                    .map_err(|_| admission("supplied_native_v3.restart_marker"))?;
                let paths = RestartPaths {
                    envelope: checkpoint_path.with_extension("envelope.json"),
                    sink_stage: checkpoint_path.with_extension("sink.stage"),
                    manifest_stage: checkpoint_path.with_extension("manifest.stage"),
                    transaction: checkpoint_path.with_extension("transaction.json"),
                    marker: checkpoint_path.with_extension("marker.json"),
                    checkpoint: checkpoint_path.clone(),
                };
                let staged = StagedRestartBytes {
                    envelope: envelope_bytes,
                    checkpoint,
                    sink: sink.clone(),
                    manifest: manifest.clone(),
                    transaction: transaction_bytes,
                };
                let receipt = CheckpointReady {
                    checkpoint_sha256: transaction.checkpoint_sha256.clone(),
                    committed_day_ordinal: context.committed_day_ordinal,
                    committed_day_interval_id: context.committed_day_interval_id,
                    receipt_field: "supplied_native_v3.restart_receipt",
                };
                let sink_path = day_dir.join(format!("day-{}.json", day.identity.day_interval_id));
                let manifest_path = day_dir.join(format!(
                    "day-{}.manifest.json",
                    day.identity.day_interval_id
                ));
                stage_then_publish_stopped_prefix(
                    SuppliedRestartProtocol::V3,
                    &paths,
                    &staged,
                    &receipt,
                    || {
                        publish_native_day(&publication)
                            .map_err(|error| sink_commit_wire(error, "supplied_native_v3"))
                    },
                    || {
                        if read_regular(&sink_path)
                            .map_err(|_| admission("supplied_native_v3.restart_prefix"))?
                            != sink
                            || read_regular(&manifest_path)
                                .map_err(|_| admission("supplied_native_v3.restart_prefix"))?
                                != manifest
                        {
                            return Err(admission("supplied_native_v3.restart_prefix"));
                        }
                        Ok(())
                    },
                    || {
                        serde_json::to_vec(&SuppliedNativeV3RestartMarker {
                            schema: "openwepp.supplied-native-v3-restart-marker-v1".into(),
                            checkpoint_sha256: transaction.checkpoint_sha256.clone(),
                            context: RestartContextV3Wire::from(&context),
                        })
                        .map_err(|_| admission("supplied_native_v3.restart_marker"))
                    },
                )?;
                return Ok(Some(HillslopeRunReport {
                    output_pass: PathBuf::new(),
                    output_loss: PathBuf::new(),
                    optional_outputs: vec![checkpoint_path],
                    manifest_path: PathBuf::new(),
                    sidecar_warnings: Vec::new(),
                    native_daily_result: Some(
                        day_dir.join(format!("day-{}.json", day.identity.day_interval_id)),
                    ),
                }));
            }
            publish_native_day(&publication)
                .map_err(|error| sink_commit_wire(error, "supplied_native_v3"))?;
            let day_dir = config
                .native_daily
                .join(input.run_binding.run_id.to_string())
                .join("lane-000");
            let manifest = preview_native_day_manifest(&publication)
                .map_err(|error| sink_commit_wire(error, "supplied_native_v3"))?;
            let mut published = final_outputs.take().unwrap_or_default();
            published.files.insert(
                day_dir.join(format!("day-{}.json", day.identity.day_interval_id)),
                ValidatedPublicOutput {
                    digest: sha256_bytes_hex(&sink),
                },
            );
            published.files.insert(
                day_dir.join(format!(
                    "day-{}.manifest.json",
                    day.identity.day_interval_id
                )),
                ValidatedPublicOutput {
                    digest: sha256_bytes_hex(&manifest),
                },
            );
            final_outputs = Some(published);
            frame = candidate;
        }
        let day_dir = config
            .native_daily
            .join(input.run_binding.run_id.to_string())
            .join("lane-000");
        let optional_outputs = input
            .days
            .iter()
            .flat_map(|day| {
                [
                    day_dir.join(format!("day-{}.json", day.identity.day_interval_id)),
                    day_dir.join(format!(
                        "day-{}.manifest.json",
                        day.identity.day_interval_id
                    )),
                ]
            })
            .collect::<Vec<_>>();
        let native_daily_result = input
            .days
            .last()
            .map(|day| day_dir.join(format!("day-{}.json", day.identity.day_interval_id)));
        let outputs = final_outputs
            .take()
            .ok_or_else(|| admission("supplied_native_v3.completed_set"))?;
        if outputs.files.len() != input.days.len().saturating_mul(2) {
            return Err(admission("supplied_native_v3.completed_set"));
        }
        final_outputs = Some(outputs);
        let manifest_path = final_manifest_path;
        #[cfg(test)]
        test_mutate_before_final_manifest(&runfile_path, &config.supplied_path);
        recheck_snapshot(
            &runfile_path,
            &run_digest,
            &config.supplied_path,
            &supplied_digest,
            "supplied_native_v3.binding_snapshot",
        )?;
        #[cfg(test)]
        test_abort_after_all_daily_commits();
        write_final_manifest_v3(
            &manifest_path,
            request,
            argv,
            &runfile_path,
            &config,
            &input,
            &run_digest,
            &supplied_digest,
            final_outputs.as_ref(),
        )?;
        return Ok(Some(HillslopeRunReport {
            output_pass: PathBuf::new(),
            output_loss: PathBuf::new(),
            optional_outputs,
            manifest_path,
            sidecar_warnings: Vec::new(),
            native_daily_result,
        }));
    }
    if v2 {
        supplied_native::validate_required_nullable_presence(&supplied_bytes).map_err(admission)?;
        supplied_native::validate_v2_required_nullable_presence(&supplied_bytes)
            .map_err(admission)?;
        let input = supplied_native::decode_v2(&supplied_bytes)
            .map_err(|_| admission("supplied_native_v2.schema"))?;
        supplied_native::validate_v2_header(&input).map_err(admission)?;
        // V2 owns an additional cold envelope, but its ordinary daily inputs
        // are admitted by the exact V1 semantic/canonical predicates before a
        // Direct owner can be constructed.  The move projection cannot change
        // raw values or invoke a serializer.
        let projection = input.into_v1_projection();
        supplied_native::validate_header(&projection.common).map_err(admission)?;
        supplied_native::validate_warm_bare_semantics(&projection.common).map_err(admission)?;
        supplied_native::validate_canonical_requests(&projection.common).map_err(convert)?;
        supplied_native::validate_canonical_receipts(&projection.common).map_err(convert)?;
        let mut packets = Vec::with_capacity(projection.common.days.len());
        let mut envelopes = Vec::with_capacity(projection.common.days.len());
        let mut plants = Vec::with_capacity(projection.common.days.len());
        for (index, day) in projection.common.days.iter().enumerate() {
            packets.push(supplied_native::day_packet(&projection.common, index).map_err(convert)?);
            envelopes
                .push(supplied_native::day_envelope(&projection.common, index).map_err(convert)?);
            plants
                .push(supplied_native::qualified_plant_free(&day.plant_free_day).map_err(convert)?);
        }
        let cold_run = DirectGenericColdRunInput::try_new(
            &projection.cold_support,
            &projection.cold_days,
            &envelopes,
        )
        .map_err(|_| admission("supplied_native_v2.cold_run"))?;
        // Freshly requalified parameter custody used only to authenticate V4
        // committed sinks during recovery; checkpoint bytes never supply it.
        let fresh_column = supplied_native::initial_column(&projection.common).map_err(convert)?;
        let mut frame = supplied_native::initial_frame(&projection.common).map_err(convert)?;
        let run_digest = sha256_bytes_hex(&runfile_bytes);
        let supplied_digest = sha256_bytes_hex(&supplied_bytes);
        let (stop_after_commit, resume_checkpoint) =
            supplied_restart_option(argv, "supplied_native_v2.restart_argument")?;
        let ordinary_no_resume = resume_checkpoint.is_none();
        let final_manifest_path = request.manifest_path.clone().unwrap_or_else(|| {
            request
                .output_dir
                .join("openwepp_hillslope_run_manifest.json")
        });
        // A retained final manifest denotes a completed publication. A restart
        // checkpoint may recover a missing final marker, but may never replay a
        // completed run through the solver or accept an idempotent final retry.
        if resume_checkpoint.is_some() && final_manifest_path.exists() {
            read_regular(&final_manifest_path)
                .map_err(|_| admission("supplied_native_v2.restart_completed"))?;
            return Err(admission("supplied_native_v2.restart_completed"));
        }
        let percolation = packets
            .first()
            .and_then(|packet| packet.percolation_inputs.as_ref())
            .ok_or_else(|| admission("supplied_native_v2.restart_hydraulics"))?
            .clone();
        let subsurface = packets
            .first()
            .and_then(|packet| packet.subsurface_compute_inputs.as_ref())
            .ok_or_else(|| admission("supplied_native_v2.restart_hydraulics"))?
            .clone();
        let mut start_index = 0;
        let mut final_outputs = None;
        let mut restored_from_transaction = false;
        if let Some((checkpoint_path, expected_checkpoint_digest)) = resume_checkpoint {
            let marker_path = checkpoint_path.with_extension("marker.json");
            let envelope_path = checkpoint_path.with_extension("envelope.json");
            let envelope = match fs::read(&envelope_path) {
                Ok(bytes) => Some(validate_restart_envelope(
                    serde_json::from_slice(&bytes)
                        .map_err(|_| admission("supplied_native_v2.restart_envelope"))?,
                )?),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(source) => {
                    return Err(HillslopeCliError::Io {
                        path: envelope_path.clone(),
                        source,
                    });
                }
            };
            let checkpoint = match fs::read(&checkpoint_path) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => envelope
                    .as_ref()
                    .map(|value| value.checkpoint.clone())
                    .ok_or_else(|| HillslopeCliError::Io {
                        path: checkpoint_path.clone(),
                        source: error,
                    })?,
                Err(source) => {
                    return Err(HillslopeCliError::Io {
                        path: checkpoint_path.clone(),
                        source,
                    });
                }
            };
            if sha256_bytes_hex(&checkpoint) != expected_checkpoint_digest {
                return Err(admission("supplied_native_v2.restart_marker"));
            }
            let marker: SuppliedNativeRestartMarker = match fs::symlink_metadata(&marker_path) {
                Ok(_) => serde_json::from_slice(
                    &read_regular(&marker_path)
                        .map_err(|_| admission("supplied_native_v2.restart_marker"))?,
                )
                .map_err(|_| admission("supplied_native_v2.restart_marker"))?,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    let transaction_path = checkpoint_path.with_extension("transaction.json");
                    let transaction: SuppliedNativeRestartTransaction =
                        match fs::read(&transaction_path) {
                            Ok(bytes) => serde_json::from_slice(&bytes)
                                .map_err(|_| admission("supplied_native_v2.restart_marker"))?,
                            Err(io) if io.kind() == std::io::ErrorKind::NotFound => envelope
                                .as_ref()
                                .map(|value| value.transaction.clone())
                                .ok_or_else(|| admission("supplied_native_v2.restart_marker"))?,
                            Err(source) => {
                                return Err(HillslopeCliError::Io {
                                    path: transaction_path.clone(),
                                    source,
                                });
                            }
                        };
                    if transaction.schema != "openwepp.supplied-native-v2-restart-transaction-v1"
                        || transaction.checkpoint_sha256 != expected_checkpoint_digest
                    {
                        return Err(admission("supplied_native_v2.restart_marker"));
                    }
                    let context: DirectSuppliedNativeV2RestartContext =
                        transaction.context.clone().into();
                    if context.runfile_sha256 != run_digest
                        || context.supplied_sha256 != supplied_digest
                    {
                        return Err(admission("supplied_native_v2.restart_binding"));
                    }
                    let day = projection
                        .common
                        .days
                        .get(
                            usize::try_from(context.committed_day_ordinal)
                                .map_err(|_| admission("supplied_native_v2.restart_cursor"))?,
                        )
                        .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?;
                    let day_dir = config
                        .native_daily
                        .join(projection.common.run_binding.run_id.to_string())
                        .join("lane-000");
                    let sink_path =
                        day_dir.join(format!("day-{}.json", day.identity.day_interval_id));
                    let day_manifest_path = day_dir.join(format!(
                        "day-{}.manifest.json",
                        day.identity.day_interval_id
                    ));
                    let sink = fs::read(checkpoint_path.with_extension("sink.stage"))
                        .ok()
                        .or_else(|| envelope.as_ref().map(|value| value.sink.clone()))
                        .ok_or_else(|| admission("supplied_native_v2.restart_prefix"))?;
                    let manifest = fs::read(checkpoint_path.with_extension("manifest.stage"))
                        .ok()
                        .or_else(|| envelope.as_ref().map(|value| value.manifest.clone()))
                        .ok_or_else(|| admission("supplied_native_v2.restart_prefix"))?;
                    if sha256_bytes_hex(&sink) != transaction.sink_sha256
                        || sha256_bytes_hex(&manifest) != transaction.manifest_sha256
                        || transaction.sink_sha256 != context.committed_sink_sha256
                        || transaction.manifest_sha256 != context.committed_day_manifest_sha256
                    {
                        return Err(admission("supplied_native_v2.restart_prefix"));
                    }
                    let publication = NativeDayPublication {
                        native_daily: &config.native_daily,
                        run_id: projection.common.run_binding.run_id,
                        day_ordinal: day.identity.day_ordinal,
                        day_interval_id: day.identity.day_interval_id,
                        utc_date: &day.identity.utc_date,
                        supplied_json_sha256: &supplied_digest,
                        runfile_sha256: &run_digest,
                        supplied_pointer: &config.supplied_pointer,
                        sink_bytes: &sink,
                        v5_source: None,
                        v2_source: Some(NativeDayV2Source {
                            common: &projection.common,
                            initial_state: &fresh_column.state,
                            parameters: &fresh_column.parameters,
                            cold_source: projection
                                .cold_days
                                .get(
                                    usize::try_from(context.committed_day_ordinal).map_err(
                                        |_| admission("supplied_native_v2.restart_cursor"),
                                    )?,
                                )
                                .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?,
                            cold_day: cold_run
                                .days()
                                .get(
                                    usize::try_from(context.committed_day_ordinal).map_err(
                                        |_| admission("supplied_native_v2.restart_cursor"),
                                    )?,
                                )
                                .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?,
                        }),
                        v4_parameters: Some(&fresh_column.parameters),
                    };
                    if preview_native_day_manifest(&publication)
                        .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?
                        != manifest
                    {
                        return Err(admission("supplied_native_v2.restart_prefix"));
                    }
                    // Authenticate and restore the staged custody before any
                    // staged prefix is linked into a visible native-day path.
                    let (expected_receipt_ids, expected_request_interval_ids) =
                        qualified_restart_prefix_ids(
                            &projection.common,
                            context.committed_day_ordinal,
                        )?;
                    let expected_v4 = authenticated_v4_checkpoint_witness(
                        &sink,
                        &context.committed_sink_sha256,
                        &fresh_column.parameters,
                        context
                            .committed_day_ordinal
                            .checked_add(1)
                            .and_then(|day| day.checked_mul(48))
                            .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?,
                    )
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?;
                    let expected_v7 = authenticated_v7_checkpoint_witness(
                        &sink,
                        &context.committed_sink_sha256,
                        &fresh_column.parameters,
                        context.committed_day_ordinal,
                        context.committed_day_interval_id,
                        context
                            .committed_day_ordinal
                            .checked_add(1)
                            .and_then(|day| day.checked_mul(48))
                            .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?,
                    )
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?;
                    let restore_inputs = DirectSuppliedNativeV2RestoreInputs {
                        cold_run: &cold_run,
                        percolation: &percolation,
                        subsurface: &subsurface,
                        expected_supplied_receipt_ids: &expected_receipt_ids,
                        expected_request_interval_ids: &expected_request_interval_ids,
                        expected_v4: expected_v4.as_ref(),
                        expected_v7: expected_v7.as_ref(),
                    };
                    // Authenticate every checkpoint predicate on an isolated
                    // frame before a final-only stop may return.  A poison
                    // must retain its admission precedence without installing
                    // owner/stress state or linking staged publication.
                    let mut validation_frame = frame.clone();
                    validation_frame
                        .restore_supplied_native_v2_checkpoint_bytes(
                            0,
                            &checkpoint,
                            &context,
                            &restore_inputs,
                        )
                        .map_err(
                            |error| HillslopeCliError::SuppliedNativeGroundDirectRuntime {
                                source: error,
                            },
                        )?;
                    let next_index = usize::try_from(
                        context
                            .committed_day_ordinal
                            .checked_add(1)
                            .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?,
                    )
                    .map_err(|_| admission("supplied_native_v2.restart_cursor"))?;
                    if stop_after_commit && next_index.checked_add(1) == Some(packets.len()) {
                        return Err(admission("supplied_native_v2.restart_final_stop"));
                    }
                    frame
                        .restore_supplied_native_v2_checkpoint_bytes(
                            0,
                            &checkpoint,
                            &context,
                            &restore_inputs,
                        )
                        .map_err(
                            |error| HillslopeCliError::SuppliedNativeGroundDirectRuntime {
                                source: error,
                            },
                        )?;
                    restored_from_transaction = true;
                    let marker_context = transaction.context.clone();
                    publish_visible_then_install_marker(
                        SuppliedRestartProtocol::V2,
                        &marker_path,
                        || {
                            recover_authenticated_native_day(&publication)
                                .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))
                        },
                        || {
                            if read_regular(&sink_path)
                                .map_err(|_| admission("supplied_native_v2.restart_prefix"))?
                                != sink
                                || read_regular(&day_manifest_path)
                                    .map_err(|_| admission("supplied_native_v2.restart_prefix"))?
                                    != manifest
                            {
                                return Err(admission("supplied_native_v2.restart_prefix"));
                            }
                            Ok(())
                        },
                        || {
                            serde_json::to_vec(&SuppliedNativeRestartMarker {
                                schema: "openwepp.supplied-native-v2-restart-marker-v1".into(),
                                checkpoint_sha256: expected_checkpoint_digest.clone(),
                                context: marker_context,
                            })
                            .map_err(|_| admission("supplied_native_v2.restart_marker"))
                        },
                    )?;
                    SuppliedNativeRestartMarker {
                        schema: "openwepp.supplied-native-v2-restart-marker-v1".into(),
                        checkpoint_sha256: expected_checkpoint_digest.clone(),
                        context: transaction.context,
                    }
                }
                Err(source) => {
                    return Err(HillslopeCliError::Io {
                        path: marker_path.clone(),
                        source,
                    });
                }
            };
            if marker.schema != "openwepp.supplied-native-v2-restart-marker-v1"
                || marker.checkpoint_sha256 != expected_checkpoint_digest
            {
                return Err(admission("supplied_native_v2.restart_marker"));
            }
            let context: DirectSuppliedNativeV2RestartContext = marker.context.into();
            if context.runfile_sha256 != run_digest || context.supplied_sha256 != supplied_digest {
                return Err(admission("supplied_native_v2.restart_binding"));
            }
            let day = projection
                .common
                .days
                .get(
                    usize::try_from(context.committed_day_ordinal)
                        .map_err(|_| admission("supplied_native_v2.restart_cursor"))?,
                )
                .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?;
            let day_dir = config
                .native_daily
                .join(projection.common.run_binding.run_id.to_string())
                .join("lane-000");
            let sink_path = day_dir.join(format!("day-{}.json", day.identity.day_interval_id));
            let day_manifest_path = day_dir.join(format!(
                "day-{}.manifest.json",
                day.identity.day_interval_id
            ));
            let committed_sink = read_regular(&sink_path)
                .map_err(|_| admission("supplied_native_v2.restart_prefix"))?;
            let committed_manifest = read_regular(&day_manifest_path)
                .map_err(|_| admission("supplied_native_v2.restart_prefix"))?;
            if sha256_bytes_hex(&committed_sink) != context.committed_sink_sha256
                || sha256_bytes_hex(&committed_manifest) != context.committed_day_manifest_sha256
            {
                return Err(admission("supplied_native_v2.restart_prefix"));
            }
            let committed_publication = NativeDayPublication {
                native_daily: &config.native_daily,
                run_id: projection.common.run_binding.run_id,
                day_ordinal: day.identity.day_ordinal,
                day_interval_id: day.identity.day_interval_id,
                utc_date: &day.identity.utc_date,
                supplied_json_sha256: &supplied_digest,
                runfile_sha256: &run_digest,
                supplied_pointer: &config.supplied_pointer,
                sink_bytes: &committed_sink,
                v5_source: None,
                v2_source: Some(NativeDayV2Source {
                    common: &projection.common,
                    initial_state: &fresh_column.state,
                    parameters: &fresh_column.parameters,
                    cold_source: projection
                        .cold_days
                        .get(
                            usize::try_from(context.committed_day_ordinal)
                                .map_err(|_| admission("supplied_native_v2.restart_cursor"))?,
                        )
                        .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?,
                    cold_day: cold_run
                        .days()
                        .get(
                            usize::try_from(context.committed_day_ordinal)
                                .map_err(|_| admission("supplied_native_v2.restart_cursor"))?,
                        )
                        .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?,
                }),
                v4_parameters: Some(&fresh_column.parameters),
            };
            if preview_native_day_manifest(&committed_publication)
                .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?
                != committed_manifest
            {
                return Err(admission("supplied_native_v2.restart_prefix"));
            }
            let (expected_receipt_ids, expected_request_interval_ids) =
                qualified_restart_prefix_ids(&projection.common, context.committed_day_ordinal)?;
            let expected_v4 = authenticated_v4_checkpoint_witness(
                &committed_sink,
                &context.committed_sink_sha256,
                &fresh_column.parameters,
                context
                    .committed_day_ordinal
                    .checked_add(1)
                    .and_then(|day| day.checked_mul(48))
                    .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?,
            )
            .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?;
            let expected_v7 = authenticated_v7_checkpoint_witness(
                &committed_sink,
                &context.committed_sink_sha256,
                &fresh_column.parameters,
                context.committed_day_ordinal,
                context.committed_day_interval_id,
                context
                    .committed_day_ordinal
                    .checked_add(1)
                    .and_then(|day| day.checked_mul(48))
                    .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?,
            )
            .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?;
            let restore_inputs = DirectSuppliedNativeV2RestoreInputs {
                cold_run: &cold_run,
                percolation: &percolation,
                subsurface: &subsurface,
                expected_supplied_receipt_ids: &expected_receipt_ids,
                expected_request_interval_ids: &expected_request_interval_ids,
                expected_v4: expected_v4.as_ref(),
                expected_v7: expected_v7.as_ref(),
            };
            if !restored_from_transaction {
                let mut validation_frame = frame.clone();
                validation_frame
                    .restore_supplied_native_v2_checkpoint_bytes(
                        0,
                        &checkpoint,
                        &context,
                        &restore_inputs,
                    )
                    .map_err(
                        |error| HillslopeCliError::SuppliedNativeGroundDirectRuntime {
                            source: error,
                        },
                    )?;
            }
            let next_index = usize::try_from(
                context
                    .committed_day_ordinal
                    .checked_add(1)
                    .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?,
            )
            .map_err(|_| admission("supplied_native_v2.restart_cursor"))?;
            if stop_after_commit && next_index.checked_add(1) == Some(packets.len()) {
                return Err(admission("supplied_native_v2.restart_final_stop"));
            }
            if !restored_from_transaction {
                frame
                    .restore_supplied_native_v2_checkpoint_bytes(
                        0,
                        &checkpoint,
                        &context,
                        &restore_inputs,
                    )
                    .map_err(
                        |error| HillslopeCliError::SuppliedNativeGroundDirectRuntime {
                            source: error,
                        },
                    )?;
            }
            let mut retained = final_outputs.take().unwrap_or_default();
            retain_validated_public_output(
                &mut retained,
                sink_path.clone(),
                context.committed_sink_sha256.clone(),
            );
            retain_validated_public_output(
                &mut retained,
                day_manifest_path.clone(),
                context.committed_day_manifest_sha256.clone(),
            );
            final_outputs = Some(retained);
            start_index = usize::try_from(
                context
                    .committed_day_ordinal
                    .checked_add(1)
                    .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?,
            )
            .map_err(|_| admission("supplied_native_v2.restart_cursor"))?;
        }
        if ordinary_no_resume || final_outputs.is_some() {
            let day_dir = config
                .native_daily
                .join(projection.common.run_binding.run_id.to_string())
                .join("lane-000");
            let mut predecessor = None;
            match scan_completed_public_days(
                SuppliedRestartProtocol::V2,
                &day_dir,
                &projection.common.days,
                !ordinary_no_resume,
                |day| day.identity.day_interval_id,
                |day, sink, manifest| {
                    let value: serde_json::Value = serde_json::from_slice(sink)
                        .map_err(|_| admission("supplied_native_v2.completed_set"))?;
                    let cold = value
                        .get("cold_snow")
                        .ok_or_else(|| admission("supplied_native_v2.completed_set"))?;
                    if let Some((state, snow, cover)) = predecessor.as_ref() {
                        if !super::supplied_native_publication::v5_json_bits_eq(
                            value.get("initial_state"),
                            Some(state),
                        ) || !super::supplied_native_publication::v5_json_bits_eq(
                            cold.get("initial_snow"),
                            Some(snow),
                        ) || !super::supplied_native_publication::v5_json_bits_eq(
                            cold.get("initial_cover"),
                            Some(cover),
                        ) {
                            return Err(admission("supplied_native_v2.completed_set"));
                        }
                    }
                    let index = usize::try_from(day.identity.day_ordinal)
                        .map_err(|_| admission("supplied_native_v2.completed_set"))?;
                    let publication = NativeDayPublication {
                        native_daily: &config.native_daily,
                        run_id: projection.common.run_binding.run_id,
                        day_ordinal: day.identity.day_ordinal,
                        day_interval_id: day.identity.day_interval_id,
                        utc_date: &day.identity.utc_date,
                        supplied_json_sha256: &supplied_digest,
                        runfile_sha256: &run_digest,
                        supplied_pointer: &config.supplied_pointer,
                        sink_bytes: sink,
                        v5_source: None,
                        v2_source: Some(NativeDayV2Source {
                            common: &projection.common,
                            initial_state: &fresh_column.state,
                            parameters: &fresh_column.parameters,
                            cold_source: projection
                                .cold_days
                                .get(index)
                                .ok_or_else(|| admission("supplied_native_v2.completed_set"))?,
                            cold_day: cold_run
                                .days()
                                .get(index)
                                .ok_or_else(|| admission("supplied_native_v2.completed_set"))?,
                        }),
                        v4_parameters: Some(&fresh_column.parameters),
                    };
                    if preview_native_day_manifest(&publication)
                        .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?
                        != manifest
                    {
                        return Err(admission("supplied_native_v2.completed_set"));
                    }
                    let hours = day
                        .identity
                        .day_ordinal
                        .checked_add(1)
                        .and_then(|ordinal| ordinal.checked_mul(48))
                        .ok_or_else(|| admission("supplied_native_v2.completed_set"))?;
                    authenticated_v4_checkpoint_witness(
                        sink,
                        &sha256_bytes_hex(sink),
                        &fresh_column.parameters,
                        hours,
                    )
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?;
                    authenticated_v7_checkpoint_witness(
                        sink,
                        &sha256_bytes_hex(sink),
                        &fresh_column.parameters,
                        day.identity.day_ordinal,
                        day.identity.day_interval_id,
                        hours,
                    )
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?;
                    predecessor = Some((
                        value
                            .get("final_state")
                            .cloned()
                            .ok_or_else(|| admission("supplied_native_v2.completed_set"))?,
                        cold.get("final_snow")
                            .cloned()
                            .ok_or_else(|| admission("supplied_native_v2.completed_set"))?,
                        cold.get("final_cover")
                            .cloned()
                            .ok_or_else(|| admission("supplied_native_v2.completed_set"))?,
                    ));
                    Ok(())
                },
            )? {
                PublicDaySet::ValidComplete(outputs) => {
                    let mut retained = final_outputs.take().unwrap_or_default();
                    merge_validated_public_outputs(
                        &mut retained,
                        outputs,
                        "supplied_native_v2.completed_set",
                    )?;
                    start_index = packets.len();
                    final_outputs = Some(retained);
                }
                PublicDaySet::ValidConsecutivePrefix(outputs) => {
                    let mut retained = final_outputs.take().unwrap_or_default();
                    merge_validated_public_outputs(
                        &mut retained,
                        outputs,
                        "supplied_native_v2.completed_set",
                    )?;
                    final_outputs = Some(retained);
                }
                PublicDaySet::Empty => {}
            }
        }
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        for index in start_index..packets.len() {
            recheck_snapshot(
                &runfile_path,
                &run_digest,
                &config.supplied_path,
                &supplied_digest,
                "supplied_native_v2.binding_snapshot",
            )?;
            let mut candidate = frame.clone();
            #[cfg(test)]
            test_observe_solver_invocation(index);
            let result = executor
                .run_supplied_native_v2_daily_packet(
                    &mut candidate,
                    &packets[index],
                    &plants[index],
                    &envelopes[index],
                    &cold_run.days()[index],
                )
                .map_err(
                    |error| HillslopeCliError::SuppliedNativeGroundDirectRuntime { source: error },
                )?;
            #[cfg(test)]
            test_observe_endpoint_consumption(index);
            #[cfg(test)]
            test_mutate_after_candidate(index, packets.len(), &runfile_path, &config.supplied_path);
            recheck_snapshot(
                &runfile_path,
                &run_digest,
                &config.supplied_path,
                &supplied_digest,
                "supplied_native_v2.binding_snapshot",
            )?;
            let sink = if result.has_litter_phase_continuation() {
                openwepp_hillslope_output::native_daily_sink::render_native_daily_sink_v7(&result)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?
            } else if result.has_common_node_continuation() {
                openwepp_hillslope_output::native_daily_sink::render_native_daily_sink_v4(&result)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?
            } else if result.has_phase_continuation() {
                openwepp_hillslope_output::native_daily_sink::render_native_daily_sink_v3(&result)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?
            } else {
                openwepp_hillslope_output::native_daily_sink::render_native_daily_sink_v2(&result)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?
            };
            let identity = &projection.common.days[index].identity;
            let publication = NativeDayPublication {
                native_daily: &config.native_daily,
                run_id: projection.common.run_binding.run_id,
                day_ordinal: identity.day_ordinal,
                day_interval_id: identity.day_interval_id,
                utc_date: &identity.utc_date,
                supplied_json_sha256: &supplied_digest,
                runfile_sha256: &run_digest,
                supplied_pointer: &config.supplied_pointer,
                sink_bytes: &sink,
                v5_source: None,
                v2_source: Some(NativeDayV2Source {
                    common: &projection.common,
                    initial_state: &fresh_column.state,
                    parameters: &fresh_column.parameters,
                    cold_source: projection
                        .cold_days
                        .get(index)
                        .ok_or_else(|| admission("supplied_native_v2.cold_run"))?,
                    cold_day: cold_run
                        .days()
                        .get(index)
                        .ok_or_else(|| admission("supplied_native_v2.cold_run"))?,
                }),
                v4_parameters: (result.has_common_node_continuation()
                    || result.has_litter_phase_continuation())
                .then(|| result.result().inventory().admitted_parameters()),
            };
            if stop_after_commit {
                let manifest_bytes = preview_native_day_manifest(&publication)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?;
                let day_dir = config
                    .native_daily
                    .join(projection.common.run_binding.run_id.to_string())
                    .join("lane-000");
                fs::create_dir_all(&day_dir).map_err(|source| HillslopeCliError::Io {
                    path: day_dir.clone(),
                    source,
                })?;
                let context = DirectSuppliedNativeV2RestartContext {
                    runfile_sha256: run_digest.clone(),
                    supplied_sha256: supplied_digest.clone(),
                    committed_day_ordinal: identity.day_ordinal,
                    committed_day_interval_id: identity.day_interval_id,
                    committed_sink_sha256: sha256_bytes_hex(&sink),
                    committed_day_manifest_sha256: sha256_bytes_hex(&manifest_bytes),
                };
                let checkpoint = candidate
                    .serialize_supplied_native_v2_checkpoint(0, &context)
                    .map_err(
                        |error| HillslopeCliError::SuppliedNativeGroundDirectRuntime {
                            source: error,
                        },
                    )?;
                let checkpoint_path =
                    day_dir.join(format!("day-{}.restart.json", identity.day_interval_id));
                let sink_stage = checkpoint_path.with_extension("sink.stage");
                let manifest_stage = checkpoint_path.with_extension("manifest.stage");
                let transaction_path = checkpoint_path.with_extension("transaction.json");
                let envelope_path = checkpoint_path.with_extension("envelope.json");
                let transaction = SuppliedNativeRestartTransaction {
                    schema: "openwepp.supplied-native-v2-restart-transaction-v1".into(),
                    checkpoint_sha256: sha256_bytes_hex(checkpoint.as_bytes()),
                    sink_sha256: sha256_bytes_hex(&sink),
                    manifest_sha256: sha256_bytes_hex(&manifest_bytes),
                    context: RestartContextWire::from(&context),
                };
                let envelope = SuppliedNativeRestartEnvelope {
                    schema: "openwepp.supplied-native-v2-restart-envelope-v1".into(),
                    checkpoint: checkpoint.as_bytes().to_vec(),
                    sink: sink.clone(),
                    manifest: manifest_bytes.clone(),
                    transaction: SuppliedNativeRestartTransaction {
                        schema: transaction.schema.clone(),
                        checkpoint_sha256: transaction.checkpoint_sha256.clone(),
                        sink_sha256: transaction.sink_sha256.clone(),
                        manifest_sha256: transaction.manifest_sha256.clone(),
                        context: transaction.context.clone(),
                    },
                };
                let envelope_bytes = serde_json::to_vec(&envelope)
                    .map_err(|_| admission("supplied_native_v2.restart_marker"))?;
                let bytes = serde_json::to_vec(&transaction)
                    .map_err(|_| admission("supplied_native_v2.restart_marker"))?;
                let paths = RestartPaths {
                    checkpoint: checkpoint_path.clone(),
                    envelope: envelope_path,
                    sink_stage,
                    manifest_stage,
                    transaction: transaction_path,
                    marker: checkpoint_path.with_extension("marker.json"),
                };
                let staged = StagedRestartBytes {
                    envelope: envelope_bytes,
                    checkpoint: checkpoint.as_bytes().to_vec(),
                    sink: sink.clone(),
                    manifest: manifest_bytes.clone(),
                    transaction: bytes,
                };
                let receipt = CheckpointReady {
                    checkpoint_sha256: transaction.checkpoint_sha256.clone(),
                    committed_day_ordinal: context.committed_day_ordinal,
                    committed_day_interval_id: context.committed_day_interval_id,
                    receipt_field: "supplied_native_v2.restart_receipt",
                };
                let sink_path = day_dir.join(format!("day-{}.json", identity.day_interval_id));
                let day_manifest_path =
                    day_dir.join(format!("day-{}.manifest.json", identity.day_interval_id));
                let marker_path = checkpoint_path.with_extension("marker.json");
                stage_then_publish_stopped_prefix(
                    SuppliedRestartProtocol::V2,
                    &paths,
                    &staged,
                    &receipt,
                    || {
                        publish_native_day(&publication)
                            .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))
                    },
                    || {
                        if sha256_file_hex(&sink_path)
                            .map_err(|_| admission("supplied_native_v2.restart_prefix"))?
                            != context.committed_sink_sha256
                            || sha256_file_hex(&day_manifest_path)
                                .map_err(|_| admission("supplied_native_v2.restart_prefix"))?
                                != context.committed_day_manifest_sha256
                        {
                            return Err(admission("supplied_native_v2.restart_prefix"));
                        }
                        Ok(())
                    },
                    || {
                        // The context was captured before publication and the
                        // exact visible pair was checked against it above. A
                        // second visible-path read here could bless a raced
                        // replacement after that check.
                        serde_json::to_vec(&SuppliedNativeRestartMarker {
                            schema: "openwepp.supplied-native-v2-restart-marker-v1".into(),
                            checkpoint_sha256: transaction.checkpoint_sha256.clone(),
                            context: RestartContextWire::from(&context),
                        })
                        .map_err(|_| admission("supplied_native_v2.restart_marker"))
                    },
                )?;
                return Ok(Some(HillslopeRunReport {
                    output_pass: PathBuf::new(),
                    output_loss: PathBuf::new(),
                    optional_outputs: vec![checkpoint_path, marker_path],
                    manifest_path: PathBuf::new(),
                    sidecar_warnings: Vec::new(),
                    native_daily_result: Some(sink_path),
                }));
            }
            publish_native_day(&publication)
                .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?;
            let manifest = preview_native_day_manifest(&publication)
                .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?;
            let day_dir = config
                .native_daily
                .join(projection.common.run_binding.run_id.to_string())
                .join("lane-000");
            let mut published = final_outputs.take().unwrap_or_default();
            let sink_path = day_dir.join(format!("day-{}.json", identity.day_interval_id));
            let day_manifest_path =
                day_dir.join(format!("day-{}.manifest.json", identity.day_interval_id));
            published.files.insert(
                sink_path.clone(),
                ValidatedPublicOutput {
                    digest: sha256_bytes_hex(&sink),
                },
            );
            published.files.insert(
                day_manifest_path.clone(),
                ValidatedPublicOutput {
                    digest: sha256_bytes_hex(&manifest),
                },
            );
            final_outputs = Some(published);
            frame = candidate;
            #[cfg(test)]
            test_mutate_after_day_commit(index, &runfile_path, &config.supplied_path);
        }
        let manifest_path = final_manifest_path;
        let outputs = final_outputs
            .take()
            .ok_or_else(|| admission("supplied_native_v2.completed_set"))?;
        if outputs.files.len() != projection.common.days.len().saturating_mul(2) {
            return Err(admission("supplied_native_v2.completed_set"));
        }
        final_outputs = Some(outputs);
        #[cfg(test)]
        test_mutate_before_final_manifest(&runfile_path, &config.supplied_path);
        recheck_snapshot(
            &runfile_path,
            &run_digest,
            &config.supplied_path,
            &supplied_digest,
            "supplied_native_v2.binding_snapshot",
        )?;
        #[cfg(test)]
        test_abort_after_all_daily_commits();
        write_final_manifest(
            &manifest_path,
            request,
            argv,
            &runfile_path,
            &config,
            &projection.common,
            &run_digest,
            &supplied_digest,
            "supplied_native_v2",
            final_outputs.as_ref(),
        )?;
        let day_dir = config
            .native_daily
            .join(projection.common.run_binding.run_id.to_string())
            .join("lane-000");
        let output_paths = projection
            .common
            .days
            .iter()
            .flat_map(|day| {
                [
                    day_dir.join(format!("day-{}.json", day.identity.day_interval_id)),
                    day_dir.join(format!(
                        "day-{}.manifest.json",
                        day.identity.day_interval_id
                    )),
                ]
            })
            .collect::<Vec<_>>();
        let native_daily_result = output_paths
            .iter()
            .rev()
            .find(|path| {
                path.extension().and_then(|x| x.to_str()) == Some("json")
                    && !path.to_string_lossy().ends_with(".manifest.json")
            })
            .cloned();
        return Ok(Some(HillslopeRunReport {
            output_pass: PathBuf::new(),
            output_loss: PathBuf::new(),
            optional_outputs: output_paths,
            manifest_path,
            sidecar_warnings: Vec::new(),
            native_daily_result,
        }));
    }
    supplied_native::validate_required_nullable_presence(&supplied_bytes).map_err(admission)?;
    let input: SuppliedNativeGroundRunV1 =
        supplied_native::decode(&supplied_bytes).map_err(|error| {
            if error.to_string().starts_with("unknown field ") {
                admission("supplied_native_v1.unknown_field")
            } else {
                admission("supplied_native_v1.schema")
            }
        })?;
    supplied_native::validate_header(&input).map_err(admission)?;
    supplied_native::validate_warm_bare_semantics(&input).map_err(admission)?;
    supplied_native::validate_canonical_requests(&input).map_err(convert)?;
    supplied_native::validate_canonical_receipts(&input).map_err(convert)?;

    // Complete all typed projections before the owner exists.
    let mut packets = Vec::with_capacity(input.days.len());
    let mut envelopes = Vec::with_capacity(input.days.len());
    let mut plants = Vec::with_capacity(input.days.len());
    for (index, day) in input.days.iter().enumerate() {
        packets.push(supplied_native::day_packet(&input, index).map_err(convert)?);
        envelopes.push(supplied_native::day_envelope(&input, index).map_err(convert)?);
        plants.push(supplied_native::qualified_plant_free(&day.plant_free_day).map_err(convert)?);
    }
    let mut frame = supplied_native::initial_frame(&input).map_err(convert)?;
    let run_digest = sha256_bytes_hex(&runfile_bytes);
    let supplied_digest = sha256_bytes_hex(&supplied_bytes);
    let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
    for index in 0..input.days.len() {
        recheck_snapshot(
            &runfile_path,
            &run_digest,
            &config.supplied_path,
            &supplied_digest,
            "supplied_native_v1.binding_snapshot",
        )?;
        let mut candidate = frame.clone();
        let result = executor
            .run_supplied_native_daily_packet(
                &mut candidate,
                &packets[index],
                &plants[index],
                &envelopes[index],
            )
            .map_err(
                |error| HillslopeCliError::SuppliedNativeGroundDirectRuntime { source: error },
            )?;
        // Candidate execution is intentionally outside the raw-byte snapshot:
        // reject a raced input before it can become a published day.
        #[cfg(test)]
        test_mutate_after_candidate(
            index,
            input.days.len(),
            &runfile_path,
            &config.supplied_path,
        );
        recheck_snapshot(
            &runfile_path,
            &run_digest,
            &config.supplied_path,
            &supplied_digest,
            "supplied_native_v1.binding_snapshot",
        )?;
        let sink = openwepp_hillslope_output::native_daily_sink::render_native_daily_sink(&result)
            .map_err(sink_commit)?;
        let identity = &input.days[index].identity;
        publish_native_day(&NativeDayPublication {
            native_daily: &config.native_daily,
            run_id: input.run_binding.run_id,
            day_ordinal: identity.day_ordinal,
            day_interval_id: identity.day_interval_id,
            utc_date: &identity.utc_date,
            supplied_json_sha256: &supplied_digest,
            runfile_sha256: &run_digest,
            supplied_pointer: &config.supplied_pointer,
            sink_bytes: &sink,
            v5_source: None,
            v2_source: None,
            v4_parameters: None,
        })
        .map_err(sink_commit)?;
        frame = candidate;
        #[cfg(test)]
        test_mutate_after_day_commit(index, &runfile_path, &config.supplied_path);
    }
    let manifest_path = request.manifest_path.clone().unwrap_or_else(|| {
        request
            .output_dir
            .join("openwepp_hillslope_run_manifest.json")
    });
    #[cfg(test)]
    test_mutate_before_final_manifest(&runfile_path, &config.supplied_path);
    recheck_snapshot(
        &runfile_path,
        &run_digest,
        &config.supplied_path,
        &supplied_digest,
        "supplied_native_v1.binding_snapshot",
    )?;
    write_final_manifest(
        &manifest_path,
        request,
        argv,
        &runfile_path,
        &config,
        &input,
        &run_digest,
        &supplied_digest,
        "supplied_native_v1",
        None,
    )?;
    let day_dir = config
        .native_daily
        .join(input.run_binding.run_id.to_string())
        .join("lane-000");
    let output_paths = input
        .days
        .iter()
        .flat_map(|day| {
            [
                day_dir.join(format!("day-{}.json", day.identity.day_interval_id)),
                day_dir.join(format!(
                    "day-{}.manifest.json",
                    day.identity.day_interval_id
                )),
            ]
        })
        .collect::<Vec<_>>();
    let native_daily_result = output_paths
        .iter()
        .rev()
        .find(|path| {
            path.extension().and_then(|x| x.to_str()) == Some("json")
                && !path.to_string_lossy().ends_with(".manifest.json")
        })
        .cloned();
    let _ = config.run_name;
    Ok(Some(HillslopeRunReport {
        output_pass: PathBuf::new(),
        output_loss: PathBuf::new(),
        optional_outputs: output_paths,
        manifest_path,
        sidecar_warnings: Vec::new(),
        native_daily_result,
    }))
}

#[cfg(test)]
thread_local! {
    static SNAPSHOT_MUTATION: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    static RESTART_INTERRUPT: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    static SOLVER_INVOCATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static TEST_RECEIPT_FAILURE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    static REPLACE_VALIDATED_OUTPUT_BEFORE_FINAL_INSTALL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static REPLACE_VALIDATED_EXTERNAL_OUTPUT_BEFORE_FINAL_INSTALL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
#[cfg(test)]
struct FailingReceiptWriter {
    mode: u8,
}
#[cfg(test)]
impl Write for FailingReceiptWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.mode == 1 {
            Err(std::io::Error::other(
                "injected checkpoint receipt write failure",
            ))
        } else {
            Ok(bytes.len())
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        if self.mode == 2 {
            Err(std::io::Error::other(
                "injected checkpoint receipt flush failure",
            ))
        } else {
            Ok(())
        }
    }
}
#[cfg(test)]
fn set_test_receipt_failure(value: u8) {
    TEST_RECEIPT_FAILURE.with(|fault| fault.set(value));
}
#[cfg(test)]
pub(crate) const TEST_MUTATE_SUPPLIED_AFTER_DAY_ONE: u8 = 1;
#[cfg(test)]
pub(crate) const TEST_MUTATE_RUNFILE_AFTER_DAY_ONE: u8 = 2;
#[cfg(test)]
pub(crate) const TEST_MUTATE_SUPPLIED_AFTER_FINAL_CANDIDATE: u8 = 3;
#[cfg(test)]
pub(crate) const TEST_MUTATE_RUNFILE_BEFORE_FINAL_MANIFEST: u8 = 4;
#[cfg(test)]
pub(crate) const TEST_MUTATE_RUNFILE_AFTER_FINAL_CANDIDATE: u8 = 5;
#[cfg(test)]
pub(crate) const TEST_MUTATE_SUPPLIED_BEFORE_FINAL_MANIFEST: u8 = 6;
#[cfg(test)]
pub(crate) const TEST_MUTATE_SUPPLIED_BEFORE_MARKERLESS_RECOVERY: u8 = 7;
#[cfg(test)]
pub(crate) const TEST_MUTATE_RUNFILE_BEFORE_MARKERLESS_RECOVERY: u8 = 8;
#[cfg(test)]
pub(crate) const TEST_RESTART_INTERRUPT_AFTER_STAGE: u8 = 1;
#[cfg(test)]
pub(crate) const TEST_RESTART_INTERRUPT_AFTER_SINK_LINK: u8 = 2;
#[cfg(test)]
pub(crate) const TEST_RESTART_INTERRUPT_BEFORE_MARKER: u8 = 3;
#[cfg(test)]
pub(crate) const TEST_RESTART_INTERRUPT_AFTER_ENVELOPE: u8 = 4;
#[cfg(test)]
pub(crate) const TEST_RESTART_INTERRUPT_AFTER_CHECKPOINT: u8 = 5;
#[cfg(test)]
pub(crate) const TEST_RESTART_INTERRUPT_AFTER_SINK_STAGE: u8 = 6;
#[cfg(test)]
pub(crate) const TEST_RESTART_INTERRUPT_AFTER_MANIFEST_STAGE: u8 = 7;
#[cfg(test)]
pub(crate) fn set_test_snapshot_mutation(boundary: u8) {
    SNAPSHOT_MUTATION.with(|value| value.set(boundary));
}
#[cfg(test)]
pub(crate) fn set_test_restart_interrupt(boundary: u8) {
    RESTART_INTERRUPT.with(|value| value.set(boundary));
}
#[cfg(test)]
fn test_solver_invocations() -> usize {
    SOLVER_INVOCATIONS.with(std::cell::Cell::get)
}
#[cfg(test)]
fn reset_test_solver_invocations() {
    SOLVER_INVOCATIONS.with(|value| value.set(0));
}
#[cfg(test)]
fn set_test_replace_validated_output_before_final_install(enabled: bool) {
    REPLACE_VALIDATED_OUTPUT_BEFORE_FINAL_INSTALL.with(|value| value.set(enabled));
}
#[cfg(test)]
fn set_test_replace_validated_external_output_before_final_install(enabled: bool) {
    REPLACE_VALIDATED_EXTERNAL_OUTPUT_BEFORE_FINAL_INSTALL.with(|value| value.set(enabled));
}
#[cfg(test)]
fn test_replace_validated_output_before_final_install(
    outputs: &ValidatedPublicOutputsSnapshot,
) -> Result<(), HillslopeCliError> {
    let external =
        REPLACE_VALIDATED_EXTERNAL_OUTPUT_BEFORE_FINAL_INSTALL.with(std::cell::Cell::get);
    if !external && !REPLACE_VALIDATED_OUTPUT_BEFORE_FINAL_INSTALL.with(std::cell::Cell::get) {
        return Ok(());
    }
    let (path, _) = if external {
        outputs.external_files.iter().find(|(path, _)| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("day-"))
        })
    } else {
        outputs.files.iter().next()
    }
    .ok_or_else(|| native("missing validated output for test replacement"))?;
    let mut bytes = fs::read(path).map_err(|source| HillslopeCliError::Io {
        path: path.clone(),
        source,
    })?;
    bytes.extend_from_slice(b"\nreplacement-after-complete-set");
    fs::write(path, bytes).map_err(|source| HillslopeCliError::Io {
        path: path.clone(),
        source,
    })
}
#[cfg(test)]
fn test_abort_after_all_daily_commits() {
    if std::env::var_os("OPENWEPP_TEST_SUPPLIED_FINAL_ABORT").is_none() {
        return;
    }
    let counts =
        openwepp_hillslope_orchestrator::test_instrumentation::actual_solver_entry_counts();
    eprintln!(
        "{}",
        serde_json::json!({
            "ordinary_final_abort": true,
            "native_ground": counts.native_ground,
            "generic_cold_clock": counts.generic_cold_clock,
            "hourly_soil_transport": counts.hourly_soil_transport,
        })
    );
    std::process::abort();
}
#[cfg(test)]
fn test_restart_interrupt(boundary: u8) -> bool {
    if std::env::var("OPENWEPP_TEST_SUPPLIED_RESTART_ABORT")
        .ok()
        .and_then(|value| value.parse::<u8>().ok())
        == Some(boundary)
    {
        // Test-binary child only: model an abrupt process loss rather than an
        // ordinary returned error. This code is absent from production builds.
        std::process::abort();
    }
    RESTART_INTERRUPT.with(|value| value.get() == boundary)
}
#[cfg(test)]
fn test_observe_solver_invocation(day_index: usize) {
    SOLVER_INVOCATIONS.with(|value| value.set(value.get().saturating_add(1)));
    let Ok(path) = std::env::var("OPENWEPP_TEST_SUPPLIED_RESTART_OBSERVER") else {
        return;
    };
    let line = format!("day_index={day_index} first_clock={}\n", day_index * 48);
    let mut output = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("test solver observer");
    output
        .write_all(line.as_bytes())
        .expect("test solver observer write");
}

#[cfg(test)]
fn test_observe_endpoint_consumption(day_index: usize) {
    let Ok(path) = std::env::var("OPENWEPP_TEST_SUPPLIED_RESTART_OBSERVER") else {
        return;
    };
    // This follows successful real packet execution, so it records a committed
    // endpoint consumption rather than packet dispatch alone.
    let mut output = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("test endpoint observer");
    output
        .write_all(format!("endpoint_clock={} consumed=1\n", day_index * 48 + 47).as_bytes())
        .expect("test endpoint observer write");
}
#[cfg(test)]
fn mutate_raw_snapshot(path: &Path) {
    let mut bytes = fs::read(path).expect("test snapshot input");
    bytes.extend_from_slice(b"\n# test snapshot mutation\n");
    fs::write(path, bytes).expect("test snapshot mutation write");
}

#[cfg(test)]
fn replace_consumer_checkpoint_token(
    checkpoint_text: &str,
    needle: &str,
    replacement: &str,
) -> String {
    let field = "\"consumer_checkpoint\":";
    let value_start = checkpoint_text
        .find(field)
        .expect("consumer checkpoint field")
        + field.len();
    let value_end = checkpoint_text[value_start..]
        .find(']')
        .map(|offset| value_start + offset + 1)
        .expect("consumer checkpoint byte vector end");
    let encoded = &checkpoint_text[value_start..value_end];
    let bytes: Vec<u8> = serde_json::from_str(encoded).expect("consumer checkpoint byte vector");
    let consumer = String::from_utf8(bytes).expect("consumer checkpoint UTF-8");
    assert_eq!(consumer.matches(needle).count(), 1, "consumer token");
    let changed = consumer.replacen(needle, replacement, 1);
    let replacement = serde_json::to_string(&changed.into_bytes())
        .expect("consumer checkpoint byte vector serialization");
    format!(
        "{}{}{}",
        &checkpoint_text[..value_start],
        replacement,
        &checkpoint_text[value_end..]
    )
}
#[cfg(test)]
fn test_mutate_after_candidate(index: usize, day_count: usize, runfile: &Path, supplied: &Path) {
    if index + 1 != day_count {
        return;
    }
    SNAPSHOT_MUTATION.with(|value| match value.get() {
        TEST_MUTATE_SUPPLIED_AFTER_FINAL_CANDIDATE => mutate_raw_snapshot(supplied),
        TEST_MUTATE_RUNFILE_AFTER_FINAL_CANDIDATE => mutate_raw_snapshot(runfile),
        _ => {}
    });
}
#[cfg(test)]
fn test_mutate_after_day_commit(index: usize, runfile: &Path, supplied: &Path) {
    if index != 0 {
        return;
    }
    SNAPSHOT_MUTATION.with(|value| match value.get() {
        TEST_MUTATE_SUPPLIED_AFTER_DAY_ONE => mutate_raw_snapshot(supplied),
        TEST_MUTATE_RUNFILE_AFTER_DAY_ONE => mutate_raw_snapshot(runfile),
        _ => {}
    });
}
#[cfg(test)]
fn test_mutate_before_final_manifest(runfile: &Path, supplied: &Path) {
    SNAPSHOT_MUTATION.with(|value| match value.get() {
        TEST_MUTATE_RUNFILE_BEFORE_FINAL_MANIFEST => mutate_raw_snapshot(runfile),
        TEST_MUTATE_SUPPLIED_BEFORE_FINAL_MANIFEST => mutate_raw_snapshot(supplied),
        _ => {}
    });
}
#[cfg(test)]
fn test_mutate_before_markerless_recovery(runfile: &Path, supplied: &Path) {
    SNAPSHOT_MUTATION.with(|value| match value.get() {
        TEST_MUTATE_SUPPLIED_BEFORE_MARKERLESS_RECOVERY => mutate_raw_snapshot(supplied),
        TEST_MUTATE_RUNFILE_BEFORE_MARKERLESS_RECOVERY => mutate_raw_snapshot(runfile),
        _ => {}
    });
}

#[allow(clippy::too_many_arguments)]
#[expect(
    clippy::collapsible_if,
    reason = "The outer composite admission and inner capsule-recovery branch are deliberately separated custody stages."
)]
#[allow(
    clippy::too_many_lines,
    reason = "The connected execution transaction deliberately retains its atomic stages together."
)]
fn execute_v4_connected(
    request: &HillslopeRunRequest,
    argv: &[String],
    runfile_path: &Path,
    runfile_bytes: &[u8],
    config: &NativeRunfile,
    supplied_bytes: &[u8],
) -> Result<Option<HillslopeRunReport>, HillslopeCliError> {
    let input = supplied_native::decode_v4(supplied_bytes)
        .map_err(|_| admission("supplied_native_v4.schema"))?;
    supplied_native::validate_v4_header(&input)
        .map_err(|_| admission("supplied_native_v4.header"))?;
    let (stop_after_commit, resume) =
        supplied_restart_option(argv, "supplied_native_v4.restart_argument")?;
    if (stop_after_commit || resume.is_some())
        && (input.lanes[0].days.len() < 2 || input.lanes[1].days.len() < 2)
    {
        return Err(admission("supplied_native_v4.restart_first_midnight"));
    }
    let run_digest = sha256_bytes_hex(runfile_bytes);
    let supplied_digest = sha256_bytes_hex(supplied_bytes);
    let native_receiver_profile_sha256 = config
        .watershed_receiver_profile
        .as_ref()
        .map(|path| {
            sha256_file_hex(path)
                .map_err(|_| admission("supplied_native_v4.native_hbp.receiver_profile"))
        })
        .transpose()?;
    if let Some(path) = &config.native_hbp
        && path.extension().and_then(|extension| extension.to_str()) != Some("hbp")
    {
        return Err(admission("supplied_native_v4.native_hbp.output"));
    }
    let _ = native_receiver_profile_sha256;
    let watershed_erosion_handoff = config
        .watershed_erosion_handoff
        .as_deref()
        .map(|path| admit_native_watershed_erosion_handoff(path, &supplied_digest, &input))
        .transpose()?;
    let watershed_wave1_lanes = watershed_erosion_handoff
        .as_ref()
        .map(|handoff| native_watershed_wave1_seeds(request, handoff, &input))
        .transpose()?;
    #[expect(
        clippy::float_cmp,
        reason = "Equal-width admission is an authenticated receiver-profile identity."
    )]
    if let Some(lanes) = &watershed_wave1_lanes {
        if lanes[0].seed.field_width_m != lanes[1].seed.field_width_m {
            return Err(admission(
                "supplied_native_v4.watershed_erosion_handoff.equal_width",
            ));
        }
    }
    let mut watershed_erosion_carries = match watershed_wave1_lanes.as_ref() {
        Some(lanes) => Some([
            openwepp_hillslope_orchestrator::DirectErosionRuntimeCarry::seed_with_initial_state(
                lanes[0].initial_rfcum_m,
                lanes[0].initial_daydis,
                lanes[0].initial_rill_width_m,
            )
            .map_err(|source| HillslopeCliError::SuppliedNativeGroundDirectRuntime { source })?,
            openwepp_hillslope_orchestrator::DirectErosionRuntimeCarry::seed_with_initial_state(
                lanes[1].initial_rfcum_m,
                lanes[1].initial_daydis,
                lanes[1].initial_rill_width_m,
            )
            .map_err(|source| HillslopeCliError::SuppliedNativeGroundDirectRuntime { source })?,
        ]),
        None => None,
    };
    let final_manifest_path = request.manifest_path.clone().unwrap_or_else(|| {
        request
            .output_dir
            .join("openwepp_hillslope_run_manifest.json")
    });
    if final_manifest_path.exists() {
        return Err(admission("supplied_native_v4.completed"));
    }
    let pair_dir = config
        .native_daily
        .join(input.lanes[0].binding.run_id.to_string())
        .join("connected-pair");
    fs::create_dir_all(&pair_dir).map_err(|source| HillslopeCliError::Io {
        path: pair_dir.clone(),
        source,
    })?;
    let erosion_dir = pair_dir
        .parent()
        .ok_or_else(|| admission("supplied_native_v4.watershed_erosion_handoff.result"))?
        .join("native-wave1-erosion");
    // Composite custody never shares the public pair-discovery directory:
    // only authenticated complete HBP reaches a watershed consumer.
    let composite_dir = pair_dir
        .parent()
        .ok_or_else(|| admission("supplied_native_v4.composite.namespace"))?
        .join("native-wave1-composite");
    let capsule_path = composite_dir.join("final-native-capsule.json");
    let capsule_present = match fs::symlink_metadata(&capsule_path) {
        Ok(metadata) if metadata.file_type().is_file() => true,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Ok(_) | Err(_) => return Err(admission("supplied_native_v4.composite.final_retry")),
    };
    // A terminal capsule is owned exclusively by ordinary completed-set retry.
    // An explicit prefix resume must never reinterpret terminal custody as a
    // valid nonfinal checkpoint, including when the capsule is malformed.
    if resume.is_some() && watershed_wave1_lanes.is_some() && capsule_present {
        return Err(admission("supplied_native_v4.composite.final_retry"));
    }
    // An authenticated explicit restart only proves the committed prefix.  It
    // cannot authenticate a terminal candidate, marker, erosion object, or
    // HBP without the terminal capsule, so orphan-terminal triage must happen
    // before either fresh execution or restore.
    if !capsule_present && watershed_wave1_lanes.is_some() {
        let final_day = input.lanes[0]
            .days
            .last()
            .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?;
        let mut terminal_artifacts = vec![
            composite_dir.join("final-native-hbp.stage"),
            composite_dir.join("final-native-capsule.marker.json"),
            pair_dir.join(format!("day-{}.json", final_day.identity.day_interval_id)),
            erosion_dir.join(format!("day-{}.json", final_day.identity.day_interval_id)),
        ];
        if let Some(hbp) = config.native_hbp.as_ref() {
            terminal_artifacts.push(hbp.clone());
        }
        if terminal_artifacts.iter().any(|path| {
            !matches!(
                fs::symlink_metadata(path),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound
            )
        }) {
            return Err(admission("supplied_native_v4.composite.final_retry"));
        }
    }
    // The creation receipt is a committed provenance value, not a final-HBP
    // decoration. Allocate it before any prefix checkpoint so a resume/retry
    // cannot relabel the same generation with a fresh clock value.
    let native_hbp_created_utc = if capsule_present {
        let capsule: SuppliedNativeWave1TerminalCapsule = serde_json::from_slice(
            &read_regular(&capsule_path)
                .map_err(|_| admission("supplied_native_v4.composite.final_retry"))?,
        )
        .map_err(|_| admission("supplied_native_v4.composite.final_retry"))?;
        Some(capsule.created_utc)
    } else if let Some(path) = &config.native_hbp {
        let creation_path = path.with_extension("hbp.creation-utc");
        if let Some(parent) = creation_path.parent() {
            fs::create_dir_all(parent).map_err(|source| {
                HillslopeCliError::OutputDirectoryCreate {
                    path: parent.to_path_buf(),
                    source,
                }
            })?;
        }
        let clock_utc =
            utc_now_rfc3339().map_err(|_| admission("supplied_native_v4.native_hbp.creation"))?;
        let created_once = clock_utc
            .split_once('.')
            .map_or(clock_utc.clone(), |(seconds, _)| format!("{seconds}Z"));
        let bytes = match atomic_create_only(&creation_path, created_once.as_bytes())
            .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))?
        {
            AtomicCreateOnly::Created | AtomicCreateOnly::AlreadyExists => {
                read_regular(&creation_path)
                    .map_err(|_| admission("supplied_native_v4.native_hbp.creation"))?
            }
        };
        Some(
            String::from_utf8(bytes)
                .map_err(|_| admission("supplied_native_v4.native_hbp.creation"))?,
        )
    } else {
        None
    };
    if resume.is_none() && watershed_wave1_lanes.is_some() {
        if capsule_present {
            let capsule_bytes = read_regular(&capsule_path)
                .map_err(|_| admission("supplied_native_v4.composite.final_retry"))?;
            let capsule: SuppliedNativeWave1TerminalCapsule =
                serde_json::from_slice(&capsule_bytes)
                    .map_err(|_| admission("supplied_native_v4.composite.final_retry"))?;
            let hbp = config
                .native_hbp
                .as_ref()
                .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?;
            if capsule.schema != "openwepp.supplied-native-wave1-terminal-capsule"
                || capsule.version != 1
                || capsule.runfile_sha256 != run_digest
                || capsule.supplied_sha256 != supplied_digest
                || capsule.final_pair_sha256 != sha256_bytes_hex(&capsule.final_pair)
                || capsule.final_erosion_sha256 != sha256_bytes_hex(&capsule.final_erosion)
                || capsule.native_hbp_sha256 != sha256_bytes_hex(&capsule.native_hbp)
            {
                return Err(admission("supplied_native_v4.composite.final_retry"));
            }
            let history =
                openwepp_input_contract::parsers::hbp::parse_native_hbp_history_from_bytes(
                    &capsule.native_hbp,
                    hbp,
                    openwepp_input_contract::parsers::hbp::HbpParseOptions::strict(),
                )
                .map_err(|_| admission("supplied_native_v4.composite.final_retry"))?;
            if history.days.len() != input.lanes[0].days.len() {
                return Err(admission("supplied_native_v4.composite.final_retry"));
            }
            // Authenticate the live source and complete receiver context
            // before even considering a create-only repair.
            recheck_snapshot(
                runfile_path,
                &run_digest,
                &config.supplied_path,
                &supplied_digest,
                "supplied_native_v4.binding_snapshot",
            )?;
            let handoff = watershed_erosion_handoff
                .as_ref()
                .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?;
            let receiver = config
                .watershed_receiver_profile
                .as_ref()
                .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?;
            let receiver_sha = native_receiver_profile_sha256
                .as_ref()
                .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?;
            let created = native_hbp_created_utc
                .as_ref()
                .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?;
            if serde_json::to_string(&history.context).ok()
                != native_hbp_context(
                    &input,
                    handoff,
                    receiver,
                    config
                        .watershed_receiver_profile_uri
                        .as_deref()
                        .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?,
                    receiver_sha,
                    &run_digest,
                    &supplied_digest,
                    created,
                )
                .ok()
            {
                return Err(admission("supplied_native_v4.composite.final_retry"));
            }
            let final_day = input.lanes[0]
                .days
                .last()
                .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?;
            let pair = pair_dir.join(format!("day-{}.json", final_day.identity.day_interval_id));
            let erosion =
                erosion_dir.join(format!("day-{}.json", final_day.identity.day_interval_id));
            let marker = composite_dir.join("final-native-capsule.marker.json");
            let candidate = composite_dir.join("final-native-hbp.stage");
            let creation = hbp.with_extension("hbp.creation-utc");
            let marker_bytes = serde_json::to_vec(&SuppliedNativeWave1TerminalMarker {
                schema: "openwepp.supplied-native-wave1-terminal-marker".into(),
                version: 1,
                capsule_sha256: sha256_bytes_hex(&capsule_bytes),
            })
            .map_err(|_| admission("supplied_native_v4.composite.final_retry"))?;
            let pair_exists = preflight_exact_terminal_target(
                &pair,
                &capsule.final_pair,
                "supplied_native_v4.composite.final_retry",
            )?;
            let erosion_exists = preflight_exact_terminal_target(
                &erosion,
                &capsule.final_erosion,
                "supplied_native_v4.composite.final_retry",
            )?;
            let hbp_exists = preflight_exact_terminal_target(
                hbp,
                &capsule.native_hbp,
                "supplied_native_v4.composite.final_retry",
            )?;
            let candidate_exists = preflight_exact_terminal_target(
                &candidate,
                &capsule.native_hbp,
                "supplied_native_v4.composite.final_retry",
            )?;
            let creation_exists = preflight_exact_terminal_target(
                &creation,
                created.as_bytes(),
                "supplied_native_v4.composite.final_retry",
            )?;
            let marker_exists = preflight_exact_terminal_target(
                &marker,
                &marker_bytes,
                "supplied_native_v4.composite.final_retry",
            )?;
            if marker_exists
                && (!pair_exists
                    || !erosion_exists
                    || !hbp_exists
                    || !candidate_exists
                    || !creation_exists)
            {
                return Err(admission("supplied_native_v4.composite.final_marker"));
            }
            let mut prior = Vec::new();
            for (index, day) in input.lanes[0].days.iter().enumerate() {
                let pair_bytes = if index + 1 == input.lanes[0].days.len() {
                    capsule.final_pair.clone()
                } else {
                    read_regular(
                        &pair_dir.join(format!("day-{}.json", day.identity.day_interval_id)),
                    )
                    .map_err(|_| admission("supplied_native_v4.composite.final_retry"))?
                };
                validate_v4_connected_pair_wire(&pair_bytes, &input, index, &prior)?;
                let erosion_bytes = if index + 1 == input.lanes[0].days.len() {
                    capsule.final_erosion.clone()
                } else {
                    read_regular(
                        &erosion_dir.join(format!("day-{}.json", day.identity.day_interval_id)),
                    )
                    .map_err(|_| admission("supplied_native_v4.composite.final_retry"))?
                };
                if history.days[index].native_pair_sha256
                    != sha256_bytes_from_hex(&sha256_bytes_hex(&pair_bytes))?
                    || history.days[index].erosion_day_sha256
                        != sha256_bytes_from_hex(&sha256_bytes_hex(&erosion_bytes))?
                {
                    return Err(admission("supplied_native_v4.composite.final_retry"));
                }
                prior.push(pair_bytes);
            }
            if !creation_exists {
                create_missing_terminal_target(
                    &creation,
                    created.as_bytes(),
                    "supplied_native_v4.composite.final_retry",
                )?;
            }
            if !candidate_exists {
                create_missing_terminal_target(
                    &candidate,
                    &capsule.native_hbp,
                    "supplied_native_v4.composite.final_retry",
                )?;
            }
            if !pair_exists {
                create_missing_terminal_target(
                    &pair,
                    &capsule.final_pair,
                    "supplied_native_v4.composite.final_retry",
                )?;
            }
            if !erosion_exists {
                create_missing_terminal_target(
                    &erosion,
                    &capsule.final_erosion,
                    "supplied_native_v4.composite.final_retry",
                )?;
            }
            if !hbp_exists {
                create_missing_terminal_target(
                    hbp,
                    &capsule.native_hbp,
                    "supplied_native_v4.composite.final_retry",
                )?;
            }
            if !marker_exists {
                create_missing_terminal_target(
                    &marker,
                    &marker_bytes,
                    "supplied_native_v4.composite.final_retry",
                )?;
            }
        }
    }
    // An ordinary retry after final-run-manifest failure consumes only the
    // public connected pairs.  It must not construct/restore a checkpoint or
    // dispatch either day's solver.
    if resume.is_none() {
        let expected_names = input.lanes[0]
            .days
            .iter()
            .map(|day| format!("day-{}.json", day.identity.day_interval_id))
            .collect::<BTreeSet<_>>();
        let names = fs::read_dir(&pair_dir)
            .map_err(|source| HillslopeCliError::Io {
                path: pair_dir.clone(),
                source,
            })?
            .map(|entry| {
                entry.map_err(|source| HillslopeCliError::Io {
                    path: pair_dir.clone(),
                    source,
                })
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .map(|entry| {
                entry
                    .file_name()
                    .into_string()
                    .map_err(|_| admission("supplied_native_v4.completed_set"))
            })
            .collect::<Result<BTreeSet<_>, _>>()?;
        let restart_path = pair_dir.join(format!(
            "day-{}.restart.json",
            input.lanes[0].days[0].identity.day_interval_id
        ));
        let restart_names = [
            restart_path
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or_else(|| admission("supplied_native_v4.completed_set"))?
                .to_owned(),
            restart_path
                .with_extension("envelope.json")
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or_else(|| admission("supplied_native_v4.completed_set"))?
                .to_owned(),
            restart_path
                .with_extension("sink.stage")
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or_else(|| admission("supplied_native_v4.completed_set"))?
                .to_owned(),
            restart_path
                .with_extension("manifest.stage")
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or_else(|| admission("supplied_native_v4.completed_set"))?
                .to_owned(),
            restart_path
                .with_extension("transaction.json")
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or_else(|| admission("supplied_native_v4.completed_set"))?
                .to_owned(),
            restart_path
                .with_extension("marker.json")
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or_else(|| admission("supplied_native_v4.completed_set"))?
                .to_owned(),
        ]
        .into_iter()
        .collect::<BTreeSet<_>>();
        let names_with_restart = expected_names
            .union(&restart_names)
            .cloned()
            .collect::<BTreeSet<_>>();
        if names == expected_names || names == names_with_restart {
            let mut outputs = ValidatedPublicOutputsSnapshot::default();
            let mut prior = Vec::new();
            for (index, day) in input.lanes[0].days.iter().enumerate() {
                let path = pair_dir.join(format!("day-{}.json", day.identity.day_interval_id));
                let (bytes, snapshot) =
                    capture_public_output(&path, "supplied_native_v4.completed_set")?;
                validate_v4_connected_pair_wire(&bytes, &input, index, &prior)?;
                prior.push(bytes);
                outputs.files.insert(path, snapshot);
            }
            if watershed_wave1_lanes.is_some() {
                let hbp_path = config
                    .native_hbp
                    .as_ref()
                    .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?;
                let candidate = composite_dir.join("final-native-hbp.stage");
                let candidate_bytes = read_regular(&candidate)
                    .map_err(|_| admission("supplied_native_v4.composite.final_retry"))?;
                let history =
                    openwepp_input_contract::parsers::hbp::parse_native_hbp_history_from_bytes(
                        &candidate_bytes,
                        hbp_path,
                        openwepp_input_contract::parsers::hbp::HbpParseOptions::strict(),
                    )
                    .map_err(|_| admission("supplied_native_v4.composite.final_retry"))?;
                let handoff = watershed_erosion_handoff
                    .as_ref()
                    .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?;
                let receiver = config
                    .watershed_receiver_profile
                    .as_ref()
                    .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?;
                let receiver_sha = native_receiver_profile_sha256
                    .as_ref()
                    .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?;
                let created = native_hbp_created_utc
                    .as_ref()
                    .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?;
                if history.days.len() != prior.len()
                    || serde_json::to_string(&history.context).ok()
                        != native_hbp_context(
                            &input,
                            handoff,
                            receiver,
                            config
                                .watershed_receiver_profile_uri
                                .as_deref()
                                .ok_or_else(|| {
                                    admission("supplied_native_v4.composite.final_retry")
                                })?,
                            receiver_sha,
                            &run_digest,
                            &supplied_digest,
                            created,
                        )
                        .ok()
                {
                    return Err(admission("supplied_native_v4.composite.final_retry"));
                }
                for (index, day) in history.days.iter().enumerate() {
                    let erosion = erosion_dir.join(format!(
                        "day-{}.json",
                        input.lanes[0].days[index].identity.day_interval_id
                    ));
                    let erosion_digest = sha256_file_hex(&erosion)
                        .map_err(|_| admission("supplied_native_v4.composite.final_retry"))?;
                    if day.native_pair_sha256
                        != sha256_bytes_from_hex(&sha256_bytes_hex(&prior[index]))?
                        || day.erosion_day_sha256 != sha256_bytes_from_hex(&erosion_digest)?
                    {
                        return Err(admission("supplied_native_v4.composite.final_retry"));
                    }
                    // The final manifest must use the exact erosion digest
                    // that was compared to the authenticated HBP history;
                    // never reread this path after admission.
                    retain_validated_external_output(&mut outputs, erosion, erosion_digest);
                }
                match atomic_create_only(hbp_path, &candidate_bytes)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))?
                {
                    AtomicCreateOnly::Created => {}
                    AtomicCreateOnly::AlreadyExists
                        if read_regular(hbp_path).map_err(|_| {
                            admission("supplied_native_v4.composite.final_retry")
                        })? == candidate_bytes => {}
                    AtomicCreateOnly::AlreadyExists => {
                        return Err(admission("supplied_native_v4.composite.final_retry"));
                    }
                }
                retain_validated_external_output(
                    &mut outputs,
                    hbp_path.clone(),
                    sha256_bytes_hex(&candidate_bytes),
                );
                retain_validated_auxiliary_output(
                    &mut outputs,
                    candidate,
                    "supplied_native_v4.composite.final_retry",
                )?;
                let capsule_path = composite_dir.join("final-native-capsule.json");
                let capsule_bytes = read_regular(&capsule_path)
                    .map_err(|_| admission("supplied_native_v4.composite.final_retry"))?;
                let capsule: SuppliedNativeWave1TerminalCapsule =
                    serde_json::from_slice(&capsule_bytes)
                        .map_err(|_| admission("supplied_native_v4.composite.final_retry"))?;
                if capsule.schema != "openwepp.supplied-native-wave1-terminal-capsule"
                    || capsule.version != 1
                    || capsule.runfile_sha256 != run_digest
                    || capsule.supplied_sha256 != supplied_digest
                    || capsule.native_hbp != candidate_bytes
                    || capsule.native_hbp_sha256 != sha256_bytes_hex(&candidate_bytes)
                    || capsule.final_pair
                        != *prior
                            .last()
                            .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?
                    || capsule.final_erosion_sha256 != sha256_bytes_hex(&capsule.final_erosion)
                {
                    return Err(admission("supplied_native_v4.composite.final_retry"));
                }
                let marker_path = composite_dir.join("final-native-capsule.marker.json");
                let marker_bytes = serde_json::to_vec(&SuppliedNativeWave1TerminalMarker {
                    schema: "openwepp.supplied-native-wave1-terminal-marker".into(),
                    version: 1,
                    capsule_sha256: sha256_bytes_hex(&capsule_bytes),
                })
                .map_err(|_| admission("supplied_native_v4.composite.final_retry"))?;
                // This is deliberately last: every visible final target was
                // preflighted and validated above, so a markerless capsule is
                // recoverable without reconstructing a terminal V5 state.
                match atomic_create_only(&marker_path, &marker_bytes)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))?
                {
                    AtomicCreateOnly::Created => {}
                    AtomicCreateOnly::AlreadyExists
                        if read_regular(&marker_path).map_err(|_| {
                            admission("supplied_native_v4.composite.final_retry")
                        })? == marker_bytes => {}
                    AtomicCreateOnly::AlreadyExists => {
                        return Err(admission("supplied_native_v4.composite.final_retry"));
                    }
                }
                retain_validated_auxiliary_output(
                    &mut outputs,
                    capsule_path,
                    "supplied_native_v4.composite.final_retry",
                )?;
                retain_validated_auxiliary_output(
                    &mut outputs,
                    marker_path,
                    "supplied_native_v4.composite.final_retry",
                )?;
                let expected = input.lanes[0]
                    .days
                    .iter()
                    .take(input.lanes[0].days.len().saturating_sub(1));
                for day in expected {
                    let checkpoint = composite_dir
                        .join(format!("day-{}.restart.json", day.identity.day_interval_id));
                    for path in [
                        checkpoint.clone(),
                        checkpoint.with_extension("envelope.json"),
                        checkpoint.with_extension("sink.stage"),
                        checkpoint.with_extension("manifest.stage"),
                        checkpoint.with_extension("transaction.json"),
                        checkpoint.with_extension("marker.json"),
                    ] {
                        retain_validated_auxiliary_output(
                            &mut outputs,
                            path,
                            "supplied_native_v4.composite.final_retry",
                        )?;
                    }
                }
            }
            if names == names_with_restart {
                let envelope: SuppliedNativeRestartEnvelope = serde_json::from_slice(
                    &read_regular(&restart_path.with_extension("envelope.json"))
                        .map_err(|_| admission("supplied_native_v4.restart_envelope"))?,
                )
                .map_err(|_| admission("supplied_native_v4.restart_envelope"))?;
                let envelope = validate_v4_restart_envelope(envelope)?;
                let checkpoint = read_regular(&restart_path)
                    .map_err(|_| admission("supplied_native_v4.restart_custody"))?;
                let checkpoint_value: SuppliedNativeV5Checkpoint =
                    serde_json::from_slice(&checkpoint)
                        .map_err(|_| admission("supplied_native_v4.restart_custody"))?;
                let context = RestartContextWire {
                    runfile_sha256: run_digest.clone(),
                    supplied_sha256: supplied_digest.clone(),
                    committed_day_ordinal: input.lanes[0].days[0].identity.day_ordinal,
                    committed_day_interval_id: input.lanes[0].days[0].identity.day_interval_id,
                    committed_sink_sha256: sha256_bytes_hex(&prior[0]),
                    committed_day_manifest_sha256: sha256_bytes_hex(&prior[0]),
                };
                let marker: SuppliedNativeRestartMarker = serde_json::from_slice(
                    &read_regular(&restart_path.with_extension("marker.json"))
                        .map_err(|_| admission("supplied_native_v4.restart_marker"))?,
                )
                .map_err(|_| admission("supplied_native_v4.restart_marker"))?;
                if checkpoint != envelope.checkpoint
                    || sha256_bytes_hex(&checkpoint) != envelope.transaction.checkpoint_sha256
                    || read_regular(&restart_path.with_extension("transaction.json"))
                        .map_err(|_| admission("supplied_native_v4.restart_envelope"))?
                        != serde_json::to_vec(&envelope.transaction)
                            .map_err(|_| admission("supplied_native_v4.restart_envelope"))?
                    || read_regular(&restart_path.with_extension("sink.stage"))
                        .map_err(|_| admission("supplied_native_v4.restart_envelope"))?
                        != envelope.sink
                    || read_regular(&restart_path.with_extension("manifest.stage"))
                        .map_err(|_| admission("supplied_native_v4.restart_envelope"))?
                        != envelope.manifest
                    || marker.schema != "openwepp.supplied-native-v4-restart-marker-v1"
                    || marker.checkpoint_sha256 != envelope.transaction.checkpoint_sha256
                    || serde_json::to_vec(&marker.context).ok() != serde_json::to_vec(&context).ok()
                    || serde_json::to_vec(&envelope.transaction.context).ok()
                        != serde_json::to_vec(&context).ok()
                    || envelope.sink != prior[0]
                    || checkpoint_value.schema != "openwepp.supplied-native-ground.checkpoint"
                    || checkpoint_value.version != 5
                    || !checkpoint_value.committed
                    || !checkpoint_value.pending_transfer.is_empty()
                    || checkpoint_value.runfile_sha256 != run_digest
                    || checkpoint_value.supplied_json_sha256 != supplied_digest
                    || checkpoint_value.topology != input.topology
                    || checkpoint_value.committed_day != input.lanes[0].days[0].identity
                    || checkpoint_value.committed_pair != prior[0]
                    || checkpoint_value.committed_pair_sha256 != sha256_bytes_hex(&prior[0])
                {
                    return Err(admission("supplied_native_v4.restart_custody"));
                }
                for lane in 0..2 {
                    let saved = &checkpoint_value.lanes[lane];
                    if serde_json::to_vec(&saved.binding).ok()
                        != serde_json::to_vec(&input.lanes[lane].binding).ok()
                        || serde_json::to_vec(&saved.hydraulics).ok()
                            != serde_json::to_vec(&input.lanes[lane].hydraulics).ok()
                        || saved.management_sha256 != input.lanes[lane].vegetated.management_sha256
                        || saved.sidecar_sha256
                            != input.lanes[lane].days[0].pmet_atmosphere.sidecar_sha256
                    {
                        return Err(admission("supplied_native_v4.restart_custody"));
                    }
                }
                for path in [
                    restart_path.clone(),
                    restart_path.with_extension("envelope.json"),
                    restart_path.with_extension("sink.stage"),
                    restart_path.with_extension("manifest.stage"),
                    restart_path.with_extension("transaction.json"),
                    restart_path.with_extension("marker.json"),
                ] {
                    if watershed_wave1_lanes.is_some() {
                        retain_validated_auxiliary_output(
                            &mut outputs,
                            path,
                            "supplied_native_v4.restart_auxiliary",
                        )?;
                    } else {
                        retain_existing_auxiliary_path(
                            &mut outputs,
                            path,
                            "supplied_native_v4.restart_auxiliary",
                        )?;
                    }
                }
            }
            recheck_snapshot(
                runfile_path,
                &run_digest,
                &config.supplied_path,
                &supplied_digest,
                "supplied_native_v4.binding_snapshot",
            )?;
            let mut output_checksums =
                final_manifest_outputs(Some(&outputs), "supplied_native_v4")?;
            if let Some(path) = config.native_hbp.as_ref() {
                output_checksums.insert(
                    "native_hbp".into(),
                    outputs
                        .external_files
                        .get(path)
                        .map(|output| output.digest.clone())
                        .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?,
                );
                for day in &input.lanes[0].days {
                    let erosion =
                        erosion_dir.join(format!("day-{}.json", day.identity.day_interval_id));
                    output_checksums.insert(
                        format!("native_erosion_day_{}", day.identity.day_interval_id),
                        outputs
                            .external_files
                            .get(&erosion)
                            .map(|output| output.digest.clone())
                            .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?,
                    );
                }
            }
            write_final_manifest_common(
                &final_manifest_path,
                request,
                argv,
                runfile_path,
                config,
                &run_digest,
                &supplied_digest,
                &output_checksums,
                "supplied_native_v4",
                Some(&outputs),
            )?;
            let optional_outputs = input.lanes[0]
                .days
                .iter()
                .map(|day| pair_dir.join(format!("day-{}.json", day.identity.day_interval_id)))
                .collect();
            return Ok(Some(HillslopeRunReport {
                output_pass: config.native_hbp.clone().unwrap_or_default(),
                output_loss: PathBuf::new(),
                optional_outputs,
                manifest_path: final_manifest_path,
                sidecar_warnings: Vec::new(),
                native_daily_result: input.lanes[0]
                    .days
                    .last()
                    .map(|day| pair_dir.join(format!("day-{}.json", day.identity.day_interval_id))),
            }));
        }
        if !names.is_empty() {
            return Err(admission("supplied_native_v4.completed_set"));
        }
    }
    let (mut frame, surfaces) = supplied_native::initial_frame_v4(&input).map_err(convert)?;
    let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
    let mut outputs = ValidatedPublicOutputsSnapshot::default();
    let mut start_index = 0;
    let mut restored_hbp_prefix = Vec::new();
    if let Some((resume_path, digest)) = resume {
        let paths = RestartPaths {
            envelope: resume_path.with_extension("envelope.json"),
            sink_stage: resume_path.with_extension("sink.stage"),
            manifest_stage: resume_path.with_extension("manifest.stage"),
            transaction: resume_path.with_extension("transaction.json"),
            marker: resume_path.with_extension("marker.json"),
            checkpoint: resume_path.clone(),
        };
        let envelope_bytes = read_regular(&paths.envelope)
            .map_err(|_| admission("supplied_native_v4.restart_envelope"))?;
        let envelope = validate_v4_restart_envelope(
            serde_json::from_slice(&envelope_bytes)
                .map_err(|_| admission("supplied_native_v4.restart_envelope"))?,
        )?;
        let transaction_bytes = read_regular(&paths.transaction)
            .map_err(|_| admission("supplied_native_v4.restart_envelope"))?;
        if transaction_bytes
            != serde_json::to_vec(&envelope.transaction)
                .map_err(|_| admission("supplied_native_v4.restart_envelope"))?
            || read_regular(&paths.sink_stage)
                .map_err(|_| admission("supplied_native_v4.restart_envelope"))?
                != envelope.sink
            || read_regular(&paths.manifest_stage)
                .map_err(|_| admission("supplied_native_v4.restart_envelope"))?
                != envelope.manifest
        {
            return Err(admission("supplied_native_v4.restart_envelope"));
        }
        let marker = read_v3_optional_regular(&paths.marker, "supplied_native_v4.restart_marker")?
            .map(|bytes| {
                serde_json::from_slice::<SuppliedNativeRestartMarker>(&bytes)
                    .map_err(|_| admission("supplied_native_v4.restart_marker"))
            })
            .transpose()?;
        let raw = read_regular(&resume_path)
            .map_err(|_| admission("supplied_native_v4.restart_wrapper"))?;
        if raw != envelope.checkpoint
            || sha256_bytes_hex(&raw) != digest
            || digest != envelope.transaction.checkpoint_sha256
        {
            return Err(admission("supplied_native_v4.restart_digest"));
        }
        let composite = serde_json::from_slice::<SuppliedNativeWave1CompositeCheckpoint>(&raw).ok();
        if watershed_wave1_lanes.is_some() && composite.is_none() {
            // A native-Wave1 run may never silently fall through to the old
            // hydraulic-only V5 wrapper: that would discard sediment carry.
            return Err(admission("supplied_native_v4.composite.custody"));
        }
        if let Some(composite) = composite.as_ref() {
            if composite.schema != "openwepp.supplied-native-wave1-composite"
                || composite.version != 1
                || !composite.committed
                || !composite.pending_transfer.is_empty()
                || sha256_bytes_hex(&composite.hydraulic_v5) != composite.hydraulic_v5_sha256
                || sha256_bytes_hex(&composite.erosion_day) != composite.erosion_day_sha256
                || sha256_bytes_hex(&composite.hbp_prefix) != composite.hbp_prefix_sha256
                || native_hbp_created_utc.as_ref() != Some(&composite.created_utc)
            {
                return Err(admission("supplied_native_v4.composite.custody"));
            }
            let hbp_path = config
                .native_hbp
                .as_ref()
                .ok_or_else(|| admission("supplied_native_v4.composite.custody"))?;
            let prefix = openwepp_input_contract::parsers::hbp::parse_native_hbp_prefix_from_bytes(
                &composite.hbp_prefix,
                hbp_path,
                openwepp_input_contract::parsers::hbp::HbpParseOptions::strict(),
            )
            .map_err(|_| admission("supplied_native_v4.composite.custody"))?;
            let prefix_committed_index = input.lanes[0]
                .days
                .iter()
                .position(|candidate| {
                    prefix.days().last().is_some_and(|day| {
                        let identity = &candidate.identity;
                        day.expected_day.upper.day_ordinal == identity.day_ordinal
                            && day.expected_day.upper.day_interval_id == identity.day_interval_id
                            && day.expected_day.upper.utc_date == identity.utc_date
                            && day.expected_day.upper.start_epoch_s == identity.start_epoch_s
                            && day.expected_day.upper.end_epoch_s == identity.end_epoch_s
                    })
                })
                .ok_or_else(|| admission("supplied_native_v4.composite.custody"))?;
            if prefix.days().len() != prefix_committed_index + 1 {
                return Err(admission("supplied_native_v4.composite.custody"));
            }
            let handoff = watershed_erosion_handoff
                .as_ref()
                .ok_or_else(|| admission("supplied_native_v4.composite.custody"))?;
            let receiver = config
                .watershed_receiver_profile
                .as_ref()
                .ok_or_else(|| admission("supplied_native_v4.composite.custody"))?;
            let receiver_sha = native_receiver_profile_sha256
                .as_ref()
                .ok_or_else(|| admission("supplied_native_v4.composite.custody"))?;
            if prefix.canonical_context()
                != native_hbp_context(
                    &input,
                    handoff,
                    receiver,
                    config
                        .watershed_receiver_profile_uri
                        .as_deref()
                        .ok_or_else(|| admission("supplied_native_v4.composite.custody"))?,
                    receiver_sha,
                    &run_digest,
                    &supplied_digest,
                    &composite.created_utc,
                )?
            {
                return Err(admission("supplied_native_v4.composite.source"));
            }
            let last = prefix
                .days()
                .last()
                .ok_or_else(|| admission("supplied_native_v4.composite.custody"))?;
            if last.erosion_day_sha256 != sha256_bytes_from_hex(&composite.erosion_day_sha256)?
                || read_regular(&erosion_dir.join(format!(
                    "day-{}.json",
                    last.expected_day.upper.day_interval_id
                )))
                .map_err(|_| admission("supplied_native_v4.composite.erosion"))?
                    != composite.erosion_day
            {
                return Err(admission("supplied_native_v4.composite.erosion"));
            }
            for (index, carry) in composite.carries.iter().enumerate() {
                if carry.rfcum_bits != last.state.rfcum_m[index].to_bits()
                    || carry.daydis_bits != last.state.daydis_day[index].to_bits()
                    || carry.rill_width_bits != last.state.rill_width_m[index].to_bits()
                    || f64::from(carry.ifrost).to_bits() != last.state.ifrost[index].to_bits()
                {
                    return Err(admission("supplied_native_v4.composite.carry"));
                }
            }
            restored_hbp_prefix = prefix
                .days()
                .iter()
                .map(native_hbp_day_from_validated)
                .collect::<Result<Vec<_>, _>>()?;
            let carries = composite
                .carries
                .each_ref()
                .map(native_wave1_carry_from_wire)
                .into_iter()
                .collect::<Result<Vec<_>, _>>()?;
            watershed_erosion_carries = Some(
                carries
                    .try_into()
                    .map_err(|_| admission("supplied_native_v4.composite.carry"))?,
            );
        }
        let hydraulic_raw = composite
            .as_ref()
            .map_or(raw.as_slice(), |value| value.hydraulic_v5.as_slice());
        let checkpoint: SuppliedNativeV5Checkpoint = serde_json::from_slice(hydraulic_raw)
            .map_err(|_| admission("supplied_native_v4.restart_wrapper"))?;
        let committed_index = input.lanes[0]
            .days
            .iter()
            .position(|day| day.identity == checkpoint.committed_day)
            .ok_or_else(|| admission("supplied_native_v4.restart_custody"))?;
        if watershed_wave1_lanes.is_some() {
            if restored_hbp_prefix.len() != committed_index + 1 {
                return Err(admission("supplied_native_v4.composite.custody"));
            }
            let mut prior_pairs = Vec::new();
            for (index, day) in restored_hbp_prefix.iter().enumerate() {
                let interval = input.lanes[0].days[index].identity.day_interval_id;
                let pair_path = pair_dir.join(format!("day-{interval}.json"));
                let pair = read_regular(&pair_path)
                    .map_err(|_| admission("supplied_native_v4.composite.custody"))?;
                validate_v4_connected_pair_wire(&pair, &input, index, &prior_pairs)?;
                let erosion = erosion_dir.join(format!("day-{interval}.json"));
                let erosion_digest = sha256_file_hex(&erosion)
                    .map_err(|_| admission("supplied_native_v4.composite.erosion"))?;
                if day.native_pair_sha256 != sha256_bytes_from_hex(&sha256_bytes_hex(&pair))?
                    || day.erosion_day_sha256 != sha256_bytes_from_hex(&erosion_digest)?
                {
                    return Err(admission("supplied_native_v4.composite.custody"));
                }
                retain_validated_public_output(&mut outputs, pair_path, sha256_bytes_hex(&pair));
                retain_validated_external_output(&mut outputs, erosion, erosion_digest);
                prior_pairs.push(pair);
            }
            let committed_digest = sha256_bytes_from_hex(&checkpoint.committed_pair_sha256)?;
            if restored_hbp_prefix
                .last()
                .is_none_or(|day| day.native_pair_sha256 != committed_digest)
            {
                return Err(admission("supplied_native_v4.composite.custody"));
            }
        }
        if checkpoint.schema != "openwepp.supplied-native-ground.checkpoint"
            || checkpoint.version != 5
            || !checkpoint.committed
            || !checkpoint.pending_transfer.is_empty()
            || checkpoint.runfile_sha256 != run_digest
            || checkpoint.supplied_json_sha256 != supplied_digest
            || checkpoint.topology != input.topology
            || sha256_bytes_hex(&checkpoint.committed_pair) != checkpoint.committed_pair_sha256
        {
            return Err(admission("supplied_native_v4.restart_custody"));
        }
        let expected_context = RestartContextWire {
            runfile_sha256: run_digest.clone(),
            supplied_sha256: supplied_digest.clone(),
            committed_day_ordinal: checkpoint.committed_day.day_ordinal,
            committed_day_interval_id: checkpoint.committed_day.day_interval_id,
            committed_sink_sha256: checkpoint.committed_pair_sha256.clone(),
            committed_day_manifest_sha256: checkpoint.committed_pair_sha256.clone(),
        };
        if serde_json::to_vec(&envelope.transaction.context)
            .map_err(|_| admission("supplied_native_v4.restart_custody"))?
            != serde_json::to_vec(&expected_context)
                .map_err(|_| admission("supplied_native_v4.restart_custody"))?
            || marker.as_ref().is_some_and(|marker| {
                marker.schema != "openwepp.supplied-native-v4-restart-marker-v1"
                    || marker.checkpoint_sha256 != envelope.transaction.checkpoint_sha256
                    || serde_json::to_vec(&marker.context).ok()
                        != serde_json::to_vec(&expected_context).ok()
            })
        {
            return Err(admission("supplied_native_v4.restart_custody"));
        }
        let authenticated_prior = (0..committed_index)
            .map(|index| {
                read_regular(&pair_dir.join(format!(
                    "day-{}.json",
                    input.lanes[0].days[index].identity.day_interval_id
                )))
                .map_err(|_| admission("supplied_native_v4.restart_custody"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        validate_v4_connected_pair_wire(
            &checkpoint.committed_pair,
            &input,
            committed_index,
            &authenticated_prior,
        )?;
        for lane in 0..2 {
            let saved = &checkpoint.lanes[lane];
            if serde_json::to_vec(&saved.binding)
                .map_err(|_| admission("supplied_native_v4.restart_custody"))?
                != serde_json::to_vec(&input.lanes[lane].binding)
                    .map_err(|_| admission("supplied_native_v4.restart_custody"))?
                || serde_json::to_vec(&saved.hydraulics)
                    .map_err(|_| admission("supplied_native_v4.restart_custody"))?
                    != serde_json::to_vec(&input.lanes[lane].hydraulics)
                        .map_err(|_| admission("supplied_native_v4.restart_custody"))?
                || saved.management_sha256 != input.lanes[lane].vegetated.management_sha256
                || saved.sidecar_sha256
                    != input.lanes[lane].days[committed_index]
                        .pmet_atmosphere
                        .sidecar_sha256
            {
                return Err(admission("supplied_native_v4.restart_custody"));
            }
        }
        let prefix_path = pair_dir.join(format!(
            "day-{}.json",
            checkpoint.committed_day.day_interval_id
        ));
        if read_regular(&prefix_path)
            .map_err(|_| admission("supplied_native_v4.restart_custody"))?
            != checkpoint.committed_pair
            || checkpoint.committed_pair != envelope.sink
        {
            return Err(admission("supplied_native_v4.restart_custody"));
        }
        let pair: serde_json::Value =
            super::supplied_native_publication::duplicate_free_json(&checkpoint.committed_pair)
                .map_err(|_| admission("supplied_native_v4.restart_custody"))?;
        let bodies = pair
            .get("lane_bodies")
            .and_then(serde_json::Value::as_array)
            .filter(|v| v.len() == 2)
            .ok_or_else(|| admission("supplied_native_v4.restart_custody"))?;
        let mut candidate = frame.clone();
        for lane in 0..2 {
            let body = serde_json::to_vec(&bodies[lane])
                .map_err(|_| admission("supplied_native_v4.restart_custody"))?;
            let context = DirectSuppliedNativeV3RestartContext {
                runfile_sha256: run_digest.clone(),
                supplied_sha256: supplied_digest.clone(),
                management_sha256: input.lanes[lane].vegetated.management_sha256.clone(),
                sidecar_sha256: input.lanes[lane].days[committed_index]
                    .pmet_atmosphere
                    .sidecar_sha256
                    .clone(),
                committed_day_ordinal: checkpoint.committed_day.day_ordinal,
                committed_day_interval_id: input.lanes[lane].days[committed_index]
                    .identity
                    .day_interval_id,
                committed_sink_sha256: sha256_bytes_hex(&body),
                committed_day_manifest_sha256: checkpoint.committed_pair_sha256.clone(),
            };
            let (percolation, subsurface) = supplied_native::v3_hydraulic_inputs_at_lane(
                &input.lanes[lane].v3_projection(),
                u32::try_from(lane).map_err(|_| admission("supplied_native_v4.restart_lane"))?,
            )
            .map_err(convert)?;
            let expected_v5 = super::supplied_native_publication::connected_lane_terminal_witness(
                &body,
                &sha256_bytes_hex(&body),
            )
            .map_err(|_| admission("supplied_native_v4.restart_custody"))?;
            let expected_supplied_receipt_ids = input.lanes[lane].days[..=committed_index]
                .iter()
                .flat_map(|day| day.rain_receipts.iter())
                .map(|receipt| receipt.receipt_id.clone())
                .collect::<BTreeSet<_>>();
            let expected_precipitation_m = input.lanes[lane].days[committed_index]
                .rain_receipts
                .iter()
                .map(|receipt| receipt.mass_kg_m2)
                .sum::<f64>()
                / 1000.0;
            let residue_seed = surfaces[lane]
                .native_cropland_residue_seed
                .as_ref()
                .ok_or_else(|| admission("supplied_native_v4.restart_custody"))?;
            let restore_inputs = DirectSuppliedNativeV3RestoreInputs {
                percolation: &percolation,
                subsurface: &subsurface,
                expected_v5: &expected_v5,
                expected_supplied_receipt_ids: &expected_supplied_receipt_ids,
                expected_precipitation_m,
                next_day_date: &input.lanes[lane]
                    .days
                    .get(committed_index + 1)
                    .ok_or_else(|| admission("supplied_native_v4.restart_custody"))?
                    .identity
                    .utc_date,
                residue_seed,
            };
            let restored = if watershed_wave1_lanes.is_some() {
                candidate.restore_supplied_native_v3_composite_checkpoint_bytes(
                    lane,
                    &checkpoint.lanes[lane].native_midnight_bytes,
                    &context,
                    &restore_inputs,
                )
            } else {
                candidate.restore_supplied_native_v3_checkpoint_bytes(
                    lane,
                    &checkpoint.lanes[lane].native_midnight_bytes,
                    &context,
                    &restore_inputs,
                )
            };
            restored.map_err(
                |source| HillslopeCliError::SuppliedNativeGroundDirectRuntime { source },
            )?;
        }
        recheck_snapshot(
            runfile_path,
            &run_digest,
            &config.supplied_path,
            &supplied_digest,
            "supplied_native_v4.binding_snapshot",
        )?;
        if read_regular(&prefix_path).map_err(|_| admission("supplied_native_v4.restart_prefix"))?
            != checkpoint.committed_pair
        {
            return Err(admission("supplied_native_v4.restart_prefix"));
        }
        if marker.is_none() {
            publish_visible_then_install_marker(
                SuppliedRestartProtocol::V4,
                &paths.marker,
                || Ok(()),
                || {
                    if read_regular(&prefix_path)
                        .map_err(|_| admission("supplied_native_v4.restart_prefix"))?
                        != checkpoint.committed_pair
                    {
                        return Err(admission("supplied_native_v4.restart_prefix"));
                    }
                    Ok(())
                },
                || {
                    serde_json::to_vec(&SuppliedNativeRestartMarker {
                        schema: "openwepp.supplied-native-v4-restart-marker-v1".into(),
                        checkpoint_sha256: envelope.transaction.checkpoint_sha256.clone(),
                        context: expected_context.clone(),
                    })
                    .map_err(|_| admission("supplied_native_v4.restart_marker"))
                },
            )?;
        }
        frame = candidate;
        retain_validated_public_output(
            &mut outputs,
            prefix_path,
            checkpoint.committed_pair_sha256.clone(),
        );
        let retained_checkpoint_days = if watershed_wave1_lanes.is_some() {
            &input.lanes[0].days[..=committed_index]
        } else {
            &input.lanes[0].days[committed_index..=committed_index]
        };
        for day in retained_checkpoint_days {
            let checkpoint = if watershed_wave1_lanes.is_some() {
                composite_dir.join(format!("day-{}.restart.json", day.identity.day_interval_id))
            } else {
                pair_dir.join(format!("day-{}.restart.json", day.identity.day_interval_id))
            };
            for path in [
                checkpoint.clone(),
                checkpoint.with_extension("envelope.json"),
                checkpoint.with_extension("sink.stage"),
                checkpoint.with_extension("manifest.stage"),
                checkpoint.with_extension("transaction.json"),
                checkpoint.with_extension("marker.json"),
            ] {
                if watershed_wave1_lanes.is_some() {
                    retain_validated_auxiliary_output(
                        &mut outputs,
                        path,
                        "supplied_native_v4.restart_auxiliary",
                    )?;
                } else {
                    retain_existing_auxiliary_path(
                        &mut outputs,
                        path,
                        "supplied_native_v4.restart_auxiliary",
                    )?;
                }
            }
        }
        start_index = committed_index
            .checked_add(1)
            .ok_or_else(|| admission("supplied_native_v4.restart_custody"))?;
        if watershed_wave1_lanes.is_some()
            && stop_after_commit
            && start_index.checked_add(1) == Some(input.lanes[0].days.len())
        {
            return Err(admission("supplied_native_v4.restart_final_stop"));
        }
    }
    if watershed_wave1_lanes.is_some() {
        fs::create_dir_all(&erosion_dir).map_err(|source| HillslopeCliError::Io {
            path: erosion_dir.clone(),
            source,
        })?;
    }
    let mut native_hbp_days = restored_hbp_prefix;
    // The terminal HBP is constructed and strictly read back while the final
    // pair is still private.  Keep those exact staged bytes through the
    // remainder of this invocation: rebuilding after publication would make
    // the candidate and the public object two independently-derived claims.
    let mut final_native_hbp_candidate = None;
    for day_index in start_index..input.lanes[0].days.len() {
        recheck_snapshot(
            runfile_path,
            &run_digest,
            &config.supplied_path,
            &supplied_digest,
            "supplied_native_v4.binding_snapshot",
        )?;
        let (upper, lower, transfer) = supplied_native::run_v4_connected_day(
            &executor, &mut frame, &surfaces, &input, day_index,
        )
        .map_err(convert)?;
        let erosion_day = if let (Some(lanes), Some(carries)) = (
            watershed_wave1_lanes.as_ref(),
            watershed_erosion_carries.as_mut(),
        ) {
            let erosion_day = execute_native_watershed_wave1_day(
                lanes, carries, &upper, &lower, &input, day_index,
            )?;
            if erosion_day.upper.len() != 24
                || erosion_day.lower.len() != 24
                || !erosion_day.carries.iter().all(|carry| {
                    carry.consolidation.rfcum_m.is_finite()
                        && carry.consolidation.daydis.is_finite()
                        && carry.rill_width_m.is_finite()
                })
            {
                return Err(admission(
                    "supplied_native_v4.watershed_erosion_handoff.result",
                ));
            }
            Some(erosion_day)
        } else {
            None
        };
        #[cfg(test)]
        test_observe_solver_invocation(day_index);
        let upper_body_bytes = openwepp_hillslope_output::native_daily_sink::render_native_connected_vegetated_lane_body(&upper)
            .map_err(|_| admission("supplied_native_v4.upper_body"))?;
        let lower_body_bytes = openwepp_hillslope_output::native_daily_sink::render_native_connected_vegetated_lane_body(&lower)
            .map_err(|_| admission("supplied_native_v4.lower_body"))?;
        let upper_body: serde_json::Value =
            super::supplied_native_publication::duplicate_free_json(&upper_body_bytes)
                .map_err(|_| admission("supplied_native_v4.upper_body"))?;
        let lower_body: serde_json::Value =
            super::supplied_native_publication::duplicate_free_json(&lower_body_bytes)
                .map_err(|_| admission("supplied_native_v4.lower_body"))?;
        let erosion_bytes = erosion_day
            .as_ref()
            .map(|day| {
                render_native_watershed_wave1_day(
                    day,
                    watershed_wave1_lanes
                        .as_ref()
                        .ok_or_else(|| admission("supplied_native_v4.native_hbp"))?,
                    &input,
                    day_index,
                    &run_digest,
                    &supplied_digest,
                )
            })
            .transpose()?;
        let identity = &input.lanes[0].days[day_index].identity;
        let wire = serde_json::json!({
            "schema": "openwepp-native-connected-day-pair-v1",
            "version": 1,
            "run_id": input.lanes[0].binding.run_id,
            "identity": {
                "day_ordinal": identity.day_ordinal,
                "day_interval_id": identity.day_interval_id,
                "utc_date": identity.utc_date,
            },
            "lanes": [
                {"lane_id": upper.lane_id(), "area_m2": upper.area_m2(), "source_id": input.lanes[0].binding.source_id, "provider_id": input.lanes[0].binding.provider_id, "tile_id": input.lanes[0].binding.tile_id, "area_id": input.lanes[0].binding.area_id},
                {"lane_id": lower.lane_id(), "area_m2": lower.area_m2(), "source_id": input.lanes[1].binding.source_id, "provider_id": input.lanes[1].binding.provider_id, "tile_id": input.lanes[1].binding.tile_id, "area_id": input.lanes[1].binding.area_id},
            ],
            "lane_bodies": [upper_body, lower_body],
            "receiver_area_ratio": input.lanes[0].binding.area_m2 / input.lanes[1].binding.area_m2,
            "transfers": transfer.iter().map(|value| serde_json::json!({
                "hour_ordinal": value.hour_ordinal, "interval_id": value.interval_id,
                "wb14_runoff": {"depth_m_donor":value.wb14_runoff_depth_m,"mass_kg_m2_donor": value.wb14_runoff_mass_kg_m2, "enthalpy_j_m2_donor": value.wb14_runoff_enthalpy_j_m2,"depth_m_receiver":value.wb14_runoff_depth_m_receiver, "mass_kg_m2_receiver": value.wb14_runoff_mass_kg_m2_receiver, "enthalpy_j_m2_receiver": value.wb14_runoff_enthalpy_j_m2_receiver},
                "top_saturation": {"depth_m_donor":value.top_saturation_depth_m,"mass_kg_m2_donor": value.top_saturation_mass_kg_m2, "enthalpy_j_m2_donor": value.top_saturation_enthalpy_j_m2,"depth_m_receiver":value.top_saturation_depth_m_receiver, "mass_kg_m2_receiver": value.top_saturation_mass_kg_m2_receiver, "enthalpy_j_m2_receiver": value.top_saturation_enthalpy_j_m2_receiver},
                "lateral": {"depth_m_donor":value.lateral_depth_m,"mass_kg_m2_donor": value.lateral_mass_kg_m2, "enthalpy_j_m2_donor": value.lateral_enthalpy_j_m2,"depth_m_receiver":value.lateral_depth_m_receiver, "mass_kg_m2_receiver": value.lateral_mass_kg_m2_receiver, "enthalpy_j_m2_receiver": value.lateral_enthalpy_j_m2_receiver},
            })).collect::<Vec<_>>(),
            "hydraulic_outlet": connected_hydraulic_outlet(&lower_body, lower.area_m2())?,
            "whole_hillslope_budget": connected_whole_hillslope_budget(&upper_body, upper.area_m2(), &lower_body, lower.area_m2())?,
        });
        validate_v4_pair_numeric_values(&wire)?;
        let bytes =
            serde_json::to_vec(&wire).map_err(|_| admission("supplied_native_v4.pair_wire"))?;
        if let (Some(erosion_day), Some(erosion_bytes)) =
            (erosion_day.as_ref(), erosion_bytes.as_ref())
        {
            native_hbp_days.push(native_hbp_day_from_actual(
                &upper_body,
                &lower_body,
                erosion_day,
                watershed_wave1_lanes
                    .as_ref()
                    .ok_or_else(|| admission("supplied_native_v4.native_hbp"))?,
                &input,
                day_index,
                sha256_bytes_from_hex(&sha256_bytes_hex(&bytes))?,
                sha256_bytes_from_hex(&sha256_bytes_hex(erosion_bytes))?,
            )?);
        }
        let prior_pairs = (0..day_index)
            .map(|prior_index| {
                let prior = &input.lanes[0].days[prior_index].identity;
                read_regular(&pair_dir.join(format!("day-{}.json", prior.day_interval_id)))
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        validate_v4_connected_pair_wire(&bytes, &input, day_index, &prior_pairs)?;
        let path = pair_dir.join(format!("day-{}.json", identity.day_interval_id));
        if day_index + 1 == input.lanes[0].days.len()
            && let (Some(handoff), Some(lanes), Some(receiver_sha), Some(created_utc)) = (
                watershed_erosion_handoff.as_ref(),
                watershed_wave1_lanes.as_ref(),
                native_receiver_profile_sha256.as_ref(),
                native_hbp_created_utc.as_ref(),
            )
        {
            let candidate_bytes = build_validated_native_hbp(
                &input,
                config,
                handoff,
                lanes,
                receiver_sha,
                &run_digest,
                &supplied_digest,
                created_utc,
                native_hbp_days.clone(),
            )?;
            let candidate = composite_dir.join("final-native-hbp.stage");
            let final_erosion = erosion_bytes
                .as_ref()
                .ok_or_else(|| admission("supplied_native_v4.composite.final_capsule"))?;
            let capsule = SuppliedNativeWave1TerminalCapsule {
                schema: "openwepp.supplied-native-wave1-terminal-capsule".into(),
                version: 1,
                runfile_sha256: run_digest.clone(),
                supplied_sha256: supplied_digest.clone(),
                created_utc: created_utc.clone(),
                final_pair: bytes.clone(),
                final_pair_sha256: sha256_bytes_hex(&bytes),
                final_erosion: final_erosion.clone(),
                final_erosion_sha256: sha256_bytes_hex(final_erosion),
                native_hbp: candidate_bytes.clone(),
                native_hbp_sha256: sha256_bytes_hex(&candidate_bytes),
            };
            let capsule_bytes = serde_json::to_vec(&capsule)
                .map_err(|_| admission("supplied_native_v4.composite.final_capsule"))?;
            let hbp_path = config
                .native_hbp
                .as_ref()
                .ok_or_else(|| admission("supplied_native_v4.composite.final_capsule"))?;
            let creation = hbp_path.with_extension("hbp.creation-utc");
            let marker = composite_dir.join("final-native-capsule.marker.json");
            let marker_bytes = serde_json::to_vec(&SuppliedNativeWave1TerminalMarker {
                schema: "openwepp.supplied-native-wave1-terminal-marker".into(),
                version: 1,
                capsule_sha256: sha256_bytes_hex(&capsule_bytes),
            })
            .map_err(|_| admission("supplied_native_v4.composite.final_marker"))?;
            let candidate_exists = preflight_exact_terminal_target(
                &candidate,
                &candidate_bytes,
                "supplied_native_v4.composite.final_capsule",
            )?;
            let capsule_exists = preflight_exact_terminal_target(
                &capsule_path,
                &capsule_bytes,
                "supplied_native_v4.composite.final_capsule",
            )?;
            let pair_exists = preflight_exact_terminal_target(
                &path,
                &bytes,
                "supplied_native_v4.composite.final_capsule",
            )?;
            let erosion_path = erosion_dir.join(format!("day-{}.json", identity.day_interval_id));
            let erosion_exists = preflight_exact_terminal_target(
                &erosion_path,
                final_erosion,
                "supplied_native_v4.composite.final_capsule",
            )?;
            let hbp_exists = preflight_exact_terminal_target(
                hbp_path,
                &candidate_bytes,
                "supplied_native_v4.composite.final_capsule",
            )?;
            let creation_exists = preflight_exact_terminal_target(
                &creation,
                created_utc.as_bytes(),
                "supplied_native_v4.composite.final_capsule",
            )?;
            let marker_exists = preflight_exact_terminal_target(
                &marker,
                &marker_bytes,
                "supplied_native_v4.composite.final_marker",
            )?;
            if marker_exists
                && (!candidate_exists
                    || !capsule_exists
                    || !pair_exists
                    || !erosion_exists
                    || !hbp_exists
                    || !creation_exists)
            {
                return Err(admission("supplied_native_v4.composite.final_marker"));
            }
            fs::create_dir_all(&composite_dir).map_err(|source| HillslopeCliError::Io {
                path: composite_dir.clone(),
                source,
            })?;
            create_missing_terminal_target(
                &candidate,
                &candidate_bytes,
                "supplied_native_v4.native_hbp.final_candidate",
            )?;
            match atomic_create_only(&capsule_path, &capsule_bytes)
                .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))?
            {
                AtomicCreateOnly::Created => {}
                AtomicCreateOnly::AlreadyExists
                    if read_regular(&capsule_path)
                        .map_err(|_| admission("supplied_native_v4.composite.final_capsule"))?
                        == capsule_bytes => {}
                AtomicCreateOnly::AlreadyExists => {
                    return Err(admission("supplied_native_v4.composite.final_capsule"));
                }
            }
            final_native_hbp_candidate = Some(candidate_bytes);
        }
        // Every nonfinal native midnight receives the same authenticated
        // composite transaction; explicit stop merely returns after it.
        // Ordinary uninterrupted V4 publication has no restart transaction.
        // Wave1 retains its composite nonfinal custody; ordinary V4 remains
        // limited to the authenticated first-midnight stop protocol until a
        // separately-qualified K-day codec owns later-prefix custody.
        if (watershed_wave1_lanes.is_some() && day_index + 1 < input.lanes[0].days.len())
            || (stop_after_commit && day_index == 0)
        {
            let pair_sha256 = sha256_bytes_hex(&bytes);
            let lanes = [0_usize, 1_usize]
                .map(|lane| {
                    let lane_body = serde_json::to_vec(&wire["lane_bodies"][lane])
                        .map_err(|_| admission("supplied_native_v4.restart_daily"))?;
                    let context = DirectSuppliedNativeV3RestartContext {
                        runfile_sha256: run_digest.clone(),
                        supplied_sha256: supplied_digest.clone(),
                        management_sha256: input.lanes[lane].vegetated.management_sha256.clone(),
                        sidecar_sha256: input.lanes[lane].days[day_index]
                            .pmet_atmosphere
                            .sidecar_sha256
                            .clone(),
                        committed_day_ordinal: identity.day_ordinal,
                        committed_day_interval_id: identity.day_interval_id,
                        committed_sink_sha256: sha256_bytes_hex(&lane_body),
                        committed_day_manifest_sha256: pair_sha256.clone(),
                    };
                    let native_midnight_bytes = (if watershed_wave1_lanes.is_some() {
                        frame.serialize_supplied_native_v3_composite_checkpoint(lane, &context)
                    } else {
                        frame.serialize_supplied_native_v3_checkpoint(lane, &context)
                    })
                    .map_err(
                        |source| HillslopeCliError::SuppliedNativeGroundDirectRuntime { source },
                    )?
                    .as_bytes()
                    .to_vec();
                    Ok(SuppliedNativeV5CheckpointLane {
                        binding: input.lanes[lane].binding.clone(),
                        hydraulics: input.lanes[lane].hydraulics.clone(),
                        management_sha256: context.management_sha256,
                        sidecar_sha256: context.sidecar_sha256,
                        native_midnight_bytes,
                    })
                })
                .into_iter()
                .collect::<Result<Vec<_>, HillslopeCliError>>()?;
            let hydraulic_checkpoint = serde_json::to_vec(&SuppliedNativeV5Checkpoint {
                schema: "openwepp.supplied-native-ground.checkpoint".into(),
                version: 5,
                runfile_sha256: run_digest.clone(),
                supplied_json_sha256: supplied_digest.clone(),
                topology: input.topology.clone(),
                lanes: lanes
                    .try_into()
                    .map_err(|_| admission("supplied_native_v4.restart_wrapper"))?,
                committed_pair: bytes.clone(),
                committed_pair_sha256: pair_sha256.clone(),
                committed_day: identity.clone(),
                pending_transfer: [],
                committed: true,
            })
            .map_err(|_| admission("supplied_native_v4.restart_wrapper"))?;
            // The connected hydraulic checkpoint is nested byte-for-byte in
            // the Wave-1 composite.  Do not deserialize/re-emit it while
            // staging the companion sediment custody.
            let checkpoint = if let (
                Some(erosion_day),
                Some(erosion_bytes),
                Some(hbp_path),
                Some(handoff),
                Some(receiver_sha),
                Some(created_utc),
            ) = (
                erosion_day.as_ref(),
                erosion_bytes.as_ref(),
                config.native_hbp.as_ref(),
                watershed_erosion_handoff.as_ref(),
                native_receiver_profile_sha256.as_ref(),
                native_hbp_created_utc.as_ref(),
            ) {
                let native_context = native_hbp_context(
                    &input,
                    handoff,
                    config
                        .watershed_receiver_profile
                        .as_ref()
                        .ok_or_else(|| admission("supplied_native_v4.composite.receiver"))?,
                    config
                        .watershed_receiver_profile_uri
                        .as_deref()
                        .ok_or_else(|| admission("supplied_native_v4.composite.receiver"))?,
                    receiver_sha,
                    &run_digest,
                    &supplied_digest,
                    created_utc,
                )?;
                let prefix = super::build_native_watershed_hbp(&super::NativeHbpInput {
                    hillslope_id: handoff.hillslope_id,
                    calendar_year: native_hbp_days
                        .first()
                        .ok_or_else(|| admission("supplied_native_v4.composite.prefix"))?
                        .calendar_year,
                    descriptor_sha256: sha256_bytes_from_hex(
                        &sha256_file_hex(&handoff.descriptor_path)
                            .map_err(|_| admission("supplied_native_v4.composite.prefix"))?,
                    )?,
                    native_context,
                    producer_binary_sha256: sha256_file_hex(
                        &std::env::current_exe()
                            .map_err(|_| admission("supplied_native_v4.composite.prefix"))?,
                    )
                    .map_err(|_| admission("supplied_native_v4.composite.prefix"))?,
                    created_utc: created_utc.clone(),
                    particle_diameter_m: watershed_wave1_lanes
                        .as_ref()
                        .ok_or_else(|| admission("supplied_native_v4.composite.prefix"))?[1]
                        .seed
                        .classes
                        .map(|class| class.dia_m),
                    days: native_hbp_days.clone(),
                })?;
                let validated =
                    openwepp_input_contract::parsers::hbp::parse_native_hbp_prefix_from_bytes(
                        &prefix,
                        hbp_path,
                        openwepp_input_contract::parsers::hbp::HbpParseOptions::strict(),
                    )
                    .map_err(|source| {
                        HillslopeCliError::RuntimeSurfaceFailure {
                            surface: "supplied_native_v4.composite.prefix",
                            detail: source.to_string(),
                        }
                    })?;
                if validated.packet() != prefix || validated.days().len() != day_index + 1 {
                    return Err(admission("supplied_native_v4.composite.prefix"));
                }
                serde_json::to_vec(&SuppliedNativeWave1CompositeCheckpoint {
                    schema: "openwepp.supplied-native-wave1-composite".into(),
                    version: 1,
                    hydraulic_v5_sha256: sha256_bytes_hex(&hydraulic_checkpoint),
                    hydraulic_v5: hydraulic_checkpoint,
                    carries: erosion_day.carries.map(native_wave1_carry_wire),
                    erosion_day: erosion_bytes.clone(),
                    erosion_day_sha256: sha256_bytes_hex(erosion_bytes),
                    hbp_prefix_sha256: sha256_bytes_hex(&prefix),
                    hbp_prefix: prefix,
                    created_utc: created_utc.clone(),
                    committed: true,
                    pending_transfer: [],
                })
                .map_err(|_| admission("supplied_native_v4.composite.checkpoint"))?
            } else {
                hydraulic_checkpoint
            };
            if watershed_wave1_lanes.is_some() {
                fs::create_dir_all(&composite_dir).map_err(|source| HillslopeCliError::Io {
                    path: composite_dir.clone(),
                    source,
                })?;
            }
            let checkpoint_path = if watershed_wave1_lanes.is_some() {
                composite_dir.join(format!("day-{}.restart.json", identity.day_interval_id))
            } else {
                pair_dir.join(format!("day-{}.restart.json", identity.day_interval_id))
            };
            let context = RestartContextWire {
                runfile_sha256: run_digest.clone(),
                supplied_sha256: supplied_digest.clone(),
                committed_day_ordinal: identity.day_ordinal,
                committed_day_interval_id: identity.day_interval_id,
                committed_sink_sha256: pair_sha256.clone(),
                committed_day_manifest_sha256: pair_sha256.clone(),
            };
            let transaction = SuppliedNativeRestartTransaction {
                schema: "openwepp.supplied-native-v4-restart-transaction-v1".into(),
                checkpoint_sha256: sha256_bytes_hex(&checkpoint),
                sink_sha256: pair_sha256.clone(),
                manifest_sha256: pair_sha256.clone(),
                context: context.clone(),
            };
            let envelope = SuppliedNativeRestartEnvelope {
                schema: "openwepp.supplied-native-v4-restart-envelope-v1".into(),
                checkpoint: checkpoint.clone(),
                sink: bytes.clone(),
                // A connected pair is one inseparable public object.  The
                // shared sink/manifest stages therefore carry the same exact
                // pair bytes, with both digests bound by the envelope.
                manifest: bytes.clone(),
                transaction: transaction.clone(),
            };
            let paths = RestartPaths {
                envelope: checkpoint_path.with_extension("envelope.json"),
                sink_stage: checkpoint_path.with_extension("sink.stage"),
                manifest_stage: checkpoint_path.with_extension("manifest.stage"),
                transaction: checkpoint_path.with_extension("transaction.json"),
                marker: checkpoint_path.with_extension("marker.json"),
                checkpoint: checkpoint_path.clone(),
            };
            let staged = StagedRestartBytes {
                envelope: serde_json::to_vec(&envelope)
                    .map_err(|_| admission("supplied_native_v4.restart_envelope"))?,
                checkpoint,
                sink: bytes.clone(),
                manifest: bytes.clone(),
                transaction: serde_json::to_vec(&transaction)
                    .map_err(|_| admission("supplied_native_v4.restart_marker"))?,
            };
            let receipt = CheckpointReady {
                checkpoint_sha256: transaction.checkpoint_sha256.clone(),
                committed_day_ordinal: identity.day_ordinal,
                committed_day_interval_id: identity.day_interval_id,
                receipt_field: "supplied_native_v4.restart_receipt",
            };
            let stopped_erosion = erosion_bytes.clone();
            let stopped_erosion_path =
                erosion_dir.join(format!("day-{}.json", identity.day_interval_id));
            stage_then_publish_stopped_prefix(
                SuppliedRestartProtocol::V4,
                &paths,
                &staged,
                &receipt,
                || {
                    match atomic_create_only(&path, &bytes)
                        .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))?
                    {
                        AtomicCreateOnly::Created => Ok(()),
                        AtomicCreateOnly::AlreadyExists => {
                            let existing = read_regular(&path)
                                .map_err(|_| admission("supplied_native_v4.restart_prefix"))?;
                            if existing != bytes {
                                return Err(admission("supplied_native_v4.pair_conflict"));
                            }
                            Ok(())
                        }
                    }?;
                    if let Some(erosion) = &stopped_erosion {
                        match atomic_create_only(&stopped_erosion_path, erosion)
                            .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))?
                        {
                            AtomicCreateOnly::Created => {}
                            AtomicCreateOnly::AlreadyExists
                                if read_regular(&stopped_erosion_path).map_err(|_| {
                                    admission("supplied_native_v4.composite.erosion")
                                })? == *erosion => {}
                            AtomicCreateOnly::AlreadyExists => {
                                return Err(admission("supplied_native_v4.composite.erosion"));
                            }
                        }
                    }
                    Ok(())
                },
                || {
                    if read_regular(&path)
                        .map_err(|_| admission("supplied_native_v4.restart_prefix"))?
                        != bytes
                    {
                        return Err(admission("supplied_native_v4.restart_prefix"));
                    }
                    if let Some(erosion) = &stopped_erosion {
                        if read_regular(&stopped_erosion_path)
                            .map_err(|_| admission("supplied_native_v4.composite.erosion"))?
                            != *erosion
                        {
                            return Err(admission("supplied_native_v4.composite.erosion"));
                        }
                    }
                    Ok(())
                },
                || {
                    serde_json::to_vec(&SuppliedNativeRestartMarker {
                        schema: "openwepp.supplied-native-v4-restart-marker-v1".into(),
                        checkpoint_sha256: transaction.checkpoint_sha256.clone(),
                        context: context.clone(),
                    })
                    .map_err(|_| admission("supplied_native_v4.restart_marker"))
                },
            )?;
            if stop_after_commit {
                return Ok(Some(HillslopeRunReport {
                    output_pass: PathBuf::new(),
                    output_loss: PathBuf::new(),
                    optional_outputs: vec![checkpoint_path],
                    manifest_path: PathBuf::new(),
                    sidecar_warnings: Vec::new(),
                    native_daily_result: Some(path),
                }));
            }
            retain_validated_public_output(&mut outputs, path, pair_sha256);
            if let Some(erosion) = stopped_erosion.as_ref() {
                retain_validated_external_output(
                    &mut outputs,
                    stopped_erosion_path.clone(),
                    sha256_bytes_hex(erosion),
                );
            }
            for auxiliary in [
                paths.checkpoint,
                paths.envelope,
                paths.sink_stage,
                paths.manifest_stage,
                paths.transaction,
                paths.marker,
            ] {
                if watershed_wave1_lanes.is_some() {
                    retain_validated_auxiliary_output(
                        &mut outputs,
                        auxiliary,
                        "supplied_native_v4.restart_auxiliary",
                    )?;
                } else {
                    retain_existing_auxiliary_path(
                        &mut outputs,
                        auxiliary,
                        "supplied_native_v4.restart_auxiliary",
                    )?;
                }
            }
            continue;
        }
        match atomic_create_only(&path, &bytes)
            .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))?
        {
            AtomicCreateOnly::Created => {}
            AtomicCreateOnly::AlreadyExists => {
                let existing = read_regular(&path)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))?;
                validate_v4_connected_pair_wire(&existing, &input, day_index, &prior_pairs)?;
                if existing != bytes {
                    return Err(admission("supplied_native_v4.pair_conflict"));
                }
            }
        }
        retain_validated_public_output(&mut outputs, path, sha256_bytes_hex(&bytes));
        if let Some(erosion_bytes) = erosion_bytes.as_ref() {
            let erosion_path = erosion_dir.join(format!("day-{}.json", identity.day_interval_id));
            match atomic_create_only(&erosion_path, erosion_bytes)
                .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))?
            {
                AtomicCreateOnly::Created => {}
                AtomicCreateOnly::AlreadyExists => {
                    if read_regular(&erosion_path)
                        .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))?
                        != *erosion_bytes
                    {
                        return Err(admission(
                            "supplied_native_v4.watershed_erosion_handoff.conflict",
                        ));
                    }
                }
            }
            retain_validated_external_output(
                &mut outputs,
                erosion_path,
                sha256_bytes_hex(erosion_bytes),
            );
        }
    }
    if input.lanes[0].days.iter().any(|day| {
        !outputs
            .files
            .contains_key(&pair_dir.join(format!("day-{}.json", day.identity.day_interval_id)))
    }) {
        return Err(admission("supplied_native_v4.completed_set"));
    }
    recheck_snapshot(
        runfile_path,
        &run_digest,
        &config.supplied_path,
        &supplied_digest,
        "supplied_native_v4.binding_snapshot",
    )?;
    let native_hbp_path = if let Some(path) = &config.native_hbp {
        let bytes = final_native_hbp_candidate
            .take()
            .ok_or_else(|| admission("supplied_native_v4.native_hbp.final_candidate"))?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|source| {
                HillslopeCliError::OutputDirectoryCreate {
                    path: parent.to_path_buf(),
                    source,
                }
            })?;
        }
        let final_candidate = composite_dir.join("final-native-hbp.stage");
        retain_validated_auxiliary_output(
            &mut outputs,
            final_candidate.clone(),
            "supplied_native_v4.native_hbp.final_candidate",
        )?;
        match atomic_create_only(path, &bytes)
            .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))?
        {
            AtomicCreateOnly::Created => {}
            AtomicCreateOnly::AlreadyExists
                if read_regular(path)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))?
                    == bytes => {}
            AtomicCreateOnly::AlreadyExists => {
                return Err(admission("supplied_native_v4.native_hbp.conflict"));
            }
        }
        retain_validated_external_output(&mut outputs, path.clone(), sha256_bytes_hex(&bytes));
        let capsule_path = composite_dir.join("final-native-capsule.json");
        let capsule_bytes = read_regular(&capsule_path)
            .map_err(|_| admission("supplied_native_v4.composite.final_capsule"))?;
        let capsule: SuppliedNativeWave1TerminalCapsule = serde_json::from_slice(&capsule_bytes)
            .map_err(|_| admission("supplied_native_v4.composite.final_capsule"))?;
        if capsule.schema != "openwepp.supplied-native-wave1-terminal-capsule"
            || capsule.version != 1
            || capsule.runfile_sha256 != run_digest
            || capsule.supplied_sha256 != supplied_digest
            || capsule.native_hbp != bytes
            || capsule.native_hbp_sha256 != sha256_bytes_hex(&bytes)
            || capsule.final_pair_sha256 != sha256_bytes_hex(&capsule.final_pair)
            || capsule.final_erosion_sha256 != sha256_bytes_hex(&capsule.final_erosion)
        {
            return Err(admission("supplied_native_v4.composite.final_capsule"));
        }
        let marker_path = composite_dir.join("final-native-capsule.marker.json");
        let marker_bytes = serde_json::to_vec(&SuppliedNativeWave1TerminalMarker {
            schema: "openwepp.supplied-native-wave1-terminal-marker".into(),
            version: 1,
            capsule_sha256: sha256_bytes_hex(&capsule_bytes),
        })
        .map_err(|_| admission("supplied_native_v4.composite.final_marker"))?;
        match atomic_create_only(&marker_path, &marker_bytes)
            .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))?
        {
            AtomicCreateOnly::Created => {}
            AtomicCreateOnly::AlreadyExists
                if read_regular(&marker_path)
                    .map_err(|_| admission("supplied_native_v4.composite.final_marker"))?
                    == marker_bytes => {}
            AtomicCreateOnly::AlreadyExists => {
                return Err(admission("supplied_native_v4.composite.final_marker"));
            }
        }
        retain_validated_auxiliary_output(
            &mut outputs,
            capsule_path,
            "supplied_native_v4.composite.final_capsule",
        )?;
        retain_validated_auxiliary_output(
            &mut outputs,
            marker_path,
            "supplied_native_v4.composite.final_marker",
        )?;
        Some(path.clone())
    } else {
        None
    };
    let mut output_checksums = final_manifest_outputs(Some(&outputs), "supplied_native_v4")?;
    if let Some(path) = native_hbp_path.as_ref() {
        output_checksums.insert(
            "native_hbp".into(),
            outputs
                .external_files
                .get(path)
                .map(|output| output.digest.clone())
                .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?,
        );
    }
    let erosion_dir = config
        .native_daily
        .join(input.lanes[0].binding.run_id.to_string())
        .join("native-wave1-erosion");
    if watershed_wave1_lanes.is_some() {
        for day in &input.lanes[0].days {
            let path = erosion_dir.join(format!("day-{}.json", day.identity.day_interval_id));
            output_checksums.insert(
                format!("native_erosion_day_{}", day.identity.day_interval_id),
                outputs
                    .external_files
                    .get(&path)
                    .map(|output| output.digest.clone())
                    .ok_or_else(|| admission("supplied_native_v4.composite.final_retry"))?,
            );
        }
    }
    write_final_manifest_common(
        &final_manifest_path,
        request,
        argv,
        runfile_path,
        config,
        &run_digest,
        &supplied_digest,
        &output_checksums,
        "supplied_native_v4",
        Some(&outputs),
    )?;
    let optional_outputs = input.lanes[0]
        .days
        .iter()
        .map(|day| pair_dir.join(format!("day-{}.json", day.identity.day_interval_id)))
        .collect::<Vec<_>>();
    Ok(Some(HillslopeRunReport {
        output_pass: native_hbp_path.unwrap_or_default(),
        output_loss: PathBuf::new(),
        optional_outputs,
        manifest_path: final_manifest_path,
        sidecar_warnings: Vec::new(),
        native_daily_result: input.lanes[0]
            .days
            .last()
            .map(|day| pair_dir.join(format!("day-{}.json", day.identity.day_interval_id))),
    }))
}

fn connected_hydraulic_outlet(
    body: &serde_json::Value,
    area_m2: f64,
) -> Result<serde_json::Value, HillslopeCliError> {
    let bad = || admission("supplied_native_v4.pair_budget");
    let parts = body
        .pointer("/diagnostics/wb14_partitions")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let hours = body
        .pointer("/diagnostics/hourly")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if parts.len() != 24 || hours.len() != 24 || !area_m2.is_finite() || area_m2 <= 0.0 {
        return Err(bad());
    }
    let component = |name: &str| -> Result<(f64, f64), HillslopeCliError> {
        let mut mass = 0.;
        let mut energy = 0.;
        if name == "wb14_runoff" {
            for part in parts {
                mass += part
                    .get("runoff_kg_m2")
                    .and_then(serde_json::Value::as_f64)
                    .filter(|v| v.is_finite())
                    .ok_or_else(bad)?;
                energy += part
                    .get("runoff_j_m2")
                    .and_then(serde_json::Value::as_f64)
                    .filter(|v| v.is_finite())
                    .ok_or_else(bad)?;
            }
        } else {
            let sink = if name == "top_saturation" {
                "TopSaturation"
            } else {
                "Lateral"
            };
            for hour in hours {
                for edge in hour
                    .get("edges")
                    .and_then(serde_json::Value::as_array)
                    .ok_or_else(bad)?
                {
                    if edge.get("kind").and_then(serde_json::Value::as_str)
                        == Some("external_egress")
                        && edge.get("sink").and_then(serde_json::Value::as_str) == Some(sink)
                    {
                        mass += edge
                            .get("mass_kg_m2")
                            .and_then(serde_json::Value::as_f64)
                            .filter(|v| v.is_finite())
                            .ok_or_else(bad)?;
                        energy += edge
                            .get("enthalpy_j_m2")
                            .and_then(serde_json::Value::as_f64)
                            .filter(|v| v.is_finite())
                            .ok_or_else(bad)?;
                    }
                }
            }
        }
        let result = (mass * area_m2, energy * area_m2);
        (result.0.is_finite() && result.1.is_finite())
            .then_some(result)
            .ok_or_else(bad)
    };
    let wb14 = component("wb14_runoff")?;
    let top = component("top_saturation")?;
    let lateral = component("lateral")?;
    let total = (wb14.0 + top.0 + lateral.0, wb14.1 + top.1 + lateral.1);
    if !(total.0.is_finite() && total.1.is_finite()) {
        return Err(bad());
    }
    Ok(
        serde_json::json!({"wb14_runoff":{"mass_kg":wb14.0,"enthalpy_j":wb14.1},"top_saturation":{"mass_kg":top.0,"enthalpy_j":top.1},"lateral":{"mass_kg":lateral.0,"enthalpy_j":lateral.1},"total":{"mass_kg":total.0,"enthalpy_j":total.1}}),
    )
}

fn sha256_bytes_from_hex(value: &str) -> Result<[u8; 32], HillslopeCliError> {
    if value.len() != 64 {
        return Err(admission("supplied_native_v4.native_hbp.digest"));
    }
    let mut out = [0; 32];
    for (index, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&value[index * 2..index * 2 + 2], 16)
            .map_err(|_| admission("supplied_native_v4.native_hbp.digest"))?;
    }
    Ok(out)
}

#[expect(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "Authenticated native HBP day assembly keeps coupled receipt operands in chronology."
)]
fn native_hbp_day_from_actual(
    upper: &serde_json::Value,
    lower: &serde_json::Value,
    erosion: &NativeWatershedWave1Day,
    lanes: &[NativeWatershedWave1Lane; 2],
    input: &supplied_native::SuppliedNativeGroundRunV4,
    day_index: usize,
    native_pair_sha256: [u8; 32],
    erosion_day_sha256: [u8; 32],
) -> Result<super::NativeHbpDayInput, HillslopeCliError> {
    let bad = || admission("supplied_native_v4.native_hbp.operands");
    let area = input.lanes[1].binding.area_m2;
    let mut surface = [0.0; 24];
    let mut lateral = [0.0; 24];
    let parts = lower
        .pointer("/diagnostics/wb14_partitions")
        .and_then(serde_json::Value::as_array)
        .filter(|v| v.len() == 24)
        .ok_or_else(bad)?;
    let hours = lower
        .pointer("/diagnostics/hourly")
        .and_then(serde_json::Value::as_array)
        .filter(|v| v.len() == 24)
        .ok_or_else(bad)?;
    for hour in 0..24 {
        surface[hour] = parts[hour]
            .get("runoff_kg_m2")
            .and_then(serde_json::Value::as_f64)
            .filter(|v| v.is_finite() && *v >= 0.0)
            .ok_or_else(bad)?
            * area
            / 1000.0;
        for edge in hours[hour]
            .get("edges")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(bad)?
        {
            if edge.get("kind").and_then(serde_json::Value::as_str) == Some("external_egress") {
                let value = edge
                    .get("mass_kg_m2")
                    .and_then(serde_json::Value::as_f64)
                    .filter(|v| v.is_finite() && *v >= 0.0)
                    .ok_or_else(bad)?
                    * area
                    / 1000.0;
                match edge.get("sink").and_then(serde_json::Value::as_str) {
                    Some("TopSaturation") => surface[hour] += value,
                    Some("Lateral") => lateral[hour] += value,
                    _ => {}
                }
            }
        }
    }
    let refused_hours = erosion
        .refusal_receipts
        .iter()
        .map(|receipt| usize::from(receipt.hour))
        .collect::<std::collections::BTreeSet<_>>();
    let sediment = erosion
        .lower
        .iter()
        .map(|state| {
            state.as_ref().map_or(0.0, |state| {
                state.exported_sediment_kg_m * lanes[1].seed.field_width_m
            })
        })
        .collect::<Vec<_>>();
    let hourly_sediment: [f64; 24] = sediment.try_into().map_err(|_| bad())?;
    let (total_detachment_kg, total_deposition_kg) =
        native_wave1_accounted_totals(&erosion.upper, &erosion.lower, &refused_hours);
    let sediment_total: f64 = hourly_sediment.iter().sum();
    let width = lanes[1].seed.field_width_m;
    let closure_residual = (sediment_total - (total_detachment_kg - total_deposition_kg)) / width;
    let closure_scale = [
        sediment_total / width,
        total_detachment_kg / width,
        total_deposition_kg / width,
        1e-9_f64,
    ]
    .into_iter()
    .fold(0.0_f64, f64::max);
    if closure_residual.abs() > 1e-9 * closure_scale {
        return Err(bad());
    }
    let volume: f64 = surface.iter().sum();
    let peak = surface.iter().copied().fold(0.0_f64, f64::max) / 3600.0;
    let duration = if peak > 0.0 { volume / peak } else { 0.0 };
    let mut class_mass = [0.0; 5];
    for state in erosion.lower.iter().flatten() {
        if let Some(hour_fractions) = state.exit_class_fractions {
            let hour_mass = state.exported_sediment_kg_m * width;
            for (index, fraction) in hour_fractions.into_iter().enumerate() {
                class_mass[index] += hour_mass * fraction;
            }
        }
    }
    let fractions = if sediment_total > 0.0 {
        class_mass.map(|mass| mass / sediment_total)
    } else {
        [0.0; 5]
    };
    let concentration = if volume > 0.0 {
        fractions.map(|fraction| fraction * sediment_total / volume)
    } else {
        [0.0; 5]
    };
    let state = |body: &serde_json::Value, path: &str| {
        body.pointer(path)
            .and_then(serde_json::Value::as_f64)
            .filter(|v| v.is_finite())
            .ok_or_else(bad)
    };
    let litter_water = [
        state(upper, "/final_state/litter/total_water_kg_m2")?,
        state(lower, "/final_state/litter/total_water_kg_m2")?,
    ];
    let litter_enthalpy = [
        state(upper, "/final_state/litter/enthalpy_j_m2")?,
        state(lower, "/final_state/litter/enthalpy_j_m2")?,
    ];
    let soil_values = |key: &str, nonnegative: bool| -> Result<Vec<f64>, HillslopeCliError> {
        let mut out = Vec::new();
        for body in [upper, lower] {
            for layer in body
                .pointer("/final_state/soil")
                .and_then(serde_json::Value::as_array)
                .ok_or_else(bad)?
            {
                out.push(
                    layer
                        .get(key)
                        .and_then(serde_json::Value::as_f64)
                        .filter(|v| v.is_finite() && (!nonnegative || *v >= 0.0))
                        .ok_or_else(bad)?,
                );
            }
        }
        Ok(out)
    };
    let quoted = |value: &str| serde_json::to_string(value).map_err(|_| bad());
    let identity = |lane: usize| -> Result<String, HillslopeCliError> {
        let binding = &input.lanes[lane].binding;
        let day = &input.lanes[lane].days[day_index].identity;
        Ok(format!(
            "{{\"source_id\":{},\"provider_id\":{},\"tile_id\":{},\"area_id\":{},\"day_ordinal\":{},\"utc_date\":{},\"start_epoch_s\":{},\"end_epoch_s\":{},\"day_interval_id\":{}}}",
            quoted(&binding.source_id)?,
            quoted(&binding.provider_id)?,
            quoted(&binding.tile_id)?,
            quoted(&binding.area_id)?,
            day.day_ordinal,
            quoted(&day.utc_date)?,
            day.start_epoch_s,
            day.end_epoch_s,
            day.day_interval_id
        ))
    };
    let expected_day_identity =
        format!("{{\"upper\":{},\"lower\":{}}}", identity(0)?, identity(1)?);
    let carries = &erosion.carries;
    let date = supplied_native::calendar(&input.lanes[0].days[day_index].identity.utc_date)
        .map_err(|_| bad())?;
    Ok(super::NativeHbpDayInput {
        sim_year_index: 1,
        calendar_year: date.year,
        julian_day: date.julian_day,
        expected_day_identity,
        native_pair_sha256,
        erosion_day_sha256,
        surface_volume_m3: volume,
        lateral_volume_m3: lateral.iter().sum(),
        duration_seconds: duration,
        peak_surface_runoff_m3_s: peak,
        total_detachment_kg,
        total_deposition_kg,
        concentration_kg_m3: concentration,
        fractions,
        hourly_surface_m3: surface,
        hourly_sediment_kg: hourly_sediment,
        hourly_lateral_m3: lateral,
        refusal_receipts: erosion
            .refusal_receipts
            .iter()
            .map(|receipt| super::NativeHbpRefusalReceipt {
                hour: receipt.hour,
                upper_active: receipt.upper_active,
                widths_m: receipt.widths_m,
                attempted_lower_inflow: [
                    receipt.inflow.qin_m2_s,
                    receipt.inflow.qsout_kg_m_s,
                    receipt.inflow.prior_slpend,
                    receipt.inflow.prior_cnslp,
                    receipt.inflow.prior_end_shear.0,
                    receipt.inflow.prior_end_shear.1,
                    receipt.inflow.prior_end_shear.2,
                    receipt.inflow.prior_end_transport.0,
                    receipt.inflow.prior_end_transport.1,
                    receipt.inflow.prior_end_transport.2,
                    receipt.inflow.exit_fractions[0],
                    receipt.inflow.exit_fractions[1],
                    receipt.inflow.exit_fractions[2],
                    receipt.inflow.exit_fractions[3],
                    receipt.inflow.exit_fractions[4],
                ],
                upper_totals: receipt.upper_totals,
            })
            .collect(),
        state_values: [
            litter_water,
            litter_enthalpy,
            [
                carries[0].consolidation.rfcum_m,
                carries[1].consolidation.rfcum_m,
            ],
            [
                carries[0].consolidation.daydis,
                carries[1].consolidation.daydis,
            ],
            [carries[0].rill_width_m, carries[1].rill_width_m],
            [
                f64::from(carries[0].ifrost.0),
                f64::from(carries[1].ifrost.0),
            ],
        ],
        soil_water_kg_m2: soil_values("total_water_kg_m2", true)?,
        soil_enthalpy_j_m2: soil_values("enthalpy_j_m2", false)?,
    })
}

/// Checked, direct reconstruction of writer input from an authenticated HBP
/// prefix. Every scientific scalar is copied by its f64 bit pattern; this is
/// deliberately not a concentration/sediment reconstruction path.
fn native_hbp_day_from_validated(
    day: &openwepp_input_contract::parsers::hbp::HbpNativeDay,
) -> Result<super::NativeHbpDayInput, HillslopeCliError> {
    let bad = || admission("supplied_native_v4.composite.prefix");
    let array5 = |values: &[f64]| values.try_into().map_err(|_| bad());
    let array24 = |values: &[f64]| values.try_into().map_err(|_| bad());
    Ok(super::NativeHbpDayInput {
        sim_year_index: day.sim_year_index,
        calendar_year: day.calendar_year,
        julian_day: day.julian_day,
        expected_day_identity: day.expected_day_identity.clone(),
        native_pair_sha256: day.native_pair_sha256,
        erosion_day_sha256: day.erosion_day_sha256,
        surface_volume_m3: day.terminal_surface_volume_m3,
        lateral_volume_m3: day.terminal_lateral_volume_m3,
        duration_seconds: day.duration_seconds,
        peak_surface_runoff_m3_s: day.peak_surface_runoff_m3_s,
        total_detachment_kg: day.total_detachment_kg,
        total_deposition_kg: day.total_deposition_kg,
        concentration_kg_m3: array5(&day.sediment_concentration_kg_m3)?,
        fractions: array5(&day.particle_flow_fraction)?,
        hourly_surface_m3: array24(&day.hourly_surface_volume_m3)?,
        hourly_sediment_kg: array24(&day.hourly_sediment_mass_kg)?,
        hourly_lateral_m3: array24(&day.hourly_lateral_volume_m3)?,
        refusal_receipts: day
            .refusal_receipts
            .iter()
            .map(|receipt| super::NativeHbpRefusalReceipt {
                hour: receipt.hour,
                upper_active: receipt.upper_active,
                widths_m: receipt.widths_m,
                attempted_lower_inflow: receipt.attempted_lower_inflow,
                upper_totals: receipt.upper_totals,
            })
            .collect(),
        state_values: [
            day.state.litter_water_kg_m2,
            day.state.litter_enthalpy_j_m2,
            day.state.rfcum_m,
            day.state.daydis_day,
            day.state.rill_width_m,
            day.state.ifrost,
        ],
        soil_water_kg_m2: day.state.soil_water_kg_m2.clone(),
        soil_enthalpy_j_m2: day.state.soil_enthalpy_j_m2.clone(),
    })
}

fn native_wave1_accounted_totals(
    upper: &[Option<openwepp_hillslope_orchestrator::DirectWave1ContinuityState>],
    lower: &[Option<openwepp_hillslope_orchestrator::DirectWave1ContinuityState>],
    refused_hours: &std::collections::BTreeSet<usize>,
) -> (f64, f64) {
    upper
        .iter()
        .chain(lower)
        .enumerate()
        .filter_map(|(index, state)| {
            let hour = index % 24;
            (!refused_hours.contains(&hour))
                .then_some(state.as_ref())
                .flatten()
        })
        .fold((0.0, 0.0), |(detachment, deposition), state| {
            (
                detachment + state.total_detachment_kg,
                deposition + state.total_deposition_kg,
            )
        })
}

#[expect(
    clippy::too_many_arguments,
    reason = "The sealed HBP context has distinct authenticated provenance inputs."
)]
fn native_hbp_context(
    input: &supplied_native::SuppliedNativeGroundRunV4,
    handoff: &NativeWatershedErosionHandoffV1,
    receiver: &Path,
    receiver_uri: &str,
    receiver_sha: &str,
    run_sha: &str,
    supplied_sha: &str,
    created_utc: &str,
) -> Result<String, HillslopeCliError> {
    let bad = || admission("supplied_native_v4.native_hbp.context");
    let binary_sha =
        sha256_file_hex(&std::env::current_exe().map_err(|_| bad())?).map_err(|_| bad())?;
    let receiver_value: serde_json::Value =
        serde_json::from_slice(&fs::read(receiver).map_err(|_| bad())?).map_err(|_| bad())?;
    let watershed_element_id = receiver_value
        .get("structure_element_id")
        .and_then(serde_json::Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .ok_or_else(bad)?;
    let channel_id = receiver_value
        .get("channel_id")
        .and_then(serde_json::Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .ok_or_else(bad)?;
    let binding = |index: usize| openwepp_input_contract::parsers::hbp::NativeBinding {
        run_id: input.lanes[index].binding.run_id,
        source_id: input.lanes[index].binding.source_id.clone(),
        provider_id: input.lanes[index].binding.provider_id.clone(),
        tile_id: input.lanes[index].binding.tile_id.clone(),
        area_id: input.lanes[index].binding.area_id.clone(),
        area_m2: input.lanes[index].binding.area_m2,
        calendar: input.lanes[index].binding.calendar.clone(),
        epoch_utc: input.lanes[index].binding.epoch_utc.clone(),
    };
    let source =
        |uri: String, digest: String| openwepp_input_contract::parsers::hbp::NativeSource {
            source_uri: uri,
            sha256: digest,
        };
    let lane = |index: usize| -> Result<
        openwepp_input_contract::parsers::hbp::NativeLaneContext,
        HillslopeCliError,
    > {
        Ok(openwepp_input_contract::parsers::hbp::NativeLaneContext {
            lane_id: u32::try_from(index).map_err(|_| bad())?,
            binding: binding(index),
            soil: source(
                handoff.lanes[index].soil_path.clone(),
                handoff.lanes[index].soil_sha256.clone(),
            ),
            slope: source(
                handoff.lanes[index].slope_path.clone(),
                handoff.lanes[index].slope_sha256.clone(),
            ),
            management: source(
                format!("/lanes/{index}/vegetated/management_utf8"),
                sha256_bytes_hex(input.lanes[index].vegetated.management_utf8.as_bytes()),
            ),
            length_m: input.lanes[index].hydraulics.subsurface.slope_length_m,
            width_m: input.lanes[index].binding.area_m2
                / input.lanes[index].hydraulics.subsurface.slope_length_m,
            layer_count: u16::try_from(input.lanes[index].hydraulics.layers.len())
                .map_err(|_| bad())?,
        })
    };
    let descriptor_sha = sha256_file_hex(&handoff.descriptor_path).map_err(|_| bad())?;
    // Context chronology is the full authenticated supplied run, never the
    // currently committed HBP prefix.
    let expected_days = input.lanes[0]
        .days
        .iter()
        .zip(&input.lanes[1].days)
        .map(|(upper, lower)| {
            serde_json::from_value(serde_json::json!({
                "upper": upper.identity,
                "lower": lower.identity,
            }))
            .map_err(|_| bad())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let context = openwepp_input_contract::parsers::hbp::NativeContext {
        schema: "openwepp.hbp.native-context".into(),
        version: 1,
        run_id: input.lanes[0].binding.run_id,
        hillslope_id: handoff.hillslope_id,
        descriptor_sha256: descriptor_sha,
        supplied_v4_sha256: supplied_sha.into(),
        runfile_sha256: run_sha.into(),
        producer_binary_sha256: binary_sha,
        created_utc: created_utc.into(),
        lanes: [lane(0)?, lane(1)?],
        terminal_lane_id: 1,
        terminal_receiver: openwepp_input_contract::parsers::hbp::NativeReceiver {
            runfile_key: "native_watershed_receiver_profile".into(),
            source_uri: receiver_uri.to_string(),
            receiver_profile_sha256: receiver_sha.into(),
            watershed_element_id,
            channel_id,
        },
        expected_days,
        groundwater_reservoir: "disabled".into(),
    };
    serde_json::to_string(&context).map_err(|_| bad())
}

#[expect(
    clippy::too_many_arguments,
    reason = "HBP assembly accepts distinct authenticated source surfaces."
)]
fn build_validated_native_hbp(
    input: &supplied_native::SuppliedNativeGroundRunV4,
    config: &NativeRunfile,
    handoff: &NativeWatershedErosionHandoffV1,
    lanes: &[NativeWatershedWave1Lane; 2],
    receiver_sha: &str,
    run_digest: &str,
    supplied_digest: &str,
    created_utc: &str,
    days: Vec<super::NativeHbpDayInput>,
) -> Result<Vec<u8>, HillslopeCliError> {
    let path = config
        .native_hbp
        .as_ref()
        .ok_or_else(|| admission("supplied_native_v4.native_hbp"))?;
    let context = native_hbp_context(
        input,
        handoff,
        config
            .watershed_receiver_profile
            .as_ref()
            .ok_or_else(|| admission("supplied_native_v4.native_hbp"))?,
        config
            .watershed_receiver_profile_uri
            .as_deref()
            .ok_or_else(|| admission("supplied_native_v4.native_hbp"))?,
        receiver_sha,
        run_digest,
        supplied_digest,
        created_utc,
    )?;
    let descriptor_sha256 = sha256_bytes_from_hex(
        &sha256_file_hex(&handoff.descriptor_path)
            .map_err(|_| admission("supplied_native_v4.native_hbp"))?,
    )?;
    let producer_binary_sha256 = sha256_file_hex(
        &std::env::current_exe().map_err(|_| admission("supplied_native_v4.native_hbp.binary"))?,
    )
    .map_err(|_| admission("supplied_native_v4.native_hbp.binary"))?;
    let calendar_year = days
        .first()
        .ok_or_else(|| admission("supplied_native_v4.native_hbp"))?
        .calendar_year;
    let bytes = super::build_native_watershed_hbp(&super::NativeHbpInput {
        hillslope_id: handoff.hillslope_id,
        calendar_year,
        descriptor_sha256,
        native_context: context,
        producer_binary_sha256,
        created_utc: created_utc.to_owned(),
        particle_diameter_m: lanes[1].seed.classes.map(|class| class.dia_m),
        days,
    })?;
    let history = openwepp_input_contract::parsers::hbp::parse_native_hbp_history_from_bytes(
        &bytes,
        path,
        openwepp_input_contract::parsers::hbp::HbpParseOptions::strict(),
    )
    .map_err(|source| HillslopeCliError::RuntimeSurfaceFailure {
        surface: "supplied_native_v4.native_hbp.readback",
        detail: source.to_string(),
    })?;
    if history.days.len() != input.lanes[0].days.len() {
        return Err(admission("supplied_native_v4.native_hbp.readback"));
    }
    Ok(bytes)
}

#[allow(
    clippy::too_many_lines,
    reason = "The whole-hillslope budget remains a single independently auditable reconstruction."
)]
fn connected_whole_hillslope_budget(
    upper: &serde_json::Value,
    upper_area_m2: f64,
    lower: &serde_json::Value,
    lower_area_m2: f64,
) -> Result<serde_json::Value, HillslopeCliError> {
    let bad = || admission("supplied_native_v4.pair_budget");
    let outlet = connected_hydraulic_outlet(lower, lower_area_m2)?;
    let lane = |body: &serde_json::Value, area: f64, key: &str| -> Result<f64, HillslopeCliError> {
        body.pointer(key)
            .and_then(serde_json::Value::as_f64)
            .filter(|v| v.is_finite())
            .map(|v| v * area)
            .ok_or_else(bad)
    };
    let sum = |key: &str| -> Result<f64, HillslopeCliError> {
        let value = lane(upper, upper_area_m2, key)? + lane(lower, lower_area_m2, key)?;
        value.is_finite().then_some(value).ok_or_else(bad)
    };
    let add = |left: f64, right: f64| -> Result<f64, HillslopeCliError> {
        let value = left + right;
        value.is_finite().then_some(value).ok_or_else(bad)
    };
    let state = |body: &serde_json::Value,
                 area: f64,
                 endpoint: &str|
     -> Result<(f64, f64), HillslopeCliError> {
        let root = body
            .pointer(endpoint)
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        let litter = root
            .get("litter")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(bad)?;
        let mut mass = litter
            .get("total_water_kg_m2")
            .and_then(serde_json::Value::as_f64)
            .filter(|v| v.is_finite())
            .ok_or_else(bad)?;
        let mut energy = litter
            .get("enthalpy_j_m2")
            .and_then(serde_json::Value::as_f64)
            .filter(|v| v.is_finite())
            .ok_or_else(bad)?;
        for soil in root
            .get("soil")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(bad)?
        {
            mass += soil
                .get("total_water_kg_m2")
                .and_then(serde_json::Value::as_f64)
                .filter(|v| v.is_finite())
                .ok_or_else(bad)?;
            energy += soil
                .get("enthalpy_j_m2")
                .and_then(serde_json::Value::as_f64)
                .filter(|v| v.is_finite())
                .ok_or_else(bad)?;
        }
        let mass = mass * area;
        let energy = energy * area;
        (mass.is_finite() && energy.is_finite())
            .then_some((mass, energy))
            .ok_or_else(bad)
    };
    let storage = |endpoint: &str| -> Result<(f64, f64), HillslopeCliError> {
        let (um, ue) = state(upper, upper_area_m2, endpoint)?;
        let (lm, le) = state(lower, lower_area_m2, endpoint)?;
        let result = (um + lm, ue + le);
        (result.0.is_finite() && result.1.is_finite())
            .then_some(result)
            .ok_or_else(bad)
    };
    let deep = |body: &serde_json::Value, area: f64| -> Result<(f64, f64), HillslopeCliError> {
        let mut mass = 0.0;
        let mut energy = 0.0;
        for hour in body
            .pointer("/diagnostics/hourly")
            .and_then(serde_json::Value::as_array)
            .filter(|v| v.len() == 24)
            .ok_or_else(bad)?
        {
            for edge in hour
                .get("edges")
                .and_then(serde_json::Value::as_array)
                .ok_or_else(bad)?
            {
                if edge.get("kind").and_then(serde_json::Value::as_str) == Some("external_egress")
                    && matches!(
                        edge.get("sink").and_then(serde_json::Value::as_str),
                        Some("BottomPercolation" | "TileDrain")
                    )
                {
                    mass += edge
                        .get("mass_kg_m2")
                        .and_then(serde_json::Value::as_f64)
                        .filter(|v| v.is_finite())
                        .ok_or_else(bad)?;
                    energy += edge
                        .get("enthalpy_j_m2")
                        .and_then(serde_json::Value::as_f64)
                        .filter(|v| v.is_finite())
                        .ok_or_else(bad)?;
                }
            }
        }
        let result = (mass * area, energy * area);
        (result.0.is_finite() && result.1.is_finite())
            .then_some(result)
            .ok_or_else(bad)
    };
    let initial = storage("/initial_state")?;
    let final_state = storage("/final_state")?;
    let upper_deep = deep(upper, upper_area_m2)?;
    let lower_deep = deep(lower, lower_area_m2)?;
    let deep_loss = (upper_deep.0 + lower_deep.0, upper_deep.1 + lower_deep.1);
    let mass_bound =
        sum("/residuals/mass_scale_kg_m2")? * 1e-8 + (upper_area_m2 + lower_area_m2) * 1e-9;
    let energy_bound =
        sum("/residuals/energy_scale_j_m2")? * 1e-8 + (upper_area_m2 + lower_area_m2) * 1e-6;
    if ![deep_loss.0, deep_loss.1, mass_bound, energy_bound]
        .iter()
        .all(|v| v.is_finite())
    {
        return Err(bad());
    }
    let vapor_mass_in = add(
        sum("/authoritative/vapor_liquid_mass_in_kg_m2")?,
        sum("/authoritative/vapor_ice_mass_in_kg_m2")?,
    )?;
    let vapor_mass_out = add(
        sum("/authoritative/vapor_liquid_mass_out_kg_m2")?,
        sum("/authoritative/vapor_ice_mass_out_kg_m2")?,
    )?;
    let vapor_energy_in = add(
        sum("/authoritative/liquid_energy_in_j_m2")?,
        sum("/authoritative/ice_energy_in_j_m2")?,
    )?;
    let vapor_energy_out = add(
        sum("/authoritative/liquid_energy_out_j_m2")?,
        sum("/authoritative/ice_energy_out_j_m2")?,
    )?;
    Ok(
        serde_json::json!({"initial_storage":{"mass_kg":initial.0,"enthalpy_j":initial.1},"final_storage":{"mass_kg":final_state.0,"enthalpy_j":final_state.1},"rain":{"mass_kg":sum("/authoritative/rain_mass_in_kg_m2")?,"enthalpy_j":sum("/authoritative/rain_energy_in_j_m2")?},"vapor":{"mass_in_kg":vapor_mass_in,"mass_out_kg":vapor_mass_out,"enthalpy_in_j":vapor_energy_in,"enthalpy_out_j":vapor_energy_out},"plant_export":{"mass_kg":sum("/authoritative/plant_export_mass_debit_kg_m2")?,"enthalpy_j":sum("/authoritative/plant_export_energy_debit_j_m2")?},"deep_loss":{"mass_kg":deep_loss.0,"enthalpy_j":deep_loss.1},"hydraulic_outlet":outlet,"closure":{"mass_residual_kg":sum("/residuals/mass_kg_m2")?,"enthalpy_residual_j":sum("/residuals/energy_j_m2")?,"mass_bound_kg":mass_bound,"enthalpy_bound_j":energy_bound}}),
    )
}

fn validate_v4_pair_numeric_values(value: &serde_json::Value) -> Result<(), HillslopeCliError> {
    fn walk(value: &serde_json::Value) -> bool {
        match value {
            serde_json::Value::Number(number) => number.as_f64().is_some_and(f64::is_finite),
            serde_json::Value::Array(values) => values.iter().all(walk),
            serde_json::Value::Object(values) => values.values().all(walk),
            _ => true,
        }
    }
    walk(value)
        .then_some(())
        .ok_or_else(|| admission("supplied_native_v4.pair_nonfinite"))
}

#[allow(
    clippy::too_many_lines,
    reason = "The strict pair reader retains all exact-key and identity checks together."
)]
fn validate_v4_connected_pair_wire(
    bytes: &[u8],
    input: &supplied_native::SuppliedNativeGroundRunV4,
    day_index: usize,
    prior_pairs: &[Vec<u8>],
) -> Result<(), HillslopeCliError> {
    let bad = || admission("supplied_native_v4.pair_readback");
    let wire: serde_json::Value =
        super::supplied_native_publication::duplicate_free_json(bytes).map_err(|_| bad())?;
    let object = wire.as_object().ok_or_else(bad)?;
    exact_json_keys(
        object,
        &[
            "schema",
            "version",
            "run_id",
            "identity",
            "lanes",
            "lane_bodies",
            "receiver_area_ratio",
            "transfers",
            "hydraulic_outlet",
            "whole_hillslope_budget",
        ],
        &bad,
    )
    .map_err(|_| admission("supplied_native_v4.pair_root_keys"))?;
    if object.get("schema").and_then(serde_json::Value::as_str)
        != Some("openwepp-native-connected-day-pair-v1")
        || object.get("version").and_then(serde_json::Value::as_u64) != Some(1)
        || object.get("run_id").and_then(serde_json::Value::as_u64)
            != Some(input.lanes[0].binding.run_id)
    {
        return Err(bad());
    }
    let identity = object
        .get("identity")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(bad)?;
    exact_json_keys(
        identity,
        &["day_ordinal", "day_interval_id", "utc_date"],
        &bad,
    )
    .map_err(|_| admission("supplied_native_v4.pair_identity_keys"))?;
    let day = &input.lanes[0].days[day_index].identity;
    if identity
        .get("day_ordinal")
        .and_then(serde_json::Value::as_u64)
        != Some(day.day_ordinal)
        || identity
            .get("day_interval_id")
            .and_then(serde_json::Value::as_u64)
            != Some(day.day_interval_id)
        || identity.get("utc_date").and_then(serde_json::Value::as_str)
            != Some(day.utc_date.as_str())
    {
        return Err(bad());
    }
    let lanes = object
        .get("lanes")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if lanes.len() != 2 {
        return Err(bad());
    }
    for (index, lane) in lanes.iter().enumerate() {
        let value = lane.as_object().ok_or_else(bad)?;
        exact_json_keys(
            value,
            &[
                "lane_id",
                "area_m2",
                "source_id",
                "provider_id",
                "tile_id",
                "area_id",
            ],
            &bad,
        )
        .map_err(|_| admission("supplied_native_v4.pair_lane_keys"))?;
        let expected = &input.lanes[index].binding;
        if value.get("lane_id").and_then(serde_json::Value::as_u64) != Some(index as u64)
            || value
                .get("area_m2")
                .and_then(serde_json::Value::as_f64)
                .map(f64::to_bits)
                != Some(expected.area_m2.to_bits())
            || value.get("source_id").and_then(serde_json::Value::as_str)
                != Some(expected.source_id.as_str())
            || value.get("provider_id").and_then(serde_json::Value::as_str)
                != Some(expected.provider_id.as_str())
            || value.get("tile_id").and_then(serde_json::Value::as_str)
                != Some(expected.tile_id.as_str())
            || value.get("area_id").and_then(serde_json::Value::as_str)
                != Some(expected.area_id.as_str())
        {
            return Err(bad());
        }
    }
    let bodies = object
        .get("lane_bodies")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if bodies.len() != 2 {
        return Err(bad());
    }
    let mut upper_depths = None;
    for (index, actual) in bodies.iter().enumerate() {
        if actual.get("schema").and_then(serde_json::Value::as_str)
            != Some("openwepp.native-connected-lane")
            || actual.get("version").and_then(serde_json::Value::as_u64) != Some(1)
            || actual
                .pointer("/sink_id/lane_id")
                .and_then(serde_json::Value::as_u64)
                != Some(index as u64)
        {
            return Err(bad());
        }
        let bytes = serde_json::to_vec(actual).map_err(|_| bad())?;
        let previous_lane_bodies = prior_pairs
            .iter()
            .map(|prior| -> Result<_, HillslopeCliError> {
                let prior: serde_json::Value =
                    super::supplied_native_publication::duplicate_free_json(prior)
                        .map_err(|_| bad())?;
                let lanes = prior
                    .get("lane_bodies")
                    .and_then(serde_json::Value::as_array)
                    .ok_or_else(bad)?;
                serde_json::to_vec(lanes.get(index).ok_or_else(bad)?).map_err(|_| bad())
            })
            .collect::<Result<Vec<_>, _>>()?;
        let depths = super::supplied_native_publication::validate_connected_lane_body(
            &bytes,
            &input.lanes[index].v3_projection(),
            day.day_ordinal,
            previous_lane_bodies,
        )
        .map_err(|_| admission("supplied_native_v4.pair_lane_body"))?;
        if index == 0 {
            upper_depths = Some(depths);
        }
    }
    let outlet = connected_hydraulic_outlet(&bodies[1], input.lanes[1].binding.area_m2)?;
    let budget = connected_whole_hillslope_budget(
        &bodies[0],
        input.lanes[0].binding.area_m2,
        &bodies[1],
        input.lanes[1].binding.area_m2,
    )?;
    if !super::supplied_native_publication::v5_json_bits_eq(
        object.get("hydraulic_outlet"),
        Some(&outlet),
    ) || !super::supplied_native_publication::v5_json_bits_eq(
        object.get("whole_hillslope_budget"),
        Some(&budget),
    ) {
        return Err(admission("supplied_native_v4.pair_budget"));
    }
    let ratio = input.lanes[0].binding.area_m2 / input.lanes[1].binding.area_m2;
    if object
        .get("receiver_area_ratio")
        .and_then(serde_json::Value::as_f64)
        .map(f64::to_bits)
        != Some(ratio.to_bits())
    {
        return Err(bad());
    }
    let hours = object
        .get("transfers")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if hours.len() != 24 {
        return Err(bad());
    }
    let upper_partitions = bodies[0]
        .pointer("/diagnostics/wb14_partitions")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let upper_hours = bodies[0]
        .pointer("/diagnostics/hourly")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    let lower_imports = bodies[1]
        .get("inter_ofe_liquid_receipts")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(bad)?;
    if [
        upper_partitions.len(),
        upper_hours.len(),
        lower_imports.len(),
    ] != [24; 3]
    {
        return Err(bad());
    }
    for (hour, wire_hour) in hours.iter().enumerate() {
        let value = wire_hour.as_object().ok_or_else(bad)?;
        exact_json_keys(
            value,
            &[
                "hour_ordinal",
                "interval_id",
                "wb14_runoff",
                "top_saturation",
                "lateral",
            ],
            &bad,
        )
        .map_err(|_| admission("supplied_native_v4.pair_transfer_keys"))?;
        if value
            .get("hour_ordinal")
            .and_then(serde_json::Value::as_u64)
            != Some(hour as u64)
        {
            return Err(bad());
        }
        if value.get("interval_id").and_then(serde_json::Value::as_u64)
            != Some(input.lanes[0].days[day_index].requests[hour].interval_id)
        {
            return Err(bad());
        }
        let partition = upper_partitions[hour].as_object().ok_or_else(bad)?;
        let authenticated_depth = upper_depths.ok_or_else(bad)?[hour];
        let number = |object: &serde_json::Map<String, serde_json::Value>, key| {
            object
                .get(key)
                .and_then(serde_json::Value::as_f64)
                .filter(|number| number.is_finite())
                .ok_or_else(bad)
        };
        let component_from_edges = |sink: &str| -> Result<(f64, f64), HillslopeCliError> {
            let edges = upper_hours[hour]
                .get("edges")
                .and_then(serde_json::Value::as_array)
                .ok_or_else(bad)?;
            let mut mass = 0.0;
            let mut energy = 0.0;
            for edge in edges {
                let edge = edge.as_object().ok_or_else(bad)?;
                if edge.get("kind").and_then(serde_json::Value::as_str) == Some("external_egress")
                    && edge.get("sink").and_then(serde_json::Value::as_str) == Some(sink)
                {
                    mass += number(edge, "mass_kg_m2")?;
                    energy += number(edge, "enthalpy_j_m2")?;
                }
            }
            Ok((mass, energy))
        };
        let wb14 = (
            number(partition, "runoff_kg_m2")?,
            number(partition, "runoff_j_m2")?,
        );
        let top = component_from_edges("TopSaturation")?;
        let lateral = component_from_edges("Lateral")?;
        let lower = lower_imports[hour].as_object().ok_or_else(bad)?;
        if lower.get("interval_id").and_then(serde_json::Value::as_u64)
            != Some(input.lanes[1].days[day_index].requests[hour].interval_id)
        {
            return Err(bad());
        }
        for ((name, mass, energy), label) in [
            (("wb14_runoff", wb14.0, wb14.1), "wb14-runoff"),
            (("top_saturation", top.0, top.1), "top-saturation"),
            (("lateral", lateral.0, lateral.1), "lateral"),
        ] {
            let component = value
                .get(name)
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            exact_json_keys(
                component,
                &[
                    "depth_m_donor",
                    "mass_kg_m2_donor",
                    "enthalpy_j_m2_donor",
                    "depth_m_receiver",
                    "mass_kg_m2_receiver",
                    "enthalpy_j_m2_receiver",
                ],
                &bad,
            )
            .map_err(|_| admission("supplied_native_v4.pair_component_keys"))?;
            let component_number = |name| {
                component
                    .get(name)
                    .and_then(serde_json::Value::as_f64)
                    .ok_or_else(bad)
            };
            let receiver_mass = mass * ratio;
            let receiver_energy = energy * ratio;
            let receipt = lower
                .get("components")
                .and_then(serde_json::Value::as_array)
                .and_then(|components| {
                    components.iter().find(|receipt| {
                        receipt.get("component").and_then(serde_json::Value::as_str) == Some(name)
                    })
                })
                .and_then(serde_json::Value::as_object)
                .ok_or_else(bad)?;
            let donor_depth = component_number("depth_m_donor")?;
            let receiver_depth = component_number("depth_m_receiver")?;
            let expected_depth = match name {
                "wb14_runoff" => authenticated_depth.wb14_runoff_m,
                "top_saturation" => authenticated_depth.top_saturation_m,
                "lateral" => authenticated_depth.lateral_m,
                _ => return Err(bad()),
            };
            if donor_depth.to_bits() != expected_depth.to_bits()
                || (donor_depth * 1000.0).to_bits() != mass.to_bits()
                || component_number("mass_kg_m2_donor")?.to_bits() != mass.to_bits()
                || component_number("enthalpy_j_m2_donor")?.to_bits() != energy.to_bits()
                || receiver_depth.to_bits() != (donor_depth * ratio).to_bits()
                || component_number("mass_kg_m2_receiver")?.to_bits() != receiver_mass.to_bits()
                || component_number("enthalpy_j_m2_receiver")?.to_bits()
                    != receiver_energy.to_bits()
                || number(receipt, "mass_kg_m2")?.to_bits() != receiver_mass.to_bits()
                || number(receipt, "enthalpy_j_m2")?.to_bits() != receiver_energy.to_bits()
                || receipt
                    .get("receiver_lineage")
                    .and_then(serde_json::Value::as_str)
                    != Some(
                        format!("native-connected-v4:lane0-to-lane1:{label}:hour{hour}").as_str(),
                    )
            {
                return Err(bad());
            }
        }
    }
    Ok(())
}

fn exact_json_keys(
    actual: &serde_json::Map<String, serde_json::Value>,
    expected: &[&str],
    bad: &impl Fn() -> HillslopeCliError,
) -> Result<(), HillslopeCliError> {
    if actual.len() != expected.len() || expected.iter().any(|key| !actual.contains_key(*key)) {
        return Err(bad());
    }
    Ok(())
}

fn parse_native_runfile(
    doc: &toml::Value,
    runfile: &Path,
    native_key: &'static str,
) -> Result<NativeRunfile, HillslopeCliError> {
    let top = doc
        .as_table()
        .ok_or_else(|| parse("runfile must be a TOML table"))?;
    exact_keys(
        top,
        &["schema", "run_name", "unit_system", "inputs", "outputs"],
        "top-level",
    )?;
    let schema = string(top, "schema", "top-level")?;
    let run_name = string(top, "run_name", "top-level")?;
    if schema != HILLSLOPE_RUNFILE_SCHEMA_ID
        || run_name.trim().is_empty()
        || string(top, "unit_system", "top-level")? != "metric"
    {
        return Err(parse(
            "native runfile schema, run_name, or unit_system is invalid",
        ));
    }
    let inputs = table(top, "inputs")?;
    let handoff = inputs
        .get(NATIVE_WATERSHED_EROSION_HANDOFF_KEY)
        .and_then(toml::Value::as_str)
        .map(|value| resolve(runfile, value))
        .transpose()?;
    let receiver_uri = inputs
        .get(NATIVE_WATERSHED_RECEIVER_PROFILE_KEY)
        .and_then(toml::Value::as_str)
        .map(ToString::to_string);
    let receiver = receiver_uri
        .as_deref()
        .map(|value| resolve(runfile, value))
        .transpose()?;
    let receiver_uri = match (receiver_uri, receiver.as_deref()) {
        (Some(uri), Some(path)) if Path::new(&uri).is_absolute() => {
            Some(relative_native_uri(runfile, path)?)
        }
        (uri, _) => uri,
    };
    let expected_inputs: &[&str] = if handoff.is_some() && receiver.is_some() {
        &[
            native_key,
            NATIVE_WATERSHED_EROSION_HANDOFF_KEY,
            NATIVE_WATERSHED_RECEIVER_PROFILE_KEY,
        ]
    } else if handoff.is_some() {
        &[native_key, NATIVE_WATERSHED_EROSION_HANDOFF_KEY]
    } else {
        &[native_key]
    };
    exact_keys(inputs, expected_inputs, "inputs")?;
    if handoff.is_some() && native_key != NATIVE_V4_KEY {
        return Err(parse(
            "native watershed erosion handoff requires supplied_native_ground_v4",
        ));
    }
    let outputs = table(top, "outputs")?;
    let native_hbp = outputs
        .get("pass")
        .and_then(toml::Value::as_str)
        .map(|value| resolve(runfile, value))
        .transpose()?;
    let expected_outputs: &[&str] = if native_hbp.is_some() {
        &["native_daily", "pass"]
    } else {
        &["native_daily"]
    };
    exact_keys(outputs, expected_outputs, "outputs")?;
    if native_hbp.is_some() != receiver.is_some() || native_hbp.is_some() != handoff.is_some() {
        return Err(parse(
            "native HBP requires handoff, receiver profile, and outputs.pass together",
        ));
    }
    let supplied_pointer = string(inputs, native_key, "inputs")?.to_string();
    let supplied_path = resolve(runfile, &supplied_pointer)?;
    let native_daily = resolve(runfile, string(outputs, "native_daily", "outputs")?)?;
    Ok(NativeRunfile {
        run_name: run_name.to_string(),
        supplied_pointer,
        supplied_path,
        native_daily,
        watershed_erosion_handoff: handoff,
        watershed_receiver_profile: receiver,
        watershed_receiver_profile_uri: receiver_uri,
        native_hbp,
    })
}

/// Generated supervisor runfiles use absolute execution paths.  HBP context
/// keeps a portable URI, relative to that generated runfile, while the actual
/// receiver path above remains the authenticated execution target.
fn relative_native_uri(runfile: &Path, target: &Path) -> Result<String, HillslopeCliError> {
    let base = runfile
        .parent()
        .ok_or_else(|| parse("native runfile parent"))?;
    let base_components: Vec<_> = base.components().collect();
    let target_components: Vec<_> = target.components().collect();
    if base_components.first() != target_components.first()
        || !matches!(base_components.first(), Some(Component::RootDir))
    {
        return Err(parse("native receiver path root"));
    }
    let mut shared = 0_usize;
    while shared < base_components.len()
        && shared < target_components.len()
        && base_components[shared] == target_components[shared]
    {
        shared += 1;
    }
    let mut relative = PathBuf::new();
    for component in &base_components[shared..] {
        if matches!(component, Component::Normal(_)) {
            relative.push("..");
        }
    }
    for component in &target_components[shared..] {
        if let Component::Normal(value) = component {
            relative.push(value);
        }
    }
    let rendered = relative.to_string_lossy().into_owned();
    if rendered.is_empty() || Path::new(&rendered).is_absolute() {
        return Err(parse("native receiver relative URI"));
    }
    Ok(rendered)
}

fn admit_native_watershed_erosion_handoff(
    path: &Path,
    supplied_sha256: &str,
    input: &supplied_native::SuppliedNativeGroundRunV4,
) -> Result<NativeWatershedErosionHandoffV1, HillslopeCliError> {
    let bytes = fs::read(path).map_err(|source| HillslopeCliError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let mut handoff: NativeWatershedErosionHandoffV1 = serde_json::from_slice(&bytes)
        .map_err(|_| admission("supplied_native_v4.watershed_erosion_handoff"))?;
    handoff.descriptor_path = path.to_path_buf();
    if handoff.schema != "openwepp.native-watershed-erosion-handoff"
        || handoff.version != 1
        || handoff.hillslope_id == 0
        || handoff.supplied_v4_sha256 != supplied_sha256
    {
        return Err(admission("supplied_native_v4.watershed_erosion_handoff"));
    }
    for (index, lane) in handoff.lanes.iter().enumerate() {
        if lane.binding != input.lanes[index].binding
            || !is_canonical_sha256(&lane.soil_sha256)
            || !is_canonical_sha256(&lane.slope_sha256)
        {
            return Err(admission("supplied_native_v4.watershed_erosion_handoff"));
        }
        for (candidate, expected) in [
            (&lane.soil_path, &lane.soil_sha256),
            (&lane.slope_path, &lane.slope_sha256),
        ] {
            let source = resolve(path, candidate)?;
            if sha256_file_hex(&source)
                .map_err(|_| admission("supplied_native_v4.watershed_erosion_handoff"))?
                != *expected
            {
                return Err(admission("supplied_native_v4.watershed_erosion_handoff"));
            }
        }
    }
    Ok(handoff)
}

/// Admit the descriptor's canonical source operands and construct the exact
/// production Wave-1 seed before a native candidate is allowed to run.  This
/// is deliberately separate from V4 decoding: the closed hydraulic document
/// never grows soil/slope payload fields.
struct NativeWatershedWave1Lane {
    seed: openwepp_hillslope_orchestrator::DirectWave1OperandSeed,
    /// Parsed `rfcu1` converted once from the legacy management mm basis.
    initial_rfcum_m: f64,
    /// Parsed `daydi1` in days.
    initial_daydis: f64,
    initial_rill_width_m: f64,
    /// Exact Julian dates with a selected positive-depth disturbance.
    disturbance_days: BTreeSet<usize>,
}

#[expect(
    clippy::float_cmp,
    reason = "Wave1 seed joins retain exact authenticated source aliases and area identity."
)]
fn native_watershed_wave1_seeds(
    request: &HillslopeRunRequest,
    handoff: &NativeWatershedErosionHandoffV1,
    input: &supplied_native::SuppliedNativeGroundRunV4,
) -> Result<[NativeWatershedWave1Lane; 2], HillslopeCliError> {
    let build = |lane_index: usize| -> Result<NativeWatershedWave1Lane, HillslopeCliError> {
        let source = &handoff.lanes[lane_index];
        let lane = &input.lanes[lane_index];
        let slope_path = resolve(&handoff.descriptor_path, &source.slope_path)?;
        let soil_path = resolve(&handoff.descriptor_path, &source.soil_path)?;
        let slope = super::parse_hillslope_slope_input(request, &slope_path)?;
        let management = openwepp_input_contract::parsers::management::parse_management_from_str(
            &lane.vegetated.management_utf8,
            openwepp_input_contract::parsers::management::ParseMode::Strict,
        )
        .map_err(|_| admission("supplied_native_v4.watershed_erosion_handoff.management"))?;
        let management = openwepp_hillslope_orchestrator::runtime_inputs::select_management_ofe(
            &management,
            lane.vegetated.management_ofe_index,
        )
        .map_err(|_| admission("supplied_native_v4.watershed_erosion_handoff.management_ofe"))?;
        let (initial_rfcum_m, initial_daydis, initial_rill_width_m) =
            native_watershed_initial_erosion_carry(&management)?;
        let disturbance_days = native_watershed_disturbance_days(&management)?;
        let soil = super::parse_hillslope_soil_input(request, &soil_path, &slope, &management)?;
        let native_field_capacity_theta = lane
            .hydraulics
            .layers
            .first()
            .ok_or_else(|| admission("supplied_native_v4.watershed_erosion_handoff.hydraulics"))?
            .field_capacity_theta_1;
        let seed = super::native_watershed_wave1_operand_seed(
            &soil,
            &slope,
            &management,
            native_field_capacity_theta,
        )?;
        let native_length_m = lane.hydraulics.subsurface.slope_length_m;
        let expected_width_m = lane.binding.area_m2 / native_length_m;
        if !seed.slplen_m.is_finite()
            || !seed.field_width_m.is_finite()
            || seed.slplen_m <= 0.0
            || seed.field_width_m <= 0.0
            || seed.slplen_m != native_length_m
            || seed.slplen_m * seed.field_width_m != lane.binding.area_m2
            || seed.field_width_m != expected_width_m
        {
            return Err(admission(
                "supplied_native_v4.watershed_erosion_handoff.geometry",
            ));
        }
        Ok(NativeWatershedWave1Lane {
            seed,
            initial_rfcum_m,
            initial_daydis,
            initial_rill_width_m,
            disturbance_days,
        })
    };
    Ok([build(0)?, build(1)?])
}

/// Extract the selected one-OFE cropland IC with the source units intact
/// until the one documented mm-to-m conversion at this adapter boundary.
fn native_watershed_initial_erosion_carry(
    management: &openwepp_input_contract::parsers::management::ManagementParseOutput,
) -> Result<(f64, f64, f64), HillslopeCliError> {
    let initial_ref = *management
        .schedule
        .ofe_initial_refs
        .first()
        .ok_or_else(|| admission("supplied_native_v4.watershed_erosion_handoff.initial"))?;
    let initial = management
        .registries
        .initials
        .get(
            initial_ref
                .checked_sub(1)
                .ok_or_else(|| admission("supplied_native_v4.watershed_erosion_handoff.initial"))?,
        )
        .ok_or_else(|| admission("supplied_native_v4.watershed_erosion_handoff.initial"))?;
    let openwepp_input_contract::parsers::management::InitialScenarioData::Cropland(data) =
        &initial.data
    else {
        return Err(admission(
            "supplied_native_v4.watershed_erosion_handoff.initial",
        ));
    };
    let rfcum_m = data.residue_line[0] / 1000.0;
    let daydis = data.base_line[2];
    if !rfcum_m.is_finite() || !daydis.is_finite() || rfcum_m < 0.0 || daydis < 0.0 {
        return Err(admission(
            "supplied_native_v4.watershed_erosion_handoff.initial",
        ));
    }
    let (_, width) = openwepp_hillslope_orchestrator::runtime_inputs::normalize_selected_cropland_initial_rill_width(
        data.thaw_line[4],
        data.rtyp,
        data.residue_line[4],
    )
    .map_err(|_| admission("supplied_native_v4.watershed_erosion_handoff.initial"))?;
    Ok((rfcum_m, daydis, width))
}

/// Resolve the actual selected schedule's positive-depth operation dates.
/// The native bridge has no within-day management executor, so only a day
/// proven operation-free is admissible; unrelated dates do not reject it.
fn native_watershed_disturbance_days(
    management: &openwepp_input_contract::parsers::management::ManagementParseOutput,
) -> Result<BTreeSet<usize>, HillslopeCliError> {
    let mut days = BTreeSet::new();
    for yearly_ref in management
        .schedule
        .slots
        .iter()
        .flat_map(|slot| slot.yearly_refs.iter().copied())
    {
        let yearly = management
            .registries
            .yearlies
            .get(yearly_ref.checked_sub(1).ok_or_else(|| {
                admission("supplied_native_v4.watershed_erosion_handoff.management")
            })?)
            .ok_or_else(|| admission("supplied_native_v4.watershed_erosion_handoff.management"))?;
        let openwepp_input_contract::parsers::management::YearlyScenarioData::Cropland(crop) =
            &yearly.data
        else {
            return Err(admission(
                "supplied_native_v4.watershed_erosion_handoff.management",
            ));
        };
        if crop.tilseq == 0 {
            continue;
        }
        let surface = management
            .registries
            .surfaces
            .get(crop.tilseq - 1)
            .ok_or_else(|| admission("supplied_native_v4.watershed_erosion_handoff.management"))?;
        for operation in &surface.operations {
            if operation.tildep > 0.0 {
                days.insert(operation.mdate);
            }
        }
    }
    Ok(days)
}

/// The bounded bridge admits only the source-proven zero frost regime.  Check
/// every retained hour rather than only a final endpoint: a transient freeze
/// or melt would make `ifrost = 0` an invented regime selection.
fn native_watershed_reject_snow_ice_or_frost_carry(
    result: &openwepp_hillslope_orchestrator::DirectVegetatedNativeDailyResult,
    carry: openwepp_hillslope_orchestrator::DirectErosionRuntimeCarry,
) -> Result<(), HillslopeCliError> {
    if carry.ifrost.0 != 0 {
        return Err(admission(
            "supplied_native_v4.watershed_erosion_handoff.ifrost",
        ));
    }
    for (hour, receipt) in result.receipt_snapshots().enumerate() {
        if receipt.request().forcing.ground_snow_kg_m2 != 0.0 {
            return Err(admission(
                "supplied_native_v4.watershed_erosion_handoff.snow",
            ));
        }
        if receipt.thermal_prestate().litter.ice.as_kg_m2() != 0.0
            || receipt.thermal_poststate().litter.ice.as_kg_m2() != 0.0
            || receipt.transport_poststate().litter.ice.as_kg_m2() != 0.0
        {
            return Err(admission(
                "supplied_native_v4.watershed_erosion_handoff.litter_ice",
            ));
        }
        if !receipt.thermal_warm_zero_ice_witness() || !receipt.transport_warm_zero_ice_witness() {
            return Err(HillslopeCliError::RuntimeSurfaceFailure {
                surface: "supplied_native_v4.watershed_erosion_handoff.phase_witness",
                detail: format!(
                    "actual native lane {} hour {} lacks accepted warm zero-ice witness",
                    result.lane_id(),
                    hour,
                ),
            });
        }
        for phases in [
            receipt
                .thermal_pre_soil_phases()
                .map_err(|_| admission("supplied_native_v4.watershed_erosion_handoff.frost"))?,
            receipt
                .thermal_post_soil_phases()
                .map_err(|_| admission("supplied_native_v4.watershed_erosion_handoff.frost"))?,
            receipt
                .transport_post_soil_phases()
                .map_err(|_| admission("supplied_native_v4.watershed_erosion_handoff.frost"))?,
        ] {
            if phases.iter().any(|phase| phase.ice.as_kg_m2() != 0.0) {
                return Err(admission(
                    "supplied_native_v4.watershed_erosion_handoff.soil_ice",
                ));
            }
        }
    }
    Ok(())
}

/// Execute the bounded native V4 sediment bridge for one committed hydraulic
/// candidate day.  It intentionally publishes nothing: HBP minor-2 and the
/// composite checkpoint remain the sole future publication boundary.
struct NativeWatershedWave1Day {
    upper: Vec<Option<openwepp_hillslope_orchestrator::DirectWave1ContinuityState>>,
    lower: Vec<Option<openwepp_hillslope_orchestrator::DirectWave1ContinuityState>>,
    carries: [openwepp_hillslope_orchestrator::DirectErosionRuntimeCarry; 2],
    carries_before_day: [openwepp_hillslope_orchestrator::DirectErosionRuntimeCarry; 2],
    lower_received_inflow: Vec<openwepp_hillslope_orchestrator::Wave1InflowOperands>,
    refusal_receipts: Vec<NativeWave1RefusalReceipt>,
    global_passby_routes_sediment: bool,
    global_runoff_depth_m: f64,
    global_peakro_m_s: f64,
}

#[derive(Clone)]
struct NativeWave1RefusalReceipt {
    hour: u8,
    upper_active: bool,
    widths_m: [f64; 4],
    inflow: openwepp_hillslope_orchestrator::Wave1InflowOperands,
    upper_totals: [f64; 5],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum NativeWave1ProducerRole {
    Upper,
    Lower,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum NativeWave1ProducerDisposition {
    Fatal,
    RefuseFluxClosure,
}

/// The flux-consistency diagnostic is a lower-receiver-only refusal.  An
/// upper failure has no committed source for the lower lane, and every other
/// typed error remains fatal regardless of producer role.
fn classify_native_wave1_producer_error(
    role: NativeWave1ProducerRole,
    source: &openwepp_hillslope_orchestrator::DirectRuntimeError,
) -> NativeWave1ProducerDisposition {
    if role == NativeWave1ProducerRole::Lower
        && matches!(
            source,
            openwepp_hillslope_orchestrator::DirectRuntimeError::DirectClosureToleranceExceeded {
                field: "erosion.wave1.flux_closure"
            }
        )
    {
        NativeWave1ProducerDisposition::RefuseFluxClosure
    } else {
        NativeWave1ProducerDisposition::Fatal
    }
}

/// Render a closed, receipt-lineaged diagnostic artifact for the actual
/// native erosion day.  This is intentionally separate from the V4 pair and
/// HBP schemas: it preserves the full 24-hour Wave-1 custody without claiming
/// that HBP framing/checkpoint integration is complete.
fn render_native_watershed_wave1_day(
    day: &NativeWatershedWave1Day,
    lanes: &[NativeWatershedWave1Lane; 2],
    input: &supplied_native::SuppliedNativeGroundRunV4,
    day_index: usize,
    runfile_sha256: &str,
    supplied_sha256: &str,
) -> Result<Vec<u8>, HillslopeCliError> {
    let identity = &input.lanes[0].days[day_index].identity;
    let state = |state: &openwepp_hillslope_orchestrator::DirectWave1ContinuityState| {
        serde_json::json!({
            "active": state.active,
            "qout_m2_s": state.qout_m2_s,
            "inflow_sediment_kg_m": state.inflow_sediment_kg_m,
            "exported_sediment_kg_m": state.exported_sediment_kg_m,
            "total_detachment_kg": state.total_detachment_kg,
            "total_deposition_kg": state.total_deposition_kg,
            "sediment_concentration_kg_m3": state.sediment_concentration_kg_m3,
            "exit_class_fractions": state.exit_class_fractions,
            "end_shear_coefficients": state.end_shear_coefficients,
            "end_transport_coefficients": state.end_transport_coefficients,
            "publication_closure_residual_kg_m": state.publication_closure_residual_kg_m,
            "flux_closure_residual": state.flux_closure_residual,
            "flux_closure_scale": state.flux_closure_scale,
            "flux_refused_quanta": state.flux_refused_quanta,
        })
    };
    let wire = serde_json::json!({
        "schema": "openwepp-native-wave1-erosion-day-v1",
        "version": 1,
        "status": "candidate-diagnostic-not-hbp",
        "runfile_sha256": runfile_sha256,
        "supplied_v4_sha256": supplied_sha256,
        "identity": {"day_ordinal": identity.day_ordinal, "day_interval_id": identity.day_interval_id, "utc_date": identity.utc_date},
        "source_lineage": input.lanes.iter().map(|lane| serde_json::json!({
            "lane_id": lane.lane.lane_id,
            "source_id": lane.binding.source_id,
            "provider_id": lane.binding.provider_id,
            "tile_id": lane.binding.tile_id,
            "area_id": lane.binding.area_id,
            "area_m2": lane.binding.area_m2,
        })).collect::<Vec<_>>(),
        "per_ofe_particle_classes": lanes.iter().map(|lane| lane.seed.classes.iter().map(|class| serde_json::json!({
            "diameter_m": class.dia_m,
            "specific_gravity": class.spg,
            "source_fraction": class.frac,
            "fall_velocity_m_s": class.fall_m_s,
        })).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "hours": {
            "upper": day.upper.iter().map(|value| value.as_ref().map(state)).collect::<Vec<_>>(),
            "lower": day.lower.iter().map(|value| value.as_ref().map(state)).collect::<Vec<_>>(),
        },
        "carries_after_day": day.carries.iter().map(|carry| serde_json::json!({
            "rfcum_m": carry.consolidation.rfcum_m,
            "daydis": carry.consolidation.daydis,
            "ifrost": carry.ifrost.0,
            "rill_width_m": carry.rill_width_m,
        })).collect::<Vec<_>>(),
        "carries_before_day": day.carries_before_day.iter().map(|carry| serde_json::json!({
            "rfcum_m": carry.consolidation.rfcum_m,
            "daydis": carry.consolidation.daydis,
            "ifrost": carry.ifrost.0,
            "rill_width_m": carry.rill_width_m,
        })).collect::<Vec<_>>(),
        "lower_received_inflow_operands": day.lower_received_inflow.iter().map(|inflow| serde_json::json!({
            "qin_m2_s": inflow.qin_m2_s,
            "qsout_kg_m_s": inflow.qsout_kg_m_s,
            "prior_slpend": inflow.prior_slpend,
            "prior_cnslp": inflow.prior_cnslp,
            "prior_end_shear": inflow.prior_end_shear,
            "prior_end_transport": inflow.prior_end_transport,
            "exit_fractions": inflow.exit_fractions,
        })).collect::<Vec<_>>(),
        "refusals": day.refusal_receipts.iter().map(|receipt| serde_json::json!({
            "hour": receipt.hour, "diagnostic": "erosion.wave1.flux_closure",
            "upper_candidate_disposition": "discarded", "lower_result": serde_json::Value::Null,
            "pair_accounting_disposition": "refused_zero_contribution",
            "widths_m": receipt.widths_m,
            "attempted_lower_inflow": {"qin_m2_s":receipt.inflow.qin_m2_s,"qsout_kg_m_s":receipt.inflow.qsout_kg_m_s,"prior_slpend":receipt.inflow.prior_slpend,"prior_cnslp":receipt.inflow.prior_cnslp,"prior_end_shear":receipt.inflow.prior_end_shear,"prior_end_transport":receipt.inflow.prior_end_transport,"exit_fractions":receipt.inflow.exit_fractions},
            "upper_candidate_totals": receipt.upper_totals,
        })).collect::<Vec<_>>(),
        "global_passby_gate": {"authority":"wave1_day_routes_sediment (irs.for/contin.for global day gate)", "routes_sediment":day.global_passby_routes_sediment, "runoff_depth_m":day.global_runoff_depth_m, "peakro_m_s":day.global_peakro_m_s, "lower_dispatch_count":day.lower_received_inflow.len()},
    });
    validate_v4_pair_numeric_values(&wire)?;
    serde_json::to_vec(&wire)
        .map_err(|_| admission("supplied_native_v4.watershed_erosion_handoff.result"))
}

#[expect(
    clippy::too_many_lines,
    reason = "The ordered two-lane erosion transaction retains custody and rollback sequence."
)]
fn execute_native_watershed_wave1_day(
    lanes: &[NativeWatershedWave1Lane; 2],
    carries: &mut [openwepp_hillslope_orchestrator::DirectErosionRuntimeCarry; 2],
    upper: &openwepp_hillslope_orchestrator::DirectVegetatedNativeDailyResult,
    lower: &openwepp_hillslope_orchestrator::DirectVegetatedNativeDailyResult,
    input: &supplied_native::SuppliedNativeGroundRunV4,
    day_index: usize,
) -> Result<NativeWatershedWave1Day, HillslopeCliError> {
    let carries_before_day = *carries;
    let seeds = [&lanes[0].seed, &lanes[1].seed];
    if input
        .lanes
        .iter()
        .flat_map(|lane| &lane.hydraulics.layers)
        .any(|layer| layer.frozen_depth_m != 0.0 || layer.frozen_water_m != 0.0)
    {
        return Err(admission(
            "supplied_native_v4.watershed_erosion_handoff.frost",
        ));
    }
    let results = [upper, lower];
    for lane in 0..2 {
        let date = &input.lanes[lane].days[day_index].identity.utc_date;
        let julian_day = supplied_native::calendar(date)
            .map_err(|_| admission("supplied_native_v4.watershed_erosion_handoff.date"))?
            .julian_day;
        if lanes[lane]
            .disturbance_days
            .contains(&usize::from(julian_day))
        {
            return Err(admission(
                "supplied_native_v4.watershed_erosion_handoff.disturbance",
            ));
        }
        native_watershed_reject_snow_ice_or_frost_carry(results[lane], carries[lane])?;
    }
    let mut rainfall = [[0.0_f64; 24]; 2];
    let mut surface = [[0.0_f64; 24]; 2];
    let roughness_rfcum_m = [
        carries[0].consolidation.rfcum_m,
        carries[1].consolidation.rfcum_m,
    ];
    let mut rill_width_prior_m = [carries[0].rill_width_m, carries[1].rill_width_m];
    for lane in 0..2 {
        for (hour, receipt) in results[lane].receipt_snapshots().enumerate() {
            let wb14 = receipt.wb14_partition().runoff_depth_m.as_meters();
            let top_saturation = receipt.gross_edges().fold(0.0, |sum, edge| {
                match edge {
                openwepp_hillslope_orchestrator::DirectNativeGrossEdgeSnapshot::ExternalEgress {
                    amount_m,
                    sink: "TopSaturation",
                    ..
                } => sum + amount_m,
                _ => sum,
            }
            });
            // WB14 runoff is the actual native `reid.for` excess-support
            // surface.  TopSaturation is added only to the hydraulic volume.
            rainfall[lane][hour] =
                results[lane].packet().rain_receipts[hour].mass.as_kg_m2() / 1000.0;
            surface[lane][hour] = wb14 + top_saturation;
        }
    }
    if rainfall[1].iter().any(|value| *value != 0.0) {
        return Err(admission(
            "supplied_native_v4.watershed_erosion_handoff.receiver_local_rain",
        ));
    }

    for lane in 0..2 {
        let mean_temperature_c = f64::midpoint(
            input.lanes[lane].days[day_index]
                .growth_weather
                .temperature_max_c,
            input.lanes[lane].days[day_index]
                .growth_weather
                .temperature_min_c,
        );
        carries[lane].consolidation =
            openwepp_hillslope_orchestrator::advance_erosion_consolidation(
                carries[lane].consolidation,
                &openwepp_hillslope_orchestrator::ErosionRfcumInputs {
                    precipitation_m: rainfall[lane].iter().sum(),
                    irrigation_depth_m: 0.0,
                    mean_temperature_c,
                    irrigation_is_furrow: false,
                    tillage_surface_disturbance: None,
                },
            )
            .map_err(|source| HillslopeCliError::SuppliedNativeGroundDirectRuntime { source })?;
    }
    let days_since_disturbance = [
        carries[0].consolidation.daydis,
        carries[1].consolidation.daydis,
    ];

    // `irs.for` computes one hillslope-global runmax/pkrmax before
    // `contin.for` enters OFE/hour processing.  Do not apply passby anew
    // per lane or per hour; positive upstream qin remains an explicit
    // lower-hour activation after this gate.
    let runoff_depth_m = surface
        .iter()
        .map(|hours| hours.iter().sum::<f64>())
        .fold(0.0_f64, f64::max);
    let peakro_m_s = surface
        .iter()
        .flat_map(|hours| hours.iter().copied())
        .fold(0.0_f64, f64::max)
        / 3600.0;
    let chain_day_routes =
        openwepp_hillslope_orchestrator::wave1_day_routes_sediment(runoff_depth_m, peakro_m_s);
    if !chain_day_routes {
        return Ok(NativeWatershedWave1Day {
            upper: (0..24)
                .map(|_| {
                    Some(openwepp_hillslope_orchestrator::DirectWave1ContinuityState::inactive())
                })
                .collect(),
            lower: (0..24)
                .map(|_| {
                    Some(openwepp_hillslope_orchestrator::DirectWave1ContinuityState::inactive())
                })
                .collect(),
            carries: *carries,
            carries_before_day,
            lower_received_inflow: Vec::new(),
            refusal_receipts: Vec::new(),
            global_passby_routes_sediment: false,
            global_runoff_depth_m: runoff_depth_m,
            global_peakro_m_s: peakro_m_s,
        });
    }
    let mut upper_hours = Vec::with_capacity(24);
    let mut lower_hours = Vec::with_capacity(24);
    let mut lower_received_inflow = Vec::with_capacity(24);
    let mut refusal_receipts = Vec::new();
    for hour in 0..24 {
        let upper_prior_width_m = rill_width_prior_m[0];
        let lower_prior_width_m = rill_width_prior_m[1];
        let build_daily = |lane: usize,
                           inflow: Option<openwepp_hillslope_orchestrator::Wave1InflowOperands>,
                           qin_m2_s: f64,
                           rill_width_prior_m: f64|
         -> Result<
            openwepp_hillslope_orchestrator::DirectWave1DailyState,
            HillslopeCliError,
        > {
            let local_rain = rainfall[lane][hour];
            let residue = results[lane].residue_partition();
            let growth = results[lane].biology().state_after();
            let random_roughness_m =
                openwepp_hillslope_orchestrator::erosion_daily_random_roughness(
                    seeds[lane].random_roughness_m,
                    seeds[lane].random_roughness_decay_coefficient,
                    roughness_rfcum_m[lane],
                    residue.buried_residue_kg_m2,
                )
                .map_err(|source| {
                    HillslopeCliError::SuppliedNativeGroundDirectRuntime { source }
                })?;
            let excess_m = results[lane]
                .receipt_snapshots()
                .nth(hour)
                .ok_or_else(|| admission("supplied_native_v4.watershed_erosion_handoff.hour"))?
                .wb14_partition()
                .runoff_depth_m
                .as_meters();
            let runoff_depth_m = surface[lane][hour];
            Ok(openwepp_hillslope_orchestrator::DirectWave1DailyState {
                peakro_m_s: runoff_depth_m / 3600.0,
                runoff_depth_m,
                effdrn_s: 3600.0,
                qin_m2_s,
                inflow,
                excess_intervals: vec![openwepp_hillslope_orchestrator::ErosionExcessInterval {
                    duration_s: 3600.0,
                    rainfall_intensity_m_s: local_rain / 3600.0,
                    excess_m,
                    snowmelt_active: false,
                }],
                canopy_cover_fraction: growth.canopy_cover_fraction,
                canopy_height_m: growth.canopy_height_m,
                interrill_cover_fraction: residue.interrill_cover_fraction,
                rill_cover_fraction: residue.rill_cover_fraction,
                live_root_mass_kg_m2: growth.root_mass_kg_m2,
                dead_root_mass_kg_m2: residue.root_residue_kg_m2,
                buried_residue_mass_kg_m2: residue.buried_residue_kg_m2,
                random_roughness_m,
                rill_width_prior_m,
                days_since_disturbance: days_since_disturbance[lane],
                frost_regime: openwepp_hillslope_orchestrator::ErosionFrostRegime::Unfrozen,
                // The admitted receiver profile has no local rain.  It may
                // still route/deposit incoming sediment but cannot create
                // interrill detachment from runon/lateral water.
                theta_suppressed: excess_m <= 0.0,
                beta: if local_rain > 0.0 { 0.5 } else { 1.0 },
                strldn: 0.0,
            })
        };
        let upper_daily = build_daily(0, None, 0.0, rill_width_prior_m[0])?;
        let upper_inputs =
            openwepp_hillslope_orchestrator::assemble_wave1_continuity_inputs_quantum(
                seeds[0],
                &upper_daily,
                chain_day_routes,
            )
            .map_err(|source| HillslopeCliError::SuppliedNativeGroundDirectRuntime { source })?;
        let upper_state = openwepp_hillslope_orchestrator::compute_direct_wave1_continuity_quantum(
            &upper_inputs,
            chain_day_routes,
        );
        let upper_state = match upper_state {
            Ok(state) => state,
            Err(source) => {
                match classify_native_wave1_producer_error(NativeWave1ProducerRole::Upper, &source)
                {
                    NativeWave1ProducerDisposition::Fatal => {
                        return Err(HillslopeCliError::SuppliedNativeGroundDirectRuntime {
                            source:
                                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDayExecutionFailure {
                                    lane_index: 0,
                                    day_index,
                                    detail: format!("hour={hour}; original={source}"),
                                },
                        });
                    }
                    NativeWave1ProducerDisposition::RefuseFluxClosure => {
                        return Err(admission(
                            "supplied_native_v4.watershed_erosion_handoff.upper_error_classification",
                        ));
                    }
                }
            }
        };
        carries[0].rill_width_m = upper_inputs.width_m;
        rill_width_prior_m[0] = upper_inputs.width_m;
        // INV-SED-016(b): lower intake is the committed upstream Wave-1
        // erosion-lineage discharge, never a water-surface reconstruction.
        let qin_m2_s = upper_state.qout_m2_s;
        let qsout_kg_m_s = upper_state.exported_sediment_kg_m / 3600.0;
        let exit_fractions = if qin_m2_s > 0.0 {
            upper_state.exit_class_fractions.ok_or_else(|| {
                admission("supplied_native_v4.watershed_erosion_handoff.exit_fractions")
            })?
        } else {
            [0.0; 5]
        };
        let inflow = openwepp_hillslope_orchestrator::Wave1InflowOperands {
            qin_m2_s,
            qsout_kg_m_s,
            prior_slpend: seeds[0].slpend,
            prior_cnslp: seeds[0].avg_slope,
            prior_end_shear: upper_state.end_shear_coefficients,
            prior_end_transport: upper_state.end_transport_coefficients,
            exit_fractions,
        };
        lower_received_inflow.push(inflow);
        let lower_daily = build_daily(1, Some(inflow), 0.0, rill_width_prior_m[1])?;
        let lower_inputs =
            openwepp_hillslope_orchestrator::assemble_wave1_continuity_inputs_quantum(
                seeds[1],
                &lower_daily,
                true,
            )
            .map_err(|source| HillslopeCliError::SuppliedNativeGroundDirectRuntime { source })?;
        let lower_state = openwepp_hillslope_orchestrator::compute_direct_wave1_continuity_quantum(
            &lower_inputs,
            true,
        );
        let lower_state = match lower_state {
            Ok(state) => state,
            Err(source)
                if classify_native_wave1_producer_error(
                    NativeWave1ProducerRole::Lower,
                    &source,
                ) == NativeWave1ProducerDisposition::RefuseFluxClosure =>
            {
                carries[1].rill_width_m = lower_inputs.width_m;
                rill_width_prior_m[1] = lower_inputs.width_m;
                refusal_receipts.push(NativeWave1RefusalReceipt {
                    hour: u8::try_from(hour).map_err(|_| {
                        admission("supplied_native_v4.watershed_erosion_handoff.hour")
                    })?,
                    upper_active: upper_state.active,
                    widths_m: [
                        upper_prior_width_m,
                        lower_prior_width_m,
                        upper_inputs.width_m,
                        lower_inputs.width_m,
                    ],
                    inflow,
                    upper_totals: [
                        upper_state.qout_m2_s,
                        upper_state.exported_sediment_kg_m,
                        upper_state.inflow_sediment_kg_m,
                        upper_state.total_detachment_kg,
                        upper_state.total_deposition_kg,
                    ],
                });
                upper_hours.push(Some(upper_state));
                lower_hours.push(None);
                continue;
            }
            Err(source) => return Err(HillslopeCliError::SuppliedNativeGroundDirectRuntime {
                source:
                    openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDayExecutionFailure {
                        lane_index: 1,
                        day_index,
                        detail: format!("hour={hour}; original={source}"),
                    },
            }),
        };
        carries[1].rill_width_m = lower_inputs.width_m;
        rill_width_prior_m[1] = lower_inputs.width_m;
        upper_hours.push(Some(upper_state));
        lower_hours.push(Some(lower_state));
    }
    Ok(NativeWatershedWave1Day {
        upper: upper_hours,
        lower: lower_hours,
        carries: *carries,
        carries_before_day,
        lower_received_inflow,
        refusal_receipts,
        global_passby_routes_sediment: true,
        global_runoff_depth_m: runoff_depth_m,
        global_peakro_m_s: peakro_m_s,
    })
}

/// Convert an actual local surface depth to the per-width Wave-1 inflow
/// discharge. `V=A·depth` and `A=W·L`, hence `qin=depth·L/3600`.
#[cfg(test)]
fn native_surface_qin_m2_s(
    surface_depth_m: f64,
    slope_length_m: f64,
) -> Result<f64, HillslopeCliError> {
    if !surface_depth_m.is_finite()
        || !slope_length_m.is_finite()
        || surface_depth_m < 0.0
        || slope_length_m <= 0.0
    {
        return Err(admission(
            "supplied_native_v4.watershed_erosion_handoff.qin",
        ));
    }
    Ok(surface_depth_m * slope_length_m / 3600.0)
}
fn exact_keys(
    table: &toml::map::Map<String, toml::Value>,
    expected: &[&str],
    surface: &'static str,
) -> Result<(), HillslopeCliError> {
    if table.len() != expected.len() || expected.iter().any(|key| !table.contains_key(*key)) {
        return Err(parse(format!(
            "native {surface} keys must be exactly {}",
            expected.join(",")
        )));
    }
    Ok(())
}
fn table<'a>(
    top: &'a toml::map::Map<String, toml::Value>,
    key: &'static str,
) -> Result<&'a toml::map::Map<String, toml::Value>, HillslopeCliError> {
    top.get(key)
        .and_then(toml::Value::as_table)
        .ok_or_else(|| parse(format!("native {key} must be a table")))
}
fn string<'a>(
    top: &'a toml::map::Map<String, toml::Value>,
    key: &'static str,
    surface: &'static str,
) -> Result<&'a str, HillslopeCliError> {
    top.get(key)
        .and_then(toml::Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| parse(format!("native {surface}.{key} must be a non-empty string")))
}
fn resolve(runfile: &Path, value: &str) -> Result<PathBuf, HillslopeCliError> {
    if value.contains('*') || value.contains('?') || value.contains('~') {
        return Err(parse("native paths may not use shell or glob syntax"));
    }
    let candidate = PathBuf::from(value);
    if candidate.is_absolute() {
        Ok(candidate)
    } else {
        Ok(runfile
            .parent()
            .ok_or_else(|| parse("runfile has no parent"))?
            .join(candidate))
    }
}
fn parse(detail: impl Into<String>) -> HillslopeCliError {
    parse_for(detail, "supplied_native_v1")
}
fn parse_for(detail: impl Into<String>, surface: &'static str) -> HillslopeCliError {
    HillslopeCliError::ParseFailure {
        surface,
        detail: detail.into(),
    }
}
fn relabel_parse(error: HillslopeCliError, surface: &'static str) -> HillslopeCliError {
    match error {
        HillslopeCliError::ParseFailure { detail, .. } => parse_for(detail, surface),
        other => other,
    }
}
fn native(field: &'static str) -> HillslopeCliError {
    admission(field)
}
fn admission(field: &'static str) -> HillslopeCliError {
    HillslopeCliError::SuppliedNativeGroundAdmission {
        source: supplied_native::admission(field),
    }
}
fn convert(error: supplied_native::SuppliedNativeConversionError) -> HillslopeCliError {
    match error {
        supplied_native::SuppliedNativeConversionError::Invalid(field) => admission(field),
        supplied_native::SuppliedNativeConversionError::Native(source) => {
            HillslopeCliError::SuppliedNativeGroundAdmission {
                source: crate::errors::SuppliedNativeGroundAdmissionError::NativeGroundAdmission {
                    source,
                },
            }
        }
        supplied_native::SuppliedNativeConversionError::Direct(source) => {
            HillslopeCliError::SuppliedNativeGroundDirectRuntime { source }
        }
    }
}
fn recheck_snapshot(
    runfile: &Path,
    run_digest: &str,
    supplied: &Path,
    supplied_digest: &str,
    field: &'static str,
) -> Result<(), HillslopeCliError> {
    let run = fs::read(runfile).map_err(|source| HillslopeCliError::Io {
        path: runfile.to_path_buf(),
        source,
    })?;
    let json = fs::read(supplied).map_err(|source| HillslopeCliError::Io {
        path: supplied.to_path_buf(),
        source,
    })?;
    if sha256_bytes_hex(&run) != run_digest || sha256_bytes_hex(&json) != supplied_digest {
        return Err(native(field));
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn write_final_manifest_v3(
    path: &Path,
    request: &HillslopeRunRequest,
    argv: &[String],
    runfile: &Path,
    config: &NativeRunfile,
    _input: &supplied_native::SuppliedNativeGroundRunV3,
    run_digest: &str,
    supplied_digest: &str,
    validated_outputs: Option<&ValidatedPublicOutputsSnapshot>,
) -> Result<(), HillslopeCliError> {
    let outputs = final_manifest_outputs(validated_outputs, "supplied_native_v3")?;
    write_final_manifest_common(
        path,
        request,
        argv,
        runfile,
        config,
        run_digest,
        supplied_digest,
        &outputs,
        "supplied_native_v3",
        validated_outputs,
    )
}

#[allow(clippy::too_many_arguments)]
fn write_final_manifest(
    path: &Path,
    request: &HillslopeRunRequest,
    argv: &[String],
    runfile: &Path,
    config: &NativeRunfile,
    input: &SuppliedNativeGroundRunV1,
    run_digest: &str,
    supplied_digest: &str,
    wire: &'static str,
    validated_outputs: Option<&ValidatedPublicOutputsSnapshot>,
) -> Result<(), HillslopeCliError> {
    let outputs = match validated_outputs {
        Some(outputs) => final_manifest_outputs(Some(outputs), wire)?,
        None => legacy_final_manifest_outputs(config, input)?,
    };
    write_final_manifest_common(
        path,
        request,
        argv,
        runfile,
        config,
        run_digest,
        supplied_digest,
        &outputs,
        wire,
        validated_outputs,
    )
}

#[allow(clippy::too_many_arguments)]
fn write_final_manifest_common(
    path: &Path,
    request: &HillslopeRunRequest,
    argv: &[String],
    runfile: &Path,
    config: &NativeRunfile,
    run_digest: &str,
    supplied_digest: &str,
    outputs: &BTreeMap<String, String>,
    wire: &'static str,
    validated_outputs: Option<&ValidatedPublicOutputsSnapshot>,
) -> Result<(), HillslopeCliError> {
    let binary = argv
        .first()
        .map(PathBuf::from)
        .ok_or_else(|| native("argv lacks binary path"))?;
    let binary_sha = sha256_file_hex(&binary).map_err(|source| HillslopeCliError::Io {
        path: binary.clone(),
        source,
    })?;
    let sidecar = write_release_sidecar_for_binary(&binary, BinaryRole::Hillslope)
        .map_err(|source| HillslopeCliError::ReleaseMetadata { source })?;
    let sidecar_sha = sha256_file_hex(&sidecar).map_err(|source| HillslopeCliError::Io {
        path: sidecar.clone(),
        source,
    })?;
    let mut inputs = BTreeMap::new();
    inputs.insert(runfile.display().to_string(), run_digest.to_string());
    inputs.insert(
        config.supplied_path.display().to_string(),
        supplied_digest.to_string(),
    );
    let value = NativeFinalManifest {
        schema: "openwepp-hillslope-run-manifest-v1".into(),
        engine: "openwepp".into(),
        binary_path: binary.display().to_string(),
        binary_sha256: binary_sha,
        binary_sidecar_path: sidecar.display().to_string(),
        binary_sidecar_sha256: sidecar_sha,
        source_commit: git_source_commit_or_unknown(),
        invoked_utc: utc_now_rfc3339().map_err(|_| {
            native(match wire {
                "supplied_native_v3" => "supplied_native_v3.sink_commit",
                "supplied_native_v2" => "supplied_native_v2.sink_commit",
                _ => "supplied_native_v1.sink_commit",
            })
        })?,
        argv: argv.to_vec(),
        run_dir: request.run_dir.display().to_string(),
        run_file: request.run_file.display().to_string(),
        input_checksums: inputs.clone(),
        output_checksums: outputs.clone(),
    };
    install_or_validate_final_manifest(path, &value, wire, validated_outputs)
}

/// V1 has no completed-set admission path. Keep its established manifest
/// behavior unchanged while V2/V3 bind finalization to retained snapshots.
fn legacy_final_manifest_outputs(
    config: &NativeRunfile,
    input: &SuppliedNativeGroundRunV1,
) -> Result<BTreeMap<String, String>, HillslopeCliError> {
    let dir = config
        .native_daily
        .join(input.run_binding.run_id.to_string())
        .join("lane-000");
    let mut outputs = BTreeMap::new();
    for day in &input.days {
        for path in [
            dir.join(format!("day-{}.json", day.identity.day_interval_id)),
            dir.join(format!(
                "day-{}.manifest.json",
                day.identity.day_interval_id
            )),
        ] {
            let digest = sha256_file_hex(&path).map_err(|source| HillslopeCliError::Io {
                path: path.clone(),
                source,
            })?;
            outputs.insert(path.display().to_string(), digest);
        }
    }
    Ok(outputs)
}

fn final_manifest_outputs(
    outputs: Option<&ValidatedPublicOutputsSnapshot>,
    wire: &'static str,
) -> Result<BTreeMap<String, String>, HillslopeCliError> {
    let outputs = outputs
        .ok_or_else(|| final_manifest_sink_commit("missing validated public outputs", wire))?;
    Ok(outputs
        .files
        .iter()
        .map(|(path, output)| (path.display().to_string(), output.digest.clone()))
        .collect())
}

fn install_or_validate_final_manifest(
    path: &Path,
    value: &NativeFinalManifest,
    wire: &'static str,
    outputs: Option<&ValidatedPublicOutputsSnapshot>,
) -> Result<(), HillslopeCliError> {
    let bytes = serde_json::to_vec(value)
        .map_err(|source| HillslopeCliError::ManifestSerialize { source })?;
    if let Some(outputs) = outputs {
        #[cfg(test)]
        test_replace_validated_output_before_final_install(outputs)?;
        recheck_validated_public_outputs(
            outputs,
            match wire {
                "supplied_native_v4" => "supplied_native_v4.completed_set",
                "supplied_native_v3" => "supplied_native_v3.completed_set",
                "supplied_native_v2" => "supplied_native_v2.completed_set",
                _ => "supplied_native_v1.sink_commit",
            },
        )?;
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| HillslopeCliError::OutputDirectoryCreate {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    match atomic_create_only(path, &bytes) {
        Ok(AtomicCreateOnly::Created) => Ok(()),
        Ok(AtomicCreateOnly::AlreadyExists) => validate_existing_final_manifest(path, value, wire),
        Err(error) => Err(native_final_publication(error, wire)),
    }
}

fn native_final_publication(
    error: super::supplied_native_publication::NativeDayPublicationError,
    wire: &'static str,
) -> HillslopeCliError {
    sink_commit_wire(error, wire)
}

fn final_manifest_sink_commit(detail: &'static str, wire: &'static str) -> HillslopeCliError {
    sink_commit_wire(detail, wire)
}

fn sink_commit(error: impl std::fmt::Display) -> HillslopeCliError {
    sink_commit_wire(error, "supplied_native_v1")
}

fn sink_commit_wire(error: impl std::fmt::Display, wire: &'static str) -> HillslopeCliError {
    HillslopeCliError::SuppliedNativeGroundAdmission {
        source: supplied_native::sink_commit_error(
            if wire == "supplied_native_v4" {
                "supplied_native_v4.sink_commit"
            } else if wire == "supplied_native_v3" {
                "supplied_native_v3.sink_commit"
            } else if wire == "supplied_native_v2" {
                "supplied_native_v2.sink_commit"
            } else {
                "supplied_native_v1.sink_commit"
            },
            error,
        ),
    }
}

fn validate_existing_final_manifest(
    path: &Path,
    expected: &NativeFinalManifest,
    wire: &'static str,
) -> Result<(), HillslopeCliError> {
    let metadata = fs::symlink_metadata(path).map_err(|source| HillslopeCliError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    if !metadata.file_type().is_file() {
        return Err(final_manifest_sink_commit(
            "existing final manifest is nonregular",
            wire,
        ));
    }
    let bytes = fs::read(path).map_err(|source| HillslopeCliError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let actual: NativeFinalManifest = serde_json::from_slice(&bytes)
        .map_err(|_| final_manifest_sink_commit("existing final manifest is corrupt", wire))?;
    if !valid_rfc3339_utc(&actual.invoked_utc) {
        return Err(final_manifest_sink_commit(
            "existing final manifest invoked_utc is invalid",
            wire,
        ));
    }
    if actual.schema != expected.schema
        || actual.engine != expected.engine
        || actual.binary_path != expected.binary_path
        || actual.binary_sha256 != expected.binary_sha256
        || actual.binary_sidecar_path != expected.binary_sidecar_path
        || actual.binary_sidecar_sha256 != expected.binary_sidecar_sha256
        || actual.source_commit != expected.source_commit
        || actual.argv != expected.argv
        || actual.run_dir != expected.run_dir
        || actual.run_file != expected.run_file
        || actual.input_checksums != expected.input_checksums
        || actual.output_checksums != expected.output_checksums
    {
        return Err(final_manifest_sink_commit(
            "existing final manifest conflicts with native run",
            wire,
        ));
    }
    Ok(())
}

/// The manifest writer only emits RFC 3339 UTC timestamps.  Validate that
/// narrow accepted form on retry without enabling a broader parsing feature.
fn valid_rfc3339_utc(value: &str) -> bool {
    if !value.is_ascii() {
        return false;
    }
    let Some(stem) = value.strip_suffix('Z') else {
        return false;
    };
    let Some((date, time)) = stem.split_once('T') else {
        return false;
    };
    if date.len() != 10
        || time.len() < 8
        || date.as_bytes().get(4) != Some(&b'-')
        || date.as_bytes().get(7) != Some(&b'-')
        || time.as_bytes().get(2) != Some(&b':')
        || time.as_bytes().get(5) != Some(&b':')
    {
        return false;
    }
    let digits = |text: &str| text.bytes().all(|byte| byte.is_ascii_digit());
    let date_digits = [
        &date[0..4],
        &date[5..7],
        &date[8..10],
        &time[0..2],
        &time[3..5],
        &time[6..8],
    ];
    if date_digits.iter().any(|part| !digits(part)) {
        return false;
    }
    let fraction = &time[8..];
    if !fraction.is_empty()
        && (!fraction.starts_with('.') || fraction.len() == 1 || !digits(&fraction[1..]))
    {
        return false;
    }
    let number = |part: &str| part.parse::<u32>().ok();
    let (Some(year), Some(month), Some(day), Some(hour), Some(minute), Some(second)) = (
        number(&date[0..4]),
        number(&date[5..7]),
        number(&date[8..10]),
        number(&time[0..2]),
        number(&time[3..5]),
        number(&time[6..8]),
    ) else {
        return false;
    };
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 400 == 0 || (year % 4 == 0 && year % 100 != 0) => 29,
        2 => 28,
        _ => return false,
    };
    day > 0 && day <= days && hour < 24 && minute < 60 && second < 60
}

#[cfg(test)]
mod tests {
    use openwepp_hillslope_orchestrator::supplied_native_contract::DirectGenericColdRunInput;
    use openwepp_hillslope_orchestrator::{
        DirectSuppliedNativeV2RestartContext, DirectSuppliedNativeV2RestoreInputs,
    };
    use std::collections::BTreeMap;

    fn wire_u32(bytes: &[u8], offset: &mut usize) -> u32 {
        let value = u32::from_le_bytes(bytes[*offset..*offset + 4].try_into().expect("u32"));
        *offset += 4;
        value
    }

    fn skip_wire_string(bytes: &[u8], offset: &mut usize) {
        *offset += usize::try_from(wire_u32(bytes, offset)).expect("string length");
    }

    /// Test-only framing reconstruction: retain native metadata verbatim while
    /// replacing its directory/payload region with a coherent empty directory.
    fn native_empty_directory_packet(bytes: &[u8]) -> Vec<u8> {
        let mut offset = usize::try_from(u32::from_le_bytes(
            bytes[13..17].try_into().expect("header length"),
        ))
        .expect("header length fits");
        offset += 18; // hillslope dimensions through max_layers
        skip_wire_string(bytes, &mut offset); // calendar
        offset += 5; // metadata flag, simulation mode, native profile
        skip_wire_string(bytes, &mut offset); // canonical native context
        let particle_count = usize::try_from(wire_u32(bytes, &mut offset)).expect("particle count");
        offset += particle_count * 8;
        let year_count = usize::try_from(wire_u32(bytes, &mut offset)).expect("year count");
        offset += year_count * 15;
        let registry_count = usize::try_from(wire_u32(bytes, &mut offset)).expect("registry count");
        for _ in 0..registry_count {
            offset += 8; // native registry fixed fields
            skip_wire_string(bytes, &mut offset);
        }
        let directory_start = offset;
        let mut packet = bytes[..directory_start].to_vec();
        packet.extend_from_slice(&0_u32.to_le_bytes());
        packet.extend_from_slice(&super::super::crc32c(&packet[directory_start..]).to_le_bytes());
        let file_crc_offset = packet.len();
        packet.extend_from_slice(&0_u32.to_le_bytes());
        packet.extend_from_slice(&0_u32.to_le_bytes());
        packet.extend_from_slice(b"ENDHBP01");
        let file_crc = super::super::crc32c(&packet);
        packet[file_crc_offset..file_crc_offset + 4].copy_from_slice(&file_crc.to_le_bytes());
        packet
    }

    fn assert_hbp_error_id<T>(
        result: Result<T, openwepp_input_contract::parsers::hbp::HbpParseError>,
        expected: &str,
    ) {
        match result {
            Ok(_) => panic!("candidate must reject"),
            Err(error) => assert_eq!(error.contract_error_id(), expected),
        }
    }

    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "The retained control roundtrip is an ordered production-custody fixture."
    )]
    fn retained_cut08_control_native_hbp_roundtrips_through_production_conversion() {
        const CONTROL: &[u8] = include_bytes!(
            "../../../../docs/work-packages/20261221-native-watershed-handoff-001/artifacts/receiver-stable-08/reproduction-01/control/output/hillslope-jobs/H1/H1.hbp"
        );
        assert_eq!(
            format!("{:x}", sha2::Sha256::digest(CONTROL)),
            "f6573b6f8e4c8facba11d0772b91e2de7e38ee0fce5b399dd20b3aa8d694376a",
            "the cut08 refusal control is retained exactly"
        );
        let source = Path::new("H1.hbp");
        let history = openwepp_input_contract::parsers::hbp::parse_native_hbp_history_from_bytes(
            CONTROL,
            source,
            openwepp_input_contract::parsers::hbp::HbpParseOptions::strict(),
        )
        .expect("retained cut08 control parses as complete history");
        assert!(
            history
                .days
                .iter()
                .any(|day| !day.refusal_receipts.is_empty()),
            "this control exercises real refusal operands"
        );
        let native_context = serde_json::to_string(&history.context).expect("canonical context");
        let producer_binary_sha256 = history
            .provenance
            .producer_label
            .strip_prefix("sha256:")
            .expect("producer label digest")
            .to_owned();
        let input = super::super::NativeHbpInput {
            hillslope_id: history.hillslope_id,
            calendar_year: history.days[0].calendar_year,
            descriptor_sha256: history.provenance.descriptor_sha256,
            native_context,
            producer_binary_sha256,
            created_utc: history.provenance.created_utc.clone(),
            particle_diameter_m: history
                .particle_diameter_m
                .as_slice()
                .try_into()
                .expect("five native particle diameters"),
            days: history
                .days
                .iter()
                .map(super::native_hbp_day_from_validated)
                .collect::<Result<Vec<_>, _>>()
                .expect("production native day conversion"),
        };
        let rebuilt =
            super::super::build_native_watershed_hbp(&input).expect("production native HBP writer");
        assert_eq!(
            rebuilt, CONTROL,
            "retained metadata rebuild is byte-identical"
        );
        let reparsed = openwepp_input_contract::parsers::hbp::parse_native_hbp_history_from_bytes(
            &rebuilt,
            source,
            openwepp_input_contract::parsers::hbp::HbpParseOptions::strict(),
        )
        .expect("rebuilt complete history parses");
        let parse_prefix = |bytes: &[u8]| {
            openwepp_input_contract::parsers::hbp::parse_native_hbp_prefix_from_bytes(
                bytes,
                source,
                openwepp_input_contract::parsers::hbp::HbpParseOptions::strict(),
            )
        };
        assert_eq!(
            parse_prefix(CONTROL)
                .expect("complete history is a valid private prefix")
                .days()
                .len(),
            history.days.len()
        );
        assert_hbp_error_id(
            openwepp_input_contract::parsers::hbp::parse_hbp_from_bytes(
                CONTROL,
                source,
                openwepp_input_contract::parsers::hbp::HbpParseOptions::strict(),
            ),
            "HBP-E-021",
        );
        let mut leading = input.clone();
        leading.days.truncate(1);
        let leading = super::super::build_native_watershed_hbp(&leading)
            .expect("production builder retains a leading prefix");
        assert_eq!(
            parse_prefix(&leading).expect("leading prefix").days().len(),
            1
        );
        let incomplete =
            openwepp_input_contract::parsers::hbp::parse_native_hbp_history_from_bytes(
                &leading,
                source,
                openwepp_input_contract::parsers::hbp::HbpParseOptions::strict(),
            )
            .expect_err("ordinary history admission refuses a private prefix");
        assert_eq!(incomplete.contract_error_id(), "HBP-E-022");
        let empty = native_empty_directory_packet(CONTROL);
        assert_hbp_error_id(parse_prefix(&empty), "HBP-E-010");
        let mut extra = input.clone();
        extra.days.push(extra.days[0].clone());
        let extra = super::super::build_native_watershed_hbp(&extra)
            .expect("production builder emits the attempted extra prefix");
        // The duplicated final day makes the derived year cardinality/range
        // inconsistent before directory duplicate checking begins.
        assert_hbp_error_id(parse_prefix(&extra), "HBP-E-008");
        let mut semantic_extra = input.clone();
        let mut third = semantic_extra.days[1].clone();
        third.julian_day += 1;
        semantic_extra.days.push(third);
        let semantic_extra = super::super::build_native_watershed_hbp(&semantic_extra)
            .expect("production builder emits ordered semantic excess candidate");
        assert_hbp_error_id(parse_prefix(&semantic_extra), "HBP-E-022");
        let mut nonleading = input.clone();
        nonleading.days = vec![nonleading.days[1].clone()];
        let nonleading = super::super::build_native_watershed_hbp(&nonleading)
            .expect("production builder emits a nonleading candidate");
        assert_hbp_error_id(parse_prefix(&nonleading), "HBP-E-022");
        let mut reordered = input.clone();
        reordered.days.reverse();
        let reordered = super::super::build_native_watershed_hbp(&reordered)
            .expect("production builder emits reordered candidate");
        // Reversal makes the writer's derived year range descend before the
        // directory is reached, so the year-table guard has precedence.
        assert_hbp_error_id(parse_prefix(&reordered), "HBP-E-008");
        for (original, roundtrip) in history.days.iter().zip(&reparsed.days) {
            let exact = |left: f64, right: f64, field: &str| {
                assert_eq!(left.to_bits(), right.to_bits(), "{field}");
            };
            for (field, left, right) in [
                (
                    "surface",
                    original.terminal_surface_volume_m3,
                    roundtrip.terminal_surface_volume_m3,
                ),
                (
                    "lateral",
                    original.terminal_lateral_volume_m3,
                    roundtrip.terminal_lateral_volume_m3,
                ),
                (
                    "duration",
                    original.duration_seconds,
                    roundtrip.duration_seconds,
                ),
                (
                    "peak",
                    original.peak_surface_runoff_m3_s,
                    roundtrip.peak_surface_runoff_m3_s,
                ),
                (
                    "detachment",
                    original.total_detachment_kg,
                    roundtrip.total_detachment_kg,
                ),
                (
                    "deposition",
                    original.total_deposition_kg,
                    roundtrip.total_deposition_kg,
                ),
            ] {
                exact(left, right, field);
            }
            for (field, left, right) in [
                (
                    "concentration",
                    &original.sediment_concentration_kg_m3,
                    &roundtrip.sediment_concentration_kg_m3,
                ),
                (
                    "fraction",
                    &original.particle_flow_fraction,
                    &roundtrip.particle_flow_fraction,
                ),
                (
                    "hourly surface",
                    &original.hourly_surface_volume_m3,
                    &roundtrip.hourly_surface_volume_m3,
                ),
                (
                    "hourly sediment",
                    &original.hourly_sediment_mass_kg,
                    &roundtrip.hourly_sediment_mass_kg,
                ),
                (
                    "hourly lateral",
                    &original.hourly_lateral_volume_m3,
                    &roundtrip.hourly_lateral_volume_m3,
                ),
                (
                    "soil water",
                    &original.state.soil_water_kg_m2,
                    &roundtrip.state.soil_water_kg_m2,
                ),
                (
                    "soil enthalpy",
                    &original.state.soil_enthalpy_j_m2,
                    &roundtrip.state.soil_enthalpy_j_m2,
                ),
            ] {
                for (left, right) in left.iter().zip(right) {
                    exact(*left, *right, field);
                }
            }
            for (field, left, right) in [
                (
                    "litter water",
                    original.state.litter_water_kg_m2,
                    roundtrip.state.litter_water_kg_m2,
                ),
                (
                    "litter enthalpy",
                    original.state.litter_enthalpy_j_m2,
                    roundtrip.state.litter_enthalpy_j_m2,
                ),
                ("rfcum", original.state.rfcum_m, roundtrip.state.rfcum_m),
                (
                    "daydis",
                    original.state.daydis_day,
                    roundtrip.state.daydis_day,
                ),
                (
                    "rill width",
                    original.state.rill_width_m,
                    roundtrip.state.rill_width_m,
                ),
                ("ifrost", original.state.ifrost, roundtrip.state.ifrost),
            ] {
                for (left, right) in left.into_iter().zip(right) {
                    exact(left, right, field);
                }
            }
            for (left, right) in original
                .refusal_receipts
                .iter()
                .zip(&roundtrip.refusal_receipts)
            {
                for (field, left, right) in [
                    ("refusal width", &left.widths_m[..], &right.widths_m[..]),
                    (
                        "refusal inflow",
                        &left.attempted_lower_inflow[..],
                        &right.attempted_lower_inflow[..],
                    ),
                    (
                        "refusal total",
                        &left.upper_totals[..],
                        &right.upper_totals[..],
                    ),
                ] {
                    for (left, right) in left.iter().zip(right) {
                        exact(*left, *right, field);
                    }
                }
            }
        }
    }

    #[test]
    fn refused_pair_hour_excludes_discarded_upper_from_accounted_totals() {
        let mut discarded = openwepp_hillslope_orchestrator::DirectWave1ContinuityState::inactive();
        discarded.total_detachment_kg = 7.0;
        discarded.total_deposition_kg = 2.0;
        let mut upper = openwepp_hillslope_orchestrator::DirectWave1ContinuityState::inactive();
        upper.total_detachment_kg = 3.0;
        upper.total_deposition_kg = 1.0;
        let mut lower = openwepp_hillslope_orchestrator::DirectWave1ContinuityState::inactive();
        lower.total_detachment_kg = 5.0;
        lower.total_deposition_kg = 1.0;
        assert_eq!(
            super::native_wave1_accounted_totals(
                &[Some(discarded), Some(upper)],
                &[None, Some(lower)],
                &std::collections::BTreeSet::from([0_usize]),
            ),
            (8.0, 2.0)
        );
    }

    #[test]
    fn native_wave1_qin_uses_depth_times_length_not_width_division() {
        // A=100 m2, L=10 m, W=10 m: V=depth*A and
        // V/(W*3600)=depth*L/3600.
        let qin = super::native_surface_qin_m2_s(0.02, 10.0).expect("valid geometry");
        assert!((qin - (0.02 * 10.0 / 3600.0)).abs() < 1.0e-15);
        assert!(super::native_surface_qin_m2_s(0.02, 0.0).is_err());
        assert!(super::native_surface_qin_m2_s(-0.02, 10.0).is_err());
    }

    #[test]
    fn native_wave1_initial_rill_width_uses_selected_ic_normalization() {
        // `infile.for`: temporary raw-zero rills start at 0.15 m, whereas
        // permanent raw-zero rills start at their normalized spacing.
        assert_eq!(
            openwepp_hillslope_orchestrator::runtime_inputs::normalize_selected_cropland_initial_rill_width(0.0, 1, 0.8)
                .expect("temporary IC width"),
            (0.8, 0.15)
        );
        assert_eq!(
            openwepp_hillslope_orchestrator::runtime_inputs::normalize_selected_cropland_initial_rill_width(0.0, 2, 0.8)
                .expect("permanent IC width"),
            (0.8, 0.8)
        );
        assert_eq!(
            openwepp_hillslope_orchestrator::runtime_inputs::normalize_selected_cropland_initial_rill_width(0.0, 2, 0.0)
                .expect("nonpositive spacing normalizes"),
            (1.0, 1.0)
        );
        assert_eq!(
            openwepp_hillslope_orchestrator::runtime_inputs::normalize_selected_cropland_initial_rill_width(0.35, 1, 0.8)
                .expect("positive raw width retained"),
            (0.8, 0.35)
        );
        assert_eq!(
            openwepp_hillslope_orchestrator::runtime_inputs::normalize_selected_cropland_initial_rill_width(0.9, 1, 0.8)
                .expect("positive width is capped at spacing"),
            (0.8, 0.8)
        );
        assert_eq!(
            openwepp_hillslope_orchestrator::runtime_inputs::normalize_selected_cropland_initial_rill_width(0.0, 1, 0.1)
                .expect("temporary default is capped at spacing"),
            (0.1, 0.1)
        );
        assert!(openwepp_hillslope_orchestrator::runtime_inputs::normalize_selected_cropland_initial_rill_width(f64::NAN, 1, 0.8).is_err());
        assert!(openwepp_hillslope_orchestrator::runtime_inputs::normalize_selected_cropland_initial_rill_width(0.1, 1, f64::NAN).is_err());
        assert_eq!(
            openwepp_hillslope_orchestrator::runtime_inputs::normalize_selected_cropland_initial_rill_width(-0.1, 1, -0.8)
                .expect("negative raw geometry normalizes"),
            (1.0, 0.15)
        );
        assert_eq!(
            openwepp_hillslope_orchestrator::runtime_inputs::normalize_selected_cropland_initial_rill_width(-0.1, 2, -0.8)
                .expect("negative permanent geometry normalizes"),
            (1.0, 1.0)
        );
        assert!(openwepp_hillslope_orchestrator::runtime_inputs::normalize_selected_cropland_initial_rill_width(0.1, 3, 0.8).is_err());
    }

    #[test]
    fn native_wave1_only_lower_flux_closure_is_refusable() {
        use openwepp_hillslope_orchestrator::DirectRuntimeError;

        let flux = DirectRuntimeError::DirectClosureToleranceExceeded {
            field: "erosion.wave1.flux_closure",
        };
        let unrelated_closure = DirectRuntimeError::DirectClosureToleranceExceeded {
            field: "erosion.wave1.publication_closure",
        };
        let unrelated_error = DirectRuntimeError::DirectDomainViolation { field: "TOL007" };
        assert_eq!(
            super::classify_native_wave1_producer_error(
                super::NativeWave1ProducerRole::Lower,
                &flux
            ),
            super::NativeWave1ProducerDisposition::RefuseFluxClosure,
        );
        for (role, error) in [
            (super::NativeWave1ProducerRole::Upper, &flux),
            (super::NativeWave1ProducerRole::Lower, &unrelated_closure),
            (super::NativeWave1ProducerRole::Upper, &unrelated_closure),
            (super::NativeWave1ProducerRole::Lower, &unrelated_error),
            (super::NativeWave1ProducerRole::Upper, &unrelated_error),
        ] {
            assert_eq!(
                super::classify_native_wave1_producer_error(role, error),
                super::NativeWave1ProducerDisposition::Fatal,
            );
        }
    }

    #[test]
    fn supplied_restart_option_allows_authenticated_resume_and_stop() {
        let digest = "a".repeat(64);
        let argv = vec![
            "--supplied-native-resume".into(),
            "checkpoint.json".into(),
            "--supplied-native-checkpoint-sha256".into(),
            digest.clone(),
            "--supplied-native-stop-after-commit".into(),
        ];
        let (stop, resume) =
            super::supplied_restart_option(&argv, "supplied_native_v2.restart_argument")
                .expect("combined flags");
        assert!(stop);
        assert_eq!(resume.expect("resume").1, digest);
    }
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use sha2::Digest;

    use openwepp_hillslope_orchestrator::test_instrumentation::{
        ActualSolverEntryCounts, actual_solver_entry_counts, reset_actual_solver_entry_counts,
    };

    use crate::api::HillslopeRunRequest;
    use crate::errors::{HillslopeCliError, SuppliedNativeGroundAdmissionError};
    use crate::policy::SidecarPolicy;
    use crate::{HillslopeRuntimeSelectionPolicy, execute_hillslope_run_with_runtime_policy};

    use super::super::supplied_native::{
        set_test_v4_fail_after_upper, take_test_v4_upper_completions,
    };
    use super::super::supplied_native_publication::{
        DayPublicationFault, set_test_day_manifest_publication_failure,
        set_test_day_publication_failure, set_test_final_manifest_failure,
        set_test_final_manifest_failure_for_path,
    };
    use super::{
        TEST_MUTATE_RUNFILE_AFTER_DAY_ONE, TEST_MUTATE_RUNFILE_AFTER_FINAL_CANDIDATE,
        TEST_MUTATE_RUNFILE_BEFORE_FINAL_MANIFEST, TEST_MUTATE_RUNFILE_BEFORE_MARKERLESS_RECOVERY,
        TEST_MUTATE_SUPPLIED_AFTER_DAY_ONE, TEST_MUTATE_SUPPLIED_AFTER_FINAL_CANDIDATE,
        TEST_MUTATE_SUPPLIED_BEFORE_FINAL_MANIFEST,
        TEST_MUTATE_SUPPLIED_BEFORE_MARKERLESS_RECOVERY, TEST_RESTART_INTERRUPT_AFTER_CHECKPOINT,
        TEST_RESTART_INTERRUPT_AFTER_ENVELOPE, TEST_RESTART_INTERRUPT_AFTER_MANIFEST_STAGE,
        TEST_RESTART_INTERRUPT_AFTER_SINK_LINK, TEST_RESTART_INTERRUPT_AFTER_SINK_STAGE,
        TEST_RESTART_INTERRUPT_AFTER_STAGE, TEST_RESTART_INTERRUPT_BEFORE_MARKER,
        replace_consumer_checkpoint_token, reset_test_solver_invocations, set_test_receipt_failure,
        set_test_replace_validated_external_output_before_final_install,
        set_test_replace_validated_output_before_final_install, set_test_restart_interrupt,
        set_test_snapshot_mutation, test_solver_invocations,
    };

    static TEST_ID: AtomicUsize = AtomicUsize::new(0);

    fn actual_entries(label: &str) -> ActualSolverEntryCounts {
        let counts = actual_solver_entry_counts();
        eprintln!(
            "actual-entry receipt {label}: native_ground={} generic_cold_clock={} hourly_soil_transport={}",
            counts.native_ground, counts.generic_cold_clock, counts.hourly_soil_transport
        );
        counts
    }

    fn assert_no_actual_entries(label: &str) {
        assert_eq!(
            actual_entries(label),
            ActualSolverEntryCounts::default(),
            "{label}"
        );
    }

    fn test_dir(label: &str) -> PathBuf {
        let id = TEST_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "openwepp-supplied-native-runfile-{label}-{}-{id}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("test directory");
        path
    }

    fn request(dir: &Path, run_file: &str) -> HillslopeRunRequest {
        HillslopeRunRequest {
            run_dir: dir.to_path_buf(),
            run_file: PathBuf::from(run_file),
            output_dir: dir.join("output"),
            sidecar_policy: SidecarPolicy::Compat,
            legacy_sidecar_discovery: false,
            manifest_path: None,
        }
    }

    fn write_native_runfile(dir: &Path, supplied: &serde_json::Value) {
        fs::write(
            dir.join("native.run.toml"),
            "schema = \"openwepp-hillslope-runfile-v1\"\nrun_name = \"native\"\nunit_system = \"metric\"\n\n[inputs]\nsupplied_native_ground_v1 = \"supplied.json\"\n\n[outputs]\nnative_daily = \"native-days\"\n",
        )
        .expect("runfile");
        fs::write(
            dir.join("supplied.json"),
            serde_json::to_vec(supplied).expect("fixture json"),
        )
        .expect("supplied input");
    }

    fn write_native_v2_runfile(dir: &Path, supplied: &serde_json::Value) {
        fs::write(
            dir.join("native.run.toml"),
            "schema = \"openwepp-hillslope-runfile-v1\"\nrun_name = \"native\"\nunit_system = \"metric\"\n\n[inputs]\nsupplied_native_ground_v2 = \"supplied.json\"\n\n[outputs]\nnative_daily = \"native-days\"\n",
        )
        .expect("runfile");
        fs::write(
            dir.join("supplied.json"),
            serde_json::to_vec(supplied).expect("fixture json"),
        )
        .expect("supplied input");
    }

    fn write_native_v2_runfile_bytes(dir: &Path, supplied: &[u8]) {
        fs::write(
            dir.join("native.run.toml"),
            "schema = \"openwepp-hillslope-runfile-v1\"\nrun_name = \"native\"\nunit_system = \"metric\"\n\n[inputs]\nsupplied_native_ground_v2 = \"supplied.json\"\n\n[outputs]\nnative_daily = \"native-days\"\n",
        )
        .expect("runfile");
        fs::write(dir.join("supplied.json"), supplied).expect("exact supplied input");
    }

    fn write_native_v3_runfile_bytes(dir: &Path, supplied: &[u8]) {
        fs::write(
            dir.join("native.run.toml"),
            "schema = \"openwepp-hillslope-runfile-v1\"\nrun_name = \"native-v3\"\nunit_system = \"metric\"\n\n[inputs]\nsupplied_native_ground_v3 = \"supplied.json\"\n\n[outputs]\nnative_daily = \"native-days\"\n",
        )
        .expect("V3 runfile");
        fs::write(dir.join("supplied.json"), supplied).expect("exact V3 supplied input");
    }

    fn write_native_v4_runfile_bytes(dir: &Path, supplied: &[u8]) {
        fs::write(
            dir.join("native.run.toml"),
            "schema = \"openwepp-hillslope-runfile-v1\"\nrun_name = \"native-v4-connected\"\nunit_system = \"metric\"\n\n[inputs]\nsupplied_native_ground_v4 = \"supplied.json\"\n\n[outputs]\nnative_daily = \"native-days\"\n",
        )
        .expect("V4 runfile");
        fs::write(dir.join("supplied.json"), supplied).expect("exact V4 supplied input");
    }

    fn v4_connected_fixture() -> &'static [u8] {
        include_bytes!(
            "../../../../docs/work-packages/20261220-native-connected-hillslope-001/inputs/connected/input.json"
        )
    }

    fn v4_three_day_engineering_fixture() -> Vec<u8> {
        let mut value: serde_json::Value =
            serde_json::from_slice(v4_connected_fixture()).expect("frozen V4 fixture JSON");
        for lane in value["lanes"].as_array_mut().expect("two lanes") {
            let mut day = lane["days"][1].clone();
            for key in ["identity", "wb14/identity"] {
                let identity = if key == "identity" {
                    &mut day["identity"]
                } else {
                    &mut day["wb14"]["identity"]
                };
                identity["day_ordinal"] = serde_json::json!(2);
                identity["utc_date"] = serde_json::json!("1990-05-11");
                identity["start_epoch_s"] = serde_json::json!(172_800);
                identity["end_epoch_s"] = serde_json::json!(259_200);
                identity["day_interval_id"] = serde_json::json!(3);
            }
            for (hour, request) in day["requests"]
                .as_array_mut()
                .expect("hourly requests")
                .iter_mut()
                .enumerate()
            {
                request["interval_id"] = serde_json::json!(49 + hour);
                request["start_epoch_s"] = serde_json::json!(172_800 + hour * 3600);
            }
            for (hour, receipt) in day["rain_receipts"]
                .as_array_mut()
                .expect("hourly rain")
                .iter_mut()
                .enumerate()
            {
                receipt["receipt_id"] = serde_json::json!(format!("engineering-day-2-hour-{hour}"));
                receipt["utc_date"] = serde_json::json!("1990-05-11");
                receipt["day_ordinal"] = serde_json::json!(2);
                receipt["interval_id"] = serde_json::json!(49 + hour);
                receipt["start_epoch_s"] = serde_json::json!(172_800 + hour * 3600);
                receipt["end_epoch_s"] = serde_json::json!(176_400 + hour * 3600);
                receipt["receiver_lineage"] =
                    serde_json::json!(format!("engineering-lineage-{}", 49 + hour));
            }
            lane["days"].as_array_mut().expect("lane days").push(day);
        }
        serde_json::to_vec(&value).expect("three-day engineering fixture")
    }

    fn v3_limited_fixture() -> &'static [u8] {
        const CONTROL: &[u8] = include_bytes!(
            "../../../../docs/work-packages/20261218-native-vegetated-hillslope-001/inputs/limited/input.json"
        );
        assert_eq!(
            format!("{:x}", sha2::Sha256::digest(CONTROL)),
            "49c3a06a5e9039b1588eba49a033819ef907fae002e3a7c112014cdca8784d33",
            "the V3 transaction regression must retain the frozen limited input"
        );
        CONTROL
    }

    fn v3_sufficient_fixture() -> &'static [u8] {
        const CONTROL: &[u8] = include_bytes!(
            "../../../../docs/work-packages/20261218-native-vegetated-hillslope-001/inputs/sufficient/input.json"
        );
        assert_eq!(
            format!("{:x}", sha2::Sha256::digest(CONTROL)),
            "d74409a8622b451dea36df73cb79b872787eb7299bde706db47d5a22f0a7ec91",
            "the V3 transaction regression must retain the frozen sufficient input"
        );
        CONTROL
    }

    fn fixture() -> serde_json::Value {
        serde_json::from_slice(include_bytes!(
            "../../../../tests/fixtures/native_supplied/two_days.json"
        ))
        .expect("fixture json")
    }

    fn r3_phase_fixture() -> serde_json::Value {
        const CONTROL: &[u8] = include_bytes!(
            "../../../../docs/work-packages/20261217-native-phase-publication-001/artifacts/mixed-control/ng40-late-arrival-v2-r3.json"
        );
        assert_eq!(
            format!("{:x}", sha2::Sha256::digest(CONTROL)),
            "6f4dba2c6ad268f11626f3d203f709aa31c7b6ee8a911917647ac4074877ab47",
            "the transaction regression must retain the frozen R3 input"
        );
        serde_json::from_slice(CONTROL).expect("R3 fixture JSON")
    }

    fn frozen_may_v2_fixture() -> &'static [u8] {
        const CONTROL: &[u8] = include_bytes!(
            "../../../../docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/functional-recovery/native-b-full-may-control-r1/full-may-control-v2.json"
        );
        assert_eq!(
            format!("{:x}", sha2::Sha256::digest(CONTROL)),
            "9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75",
            "the full-May Direct/publication regression must retain the frozen V2 input"
        );
        CONTROL
    }

    const R8_CHAIN_A: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/work-packages/20261218-native-snow-bare-return-001/",
        "artifacts/continuation-2/v4-restart-fixture/r8-chain/checkpoint-A"
    );
    const R8_THREE_DAY_A: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/work-packages/20261218-native-snow-bare-return-001/",
        "artifacts/continuation-2/v4-restart-fixture/r8-three-day-a/checkpoint-A"
    );
    const R8_TERMINAL_SNOW_A: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/work-packages/20261218-native-snow-bare-return-001/",
        "artifacts/continuation-2/v4-restart-fixture/r8-terminal-snow-a/checkpoint-A"
    );

    /// The R8 captures are authenticated CLI custody, not synthetic Rust
    /// restart candidates.  Tests copy them before any poison/recovery work.
    fn copy_fixture_tree(source: &Path, destination: &Path) {
        fs::create_dir_all(destination).expect("fixture destination");
        for entry in fs::read_dir(source).expect("fixture source") {
            let entry = entry.expect("fixture entry");
            let target = destination.join(entry.file_name());
            let metadata = entry.metadata().expect("fixture metadata");
            if metadata.is_dir() {
                copy_fixture_tree(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).expect("fixture file");
            }
        }
    }

    fn copied_r8_fixture(label: &str, source: &str) -> PathBuf {
        let destination = test_dir(label);
        copy_fixture_tree(Path::new(source), &destination);
        // Test execution convention uses `native.run.toml`; preserve the
        // captured runfile bytes (and therefore its authenticated digest).
        fs::copy(
            destination.join("case.run"),
            destination.join("native.run.toml"),
        )
        .expect("captured runfile alias");
        destination
    }

    fn r8_checkpoint(dir: &Path, interval: u64) -> PathBuf {
        dir.join(format!(
            "native-days/20240501/lane-000/day-{interval}.restart.json"
        ))
    }

    fn r8_resume_argv(dir: &Path, checkpoint: &Path, stop: bool) -> Vec<String> {
        let mut argv = native_argv(dir);
        argv.extend([
            "--supplied-native-resume".into(),
            checkpoint.display().to_string(),
            "--supplied-native-checkpoint-sha256".into(),
            super::sha256_file_hex(checkpoint).expect("checkpoint digest"),
        ]);
        if stop {
            argv.push("--supplied-native-stop-after-commit".into());
        }
        argv
    }

    /// Keep the complete captured restart custody internally consistent after
    /// a semantic wrapper poison, so Direct rather than an outer digest guard
    /// reaches the intended V4 admission predicate.
    fn rebind_r8_checkpoint(
        dir: &Path,
        interval: u64,
        mutate: impl FnOnce(&mut serde_json::Value),
    ) -> PathBuf {
        let checkpoint = r8_checkpoint(dir, interval);
        let mut value: serde_json::Value =
            serde_json::from_slice(&fs::read(&checkpoint).expect("captured checkpoint"))
                .expect("captured checkpoint JSON");
        mutate(&mut value);
        let checkpoint_bytes = serde_json::to_vec(&value).expect("canonical poison checkpoint");
        rebind_r8_checkpoint_bytes(dir, interval, &checkpoint_bytes)
    }

    fn rebind_r8_checkpoint_bytes(dir: &Path, interval: u64, checkpoint_bytes: &[u8]) -> PathBuf {
        let checkpoint = r8_checkpoint(dir, interval);
        fs::write(&checkpoint, checkpoint_bytes).expect("poison checkpoint");
        let digest = format!("{:x}", sha2::Sha256::digest(checkpoint_bytes));
        let transaction_path = checkpoint.with_extension("transaction.json");
        let mut transaction: serde_json::Value =
            serde_json::from_slice(&fs::read(&transaction_path).expect("captured transaction"))
                .expect("captured transaction JSON");
        transaction["checkpoint_sha256"] = serde_json::json!(digest);
        let transaction_bytes = serde_json::to_vec(&transaction).expect("rebound transaction");
        fs::write(&transaction_path, &transaction_bytes).expect("write transaction");
        let envelope_path = checkpoint.with_extension("envelope.json");
        let mut envelope: serde_json::Value =
            serde_json::from_slice(&fs::read(&envelope_path).expect("captured envelope"))
                .expect("captured envelope JSON");
        envelope["checkpoint"] = serde_json::json!(checkpoint_bytes);
        envelope["transaction"] = transaction;
        fs::write(
            &envelope_path,
            serde_json::to_vec(&envelope).expect("rebound envelope"),
        )
        .expect("write envelope");
        let marker_path = checkpoint.with_extension("marker.json");
        let mut marker: serde_json::Value =
            serde_json::from_slice(&fs::read(&marker_path).expect("captured marker"))
                .expect("captured marker JSON");
        marker["checkpoint_sha256"] = serde_json::json!(digest);
        fs::write(
            &marker_path,
            serde_json::to_vec(&marker).expect("rebound marker"),
        )
        .expect("write marker");
        checkpoint
    }

    /// Re-sign the private restart wrapper after changing a typed composite
    /// payload.  This deliberately leaves its semantic cross-joins for the
    /// resume path to reject; it only prevents an outer transport digest from
    /// masking the guard under test.
    fn rebind_wave1_composite_checkpoint(
        checkpoint: &Path,
        mutate: impl FnOnce(
            &mut super::SuppliedNativeWave1CompositeCheckpoint,
            &mut super::SuppliedNativeV5Checkpoint,
        ),
    ) {
        let raw = fs::read(checkpoint).expect("composite checkpoint");
        let mut composite: super::SuppliedNativeWave1CompositeCheckpoint =
            serde_json::from_slice(&raw).expect("composite checkpoint JSON");
        let mut hydraulic: super::SuppliedNativeV5Checkpoint =
            serde_json::from_slice(&composite.hydraulic_v5).expect("nested V5 checkpoint JSON");
        mutate(&mut composite, &mut hydraulic);
        composite.hydraulic_v5 =
            serde_json::to_vec(&hydraulic).expect("typed nested V5 reserialize");
        composite.hydraulic_v5_sha256 = super::sha256_bytes_hex(&composite.hydraulic_v5);
        composite.erosion_day_sha256 = super::sha256_bytes_hex(&composite.erosion_day);
        composite.hbp_prefix_sha256 = super::sha256_bytes_hex(&composite.hbp_prefix);
        let rebound = serde_json::to_vec(&composite).expect("typed composite reserialize");
        let rebound_sha256 = super::sha256_bytes_hex(&rebound);
        fs::write(checkpoint, &rebound).expect("write rebound composite checkpoint");

        let transaction_path = checkpoint.with_extension("transaction.json");
        let mut transaction: super::SuppliedNativeRestartTransaction =
            serde_json::from_slice(&fs::read(&transaction_path).expect("transaction"))
                .expect("transaction JSON");
        transaction.checkpoint_sha256 = rebound_sha256.clone();
        let transaction_bytes = serde_json::to_vec(&transaction).expect("rebound transaction");
        fs::write(&transaction_path, &transaction_bytes).expect("write transaction");

        let envelope_path = checkpoint.with_extension("envelope.json");
        let mut envelope: super::SuppliedNativeRestartEnvelope =
            serde_json::from_slice(&fs::read(&envelope_path).expect("envelope"))
                .expect("envelope JSON");
        envelope.checkpoint = rebound;
        envelope.transaction = transaction;
        fs::write(
            &envelope_path,
            serde_json::to_vec(&envelope).expect("rebound envelope"),
        )
        .expect("write envelope");

        let marker_path = checkpoint.with_extension("marker.json");
        let mut marker: serde_json::Value =
            serde_json::from_slice(&fs::read(&marker_path).expect("marker")).expect("marker JSON");
        marker["checkpoint_sha256"] = serde_json::json!(rebound_sha256);
        fs::write(
            &marker_path,
            serde_json::to_vec(&marker).expect("rebound marker"),
        )
        .expect("write marker");
    }

    fn assert_r8_atomic_direct_rejection(
        dir: &Path,
        checkpoint: &Path,
        expected_field: &'static str,
        final_only: bool,
    ) {
        let before = day_pair_bytes_for(dir, 20_240_501);
        let manifest = dir.join("output/final.json");
        let error = execute_native_with_argv(
            dir,
            manifest.clone(),
            r8_resume_argv(dir, checkpoint, final_only),
        )
        .expect_err("semantic V4 poison must reject");
        assert!(
            matches!(
                error,
                HillslopeCliError::SuppliedNativeGroundDirectRuntime {
                    source: openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                        field,
                    }
                } if field == expected_field
            ),
            "expected Direct typed {expected_field}, got {error:?}"
        );
        assert_eq!(
            day_pair_bytes_for(dir, 20_240_501),
            before,
            "no day/output mutation"
        );
        assert!(!manifest.exists(), "no final publication");
    }

    fn native_request(dir: &Path, manifest_path: PathBuf) -> HillslopeRunRequest {
        HillslopeRunRequest {
            manifest_path: Some(manifest_path),
            ..request(dir, "native.run.toml")
        }
    }

    fn native_argv(dir: &Path) -> Vec<String> {
        let binary = dir.join("native-test-binary");
        if !binary.exists() {
            fs::copy(std::env::current_exe().expect("test executable"), &binary)
                .expect("isolated test binary");
        }
        vec![binary.display().to_string()]
    }

    fn execute_native(
        dir: &Path,
        manifest_path: PathBuf,
    ) -> Result<crate::api::HillslopeRunReport, HillslopeCliError> {
        execute_native_with_argv(dir, manifest_path, native_argv(dir))
    }

    #[allow(clippy::needless_pass_by_value)] // Test helper mirrors CLI-owned argv.
    fn execute_native_with_argv(
        dir: &Path,
        manifest_path: PathBuf,
        argv: Vec<String>,
    ) -> Result<crate::api::HillslopeRunReport, HillslopeCliError> {
        execute_hillslope_run_with_runtime_policy(
            &native_request(dir, manifest_path),
            &argv,
            HillslopeRuntimeSelectionPolicy::default(),
        )
    }

    fn prepared_native_wave1_stop(label: &str) -> (PathBuf, PathBuf, PathBuf) {
        const INPUTS: &str = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261221-native-watershed-handoff-001/inputs"
        );
        let root = test_dir(label);
        copy_fixture_tree(Path::new(INPUTS), &root);
        let run = root.join("hbp-comparison");
        fs::copy(run.join("case.run"), run.join("native.run.toml")).expect("runfile alias");
        for name in ["H1.hbp", "H1.hbp.creation-utc"] {
            let _ = fs::remove_file(run.join(name));
        }
        let daily = run.join("native-days/2026122101");
        let _ = fs::remove_dir_all(&daily);
        let manifest = root.join("output/final.json");
        let mut argv = native_argv(&run);
        argv.push("--supplied-native-stop-after-commit".into());
        let stopped = execute_native_with_argv(&run, manifest.clone(), argv).expect("native stop");
        let checkpoint = stopped
            .optional_outputs
            .into_iter()
            .next()
            .expect("checkpoint");
        (run, manifest, checkpoint)
    }

    fn four_day_native_wave1_fixture(label: &str) -> (PathBuf, PathBuf) {
        const INPUTS: &str = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261221-native-watershed-handoff-001/inputs"
        );
        let root = test_dir(label);
        copy_fixture_tree(Path::new(INPUTS), &root);
        let run = root.join("hbp-comparison");
        fs::copy(run.join("case.run"), run.join("native.run.toml")).expect("runfile alias");
        for name in ["H1.hbp", "H1.hbp.creation-utc"] {
            let _ = fs::remove_file(run.join(name));
        }
        let _ = fs::remove_dir_all(run.join("native-days/2026122101"));

        let input_path = root.join("handoff-comparison/input.json");
        let mut input: serde_json::Value =
            serde_json::from_slice(&fs::read(&input_path).expect("fixture input")).expect("JSON");
        for lane in input["lanes"].as_array_mut().expect("two lanes") {
            let day_two = lane["days"][1].clone();
            for day_index in 2_u64..4 {
                let mut day = day_two.clone();
                let date = format!("1990-05-{}", 9 + day_index);
                let start = day_index * 86_400;
                let interval_base = day_index * 24 + 1;
                {
                    let identity = &mut day["identity"];
                    identity["day_ordinal"] = serde_json::json!(day_index);
                    identity["utc_date"] = serde_json::json!(&date);
                    identity["start_epoch_s"] = serde_json::json!(start);
                    identity["end_epoch_s"] = serde_json::json!(start + 86_400);
                    identity["day_interval_id"] = serde_json::json!(day_index + 1);
                }
                let identity = &mut day["wb14"]["identity"];
                identity["day_ordinal"] = serde_json::json!(day_index);
                identity["utc_date"] = serde_json::json!(&date);
                identity["start_epoch_s"] = serde_json::json!(start);
                identity["end_epoch_s"] = serde_json::json!(start + 86_400);
                identity["day_interval_id"] = serde_json::json!(day_index + 1);
                for (hour, request) in day["requests"]
                    .as_array_mut()
                    .expect("hourly requests")
                    .iter_mut()
                    .enumerate()
                {
                    request["interval_id"] = serde_json::json!(interval_base + hour as u64);
                    request["start_epoch_s"] = serde_json::json!(start + hour as u64 * 3600);
                }
                for (hour, receipt) in day["rain_receipts"]
                    .as_array_mut()
                    .expect("hourly rain")
                    .iter_mut()
                    .enumerate()
                {
                    let interval = interval_base + hour as u64;
                    receipt["receipt_id"] =
                        serde_json::json!(format!("engineering-day-{day_index}-hour-{hour}"));
                    receipt["utc_date"] = serde_json::json!(&date);
                    receipt["day_ordinal"] = serde_json::json!(day_index);
                    receipt["interval_id"] = serde_json::json!(interval);
                    receipt["start_epoch_s"] = serde_json::json!(start + hour as u64 * 3600);
                    receipt["end_epoch_s"] = serde_json::json!(start + (hour as u64 + 1) * 3600);
                    receipt["receiver_lineage"] =
                        serde_json::json!(format!("engineering-lineage-{interval}"));
                }
                lane["days"].as_array_mut().expect("lane days").push(day);
            }
        }
        let input_bytes = serde_json::to_vec(&input).expect("four-day input JSON");
        fs::write(&input_path, &input_bytes).expect("four-day fixture input");
        let handoff_path = root.join("handoff-comparison/handoff.json");
        let mut handoff: serde_json::Value =
            serde_json::from_slice(&fs::read(&handoff_path).expect("fixture handoff"))
                .expect("handoff JSON");
        handoff["supplied_v4_sha256"] = serde_json::json!(super::sha256_bytes_hex(&input_bytes));
        fs::write(
            handoff_path,
            serde_json::to_vec(&handoff).expect("four-day handoff JSON"),
        )
        .expect("four-day fixture handoff");
        let receiver_path = root.join("receiver/receiver.json");
        let mut receiver: serde_json::Value =
            serde_json::from_slice(&fs::read(&receiver_path).expect("fixture receiver"))
                .expect("receiver JSON");
        receiver["native_handoff_descriptor_sha256"] = serde_json::json!(
            super::sha256_file_hex(&root.join("handoff-comparison/handoff.json"))
                .expect("four-day handoff digest")
        );
        receiver["end_utc_exclusive"] = serde_json::json!("1990-05-13T00:00:00Z");
        let days = receiver["days"].as_array_mut().expect("receiver days");
        for date in ["1990-05-11", "1990-05-12"] {
            let mut day = days[1].clone();
            day["date"] = serde_json::json!(date);
            days.push(day);
        }
        fs::write(
            receiver_path,
            serde_json::to_vec(&receiver).expect("four-day receiver JSON"),
        )
        .expect("four-day fixture receiver");
        (run, root.join("output/final.json"))
    }

    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "The chained restart test retains ordered multi-day custody transitions."
    )]
    fn supplied_v4_wave1_four_day_chained_restarts_match_full_history_without_replay() {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(|| {
                let (full_run, full_manifest) =
                    four_day_native_wave1_fixture("native-wave1-four-full");
                execute_native(&full_run, full_manifest).expect("uninterrupted four-day run");
                let full_daily = full_run.join("native-days/2026122101");

                let (stopped_run, manifest) =
                    four_day_native_wave1_fixture("native-wave1-four-stopped");
                fs::copy(
                    full_run.join("H1.hbp.creation-utc"),
                    stopped_run.join("H1.hbp.creation-utc"),
                )
                .expect("share only creation-time receipt for HBP scientific parity");
                let mut stop = native_argv(&stopped_run);
                stop.push("--supplied-native-stop-after-commit".into());
                reset_test_solver_invocations();
                let mut checkpoint = execute_native_with_argv(&stopped_run, manifest.clone(), stop)
                    .expect("stop after day one")
                    .optional_outputs
                    .remove(0);
                assert_eq!(test_solver_invocations(), 1, "day one is committed once");
                let mut authenticated_k2_composite = None;
                for committed_days in 1..=2 {
                    let mut resume = native_argv(&stopped_run);
                    resume.extend([
                        "--supplied-native-resume".into(),
                        checkpoint.display().to_string(),
                        "--supplied-native-checkpoint-sha256".into(),
                        super::sha256_file_hex(&checkpoint).expect("checkpoint digest"),
                        "--supplied-native-stop-after-commit".into(),
                    ]);
                    reset_test_solver_invocations();
                    checkpoint = execute_native_with_argv(&stopped_run, manifest.clone(), resume)
                        .expect("advance one nonfinal day")
                        .optional_outputs
                        .into_iter()
                        .find(|path| path.extension().is_some_and(|ext| ext == "json"))
                        .expect("next checkpoint");
                    assert_eq!(
                        test_solver_invocations(),
                        1,
                        "resume does not replay committed days"
                    );
                    let composite: super::SuppliedNativeWave1CompositeCheckpoint =
                        serde_json::from_slice(
                            &fs::read(&checkpoint).expect("composite checkpoint"),
                        )
                        .expect("composite checkpoint JSON");
                    let hydraulic: super::SuppliedNativeV5Checkpoint =
                        serde_json::from_slice(&composite.hydraulic_v5)
                            .expect("nested hydraulic V5 checkpoint");
                    assert_eq!(hydraulic.version, 5);
                    let prefix =
                        openwepp_input_contract::parsers::hbp::parse_native_hbp_prefix_from_bytes(
                            &composite.hbp_prefix,
                            &stopped_run.join("H1.hbp"),
                            openwepp_input_contract::parsers::hbp::HbpParseOptions::strict(),
                        )
                        .expect("authenticated HBP prefix");
                    assert_eq!(prefix.days().len(), committed_days + 1);
                    if committed_days == 1 {
                        authenticated_k2_composite = Some((
                            composite.hbp_prefix.clone(),
                            composite.erosion_day.clone(),
                            composite.carries.clone(),
                        ));
                    }
                    let terminal = prefix.days().last().expect("prefix terminal");
                    for (lane, carry) in composite.carries.iter().enumerate() {
                        assert_eq!(carry.rfcum_bits, terminal.state.rfcum_m[lane].to_bits());
                        assert_eq!(carry.daydis_bits, terminal.state.daydis_day[lane].to_bits());
                        assert_eq!(
                            f64::from(carry.ifrost).to_bits(),
                            terminal.state.ifrost[lane].to_bits()
                        );
                        assert_eq!(
                            carry.rill_width_bits,
                            terminal.state.rill_width_m[lane].to_bits()
                        );
                    }
                    assert!(
                        stopped_run
                            .join(format!(
                                "native-days/2026122101/connected-pair/day-{}.json",
                                committed_days + 1
                            ))
                            .is_file()
                    );
                }
                let authentic_checkpoint = fs::read(&checkpoint).expect("K=3 checkpoint bytes");
                let day_one_pair = stopped_run
                    .join("native-days/2026122101/connected-pair/day-1.json");
                let day_one_erosion = stopped_run
                    .join("native-days/2026122101/native-wave1-erosion/day-1.json");
                let authentic_day_one_pair = fs::read(&day_one_pair).expect("day one pair");
                let authentic_day_one_erosion = fs::read(&day_one_erosion).expect("day one erosion");
                let assert_refusal = |label: &str, expected_guard: &str| {
                    let mut resume = native_argv(&stopped_run);
                    resume.extend([
                        "--supplied-native-resume".into(),
                        checkpoint.display().to_string(),
                        "--supplied-native-checkpoint-sha256".into(),
                        super::sha256_file_hex(&checkpoint).expect("rebound checkpoint digest"),
                    ]);
                    reset_test_solver_invocations();
                    reset_actual_solver_entry_counts();
                    let error = execute_native_with_argv(&stopped_run, manifest.clone(), resume)
                        .expect_err("authenticated composite poison must reject");
                    assert!(
                        error.to_string().contains(expected_guard),
                        "{label} must reach {expected_guard}, got {error:?}"
                    );
                    assert_eq!(test_solver_invocations(), 0, "{label} has no replay");
                    assert_no_actual_entries(label);
                };

                // Rebind both wrapper levels so each semantic poison reaches
                // its own guard rather than an unrelated outer SHA check.
                for (label, expected_guard, mutate) in [
                    (
                        "K=3 corrupted HBP prefix",
                        "supplied_native_v4.composite.custody",
                        Box::new(|composite: &mut super::SuppliedNativeWave1CompositeCheckpoint,
                                  _: &mut super::SuppliedNativeV5Checkpoint| {
                            composite.hbp_prefix[0] ^= 1;
                        }) as Box<dyn FnOnce(&mut super::SuppliedNativeWave1CompositeCheckpoint, &mut super::SuppliedNativeV5Checkpoint)>,
                    ),
                    (
                        "K=3 stale terminal erosion payload",
                        "supplied_native_v4.composite.erosion",
                        Box::new(|composite: &mut super::SuppliedNativeWave1CompositeCheckpoint,
                                  _: &mut super::SuppliedNativeV5Checkpoint| {
                            composite.erosion_day[0] ^= 1;
                        }),
                    ),
                    (
                        "K=3 carry disagrees with HBP terminal state",
                        "supplied_native_v4.composite.carry",
                        Box::new(|composite: &mut super::SuppliedNativeWave1CompositeCheckpoint,
                                  _: &mut super::SuppliedNativeV5Checkpoint| {
                            composite.carries[0].rfcum_bits ^= 1;
                        }),
                    ),
                    (
                        "K=3 V5 committed digest disagrees with HBP terminal",
                        "supplied_native_v4.composite.custody",
                        Box::new(|_: &mut super::SuppliedNativeWave1CompositeCheckpoint,
                                  hydraulic: &mut super::SuppliedNativeV5Checkpoint| {
                            hydraulic.committed_pair_sha256 = "00".repeat(32);
                        }),
                    ),
                    (
                        "K=3 stale V5 committed identity",
                        "supplied_native_v4.composite.custody",
                        Box::new(|_: &mut super::SuppliedNativeWave1CompositeCheckpoint,
                                  hydraulic: &mut super::SuppliedNativeV5Checkpoint| {
                            hydraulic.committed_day.day_interval_id = 2;
                            hydraulic.committed_day.day_ordinal = 1;
                            hydraulic.committed_day.utc_date = "1990-05-10".into();
                            hydraulic.committed_day.start_epoch_s = 86_400;
                            hydraulic.committed_day.end_epoch_s = 172_800;
                        }),
                    ),
                ] {
                    rebind_wave1_composite_checkpoint(&checkpoint, mutate);
                    assert_refusal(label, expected_guard);
                    fs::write(&checkpoint, &authentic_checkpoint).expect("restore checkpoint");
                    rebind_wave1_composite_checkpoint(&checkpoint, |_, _| {});
                }
                let (shorter_hbp_prefix, shorter_erosion_day, shorter_carries) =
                    authenticated_k2_composite.expect("authenticated K=2 composite");
                rebind_wave1_composite_checkpoint(&checkpoint, |composite, _| {
                    composite.hbp_prefix = shorter_hbp_prefix;
                    composite.erosion_day = shorter_erosion_day;
                    composite.carries = shorter_carries;
                });
                assert_refusal(
                    "K=3 valid shorter HBP prefix against K=3 V5",
                    "supplied_native_v4.composite.custody",
                );
                fs::write(&checkpoint, &authentic_checkpoint).expect("restore K=3 checkpoint");
                rebind_wave1_composite_checkpoint(&checkpoint, |_, _| {});
                // Earlier committed files are live custody, not merely a
                // terminal payload.  Change actual day-one precipitation,
                // then the actual day-one erosion artifact; the retained
                // prefix must refuse each before any solver/replay entry.
                let mut poisoned_pair: serde_json::Value =
                    serde_json::from_slice(&authentic_day_one_pair).expect("day one pair JSON");
                let precipitation = poisoned_pair["lane_bodies"][0]["rain_receipts"][0]
                    ["mass_kg_m2"]
                    .as_f64()
                    .expect("day one precipitation");
                poisoned_pair["lane_bodies"][0]["rain_receipts"][0]["mass_kg_m2"] =
                    serde_json::json!(precipitation + 1.0);
                fs::write(
                    &day_one_pair,
                    serde_json::to_vec(&poisoned_pair).expect("poison day one pair"),
                )
                .expect("write day one precipitation poison");
                assert_refusal(
                    "K=3 earlier committed precipitation mutation",
                    "supplied_native_v4.pair_lane_body",
                );
                fs::write(&day_one_pair, &authentic_day_one_pair).expect("restore day one pair");

                let mut poisoned_erosion = authentic_day_one_erosion.clone();
                poisoned_erosion[0] ^= 1;
                fs::write(&day_one_erosion, poisoned_erosion).expect("write day one erosion poison");
                assert_refusal(
                    "K=3 earlier committed erosion mutation",
                    "supplied_native_v4.composite.custody",
                );
                fs::write(&day_one_erosion, &authentic_day_one_erosion)
                    .expect("restore day one erosion");
                let mut final_stop = native_argv(&stopped_run);
                final_stop.extend([
                    "--supplied-native-resume".into(),
                    checkpoint.display().to_string(),
                    "--supplied-native-checkpoint-sha256".into(),
                    super::sha256_file_hex(&checkpoint).expect("checkpoint digest"),
                    "--supplied-native-stop-after-commit".into(),
                ]);
                reset_test_solver_invocations();
                reset_actual_solver_entry_counts();
                assert!(
                    execute_native_with_argv(&stopped_run, manifest.clone(), final_stop).is_err()
                );
                assert_eq!(
                    test_solver_invocations(),
                    0,
                    "terminal stop rejects before replay"
                );
                assert_no_actual_entries("terminal stop refusal");

                let mut final_resume = native_argv(&stopped_run);
                final_resume.extend([
                    "--supplied-native-resume".into(),
                    checkpoint.display().to_string(),
                    "--supplied-native-checkpoint-sha256".into(),
                    super::sha256_file_hex(&checkpoint).expect("checkpoint digest"),
                ]);
                reset_test_solver_invocations();
                let terminal_report =
                    execute_native_with_argv(&stopped_run, manifest, final_resume)
                        .expect("resume terminal day");
                assert_eq!(
                    test_solver_invocations(),
                    1,
                    "terminal resume executes only terminal day"
                );
                let manifest = terminal_report.manifest_path;
                fs::remove_file(&manifest).expect("remove only final manifest");
                reset_test_solver_invocations();
                reset_actual_solver_entry_counts();
                execute_native(&stopped_run, manifest).expect("ordinary four-day manifest retry");
                assert_eq!(
                    test_solver_invocations(),
                    0,
                    "ordinary retry reuses every authenticated day"
                );
                assert_no_actual_entries("ordinary four-day manifest retry");
                let stopped_daily = stopped_run.join("native-days/2026122101");
                assert_eq!(
                    fs::read(full_run.join("H1.hbp")).expect("full HBP"),
                    fs::read(stopped_run.join("H1.hbp")).expect("resumed HBP"),
                    "HBP scientific bytes match when only the creation receipt is normalized"
                );
                for relative in [
                    "connected-pair/day-1.json",
                    "connected-pair/day-2.json",
                    "connected-pair/day-3.json",
                    "connected-pair/day-4.json",
                    "native-wave1-erosion/day-1.json",
                    "native-wave1-erosion/day-2.json",
                    "native-wave1-erosion/day-3.json",
                    "native-wave1-erosion/day-4.json",
                ] {
                    assert_eq!(
                        fs::read(full_daily.join(relative)).expect("full bytes"),
                        fs::read(stopped_daily.join(relative)).expect("resumed bytes"),
                        "exact continuation for {relative}"
                    );
                }
            })
            .expect("four-day worker")
            .join()
            .expect("four-day worker join");
    }

    #[test]
    fn supplied_v4_explicit_resume_rejects_capsule_absent_terminal_orphans_before_solver() {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(|| {
                let (run, manifest, checkpoint) =
                    prepared_native_wave1_stop("native-wave1-explicit-orphan");
                let daily = run.join("native-days/2026122101");
                let orphans = [
                    daily.join("native-wave1-composite/final-native-hbp.stage"),
                    daily.join("native-wave1-composite/final-native-capsule.marker.json"),
                    daily.join("connected-pair/day-2.json"),
                    daily.join("native-wave1-erosion/day-2.json"),
                    run.join("H1.hbp"),
                ];
                let mut resume = native_argv(&run);
                resume.extend([
                    "--supplied-native-resume".into(),
                    checkpoint.display().to_string(),
                    "--supplied-native-checkpoint-sha256".into(),
                    super::sha256_file_hex(&checkpoint).expect("checkpoint digest"),
                ]);
                for (index, orphan) in orphans.iter().enumerate() {
                    fs::write(orphan, format!("foreign terminal {index}")).expect("orphan");
                    reset_actual_solver_entry_counts();
                    let error = execute_native_with_argv(&run, manifest.clone(), resume.clone())
                        .expect_err("orphan terminal rejects");
                    assert!(
                        error
                            .to_string()
                            .contains("supplied_native_v4.composite.final_retry")
                    );
                    assert_no_actual_entries("explicit-resume orphan refusal");
                    fs::remove_file(orphan).expect("remove orphan");
                }
                let capsule = daily.join("native-wave1-composite/final-native-capsule.json");
                fs::write(&capsule, b"corrupt terminal capsule").expect("corrupt capsule");
                reset_actual_solver_entry_counts();
                let error = execute_native_with_argv(&run, manifest, resume)
                    .expect_err("explicit resume rejects regular corrupt terminal capsule");
                assert!(
                    error
                        .to_string()
                        .contains("supplied_native_v4.composite.final_retry")
                );
                assert_no_actual_entries("explicit-resume corrupt capsule refusal");
            })
            .expect("worker")
            .join()
            .expect("worker join");
    }

    #[test]
    fn supplied_v4_completed_retry_rechecks_retained_erosion_digest_before_manifest() {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(|| {
                let (run, manifest, checkpoint) =
                    prepared_native_wave1_stop("native-wave1-erosion-retry");
                let mut resume = native_argv(&run);
                resume.extend([
                    "--supplied-native-resume".into(),
                    checkpoint.display().to_string(),
                    "--supplied-native-checkpoint-sha256".into(),
                    super::sha256_file_hex(&checkpoint).expect("checkpoint digest"),
                ]);
                execute_native_with_argv(&run, manifest.clone(), resume.clone())
                    .expect("authenticated explicit resume completes");
                assert!(manifest.is_file(), "resume installs final manifest");
                fs::remove_file(&manifest).expect("remove only final manifest");
                let erosion = run.join("native-days/2026122101/native-wave1-erosion/day-1.json");
                let original_erosion = fs::read(&erosion).expect("retained erosion");
                reset_actual_solver_entry_counts();
                set_test_replace_validated_external_output_before_final_install(true);
                let error = execute_native(&run, manifest.clone())
                    .expect_err("post-validation erosion replacement rejects");
                set_test_replace_validated_external_output_before_final_install(false);
                assert!(
                    error
                        .to_string()
                        .contains("supplied_native_v4.completed_set")
                );
                assert_ne!(
                    fs::read(&erosion).expect("mutated erosion"),
                    original_erosion
                );
                assert_no_actual_entries("ordinary completed-set erosion retry");
                assert!(!manifest.exists(), "rejected retry installs no manifest");
            })
            .expect("worker")
            .join()
            .expect("worker join");
    }

    #[test]
    fn frozen_native_hbp_terminal_capsule_recovers_missing_final_targets_without_solver_replay() {
        std::thread::Builder::new()
            .name("frozen-native-hbp-terminal".into())
            .stack_size(32 * 1024 * 1024)
            .spawn(frozen_native_hbp_terminal_capsule_recovery_body)
            .expect("fixture worker starts")
            .join()
            .expect("fixture worker does not panic");
    }

    #[expect(
        clippy::too_many_lines,
        reason = "The terminal recovery test retains ordered final-capsule custody transitions."
    )]
    fn frozen_native_hbp_terminal_capsule_recovery_body() {
        const INPUTS: &str = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/work-packages/20261221-native-watershed-handoff-001/inputs"
        );
        let root = test_dir("frozen-native-hbp-terminal-capsule");
        copy_fixture_tree(Path::new(INPUTS), &root);
        let run = root.join("hbp-comparison");
        fs::copy(run.join("case.run"), run.join("native.run.toml")).expect("public runfile alias");
        // The package retains these six old products beside immutable inputs;
        // a genuine run starts without them, exactly like its CLI driver.
        for name in ["H1.hbp", "H1.hbp.creation-utc"] {
            let _ = fs::remove_file(run.join(name));
        }
        let daily = run.join("native-days/2026122101");
        let _ = fs::remove_dir_all(&daily);
        let manifest = root.join("output/final.json");
        reset_actual_solver_entry_counts();
        execute_native(&run, manifest.clone()).expect("frozen native HBP first run");
        let supplied: super::supplied_native::SuppliedNativeGroundRunV4 = serde_json::from_slice(
            &fs::read(root.join("handoff-comparison/input.json")).expect("supplied V4 source"),
        )
        .expect("supplied V4 source parses");
        let day_one: serde_json::Value = serde_json::from_slice(
            &fs::read(run.join("native-days/2026122101/native-wave1-erosion/day-1.json"))
                .expect("day one erosion"),
        )
        .expect("day one erosion JSON");
        let day_two: serde_json::Value = serde_json::from_slice(
            &fs::read(run.join("native-days/2026122101/native-wave1-erosion/day-2.json"))
                .expect("day two erosion"),
        )
        .expect("day two erosion JSON");
        for lane in 0..2 {
            let management =
                openwepp_input_contract::parsers::management::parse_management_from_str(
                    &supplied.lanes[lane].vegetated.management_utf8,
                    openwepp_input_contract::parsers::management::ParseMode::Strict,
                )
                .expect("actual selected management parses");
            let selected = openwepp_hillslope_orchestrator::runtime_inputs::select_management_ofe(
                &management,
                supplied.lanes[lane].vegetated.management_ofe_index,
            )
            .expect("actual selected management OFE");
            let openwepp_input_contract::parsers::management::InitialScenarioData::Cropland(ic) =
                &selected.registries.initials[selected.schedule.ofe_initial_refs[0] - 1].data
            else {
                panic!("actual selected IC must be cropland");
            };
            assert_eq!(
                ic.thaw_line[4].to_bits(),
                0.0_f64.to_bits(),
                "lane {lane} pinned raw width"
            );
            assert_eq!(
                ic.residue_line[4].to_bits(),
                0.0_f64.to_bits(),
                "lane {lane} pinned raw spacing"
            );
            assert_eq!(ic.rtyp, 1, "lane {lane} pinned temporary rill type");
            let (_, expected_width) = openwepp_hillslope_orchestrator::runtime_inputs::normalize_selected_cropland_initial_rill_width(
                ic.thaw_line[4],
                ic.rtyp,
                ic.residue_line[4],
            )
            .expect("actual selected cropland IC width");
            assert_eq!(
                expected_width.to_bits(),
                0.15_f64.to_bits(),
                "lane {lane} pinned continuous width"
            );
            let before = day_one["carries_before_day"][lane]["rill_width_m"]
                .as_f64()
                .expect("day-one initial rill width");
            let after = day_one["carries_after_day"][lane]["rill_width_m"]
                .as_f64()
                .expect("day-one final rill width");
            let next_before = day_two["carries_before_day"][lane]["rill_width_m"]
                .as_f64()
                .expect("day-two prior rill width");
            assert_eq!(
                before.to_bits(),
                expected_width.to_bits(),
                "lane {lane} selected IC width"
            );
            assert_eq!(
                after.to_bits(),
                next_before.to_bits(),
                "lane {lane} width carry"
            );
        }
        let pair = daily.join("connected-pair/day-2.json");
        let erosion = daily.join("native-wave1-erosion/day-2.json");
        let hbp = run.join("H1.hbp");
        let creation = run.join("H1.hbp.creation-utc");
        let capsule = daily.join("native-wave1-composite/final-native-capsule.json");
        let marker = daily.join("native-wave1-composite/final-native-capsule.marker.json");
        let expected = [
            fs::read(&pair).expect("pair"),
            fs::read(&erosion).expect("erosion"),
            fs::read(&hbp).expect("hbp"),
            fs::read(&marker).expect("marker"),
        ];
        for path in [&pair, &erosion, &hbp, &marker, &manifest] {
            fs::remove_file(path).expect("simulate retained partial publication");
        }
        reset_actual_solver_entry_counts();
        execute_native(&run, manifest.clone()).expect("capsule repair");
        assert_no_actual_entries("terminal capsule repair");
        assert_eq!(fs::read(&pair).expect("repaired pair"), expected[0]);
        assert_eq!(fs::read(erosion).expect("repaired erosion"), expected[1]);
        assert_eq!(fs::read(&hbp).expect("repaired hbp"), expected[2]);
        assert_eq!(fs::read(&marker).expect("repaired marker"), expected[3]);

        // A visible marker is a completed-generation receipt, not a license
        // to recreate a missing public target.
        fs::remove_file(&manifest).expect("remove manifest for marker negative");
        fs::remove_file(&pair).expect("remove target beneath marker");
        reset_actual_solver_entry_counts();
        assert!(execute_native(&run, manifest.clone()).is_err());
        assert!(
            !pair.exists(),
            "marker failure must not repair an earlier target"
        );
        assert_no_actual_entries("marker-present terminal refusal");

        // A malformed or dangling private capsule is rejected before a fresh
        // creation receipt can be minted or a public target can be touched.
        let creation_bytes = fs::read(&creation).expect("creation receipt");
        let capsule_bytes = fs::read(&capsule).expect("capsule");
        fs::remove_file(&marker).expect("remove marker for malformed capsule");
        fs::write(&capsule, b"{").expect("corrupt private capsule");
        reset_actual_solver_entry_counts();
        assert!(execute_native(&run, manifest.clone()).is_err());
        assert_eq!(
            fs::read(&creation).expect("creation unchanged"),
            creation_bytes
        );
        assert!(!pair.exists(), "malformed capsule must not write target");
        assert_no_actual_entries("malformed terminal capsule refusal");
        fs::write(&capsule, &capsule_bytes).expect("restore capsule");
        execute_native(&run, manifest.clone()).expect("repair after malformed capsule restore");

        fs::remove_file(&manifest).expect("remove manifest for dangling capsule");
        fs::remove_file(&marker).expect("remove marker for dangling capsule");
        fs::remove_file(&capsule).expect("remove capsule for dangling capsule");
        std::os::unix::fs::symlink("missing-terminal-capsule", &capsule)
            .expect("create dangling capsule link");
        reset_actual_solver_entry_counts();
        assert!(execute_native(&run, manifest.clone()).is_err());
        assert_eq!(
            fs::read(&creation).expect("creation unchanged"),
            creation_bytes
        );
        assert_no_actual_entries("dangling terminal capsule refusal");
        fs::remove_file(&capsule).expect("remove dangling capsule link");
        fs::write(&capsule, &capsule_bytes).expect("restore capsule after dangling link");
        execute_native(&run, manifest.clone()).expect("repair after dangling capsule restore");

        // A missing receipt is a markerless exact-byte repair, whereas a
        // conflicting later target prevents repair of an earlier missing one.
        fs::remove_file(&manifest).expect("remove manifest for receipt repair");
        fs::remove_file(&marker).expect("remove marker for receipt repair");
        fs::remove_file(&creation).expect("remove creation receipt");
        reset_actual_solver_entry_counts();
        execute_native(&run, manifest.clone()).expect("repair missing creation receipt");
        assert_eq!(
            fs::read(&creation).expect("restored creation"),
            creation_bytes
        );
        assert_no_actual_entries("creation-receipt repair");

        fs::remove_file(&manifest).expect("remove manifest for conflict refusal");
        fs::remove_file(&marker).expect("remove marker for conflict refusal");
        fs::remove_file(&pair).expect("remove earlier pair for conflict refusal");
        fs::write(&hbp, b"foreign final HBP").expect("install conflicting later target");
        reset_actual_solver_entry_counts();
        assert!(execute_native(&run, manifest.clone()).is_err());
        assert!(
            !pair.exists(),
            "later target conflict must precede pair repair"
        );
        assert_no_actual_entries("conflicting later target refusal");
        fs::write(&hbp, &expected[2]).expect("restore HBP after conflict");

        let source_path = run.join("native.run.toml");
        let mut stale_source = fs::read(&source_path).expect("source bytes");
        stale_source.extend_from_slice(b"\n# stale source\n");
        fs::write(&source_path, stale_source).expect("mutate source");
        reset_actual_solver_entry_counts();
        assert!(execute_native(&run, manifest.clone()).is_err());
        assert!(!pair.exists(), "stale source must not repair target");
        assert_no_actual_entries("stale source terminal refusal");
        fs::copy(run.join("case.run"), &source_path).expect("restore source");
        execute_native(&run, manifest).expect("repair after source restore");
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "The authenticated-pair integration assertion retains its frozen fixture reconstruction."
    )]
    fn supplied_v4_connected_runfile_publishes_only_authenticated_day_pairs() {
        let dir = test_dir("v4-connected-runfile");
        write_native_v4_runfile_bytes(&dir, v4_connected_fixture());
        let worker_dir = dir.clone();
        let report = std::thread::Builder::new()
            .name("v4-connected-runfile".to_string())
            .stack_size(32 * 1024 * 1024)
            .spawn(move || execute_native(&worker_dir, worker_dir.join("output/final.json")))
            .expect("V4 worker starts")
            .join()
            .expect("V4 worker does not panic")
            .expect("closed connected V4 runfile");
        assert_eq!(report.optional_outputs.len(), 2);
        let mut pair: serde_json::Value = serde_json::from_slice(
            &fs::read(&report.optional_outputs[0]).expect("first paired-day result"),
        )
        .expect("paired-day JSON");
        assert_eq!(pair["schema"], "openwepp-native-connected-day-pair-v1");
        assert_eq!(pair["version"], 1);
        assert_eq!(pair["lanes"][0]["lane_id"], 0);
        assert_eq!(pair["lanes"][1]["lane_id"], 1);
        assert_eq!(pair["transfers"].as_array().map(Vec::len), Some(24));
        let input =
            super::supplied_native::decode_v4(v4_connected_fixture()).expect("connected V4 input");
        let _transfers: [super::supplied_native::NativeInterOfeTransferHourV4; 24] =
            pair["transfers"]
                .as_array()
                .expect("24 transfer rows")
                .iter()
                .map(|hour| {
                    let number = |component: &str, field: &str| {
                        hour[component][field]
                            .as_f64()
                            .expect("finite transfer operand")
                    };
                    super::supplied_native::NativeInterOfeTransferHourV4 {
                        hour_ordinal: u8::try_from(hour["hour_ordinal"].as_u64().expect("hour"))
                            .expect("fixture hour fits u8"),
                        interval_id: hour["interval_id"].as_u64().expect("interval"),
                        wb14_runoff_depth_m: number("wb14_runoff", "depth_m_donor"),
                        wb14_runoff_mass_kg_m2: number("wb14_runoff", "mass_kg_m2_donor"),
                        wb14_runoff_enthalpy_j_m2: number("wb14_runoff", "enthalpy_j_m2_donor"),
                        top_saturation_mass_kg_m2: number("top_saturation", "mass_kg_m2_donor"),
                        top_saturation_enthalpy_j_m2: number(
                            "top_saturation",
                            "enthalpy_j_m2_donor",
                        ),
                        lateral_mass_kg_m2: number("lateral", "mass_kg_m2_donor"),
                        lateral_enthalpy_j_m2: number("lateral", "enthalpy_j_m2_donor"),
                        top_saturation_depth_m: number("top_saturation", "depth_m_donor"),
                        lateral_depth_m: number("lateral", "depth_m_donor"),
                        wb14_runoff_mass_kg_m2_receiver: number(
                            "wb14_runoff",
                            "mass_kg_m2_receiver",
                        ),
                        wb14_runoff_enthalpy_j_m2_receiver: number(
                            "wb14_runoff",
                            "enthalpy_j_m2_receiver",
                        ),
                        top_saturation_mass_kg_m2_receiver: number(
                            "top_saturation",
                            "mass_kg_m2_receiver",
                        ),
                        top_saturation_enthalpy_j_m2_receiver: number(
                            "top_saturation",
                            "enthalpy_j_m2_receiver",
                        ),
                        lateral_mass_kg_m2_receiver: number("lateral", "mass_kg_m2_receiver"),
                        lateral_enthalpy_j_m2_receiver: number("lateral", "enthalpy_j_m2_receiver"),
                        wb14_runoff_depth_m_receiver: number("wb14_runoff", "depth_m_receiver"),
                        top_saturation_depth_m_receiver: number(
                            "top_saturation",
                            "depth_m_receiver",
                        ),
                        lateral_depth_m_receiver: number("lateral", "depth_m_receiver"),
                    }
                })
                .collect::<Vec<_>>()
                .try_into()
                .expect("24 transfer rows");
        let authentic_pair = pair.clone();
        let poison =
            pair["lane_bodies"][1]["inter_ofe_liquid_receipts"][0]["components"][0]["mass_kg_m2"]
                .as_f64()
                .expect("published lower WB14 import");
        let mut budget_pair = pair.clone();
        pair["lane_bodies"][1]["inter_ofe_liquid_receipts"][0]["components"][0]["mass_kg_m2"] =
            serde_json::json!(poison + 1.0);
        assert!(
            super::validate_v4_connected_pair_wire(
                &serde_json::to_vec(&pair).expect("poisoned pair bytes"),
                &input,
                0,
                &[],
            )
            .is_err(),
            "semantic readback must reject a poisoned accepted import"
        );
        let total = budget_pair["whole_hillslope_budget"]["hydraulic_outlet"]["total"]["mass_kg"]
            .as_f64()
            .expect("published hydraulic outlet total");
        budget_pair["whole_hillslope_budget"]["hydraulic_outlet"]["total"]["mass_kg"] =
            serde_json::json!(total + 1.0);
        let budget_error = super::validate_v4_connected_pair_wire(
            &serde_json::to_vec(&budget_pair).expect("poisoned budget bytes"),
            &input,
            0,
            &[],
        )
        .expect_err("poisoned outlet total must reject");
        assert!(format!("{budget_error:?}").contains("supplied_native_v4.pair_budget"));
        let assert_pair_error = |value: &serde_json::Value, expected: &str| {
            let error = super::validate_v4_connected_pair_wire(
                &serde_json::to_vec(value).expect("pair JSON"),
                &input,
                0,
                &[],
            )
            .expect_err("tampered pair rejects");
            assert!(
                format!("{error:?}").contains(expected),
                "expected {expected}: {error:?}"
            );
        };
        let mut swapped_lanes = authentic_pair.clone();
        swapped_lanes["lanes"]
            .as_array_mut()
            .expect("lane identities")
            .swap(0, 1);
        assert_pair_error(&swapped_lanes, "supplied_native_v4.pair_readback");
        let mut lower_lane_identity = authentic_pair.clone();
        lower_lane_identity["lane_bodies"][1]["sink_id"]["lane_id"] = serde_json::json!(0);
        assert_pair_error(&lower_lane_identity, "supplied_native_v4.pair_readback");
        let mut root_extra = authentic_pair.clone();
        root_extra["unexpected"] = serde_json::json!(true);
        assert_pair_error(&root_extra, "supplied_native_v4.pair_root_keys");
        let mut identity_extra = authentic_pair.clone();
        identity_extra["identity"]["unexpected"] = serde_json::json!(true);
        assert_pair_error(&identity_extra, "supplied_native_v4.pair_identity_keys");
        let mut lane_extra = authentic_pair.clone();
        lane_extra["lanes"][0]["unexpected"] = serde_json::json!(true);
        assert_pair_error(&lane_extra, "supplied_native_v4.pair_lane_keys");
        let mut transfer_extra = authentic_pair.clone();
        transfer_extra["transfers"][0]["unexpected"] = serde_json::json!(true);
        assert_pair_error(&transfer_extra, "supplied_native_v4.pair_transfer_keys");
        let mut component_extra = authentic_pair.clone();
        component_extra["transfers"][0]["wb14_runoff"]["unexpected"] = serde_json::json!(true);
        assert_pair_error(&component_extra, "supplied_native_v4.pair_component_keys");
        let mut swapped_interval = authentic_pair.clone();
        swapped_interval["transfers"][0]["interval_id"] = serde_json::json!(0);
        assert_pair_error(&swapped_interval, "supplied_native_v4.pair_readback");
        let mut adjacent_depth = authentic_pair.clone();
        let depth = adjacent_depth["transfers"][0]["top_saturation"]["depth_m_donor"]
            .as_f64()
            .expect("published donor depth");
        let next_depth = f64::from_bits(depth.to_bits() + 1);
        assert_eq!((depth * 1000.0).to_bits(), (next_depth * 1000.0).to_bits());
        adjacent_depth["transfers"][0]["top_saturation"]["depth_m_donor"] =
            serde_json::json!(next_depth);
        let ratio = adjacent_depth["receiver_area_ratio"]
            .as_f64()
            .expect("receiver ratio");
        let receiver_depth = next_depth * ratio;
        assert_eq!(receiver_depth.to_bits(), (next_depth * ratio).to_bits());
        adjacent_depth["transfers"][0]["top_saturation"]["depth_m_receiver"] =
            serde_json::json!(receiver_depth);
        assert_pair_error(&adjacent_depth, "supplied_native_v4.pair_readback");
        let mut initial_storage = authentic_pair.clone();
        let initial = initial_storage["whole_hillslope_budget"]["initial_storage"]["mass_kg"]
            .as_f64()
            .expect("initial store");
        initial_storage["whole_hillslope_budget"]["initial_storage"]["mass_kg"] =
            serde_json::json!(initial + 1.0);
        assert_pair_error(&initial_storage, "supplied_native_v4.pair_budget");
        let mut deep_loss = authentic_pair.clone();
        let deep = deep_loss["whole_hillslope_budget"]["deep_loss"]["mass_kg"]
            .as_f64()
            .expect("deep loss");
        deep_loss["whole_hillslope_budget"]["deep_loss"]["mass_kg"] = serde_json::json!(deep + 1.0);
        assert_pair_error(&deep_loss, "supplied_native_v4.pair_budget");
        let encoded = String::from_utf8(serde_json::to_vec(&authentic_pair).expect("pair JSON"))
            .expect("JSON is UTF-8");
        let duplicate_root = format!("{{\"schema\":\"duplicate\",{}", &encoded[1..]);
        let duplicate_error =
            super::validate_v4_connected_pair_wire(duplicate_root.as_bytes(), &input, 0, &[])
                .expect_err("raw duplicate root key rejects");
        assert!(format!("{duplicate_error:?}").contains("supplied_native_v4.pair_readback"));
        let upper_body = authentic_pair["lane_bodies"][0].clone();
        let lower_body = authentic_pair["lane_bodies"][1].clone();
        let upper_area = input.lanes[0].binding.area_m2;
        let lower_area = input.lanes[1].binding.area_m2;
        let outlet = super::connected_hydraulic_outlet(&upper_body, upper_area)
            .expect("upper outlet summary");
        let budget = super::connected_whole_hillslope_budget(
            &upper_body,
            upper_area,
            &lower_body,
            lower_area,
        )
        .expect("upper/lower budget");
        let mut tile_drain = upper_body.clone();
        let edge = tile_drain["diagnostics"]["hourly"]
            .as_array_mut()
            .expect("hourly diagnostics")
            .iter_mut()
            .flat_map(|hour| hour["edges"].as_array_mut().expect("hourly edges"))
            .find(|edge| {
                edge["kind"] == "external_egress"
                    && edge["sink"] == "BottomPercolation"
                    && edge["mass_kg_m2"].as_f64().is_some_and(|mass| mass > 0.0)
            })
            .expect("positive upper BottomPercolation edge");
        edge["sink"] = serde_json::json!("TileDrain");
        assert_eq!(
            super::connected_hydraulic_outlet(&tile_drain, upper_area).expect("TileDrain outlet"),
            outlet,
            "TileDrain is not a connected carry/outlet"
        );
        assert_eq!(
            super::connected_whole_hillslope_budget(
                &tile_drain,
                upper_area,
                &lower_body,
                lower_area
            )
            .expect("TileDrain budget"),
            budget,
            "TileDrain remains classified with deep loss"
        );
        let mut overflow = lower_body.clone();
        overflow["diagnostics"]["wb14_partitions"][0]["runoff_kg_m2"] = serde_json::json!(1e308);
        overflow["diagnostics"]["wb14_partitions"][1]["runoff_kg_m2"] = serde_json::json!(1e308);
        let overflow_error = super::connected_hydraulic_outlet(&overflow, lower_area)
            .expect_err("finite aggregate overflow rejects");
        assert!(format!("{overflow_error:?}").contains("supplied_native_v4.pair_budget"));
        assert!(!dir.join("native-days/2026122001/lane-000").exists());
        assert!(report.manifest_path.exists());
    }

    #[test]
    fn supplied_v4_three_day_reader_requires_the_full_predecessor_chain() {
        let dir = test_dir("v4-three-day-reader");
        let fixture = v4_three_day_engineering_fixture();
        write_native_v4_runfile_bytes(&dir, &fixture);
        let worker_dir = dir.clone();
        let report = std::thread::Builder::new()
            .name("v4-three-day-reader".to_string())
            .stack_size(32 * 1024 * 1024)
            .spawn(move || execute_native(&worker_dir, worker_dir.join("output/final.json")))
            .expect("three-day worker starts")
            .join()
            .expect("three-day worker does not panic")
            .expect("three-day engineering fixture runs");
        assert_eq!(report.optional_outputs.len(), 3);
        let input = super::supplied_native::decode_v4(&fixture).expect("three-day input decodes");
        let pairs = report
            .optional_outputs
            .iter()
            .map(|path| fs::read(path).expect("published pair bytes"))
            .collect::<Vec<_>>();
        super::validate_v4_connected_pair_wire(&pairs[2], &input, 2, &pairs[..2])
            .expect("day three accepts both authentic predecessors");
        let mut poisoned_day_one: serde_json::Value =
            serde_json::from_slice(&pairs[0]).expect("first pair JSON");
        poisoned_day_one["lane_bodies"][0]["sink_id"]["lane_id"] = serde_json::json!(1);
        let poisoned = serde_json::to_vec(&poisoned_day_one).expect("poisoned predecessor bytes");
        let error = super::validate_v4_connected_pair_wire(
            &pairs[2],
            &input,
            2,
            &[poisoned, pairs[1].clone()],
        )
        .expect_err("day three rejects poisoned first predecessor");
        assert!(format!("{error:?}").contains("supplied_native_v4.pair_lane_body"));
    }

    #[test]
    fn supplied_v4_stop_after_commit_persists_v5_pair_checkpoint() {
        let dir = test_dir("v4-connected-stop");
        write_native_v4_runfile_bytes(&dir, v4_connected_fixture());
        let mut argv = native_argv(&dir);
        argv.push("--supplied-native-stop-after-commit".into());
        let report = std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn({
                let dir = dir.clone();
                move || execute_native_with_argv(&dir, dir.join("output/final.json"), argv)
            })
            .expect("worker")
            .join()
            .expect("join")
            .expect("stopped V4");
        let pair_dir = dir.join("native-days/2026122001/connected-pair");
        let checkpoint = pair_dir.join("day-1.restart.json");
        let checkpoint: serde_json::Value =
            serde_json::from_slice(&fs::read(&checkpoint).expect("checkpoint")).expect("JSON");
        assert_eq!(checkpoint["version"], 5);
        assert_eq!(checkpoint["pending_transfer"], serde_json::json!([]));
        assert!(pair_dir.join("day-1.json").exists());
        assert!(!pair_dir.join("day-2.json").exists());
        assert!(!report.manifest_path.exists());
    }

    #[test]
    fn supplied_v4_stop_then_resume_matches_uninterrupted_pairs() {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(|| {
                let stopped = test_dir("v4-connected-resume");
                write_native_v4_runfile_bytes(&stopped, v4_connected_fixture());
                let mut stop = native_argv(&stopped);
                stop.push("--supplied-native-stop-after-commit".into());
                reset_test_solver_invocations();
                let checkpoint =
                    execute_native_with_argv(&stopped, stopped.join("output/final.json"), stop)
                        .expect("stop")
                        .optional_outputs
                        .remove(0);
                assert_eq!(test_solver_invocations(), 1, "stop executes only day zero");
                let digest =
                    crate::shared::sha256_bytes_hex(&fs::read(&checkpoint).expect("checkpoint"));
                let mut resume = native_argv(&stopped);
                resume.extend([
                    "--supplied-native-resume".into(),
                    checkpoint.display().to_string(),
                    "--supplied-native-checkpoint-sha256".into(),
                    digest,
                ]);
                reset_test_solver_invocations();
                execute_native_with_argv(&stopped, stopped.join("output/final.json"), resume)
                    .expect("resume");
                assert_eq!(
                    test_solver_invocations(),
                    1,
                    "resume does not replay day zero"
                );
                let fresh = test_dir("v4-connected-fresh");
                write_native_v4_runfile_bytes(&fresh, v4_connected_fixture());
                execute_native(&fresh, fresh.join("output/final.json")).expect("fresh");
                let pairs = |dir: &Path| {
                    [1_u64, 2]
                        .into_iter()
                        .map(|day| {
                            fs::read(dir.join(format!(
                                "native-days/2026122001/connected-pair/day-{day}.json"
                            )))
                            .expect("pair")
                        })
                        .collect::<Vec<_>>()
                };
                assert_eq!(pairs(&stopped), pairs(&fresh));
            })
            .expect("resume worker")
            .join()
            .expect("resume worker join");
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "The restore poison matrix uses one isolated fixture lifecycle."
    )]
    fn supplied_v4_markerless_and_poisoned_context_restore_are_fail_closed() {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(|| {
                let dir = test_dir("v4-markerless");
                write_native_v4_runfile_bytes(&dir, v4_connected_fixture());
                let mut stop = native_argv(&dir);
                stop.push("--supplied-native-stop-after-commit".into());
                set_test_restart_interrupt(TEST_RESTART_INTERRUPT_AFTER_SINK_LINK);
                let interrupted =
                    execute_native_with_argv(&dir, dir.join("output/final.json"), stop)
                        .expect_err("visible pair before marker interrupts");
                set_test_restart_interrupt(0);
                assert_eq!(interrupted.code(), "CLIHILL-E-020");
                let checkpoint =
                    dir.join("native-days/2026122001/connected-pair/day-1.restart.json");
                let mut resume = native_argv(&dir);
                resume.extend([
                    "--supplied-native-resume".into(),
                    checkpoint.display().to_string(),
                    "--supplied-native-checkpoint-sha256".into(),
                    crate::shared::sha256_bytes_hex(&fs::read(&checkpoint).expect("checkpoint")),
                ]);
                reset_test_solver_invocations();
                execute_native_with_argv(&dir, dir.join("output/final.json"), resume)
                    .expect("markerless recovery");
                assert_eq!(
                    test_solver_invocations(),
                    1,
                    "markerless recovery does not replay day zero"
                );
                assert!(checkpoint.with_extension("marker.json").is_file());

                let poison = test_dir("v4-context-poison");
                write_native_v4_runfile_bytes(&poison, v4_connected_fixture());
                let mut stop = native_argv(&poison);
                stop.push("--supplied-native-stop-after-commit".into());
                let checkpoint =
                    execute_native_with_argv(&poison, poison.join("output/final.json"), stop)
                        .expect("stop")
                        .optional_outputs
                        .remove(0);
                let transaction = checkpoint.with_extension("transaction.json");
                let mut value: serde_json::Value =
                    serde_json::from_slice(&fs::read(&transaction).expect("transaction"))
                        .expect("JSON");
                value["context"]["runfile_sha256"] = serde_json::json!("0".repeat(64));
                fs::write(
                    &transaction,
                    serde_json::to_vec(&value).expect("transaction bytes"),
                )
                .expect("poison transaction");
                let envelope = checkpoint.with_extension("envelope.json");
                let mut value: serde_json::Value =
                    serde_json::from_slice(&fs::read(&envelope).expect("envelope")).expect("JSON");
                value["transaction"]["context"]["runfile_sha256"] =
                    serde_json::json!("0".repeat(64));
                fs::write(
                    &envelope,
                    serde_json::to_vec(&value).expect("envelope bytes"),
                )
                .expect("poison envelope");
                let marker = checkpoint.with_extension("marker.json");
                let mut value: serde_json::Value =
                    serde_json::from_slice(&fs::read(&marker).expect("marker")).expect("JSON");
                value["context"]["runfile_sha256"] = serde_json::json!("0".repeat(64));
                fs::write(&marker, serde_json::to_vec(&value).expect("marker bytes"))
                    .expect("poison marker");
                let mut resume = native_argv(&poison);
                resume.extend([
                    "--supplied-native-resume".into(),
                    checkpoint.display().to_string(),
                    "--supplied-native-checkpoint-sha256".into(),
                    crate::shared::sha256_bytes_hex(&fs::read(&checkpoint).expect("checkpoint")),
                ]);
                reset_test_solver_invocations();
                assert!(
                    execute_native_with_argv(&poison, poison.join("output/final.json"), resume)
                        .is_err()
                );
                assert_eq!(
                    test_solver_invocations(),
                    0,
                    "poison rejects before any solver day"
                );
                assert!(
                    !poison
                        .join("native-days/2026122001/connected-pair/day-2.json")
                        .exists()
                );

                let opaque = test_dir("v4-opaque-poison-markerless");
                write_native_v4_runfile_bytes(&opaque, v4_connected_fixture());
                let mut stop = native_argv(&opaque);
                stop.push("--supplied-native-stop-after-commit".into());
                let checkpoint =
                    execute_native_with_argv(&opaque, opaque.join("output/final.json"), stop)
                        .expect("stop")
                        .optional_outputs
                        .remove(0);
                let mut checkpoint_json: serde_json::Value =
                    serde_json::from_slice(&fs::read(&checkpoint).expect("checkpoint"))
                        .expect("JSON");
                let byte = checkpoint_json["lanes"][0]["native_midnight_bytes"][0]
                    .as_u64()
                    .expect("opaque byte");
                checkpoint_json["lanes"][0]["native_midnight_bytes"][0] =
                    serde_json::json!(u8::try_from(byte ^ 1).expect("byte poison stays u8"));
                let checkpoint_bytes =
                    serde_json::to_vec(&checkpoint_json).expect("poison checkpoint bytes");
                let checkpoint_sha = crate::shared::sha256_bytes_hex(&checkpoint_bytes);
                fs::write(&checkpoint, &checkpoint_bytes).expect("poison checkpoint");
                let envelope = checkpoint.with_extension("envelope.json");
                let mut envelope_json: serde_json::Value =
                    serde_json::from_slice(&fs::read(&envelope).expect("envelope")).expect("JSON");
                envelope_json["checkpoint"] = serde_json::json!(checkpoint_bytes);
                envelope_json["transaction"]["checkpoint_sha256"] =
                    serde_json::json!(checkpoint_sha.clone());
                fs::write(
                    &envelope,
                    serde_json::to_vec(&envelope_json).expect("envelope bytes"),
                )
                .expect("poison envelope");
                let transaction = checkpoint.with_extension("transaction.json");
                let mut transaction_json: serde_json::Value =
                    serde_json::from_slice(&fs::read(&transaction).expect("transaction"))
                        .expect("JSON");
                transaction_json["checkpoint_sha256"] = serde_json::json!(checkpoint_sha.clone());
                fs::write(
                    &transaction,
                    serde_json::to_vec(&transaction_json).expect("transaction bytes"),
                )
                .expect("poison transaction");
                let marker = checkpoint.with_extension("marker.json");
                fs::remove_file(&marker).expect("remove marker");
                let mut resume = native_argv(&opaque);
                resume.extend([
                    "--supplied-native-resume".into(),
                    checkpoint.display().to_string(),
                    "--supplied-native-checkpoint-sha256".into(),
                    checkpoint_sha,
                ]);
                assert!(
                    execute_native_with_argv(&opaque, opaque.join("output/final.json"), resume)
                        .is_err()
                );
                assert!(
                    !marker.exists(),
                    "semantic opaque restore failure must not install marker"
                );
            })
            .expect("worker")
            .join()
            .expect("worker join");
    }

    #[test]
    fn supplied_v4_one_day_without_restart_option_remains_admissible() {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(|| {
                let dir = test_dir("v4-one-day-ordinary");
                let mut input: serde_json::Value =
                    serde_json::from_slice(v4_connected_fixture()).expect("V4 fixture JSON");
                for lane in input["lanes"].as_array_mut().expect("lanes") {
                    lane["days"].as_array_mut().expect("days").truncate(1);
                }
                write_native_v4_runfile_bytes(
                    &dir,
                    &serde_json::to_vec(&input).expect("one-day JSON"),
                );
                execute_native(&dir, dir.join("output/final.json"))
                    .expect("ordinary one-day V4 run");
            })
            .expect("worker")
            .join()
            .expect("worker join");
    }

    #[test]
    fn supplied_v4_final_only_retry_reuses_authenticated_pairs_without_solver() {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(|| {
                let dir = test_dir("v4-final-only-retry");
                write_native_v4_runfile_bytes(&dir, v4_connected_fixture());
                let manifest = dir.join("output/final.json");
                reset_test_solver_invocations();
                set_test_final_manifest_failure_for_path(Some(manifest.clone()), true, false);
                assert!(execute_native(&dir, manifest.clone()).is_err());
                set_test_final_manifest_failure_for_path(None, false, false);
                assert!(
                    test_solver_invocations() > 0,
                    "fault follows real pair execution"
                );
                let pair_dir = dir.join("native-days/2026122001/connected-pair");
                let before = [1_u64, 2].map(|day| {
                    fs::read(pair_dir.join(format!("day-{day}.json"))).expect("retained pair")
                });
                assert!(!manifest.exists());
                reset_test_solver_invocations();
                execute_native(&dir, manifest.clone()).expect("final-only retry");
                assert_eq!(test_solver_invocations(), 0, "retry does not replay a day");
                assert_eq!(
                    before,
                    [1_u64, 2].map(|day| fs::read(pair_dir.join(format!("day-{day}.json")))
                        .expect("pair unchanged"))
                );
                assert!(manifest.is_file());
                assert!(
                    execute_native(&dir, manifest).is_err(),
                    "completed replay rejects"
                );
            })
            .expect("worker")
            .join()
            .expect("worker join");
    }

    #[test]
    fn supplied_v4_stopped_resume_late_final_fault_then_ordinary_retry_is_zero_replay() {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(|| {
                let dir = test_dir("v4-stop-resume-final-only");
                write_native_v4_runfile_bytes(&dir, v4_connected_fixture());
                let manifest = dir.join("output/final.json");
                let mut stop = native_argv(&dir);
                stop.push("--supplied-native-stop-after-commit".into());
                let checkpoint = execute_native_with_argv(&dir, manifest.clone(), stop)
                    .expect("stop")
                    .optional_outputs
                    .remove(0);
                let mut resume = native_argv(&dir);
                resume.extend([
                    "--supplied-native-resume".into(),
                    checkpoint.display().to_string(),
                    "--supplied-native-checkpoint-sha256".into(),
                    crate::shared::sha256_bytes_hex(&fs::read(&checkpoint).expect("checkpoint")),
                ]);
                set_test_final_manifest_failure_for_path(Some(manifest.clone()), true, false);
                assert!(execute_native_with_argv(&dir, manifest.clone(), resume).is_err());
                set_test_final_manifest_failure_for_path(None, false, false);
                let pair_dir = dir.join("native-days/2026122001/connected-pair");
                let before = [1_u64, 2]
                    .map(|day| fs::read(pair_dir.join(format!("day-{day}.json"))).expect("pair"));
                reset_test_solver_invocations();
                execute_native(&dir, manifest.clone()).expect("ordinary final-only retry");
                assert_eq!(test_solver_invocations(), 0);
                assert_eq!(
                    before,
                    [1_u64, 2].map(
                        |day| fs::read(pair_dir.join(format!("day-{day}.json"))).expect("pair")
                    )
                );
            })
            .expect("worker")
            .join()
            .expect("worker join");
    }

    #[test]
    fn supplied_v4_paired_publication_fault_leaves_no_pair_and_retries() {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(|| {
                let dir = test_dir("v4-paired-publication-fault");
                write_native_v4_runfile_bytes(&dir, v4_connected_fixture());
                let manifest = dir.join("output/final.json");
                let pair_dir = dir.join("native-days/2026122001/connected-pair");
                let day_one = pair_dir.join("day-1.json");
                set_test_final_manifest_failure_for_path(Some(day_one.clone()), true, false);
                reset_test_solver_invocations();
                assert!(execute_native(&dir, manifest.clone()).is_err());
                set_test_final_manifest_failure_for_path(None, false, false);
                assert!(
                    test_solver_invocations() > 0,
                    "fault follows real connected candidate execution"
                );
                assert!(!day_one.exists());
                assert!(!pair_dir.join("day-2.json").exists());
                reset_test_solver_invocations();
                execute_native(&dir, manifest.clone()).expect("retry");
                assert!(
                    test_solver_invocations() > 0,
                    "retry performs the uncommitted work"
                );
                assert!(day_one.is_file());
                assert!(pair_dir.join("day-2.json").is_file());
                assert!(manifest.is_file());
            })
            .expect("worker")
            .join()
            .expect("worker join");
    }

    #[test]
    fn supplied_v4_downstream_after_upper_fault_rolls_back_and_retries() {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(|| {
                let dir = test_dir("v4-after-upper-fault");
                write_native_v4_runfile_bytes(&dir, v4_connected_fixture());
                let manifest = dir.join("output/final.json");
                set_test_v4_fail_after_upper(true);
                let error = execute_native(&dir, manifest.clone()).expect_err("after-upper fault");
                set_test_v4_fail_after_upper(false);
                assert!(format!("{error:?}").contains("supplied_native_v4.test_after_upper"));
                assert_eq!(
                    take_test_v4_upper_completions(),
                    1,
                    "real upper completed before downstream fault"
                );
                let pair_dir = dir.join("native-days/2026122001/connected-pair");
                assert!(!pair_dir.join("day-1.json").exists());
                assert!(!pair_dir.join("day-2.json").exists());
                assert!(!manifest.exists());
                execute_native(&dir, manifest.clone()).expect("retry");
                assert!(pair_dir.join("day-1.json").is_file());
                assert!(pair_dir.join("day-2.json").is_file());
                assert!(manifest.is_file());
                let fresh = test_dir("v4-after-upper-fresh");
                write_native_v4_runfile_bytes(&fresh, v4_connected_fixture());
                execute_native(&fresh, fresh.join("output/final.json")).expect("fresh baseline");
                for day in [1_u64, 2] {
                    assert_eq!(
                        fs::read(pair_dir.join(format!("day-{day}.json"))).expect("retry pair"),
                        fs::read(fresh.join(format!(
                            "native-days/2026122001/connected-pair/day-{day}.json"
                        )))
                        .expect("fresh pair"),
                    );
                }
            })
            .expect("worker")
            .join()
            .expect("worker join");
    }

    fn day_pair_bytes(dir: &Path) -> BTreeMap<String, Vec<u8>> {
        day_pair_bytes_for(dir, 42)
    }

    fn day_pair_bytes_for(dir: &Path, run_id: u64) -> BTreeMap<String, Vec<u8>> {
        let lane = dir.join(format!("native-days/{run_id}/lane-000"));
        fs::read_dir(lane)
            .expect("native day directory")
            .map(|entry| {
                let path = entry.expect("day entry").path();
                (
                    path.file_name()
                        .expect("day file name")
                        .to_string_lossy()
                        .into_owned(),
                    fs::read(path).expect("day bytes"),
                )
            })
            .collect()
    }

    fn assert_no_stage(dir: &Path) {
        assert_no_stage_for(dir, 42);
    }

    fn assert_no_stage_for(dir: &Path, run_id: u64) {
        let lane = dir.join(format!("native-days/{run_id}/lane-000"));
        assert!(
            fs::read_dir(lane)
                .expect("native day directory")
                .all(|entry| !entry
                    .expect("day entry")
                    .file_name()
                    .to_string_lossy()
                    .ends_with(".stage"))
        );
    }

    #[test]
    fn public_entry_preserves_legacy_runfile_error_surface_before_native_key() {
        let missing_dir = test_dir("missing");
        let missing = super::super::execute_hillslope_run(
            &request(&missing_dir, "missing.run"),
            &["test-binary".into()],
        )
        .expect_err("missing legacy runfile");
        assert_eq!(missing.code(), "CLIHILL-E-003");
        assert!(matches!(missing, HillslopeCliError::RunFileMissing { .. }));

        let utf8_dir = test_dir("utf8");
        fs::write(utf8_dir.join("invalid.run"), [0xff, 0xfe]).expect("invalid UTF-8 runfile");
        let invalid_utf8 = super::super::execute_hillslope_run(
            &request(&utf8_dir, "invalid.run"),
            &["test-binary".into()],
        )
        .expect_err("legacy UTF-8 error");
        assert_eq!(invalid_utf8.code(), "CLIHILL-E-017");
        assert!(matches!(invalid_utf8, HillslopeCliError::Io { .. }));

        let toml_dir = test_dir("toml");
        fs::write(toml_dir.join("invalid.run"), "[inputs\n").expect("malformed TOML");
        let malformed = super::super::execute_hillslope_run(
            &request(&toml_dir, "invalid.run"),
            &["test-binary".into()],
        )
        .expect_err("legacy TOML error");
        assert_eq!(malformed.code(), "CLIHILL-E-010");
        assert!(matches!(
            malformed,
            HillslopeCliError::ParseFailure {
                surface: "run_file",
                ..
            }
        ));
    }

    #[test]
    fn public_entry_reports_nonzero_lane_as_native_lane_topology() {
        let dir = test_dir("lane");
        let mut input = fixture();
        input["lane"]["lane_id"] = serde_json::json!(1);
        write_native_runfile(&dir, &input);
        let error = super::super::execute_hillslope_run(
            &request(&dir, "native.run.toml"),
            &["test-binary".into()],
        )
        .expect_err("nonzero lane must reject");
        assert_eq!(error.code(), "CLIHILL-E-020");
        assert!(matches!(
            error,
            HillslopeCliError::SuppliedNativeGroundAdmission {
                source: SuppliedNativeGroundAdmissionError::LaneTopology { .. }
            }
        ));
        assert!(!dir.join("native-days").exists());
    }

    #[test]
    fn public_entry_rejects_later_day_receipt_and_roughness_before_native_days() {
        let receipt_dir = test_dir("receipt");
        let mut receipt_input = fixture();
        receipt_input["days"][1]["rain_receipts"][0]["temperature_k"] = serde_json::json!(200.0);
        write_native_runfile(&receipt_dir, &receipt_input);
        let receipt_error = super::super::execute_hillslope_run(
            &request(&receipt_dir, "native.run.toml"),
            &["test-binary".into()],
        )
        .expect_err("later receipt must reject");
        assert_eq!(receipt_error.code(), "CLIHILL-E-020");
        assert!(matches!(
            receipt_error,
            HillslopeCliError::SuppliedNativeGroundAdmission {
                source: SuppliedNativeGroundAdmissionError::NativeGroundAdmission { .. }
            }
        ));
        assert!(!receipt_dir.join("native-days").exists());

        let roughness_dir = test_dir("roughness");
        let mut roughness_input = fixture();
        let boundary = &roughness_input["days"][1]["requests"][0]["boundary"];
        let displacement = boundary["displacement_m"].as_f64().expect("displacement");
        let roughness = boundary["momentum_roughness_m"]
            .as_f64()
            .expect("roughness");
        roughness_input["days"][1]["requests"][0]["boundary"]["reference_height_m"] =
            serde_json::json!(displacement + roughness);
        write_native_runfile(&roughness_dir, &roughness_input);
        let roughness_error = super::super::execute_hillslope_run(
            &request(&roughness_dir, "native.run.toml"),
            &["test-binary".into()],
        )
        .expect_err("invalid roughness geometry must reject");
        assert_eq!(roughness_error.code(), "CLIHILL-E-020");
        assert!(matches!(
            roughness_error,
            HillslopeCliError::SuppliedNativeGroundAdmission {
                source: SuppliedNativeGroundAdmissionError::RequestIdentity { .. }
            }
        ));
        assert!(!roughness_dir.join("native-days").exists());
    }

    #[test]
    fn public_entry_classifies_wrong_type_and_extra_field_without_text_confusion() {
        let wrong_type_dir = test_dir("wrong-type-text");
        let mut wrong_type = fixture();
        wrong_type["run_binding"]["run_id"] = serde_json::json!("unknown field");
        write_native_runfile(&wrong_type_dir, &wrong_type);
        let wrong_type_error = super::super::execute_hillslope_run(
            &request(&wrong_type_dir, "native.run.toml"),
            &native_argv(&wrong_type_dir),
        )
        .expect_err("wrong type must be schema");
        assert_eq!(wrong_type_error.code(), "CLIHILL-E-020");
        assert!(matches!(
            wrong_type_error,
            HillslopeCliError::SuppliedNativeGroundAdmission {
                source: SuppliedNativeGroundAdmissionError::Schema { .. }
            }
        ));

        let unknown_dir = test_dir("extra-field");
        let mut unknown = fixture();
        unknown["unexpected"] = serde_json::json!(true);
        write_native_runfile(&unknown_dir, &unknown);
        let unknown_error = super::super::execute_hillslope_run(
            &request(&unknown_dir, "native.run.toml"),
            &native_argv(&unknown_dir),
        )
        .expect_err("extra key must be unknown field");
        assert_eq!(unknown_error.code(), "CLIHILL-E-020");
        assert!(matches!(
            unknown_error,
            HillslopeCliError::SuppliedNativeGroundAdmission {
                source: SuppliedNativeGroundAdmissionError::UnknownField { .. }
            }
        ));
    }

    #[test]
    fn snapshot_mutation_after_day_one_preserves_commit_and_retries_after_raw_restore() {
        for (label, mutation, mutated) in [
            (
                "day-one-supplied",
                TEST_MUTATE_SUPPLIED_AFTER_DAY_ONE,
                "supplied.json",
            ),
            (
                "day-one-runfile",
                TEST_MUTATE_RUNFILE_AFTER_DAY_ONE,
                "native.run.toml",
            ),
        ] {
            reset_test_solver_invocations();
            let dir = test_dir(label);
            write_native_runfile(&dir, &fixture());
            let manifest = dir.join("output/final.json");
            let raw_path = dir.join(mutated);
            let original = fs::read(&raw_path).expect("original raw input");
            set_test_snapshot_mutation(mutation);
            let error = execute_native(&dir, manifest.clone()).expect_err("snapshot mutation");
            set_test_snapshot_mutation(0);
            assert_eq!(error.code(), "CLIHILL-E-020");
            assert!(matches!(
                error,
                HillslopeCliError::SuppliedNativeGroundAdmission {
                    source: SuppliedNativeGroundAdmissionError::Binding { .. }
                }
            ));
            let day_one = day_pair_bytes(&dir);
            assert_eq!(day_one.len(), 2);
            assert!(!manifest.exists());
            assert_no_stage(&dir);
            fs::write(raw_path, original).expect("restore exact raw input");
            execute_native(&dir, manifest.clone()).expect("restored retry");
            assert!(manifest.is_file());
            let completed = day_pair_bytes(&dir);
            assert_eq!(completed.len(), 4);
            for (name, bytes) in day_one {
                assert_eq!(completed.get(&name), Some(&bytes));
            }
        }
    }

    #[test]
    fn v2_snapshot_mutations_preserve_prior_outputs_and_retry_exactly() {
        for (label, mutation, mutated) in [
            (
                "v2-after-candidate-supplied",
                TEST_MUTATE_SUPPLIED_AFTER_FINAL_CANDIDATE,
                "supplied.json",
            ),
            (
                "v2-after-candidate-runfile",
                TEST_MUTATE_RUNFILE_AFTER_FINAL_CANDIDATE,
                "native.run.toml",
            ),
            (
                "v2-before-final-supplied",
                TEST_MUTATE_SUPPLIED_BEFORE_FINAL_MANIFEST,
                "supplied.json",
            ),
            (
                "v2-before-final-runfile",
                TEST_MUTATE_RUNFILE_BEFORE_FINAL_MANIFEST,
                "native.run.toml",
            ),
        ] {
            let dir = test_dir(label);
            write_native_v2_runfile(
                &dir,
                &super::super::supplied_native::tests::warm_null_v2_value(),
            );
            let manifest = dir.join("output/final.json");
            let raw_path = dir.join(mutated);
            let original = fs::read(&raw_path).expect("original V2 raw input");
            set_test_snapshot_mutation(mutation);
            let error = execute_native(&dir, manifest.clone()).expect_err("V2 mutation");
            set_test_snapshot_mutation(0);
            assert_eq!(error.code(), "CLIHILL-E-020");
            assert!(matches!(
                error,
                HillslopeCliError::SuppliedNativeGroundAdmission {
                    source: SuppliedNativeGroundAdmissionError::Binding {
                        field: "supplied_native_v2.binding_snapshot"
                    }
                }
            ));
            let prior = day_pair_bytes(&dir);
            assert!(
                !prior.is_empty(),
                "mutation preserves prior published outputs"
            );
            assert!(!manifest.exists());
            fs::write(&raw_path, original).expect("restore exact V2 raw input");
            execute_native(&dir, manifest.clone()).expect("V2 restored retry");
            assert!(manifest.is_file());
            let completed = day_pair_bytes(&dir);
            assert_eq!(completed.len(), 4);
            for (name, bytes) in prior {
                assert_eq!(completed.get(&name), Some(&bytes), "prior output {name}");
            }
        }
    }

    #[test]
    fn v2_parse_sink_and_final_manifest_failures_retain_v2_surface() {
        let parse_dir = test_dir("v2-parse-surface");
        write_native_v2_runfile(
            &parse_dir,
            &super::super::supplied_native::tests::warm_null_v2_value(),
        );
        fs::write(parse_dir.join("native.run.toml"), "schema = \"openwepp-hillslope-runfile-v1\"\nrun_name = \"native\"\nunit_system = \"metric\"\n\n[inputs]\nsupplied_native_ground_v2 = \"supplied.json\"\n\n[outputs]\nnative_daily = 42\n").expect("invalid V2 runfile");
        let parse_error = execute_native(&parse_dir, parse_dir.join("output/final.json"))
            .expect_err("V2 parse failure");
        assert!(matches!(
            parse_error,
            HillslopeCliError::ParseFailure {
                surface: "supplied_native_v2",
                ..
            }
        ));

        let day_dir = test_dir("v2-sink-surface");
        write_native_v2_runfile(
            &day_dir,
            &super::super::supplied_native::tests::warm_null_v2_value(),
        );
        set_test_day_manifest_publication_failure(true);
        let sink_error = execute_native(&day_dir, day_dir.join("output/final.json"))
            .expect_err("V2 day publication failure");
        set_test_day_manifest_publication_failure(false);
        assert!(matches!(
            sink_error,
            HillslopeCliError::SuppliedNativeGroundAdmission {
                source: SuppliedNativeGroundAdmissionError::SinkCommit {
                    field: "supplied_native_v2.sink_commit",
                    ..
                }
            }
        ));

        let manifest_dir = test_dir("v2-final-manifest-surface");
        write_native_v2_runfile(
            &manifest_dir,
            &super::super::supplied_native::tests::warm_null_v2_value(),
        );
        let manifest = manifest_dir.join("output/final.json");
        execute_native(&manifest_dir, manifest.clone()).expect("V2 initial run");
        fs::write(&manifest, b"not-json").expect("corrupt V2 manifest");
        let manifest_error =
            execute_native(&manifest_dir, manifest).expect_err("V2 manifest failure");
        assert!(matches!(
            manifest_error,
            HillslopeCliError::SuppliedNativeGroundAdmission {
                source: SuppliedNativeGroundAdmissionError::SinkCommit {
                    field: "supplied_native_v2.sink_commit",
                    ..
                }
            }
        ));
    }

    #[test]
    fn snapshot_mutation_after_final_candidate_and_before_final_manifest_preserves_days() {
        for (label, mutation, mutated, committed_days) in [
            (
                "final-candidate",
                TEST_MUTATE_SUPPLIED_AFTER_FINAL_CANDIDATE,
                "supplied.json",
                2,
            ),
            (
                "final-custody",
                TEST_MUTATE_RUNFILE_BEFORE_FINAL_MANIFEST,
                "native.run.toml",
                4,
            ),
        ] {
            let dir = test_dir(label);
            write_native_runfile(&dir, &fixture());
            let manifest = dir.join("output/final.json");
            let raw_path = dir.join(mutated);
            let original = fs::read(&raw_path).expect("original raw input");
            set_test_snapshot_mutation(mutation);
            let error = execute_native(&dir, manifest.clone()).expect_err("snapshot mutation");
            set_test_snapshot_mutation(0);
            assert!(matches!(
                error,
                HillslopeCliError::SuppliedNativeGroundAdmission {
                    source: SuppliedNativeGroundAdmissionError::Binding { .. }
                }
            ));
            let committed = day_pair_bytes(&dir);
            assert_eq!(committed.len(), committed_days);
            assert!(!manifest.exists());
            assert_no_stage(&dir);
            fs::write(raw_path, original).expect("restore exact raw input");
            execute_native(&dir, manifest).expect("restored retry");
            let completed = day_pair_bytes(&dir);
            for (name, bytes) in committed {
                assert_eq!(completed.get(&name), Some(&bytes));
            }
        }
    }

    #[test]
    fn day_two_manifest_publication_failure_rolls_back_only_day_two_and_retries_exactly() {
        let uninterrupted = test_dir("day-two-uninterrupted");
        write_native_runfile(&uninterrupted, &fixture());
        execute_native(&uninterrupted, uninterrupted.join("output/final.json"))
            .expect("uninterrupted run");
        let expected = day_pair_bytes(&uninterrupted);

        let dir = test_dir("day-two-failure");
        write_native_runfile(&dir, &fixture());
        let manifest = dir.join("output/final.json");
        set_test_day_manifest_publication_failure(true);
        let error =
            execute_native(&dir, manifest.clone()).expect_err("day two publication failure");
        set_test_day_manifest_publication_failure(false);
        assert_eq!(error.code(), "CLIHILL-E-020");
        assert!(matches!(
            error,
            HillslopeCliError::SuppliedNativeGroundAdmission {
                source: SuppliedNativeGroundAdmissionError::SinkCommit { .. }
            }
        ));
        assert!(
            error
                .to_string()
                .contains("injected manifest publication failure")
        );
        assert_eq!(day_pair_bytes(&dir).len(), 2);
        assert!(!manifest.exists());
        assert_no_stage(&dir);
        execute_native(&dir, manifest).expect("day two retry");
        assert_eq!(day_pair_bytes(&dir), expected);
    }

    #[test]
    fn r3_v3_day_publication_faults_rollback_day_one_and_retry_exactly() {
        const RUN_ID: u64 = 2_026_121_701;
        let uninterrupted = test_dir("r3-v3-uninterrupted");
        write_native_v2_runfile(&uninterrupted, &r3_phase_fixture());
        let baseline_manifest = uninterrupted.join("output/final.json");
        execute_native(&uninterrupted, baseline_manifest).expect("uninterrupted R3 V3 run");
        let expected = day_pair_bytes_for(&uninterrupted, RUN_ID);
        assert_eq!(expected.len(), 4, "one result/manifest pair per R3 day");
        let day_zero = expected
            .iter()
            .filter(|(name, _)| name.starts_with("day-1"))
            .map(|(name, bytes)| (name.clone(), bytes.clone()))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(day_zero.len(), 2, "R3 day zero pair");

        for (label, fault) in [
            ("result-stage", DayPublicationFault::ResultStageWrite),
            ("result-link", DayPublicationFault::ResultLink),
            ("manifest-stage", DayPublicationFault::ManifestStageWrite),
            ("manifest-link", DayPublicationFault::ManifestLink),
        ] {
            let dir = test_dir(label);
            write_native_v2_runfile(&dir, &r3_phase_fixture());
            let manifest = dir.join("output/final.json");
            set_test_day_publication_failure(Some(fault));
            let error = execute_native(&dir, manifest.clone()).expect_err("injected V3 day fault");
            set_test_day_publication_failure(None);
            assert_eq!(error.code(), "CLIHILL-E-020");
            assert!(matches!(
                error,
                HillslopeCliError::SuppliedNativeGroundAdmission {
                    source: SuppliedNativeGroundAdmissionError::SinkCommit { .. }
                }
            ));
            let actual = day_pair_bytes_for(&dir, RUN_ID);
            assert_eq!(
                actual, day_zero,
                "{label} leaves only the exact day-zero pair"
            );
            assert!(
                !manifest.exists(),
                "{label} does not reach final publication"
            );
            assert_no_stage_for(&dir, RUN_ID);
            execute_native(&dir, manifest).expect("R3 retry after injected day fault");
            assert_eq!(
                day_pair_bytes_for(&dir, RUN_ID),
                expected,
                "{label} retry bytes"
            );
        }
    }

    #[test]
    fn supplied_v2_stop_fresh_resume_and_markerless_recovery_match_uninterrupted_bytes() {
        const RUN_ID: u64 = 2_026_121_701;
        let uninterrupted = test_dir("restart-uninterrupted");
        write_native_v2_runfile(&uninterrupted, &r3_phase_fixture());
        let uninterrupted_manifest = uninterrupted.join("output/final.json");
        execute_native(&uninterrupted, uninterrupted_manifest.clone())
            .expect("uninterrupted V2 completion");
        let expected_days = day_pair_bytes_for(&uninterrupted, RUN_ID);
        let expected_manifest: serde_json::Value = serde_json::from_slice(
            &fs::read(&uninterrupted_manifest).expect("uninterrupted manifest"),
        )
        .expect("uninterrupted manifest JSON");

        for markerless in [false, true] {
            let dir = test_dir(if markerless {
                "restart-markerless"
            } else {
                "restart-marker"
            });
            write_native_v2_runfile(&dir, &r3_phase_fixture());
            let manifest = dir.join("output/final.json");
            let mut stop_argv = native_argv(&dir);
            stop_argv.push("--supplied-native-stop-after-commit".into());
            let stopped = execute_native_with_argv(&dir, manifest.clone(), stop_argv)
                .expect("stop after committed first day");
            let checkpoint = stopped
                .optional_outputs
                .iter()
                .find(|path| {
                    path.extension().and_then(|extension| extension.to_str()) == Some("json")
                        && path.to_string_lossy().ends_with(".restart.json")
                })
                .cloned()
                .expect("restart checkpoint");
            let protected = day_pair_bytes_for(&dir, RUN_ID);
            let day_one = protected
                .iter()
                .filter(|(name, _)| matches!(name.as_str(), "day-1.json" | "day-1.manifest.json"))
                .map(|(name, bytes)| (name.clone(), bytes.clone()))
                .collect::<BTreeMap<_, _>>();
            assert_eq!(day_one.len(), 2);
            let digest = super::sha256_file_hex(&checkpoint).expect("checkpoint digest");
            if markerless {
                fs::remove_file(checkpoint.with_extension("marker.json"))
                    .expect("simulate loss after sink link before marker");
            }
            let mut resume_argv = native_argv(&dir);
            resume_argv.extend([
                "--supplied-native-resume".into(),
                checkpoint.display().to_string(),
                "--supplied-native-checkpoint-sha256".into(),
                digest,
            ]);
            execute_native_with_argv(&dir, manifest.clone(), resume_argv)
                .expect("fresh-frame resume");
            let actual_days = day_pair_bytes_for(&dir, RUN_ID);
            for (name, bytes) in &day_one {
                assert_eq!(actual_days.get(name), Some(bytes), "protected {name}");
            }
            assert_eq!(
                actual_days.get("day-1.json"),
                expected_days.get("day-1.json")
            );
            assert_eq!(
                actual_days.get("day-1.manifest.json"),
                expected_days.get("day-1.manifest.json")
            );
            assert_eq!(
                actual_days.get("day-2.json"),
                expected_days.get("day-2.json")
            );
            assert_eq!(
                actual_days.get("day-2.manifest.json"),
                expected_days.get("day-2.manifest.json")
            );
            let resumed_manifest: serde_json::Value =
                serde_json::from_slice(&fs::read(&manifest).expect("resumed manifest"))
                    .expect("resumed manifest JSON");
            for field in ["schema", "engine"] {
                assert_eq!(resumed_manifest[field], expected_manifest[field], "{field}");
            }
            for field in ["input_checksums", "output_checksums"] {
                let checksum_values = |manifest: &serde_json::Value| {
                    let mut values = manifest[field]
                        .as_object()
                        .expect("checksum object")
                        .values()
                        .cloned()
                        .collect::<Vec<_>>();
                    values.sort_by(|left, right| left.as_str().cmp(&right.as_str()));
                    values
                };
                assert_eq!(
                    checksum_values(&resumed_manifest),
                    checksum_values(&expected_manifest),
                    "{field} values"
                );
            }
        }
    }

    #[test]
    fn supplied_v2_foreign_checkpoint_digest_rejects_before_day_two_mutation() {
        const RUN_ID: u64 = 2_026_121_701;
        let dir = test_dir("restart-foreign-digest");
        write_native_v2_runfile(&dir, &r3_phase_fixture());
        let manifest = dir.join("output/final.json");
        let mut stop_argv = native_argv(&dir);
        stop_argv.push("--supplied-native-stop-after-commit".into());
        let stopped = execute_native_with_argv(&dir, manifest.clone(), stop_argv).expect("stop");
        let checkpoint = stopped.optional_outputs[0].clone();
        let before = day_pair_bytes_for(&dir, RUN_ID);
        let mut resume_argv = native_argv(&dir);
        resume_argv.extend([
            "--supplied-native-resume".into(),
            checkpoint.display().to_string(),
            "--supplied-native-checkpoint-sha256".into(),
            "0".repeat(64),
        ]);
        let error = execute_native_with_argv(&dir, manifest, resume_argv)
            .expect_err("foreign digest must reject");
        assert_eq!(error.code(), "CLIHILL-E-020");
        assert_eq!(day_pair_bytes_for(&dir, RUN_ID), before);
    }

    #[test]
    fn supplied_v2_canonical_checkpoint_semantic_mutations_reject_before_day_two_mutation() {
        const RUN_ID: u64 = 2_026_121_701;
        // Raw substitutions retain the production DTO's exact field order.
        // The old Value-based matrix reordered maps and only exercised the
        // canonical-byte guard, not these semantic restore boundaries.
        for (label, consumer, needle, replacement, boundary) in [
            (
                "schema",
                false,
                "\"schema\":\"openwepp.supplied-native-v2-restart\"",
                "\"schema\":\"foreign-supplied-native-v2-restart\"",
                "checkpoint.schema",
            ),
            (
                "cursor",
                false,
                "\"next_clock_ordinal\":48",
                "\"next_clock_ordinal\":49",
                "checkpoint.binding",
            ),
            (
                "area",
                false,
                "\"area_id\":\"area\"",
                "\"area_id\":\"zrea\"",
                "checkpoint.binding",
            ),
            (
                "context-ordinal",
                false,
                "\"committed_day_ordinal\":0",
                "\"committed_day_ordinal\":1",
                "checkpoint.binding",
            ),
            (
                "receipt-inventory",
                false,
                "\"r1\"",
                "\"q1\"",
                "checkpoint.binding",
            ),
            (
                "hydraulic-profile",
                false,
                "\"percolation_substeps\":24",
                "\"percolation_substeps\":25",
                "checkpoint.binding",
            ),
            (
                "consumed-history",
                true,
                "\"consumed_interval_ids\":[1,2",
                "\"consumed_interval_ids\":[2,2",
                "native-ground checkpoint replay lineage",
            ),
            (
                "plant-stress-state",
                false,
                "\"plant_water_stress_bits\":4607182418800017408",
                "\"plant_water_stress_bits\":4607182418800017409",
                "supplied_native_v2.checkpoint.cursor",
            ),
            (
                "optical-seal",
                false,
                "\"v1_sha256\":\"183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7\"",
                "\"v1_sha256\":\"283f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7\"",
                "supplied_native_v2.checkpoint.binding",
            ),
            (
                "consumer-thermal-state",
                true,
                "\"enthalpy\":3311.2821183621872",
                "\"enthalpy\":3312.2821183621872",
                "NG-E-001 litter caloric consistency",
            ),
        ] {
            assert_canonical_checkpoint_mutation_rejected(
                RUN_ID,
                label,
                consumer,
                needle,
                replacement,
                boundary,
            );
        }
    }

    fn assert_canonical_checkpoint_mutation_rejected(
        run_id: u64,
        label: &str,
        consumer: bool,
        needle: &str,
        replacement: &str,
        boundary: &str,
    ) {
        let dir = test_dir(&format!("restart-custody-{label}"));
        write_native_v2_runfile(&dir, &r3_phase_fixture());
        let manifest = dir.join("output/final.json");
        let mut stop = native_argv(&dir);
        stop.push("--supplied-native-stop-after-commit".into());
        let stopped = execute_native_with_argv(&dir, manifest.clone(), stop).expect("stop");
        let checkpoint = stopped
            .optional_outputs
            .iter()
            .find(|path| path.to_string_lossy().ends_with(".restart.json"))
            .cloned()
            .expect("checkpoint");
        let before = day_pair_bytes_for(&dir, run_id);
        let checkpoint_text = String::from_utf8(fs::read(&checkpoint).expect("checkpoint bytes"))
            .expect("canonical checkpoint UTF-8");
        let checkpoint_bytes = if consumer {
            replace_consumer_checkpoint_token(&checkpoint_text, needle, replacement).into_bytes()
        } else {
            assert_eq!(checkpoint_text.matches(needle).count(), 1, "{label} token");
            checkpoint_text
                .replacen(needle, replacement, 1)
                .into_bytes()
        };
        fs::write(&checkpoint, &checkpoint_bytes).expect("write mutated checkpoint");
        let digest = super::sha256_file_hex(&checkpoint).expect("mutated checkpoint digest");
        let marker_path = checkpoint.with_extension("marker.json");
        let mut marker: serde_json::Value =
            serde_json::from_slice(&fs::read(&marker_path).expect("marker bytes"))
                .expect("marker JSON");
        marker["checkpoint_sha256"] = digest.clone().into();
        fs::write(
            &marker_path,
            serde_json::to_vec(&marker).expect("mutated marker JSON"),
        )
        .expect("write mutated marker");
        let mut resume = native_argv(&dir);
        resume.extend([
            "--supplied-native-resume".into(),
            checkpoint.display().to_string(),
            "--supplied-native-checkpoint-sha256".into(),
            digest,
        ]);
        let error = execute_native_with_argv(&dir, manifest.clone(), resume)
            .expect_err("mutated custody must reject");
        assert_eq!(error.code(), "CLIHILL-E-021", "{label}");
        assert!(error.to_string().contains(boundary), "{label}: {error}");
        let after = day_pair_bytes_for(&dir, run_id);
        for name in ["day-1.json", "day-1.manifest.json"] {
            assert_eq!(
                after.get(name),
                before.get(name),
                "{label} protected {name}"
            );
        }
        assert!(
            !after.contains_key("day-2.json"),
            "{label} no day-two result"
        );
        assert!(
            !after.contains_key("day-2.manifest.json"),
            "{label} no day-two manifest"
        );
        assert!(!manifest.exists(), "{label} no final manifest");
    }

    #[test]
    fn supplied_v2_future_input_and_markerless_poison_reject_before_day_two_mutation() {
        const RUN_ID: u64 = 2_026_121_701;
        for mode in ["future-input", "poisoned-stage"] {
            let dir = test_dir(&format!("restart-negative-{mode}"));
            write_native_v2_runfile(&dir, &r3_phase_fixture());
            let manifest = dir.join("output/final.json");
            let mut stop = native_argv(&dir);
            stop.push("--supplied-native-stop-after-commit".into());
            let stopped = execute_native_with_argv(&dir, manifest.clone(), stop).expect("stop");
            let checkpoint = stopped
                .optional_outputs
                .iter()
                .find(|path| path.to_string_lossy().ends_with(".restart.json"))
                .cloned()
                .expect("checkpoint");
            let digest = super::sha256_file_hex(&checkpoint).expect("checkpoint digest");
            let before = day_pair_bytes_for(&dir, RUN_ID);
            if mode == "future-input" {
                let supplied = dir.join("supplied.json");
                let mut bytes = fs::read(&supplied).expect("supplied bytes");
                bytes.push(b' ');
                fs::write(supplied, bytes).expect("mutate future input");
            } else {
                fs::remove_file(checkpoint.with_extension("marker.json")).expect("remove marker");
                let stage = checkpoint.with_extension("sink.stage");
                let mut bytes = fs::read(&stage).expect("sink stage");
                bytes.push(b'X');
                fs::write(stage, bytes).expect("poison stage");
            }
            let mut resume = native_argv(&dir);
            resume.extend([
                "--supplied-native-resume".into(),
                checkpoint.display().to_string(),
                "--supplied-native-checkpoint-sha256".into(),
                digest,
            ]);
            assert!(
                execute_native_with_argv(&dir, manifest.clone(), resume).is_err(),
                "{mode}"
            );
            let after = day_pair_bytes_for(&dir, RUN_ID);
            for name in ["day-1.json", "day-1.manifest.json"] {
                assert_eq!(after.get(name), before.get(name), "{mode} protected {name}");
            }
            assert!(!after.contains_key("day-2.json"), "{mode} no day two");
            assert!(!manifest.exists(), "{mode} no final manifest");
        }
    }

    #[cfg(unix)]
    #[test]
    fn supplied_v2_marker_symlink_rejects_before_day_two_mutation() {
        use std::os::unix::fs::symlink;
        const RUN_ID: u64 = 2_026_121_701;
        let dir = test_dir("restart-marker-symlink");
        write_native_v2_runfile(&dir, &r3_phase_fixture());
        let manifest = dir.join("output/final.json");
        let mut stop = native_argv(&dir);
        stop.push("--supplied-native-stop-after-commit".into());
        let stopped = execute_native_with_argv(&dir, manifest.clone(), stop).expect("stop");
        let checkpoint = stopped
            .optional_outputs
            .iter()
            .find(|path| path.to_string_lossy().ends_with(".restart.json"))
            .cloned()
            .expect("checkpoint");
        let digest = super::sha256_file_hex(&checkpoint).expect("checkpoint digest");
        let before = day_pair_bytes_for(&dir, RUN_ID);
        let marker = checkpoint.with_extension("marker.json");
        let referent = dir.join("foreign-marker.json");
        fs::rename(&marker, &referent).expect("preserve marker referent");
        symlink(&referent, &marker).expect("marker symlink");
        let mut resume = native_argv(&dir);
        resume.extend([
            "--supplied-native-resume".into(),
            checkpoint.display().to_string(),
            "--supplied-native-checkpoint-sha256".into(),
            digest,
        ]);
        assert!(execute_native_with_argv(&dir, manifest.clone(), resume).is_err());
        assert_eq!(day_pair_bytes_for(&dir, RUN_ID), before);
        assert!(!manifest.exists());
    }

    #[test]
    fn supplied_v2_interruption_boundaries_recover_from_transaction_without_replay() {
        const RUN_ID: u64 = 2_026_121_701;
        for (label, boundary) in [
            ("after-stage", TEST_RESTART_INTERRUPT_AFTER_STAGE),
            ("after-sink-link", TEST_RESTART_INTERRUPT_AFTER_SINK_LINK),
            ("before-marker", TEST_RESTART_INTERRUPT_BEFORE_MARKER),
        ] {
            let dir = test_dir(label);
            write_native_v2_runfile(&dir, &r3_phase_fixture());
            let manifest = dir.join("output/final.json");
            let mut stop_argv = native_argv(&dir);
            stop_argv.push("--supplied-native-stop-after-commit".into());
            set_test_restart_interrupt(boundary);
            let interrupted = execute_native_with_argv(&dir, manifest.clone(), stop_argv)
                .expect_err("injected interruption");
            set_test_restart_interrupt(0);
            assert_eq!(interrupted.code(), "CLIHILL-E-020");
            let checkpoint = dir.join(format!("native-days/{RUN_ID}/lane-000/day-1.restart.json"));
            let digest = super::sha256_file_hex(&checkpoint).expect("checkpoint digest");
            let mut resume_argv = native_argv(&dir);
            resume_argv.extend([
                "--supplied-native-resume".into(),
                checkpoint.display().to_string(),
                "--supplied-native-checkpoint-sha256".into(),
                digest,
            ]);
            execute_native_with_argv(&dir, manifest.clone(), resume_argv)
                .expect("fresh-frame recovery");
            let days = day_pair_bytes_for(&dir, RUN_ID);
            assert!(days.contains_key("day-1.json"), "{label} day one");
            assert!(days.contains_key("day-2.json"), "{label} day two");
            assert!(manifest.is_file(), "{label} final manifest");
        }
    }

    #[test]
    fn supplied_v2_subprocess_abort_child() {
        let Ok(dir) = std::env::var("OPENWEPP_TEST_SUPPLIED_RESTART_CHILD_DIR") else {
            return;
        };
        let dir = PathBuf::from(dir);
        let mut argv = native_argv(&dir);
        if std::env::var_os("OPENWEPP_TEST_SUPPLIED_RESTART_CHILD_RESUME").is_some() {
            let checkpoint = dir.join("native-days/2026121701/lane-000/day-1.restart.json");
            argv.extend([
                "--supplied-native-resume".into(),
                checkpoint.display().to_string(),
                "--supplied-native-checkpoint-sha256".into(),
                std::env::var("OPENWEPP_TEST_SUPPLIED_RESTART_DIGEST")
                    .or_else(|_| super::sha256_file_hex(&checkpoint))
                    .expect("child checkpoint digest"),
            ]);
            execute_native_with_argv(&dir, dir.join("output/final.json"), argv)
                .expect("child resume");
            return;
        }
        argv.push("--supplied-native-stop-after-commit".into());
        let _ = execute_native_with_argv(&dir, dir.join("output/final.json"), argv);
        panic!("abort hook did not terminate child")
    }

    #[test]
    #[allow(clippy::too_many_lines)] // Seven failure boundaries require direct, readable assertions.
    fn supplied_v2_subprocess_abort_preserves_prefix_and_resumes_without_replay() {
        const RUN_ID: u64 = 2_026_121_701;
        let uninterrupted = test_dir("restart-subprocess-abort-uninterrupted");
        write_native_v2_runfile(&uninterrupted, &r3_phase_fixture());
        let uninterrupted_manifest = uninterrupted.join("output/final.json");
        execute_native(&uninterrupted, uninterrupted_manifest.clone())
            .expect("uninterrupted abort-matrix control");
        let expected_days = day_pair_bytes_for(&uninterrupted, RUN_ID);
        let expected_manifest: serde_json::Value = serde_json::from_slice(
            &fs::read(&uninterrupted_manifest).expect("uninterrupted abort-matrix manifest"),
        )
        .expect("uninterrupted abort-matrix manifest JSON");
        for (label, boundary) in [
            ("envelope", TEST_RESTART_INTERRUPT_AFTER_ENVELOPE),
            ("checkpoint", TEST_RESTART_INTERRUPT_AFTER_CHECKPOINT),
            ("sink-stage", TEST_RESTART_INTERRUPT_AFTER_SINK_STAGE),
            (
                "manifest-stage",
                TEST_RESTART_INTERRUPT_AFTER_MANIFEST_STAGE,
            ),
            ("transaction", TEST_RESTART_INTERRUPT_AFTER_STAGE),
            ("sink-link", TEST_RESTART_INTERRUPT_AFTER_SINK_LINK),
            ("before-marker", TEST_RESTART_INTERRUPT_BEFORE_MARKER),
        ] {
            let dir = test_dir(&format!("restart-subprocess-abort-{label}"));
            write_native_v2_runfile(&dir, &r3_phase_fixture());
            let observer = dir.join("solver-observer.log");
            let aborted = Command::new(std::env::current_exe().expect("test binary"))
                .args([
                    "--exact",
                    "hillslope::supplied_native_runfile::tests::supplied_v2_subprocess_abort_child",
                    "--nocapture",
                ])
                .env("OPENWEPP_TEST_SUPPLIED_RESTART_CHILD_DIR", &dir)
                .env("OPENWEPP_TEST_SUPPLIED_RESTART_ABORT", boundary.to_string())
                .env("OPENWEPP_TEST_SUPPLIED_RESTART_OBSERVER", &observer)
                .output()
                .expect("spawn abort child");
            assert!(!aborted.status.success(), "child must terminate by abort");
            let receipt = String::from_utf8(aborted.stderr)
                .expect("checkpoint-ready stderr")
                .lines()
                .find_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
                .expect("checkpoint-ready receipt");
            let digest = receipt["checkpoint_sha256"]
                .as_str()
                .expect("receipt digest")
                .to_string();
            let before = day_pair_bytes_for(&dir, RUN_ID);
            assert!(
                !before.contains_key("day-1.json")
                    || boundary == TEST_RESTART_INTERRUPT_AFTER_SINK_LINK
                    || boundary == TEST_RESTART_INTERRUPT_BEFORE_MARKER,
                "{label} has no unexpected visible day"
            );
            let protected = before.clone();
            let resumed = Command::new(std::env::current_exe().expect("test binary"))
                .args([
                    "--exact",
                    "hillslope::supplied_native_runfile::tests::supplied_v2_subprocess_abort_child",
                    "--nocapture",
                ])
                .env("OPENWEPP_TEST_SUPPLIED_RESTART_CHILD_DIR", &dir)
                .env("OPENWEPP_TEST_SUPPLIED_RESTART_CHILD_RESUME", "1")
                .env("OPENWEPP_TEST_SUPPLIED_RESTART_DIGEST", digest)
                .env("OPENWEPP_TEST_SUPPLIED_RESTART_OBSERVER", &observer)
                .status()
                .expect("spawn resume child");
            assert!(resumed.success(), "resume child succeeds");
            assert_eq!(
                fs::read_to_string(&observer).expect("observer log"),
                "day_index=0 first_clock=0\nendpoint_clock=47 consumed=1\nday_index=1 first_clock=48\nendpoint_clock=95 consumed=1\n",
                "resume consumes each endpoint once and invokes only successor clock 48 ({label})"
            );
            let days = day_pair_bytes_for(&dir, RUN_ID);
            for (name, bytes) in &protected {
                assert_eq!(days.get(name), Some(bytes), "{label} protected {name}");
            }
            for (name, bytes) in &expected_days {
                assert_eq!(days.get(name), Some(bytes), "{label} recovered {name}");
            }
            let manifest: serde_json::Value = serde_json::from_slice(
                &fs::read(dir.join("output/final.json")).expect("recovered final manifest"),
            )
            .expect("recovered final manifest JSON");
            for field in ["schema", "engine"] {
                assert_eq!(manifest[field], expected_manifest[field], "{label} {field}");
            }
            for field in ["input_checksums", "output_checksums"] {
                let values = |value: &serde_json::Value| {
                    let mut values = value[field]
                        .as_object()
                        .expect("checksum object")
                        .values()
                        .cloned()
                        .collect::<Vec<_>>();
                    values.sort_by(|left, right| left.as_str().cmp(&right.as_str()));
                    values
                };
                assert_eq!(
                    values(&manifest),
                    values(&expected_manifest),
                    "{label} {field}"
                );
            }
        }
    }

    #[test]
    fn supplied_v3_subprocess_abort_child() {
        let Ok(dir) = std::env::var("OPENWEPP_TEST_SUPPLIED_V3_RESTART_CHILD_DIR") else {
            return;
        };
        let dir = PathBuf::from(dir);
        let mut argv = native_argv(&dir);
        if std::env::var_os("OPENWEPP_TEST_SUPPLIED_V3_RESTART_CHILD_RESUME").is_some() {
            let checkpoint = dir.join("native-days/2026121801/lane-000/day-1.restart.json");
            argv.extend([
                "--supplied-native-resume".into(),
                checkpoint.display().to_string(),
                "--supplied-native-checkpoint-sha256".into(),
                std::env::var("OPENWEPP_TEST_SUPPLIED_RESTART_DIGEST")
                    .or_else(|_| super::sha256_file_hex(&checkpoint))
                    .expect("child checkpoint digest"),
            ]);
            execute_native_with_argv(&dir, dir.join("output/final.json"), argv)
                .expect("V3 child resume");
            return;
        }
        argv.push("--supplied-native-stop-after-commit".into());
        let _ = execute_native_with_argv(&dir, dir.join("output/final.json"), argv);
        panic!("V3 abort hook did not terminate child")
    }

    #[test]
    #[allow(clippy::too_many_lines)] // Seven persisted transaction boundaries require direct checks.
    fn supplied_v3_subprocess_abort_recovers_successor_without_day_zero_replay() {
        const RUN_ID: u64 = 2_026_121_801;
        let uninterrupted = test_dir("v3-restart-subprocess-abort-uninterrupted");
        write_native_v3_runfile_bytes(&uninterrupted, v3_limited_fixture());
        let uninterrupted_manifest = uninterrupted.join("output/final.json");
        execute_native(&uninterrupted, uninterrupted_manifest.clone())
            .expect("uninterrupted V3 abort-matrix control");
        let expected_days = day_pair_bytes_for(&uninterrupted, RUN_ID);
        for (label, boundary) in [
            ("envelope", TEST_RESTART_INTERRUPT_AFTER_ENVELOPE),
            ("checkpoint", TEST_RESTART_INTERRUPT_AFTER_CHECKPOINT),
            ("sink-stage", TEST_RESTART_INTERRUPT_AFTER_SINK_STAGE),
            (
                "manifest-stage",
                TEST_RESTART_INTERRUPT_AFTER_MANIFEST_STAGE,
            ),
            ("transaction", TEST_RESTART_INTERRUPT_AFTER_STAGE),
            ("sink-link", TEST_RESTART_INTERRUPT_AFTER_SINK_LINK),
            ("before-marker", TEST_RESTART_INTERRUPT_BEFORE_MARKER),
        ] {
            let dir = test_dir(&format!("v3-restart-subprocess-abort-{label}"));
            write_native_v3_runfile_bytes(&dir, v3_limited_fixture());
            let observer = dir.join("solver-observer.log");
            let aborted = Command::new(std::env::current_exe().expect("test binary"))
                .args([
                    "--exact",
                    "hillslope::supplied_native_runfile::tests::supplied_v3_subprocess_abort_child",
                    "--nocapture",
                ])
                .env("OPENWEPP_TEST_SUPPLIED_V3_RESTART_CHILD_DIR", &dir)
                .env("OPENWEPP_TEST_SUPPLIED_RESTART_ABORT", boundary.to_string())
                .env("OPENWEPP_TEST_SUPPLIED_RESTART_OBSERVER", &observer)
                .output()
                .expect("spawn V3 abort child");
            assert!(!aborted.status.success(), "{label} child aborts");
            let digest = String::from_utf8(aborted.stderr)
                .expect("V3 checkpoint-ready stderr")
                .lines()
                .find_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
                .and_then(|receipt| receipt["checkpoint_sha256"].as_str().map(str::to_owned))
                .expect("V3 checkpoint-ready digest");
            let protected = day_pair_bytes_for(&dir, RUN_ID);
            let resumed = Command::new(std::env::current_exe().expect("test binary"))
                .args([
                    "--exact",
                    "hillslope::supplied_native_runfile::tests::supplied_v3_subprocess_abort_child",
                    "--nocapture",
                ])
                .env("OPENWEPP_TEST_SUPPLIED_V3_RESTART_CHILD_DIR", &dir)
                .env("OPENWEPP_TEST_SUPPLIED_V3_RESTART_CHILD_RESUME", "1")
                .env("OPENWEPP_TEST_SUPPLIED_RESTART_DIGEST", digest)
                .env("OPENWEPP_TEST_SUPPLIED_RESTART_OBSERVER", &observer)
                .status()
                .expect("spawn V3 resume child");
            assert!(resumed.success(), "{label} resume succeeds");
            assert_eq!(
                fs::read_to_string(&observer).expect("V3 observer log"),
                "day_index=0 first_clock=0\nendpoint_clock=47 consumed=1\nday_index=1 first_clock=48\nendpoint_clock=95 consumed=1\n",
                "{label} restores D0 and executes only D1"
            );
            let days = day_pair_bytes_for(&dir, RUN_ID);
            for (name, bytes) in &protected {
                assert_eq!(days.get(name), Some(bytes), "{label} protects {name}");
            }
            for (name, bytes) in &expected_days {
                assert_eq!(days.get(name), Some(bytes), "{label} recovers {name}");
            }
            assert!(
                dir.join("output/final.json").is_file(),
                "{label} final manifest"
            );
        }
    }

    #[test]
    fn supplied_v3_checkpoint_final_manifest_retry_preserves_authenticated_days() {
        const RUN_ID: u64 = 2_026_121_801;
        for (label, stage, install) in [("stage", true, false), ("install", false, true)] {
            reset_test_solver_invocations();
            let dir = test_dir(&format!("v3-restart-final-{label}"));
            write_native_v3_runfile_bytes(&dir, v3_sufficient_fixture());
            let manifest = dir.join("output/final.json");
            let mut stop = native_argv(&dir);
            stop.push("--supplied-native-stop-after-commit".into());
            let stopped = execute_native_with_argv(&dir, manifest.clone(), stop).expect("V3 stop");
            let checkpoint = stopped
                .optional_outputs
                .iter()
                .find(|path| path.to_string_lossy().ends_with(".restart.json"))
                .cloned()
                .expect("V3 checkpoint");
            let digest = super::sha256_file_hex(&checkpoint).expect("V3 checkpoint digest");
            let mut resume = native_argv(&dir);
            resume.extend([
                "--supplied-native-resume".into(),
                checkpoint.display().to_string(),
                "--supplied-native-checkpoint-sha256".into(),
                digest,
            ]);
            set_test_final_manifest_failure(stage, install);
            let error = execute_native_with_argv(&dir, manifest.clone(), resume.clone())
                .expect_err("injected V3 final fault");
            set_test_final_manifest_failure(false, false);
            assert!(
                error.to_string().contains("injected final-manifest"),
                "{label}: {error}"
            );
            let authenticated_days = day_pair_bytes_for(&dir, RUN_ID);
            assert!(authenticated_days.contains_key("day-1.json"));
            assert!(authenticated_days.contains_key("day-2.json"));
            assert!(!manifest.exists(), "{label} no final manifest");
            execute_native_with_argv(&dir, manifest.clone(), resume.clone())
                .expect("one V3 final retry");
            assert_eq!(day_pair_bytes_for(&dir, RUN_ID), authenticated_days);
            assert_eq!(
                test_solver_invocations(),
                2,
                "{label} final retry uses authenticated D0/D1 rather than rerunning a solver"
            );
            let final_bytes = fs::read(&manifest).expect("V3 final manifest");
            let replay = execute_native_with_argv(&dir, manifest.clone(), resume)
                .expect_err("completed V3 replay");
            assert_eq!(replay.code(), "CLIHILL-E-020");
            assert_eq!(
                fs::read(&manifest).expect("preserved final manifest"),
                final_bytes
            );
        }
    }

    #[test]
    fn supplied_v3_receipt_failure_leaves_no_restart_or_visible_day_and_retries() {
        for mode in [1, 2] {
            let dir = test_dir(&format!("v3-receipt-failure-{mode}"));
            write_native_v3_runfile_bytes(&dir, v3_limited_fixture());
            let manifest = dir.join("output/final.json");
            let mut stop = native_argv(&dir);
            stop.push("--supplied-native-stop-after-commit".into());
            set_test_receipt_failure(mode);
            let error = execute_native_with_argv(&dir, manifest.clone(), stop.clone())
                .expect_err("receipt failure");
            set_test_receipt_failure(0);
            assert!(
                error
                    .to_string()
                    .contains("supplied_native_v3.restart_receipt")
            );
            let lane = dir.join("native-days/2026121801/lane-000");
            if lane.exists() {
                assert!(fs::read_dir(&lane).expect("lane").next().is_none());
            }
            assert!(!manifest.exists());
            execute_native_with_argv(&dir, manifest, stop).expect("retry after receipt failure");
        }
    }

    #[test]
    fn supplied_v3_markerless_transaction_must_match_envelope_before_recovery() {
        const RUN_ID: u64 = 2_026_121_801;
        let dir = test_dir("v3-markerless-transaction-binding");
        write_native_v3_runfile_bytes(&dir, v3_limited_fixture());
        let manifest = dir.join("output/final.json");
        let mut stop = native_argv(&dir);
        stop.push("--supplied-native-stop-after-commit".into());
        let stopped = execute_native_with_argv(&dir, manifest.clone(), stop).expect("V3 stop");
        let checkpoint = stopped.optional_outputs[0].clone();
        let digest = super::sha256_file_hex(&checkpoint).expect("V3 checkpoint digest");
        let marker = checkpoint.with_extension("marker.json");
        fs::remove_file(marker).expect("remove marker");
        let transaction = checkpoint.with_extension("transaction.json");
        let mut wire: serde_json::Value =
            serde_json::from_slice(&fs::read(&transaction).expect("transaction bytes"))
                .expect("transaction JSON");
        wire["context"]["committed_sink_sha256"] = serde_json::json!("0".repeat(64));
        fs::write(
            &transaction,
            serde_json::to_vec(&wire).expect("poison transaction"),
        )
        .expect("write poisoned transaction");
        let before = day_pair_bytes_for(&dir, RUN_ID);
        let mut resume = native_argv(&dir);
        resume.extend([
            "--supplied-native-resume".into(),
            checkpoint.display().to_string(),
            "--supplied-native-checkpoint-sha256".into(),
            digest,
        ]);
        assert!(execute_native_with_argv(&dir, manifest.clone(), resume).is_err());
        assert_eq!(day_pair_bytes_for(&dir, RUN_ID), before);
        assert!(!manifest.exists());
    }

    #[test]
    #[allow(
        clippy::too_many_lines,
        reason = "One ordered fault matrix verifies source restoration, visibility and replay across both transaction boundaries."
    )]
    fn supplied_v3_snapshot_mutations_reject_before_recovery_or_final_visibility() {
        const RUN_ID: u64 = 2_026_121_801;
        for (label, mutation, markerless) in [
            (
                "markerless-supplied",
                TEST_MUTATE_SUPPLIED_BEFORE_MARKERLESS_RECOVERY,
                true,
            ),
            (
                "markerless-runfile",
                TEST_MUTATE_RUNFILE_BEFORE_MARKERLESS_RECOVERY,
                true,
            ),
            (
                "final-supplied",
                TEST_MUTATE_SUPPLIED_BEFORE_FINAL_MANIFEST,
                false,
            ),
            (
                "final-runfile",
                TEST_MUTATE_RUNFILE_BEFORE_FINAL_MANIFEST,
                false,
            ),
        ] {
            reset_test_solver_invocations();
            let dir = test_dir(label);
            write_native_v3_runfile_bytes(&dir, v3_limited_fixture());
            let manifest = dir.join("output/final.json");
            let original_runfile = fs::read(dir.join("native.run.toml")).expect("runfile");
            let original_supplied = fs::read(dir.join("supplied.json")).expect("supplied");
            if markerless {
                let mut stop = native_argv(&dir);
                stop.push("--supplied-native-stop-after-commit".into());
                let stopped = execute_native_with_argv(&dir, manifest.clone(), stop).expect("stop");
                let checkpoint = stopped.optional_outputs[0].clone();
                fs::remove_file(checkpoint.with_extension("marker.json")).expect("marker");
                let digest = super::sha256_file_hex(&checkpoint).expect("digest");
                let mut resume = native_argv(&dir);
                resume.extend([
                    "--supplied-native-resume".into(),
                    checkpoint.display().to_string(),
                    "--supplied-native-checkpoint-sha256".into(),
                    digest,
                ]);
                let before = day_pair_bytes_for(&dir, RUN_ID);
                set_test_snapshot_mutation(mutation);
                let error = execute_native_with_argv(&dir, manifest.clone(), resume.clone())
                    .expect_err("mutation");
                set_test_snapshot_mutation(0);
                assert!(
                    error
                        .to_string()
                        .contains("supplied_native_v3.binding_snapshot")
                );
                assert_eq!(day_pair_bytes_for(&dir, RUN_ID), before);
                assert!(!manifest.exists());
                assert!(
                    !checkpoint.with_extension("marker.json").exists(),
                    "failed admission cannot create marker"
                );
                fs::write(dir.join("native.run.toml"), &original_runfile).expect("restore runfile");
                fs::write(dir.join("supplied.json"), &original_supplied).expect("restore supplied");
                execute_native_with_argv(&dir, manifest.clone(), resume).expect("restored retry");
                let after = day_pair_bytes_for(&dir, RUN_ID);
                for name in ["day-1.json", "day-1.manifest.json"] {
                    assert_eq!(
                        after.get(name).expect("retained D0 bytes"),
                        before.get(name).expect("original D0 bytes"),
                        "{label}: {name}"
                    );
                }
                assert!(
                    checkpoint.with_extension("marker.json").exists(),
                    "successful recovery creates marker"
                );
                assert!(manifest.exists());
                assert_eq!(test_solver_invocations(), 2, "{label}");
            } else {
                set_test_snapshot_mutation(mutation);
                let error = execute_native(&dir, manifest.clone()).expect_err("mutation");
                set_test_snapshot_mutation(0);
                assert!(
                    error
                        .to_string()
                        .contains("supplied_native_v3.binding_snapshot")
                );
                assert!(!manifest.exists());
                let before = day_pair_bytes_for(&dir, RUN_ID);
                fs::write(dir.join("native.run.toml"), &original_runfile).expect("restore runfile");
                fs::write(dir.join("supplied.json"), &original_supplied).expect("restore supplied");
                execute_native(&dir, manifest.clone()).expect("restored retry");
                assert_eq!(day_pair_bytes_for(&dir, RUN_ID), before);
                assert!(manifest.exists());
            }
        }
    }

    #[test]
    fn supplied_v3_standalone_transaction_schema_rejects() {
        let dir = test_dir("v3-transaction-schema");
        write_native_v3_runfile_bytes(&dir, v3_limited_fixture());
        let manifest = dir.join("output/final.json");
        let mut stop = native_argv(&dir);
        stop.push("--supplied-native-stop-after-commit".into());
        let stopped = execute_native_with_argv(&dir, manifest.clone(), stop).expect("stop");
        let checkpoint = stopped.optional_outputs[0].clone();
        let digest = super::sha256_file_hex(&checkpoint).expect("digest");
        fs::remove_file(checkpoint.with_extension("marker.json")).expect("marker");
        fs::remove_file(checkpoint.with_extension("envelope.json")).expect("envelope");
        let transaction = checkpoint.with_extension("transaction.json");
        let mut value: serde_json::Value =
            serde_json::from_slice(&fs::read(&transaction).expect("transaction")).expect("JSON");
        value["schema"] = serde_json::json!("foreign");
        fs::write(&transaction, serde_json::to_vec(&value).expect("wire")).expect("write");
        let mut resume = native_argv(&dir);
        resume.extend([
            "--supplied-native-resume".into(),
            checkpoint.display().to_string(),
            "--supplied-native-checkpoint-sha256".into(),
            digest,
        ]);
        assert!(execute_native_with_argv(&dir, manifest.clone(), resume).is_err());
        assert!(!manifest.exists());
    }

    #[test]
    fn supplied_v3_completed_suffix_snapshot_mutation_rejects_final_visibility() {
        for mutation in [
            TEST_MUTATE_SUPPLIED_BEFORE_FINAL_MANIFEST,
            TEST_MUTATE_RUNFILE_BEFORE_FINAL_MANIFEST,
        ] {
            reset_test_solver_invocations();
            let dir = test_dir("v3-completed-suffix-snapshot");
            write_native_v3_runfile_bytes(&dir, v3_limited_fixture());
            let original_runfile = fs::read(dir.join("native.run.toml")).expect("runfile");
            let original_supplied = fs::read(dir.join("supplied.json")).expect("supplied");
            let manifest = dir.join("output/final.json");
            let mut stop = native_argv(&dir);
            stop.push("--supplied-native-stop-after-commit".into());
            let stopped = execute_native_with_argv(&dir, manifest.clone(), stop).expect("stop");
            let checkpoint = stopped.optional_outputs[0].clone();
            let digest = super::sha256_file_hex(&checkpoint).expect("digest");
            let mut resume = native_argv(&dir);
            resume.extend([
                "--supplied-native-resume".into(),
                checkpoint.display().to_string(),
                "--supplied-native-checkpoint-sha256".into(),
                digest,
            ]);
            set_test_final_manifest_failure(true, false);
            execute_native_with_argv(&dir, manifest.clone(), resume.clone())
                .expect_err("late fault");
            set_test_final_manifest_failure(false, false);
            let before = day_pair_bytes_for(&dir, 2_026_121_801);
            set_test_snapshot_mutation(mutation);
            let error = execute_native_with_argv(&dir, manifest.clone(), resume.clone())
                .expect_err("suffix mutation");
            set_test_snapshot_mutation(0);
            assert!(
                error
                    .to_string()
                    .contains("supplied_native_v3.binding_snapshot")
            );
            assert_eq!(day_pair_bytes_for(&dir, 2_026_121_801), before);
            assert!(!manifest.exists());
            fs::write(dir.join("native.run.toml"), original_runfile).expect("restore runfile");
            fs::write(dir.join("supplied.json"), original_supplied).expect("restore supplied");
            execute_native_with_argv(&dir, manifest.clone(), resume)
                .expect("restored suffix retry");
            assert_eq!(day_pair_bytes_for(&dir, 2_026_121_801), before);
            assert!(manifest.exists());
            assert_eq!(test_solver_invocations(), 2);
        }
    }

    #[test]
    fn supplied_native_pointer_and_v3_argument_taxonomy_are_versioned() {
        let pointer = test_dir("v1-v2-pointers");
        fs::write(
            pointer.join("native.run.toml"),
            "[inputs]\nsupplied_native_ground_v1=\"x\"\nsupplied_native_ground_v2=\"x\"\n",
        )
        .expect("runfile");
        let error =
            execute_native(&pointer, pointer.join("final.json")).expect_err("pointer conflict");
        assert!(
            error
                .to_string()
                .contains("supplied_native_v2.both_pointers")
        );
        for argv in [
            vec![
                "--supplied-native-resume".into(),
                "one".into(),
                "--supplied-native-resume".into(),
                "two".into(),
            ],
            vec!["--supplied-native-checkpoint-sha256".into()],
        ] {
            let dir = test_dir("v3-restart-argument");
            write_native_v3_runfile_bytes(&dir, v3_limited_fixture());
            let error = execute_native_with_argv(&dir, dir.join("final.json"), argv)
                .expect_err("V3 argument");
            assert!(
                error
                    .to_string()
                    .contains("supplied_native_v3.restart_argument")
            );
        }
        let sidecar = test_dir("v3-sidecar");
        write_native_v3_runfile_bytes(&sidecar, v3_limited_fixture());
        let mut request = native_request(&sidecar, sidecar.join("final.json"));
        request.legacy_sidecar_discovery = true;
        let error = execute_hillslope_run_with_runtime_policy(
            &request,
            &native_argv(&sidecar),
            HillslopeRuntimeSelectionPolicy::default(),
        )
        .expect_err("V3 sidecar");
        assert!(error.to_string().contains("supplied_native_v3"));
    }

    #[test]
    fn supplied_v3_day_publication_fault_uses_v3_sink_field() {
        let dir = test_dir("v3-sink-taxonomy");
        write_native_v3_runfile_bytes(&dir, v3_limited_fixture());
        set_test_day_publication_failure(Some(DayPublicationFault::ManifestStageWrite));
        let error = execute_native(&dir, dir.join("final.json")).expect_err("V3 day fault");
        set_test_day_publication_failure(None);
        assert!(error.to_string().contains("supplied_native_v3.sink_commit"));
    }

    #[cfg(unix)]
    #[test]
    fn supplied_v3_restart_custody_symlinks_reject_before_successor_mutation() {
        use std::os::unix::fs::symlink;

        const RUN_ID: u64 = 2_026_121_801;
        for extension in [
            "envelope.json",
            "restart.json",
            "sink.stage",
            "manifest.stage",
            "transaction.json",
            "marker.json",
        ] {
            let dir = test_dir(&format!("v3-restart-symlink-{extension}"));
            write_native_v3_runfile_bytes(&dir, v3_limited_fixture());
            let manifest = dir.join("output/final.json");
            let mut stop = native_argv(&dir);
            stop.push("--supplied-native-stop-after-commit".into());
            let stopped = execute_native_with_argv(&dir, manifest.clone(), stop).expect("V3 stop");
            let checkpoint = stopped.optional_outputs[0].clone();
            let digest = super::sha256_file_hex(&checkpoint).expect("V3 checkpoint digest");
            let target = if extension == "restart.json" {
                checkpoint.clone()
            } else {
                checkpoint.with_extension(extension)
            };
            let referent = dir.join(format!("foreign-{extension}"));
            fs::rename(&target, &referent).expect("preserve custody referent");
            symlink(&referent, &target).expect("custody symlink");
            let before = day_pair_bytes_for(&dir, RUN_ID);
            let mut resume = native_argv(&dir);
            resume.extend([
                "--supplied-native-resume".into(),
                checkpoint.display().to_string(),
                "--supplied-native-checkpoint-sha256".into(),
                digest,
            ]);
            assert!(execute_native_with_argv(&dir, manifest.clone(), resume).is_err());
            assert_eq!(day_pair_bytes_for(&dir, RUN_ID), before, "{extension}");
            assert!(!manifest.exists(), "{extension}");
        }
    }

    #[test]
    fn frozen_may_v2_direct_renderer_reader_and_retry_are_exact() {
        const RUN_ID: u64 = 20_240_501;
        let dir = test_dir("frozen-may-v2-direct-reader-retry");
        write_native_v2_runfile_bytes(&dir, frozen_may_v2_fixture());
        let manifest = dir.join("output/final.json");

        execute_native(&dir, manifest.clone()).expect("frozen May Direct run");
        let first_days = day_pair_bytes_for(&dir, RUN_ID);
        assert_eq!(
            first_days.len(),
            2,
            "one rendered daily result and manifest"
        );
        let first_manifest = fs::read(&manifest).expect("rendered final manifest");
        let parsed: serde_json::Value =
            serde_json::from_slice(&first_manifest).expect("publication reader accepts manifest");
        assert!(
            parsed["input_checksums"]
                .as_object()
                .is_some_and(|checksums| {
                    checksums.values().any(|value| {
                        value.as_str()
                            == Some(
                                "9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75",
                            )
                    })
                })
        );
        let daily: serde_json::Value = serde_json::from_slice(
            first_days
                .get("day-1.json")
                .expect("rendered V3 daily document"),
        )
        .expect("publication reader accepts V3 daily document");
        assert_eq!(daily["version"].as_u64(), Some(3));
        assert_eq!(
            daily["cold_snow"]["clocks"].as_array().map_or(0, Vec::len),
            48
        );
        let endpoint_47 = daily["cold_snow"]["clocks"]
            .as_array()
            .expect("V3 clocks")
            .last()
            .expect("V3 terminal clock 47");
        assert_eq!(endpoint_47["kind"].as_str(), Some("phase_v3"));
        assert_eq!(
            endpoint_47["phase"]["identity"]["ordinal"].as_u64(),
            Some(47)
        );
        let receipt = &endpoint_47["phase"]["endpoint_receipt"];
        assert_eq!(
            receipt["mass_kg_m2"].as_f64().map(f64::to_bits),
            Some(0.000_48_f64.to_bits()),
            "Direct keeps the authoritative receipt mass; SWE is only an internal cache"
        );
        assert_eq!(
            receipt["enthalpy_j_m2"].as_f64().map(f64::to_bits),
            Some((-1.465_084_826_560_739_f64).to_bits()),
            "Direct keeps the authoritative receipt enthalpy"
        );

        execute_native(&dir, manifest.clone()).expect("exact frozen May retry");
        assert_eq!(day_pair_bytes_for(&dir, RUN_ID), first_days);
        assert_eq!(
            fs::read(manifest).expect("retried manifest"),
            first_manifest
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)] // Final-only custody mutations are intentionally explicit.
    fn r3_v3_final_manifest_faults_preserve_days_and_install_once_on_retry() {
        const RUN_ID: u64 = 2_026_121_701;
        let uninterrupted = test_dir("r3-v3-final-uninterrupted");
        write_native_v2_runfile(&uninterrupted, &r3_phase_fixture());
        let baseline_manifest = uninterrupted.join("output/final.json");
        reset_actual_solver_entry_counts();
        execute_native(&uninterrupted, baseline_manifest.clone()).expect("uninterrupted R3 V3 run");
        let baseline_entries = actual_entries("v2 baseline");
        assert!(
            baseline_entries.native_ground > 0 && baseline_entries.generic_cold_clock > 0,
            "V2 cold/bare baseline reaches actual entries"
        );
        let expected_days = day_pair_bytes_for(&uninterrupted, RUN_ID);
        let expected_manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(baseline_manifest).expect("baseline final manifest"))
                .expect("baseline final JSON");

        for (label, stage, install) in [("stage", true, false), ("install", false, true)] {
            reset_test_solver_invocations();
            let dir = test_dir(&format!("r3-v3-final-{label}"));
            write_native_v2_runfile(&dir, &r3_phase_fixture());
            let manifest = dir.join("output/final.json");
            reset_actual_solver_entry_counts();
            set_test_final_manifest_failure(stage, install);
            let error = execute_native(&dir, manifest.clone()).expect_err("injected final fault");
            set_test_final_manifest_failure(false, false);
            let fault_entries = actual_entries(&format!("v2 {label} fault baseline"));
            assert!(
                fault_entries.native_ground > 0 && fault_entries.generic_cold_clock > 0,
                "{label} runs the V2 cold/bare baseline before final failure"
            );
            assert!(error.to_string().contains("injected final-manifest"));
            assert_eq!(day_pair_bytes_for(&dir, RUN_ID), expected_days);
            assert!(!manifest.exists());
            let protected = day_pair_bytes_for(&dir, RUN_ID);
            let day_dir = dir.join("native-days/2026121701/lane-000");
            for field in [
                "forcing",
                "cold metadata",
                "radiation carried fraction",
                "radiation effective cosine",
                "radiation shortwave signed zero",
            ] {
                let (sink_path, manifest_path) = if field.starts_with("radiation") {
                    (
                        day_dir.join("day-2.json"),
                        day_dir.join("day-2.manifest.json"),
                    )
                } else {
                    (
                        day_dir.join("day-1.json"),
                        day_dir.join("day-1.manifest.json"),
                    )
                };
                let original_sink = fs::read(&sink_path).expect("daily sink");
                let original_manifest = fs::read(&manifest_path).expect("daily manifest");
                let mut forged: serde_json::Value =
                    serde_json::from_slice(&original_sink).expect("daily JSON");
                if field == "forcing" {
                    assert_eq!(forged["version"].as_u64(), Some(2), "flat V2 day one");
                    assert!(forged["requests"].is_array(), "V2 requests member");
                    assert!(
                        forged["requests"][0]["forcing"]
                            .as_object()
                            .is_some_and(|forcing| {
                                forcing
                                    .get("boundary_temperature_k")
                                    .and_then(serde_json::Value::as_f64)
                                    .is_some()
                            }),
                        "V2 forcing has a real temperature member"
                    );
                    forged["requests"][0]["forcing"]["boundary_temperature_k"] =
                        serde_json::json!(275.0);
                } else if field == "cold metadata" {
                    assert_eq!(forged["version"].as_u64(), Some(2), "flat V2 day one");
                    let clock = forged["cold_snow"]["clocks"]
                        .get_mut(0)
                        .and_then(serde_json::Value::as_object_mut)
                        .expect("V2 clock zero object");
                    assert!(clock.get("phase").is_none(), "V2 clock is not tagged V3");
                    let thermal_interval_id = clock
                        .get("thermal_interval_id")
                        .and_then(serde_json::Value::as_u64)
                        .expect("V2 direct thermal interval ID");
                    assert_eq!(clock.len(), 12, "closed V2 clock shape");
                    clock.insert(
                        "thermal_interval_id".into(),
                        serde_json::json!(thermal_interval_id + 1),
                    );
                } else {
                    assert_eq!(forged["version"].as_u64(), Some(3), "tagged V3 day two");
                    let clock = forged["cold_snow"]["clocks"]
                        .as_array_mut()
                        .filter(|clocks| clocks.len() == 48)
                        .and_then(|clocks| clocks.get_mut(47))
                        .and_then(serde_json::Value::as_object_mut)
                        .expect("V3 terminal clock 47 object");
                    assert_eq!(
                        clock.get("kind").and_then(serde_json::Value::as_str),
                        Some("phase_v3"),
                        "tagged V3 terminal clock"
                    );
                    let radiation = clock
                        .get_mut("phase")
                        .and_then(serde_json::Value::as_object_mut)
                        .and_then(|phase| phase.get_mut("radiation"))
                        .and_then(serde_json::Value::as_object_mut)
                        .expect("V3 terminal radiation object");
                    assert_eq!(radiation.len(), 12, "closed V3 radiation shape");
                    let carried_fraction = radiation
                        .get("carried_fraction")
                        .and_then(serde_json::Value::as_f64)
                        .expect("positive carried fraction");
                    let effective_cosine = radiation
                        .get("effective_cosine")
                        .and_then(serde_json::Value::as_f64)
                        .expect("positive effective cosine");
                    assert_eq!(
                        carried_fraction.to_bits(),
                        0.015_998_634_806_462_315_f64.to_bits()
                    );
                    assert_eq!(
                        effective_cosine.to_bits(),
                        0.137_076_152_153_808_75_f64.to_bits()
                    );
                    let shortwave = radiation
                        .get_mut("clock_sw_w_m2")
                        .and_then(serde_json::Value::as_array_mut)
                        .filter(|values| values.len() == 4)
                        .expect("four clock shortwave values");
                    assert!(
                        shortwave.iter().all(|value| value.as_f64() == Some(0.0)),
                        "darkness has four actual numeric zero shortwave values"
                    );
                    match field {
                        "radiation carried fraction" => {
                            radiation.insert(
                                "carried_fraction".into(),
                                f64::from_bits(carried_fraction.to_bits() + 1).into(),
                            );
                        }
                        "radiation effective cosine" => {
                            radiation.insert(
                                "effective_cosine".into(),
                                f64::from_bits(effective_cosine.to_bits() + 1).into(),
                            );
                        }
                        "radiation shortwave signed zero" => {
                            shortwave[0] = (-0.0_f64).into();
                        }
                        _ => unreachable!("all radiation mutations are named above"),
                    }
                }
                let forged = serde_json::to_vec(&forged).expect("forged daily bytes");
                let old = super::sha256_bytes_hex(&original_sink);
                let new = super::sha256_bytes_hex(&forged);
                let rewritten = String::from_utf8(original_manifest.clone())
                    .expect("manifest UTF-8")
                    .replace(&old, &new)
                    .into_bytes();
                fs::write(&sink_path, &forged).expect("install forged sink");
                fs::write(&manifest_path, &rewritten).expect("install rehashed manifest");
                let forged_pairs = day_pair_bytes_for(&dir, RUN_ID);
                reset_test_solver_invocations();
                reset_actual_solver_entry_counts();
                let error = execute_native(&dir, manifest.clone())
                    .expect_err("rehash preserves grammar but source validation rejects mutation");
                let expected_semantic_error = match field {
                    "forcing" | "cold metadata" => "sink V2 fresh source",
                    "radiation carried fraction" => "sink V2 fresh radiation cover",
                    "radiation effective cosine" | "radiation shortwave signed zero" => {
                        "sink V2 fresh radiation geometry"
                    }
                    _ => unreachable!("all source mutations are named above"),
                };
                assert!(
                    matches!(
                        &error,
                        HillslopeCliError::SuppliedNativeGroundAdmission {
                            source: SuppliedNativeGroundAdmissionError::SinkCommit {
                                field: "supplied_native_v2.sink_commit",
                                detail,
                            },
                        } if detail
                            .as_deref()
                            .is_some_and(|detail| detail.contains(expected_semantic_error))
                    ),
                    "{label} {field} preserves V2 typed source semantics: {error}"
                );
                assert_eq!(
                    test_solver_invocations(),
                    0,
                    "{label} {field} rejects before execution"
                );
                assert_no_actual_entries(&format!("v2 {label} {field} source rejection"));
                assert!(!manifest.exists(), "{label} {field} leaves final absent");
                assert_eq!(
                    day_pair_bytes_for(&dir, RUN_ID),
                    forged_pairs,
                    "{label} {field} rejection does not write the rehashed day pair"
                );
                fs::write(&sink_path, &original_sink).expect("restore sink");
                fs::write(&manifest_path, &original_manifest).expect("restore manifest");
                assert_eq!(
                    day_pair_bytes_for(&dir, RUN_ID),
                    protected,
                    "{label} {field} restore"
                );
            }
            assert!(
                fs::read_dir(manifest.parent().expect("manifest parent"))
                    .expect("manifest directory")
                    .all(|entry| !entry
                        .expect("manifest entry")
                        .file_name()
                        .to_string_lossy()
                        .contains(".native-final-")),
                "{label} leaves no owned final stage"
            );
            let sink_path = day_dir.join("day-1.json");
            let manifest_path = day_dir.join("day-1.manifest.json");
            let original_sink = fs::read(&sink_path).expect("day-one replacement sink");
            let original_manifest = fs::read(&manifest_path).expect("day-one replacement manifest");
            let mut expected_replacement = day_pair_bytes_for(&dir, RUN_ID);
            expected_replacement
                .values_mut()
                .next()
                .expect("first retained V2 output")
                .extend_from_slice(b"\nreplacement-after-complete-set");
            set_test_replace_validated_output_before_final_install(true);
            reset_actual_solver_entry_counts();
            let replacement_error = execute_native(&dir, manifest.clone())
                .expect_err("V2 completed-set replacement must reject");
            set_test_replace_validated_output_before_final_install(false);
            assert_no_actual_entries(&format!("v2 {label} completed-set replacement"));
            assert!(
                !manifest.exists(),
                "{label} replacement leaves final absent"
            );
            assert_eq!(
                day_pair_bytes_for(&dir, RUN_ID),
                expected_replacement,
                "{label} rejection preserves exactly the hook's first retained-path replacement"
            );
            assert!(replacement_error.to_string().contains("completed_set"));
            fs::write(&sink_path, &original_sink).expect("restore replacement sink");
            fs::write(&manifest_path, &original_manifest).expect("restore replacement manifest");
            reset_actual_solver_entry_counts();
            execute_native(&dir, manifest.clone()).expect("single final retry");
            assert_eq!(
                test_solver_invocations(),
                0,
                "{label}: ordinary final-only retry must not replay committed days"
            );
            assert_no_actual_entries(&format!("v2 {label} ordinary final retry"));
            let bytes = fs::read(&manifest).expect("retried final manifest");
            let semantic: serde_json::Value = serde_json::from_slice(&bytes).expect("final JSON");
            for field in ["schema", "engine", "source_commit", "binary_sha256"] {
                assert_eq!(semantic[field], expected_manifest[field], "{label} {field}");
            }
            for field in ["input_checksums", "output_checksums"] {
                let checksums = |manifest: &serde_json::Value| {
                    let mut values = manifest[field]
                        .as_object()
                        .expect("checksum object")
                        .values()
                        .cloned()
                        .collect::<Vec<_>>();
                    values.sort_by(|left, right| left.as_str().cmp(&right.as_str()));
                    values
                };
                assert_eq!(
                    checksums(&semantic),
                    checksums(&expected_manifest),
                    "{label} {field}"
                );
            }
            reset_actual_solver_entry_counts();
            execute_native(&dir, manifest.clone()).expect("exact final retry");
            assert_no_actual_entries(&format!("v2 {label} repeat final retry"));
            assert_eq!(
                fs::read(&manifest).expect("final bytes"),
                bytes,
                "{label} no rewrite"
            );
            assert_eq!(day_pair_bytes_for(&dir, RUN_ID), expected_days);
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)] // Each ordinary recovery boundary retains its own byte custody assertion.
    fn supplied_v3_ordinary_final_retry_rejects_downgrade_and_replacement_without_entries() {
        const RUN_ID: u64 = 2_026_121_801;
        let uninterrupted = test_dir("v3-ordinary-final-uninterrupted");
        write_native_v3_runfile_bytes(&uninterrupted, v3_limited_fixture());
        let baseline_manifest = uninterrupted.join("output/final.json");
        reset_actual_solver_entry_counts();
        execute_native(&uninterrupted, baseline_manifest).expect("uninterrupted V3 run");
        let baseline_entries = actual_entries("v3 baseline");
        assert!(
            baseline_entries.native_ground > 0 && baseline_entries.hourly_soil_transport > 0,
            "vegetated V3 bare/transport baseline reaches actual entries"
        );
        let expected_days = day_pair_bytes_for(&uninterrupted, RUN_ID);

        for (label, stage, install) in [("stage", true, false), ("install", false, true)] {
            let dir = test_dir(&format!("v3-ordinary-final-{label}"));
            write_native_v3_runfile_bytes(&dir, v3_limited_fixture());
            let manifest = dir.join("output/final.json");
            reset_actual_solver_entry_counts();
            set_test_final_manifest_failure(stage, install);
            let error =
                execute_native(&dir, manifest.clone()).expect_err("injected V3 final fault");
            set_test_final_manifest_failure(false, false);
            assert!(error.to_string().contains("injected final-manifest"));
            let fault_entries = actual_entries(&format!("v3 {label} fault baseline"));
            assert!(
                fault_entries.native_ground > 0 && fault_entries.hourly_soil_transport > 0,
                "{label} runs the V3 baseline before final failure"
            );
            assert_eq!(day_pair_bytes_for(&dir, RUN_ID), expected_days);
            assert!(!manifest.exists());

            let day_dir = dir.join("native-days/2026121801/lane-000");
            let sink_path = day_dir.join("day-1.json");
            let day_manifest_path = day_dir.join("day-1.manifest.json");
            let original_sink = fs::read(&sink_path).expect("V3 day-one sink");
            let original_manifest = fs::read(&day_manifest_path).expect("V3 day-one manifest");
            let mut downgraded: serde_json::Value =
                serde_json::from_slice(&original_sink).expect("V6 daily JSON");
            let object = downgraded.as_object_mut().expect("V6 daily object");
            assert!(object.remove("hydraulic_witness").is_some(), "V6 witness");
            object.insert("version".into(), serde_json::json!(5));
            let downgraded = serde_json::to_vec(&downgraded).expect("closed V5 downgrade");
            let rewritten = String::from_utf8(original_manifest.clone())
                .expect("V3 day manifest UTF-8")
                .replace(
                    &super::sha256_bytes_hex(&original_sink),
                    &super::sha256_bytes_hex(&downgraded),
                )
                .into_bytes();
            fs::write(&sink_path, &downgraded).expect("install downgraded V5 sink");
            fs::write(&day_manifest_path, &rewritten).expect("install rehashed V3 manifest");
            let downgraded_pairs = day_pair_bytes_for(&dir, RUN_ID);
            reset_actual_solver_entry_counts();
            let downgrade_error = execute_native(&dir, manifest.clone())
                .expect_err("ordinary V3 rejects complete-set V6 downgrade");
            assert!(
                downgrade_error
                    .to_string()
                    .contains("supplied_native_v3.restart_daily"),
                "downgrade reaches V6 source binding: {downgrade_error}"
            );
            assert_no_actual_entries(&format!("v3 {label} V6 downgrade"));
            assert!(!manifest.exists(), "{label} downgrade leaves final absent");
            assert_eq!(
                fs::read(&sink_path).expect("preserved downgrade"),
                downgraded
            );
            assert_eq!(
                day_pair_bytes_for(&dir, RUN_ID),
                downgraded_pairs,
                "{label} downgrade rejection does not write the rehashed V3 day pair"
            );
            fs::write(&sink_path, &original_sink).expect("restore V6 sink");
            fs::write(&day_manifest_path, &original_manifest).expect("restore V3 manifest");

            let mut expected_replacement = day_pair_bytes_for(&dir, RUN_ID);
            expected_replacement
                .values_mut()
                .next()
                .expect("first retained V3 output")
                .extend_from_slice(b"\nreplacement-after-complete-set");
            set_test_replace_validated_output_before_final_install(true);
            reset_actual_solver_entry_counts();
            let replacement_error = execute_native(&dir, manifest.clone())
                .expect_err("ordinary V3 rejects completed-set replacement");
            set_test_replace_validated_output_before_final_install(false);
            assert_no_actual_entries(&format!("v3 {label} completed-set replacement"));
            assert!(
                !manifest.exists(),
                "{label} replacement leaves final absent"
            );
            assert!(
                day_pair_bytes_for(&dir, RUN_ID) == expected_replacement,
                "{label} rejection preserves exactly the hook's first retained-path replacement"
            );
            assert!(replacement_error.to_string().contains("completed_set"));
            fs::write(&sink_path, &original_sink).expect("restore replacement sink");

            reset_actual_solver_entry_counts();
            execute_native(&dir, manifest.clone()).expect("ordinary V3 final retry");
            assert_no_actual_entries(&format!("v3 {label} ordinary final retry"));
            assert_eq!(day_pair_bytes_for(&dir, RUN_ID), expected_days);
            let final_bytes = fs::read(&manifest).expect("V3 final bytes");
            reset_actual_solver_entry_counts();
            execute_native(&dir, manifest.clone()).expect("repeat ordinary V3 final retry");
            assert_no_actual_entries(&format!("v3 {label} repeat final retry"));
            assert_eq!(
                fs::read(&manifest).expect("stable V3 final bytes"),
                final_bytes
            );
        }
    }

    #[test]
    fn supplied_v3_ordinary_final_process_loss_child() {
        let Ok(dir) = std::env::var("OPENWEPP_TEST_SUPPLIED_FINAL_CHILD_DIR") else {
            return;
        };
        reset_actual_solver_entry_counts();
        execute_native(
            &PathBuf::from(dir),
            PathBuf::from(
                std::env::var("OPENWEPP_TEST_SUPPLIED_FINAL_CHILD_MANIFEST")
                    .expect("child manifest"),
            ),
        )
        .expect("ordinary final child execution");
        let counts = actual_entries("ordinary final child retry");
        eprintln!(
            "{}",
            serde_json::json!({
                "ordinary_final_retry": true,
                "native_ground": counts.native_ground,
                "generic_cold_clock": counts.generic_cold_clock,
                "hourly_soil_transport": counts.hourly_soil_transport,
            })
        );
    }

    #[test]
    fn supplied_v3_ordinary_final_process_loss_recovers_in_fresh_plain_process() {
        const RUN_ID: u64 = 2_026_121_801;
        let dir = test_dir("v3-ordinary-final-process-loss");
        write_native_v3_runfile_bytes(&dir, v3_limited_fixture());
        let manifest = dir.join("output/final.json");
        let child_name = "hillslope::supplied_native_runfile::tests::supplied_v3_ordinary_final_process_loss_child";
        let aborted = Command::new(std::env::current_exe().expect("test executable"))
            .args(["--exact", child_name, "--nocapture"])
            .env("OPENWEPP_TEST_SUPPLIED_FINAL_CHILD_DIR", &dir)
            .env(
                "OPENWEPP_TEST_SUPPLIED_FINAL_CHILD_MANIFEST",
                manifest.display().to_string(),
            )
            .env("OPENWEPP_TEST_SUPPLIED_FINAL_ABORT", "1")
            .output()
            .expect("spawn ordinary final abort child");
        assert!(
            !aborted.status.success(),
            "child loses process after all daily commits"
        );
        let abort_receipt = String::from_utf8(aborted.stderr)
            .expect("abort receipt stderr")
            .lines()
            .find_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .expect("ordinary final abort receipt");
        eprintln!("V3 ordinary-final abort receipt: {abort_receipt}");
        assert!(abort_receipt["native_ground"].as_u64().unwrap_or(0) > 0);
        assert!(abort_receipt["hourly_soil_transport"].as_u64().unwrap_or(0) > 0);
        let committed = day_pair_bytes_for(&dir, RUN_ID);
        assert_eq!(committed.len(), 4, "all daily pairs survive process loss");
        assert!(!manifest.exists(), "no final manifest before fresh retry");

        let retry = Command::new(std::env::current_exe().expect("test executable"))
            .args(["--exact", child_name, "--nocapture"])
            .env("OPENWEPP_TEST_SUPPLIED_FINAL_CHILD_DIR", &dir)
            .env(
                "OPENWEPP_TEST_SUPPLIED_FINAL_CHILD_MANIFEST",
                manifest.display().to_string(),
            )
            .output()
            .expect("spawn plain ordinary final retry child");
        assert!(retry.status.success(), "fresh plain retry succeeds");
        let retry_receipt = String::from_utf8(retry.stderr)
            .expect("retry receipt stderr")
            .lines()
            .find_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .expect("ordinary final retry receipt");
        eprintln!("V3 ordinary-final retry receipt: {retry_receipt}");
        assert_eq!(retry_receipt["native_ground"], 0);
        assert_eq!(retry_receipt["generic_cold_clock"], 0);
        assert_eq!(retry_receipt["hourly_soil_transport"], 0);
        assert_eq!(day_pair_bytes_for(&dir, RUN_ID), committed);
        let final_bytes = fs::read(&manifest).expect("single final manifest");
        execute_native(&dir, manifest.clone()).expect("repeat ordinary final retry");
        assert_eq!(
            fs::read(&manifest).expect("stable final bytes"),
            final_bytes
        );
    }

    #[test]
    fn supplied_v2_ordinary_final_process_loss_recovers_in_fresh_plain_process() {
        const RUN_ID: u64 = 2_026_121_701;
        let dir = test_dir("v2-ordinary-final-process-loss");
        write_native_v2_runfile(&dir, &r3_phase_fixture());
        let manifest = dir.join("output/final.json");
        let child_name = "hillslope::supplied_native_runfile::tests::supplied_v3_ordinary_final_process_loss_child";
        let aborted = Command::new(std::env::current_exe().expect("test executable"))
            .args(["--exact", child_name, "--nocapture"])
            .env("OPENWEPP_TEST_SUPPLIED_FINAL_CHILD_DIR", &dir)
            .env(
                "OPENWEPP_TEST_SUPPLIED_FINAL_CHILD_MANIFEST",
                manifest.display().to_string(),
            )
            .env("OPENWEPP_TEST_SUPPLIED_FINAL_ABORT", "1")
            .output()
            .expect("spawn V2 ordinary final abort child");
        assert!(
            !aborted.status.success(),
            "V2 child loses process after daily commits"
        );
        let abort_receipt = String::from_utf8(aborted.stderr)
            .expect("V2 abort receipt stderr")
            .lines()
            .find_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .expect("V2 ordinary final abort receipt");
        eprintln!("V2 ordinary-final abort receipt: {abort_receipt}");
        assert!(abort_receipt["native_ground"].as_u64().unwrap_or(0) > 0);
        assert!(abort_receipt["generic_cold_clock"].as_u64().unwrap_or(0) > 0);
        let committed = day_pair_bytes_for(&dir, RUN_ID);
        assert_eq!(
            committed.len(),
            4,
            "all V2 daily pairs survive process loss"
        );
        assert!(
            !manifest.exists(),
            "no V2 final manifest before fresh retry"
        );

        let retry = Command::new(std::env::current_exe().expect("test executable"))
            .args(["--exact", child_name, "--nocapture"])
            .env("OPENWEPP_TEST_SUPPLIED_FINAL_CHILD_DIR", &dir)
            .env(
                "OPENWEPP_TEST_SUPPLIED_FINAL_CHILD_MANIFEST",
                manifest.display().to_string(),
            )
            .output()
            .expect("spawn plain V2 ordinary final retry child");
        assert!(retry.status.success(), "fresh plain V2 retry succeeds");
        let retry_receipt = String::from_utf8(retry.stderr)
            .expect("V2 retry receipt stderr")
            .lines()
            .find_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .expect("V2 ordinary final retry receipt");
        eprintln!("V2 ordinary-final retry receipt: {retry_receipt}");
        assert_eq!(retry_receipt["native_ground"], 0);
        assert_eq!(retry_receipt["generic_cold_clock"], 0);
        assert_eq!(retry_receipt["hourly_soil_transport"], 0);
        assert_eq!(day_pair_bytes_for(&dir, RUN_ID), committed);
        let final_bytes = fs::read(&manifest).expect("single V2 final manifest");
        execute_native(&dir, manifest.clone()).expect("repeat ordinary V2 final retry");
        assert_eq!(
            fs::read(&manifest).expect("stable V2 final bytes"),
            final_bytes
        );
    }

    #[cfg(unix)]
    #[test]
    fn completed_public_set_scanner_rejects_orphans_gaps_foreign_and_symlink_paths() {
        use std::os::unix::fs::symlink;

        let cases = [
            super::SuppliedRestartProtocol::V2,
            super::SuppliedRestartProtocol::V3,
        ];
        for protocol in cases {
            for (label, files) in [
                ("orphan", vec!["day-1.json"]),
                (
                    "gap",
                    vec![
                        "day-1.json",
                        "day-1.manifest.json",
                        "day-3.json",
                        "day-3.manifest.json",
                    ],
                ),
                (
                    "foreign",
                    vec!["day-1.json", "day-1.manifest.json", "foreign.json"],
                ),
            ] {
                let dir = test_dir(&format!("completed-set-{label}-{:?}", protocol.sink_wire()));
                fs::create_dir_all(&dir).expect("scanner directory");
                for name in files {
                    fs::write(dir.join(name), b"pair").expect("scanner fixture");
                }
                assert!(
                    super::scan_completed_public_days(
                        protocol,
                        &dir,
                        &[1_u64, 2],
                        false,
                        |id| *id,
                        |_, _, _| Ok(())
                    )
                    .is_err(),
                    "{label}"
                );
            }
            let target = test_dir(&format!("completed-set-target-{:?}", protocol.sink_wire()));
            fs::create_dir_all(&target).expect("target directory");
            fs::write(target.join("day-1.json"), b"pair").expect("target fixture");
            let linked = test_dir(&format!("completed-set-link-{:?}", protocol.sink_wire()));
            fs::remove_dir_all(&linked).expect("remove link placeholder");
            symlink(&target, &linked).expect("directory symlink");
            assert!(
                super::scan_completed_public_days(
                    protocol,
                    &linked,
                    &[1_u64],
                    false,
                    |id| *id,
                    |_, _, _| Ok(())
                )
                .is_err(),
                "directory symlink"
            );
            let file = test_dir(&format!("completed-set-file-{:?}", protocol.sink_wire()));
            fs::create_dir_all(&file).expect("file directory");
            let referent = file.join("referent");
            fs::write(&referent, b"pair").expect("referent");
            symlink(&referent, file.join("day-1.json")).expect("file symlink");
            fs::write(file.join("day-1.manifest.json"), b"pair").expect("manifest");
            assert!(
                super::scan_completed_public_days(
                    protocol,
                    &file,
                    &[1_u64],
                    false,
                    |id| *id,
                    |_, _, _| Ok(())
                )
                .is_err(),
                "file symlink"
            );
        }
    }

    #[test]
    fn completed_public_set_recheck_rejects_replacement_after_validation() {
        for protocol in [
            super::SuppliedRestartProtocol::V2,
            super::SuppliedRestartProtocol::V3,
        ] {
            let dir = test_dir(&format!("completed-set-recheck-{}", protocol.sink_wire()));
            fs::create_dir_all(&dir).expect("scanner directory");
            let sink = dir.join("day-1.json");
            let manifest = dir.join("day-1.manifest.json");
            fs::write(&sink, b"sink").expect("sink");
            fs::write(&manifest, b"manifest").expect("manifest");
            let super::PublicDaySet::ValidComplete(outputs) = super::scan_completed_public_days(
                protocol,
                &dir,
                &[1_u64],
                false,
                |id| *id,
                |_, _, _| Ok(()),
            )
            .expect("complete set") else {
                panic!("complete set retained");
            };
            fs::write(&sink, b"replacement").expect("replace sink after scan");
            assert!(
                super::recheck_validated_public_outputs(&outputs, protocol.public_set()).is_err(),
                "{} replacement must not reach final install",
                protocol.sink_wire()
            );
            fs::write(&sink, b"sink").expect("restore sink");
            fs::write(dir.join("late-foreign.json"), b"foreign").expect("late foreign entry");
            assert!(
                super::recheck_validated_public_outputs(&outputs, protocol.public_set()).is_err(),
                "{} late foreign entry must not reach final install",
                protocol.sink_wire()
            );
            fs::write(dir.join("foreign.restart.json"), b"foreign").expect("foreign restart");
            assert!(
                super::recheck_validated_public_outputs(&outputs, protocol.public_set()).is_err(),
                "{} late foreign restart entry must not reach final install",
                protocol.sink_wire()
            );
        }
    }

    #[test]
    fn supplied_v2_checkpoint_resume_final_faults_retry_once_then_reject_completed_replay() {
        const RUN_ID: u64 = 2_026_121_701;
        for (label, stage, install) in [("stage", true, false), ("install", false, true)] {
            let dir = test_dir(&format!("restart-final-{label}"));
            write_native_v2_runfile(&dir, &r3_phase_fixture());
            let manifest = dir.join("output/final.json");
            let mut stop = native_argv(&dir);
            stop.push("--supplied-native-stop-after-commit".into());
            let stopped = execute_native_with_argv(&dir, manifest.clone(), stop).expect("stop");
            let checkpoint = stopped
                .optional_outputs
                .iter()
                .find(|path| path.to_string_lossy().ends_with(".restart.json"))
                .cloned()
                .expect("checkpoint");
            let digest = super::sha256_file_hex(&checkpoint).expect("checkpoint digest");
            let mut resume = native_argv(&dir);
            resume.extend([
                "--supplied-native-resume".into(),
                checkpoint.display().to_string(),
                "--supplied-native-checkpoint-sha256".into(),
                digest.clone(),
            ]);
            set_test_final_manifest_failure(stage, install);
            let error = execute_native_with_argv(&dir, manifest.clone(), resume.clone())
                .expect_err("resumed final fault");
            set_test_final_manifest_failure(false, false);
            assert!(
                error.to_string().contains("injected final-manifest"),
                "{label}"
            );
            let after_failure = day_pair_bytes_for(&dir, RUN_ID);
            assert!(
                after_failure.contains_key("day-1.json")
                    && after_failure.contains_key("day-2.json")
            );
            assert!(!manifest.exists(), "{label} no final manifest");
            execute_native_with_argv(&dir, manifest.clone(), resume.clone()).expect("one retry");
            let final_bytes = fs::read(&manifest).expect("final manifest");
            assert_eq!(
                day_pair_bytes_for(&dir, RUN_ID),
                after_failure,
                "{label} exact daily retry"
            );
            let replay = execute_native_with_argv(&dir, manifest.clone(), resume)
                .expect_err("completed restart replay");
            assert_eq!(replay.code(), "CLIHILL-E-020", "{label}");
            assert_eq!(fs::read(&manifest).expect("final preserved"), final_bytes);
        }
    }

    #[test]
    fn authentic_r8_v4_a_restore_executes_only_successors() {
        let dir = copied_r8_fixture("r8-authentic-v4-a", R8_CHAIN_A);
        let checkpoint = r8_checkpoint(&dir, 2);
        let prefix = day_pair_bytes_for(&dir, 20_240_501);
        assert!(prefix.contains_key("day-1.json"));
        assert!(prefix.contains_key("day-2.json"));
        let manifest = dir.join("output/final.json");
        execute_native_with_argv(
            &dir,
            manifest.clone(),
            r8_resume_argv(&dir, &checkpoint, false),
        )
        .expect("authentic V4 A fresh-process restore");
        let completed = day_pair_bytes_for(&dir, 20_240_501);
        for (name, bytes) in prefix {
            assert_eq!(
                completed.get(&name),
                Some(&bytes),
                "A prefix is not reexecuted: {name}"
            );
        }
        assert!(completed.contains_key("day-3.json"));
        assert!(completed.contains_key("day-4.json"));
        assert!(
            manifest.is_file(),
            "successor completion publishes final manifest"
        );
    }

    #[test]
    fn authentic_r8_v4_a_semantic_metadata_poisons_reach_direct_before_mutation() {
        for (label, mutate) in [
            (
                "basis",
                Box::new(|checkpoint: &mut serde_json::Value| {
                    checkpoint["v4_basis"]["id"] = serde_json::json!("foreign-basis");
                }) as Box<dyn Fn(&mut serde_json::Value)>,
            ),
            (
                "event-ids",
                Box::new(|checkpoint: &mut serde_json::Value| {
                    checkpoint["event_clock_ids"] = serde_json::json!([]);
                }),
            ),
            (
                "cursor",
                Box::new(|checkpoint: &mut serde_json::Value| {
                    checkpoint["clock_cursor"] = serde_json::json!(95_u64);
                }),
            ),
            (
                "duplicated-event-id",
                Box::new(|checkpoint: &mut serde_json::Value| {
                    let id = checkpoint["event_clock_ids"][0].clone();
                    checkpoint["event_clock_ids"] = serde_json::json!([id.clone(), id]);
                }),
            ),
            (
                "historical-snow",
                Box::new(|checkpoint: &mut serde_json::Value| {
                    checkpoint["common_node"]["snow_ice_kg_m2"] = serde_json::json!(0.001);
                }),
            ),
            (
                "historical-common-enthalpy",
                Box::new(|checkpoint: &mut serde_json::Value| {
                    checkpoint["common_node"]["enthalpy_j_m2"] = serde_json::json!(54_506.0);
                }),
            ),
            (
                "historical-common-litter",
                Box::new(|checkpoint: &mut serde_json::Value| {
                    checkpoint["common_node"]["litter_total_kg_m2"] = serde_json::json!(0.2);
                }),
            ),
        ] {
            let dir = copied_r8_fixture(&format!("r8-v4-poison-{label}"), R8_CHAIN_A);
            let checkpoint = rebind_r8_checkpoint(&dir, 2, |checkpoint| mutate(checkpoint));
            assert_r8_atomic_direct_rejection(
                &dir,
                &checkpoint,
                "supplied_native_v2.checkpoint.v4_custody",
                false,
            );
        }
    }

    #[test]
    fn authentic_r8_v4_a_v1_downgrade_is_rejected_after_canonical_rebinding() {
        let dir = copied_r8_fixture("r8-v4-downgrade", R8_CHAIN_A);
        let source = String::from_utf8(fs::read(r8_checkpoint(&dir, 2)).expect("checkpoint"))
            .expect("checkpoint UTF-8");
        let (v1, _) = source
            .split_once(",\"v4_basis\":")
            .expect("V4 wrapper metadata suffix");
        let v1 = v1.replacen("\"version\":2", "\"version\":1", 1) + "}";
        let checkpoint = rebind_r8_checkpoint_bytes(&dir, 2, v1.as_bytes());
        assert_r8_atomic_direct_rejection(
            &dir,
            &checkpoint,
            "supplied_native_v2.checkpoint.v4_version",
            false,
        );
    }

    #[test]
    fn authentic_r8_v4_a_unknown_version_and_incomplete_v2_are_typed_and_atomic() {
        let unknown_dir = copied_r8_fixture("r8-v4-unknown-version", R8_CHAIN_A);
        let unknown_source =
            String::from_utf8(fs::read(r8_checkpoint(&unknown_dir, 2)).expect("checkpoint"))
                .expect("checkpoint UTF-8");
        let unknown = unknown_source.replacen("\"version\":2", "\"version\":4", 1);
        let unknown_checkpoint = rebind_r8_checkpoint_bytes(&unknown_dir, 2, unknown.as_bytes());
        assert_r8_atomic_direct_rejection(
            &unknown_dir,
            &unknown_checkpoint,
            "supplied_native_v2.checkpoint.version",
            false,
        );

        // Wrapper V3 is recognized by R58, but an old V2 body cannot masquerade
        // as V3 without the required authenticated litter-phase fields.
        let incomplete_v3_dir = copied_r8_fixture("r8-v4-incomplete-v3", R8_CHAIN_A);
        let incomplete_v3_source =
            String::from_utf8(fs::read(r8_checkpoint(&incomplete_v3_dir, 2)).expect("checkpoint"))
                .expect("checkpoint UTF-8");
        let incomplete_v3 = incomplete_v3_source.replacen("\"version\":2", "\"version\":3", 1);
        let incomplete_v3_checkpoint =
            rebind_r8_checkpoint_bytes(&incomplete_v3_dir, 2, incomplete_v3.as_bytes());
        assert_r8_atomic_direct_rejection(
            &incomplete_v3_dir,
            &incomplete_v3_checkpoint,
            "supplied_native_v2.checkpoint.deserialize",
            false,
        );

        let malformed_dir = copied_r8_fixture("r8-v4-unknown-malformed-body", R8_CHAIN_A);
        let mut malformed: serde_json::Value = serde_json::from_slice(
            &fs::read(r8_checkpoint(&malformed_dir, 2)).expect("checkpoint"),
        )
        .expect("checkpoint JSON");
        malformed["version"] = serde_json::json!(4);
        malformed["consumer_checkpoint"] = serde_json::json!([]);
        let malformed_checkpoint = rebind_r8_checkpoint_bytes(
            &malformed_dir,
            2,
            &serde_json::to_vec(&malformed).expect("malformed unsupported wrapper"),
        );
        assert_r8_atomic_direct_rejection(
            &malformed_dir,
            &malformed_checkpoint,
            "supplied_native_v2.checkpoint.version",
            false,
        );

        let missing_dir = copied_r8_fixture("r8-v4-missing-cursor", R8_CHAIN_A);
        let missing_source =
            String::from_utf8(fs::read(r8_checkpoint(&missing_dir, 2)).expect("checkpoint"))
                .expect("checkpoint UTF-8");
        let missing = missing_source.replacen(",\"clock_cursor\":96", "", 1);
        let missing_checkpoint = rebind_r8_checkpoint_bytes(&missing_dir, 2, missing.as_bytes());
        assert_r8_atomic_direct_rejection(
            &missing_dir,
            &missing_checkpoint,
            "supplied_native_v2.checkpoint.deserialize",
            false,
        );

        let unknown_field_dir = copied_r8_fixture("r8-v4-unknown-field", R8_CHAIN_A);
        let unknown_field_source =
            String::from_utf8(fs::read(r8_checkpoint(&unknown_field_dir, 2)).expect("checkpoint"))
                .expect("checkpoint UTF-8");
        let unknown_field = unknown_field_source
            .strip_suffix('}')
            .expect("top-level checkpoint close")
            .to_owned()
            + ",\"unrecognized_sc49_field\":0}";
        let unknown_field_checkpoint =
            rebind_r8_checkpoint_bytes(&unknown_field_dir, 2, unknown_field.as_bytes());
        assert_r8_atomic_direct_rejection(
            &unknown_field_dir,
            &unknown_field_checkpoint,
            "supplied_native_v2.checkpoint.deserialize",
            false,
        );
    }

    #[test]
    fn authentic_r8_v4_a_terminal_state_and_final_only_poison_precedence_are_atomic() {
        let terminal_dir = copied_r8_fixture("r8-v4-terminal", R8_CHAIN_A);
        let source = r8_checkpoint(&terminal_dir, 2);
        let source = String::from_utf8(fs::read(source).expect("captured checkpoint bytes"))
            .expect("checkpoint UTF-8");
        let encoded = |value: &str| {
            value
                .bytes()
                .map(|byte| byte.to_string())
                .collect::<Vec<_>>()
                .join(",")
        };
        let poisoned = source.replacen(
            &encoded("82437.94289255988"),
            &encoded("82437.94289255989"),
            1,
        );
        assert_ne!(poisoned, source, "terminal-state token exists exactly once");
        let terminal_checkpoint = rebind_r8_checkpoint_bytes(&terminal_dir, 2, poisoned.as_bytes());
        assert_r8_atomic_direct_rejection(
            &terminal_dir,
            &terminal_checkpoint,
            "supplied_native_v2.checkpoint.v4_terminal",
            false,
        );

        let cover_dir = copied_r8_fixture("r8-v4-terminal-cover", R8_CHAIN_A);
        let cover_source = r8_checkpoint(&cover_dir, 2);
        let cover_source = String::from_utf8(fs::read(cover_source).expect("checkpoint bytes"))
            .expect("checkpoint UTF-8");
        let cover_poison = replace_consumer_checkpoint_token(
            &cover_source,
            "\"fraction\":0.0,\"history_kg_m2\":0.0",
            "\"fraction\":0.1,\"history_kg_m2\":0.0",
        );
        let cover_checkpoint = rebind_r8_checkpoint_bytes(&cover_dir, 2, cover_poison.as_bytes());
        assert_r8_atomic_direct_rejection(
            &cover_dir,
            &cover_checkpoint,
            "supplied_native_v2.checkpoint.v4_terminal",
            false,
        );

        let final_dir = copied_r8_fixture("r8-v4-final-precedence", R8_THREE_DAY_A);
        let final_checkpoint = rebind_r8_checkpoint(&final_dir, 2, |checkpoint| {
            checkpoint["v4_basis"]["id"] = serde_json::json!("foreign-basis");
        });
        assert_r8_atomic_direct_rejection(
            &final_dir,
            &final_checkpoint,
            "supplied_native_v2.checkpoint.v4_custody",
            true,
        );
    }

    #[test]
    fn authentic_r8_v4_terminal_snow_witness_and_final_only_poison_precedence() {
        let valid_dir = copied_r8_fixture("r8-v4-terminal-snow", R8_TERMINAL_SNOW_A);
        let checkpoint = r8_checkpoint(&valid_dir, 2);
        let before = day_pair_bytes_for(&valid_dir, 20_240_501);
        let final_only = execute_native_with_argv(
            &valid_dir,
            valid_dir.join("output/final.json"),
            r8_resume_argv(&valid_dir, &checkpoint, true),
        )
        .expect_err("authenticated present-snow checkpoint has only the final day left");
        assert!(matches!(
            final_only,
            HillslopeCliError::SuppliedNativeGroundAdmission {
                source: SuppliedNativeGroundAdmissionError::Schema {
                    field: "supplied_native_v2.restart_final_stop"
                }
            }
        ));
        assert_eq!(day_pair_bytes_for(&valid_dir, 20_240_501), before);

        let poison_dir = copied_r8_fixture("r8-v4-terminal-snow-poison", R8_TERMINAL_SNOW_A);
        let source =
            String::from_utf8(fs::read(r8_checkpoint(&poison_dir, 2)).expect("checkpoint"))
                .expect("checkpoint UTF-8");
        let poison = replace_consumer_checkpoint_token(
            &source,
            "\"upper_mass_kg_m2\":1.0",
            "\"upper_mass_kg_m2\":1.1",
        );
        let checkpoint = rebind_r8_checkpoint_bytes(&poison_dir, 2, poison.as_bytes());
        let poison_before = day_pair_bytes_for(&poison_dir, 20_240_501);
        let poison_error = execute_native_with_argv(
            &poison_dir,
            poison_dir.join("output/final.json"),
            r8_resume_argv(&poison_dir, &checkpoint, true),
        );
        assert!(matches!(
            poison_error,
            Err(HillslopeCliError::SuppliedNativeGroundDirectRuntime {
                source: openwepp_hillslope_orchestrator::DirectRuntimeError::NativeGroundAdmission(
                    openwepp_hillslope_orchestrator::NativeGroundError::Invalid(
                        "occupied snow checkpoint material"
                    )
                )
            })
        ));
        assert_eq!(day_pair_bytes_for(&poison_dir, 20_240_501), poison_before);
    }

    #[test]
    fn authentic_r8_v4_a_staged_and_committed_recovery_resume_once() {
        for (label, remove_marker) in [("committed", false), ("staged", true)] {
            let dir = copied_r8_fixture(&format!("r8-v4-{label}-recovery"), R8_CHAIN_A);
            let checkpoint = r8_checkpoint(&dir, 2);
            let prefix = day_pair_bytes_for(&dir, 20_240_501);
            if remove_marker {
                fs::remove_file(checkpoint.with_extension("marker.json"))
                    .expect("remove marker to exercise staged recovery");
            }
            let report = execute_native_with_argv(
                &dir,
                dir.join("output/final.json"),
                r8_resume_argv(&dir, &checkpoint, true),
            )
            .expect("authenticated recovery executes exactly successor B");
            assert!(
                report
                    .optional_outputs
                    .iter()
                    .any(|path| path.to_string_lossy().ends_with("day-3.restart.json")),
                "{label} emits only the successor checkpoint"
            );
            let after = day_pair_bytes_for(&dir, 20_240_501);
            for (name, bytes) in prefix {
                assert_eq!(after.get(&name), Some(&bytes), "{label} retains A {name}");
            }
            assert!(after.contains_key("day-3.json"), "{label} executes B");
            assert!(!after.contains_key("day-4.json"), "{label} stops before C");
        }
    }

    #[test]
    fn authentic_r8_v4_a_successor_late_publication_retry_never_replays_a() {
        let dir = copied_r8_fixture("r8-v4-successor-final-retry", R8_CHAIN_A);
        let a = r8_checkpoint(&dir, 2);
        let a_prefix = day_pair_bytes_for(&dir, 20_240_501);
        let b_report = execute_native_with_argv(
            &dir,
            dir.join("output/final.json"),
            r8_resume_argv(&dir, &a, true),
        )
        .expect("A resumes to one committed successor B");
        let b = b_report
            .optional_outputs
            .iter()
            .find(|path| path.to_string_lossy().ends_with("day-3.restart.json"))
            .cloned()
            .expect("successor B checkpoint");
        let before_final = day_pair_bytes_for(&dir, 20_240_501);
        set_test_final_manifest_failure(true, false);
        let final_manifest = dir.join("output/final.json");
        let error = execute_native_with_argv(
            &dir,
            final_manifest.clone(),
            r8_resume_argv(&dir, &b, false),
        )
        .expect_err("late final publication fault");
        set_test_final_manifest_failure(false, false);
        assert!(error.to_string().contains("injected final-manifest"));
        let after_fault = day_pair_bytes_for(&dir, 20_240_501);
        for (name, bytes) in &a_prefix {
            assert_eq!(
                after_fault.get(name),
                Some(bytes),
                "A remains immutable: {name}"
            );
        }
        assert!(
            after_fault.contains_key("day-4.json"),
            "C committed before late fault"
        );
        assert!(
            !final_manifest.exists(),
            "late fault leaves no final manifest"
        );
        execute_native_with_argv(
            &dir,
            final_manifest.clone(),
            r8_resume_argv(&dir, &b, false),
        )
        .expect("one authenticated retry after late final fault");
        assert_eq!(day_pair_bytes_for(&dir, 20_240_501), after_fault);
        assert!(final_manifest.is_file());
        for (name, bytes) in a_prefix {
            assert_eq!(
                day_pair_bytes_for(&dir, 20_240_501).get(&name),
                Some(&bytes),
                "retry never replays A: {name}"
            );
        }
        assert!(before_final.contains_key("day-3.json"));
    }

    #[test]
    fn authentic_r8_v4_process_loss_child() {
        let Ok(dir) = std::env::var("OPENWEPP_TEST_R8_V4_PROCESS_LOSS_DIR") else {
            return;
        };
        let dir = PathBuf::from(dir);
        let checkpoint = r8_checkpoint(&dir, 2);
        let _ = execute_native_with_argv(
            &dir,
            dir.join("output/final.json"),
            r8_resume_argv(&dir, &checkpoint, true),
        );
        panic!("configured process-loss hook did not abort child");
    }

    #[test]
    fn authentic_r8_v4_a_process_loss_recovers_successor_without_a_replay() {
        let dir = copied_r8_fixture("r8-v4-process-loss", R8_CHAIN_A);
        let prefix = day_pair_bytes_for(&dir, 20_240_501);
        let child = Command::new(std::env::current_exe().expect("test binary"))
            .args([
                "--exact",
                "hillslope::supplied_native_runfile::tests::authentic_r8_v4_process_loss_child",
                "--nocapture",
            ])
            .env("OPENWEPP_TEST_R8_V4_PROCESS_LOSS_DIR", &dir)
            .env(
                "OPENWEPP_TEST_SUPPLIED_RESTART_ABORT",
                TEST_RESTART_INTERRUPT_AFTER_CHECKPOINT.to_string(),
            )
            .status()
            .expect("spawn faulted child");
        assert!(!child.success(), "test hook terminates the child process");
        let checkpoint = r8_checkpoint(&dir, 3);
        let report = execute_native_with_argv(
            &dir,
            dir.join("output/final.json"),
            r8_resume_argv(&dir, &checkpoint, false),
        )
        .expect("fresh process recovers successor B and executes only C");
        assert!(
            report.native_daily_result.is_some(),
            "recovered successor reaches only its next day"
        );
        let after = day_pair_bytes_for(&dir, 20_240_501);
        for (name, bytes) in prefix {
            assert_eq!(after.get(&name), Some(&bytes), "A not replayed: {name}");
        }
        assert!(after.contains_key("day-3.json"));
        assert!(after.contains_key("day-4.json"));
    }

    #[test]
    fn frozen_d8_checkpoint_resume_completes_actual96_and_rejects_replay() {
        const RUN_ID: u64 = 20_240_501;
        const D8: &[u8] = include_bytes!(
            "../../../../docs/work-packages/20261217-native-snow-restart-001/inputs/two-day-modeled-v2.json"
        );
        let dir = test_dir("restart-d8-late-retry");
        write_native_v2_runfile_bytes(&dir, D8);
        let manifest = dir.join("output/final.json");
        let mut stop = native_argv(&dir);
        stop.push("--supplied-native-stop-after-commit".into());
        let stopped = execute_native_with_argv(&dir, manifest.clone(), stop).expect("d8 stop");
        let checkpoint = stopped
            .optional_outputs
            .iter()
            .find(|path| path.to_string_lossy().ends_with(".restart.json"))
            .cloned()
            .expect("checkpoint");
        let digest = super::sha256_file_hex(&checkpoint).expect("checkpoint digest");
        let before = day_pair_bytes_for(&dir, RUN_ID);
        let mut resume = native_argv(&dir);
        resume.extend([
            "--supplied-native-resume".into(),
            checkpoint.display().to_string(),
            "--supplied-native-checkpoint-sha256".into(),
            digest,
        ]);
        execute_native_with_argv(&dir, manifest.clone(), resume.clone())
            .expect("d8 actual96 completion");
        assert!(manifest.exists(), "completed final manifest");
        let completed = day_pair_bytes_for(&dir, RUN_ID);
        assert!(completed.contains_key("day-1.json") && completed.contains_key("day-2.json"));
        assert_eq!(completed.get("day-1.json"), before.get("day-1.json"));
        let replay =
            execute_native_with_argv(&dir, manifest, resume).expect_err("completed restart replay");
        assert_eq!(replay.code(), "CLIHILL-E-020");
    }

    #[test]
    fn final_manifest_stage_or_install_failure_preserves_days_and_allows_exact_retry() {
        for (label, stage, install) in [("stage", true, false), ("install", false, true)] {
            let dir = test_dir(label);
            write_native_runfile(&dir, &fixture());
            let manifest = dir.join("output/final.json");
            set_test_final_manifest_failure(stage, install);
            let error = execute_native(&dir, manifest.clone()).expect_err("injected final failure");
            assert!(error.to_string().contains("injected final-manifest"));
            set_test_final_manifest_failure(false, false);
            let days = day_pair_bytes(&dir);
            assert_eq!(days.len(), 4);
            assert!(!manifest.exists());
            assert!(
                fs::read_dir(manifest.parent().expect("manifest parent"))
                    .expect("manifest directory")
                    .all(|entry| !entry
                        .expect("manifest entry")
                        .file_name()
                        .to_string_lossy()
                        .contains(".native-final-"))
            );
            execute_native(&dir, manifest.clone()).expect("retry succeeds");
            assert_eq!(day_pair_bytes(&dir), days);
            assert!(manifest.is_file());
        }
    }

    #[cfg(unix)]
    #[test]
    fn final_manifest_symlink_is_rejected_without_touching_referent_or_days() {
        use std::os::unix::fs::symlink;

        let dir = test_dir("final-symlink");
        write_native_runfile(&dir, &fixture());
        let manifest = dir.join("output/final.json");
        fs::create_dir_all(manifest.parent().expect("manifest parent")).expect("output directory");
        let referent = dir.join("sentinel.json");
        fs::write(&referent, b"do not replace").expect("sentinel");
        symlink(&referent, &manifest).expect("manifest symlink");

        let error = execute_native(&dir, manifest).expect_err("symlink must reject");
        assert!(matches!(
            error,
            HillslopeCliError::SuppliedNativeGroundAdmission {
                source: SuppliedNativeGroundAdmissionError::SinkCommit { .. }
            }
        ));
        assert!(error.to_string().contains("nonregular"));
        assert_eq!(
            fs::read(referent).expect("sentinel bytes"),
            b"do not replace"
        );
        assert_eq!(day_pair_bytes(&dir).len(), 4);
    }

    #[test]
    fn final_manifest_retries_only_exact_regular_strict_provenance() {
        let dir = test_dir("final-retry");
        write_native_runfile(&dir, &fixture());
        let manifest = dir.join("output/final.json");
        execute_native(&dir, manifest.clone()).expect("initial run");
        let days = day_pair_bytes(&dir);
        execute_native(&dir, manifest.clone()).expect("exact regular retry");
        assert_eq!(day_pair_bytes(&dir), days);

        let mut forged: serde_json::Value =
            serde_json::from_slice(&fs::read(&manifest).expect("manifest bytes"))
                .expect("manifest JSON");
        forged["source_commit"] = serde_json::json!("forged");
        fs::write(&manifest, serde_json::to_vec(&forged).expect("forged JSON"))
            .expect("forged manifest");
        let error = execute_native(&dir, manifest).expect_err("forged provenance must reject");
        assert!(matches!(
            error,
            HillslopeCliError::SuppliedNativeGroundAdmission {
                source: SuppliedNativeGroundAdmissionError::SinkCommit { .. }
            }
        ));
        assert!(error.to_string().contains("conflicts"));
        assert_eq!(day_pair_bytes(&dir), days);
    }

    #[test]
    fn final_manifest_retry_rejects_non_utc_or_malformed_invoked_timestamp() {
        let dir = test_dir("final-time");
        write_native_runfile(&dir, &fixture());
        let manifest = dir.join("output/final.json");
        execute_native(&dir, manifest.clone()).expect("initial run");
        let days = day_pair_bytes(&dir);
        let mut forged: serde_json::Value =
            serde_json::from_slice(&fs::read(&manifest).expect("manifest bytes"))
                .expect("manifest JSON");
        forged["invoked_utc"] = serde_json::json!("2026-12-16T01:02:03+01:00");
        fs::write(&manifest, serde_json::to_vec(&forged).expect("forged JSON"))
            .expect("forged manifest");
        let error = execute_native(&dir, manifest).expect_err("non-UTC timestamp must reject");
        assert!(error.to_string().contains("invoked_utc is invalid"));
        assert_eq!(day_pair_bytes(&dir), days);
    }

    #[test]
    fn sink_commit_mapper_keeps_e020_class_and_cleanup_causes() {
        let publication_error =
            super::super::supplied_native_publication::NativeDayPublicationError::Cleanup {
                primary: Box::new(
                    super::super::supplied_native_publication::NativeDayPublicationError::Conflict(
                        "primary synthetic cause",
                    ),
                ),
                cleanup: Box::new(
                    super::super::supplied_native_publication::NativeDayPublicationError::Io {
                        operation: "synthetic cleanup",
                        path: PathBuf::from("synthetic-stage"),
                        source: std::io::Error::other("cleanup synthetic cause"),
                    },
                ),
            };
        let error = super::sink_commit(publication_error);
        assert_eq!(error.code(), "CLIHILL-E-020");
        assert!(matches!(
            error,
            HillslopeCliError::SuppliedNativeGroundAdmission {
                source: SuppliedNativeGroundAdmissionError::SinkCommit { .. }
            }
        ));
        let detail = error.to_string();
        assert!(detail.contains("primary synthetic cause"));
        assert!(detail.contains("cleanup synthetic cause"));
    }

    #[test]
    fn final_manifest_rejects_unknown_duplicate_and_missing_fields() {
        for (label, mutate) in [("unknown", 0_u8), ("duplicate", 1_u8), ("missing", 2_u8)] {
            let dir = test_dir(label);
            write_native_runfile(&dir, &fixture());
            let manifest = dir.join("output/final.json");
            execute_native(&dir, manifest.clone()).expect("initial run");
            let days = day_pair_bytes(&dir);
            let original = fs::read_to_string(&manifest).expect("manifest text");
            let malformed = match mutate {
                0 => format!(
                    "{}{}",
                    &original[..original.len() - 1],
                    ",\"unexpected\":true}"
                ),
                1 => format!("{{\"schema\":\"duplicate\",{}", &original[1..]),
                _ => {
                    let mut value: serde_json::Value =
                        serde_json::from_str(&original).expect("manifest JSON");
                    value
                        .as_object_mut()
                        .expect("manifest object")
                        .remove("engine");
                    serde_json::to_string(&value).expect("missing field JSON")
                }
            };
            fs::write(&manifest, malformed).expect("malformed manifest");
            let error = execute_native(&dir, manifest).expect_err("strict manifest must reject");
            assert!(matches!(
                error,
                HillslopeCliError::SuppliedNativeGroundAdmission {
                    source: SuppliedNativeGroundAdmissionError::SinkCommit { .. }
                }
            ));
            assert!(error.to_string().contains("corrupt"));
            assert_eq!(day_pair_bytes(&dir), days);
        }
    }
    #[test]
    #[allow(clippy::too_many_lines)] // One ordered positive control anchors the atomic reversed-ID comparison.
    fn authentic_r8_v4_two_id_component_reorder_is_directional_and_atomic() {
        // Comparison-only component: A is the authenticated R8 historical
        // ID. B is structurally valid and later, but is never sent to the
        // sink reader and is not claimed to be an R8 two-event trajectory.
        let dir = copied_r8_fixture("r8-v4-two-id-component", R8_CHAIN_A);
        let checkpoint_path = r8_checkpoint(&dir, 2);
        let checkpoint = fs::read(&checkpoint_path).expect("R8 checkpoint");
        let wire: serde_json::Value = serde_json::from_slice(&checkpoint).expect("R8 wrapper");
        let context = DirectSuppliedNativeV2RestartContext {
            runfile_sha256: wire["runfile_sha256"].as_str().expect("run digest").into(),
            supplied_sha256: wire["supplied_sha256"]
                .as_str()
                .expect("input digest")
                .into(),
            committed_day_ordinal: wire["committed_day_ordinal"].as_u64().expect("day"),
            committed_day_interval_id: wire["committed_day_interval_id"]
                .as_u64()
                .expect("interval"),
            committed_sink_sha256: wire["committed_sink_sha256"]
                .as_str()
                .expect("sink digest")
                .into(),
            committed_day_manifest_sha256: wire["committed_day_manifest_sha256"]
                .as_str()
                .expect("manifest digest")
                .into(),
        };
        let supplied = fs::read(dir.join("four-day-dry-restart-v2.json")).expect("R8 input");
        let projection = super::super::supplied_native::decode_v2(&supplied)
            .expect("R8 input decode")
            .into_v1_projection();
        let envelopes = projection
            .common
            .days
            .iter()
            .enumerate()
            .map(|(index, _)| {
                super::super::supplied_native::day_envelope(&projection.common, index)
                    .expect("envelope")
            })
            .collect::<Vec<_>>();
        let cold_run = DirectGenericColdRunInput::try_new(
            &projection.cold_support,
            &projection.cold_days,
            &envelopes,
        )
        .expect("fresh cold run");
        let column = super::super::supplied_native::initial_column(&projection.common)
            .expect("fresh parameters");
        let packet =
            super::super::supplied_native::day_packet(&projection.common, 0).expect("first packet");
        let percolation = packet.percolation_inputs.expect("percolation");
        let subsurface = packet.subsurface_compute_inputs.expect("subsurface");
        let (receipts, requests) =
            super::qualified_restart_prefix_ids(&projection.common, context.committed_day_ordinal)
                .expect("prefix IDs");
        let sink = fs::read(dir.join("native-days/20240501/lane-000/day-2.json")).expect("R8 sink");
        let mut expected =
            super::super::supplied_native_publication::authenticated_v4_checkpoint_witness(
                &sink,
                &context.committed_sink_sha256,
                &column.parameters,
                96,
            )
            .expect("authenticated R8 sink")
            .expect("V4 witness");
        let a = expected.event_clock_ids[0].clone();
        let mut b = a.clone();
        b["ordinal"] = serde_json::json!(a["ordinal"].as_u64().expect("ordinal") + 1);
        b["exact_start_seconds"] = serde_json::json!(a["exact_end_seconds"]);
        b["exact_end_seconds"] =
            serde_json::json!(a["exact_end_seconds"].as_u64().expect("end") + 1800);
        let ordered = serde_json::Value::Array(vec![a.clone(), b.clone()]);
        expected.event_clock_ids = ordered.clone();
        let inputs = DirectSuppliedNativeV2RestoreInputs {
            cold_run: &cold_run,
            percolation: &percolation,
            subsurface: &subsurface,
            expected_supplied_receipt_ids: &receipts,
            expected_request_interval_ids: &requests,
            expected_v4: Some(&expected),
            expected_v7: None,
        };
        let ordered_bytes = String::from_utf8(checkpoint.clone())
            .expect("wrapper UTF-8")
            .replacen(
                &format!(
                    "\"event_clock_ids\":{}",
                    serde_json::to_string(&serde_json::Value::Array(vec![a.clone()]))
                        .expect("A JSON")
                ),
                &format!(
                    "\"event_clock_ids\":{}",
                    serde_json::to_string(&ordered).expect("ordered JSON")
                ),
                1,
            )
            .into_bytes();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&ordered_bytes).expect("ordered wrapper")["event_clock_ids"],
            ordered,
            "ordered replacement must occur"
        );
        let mut accepted = super::super::supplied_native::initial_frame(&projection.common)
            .expect("fresh Direct frame");
        accepted
            .restore_supplied_native_v2_checkpoint_bytes(0, &ordered_bytes, &context, &inputs)
            .expect("ordered comparison component restores");
        let reversed = serde_json::Value::Array(vec![b, a]);
        let reversed_bytes = String::from_utf8(ordered_bytes)
            .expect("ordered UTF-8")
            .replacen(
                &serde_json::to_string(&ordered).expect("ordered JSON"),
                &serde_json::to_string(&reversed).expect("reversed JSON"),
                1,
            )
            .into_bytes();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&reversed_bytes).expect("reversed wrapper")
                ["event_clock_ids"],
            reversed,
            "reverse replacement must occur"
        );
        let mut rejected = super::super::supplied_native::initial_frame(&projection.common)
            .expect("fresh Direct frame");
        let before = rejected.clone();
        assert!(matches!(
            rejected.restore_supplied_native_v2_checkpoint_bytes(
                0,
                &reversed_bytes,
                &context,
                &inputs
            ),
            Err(
                openwepp_hillslope_orchestrator::DirectRuntimeError::DirectDomainViolation {
                    field: "supplied_native_v2.checkpoint.v4_custody"
                }
            )
        ));
        assert_eq!(rejected, before, "reversed comparison component is atomic");
    }
}
