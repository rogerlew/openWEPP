"""Reserved chronological candidate evaluation; only after exact final freeze."""
import copy,json,subprocess
from pathlib import Path
from freeze import P,FREEZE,sha,verify
from metrics import require,daily_observables,compare
from audit_hourly import audit
from audit_stages import audit as audit_stages
from audit_controller import audit as audit_controller
from normalize import receipt
from audit_events import audit as audit_events

def main():
    verify();identity=sha(FREEZE)
    manifest=json.loads((P/'inputs/workload-manifest.json').read_text())
    references=json.loads((P/'artifacts/reference-daily-observables.json').read_text())
    seeds={}
    for line in (P/'artifacts/inherited-hourly-reference.jsonl').open():
        r=json.loads(line)
        if r['record_kind']=='cell_start' and r['profile_id']=='practical':seeds[r['case_id']]=r['seed']
    outdir=P/'artifacts/heldout';outdir.mkdir(exist_ok=False)
    results={};raw_bindings=[]
    for case in manifest['cases']:
        case_id=case['case_id'];inp=json.loads((P/case['path']).read_text());pair=[]
        for traced in (False,True):
            label=case_id+('-traced' if traced else '-untraced');run_input=copy.deepcopy(inp);run_input['trace']=traced
            path=outdir/(label+'-input.json');path.write_text(json.dumps(run_input)+'\n')
            proc=subprocess.run([str(P/'artifacts/native-ground-radau-support'),'trajectory-eval','--input',str(path)],capture_output=True,text=True)
            (outdir/(label+'.json')).write_text(proc.stdout)
            (outdir/(label+'.stderr')).write_text(proc.stderr)
            raw_bindings.append({'case_id':case_id,'traced':traced,'exit':proc.returncode,'input':str(path.relative_to(P)),'input_sha256':sha(path),'stdout':str((outdir/(label+'.json')).relative_to(P)),'stdout_sha256':sha(outdir/(label+'.json')),'stderr_sha256':sha(outdir/(label+'.stderr'))})
            try:output=json.loads(proc.stdout)
            except json.JSONDecodeError:output={'status':'INVALID_OUTPUT','exit':proc.returncode}
            pair.append((proc.returncode,output))
        if any(code or output.get('status')!='SUCCESS' for code,output in pair):
            results[case_id]={'status':'FAIL','reason':'typed/incomplete/invalid trajectory','outputs':[output for _,output in pair]};continue
        try:
            a,b=(output for _,output in pair)
            require(a['case_id']==b['case_id']==case_id,'case lineage')
            require(a['completed_s']==b['completed_s']==604800 and a['completed_days']==b['completed_days']==7,'completed chronology')
            equivalence={k:v for k,v in a.items() if k!='accepted_supports'}=={k:v for k,v in b.items() if k!='accepted_supports'}
            require(equivalence and not a['accepted_supports'] and b['accepted_supports'],'trace equivalence')
            require(a['rollback'] is False and a['final_state']==a['hourly'][-1]['poststate'],'final committed state')
            require(a['work']['committed_s']==a['completed_s'] and a['work']['completed_days']==a['completed_days'],'work completion')
            count=len(b['accepted_supports'])
            require(a['work']['accepted_macro_supports']==count and a['work']['elementary_solves']>=3*count and a['work']['stage_evaluations']>=6*count,'accepted work lower bound')
            normalized=[{**row,'receipt':receipt(row['receipt'],a['receipt_names'])} for row in a['hourly']]
            comparison=compare(daily_observables(normalized),references[case_id],manifest['finest_reference_profile'])
            closure=audit(seeds[case_id],normalized)
            stage_audit=audit_stages(inp,b)
            controller_audit=audit_controller(inp,b)
            event_audit=audit_events(b)
            results[case_id]={'status':'PASS' if comparison['status']==closure['status']=='PASS' else 'FAIL','trace_equivalence':equivalence,'comparison':comparison,'hourly_closure':closure,'stage_audit':stage_audit,'controller_audit':controller_audit,'event_audit':event_audit,'work':a['work']}
        except (ValueError,KeyError,TypeError,IndexError) as error:
            results[case_id]={'status':'FAIL','reason':'candidate evidence audit failed','error':str(error),'raw_output_retained':True}

    verify();require(sha(FREEZE)==identity,'freeze identity drift')
    report={'status':'PASS' if all(r['status']=='PASS' for r in results.values()) else 'FAIL','freeze_sha256':identity,'raw_bindings':raw_bindings,'development_exposure':{'freeze_thaw':'first24forcing intervals used once in failing behavioral probe; full7daycontinuation unexecuted before freeze, not wholly unseen','other_cases':'no chronological development execution'},'cases':results}
    (P/'artifacts/heldout-evaluation.json').write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps({'status':report['status'],'cases':{k:v['status'] for k,v in results.items()}}))
if __name__=='__main__':main()
