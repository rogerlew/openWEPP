from pathlib import Path
import textwrap
p=Path('/workdir/openWEPP-ecohydrology-reset/crates/openwepp-runner/src/hillslope/supplied_native_publication.rs');s=p.read_text();a=s.index('fn validate_v3_phase_body(');b=s.index('const V3_PHASE_DAILY_FIELDS',a);part=s[a:b]
fs=part.index('    let daily_fields: &[&str] = &[');fe=part.index('    if daily.len()',fs);fields=part[fs:fe];constant=textwrap.dedent(fields).replace('let daily_fields:','const V3_PHASE_DAILY_GRAMMAR_FIELDS:',1)
part=part[:fs]+'    let daily_fields = V3_PHASE_DAILY_GRAMMAR_FIELDS;\n'+part[fe:]
ls=part.index('    let mut phase_count = 0;');le=part.index('    let first = clocks',ls);loop=part[ls:le];part=part[:ls]+'    let (phase_count, actual_phase_ids) = validate_v3_phase_sequence(value, clocks)?;\n'+part[le:]
hs=loop.index('        let object = clock.as_object()');he=loop.index('        match kind {',hs);header=textwrap.dedent(loop[hs:he]);loop=loop[:hs]+'''        let V3PhaseClockHeader { object, kind, body, identity, ordinal, start, end } =
            validate_v3_phase_clock_header(value, clock, clock_index, &mut previous_end, previous_post_snow, previous_post_cover)?;
        let identity_fields = V3_CLOCK_IDENTITY_FIELDS;
'''+loop[he:]
cs=header.index('let identity_fields: &[&str] = &[');ce=header.index('if identity.len()',cs);ident_fields=header[cs:ce];ident_constant=ident_fields.replace('let identity_fields:','const V3_CLOCK_IDENTITY_FIELDS:',1)
header=header[:cs]+'let identity_fields = V3_CLOCK_IDENTITY_FIELDS;\n'+header[ce:];header=header.replace('previous_end = Some(end);','*previous_end = Some(end);')
cs=header.index('    let same_cover_material =');ce=header.index('    if !same_cover_material',cs);closure=header[cs:ce]
header=header[:cs]+header[ce:];header=header.replace('same_cover_material(', 'v3_same_cover_material(')
closure=closure.replace('    let same_cover_material = |left: &serde_json::Value, right: &serde_json::Value| {','fn v3_same_cover_material(left: &serde_json::Value, right: &serde_json::Value) -> bool {',1);assert closure.endswith('    };\n');closure=closure[:-len('    };\n')]+'}\n\n';lines=closure.splitlines();closure=lines[0]+'\n'+textwrap.dedent('\n'.join(lines[1:-2]))+'\n}\n\n' if False else closure
M="&'a serde_json::Map<String, serde_json::Value>"
struct=f'''struct V3PhaseClockHeader<'a> {{
    object: {M},
    kind: Option<&'a str>,
    body: {M},
    identity: {M},
    ordinal: u64,
    start: u64,
    end: u64,
}}

'''
header_fn='''fn validate_v3_phase_clock_header<'a>(
    value: &serde_json::Value,
    clock: &'a serde_json::Value,
    clock_index: usize,
    previous_end: &mut Option<u64>,
    previous_post_snow: Option<&serde_json::Value>,
    previous_post_cover: Option<&serde_json::Value>,
) -> Result<V3PhaseClockHeader<'a>, NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
'''+textwrap.indent(header,'    ')+'''    Ok(V3PhaseClockHeader { object, kind, body, identity, ordinal, start, end })
}

'''
loop_fn='''fn validate_v3_phase_sequence(value: &serde_json::Value, clocks: &[serde_json::Value]) -> Result<(usize, Vec<serde_json::Value>), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
'''+loop+'    Ok((phase_count, actual_phase_ids))\n}\n\n'
p.write_text(s[:a]+constant+'\n'+ident_constant+'\n'+struct+part+loop_fn+header_fn+closure+s[b:])
