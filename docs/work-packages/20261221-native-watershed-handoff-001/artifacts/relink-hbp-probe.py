from pathlib import Path
from datetime import datetime, timezone
import hashlib,json,subprocess,time
p=Path(__file__).resolve().parent
out=p/'hbp-parser-probe-relink-01';out.mkdir(exist_ok=False)
base=Path('/workdir/.cache/openwepp/native-watershed-20261221-baseline-binaries/receiver-stable-06')
source=p/'hbp-parser-probe.rs';rlib=Path('/workdir/.cache/openwepp/native-watershed-20261221-target/release/deps/libopenwepp_input_contract-b35e7d4480683efa.rlib');original=base/'native-hbp-parser-probe';target=base/'native-hbp-parser-probe-rebuilt'
assert not target.exists()
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
inputs={str(x):sha(x) for x in [source,rlib,original,Path(__file__)]}
argv=['tools/dev/heavy','rustc','--edition=2024','-C','lto=thin','-C','opt-level=3','--crate-name','native_hbp_probe',str(source),'-L','dependency='+str(rlib.parent),'--extern','openwepp_input_contract='+str(rlib),'-o',str(target)]
r={'argv':argv,'inputs_before':inputs,'rustc':subprocess.check_output(['rustc','-Vv'],text=True),'start_utc':datetime.now(timezone.utc).isoformat()}
(out/'started.json').write_text(json.dumps(r,indent=2)+'\n');start=time.monotonic()
with (out/'build.log').open('wb') as log: run=subprocess.run(argv,stdout=log,stderr=subprocess.STDOUT)
r.update(exit=run.returncode,wall_seconds=time.monotonic()-start,end_utc=datetime.now(timezone.utc).isoformat(),inputs_after={x:sha(Path(x)) for x in inputs})
r['inputs_unchanged']=r['inputs_before']==r['inputs_after']
if run.returncode==0:r.update(output_path=str(target),output_sha256=sha(target),byte_identical_to_campaign_probe=target.read_bytes()==original.read_bytes())
(out/'result.json').write_text(json.dumps(r,indent=2)+'\n');print(json.dumps(r,indent=2));assert run.returncode==0 and r['inputs_unchanged'] and r['byte_identical_to_campaign_probe']
