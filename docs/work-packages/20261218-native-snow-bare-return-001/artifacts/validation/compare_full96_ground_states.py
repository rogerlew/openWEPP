"""Diagnostic endpoint comparison against independently assembled lineage."""
import hashlib,json,math,sys
from pathlib import Path
candidate,reference,out=map(Path,sys.argv[1:])
r=json.loads(reference.read_text())
ref={x['ordinal']:x['post'] for x in r['state_lineage'] if x['segment'] not in ('clock52-resolved-prefix','clock52-zero-duration-contact')}
assert sorted(ref)==list(range(96))
rows=[];fail=[]
for day in (1,2):
 d=json.loads((candidate/f'run/native-days/20240501/lane-000/day-{day}.json').read_text())
 for c in d['cold_snow']['clocks']:
  b=c[next(k for k in c if k!='kind')];n=b['identity']['ordinal'];p=b['ground']['post_state'];q=ref[n]
  row={'ordinal':n,'litter_enthalpy_j_m2':p['litter']['enthalpy_j_m2']-q['litter_enthalpy_j_m2'],'litter_water_kg_m2':p['litter']['total_water_kg_m2']-q['litter_water_kg_m2'],'soil_enthalpy_j_m2':[x['enthalpy_j_m2']-y for x,y in zip(p['soil'],q['soil_enthalpy_j_m2'],strict=True)]}
  for k,v in row.items():
   if k=='ordinal':continue
   tol=1e-9 if k=='litter_water_kg_m2' else 1e-6
   if any(not math.isfinite(x) or abs(x)>tol for x in (v if isinstance(v,list) else [v])):fail.append({'ordinal':n,'field':k,'delta':v,'tolerance':tol})
  rows.append(row)
assert [x['ordinal'] for x in rows]==list(range(96))
out.write_text(json.dumps({'status':'FAIL' if fail else 'PASS_BOUNDED_ENDPOINTS','scope':'Ground litter H/total-water and soil H only; not complete physical qualification','reference_sha256':hashlib.sha256(reference.read_bytes()).hexdigest(),'rows':rows,'failures':fail},indent=2)+'\n')
print(json.dumps({'failure_count':len(fail),'first_failure':fail[0] if fail else None}));sys.exit(bool(fail))
