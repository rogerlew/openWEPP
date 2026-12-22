#!/usr/bin/env python3
"""V2 independent raw receipt audit: v1 joins plus duplicate refusal and endpoint checks."""
import argparse
import copy
import hashlib
import importlib.util
import json
from pathlib import Path


HERE = Path(__file__).resolve().parent
V1 = HERE / "raw-receipt-audit-v1.py"
SPEC = importlib.util.spec_from_file_location("receipt_v1", V1)
BASE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BASE)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def extra(day, start_slope, end_slope):
    failures = []
    hours = [row["hour"] for row in day["refusals"]]
    if len(hours) != len(set(hours)):
        failures.append("duplicate refusal hour")
    if any(hour < 0 or hour > 23 for hour in hours):
        failures.append("refusal hour outside day")
    if day["global_passby_gate"]["routes_sediment"]:
        for hour, receipt in enumerate(day["lower_received_inflow_operands"]):
            if receipt is not None and (receipt["prior_cnslp"] != start_slope or receipt["prior_slpend"] != end_slope):
                failures.append(f"hour {hour}: receipt does not retain both source slope endpoints")
    return failures


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--native-days", type=Path, required=True)
    ap.add_argument("--slope", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()
    rows = [line.split() for line in args.slope.read_text().splitlines() if line.strip()]
    start_slope, end_slope = float(rows[4][1]), float(rows[4][3])
    files = [args.native_days / "native-wave1-erosion" / f"day-{n}.json" for n in (1, 2)]
    days = [BASE.load(path) for path in files]
    report = {"audit": "raw-receipt-audit-v2", "status": "PASS", "scope": __doc__,
              "dependencies": {str(V1): sha(V1)},
              "inputs": {str(args.slope): sha(args.slope), **{str(p): sha(p) for p in files}},
              "slope_endpoints": [start_slope, end_slope], "days": [], "mutations": {},
              "not_proven": ["HBP framing", "receiver/channel routing", "thermodynamic witness", "fatal classification"]}
    for ordinal, day in enumerate(days, 1):
        failures, checks = BASE.check(day, start_slope)
        failures.extend(extra(day, start_slope, end_slope))
        report["days"].append({"day": ordinal, "identity": day["identity"], "gate": day["global_passby_gate"],
                               "refusal_hours": [r["hour"] for r in day["refusals"]], "checks": checks, "failures": failures})
        if failures:
            report["status"] = "FAIL"
    cases = [
        (0, lambda d: d["lower_received_inflow_operands"][0].__setitem__("qsout_kg_m_s", 1.0), "qsout"),
        (0, lambda d: d["lower_received_inflow_operands"][0]["prior_end_shear"].__setitem__(0, 1.0), "coefficient"),
        (0, lambda d: d["lower_received_inflow_operands"][0].__setitem__("prior_slpend", 9.0), "slope-endpoint"),
    ]
    control = days[0]
    if control["refusals"]:
        cases.append((None, lambda d: d["refusals"].append(copy.deepcopy(d["refusals"][0])), "duplicate-refusal-hour"))
    for index, mutate, name in cases:
        candidate = copy.deepcopy(control if index is None else days[index])
        mutate(candidate)
        failures, _ = BASE.check(candidate, start_slope)
        failures.extend(extra(candidate, start_slope, end_slope))
        report["mutations"][name] = bool(failures)
        if not failures:
            report["status"] = "FAIL"
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"status": report["status"], "out": str(args.out)}, indent=2))
    raise SystemExit(0 if report["status"] == "PASS" else 1)


if __name__ == "__main__":
    main()
