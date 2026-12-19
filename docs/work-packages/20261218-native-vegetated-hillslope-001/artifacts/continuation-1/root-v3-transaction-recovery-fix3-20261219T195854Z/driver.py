import datetime, hashlib, json, os, pathlib, subprocess, sys
root=pathlib.Path('/workdir/openWEPP-ecohydrology-reset')
os.chdir(root)
p=root/'docs/work-packages/20261218-native-vegetated-hillslope-001/artifacts/continuation-1'
old=json.loads((p/'root-v5-native-reader-20261219T183314Z/receipt.json').read_text())
now=lambda:datetime.datetime.now(datetime.timezone.utc)
out=p/(sys.argv[1]+'-'+now().strftime('%Y%m%dT%H%M%SZ'));out.mkdir()
driver=pathlib.Path(__file__).read_bytes();(out/'driver.py').write_bytes(driver)
def capture():
    files=set(old['source_before']['files'])
    files.update(subprocess.check_output(['git','diff','--name-only','HEAD','--','crates','tests','tools']).decode().splitlines())
    files.update(subprocess.check_output(['git','ls-files','tests/fixtures/native_supplied']).decode().splitlines())
    files.update(subprocess.check_output(['git','ls-files','--others','--exclude-standard','crates','tests','tools']).decode().splitlines())
    return {'head':subprocess.check_output(['git','rev-parse','HEAD']).decode().strip(),'files':{x:hashlib.sha256(pathlib.Path(x).read_bytes()).hexdigest() for x in sorted(files) if pathlib.Path(x).is_file()},'diff_sha256':hashlib.sha256(subprocess.check_output(['git','diff','--binary','HEAD','--','crates','tests','tools','Cargo.toml','Cargo.lock','.cargo','.config','docs/specifications/science-contracts/contracts'])).hexdigest()}
r={k:old[k] for k in ['argv','cwd','outer_TMPDIR','inner_TMPDIR','inner_CARGO_TARGET_DIR']}
if len(sys.argv)>2:r['argv'][r['argv'].index('-E')+1]+=' | '+sys.argv[2]
r.update(start_utc=now().isoformat(),source_before=capture(),driver_sha256=hashlib.sha256(driver).hexdigest())
(out/'receipt.json').write_text(json.dumps(r,indent=2)+'\n')
with (out/'stdout').open('w') as so,(out/'stderr').open('w') as se:
    result=subprocess.run(r['argv'],env={**os.environ,'TMPDIR':r['outer_TMPDIR']},stdout=so,stderr=se)
r.update(exit=result.returncode,end_utc=now().isoformat(),source_after=capture())
r['source_unchanged']=r['source_before']==r['source_after']
(out/'receipt.json').write_text(json.dumps(r,indent=2)+'\n')
print(json.dumps({'evidence':str(out.relative_to(root)),'exit':r['exit'],'source_unchanged':r['source_unchanged']}))
print((out/'stderr').read_text()[-12000:])
raise SystemExit(result.returncode if r['source_unchanged'] else 99)
