#!/usr/bin/env python3
"""Strict v2 independent checks for the retained p313 ET trace."""
from __future__ import annotations
import hashlib, json, math, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
TRACE = HERE / "p313-et.jsonl"
RECEIPT = HERE / "capture-receipt.json"
COMPLETION = HERE / "completion.json"
EXPECTED_SOURCE = "30de449e0f037a91b90ba9cd70baf77d4c57491d"
EXPECTED_BINARY = "3b971039cdd27721d4d082c1fdd5e88768e69e5a136eef357953d15eb65bce1a"
TOL_M = 1e-12
TOL_DIMENSIONLESS = 1e-12

def sha256(p: Path) -> str:
    h = hashlib.sha256()
    with p.open("rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""): h.update(b)
    return h.hexdigest()

def finite(v) -> bool:
    return isinstance(v, (int, float)) and math.isfinite(v)

def main() -> int:
    receipt = json.loads(RECEIPT.read_text())
    completion = json.loads(COMPLETION.read_text())
    rows = [json.loads(x) for x in TRACE.open() if x.strip()]
    failures = []
    def require(ok, name, detail):
        if not ok: failures.append({"predicate": name, "detail": detail})

    require(receipt.get("exit") == 0, "capture_exit", receipt.get("exit"))
    require(receipt.get("production_source") == EXPECTED_SOURCE, "receipt_source", receipt.get("production_source"))
    require(receipt.get("binary_sha256") == EXPECTED_BINARY, "receipt_binary", receipt.get("binary_sha256"))
    require(receipt.get("production_diff") == "", "receipt_empty_runtime_diff", receipt.get("production_diff"))
    require(receipt.get("trace_sha256") == sha256(TRACE), "receipt_trace_sha256", receipt.get("trace_sha256"))
    require(len(rows) == 4382, "trace_row_count", len(rows))

    checks = []
    material = {"pmet_return_m": 0, "pmet_demand_m": 0, "actual_uptake_m": 0, "water_stress": 0, "ws_demand_or_root_zero_branch": 0, "ws_ratio_min_branch": 0, "ws_ratio_above_one_before_min": 0}
    max_errors = {}
    for mi, mode_rows in enumerate((rows[:2191], rows[2191:])):
        mode = "compatibility" if mi == 0 else "selected"
        require(len(mode_rows) == 2191, f"{mode}_row_count", len(mode_rows))
        require([r.get("day_index") for r in mode_rows] == list(range(2191)), f"{mode}_chronology", "expected 0..2190")
        require(all(r.get("lane_index") == 0 for r in mode_rows), f"{mode}_lane", sorted({r.get("lane_index") for r in mode_rows}))
        for r in mode_rows:
            day = r["day_index"]
            vectors = ("surface_layer_theta_m", "root_layer_theta_m", "root_layer_upper_limit_m", "root_layer_depth_m", "root_layer_uptake_potential_m", "root_layer_uptake_actual_m")
            for key in vectors:
                vals = r.get(key)
                require(isinstance(vals, list) and len(vals) == len(r["root_layer_theta_m"]), f"{mode}:{day}:{key}_length", len(vals) if isinstance(vals, list) else None)
                require(isinstance(vals, list) and all(finite(v) for v in vals), f"{mode}:{day}:{key}_finite", True)
            for key, unit in (("root_depth_m", "m"), ("et_demand_m", "m"), ("pmet_soil_evaporation_m", "m"), ("pmet_plant_transpiration_m", "m"), ("pmet_soil_evaporation_storage_return_m", "m"), ("soil_evaporation_m", "m"), ("plant_transpiration_m", "m"), ("uptake_potential_m", "m"), ("uptake_actual_m", "m"), ("surface_soil_water_before_m", "m"), ("surface_soil_water_after_m", "m"), ("root_soil_water_before_m", "m"), ("root_soil_water_after_m", "m")):
                require(finite(r.get(key)), f"{mode}:{day}:{key}_finite", unit)
            require(finite(r.get("water_stress")), f"{mode}:{day}:Ws_finite", "dimensionless")
            pmet_return = r["pmet_soil_evaporation_storage_return_m"]
            if pmet_return > 0: material["pmet_return_m"] += 1
            if r["et_demand_m"] > 0: material["pmet_demand_m"] += 1
            if r["uptake_actual_m"] > 0: material["actual_uptake_m"] += 1
            if r["water_stress"] > 0: material["water_stress"] += 1
            require(abs(r["pmet_plant_transpiration_m"] - r["et_demand_m"]) <= TOL_M, f"{mode}:{day}:pmet_demand_equals_et_demand", "m")
            actual = sum(r["root_layer_uptake_actual_m"])
            potential = sum(r["root_layer_uptake_potential_m"])
            effective_root_depth = min(r["root_depth_m"], sum(r["root_layer_depth_m"]))
            predicates = {
                "sum_Ui_equals_actual": (actual, r["plant_transpiration_m"], TOL_M, "m"),
                "sum_Ui_equals_aggregate_actual": (actual, r["uptake_actual_m"], TOL_M, "m"),
                "aggregate_actual_equals_Ep": (r["uptake_actual_m"], r["plant_transpiration_m"], TOL_M, "m"),
                "sum_UPi_equals_potential": (potential, r["uptake_potential_m"], TOL_M, "m"),
                "root_delta_equals_Ui": (r["root_soil_water_before_m"] - r["root_soil_water_after_m"], actual, TOL_M, "m"),
                "surface_delta_equals_Es_minus_return": (r["surface_soil_water_before_m"] - r["surface_soil_water_after_m"], r["soil_evaporation_m"] - pmet_return, TOL_M, "m"),
            }
            if r["et_demand_m"] <= 1e-12 or effective_root_depth <= 1e-12:
                expected_ws = 1.0
                material["ws_demand_or_root_zero_branch"] += 1
            else:
                raw_ratio = actual / r["et_demand_m"]
                expected_ws = min(raw_ratio, 1.0)
                material["ws_ratio_min_branch"] += 1
                material["ws_ratio_above_one_before_min"] += raw_ratio > 1.0
            predicates["Ws_authority_branch"] = (expected_ws, r["water_stress"], TOL_DIMENSIONLESS, "dimensionless")
            for name, (a, b, tol, unit) in predicates.items():
                err = abs(a - b); max_errors[name] = max(max_errors.get(name, 0.0), err)
                ok = err <= tol
                checks.append({"mode": mode, "day_index": day, "predicate": name, "status": "PASS" if ok else "FAIL", "error": err, "unit": unit})
                require(ok, f"{mode}:{day}:{name}", {"error": err, "unit": unit})

    publications = []
    retained_root = HERE.parent / "frozen-compat-full-30de449e0-outputs"
    for key, subdir in (("compatibility_manifest", "compatibility"), ("optin_manifest", "selected")):
        mp = HERE / "observed-outputs" / subdir / "manifest.json"
        require(mp.exists(), f"{subdir}_manifest_exists", str(mp))
        if not mp.exists(): continue
        manifest = json.loads(mp.read_text())
        target = mp.parent / "H313.water-balance-provenance.jsonl"
        candidates = list((retained_root / subdir).rglob("H313.water-balance-provenance.jsonl"))
        require(target is not None and target.exists(), f"{subdir}_publication_exists", str(target))
        require(len(candidates) == 1, f"{subdir}_retained_publication_unique", [str(x) for x in candidates])
        if target is not None and target.exists() and len(candidates) == 1:
            equal = sha256(target) == sha256(candidates[0])
            publications.append({"mode": subdir, "current_sha256": sha256(target), "retained_sha256": sha256(candidates[0]), "byte_identical": equal})
            require(equal, f"{subdir}_publication_byte_identity", publications[-1])

    result = {"schema": "openwepp-r0-remaining-et-reconstruction-v3", "source": EXPECTED_SOURCE, "binary_sha256": EXPECTED_BINARY, "trace_sha256": sha256(TRACE), "trace_rows": len(rows), "mode_rows": {"compatibility": len(rows[:2191]), "selected": len(rows[2191:])}, "units": {"depth_storage_uptake": "m", "water_stress": "dimensionless", "tolerance_m": TOL_M, "tolerance_dimensionless": TOL_DIMENSIONLESS}, "checks": {"total": len(checks), "pass": sum(x["status"] == "PASS" for x in checks), "fail": sum(x["status"] == "FAIL" for x in checks), "max_error": max_errors}, "material_positive_counts": material, "limits": ["Effective root depth is min(input root_depth_m, sum(root_layer_depth_m)); positive-demand/effective-root-depth branch is covered, zero branch is not.", "Positive PMET storage-return branch is not covered: all retained returns are zero.", "No pre-surface individual layer state or phase timestamps are emitted; aggregate root storage delta is checked only against summed Ui."], "publication_comparison": publications, "failures": failures}
    out = HERE / "reconstruction-v3.json"
    out.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
    return 1 if failures else 0

if __name__ == "__main__": sys.exit(main())
