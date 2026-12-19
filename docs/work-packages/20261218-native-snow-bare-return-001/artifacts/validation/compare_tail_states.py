"""Bounded diagnostic state comparison, not full package qualification."""
import hashlib,json,math,sys
from pathlib import Path
candidate,reference,out=map(Path,sys.argv[1:])
s=reference.read_text();r=json.JSONDecoder().raw_decode(s[s.index('{'):])[0]
d=json.loads(candidate.read_text());clocks=d['cold_snow']['clocks']
assert r['status']=='DIAGNOSTIC_EXECUTED_52_THROUGH_95'
assert [x['ordinal'] for x in r['rows']]==list(range(52,96))
by_id={next(v for k,v in c.items() if k!='kind')['identity']['ordinal']:next(v for k,v in c.items() if k!='kind') for c in clocks}
rows=[];fail=[]
for x in r['rows']:
 n=x['ordinal'];p=by_id[n]['ground']['post_state'];q=x['state']
 ds=[a['enthalpy_j_m2']-b for a,b in zip(p['soil'],q['soil_h'])]
 assert len(p['soil'])==len(q['soil_h'])==10
 row=dict(ordinal=n,litter_energy_delta_j_m2=p['litter']['enthalpy_j_m2']-q['h'],litter_mass_delta_kg_m2=p['litter']['total_water_kg_m2']-q['b'],litter_liquid_delta_kg_m2=p['litter']['liquid_kg_m2']-q['w'],litter_ice_delta_kg_m2=p['litter']['ice_kg_m2']-q['i'],soil_energy_deltas_j_m2=ds)
 for k,v in row.items():
  if k=='ordinal':continue
  vals=v if isinstance(v,list) else [v];tol=1e-9 if k.endswith('kg_m2') else 1e-6
  if any(not math.isfinite(a) or abs(a)>tol for a in vals):fail.append(dict(ordinal=n,field=k,delta=v,tolerance=tol))
 rows.append(row)
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
result=dict(status='PASS_BOUNDED_STATE_COMPARISON' if not fail else 'FAIL',scope='Ground endpoint litter and soil states only; excludes snow/history/receipts/events/period balances; not package qualification',candidate=str(candidate),candidate_sha256=sha(candidate),reference=str(reference),reference_sha256=sha(reference),rows=rows,failures=fail)
out.write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(dict(status=result['status'],failure_count=len(fail),first_failure=fail[0] if fail else None)));sys.exit(bool(fail))
