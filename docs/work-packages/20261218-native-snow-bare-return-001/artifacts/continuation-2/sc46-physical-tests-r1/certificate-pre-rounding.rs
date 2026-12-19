fn wet_thermal_candidate_certificate(
    start: &NativeGroundState,
    end: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    step_s: f64,
) -> Result<bool, TrialFailure> {
    let rates = stage_rates(start, p, b, f, rain)?;
    match wet_thermal_step_limit(start, p, b, f, rain, &rates)? {
        WetThermalSupport::NotApplicable => return Ok(true),
        WetThermalSupport::Rejected => return Ok(false),
        WetThermalSupport::Limited(_) => {}
    }
    let start_mass = start.litter.total_water.as_kg_m2();
    let end_mass = end.litter.total_water.as_kg_m2();
    if end_mass != start_mass {
        return Ok(false);
    }
    let frozen = start.litter.liquid.as_kg_m2() == 0.0 && start.litter.ice.as_kg_m2() == start_mass;
    if !(step_s.is_finite() && step_s > 0.0) {
        return Ok(false);
    }
    let g_start = start.litter.enthalpy.as_j_m2() - LF * start_mass;
    let g_end = end.litter.enthalpy.as_j_m2() - LF * end_mass;
    let start_temperature = start.litter.temperature.as_kelvin();
    let litter_crossing = if frozen {
        start.litter.enthalpy.as_j_m2() < 0.0 && end.litter.enthalpy.as_j_m2() >= 0.0
    } else {
        g_start > 0.0 && g_end <= 0.0
    };
    let mut tau = step_s;
    if litter_crossing {
        let boundary = if frozen { 0.0 } else { LF * start_mass };
        let denominator = end.litter.enthalpy.as_j_m2() - start.litter.enthalpy.as_j_m2();
        let crossing_time = step_s * (boundary - start.litter.enthalpy.as_j_m2()) / denominator;
        if crossing_time > 0.0 && crossing_time <= step_s {
            tau = tau.min(crossing_time);
        }
    }
    for (index, (before, after)) in start.soil.iter().zip(&end.soil).enumerate() {
        let boundary = LF * before.total_water.as_kg_m2();
        let denominator = after.enthalpy.as_j_m2() - before.enthalpy.as_j_m2();
        if before.enthalpy.as_j_m2() > boundary && after.enthalpy.as_j_m2() <= boundary {
            let crossing_time = step_s * (boundary - before.enthalpy.as_j_m2()) / denominator;
            if crossing_time > 0.0 && crossing_time <= step_s {
                tau = tau.min(crossing_time);
            }
        }
        let _ = index;
    }
    let fraction = tau / step_s;
    let litter_enthalpy = start.litter.enthalpy.as_j_m2()
        + fraction * (end.litter.enthalpy.as_j_m2() - start.litter.enthalpy.as_j_m2());
    let (prefix_temperature, _, _) = litter_inverse(litter_enthalpy, start_mass, 0.0, p)?;
    let (low, high) = (
        start_temperature.min(prefix_temperature),
        start_temperature.max(prefix_temperature),
    );
    if !(if frozen { 250.0 } else { TF }..=if frozen { TF } else { 320.0 }).contains(&low)
        || !(if frozen { 250.0 } else { TF }..=if frozen { TF } else { 320.0 }).contains(&high)
    {
        return Ok(false);
    }
    for (index, (before, after)) in start.soil.iter().zip(&end.soil).enumerate() {
        let (before_w, before_i, _) = soil_phase(
            before.temperature.as_kelvin(),
            before.total_water.as_kg_m2(),
            p,
            index,
        )?;
        let prefix_enthalpy = before.enthalpy.as_j_m2()
            + fraction * (after.enthalpy.as_j_m2() - before.enthalpy.as_j_m2());
        let (prefix_temperature, after_w, after_i) =
            soil_inverse(prefix_enthalpy, before.total_water.as_kg_m2(), p, index)?;
        if before_i != 0.0
            || after_i != 0.0
            || before_w != after_w
            || !(TF..=320.0).contains(&before.temperature.as_kelvin())
            || !(TF..=320.0).contains(&prefix_temperature)
        {
            return Ok(false);
        }
    }
    let availability = 0.5 * (1.0 - (std::f64::consts::PI * start_mass / rates.cap).cos());
    let lower = availability * qsat(high, b.pressure_pa, frozen)?;
    let upper = qsat(low, b.pressure_pa, frozen)?;
    Ok(lower <= f.specific_humidity_kg_kg && f.specific_humidity_kg_kg <= upper)
}
