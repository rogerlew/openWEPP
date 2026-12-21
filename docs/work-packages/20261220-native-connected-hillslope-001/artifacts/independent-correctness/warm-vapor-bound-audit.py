#!/usr/bin/env python3
"""Independent deterministic checks of the warm-vapor analytic bounds.

This is supporting evidence only.  The analytic argument in the independent
review remains the acceptance basis; finite random sampling is not a proof.
"""

from __future__ import annotations

import hashlib
import math
import random
import subprocess
from pathlib import Path


SEED = 0x5741524D
MK_BOXES = 10_000
COUPLED_BOXES = 5_000
TF = 273.15
LF = 333_600.0
CW = 4_218.0
CPV = 1_846.0
SIGMA = 5.670_374_419_184_429_4e-8
HV_REF = LF + 2.501e6 + CPV * (320.0 - TF)
P = 97_964.671_196_563_02


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def es_liquid(t: float) -> float:
    u = 0.0415 * (t - 218.8)
    v = 53.878 - 1331.22 / t - 9.44523 * math.log(t) + 0.014025 * t
    ln_es = 54.842763 - 6763.22 / t - 4.210 * math.log(t) + 0.000367 * t
    ln_es += math.tanh(u) * v
    return math.exp(ln_es)


def dln_es(t: float) -> float:
    u = 0.0415 * (t - 218.8)
    v = 53.878 - 1331.22 / t - 9.44523 * math.log(t) + 0.014025 * t
    vp = 1331.22 / t**2 - 9.44523 / t + 0.014025
    ap = 6763.22 / t**2 - 4.210 / t + 0.000367
    return ap + math.tanh(u) * vp + 0.0415 / math.cosh(u) ** 2 * v


def ell_bound(tlo: float, thi: float) -> float:
    def vp(t: float) -> float:
        return 1331.22 / t**2 - 9.44523 / t + 0.014025

    ap_lo = 6763.22 / tlo**2 - 4.210 / tlo + 0.000367
    u_lo = 0.0415 * (tlo - 218.8)
    u_hi = 0.0415 * (thi - 218.8)
    v_lo = 53.878 - 1331.22 / tlo - 9.44523 * math.log(tlo) + 0.014025 * tlo
    return (
        ap_lo
        + math.tanh(u_lo) * max(vp(tlo), vp(thi))
        + 0.0415 / math.cosh(u_hi) ** 2 * v_lo
    )


def qsat(t: float) -> float:
    e = es_liquid(t)
    return 0.622 * e / (P - 0.378 * e)


def qprime(t: float) -> float:
    e = es_liquid(t)
    return 0.622 * P * e / (P - 0.378 * e) ** 2 * dln_es(t)


def qprime_bound(tlo: float, thi: float) -> float:
    ehi = es_liquid(thi)
    return 0.622 * P * ehi / (P - 0.378 * ehi) ** 2 * ell_bound(tlo, thi)


def verify_references() -> list[tuple[float, float, float]]:
    expected = [
        ((TF, TF), (611.2126978267946, 0.07267562980908104, 0.0002833694048568529)),
        ((280.0, 282.0), (1136.7552720718224, 0.06875421372467128, 0.0005006167641193181)),
        ((319.0, 320.0), (10545.481658386181, 0.051131131569344145, 0.0037201021872803304)),
    ]
    actual = []
    for (tlo, thi), target in expected:
        got = (es_liquid(thi), ell_bound(tlo, thi), qprime_bound(tlo, thi))
        for value, reference in zip(got, target):
            assert math.isclose(value, reference, rel_tol=2e-14, abs_tol=2e-14)
        actual.append(got)
    return actual


def verify_mk_boxes(rng: random.Random) -> tuple[float, float]:
    max_ell_excess = -math.inf
    max_qprime_excess = -math.inf
    for _ in range(MK_BOXES):
        tlo = rng.uniform(TF, 320.0)
        thi = rng.uniform(tlo, 320.0)
        eb = ell_bound(tlo, thi)
        qb = qprime_bound(tlo, thi)
        assert eb > 0.0 and qb > 0.0
        samples = [tlo, thi] + [rng.uniform(tlo, thi) for _ in range(12)]
        for t in samples:
            max_ell_excess = max(max_ell_excess, dln_es(t) - eb)
            max_qprime_excess = max(max_qprime_excess, qprime(t) - qb)
            assert dln_es(t) <= eb * (1.0 + 2e-14)
            assert qprime(t) <= qb * (1.0 + 2e-14)
    return max_ell_excess, max_qprime_excess


def verify_coupled_boxes(rng: random.Random) -> tuple[float, int, int]:
    max_row_excess = -math.inf
    evaporation = 0
    condensation = 0
    for index in range(COUPLED_BOXES):
        b = rng.uniform(0.03, 0.5)
        mlo = rng.uniform(0.01 * b, 0.8 * b)
        mhi = rng.uniform(mlo, b)
        tlo = rng.uniform(TF, 318.0)
        thi = rng.uniform(tlo, 320.0)
        t1lo = rng.uniform(TF, 318.0)
        t1hi = rng.uniform(t1lo, 320.0)
        tair = rng.uniform(TF, 320.0)
        cd = rng.uniform(5.0, 500.0)
        dl = rng.uniform(0.001, 0.05)
        d1 = rng.uniform(0.005, 0.5)
        k1 = rng.uniform(0.1, 2.0)
        c1 = rng.uniform(2_000.0, 200_000.0)
        c2 = rng.uniform(2_000.0, 200_000.0)
        k12 = rng.uniform(0.01, 3.0) if index % 2 else 0.0
        epsilon = rng.uniform(0.7, 1.0)
        r = rng.uniform(0.001, 0.08)
        qair = rng.uniform(0.0, qsat(thi) + 0.005)

        cmin = cd + CW * mlo
        hlmax = LF + CW * (thi - TF)
        alo = 0.5 * (1.0 - math.cos(math.pi * mlo / b))
        ahi = 0.5 * (1.0 - math.cos(math.pi * mhi / b))
        if mlo <= b / 2.0 <= mhi:
            sin_max = 1.0
        else:
            sin_max = max(math.sin(math.pi * mlo / b), math.sin(math.pi * mhi / b))
        aprime_max = math.pi * sin_max / (2.0 * b)
        qlo = qsat(tlo)
        qhi = qsat(thi)
        evap_possible = qair <= ahi * qhi
        cond_possible = qair >= qlo
        et = r * qprime_bound(tlo, thi) * max(
            ahi if evap_possible else 0.0, 1.0 if cond_possible else 0.0
        )
        em = r * aprime_max * qhi if evap_possible else 0.0
        eout = r * max(ahi * qhi - qair, 0.0)
        hv_out = LF + 2.501e6 + CPV * (thi - TF)
        hv_in = LF + 2.501e6 + CPV * (tair - TF)
        hvmax = max(hv_out, hv_in)
        kl_lo = 0.1 + 0.03 * mlo / (1000.0 * dl)
        kl_hi = 0.1 + 0.03 * mhi / (1000.0 * dl)
        klo = 1.0 / (dl / kl_lo + d1 / k1)
        khi = 1.0 / (dl / kl_hi + d1 / k1)
        km = 0.03 / (1000.0 * (dl + d1 * kl_lo / k1) ** 2)
        assert klo <= khi
        surface = r * 1004.64
        radiation = 4.0 * epsilon * SIGMA * thi**3
        d_bound = surface + radiation + khi + hvmax * et + CPV * eout
        delta_lo = tlo - t1hi
        delta_hi = thi - t1lo
        delta_positive = max(delta_hi, 0.0)
        delta_negative = max(-delta_lo, 0.0)
        bmm = max(em, et * hlmax / cmin)
        bhm = max(
            d_bound * hlmax / cmin + km * delta_negative,
            km * delta_positive + hvmax * em,
        )
        b1m = max(
            km * delta_positive,
            km * delta_negative + khi * hlmax / cmin,
        )
        l_mass = bmm + HV_REF * et / cmin
        l_litter = d_bound / cmin + khi / c1 + bhm / HV_REF
        l_soil1 = khi / cmin + (khi + k12) / c1 + b1m / HV_REF
        if k12:
            l_soil1 += k12 / c2

        # Sample actual Jacobians throughout the certified box, including both
        # endpoints.  Branch selection is the unchanged canonical phase rule.
        points = [(mlo, tlo, t1lo), (mhi, thi, t1hi)]
        points += [
            (rng.uniform(mlo, mhi), rng.uniform(tlo, thi), rng.uniform(t1lo, t1hi))
            for _ in range(8)
        ]
        for m, t, t1 in points:
            c = cd + CW * m
            hl = LF + CW * (t - TF)
            a = 0.5 * (1.0 - math.cos(math.pi * m / b))
            ap = math.pi * math.sin(math.pi * m / b) / (2.0 * b)
            q = qsat(t)
            qp = qprime(t)
            if qair < a * q:
                evaporation += 1
                e = r * (a * q - qair)
                e_t = r * a * qp
                e_m = r * ap * q
                hv = LF + 2.501e6 + CPV * (t - TF)
                hv_t = CPV
            elif qair <= q:
                e = e_t = e_m = 0.0
                hv = LF + 2.501e6 + CPV * (t - TF)
                hv_t = CPV
            else:
                condensation += 1
                e = r * (q - qair)
                e_t = r * qp
                e_m = 0.0
                hv = LF + 2.501e6 + CPV * (tair - TF)
                hv_t = 0.0
            kl = 0.1 + 0.03 * m / (1000.0 * dl)
            k = 1.0 / (dl / kl + d1 / k1)
            k_m = k**2 * 0.03 / (1000.0 * kl**2)
            d_actual = surface + 4.0 * epsilon * SIGMA * t**3 + k + hv * e_t + e * hv_t
            j_mm = -e_m + e_t * hl / c
            j_mh = -e_t / c
            j_hh = -d_actual / c
            j_hm = d_actual * hl / c - k_m * (t - t1) - hv * e_m
            j_1m = k_m * (t - t1) - k * hl / c
            actual_mass = abs(j_mm) + HV_REF * abs(j_mh)
            actual_litter = abs(j_hh) + k / c1 + abs(j_hm) / HV_REF
            actual_soil1 = k / c + (k + k12) / c1 + abs(j_1m) / HV_REF
            if k12:
                actual_soil1 += k12 / c2
            for actual, bound in (
                (actual_mass, l_mass),
                (actual_litter, l_litter),
                (actual_soil1, l_soil1),
            ):
                max_row_excess = max(max_row_excess, actual - bound)
                assert actual <= bound * (1.0 + 3e-14)
    return max_row_excess, evaporation, condensation


def main() -> None:
    root = Path(__file__).resolve().parents[5]
    advice = root / "docs/work-packages/20261220-native-connected-hillslope-001/artifacts/warm-vapor-advice.md"
    source = root / "crates/openwepp-hillslope-orchestrator/src/native_ground.rs"
    head = subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=root, check=True, capture_output=True, text=True
    ).stdout.strip()
    rng = random.Random(SEED)
    references = verify_references()
    max_ell_excess, max_q_excess = verify_mk_boxes(rng)
    max_row_excess, evaporation, condensation = verify_coupled_boxes(rng)
    print(f"git_head={head}")
    print(f"advice_sha256={sha256(advice)}")
    print(f"native_ground_sha256={sha256(source)}")
    print(f"seed={SEED} (0x{SEED:08x})")
    print(f"mk_boxes={MK_BOXES} coupled_boxes={COUPLED_BOXES}")
    for interval, values in zip(((TF, TF), (280.0, 282.0), (319.0, 320.0)), references):
        print(f"reference={interval!r} es_hi={values[0]!r} ell={values[1]!r} qprime={values[2]!r}")
    print(f"max_sampled_dln_es_minus_bound={max_ell_excess:.17g}")
    print(f"max_sampled_qprime_minus_bound={max_q_excess:.17g}")
    print(f"max_sampled_scaled_row_sum_minus_bound={max_row_excess:.17g}")
    print(f"sampled_branch_counts evaporation={evaporation} condensation={condensation}")
    print("status=PASS (supporting sampling only; analytic proof remains controlling)")


if __name__ == "__main__":
    main()
