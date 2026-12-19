import datetime,hashlib,json,os,pathlib,subprocess
root=pathlib.Path('/workdir/openWEPP-ecohydrology-reset');os.chdir(root)
now=lambda:datetime.datetime.now(datetime.timezone.utc).isoformat()
p=root/'docs/work-packages/20261218-native-vegetated-hillslope-001/artifacts/continuation-1'
name='terminal-workspace-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ');out=p/name
script='docs/work-packages/20261218-native-vegetated-hillslope-001/artifacts/validation/run.sh'
argv=['tools/dev/develop','bash','-eu','-c','export TMPDIR=/workdir/tmp-c1\nexport CARGO_TARGET_DIR=/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-vegetated-delivery\nexec bash "$@"','bash',script,str(out)]
driver=pathlib.Path(__file__).read_bytes();(p/(name+'.driver.py')).write_bytes(driver)
r=dict(argv=argv,cwd=str(root),start_utc=now(),outer_TMPDIR='/workdir/tmp-c1',driver_sha256=hashlib.sha256(driver).hexdigest(),validation_script_sha256=hashlib.sha256(pathlib.Path(script).read_bytes()).hexdigest())
receipt=p/(name+'.invocation.json');receipt.write_text(json.dumps(r,indent=2)+'\n')
with (p/(name+'.stdout')).open('w') as so,(p/(name+'.stderr')).open('w') as se:
 result=subprocess.run(argv,env={**os.environ,'TMPDIR':'/workdir/tmp-c1'},stdout=so,stderr=se)
r.update(exit=result.returncode,end_utc=now());receipt.write_text(json.dumps(r,indent=2)+'\n')
print(json.dumps({'directory':str(out),'exit':result.returncode}))
print((p/(name+'.stdout')).read_text()[-6000:]);print((p/(name+'.stderr')).read_text()[-1500:])
raise SystemExit(result.returncode)
