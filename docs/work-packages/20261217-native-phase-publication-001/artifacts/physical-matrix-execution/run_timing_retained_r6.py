#!/usr/bin/env python3
"""Execute each frozen physical control once with the retained r6 binary."""
import hashlib
import json
import shutil
import subprocess
import time
from pathlib import Path

here=Path(__file__).resolve().parent
binary=here.parent/"binaries/openwepp-cli-hill-r6"
digest=lambda path:hashlib.sha256(path.read_bytes()).hexdigest()
assert digest(binary)=="ecbf45e1b0a4e1b10d217fd245cc23cf86a31d86ed8b4663439dbf5f6703339f"
freeze=json.loads((here/"timing-inputs-freeze.json").read_text())
results=[]
for name, item in freeze["controls"].items():
    source=here.parent/item["path"]
    assert digest(source)==item["sha256"]
    run=here/f"r6-{name}"
    run.mkdir()
    shutil.copy2(source,run/"input.json")
    (run/"case.run").write_text('schema = "openwepp-hillslope-runfile-v1"\nrun_name = "ng40-physical-matrix"\nunit_system = "metric"\n\n[inputs]\nsupplied_native_ground_v2 = "input.json"\n\n[outputs]\nnative_daily = "native-days"\n')
    cmd=[str(binary),"--run-dir",str(run),"--run-file","case.run","--output-dir",str(run/"output"),"--policy","compat"]
    started=time.time()
    with (run/"cli.log").open("xb") as stream:
        stream.write((json.dumps({"command":cmd,"binary_sha256":digest(binary),"input_sha256":digest(source),"started_unix":started})+"\n").encode())
        stream.flush()
        result=subprocess.run(cmd,stdout=stream,stderr=subprocess.STDOUT,check=False)
    record={"case":name,"exit":result.returncode,"wall_seconds":time.time()-started,
        "input_sha256":digest(source),"binary_sha256":digest(binary),
        "outputs":{str(p.relative_to(run)):digest(p) for p in sorted(run.rglob("*.json")) if p.name!="input.json"}}
    day=run/"native-days/2026121701/lane-000/day-2.json"
    if day.exists():
        data=json.loads(day.read_text())
        record["phase_clocks"]=[{"ordinal":w["phase"]["identity"]["ordinal"],
            "onset_s":w["phase"]["phase_onset_elapsed_s"],
            "pre_H_j_m2":w["phase"]["pre_snow"]["enthalpy_j_m2"],
            "post_H_j_m2":w["phase"]["post_snow"]["enthalpy_j_m2"],
            "melt_kg_m2":w["phase"]["integrals"]["melt_kg_m2"],
            "drainage_kg_m2":w["phase"]["integrals"]["drainage_kg_m2"]}
            for w in data["cold_snow"]["clocks"] if w["kind"]=="phase_v3"]
    with (run/"result.json").open("x") as stream:
        stream.write(json.dumps(record,indent=2,sort_keys=True)+"\n")
    results.append(record)
with (here/"timing-retained-r6-results.json").open("x") as stream:
    stream.write(json.dumps(results,indent=2,sort_keys=True)+"\n")
print(json.dumps(results,sort_keys=True))
