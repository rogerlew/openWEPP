"""Fixed-support execution, retained raw results and independent stage audit."""
import argparse
import copy
import json
import math
import subprocess
import sys
from pathlib import Path
import reference as R
import metrics as M
from freeze import sha

P=Path(__file__).resolve().parents[1]
A=((5/12,-1/12),(.75,.25))


def audit(case,out):
    M.require(out['case_id']==case['case_id'],'candidate case identity')
    M.require(len(out['stage_z'])==len(out['stage_outputs'])==2,'stage cardinality')
    names=out['receipt_names']
    M.require(len(names)==22 and len(set(names))==22,'receipt name cardinality')
    M.require(len(out['receipt_integrals'])==len(out['filtered_estimate_receipts'])==22,'passive cardinality')
    y0=R.initial(case,R.parameters(case)); stages=[]; worst=0.
    def compare(x,y):
        nonlocal worst
        M.require(isinstance(x,(int,float)) and math.isfinite(x),'nonfinite candidate')
        worst=max(worst,abs(x-y)/(1e-8+2e-11*max(abs(x),abs(y))))
    for z,s in zip(out['stage_z'],out['stage_outputs'],strict=True):
        expected=R.physics.expected(z,case['forcing'],case['geometry'])
        receipts=R.flatten(expected['receipts'])
        required={k for k in receipts if k not in ('accepted_steps','ledger.melt','ledger.freeze') and not k.startswith(('soil_melt.','soil_freeze.'))}
        M.require(set(names)==required,'receipt inventory')
        for x,y in zip(s['y']+s['f_y']+s['receipts'],expected['y']+expected['f']+[receipts[k] for k in names],strict=True):compare(x,y)
        for av,ev in zip([s['projected']['litter'],*s['projected']['soil']],[expected['litter'],*expected['soil']],strict=True):
            for key,value in ev.items():compare(av[key],value)
        stages.append(expected)
    h=case['target_s']-case['start_s']; residual=[]
    for i in range(2):
        row=[]
        for j in range(5):
            r=stages[i]['y'][j]-y0[j]-h*sum(A[i][k]*stages[k]['f'][j] for k in range(2))
            row.append(r)
            M.require(abs(out['residual'][i][j]-r)<=1e-7+2e-10*max(abs(stages[i]['y'][j]),abs(y0[j])),'independent residual discrepancy')
        residual.append(row)
    for j,name in enumerate(names):compare(out['receipt_integrals'][j],h*(.75*R.flatten(stages[0]['receipts'])[name]+.25*R.flatten(stages[1]['receipts'])[name]))
    for x,y in zip(out['initial_y'],y0,strict=True):compare(x,y)
    M.require(out['endpoint_y']==out['stage_outputs'][1]['y'],'endpoint differs from stage2')
    M.require(out['endpoint_z']==out['stage_z'][1],'endpoint coordinate mismatch')
    w=out['work']
    M.require(w['stage_evaluations']<=131 and w['residual_assemblies']<=65 and w['nonlinear_factor_solves']<=8 and w['damping_candidates']<=64,'work cap exceeded')
    if out['algebraic_status']=='Converged':
        for row in out['residual']:
            for j,r in enumerate(row):M.require(abs(r)<=((1e-9 if j==0 else 1e-6)+1e-8*abs(y0[j]))/64,'invalid converged residual')
        M.require(w['filter_factorizations']==1 and w['filter_solves']==2,'filter work missing')
    M.require(worst<=1,'independent physical discrepancy')
    return {'status':'PASS','max_normalized_physical_discrepancy':worst,'independent_residual':residual}


def normalize(case,out):
    names=out['receipt_names']
    return {'case_id':case['case_id'],'source_kind':'candidate','start_s':case['start_s'],'target_s':case['target_s'],
            'start_y':out['initial_y'],'end_y':out['endpoint_y'],'projected':out['stage_outputs'][1]['projected'],
            'receipts':dict(zip(names,out['receipt_integrals'],strict=True)),
            'melt':out.get('gross_melt_kg_m2'),'freeze':out.get('gross_freeze_kg_m2'),
            'estimated_y':out['filtered_estimate_y'],'estimated_receipts':dict(zip(names,out['filtered_estimate_receipts'],strict=True)),
            'endpoint_residual':out['residual'][1],'physical_admission':out['physical_admission']}


def main():
    parser=argparse.ArgumentParser();parser.add_argument('binary',type=Path);parser.add_argument('--output',type=Path,required=True)
    args=parser.parse_args()
    subprocess.run([sys.executable,str(P/'tools/freeze.py'),'verify'],check=True)
    args.output.mkdir(parents=True,exist_ok=False)
    data=json.loads((P/'inputs/cases.json').read_text()); completed={}; summaries=[]
    for template in data['cases']:
        case=copy.deepcopy(template)
        if 'start_from_case' in case:
            left=completed.get(case['start_from_case'])
            if not left or left.get('physical_admission')!='Admitted' or left.get('algebraic_status')!='Converged':
                summaries.append({'case_id':case['case_id'],'status':'NOT_RUN_LEFT_NOT_ADMITTED'});continue
            case['z0']=left['endpoint_z']
        payload=args.output/(case['case_id']+'.json');payload.write_text(json.dumps(case,allow_nan=False)+'\n')
        argv=[str(args.binary.resolve()),'support-eval','--input',str(payload.resolve())]
        proc=subprocess.run(argv,capture_output=True,text=True)
        raw={'case_id':case['case_id'],'argv':argv,'input_sha256':sha(payload),'exit':proc.returncode,'stdout':proc.stdout,'stderr':proc.stderr}
        with (args.output/'raw.jsonl').open('a') as f:f.write(json.dumps(raw)+'\n')
        summary={'case_id':case['case_id'],'exit':proc.returncode}
        try:
            M.require(proc.returncode==0 and not proc.stderr,'candidate execution error')
            out=json.loads(proc.stdout);M.require('error' not in out,'candidate typed hard failure '+str(out.get('error')))
            summary['audit']=audit(case,out)
            summary.update(algebraic_status=out['algebraic_status'],physical_admission=out['physical_admission'],reasons=out['physical_admission_reasons'],work=out['work'])
            normalized=normalize(case,out)
            if normalized['melt'] is not None and normalized['freeze'] is not None:
                summary['closure']=R.closures(normalized,case)
                if out['physical_admission']=='Admitted':M.require(summary['closure']['status']=='PASS','admitted support closure failure')
            else:summary['closure']={'status':'NOT_QUALIFIED_GROSS_PHASE'}
            completed[case['case_id']]=out
            (args.output/(case['case_id']+'-normalized.json')).write_text(json.dumps(normalized,indent=2,allow_nan=False)+'\n')
            summary['status']='EXECUTED'
        except (ValueError,KeyError,TypeError) as error:summary.update(status='FAIL',reason=str(error))
        summaries.append(summary);print(case['case_id'],summary['status'],flush=True)
    subprocess.run([sys.executable,str(P/'tools/freeze.py'),'verify'],check=True)
    (args.output/'summary.json').write_text(json.dumps({'cases':summaries,'binary_sha256':sha(args.binary),'raw_sha256':sha(args.output/'raw.jsonl'),'freeze_sha256':sha(P/'inputs/freeze.json'),'postrun_identity_unchanged':True},indent=2,allow_nan=False)+'\n')


if __name__=='__main__':main()
