#!/usr/bin/env python3
"""Independent checks for the retained current-source p313 ET trace."""
from __future__ import annotations

import hashlib
import json
import math
from pathlib import Path


HERE = Path(__file__).resolve().parent
TRACE = HERE / "p313-et.jsonl"
RECEIPT = HERE / "capture-receipt.json"
COMPLETION = HERE / "completion.json"
TOL = 1.0e-12


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def close(a: float, b: float) -> float:
    return abs(a - b)


def manifest_check(current_path: str, retained_path: Path) -> dict[str, object]:
    current = Path(current_path)
    result: dict[str, object] = {
        "current_path": current_path,
        "retained_path": str(retained_path),
        "current_exists": current.exists(),
        "retained_exists": retained_path.exists(),
    }
    if current.exists():
        result["current_sha256"] = sha256(current)
    if retained_path.exists():
        result["retained_sha256"] = sha256(retained_path)
    result["byte_identical"] = (
        current.exists() and retained_path.exists() and sha256(current) == sha256(retained_path)
    )
    return result


def main() -> None:
    receipt = json.loads(RECEIPT.read_text())
    completion = json.loads(COMPLETION.read_text())
    rows = [json.loads(line) for line in TRACE.open() if line.strip()]
    by_mode = [rows[:2191], rows[2191:]]
    checks: list[dict[str, object]] = []
    unavailable: list[dict[str, object]] = []

    for mode_index, mode_rows in enumerate(by_mode):
        mode = "compatibility" if mode_index == 0 else "selected"
        if len(mode_rows) != 2191:
            checks.append({"mode": mode, "predicate": "expected_2191_rows", "status": "FAIL", "actual": len(mode_rows)})
            continue
        for row in mode_rows:
            day = row["day_index"]
            actual = sum(row["root_layer_uptake_actual_m"])
            checks.append({
                "mode": mode,
                "day_index": day,
                "predicate": "sum_layer_Ui_equals_final_Ep",
                "status": "PASS" if close(actual, row["plant_transpiration_m"]) <= TOL else "FAIL",
                "error_m": close(actual, row["plant_transpiration_m"]),
            })

            etp = row["et_demand_m"]
            if math.isfinite(etp) and etp > 0.0:
                expected_ws = actual / etp
                checks.append({
                    "mode": mode,
                    "day_index": day,
                    "predicate": "Ws_equals_sum_Ui_over_Etp",
                    "status": "PASS" if close(expected_ws, row["water_stress"]) <= TOL else "FAIL",
                    "error_fraction": close(expected_ws, row["water_stress"]),
                })
            else:
                unavailable.append({"mode": mode, "day_index": day, "predicate": "Ws_equals_sum_Ui_over_Etp", "reason": "Etp denominator absent or non-positive"})

            root_delta = row["root_soil_water_before_m"] - row["root_soil_water_after_m"]
            checks.append({
                "mode": mode,
                "day_index": day,
                "predicate": "aggregate_root_storage_delta_equals_actual_Ui",
                "status": "PASS" if close(root_delta, actual) <= TOL else "FAIL",
                "error_m": close(root_delta, actual),
            })

            surface_delta = row["surface_soil_water_before_m"] - row["surface_soil_water_after_m"]
            expected_surface = row["soil_evaporation_m"] - row["pmet_soil_evaporation_storage_return_m"]
            checks.append({
                "mode": mode,
                "day_index": day,
                "predicate": "surface_storage_delta_equals_soil_evap_minus_return",
                "status": "PASS" if close(surface_delta, expected_surface) <= TOL else "FAIL",
                "error_m": close(surface_delta, expected_surface),
            })

            unavailable.append({"mode": mode, "day_index": day, "predicate": "phase_order_timestamp", "reason": "trace has boundary states but no phase timestamps/event sequence"})

    manifests: list[dict[str, object]] = []
    retained = HERE.parent / "frozen-compat-full-30de449e0-outputs"
    for key, subdir in (("compatibility_manifest", "compatibility"), ("optin_manifest", "selected")):
        current_manifest = json.loads(Path(completion[key]).read_text())
        for output_path in current_manifest.get("output_checksums", {}):
            output = Path(output_path)
            if output.name == "H313.water-balance-provenance.jsonl":
                candidates = list((retained / subdir).rglob(output.name))
                retained_output = candidates[0] if len(candidates) == 1 else retained / subdir / output.name
                manifests.append(manifest_check(output_path, retained_output))

    failures = [check for check in checks if check.get("status") == "FAIL"]
    result = {
        "schema": "openwepp-r0-remaining-et-reconstruction-v1",
        "source": receipt["production_source"],
        "binary_sha256": receipt["binary_sha256"],
        "trace_sha256": sha256(TRACE),
        "trace_rows": len(rows),
        "mode_rows": {"compatibility": len(by_mode[0]), "selected": len(by_mode[1])},
        "tolerance": TOL,
        "checks": {
            "total": len(checks),
            "pass": len(checks) - len(failures),
            "fail": len(failures),
            "max_error_by_predicate": {
                predicate: max((float(c.get("error_m", c.get("error_fraction", 0.0))) for c in checks if c["predicate"] == predicate), default=0.0)
                for predicate in sorted({c["predicate"] for c in checks})
            },
        },
        "failures": failures[:20],
        "unavailable_predicates": unavailable,
        "publication_comparison": manifests,
        "limits": [
            "The trace exposes post-surface and post-root boundaries, not phase timestamps.",
            "Ws denominator is treated as trace et_demand_m (Etp) only when finite and positive; no denominator is inferred otherwise.",
            "Publication comparison is byte-level only and does not establish trajectory parity or contract promotion.",
        ],
    }
    (HERE / "reconstruction.json").write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
