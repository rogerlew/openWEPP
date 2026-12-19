import datetime,hashlib,json,os,pathlib,subprocess,sys
root=pathlib.Path('/workdir/openWEPP-ecohydrology-reset');os.chdir(root)
pkg=root/'docs/work-packages/20261218-native-vegetated-hillslope-001';art=pkg/'artifacts/continuation-1';val=pkg/'artifacts/validation'
commands=art/'cli-r3-commands';commands.mkdir(exist_ok=False)
(commands/'driver.py').write_bytes(pathlib.Path(__file__).read_bytes())
now=lambda:datetime.datetime.now(datetime.timezone.utc).isoformat()
sha=lambda p:hashlib.sha256(pathlib.Path(p).read_bytes()).hexdigest()
python=str(root/'.venv/bin/python');binary=pathlib.Path('/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-vegetated-delivery/release/openwepp-cli-hill');candidate=pkg/'runs/native-continuation-c1-r3'
def run(label,args):
 argv=[python,*map(str,args)];r=dict(argv=argv,cwd=str(root),start_utc=now(),binary_sha256=sha(binary))
 path=commands/(label+'.json');path.write_text(json.dumps(r,indent=2)+'\n')
 with (commands/(label+'.stdout')).open('w') as so,(commands/(label+'.stderr')).open('w') as se:
  result=subprocess.run(argv,env={**os.environ,'TMPDIR':'/workdir/tmp-c1'},stdout=so,stderr=se)
 r.update(exit=result.returncode,end_utc=now(),binary_unchanged=sha(binary)==r['binary_sha256']);path.write_text(json.dumps(r,indent=2)+'\n')
 print(label,result.returncode,flush=True)
 if result.returncode or not r['binary_unchanged']:raise SystemExit(result.returncode or 99)
run('scientific',[val/'run_scientific.py',binary,candidate])
run('oracle',[val/'reconstruct_candidate.py',candidate,art/'cli-oracle-r3'])
run('admission',[val/'check_v3_admission.py',candidate,art/'cli-admission-r3'])
run('restart',[val/'compare_vegetated_restart.py',candidate,art/'cli-restart-r3'])
run('custody',[val/'check_vegetated_restart_custody.py',candidate,art/'cli-restart-r3',art/'cli-custody-r3'])
run('protected',[root/'docs/work-packages/20261218-native-snow-bare-return-001/artifacts/validation/cli_compare.py',binary,art/'protected-cli-r3'])
run('protected-bytes',[val/'compare_protected_bytes.py',art/'protected-cli-r3'])
rows=[]
for arm in ['limited','sufficient']:
 for day in [1,2]:
  pattern=f'native-days/*/lane-000/day-{day}.json';before=list((pkg/'runs/native-continuation-c1-r2'/arm).glob(pattern));after=list((candidate/arm).glob(pattern));assert len(before)==len(after)==1
  rows.append(dict(arm=arm,day=day,previous_sha256=sha(before[0]),current_sha256=sha(after[0]),exact_bytes_equal=before[0].read_bytes()==after[0].read_bytes()))
(commands/'r2-r3-daily-bytes.json').write_text(json.dumps({'comparison':'Frozen inputs, previous r2 daily bytes versus current r3; no acceptance predicates changed','rows':rows},indent=2)+'\n')
if not all(x['exact_bytes_equal'] for x in rows):raise SystemExit(2)
