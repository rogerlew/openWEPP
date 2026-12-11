"""Frozen protocol paired chronological costs; preserves every attempted batch."""
import argparse,hashlib,json,statistics,subprocess,math
from fractions import Fraction
from pathlib import Path
from freeze import FREEZE, verify
P=Path(__file__).resolve().parents[1]
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def require(ok,msg):
    if not ok:raise ValueError(msg)
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--freeze',type=Path,required=True);args=parser.parse_args()
    require(args.freeze.resolve()==FREEZE.resolve(),'canonical final freeze required')
    freeze=verify(); freeze_sha=sha(FREEZE)
    proto=json.loads((P/'inputs/cost-protocol.json').read_text());t=proto['timing']
    require(sha(P/proto['input_manifest'])==proto['input_manifest_sha256'],'workload drift')
    manifest=json.loads((P/proto['input_manifest']).read_text())
    raw=P/'artifacts/chronological-cost.jsonl'
    require(not raw.exists(),'refuse overwrite prior measured costs')
    results={}; signatures={}
    with raw.open('x') as log:
        def run(kind,case,n,phase,batch):
            spec=proto[kind]
            cmd=[str(P/spec['binary']),*[s.replace('<case>',case).replace('<n>',str(n)) for s in spec['command']]]
            proc=subprocess.run(cmd,cwd=P,text=True,capture_output=True)
            entry={'kind':kind,'case_id':case,'phase':phase,'batch':batch,'requested_iterations':n,'returncode':proc.returncode,'stderr':proc.stderr}
            try:entry['result']=json.loads(proc.stdout)
            except json.JSONDecodeError:entry['invalid_stdout']=proc.stdout
            log.write(json.dumps(entry)+'\n');log.flush()
            require(proc.returncode==0 and 'result' in entry,'batch command failure; raw evidence retained')
            r=entry['result'];require(r['case_id']==case and r['iterations']==n,'batch identity')
            w=r['work']
            expected=set(proto['work_schema']['candidate']) if kind=='candidate' else {'accepted_steps','rejected_steps','event_counts'}
            require(set(w)==expected,'work field inventory')
            numeric=expected if kind=='candidate' else {'accepted_steps'}
            require(all(type(w[k]) in (int,float) and math.isfinite(w[k]) and w[k]>=0 for k in numeric),'invalid work counter')
            require(all(type(w[k]) is int for k in numeric if k!='committed_s'),'noninteger count')
            require(type(r['cpu_ns']) is int and r['cpu_ns']>=0 and type(r['wall_ns']) is int and r['wall_ns']>0,'clock evidence')
            if kind=='baseline':require(w['rejected_steps']==w['event_counts']=='NOT_EXPOSED','baseline counter claims')
            if r['status']!='SUCCESS':
                require(r['status']=='TYPED_FAILURE' and type(r['completed_days']) is int and r['completed_days']==0,'invalid typed failure denominator/status')
                failure=r.get('failure');require(isinstance(failure,dict) and failure,'missing typed failure payload')
                if kind=='candidate':
                    require(len(failure)==1 and next(iter(failure)) in {'InvalidInput','NumericalFailure','WorkLimit','RejectedAtMinimum'},'unknown trajectory failure variant')
                    detail=next(iter(failure.values()));require(isinstance(detail,dict) and detail,'invalid trajectory failure payload')
                    require(w['completed_days']<=7*n and w['committed_s']<=604800*n,'failure work exceeds requested transaction')
                    if 'InvalidInput' in failure:require(isinstance(detail.get('field'),str) and detail['field'],'missing invalid-input field')
                    else:
                        require(detail.get('rollback') is True and isinstance(detail.get('attempted_work'),dict),'missing failure rollback/work')
                        attempted=detail['attempted_work'];require(set(attempted)==expected,'failure attempted-work inventory')
                        require(all(type(attempted[k]) in (int,float) and math.isfinite(attempted[k]) and 0<=attempted[k]<=w[k] for k in numeric),'invalid failure attempted work')
                        require(all(type(attempted[k]) is int for k in numeric if k!='committed_s'),'noninteger failure attempted count')
                else:require(isinstance(failure.get('code'),str) and failure['code'] and isinstance(failure.get('message'),str) and failure['message'],'invalid baseline typed failure')
                return r
            require(r.get('failure') is None,'success with failure')
            if kind=='candidate':require(w['completed_days']==7*n and w['committed_s']==604800*n,'work completion discrepancy')
            digest=r['output_digest'];require(isinstance(digest,str) and len(digest)>=16 and all(c in '0123456789abcdef' for c in digest),'missing output digest')
            signature=(digest,tuple((k,Fraction(w[k])/n) for k in sorted(numeric)))
            key=(kind,case)
            require(key not in signatures or signatures[key]==signature,'nondeterministic workload/output across batches')
            signatures[key]=signature
            require(r['completed_days']==7*n,'incomplete completed-day denominator')
            require(type(r['cpu_ns']) is int and r['cpu_ns']>=0 and type(r['wall_ns']) is int and r['wall_ns']>0,'clock evidence')
            return r
        for ci,case_entry in enumerate(manifest['cases']):
            case=case_entry['case_id'];results[case]={}
            order=['baseline','candidate'] if ci%2==0 else ['candidate','baseline']
            for kind in order:
                n=t['calibration_start_transactions']
                while True:
                    r=run(kind,case,n,'calibration',0)
                    if r['status']!='SUCCESS' or r['cpu_ns']>=t['calibration_target_cpu_ns'] or n>=t['maximum_calibration_transactions']:break
                    n*=t['calibration_multiplier']
                if r['status']!='SUCCESS':
                    results[case][kind]={'status':r['status'],'failure':r.get('failure'),'work':r.get('work'),'cost_per_completed_day':'NOT_MEASURED'};continue
                if r['cpu_ns']<t['calibration_target_cpu_ns']:
                    results[case][kind]={'status':'INVALID_MEASUREMENT','reason':'calibration cap reached before minimum CPU duration'};continue
                batches=[]
                for i in range(t['repetitions']):
                    r=run(kind,case,n,'measurement',i+1);batches.append(r)
                    if r['status']!='SUCCESS':break
                valid=all(r['status']=='SUCCESS' and r['cpu_ns']>=t['minimum_measurement_cpu_ns'] for r in batches) and len(batches)==t['repetitions']
                if not valid:
                    results[case][kind]={'status':'INVALID_MEASUREMENT','reason':'failed/incomplete/short CPU batch; retained without complete-day cost claim'};continue
                cpu=[r['cpu_ns']/r['completed_days']/1000 for r in batches];wall=[r['wall_ns']/r['completed_days']/1000 for r in batches]
                results[case][kind]={'status':'MEASURED','iterations_per_batch':n,'cpu_us_per_day':{'min':min(cpu),'median':statistics.median(cpu),'max':max(cpu)},'wall_us_per_day':{'min':min(wall),'median':statistics.median(wall),'max':max(wall)},'work_last_batch':batches[-1]['work']}
            if all(results[case][k]['status']=='MEASURED' for k in ('baseline','candidate')):
                results[case]['cpu_median_reduction_percent']=100*(1-results[case]['candidate']['cpu_us_per_day']['median']/results[case]['baseline']['cpu_us_per_day']['median'])
    verify();require(sha(FREEZE)==freeze_sha,'freeze identity drift')
    report={'freeze_sha256':freeze_sha,'bound_files':freeze['files'],'scope':proto['claims'],'protocol_sha256':sha(P/'inputs/cost-protocol.json'),'raw_sha256':sha(raw),'results':results}
    (P/'artifacts/chronological-cost-summary.json').write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps(report))
if __name__=='__main__':main()
