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

const NIGHT_SELECTOR: &str = "schema = \"openwepp-rme-may-night-v1\"\n";
const MAY_SELECTOR: &str = "schema = \"openwepp-rme-may-arrival-v1\"\n";
const MAY_NOON_SELECTOR: &str = "schema = \"openwepp-rme-may-noon-v1\"\n";
const MAY_SUNRISE_SELECTOR: &str = "schema = \"openwepp-rme-may-sunrise-v1\"\n";
const MAY_DAYLIGHT_SELECTOR: &str = "schema = \"openwepp-rme-may-daylight-v1\"\n";
const MAY_SIX_SELECTOR: &str = "schema = \"openwepp-rme-may-six-v1\"\n";
const PAIR_SELECTOR: &str = "schema = \"openwepp-rme-pair-v1\"\n";

pub(crate) fn valid_selector(payload: &[u8]) -> bool {
    [
        SELECTOR,
        PAIR_SELECTOR,
        MAY_SELECTOR,
        NIGHT_SELECTOR,
        MAY_SIX_SELECTOR,
        MAY_NOON_SELECTOR,
        MAY_SUNRISE_SELECTOR,
        MAY_DAYLIGHT_SELECTOR,
    ]
    .iter()
    .any(|selector| payload == selector.as_bytes())
}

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

fn supervised_job_id() -> Result<Option<u32>, HillslopeCliError> {
    Ok(match std::env::var("OPENWEPP_RME_WORKER_HILLSLOPE_ID") {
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
    })
}

pub(super) fn execute(
    request: &HillslopeRunRequest,
    policy: HillslopeRuntimeSelectionPolicy,
) -> Result<HillslopeRunReport, HillslopeCliError> {
    let root = &request.run_dir;
    let file = super::intake_lane_setup::resolve_run_file(root, &request.run_file);
    let payload = read(&file)?;
    if !valid_selector(&payload) {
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
    let result_path = request.output_dir.join("rme-native-daily-result-v1.json");
    let manifest_path = request.manifest_path.clone().unwrap_or_else(|| {
        request
            .output_dir
            .join("openwepp_hillslope_run_manifest.json")
    });
    let worker_hillslope_job_id = supervised_job_id()?;
    if let Some(report) = may_output(
        request,
        &payload,
        &analysis,
        &forcing,
        &management,
        &manifest_path,
        worker_hillslope_job_id,
    )? {
        return Ok(report);
    }
    let result = execute_daily(
        request,
        &payload,
        &analysis,
        &forcing,
        &management,
        &manifest_path,
        worker_hillslope_job_id,
    )?;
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

fn may_output(
    request: &HillslopeRunRequest,
    payload: &[u8],
    analysis: &[u8],
    forcing: &[u8],
    management: &[u8],
    manifest_path: &Path,
    worker_hillslope_job_id: Option<u32>,
) -> Result<Option<HillslopeRunReport>, HillslopeCliError> {
    let night = payload == NIGHT_SELECTOR.as_bytes();
    let daylight = payload == MAY_DAYLIGHT_SELECTOR.as_bytes();
    let sunrise = payload == MAY_SUNRISE_SELECTOR.as_bytes();
    let noon = payload == MAY_NOON_SELECTOR.as_bytes();
    let may_six = payload == MAY_SIX_SELECTOR.as_bytes();
    if !night && payload != MAY_SELECTOR.as_bytes() && !may_six && !noon && !sunrise && !daylight {
        return Ok(None);
    }
    let extrema = read_extrema::<8>(&request.run_dir)?;
    let slices = extrema.each_ref().map(Vec::as_slice);
    let may_error = |error| match error {
        crate::RmePlantFreeError::Direct(source) => native_result_error(source.to_string()),
        other => reject(other.to_string()),
    };
    let (filename, manifest_schema, value) = if daylight {
        let result = crate::run_rme_may_daylight(analysis, forcing, management, slices)
            .map_err(may_error)?;
        (
            "rme-may-daylight-v1.json",
            "openwepp-rme-daylight-manifest-v1",
            daylight_value(&result)?,
        )
    } else if sunrise {
        let result =
            crate::run_rme_may_sunrise(analysis, forcing, management, slices).map_err(may_error)?;
        (
            "rme-may-sunrise-v1.json",
            "openwepp-rme-sunrise-manifest-v1",
            sunrise_value(&result)?,
        )
    } else if noon {
        let result =
            crate::run_rme_may_noon(analysis, forcing, management, slices).map_err(may_error)?;
        (
            "rme-may-noon-v1.json",
            "openwepp-rme-noon-manifest-v1",
            noon_value(&result)?,
        )
    } else if may_six {
        let result =
            crate::run_rme_may_six(analysis, forcing, management, slices).map_err(may_error)?;
        (
            "rme-may-six-v1.json",
            "openwepp-rme-six-manifest-v1",
            may_six_value(&result)?,
        )
    } else {
        let result =
            crate::run_rme_may_arrival(analysis, forcing, management, slices).map_err(may_error)?;
        if night {
            let successor = result
                .advance_night()
                .map_err(|error| native_result_error(error.to_string()))?;
            (
                "rme-may-night-v1.json",
                "openwepp-rme-night-manifest-v1",
                night_value(&result, &successor)?,
            )
        } else {
            (
                "rme-may-arrival-v1.json",
                "openwepp-rme-arrival-manifest-v1",
                arrival_value(&result)?,
            )
        }
    };
    let path = request.output_dir.join(filename);
    let json = serde_json::to_string_pretty(&value)
        .map_err(|error| native_result_error(format!("serializing May prefix: {error}")))?;
    publish_bytes(
        &path,
        manifest_path,
        &json,
        manifest_schema,
        (20_240_501, 1, 1),
        worker_hillslope_job_id,
    )?;
    Ok(Some(HillslopeRunReport {
        output_pass: std::path::PathBuf::new(),
        output_loss: std::path::PathBuf::new(),
        optional_outputs: vec![path],
        manifest_path: manifest_path.to_owned(),
        sidecar_warnings: Vec::new(),
        native_daily_result: None,
    }))
}

fn execute_daily(
    request: &HillslopeRunRequest,
    payload: &[u8],
    analysis: &[u8],
    forcing: &[u8],
    management: &[u8],
    manifest_path: &Path,
    worker_hillslope_job_id: Option<u32>,
) -> Result<RmeNativeDailyResult, HillslopeCliError> {
    let root = &request.run_dir;
    let runtime_error = |error: openwepp_hillslope_orchestrator::DirectRuntimeError| {
        HillslopeCliError::RuntimeSurfaceFailure {
            surface: "RME plant-free ProductionDirect",
            detail: error.to_string(),
        }
    };
    if payload == PAIR_SELECTOR.as_bytes() {
        let extrema = read_extrema::<16>(root)?;
        let job = crate::prepare_rme_pair(
            analysis,
            forcing,
            management,
            extrema.each_ref().map(Vec::as_slice),
        )
        .map_err(|error| reject(error.to_string()))?;
        let first_path = request.output_dir.join("rme-20220622.json");
        let first_manifest = request.output_dir.join("rme-20220622.manifest.json");
        let final_manifest = resolved_target_path(manifest_path)?;
        for path in [&first_path, &first_manifest] {
            if final_manifest == resolved_target_path(path)?
                || final_manifest == resolved_target_path(&staged_path(path)?)?
            {
                return Err(native_result_error("daily publication paths overlap"));
            }
        }
        job.start_for_worker(&request.output_dir, worker_hillslope_job_id)?
            .finish()
    } else {
        let extrema = read_extrema::<8>(root)?;
        prepare_rme_june_plant_free_job(
            analysis,
            forcing,
            management,
            extrema.each_ref().map(Vec::as_slice),
        )
        .map_err(|error| reject(error.to_string()))?
        .execute()
        .map_err(runtime_error)
    }
}

fn state_json(state: &openwepp_hillslope_orchestrator::NativeGroundState) -> serde_json::Value {
    let soil: Vec<_> = state
        .soil
        .iter()
        .map(|layer| {
            serde_json::json!([
                layer.total_water.as_kg_m2(),
                layer.enthalpy.as_j_m2(),
                layer.temperature.as_kelvin()
            ])
        })
        .collect();
    let litter = &state.litter;
    serde_json::json!({
        "litter":[litter.total_water.as_kg_m2(),litter.enthalpy.as_j_m2(),litter.temperature.as_kelvin()],
        "soil":soil,
    })
}

fn arrival_value(
    result: &openwepp_hillslope_orchestrator::DirectMayArrival,
) -> Result<serde_json::Value, HillslopeCliError> {
    let snow = result.snow();
    let receipt = snow.receipt();
    let layer = snow.layer();
    let cover = result.cover();
    if result.hours().len() != 5 || result.poststates().len() != 5 {
        return Err(native_result_error("incomplete first-arrival prefix"));
    }
    let hours: Vec<_> = result
        .hours()
        .iter()
        .zip(result.poststates())
        .map(|(hour, state)| {
            let r = &hour.receipt;
            serde_json::json!({
                "accepted_steps": r.accepted_steps,
                "q_sw_j_m2": r.q_sw,
                "q_lw_j_m2": r.q_lw,
                "sensible_out_j_m2": r.sensible,
                "litter_debit_j_m2": r.top_litter_debit,
                "soil_credit_j_m2": r.top_soil_credit,
                "internal_debits_j_m2": r.internal_owner_debits,
                "internal_credits_j_m2": r.internal_receiver_credits,
                "thermal": state_json(&hour.poststate),
                "post": state_json(state)
            })
        })
        .collect();
    Ok(serde_json::json!({
        "schema": "openwepp-rme-may-arrival-v1",
        "run_id": 20_240_501,
        "hillslope_id": 1,
        "lane_id": 1,
        "completed_day": false,
        "start_utc": "2024-05-01T00:00:00Z",
        "end_s": snow.source().clock.exact_end_seconds,
        "state_columns": ["water_kg_m2", "enthalpy_j_m2", "temperature_k"],
        "initial": state_json(result.initial_state()),
        "hours": hours,
        "snow": {
            "source": snow.source().receipt_id,
            "support": receipt.vapor_pressure_provenance().support(),
            "event_id": snow.event_id(),
            "phase": "prescribed_dry_snow",
            "mass_kg_m2": receipt.mass().as_kg_m2(),
            "enthalpy_j_m2": receipt.enthalpy().as_j_m2(),
            "donor_temperature_k": receipt.temperature().as_kelvin(),
            "layer_temperature_c": layer.temperature_c,
            "cold_content_j_m2": layer.cold_content_j_m2,
            "thickness_m": layer.thickness_m,
            "density_kg_m3": layer.density_kg_m3,
            "swe_m": layer.mass_swe_m,
            "upper_mass_kg_m2": snow.upper_mass().as_kg_m2(),
            "upper_enthalpy_j_m2": snow.upper_enthalpy().as_j_m2(),
            "lower_mass_kg_m2": snow.lower_mass().map(openwepp_unit_boundary::AreaMass::as_kg_m2),
            "cover_fraction": cover.fraction().get(),
            "history_kg_m2": cover.history().get(),
            "next_clock": cover.next_clock().ordinal
        }
    }))
}

fn night_value(
    arrival: &openwepp_hillslope_orchestrator::DirectMayArrival,
    night: &openwepp_hillslope_orchestrator::DirectMayNight,
) -> Result<serde_json::Value, HillslopeCliError> {
    let snow = night.snow();
    let layer = snow.layer();
    let cover = night.cover();
    let report = night.report();
    let faces: Vec<_> = report.soil_faces.iter().map(|q| q.as_j_m2()).collect();
    Ok(serde_json::json!({
        "schema": "openwepp-rme-may-night-v1",
        "run_id": 20_240_501,
        "hillslope_id": 1,
        "lane_id": 1,
        "completed_day": false,
        "arrival": arrival_value(arrival)?,
        "end_s": cover.next_clock().exact_start_seconds,
        "next_clock": cover.next_clock().ordinal,
        "cover_fraction": cover.fraction().get(),
        "history_kg_m2": cover.history().get(),
        "prior_drainage_kg_m2": cover.prior_drainage().get(),
        "snow": {
            "source": snow.source().receipt_id,
            "event_id": snow.event_id(),
            "mass_kg_m2": snow.upper_mass().as_kg_m2(),
            "enthalpy_j_m2": snow.upper_enthalpy().as_j_m2(),
            "temperature_c": layer.temperature_c,
            "cold_content_j_m2": layer.cold_content_j_m2,
            "swe_m": layer.mass_swe_m,
            "thickness_m": layer.thickness_m,
            "density_kg_m3": layer.density_kg_m3,
            "age_days": layer.settle_day_count,
            "liquid_m": layer.liquid_water_m,
            "refrozen_m": layer.refrozen_liquid_m
        },
        "post": state_json(night.state()),
        "sublimation_kg_m2": report.sublimation.as_kg_m2(),
        "snow_lw_j_m2": report.snow_lw.as_j_m2(),
        "snow_sensible_j_m2": report.snow_sensible.as_j_m2(),
        "snow_vapor_j_m2": report.snow_vapor.as_j_m2(),
        "litter_lw_j_m2": report.litter_lw.as_j_m2(),
        "litter_sensible_j_m2": report.litter_sensible.as_j_m2(),
        "litter_to_snow_j_m2": report.litter_to_snow.as_j_m2(),
        "soil_faces_j_m2": faces,
        "accepted_pairs": report.accepted_pairs,
        "rejected_pairs": report.rejected_pairs
    }))
}

fn may_cover_value(
    cover: &openwepp_hillslope_orchestrator::snow_cover::SnowCoverState,
) -> serde_json::Value {
    serde_json::json!({
        "next_clock": cover.next_clock().ordinal,
        "start_s": cover.next_clock().exact_start_seconds,
        "end_s": cover.next_clock().exact_end_seconds,
        "fraction": cover.fraction().get(),
        "history_kg_m2": cover.history().get(),
        "prior_drainage_kg_m2": cover.prior_drainage().get()
    })
}
fn may_snow_value(
    snow: &openwepp_hillslope_orchestrator::NativeGroundDrySnow,
) -> serde_json::Value {
    let layer = snow.layer();
    serde_json::json!({
        "source": snow.source().receipt_id,
        "event_id": snow.event_id(),
        "mass_kg_m2": snow.upper_mass().as_kg_m2(),
        "enthalpy_j_m2": snow.upper_enthalpy().as_j_m2(),
        "temperature_c": layer.temperature_c,
        "cold_content_j_m2": layer.cold_content_j_m2,
        "swe_m": layer.mass_swe_m,
        "thickness_m": layer.thickness_m,
        "density_kg_m3": layer.density_kg_m3,
        "age_days": layer.settle_day_count,
        "liquid_m": layer.liquid_water_m,
        "refrozen_m": layer.refrozen_liquid_m
    })
}
fn may_hour_value(hour: &openwepp_hillslope_orchestrator::DirectMayHour) -> serde_json::Value {
    let clocks=hour.clocks().iter().map(|c|{
            let mut thermal=night_report_value(&c.report);
            thermal["frost_kg_m2"]=serde_json::json!(c.report.frost.as_kg_m2());
            thermal["vapor_in_j_m2"]=serde_json::json!(c.report.vapor_in.as_j_m2());
            thermal["vapor_out_j_m2"]=serde_json::json!(c.report.vapor_out.as_j_m2());
            thermal["reversal_s"]=serde_json::json!(c.report.reversal_s);
            if c.ordinal>=24 {
                thermal["snow_sw_j_m2"]=serde_json::json!(c.report.snow_sw.as_j_m2());
                thermal["litter_sw_j_m2"]=serde_json::json!(c.report.litter_sw.as_j_m2());
            }
            serde_json::json!({"ordinal":c.ordinal,"thermal":thermal,"cover":may_cover_value(&c.cover),
                "snow":may_snow_value(&c.snow),"state":state_json(&c.state)})
        }).collect::<Vec<_>>();
    serde_json::json!({"clocks":clocks, "end_s":hour.clocks()[1].cover.next_clock().exact_start_seconds,
            "ground":ground_receipt_value(hour.ground_receipt()),"transport":transport_value(&hour.transport()),
            "state":state_json(hour.state())})
}

fn sunrise_value(
    result: &openwepp_hillslope_orchestrator::DirectMaySunrise,
) -> Result<serde_json::Value, HillslopeCliError> {
    Ok(
        serde_json::json!({"schema":"openwepp-rme-may-sunrise-v1","run_id":20_240_501,
            "hillslope_id":1,"lane_id":1,"completed_day":false,"end_s":46_800,
            "noon":noon_value(result.noon())?,"hour":may_hour_value(result.hour()),
            "deposit":deposit_value(result.deposit())
        }),
    )
}

fn daylight_value(
    result: &openwepp_hillslope_orchestrator::DirectMayDaylight,
) -> Result<serde_json::Value, HillslopeCliError> {
    let hours = result
        .hours()
        .iter()
        .map(may_hour_value)
        .collect::<Vec<_>>();
    let deposits = result
        .deposits()
        .iter()
        .map(deposit_value)
        .collect::<Vec<_>>();
    Ok(
        serde_json::json!({"schema":"openwepp-rme-may-daylight-v1","run_id":20_240_501,
            "hillslope_id":1,"lane_id":1,"completed_day":false,"end_s":57_600,
            "sunrise":sunrise_value(result.sunrise())?,"hours":hours,"deposits":deposits
        }),
    )
}

fn deposit_value(
    deposit: &openwepp_meteorology::precipitation_caloric::PrecipitationCaloricReceipt,
) -> serde_json::Value {
    let provenance = deposit.vapor_pressure_provenance();
    serde_json::json!({
        "source": provenance.source_identity(),
        "support": provenance.support(),
        "phase": "prescribed_dry_snow",
        "mass_kg_m2": deposit.mass().as_kg_m2(),
        "enthalpy_j_m2": deposit.enthalpy().as_j_m2(),
        "donor_temperature_k": deposit.temperature().as_kelvin(),
        "humidity_convention": format!("{:?}", provenance.convention()),
        "humidity_conversion": provenance.conversion_method(),
        "humidity_reference": provenance.conversion_reference(),
        "humidity_units": provenance.units()
    })
}

fn noon_value(
    result: &openwepp_hillslope_orchestrator::DirectMayNoon,
) -> Result<serde_json::Value, HillslopeCliError> {
    let hours = result
        .hours()
        .iter()
        .map(may_hour_value)
        .collect::<Vec<_>>();
    Ok(
        serde_json::json!({"schema":"openwepp-rme-may-noon-v1","run_id":20_240_501,
        "hillslope_id":1,"lane_id":1,"completed_day":false,"end_s":43_200,
        "six":may_six_value(result.six())?,"hours":hours}),
    )
}

fn may_six_value(
    result: &openwepp_hillslope_orchestrator::DirectMaySix,
) -> Result<serde_json::Value, HillslopeCliError> {
    let snow = result.snow();
    let cover = result.cover();
    let deposit = result.deposit();
    let provenance = deposit.vapor_pressure_provenance();
    let transport = result.transport();
    Ok(serde_json::json!({
        "schema": "openwepp-rme-may-six-v1",
        "run_id": 20_240_501,
        "hillslope_id": 1,
        "lane_id": 1,
        "completed_day": false,
        // Retain the exact formerly publishable prefix document for independent
        // reconstruction; it is deliberately not regenerated from summaries.
        "night": night_value(result.arrival(), result.night())?,
        "end_s": cover.next_clock().exact_start_seconds,
        "thermal_state": state_json(result.thermal_state()),
        "state": state_json(result.state()),
        "cover": may_cover_value(cover),
        "snow": may_snow_value(snow),
        "thermal": night_report_value(result.report()),
        "ground": ground_receipt_value(result.ground_receipt()),
        "deposit": {
            "source": provenance.source_identity(),
            "support": provenance.support(),
            "phase": "prescribed_dry_snow",
            "mass_kg_m2": deposit.mass().as_kg_m2(),
            "enthalpy_j_m2": deposit.enthalpy().as_j_m2(),
            "donor_temperature_k": deposit.temperature().as_kelvin(),
            "humidity_convention": format!("{:?}", provenance.convention()),
            "humidity_conversion": provenance.conversion_method(),
            "humidity_reference": provenance.conversion_reference(),
            "humidity_units": provenance.units()
        },
        "transport": transport_value(&transport)
    }))
}

fn night_report_value(
    report: &openwepp_hillslope_orchestrator::NativeGroundNightReport,
) -> serde_json::Value {
    serde_json::json!({
        "sublimation_kg_m2": report.sublimation.as_kg_m2(),
        "snow_lw_j_m2": report.snow_lw.as_j_m2(),
        "snow_sensible_j_m2": report.snow_sensible.as_j_m2(),
        "snow_vapor_j_m2": report.snow_vapor.as_j_m2(),
        "litter_lw_j_m2": report.litter_lw.as_j_m2(),
        "litter_sensible_j_m2": report.litter_sensible.as_j_m2(),
        "litter_to_snow_j_m2": report.litter_to_snow.as_j_m2(),
        "soil_faces_j_m2": report.soil_faces.iter().map(|q| q.as_j_m2()).collect::<Vec<_>>(),
        "accepted_pairs": report.accepted_pairs,
        "rejected_pairs": report.rejected_pairs
    })
}

fn ground_receipt_value(
    receipt: &openwepp_hillslope_orchestrator::NativeGroundReceipt,
) -> serde_json::Value {
    serde_json::json!({
        "snow_contact_out_j_m2": receipt.snow_contact_out,
        "q_sw_j_m2": receipt.q_sw,
        "q_lw_j_m2": receipt.q_lw,
        "sensible_out_j_m2": receipt.sensible,
        "top_conduction_j_m2": receipt.top_conduction,
        "internal_conduction_j_m2": receipt.internal_conduction,
        "top_litter_debit_j_m2": receipt.top_litter_debit,
        "top_soil_credit_j_m2": receipt.top_soil_credit,
        "internal_owner_debits_j_m2": receipt.internal_owner_debits,
        "internal_receiver_credits_j_m2": receipt.internal_receiver_credits,
        "soil_melt_kg_m2": receipt.soil_melt,
        "soil_freeze_kg_m2": receipt.soil_freeze,
        "accepted_steps": receipt.accepted_steps
    })
}

fn transport_value(
    report: &openwepp_hillslope_orchestrator::DirectMayTransport,
) -> serde_json::Value {
    serde_json::json!({
        "gross_edges": report.gross_edges,
        "edge_count": report.edge_count,
        "zero_edge_plan": report.edge_count == 0,
        "accepted_lambda_steps": report.accepted_lambda_steps,
        "ingress_kg_m2": report.ingress_kg_m2,
        "ingress_j_m2": report.ingress_j_m2,
        "runoff_kg_m2": report.runoff_kg_m2,
        "runoff_j_m2": report.runoff_j_m2,
        "soil_melt_kg_m2": report.soil_melt_kg_m2,
        "soil_freeze_kg_m2": report.soil_freeze_kg_m2,
        "mass_residual_kg_m2": report.mass_residual_kg_m2,
        "energy_residual_j_m2": report.energy_residual_j_m2
    })
}

fn read_extrema<const N: usize>(root: &Path) -> Result<[Vec<u8>; N], HillslopeCliError> {
    let mut extrema = std::array::from_fn(|_| Vec::new());
    for (index, pair) in extrema.chunks_exact_mut(2).enumerate() {
        let hour = 6 * (index + 1);
        for (field, kind) in pair.iter_mut().zip(["max", "min"]) {
            *field = read(&root.join(format!("extrema/{hour}-{kind}.grib2")))?;
        }
    }
    Ok(extrema)
}

fn native_result_error(detail: impl Into<String>) -> HillslopeCliError {
    HillslopeCliError::RuntimeSurfaceFailure {
        surface: "RME native result",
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

pub(super) fn result_json(result: &RmeNativeDailyResult) -> Result<String, HillslopeCliError> {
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

pub(super) fn publish_native_result(
    result_path: &Path,
    manifest_path: &Path,
    result: &RmeNativeDailyResult,
    worker_hillslope_job_id: Option<u32>,
) -> Result<[u8; 32], HillslopeCliError> {
    let audit = result.audit();
    publish_bytes(
        result_path,
        manifest_path,
        &result_json(result)?,
        "openwepp-rme-native-result-manifest-v1",
        (audit.run_id, audit.hillslope_id, audit.lane_id),
        worker_hillslope_job_id,
    )
}

fn publish_bytes(
    result_path: &Path,
    manifest_path: &Path,
    json: &str,
    schema: &str,
    (run_id, hillslope_id, lane_id): (u64, u32, u32),
    worker_hillslope_job_id: Option<u32>,
) -> Result<[u8; 32], HillslopeCliError> {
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
    let mut published_result = false;
    let mut published_manifest = false;
    let mut result_stage_created = false;
    let mut manifest_stage_created = false;
    let write_result = (|| {
        write_new_file(&result_stage, json.as_bytes())?;
        result_stage_created = true;
        let digest = format!("{:x}", Sha256::digest(json.as_bytes()));
        let manifest = serde_json::to_string_pretty(&serde_json::json!({
            "schema": schema,
            "result_path": result_path_text,
            "manifest_path": manifest_path_text,
            "result_sha256": digest,
            "run_id": run_id,
            "hillslope_id": hillslope_id,
            "lane_id": lane_id,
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
        let mut commit = Sha256::new();
        commit.update(Sha256::digest(json.as_bytes()));
        commit.update(Sha256::digest(manifest.as_bytes()));
        Ok(commit.finalize().into())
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

#[test]
fn closed_rme_selectors() {
    assert!(valid_selector(MAY_DAYLIGHT_SELECTOR.as_bytes()));
    assert!(!valid_selector(MAY_DAYLIGHT_SELECTOR.trim().as_bytes()));
    assert!(valid_selector(MAY_SUNRISE_SELECTOR.as_bytes()));
    assert!(!valid_selector(MAY_SUNRISE_SELECTOR.trim().as_bytes()));
    assert!(valid_selector(MAY_NOON_SELECTOR.as_bytes()));
    assert!(!valid_selector(MAY_NOON_SELECTOR.trim().as_bytes()));
    assert!(valid_selector(b"schema = \"openwepp-rme-may-six-v1\"\n"));
    assert!(valid_selector(b"schema = \"openwepp-rme-may-night-v1\"\n"));
    assert!(valid_selector(
        b"schema = \"openwepp-rme-may-arrival-v1\"\n"
    ));
    assert!(valid_selector(b"schema = \"openwepp-rme-pair-v1\"\n"));
    assert!(valid_selector(SELECTOR.as_bytes()));
    assert!(!valid_selector(PAIR_SELECTOR.trim().as_bytes()));
    assert!(!valid_selector(
        format!("{PAIR_SELECTOR}day=2\n").as_bytes()
    ));
}
