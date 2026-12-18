//! Ordinary supplied-native runfile selection, preflight, execution and sink publication.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use openwepp_hillslope_orchestrator::{
    DirectExecutorMode, DirectFrameExecutor, supplied_native_contract::DirectGenericColdRunInput,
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
    AtomicCreateOnly, NativeDayPublication, atomic_create_only, publish_native_day,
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
        let mut frame = supplied_native::initial_frame(&projection.common).map_err(convert)?;
        let run_digest = sha256_bytes_hex(&runfile_bytes);
        let supplied_digest = sha256_bytes_hex(&supplied_bytes);
        let executor = DirectFrameExecutor::new(DirectExecutorMode::ProductionDirect);
        for index in 0..packets.len() {
            recheck_snapshot(
                &runfile_path,
                &run_digest,
                &config.supplied_path,
                &supplied_digest,
                "supplied_native_v2.binding_snapshot",
            )?;
            let mut candidate = frame.clone();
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
            test_mutate_after_candidate(index, packets.len(), &runfile_path, &config.supplied_path);
            recheck_snapshot(
                &runfile_path,
                &run_digest,
                &config.supplied_path,
                &supplied_digest,
                "supplied_native_v2.binding_snapshot",
            )?;
            let sink = if result.has_phase_continuation() {
                openwepp_hillslope_output::native_daily_sink::render_native_daily_sink_v3(&result)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v3"))?
            } else {
                openwepp_hillslope_output::native_daily_sink::render_native_daily_sink_v2(&result)
                    .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?
            };
            let identity = &projection.common.days[index].identity;
            publish_native_day(&NativeDayPublication {
                native_daily: &config.native_daily,
                run_id: projection.common.run_binding.run_id,
                day_ordinal: identity.day_ordinal,
                day_interval_id: identity.day_interval_id,
                utc_date: &identity.utc_date,
                supplied_json_sha256: &supplied_digest,
                runfile_sha256: &run_digest,
                supplied_pointer: &config.supplied_pointer,
                sink_bytes: &sink,
            })
            .map_err(|error| sink_commit_wire(error, "supplied_native_v2"))?;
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
pub(crate) fn set_test_snapshot_mutation(boundary: u8) {
    SNAPSHOT_MUTATION.with(|value| value.set(boundary));
}
#[cfg(test)]
fn mutate_raw_snapshot(path: &Path) {
    let mut bytes = fs::read(path).expect("test snapshot input");
    bytes.extend_from_slice(b"\n# test snapshot mutation\n");
    fs::write(path, bytes).expect("test snapshot mutation write");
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
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};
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
        set_test_snapshot_mutation,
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
        execute_hillslope_run_with_runtime_policy(
            &native_request(dir, manifest_path),
            &native_argv(dir),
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
}
