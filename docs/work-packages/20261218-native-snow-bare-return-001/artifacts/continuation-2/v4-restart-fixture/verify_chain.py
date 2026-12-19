"""Actual CLI SC49 four-day chain; fresh process at each boundary."""
import argparse, hashlib, json, shutil, subprocess, time
from pathlib import Path
ap=argparse.ArgumentParser()
for n in ('binary','inputs','out'): ap.add_argument('--'+n,type=Path,required=True)
a=ap.parse_args(); binary=a.binary.resolve(); inputs=a.inputs.resolve(); out=a.out.resolve()
out.mkdir(exist_ok=False)
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def snapshot(p): return {str(x.relative_to(p)):sha(x) for x in sorted(p.rglob('*')) if x.is_file()}
bs=sha(binary); ss=sha(Path(__file__)); rows=[]
def run(label,root,args=(),expected=0):
    cmd=[str(binary),'--run-dir',str(root),'--run-file','case.run','--output-dir',str(root/'output'),'--policy','compat',*args]
    t=time.monotonic(); p=subprocess.run(cmd,capture_output=True)
    for suffix,data in [('stdout',p.stdout),('stderr',p.stderr)]: (out/(label+'.'+suffix)).write_bytes(data)
    rows.append(dict(label=label,argv=cmd,cwd=str(Path.cwd()),exit=p.returncode,expected_exit=expected,wall_s=time.monotonic()-t))
    (out/'commands-results.json').write_text(json.dumps(rows,indent=2)+'\n')
    assert p.returncode==expected,(label,p.stderr.decode())
    assert sha(binary)==bs and sha(Path(__file__))==ss
def cp(root,day): return next(root.glob(f'native-days/*/lane-000/day-{day}.restart.json'))
def args(root,day,stop=False):
    p=cp(root,day)
    return ['--supplied-native-resume',str(p),'--supplied-native-checkpoint-sha256',sha(p)]+(['--supplied-native-stop-after-commit'] if stop else [])
def unchanged(root,before):
    now=snapshot(root); assert all(now.get(k)==v for k,v in before.items())
def manifest(root):
    m=json.loads((root/'output/openwepp_hillslope_run_manifest.json').read_text())
    for k in ('argv','invoked_utc'): m.pop(k)
    return json.loads(json.dumps(m).replace(str(root),'$RUN'))
control=out/'uninterrupted'; chain=out/'chain'
for root in (control,chain): shutil.copytree(inputs,root)
(out/'input-identity.json').write_text(json.dumps(dict(binary_sha256=bs,script_sha256=ss,inputs=snapshot(inputs),scope='mechanical CLI continuation; concurrent runtime is not deployment timing'),indent=2)+'\n')
run('uninterrupted',control)
run('stop-day1',chain,['--supplied-native-stop-after-commit'])
assert json.loads(cp(chain,1).read_text())['version']==1
before=snapshot(chain); run('resume-stop-A-day2',chain,args(chain,1,True)); unchanged(chain,before)
v=json.loads(cp(chain,2).read_text()); assert v['version']==2 and v['clock_cursor']==96 and v['next_clock_ordinal']==96 and v['event_clock_ids']
sink_paths=list(chain.glob('native-days/*/lane-000/day-2.json')); assert len(sink_paths)==1
sink_path=sink_paths[0]; sink=json.loads(sink_path.read_text())
assert sink['version']==4 and v['committed_sink_sha256']==sha(sink_path)
assert v['binding']==sink['binding']
assert v['committed_day_ordinal']==sink['identity']['day_ordinal']==1
assert v['committed_day_interval_id']==sink['identity']['day_interval_id']==2
common=[c['common_node'] for c in sink['cold_snow']['clocks'] if c['kind']=='common_node_v4']
assert common
assert v['event_clock_ids']==sink['common_node_continuation']['clock_ids']==[c['identity'] for c in common]
assert v['v4_basis']==sink['common_node_continuation']['basis']
assert v['common_node']==common[-1]['post']
assert v['common_node']['enthalpy_j_m2']!=sink['final_state']['litter']['enthalpy_j_m2']
shutil.copytree(chain,out/'checkpoint-A')
before=snapshot(chain); run('resume-stop-B-day3',chain,args(chain,2,True)); unchanged(chain,before)
v=json.loads(cp(chain,3).read_text()); assert v['version']==1 and v['next_clock_ordinal']==144
shutil.copytree(chain,out/'checkpoint-B')
before=snapshot(chain); run('reject-final-day-stop',chain,args(chain,3,True),1); assert snapshot(chain)==before
run('resume-C-day4',chain,args(chain,3)); unchanged(chain,before)
for day in range(1,5):
    for suffix in ('.json','.manifest.json'):
        pat=f'native-days/*/lane-000/day-{day}{suffix}'
        assert next(control.glob(pat)).read_bytes()==next(chain.glob(pat)).read_bytes(),pat
assert manifest(control)==manifest(chain)
before=snapshot(chain); run('reject-completed-successor-replay',chain,args(chain,3),1); assert snapshot(chain)==before
assert b'restart_completed' in (out/'reject-completed-successor-replay.stderr').read_bytes()
for day,stem in ((2,'A'),(3,'B')):
    for target in ('checkpoint','marker'):
        root=out/f'poison-{stem}-{target}'; shutil.copytree(out/f'checkpoint-{stem}',root)
        argv=args(root,day); p=cp(root,day)
        if target=='marker': p=p.with_suffix('.marker.json')
        v=json.loads(p.read_text())
        if target=='checkpoint': v['next_clock_ordinal']+=1
        else: v['context']['committed_day_interval_id']+=1
        p.write_text(json.dumps(v,separators=(',',':')))
        before=snapshot(root); run(f'reject-{stem}-{target}',root,argv,1); assert snapshot(root)==before
(out/'comparison.json').write_text(json.dumps(dict(verdict='PASS',days=4,chain='V1 day1 -> V4 A day2 -> V1 B day3 -> final C day4',daily_bytes_equal=True,manifests_equal=True,prior_prefix_unchanged=True,final_day_stop_rejected_without_mutation=True,completed_replay_rejected=True,actual_copied_mutations_rejected=4,binary_sha256=bs),indent=2)+'\n')
print('PASS: SC49 actual CLI chain, exact daily bytes, final-day guard, replay and four copied poisons')
