"""Reserve unchanged seven-day inputs before candidate numerical implementation."""
from pathlib import Path
import json,hashlib
P=Path(__file__).resolve().parents[1]
OLD=P.parent/'20261208-native-coupled-consumer-admission-001'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
    proto=json.loads((OLD/'inputs/protocol.json').read_text())
    custody=json.loads((P/'artifacts/inherited-reference-custody.json').read_text())
    assert sha(OLD/'inputs/protocol.json')==custody['protocol_sha256']
    extract=P/'artifacts/inherited-hourly-reference.jsonl'
    assert sha(extract)==custody['extracted_sha256']
    seeds={}
    for line in extract.read_text().splitlines():
        r=json.loads(line)
        if r['record_kind']=='cell_start' and r['profile_id']=='practical':seeds[r['case_id']]=r['seed']
    development=P.parent/'20261209-native-ground-radau-optimization-001/inputs/cases.json'
    prior=json.loads(development.read_text());forcing_keys=set(prior['cases'][0]['forcing']);cases=[]
    for c in proto['cases']:
        seed=seeds[c['id']]
        z0=[seed['litter']['liquid_kg_m2']+seed['litter']['ice_kg_m2'],seed['litter']['enthalpy_j_m2']]+[s['temperature_k'] for s in seed['soil']]
        forcings=[]
        for day in range(7):
            for hour,forcing in enumerate(c['daily_forcing_intervals']):
                row={k:v for k,v in proto['boundary'].items() if k in forcing_keys}
                row.update(forcing)
                row.update(interval_id=day*24+hour+1,start_s=day*86400+forcing['start_s'],provider_id=c['provider_id'],canopy_provider_id=None)
                assert proto['boundary']['pai']==0 and set(row)==forcing_keys
                forcings.append(row)
        case={'case_id':c['id'],'provider_id':c['provider_id'],'area_id':c['area_id'],'geometry':proto['geometry'],'z0':z0,'forcing':forcings,'trace':False}
        path=P/'inputs'/(c['id']+'-trajectory.json');path.write_text(json.dumps(case,indent=2)+'\n')
        cases.append({'case_id':c['id'],'path':str(path.relative_to(P)),'sha256':sha(path),'role':'HELD_OUT_CHRONOLOGICAL_EVALUATION','horizon_s':604800,'days':7,'forcing_intervals':168,'reference_case_id':c['id']})
    manifest={'schema':1,'status':'PREIMPLEMENTATION_WORKLOAD_RESERVATION','base_commit':'03f75e3f0','cases':cases,
      'development':{'cases_path':'../20261209-native-ground-radau-optimization-001/inputs/cases.json','cases_sha256':sha(development),'roles':'13 fixed supports and analytic synthetic controls; no full 7-day candidate evaluation before final freeze'},
      'reference':custody,'reference_profiles':['ref_1e-06_60','ref_1e-06_225','ref_1e-05_60','ref_1e-05_225'],'finest_reference_profile':'ref_1e-06_60','reference_uncertainty':'full four-profile spread per metric',
      'protected_metrics':{'daily_endpoint_temperature_K':0.1,'daily_endpoint_liquid_and_ice_kg_m2':0.1,'daily_increment_and_prefix_gross_melt_freeze_kg_m2':1.0,'daily_increment_and_prefix_directional_vapor_kg_m2':1.0,'daily_increment_and_prefix_signed_phase_and_vapor_kg_m2':1.0,'reference_U_over_B_max':0.2,'E_plus_U_over_B_max':1.0},
      'reservation':'Candidate seven-day trajectories reserved until source/predicates freeze. Repeated forcing days are not independent empirical observations. Numerical defects may be repaired with failed evidence retained; no performance tuning on final cases.',
      'snow':'All four cases are snow-free ground; frozen_ground and freeze_thaw are not persistent-snow claims. Positive-snow coupling unavailable under current authority; explicit unsupported-regime evidence and adoption integration work required.'}
    path=P/'inputs/workload-manifest.json'
    assert not path.exists(),'refuse reservation overwrite'
    path.write_text(json.dumps(manifest,indent=2)+'\n')
    print('PASS: reserved4seven-day cases and4reference profiles; no candidate trajectory executed')
if __name__=='__main__':main()
