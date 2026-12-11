#!/usr/bin/env python3
"""High-precision constitutive reference for cancellation-sensitive inverse history.

This intentionally does not reproduce the literal binary64 ``0.5*(cos(x)+1)``
evaluation.  SC-SNOWCOVER-001 permits a stable mathematically equivalent
inverse, so these Decimal values are the implementation correctness reference.
"""

from decimal import Decimal, getcontext
import json


getcontext().prec = 90
D = Decimal
PI = D(
    "3.141592653589793238462643383279502884197169399375105820974944592307816406286"
)
N = D(20)
FLOOR = D("1e-6")


def tanh(x: Decimal) -> Decimal:
    e2x = (D(2) * x).exp()
    return (e2x - D(1)) / (e2x + D(1))


def sin(x: Decimal) -> Decimal:
    term = x
    total = x
    n = 1
    while True:
        term *= -(x * x) / D((2 * n) * (2 * n + 1))
        updated = total + term
        if updated == total:
            return updated
        total = updated
        n += 1


def stable_denominator(fraction: Decimal) -> Decimal:
    bounded = max(fraction, FLOOR)
    # u = 1 - (1-f)^(1/N); denominator = sin(pi*u/2)^2.
    u = D(1) - ((D(1) - bounded).ln() / N).exp()
    return sin(PI * u / D(2)) ** 2


def inverse_history(s: Decimal, p: Decimal, fraction: Decimal) -> tuple[Decimal, Decimal]:
    inverse = (s + p) / stable_denominator(fraction)
    return inverse, inverse + p


def main() -> None:
    p = D("1e-10")
    zero_fraction = tanh(D("0.1") * p)
    zero_inverse, zero_final = inverse_history(D(0), p, zero_fraction)

    existing_fraction = D(1) - (D(1) - tanh(D("0.1") * p)) * (D(1) - D("0.5"))
    existing_inverse, existing_final = inverse_history(D(10), p, existing_fraction)

    result = {
        "precision_digits": getcontext().prec,
        "zero_start_p_1e_10": {
            "fraction": str(zero_fraction),
            "denominator": str(stable_denominator(zero_fraction)),
            "inverse_stage_A": str(zero_inverse),
            "final_A": str(zero_final),
        },
        "existing_snow_p_1e_10": {
            "fraction": str(existing_fraction),
            "denominator": str(stable_denominator(existing_fraction)),
            "inverse_stage_A": str(existing_inverse),
            "final_A": str(existing_final),
        },
    }
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
