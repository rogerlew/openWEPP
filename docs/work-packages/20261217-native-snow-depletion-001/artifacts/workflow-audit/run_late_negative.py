"""Execute the analytically outside-cover-domain control and exact failed retry."""
import argparse, hashlib, json, shutil, subprocess, time
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('label');p.add_argument('binary');a=p.parse_args()
art=Path(__file__).resolve().parent.parent
out=art/('late-negative-'+a.label);out.mkdir()
shutil.copy2(Path(__file__),out/'run_late_negative.executed.py')
source=art/'late-cover-negative/ordinal94-p2.json'
sha=lambda x:hashlib.sha256(x.read_bytes()).hexdigest()
assert sha(source)=='59c088eb17247548e853da8f6332127feb32032e1735c30e78836e621c4c01e9'
binary=Path(a.binary).resolve();binary_sha=sha(binary)
shutil.copy2(source,out/'input.json')
(out/'case.run').write_text('schema = "openwepp-hillslope-runfile-v1"\nrun_name = "late-cover-negative"\nunit_system = "metric"\n\n[inputs]\nsupplied_native_ground_v2 = "input.json"\n\n[outputs]\nnative_daily = "native-days"\n')
cmd=[str(binary),'--run-dir',str(out),'--run-file','case.run','--output-dir',str(out/'output'),'--policy','compat']
inv=lambda:{str(f.relative_to(out/'native-days')):sha(f) for f in sorted((out/'native-days').rglob('*')) if f.is_file()}
results=[]
for attempt in (1,2):
 start=time.time()
 with (out/f'cli-{attempt}.log').open('xb') as log:r=subprocess.run(cmd,stdout=log,stderr=subprocess.STDOUT)
 results.append(dict(attempt=attempt,exit=r.returncode,wall_seconds=time.time()-start,outputs=inv()))
report=dict(command=cmd,binary_sha256=binary_sha,input_sha256=sha(source),attempts=results,binary_unchanged=sha(binary)==binary_sha)
outputs=results[0]['outputs']
report['status']='PASS' if all(r['exit']==1 for r in results) and len(outputs)==2 and all('/day-1.' in n for n in outputs) and outputs==results[1]['outputs'] and report['binary_unchanged'] else 'FAIL'
(out/'result.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
raise SystemExit(report['status']!='PASS')
