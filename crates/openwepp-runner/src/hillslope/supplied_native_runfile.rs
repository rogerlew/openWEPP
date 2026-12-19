//! Ordinary supplied-native runfile selection, preflight, execution and sink publication.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use openwepp_hillslope_orchestrator::{
    DirectExecutorMode, DirectFrameExecutor, DirectSuppliedNativeV2RestartContext,
    DirectSuppliedNativeV2RestoreInputs, supplied_native_contract::DirectGenericColdRunInput,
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
    AtomicCreateOnly, NativeDayPublication, atomic_create_only,
    authenticated_v4_checkpoint_witness, preview_native_day_manifest, publish_native_day,
    read_regular, recover_authenticated_native_day,
};

const NATIVE_KEY: &str = "supplied_native_ground_v1";
const NATIVE_V2_KEY: &str = "supplied_native_ground_v2";

struct NativeRunfile {
    run_name: String,
    supplied_pointer: String,
    supplied_path: PathBuf,
    native_daily: PathBuf,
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

fn emit_checkpoint_ready(
    checkpoint_sha256: &str,
    context: &DirectSuppliedNativeV2RestartContext,
) -> Result<(), HillslopeCliError> {
    let receipt = serde_json::json!({
        "schema": "openwepp.supplied-native-checkpoint-ready-v1",
        "checkpoint_sha256": checkpoint_sha256,
        "committed_day_ordinal": context.committed_day_ordinal,
        "committed_day_interval_id": context.committed_day_interval_id,
    });
    let bytes = serde_json::to_vec(&receipt)
        .map_err(|_| admission("supplied_native_v2.restart_receipt"))?;
    let stderr = std::io::stderr();
    let mut stderr = stderr.lock();
    stderr
        .write_all(&bytes)
        .and_then(|()| stderr.write_all(b"\n"))
        .and_then(|()| stderr.flush())
        .map_err(|_| admission("supplied_native_v2.restart_receipt"))
}

fn supplied_restart_option(
    argv: &[String],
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
                let path = argv
                    .get(index)
                    .ok_or_else(|| admission("supplied_native_v2.restart_argument"))?;
                if resume.replace(PathBuf::from(path)).is_some() {
                    return Err(admission("supplied_native_v2.restart_argument"));
                }
            }
            "--supplied-native-checkpoint-sha256" => {
                index += 1;
                let digest = argv
                    .get(index)
                    .ok_or_else(|| admission("supplied_native_v2.restart_argument"))?
                    .clone();
                if expected_digest.replace(digest).is_some() {
                    return Err(admission("supplied_native_v2.restart_argument"));
                }
            }
            _ => {}
        }
        index += 1;
    }
    let resume = match (resume, expected_digest) {
        (Some(path), Some(digest)) if is_canonical_sha256(&digest) => Some((path, digest)),
        (None, None) => None,
        _ => return Err(admission("supplied_native_v2.restart_argument")),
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
    if !v1 && !v2 {
        return Ok(None);
    }
    if v1 && v2 {
        return Err(admission("supplied_native_v2.both_pointers"));
    }
    if request.legacy_sidecar_discovery {
        return Err(if v2 {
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
        if v2 { NATIVE_V2_KEY } else { NATIVE_KEY },
    )
    .map_err(|error| {
        if v2 {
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
        let (stop_after_commit, resume_checkpoint) = supplied_restart_option(argv)?;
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
                        v4_parameters: Some(&fresh_column.parameters),
                    };
                    if preview_native_day_manifest(&publication).map_err(sink_commit)? != manifest {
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
                    .map_err(sink_commit)?;
                    let restore_inputs = DirectSuppliedNativeV2RestoreInputs {
                        cold_run: &cold_run,
                        percolation: &percolation,
                        subsurface: &subsurface,
                        expected_supplied_receipt_ids: &expected_receipt_ids,
                        expected_request_interval_ids: &expected_request_interval_ids,
                        expected_v4: expected_v4.as_ref(),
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
                    recover_authenticated_native_day(&publication)
                        .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?;
                    let marker = SuppliedNativeRestartMarker {
                        schema: "openwepp.supplied-native-v2-restart-marker-v1".into(),
                        checkpoint_sha256: expected_checkpoint_digest.clone(),
                        context: transaction.context,
                    };
                    let bytes = serde_json::to_vec(&marker)
                        .map_err(|_| admission("supplied_native_v2.restart_marker"))?;
                    match atomic_create_only(&marker_path, &bytes).map_err(sink_commit)? {
                        AtomicCreateOnly::Created => marker,
                        AtomicCreateOnly::AlreadyExists => {
                            return Err(admission("supplied_native_v2.restart_existing"));
                        }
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
                v4_parameters: Some(&fresh_column.parameters),
            };
            if preview_native_day_manifest(&committed_publication).map_err(sink_commit)?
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
            .map_err(sink_commit)?;
            let restore_inputs = DirectSuppliedNativeV2RestoreInputs {
                cold_run: &cold_run,
                percolation: &percolation,
                subsurface: &subsurface,
                expected_supplied_receipt_ids: &expected_receipt_ids,
                expected_request_interval_ids: &expected_request_interval_ids,
                expected_v4: expected_v4.as_ref(),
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
            start_index = usize::try_from(
                context
                    .committed_day_ordinal
                    .checked_add(1)
                    .ok_or_else(|| admission("supplied_native_v2.restart_cursor"))?,
            )
            .map_err(|_| admission("supplied_native_v2.restart_cursor"))?;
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
            let sink = if result.has_common_node_continuation() {
                openwepp_hillslope_output::native_daily_sink::render_native_daily_sink_v4(&result)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v4"))?
            } else if result.has_phase_continuation() {
                openwepp_hillslope_output::native_daily_sink::render_native_daily_sink_v3(&result)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v3"))?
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
                v4_parameters: result
                    .has_common_node_continuation()
                    .then(|| result.result().inventory().admitted_parameters()),
            };
            if stop_after_commit {
                let manifest_bytes =
                    preview_native_day_manifest(&publication).map_err(sink_commit)?;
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
                emit_checkpoint_ready(&transaction.checkpoint_sha256, &context)?;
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
                if !matches!(
                    atomic_create_only(&envelope_path, &envelope_bytes).map_err(sink_commit)?,
                    AtomicCreateOnly::Created
                ) {
                    return Err(admission("supplied_native_v2.restart_existing"));
                }
                #[cfg(test)]
                if test_restart_interrupt(TEST_RESTART_INTERRUPT_AFTER_ENVELOPE) {
                    return Err(admission("supplied_native_v2.restart_interrupted"));
                }
                match atomic_create_only(&checkpoint_path, checkpoint.as_bytes())
                    .map_err(sink_commit)?
                {
                    AtomicCreateOnly::Created => {}
                    AtomicCreateOnly::AlreadyExists => {
                        return Err(admission("supplied_native_v2.restart_existing"));
                    }
                }
                #[cfg(test)]
                if test_restart_interrupt(TEST_RESTART_INTERRUPT_AFTER_CHECKPOINT) {
                    return Err(admission("supplied_native_v2.restart_interrupted"));
                }
                if !matches!(
                    atomic_create_only(&sink_stage, &sink).map_err(sink_commit)?,
                    AtomicCreateOnly::Created
                ) {
                    return Err(admission("supplied_native_v2.restart_existing"));
                }
                #[cfg(test)]
                if test_restart_interrupt(TEST_RESTART_INTERRUPT_AFTER_SINK_STAGE) {
                    return Err(admission("supplied_native_v2.restart_interrupted"));
                }
                if !matches!(
                    atomic_create_only(&manifest_stage, &manifest_bytes).map_err(sink_commit)?,
                    AtomicCreateOnly::Created
                ) {
                    return Err(admission("supplied_native_v2.restart_existing"));
                }
                #[cfg(test)]
                if test_restart_interrupt(TEST_RESTART_INTERRUPT_AFTER_MANIFEST_STAGE) {
                    return Err(admission("supplied_native_v2.restart_interrupted"));
                }
                let bytes = serde_json::to_vec(&transaction)
                    .map_err(|_| admission("supplied_native_v2.restart_marker"))?;
                if !matches!(
                    atomic_create_only(&transaction_path, &bytes).map_err(sink_commit)?,
                    AtomicCreateOnly::Created
                ) {
                    return Err(admission("supplied_native_v2.restart_existing"));
                }
                #[cfg(test)]
                if test_restart_interrupt(TEST_RESTART_INTERRUPT_AFTER_STAGE) {
                    return Err(admission("supplied_native_v2.restart_interrupted"));
                }
            }
            publish_native_day(&publication)
                .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?;
            frame = candidate;
            if stop_after_commit {
                let day_dir = config
                    .native_daily
                    .join(projection.common.run_binding.run_id.to_string())
                    .join("lane-000");
                let sink_path = day_dir.join(format!("day-{}.json", identity.day_interval_id));
                let day_manifest_path =
                    day_dir.join(format!("day-{}.manifest.json", identity.day_interval_id));
                let context = DirectSuppliedNativeV2RestartContext {
                    runfile_sha256: run_digest.clone(),
                    supplied_sha256: supplied_digest.clone(),
                    committed_day_ordinal: identity.day_ordinal,
                    committed_day_interval_id: identity.day_interval_id,
                    committed_sink_sha256: sha256_file_hex(&sink_path)
                        .map_err(|_| admission("supplied_native_v2.restart_prefix"))?,
                    committed_day_manifest_sha256: sha256_file_hex(&day_manifest_path)
                        .map_err(|_| admission("supplied_native_v2.restart_prefix"))?,
                };
                let checkpoint_path =
                    day_dir.join(format!("day-{}.restart.json", identity.day_interval_id));
                let checkpoint =
                    fs::read(&checkpoint_path).map_err(|source| HillslopeCliError::Io {
                        path: checkpoint_path.clone(),
                        source,
                    })?;
                let marker = SuppliedNativeRestartMarker {
                    schema: "openwepp.supplied-native-v2-restart-marker-v1".into(),
                    checkpoint_sha256: sha256_bytes_hex(&checkpoint),
                    context: RestartContextWire::from(&context),
                };
                let marker_bytes = serde_json::to_vec(&marker)
                    .map_err(|_| admission("supplied_native_v2.restart_marker"))?;
                let marker_path = checkpoint_path.with_extension("marker.json");
                #[cfg(test)]
                if test_restart_interrupt(TEST_RESTART_INTERRUPT_AFTER_SINK_LINK)
                    || test_restart_interrupt(TEST_RESTART_INTERRUPT_BEFORE_MARKER)
                {
                    return Err(admission("supplied_native_v2.restart_interrupted"));
                }
                match atomic_create_only(&marker_path, &marker_bytes).map_err(sink_commit)? {
                    AtomicCreateOnly::Created => {}
                    AtomicCreateOnly::AlreadyExists => {
                        return Err(admission("supplied_native_v2.restart_existing"));
                    }
                }
                return Ok(Some(HillslopeRunReport {
                    output_pass: PathBuf::new(),
                    output_loss: PathBuf::new(),
                    optional_outputs: vec![checkpoint_path, marker_path],
                    manifest_path: PathBuf::new(),
                    sidecar_warnings: Vec::new(),
                    native_daily_result: Some(sink_path),
                }));
            }
            #[cfg(test)]
            test_mutate_after_day_commit(index, &runfile_path, &config.supplied_path);
        }
        let manifest_path = final_manifest_path;
        #[cfg(test)]
        test_mutate_before_final_manifest(&runfile_path, &config.supplied_path);
        recheck_snapshot(
            &runfile_path,
            &run_digest,
            &config.supplied_path,
            &supplied_digest,
            "supplied_native_v2.binding_snapshot",
        )?;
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
    exact_keys(inputs, &[native_key], "inputs")?;
    let outputs = table(top, "outputs")?;
    exact_keys(outputs, &["native_daily"], "outputs")?;
    let supplied_pointer = string(inputs, native_key, "inputs")?.to_string();
    let supplied_path = resolve(runfile, &supplied_pointer)?;
    let native_daily = resolve(runfile, string(outputs, "native_daily", "outputs")?)?;
    Ok(NativeRunfile {
        run_name: run_name.to_string(),
        supplied_pointer,
        supplied_path,
        native_daily,
    })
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
    let mut outputs = BTreeMap::new();
    for day in &input.days {
        let dir = config
            .native_daily
            .join(input.run_binding.run_id.to_string())
            .join("lane-000");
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
    let value = NativeFinalManifest {
        schema: "openwepp-hillslope-run-manifest-v1".into(),
        engine: "openwepp".into(),
        binary_path: binary.display().to_string(),
        binary_sha256: binary_sha,
        binary_sidecar_path: sidecar.display().to_string(),
        binary_sidecar_sha256: sidecar_sha,
        source_commit: git_source_commit_or_unknown(),
        invoked_utc: utc_now_rfc3339().map_err(|_| {
            native(if wire == "supplied_native_v2" {
                "supplied_native_v2.sink_commit"
            } else {
                "supplied_native_v1.sink_commit"
            })
        })?,
        argv: argv.to_vec(),
        run_dir: request.run_dir.display().to_string(),
        run_file: request.run_file.display().to_string(),
        input_checksums: inputs.clone(),
        output_checksums: outputs.clone(),
    };
    let bytes = serde_json::to_vec(&value)
        .map_err(|source| HillslopeCliError::ManifestSerialize { source })?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| HillslopeCliError::OutputDirectoryCreate {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    match atomic_create_only(path, &bytes) {
        Ok(AtomicCreateOnly::Created) => Ok(()),
        Ok(AtomicCreateOnly::AlreadyExists) => validate_existing_final_manifest(path, &value, wire),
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
            if wire == "supplied_native_v2" {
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
        let (stop, resume) = super::supplied_restart_option(&argv).expect("combined flags");
        assert!(stop);
        assert_eq!(resume.expect("resume").1, digest);
    }
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use sha2::Digest;

    use crate::api::HillslopeRunRequest;
    use crate::errors::{HillslopeCliError, SuppliedNativeGroundAdmissionError};
    use crate::policy::SidecarPolicy;
    use crate::{HillslopeRuntimeSelectionPolicy, execute_hillslope_run_with_runtime_policy};

    use super::super::supplied_native_publication::{
        DayPublicationFault, set_test_day_manifest_publication_failure,
        set_test_day_publication_failure, set_test_final_manifest_failure,
    };
    use super::{
        TEST_MUTATE_RUNFILE_AFTER_DAY_ONE, TEST_MUTATE_RUNFILE_AFTER_FINAL_CANDIDATE,
        TEST_MUTATE_RUNFILE_BEFORE_FINAL_MANIFEST, TEST_MUTATE_SUPPLIED_AFTER_DAY_ONE,
        TEST_MUTATE_SUPPLIED_AFTER_FINAL_CANDIDATE, TEST_MUTATE_SUPPLIED_BEFORE_FINAL_MANIFEST,
        TEST_RESTART_INTERRUPT_AFTER_CHECKPOINT, TEST_RESTART_INTERRUPT_AFTER_ENVELOPE,
        TEST_RESTART_INTERRUPT_AFTER_MANIFEST_STAGE, TEST_RESTART_INTERRUPT_AFTER_SINK_LINK,
        TEST_RESTART_INTERRUPT_AFTER_SINK_STAGE, TEST_RESTART_INTERRUPT_AFTER_STAGE,
        TEST_RESTART_INTERRUPT_BEFORE_MARKER, replace_consumer_checkpoint_token,
        set_test_restart_interrupt, set_test_snapshot_mutation,
    };

    static TEST_ID: AtomicUsize = AtomicUsize::new(0);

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
    fn r3_v3_final_manifest_faults_preserve_days_and_install_once_on_retry() {
        const RUN_ID: u64 = 2_026_121_701;
        let uninterrupted = test_dir("r3-v3-final-uninterrupted");
        write_native_v2_runfile(&uninterrupted, &r3_phase_fixture());
        let baseline_manifest = uninterrupted.join("output/final.json");
        execute_native(&uninterrupted, baseline_manifest.clone()).expect("uninterrupted R3 V3 run");
        let expected_days = day_pair_bytes_for(&uninterrupted, RUN_ID);
        let expected_manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(baseline_manifest).expect("baseline final manifest"))
                .expect("baseline final JSON");

        for (label, stage, install) in [("stage", true, false), ("install", false, true)] {
            let dir = test_dir(&format!("r3-v3-final-{label}"));
            write_native_v2_runfile(&dir, &r3_phase_fixture());
            let manifest = dir.join("output/final.json");
            set_test_final_manifest_failure(stage, install);
            let error = execute_native(&dir, manifest.clone()).expect_err("injected final fault");
            set_test_final_manifest_failure(false, false);
            assert!(error.to_string().contains("injected final-manifest"));
            assert_eq!(day_pair_bytes_for(&dir, RUN_ID), expected_days);
            assert!(!manifest.exists());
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
            execute_native(&dir, manifest.clone()).expect("single final retry");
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
            execute_native(&dir, manifest.clone()).expect("exact final retry");
            assert_eq!(
                fs::read(&manifest).expect("final bytes"),
                bytes,
                "{label} no rewrite"
            );
            assert_eq!(day_pair_bytes_for(&dir, RUN_ID), expected_days);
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
        let unknown = unknown_source.replacen("\"version\":2", "\"version\":3", 1);
        let unknown_checkpoint = rebind_r8_checkpoint_bytes(&unknown_dir, 2, unknown.as_bytes());
        assert_r8_atomic_direct_rejection(
            &unknown_dir,
            &unknown_checkpoint,
            "supplied_native_v2.checkpoint.version",
            false,
        );

        let malformed_dir = copied_r8_fixture("r8-v4-unknown-malformed-body", R8_CHAIN_A);
        let mut malformed: serde_json::Value = serde_json::from_slice(
            &fs::read(r8_checkpoint(&malformed_dir, 2)).expect("checkpoint"),
        )
        .expect("checkpoint JSON");
        malformed["version"] = serde_json::json!(3);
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
