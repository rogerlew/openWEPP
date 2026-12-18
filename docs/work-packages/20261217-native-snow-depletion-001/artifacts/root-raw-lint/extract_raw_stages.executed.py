from pathlib import Path
import textwrap,re
p=Path('/workdir/openWEPP-ecohydrology-reset/crates/openwepp-runner/src/hillslope/supplied_native_publication.rs');s=p.read_text();M='&serde_json::Map<String, serde_json::Value>';helpers=[]
def bounds(name):
 a=s.index('fn '+name+'(');m=re.search(r'^fn ',s[a+3:],re.M);return a,a+3+m.start() if m else len(s)
def helper(name,params,body,ret='()',expr='()'):
 return f'''fn {name}({params}) -> Result<{ret}, NativeDayPublicationError> {{
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let number = v3_raw_ground_number;
'''+textwrap.indent(textwrap.dedent(body),'    ')+f'    Ok({expr})\n}}\n\n'
a,b=bounds('fold_v3_raw_ground_hour');part=s[a:b]
i=part.index('    let c0 =');j=part.index('    for (name, total)',i);body=part[i:j];part=part[:i]+'    fold_v3_raw_ground_contact(hour, first_ground, second_ground, ledger, accum)?;\n'+part[j:]
body=re.sub(r'\bc0\b','first_contact',body);body=re.sub(r'\bc1\b','second_contact',body);body=re.sub(r'\bc\b','contact',body)
helpers.append(helper('fold_v3_raw_ground_contact',f'hour: {M}, first_ground: {M}, second_ground: {M}, ledger: {M}, accum: &mut V3RawGroundTotals<\'_>',body))
i=part.index('    for (name, total)');j=part.index('    validate_v3_raw_ground_hour_vapor',i);body=part[i:j];part=part[:i]+'    fold_v3_raw_ground_phase(hour, ledger, accum)?;\n'+part[j:];helpers.append(helper('fold_v3_raw_ground_phase',f'hour: {M}, ledger: {M}, accum: &mut V3RawGroundTotals<\'_>',body))
# The edge loop keeps decoding order and transfers only its existing accumulators.
i=part.index('        let edge = v3_raw_object(edge)?;');j=part.index('    }\n    if !same_f64(hourly_ingress',i);edgebody=textwrap.dedent(part[i:j]);part=part[:i]+'        fold_v3_raw_ground_edge(edge, &mut bridge, &mut hourly_ingress, accum)?;\n'+part[j:]
li=edgebody.index('match kind {');le=edgebody.index('let edge_mass =',li);lineage=edgebody[li:le];edgebody=edgebody[:li]+'validate_v3_raw_ground_edge_lineage(edge, kind)?;\n'+edgebody[le:]
helpers.append(helper('validate_v3_raw_ground_edge_lineage',f'edge: {M}, kind: &str',lineage))
pi=edgebody.index('let sides:');postings=edgebody[pi:];edgebody=edgebody[:pi]+'fold_v3_raw_ground_edge_sides(edge, kind, bridge, hourly_ingress, accum)?;\n'
helpers.append(helper('fold_v3_raw_ground_edge_sides',f'edge: {M}, kind: &str, bridge: &mut [[f64; 4]; 10], hourly_ingress: &mut [f64; 2], accum: &mut V3RawGroundTotals<\'_>',postings))
helpers.append(helper('fold_v3_raw_ground_edge',"edge: &serde_json::Value, bridge: &mut [[f64; 4]; 10], hourly_ingress: &mut [f64; 2], accum: &mut V3RawGroundTotals<'_>",edgebody))
i=part.index('    let thermal_soil =');j=part.rindex('    Ok(())');body=part[i:j];part=part[:i]+'    validate_v3_raw_ground_transport_soil(hour, second_ground, &bridge)?;\n'+part[j:]
helpers.append(helper('validate_v3_raw_ground_transport_soil',f'hour: {M}, second_ground: {M}, bridge: &[[f64; 4]; 10]',body));s=s[:a]+part+s[b:]
# Daily footer: preserve scalar expression trees and endpoint reads in each axis.
a,b=bounds('validate_v3_raw_ground_footer');part=s[a:b]
i=part.index('    let state_total =');j=part.index('    let inward = inward.iter()',i);block=part[i:j];body=block[block.index('            let s ='):block.rindex('        };')];body=textwrap.dedent(body);# body ends in Ok(...), not a unit result
helpers.append(f'''fn v3_raw_ground_state_total(state: &serde_json::Value, field: &str) -> Result<f64, NativeDayPublicationError> {{
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
    let number = v3_raw_ground_number;
'''+textwrap.indent(body,'    ')+'}\n\n');part=part[:i]+part[j:];part=part.replace('state_total(', 'v3_raw_ground_state_total(')
i=part.index('        let t = |key|');j=part.index('        let absolute =',i);axis=textwrap.dedent(part[i:j]);part=part[:i]+'        let (r, scale) = v3_raw_ground_axis(value, accum, inward, start, end, i)?;\n'+part[j:]
# Axis math uses immutable copies of exactly the original accumulators.
needed=['melt','freeze','top_conductive','internal_conductive','snow_contact']
axis_prefix='    let totals = &accum.totals;\n    let renderer_scale = accum.renderer_scale;\n'+''.join('    let '+x+' = accum.'+x+';\n' for x in needed)
helpers.append('''fn v3_raw_ground_axis(value: &serde_json::Value, accum: &V3RawGroundTotals<'_>, inward: (f64, f64), start: f64, end: f64, i: usize) -> Result<(f64, f64), NativeDayPublicationError> {
    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 raw ground daily closure");
'''+axis_prefix+textwrap.indent(axis,'    ')+'    Ok((r, scale))\n}\n\n')
for x in needed:part=part.replace('    let '+x+' = accum.'+x+';\n','')
part=part.replace('    let renderer_scale = accum.renderer_scale;\n','');s=s[:a]+part+s[b:]
a=s.index('/// Rebuild the V3 all-clock snow');s=s[:a]+''.join(helpers)+s[a:]
# Drop only unused pure closure/function bindings in new helpers.
starts=list(re.finditer(r'^fn ',s,re.M));segments=[]
for ix,m in enumerate(starts):
 end=starts[ix+1].start() if ix+1<len(starts) else len(s);part=s[m.start():end]
 if 'raw_ground' in part.split('(',1)[0]:
  if len(re.findall(r'\bbad\b',part))==1:part=re.sub(r'^    let bad = \|\| NativeDayPublicationError::InvalidRequest\("sink V3 raw ground daily closure"\);\n','',part,flags=re.M)
  if len(re.findall(r'\bnumber\b',part))==1:part=part.replace('    let number = v3_raw_ground_number;\n','')
 segments.append(part)
s=s[:starts[0].start()]+''.join(segments);p.write_text(s)
