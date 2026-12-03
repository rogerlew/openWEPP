"""Audit retained evidence and deliberately invalid copies; no simulation."""
import json
from pathlib import Path
import validate_outputs as m
p=Path(__file__).resolve().parent
f=p.parent/'frozen-compat-full-30de449e0-outputs/selected/output/H313.water-balance-provenance.jsonl'
rows=[json.loads(x) for x in f.read_text().splitlines()]
maximum=max(abs(m.raw_residual(x)) for x in rows)
assert len(rows)==2191 and maximum<=m.TOL_MM and all(m.inactive_v2(x) for x in rows)
x=rows[0].copy();x['storage_post_layers_mm']+=.001
assert abs(m.raw_residual(x))>m.TOL_MM
checks={}
for key,value in [('schema','wrong'),('active_router_owned',True),('active_clamp_m3',.001),('incoming_surface_hourly_m_upstream_basis',[.001]+[0.0]*23),('recipient_area_m2',1.0)]:
    x=rows[0].copy();x[key]=value;checks[key]=not m.inactive_v2(x);assert checks[key]
result={'reused_rows':len(rows),'max_abs_raw_closure_mm':maximum,'physical_store_perturbation_rejected':True,'inactive_predicate_perturbations_rejected':checks,'simulation_executed':False}
(p/'validator-selfcheck.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result))
