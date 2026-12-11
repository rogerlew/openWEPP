"""Prospective native soil-Tf development controls, independent of held-out days."""
import copy,json
from pathlib import Path
from audit_stages import R
from metrics import require
P=Path(__file__).resolve().parents[1]
source=P.parent/'20261209-native-ground-radau-optimization-001/inputs/cases.json'
rows=json.loads(source.read_text())['cases']
warm=copy.deepcopy(next(r for r in rows if r['case_id']=='soil_freezing_conductivity_crossing'))
cold=copy.deepcopy(next(r for r in rows if r['case_id']=='warm_1800'))
p=R.parameters(cold)
litter=R.G.litter_seed_from_mass_temperature(1.,270.,p.litter_dry_capacity_j_m2_k,p.litter_capacity_kg_m2)
cold['z0']=[1.,litter.enthalpy_j_m2,R.G.TF_K+1e-4,270.,270.]
cases=[]
for direction,case in ((1,warm),(-1,cold)):
    case.update(case_id='focused_soil_tf_'+('warming' if direction==1 else 'cooling'),start_s=0.,target_s=60.,role='development_transverse_soil_Tf_crossing')
    case['forcing'].update(start_s=0.,duration_s=60.)
    p=R.parameters(case);y=R.initial(case,p);rates,_,_=R.rates(y,case,p)
    require(direction*rates[2]>0,'initial transverse direction')
    cases.append({'direction':direction,'initial_soil0_rate_W_m2':rates[2],'support':case})
result={'schema':1,'role':'DIAGNOSTIC_ONLY; ASSUMED_FOR_EXECUTION; development controls, not reserved evaluation',
        'origin':'fixed13 warming seed; independent one-sided diagnostic cooling seed; both clipped to60s before candidate execution',
        'reference_widths_s':[.2,.1,.05],
        'reference_uncertainty':'full spread; empirical, not rigorous; U<=.2B and E+U<=B',
        'budgets':{'temperature_K':.1,'store_kg_m2':.1,'gross_and_directional_kg_m2':1.},
        'required_evidence':'actual accepted crossing in specified direction; retained stages/residuals/tau, all30indications, fine closures and attempted work; no success inferred from exact scalar diagnostic',
        'cases':cases}
path=P/'inputs/focused-crossings.json'
require(not path.exists(),'refuse overwrite prospective controls')
path.write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({'status':'PREPARED_NO_TRAJECTORY_EXECUTED','cases':[{k:r[k] for k in ('direction','initial_soil0_rate_W_m2')} for r in cases]}))
