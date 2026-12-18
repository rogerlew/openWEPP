#!/usr/bin/env python3
"""Run the admitted positive controls and the analytically outside-cover negative."""
import argparse
import hashlib
import json
import shutil
import subprocess
import time
from pathlib import Path

parser=argparse.ArgumentParser()
parser.add_argument("label")
parser.add_argument("binary")
args=parser.parse_args()
output_root=Path(__file__).resolve().parent
root=output_root.parent.parent / "20261217-native-phase-publication-001/artifacts"
binary=Path(args.binary).resolve()
digest=lambda path:hashlib.sha256(path.read_bytes()).hexdigest()
output=output_root/f"functional-{args.label}"
output.mkdir()
shutil.copy2(Path(__file__),output/"run_functional_terminal.executed.py")
cases=[("r3",root/"mixed-control/ng40-late-arrival-v2-r3.json",0),
       ("two-phase",root/"physical-matrix-execution/late-optical.json",0),
       ("recooling",root/"physical-matrix-execution/recooling-timing.json",0),
       ("late-optical-supported",root/"physical-matrix-execution/late-optical-timing.json",0),
       ("late-cover-negative",output_root/"late-cover-negative/ordinal94-p2.json",1)]
expected=["6f4dba2c6ad268f11626f3d203f709aa31c7b6ee8a911917647ac4074877ab47",
          "eb663c769a27664d8ff6304dfaaea9c098c35e2fabe848aa79879b0468feb3e4",
          "05e93a2a891f0fbc8abb75ca65331d893c387d5b8f215e952bbe265cb92a2a5f",
          "e051813217f5fc952cb7c7f07b5a6794c7a203bdda7fb4ce66b89c5a95366e68",
          "59c088eb17247548e853da8f6332127feb32032e1735c30e78836e621c4c01e9"]
results=[]
for (name,source,expected_exit),sha in zip(cases,expected,strict=True):
    assert digest(source)==sha
    run=output/name
    run.mkdir()
    shutil.copy2(source,run/"input.json")
    (run/"case.run").write_text('schema = "openwepp-hillslope-runfile-v1"\nrun_name = "ng40-functional-candidate"\nunit_system = "metric"\n\n[inputs]\nsupplied_native_ground_v2 = "input.json"\n\n[outputs]\nnative_daily = "native-days"\n')
    command=[str(binary),"--run-dir",str(run),"--run-file","case.run","--output-dir",str(run/"output"),"--policy","compat"]
    started=time.time()
    with (run/"cli.log").open("xb") as stream:
        stream.write((json.dumps({"command":command,"binary_sha256":digest(binary),"input_sha256":sha,"started_unix":started})+"\n").encode())
        stream.flush()
        result=subprocess.run(command,stdout=stream,stderr=subprocess.STDOUT,check=False)
    record={"name":name,"exit":result.returncode,"expected_exit":expected_exit,
        "wall_seconds":time.time()-started,"input_sha256":sha,"binary_sha256":digest(binary),
        "outputs":{str(p.relative_to(run)):digest(p) for p in sorted((run/"native-days").rglob("*.json"))}}
    day=run/"native-days/2026121701/lane-000/day-2.json"
    if day.exists():
        data=json.loads(day.read_text())
        record["phase_clock_ordinals"]=[w["phase"]["identity"]["ordinal"] for w in data["cold_snow"]["clocks"] if w["kind"]=="phase_v3"]
        record["phase_daily"]=data["phase_continuation"]["daily"]
        record["combined_residuals"]=data["cold_snow"]["combined_residuals"]
    results.append(record)
    (run/"result.json").write_text(json.dumps(record,indent=2,sort_keys=True)+"\n")
(output/"results.json").write_text(json.dumps(results,indent=2,sort_keys=True)+"\n")
print(json.dumps([{k:v for k,v in item.items() if k not in ("phase_daily","combined_residuals")} for item in results],sort_keys=True))
if any(item["exit"]!=item["expected_exit"] for item in results):
    raise SystemExit(1)
