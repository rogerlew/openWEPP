//! Explicit closed diagnostic selector shared by the CLI and supervised worker.

use std::fs;
use std::io::Write;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::{
    HillslopeCliError, HillslopeRunReport, HillslopeRunRequest, HillslopeRuntimeSelection,
    HillslopeRuntimeSelectionPolicy, RmeNativeDailyResult, prepare_rme_june_plant_free_job,
};

pub(crate) const SELECTOR: &str = "schema = \"openwepp-rme-plant-free-v1\"\n";

pub(crate) fn selected(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension == "rme-plant-free")
}

fn reject(detail: impl Into<String>) -> HillslopeCliError {
    HillslopeCliError::ParseFailure {
        surface: "RME plant-free job",
        detail: detail.into(),
    }
}

fn read(path: &Path) -> Result<Vec<u8>, HillslopeCliError> {
    fs::read(path).map_err(|source| HillslopeCliError::Io {
        path: path.to_owned(),
        source,
    })
}

pub(super) fn execute(
    request: &HillslopeRunRequest,
    policy: HillslopeRuntimeSelectionPolicy,
) -> Result<HillslopeRunReport, HillslopeCliError> {
    let root = &request.run_dir;
    let file = super::intake_lane_setup::resolve_run_file(root, &request.run_file);
    if read(&file)? != SELECTOR.as_bytes() {
        return Err(reject("invalid diagnostic selector"));
    }
    if request.legacy_sidecar_discovery {
        return Err(reject(
            "legacy sidecar discovery conflicts with closed inputs",
        ));
    }
    let resolution = policy.resolve();
    if resolution.selected() != HillslopeRuntimeSelection::DirectProductionExecutor
        || resolution.fallback_reason().is_some()
    {
        return Err(reject("requires ProductionDirect"));
    }
    let analysis = read(&root.join("column.grib2"))?;
    let forcing = read(&root.join("forcing.txt"))?;
    let management = read(&root.join("management.txt"))?;
    let mut extrema: [Vec<u8>; 8] = std::array::from_fn(|_| Vec::new());
    for (pair, hour) in extrema.chunks_exact_mut(2).zip([6, 12, 18, 24]) {
        for (field, kind) in pair.iter_mut().zip(["max", "min"]) {
            *field = read(&root.join(format!("extrema/{hour}-{kind}.grib2")))?;
        }
    }
    let job = prepare_rme_june_plant_free_job(
        &analysis,
        &forcing,
        &management,
        extrema.each_ref().map(Vec::as_slice),
    )
    .map_err(|error| reject(error.to_string()))?;
    let result = job
        .execute()
        .map_err(|error| HillslopeCliError::RuntimeSurfaceFailure {
            surface: "RME plant-free ProductionDirect",
            detail: error.to_string(),
        })?;
    let result_path = request.output_dir.join("rme-native-daily-result-v1.json");
    let manifest_path = request.manifest_path.clone().unwrap_or_else(|| {
        request
            .output_dir
            .join("openwepp_hillslope_run_manifest.json")
    });
    let worker_hillslope_job_id = match std::env::var("OPENWEPP_RME_WORKER_HILLSLOPE_ID") {
        Ok(value) => Some(
            value
                .parse::<u32>()
                .map_err(|_| native_result_error("invalid supervised RME job identifier"))?,
        ),
        Err(std::env::VarError::NotPresent) => None,
        Err(std::env::VarError::NotUnicode(_)) => {
            return Err(native_result_error(
                "non-Unicode supervised RME job identifier",
            ));
        }
    };
    publish_native_result(
        &result_path,
        &manifest_path,
        &result,
        worker_hillslope_job_id,
    )?;
    Ok(HillslopeRunReport {
        output_pass: std::path::PathBuf::new(),
        output_loss: std::path::PathBuf::new(),
        optional_outputs: Vec::new(),
        manifest_path,
        sidecar_warnings: Vec::new(),
        native_daily_result: Some(result_path),
    })
}

fn native_result_error(detail: impl Into<String>) -> HillslopeCliError {
    HillslopeCliError::RuntimeSurfaceFailure {
        surface: "RME native daily result",
        detail: detail.into(),
    }
}

fn ensure_new_regular_target(path: &Path) -> Result<(), HillslopeCliError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Err(native_result_error(format!(
            "result target already exists: {}",
            path.display()
        ))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(HillslopeCliError::Io {
            path: path.to_owned(),
            source: error,
        }),
    }
}

fn write_new_file(path: &Path, bytes: &[u8]) -> Result<(), HillslopeCliError> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|source| HillslopeCliError::Io {
            path: path.to_owned(),
            source,
        })?;
    let write_result = file
        .write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|source| HillslopeCliError::Io {
            path: path.to_owned(),
            source,
        });
    drop(file);
    if write_result.is_err() {
        let _ = fs::remove_file(path);
    }
    write_result
}

fn staged_path(path: &Path) -> Result<std::path::PathBuf, HillslopeCliError> {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| {
            native_result_error(format!(
                "native result target has no UTF-8 filename: {}",
                path.display()
            ))
        })?;
    Ok(path.with_file_name(format!(".{name}.rme-stage")))
}

fn resolved_target_path(path: &Path) -> Result<std::path::PathBuf, HillslopeCliError> {
    let parent = path.parent().ok_or_else(|| {
        native_result_error(format!(
            "native result target has no parent: {}",
            path.display()
        ))
    })?;
    let name = path.file_name().ok_or_else(|| {
        native_result_error(format!(
            "native result target has no filename: {}",
            path.display()
        ))
    })?;
    parent
        .canonicalize()
        .map(|parent| parent.join(name))
        .map_err(|source| HillslopeCliError::Io {
            path: parent.to_owned(),
            source,
        })
}

fn result_json(result: &RmeNativeDailyResult) -> Result<String, HillslopeCliError> {
    let result = result.audit();
    serde_json::to_string_pretty(&serde_json::json!({
        "schema": "openwepp-native-daily-result-v1",
        "run_id": result.run_id,
        "hillslope_id": result.hillslope_id,
        "lane_id": result.lane_id,
        "lane_index": result.lane_index,
        "day_index": result.day_index,
        "calendar": {
            "year": result.calendar.year,
            "julian_day": result.calendar.julian_day,
            "month": result.calendar.month,
            "day_of_month": result.calendar.day_of_month,
            "water_year": result.calendar.water_year,
        },
        "source_id": result.source_id,
        "receipt_count": result.receipt_count,
        "initial_total_water_kg_m2": result.initial_total_water_kg_m2,
        "final_total_water_kg_m2": result.final_total_water_kg_m2,
        "initial_enthalpy_j_m2": result.initial_enthalpy_j_m2,
        "final_enthalpy_j_m2": result.final_enthalpy_j_m2,
        "rain_mass_in_kg_m2": result.rain_mass_in_kg_m2,
        "floor_drain_mass_out_kg_m2": result.floor_drain_mass_out_kg_m2,
        "vapor_liquid_mass_in_kg_m2": result.vapor_liquid_mass_in_kg_m2,
        "vapor_liquid_mass_out_kg_m2": result.vapor_liquid_mass_out_kg_m2,
        "vapor_ice_mass_in_kg_m2": result.vapor_ice_mass_in_kg_m2,
        "vapor_ice_mass_out_kg_m2": result.vapor_ice_mass_out_kg_m2,
        "rain_energy_in_j_m2": result.rain_energy_in_j_m2,
        "floor_drain_energy_out_j_m2": result.floor_drain_energy_out_j_m2,
        "vapor_energy_in_j_m2": result.vapor_energy_in_j_m2,
        "vapor_energy_out_j_m2": result.vapor_energy_out_j_m2,
        "q_sw_j_m2": result.q_sw_j_m2,
        "q_lw_j_m2": result.q_lw_j_m2,
        "sensible_energy_out_j_m2": result.sensible_energy_out_j_m2,
        "sealed_ep_m": result.sealed_ep_m,
        "sealed_ws": result.sealed_ws,
    }))
    .map_err(|error| native_result_error(format!("serializing native result: {error}")))
}

fn publish_native_result(
    result_path: &Path,
    manifest_path: &Path,
    result: &RmeNativeDailyResult,
    worker_hillslope_job_id: Option<u32>,
) -> Result<(), HillslopeCliError> {
    let audit = result.audit();
    let result_stage = staged_path(result_path)?;
    let manifest_stage = staged_path(manifest_path)?;
    let resolved = [
        resolved_target_path(result_path)?,
        resolved_target_path(manifest_path)?,
        resolved_target_path(&result_stage)?,
        resolved_target_path(&manifest_stage)?,
    ];
    for (index, path) in resolved.iter().enumerate() {
        if resolved[..index].iter().any(|prior| prior == path) {
            return Err(native_result_error(
                "native result, manifest, and staging targets must be distinct",
            ));
        }
    }
    for path in [
        result_path,
        manifest_path,
        result_stage.as_path(),
        manifest_stage.as_path(),
    ] {
        ensure_new_regular_target(path)?;
    }
    let result_path_text = result_path
        .to_str()
        .ok_or_else(|| native_result_error("native result path is not UTF-8"))?;
    let manifest_path_text = manifest_path
        .to_str()
        .ok_or_else(|| native_result_error("native manifest path is not UTF-8"))?;
    let json = result_json(result)?;
    let mut published_result = false;
    let mut published_manifest = false;
    let mut result_stage_created = false;
    let mut manifest_stage_created = false;
    let write_result = (|| {
        write_new_file(&result_stage, json.as_bytes())?;
        result_stage_created = true;
        let digest = format!("{:x}", Sha256::digest(json.as_bytes()));
        let manifest = serde_json::to_string_pretty(&serde_json::json!({
            "schema": "openwepp-rme-native-result-manifest-v1",
            "result_path": result_path_text,
            "manifest_path": manifest_path_text,
            "result_sha256": digest,
            "run_id": audit.run_id,
            "hillslope_id": audit.hillslope_id,
            "lane_id": audit.lane_id,
            "worker_hillslope_job_id": worker_hillslope_job_id,
        }))
        .map_err(|error| native_result_error(format!("serializing native manifest: {error}")))?;
        write_new_file(&manifest_stage, manifest.as_bytes())?;
        manifest_stage_created = true;
        fs::hard_link(&result_stage, result_path).map_err(|source| HillslopeCliError::Io {
            path: result_path.to_owned(),
            source,
        })?;
        published_result = true;
        fs::hard_link(&manifest_stage, manifest_path).map_err(|source| HillslopeCliError::Io {
            path: manifest_path.to_owned(),
            source,
        })?;
        published_manifest = true;
        Ok(())
    })();
    if published_result && !published_manifest {
        let _ = fs::remove_file(result_path);
    }
    if result_stage_created {
        let _ = fs::remove_file(&result_stage);
    }
    if manifest_stage_created {
        let _ = fs::remove_file(&manifest_stage);
    }
    write_result
}
