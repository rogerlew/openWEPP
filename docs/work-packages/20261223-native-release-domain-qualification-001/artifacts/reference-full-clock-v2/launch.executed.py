"""One create-only, pinned component-reference invocation; no release claim."""
import datetime, hashlib, json, os, resource, subprocess, time
from pathlib import Path
BASE=Path(__file__).resolve().parent
BUNDLE=BASE/'reference-full-clock-v2'
OUT=BASE/'reference-full-clock-run-01'
REPO=Path('/home/roger/openWEPP-release-domain-20261223')
PRODUCER=BUNDLE/'full_clock_reference_v2.py'
PINS={str(PRODUCER):'38db1ea55b66bb8c3a34f463bcf5a57166b6f5ae34bda5edc9c96bb604f63995',str(BUNDLE/'control_manifest.json'):'706fd0504be01bf49ead5352a4efcd04d88cbf75b126c7e23c6eda29a6b8321a',str(BUNDLE/'hashes.sha256'):'c1e99b0743825eeab39889cc6e43e2c9a7d85cfa6f2b8d628f9a761b7e97a62d'}
def sha(path):
 with open(path,'rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def now():return datetime.datetime.now(datetime.timezone.utc).isoformat()
def observe(paths):
 out={}
 for p in sorted(paths):
  try:out[p]={'sha256':sha(p)}
  except Exception as exc:out[p]={'error':type(exc).__name__+': '+str(exc)}
 return out
def write(name,value):
 with (OUT/name).open('x') as f:json.dump(value,f,indent=2,allow_nan=False);f.write('\n');f.flush();os.fsync(f.fileno())
 fd=os.open(OUT,os.O_RDONLY|os.O_DIRECTORY);os.fsync(fd);os.close(fd)
OUT.mkdir(mode=0o700)
record={'start_utc':now(),'role':'DIAGNOSTIC_ONLY independent numerical full-clock component; not release acceptance','cwd':str(REPO),'launcher_sha256':sha(__file__),'expected':dict(PINS)}
watch=dict(PINS); before={}; rc=2; error=None; started=time.monotonic(); cpu=resource.getrusage(resource.RUSAGE_CHILDREN)
try:
 write('started.json',record)
 if any(sha(p)!=v for p,v in PINS.items()):raise RuntimeError('reviewed bundle pin mismatch')
 control=json.loads((BUNDLE/'control_manifest.json').read_text())['tracked']
 v5=REPO/'docs/work-packages/20261223-native-release-domain-qualification-001/artifacts/reference-lower-phase-v5'
 for name,value in control.items():watch[str(v5/name[3:] if name.startswith('v5/') else BUNDLE/name)]=value
 prep=json.loads((BUNDLE/'preparation.json').read_text())['manifest']
 watch.update(prep['source_files'])
 for field in ('input','immutable_owner_extract','thermal'):watch[prep[field]['path']]=prep[field]['sha256']
 for v in prep['diagnostic_transitive_custody'].values():watch[v['path']]=v['sha256']
 watch[prep['low_support']['may_low_reference']]=prep['low_support']['may_low_reference_sha256']
 watch[prep['low_support']['thermal_low_path']]=prep['low_support']['thermal_low_sha256']
 before=observe(watch);write('before.json',{'expected':watch,'observed':before})
 if any(before[p].get('sha256')!=v for p,v in watch.items()):raise RuntimeError('preflight artifact mismatch/missing')
 record['source_commit']=subprocess.check_output(['git','rev-parse','HEAD'],cwd=REPO,text=True).strip()
 ld='/nix/store/483x61iy35irm4wr2b7dwzihljhp6da2-zlib-1.3.2/lib:/nix/store/7vafhlh0lmcvi75jfyy09qwr4m3x1ks3-gcc-15.2.0-lib/lib'
 argv=['tools/dev/develop','env','CARGO_TARGET_DIR=/tmp/openwepp-release-domain-20261223-target','PYTHONPATH='+str(BASE.parent/'reference-python-dependencies'),'LD_LIBRARY_PATH='+ld,'tools/dev/heavy','.venv/bin/python',str(PRODUCER),'--root',str(REPO),'--execute','--control-sha256',PINS[str(BUNDLE/'control_manifest.json')],'--raw-results',str(OUT/'raw.json')]
 record['argv']=argv;write('invocation.json',record)
 with (OUT/'stdout.json').open('xb') as stdout,(OUT/'stderr.log').open('xb') as stderr:
  completed=subprocess.run(argv,cwd=REPO,env=dict(os.environ,OPENWEPP_TASK_ID='release-domain-storage-20261223'),stdout=stdout,stderr=stderr)
  rc=completed.returncode;record['producer_exit']=completed.returncode;stdout.flush();stderr.flush();os.fsync(stdout.fileno());os.fsync(stderr.fileno())
except Exception as exc:
 error=type(exc).__name__+': '+str(exc)
finally:
 after=observe(watch)
 unchanged=bool(before) and before==after and all(after[p].get('sha256')==v for p,v in watch.items())
 if not unchanged:rc=2
 if not unchanged or error is not None:write('launcher-failure.json',{'error':error,'exit':rc,'before':before,'after':after,'expected':watch})
 write('launcher-custody.json',{'expected':watch,'before':before,'after':after,'unchanged':unchanged})
 cpu_after=resource.getrusage(resource.RUSAGE_CHILDREN)
 record.update(exit=rc,error=error,end_utc=now(),wall_s=time.monotonic()-started,user_cpu_s=cpu_after.ru_utime-cpu.ru_utime,system_cpu_s=cpu_after.ru_stime-cpu.ru_stime,custody_unchanged=unchanged)
if rc==0:
 try:
  content=(OUT/'stdout.json').read_text();result=json.loads(content[content.index('{'):])
  if result['status']!='COMPONENT_REFERENCE_AND_COLD_STAGE_CHECKS_PASS_NOT_PRODUCTION_QUALIFICATION':raise RuntimeError('unexpected producer status')
  write('result.json',result)
 except Exception as exc:
  write('result-parse-failure.json',{'error':str(exc)});rc=2;record['error']='result parse: '+str(exc)
record.update(exit=rc,end_utc=now(),wall_s=time.monotonic()-started)
write('execution.json',record)
print(json.dumps({'exit':rc,'execution':str(OUT/'execution.json'),'wall_s':record['wall_s'],'error':error},indent=2))
raise SystemExit(rc)
