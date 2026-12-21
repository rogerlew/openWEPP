#!/usr/bin/env python3
"""Independent golden warm-vapor box operands for native_ground test fixtures.

This script deliberately re-expresses the adopted equations with Python's
standard library.  It does not call or import production Rust helpers.
"""

from __future__ import annotations

import hashlib
import math
import subprocess
from pathlib import Path


EXPECTED_SOURCE_SHA256 = "84b6c195a98c9b2730aa5774e53c6a2997d20afc619552f229c237f4b7b4e7d7"

# native_ground.rs tests::parameters(), boundary(), warm_wet_state(), and
# forcing(280.0, 0.0), observed at the source identity above.
TF = 273.15
LF = 333_600.0
CW = 4_218.0
CPV = 1_846.0
SIGMA = 5.670_374_419_184_429_4e-8
LITTER_DEPTH_M = 0.02
LITTER_DRY_DENSITY_KG_M3 = 100.0
LITTER_SPECIFIC_HEAT_J_KG_K = 1_500.0
PRESSURE_PA = 101_325.0
WIND_M_S = 2.0
REFERENCE_HEIGHT_M = 2.0
DISPLACEMENT_M = 0.0
MOMENTUM_ROUGHNESS_M = 0.1
GROUND_ROUGHNESS_M = 0.01
EMISSIVITY = 0.96
TAIR_K = 280.0
QAIR = 0.0
TLO_K = 280.0
THI_K = 280.0
SOIL_TLO_K = TF
SOIL_THI_K = TF
SOIL_POROSITY = 0.45
SOIL_SOLID_HEAT_CAPACITY_J_M3_K = 2.0e6
SOIL_DRY_K_W_M_K = 0.2
SOIL_WATER_KG_M2 = 0.0

# The two-soil extension uses only the first two explicit depths and repeated
# arrays from tests::three_layer_parameters(): [0.1, 0.2, 0.4], [0.45;3],
# [2e6;3], and [0.2;3].  It introduces no new physical parameter value.
ONE_LAYER_DEPTHS_M = [0.1]
TWO_LAYER_DEPTHS_M = [0.1, 0.2]
BOX_FRACTIONS = [(0.1, 0.2), (0.4, 0.6), (0.8, 0.9)]


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def liquid_es(t: float) -> float:
    return math.exp(
        54.842763
        - 6763.22 / t
        - 4.210 * math.log(t)
        + 0.000367 * t
        + math.tanh(0.0415 * (t - 218.8))
        * (53.878 - 1331.22 / t - 9.44523 * math.log(t) + 0.014025 * t)
    )


def ell_bound(tlo: float, thi: float) -> float:
    vp = lambda t: 1331.22 / t**2 - 9.44523 / t + 0.014025
    ap = lambda t: 6763.22 / t**2 - 4.210 / t + 0.000367
    u = lambda t: 0.0415 * (t - 218.8)
    v_lo = 53.878 - 1331.22 / tlo - 9.44523 * math.log(tlo) + 0.014025 * tlo
    return ap(tlo) + math.tanh(u(tlo)) * max(vp(tlo), vp(thi)) + 0.0415 * v_lo / math.cosh(u(thi)) ** 2


def neutral_ground_conductance() -> float:
    ustar = 0.4 * WIND_M_S / math.log(
        (REFERENCE_HEIGHT_M - DISPLACEMENT_M) / MOMENTUM_ROUGHNESS_M
    )
    bare = (0.4 / 0.13) * (GROUND_ROUGHNESS_M * ustar / 1.5e-5) ** -0.45
    # Fixture PAI is exactly zero.
    return bare * ustar


def soil_capacity(depth_m: float) -> float:
    return (
        depth_m * (1.0 - SOIL_POROSITY) * SOIL_SOLID_HEAT_CAPACITY_J_M3_K
        + CW * SOIL_WATER_KG_M2
    )


def box(flo: float, fhi: float, depths: list[float]) -> dict[str, float | list[float]]:
    cap = 1000.0 * 0.12 * LITTER_DEPTH_M
    mlo = flo * cap
    mhi = fhi * cap
    cd = LITTER_DEPTH_M * LITTER_DRY_DENSITY_KG_M3 * LITTER_SPECIFIC_HEAT_J_KG_K
    cmin = cd + CW * mlo
    hlmax = LF + CW * (THI_K - TF)
    es_lo = liquid_es(TLO_K)
    es_hi = liquid_es(THI_K)
    ell = ell_bound(TLO_K, THI_K)
    qlo = 0.622 * es_lo / (PRESSURE_PA - 0.378 * es_lo)
    qhi = 0.622 * es_hi / (PRESSURE_PA - 0.378 * es_hi)
    qprime = 0.622 * PRESSURE_PA * es_hi * ell / (PRESSURE_PA - 0.378 * es_hi) ** 2
    alo = 0.5 * (1.0 - math.cos(math.pi * mlo / cap))
    ahi = 0.5 * (1.0 - math.cos(math.pi * mhi / cap))
    if mlo <= cap / 2.0 <= mhi:
        sin_max = 1.0
    else:
        sin_max = max(math.sin(math.pi * mlo / cap), math.sin(math.pi * mhi / cap))
    aprime_max = math.pi * sin_max / (2.0 * cap)
    rho = PRESSURE_PA / (287.05 * TAIR_K)
    conductance = neutral_ground_conductance()
    r = rho * conductance
    evap_possible = QAIR <= ahi * qhi
    cond_possible = QAIR >= qlo
    et = r * qprime * max(ahi if evap_possible else 0.0, 1.0 if cond_possible else 0.0)
    em = r * aprime_max * qhi if evap_possible else 0.0
    eout = r * max(ahi * qhi - QAIR, 0.0)
    hv_out = LF + 2.501e6 + CPV * (THI_K - TF)
    hv_in = LF + 2.501e6 + CPV * (TAIR_K - TF)
    hvmax = max(hv_out, hv_in)
    hvref = LF + 2.501e6 + CPV * (320.0 - TF)
    kl_lo = 0.1 + 0.03 * mlo / (1000.0 * LITTER_DEPTH_M)
    kl_hi = 0.1 + 0.03 * mhi / (1000.0 * LITTER_DEPTH_M)
    k1 = SOIL_DRY_K_W_M_K
    klo = 1.0 / (LITTER_DEPTH_M / kl_lo + depths[0] / k1)
    khi = 1.0 / (LITTER_DEPTH_M / kl_hi + depths[0] / k1)
    km = 0.03 / (1000.0 * (LITTER_DEPTH_M + depths[0] * kl_lo / k1) ** 2)
    radiation = 4.0 * EMISSIVITY * SIGMA * THI_K**3
    surface = r * 1004.64
    d = surface + radiation + khi + hvmax * et + CPV * eout
    delta_lo = TLO_K - SOIL_THI_K
    delta_hi = THI_K - SOIL_TLO_K
    delta_positive = max(delta_hi, 0.0)
    delta_negative = max(-delta_lo, 0.0)
    bmm = max(em, et * hlmax / cmin)
    bhm = max(
        d * hlmax / cmin + km * delta_negative,
        km * delta_positive + hvmax * em,
    )
    b1m = max(
        km * delta_positive,
        km * delta_negative + khi * hlmax / cmin,
    )
    capacities = [soil_capacity(depth) for depth in depths]
    l_mass = bmm + hvref * et / cmin
    l_litter = d / cmin + khi / capacities[0] + bhm / hvref
    rows = [l_mass, l_litter]
    k12 = None
    if len(depths) == 1:
        rows.append(khi / cmin + khi / capacities[0] + b1m / hvref)
    elif len(depths) == 2:
        k12 = 1.0 / (
            depths[0] / (2.0 * SOIL_DRY_K_W_M_K)
            + depths[1] / (2.0 * SOIL_DRY_K_W_M_K)
        )
        rows.append(
            khi / cmin
            + (khi + k12) / capacities[0]
            + k12 / capacities[1]
            + b1m / hvref
        )
        rows.append(k12 / capacities[0] + k12 / capacities[1])
    else:
        raise AssertionError("oracle supports only the requested one/two-layer fixtures")
    l = max(rows)
    return {
        "B": cap,
        "Mlo": mlo,
        "Mhi": mhi,
        "Cd": cd,
        "Cmin": cmin,
        "es_lo": es_lo,
        "es_hi": es_hi,
        "ell_max": ell,
        "qlo": qlo,
        "qhi": qhi,
        "qprime_max": qprime,
        "alo": alo,
        "ahi": ahi,
        "sin_max": sin_max,
        "aprime_max": aprime_max,
        "rho": rho,
        "g_ground": conductance,
        "r": r,
        "ET": et,
        "EM": em,
        "Eout": eout,
        "hvmax": hvmax,
        "Klo": klo,
        "Khi": khi,
        "KM": km,
        "R": radiation,
        "As": surface,
        "D": d,
        "BMM": bmm,
        "BHM": bhm,
        "B1M": b1m,
        "K12": k12 if k12 is not None else 0.0,
        "rows": rows,
        "L": l,
        "limit_s": 0.5 / l,
    }


def main() -> None:
    root = Path(__file__).resolve().parents[5]
    source = root / "crates/openwepp-hillslope-orchestrator/src/native_ground.rs"
    source_hash = sha256(source)
    if source_hash != EXPECTED_SOURCE_SHA256:
        raise SystemExit(
            f"source drift: expected {EXPECTED_SOURCE_SHA256}, observed {source_hash}"
        )
    head = subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=root, check=True, capture_output=True, text=True
    ).stdout.strip()
    print(f"git_head={head}")
    print(f"native_ground_sha256={source_hash}")
    print("fixture=litter/one-soil parameters()+boundary()+warm_wet_state()+forcing(280,0)")
    print("box_temperature_k=[280,280] soil_temperature_k=[273.15,273.15] qair=0")
    for layers, depths in ((1, ONE_LAYER_DEPTHS_M), (2, TWO_LAYER_DEPTHS_M)):
        print(f"layers={layers} soil_depths_m={depths!r}")
        for flo, fhi in BOX_FRACTIONS:
            values = box(flo, fhi, depths)
            scalar_order = [
                "B", "Mlo", "Mhi", "Cd", "Cmin", "es_lo", "es_hi", "ell_max",
                "qlo", "qhi", "qprime_max", "alo", "ahi", "sin_max", "aprime_max",
                "rho", "g_ground", "r", "ET", "EM", "Eout", "hvmax", "Klo",
                "Khi", "KM", "R", "As", "D", "BMM", "BHM", "B1M", "K12",
            ]
            print(f"box_fraction=[{flo!r},{fhi!r}]")
            for key in scalar_order:
                print(f"  {key}={values[key]!r}")
            print(f"  rows={values['rows']!r}")
            print(f"  L={values['L']!r}")
            print(f"  limit_s={values['limit_s']!r}")


if __name__ == "__main__":
    main()
