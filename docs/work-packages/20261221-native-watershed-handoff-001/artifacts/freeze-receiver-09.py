from pathlib import Path
import hashlib,json,subprocess,time,resource,os,tempfile,shutil
from datetime import datetime,timezone
scratch=tempfile.mkdtemp(prefix='nwhb.',dir='/tmp')
p=Path('docs/work-packages/20261221-native-watershed-handoff-001');out=p/'artifacts/receiver-stable-09';out.mkdir(exist_ok=False)
roots=['.gitattributes','crates','src','tests','tools','.cargo','.config','Cargo.toml','Cargo.lock','build.rs','rust-toolchain.toml','flake.nix','flake.lock','nix','docs/specifications']
def git(*args):return subprocess.check_output(['git',*args])
def sha(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def capture():
 patch=git('diff','HEAD','--binary','--',*roots)
 changed=git('diff','HEAD','--name-only','--',*roots).decode().splitlines()
 untracked=git('ls-files','--others','--exclude-standard','--',*roots).decode().splitlines()
 return patch,{'base':git('rev-parse','HEAD').decode().strip(),'patch_sha256':hashlib.sha256(patch).hexdigest(),'changed_files':{x:sha(x) for x in changed if Path(x).is_file()},'untracked_sources':{x:sha(x) for x in untracked},'inputs':{str(x.relative_to(p)):sha(x) for x in sorted((p/'inputs').rglob('*')) if x.is_file()}}
patch,before=capture();assert not before['untracked_sources'];(out/'source.patch').write_bytes(patch);(out/'source.json').write_text(json.dumps(before,indent=2)+'\n')
argv=['tools/dev/develop','bash','-eu','-c',f'export TMPDIR={scratch} CARGO_TARGET_DIR=/tmp/nwh-target-20261221; rustc -Vv; cargo -V; tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill --bin open_wepp_runner --bin openwepp-cli-watershed --message-format=json-render-diagnostics']
r={'driver_sha256':sha(Path(__file__)),'argv':argv,'source_record_sha256':sha(out/'source.json'),'patch_sha256':before['patch_sha256'],'start_utc':datetime.now(timezone.utc).isoformat(),'status':'frozen intermediate build; not whole-package qualification'}
(out/'build-started.json').write_text(json.dumps(r,indent=2)+'\n');start=time.perf_counter();cpu=resource.getrusage(resource.RUSAGE_CHILDREN)
with (out/'build.log').open('wb') as log:result=subprocess.run(argv,stdout=log,stderr=subprocess.STDOUT,env={**os.environ,'TMPDIR':scratch})
aftercpu=resource.getrusage(resource.RUSAGE_CHILDREN);_,after=capture();(out/'source.after.json').write_text(json.dumps(after,indent=2)+'\n')
r.update(exit=result.returncode,end_utc=datetime.now(timezone.utc).isoformat(),wall_seconds=time.perf_counter()-start,user_cpu_seconds=aftercpu.ru_utime-cpu.ru_utime,system_cpu_seconds=aftercpu.ru_stime-cpu.ru_stime,source_unchanged=before==after and r['driver_sha256']==sha(Path(__file__)))
if result.returncode==0:
 libraries={};features=[]
 for line in (out/'build.log').read_text().splitlines():
  if not line.startswith('{'):continue
  item=json.loads(line)
  if item.get('reason')!='compiler-artifact':continue
  name=item.get('target',{}).get('name')
  if name=='openwepp_hillslope_orchestrator':features.append(item['features'])
  if name in ('openwepp_input_contract','openwepp_runner'):
   paths=[Path(x) for x in item.get('filenames',[]) if x.endswith('.rlib')]
   if len(paths)==1:libraries[name]={'path':str(paths[0].resolve()),'sha256':sha(paths[0])}
 assert features and not any(features)
 assert set(libraries)=={'openwepp_input_contract','openwepp_runner'}
 r['libraries']=libraries;r['orchestrator_features']=features
 frozen=Path('/workdir/.cache/openwepp/native-watershed-20261221-baseline-binaries/receiver-stable-09')
 frozen.mkdir(exist_ok=False)
 r['binaries']={}
 for n in ['openwepp-cli-hill','open_wepp_runner','openwepp-cli-watershed']:
  src=Path('/tmp/nwh-target-20261221/release')/n;dst=frozen/n
  shutil.copy2(src,dst);dst.chmod(0o555)
  assert sha(src)==sha(dst)
  r['binaries'][n]={'path':str(dst),'sha256':sha(dst)}

(out/'build-record.json').write_text(json.dumps(r,indent=2)+'\n');print(json.dumps({k:r[k] for k in ['exit','wall_seconds','source_unchanged']}));assert result.returncode==0 and before==after
