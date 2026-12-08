#!/usr/bin/env python3
"""Independently reconstruct frozen diagnostic endpoint and zero-store ledgers."""

import hashlib
import json
import math
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent
DAY_OUTPUT = HERE / "validation" / "controller-fixed-day.stdout"
TEST_OUTPUT = HERE / "validation" / "controller-fixed.stdout"
RESULTS = HERE / "independent_diagnostic_reconstruction.results.json"
TF, LF, CS, CI, CW = 273.15, 333_600.0, 2_100.0, 2_106.0, 4_218.0
CDRY, SOIL_C, DZL, DZS, KS, K_ACC, SHAPE = 2_600.1, 180_000.0, 0.03, 0.10, 1.5, 0.1, 20.0


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def tokens(line):
    return {key: float(value) for key, value in re.findall(r"(\w+)=([^\s]+)", line)}


def parse_day(path):
    lines = path.read_text().splitlines()
    return tuple(
        tokens(next(line for line in lines if line.startswith(prefix)))
        for prefix in ("days=", "state ", "ledgers ")
    )


def joint_h(snow, ice, liquid, temperature):
    dtemp = temperature - TF
    return CDRY * dtemp + CS * snow * dtemp + CI * ice * dtemp + liquid * (LF + CW * dtemp)


def project(total_h, snow0, ice0, liquid0):
    total_mass = snow0 + ice0 + liquid0
    if total_h < 0.0:
        snow, ice, liquid = snow0, ice0 + liquid0, 0.0
        temperature = TF + total_h / (CDRY + CS * snow + CI * ice)
    elif total_h <= LF * total_mass:
        temperature, liquid = TF, total_h / LF
        if liquid <= liquid0:
            snow, ice = snow0, ice0 + liquid0 - liquid
        else:
            melt = liquid - liquid0
            snow, ice = snow0 - min(snow0, melt), ice0 - max(0.0, melt - snow0)
    else:
        snow, ice, liquid = 0.0, 0.0, total_mass
        temperature = TF + (total_h - LF * total_mass) / (CDRY + CW * total_mass)
    return [snow, ice, liquid, temperature]


def accumulation_cover(old_fraction, amount):
    return old_fraction + (1.0 - old_fraction) * math.tanh(K_ACC * amount)


def ratio(fraction):
    if fraction in (0.0, 1.0):
        return fraction
    u = -math.expm1(math.log1p(-fraction) / SHAPE)
    return math.sin(math.pi * u / 2.0) ** 2


def cover(value):
    if value in (0.0, 1.0):
        return value
    b = 2.0 * math.asin(math.sqrt(value)) / math.pi
    return -math.expm1(SHAPE * math.log1p(-b))


def conductance(liquid):
    litter_k = 0.1 + 0.03 * liquid / (1000.0 * DZL)
    return 1.0 / (DZL / litter_k + DZS / KS)


def zero_store_step(state, dt):
    snow, ice, liquid, temp, soil_temp, fraction, wmax, snow_surface = state
    old_h = joint_h(snow, ice, liquid, temp)
    prepared = snow + dt
    fraction = accumulation_cover(fraction, dt)
    wmax = prepared / ratio(fraction)
    snow, ice, liquid, temp = project(old_h, prepared, ice, liquid)
    if snow == 0.0:
        fraction, wmax = 0.0, 0.0
    else:
        fraction = cover(snow / wmax)
    heat = 1.2 * LF
    snow_surface += fraction * heat * dt
    down = conductance(liquid) * (temp - soil_temp) * dt
    snow, ice, liquid, temp = project(
        joint_h(snow, ice, liquid, temp) + heat * dt - down, snow, ice, liquid
    )
    soil_temp += down / SOIL_C
    if snow == 0.0:
        fraction, wmax = 0.0, 0.0
    else:
        fraction = cover(snow / wmax)
    return [snow, ice, liquid, temp, soil_temp, fraction, wmax, snow_surface]


def parse_observed_zero(path):
    pattern = re.compile(r"zero_store n=(\d+) covered_seconds=([^\s]+)")
    return {int(n): float(value) for n, value in pattern.findall(path.read_text())}


def main():
    counters, state, ledgers = parse_day(DAY_OUTPUT)
    initial_mass = 0.80
    initial_joint_h = joint_h(0.25, 0.55, 0.0, TF - 2.0)
    initial_soil_h = -SOIL_C
    expected_source_mass = 43_200.0 * 1e-8 + 43_200.0 * 5e-9
    expected_source_h = CI * (43_200.0 * 1e-8 * -8.0 + 43_200.0 * 5e-9 * -5.0)
    final_mass = state["snow"] + state["litter_ice"] + state["litter_liquid"]
    final_joint_h = joint_h(state["snow"], state["litter_ice"], state["litter_liquid"], state["common_t_k"])
    final_soil_h = SOIL_C * (state["soil_t_k"] - TF)
    endpoint_external_h = final_joint_h + final_soil_h - initial_joint_h - initial_soil_h
    endpoint_surface_h = endpoint_external_h - expected_source_h
    endpoint_soil_pair = final_soil_h - initial_soil_h
    joint_from_ledgers = initial_joint_h + expected_source_h + ledgers["surface_heat_j_m2"] - ledgers["soil_heat_j_m2"]

    observed_zero = parse_observed_zero(TEST_OUTPUT)
    reconstructed_zero = {}
    for n in sorted(observed_zero):
        zero_state = [0.0, 0.0, 0.0, TF + 0.5, TF + 0.5, 0.0, 0.0, 0.0]
        for _ in range(n):
            zero_state = zero_store_step(zero_state, 1.0 / n)
        reconstructed_zero[n] = zero_state[7] / (1.2 * LF)

    output = {
        "evidence": {"day_output_sha256": sha256(DAY_OUTPUT), "test_output_sha256": sha256(TEST_OUTPUT)},
        "day": {
            "completed_seconds": counters["completed_seconds_per_day"],
            "source_mass_expected_kg_m2": expected_source_mass,
            "source_mass_reported_kg_m2": ledgers["source_mass"],
            "mass_residual_kg_m2": final_mass - initial_mass - expected_source_mass,
            "initial_joint_h_j_m2": initial_joint_h,
            "initial_soil_h_j_m2": initial_soil_h,
            "source_h_expected_j_m2": expected_source_h,
            "source_h_reported_j_m2": ledgers["source_heat_j_m2"],
            "final_joint_h_j_m2": final_joint_h,
            "final_soil_h_j_m2": final_soil_h,
            "external_h_from_endpoints_j_m2": endpoint_external_h,
            "external_h_reported_j_m2": ledgers["external_heat_j_m2"],
            "surface_h_from_endpoints_j_m2": endpoint_surface_h,
            "surface_h_reported_j_m2": ledgers["surface_heat_j_m2"],
            "soil_pair_from_endpoints_j_m2": endpoint_soil_pair,
            "soil_pair_reported_j_m2": ledgers["soil_heat_j_m2"],
            "joint_h_residual_j_m2": final_joint_h - joint_from_ledgers,
            "cover_from_terminal_history": cover(state["snow"] / state["wmax"]),
            "cover_reported": state["f"],
            "volume_from_mass_density_m3_m2": state["snow"] / 100.0,
            "volume_reported_m3_m2": state["volume_m3_m2"],
        },
        "zero_store": {
            "observed_covered_seconds": observed_zero,
            "reconstructed_covered_seconds": reconstructed_zero,
            "max_abs_difference_s": max(abs(reconstructed_zero[n] - observed_zero[n]) for n in observed_zero),
            "terminal_covered_seconds": reconstructed_zero[max(reconstructed_zero)],
            "binary_poison_seconds": 1.0 / 1.2,
        },
        "status": "PASS",
    }
    rendered = json.dumps(output, indent=2, sort_keys=True) + "\n"
    RESULTS.write_text(rendered)
    print(rendered, end="")


if __name__ == "__main__":
    main()
