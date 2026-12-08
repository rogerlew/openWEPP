#!/usr/bin/env python3
"""Independent numeric reconstruction for the 2026-12-08 authority review.

This is reviewer evidence, not production code or a prospective scientific
implementation.  It deliberately uses only the Python standard library and
does not import author helpers.  Correct identities are reconstructed from the
reviewed equations; named poison variants must remain observably different.
"""

from __future__ import annotations

import json
import math


TF = 273.15
LF = 333_600.0
CI = 2_106.0
CW = 4_218.0
CPV = 1_846.0
LV0 = 2.501e6
SIGMA = 5.670374419e-8


def h_ice(temperature_k: float) -> float:
    return CI * (temperature_k - TF)


def h_liquid(temperature_k: float) -> float:
    return LF + CW * (temperature_k - TF)


def h_vapor(temperature_k: float) -> float:
    return LF + LV0 + CPV * (temperature_k - TF)


def invert_wet_store(total_mass: float, total_enthalpy: float) -> tuple[float, float, float]:
    if total_enthalpy < 0.0:
        return total_mass, 0.0, TF + total_enthalpy / (CI * total_mass)
    if total_enthalpy <= LF * total_mass:
        liquid = total_enthalpy / LF
        return total_mass - liquid, liquid, TF
    return 0.0, total_mass, TF + (total_enthalpy - LF * total_mass) / (CW * total_mass)


def reconstruct_phase_store() -> dict[str, float | int | list[list[float]]]:
    maximum_residual = 0.0
    for case in range(1001):
        total_mass = 0.01 + 2.0 * case / 1000.0
        branch = case % 3
        if branch == 0:
            temperature = 250.0 + 23.15 * case / 1000.0
            liquid = 0.0
        elif branch == 1:
            temperature = TF
            liquid = total_mass * case / 1000.0
        else:
            temperature = TF + 46.85 * case / 1000.0
            liquid = total_mass
        ice = total_mass - liquid
        enthalpy = ice * h_ice(temperature) + liquid * h_liquid(temperature)
        rebuilt_ice, rebuilt_liquid, rebuilt_temperature = invert_wet_store(total_mass, enthalpy)
        rebuilt_enthalpy = (
            rebuilt_ice * h_ice(rebuilt_temperature)
            + rebuilt_liquid * h_liquid(rebuilt_temperature)
        )
        maximum_residual = max(
            maximum_residual,
            abs(enthalpy - rebuilt_enthalpy),
            abs(total_mass - rebuilt_ice - rebuilt_liquid),
        )
    assert maximum_residual < 2.0e-9
    boundaries = [invert_wet_store(1.0, value) for value in (-1.0e-9, 0.0, LF, LF + 1.0e-9)]
    return {
        "cases": 1001,
        "maximum_mass_or_enthalpy_abs_residual": maximum_residual,
        "boundary_states_ice_liquid_temperature": [list(value) for value in boundaries],
    }


def invert_litter_store(
    total_mass: float, total_enthalpy: float, dry_heat_capacity: float
) -> tuple[float, float, float]:
    if total_enthalpy < 0.0:
        return total_mass, 0.0, TF + total_enthalpy / (dry_heat_capacity + CI * total_mass)
    if total_enthalpy <= LF * total_mass:
        liquid = total_enthalpy / LF
        return total_mass - liquid, liquid, TF
    return (
        0.0,
        total_mass,
        TF + (total_enthalpy - LF * total_mass) / (dry_heat_capacity + CW * total_mass),
    )


def litter_enthalpy(
    ice: float, liquid: float, temperature_k: float, dry_heat_capacity: float
) -> float:
    return (
        dry_heat_capacity * (temperature_k - TF)
        + ice * h_ice(temperature_k)
        + liquid * h_liquid(temperature_k)
    )


def reconstruct_litter_store() -> dict[str, float | int]:
    dry_heat_capacity = 36_000.0
    maximum_residual = 0.0
    for case in range(1001):
        total_mass = 0.001 + 0.3 * case / 1000.0
        branch = case % 3
        if branch == 0:
            temperature = 250.0 + 23.15 * case / 1000.0
            liquid = 0.0
        elif branch == 1:
            temperature = TF
            liquid = total_mass * case / 1000.0
        else:
            temperature = TF + 30.0 * case / 1000.0
            liquid = total_mass
        ice = total_mass - liquid
        enthalpy = litter_enthalpy(ice, liquid, temperature, dry_heat_capacity)
        rebuilt_ice, rebuilt_liquid, rebuilt_temperature = invert_litter_store(
            total_mass, enthalpy, dry_heat_capacity
        )
        rebuilt_enthalpy = litter_enthalpy(
            rebuilt_ice, rebuilt_liquid, rebuilt_temperature, dry_heat_capacity
        )
        maximum_residual = max(
            maximum_residual,
            abs(enthalpy - rebuilt_enthalpy),
            abs(total_mass - rebuilt_ice - rebuilt_liquid),
        )
    assert maximum_residual < 2.0e-9
    return {
        "cases": 1001,
        "dry_heat_capacity_j_m2_k": dry_heat_capacity,
        "maximum_mass_or_enthalpy_abs_residual": maximum_residual,
    }


def reconstruct_global_sunlit_path() -> dict[str, float]:
    extinction = 0.6
    upper_pai = 2.0
    upper_leaf_fraction = 0.5
    lower_leaf_pai = 1.0
    upper = upper_leaf_fraction * (-math.expm1(-extinction * upper_pai)) / extinction
    lower_global = (
        math.exp(-extinction * upper_pai)
        * (-math.expm1(-extinction * lower_leaf_pai))
        / extinction
    )
    poison_local_restart = -math.expm1(-extinction * lower_leaf_pai) / extinction
    poison_difference = poison_local_restart - lower_global
    assert poison_difference > 0.5
    return {
        "upper_global_sunlit_area": upper,
        "lower_global_sunlit_area": lower_global,
        "poison_lower_local_restart_area": poison_local_restart,
        "poison_minus_correct": poison_difference,
    }


class GrayLongwaveLayer:
    def __init__(self, emissivity: float, chi: float, temperature_k: float) -> None:
        self.emissivity = emissivity
        omega = 1.0 - emissivity
        a_chi = ((1.0 + chi) / 2.0) ** 2
        self.c = 0.5 * omega * (1.0 + a_chi)
        self.b = 1.0 - omega + self.c
        self.source = emissivity * SIGMA * temperature_k**4
        self.blackbody = SIGMA * temperature_k**4


def longwave_derivative(
    state: tuple[float, float, float], layer: GrayLongwaveLayer, mubar: float
) -> tuple[float, float, float]:
    upward, downward, _receipt = state
    return (
        (layer.b * upward - layer.c * downward - layer.source) / mubar,
        (layer.source + layer.c * upward - layer.b * downward) / mubar,
        layer.emissivity * (downward + upward - 2.0 * layer.blackbody) / mubar,
    )


def rk4_segment(
    initial: tuple[float, float, float],
    layer: GrayLongwaveLayer,
    mubar: float,
    thickness: float,
    steps: int,
) -> tuple[float, float, float]:
    state = initial
    step = thickness / steps

    def add(
        value: tuple[float, float, float],
        derivative: tuple[float, float, float],
        factor: float,
    ) -> tuple[float, float, float]:
        return tuple(value[index] + factor * derivative[index] for index in range(3))  # type: ignore[return-value]

    for _ in range(steps):
        k1 = longwave_derivative(state, layer, mubar)
        k2 = longwave_derivative(add(state, k1, step / 2.0), layer, mubar)
        k3 = longwave_derivative(add(state, k2, step / 2.0), layer, mubar)
        k4 = longwave_derivative(add(state, k3, step), layer, mubar)
        state = tuple(
            state[index]
            + step * (k1[index] + 2.0 * k2[index] + 2.0 * k3[index] + k4[index]) / 6.0
            for index in range(3)
        )  # type: ignore[assignment]
    return state


def shoot_gray_bvp(
    layer: GrayLongwaveLayer,
    thickness: float,
    steps: int,
    downward_top: float,
    ground_emissivity: float,
    ground_temperature_k: float,
    mubar: float,
) -> tuple[float, tuple[float, float, float]]:
    def propagate(upward_top: float) -> tuple[float, float, float]:
        return rk4_segment((upward_top, downward_top, 0.0), layer, mubar, thickness, steps)

    def bottom_residual(upward_top: float) -> float:
        upward_bottom, downward_bottom, _receipt = propagate(upward_top)
        required_upward = (
            ground_emissivity * SIGMA * ground_temperature_k**4
            + (1.0 - ground_emissivity) * downward_bottom
        )
        return upward_bottom - required_upward

    residual_zero = bottom_residual(0.0)
    residual_one = bottom_residual(1.0)
    upward_top = -residual_zero / (residual_one - residual_zero)
    return upward_top, propagate(upward_top)


def reconstruct_gray_longwave() -> dict[str, float | list[list[float]]]:
    mubar = 0.5
    layer = GrayLongwaveLayer(emissivity=0.82, chi=0.2, temperature_k=281.0)
    thickness = 2.3
    steps = 30_000
    downward_top = SIGMA * 268.0**4
    ground_emissivity = 0.94
    ground_temperature = 276.0
    upward_top, bottom = shoot_gray_bvp(
        layer,
        thickness,
        steps,
        downward_top,
        ground_emissivity,
        ground_temperature,
        mubar,
    )
    upward_bottom, downward_bottom, receipt = bottom
    boundary_flux_difference = (downward_top - upward_top) - (downward_bottom - upward_bottom)
    closure_residual = receipt - boundary_flux_difference
    assert abs(closure_residual) < 2.0e-8

    # The exact same continuous layer split into three numerical segments must
    # preserve the state; this checks interface propagation rather than a new BVP.
    segmented = (upward_top, downward_top, 0.0)
    checkpoints: list[list[float]] = []
    for _ in range(3):
        segmented = rk4_segment(segmented, layer, mubar, thickness / 3.0, steps // 3)
        checkpoints.append([segmented[0], segmented[1]])
    subdivision_max_abs = max(abs(segmented[index] - bottom[index]) for index in range(3))
    assert subdivision_max_abs < 1.0e-8

    # Poison: terminate the upper third at a ground boundary instead of passing
    # continuous U/D fluxes into the remaining strata.
    poison_upward_top, _poison_bottom = shoot_gray_bvp(
        layer,
        thickness / 3.0,
        steps // 3,
        downward_top,
        ground_emissivity,
        ground_temperature,
        mubar,
    )
    pseudo_ground_top_flux_difference = abs(poison_upward_top - upward_top)
    assert pseudo_ground_top_flux_difference > 1.0

    # Poison: reversing the component-receipt sign violates the boundary identity.
    wrong_receipt_sign_residual = -receipt - boundary_flux_difference
    assert abs(wrong_receipt_sign_residual) > 100.0

    blackbody = SIGMA * 280.0**4
    isothermal_layer = GrayLongwaveLayer(emissivity=1.0, chi=0.2, temperature_k=280.0)
    isothermal_derivative = longwave_derivative(
        (blackbody, blackbody, 0.0), isothermal_layer, mubar
    )
    isothermal_max_abs_derivative = max(abs(value) for value in isothermal_derivative)
    assert isothermal_max_abs_derivative < 1.0e-12

    return {
        "component_receipt_w_m2": receipt,
        "boundary_flux_difference_w_m2": boundary_flux_difference,
        "closure_residual_w_m2": closure_residual,
        "subdivision_max_abs_state_difference": subdivision_max_abs,
        "continuous_interface_up_down_checkpoints": checkpoints,
        "isothermal_blackbody_max_abs_derivative": isothermal_max_abs_derivative,
        "poison_pseudoground_top_upward_flux_difference_w_m2": pseudo_ground_top_flux_difference,
        "poison_wrong_receipt_sign_residual_w_m2": wrong_receipt_sign_residual,
    }


def reconstruct_common_air_reference() -> dict[str, float | list[float]]:
    component_vapor_fluxes = [0.0012, -0.0003, 0.0008]
    atmospheric_vapor_flux = sum(component_vapor_fluxes)
    reference_shift = LF
    shift_residual = reference_shift * (sum(component_vapor_fluxes) - atmospheric_vapor_flux)
    assert shift_residual == 0.0
    return {
        "component_vapor_fluxes": component_vapor_fluxes,
        "atmospheric_vapor_flux": atmospheric_vapor_flux,
        "enthalpy_reference_shift_j_kg": reference_shift,
        "energy_residual_after_common_shift": shift_residual,
    }


def reconstruct_conduction_and_enthalpy_poisons() -> dict[str, float]:
    litter_temperature = 278.0
    soil_temperature = 273.0
    litter_thickness = 0.03
    litter_liquid = 0.8
    water_density = 1000.0
    litter_conductivity = 0.1 + 0.03 * litter_liquid / (water_density * litter_thickness)
    soil_thickness = 0.1
    soil_conductivity = 1.2
    interval_seconds = 60.0
    litter_to_soil = (litter_temperature - soil_temperature) / (
        litter_thickness / litter_conductivity + soil_thickness / soil_conductivity
    )
    paired_internal_energy = -litter_to_soil * interval_seconds + litter_to_soil * interval_seconds
    assert paired_internal_energy == 0.0

    liquid_mass = 1.0
    correct_liquid_receipt = liquid_mass * h_liquid(TF)
    poison_duplicate_lf = correct_liquid_receipt + liquid_mass * LF
    duplicate_lf_difference = poison_duplicate_lf - correct_liquid_receipt
    assert duplicate_lf_difference == LF

    vapor_mass = 0.002
    donor_temperature = 280.0
    wrong_receiver_temperature = 270.0
    correct_vapor_receipt = vapor_mass * h_vapor(donor_temperature)
    poison_recomputed_vapor_receipt = vapor_mass * h_vapor(wrong_receiver_temperature)
    vapor_temperature_alias_difference = poison_recomputed_vapor_receipt - correct_vapor_receipt
    expected_temperature_alias_magnitude = vapor_mass * CPV * 10.0
    assert abs(abs(vapor_temperature_alias_difference) - expected_temperature_alias_magnitude) < 1.0e-12

    return {
        "litter_to_soil_w_m2": litter_to_soil,
        "paired_internal_energy_residual_j_m2": paired_internal_energy,
        "liquid_at_tf_receipt_j_m2": correct_liquid_receipt,
        "poison_duplicate_lf_receipt_j_m2": poison_duplicate_lf,
        "poison_duplicate_lf_difference_j_m2": duplicate_lf_difference,
        "vapor_donor_enthalpy_receipt_j_m2": correct_vapor_receipt,
        "poison_receiver_temperature_recomputed_vapor_j_m2": poison_recomputed_vapor_receipt,
        "poison_vapor_temperature_alias_difference_j_m2": vapor_temperature_alias_difference,
        "expected_vapor_temperature_alias_magnitude_j_m2": expected_temperature_alias_magnitude,
    }


def main() -> None:
    results = {
        "artifact_role": "independent reviewer calculation; not production implementation",
        "caloric_store": reconstruct_phase_store(),
        "litter_store": reconstruct_litter_store(),
        "global_sunlit_path": reconstruct_global_sunlit_path(),
        "gray_longwave": reconstruct_gray_longwave(),
        "common_air_reference": reconstruct_common_air_reference(),
        "conduction_and_enthalpy_poisons": reconstruct_conduction_and_enthalpy_poisons(),
        "status": "PASS",
    }
    print(json.dumps(results, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
