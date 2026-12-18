from pathlib import Path
import textwrap
p=Path('/workdir/openWEPP-ecohydrology-reset/crates/openwepp-runner/src/hillslope/supplied_native_publication.rs');s=p.read_text();a=s.index('fn validate_v3_phase_body(');b=s.index('fn validate_v3_cold_snow_states(',a);part=s[a:b]
start=part.index('    // The phase daily record');end=part.rindex('    Ok(())');daily=part[start:end]
part=part[:start]+'    validate_v3_phase_daily(clocks, daily)?;\n'+part[end:]
ls=daily.index('    for clock in clocks {');le=daily.index('    let daily_fields = [',ls);loop=daily[ls:le];assert loop.endswith('    }\n');inner=textwrap.dedent(loop[len('    for clock in clocks {\n'):-len('    }\n')])
inner=inner.replace('        continue;','        return Ok(());').replace('    continue;','    return Ok(());')
ns=inner.index('let number =');ne=inner.index('let fields = [',ns);inner=inner[:ns]+inner[ne:]
fs=inner.index('let fields = [');fe=inner.index('let values = fields.map',fs);fields=inner[fs:fe];constant=fields.replace('let fields = [','const V3_PHASE_DAILY_FIELDS: [&str; 16] = [',1)
inner=inner[:fs]+'let fields = V3_PHASE_DAILY_FIELDS;\n'+inner[fe:]
ss=inner.index('let snow = |name|');se=inner.index('let (pre_mass, pre_energy)',ss);inner=inner[:ss]+inner[se:]
inner=inner.replace('number(', 'v3_phase_finite_number(').replace('snow("pre_snow")','v3_phase_snow_mass_energy(phase, "pre_snow")').replace('snow("post_snow")','v3_phase_snow_mass_energy(phase, "post_snow")')
for name in ('mass_residual','mass_scale','energy_residual','energy_scale'):inner=inner.replace(name+' +=','*'+name+' +=')
accum='''fn accumulate_v3_phase_daily(
    clock: &serde_json::Value,
    totals: &mut [f64; 16],
    mass_residual: &mut f64,
    mass_scale: &mut f64,
    energy_residual: &mut f64,
    energy_scale: &mut f64,
) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
'''+textwrap.indent(inner,'    ')+'    Ok(())\n}\n\n'
daily=daily[:ls]+'''    for clock in clocks {
        accumulate_v3_phase_daily(clock, &mut totals, &mut mass_residual, &mut mass_scale, &mut energy_residual, &mut energy_scale)?;
    }
'''+daily[le:]
fs=daily.index('    let daily_fields = [');fe=daily.index('    for (field, expected)',fs);daily=daily[:fs]+'    let daily_fields = V3_PHASE_DAILY_FIELDS;\n'+daily[fe:]
helpers=constant+'\n'+'''fn v3_phase_finite_number(object: &serde_json::Map<String, serde_json::Value>, key: &str) -> Result<f64, NativeDayPublicationError> {
    object.get(key).and_then(serde_json::Value::as_f64).filter(|number| number.is_finite()).ok_or(NativeDayPublicationError::InvalidRequest("sink V3 phase grammar"))
}

fn v3_phase_snow_mass_energy(phase: &serde_json::Map<String, serde_json::Value>, name: &str) -> Result<(f64, f64), NativeDayPublicationError> {
    let snow = phase.get(name).and_then(serde_json::Value::as_object).ok_or(NativeDayPublicationError::InvalidRequest("sink V3 phase grammar"))?;
    Ok((v3_phase_finite_number(snow, "mass_kg_m2")?, v3_phase_finite_number(snow, "enthalpy_j_m2")?))
}

fn validate_v3_phase_daily(clocks: &[serde_json::Value], daily: &serde_json::Map<String, serde_json::Value>) -> Result<(), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
'''+daily+'    Ok(())\n}\n\n'+accum
p.write_text(s[:a]+part+helpers+s[b:])
