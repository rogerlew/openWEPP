#!/usr/bin/env python3
"""Pure arithmetic witness for the owner-approved prospective snow-cover review.

Sources/inference: package.md, "Approved snow-extension development", specifies
the two inputs and comparison maps below.  The tanh finite update is the
proposed incremental map f <- f + (1-f)*tanh(k*da); the exponential map is
the separately specified continuous comparison limit.  This script neither
calibrates nor selects a physical method, and has no production-code consumer.
"""

from __future__ import annotations

import json
import math
from pathlib import Path


OUT = Path(__file__).with_suffix(".json")


def tanh_partition(f0: float, accumulation: float, k: float, parts: int) -> float:
    """Finite proposed map, applied in equal accumulation partitions."""
    f = f0
    da = accumulation / parts
    for _ in range(parts):
        f += (1.0 - f) * math.tanh(k * da)
    return f


def exponential_map(f0: float, accumulation: float, k: float) -> float:
    """Protocol's continuous comparison limit, exact under any subdivision."""
    return 1.0 - (1.0 - f0) * math.exp(-k * accumulation)


def exponential_partition(f0: float, parts: list[float], k: float) -> float:
    f = f0
    for da in parts:
        f = exponential_map(f, da, k)
    return f


def main() -> None:
    f0, accumulation, k = 0.25, 10.0, 0.1
    continuous = exponential_map(f0, accumulation, k)
    counts = [1, 2, 16, 1024]
    arbitrary = [0.17, 2.83, 0.04, 6.96]

    # Covered-only diagnostic: exact solution of df/dt=k*d*f*(1-f).
    f_dep0, deposition, seconds = 0.5, 0.1, 100.0
    logistic = 1.0 / (1.0 + ((1.0 - f_dep0) / f_dep0) * math.exp(-k * deposition * seconds))

    # Proposed-only fixed-footprint diagnostic. N=20 is ASSUMED_FOR_EXECUTION
    # solely for this arithmetic vector; it is not a calibrated/default value.
    # G_N maps cover to the retained depletion-law ratio R=S/Wmax and F_N is
    # its stable inverse. Values are deliberately test-only, not source data.
    N, f_fixed, S = 20, 0.5, 10.0
    g_n = lambda f: math.sin(math.pi / 2.0 * (-math.expm1(math.log1p(-f) / N))) ** 2
    f_n = lambda ratio: -math.expm1(N * math.log1p(-2.0 * math.asin(math.sqrt(ratio)) / math.pi))
    ratio = g_n(f_fixed)
    wmax = S / ratio
    # d is per covered area while S is tile-area mass, hence the fixed-cover
    # tile-mass increment is f*d*t, not d*t.
    delta_s = f_fixed * deposition * seconds
    s_new = S + delta_s
    scale = s_new / S
    correction = {
        "status": "proposed_not_adopted",
        "N": N,
        "N_status": "ASSUMED_FOR_EXECUTION_test_only_not_default",
        "fixed_cover": f_fixed,
        "arbitrary_diagnostic_inputs": {"S": S, "Wmax": wmax},
        "covered_deposition_kg_m2_covered_s": deposition,
        "duration_s": seconds,
        "covered_fraction_for_tile_mass": f_fixed,
        "tile_mass_delta": delta_s,
        "Snew": s_new,
        "Wmax_new": wmax * scale,
        "scale": scale,
        "ratio_before": ratio,
        "ratio_after": s_new / (wmax * scale),
        "F_N_ratio_before": f_n(ratio),
        "F_N_ratio_after": f_n(s_new / (wmax * scale)),
        "roundtrip_required_cover": f_fixed,
        "zero_S_rule": "no covered-snow deposition; exposed deposition remains litter-owned",
    }

    result = {
        "scope": "prospective arithmetic witness only; no calibration, default, or production claim",
        "accumulation_protocol": {
            "inputs": {"f0": f0, "accumulation_kg_m2": accumulation, "k_m2_kg": k},
            "continuous_exponential": continuous,
            "finite_tanh": [
                {"partitions": n, "f": tanh_partition(f0, accumulation, k, n),
                 "difference_from_continuous": tanh_partition(f0, accumulation, k, n) - continuous}
                for n in counts
            ],
            "arbitrary_exponential_subdivision": {
                "parts_kg_m2": arbitrary,
                "sum_kg_m2": sum(arbitrary),
                "f": exponential_partition(f0, arbitrary, k),
                "difference_from_continuous": exponential_partition(f0, arbitrary, k) - continuous,
            },
        },
        "covered_only_deposition_diagnostic": {
            "inputs": {"f0": f_dep0, "d_kg_m2_covered_s": deposition, "k_m2_kg": k, "seconds": seconds},
            "rule": "df_dt = k*d*f*(1-f)",
            "f_new": logistic,
            "geometric_area_delta": logistic - f_dep0,
            "interpretation": "geometric footprint grows despite no declared spreading or exposed-tile deposition",
        },
        "fixed_footprint_correction_diagnostic": correction,
    }
    OUT.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
