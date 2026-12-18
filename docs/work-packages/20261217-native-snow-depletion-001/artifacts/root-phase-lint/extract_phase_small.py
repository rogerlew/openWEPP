from pathlib import Path
import textwrap,re
p=Path('/workdir/openWEPP-ecohydrology-reset/crates/openwepp-runner/src/hillslope/supplied_native_publication.rs');s=p.read_text();helpers=[];M='&serde_json::Map<String, serde_json::Value>';V='&serde_json::Value'
def bounds(name):
 a=s.index('fn '+name+'(');m=re.search(r'^fn ',s[a+3:],re.M);b=a+3+m.start() if m else len(s);return a,b
# Move grammar tables, leaving all checks at the same execution point.
for func,names in [('validate_v3_phase_sequence',{'cold_fields':'V3_COLD_CLOCK_FIELDS'}),('validate_v3_phase_ground_states',{'ground_fields':'V3_PHASE_GROUND_FIELDS','state_fields':'V3_PHASE_GROUND_STATE_FIELDS','litter_fields':'V3_PHASE_LITTER_FIELDS','soil_fields':'V3_PHASE_SOIL_FIELDS'})]:
 a,b=bounds(func);part=s[a:b]
 for old,new in names.items():
  pattern=r'(?m)^(\s*)let '+old+r': &\[&str\] = &\[(.*?)\];'
  match=re.search(pattern,part,re.S);assert match,old
  indent=match.group(1);statement=match.group(0);constant=textwrap.dedent(statement).lstrip().replace('let '+old+':','const '+new+':',1)
  helpers.append(constant+'\n\n');part=part[:match.start()]+indent+'let '+old+' = '+new+';'+part[match.end():]
 s=s[:a]+part+s[b:]
# Extract history receipt identity/mass checks, preserving receipt iteration order.
a,b=bounds('validate_v3_phase_age_history');part=s[a:b];i=part.index('        let run = receipt');j=part.index('    }\n    if (integrals["frost_kg_m2"]',i);body=textwrap.dedent(part[i:j]);part=part[:i]+'        validate_v3_phase_history_receipt(value, identity, ordinal, kind, receipt, integrals)?;\n'+part[j:];s=s[:a]+part+s[b:]
helpers.append(f'''fn validate_v3_phase_history_receipt(value: {V}, identity: {M}, ordinal: u64, kind: &str, receipt: {M}, integrals: {M}) -> Result<(), NativeDayPublicationError> {{
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
'''+textwrap.indent(body,'    ')+'    Ok(())\n}\n\n')
# Soil receiver reconstruction follows litter checks; duplicate the unchanged
# local numeric reader rather than alter its admitted semantics.
a,b=bounds('validate_v3_phase_ground_receivers');part=s[a:b];i=part.index('    let owner_faces =');j=part.rindex('    Ok(())');body=part[i:j]
num_start=part.index('    let number =');num_end=part.index('    let pre_state =',num_start);number=part[num_start:num_end]
part=part[:i]+'    validate_v3_phase_soil_receivers(ground, pre_state, post_state)?;\n'+part[j:];s=s[:a]+part+s[b:]
helpers.append(f'''fn validate_v3_phase_soil_receivers(ground: {M}, pre_state: {M}, post_state: {M}) -> Result<(), NativeDayPublicationError> {{
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
'''+number+body+'    Ok(())\n}\n\n')
# Radiation shape/domain, then original chronological/raw-basis bindings.
a,b=bounds('validate_v3_phase_radiation');part=s[a:b];i=part.index('        let radiation_fields:');j=part.index('        let hour_start =',i);body=textwrap.dedent(part[i:j]);part=part[:i]+'        validate_v3_phase_radiation_shape(radiation)?;\n'+part[j:];s=s[:a]+part+s[b:]
helpers.append(f'''fn validate_v3_phase_radiation_shape(radiation: {M}) -> Result<(), NativeDayPublicationError> {{
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");
'''+textwrap.indent(body,'    ')+'    Ok(())\n}\n\n')
a=s.index('fn validate_v3_tagged_edge(');p.write_text(s[:a]+''.join(helpers)+s[a:])
