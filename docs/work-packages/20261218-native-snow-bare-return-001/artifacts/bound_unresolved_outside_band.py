"""Conservative passive uncertainty outside retained 2.5..1000um, not correction."""
from pathlib import Path
import hashlib,importlib.util,json
HERE=Path(__file__).resolve().parent; REPO=HERE.parents[3]
p=REPO/'docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/broadband/planck.py'
s=importlib.util.spec_from_file_location('retained_planck',p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
control=REPO/'docs/work-packages/20261217-native-snow-restart-001/inputs/two-day-modeled-v2.json'
wire=json.loads(control.read_text());lws=sorted(set(x['forcing']['lw_down_w_m2'] for x in wire['days'][1]['requests'][2:]))
lo=m.mp.mpf(265);hi=m.mp.mpf(320);f=m.mp.mpf('.1');tail=lambda t:sum(m.tails(t))
a,b=tail(lo),tail(hi);rows=[]
for lw in lws:
 t=m.temperature(lw);sky=tail(t)
 # Common-node Ts=Tl removes reciprocal cross-material exchange exactly.
 bound=f*max(abs(sky-a),abs(sky-b))
 rows.append({'lw_w_m2':lw,'sky_k':float(t),'common_node_each_receiver_bound_w_m2':float(bound),'per_1800s_j_m2':float(bound*1800)})
result={'evidence':'passivity/Planck-monotonicity absolute outside-band envelope; no energy added to candidate and no agreement claim outside retained material band','sources':{str(x.relative_to(REPO)):hashlib.sha256(x.read_bytes()).hexdigest() for x in (p,control,Path(__file__))},'temperature_support_k':[265,320],'cover_max':.1,'wavelength_um':[2.5,1000],'tail_power_at_temperature_bounds_w_m2':[float(a),float(b)],'receiver_factor_bound':[0,1],'common_temperature_exchange':'zero identically','rows':rows,'maximum_receiver_bound_w_m2':max(r['common_node_each_receiver_bound_w_m2'] for r in rows)}
(HERE/'unresolved-outside-band-bound.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result,indent=2))
