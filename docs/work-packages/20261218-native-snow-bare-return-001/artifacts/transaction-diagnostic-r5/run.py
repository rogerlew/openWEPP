from pathlib import Path
import hashlib,json,resource,shutil,subprocess,time
out=Path(__file__).resolve().parent
baseline=out.parent/'baseline'
arm=out/'resume'
shutil.copytree(baseline/'restart',arm)
receipt=json.loads((baseline/'trusted-receipt.json').read_text())
checkpoint=arm/'native-days/20240501/lane-000/day-1.restart.json'
assert hashlib.sha256(checkpoint.read_bytes()).hexdigest()==receipt['checkpoint_sha256']
binary=Path((out/'binary.path').read_text().strip())
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
identity=sha(binary)
args=[str(binary),'--run-dir',str(arm),'--run-file','case.run','--output-dir',str(arm/'output'),'--policy','compat','--supplied-native-resume',str(checkpoint),'--supplied-native-checkpoint-sha256',receipt['checkpoint_sha256']]
before={str(p.relative_to(arm)):sha(p) for p in arm.rglob('*') if p.is_file()}
start=time.time(); r0=resource.getrusage(resource.RUSAGE_CHILDREN)
p=subprocess.run(args,capture_output=True)
r1=resource.getrusage(resource.RUSAGE_CHILDREN)
(out/'cli.stdout').write_bytes(p.stdout);(out/'cli.stderr').write_bytes(p.stderr)
record={'argv':args,'exit':p.returncode,'wall_s':time.time()-start,'user_cpu_s':r1.ru_utime-r0.ru_utime,'system_cpu_s':r1.ru_stime-r0.ru_stime,'binary_sha256':identity,'entrypoint':'diagnostic fresh process resume from retained baseline checkpoint','independent_reference':False,'baseline_files_unchanged':all(sha(arm/k)==v for k,v in before.items()),'no_day2':not list(arm.glob('native-days/*/lane-000/day-2*'))}
(out/'result.json').write_text(json.dumps(record,indent=2)+'\n');print(json.dumps(record))
assert sha(binary)==identity
