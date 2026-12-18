"""Execute unchanged independent full48 with complete pre/post source custody."""
from pathlib import Path
import datetime,hashlib,json,os,resource,subprocess,sys,time
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[4]
ART=HERE.parent
PRIOR=ROOT/'docs/work-packages/20261217-native-phase-publication-001/artifacts/independent-audit'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
freeze=HERE/'r15-full-pre-freeze.json';prior=json.loads(freeze.read_text())
files={}
for name,expected in prior['files'].items():
 copied=ROOT/name
 assert sha(copied)==expected,name
 prefix=HERE/'r15-full-source'
 if copied.is_relative_to(prefix):
  rel=copied.relative_to(prefix)
  if rel.parts[0]=='dependencies':actual=PRIOR/'fixtures'/rel
  elif rel.parts[0]=='transport-low-v2':actual=ART/rel
  elif rel.name=='native_b_phase_reference.py':actual=PRIOR/rel
  else:actual=HERE/rel
 else:actual=copied
 assert sha(actual)==expected,str(actual)
 files[str(actual.relative_to(ROOT))]=expected
files[str(Path(__file__).resolve().relative_to(ROOT))]=sha(Path(__file__))
out=HERE/'r16-execution';out.mkdir()
control=ROOT/'docs/work-packages/20261217-native-phase-publication-001/artifacts/may-terminal-r11/run/full-may-control-v2.json'
thermal=ROOT/'docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/resolved/thermal.npz'
bare=HERE/'may-bare-prefix-canonical-euler-r13.json'
result=out/'full48.json'
cmd=[str(ROOT/'.venv/bin/python'),str(HERE/'run_canonical_euler_full48.py'),str(control),str(thermal),str(bare),str(result)]
overrides={'OPENBLAS_NUM_THREADS':'1','OMP_NUM_THREADS':'1','MKL_NUM_THREADS':'1','NUMEXPR_NUM_THREADS':'1','PYTHONPATH':'/workdir/.cache/openwepp/reference-python/native-snow-depletion-20261217-py312','LD_LIBRARY_PATH':'/usr/lib/x86_64-linux-gnu'}
env=dict(os.environ,**overrides)
versions=subprocess.check_output([cmd[0],'-c','import sys,numpy,scipy,miepython,mpmath,json;print(json.dumps(dict(python=sys.version,numpy=numpy.__version__,scipy=scipy.__version__,miepython=miepython.__version__,mpmath=mpmath.__version__)))'],env=env,cwd=ROOT,text=True)
pre={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'cwd':str(ROOT),'argv':cmd,'environment_overrides':overrides,'versions':json.loads(versions),'python_executable_sha256':sha((ROOT/'.venv/bin/python').resolve()),'prior_freeze_sha256':sha(freeze),'actual_source_inputs_sha256':files}
(out/'pre-execution.json').write_text(json.dumps(pre,indent=2,sort_keys=True)+'\n')
(out/'execute_full48_custody.executed.py').write_bytes(Path(__file__).read_bytes())
before=resource.getrusage(resource.RUSAGE_CHILDREN);start=time.monotonic()
with (out/'execution.log').open('xb') as log:run=subprocess.run(cmd,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
after=resource.getrusage(resource.RUSAGE_CHILDREN)
changed=[name for name,digest in files.items() if sha(ROOT/name)!=digest]
post={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'exit':run.returncode,'wall_seconds':time.monotonic()-start,'user_cpu_seconds':after.ru_utime-before.ru_utime,'system_cpu_seconds':after.ru_stime-before.ru_stime,'pre_execution_sha256':sha(out/'pre-execution.json'),'prior_freeze_sha256':sha(freeze),'output_sha256':sha(result) if result.exists() else None,'changed_sources':changed}
if run.returncode==0:
 data=json.loads(result.read_text());post['reference_status']=data['status'];post['rows_by_arm']={arm:len(body['rows']) for arm,body in data['arms'].items()}
post['status']='PASS' if run.returncode==0 and not changed and post.get('reference_status')=='EXECUTED_48' and all(n==38 for n in post.get('rows_by_arm',{}).values()) else 'FAIL'
(out/'post-execution.json').write_text(json.dumps(post,indent=2,sort_keys=True)+'\n');print(json.dumps(post),flush=True)
raise SystemExit(post['status']!='PASS')
