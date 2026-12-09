"""Exact pinned focused verification and durable builds; no cost matrix execution."""
import hashlib
import json
import shutil
import subprocess
from pathlib import Path

PKG=Path(__file__).resolve().parent.parent
ROOT=PKG.parents[2]
ART=PKG/'artifacts'
LOG=ART/'buildlogs'
SOURCE=PKG/'probes/zero_snow_timestep_diagnostic.rs'
flags=['--edition=2021','-D','warnings','-C','opt-level=3','-C','codegen-units=1','-C','debuginfo=0','-C','overflow-checks=on']
commands=[]

def run(name,argv,expected=0):
    result=subprocess.run(argv,cwd=ROOT,text=True,capture_output=True)
    (LOG/(name+'.log')).write_text(result.stdout+result.stderr)
    commands.append(dict(name=name,argv=argv,cwd=str(ROOT),exit_code=result.returncode))
    if result.returncode!=expected:raise RuntimeError(name+' failed; evidence retained')
    return result

previous=LOG/'pre-parent-integration'
previous.mkdir(exist_ok=False)
for f in LOG.glob('final-*.log'):shutil.copy2(f,previous/f.name)
run('parent-format',['tools/dev/develop','rustfmt','--edition','2021',str(SOURCE)])
run('parent-format-check',['tools/dev/develop','rustfmt','--check','--edition','2021',str(SOURCE)])
binaries=[]
for mode,cfg,suffix in [('observed',['--cfg','cost_observations'],'-observed'),('default',[],'')]:
    testbin='/tmp/zero-snow-final-tests-'+mode
    run('parent-tests-'+mode+'-build',['tools/dev/develop','rustc',*flags,*cfg,'--test',str(SOURCE),'-o',testbin])
    run('parent-tests-'+mode+'-run',[testbin])
    run('parent-clippy-'+mode,['tools/dev/develop','clippy-driver','--edition=2021','-D','warnings','-W','clippy::all',*cfg,'--emit=metadata','-o','/tmp/zero-snow-final-'+mode+'.rmeta',str(SOURCE)])
    dest=ART/('zero-snow-timestep-diagnostic'+suffix)
    run('parent-build-'+mode,['tools/dev/develop','rustc',*flags,*cfg,str(SOURCE),'-o',str(dest)])
    binaries.append(dict(path=str(dest.relative_to(PKG)),sha256=hashlib.sha256(dest.read_bytes()).hexdigest(),flags=flags+cfg))
proc=subprocess.run([str(ART/'zero-snow-timestep-diagnostic-observed'),'--regime','chronology','--iterations','90','--multiplier','1','--max-step','60'],cwd=ROOT,text=True,capture_output=True)
(LOG/'parent-chronology-scale1-cap60.stdout').write_text(proc.stdout)
(LOG/'parent-chronology-scale1-cap60.stderr').write_text(proc.stderr)
if proc.returncode or proc.stderr:raise RuntimeError('final source chronology control failed')
identity=dict(identity='zero-snow-corrected-parent-final-build-v1',repository_head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),source=dict(path=str(SOURCE.relative_to(PKG)),sha256=hashlib.sha256(SOURCE.read_bytes()).hexdigest()),binaries=binaries,commands=commands,smoke=dict(argv=proc.args,exit_code=proc.returncode,stdout='artifacts/buildlogs/parent-chronology-scale1-cap60.stdout',stderr='artifacts/buildlogs/parent-chronology-scale1-cap60.stderr'),toolchain='Pinned tools/dev/develop; rustc1.95.0(59807616e) inherited shared flake',scope='Focused final correction verification, not the scientific cost matrix')
(ART/'build-identity.json').write_text(json.dumps(identity,indent=2)+'\n')
print('PASS: exact final format/tests/clippy/builds and90day smoke')
