"""Compare unchanged-method output and complete-call costs without daily claims."""
import argparse,json,math,subprocess,sys,tempfile
from pathlib import Path
from metrics import require
from freeze import sha
from cost import reduce,validate_workload
P=Path(__file__).resolve().parents[1]
def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--candidate",type=Path,required=True)
    parser.add_argument("--baseline-cost",type=Path,required=True)
    parser.add_argument("--candidate-cost",type=Path,required=True)
    parser.add_argument("--output",type=Path,required=True)
    args=parser.parse_args()
    old=P.parent/"20261209-native-ground-radau-support-001"
    protocol=json.loads((P/"inputs/optimization-protocol.json").read_text())
    require(sha(old/"artifacts/comparison.json")==protocol["baseline_comparison_sha256"],"historical comparison drift")
    require(sha(old/"artifacts/candidate-run/raw.jsonl")==protocol["baseline_candidate_raw_sha256"],"historical candidate raw drift")
    require(args.baseline_cost.resolve()==(P/protocol["paired_cost_directories"]["baseline"]).resolve(),"unexpected paired baseline directory")
    require(args.candidate_cost.resolve()==(P/protocol["paired_cost_directories"]["candidate"]).resolve(),"unexpected paired candidate directory")
    baseline=json.loads((old/"artifacts/comparison.json").read_text())
    current=json.loads((P/"artifacts/comparison.json").read_text())
    require(args.candidate.resolve()==(P/"artifacts/candidate-run").resolve(),"unexpected candidate directory")
    receipt=json.loads((args.candidate/"summary.json").read_text())
    require(receipt["raw_sha256"]==sha(args.candidate/"raw.jsonl") and receipt["binary_sha256"]==sha(P/"artifacts/native-ground-radau-support"),"candidate raw/binary custody")
    require(receipt["freeze_sha256"]==sha(P/"inputs/freeze.json") and receipt["postrun_identity_unchanged"],"candidate freeze custody")
    with tempfile.TemporaryDirectory(prefix="radau-compare-verify-") as directory:
        regenerated=Path(directory)/"comparison.json"
        subprocess.run([sys.executable,str(P/"tools/compare.py"),"--candidate",str(args.candidate),"--reference",str(old/"artifacts/reference-run"),"--output",str(regenerated)],check=True)
        require(current==json.loads(regenerated.read_text()),"comparison not reproduced from raw")

    before={r["case_id"]:r for r in baseline["cases"]}
    prior={r["case_id"]:json.loads(r["stdout"]) for r in map(json.loads,(old/"artifacts/candidate-run/raw.jsonl").read_text().splitlines())}
    actual={r["case_id"]:json.loads(r["stdout"]) for r in map(json.loads,(args.candidate/"raw.jsonl").read_text().splitlines())}
    protocol=json.loads((P/"inputs/optimization-protocol.json").read_text())
    tolerance=protocol["correctness"]["endpoint_and_integral_equivalence"]
    checks=[]
    require(set(prior)==set(actual),"case inventory drift")
    for row in current["cases"]:
        name=row["case_id"];a=actual[name];b=prior[name];oldrow=before[name]
        require(row["physical_admission"]==oldrow["physical_admission"],"physical classification drift "+name)
        require(row["local_estimator"]["classification"]==oldrow["local_estimator"]["classification"],"local classification drift "+name)
        require(row["protected"]["status"]==oldrow["protected"]["status"],"protected classification drift "+name)
        require(a["receipt_names"]==b["receipt_names"],"receipt identity drift")
        worst=0.
        for xs,ys,masses in [(a["endpoint_y"],b["endpoint_y"],[True,False,False,False,False]),
                 (a["receipt_integrals"],b["receipt_integrals"],[n in ("ledger.liquid_in","ledger.ice_in","ledger.liquid_out","ledger.ice_out") for n in a["receipt_names"]])]:
            for x,y,mass in zip(xs,ys,masses,strict=True):
                require(math.isfinite(x) and math.isfinite(y),"nonfinite equivalence operand")
                scale=tolerance["mass_absolute" if mass else "energy_absolute"]+tolerance["relative"]*max(abs(x),abs(y))
                worst=max(worst,abs(x-y)/scale)
        require(worst<=1,"canonical-scale implementation drift "+name)
        checks.append({"case_id":name,"status":"PASS","maximum_equivalence_ratio":worst})
    def verified_cost(folder,binary):
        receipt=json.loads((folder/"run.json").read_text())
        require(receipt["raw_sha256"]==sha(folder/"raw.jsonl") and receipt["binary_sha256"]==sha(binary),"cost raw/binary identity")
        require(receipt["freeze_sha256"]==sha(P/"inputs/freeze.json") and receipt["postrun_identity_verified"],"cost source freeze identity")
        rows=[json.loads(line) for line in (folder/"raw.jsonl").read_text().splitlines()]
        cases=json.loads((P/"inputs/cases.json").read_text())
        selected=[c for c in cases["cases"] if c["role"]=="smooth_support_and_work_refinement"]
        validate_workload(rows,binary,folder,selected)
        recomputed=reduce(rows,cases["cost"])
        summary=json.loads((folder/"summary.json").read_text())
        require(set(recomputed)==set(summary),"cost inventory")
        for name,record in recomputed.items():
            require(all(summary[name][key]==value for key,value in record.items()),"cost summary not reconstructed")
        return summary
    bc=verified_cost(args.baseline_cost,old/"artifacts/native-ground-radau-support")
    cc=verified_cost(args.candidate_cost,P/"artifacts/native-ground-radau-support")
    costs={}
    for name,row in cc.items():
        costs[name]={"speedup_cpu_max":bc[name]["cpu_max_us"]/row["cpu_max_us"],"baseline_cpu_max_us":bc[name]["cpu_max_us"],"candidate_cpu_max_us":row["cpu_max_us"],"candidate_cpu_median_us":row["cpu_median_us"]}
        if name.endswith("_1800"):
            allowance=250 if name.startswith("warm") else 500
            day=48*row["cpu_max_us"]
            costs[name].update(hypothetical_ground_cpu_us=day,allowance_us=allowance,cost_status="PASS" if day<=allowance else "FAIL",remaining_gap_us=day-allowance)
    result={"implementation_equivalence":"PASS","cases":checks,"costs":costs,"scientific_support_qualification":current["status"],"completed_day_cost":"NOT_MEASURED"}
    args.output.write_text(json.dumps(result,indent=2,allow_nan=False)+"\n")
    print(json.dumps({k:v for k,v in result.items() if k not in ("cases","costs")}))
if __name__=="__main__":main()
