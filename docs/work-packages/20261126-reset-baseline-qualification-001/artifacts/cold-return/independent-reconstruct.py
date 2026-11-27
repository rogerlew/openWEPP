#!/usr/bin/env python3
"""Independent Decimal reconstruction of the retained cold-return diagnostic."""

import argparse
import hashlib
import json
import re
from decimal import Decimal, getcontext
from pathlib import Path

getcontext().prec = 100
D = Decimal


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def capture(text: str, pattern: str) -> Decimal:
    match = re.search(pattern, text)
    if not match:
        raise ValueError(f"missing diagnostic operand: {pattern}")
    return D(match.group(1))


def layers(text: str, label: str):
    match = re.search(rf"{label}=\[(.*?)\](?:\s+\w+=|$)", text)
    if not match:
        raise ValueError(f"missing {label}")
    parsed = [[D(v.strip()) for v in item.split(",")] for item in re.findall(r"\(([^)]*)\)", match.group(1))]
    if not parsed or any(len(item) != 5 for item in parsed):
        raise ValueError(f"invalid {label} tuple shape")
    return parsed


def aggregate(rows):
    liquid = sum(theta + residual * (depth - frozen_depth) for theta, depth, residual, frozen_depth, _ in rows)
    frozen = sum(frozen for *_prefix, frozen in rows)
    return liquid, frozen


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("diagnostic", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    text = args.diagnostic.read_text()
    first = text.splitlines()[0]

    pmet_return = capture(first, r"pmet_return_m=([^ ]+)")
    surface_return = capture(first, r"surface_return_m=([^ ]+)")
    pre_scalar = capture(first, r"pre_liquid_m=([^ ]+)")
    aggregate_reported = capture(first, r"projection=\(aggregate=([^,]+)")
    reconciled = capture(first, r"reconciled=([^,]+)")
    raw_rm = capture(text, r"gross_rm_mm=([^ ]+)") / D(1000)
    reported_residual_mm = capture(text, r"residual_mm=([^ ]+)")
    pre_liquid, pre_frozen = aggregate(layers(first, "pre_layers"))
    post_liquid, post_frozen = aggregate(layers(first, "post_layers"))
    storage_delta = post_liquid + post_frozen - pre_liquid - pre_frozen
    original_mm = (raw_rm - storage_delta) * D(1000)
    with_return_mm = (raw_rm + pmet_return - storage_delta) * D(1000)

    result = {
        "evidence_class": "100-digit Decimal reconstruction from retained diagnostic text",
        "diagnostic": str(args.diagnostic),
        "diagnostic_sha256": sha256(args.diagnostic),
        "operands_m": {
            "pmet_storage_return": str(pmet_return), "surface_storage_return": str(surface_return),
            "raw_liquid_input": str(raw_rm), "pre_scalar": str(pre_scalar),
            "pre_layers_independent_liquid": str(pre_liquid), "pre_layers_independent_frozen": str(pre_frozen),
            "post_layers_independent_liquid": str(post_liquid), "post_layers_independent_frozen": str(post_frozen),
            "post_aggregate_reported": str(aggregate_reported), "storage_reconciled": str(reconciled),
        },
        "residuals_mm": {
            "reported_original": str(reported_residual_mm), "independent_original": str(original_mm),
            "independent_after_adding_authoritative_pmet_return": str(with_return_mm),
            "reconciled_minus_independent_layers": str((reconciled - post_liquid - post_frozen) * D(1000)),
            "raw_liquid_input": str(raw_rm * D(1000)),
        },
        "checks": {
            "pmet_equals_surface_return": pmet_return == surface_return,
            "pre_layers_match_pre_scalar_within_serialization_1e-15_m": abs(pre_liquid + pre_frozen - pre_scalar) <= D("1e-15"),
            "independent_post_matches_reported_aggregate_within_serialization_1e-15_m": abs(post_liquid + post_frozen - aggregate_reported) <= D("1e-15"),
            "original_replay_matches_reported_within_1e-12_mm": abs(original_mm - reported_residual_mm) <= D("1e-12"),
            "return_augmented_residual_exceeds_TOL_WATBAL_007": abs(with_return_mm) > D("1e-11"),
        },
        "static_locus": {
            "first_cutoff": "runoff.rs compute_direct_canopy_interception: rainfall_scale=0 when hyetograph_rainfall_m<=WB11_ZERO_THRESHOLD (1e-12 m)",
            "downstream_canonicalization": "runoff.rs source_informed_partition_runoff_canonicalization: sub-threshold partition runoff becomes zero when the scaled hourly excess ledger is zero",
            "effect": "the positive 8.662176878559968e-13 m liquid remainder remains in storage reconciliation but reaches neither layer storage nor runoff",
        },
        "status": "FAIL",
        "limits": "Diagnostic replay only; no correction or qualification claim.",
    }
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
