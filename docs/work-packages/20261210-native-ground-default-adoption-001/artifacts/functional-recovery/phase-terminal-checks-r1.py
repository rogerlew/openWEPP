#!/usr/bin/env python3
"""Serial frozen-cut validation and required unchanged control pair; no adoption."""
from pathlib import Path
import datetime, hashlib, json, os, shutil, subprocess, time
ROOT=Path(__file__).resolve().parents[5]
os.chdir(ROOT)
FR=Path(__file__).resolve().parent
freeze=json.loads((FR/'native-b-phase-continuation-r1/phase-source-freeze-r3/source.json').read_text())
result={'source_base':freeze['base'],'source_patch_sha256':freeze['patch_sha256'],'status':'WAITING_FOR_FULL_CORRECTNESS','checks':[],'qualification':'HOLD'}
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def save(): (FR/'phase-terminal-checks-r1.json').write_text(json.dumps(result,indent=2)+'\n')
def frozen():
 for f,h in freeze['files_sha256'].items():
  if sha(ROOT/f)!=h: raise RuntimeError('frozen source drift: '+f)
def check(name,command):
 frozen()
 item={'name':name,'command':command,'start_utc':datetime.datetime.now(datetime.timezone.utc).isoformat()}
 start=time.monotonic()
 with (FR/('phase-terminal-'+name+'-r1.log')).open('w') as out:
  code=subprocess.run(command,stdout=out,stderr=subprocess.STDOUT).returncode
 item.update(exit_code=code,wall_seconds=time.monotonic()-start,log_sha256=sha(FR/('phase-terminal-'+name+'-r1.log')))
 result['checks'].append(item);save();frozen()
 return code
save()
while json.loads((FR/'phase-full-correctness-r1.json').read_text())['status']=='RUNNING': time.sleep(5)
frozen();result['status']='RUNNING';save()
for name,cmd in [('fmt','cargo fmt --all -- --check'),('clippy','cargo clippy --locked --workspace --all-targets -- -D warnings'),('doctests','cargo test --workspace --doc --locked'),('auth11','cargo nextest run --locked --test auth11_required_suite_obligation_guards_contract --status-level fail'),('release','cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill')]:
 code=check(name,['tools/dev/develop','bash','-eu','-c','export TMPDIR=/tmp/owng-_qmf9d08; tools/dev/heavy '+cmd])
 if name=='release' and code: raise RuntimeError('release build failed')
source=Path('/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-7d17adb821c3/release/openwepp-cli-hill')
bindir=Path('/workdir/.cache/openwepp/package-artifacts/20261210-native-ground-default-adoption-001/native-b-phase-frozen-r3')
bindir.mkdir(exist_ok=True,parents=True)
binary=bindir/'openwepp-cli-hill';shutil.copy2(source,binary)
result['binary_path']=str(binary);result['binary_sha256']=sha(binary);save()
for name,oldname in [('dark','native-b-daylight-dark-regression-r1'),('daylight','native-b-daylight-cli-r1')]:
 old=FR/oldname;new=FR/('phase-'+name+'-regression-r1');new.mkdir(exist_ok=False)
 shutil.copy2(old/'case.run',new/'case.run')
 import tomllib
 inputname=tomllib.loads((new/'case.run').read_text())['inputs']['supplied_native_ground_v2']
 shutil.copy2(old/inputname,new/inputname)
 command=[str(binary),'--run-dir',str(new),'--run-file','case.run','--output-dir',str(new/'output'),'--policy','compat']
 row={'command':command,'source_base':freeze['base'],'source_patch_sha256':freeze['patch_sha256'],'binary_sha256':sha(binary),'input_sha256':sha(new/inputname),'start_utc':datetime.datetime.now(datetime.timezone.utc).isoformat()}
 start=time.monotonic()
 with (new/'stdout.log').open('w') as out,(new/'stderr.log').open('w') as err:
  row['exit_code']=subprocess.run(command,stdout=out,stderr=err).returncode
 row['wall_seconds']=time.monotonic()-start
 rel=Path('native-days/20240501/lane-000/day-1.json')
 row['expected_output_sha256']=sha(old/rel)
 row['output_sha256']=sha(new/rel) if (new/rel).exists() else None
 row['byte_preservation']=row['exit_code']==0 and (new/rel).read_bytes()==(old/rel).read_bytes()
 (new/'execution.json').write_text(json.dumps(row,indent=2)+'\n')
 result['checks'].append({'name':name+'-control','exit_code':row['exit_code'],'byte_preservation':row['byte_preservation'],'execution':str(new/'execution.json')});save();frozen()
result['status']='COMPLETE';result['ended_utc']=datetime.datetime.now(datetime.timezone.utc).isoformat();save()
print(json.dumps(result,indent=2))
