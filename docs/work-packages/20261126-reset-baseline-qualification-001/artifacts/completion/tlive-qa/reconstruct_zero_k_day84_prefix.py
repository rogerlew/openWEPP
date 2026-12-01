#!/usr/bin/env python3
"""Independent QA arithmetic for the retained zero-K p313 prefix capture."""

from __future__ import annotations

import json
import math
import struct
import sys
from pathlib import Path


def f32(value: float) -> float:
    return struct.unpack(">f", struct.pack(">f", value))[0]


def f32_bits(value: float) -> int:
    return struct.unpack(">I", struct.pack(">f", value))[0]


def f32_ulp_distance(left: float, right: float) -> int:
    """Distance for nonnegative finite f32 results used by this receipt."""
    return abs(f32_bits(left) - f32_bits(right))


def zero_k_row(row: dict) -> dict:
    # SC-EVAP-001 v39's admissible plant-capacity operation; no source
    # intermediate is consulted.
    tlive = row["source_canopy"]["tlive_kg_m2"]
    cancov = row["source_canopy"]["cancov"]
    livems64 = min(tlive * 10_000.0, 8_000.0)
    k64 = cancov * (0.000627 * livems64 - 3.73349e-8 * livems64 * livems64) / 1_000.0
    livems32 = min(f32(f32(tlive) * f32(10_000.0)), f32(8_000.0))
    term32 = f32(f32(0.000627) * livems32 - f32(f32(3.73349e-8) * f32(livems32 * livems32)))
    k32 = f32(f32(f32(cancov) * term32) / f32(1_000.0))
    p, m = row["p"], row["m"]
    u64 = (p + 1e-8) + m
    u32 = f32(f32(f32(p) + f32(1e-8)) + f32(m))
    return {
        "day_index": row["day_index"],
        "k64_matches": k64 == row["k64"] and struct.pack(">d", k64) == struct.pack(">d", row["k64"]),
        "k32_matches": f32_bits(k32) == row["k32_bits"],
        "u64": u64,
        "u32": u32,
        "u64_inside": u64 <= 1e-6,
        "u32_inside": u32 <= f32(1e-6),
        "l_identity": row["l"] == p + m,
        "hourly_m_identity": math.isclose(sum(row["hourly_m"]), m, rel_tol=0.0, abs_tol=2e-18),
        "decision": row["selected_strict_zero_k_decision"],
    }


def water_residual(row: dict) -> float:
    frost = row["frost_net_liquid_delta_mm"] + (row["frozen_water_after_mm"] - row["frozen_water_before_mm"]) + row["frost_upper_overflow_mm"]
    routed_surface = 0.0 if row["active_router_owned"] else row["outlet_surface_export_mm"]
    external = (row["interception_mm"] + row["ep_mm"] + row["es_mm"] + row["er_mm"] + row["dp_mm"] + row["tile_mm"] + row["frost_upper_overflow_mm"] + routed_surface + row["outlet_lateral_export_mm"])
    residual = (row["local_liquid_input_mm"] + frost + row["evapotranspiration_storage_return_mm"] + row["upstream_surface_mm"] + row["upstream_lateral_mm"] - external - row["downstream_surface_mm"] - row["downstream_lateral_mm"] - (row["storage_after_mm"] - row["storage_before_mm"]))
    if row["active_router_owned"]:
        residual -= row["active_soil_release_m3"] * 1_000.0 / row["area_m2"]
    return residual


def tlive_row(row: dict) -> dict:
    f = row["f64"]
    gdd = max(((f["tmax"] + f["tmin"]) * 0.5) - f["btemp"], 0.0)
    temstr = max(math.sin((math.pi / 2.0) * min(gdd / (f["otemp"] - f["btemp"]), 1.0)), 0.0)
    reg = min(f["watstr"], temstr)
    par = 0.02092 * f["radly"] * (1.0 - math.exp(-f["extnct"] * (f["lai"] + 0.05)))
    ddm = 0.0001 * row["final_writer"]["adjusted_be"] * par
    c = {key: f32(value["value"]) for key, value in row["f32"].items()}
    tave32 = f32(f32(c["tmax"] + c["tmin"]) * f32(0.5))
    gdd32 = max(f32(tave32 - c["btemp"]), f32(0.0))
    temstr32 = max(f32(math.sin(f32(f32(1.5708) * gdd32 / f32(c["otemp"] - c["btemp"])))), f32(0.0))
    reg32 = min(c["watstr"], temstr32)
    par32 = f32(f32(f32(0.02092) * c["radly"]) * f32(1.0 - f32(math.exp(f32(-f32(c["extnct"] * f32(c["lai"] + f32(0.05))))))))
    ddm32 = f32(f32(f32(0.0001) * f32(row["final_writer"]["adjusted_be"])) * par32)
    return {
        "committed_day_count_before": row["committed_day_count_before"],
        "f64_matches": all(math.isclose(actual, f[key], rel_tol=0.0, abs_tol=1e-15) for key, actual in {"gdd": gdd, "reg": reg, "par": par, "ddm": ddm}.items()),
        # Python and Rust may choose adjacent correctly rounded libm sinf
        # values. Non-trigonometric receipt values must match exactly; the
        # sin-derived regulation value is compared within one f32 ULP.
        "f32_matches": (
            f32_bits(gdd32) == row["f32"]["gdd"]["bits"]
            and f32_bits(par32) == row["f32"]["par"]["bits"]
            and f32_bits(ddm32) == row["f32"]["ddm"]["bits"]
            and f32_ulp_distance(reg32, row["f32"]["reg"]["value"]) <= 1
        ),
        "zero_transaction_inputs": row["prior_committed_tlive_bits"] == 0 and row["final_writer"]["adjusted_be"] == 0.0 and row["final_writer"]["beinp"] == 0.0 and row["final_writer"]["yld_zero_proven_by_admission"],
    }


def main(capture_path: Path, output_path: Path) -> None:
    cap = json.loads(capture_path.read_text())
    sources = [zero_k_row(row) for row in cap["optin_actual_zero_k_sources"]]
    water = cap["optin_precheck_operands"]
    residuals = [water_residual(row) for row in water]
    tlive = [tlive_row(row) for row in cap["optin_actual_tlive_receipts"]]
    output = {
        "schema": "openwepp-secondary-qa-zero-k-day84-prefix-reconstruction-v1",
        "input_sha256": __import__("hashlib").sha256(capture_path.read_bytes()).hexdigest(),
        "source_rows": len(sources), "water_rows": len(water), "tlive_rows": len(tlive),
        "zero_k": {
            "all_k64_match": all(row["k64_matches"] for row in sources),
            "all_k32_match": all(row["k32_matches"] for row in sources),
            "all_l_identity": all(row["l_identity"] for row in sources),
            "all_hourly_m_identity": all(row["hourly_m_identity"] for row in sources),
            "f64_f32_decision_agree": all(row["u64_inside"] == row["u32_inside"] for row in sources),
            "inside_indices": [row["day_index"] for row in sources if row["u64_inside"] and row["u32_inside"]],
            "outside_indices": [row["day_index"] for row in sources if not (row["u64_inside"] and row["u32_inside"])],
            "actual_decision_nonnull_count": sum(row["decision"] is not None for row in sources),
            "all_captured_decisions_are_inactive": all(
                row["decision"] is False for row in sources if row["decision"] is not None
            ),
            "captured_inactive_decisions_match_dual_bound": all(
                row["decision"] is False and row["u64_inside"] and row["u32_inside"]
                for row in sources if row["decision"] is not None
            ),
            "index_73_decision": sources[73]["decision"],
            "strict_dispatch_selected_count": sum(
                row["strict_v1_dispatch_selected"] for row in cap["optin_actual_zero_k_sources"]
            ),
            "committed_prefix_indices": [
                row["day_index"] for row in cap["optin_actual_zero_k_sources"]
                if row.get("committed") is True
            ],
            "uncommitted_source_indices": [
                row["day_index"] for row in cap["optin_actual_zero_k_sources"]
                if row.get("committed") is not True
            ],
            "pmet_cleanup_completed_indices": [
                row["day_index"] for row in cap["optin_actual_zero_k_sources"]
                if row.get("pmet_cleanup_completed") is True
            ],
            "pmet_cadence_exact": all(
                row["pmet_snapshot_day"] == row["day_index"]
                and row["prior_pmet_day"] == (None if row["day_index"] == 0 else row["day_index"] - 1)
                for row in cap["optin_actual_zero_k_sources"]
            ),
        },
        "water": {
            "indices": [row["sim_day_index"] for row in water],
            "max_abs_residual_mm": max(abs(value) for value in residuals),
            "all_within_1e-9_mm": all(abs(value) <= 1e-9 for value in residuals),
            "all_one_ofe_nonactive": all(not row["active_router_owned"] and row["ofe_id"] == 1 for row in water),
        },
        "tlive": {
            "all_f64_match": all(row["f64_matches"] for row in tlive),
            "all_f32_match": all(row["f32_matches"] for row in tlive),
            "all_zero_transaction_inputs": all(row["zero_transaction_inputs"] for row in tlive),
            "commit_counts": [row["committed_day_count_before"] for row in tlive],
        },
        "limits": [
            "Independent arithmetic and retained test capture only; no model execution was run.",
            "No baseline carry history is inferred. Synthetic carry branch vectors remain separate theorem evidence.",
            "Only a captured false is an actual strict inactive decision. Null is not inferred inactive: it may denote zero-rain/non-strict source selection or an out-of-envelope source.",
            "This does not constitute campaign, full-suite, cost, production, or qualification acceptance."
        ]
    }
    output_path.write_text(json.dumps(output, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
