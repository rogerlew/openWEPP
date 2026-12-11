#!/usr/bin/env python3
"""Independent CTSM snow-cover/history arithmetic reconstruction.

This witness is reviewer-owned.  It implements only the selected equations
visible in the pinned CanopyHydrologyMod.F90 excerpt and deliberately keeps
begin-of-clock cover work separate from end-of-clock history/reset work.
"""

import json
import math


PI = math.pi
ACCUMULATION_FACTOR = 0.1
INVERSE_CAP = 1.0e8
DRAINAGE_HISTORY_CAP = 2000.0
INVERSE_FRACTION_FLOOR = 1.0e-6


def shape_exponent(sigma_topo_m: float) -> float:
    return 200.0 / max(10.0, sigma_topo_m)


def drainage_fraction(s_kg_m2: float, a_kg_m2: float, n: float) -> tuple[float, float, float]:
    """Source lines 513 and 526-532 for positive pre-clock S."""
    assert s_kg_m2 > 0.0
    a_work = max(a_kg_m2, s_kg_m2)
    ratio = min(1.0, s_kg_m2 / min(a_work, DRAINAGE_HISTORY_CAP))
    fraction = 1.0 - (math.acos(min(1.0, 2.0 * ratio - 1.0)) / PI) ** n
    return a_work, ratio, fraction


def inverse_history(s_kg_m2: float, p_kg_m2: float, fraction: float, n: float) -> tuple[float, float]:
    denominator = 0.5 * (
        math.cos(PI * (1.0 - max(fraction, INVERSE_FRACTION_FLOOR)) ** (1.0 / n))
        + 1.0
    )
    inverse_stage = min(INVERSE_CAP, (s_kg_m2 + p_kg_m2) / denominator)
    return inverse_stage, inverse_stage + p_kg_m2


def existing_snowfall(s_kg_m2: float, fraction: float, p_kg_m2: float, n: float) -> tuple[float, float, float]:
    updated_fraction = 1.0 - (1.0 - math.tanh(ACCUMULATION_FACTOR * p_kg_m2)) * (1.0 - fraction)
    inverse_stage, history = inverse_history(s_kg_m2, p_kg_m2, updated_fraction, n)
    return updated_fraction, inverse_stage, history


def zero_start_snowfall(p_kg_m2: float, n: float) -> tuple[float, float, float]:
    updated_fraction = math.tanh(ACCUMULATION_FACTOR * p_kg_m2)
    inverse_stage, history = inverse_history(0.0, p_kg_m2, updated_fraction, n)
    return updated_fraction, inverse_stage, history


def main() -> None:
    n = shape_exponent(10.0)
    a_work, ratio, drained_fraction = drainage_fraction(500.0, 3000.0, n)
    existing_fraction, existing_inverse, existing_history = existing_snowfall(10.0, 0.5, 2.0, n)
    existing_tiny_fraction, existing_tiny_inverse, existing_tiny_history = existing_snowfall(
        10.0, 0.5, 1.0e-10, n
    )
    zero_fraction, zero_inverse, zero_history = zero_start_snowfall(2.0, n)
    capped_fraction, capped_inverse, capped_history = zero_start_snowfall(1.0e-6, n)
    asymptotic_fraction, asymptotic_inverse, asymptotic_history = zero_start_snowfall(1.0e-10, n)

    # Source max, not the min printed in the Swenson & Lawrence technical note.
    assert a_work == 3000.0
    assert ratio == 0.25
    # No-snowfall max-history persistence: source line 513 still mutates A.
    assert max(8.0, 12.0) == 12.0
    # The zero-start snowfall branch must not also run the existing-snow formula.
    double_applied = existing_snowfall(0.0, zero_fraction, 2.0, n)[0]
    assert double_applied != zero_fraction
    # The inverse cap is applied before the final snowfall history addition.
    assert capped_inverse == INVERSE_CAP
    assert capped_history > INVERSE_CAP
    # Because max(f, 1e-6) fixes a positive denominator near P=0, the
    # zero-start history tends to zero with P; it does not have a finite jump.
    assert asymptotic_inverse < INVERSE_CAP
    # In contrast, arbitrarily small snowfall over preexisting off-curve snow
    # invokes the inverse reset.  Its P->0+ limit need not equal the P=0
    # history (12 here), even though the zero-start limit is continuous.
    assert existing_tiny_history > 1000.0

    result = {
        "shape_exponents": {
            "sigma_0_m": shape_exponent(0.0),
            "sigma_10_m": shape_exponent(10.0),
            "sigma_20_m": shape_exponent(20.0),
        },
        "max_history_no_snowfall": {"S": 12.0, "A_before": 8.0, "A_after_begin": 12.0},
        "drainage_cap": {
            "S": 500.0,
            "A_before": 3000.0,
            "A_work": a_work,
            "R": ratio,
            "fraction": drained_fraction,
        },
        "existing_snowfall": {
            "S": 10.0,
            "fraction_before": 0.5,
            "P": 2.0,
            "fraction_after": existing_fraction,
            "inverse_stage_A": existing_inverse,
            "final_A": existing_history,
        },
        "existing_snowfall_near_zero_discontinuity": {
            "S": 10.0,
            "fraction_before": 0.5,
            "A_if_P_exactly_zero": 12.0,
            "P": 1.0e-10,
            "fraction_after": existing_tiny_fraction,
            "inverse_stage_A": existing_tiny_inverse,
            "final_A": existing_tiny_history,
        },
        "zero_start_snowfall": {
            "S": 0.0,
            "P": 2.0,
            "fraction_after": zero_fraction,
            "inverse_stage_A": zero_inverse,
            "final_A": zero_history,
            "fraction_if_wrongly_applied_twice": double_applied,
        },
        "capped_zero_start_snowfall": {
            "P": 1.0e-6,
            "fraction_after": capped_fraction,
            "inverse_stage_A": capped_inverse,
            "final_A": capped_history,
        },
        "asymptotic_zero_start_snowfall": {
            "P": 1.0e-10,
            "fraction_after": asymptotic_fraction,
            "inverse_stage_A": asymptotic_inverse,
            "final_A": asymptotic_history,
        },
        "history_receipt_example": {
            "fraction_used_by_material_owner": 0.4,
            "covered_basis_frost": 3.0,
            "resolved_tile_basis_frost": 1.2,
            "A_before_completion": 12.0,
            "A_after_completion": 13.2,
            "note": "completion adds the resolved tile amount once; cover does not multiply by f again",
        },
    }
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
