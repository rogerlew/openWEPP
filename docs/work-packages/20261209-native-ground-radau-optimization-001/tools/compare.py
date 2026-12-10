"""Compare frozen support outputs with all independent fixed refinements."""
import argparse
import json
import subprocess
import sys
import hashlib
from pathlib import Path
import metrics as M
import reference as R
import run_supports as candidate_tools

P=Path(__file__).resolve().parents[1]


def main():
    parser=argparse.ArgumentParser();parser.add_argument('--candidate',type=Path,required=True)
    parser.add_argument('--reference',type=Path,required=True);parser.add_argument('--output',type=Path,required=True)
    args=parser.parse_args()
    data=json.loads((P/'inputs/cases.json').read_text())
    subprocess.run([sys.executable,str(P/'tools/reference_freeze.py'),'verify'],check=True)
    inherited=json.loads((P/'inputs/optimization-protocol.json').read_text())
    for filename,key in [('raw.jsonl','reference_raw_sha256'),('run.json','reference_run_sha256')]:
        M.require(hashlib.sha256((args.reference/filename).read_bytes()).hexdigest()==inherited[key],'inherited reference bytes drift '+filename)
    receipt=json.loads((args.reference/'run.json').read_text())
    digest=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
    M.require(receipt['status']=='EXECUTED' and receipt['raw_sha256']==digest(args.reference/'raw.jsonl'),'reference raw receipt binding')
    M.require(receipt['reference_freeze_sha256']==digest(P/'inputs/reference-freeze.json'),'reference freeze receipt binding')
    M.require(receipt['inputs_sha256']==digest(P/'inputs/cases.json') and receipt['reference_source_sha256']==digest(P/'tools/reference.py'),'reference source/input receipt binding')
    M.require(receipt['physics_identities']==R.physics.IDENTITIES,'reference physics binding')
    raw=[json.loads(line) for line in (args.reference/'raw.jsonl').read_text().splitlines()]
    M.require(len(raw)==3*len(data['cases']),'reference case/width cardinality')
    refs={}
    for row in raw:
        key=(row['case_id'],row['width_s']);M.require(key not in refs,'duplicate reference row');refs[key]=row
    subprocess.run([sys.executable,str(P/'tools/freeze.py'),'verify'],check=True)
    summary=json.loads((args.candidate/'summary.json').read_text())
    M.require(summary['freeze_sha256']==digest(P/'inputs/freeze.json') and summary['postrun_identity_unchanged'] is True,'candidate freeze execution binding')
    M.require(summary['raw_sha256']==digest(args.candidate/'raw.jsonl'),'candidate raw binding')
    M.require(summary['binary_sha256']==digest(P/'artifacts/native-ground-radau-support'),'candidate binary binding')
    candidate_raw={}
    for row in [json.loads(s) for s in (args.candidate/'raw.jsonl').read_text().splitlines()]:
        M.require(row['case_id'] not in candidate_raw,'duplicate candidate raw case')
        candidate_raw[row['case_id']]=row
    M.require([r['case_id'] for r in summary['cases']]==[c['case_id'] for c in data['cases']],'candidate case inventory')
    outputs={};rows=[]
    for case,execution in zip(data['cases'],summary['cases'],strict=True):
        name=case['case_id'];reference=[refs[(name,w)] for w in (4.,2.,1.)]
        row={'case_id':name,'execution':execution['status'],'sampled_reference_events':reference[-1]['observed_margins']}
        if execution['status']!='EXECUTED' or execution['algebraic_status']!='Converged':
            row['status']='NOT_QUALIFIED';rows.append(row);continue
        actual=json.loads((args.candidate/(name+'-normalized.json')).read_text())
        raw_row=candidate_raw[name]
        payload=args.candidate/(name+'.json')
        M.require(raw_row['input_sha256']==digest(payload) and raw_row['exit']==0 and not raw_row['stderr'],'candidate case execution binding')
        live_case=json.loads(payload.read_text())
        expected=dict(case)
        if 'start_from_case' in expected:
            left_raw=json.loads(candidate_raw[expected['start_from_case']]['stdout'])
            M.require(left_raw['physical_admission']=='Admitted','candidate left support not admitted')
            expected['z0']=left_raw['endpoint_z']
        M.require(live_case==expected,'candidate payload differs from frozen case/chain')
        out=json.loads(raw_row['stdout'])
        candidate_tools.audit(live_case,out)
        M.require(actual==candidate_tools.normalize(live_case,out),'normalized candidate is not raw output')
        outputs[name]=actual
        include_gross=actual['melt'] is not None and actual['freeze'] is not None
        row.update(physical_admission=actual['physical_admission'],protected=M.compare_protected(actual,reference,include_gross),
                   local_estimator=M.local_estimator(actual,reference),gross_available=include_gross)
        row['status']='PASS' if actual['physical_admission']=='Admitted' and include_gross and row['protected']['status']=='PASS' and row['local_estimator']['classification']=='TRUE_ADMISSION' else 'NOT_QUALIFIED'
        rows.append(row)
    combined={'status':'NOT_RUN_CHAIN_NOT_ADMITTED'}
    if all(name in outputs and outputs[name]['physical_admission']=='Admitted' for name in ('forcing_jump_left','forcing_jump_right')):
        actual=M.chain(outputs['forcing_jump_left'],outputs['forcing_jump_right'])
        reference=[M.chain(refs[('forcing_jump_left',w)],refs[('forcing_jump_right',w)]) for w in (4.,2.,1.)]
        combined={'protected':M.compare_protected(actual,reference),'closure':R.closures(actual,data['cases'][-1])}
        combined['status']='PASS' if combined['protected']['status']==combined['closure']['status']=='PASS' else 'FAIL'
    intended={'litter_phase_crossing':['litter_lower','litter_upper'],
              'soil_cap_onset_crossing':['soil_cap.0'],
              'soil_freezing_conductivity_crossing':['soil_tf.0'],
              'vapor_zero':['vapor_lower.liquid','vapor_upper.liquid']}
    coverage={}
    for name,keys in intended.items():
        evidence=refs[(name,1.)]['observed_margins']
        crossing=[key for key in keys if evidence[key]['min']<0<evidence[key]['max']]
        departure=[key for key in keys if evidence[key]['min']==0<evidence[key]['max'] or evidence[key]['min']<0==evidence[key]['max']]
        coverage[name]={'status':'SAMPLED_CROSSING' if crossing else 'SAMPLED_BOUNDARY_DEPARTURE' if departure else 'NOT_OBSERVED',
                        'crossings':crossing,'departures':departure,'scope':'sampled independent RK stages/endpoints, not exact event localization'}
    positive=all(next(row for row in rows if row['case_id']==name)['status']=='PASS' for name in ('warm_1800','frozen_1800'))
    false_admissions=[row['case_id'] for row in rows if row.get('local_estimator',{}).get('classification')=='FALSE_ADMISSION']
    result={'status':'SUPPORT_WITNESSES_PASS' if positive and not false_admissions and combined['status']=='PASS' and all(c['status']!='NOT_OBSERVED' for c in coverage.values()) else 'NOT_QUALIFIED',
            'cases':rows,'forcing_chain':combined,'sampled_transition_coverage':coverage,
            'false_admissions':false_admissions,'scope':'fixed-support witnesses only; no adaptive day/controller or production qualification'}
    args.output.write_text(json.dumps(result,indent=2,allow_nan=False)+'\n')
    print(result['status'],flush=True)


if __name__=='__main__':main()
