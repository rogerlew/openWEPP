from pathlib import Path
import re,textwrap
p=Path('/workdir/openWEPP-ecohydrology-reset/crates/openwepp-runner/src/hillslope/supplied_native_publication.rs');s=p.read_text();art=Path('/workdir/openWEPP-ecohydrology-reset/docs/work-packages/20261217-native-snow-depletion-001/artifacts/root-raw-lint');art.mkdir(exist_ok=True);(art/'before-context.rs').write_text(s)
a=s.index('fn validate_v3_raw_ground_daily(');b=s.index('/// Rebuild the V3 all-clock snow',a);part=s[a:b];part=part[part.index('fn process_v3_raw_ground_daily('):].replace('fn process_v3_raw_ground_daily(','fn validate_v3_raw_ground_daily(',1)
ns=part.index('    let n =');ne=part.index('    let diagnostics =',ns);part=part[:ns]+part[ne:]
cs=part.index('    let ledger_map:');ce=part.index('    let mut totals:',cs);constant=textwrap.dedent(part[cs:ce]).replace('let ledger_map:','const V3_RAW_LEDGER_MAP:',1);part=part[:cs]+part[ce:]
is_=part.index('    let mut totals:');ie=part.index('    for h in 0..24 {',is_);part=part[:is_]+'    let mut accum = V3RawGroundTotals::new(auth);\n'+part[ie:]
ls=part.index('    for h in 0..24 {');le=part.index('    if totals.get(',ls);loop=part[ls:le];assert loop.endswith('    }\n');hour=textwrap.dedent(loop[len('    for h in 0..24 {\n'):-len('    }\n')]);hs=hour.index('validate_v3_raw_ground_hour_shape');hour=hour[hs:]
part=part[:ls]+'''    for hour_index in 0..24 {
        let hour = v3_raw_object(&hours[hour_index])?;
        let partition = v3_raw_object(&partitions[hour_index])?;
        fold_v3_raw_ground_hour(value, clocks, hour, partition, hour_index, &mut accum)?;
    }
'''+part[le:]
fs=part.index('    if totals.get(');fe=part.rindex('    Ok(())');footer=part[fs:fe];part=part[:fs]+'    validate_v3_raw_ground_footer(value, diagnostics, auth, footer, &accum)?;\n'+part[fe:]
# Only accumulator names are qualified; transport phase locals retain their names.
for field in ['totals','renderer_scale','top_conductive','internal_conductive','snow_contact','inward','vin','vout','ingress_m','ingress_h']:
 hour=re.sub(r'\b'+field+r'\b','accum.'+field,hour)
hour=hour.replace('&mut melt','&mut accum.melt').replace('&mut freeze','&mut accum.freeze')
for old,new in [('h','hour_index'),('fg','first_ground'),('sg','second_ground'),('n','number')]:hour=re.sub(r'\b'+old+r'\b',new,hour)
hour=hour.replace('ledger_map','V3_RAW_LEDGER_MAP')
footer=re.sub(r'\bn\b','number',footer).replace('for (key, sum) in &totals','for (key, sum) in totals')
fields=['melt','freeze','vin','vout','ingress_m','ingress_h','top_conductive','internal_conductive','snow_contact']
struct='''struct V3RawGroundTotals<'a> {
    totals: std::collections::BTreeMap<&'a str, f64>,
'''+''.join('    '+x+': f64,\n' for x in fields)+'''    renderer_scale: [f64; 4],
    inward: [(f64, f64); 24],
}

impl<'a> V3RawGroundTotals<'a> {
    fn new(authoritative: &'a serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            totals: authoritative.keys().map(String::as_str).map(|key| (key, 0.)).collect(),
'''+''.join('            '+x+': 0.,\n' for x in fields)+'''            renderer_scale: [0.; 4],
            inward: [(0., 0.); 24],
        }
    }
}

fn v3_raw_ground_number(object: &serde_json::Map<String, serde_json::Value>, key: &str) -> Result<f64, NativeDayPublicationError> {
    object.get(key).and_then(serde_json::Value::as_f64).filter(|value| value.is_finite()).ok_or(NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure"))
}

'''
M='&serde_json::Map<String, serde_json::Value>'
hourfn=f'''fn fold_v3_raw_ground_hour(value: &serde_json::Value, clocks: &[serde_json::Value], hour: {M}, partition: {M}, hour_index: usize, accum: &mut V3RawGroundTotals<'_>) -> Result<(), NativeDayPublicationError> {{
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let number = v3_raw_ground_number;
'''+textwrap.indent(hour,'    ')+'    Ok(())\n}\n\n'
footerfn=f'''fn validate_v3_raw_ground_footer(value: &serde_json::Value, diagnostics: {M}, auth: {M}, footer: {M}, accum: &V3RawGroundTotals<'_>) -> Result<(), NativeDayPublicationError> {{
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let number = v3_raw_ground_number;
    let totals = &accum.totals;
'''+''.join('    let '+x+' = accum.'+x+';\n' for x in fields)+'''    let renderer_scale = accum.renderer_scale;
    let inward = accum.inward;
'''+footer+'    Ok(())\n}\n\n'
p.write_text(s[:a]+constant+'\n'+struct+part+hourfn+footerfn+s[b:]);(art/'extract_raw_context.executed.py').write_bytes(Path(__file__).read_bytes())
