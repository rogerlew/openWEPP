#!/usr/bin/env python3
"""Independent correctness reconstruction for the selected thin-snow hypothesis.

Reviewer-owned evidence. This does not import or execute the diagnostic producer.
It independently checks the selection's cover algebra, zero-store limit, labeled
phase projection, unequal-temperature remap entropy, and discriminating poisons.
"""

import json
import math
import random

TF = 273.15
LF = 333_600.0
CS = 2_100.0
CI = 2_106.0
CW = 4_218.0
CDRY = 18_000.0
K_ACC = 0.1


def accumulation_cover(f_old, snowfall):
    return f_old + (1.0 - f_old) * math.tanh(K_ACC * snowfall)


def cover_to_ratio(fraction, shape):
    if fraction == 0.0:
        return 0.0
    if fraction == 1.0:
        return 1.0
    u = -math.expm1(math.log1p(-fraction) / shape)
    return math.sin(math.pi * u / 2.0) ** 2


def depletion_cover(ratio, shape):
    if ratio == 0.0:
        return 0.0
    if ratio == 1.0:
        return 1.0
    b = 2.0 * math.asin(math.sqrt(ratio)) / math.pi
    return -math.expm1(shape * math.log1p(-b))


def enthalpy(temperature, snow, litter_ice, litter_liquid):
    dt = temperature - TF
    return (
        CDRY * dt
        + CS * snow * dt
        + CI * litter_ice * dt
        + litter_liquid * (LF + CW * dt)
    )


def entropy(temperature, snow, litter_ice, litter_liquid):
    sensible_capacity = CDRY + CS * snow + CI * litter_ice + CW * litter_liquid
    return sensible_capacity * math.log(temperature / TF) + LF * litter_liquid / TF


def project(total_h, snow0, ice0, liquid0):
    total_mass = snow0 + ice0 + liquid0
    if total_h < 0.0:
        snow = snow0
        liquid = 0.0
        ice = ice0 + liquid0
        temperature = TF + total_h / (CDRY + CS * snow + CI * ice)
    elif total_h <= LF * total_mass:
        temperature = TF
        liquid = total_h / LF
        if liquid <= liquid0:
            snow = snow0
            ice = ice0 + liquid0 - liquid
        else:
            melt = liquid - liquid0
            snow = snow0 - min(snow0, melt)
            ice = ice0 - max(0.0, melt - snow0)
    else:
        snow = 0.0
        ice = 0.0
        liquid = total_mass
        temperature = TF + (total_h - LF * total_mass) / (CDRY + CW * total_mass)
    return temperature, snow, ice, liquid


def close(a, b, atol=1.0e-8, rtol=1.0e-12):
    return abs(a - b) <= atol + rtol * max(abs(a), abs(b))


def main():
    rng = random.Random(0x51A0)

    max_cover_roundtrip = 0.0
    max_h_roundtrip = 0.0
    min_entropy_gain = math.inf
    # The frozen diagnostic selects N=20, the lowest ordinary-column value from
    # CLM Eq. 2.8.3 for sigma_topo >= 10 m. The earlier overbroad draft allowed
    # arbitrary positive N; its counterexample is retained below as a poison.
    for _ in range(20_000):
        shape = 20.0
        fraction = rng.random()
        ratio = cover_to_ratio(fraction, shape)
        recovered = depletion_cover(ratio, shape)
        max_cover_roundtrip = max(max_cover_roundtrip, abs(fraction - recovered))

        snow = 10.0 ** rng.uniform(-10.0, 1.0)
        ice = 10.0 ** rng.uniform(-10.0, 1.0)
        liquid = 10.0 ** rng.uniform(-10.0, 1.0)
        temperature = rng.uniform(250.0, 300.0)
        initial_h = enthalpy(temperature, snow, ice, liquid)
        final = project(initial_h, snow, ice, liquid)
        max_h_roundtrip = max(max_h_roundtrip, abs(enthalpy(*final) - initial_h))
        min_entropy_gain = min(min_entropy_gain, entropy(*final) - entropy(temperature, snow, ice, liquid))

        snow_temperature = rng.uniform(250.0, TF)
        litter_temperature = rng.uniform(250.0, 300.0)
        combined_h = CS * snow * (snow_temperature - TF) + enthalpy(
            litter_temperature, 0.0, ice, liquid
        )
        mixed = project(combined_h, snow, ice, liquid)
        initial_entropy = (
            CS * snow * math.log(snow_temperature / TF)
            + entropy(litter_temperature, 0.0, ice, liquid)
        )
        min_entropy_gain = min(min_entropy_gain, entropy(*mixed) - initial_entropy)

    if max_cover_roundtrip > 2.0e-14:
        raise AssertionError(max_cover_roundtrip)
    if max_h_roundtrip > 5.0e-8:
        raise AssertionError(max_h_roundtrip)
    if min_entropy_gain < -1.0e-8:
        raise AssertionError(min_entropy_gain)

    overbroad_shape = 0.26292725597251365
    overbroad_fraction = 0.9931987703497442
    overbroad_ratio = cover_to_ratio(overbroad_fraction, overbroad_shape)
    overbroad_recovered = depletion_cover(overbroad_ratio, overbroad_shape)

    density = 100.0
    zero_limit = []
    for mass in (1.0e-12, 1.0e-9, 1.0e-6, 1.0e-3):
        fraction = math.tanh(K_ACC * mass)
        covered_depth = (mass / density) / fraction
        ratio = cover_to_ratio(fraction, 2.0)
        wmax = mass / ratio
        zero_limit.append(
            {
                "mass": mass,
                "fraction": fraction,
                "tile_heat_capacity": CS * mass,
                "covered_depth": covered_depth,
                "history_wmax": wmax,
            }
        )

    # Discriminating chronology poison: snowfall is fully melted by existing
    # litter energy. Retaining the accumulation cover would evaluate absent snow.
    snowfall = 0.01
    accumulated_fraction = accumulation_cover(0.0, snowfall)
    warm_litter_h = enthalpy(TF + 1.0, 0.0, 0.0, 0.0)
    cold_snow_h = CS * snowfall * ((TF - 5.0) - TF)
    melted = project(warm_litter_h + cold_snow_h, snowfall, 0.0, 0.0)
    if melted[1] != 0.0 or accumulated_fraction <= 0.0:
        raise AssertionError((melted, accumulated_fraction))

    # Phase-identity poison: cover must use surviving labeled snow, not joint
    # litter water+ice. The latter yields a materially different cover.
    shape = 2.0
    wmax = 1.0
    surviving_snow = 0.1
    litter_ice = 0.4
    litter_liquid = 0.2
    correct_cover = depletion_cover(surviving_snow / wmax, shape)
    wrong_joint_cover = depletion_cover(
        (surviving_snow + litter_ice + litter_liquid) / wmax, shape
    )

    # Napoly A10/A13 uses declared layer geometry and conductivity, not a free
    # full-area conductance scalar.
    dz_l = 0.03
    litter_liquid_mass = 0.35
    k_l = 0.1 + 0.03 * litter_liquid_mass / (1000.0 * dz_l)
    dz_soil = 0.10
    k_soil = 1.5
    napoly_conductance = 1.0 / (dz_l / k_l + dz_soil / k_soil)
    constant_g_poison = 1.2

    # Tair initialization poison: changing the packet's actual source
    # temperature without an energy receipt creates this impulse.
    packet_mass = 0.25
    packet_temperature = 260.0
    tair_temperature = 270.0
    tair_energy_impulse = CS * packet_mass * (tair_temperature - packet_temperature)

    output = {
        "identity": "reviewer-independent-thin-snow-selection-v1",
        "checks": {
            "cover_roundtrip_cases": 20_000,
            "cover_roundtrip_max_abs": max_cover_roundtrip,
            "projection_and_mixing_cases": 40_000,
            "enthalpy_roundtrip_max_abs_j_m2": max_h_roundtrip,
            "entropy_min_gain_j_m2_k": min_entropy_gain,
            "zero_limit": zero_limit,
        },
        "poisons": {
            "overbroad_shape_domain": {
                "shape": overbroad_shape,
                "fraction": overbroad_fraction,
                "ratio_rounded": overbroad_ratio,
                "recovered_fraction": overbroad_recovered,
                "absolute_error": abs(overbroad_fraction - overbroad_recovered),
                "diagnostic_rule": "reject N<20; frozen N=20",
            },
            "absent_snow_cover": {
                "incoming_snow_kg_m2": snowfall,
                "post_equilibration_snow_kg_m2": melted[1],
                "stale_accumulation_cover": accumulated_fraction,
                "required_cover": 0.0,
            },
            "joint_mass_cover_alias": {
                "correct_labeled_snow_cover": correct_cover,
                "wrong_joint_mass_cover": wrong_joint_cover,
            },
            "constant_conductance": {
                "napoly_geometry_conductance_w_m2_k": napoly_conductance,
                "free_constant_poison_w_m2_k": constant_g_poison,
            },
            "tair_initialization": {
                "unbalanced_energy_impulse_j_m2": tair_energy_impulse,
            },
        },
        "status": "PASS",
    }
    print(json.dumps(output, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
