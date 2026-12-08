#!/usr/bin/env python3
"""Independent arithmetic reconstruction for c3_fvcb_medlyn_primitive.rs.

This is package-only evidence code.  It deliberately shares neither source nor
compiled implementation with the Rust probe.
"""
import math


CASES = (
    ("zero_light", 28., 4., 55., 40., 20265., 30000., 0., 100., 8., 1.5, 40., 101325., 1.2, 100., 4.),
    ("rubisco_limited", 20., 4., 25., 40., 20265., 30000., 600., 160., 20., 1., 40., 101325., 1., 100., 4.),
    ("electron_limited", 30., 4., 120., 40., 20265., 30000., 60., 80., 30., 1.2, 40., 101325., 2., 100., 4.),
    ("co_limitation_transition", 25., 4., 60., 40., 20265., 30000., 220., 120., 18., 1.1, 40., 101325., 1.5, 100., 4.),
)


def lower_quadratic_root(curvature, sum_rates, product_rates):
    discriminant = sum_rates * sum_rates - 4.0 * curvature * product_rates
    return (sum_rates - math.sqrt(discriminant)) / (2.0 * curvature)


for values in CASES:
    ident, ci, gamma, vcmax, kc, oi, ko, ipsii, jmax, tp, rd, cs, patm, d, g0, g1 = values
    j = lower_quadratic_root(0.7, ipsii + jmax, ipsii * jmax)
    ac = vcmax * (ci - gamma) / (ci + kc * (1.0 + oi / ko))
    aj = j * (ci - gamma) / (4.0 * ci + 8.0 * gamma)
    ap = 3.0 * tp
    ag = lower_quadratic_root(0.95, lower_quadratic_root(0.98, ac + aj, ac * aj) + ap,
                              lower_quadratic_root(0.98, ac + aj, ac * aj) * ap)
    an = ag - rd
    gs = g0 if an <= 0.0 else g0 + 1.6 * (1.0 + g1 / math.sqrt(d)) * an / (cs / patm)
    print(f'{ident} {j:.17e} {ac:.17e} {aj:.17e} {ap:.17e} {ag:.17e} {an:.17e} {gs:.17e}')
