#!/usr/bin/env python3
"""Analytic selector witnesses; this does not invoke the model or parse cases."""

from __future__ import annotations

import hashlib
import json
import subprocess
import sys
from decimal import Decimal, getcontext
from pathlib import Path


getcontext().prec = 28
D = Decimal
ROOT = Path(__file__).resolve().parents[5]
BASELINE = Path("/workdir/wepp-forest_260430_baseline/src/watbal_hourly.for")
OUTPUT = Path(__file__).with_name("frozen_selector_probes.json")


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def decimal_text(value: Decimal) -> str:
    return format(value, "f")


def fin(local: Decimal, upstream_hortonian: Decimal, current_hortonian: Decimal,
        upstream_saturation: Decimal, downstream: bool) -> tuple[Decimal, Decimal]:
    raw = local + upstream_hortonian - current_hortonian
    resolved = upstream_hortonian + upstream_saturation - current_hortonian if downstream and raw < 0 else raw
    return raw, resolved


def case(name: str, local: str, hu: str, hc: str, saturation: str, lateral: str,
         downstream: bool, expected_fin: str, expected_total_xfin: str) -> dict[str, str | bool]:
    l, h_u, h_c, s, b = map(D, (local, hu, hc, saturation, lateral))
    raw, resolved = fin(l, h_u, h_c, s, downstream)
    total_xfin = resolved + s + b
    assert resolved == D(expected_fin), name
    assert total_xfin == D(expected_total_xfin), name
    return {
        "name": name,
        "local_m": decimal_text(l),
        "upstream_hortonian_m": decimal_text(h_u),
        "current_hortonian_m": decimal_text(h_c),
        "upstream_saturation_m": decimal_text(s),
        "lateral_m": decimal_text(b),
        "downstream": downstream,
        "fin_raw_m": decimal_text(raw),
        "fin_resolved_m": decimal_text(resolved),
        "equal_hour_xfin_m": decimal_text(total_xfin / D(24)),
        "total_xfin_m": decimal_text(total_xfin),
    }


def main() -> None:
    # Formula is the adviser's normalized equal-geometry reading of the pinned
    # baseline: F=L+Hu-Hc; only a downstream negative F uses (Hu+S)-Hc;
    # x_h=F/24+S_h+B_h. These are algebraic witnesses, not solver output.
    cases = [
        case("local", "0.010", "0", "0.004", "0", "0", True, "0.006", "0.006"),
        case("hortonian_runon", "0", "0.004", "0.001", "0", "0", True, "0.003", "0.003"),
        case("lateral_only", "0", "0", "0", "0", "0.004", True, "0", "0.004"),
        case("saturation_only", "0", "0", "0", "0.004", "0", True, "0", "0.004"),
        case("residual_only_no_partition_claim", "0.004", "0", "0", "0", "0", True, "0.004", "0.004"),
        case("collision_a_hortonian", "0.002", "0.004", "0.003", "0", "0.001", True, "0.003", "0.004"),
        case("collision_b_saturation", "0.002", "0.001", "0.003", "0.003", "0.001", True, "0", "0.004"),
        case("signed_fallback", "0.001", "0", "0.002", "0.003", "0", True, "0.001", "0.004"),
        case("first_ofe_keeps_signed_fin_algebra_only", "0.001", "0", "0.002", "0", "0", False, "-0.001", "-0.001"),
        case("downstream_negative_without_saturation_algebra_only", "0", "0", "0.002", "0", "0", True, "-0.002", "-0.002"),
    ]
    assert cases[5]["total_xfin_m"] == cases[6]["total_xfin_m"]
    assert cases[5]["fin_resolved_m"] != cases[6]["fin_resolved_m"]

    threshold = D("0.000001")
    threshold_rows = []
    for candidate in (D("0.000000999999"), D("0.000001"), D("0.000002")):
        threshold_rows.append({
            "fin_daily_m": decimal_text(candidate),
            "fin_daily_div_24_m": decimal_text(candidate / D(24)),
            "strict_fin_gt_1e-6": candidate > threshold,
        })
    assert threshold_rows[0]["strict_fin_gt_1e-6"] is False
    assert threshold_rows[1]["strict_fin_gt_1e-6"] is False
    assert threshold_rows[2]["strict_fin_gt_1e-6"] is True

    # Lower-layer witness: cap-before-ET transfers 3 mm before extracting 1 mm;
    # ET-before-cap can only withdraw the original 0.5 mm top storage.
    top, lower, cap, ice, demand = map(D, ("0.0005", "0.009", "0.010", "0.004", "0.001"))
    cap_lower = min(lower, cap - ice)
    cap_top = top + (lower - cap_lower)
    cap_then_et = min(cap_top, demand)
    et_first = min(top, demand)
    et_top = top - et_first
    et_lower = min(lower, cap - ice)
    et_then_cap_top = et_top + (lower - et_lower)
    assert cap_then_et == D("0.001") and et_first == D("0.0005")
    initial_mass = top + lower
    assert cap_top - cap_then_et + cap_lower == initial_mass - cap_then_et
    assert et_then_cap_top + et_lower == initial_mass - et_first

    source_paths = [
        BASELINE,
        ROOT / "crates/openwepp-hillslope-orchestrator/src/direct_runtime/runoff.rs",
        ROOT / "crates/openwepp-hillslope-orchestrator/src/direct_runtime/evapotranspiration.rs",
        ROOT / "crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs",
        ROOT / "crates/openwepp-runner/src/hillslope/direct_seed_projections/00_wb11_projection.rs",
        ROOT / "tests/fixtures/erosion_single_ofe_p61/wepp_ui.txt",
        ROOT / "tests/fixtures/erosion_multi_ofe_p102/wepp_ui.txt",
    ]
    output = {
        "evidence_class": "Static analytical diagnostic operands; not actual solver or case output. Signed witnesses are algebra only, not closure-consistent trajectories.",
        "units": "m",
        "baseline_formula_anchor": "watbal_hourly.for:344-425, 471-478, 553-587",
        "current_formula_anchors": [
            "direct_runtime/runoff.rs:501-624, 1858-2015",
            "direct_runtime/03_executor.rs:1502-1524",
            "direct_runtime/evapotranspiration.rs:384-445, 1620-1646",
            "direct_seed_projections/00_wb11_projection.rs:9-33",
        ],
        "cases": cases,
        "signed_algebra_only_cases": [
            "first_ofe_keeps_signed_fin_algebra_only",
            "downstream_negative_without_saturation_algebra_only",
        ],
        "strict_threshold": threshold_rows,
        "post_et_cap_order_witness": {
            "top_initial_m": decimal_text(top), "lower_initial_m": decimal_text(lower),
            "lower_upper_limit_m": decimal_text(cap), "lower_ice_m": decimal_text(ice),
            "demand_m": decimal_text(demand),
            "cap_then_et_top_after_m": decimal_text(cap_top - cap_then_et),
            "cap_then_et_lower_after_m": decimal_text(cap_lower),
            "cap_then_et_actual_m": decimal_text(cap_then_et),
            "et_then_cap_top_after_m": decimal_text(et_then_cap_top),
            "et_then_cap_lower_after_m": decimal_text(et_lower),
            "et_then_cap_actual_m": decimal_text(et_first),
        },
        "source_sha256": {str(path): sha256(path) for path in source_paths},
        "source_commit": subprocess.check_output(
            ["git", "-C", str(ROOT), "rev-parse", "HEAD"], text=True
        ).strip(),
        "script_sha256": sha256(Path(__file__)),
        "run_argv": [sys.executable, str(Path(__file__))],
    }
    OUTPUT.write_text(json.dumps(output, indent=2, sort_keys=True) + "\n")
    print(OUTPUT)


if __name__ == "__main__":
    main()
