//! Explicit closed diagnostic selector shared by the CLI and supervised worker.

use std::fs;
use std::path::Path;

use crate::{
    HillslopeCliError, HillslopeRunReport, HillslopeRunRequest, HillslopeRuntimeSelection,
    HillslopeRuntimeSelectionPolicy, prepare_rme_june_plant_free_job,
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
    // INV-NATIVEGROUND-017 forbids a successful legacy report even if the
    // executor's publication boundary changes in a later version.
    let detail = match job.execute() {
        Err(error) => format!("{error:?}"),
        Ok(()) => "unexpected native publication".to_owned(),
    };
    Err(HillslopeCliError::RuntimeSurfaceFailure {
        surface: "RME plant-free ProductionDirect",
        detail,
    })
}
