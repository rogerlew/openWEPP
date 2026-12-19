"""Capture authentic V4 A with positive endpoint snow; never execute day3."""
import argparse, hashlib, json, shutil, subprocess, time
from pathlib import Path
ap=argparse.ArgumentParser()
for name in ('binary','inputs','out','baseline'): ap.add_argument('--'+name,type=Path,required=True)
a=ap.parse_args(); binary=a.binary.resolve(); inputs=a.inputs.resolve(); out=a.out.resolve()
baseline=a.baseline.resolve()
out.mkdir(exist_ok=False); run_dir=out/'run'; shutil.copytree(inputs,run_dir)
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def snapshot(p): return {str(f.relative_to(p)):sha(f) for f in sorted(p.rglob('*')) if f.is_file()}
bs=sha(binary); ss=sha(Path(__file__)); rows=[]
(out/'input-identity.json').write_text(json.dumps(dict(binary_sha256=bs,script_sha256=ss,inputs=snapshot(inputs)),indent=2)+'\n')
(out/'baseline-identity.json').write_text(json.dumps({f'day-{d}.json':sha(baseline/f'day-{d}.json') for d in (1,2)},indent=2)+'\n')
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
old=json.loads((baseline/'day-2.json').read_text())
day1=next(run_dir.glob('native-days/*/lane-000/day-1.json'))
assert day1.read_bytes()==(baseline/'day-1.json').read_bytes()
assert sink['initial_state']==old['initial_state'] and sink['final_state']==old['final_state']
assert sink['cold_snow']['clocks'][:-1]==old['cold_snow']['clocks'][:-1]
last=sink['cold_snow']['clocks'][-1]['cold']; oldlast=old['cold_snow']['clocks'][-1]['cold']
for key in ('ground','identity','pre_cover','pre_snow','radiation','request_interval_id','thermal_interval_id','cover_proposal_id'):
    assert last[key]==oldlast[key],key
receipt=last['endpoint_receipt']; snow=sink['cold_snow']['final_snow']
assert receipt['receipt_id']=='sc49-mechanical-midnight-positive-snow-95'
assert receipt['clock_ordinal']==95 and receipt['end_epoch_s']==172800
assert snow is not None and snow==last['post_snow']
assert abs(snow['mass_kg_m2']-1.0)<=1e-9
assert abs(snow['enthalpy_j_m2']-receipt['enthalpy_j_m2'])<=1e-6
assert abs(snow['enthalpy_j_m2']-2100.0*snow['mass_kg_m2']*(snow['temperature_k']-273.15))<=1e-6
assert snow['density_kg_m3']==100.0 and snow['age_days']==0.0
assert abs(snow['thickness_m']-snow['mass_kg_m2']/snow['density_kg_m3'])<=1e-9
cover=sink['cold_snow']['final_cover']; assert cover==last['post_cover'] and cover['fraction']>0.0
assert 1.0<snow['mass_kg_m2']/cover['fraction']<=11.0
inner=json.loads(bytes(v['consumer_checkpoint']))
assert inner['occupied_snow_event'] is not None
assert inner['generic_cold_cover']['fraction']==cover['fraction']
(out/'endpoint-proof.json').write_text(json.dumps(dict(day1_bytes_unchanged=True,prior47_day2_clocks_unchanged=True,last_ground_and_forcing_unchanged=True,terminal_ground_unchanged=True,receipt=receipt,terminal_snow=snow,terminal_cover=cover,historical_common_node=v['common_node']),indent=2)+'\n')
shutil.copytree(run_dir,out/'checkpoint-A')
before=snapshot(run_dir); rejected=run('reject-final-day-stop',resume(2,True),1)
assert b'restart_final_stop' in rejected.stderr and snapshot(run_dir)==before
(out/'summary.json').write_text(json.dumps(dict(status='PASS',scope='authentic positive-terminal-snow V4 A; authenticated final-only stop rejects without mutation; no day3 execution',binary_sha256=bs),indent=2)+'\n')
print('PASS: positive-terminal-snow V4 A and atomic final-stop admission; no day3 execution')
