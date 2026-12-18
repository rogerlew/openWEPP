from pathlib import Path
import hashlib,json,subprocess,resource,time,shutil
ROOT=Path(__file__).resolve().parents[4]
OUT=Path(__file__).resolve().parent/'may-candidate-r8'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
before=json.loads((OUT/'source.json').read_text())
def execute(name,cmd):
 t=time.time();a=resource.getrusage(resource.RUSAGE_CHILDREN)
 with (OUT/(name+'.log')).open('xb') as log:r=subprocess.run(cmd,cwd=ROOT,stdout=log,stderr=subprocess.STDOUT)
 b=resource.getrusage(resource.RUSAGE_CHILDREN);result=dict(command=cmd,exit=r.returncode,started_unix=t,wall_seconds=time.time()-t,user_cpu_seconds=b.ru_utime-a.ru_utime,system_cpu_seconds=b.ru_stime-a.ru_stime)
 (OUT/(name+'-result.json')).write_text(json.dumps(result,indent=2)+'\n');print(name,json.dumps(result),flush=True);return r.returncode
(OUT/'handoff-evidence-note.json').write_text(json.dumps({'reason':'Author build session55925 was unknown to root tools after author returned; build process finished and binarymtime advanced. Repeat incremental build to establish retained command exit against root captured source; not a repeated May run.','source_manifest_phase':before['capture_phase']},indent=2)+'\n')
rc=execute('build-confirmation',['tools/dev/develop','tools/dev/heavy','cargo','build','--locked','--release','-p','openwepp-runner','--bin','openwepp-cli-hill'])
if rc==0:
 binary=OUT/'openwepp-cli-hill';shutil.copy2('/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-7d17adb821c3/release/openwepp-cli-hill',binary)
 (OUT/'binary.json').write_text(json.dumps(dict(sha256=sha(binary),source_patch_sha256=sha(OUT/'source.patch'),base=before['head']),indent=2)+'\n')
 rc=execute('cli',[str(binary),'--run-dir',str(OUT/'run'),'--run-file','case.run','--output-dir',str(OUT/'run/output'),'--policy','compat'])
 (OUT/'outputs.json').write_text(json.dumps({str(p.relative_to(OUT/'run')):sha(p) for p in sorted((OUT/'run').rglob('*')) if p.is_file() and p.name not in ('case.run','full-may-control-v2.json')},indent=2)+'\n')
git=lambda *x:subprocess.check_output(['git',*x],cwd=ROOT).decode().strip()
index=Path(git('rev-parse','--git-path','index'));index=index if index.is_absolute() else ROOT/index
changed=[p for p,h in before['files_sha256'].items() if not (ROOT/p).is_file() or sha(ROOT/p)!=h]
check=dict(changed=changed,head_unchanged=git('rev-parse','HEAD')==before['head'],index_unchanged=sha(index)==before['index_sha256'])
(OUT/'post-run-source-verification.json').write_text(json.dumps(check,indent=2)+'\n');print(json.dumps(check),flush=True)
raise SystemExit(int(rc!=0 or bool(changed) or not check['head_unchanged'] or not check['index_unchanged']))
