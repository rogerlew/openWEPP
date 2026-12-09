//! Package-owned physical consumer observations; no constitutive physics lives here.
use native_ground_joint_candidate::{
    NativeGroundBoundary, NativeGroundError, NativeGroundEventKey, NativeGroundForcing,
    NativeGroundInterval, NativeGroundMassTemperatureSeed, NativeGroundNumericalProfile,
    NativeGroundParameters, NativeGroundReceipt, NativeGroundState, NativeGroundStepTrace,
    project_native_ground_mass_temperature_seed, project_native_ground_soil_phases,
};
use native_ground_joint_candidate::{NativeGroundConsumer, NativeGroundRunRequest};
#[cfg(feature = "diagnostics")]
use native_ground_joint_candidate::{
    native_ground_diagnostics_reset, native_ground_diagnostics_scope_calibration,
    native_ground_diagnostics_snapshot,
};
use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};
use serde_json::{Value, json};
use std::{
    fmt, fs,
    io::{self, Write},
    time::Instant,
};

#[derive(Debug)]
enum HarnessError {
    Io(io::Error),
    Json(serde_json::Error),
    Input(String),
    Native(NativeGroundError),
}
impl fmt::Display for HarnessError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => e.fmt(out),
            Self::Json(e) => e.fmt(out),
            Self::Input(e) => e.fmt(out),
            Self::Native(e) => e.fmt(out),
        }
    }
}
impl std::error::Error for HarnessError {}
impl From<io::Error> for HarnessError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<serde_json::Error> for HarnessError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}
impl From<NativeGroundError> for HarnessError {
    fn from(e: NativeGroundError) -> Self {
        Self::Native(e)
    }
}
fn number(value: &Value, key: &str) -> Result<f64, HarnessError> {
    value[key]
        .as_f64()
        .filter(|n| n.is_finite())
        .ok_or_else(|| HarnessError::Input(format!("missing finite {key}")))
}
fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str, HarnessError> {
    value[key]
        .as_str()
        .ok_or_else(|| HarnessError::Input(format!("missing string {key}")))
}
fn array<'a>(value: &'a Value, key: &str) -> Result<&'a [Value], HarnessError> {
    value[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| HarnessError::Input(format!("missing array {key}")))
}
fn numbers(value: &Value, key: &str) -> Result<Vec<f64>, HarnessError> {
    array(value, key)?
        .iter()
        .map(|v| {
            v.as_f64()
                .filter(|n| n.is_finite())
                .ok_or_else(|| HarnessError::Input(format!("invalid {key} element")))
        })
        .collect()
}
fn mass(value: f64) -> Result<AreaMass, HarnessError> {
    AreaMass::try_new(value).map_err(|e| HarnessError::Input(e.to_string()))
}
fn temperature(value: f64) -> Result<TemperatureKelvin, HarnessError> {
    TemperatureKelvin::try_new(value).map_err(|e| HarnessError::Input(e.to_string()))
}
fn parameters(protocol: &Value) -> Result<NativeGroundParameters, HarnessError> {
    let geometry = &protocol["geometry"];
    let depths = numbers(geometry, "soil_layer_depths_m")?;
    let count = depths.len();
    Ok(NativeGroundParameters {
        litter_depth_m: number(geometry, "litter_depth_m")?,
        litter_dry_density_kg_m3: number(geometry, "litter_dry_density_kg_m3")?,
        litter_specific_heat_j_kg_k: number(geometry, "litter_dry_specific_heat_j_kg_k")?,
        soil_depth_m: depths,
        soil_porosity: vec![number(geometry, "soil_porosity")?; count],
        soil_solid_heat_capacity_j_m3_k: vec![
            number(
                geometry,
                "soil_solid_volumetric_heat_capacity_j_m3_k"
            )?;
            count
        ],
        soil_suction_m: vec![number(geometry, "soil_saturated_suction_m")?; count],
        soil_b: vec![number(geometry, "soil_clapp_hornberger_b")?; count],
        soil_solid_k_w_m_k: vec![number(geometry, "soil_solid_conductivity_w_m_k")?; count],
        soil_dry_k_w_m_k: vec![number(geometry, "soil_dry_conductivity_w_m_k")?; count],
    })
}
fn seed(
    protocol: &Value,
    case: &Value,
    params: &NativeGroundParameters,
) -> Result<NativeGroundState, HarnessError> {
    Ok(project_native_ground_mass_temperature_seed(
        params,
        &NativeGroundMassTemperatureSeed {
            litter_total_water: mass(number(case, "initial_litter_total_mass_kg_m2")?)?,
            litter_temperature: temperature(number(case, "initial_litter_temperature_k")?)?,
            litter_liquid_fraction_at_freezing: None,
            soil_total_water: numbers(&protocol["geometry"], "soil_total_water_kg_m2")?
                .into_iter()
                .map(mass)
                .collect::<Result<_, _>>()?,
            soil_temperature: numbers(case, "initial_soil_temperature_k")?
                .into_iter()
                .map(temperature)
                .collect::<Result<_, _>>()?,
        },
    )?)
}
fn profile(value: &Value) -> Result<NativeGroundNumericalProfile, HarnessError> {
    let result = NativeGroundNumericalProfile {
        mass_abs: number(value, "mass_abs")?,
        energy_abs: number(value, "energy_abs")?,
        relative: number(value, "relative")?,
        proposal_cap_s: number(value, "cap_s")?,
    };
    result.validate_tightening()?;
    Ok(result)
}
fn requests(
    protocol: &Value,
    case: &Value,
    trace: bool,
) -> Result<Vec<NativeGroundRunRequest>, HarnessError> {
    let boundary = &protocol["boundary"];
    let base = NativeGroundBoundary {
        provider_id: text(case, "provider_id")?.into(),
        area_id: text(case, "area_id")?.into(),
        pai: number(boundary, "pai")?,
        canopy_provider_id: None,
        pressure_pa: number(boundary, "pressure_pa")?,
        wind_m_s: number(boundary, "wind_m_s")?,
        reference_height_m: number(boundary, "reference_height_m")?,
        displacement_m: number(boundary, "displacement_m")?,
        momentum_roughness_m: number(boundary, "momentum_roughness_m")?,
        ground_roughness_m: number(boundary, "ground_roughness_m")?,
        vis_albedo: number(boundary, "vis_albedo")?,
        nir_albedo: number(boundary, "nir_albedo")?,
        emissivity: number(boundary, "emissivity")?,
        neutral: boundary["neutral"]
            .as_bool()
            .ok_or_else(|| HarnessError::Input("neutral must be explicit".into()))?,
    };
    let days = case["repeat_days"]
        .as_u64()
        .ok_or_else(|| HarnessError::Input("repeat_days".into()))?;
    if days != 7 || array(case, "daily_forcing_intervals")?.len() != 24 {
        return Err(HarnessError::Input(
            "campaign requires seven days of24 intervals".into(),
        ));
    }
    let mut result = Vec::new();
    for day in 0_u32..7 {
        for (hour, row) in array(case, "daily_forcing_intervals")?.iter().enumerate() {
            let id = u64::from(day) * 24
                + u64::try_from(hour).map_err(|_| HarnessError::Input("hour index".into()))?
                + 1;
            result.push(NativeGroundRunRequest {
                interval: NativeGroundInterval {
                    interval_id: id,
                    provider_id: base.provider_id.clone(),
                    area_id: base.area_id.clone(),
                },
                start_time_s: f64::from(day) * 86_400.0 + number(row, "start_s")?,
                duration_s: number(row, "duration_s")?,
                boundary: base.clone(),
                trace,
                forcing: NativeGroundForcing {
                    boundary_temperature: temperature(number(row, "temperature_k")?)?,
                    specific_humidity_kg_kg: number(row, "specific_humidity_kg_kg")?,
                    sw_direct_vis_w_m2: number(row, "sw_direct_vis_w_m2")?,
                    sw_diffuse_vis_w_m2: number(row, "sw_diffuse_vis_w_m2")?,
                    sw_direct_nir_w_m2: number(row, "sw_direct_nir_w_m2")?,
                    sw_diffuse_nir_w_m2: number(row, "sw_diffuse_nir_w_m2")?,
                    lw_down_w_m2: number(row, "lw_down_w_m2")?,
                    rain_kg_m2_s: number(boundary, "rain_kg_m2_s")?,
                    ground_snow_kg_m2: number(boundary, "ground_snow_kg_m2")?,
                    terminal_packet: match &boundary["terminal_packet"] {
                        Value::Null => false,
                        Value::Bool(v) => *v,
                        _ => return Err(HarnessError::Input("terminal_packet".into())),
                    },
                },
            });
        }
    }
    Ok(result)
}
fn state_json(
    state: &NativeGroundState,
    params: &NativeGroundParameters,
) -> Result<Value, HarnessError> {
    let phases = project_native_ground_soil_phases(state, params)?;
    let soil:Vec<_>=state.soil.iter().zip(phases).map(|(layer,phase)|json!({"total_water_kg_m2":layer.total_water.as_kg_m2(),"liquid_kg_m2":phase.liquid.as_kg_m2(),"ice_kg_m2":phase.ice.as_kg_m2(),"enthalpy_j_m2":layer.enthalpy.as_j_m2(),"temperature_k":layer.temperature.as_kelvin()})).collect();
    Ok(
        json!({"litter":{"liquid_kg_m2":state.litter.liquid.as_kg_m2(),"ice_kg_m2":state.litter.ice.as_kg_m2(),"enthalpy_j_m2":state.litter.enthalpy.as_j_m2(),"temperature_k":state.litter.temperature.as_kelvin()},"soil":soil}),
    )
}
fn receipt_json(receipt: &NativeGroundReceipt) -> Value {
    let ledger = &receipt.ledger;
    json!({"q_sw":receipt.q_sw,"q_lw":receipt.q_lw,"sensible":receipt.sensible,"top_conduction":receipt.top_conduction,"internal_conduction":receipt.internal_conduction,"top_litter_debit":receipt.top_litter_debit,"top_soil_credit":receipt.top_soil_credit,"internal_owner_debits":receipt.internal_owner_debits,"internal_receiver_credits":receipt.internal_receiver_credits,"soil_melt":receipt.soil_melt,"soil_freeze":receipt.soil_freeze,"accepted_steps":receipt.accepted_steps,"ledger":{"liquid_in":ledger.liquid_in,"liquid_out":ledger.liquid_out,"ice_in":ledger.ice_in,"ice_out":ledger.ice_out,"melt":ledger.melt,"freeze":ledger.freeze,"vapor_energy_in":ledger.vapor_energy_in,"vapor_energy_out":ledger.vapor_energy_out,"liquid_energy_in":ledger.liquid_energy_in,"liquid_energy_out":ledger.liquid_energy_out,"ice_energy_in":ledger.ice_energy_in,"ice_energy_out":ledger.ice_energy_out}})
}
fn event_json(event: &NativeGroundEventKey) -> Value {
    match event {
        NativeGroundEventKey::LitterFreezeTransition => json!({"kind":"litter_freeze_transition"}),
        NativeGroundEventKey::LitterMeltTransition => json!({"kind":"litter_melt_transition"}),
        NativeGroundEventKey::LitterCapacity => json!({"kind":"litter_capacity"}),
        NativeGroundEventKey::SoilFreezeTransition { layer } => {
            json!({"kind":"soil_freeze_transition","layer":layer})
        }
        NativeGroundEventKey::SoilIceOnset { layer } => {
            json!({"kind":"soil_ice_onset","layer":layer})
        }
    }
}
fn trace_json(
    trace: &NativeGroundStepTrace,
    params: &NativeGroundParameters,
) -> Result<Value, HarnessError> {
    Ok(
        json!({"rk_stages":trace.rk_stages.iter().map(|s|state_json(s,params)).collect::<Result<Vec<_>,_>>()?,"dt_s":trace.dt_s,"event_keys":trace.event_keys.iter().map(event_json).collect::<Vec<_>>(),"event_time_s":trace.event_time_s,"pre":state_json(&trace.pre,params)?,"post":state_json(&trace.post,params)?,"receipt":receipt_json(&trace.receipt)}),
    )
}
fn emit(value: &Value) -> Result<(), HarnessError> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, value)?;
    writeln!(out)?;
    out.flush()?;
    Ok(())
}
fn report_seed_failure(
    protocol: &Value,
    case: &Value,
    error: &NativeGroundError,
) -> Result<(), HarnessError> {
    let case_id = text(case, "id")?;
    for setting in array(protocol, "profiles")? {
        let profile_id = text(setting, "id")?;
        let failure = json!({"code":error.code(),"message":error.to_string(),"stage":"initialization","interval_id":null,"start_s":0.0,"committed_s":0.0,"rollback_equal":true});
        emit(
            &json!({"record_kind":"cell_start","schema_version":2,"case_id":case_id,"profile_id":profile_id,"execution_mode":"correctness_trace","trace_enabled":true,"seed":null,"initialization_failure":failure}),
        )?;
        emit(
            &json!({"record_kind":"cell_end","schema_version":2,"case_id":case_id,"profile_id":profile_id,"execution_mode":"correctness_trace","trace_enabled":true,"trace_equivalence":false,"trace_equivalence_status":"NOT_RUN_INITIALIZATION_FAILED","status":"TYPED_FAILURE","completed_s":0.0,"interval_count":0,"failure":failure}),
        )?;
    }
    Ok(())
}

fn correctness(protocol: &Value) -> Result<(), HarnessError> {
    let params = parameters(protocol)?;
    for case in array(protocol, "cases")? {
        let initial = match seed(protocol, case, &params) {
            Ok(state) => state,
            Err(HarnessError::Native(error)) => {
                report_seed_failure(protocol, case, &error)?;
                continue;
            }
            Err(error) => return Err(error),
        };
        let calls = requests(protocol, case, true)?;
        for setting in array(protocol, "profiles")? {
            let case_id = text(case, "id")?;
            let profile_id = text(setting, "id")?;
            emit(
                &json!({"record_kind":"cell_start","schema_version":2,"case_id":case_id,"profile_id":profile_id,"execution_mode":"correctness_trace","trace_enabled":true,"seed":state_json(&initial,&params)?}),
            )?;
            let mut consumer = NativeGroundConsumer::new_with_profile(
                params.clone(),
                initial.clone(),
                profile(setting)?,
            )?;
            let mut shadow = consumer.clone();
            let mut interval_count = 0;
            let mut failure = Value::Null;
            let mut completed = 0.0;
            let mut trace_equivalence = true;
            for call in &calls {
                let before = consumer.clone();
                match consumer.consume(call) {
                    Ok(report) => {
                        let mut untraced = call.clone();
                        untraced.trace = false;
                        let equivalent = shadow.consume(&untraced)?;
                        if report.poststate != equivalent.poststate
                            || report.receipt != equivalent.receipt
                            || !equivalent.trace.is_empty()
                        {
                            return Err(HarnessError::Input("trace equivalence failed".into()));
                        }
                        completed = call.start_time_s + call.duration_s;
                        let hour = usize::try_from((call.interval.interval_id - 1) % 24)
                            .map_err(|_| HarnessError::Input("hour index".into()))?;
                        emit(
                            &json!({"record_kind":"interval_start","case_id":case_id,"profile_id":profile_id,"interval_id":call.interval.interval_id,"provider_id":call.interval.provider_id,"area_id":call.interval.area_id,"start_s":call.start_time_s,"duration_s":call.duration_s,"forcing":array(case,"daily_forcing_intervals")?[hour]}),
                        )?;
                        for step in &report.trace {
                            emit(
                                &json!({"record_kind":"step","case_id":case_id,"profile_id":profile_id,"interval_id":call.interval.interval_id,"trace":trace_json(step,&params)?}),
                            )?;
                        }
                        emit(
                            &json!({"record_kind":"interval_end","case_id":case_id,"profile_id":profile_id,"interval_id":call.interval.interval_id,"completed_s":completed,"poststate":state_json(&report.poststate,&params)?,"receipt":receipt_json(&report.receipt)}),
                        )?;
                        interval_count += 1;
                    }
                    Err(error) => {
                        let shadow_before = shadow.clone();
                        let mut untraced = call.clone();
                        untraced.trace = false;
                        trace_equivalence = matches!(shadow.consume(&untraced), Err(ref other) if other == &error)
                            && shadow == shadow_before
                            && consumer == before;
                        failure = json!({"code":error.code(),"message":error.to_string(),"interval_id":call.interval.interval_id,"start_s":call.start_time_s,"committed_s":completed,"rollback_equal":consumer==before});
                        break;
                    }
                }
            }
            emit(
                &json!({"record_kind":"cell_end","schema_version":2,"case_id":case_id,"profile_id":profile_id,"execution_mode":"correctness_trace","trace_enabled":true,"trace_equivalence":trace_equivalence,"status":if failure.is_null(){"SUCCESS"}else{"TYPED_FAILURE"},"completed_s":completed,"interval_count":interval_count,"failure":failure}),
            )?;
        }
    }
    Ok(())
}
fn thread_cpu_ns() -> Result<u64, HarnessError> {
    fs::read_to_string("/proc/thread-self/schedstat")?
        .split_whitespace()
        .next()
        .ok_or_else(|| HarnessError::Input("empty schedstat".into()))?
        .parse()
        .map_err(|_| HarnessError::Input("invalid schedstat runtime".into()))
}
fn timing(
    protocol: &Value,
    repetitions: u32,
    batches: u32,
    mode: &str,
) -> Result<(), HarnessError> {
    let params = parameters(protocol)?;
    for case in array(protocol, "cases")? {
        let initial = seed(protocol, case, &params)?;
        let calls = requests(protocol, case, false)?;
        for repetition in 0..repetitions {
            let cpu_start = thread_cpu_ns()?;
            let wall_start = Instant::now();
            let mut completed = 0_u32;
            let mut attempted = 0_u32;
            let mut completed_intervals = 0_usize;
            let mut failure = Value::Null;
            for _ in 0..batches {
                attempted += 1;
                let result = NativeGroundConsumer::new(params.clone(), initial.clone())
                    .and_then(|mut consumer| consumer.consume_batch(&calls));
                match result {
                    Ok(report) => {
                        if report.len() != 168 {
                            return Err(HarnessError::Input("incomplete successful batch".into()));
                        }
                        completed_intervals += report.len();
                        std::hint::black_box(report);
                        completed += 1;
                    }
                    Err(error) => {
                        failure = json!({"code":error.code(),"message":error.to_string()});
                        break;
                    }
                }
            }
            let wall_ns = wall_start.elapsed().as_nanos();
            let cpu_ns = thread_cpu_ns()?
                .checked_sub(cpu_start)
                .ok_or_else(|| HarnessError::Input("CPU clock regressed".into()))?;
            emit(
                &json!({"case_id":text(case,"id")?,"repetition":repetition,"status":if failure.is_null(){"SUCCESS"}else{"TYPED_FAILURE"},"execution_mode":mode,"requested_repetitions":repetitions,"requested_batches":batches,"trace_enabled":false,"attempted_batches":attempted,"completed_intervals":completed_intervals,"completed_batches":completed,"completed_days":completed*7,"cpu_clock":"Linux /proc/thread-self/schedstat runtime","cpu_scope":"current thread; consumer is single-threaded","cpu_resolution":"nanosecond representation; scheduler-accounted runtime granularity","cpu_ns":cpu_ns,"wall_ns":wall_ns,"failure":failure}),
            )?;
        }
    }
    Ok(())
}

/// One trace-off sequential trajectory per case.  This mode is intentionally
/// separate from correctness so its observational JSONL cannot alter that API.
#[cfg(feature = "diagnostics")]
fn diagnostics(protocol: &Value) -> Result<(), HarnessError> {
    let params = parameters(protocol)?;
    let scope_overhead_calibration = native_ground_diagnostics_scope_calibration(10_000);
    for case in array(protocol, "cases")? {
        let case_id = text(case, "id")?;
        native_ground_diagnostics_reset();
        let initial = match seed(protocol, case, &params) {
            Ok(state) => state,
            Err(HarnessError::Native(error)) => {
                emit(
                    &json!({"record_kind":"diagnostic_accounting","schema_version":1,"execution_mode":"diagnostics_trace_off","trace_enabled":false,"case_id":case_id,"status":"TYPED_FAILURE","completed_s":0.0,"completed_intervals":0,"failed_interval_work":false,"failure":{"code":error.code(),"message":error.to_string(),"stage":"initialization","rollback_equal":true},"diagnostics":native_ground_diagnostics_snapshot()}),
                )?;
                continue;
            }
            Err(error) => return Err(error),
        };
        let calls = requests(protocol, case, false)?;
        let setting = &array(protocol, "profiles")?[0];
        let mut consumer =
            NativeGroundConsumer::new_with_profile(params.clone(), initial, profile(setting)?)?;
        // Initialization is deliberately outside both trajectory wall time and
        // accounting; each record starts at the consumer's first interval.
        native_ground_diagnostics_reset();
        let mut completed_s = 0.0;
        let mut completed_intervals = 0_u64;
        let mut failure = Value::Null;
        let trajectory_started = Instant::now();
        for call in &calls {
            let before = consumer.clone();
            match consumer.consume(call) {
                Ok(_) => {
                    completed_s = call.start_time_s + call.duration_s;
                    completed_intervals += 1;
                }
                Err(error) => {
                    failure = json!({"code":error.code(),"message":error.to_string(),"interval_id":call.interval.interval_id,"start_s":call.start_time_s,"rollback_equal":consumer==before});
                    break;
                }
            }
        }
        let trajectory_wall_ns = trajectory_started.elapsed().as_nanos();
        emit(
            &json!({"record_kind":"diagnostic_accounting","schema_version":1,"execution_mode":"diagnostics_trace_off","trace_enabled":false,"case_id":case_id,"status":if failure.is_null(){"SUCCESS"}else{"TYPED_FAILURE"},"completed_s":completed_s,"completed_intervals":completed_intervals,"failed_interval_work":!failure.is_null(),"trajectory_wall_ns":trajectory_wall_ns,"wall_scope":"single trace-off consumer loop; excludes seed, protocol decoding, JSON serialization, and calibration","scope_overhead_calibration":scope_overhead_calibration,"failure":failure,"diagnostics":native_ground_diagnostics_snapshot()}),
        )?;
    }
    Ok(())
}
fn validate_matrix(protocol: &Value) -> Result<(), HarnessError> {
    let expected = ["dry_warm", "wet_warm", "frozen_ground", "freeze_thaw"];
    let cases = array(protocol, "cases")?;
    let profiles = array(protocol, "profiles")?;
    let matrix = array(protocol, "matrix")?;
    if cases.len() != 4
        || profiles.len() != 1
        || text(&profiles[0], "id")? != "practical"
        || matrix.len() != 4
    {
        return Err(HarnessError::Input(
            "expected four cases and one practical profile".into(),
        ));
    }
    for id in expected {
        if cases.iter().filter(|c| c["id"] == id).count() != 1
            || matrix
                .iter()
                .filter(|c| c["case"] == id && c["profile"] == "practical")
                .count()
                != 1
        {
            return Err(HarnessError::Input(
                "candidate matrix identity mismatch".into(),
            ));
        }
    }
    Ok(())
}
fn main() -> Result<(), HarnessError> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 {
        return Err(HarnessError::Input(
            "usage: native-ground-joint-campaign PROTOCOL.json correctness|timing|diagnostics"
                .into(),
        ));
    }
    let protocol: Value = serde_json::from_slice(&fs::read(&args[1])?)?;
    validate_matrix(&protocol)?;
    match args[2].as_str() {
        "correctness" => correctness(&protocol),
        "timing" => timing(&protocol, 9, 32, "timing"),
        #[cfg(feature = "diagnostics")]
        "diagnostics" => diagnostics(&protocol),
        _ => Err(HarnessError::Input("unknown mode".into())),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn candidate_matrix_matches_retained_protocol_and_rejects_wrong_profile() {
        let mut protocol: Value =
            serde_json::from_str(include_str!("../../inputs/candidate-protocol.json")).unwrap();
        assert!(validate_matrix(&protocol).is_ok());
        protocol["profiles"][0]["id"] = json!("ref_1e-06_60");
        assert!(validate_matrix(&protocol).is_err());
    }
}
