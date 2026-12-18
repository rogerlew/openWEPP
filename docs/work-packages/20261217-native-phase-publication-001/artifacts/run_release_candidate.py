from pathlib import Path
import subprocess,json,time,os,shutil,hashlib
root=Path.cwd();a=root/'docs/work-packages/20261217-native-phase-publication-001/artifacts';out=a/'release-terminal-r11';out.mkdir()
results=[]
for name,command in [('doctests',['tools/dev/heavy','cargo','test','--locked','--workspace','--doc']),('release-build',['tools/dev/heavy','cargo','build','--locked','--release','-p','openwepp-runner','--bin','openwepp-cli-hill'])]:
 started=time.time()
 with (out/(name+'.log')).open('xb') as stream: result=subprocess.run(command,stdout=stream,stderr=subprocess.STDOUT,check=False)
 results.append(dict(name=name,command=command,exit=result.returncode,wall_seconds=time.time()-started))
 (out/'results.json').write_text(json.dumps(results,indent=2)+'\n')
 if name=='release-build' and result.returncode==0:
  binary=Path(os.environ['CARGO_TARGET_DIR'])/'release/openwepp-cli-hill';retained=a/'binaries/openwepp-cli-hill-terminal-r11';shutil.copy2(binary,retained)
  (out/'binary.json').write_text(json.dumps({'path':str(retained),'sha256':hashlib.sha256(retained.read_bytes()).hexdigest(),'source_patch_sha256':hashlib.sha256((a/'validation-terminal-r11/source.patch').read_bytes()).hexdigest(),'base':subprocess.check_output(['git','rev-parse','HEAD']).decode().strip()},indent=2)+'\n')
print(json.dumps(results,indent=2))
