from pathlib import Path
import subprocess,json,hashlib,time,sys,shutil
HERE=Path(__file__).resolve().parent
label=sys.argv[1]
OUT=HERE.parent/('may-candidate-'+label)
shutil.copy2(Path(__file__),OUT/'retry_may_terminal.executed.py')
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def inventory():return {str(p.relative_to(OUT/'run/native-days')):sha(p) for p in sorted((OUT/'run/native-days').rglob('*')) if p.is_file()}
before=inventory();binary=OUT/'openwepp-cli-hill';binary_hash=sha(binary)
cmd=[str(binary),'--run-dir',str(OUT/'run'),'--run-file','case.run','--output-dir',str(OUT/'run/output'),'--policy','compat']
start=time.time()
with (HERE/('may-'+label+'-retry.log')).open('xb') as log:r=subprocess.run(cmd,stdout=log,stderr=subprocess.STDOUT)
after=inventory();report=dict(command=cmd,binary_sha256=binary_hash,started_unix=start,wall_seconds=time.time()-start,exit=r.returncode,before=before,after=after,identical_native_day_bytes=before==after,binary_unchanged=binary_hash==sha(binary))
report['status']='PASS' if r.returncode==0 and before==after and len(after)==2 and report['binary_unchanged'] else 'FAIL'
(HERE/('may-'+label+'-retry.json')).write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)

raise SystemExit(0 if report["status"]=="PASS" else 1)
