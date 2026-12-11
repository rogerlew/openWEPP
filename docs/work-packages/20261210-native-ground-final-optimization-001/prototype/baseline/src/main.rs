//! Isolated timing adapter for the unchanged default-off native-ground consumer.

use std::{
    fmt, fs,
    hint::black_box,
    io::{self, Write},
    time::Instant,
};

use openwepp_hillslope_orchestrator::{
    NativeGroundBoundary, NativeGroundError, NativeGroundForcing, NativeGroundInterval,
    NativeGroundMassTemperatureSeed, NativeGroundParameters, NativeGroundState,
    project_native_ground_mass_temperature_seed, project_native_ground_soil_phases,
};
use openwepp_runner::{NativeGroundConsumer, NativeGroundRunRequest};
use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};
use serde_json::{Value, json};

const DAYS_PER_TRANSACTION: u64 = 7;
const INTERVALS_PER_DAY: usize = 24;

#[derive(Debug)]
enum BaselineError {
    Io(io::Error),
    Json(serde_json::Error),
    Input(String),
    Native(NativeGroundError),
    Clock(String),
}

impl fmt::Display for BaselineError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(out),
            Self::Json(error) => error.fmt(out),
            Self::Input(error) | Self::Clock(error) => out.write_str(error),
            Self::Native(error) => error.fmt(out),
        }
    }
}

impl std::error::Error for BaselineError {}

impl From<io::Error> for BaselineError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for BaselineError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl From<NativeGroundError> for BaselineError {
    fn from(error: NativeGroundError) -> Self {
        Self::Native(error)
    }
}

fn number(value: &Value, key: &str) -> Result<f64, BaselineError> {
    value[key]
        .as_f64()
        .filter(|number| number.is_finite())
        .ok_or_else(|| BaselineError::Input(format!("missing finite {key}")))
}

fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str, BaselineError> {
    value[key]
        .as_str()
        .ok_or_else(|| BaselineError::Input(format!("missing string {key}")))
}

fn array<'a>(value: &'a Value, key: &str) -> Result<&'a [Value], BaselineError> {
    value[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| BaselineError::Input(format!("missing array {key}")))
}

fn numbers(value: &Value, key: &str) -> Result<Vec<f64>, BaselineError> {
    array(value, key)?
        .iter()
        .map(|entry| {
            entry
                .as_f64()
                .filter(|number| number.is_finite())
                .ok_or_else(|| BaselineError::Input(format!("invalid {key} element")))
        })
        .collect()
}

fn mass(value: f64) -> Result<AreaMass, BaselineError> {
    AreaMass::try_new(value).map_err(|error| BaselineError::Input(error.to_string()))
}

fn temperature(value: f64) -> Result<TemperatureKelvin, BaselineError> {
    TemperatureKelvin::try_new(value).map_err(|error| BaselineError::Input(error.to_string()))
}

fn parameters(protocol: &Value) -> Result<NativeGroundParameters, BaselineError> {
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
    parameters: &NativeGroundParameters,
) -> Result<NativeGroundState, BaselineError> {
    Ok(project_native_ground_mass_temperature_seed(
        parameters,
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

fn requests(protocol: &Value, case: &Value) -> Result<Vec<NativeGroundRunRequest>, BaselineError> {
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
            .ok_or_else(|| BaselineError::Input("neutral must be explicit".into()))?,
    };
    let days = case["repeat_days"]
        .as_u64()
        .ok_or_else(|| BaselineError::Input("repeat_days".into()))?;
    let forcing = array(case, "daily_forcing_intervals")?;
    if days != DAYS_PER_TRANSACTION || forcing.len() != INTERVALS_PER_DAY {
        return Err(BaselineError::Input(
            "baseline protocol requires seven days of 24 intervals".into(),
        ));
    }
    let mut result = Vec::with_capacity(
        usize::try_from(days).map_err(|_| BaselineError::Input("repeat_days too large".into()))?
            * INTERVALS_PER_DAY,
    );
    for day in 0..days {
        for (hour, row) in forcing.iter().enumerate() {
            let interval_id = day
                .checked_mul(
                    u64::try_from(INTERVALS_PER_DAY)
                        .map_err(|_| BaselineError::Input("interval count conversion".into()))?,
                )
                .and_then(|offset| offset.checked_add(u64::try_from(hour).ok()?))
                .and_then(|offset| offset.checked_add(1))
                .ok_or_else(|| BaselineError::Input("interval id overflow".into()))?;
            result.push(NativeGroundRunRequest {
                interval: NativeGroundInterval {
                    interval_id,
                    provider_id: base.provider_id.clone(),
                    area_id: base.area_id.clone(),
                },
                start_time_s: (day as f64) * 86_400.0 + number(row, "start_s")?,
                duration_s: number(row, "duration_s")?,
                boundary: base.clone(),
                trace: false,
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
                        Value::Bool(value) => *value,
                        _ => return Err(BaselineError::Input("terminal_packet".into())),
                    },
                },
            });
        }
    }
    if result.len() != 168 {
        return Err(BaselineError::Input("baseline request count".into()));
    }
    Ok(result)
}

fn thread_cpu_ns() -> Result<u64, BaselineError> {
    fs::read_to_string("/proc/thread-self/schedstat")?
        .split_whitespace()
        .next()
        .ok_or_else(|| BaselineError::Clock("empty schedstat".into()))?
        .parse()
        .map_err(|_| BaselineError::Clock("invalid schedstat runtime".into()))
}

fn emit(value: &Value) -> Result<(), BaselineError> {
    let mut output = io::stdout().lock();
    serde_json::to_writer(&mut output, value)?;
    writeln!(output)?;
    output.flush()?;
    Ok(())
}

fn state_json(
    state: &NativeGroundState,
    parameters: &NativeGroundParameters,
) -> Result<Value, BaselineError> {
    let phases = project_native_ground_soil_phases(state, parameters)?;
    Ok(json!({
        "litter": {"liquid_kg_m2":state.litter.liquid.as_kg_m2(),"ice_kg_m2":state.litter.ice.as_kg_m2(),"enthalpy_j_m2":state.litter.enthalpy.as_j_m2(),"temperature_k":state.litter.temperature.as_kelvin()},
        "soil": state.soil.iter().zip(phases).map(|(layer, phase)| json!({"total_water_kg_m2":layer.total_water.as_kg_m2(),"liquid_kg_m2":phase.liquid.as_kg_m2(),"ice_kg_m2":phase.ice.as_kg_m2(),"enthalpy_j_m2":layer.enthalpy.as_j_m2(),"temperature_k":layer.temperature.as_kelvin()})).collect::<Vec<_>>(),
    }))
}

fn request_json(request: &NativeGroundRunRequest) -> Value {
    let b = &request.boundary;
    let f = &request.forcing;
    json!({
        "interval_id":request.interval.interval_id,"provider_id":request.interval.provider_id,"area_id":request.interval.area_id,"start_s":request.start_time_s,"duration_s":request.duration_s,"trace":request.trace,
        "boundary":{"provider_id":b.provider_id,"area_id":b.area_id,"pai":b.pai,"canopy_provider_id":b.canopy_provider_id,"pressure_pa":b.pressure_pa,"wind_m_s":b.wind_m_s,"reference_height_m":b.reference_height_m,"displacement_m":b.displacement_m,"momentum_roughness_m":b.momentum_roughness_m,"ground_roughness_m":b.ground_roughness_m,"vis_albedo":b.vis_albedo,"nir_albedo":b.nir_albedo,"emissivity":b.emissivity,"neutral":b.neutral},
        "forcing":{"temperature_k":f.boundary_temperature.as_kelvin(),"specific_humidity_kg_kg":f.specific_humidity_kg_kg,"sw_direct_vis_w_m2":f.sw_direct_vis_w_m2,"sw_diffuse_vis_w_m2":f.sw_diffuse_vis_w_m2,"sw_direct_nir_w_m2":f.sw_direct_nir_w_m2,"sw_diffuse_nir_w_m2":f.sw_diffuse_nir_w_m2,"lw_down_w_m2":f.lw_down_w_m2,"rain_kg_m2_s":f.rain_kg_m2_s,"ground_snow_kg_m2":f.ground_snow_kg_m2,"terminal_packet":f.terminal_packet}
    })
}

fn describe(protocol: &Value, case_id: &str) -> Result<Value, BaselineError> {
    let case = array(protocol, "cases")?
        .iter()
        .find(|candidate| candidate["id"].as_str() == Some(case_id))
        .ok_or_else(|| BaselineError::Input("unknown case id".into()))?;
    let parameters = parameters(protocol)?;
    let initial = seed(protocol, case, &parameters)?;
    let calls = requests(protocol, case)?;
    Ok(
        json!({"case_id":case_id,"mode":"DESCRIBE_ONLY_NO_SIMULATION","parameters":{"litter_depth_m":parameters.litter_depth_m,"litter_dry_density_kg_m3":parameters.litter_dry_density_kg_m3,"litter_specific_heat_j_kg_k":parameters.litter_specific_heat_j_kg_k,"soil_depth_m":parameters.soil_depth_m,"soil_porosity":parameters.soil_porosity,"soil_solid_heat_capacity_j_m3_k":parameters.soil_solid_heat_capacity_j_m3_k,"soil_suction_m":parameters.soil_suction_m,"soil_b":parameters.soil_b,"soil_solid_k_w_m_k":parameters.soil_solid_k_w_m_k,"soil_dry_k_w_m_k":parameters.soil_dry_k_w_m_k},"projected_initial_state":state_json(&initial, &parameters)?,"request_count":calls.len(),"requests":calls.iter().map(request_json).collect::<Vec<_>>() }),
    )
}

fn run(protocol: &Value, case_id: &str, iterations: u64) -> Result<Value, BaselineError> {
    if array(protocol, "cases")?.len() != 4 {
        return Err(BaselineError::Input(
            "baseline protocol requires four cases".into(),
        ));
    }
    if iterations == 0 {
        return Err(BaselineError::Input("iterations must be positive".into()));
    }
    let case = array(protocol, "cases")?
        .iter()
        .find(|candidate| candidate["id"].as_str() == Some(case_id))
        .ok_or_else(|| BaselineError::Input("unknown case id".into()))?;
    let parameters = parameters(protocol)?;
    let initial = seed(protocol, case, &parameters)?;
    // Build and validate the complete 168-request transaction before either clock starts.
    let calls = requests(protocol, case)?;
    let cpu_start = thread_cpu_ns()?;
    let wall_start = Instant::now();
    let mut completed_transactions = 0_u64;
    let mut accepted_steps = 0_u64;
    let mut failure = Value::Null;
    let mut last_reports = None;
    for _ in 0..iterations {
        let mut consumer = match NativeGroundConsumer::new(parameters.clone(), initial.clone()) {
            Ok(consumer) => consumer,
            Err(error) => {
                failure = json!({"code":error.code(),"message":error.to_string()});
                break;
            }
        };
        match consumer.consume_batch(&calls) {
            Ok(reports) => {
                let steps = reports.iter().try_fold(0_u64, |total, report| {
                    total
                        .checked_add(u64::try_from(report.receipt.accepted_steps).map_err(
                            |_| BaselineError::Input("accepted step count conversion".into()),
                        )?)
                        .ok_or_else(|| BaselineError::Input("accepted step count overflow".into()))
                })?;
                accepted_steps = accepted_steps.checked_add(steps).ok_or_else(|| {
                    BaselineError::Input("accepted step aggregate overflow".into())
                })?;
                black_box(&reports);
                last_reports = Some(reports);
                completed_transactions =
                    completed_transactions.checked_add(1).ok_or_else(|| {
                        BaselineError::Input("completed transaction count overflow".into())
                    })?;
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
        .ok_or_else(|| BaselineError::Clock("CPU clock regressed".into()))?;
    let completed_days = completed_transactions
        .checked_mul(DAYS_PER_TRANSACTION)
        .ok_or_else(|| BaselineError::Input("completed day count overflow".into()))?;
    // Complete deterministic Debug representation; formatting/digest after clocks.
    // FNV is an output-repeatability check, not cryptographic custody.
    let digest = last_reports.as_ref().map(|reports| {
        let bytes = format!("{reports:?}");
        let h = bytes.bytes().fold(0xcbf29ce484222325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        format!("{h:016x}")
    });
    Ok(json!({
        "case_id": case_id,
        "iterations": iterations,
        "completed_days": if failure.is_null() {completed_days}else{0},
        "output_digest":digest,
        "output_digest_algorithm":"FNV-1a64 of complete last reports Debug after both clocks",
        "cpu_clock": "Linux /proc/thread-self/schedstat current single thread",
        "cpu_ns": cpu_ns,
        "wall_clock": "std::time::Instant",
        "wall_ns": wall_ns,
        "status": if failure.is_null() { "SUCCESS" } else { "TYPED_FAILURE" },
        "failure": failure,
        "work": {
            "accepted_steps": accepted_steps,
            "rejected_steps": "NOT_EXPOSED",
            "event_counts": "NOT_EXPOSED"
        }
    }))
}

fn parse_iterations(value: &str) -> Result<u64, BaselineError> {
    value
        .parse()
        .map_err(|_| BaselineError::Input("iterations must be an unsigned integer".into()))
}

fn main() -> Result<(), BaselineError> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 {
        return Err(BaselineError::Input(
            "usage: native-ground-baseline PROTOCOL.json CASE_ID ITERATIONS".into(),
        ));
    }
    if args[1] == "--describe" {
        let protocol: Value = serde_json::from_slice(&fs::read(&args[2])?)?;
        return emit(&describe(&protocol, &args[3])?);
    }
    let protocol: Value = serde_json::from_slice(&fs::read(&args[1])?)?;
    emit(&run(&protocol, &args[2], parse_iterations(&args[3])?)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn protocol() -> Value {
        serde_json::from_str(include_str!("../../../inputs/baseline-protocol.json")).unwrap()
    }

    #[test]
    fn frozen_protocol_builds_complete_transactions() {
        let protocol = protocol();
        assert_eq!(array(&protocol, "cases").unwrap().len(), 4);
        for case in array(&protocol, "cases").unwrap() {
            let calls = requests(&protocol, case).unwrap();
            assert_eq!(calls.len(), 168);
            assert_eq!(calls.first().unwrap().interval.interval_id, 1);
            assert_eq!(calls.last().unwrap().interval.interval_id, 168);
            for pair in calls.windows(2) {
                assert_eq!(
                    pair[0].start_time_s + pair[0].duration_s,
                    pair[1].start_time_s
                );
            }
        }
    }

    #[test]
    fn selection_and_iteration_guards_are_fail_closed() {
        let protocol = protocol();
        assert!(matches!(
            run(&protocol, "missing", 1),
            Err(BaselineError::Input(_))
        ));
        assert!(matches!(
            run(&protocol, "dry_warm", 0),
            Err(BaselineError::Input(_))
        ));
        assert!(matches!(
            parse_iterations("not-a-number"),
            Err(BaselineError::Input(_))
        ));
    }
}
