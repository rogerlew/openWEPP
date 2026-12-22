#!/usr/bin/env python3
"""Independent raw Wave-1 upper-to-lower receipt audit; no HBP or routing claim."""
import argparse
import copy
import hashlib
import json
from pathlib import Path


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load(path):
    def unique(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise ValueError(f"duplicate JSON key {key!r}: {path}")
            result[key] = value
        return result
    return json.loads(path.read_text(), object_pairs_hook=unique)


def check(day, slope):
    upper, lower, receipts = day["hours"]["upper"], day["hours"]["lower"], day["lower_received_inflow_operands"]
    failures, checked = [], {"ordinary_hours": 0, "refused_hours": 0, "passby_hours": 0}
    gate = day["global_passby_gate"]
    refusals = {row["hour"]: row for row in day["refusals"]}
    if len(upper) != 24 or len(lower) != 24:
        failures.append("upper/lower hour arrays must each have 24 slots")
        return failures, checked
    if gate["routes_sediment"] is False:
        if gate["lower_dispatch_count"] != 0 or receipts != []:
            failures.append("passby requires zero dispatch and an empty receipt list")
        if any(x["active"] for x in upper) or any(x is None or x["active"] for x in lower):
            failures.append("passby has an active/dispatched quantum")
        if refusals:
            failures.append("passby has refusal")
        checked["passby_hours"] = 24
        return failures, checked
    if gate["lower_dispatch_count"] != 24 or len(receipts) != 24:
        failures.append("routed day must declare 24 lower dispatches")
    for hour, (up, down, receipt) in enumerate(zip(upper, lower, receipts)):
        refusal = refusals.get(hour)
        if receipt is None:
            failures.append(f"hour {hour}: routed day lacks receipt")
            continue
        if receipt["qin_m2_s"] != up["qout_m2_s"]:
            failures.append(f"hour {hour}: qin != upper qout")
        if receipt["qsout_kg_m_s"] != up["exported_sediment_kg_m"] / 3600.0:
            failures.append(f"hour {hour}: qsout != upper exported/3600")
        fractions = up["exit_class_fractions"] if receipt["qin_m2_s"] > 0.0 else [0.0] * 5
        if receipt["exit_fractions"] != fractions:
            failures.append(f"hour {hour}: fractions do not follow qin rule")
        if receipt["prior_end_shear"] != up["end_shear_coefficients"] or receipt["prior_end_transport"] != up["end_transport_coefficients"]:
            failures.append(f"hour {hour}: accepted coefficients differ")
        if receipt["prior_cnslp"] != slope or receipt["prior_slpend"] != slope:
            failures.append(f"hour {hour}: accepted slope differs from source")
        if refusal is None:
            if down is None:
                failures.append(f"hour {hour}: ordinary receipt has unavailable lower result")
            elif down["inflow_sediment_kg_m"] != up["exported_sediment_kg_m"]:
                failures.append(f"hour {hour}: lower incoming sediment differs")
            checked["ordinary_hours"] += 1
        else:
            if refusal["diagnostic"] != "erosion.wave1.flux_closure" or refusal["upper_candidate_disposition"] != "discarded" or refusal["pair_accounting_disposition"] != "refused_zero_contribution" or refusal["lower_result"] is not None:
                failures.append(f"hour {hour}: refusal tags/result invalid")
            if down is not None or refusal["attempted_lower_inflow"] != receipt:
                failures.append(f"hour {hour}: refusal lower/receipt custody invalid")
            expected = [up["qout_m2_s"], up["exported_sediment_kg_m"], 0.0, up["total_detachment_kg"], up["total_deposition_kg"]]
            if refusal["upper_candidate_totals"] != expected or refusal["widths_m"] != [0.15] * 4:
                failures.append(f"hour {hour}: refusal candidate/width custody invalid")
            checked["refused_hours"] += 1
    if set(refusals) - set(range(24)):
        failures.append("refusal hour outside canonical day")
    return failures, checked


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--native-days", type=Path, required=True)
    ap.add_argument("--slope", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()
    slope_rows = [line.split() for line in args.slope.read_text().splitlines() if line.strip()]
    slope = float(slope_rows[4][1])
    files = [args.native_days / "native-wave1-erosion" / f"day-{n}.json" for n in (1, 2)]
    records = [load(path) for path in files]
    report = {"audit": "raw-receipt-audit-v1", "status": "PASS", "scope": __doc__,
              "inputs": {str(args.slope): sha(args.slope), **{str(p): sha(p) for p in files}}, "days": [],
              "mutations": {}, "not_proven": ["HBP framing", "receiver/channel routing", "thermodynamic witness", "fatal classification"]}
    for index, record in enumerate(records, 1):
        failures, checked = check(record, slope)
        report["days"].append({"day": index, "identity": record["identity"], "gate": record["global_passby_gate"], "refusal_count": len(record["refusals"]), "checks": checked, "failures": failures})
        if failures:
            report["status"] = "FAIL"
    # Mutation checks prove the audit, not production behavior.
    mutations = [(0, lambda x: x["lower_received_inflow_operands"][0].__setitem__("qin_m2_s", 1.0), "qin"),
                 (0, lambda x: x["lower_received_inflow_operands"][0]["exit_fractions"].__setitem__(0, 1.0), "fraction"),
                 (0, lambda x: x["lower_received_inflow_operands"][0].__setitem__("prior_cnslp", 9.0), "slope"),
                 (1, lambda x: x["lower_received_inflow_operands"].append({}), "passby-receipt")]
    control = copy.deepcopy(records[0])
    if control["refusals"]:
        mutations.append((None, lambda x: x["refusals"][0].__setitem__("lower_result", {}), "refusal-lower-result"))
    for index, mutate, name in mutations:
        candidate = copy.deepcopy(control if index is None else records[index])
        mutate(candidate)
        failures, _ = check(candidate, slope)
        report["mutations"][name] = bool(failures)
        if not failures:
            report["status"] = "FAIL"
    if not control["refusals"]:
        report["mutations"]["refusal-lower-result"] = "not-applicable"
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"status": report["status"], "out": str(args.out)}, indent=2))
    raise SystemExit(0 if report["status"] == "PASS" else 1)


if __name__ == "__main__":
    main()
