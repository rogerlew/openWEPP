#!/usr/bin/env python3
"""Independent SC-NATIVEGROUND v8 equations; does not call Rust model helpers."""

import sys

TF, LF, CI, CW = 273.15, 333_600.0, 2_106.0, 4_218.0
RHO_W, G, DZ, PHI, C_SOLID, PSI_SAT, B = 1_000.0, 9.80616, 0.1, 0.45, 2.0e6, 0.2, 4.0
CDRY = DZ * (1.0 - PHI) * C_SOLID


def load(path):
    with open(path, encoding="utf-8") as source:
        return {
            key: float(value)
            for key, value in (
                line.strip().split("=", 1) for line in source if "=" in line
            )
        }


def phases(t, total):
    if t >= TF:
        liquid = total
    else:
        x = LF * (TF - t) / (G * t * PSI_SAT)
        liquid = min(total, RHO_W * DZ * PHI * x ** (-1.0 / B))
    return liquid, total - liquid


def enthalpy(t, total):
    liquid, ice = phases(t, total)
    return CDRY * (t - TF) + ice * CI * (t - TF) + liquid * (LF + CW * (t - TF))


def inverse(target, total):
    low, high = 250.0, 320.0
    assert enthalpy(low, total) <= target <= enthalpy(high, total)
    for _ in range(200):
        mid = (low + high) / 2.0
        if enthalpy(mid, total) < target:
            low = mid
        else:
            high = mid
    return (low + high) / 2.0


def close(actual, expected, absolute, relative=1.0e-11):
    tolerance = absolute + relative * (abs(actual) + abs(expected))
    assert abs(actual - expected) <= tolerance, (actual, expected, tolerance)


def main():
    v = load(sys.argv[1])
    results = []
    for prefix in ("warm", "cold"):
        close(v[f"{prefix}.receipt_h"], v[f"{prefix}.supplied_h"], 1.0e-12)
        expected_m = v[f"{prefix}.pre_m"] + v[f"{prefix}.incoming_m"]
        expected_h = v[f"{prefix}.pre_h"] + v[f"{prefix}.supplied_h"]
        if prefix == "warm":
            expected_t = TF + (expected_h - LF * expected_m) / (CDRY + CW * expected_m)
        else:
            expected_t = inverse(expected_h, expected_m)
        expected_w, expected_i = phases(expected_t, expected_m)
        raw_w = v[f"{prefix}.pre_w"] + v[f"{prefix}.incoming_m"]
        expected_melt = max(expected_w - raw_w, 0.0)
        expected_freeze = max(raw_w - expected_w, 0.0)
        close(v[f"{prefix}.post_m"], expected_m, 1.0e-12)
        close(v[f"{prefix}.post_h"], expected_h, 1.0e-8)
        close(v[f"{prefix}.post_t"], expected_t, 1.0e-9)
        close(v[f"{prefix}.post_w"], expected_w, 1.0e-9)
        close(v[f"{prefix}.post_i"], expected_i, 1.0e-9)
        close(v[f"{prefix}.melt"], expected_melt, 1.0e-10)
        close(v[f"{prefix}.freeze"], expected_freeze, 1.0e-10)
        results.append(
            f"{prefix}_t={expected_t:.12f} {prefix}_w={expected_w:.12f} "
            f"{prefix}_i={expected_i:.12f} {prefix}_melt={expected_melt:.12f} "
            f"{prefix}_freeze={expected_freeze:.12f}"
        )
    print("PASS " + " ".join(results))


if __name__ == "__main__":
    main()
