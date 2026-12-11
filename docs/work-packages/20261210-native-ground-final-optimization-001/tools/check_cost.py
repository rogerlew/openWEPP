"""Synthetic protocol controls; no timing or physical evidence produced."""
import contextlib,copy,io,json,sys,tempfile
from pathlib import Path
from types import SimpleNamespace
import cost
REAL=cost.P
PROTO=json.loads((REAL/'inputs/cost-protocol.json').read_text())
def exercise(mode):
    with tempfile.TemporaryDirectory() as d:
        root=Path(d);(root/'inputs').mkdir();(root/'artifacts').mkdir()
        manifest=root/'inputs/workload-manifest.json';manifest.write_text(json.dumps({'cases':[{'case_id':'control'}]}))
        p=copy.deepcopy(PROTO);p['input_manifest_sha256']=cost.sha(manifest)
        p['timing'].update(calibration_target_cpu_ns=100,minimum_measurement_cpu_ns=50,maximum_calibration_transactions=2)
        (root/'inputs/cost-protocol.json').write_text(json.dumps(p))
        freeze=root/'inputs/final-freeze.json';freeze.write_text('{"files":[]}')
        cost.P=root;cost.FREEZE=freeze;cost.verify=lambda:{'files':[]}
        calls=0
        def run(cmd,**kwargs):
            nonlocal calls
            calls+=1
            n=int(cmd[-1]);r={'case_id':'control','iterations':n,'completed_days':7*n,'status':'SUCCESS','cpu_ns':200*n,'wall_ns':250*n,'output_digest':'0123456789abcdef','work':{}}
            if 'trajectory-bench' in cmd:
                r['work']={k:n for k in p['work_schema']['candidate']};r['work'].update(committed_s=604800*n,completed_days=7*n)
            else:r['work']={'accepted_steps':n,'rejected_steps':'NOT_EXPOSED','event_counts':'NOT_EXPOSED'}
            if mode=='short':r['cpu_ns']=1
            if mode in ('failure','failure_status','failure_missing','failure_denominator','failure_work','failure_clock'):
                failure={'RejectedAtMinimum':{'rollback':True,'attempted_work':copy.deepcopy(r['work'])}} if 'trajectory-bench' in cmd else {'code':'CONTROL','message':'synthetic typed failure'}
                r.update(status='TYPED_FAILURE',failure=failure,completed_days=0)
                if mode=='failure_status':r['status']='UNKNOWN'
                elif mode=='failure_missing':r['failure']=None
                elif mode=='failure_denominator':r['completed_days']=1
                elif mode=='failure_work':r['work']={}
                elif mode=='failure_clock':r['cpu_ns']=-1
            if mode=='incomplete':r['completed_days']-=1
            if mode=='badwork':r['work']={}
            if mode=='digestdrift' and calls>1:r['output_digest']='fedcba9876543210'
            return SimpleNamespace(returncode=0,stdout=json.dumps(r),stderr='')
        cost.subprocess.run=run;sys.argv=['cost.py','--freeze',str(freeze)]
        try:
            with contextlib.redirect_stdout(io.StringIO()):cost.main()
        except ValueError:
            if mode not in ('incomplete','badwork','digestdrift','failure_status','failure_missing','failure_denominator','failure_work','failure_clock'):raise
            return
        if mode in ('incomplete','badwork','digestdrift','failure_status','failure_missing','failure_denominator','failure_work','failure_clock'):raise ValueError('invalid result escaped '+mode)
        result=json.loads((root/'artifacts/chronological-cost-summary.json').read_text())['results']['control']
        for kind in ('baseline','candidate'):
            expected={'ok':'MEASURED','short':'INVALID_MEASUREMENT','failure':'TYPED_FAILURE'}[mode]
            if result[kind]['status']!=expected:raise ValueError(mode+' escaped')
            if mode!='ok' and 'cpu_us_per_day' in result[kind]:raise ValueError('invalid cost reported')
for mode in ('ok','short','failure','incomplete','badwork','digestdrift','failure_status','failure_missing','failure_denominator','failure_work','failure_clock'):exercise(mode)
print('PASS: success, calibration-cap, typed-failure, incomplete-denominator, work-schema digest-drift and five malformed typed-failure controls; no benchmark executed')
