from pathlib import Path
import textwrap
p=Path('/workdir/openWEPP-ecohydrology-reset/crates/openwepp-runner/src/hillslope/supplied_native_publication.rs')
art=Path('/workdir/openWEPP-ecohydrology-reset/docs/work-packages/20261217-native-snow-depletion-001/artifacts/root-phase-lint');art.mkdir(exist_ok=True)
s=p.read_text();(art/'before.rs').write_text(s)
a=s.index('fn validate_v3_phase_body(');b=s.index('fn validate_v3_tagged_edge(',a);part=s[a:b];helpers=[]
M='&serde_json::Map<String, serde_json::Value>';V='&serde_json::Value'
def extract(start,end,name,params,call,ret='()',expr='()',first=0):
 global part
 i=part.index(start,first);j=part.index(end,i);body=part[i:j]
 indent=len(body)-len(body.lstrip(' '));body=textwrap.dedent(body)
 helpers.append(f'fn {name}({params}) -> Result<{ret}, NativeDayPublicationError> {{\n    let bad = || NativeDayPublicationError::InvalidRequest("sink V3 phase grammar");\n'+textwrap.indent(body,'    ')+f'    Ok({expr})\n}}\n\n')
 part=part[:i]+' '*indent+call+'\n'+part[j:]
extract('                for name in ["pre_snow", "post_snow"] {','                let snow = body\n','validate_v3_cold_snow_states',f'body: {M}','validate_v3_cold_snow_states(body)?;')
extract('                let snow = body\n','                for (name, pre) in [("pre_cover", true), ("post_cover", false)] {','validate_v3_cold_fluxes',f'body: {M}','validate_v3_cold_fluxes(body)?;')
extract('                for (name, pre) in [("pre_cover", true), ("post_cover", false)] {','                match body.get("radiation") {','validate_v3_cold_cover',f'body: {M}, identity: {M}, ordinal: u64, end: u64, identity_fields: &[&str]','validate_v3_cold_cover(body, identity, ordinal, end, identity_fields)?;')
extract('                match body.get("radiation") {','            }\n            Some("phase_v3") => {','validate_v3_cold_radiation_endpoint',f'value: {V}, body: {M}, identity: {M}, ordinal: u64, start: u64, end: u64','validate_v3_cold_radiation_endpoint(value, body, identity, ordinal, start, end)?;')
# Phase timing, integral schemas, and snow-state shape.
extract('                let phase_fields: &[&str] = &[','                let integrals = phase\n','validate_v3_phase_timing',f'phase: {M}','let remainder = validate_v3_phase_timing(phase)?;','f64','remainder')
extract('                let integral_fields: &[&str] = &[','                let drainage_mass = integrals["drainage_kg_m2"]','validate_v3_phase_integral_fields',f'integrals: {M}','validate_v3_phase_integral_fields(integrals)?;')
extract('                let drainage_mass = integrals["drainage_kg_m2"]','                for (name, onset) in [','validate_v3_phase_integral_physics',f'integrals: {M}, remainder: f64','let (drainage_mass, drainage_enthalpy) = validate_v3_phase_integral_physics(integrals, remainder)?;','(f64, f64)','(drainage_mass, drainage_enthalpy)')
extract('                for (name, onset) in [','                let identity = phase\n','validate_v3_phase_snow_states',f'phase: {M}','validate_v3_phase_snow_states(phase)?;')
# Age/history separately; inner identity helper will be split in next pass.
extract('                let age = phase\n','                let drainage = phase.get("litter_drainage");','validate_v3_phase_age_history',f'value: {V}, phase: {M}, identity: {M}, ordinal: u64, integrals: {M}','validate_v3_phase_age_history(value, phase, identity, ordinal, integrals)?;')
extract('                let drainage = phase.get("litter_drainage");','                let ground = phase\n','validate_v3_phase_drainage',f'phase: {M}, drainage_mass: f64, drainage_enthalpy: f64','validate_v3_phase_drainage(phase, drainage_mass, drainage_enthalpy)?;')
# Ground grammar stage preserves the original phase-specific validation order.
extract('                let ground_fields: &[&str] = &[','                let ledger = ground["ledger"]','validate_v3_phase_ground_states',f'ground: {M}','validate_v3_phase_ground_states(ground)?;')
extract('                let ledger_fields: &[&str] = &[','                // The phase drainage receipt is deliberately V3-only rather','validate_v3_phase_ground_ledger',f'ground: {M}, ledger: {M}','validate_v3_phase_ground_ledger(ground, ledger)?;')
extract('                // The phase drainage receipt is deliberately V3-only rather','                for (name, is_pre) in [("pre_cover", true), ("post_cover", false)] {','validate_v3_phase_ground_receivers',f'ground: {M}, ledger: {M}, drainage_mass: f64, drainage_enthalpy: f64','validate_v3_phase_ground_receivers(ground, ledger, drainage_mass, drainage_enthalpy)?;')
extract('                for (name, is_pre) in [("pre_cover", true), ("post_cover", false)] {','                if phase["post_cover"]["prior_drainage_kg_m2"]','validate_v3_phase_cover',f'phase: {M}, identity: {M}, ordinal: u64, identity_fields: &[&str]','validate_v3_phase_cover(phase, identity, ordinal, identity_fields)?;')
extract('                let radiation = phase.get("radiation");','                if let Some(receipt) = phase\n','validate_v3_phase_radiation',f'value: {V}, phase: {M}, identity: {M}, ordinal: u64','validate_v3_phase_radiation(value, phase, identity, ordinal)?;')
extract('                if let Some(receipt) = phase\n','                phase_count += 1;','validate_v3_phase_endpoint',f'value: {V}, phase: {M}, identity: {M}, ordinal: u64','validate_v3_phase_endpoint(value, phase, identity, ordinal)?;')
p.write_text(s[:a]+part+''.join(helpers)+s[b:]);(art/'extract_phase.executed.py').write_bytes(Path(__file__).read_bytes())
