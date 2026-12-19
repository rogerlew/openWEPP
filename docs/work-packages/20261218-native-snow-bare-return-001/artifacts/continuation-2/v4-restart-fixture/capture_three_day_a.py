"""Capture authentic V4 A with only the final day remaining, for SC49 poisons."""
import argparse, hashlib, json, shutil, subprocess, time
from pathlib import Path
ap=argparse.ArgumentParser()
for name in ('binary','inputs','out'): ap.add_argument('--'+name,type=Path,required=True)
a=ap.parse_args(); binary=a.binary.resolve(); inputs=a.inputs.resolve(); out=a.out.resolve()
out.mkdir(exist_ok=False); run_dir=out/'run'; shutil.copytree(inputs,run_dir)
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def snapshot(p): return {str(f.relative_to(p)):sha(f) for f in sorted(p.rglob('*')) if f.is_file()}
bs=sha(binary); ss=sha(Path(__file__)); rows=[]
(out/'input-identity.json').write_text(json.dumps(dict(binary_sha256=bs,script_sha256=ss,inputs=snapshot(inputs)),indent=2)+'\n')
def run(label,args,expected=0):
    cmd=[str(binary),'--run-dir',str(run_dir),'--run-file','case.run','--output-dir',str(run_dir/'output'),'--policy','compat',*args]
    t=time.monotonic(); p=subprocess.run(cmd,capture_output=True)
    for suffix,data in (('stdout',p.stdout),('stderr',p.stderr)): (out/(label+'.'+suffix)).write_bytes(data)
    rows.append(dict(label=label,argv=cmd,cwd=str(Path.cwd()),exit=p.returncode,expected_exit=expected,wall_s=time.monotonic()-t))
    (out/'commands-results.json').write_text(json.dumps(rows,indent=2)+'\n')
    assert p.returncode==expected,(label,p.stderr.decode())
    assert sha(binary)==bs and sha(Path(__file__))==ss
    return p
def cp(day):
    paths=list(run_dir.glob(f'native-days/*/lane-000/day-{day}.restart.json')); assert len(paths)==1
    return paths[0]
def resume(day,stop=False):
    p=cp(day)
    return ['--supplied-native-resume',str(p),'--supplied-native-checkpoint-sha256',sha(p)]+(['--supplied-native-stop-after-commit'] if stop else [])
run('stop-day1',['--supplied-native-stop-after-commit'])
run('resume-stop-A-day2',resume(1,True))
v=json.loads(cp(2).read_text()); sink_paths=list(run_dir.glob('native-days/*/lane-000/day-2.json')); assert len(sink_paths)==1
sink_path=sink_paths[0]; sink=json.loads(sink_path.read_text())
assert v['version']==2 and sink['version']==4 and v['committed_sink_sha256']==sha(sink_path)
assert v['binding']==sink['binding'] and v['clock_cursor']==v['next_clock_ordinal']==96
common=[c['common_node'] for c in sink['cold_snow']['clocks'] if c['kind']=='common_node_v4']; assert common
assert v['committed_day_ordinal']==sink['identity']['day_ordinal']==1
assert v['committed_day_interval_id']==sink['identity']['day_interval_id']==2
assert v['event_clock_ids']==sink['common_node_continuation']['clock_ids']==[c['identity'] for c in common]
assert v['v4_basis']==sink['common_node_continuation']['basis']
assert all(c['basis']==v['v4_basis'] for c in common)
assert v['common_node']==common[-1]['post'] and v['common_node']['enthalpy_j_m2']!=sink['final_state']['litter']['enthalpy_j_m2']
shutil.copytree(run_dir,out/'checkpoint-A')
before=snapshot(run_dir); rejected=run('reject-final-day-stop',resume(2,True),1)
assert b'restart_final_stop' in rejected.stderr and snapshot(run_dir)==before
run('resume-final-day3',resume(2))
after=snapshot(run_dir); assert all(after.get(k)==v for k,v in before.items())
(out/'summary.json').write_text(json.dumps(dict(status='PASS',scope='authentic three-day V4 A; final-only stop rejects without mutation; ordinary final resume succeeds',binary_sha256=bs),indent=2)+'\n')
print('PASS: authentic three-day V4 A, final-only stop guard, final resume')
