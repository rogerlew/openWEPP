from pathlib import Path
import subprocess,json,hashlib,time,resource,shutil,sys
repo=Path.cwd(); pkg=repo/'docs/work-packages/20261217-native-snow-restart-001'
if len(sys.argv)!=3: raise SystemExit('usage: cli_compare.py BINARY NEW_OUTPUT_DIRECTORY')
binary=Path(sys.argv[1]).resolve(); out=Path(sys.argv[2]).resolve(); out.mkdir(exist_ok=False)
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
bs=sha(binary); results=[]
def run(label,arm,extra,expected):
    cmd=[str(binary),'--run-dir',str(arm),'--run-file','case.run','--output-dir',str(arm/'output'),'--policy','compat']+extra
    start=time.time(); before=resource.getrusage(resource.RUSAGE_CHILDREN)
    p=subprocess.run(cmd,capture_output=True); after=resource.getrusage(resource.RUSAGE_CHILDREN)
    (out/(label+'.stdout')).write_bytes(p.stdout);(out/(label+'.stderr')).write_bytes(p.stderr)
    row={'label':label,'argv':cmd,'cwd':str(repo),'binary_sha256':bs,'exit':p.returncode,'expected_exit':expected,'wall_s':time.time()-start,'user_cpu_s':after.ru_utime-before.ru_utime,'system_cpu_s':after.ru_stime-before.ru_stime}
    results.append(row);(out/'commands-results.json').write_text(json.dumps(results,indent=2)+'\n')
    assert p.returncode==expected,row
    assert sha(binary)==bs
    return p

def prepare(name,source):
    a=out/name;a.mkdir()
    for p in source.iterdir():
        if p.is_file():shutil.copy2(p,a/p.name)
    return a

def manifest(a):
    d=json.loads((a/'output/openwepp_hillslope_run_manifest.json').read_text())
    for k in ('argv','invoked_utc'):d.pop(k)
    return json.loads(json.dumps(d).replace(str(a),'$RUN'))

def pair(kind,source,expected):
    a=prepare(kind+'-uninterrupted',source);b=prepare(kind+'-restart',source)
    baseline=run(kind+'-uninterrupted',a,[],expected)
    stop=run(kind+'-stop',b,['--supplied-native-stop-after-commit'],0)
    receipts=[json.loads(line) for line in stop.stderr.decode().splitlines() if line.startswith('{') and 'checkpoint-ready-v1' in line]
    assert len(receipts)==1,stop.stderr.decode()
    receipt=receipts[0];(out/(kind+'-trusted-receipt.json')).write_text(json.dumps(receipt,indent=2)+'\n')
    checkpoint=next(b.glob('native-days/*/lane-000/day-1.restart.json'))
    digest=receipt['checkpoint_sha256']
    assert sha(checkpoint)==digest
    before={str(p.relative_to(b)):sha(p) for p in b.glob('native-days/*/lane-000/day-1*') if p.is_file()}
    args=['--supplied-native-resume',str(checkpoint),'--supplied-native-checkpoint-sha256',digest]
    resumed=run(kind+'-resume',b,args,expected)
    assert before=={k:sha(b/k) for k in before}
    names=['day-1.json','day-1.manifest.json']+(['day-2.json','day-2.manifest.json'] if expected==0 else [])
    for n in names:
        x=next(a.glob('native-days/*/lane-000/'+n));y=next(b.glob('native-days/*/lane-000/'+n));assert x.read_bytes()==y.read_bytes(),n
    if expected==0:
        assert manifest(a)==manifest(b)
        final_before={str(p.relative_to(b)):sha(p) for p in b.rglob('*') if p.is_file()}
        replay=run(kind+'-completed-replay',b,args,1)
        assert b'restart_completed' in replay.stderr
        assert final_before=={str(p.relative_to(b)):sha(p) for p in b.rglob('*') if p.is_file()}
    else:
        for p in (baseline,resumed):assert b'NG-E-003 generic cold optical response' in p.stderr
        retry=run(kind+'-retry',b,args,1);assert b'NG-E-003 generic cold optical response' in retry.stderr
        assert before=={k:sha(b/k) for k in before}
        assert not list(b.glob('native-days/*/lane-000/day-2*'))
        assert not (b/'output/openwepp_hillslope_run_manifest.json').exists()
        assert sha(next(b.glob('native-days/*/lane-000/day-1.json')))=='8c04f59c5ad14ba133f033e45f1a2d05620bb4e9980eec793ad05ee674e78ddc'
    return {'kind':kind,'daily_bytes_equal':True,'day1_untouched':True,'completion':expected==0}
summary=[pair('dry',pkg/'inputs/in-domain-control',0),pair('snow',pkg/'inputs',0)]
assert sha(next((out/'snow-uninterrupted').glob('native-days/*/lane-000/day-1.json')))=='8c04f59c5ad14ba133f033e45f1a2d05620bb4e9980eec793ad05ee674e78ddc'
(out/'comparison.json').write_text(json.dumps({'binary_sha256':bs,'allowed_final_manifest_differences':['argv','invoked_utc','run-root prefix in paths'],'results':summary},indent=2)+'\n')
lines=[sha(p)+'  '+str(p.relative_to(out)) for p in sorted(out.rglob('*')) if p.is_file() and p.name!='SHA256SUMS.txt']
(out/'SHA256SUMS.txt').write_text('\n'.join(lines)+'\n')
print(json.dumps(summary))
