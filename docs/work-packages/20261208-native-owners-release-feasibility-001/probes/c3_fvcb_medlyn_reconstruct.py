#!/usr/bin/env python3
"""Independent arithmetic reconstruction for c3_fvcb_medlyn_primitive.rs.

This is package-only evidence code.  It deliberately shares neither source nor
compiled implementation with the Rust probe.
"""
import argparse
import json
import math
from pathlib import Path


CASES = (
    ("zero_light", 28., 4., 55., 40., 20265., 30000., 0., 100., 8., 1.5, 40., 101325., 1.2, 100., 4.),
    ("rubisco_limited", 20., 4., 25., 40., 20265., 30000., 600., 160., 20., 1., 40., 101325., 1., 100., 4.),
    ("electron_limited", 30., 4., 120., 40., 20265., 30000., 60., 80., 30., 1.2, 40., 101325., 2., 100., 4.),
    ("co_limitation_transition", 25., 4., 60., 40., 20265., 30000., 220., 120., 18., 1.1, 40., 101325., 1.5, 100., 4.),
)


def lower_quadratic_root(curvature, sum_rates, product_rates):
    discriminant = sum_rates * sum_rates - 4.0 * curvature * product_rates
    return (sum_rates - math.sqrt(discriminant)) / (2.0 * curvature)


def evaluate(values):
    ident, ci, gamma, vcmax, kc, oi, ko, ipsii, jmax, tp, rd, cs, patm, d, g0, g1 = values
    # The oxygen partial pressure is a declared input identity, not a rounded
    # substitute for a mole fraction.  Every frozen v3 vector carries it.
    assert oi == 0.20 * patm, f"{ident}: Oi must equal 0.20 * Patm"
    j = lower_quadratic_root(0.7, ipsii + jmax, ipsii * jmax)
    ac = vcmax * (ci - gamma) / (ci + kc * (1.0 + oi / ko))
    aj = j * (ci - gamma) / (4.0 * ci + 8.0 * gamma)
    ap = 3.0 * tp
    ag = lower_quadratic_root(0.95, lower_quadratic_root(0.98, ac + aj, ac * aj) + ap,
                              lower_quadratic_root(0.98, ac + aj, ac * aj) * ap)
    an = ag - rd
    gs = g0 if an <= 0.0 else g0 + 1.6 * (1.0 + g1 / math.sqrt(d)) * an / (cs / patm)
    assert all(math.isfinite(value) for value in (j, ac, aj, ap, ag, an, gs))
    assert j <= min(ipsii, jmax) * (1.0 + 1e-12)
    assert ag <= min(ac, aj, ap) * (1.0 + 1e-12)
    return {
        "id": ident, "j": j, "ac": ac, "aj": aj, "ap": ap,
        "ag": ag, "an": an, "gs_potential": gs,
    }


def close(left, right):
    return abs(left - right) <= max(1e-10, 1e-12 * max(abs(left), abs(right)))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--rust-output", type=Path)
    args = parser.parse_args()
    reconstructed = [evaluate(values) for values in CASES]
    if args.rust_output is not None:
        observed = [json.loads(line) for line in args.rust_output.read_text().splitlines() if line]
        assert len(observed) == len(reconstructed), "Rust output must have four vectors"
        for expected, actual in zip(reconstructed, observed):
            assert expected["id"] == actual["id"], "vector identity mismatch"
            for field in ("j", "ac", "aj", "ap", "ag", "an", "gs_potential"):
                assert close(expected[field], actual[field]), f"{expected['id']} {field} mismatch"
    for output in reconstructed:
        print(json.dumps(output, sort_keys=True, separators=(",", ":")))


if __name__ == "__main__":
    main()
