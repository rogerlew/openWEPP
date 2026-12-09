//! Package-owned executable.  It is intentionally inert until explicitly invoked.
use native_ground_cost_diagnostic::{
    control_core as control, control_runner, instrumented_core as instrumented, instrumented_runner,
};
use openwepp_unit_boundary::{AreaMass, TemperatureKelvin};
use serde_json::{Value, json};
use std::{collections::BTreeMap, env, fs, hint::black_box, process, time::Instant};

fn thread_cpu_ns() -> Result<u64, String> {
    fs::read_to_string("/proc/thread-self/schedstat")
        .map_err(|x| x.to_string())?
        .split_whitespace()
        .next()
        .ok_or_else(|| "schedstat cpu".to_string())?
        .parse()
        .map_err(|x| format!("schedstat cpu: {x}"))
}
fn cpu_delta(after: u64, before: u64) -> Result<u64, String> {
    after
        .checked_sub(before)
        .ok_or_else(|| "thread CPU clock moved backwards".to_string())
}
fn timed(mut operation: impl FnMut() -> Result<(), String>) -> Result<Value, String> {
    let mut count = 1_u64;
    let mut calibration = Vec::new();
    loop {
        let wall = Instant::now();
        let cpu = thread_cpu_ns()?;
        for _ in 0..count {
            operation()?;
        }
        let wall_ns = wall.elapsed().as_nanos();
        let cpu_ns = cpu_delta(thread_cpu_ns()?, cpu)?;
        calibration.push(json!({"calls":count,"wall_ns":wall_ns,"thread_cpu_ns":cpu_ns}));
        if wall_ns >= 50_000_000 || count >= (1 << 28) {
            break;
        }
        count *= 2;
    }
    let mut reps = Vec::new();
    for _ in 0..7 {
        let wall = Instant::now();
        let cpu = thread_cpu_ns()?;
        for _ in 0..count {
            operation()?;
        }
        reps.push(json!({"calls":count,"wall_ns":wall.elapsed().as_nanos(),"thread_cpu_ns":cpu_delta(thread_cpu_ns()?,cpu)?}));
    }
    let mut empty_loop_repetitions = Vec::new();
    for _ in 0..7 {
        let wall = Instant::now();
        let cpu = thread_cpu_ns()?;
        for _ in 0..count {
            black_box(());
        }
        empty_loop_repetitions.push(json!({"calls":count,"wall_ns":wall.elapsed().as_nanos(),"thread_cpu_ns":cpu_delta(thread_cpu_ns()?,cpu)?}));
    }
    let cap_below_50ms = count >= (1 << 28)
        && calibration
            .last()
            .is_some_and(|x| x["wall_ns"].as_u64().is_some_and(|n| n < 50_000_000));
    let schedstat_clock_probe_ns = (0..8)
        .map(|_| thread_cpu_ns())
        .collect::<Result<Vec<_>, _>>()?;
    Ok(
        json!({"calibration":calibration,"selected_calls":count,"cap_below_50ms":cap_below_50ms,"repetitions":reps,"empty_loop_repetitions":empty_loop_repetitions,"schedstat_clock_probe_ns":schedstat_clock_probe_ns,"scope":"prebuilt references; no JSON/trace/timer in timed body"}),
    )
}

fn number(value: &Value, key: &str) -> Result<f64, String> {
    value[key]
        .as_f64()
        .filter(|x| x.is_finite())
        .ok_or_else(|| format!("missing finite {key}"))
}
fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    value[key]
        .as_str()
        .ok_or_else(|| format!("missing string {key}"))
}
fn values<'a>(value: &'a Value, key: &str) -> Result<&'a [Value], String> {
    value[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("missing array {key}"))
}
fn mass(value: f64) -> Result<AreaMass, String> {
    AreaMass::try_new(value).map_err(|x| x.to_string())
}
fn temp(value: f64) -> Result<TemperatureKelvin, String> {
    TemperatureKelvin::try_new(value).map_err(|x| x.to_string())
}

macro_rules! run_case {
    ($core:ident, $runner:ident, $protocol:expr, $case:expr, $primitive:expr) => {{
        let geometry = &$protocol["geometry"];
        let depths: Vec<f64> = values(geometry, "soil_layer_depths_m")?
            .iter()
            .map(|x| x.as_f64().ok_or_else(|| "depth".to_string()))
            .collect::<Result<_, _>>()?;
        let count = depths.len();
        let parameters = $core::NativeGroundParameters {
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
        };
        let soils = values(geometry, "soil_total_water_kg_m2")?
            .iter()
            .map(|x| mass(x.as_f64().ok_or_else(|| "soil mass".to_string())?))
            .collect::<Result<Vec<_>, _>>()?;
        let temperatures = values($case, "initial_soil_temperature_k")?
            .iter()
            .map(|x| temp(x.as_f64().ok_or_else(|| "soil temperature".to_string())?))
            .collect::<Result<Vec<_>, _>>()?;
        let state = $core::project_native_ground_mass_temperature_seed(
            &parameters,
            &$core::NativeGroundMassTemperatureSeed {
                litter_total_water: mass(number($case, "initial_litter_total_mass_kg_m2")?)?,
                litter_temperature: temp(number($case, "initial_litter_temperature_k")?)?,
                litter_liquid_fraction_at_freezing: None,
                soil_total_water: soils,
                soil_temperature: temperatures,
            },
        )
        .map_err(|x| x.to_string())?;
        let boundary_json = &$protocol["boundary"];
        let boundary = $core::NativeGroundBoundary {
            provider_id: text($case, "provider_id")?.into(),
            area_id: text($case, "area_id")?.into(),
            pai: number(boundary_json, "pai")?,
            canopy_provider_id: None,
            pressure_pa: number(boundary_json, "pressure_pa")?,
            wind_m_s: number(boundary_json, "wind_m_s")?,
            reference_height_m: number(boundary_json, "reference_height_m")?,
            displacement_m: number(boundary_json, "displacement_m")?,
            momentum_roughness_m: number(boundary_json, "momentum_roughness_m")?,
            ground_roughness_m: number(boundary_json, "ground_roughness_m")?,
            vis_albedo: number(boundary_json, "vis_albedo")?,
            nir_albedo: number(boundary_json, "nir_albedo")?,
            emissivity: number(boundary_json, "emissivity")?,
            neutral: boundary_json["neutral"]
                .as_bool()
                .ok_or_else(|| "neutral".to_string())?,
        };
        let mut consumer = $runner::NativeGroundConsumer::new_with_profile(
            parameters.clone(),
            state,
            $core::NativeGroundNumericalProfile::practical(),
        )
        .map_err(|x| x.to_string())?;
        let mut output = Vec::new(); let mut samples = Vec::new();
        let mut accepted_fine_steps = 0_usize;
        let mut events: BTreeMap<String, usize> = BTreeMap::new();
        for day in 0_u64..7 {
            let day_f = f64::from(u32::try_from(day).map_err(|_| "day index".to_string())?);
            for (hour, row) in values($case, "daily_forcing_intervals")?.iter().enumerate() {
                let request = $runner::NativeGroundRunRequest {
                    interval: $core::NativeGroundInterval {
                        interval_id: day * 24 + hour as u64 + 1,
                        provider_id: boundary.provider_id.clone(),
                        area_id: boundary.area_id.clone(),
                    },
                    start_time_s: day_f * 86_400.0 + number(row, "start_s")?,
                    duration_s: number(row, "duration_s")?,
                    boundary: boundary.clone(),
                    trace: true,
                    forcing: $core::NativeGroundForcing {
                        boundary_temperature: temp(number(row, "temperature_k")?)?,
                        specific_humidity_kg_kg: number(row, "specific_humidity_kg_kg")?,
                        sw_direct_vis_w_m2: number(row, "sw_direct_vis_w_m2")?,
                        sw_diffuse_vis_w_m2: number(row, "sw_diffuse_vis_w_m2")?,
                        sw_direct_nir_w_m2: number(row, "sw_direct_nir_w_m2")?,
                        sw_diffuse_nir_w_m2: number(row, "sw_diffuse_nir_w_m2")?,
                        lw_down_w_m2: number(row, "lw_down_w_m2")?,
                        rain_kg_m2_s: number(boundary_json, "rain_kg_m2_s")?,
                        ground_snow_kg_m2: number(boundary_json, "ground_snow_kg_m2")?,
                        terminal_packet: false,
                    },
                };
                let report = consumer.consume(&request).map_err(|x| x.to_string())?;
            let absolute_hour = usize::try_from(day * 24 + u64::try_from(hour).map_err(|_| "hour".to_string())?).map_err(|_| "hour".to_string())?;
            if $primitive && [0_usize,6,12,18,48,84,120,167].contains(&absolute_hour) {
                let pre = report.trace.first().ok_or_else(|| "missing trace sample".to_string())?.pre.clone();
                let forcing = request.forcing.clone(); let bound = request.boundary.clone(); let h = 1.0_f64;
                let mut inverse = Vec::new();
                for layer in 0..pre.soil.len() { let enthalpy=pre.soil[layer].enthalpy.as_j_m2(); let total=pre.soil[layer].total_water.as_kg_m2(); let timing=timed(|| { let result=$core::diagnostic_soil_inverse(black_box(enthalpy),black_box(total),black_box(&parameters),black_box(layer)).map_err(|x| x.to_string())?; black_box(result); Ok(()) })?; inverse.push(json!({"layer":layer,"enthalpy_j_m2":enthalpy,"total_water_kg_m2":total,"timing":timing})); }
                let elementary = timed(|| { let result=$core::diagnostic_elementary_outcome(black_box(&pre),black_box(&parameters),black_box(&bound),black_box(&forcing),black_box(h)).map_err(|x| x.to_string())?; black_box(result); Ok(()) })?;
                let outcome=$core::diagnostic_elementary_outcome(&pre,&parameters,&bound,&forcing,h).map_err(|x| x.to_string())?;
                samples.push(json!({"hour":absolute_hour,"h_s":h,"prestate_debug":format!("{pre:?}"),"forcing_debug":format!("{forcing:?}"),"boundary_debug":format!("{bound:?}"),"parameters_debug":format!("{parameters:?}"),"inverse_operands":inverse,"elementary_outcome":format!("{outcome:?}"),"elementary":elementary}));
            }
                accepted_fine_steps += report.trace.len();
                for step in &report.trace {
                    for event in &step.event_keys {
                        *events.entry(format!("{event:?}")).or_default() += 1;
                    }
                }
                output.push(format!("{report:?}"));
            }
        }
        (output, samples, accepted_fine_steps, events)
    }};
}

fn paired(protocol: &Value) -> Result<Value, String> {
    let mut cases = Vec::new();
    for case in values(protocol, "cases")? {
        let (left, _, left_steps, left_events) =
            run_case!(control, control_runner, protocol, case, false);
        instrumented::reset_native_ground_cost_counters();
        let (right, _, right_steps, right_events) =
            run_case!(instrumented, instrumented_runner, protocol, case, false);
        let mismatch = left.iter().zip(&right).position(|(a, b)| a != b);
        if mismatch.is_some()
            || left.len() != 168
            || right.len() != 168
            || left_steps != right_steps
            || left_events != right_events
        {
            return Err(format!(
                "exact paired mismatch {} {:?}",
                text(case, "id")?,
                mismatch
            ));
        }
        let c = instrumented::native_ground_cost_counters();
        cases.push(json!({"case_id": text(case, "id")?, "hourly_reports": left.len(), "exact": true, "accepted_fine_steps":right_steps, "events":right_events, "counters":{"proposals":c.proposals,"accepted_proposals":c.accepted_proposals,"rejected_fine_support":c.rejected_fine_support,"rejected_localization_support":c.rejected_localization_support,"rejected_coarse_support":c.rejected_coarse_support,"rejected_lte":c.rejected_lte,"cfl_limit_evaluations":c.cfl_limit_evaluations,"proposal_limited_by_cfl":c.proposal_limited_by_cfl,"proposal_limited_by_cap":c.proposal_limited_by_cap,"proposal_limited_by_remaining":c.proposal_limited_by_remaining,"proposal_limited_by_carried":c.proposal_limited_by_carried,"elementary_coarse":c.elementary_coarse,"elementary_fine":c.elementary_fine,"elementary_localization":c.elementary_localization,"soil_inverse_calls":c.soil_inverse_calls,"soil_inverse_bisection_iterations":c.soil_inverse_bisection_iterations,"soil_phase_evaluations":c.soil_phase_evaluations,"litter_inverse_calls":c.litter_inverse_calls}}));
    }
    Ok(
        json!({"kind":"paired_equivalence", "cases":cases, "sample_hours_requested":[0,6,12,18,48,84,120,167], "note":"this paired command emits no timed measurements"}),
    )
}

fn primitive(protocol: &Value) -> Result<Value, String> {
    let clock_start = Instant::now();
    let mut previous = thread_cpu_ns()?;
    let mut increments = Vec::new();
    let mut zero_reads = 0_u64;
    while clock_start.elapsed().as_millis() < 100 {
        let current = thread_cpu_ns()?;
        let delta = cpu_delta(current, previous)?;
        if delta > 0 {
            increments.push(delta);
        } else {
            zero_reads += 1;
        }
        previous = current;
    }
    if increments.is_empty() {
        return Err("schedstat probe observed no CPU advancement".into());
    }
    let clock = json!({"source":"Linux /proc/thread-self/schedstat first field; ns units, scheduler-updated", "probe_wall_ns":clock_start.elapsed().as_nanos(), "positive_increments_ns":increments,"zero_reads":zero_reads,"interpretation":"observed accounting updates, not guaranteed timer resolution"});
    let mut cases = Vec::new();
    for case in values(protocol, "cases")? {
        let (_, samples, _, _) = run_case!(control, control_runner, protocol, case, true);
        cases.push(json!({"case_id":text(case,"id")?,"samples":samples}));
    }
    Ok(
        json!({"kind":"primitive_benchmark","clock_probe":clock,"cases":cases,"inverse_note":"H/M are hourly reconstruction operands, not candidate distribution samples"}),
    )
}

fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() != 3 || !["paired", "primitive"].contains(&args[1].as_str()) {
        eprintln!("usage: native_ground_cost_driver paired|primitive <protocol.json>");
        process::exit(2);
    }
    let result = fs::read_to_string(&args[2])
        .map_err(|x| x.to_string())
        .and_then(|x| serde_json::from_str::<Value>(&x).map_err(|x| x.to_string()))
        .and_then(|x| {
            if args[1] == "paired" {
                paired(&x)
            } else {
                primitive(&x)
            }
        });
    match result {
        Ok(value) => println!("{}", serde_json::to_string(&value).expect("serializable")),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}
