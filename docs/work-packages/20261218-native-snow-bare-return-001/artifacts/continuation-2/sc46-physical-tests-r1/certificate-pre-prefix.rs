fn wet_thermal_candidate_certificate(
    start: &NativeGroundState,
    end: &NativeGroundState,
    p: &NativeGroundParameters,
    b: &NativeGroundBoundary,
    f: &NativeGroundForcing,
    rain: Option<&NativeGroundHourlyRainReceipt>,
    _step_s: f64, // Signature adapter only; historical certificate did not inspect h.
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
    let g_start = start.litter.enthalpy.as_j_m2() - LF * start_mass;
    let g_end = end.litter.enthalpy.as_j_m2() - LF * end_mass;
    let start_temperature = start.litter.temperature.as_kelvin();
    let crossing = if frozen {
        start.litter.enthalpy.as_j_m2() < 0.0 && end.litter.enthalpy.as_j_m2() >= 0.0
    } else {
        g_start > 0.0 && g_end <= 0.0
    };
    let (low, high) = if crossing {
        (TF.min(start_temperature), TF.max(start_temperature))
    } else {
        (
            start_temperature.min(end.litter.temperature.as_kelvin()),
            start_temperature.max(end.litter.temperature.as_kelvin()),
        )
    };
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
        let (after_w, after_i, _) = soil_phase(
            after.temperature.as_kelvin(),
            after.total_water.as_kg_m2(),
            p,
            index,
        )?;
        if before_i != 0.0
            || after_i != 0.0
            || before_w != after_w
            || !(TF..=320.0).contains(&before.temperature.as_kelvin())
            || !(TF..=320.0).contains(&after.temperature.as_kelvin())
        {
            return Ok(false);
        }
    }
    let availability = 0.5 * (1.0 - (std::f64::consts::PI * start_mass / rates.cap).cos());
    let lower = availability * qsat(high, b.pressure_pa, frozen)?;
    let upper = qsat(low, b.pressure_pa, frozen)?;
    Ok(lower <= f.specific_humidity_kg_kg && f.specific_humidity_kg_kg <= upper)
}
