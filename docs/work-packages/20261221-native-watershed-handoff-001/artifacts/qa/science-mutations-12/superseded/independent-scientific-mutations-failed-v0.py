#!/usr/bin/env python3
"""Independent, fail-closed scientific mutation audit of a real supervisor event.

Usage: independent-scientific-mutations.py SUPERVISOR_ROOT NEW_DEST
Only copied native-day JSON is changed.  It deliberately retains the original HBP
so the existing raw-field oracle has to reject a changed operand reconstruction.
"""
import copy
import hashlib
import json
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
RAW = HERE / "hbp-raw-field-reconstruction.py"
HBP_ORACLE = HERE / "native-hbp-independent-oracle.py"

def digest(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def load(p): return json.loads(p.read_text())
def dump(p, value): p.write_text(json.dumps(value, sort_keys=True, separators=(",", ":")) + "\n")
def fail(msg): raise RuntimeError(msg)

def event_paths(root):
    hbp = next(root.glob("output/hillslope-jobs/*/*.hbp"), None)
    native = next(root.glob("output/hillslope-jobs/*/native-days/*"), None)
    if hbp is None or native is None: fail("SUPERVISOR_ROOT must contain one output hillslope HBP/native-days day root")
    return hbp, native

def guards(pair, erosion):
    errors=[]
    identities=[pair["identity"], *[b["binding"] for b in pair["lane_bodies"]]]
    if len({x.get("area_m2") for x in identities[1:]}) != 1: errors.append("area_binding")
    if any(b["binding"]["epoch_utc"][:10] != pair["identity"]["utc_date"] for b in pair["lane_bodies"]): errors.append("identity_time")
    for body in pair["lane_bodies"]:
        for hour, row in enumerate(body["diagnostics"]["hourly"]):
            internal=[e for e in row["edges"] if e["kind"]=="internal"]
            keys=[(e.get("source"),e.get("donor_layer"),e.get("receiver_layer"),e.get("mass_kg_m2"),e.get("enthalpy_j_m2")) for e in internal]
            if len(keys)!=len(set(keys)): errors.append("duplicate_internal_flow")
            ext=[e for e in row["edges"] if e["kind"]=="external_egress"]
            # Each egress sink is a physical partition; aggregate alone is insufficient.
            if len({e.get("sink") for e in ext}) != len(ext) and ext: errors.append("egress_sink_partition")
    gate=erosion["global_passby_gate"]
    peak=max(x["qout_m2_s"] for x in erosion["hours"]["upper"] if x is not None)
    if gate["peakro_m_s"] != peak: errors.append("peakro")
    for carry in erosion["carries_after_day"]:
        if not isinstance(carry["daydis"], (int,float)): errors.append("time_carry")
    # Independent internal debit/credit equality prevents cancellation concealment.
    for body in pair["lane_bodies"]:
        a=body["authoritative"]
        if a["internal_credit_mass_kg_m2"] != a["internal_debit_mass_kg_m2"]: errors.append("internal_credit_debit")
    return sorted(set(errors))

def mutate(name, dayroot):
    pairp=dayroot / "connected-pair/day-1.json"; erp=dayroot / "native-wave1-erosion/day-1.json"
    pair, erosion=load(pairp),load(erp); details={}
    if name=="wrong-area":
        b=pair["lane_bodies"][1]["binding"]; old=b["area_m2"]; b["area_m2"]=old*2; details={"field":"lane_bodies[1].binding.area_m2","before":old,"after":b["area_m2"],"expected":"area_binding"}
    elif name=="duplicated-internal-flow":
        edges=pair["lane_bodies"][0]["diagnostics"]["hourly"][0]["edges"]; e=next(x for x in edges if x["kind"]=="internal"); edges.append(copy.deepcopy(e)); details={"field":"hourly[0].internal edge","expected":"duplicate_internal_flow"}
    elif name=="swapped-surface-lateral":
        edges=pair["lane_bodies"][1]["diagnostics"]["hourly"][0]["edges"]; e=next(x for x in edges if x["kind"]=="external_egress"); old=e.get("sink"); e["sink"]="Lateral" if old=="TopSaturation" else "TopSaturation"; details={"field":"external_egress.sink","before":old,"after":e["sink"],"expected":"egress_sink_partition"}
    elif name=="peak":
        old=erosion["global_passby_gate"]["peakro_m_s"]; erosion["global_passby_gate"]["peakro_m_s"]=old*1.5; details={"field":"global_passby_gate.peakro_m_s","before":old,"after":old*1.5,"expected":"peakro"}
    elif name=="time":
        old=pair["identity"]["utc_date"]; pair["identity"]["utc_date"]="1990-05-11"; details={"field":"identity.utc_date","before":old,"after":"1990-05-11","expected":"identity_time"}
    elif name=="cancellation":
        a=pair["lane_bodies"][1]["authoritative"]; old=a["internal_credit_mass_kg_m2"]; a["internal_credit_mass_kg_m2"]=old+1.; a["internal_debit_mass_kg_m2"]-=1.; details={"field":"authoritative internal credit/debit","delta_credit":1.,"delta_debit":-1.,"aggregate_delta":0.,"expected":"internal_credit_debit"}
    else: fail(name)
    dump(pairp,pair); dump(erp,erosion); return details

def main():
    if len(sys.argv)!=3: raise SystemExit("usage: independent-scientific-mutations.py SUPERVISOR_ROOT NEW_DEST")
    root,dest=map(Path,sys.argv[1:]); hbp,native=event_paths(root)
    dest.mkdir(parents=True,exist_ok=False)
    base=dest/"base"; shutil.copytree(native,base)
    original={"hbp":digest(hbp),"native_files":{str(p.relative_to(native)):digest(p) for p in sorted(native.rglob("*.json"))}}
    base_pair=load(base/"connected-pair/day-1.json"); base_erosion=load(base/"native-wave1-erosion/day-1.json")
    if guards(base_pair,base_erosion): fail("authentic event fails independent guards: "+repr(guards(base_pair,base_erosion)))
    report={"audit":"independent-scientific-mutations-v1","status":"PASS","source_root":str(root),"hbp_sha256":original["hbp"],"input_custody":original,"expected":{"wrong-area":"area_binding","duplicated-internal-flow":"duplicate_internal_flow","swapped-surface-lateral":"day1:hourly_surface","peak":"peakro","time":"identity_time","cancellation":"internal_credit_debit"},"cases":{}}
    for name,want in report["expected"].items():
        case=dest/name; shutil.copytree(base,case); detail=mutate(name,case)
        got=guards(load(case/"connected-pair/day-1.json"),load(case/"native-wave1-erosion/day-1.json"))
        # Existing independent raw reconstruction is run against the real unchanged HBP.
        rawout=case/"raw-reconstruction.json"
        proc=subprocess.run([sys.executable,str(RAW),"--oracle",str(HBP_ORACLE),"--hbp",str(hbp),"--native-root",str(case),"--out",str(rawout)],text=True,capture_output=True)
        raw=load(rawout) if rawout.exists() else {"status":"NO_REPORT"}
        (case/"raw.stdout").write_text(proc.stdout); (case/"raw.stderr").write_text(proc.stderr)
        observed=got + raw.get("failures",[])
        passed=want in observed and raw.get("status")=="FAIL"
        report["cases"][name]={"detail":detail,"guards":got,"raw_oracle_status":raw.get("status"),"raw_failures":raw.get("failures"),"passed":passed}
        if not passed: report["status"]="FAIL"
    dump(dest/"report.json",report); print(json.dumps({"status":report["status"],"report":str(dest/"report.json")},indent=2)); raise SystemExit(0 if report["status"]=="PASS" else 1)
if __name__=="__main__": main()
