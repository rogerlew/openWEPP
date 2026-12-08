#!/usr/bin/env python3
"""Independent receiver/precipitation reconstruction for correctness review.

Reviewer-owned evidence only.  This uses no author checker or production helper.
It reconstructs equations selected by the joint authority packet and emits
discriminating numeric cases; it does not implement or activate a model.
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
CP_STAGE3_ICE = 2_100.0
RHO_WATER = 1_000.0
RHO_ICE = 917.0
K_WATER = 0.57
K_ICE = 2.29
GRAVITY = 9.80616


class DomainError(ValueError):
    pass


def finite(value: float, name: str) -> float:
    if not math.isfinite(value):
        raise DomainError(f"{name} must be finite")
    return value


def h_ice(temperature_k: float) -> float:
    return CI * (temperature_k - TF)


def h_liquid(temperature_k: float) -> float:
    return LF + CW * (temperature_k - TF)


def h_vapor(temperature_k: float) -> float:
    return LF + LV0 + CPV * (temperature_k - TF)


def validate_soil_inputs(
    mass: float,
    thickness: float,
    porosity: float,
    solid_heat_capacity: float,
    saturated_suction_magnitude: float,
    exponent_b: float,
) -> None:
    for value, name in (
        (mass, "mass"),
        (thickness, "thickness"),
        (porosity, "porosity"),
        (solid_heat_capacity, "solid_heat_capacity"),
        (saturated_suction_magnitude, "saturated_suction_magnitude"),
        (exponent_b, "exponent_b"),
    ):
        finite(value, name)
    if mass < 0.0:
        raise DomainError("mass must be nonnegative")
    if thickness <= 0.0 or not 0.0 < porosity < 1.0:
        raise DomainError("invalid soil geometry")
    if solid_heat_capacity <= 0.0 or saturated_suction_magnitude <= 0.0 or exponent_b <= 0.0:
        raise DomainError("invalid soil constitutive input")


def soil_partition(
    temperature_k: float,
    mass: float,
    thickness: float,
    porosity: float,
    saturated_suction_magnitude: float,
    exponent_b: float,
) -> tuple[float, float]:
    finite(temperature_k, "temperature")
    if not 250.0 <= temperature_k <= 320.0:
        raise DomainError("temperature outside native domain")
    if temperature_k >= TF or mass == 0.0:
        return mass, 0.0
    x_value = LF * (TF - temperature_k) / (
        GRAVITY * temperature_k * saturated_suction_magnitude
    )
    if not x_value > 0.0:
        raise DomainError("invalid freezing-depression operand")
    log_capacity = math.log(RHO_WATER * thickness * porosity) - math.log(x_value) / exponent_b
    liquid = mass if math.log(mass) <= log_capacity else math.exp(log_capacity)
    return liquid, mass - liquid


def saturation_ratio(liquid: float, ice: float, thickness: float, porosity: float) -> float:
    theta_water = liquid / (RHO_WATER * thickness)
    theta_ice = ice / (RHO_ICE * thickness)
    ratio = (theta_water + theta_ice) / porosity
    if not 0.0 <= ratio <= 1.0:
        raise DomainError("Sr outside fixed-grid/no-heave domain")
    return ratio


def soil_enthalpy(
    temperature_k: float,
    mass: float,
    thickness: float,
    porosity: float,
    solid_heat_capacity: float,
    saturated_suction_magnitude: float,
    exponent_b: float,
) -> tuple[float, float, float, float]:
    validate_soil_inputs(
        mass,
        thickness,
        porosity,
        solid_heat_capacity,
        saturated_suction_magnitude,
        exponent_b,
    )
    liquid, ice = soil_partition(
        temperature_k,
        mass,
        thickness,
        porosity,
        saturated_suction_magnitude,
        exponent_b,
    )
    saturation = saturation_ratio(liquid, ice, thickness, porosity)
    dry_capacity = thickness * (1.0 - porosity) * solid_heat_capacity
    enthalpy = (
        dry_capacity * (temperature_k - TF)
        + ice * CI * (temperature_k - TF)
        + liquid * (LF + CW * (temperature_k - TF))
    )
    return enthalpy, liquid, ice, saturation


def invert_soil_enthalpy(
    target_enthalpy: float,
    mass: float,
    thickness: float,
    porosity: float,
    solid_heat_capacity: float,
    saturated_suction_magnitude: float,
    exponent_b: float,
) -> tuple[float, float, float, float, int, float]:
    finite(target_enthalpy, "target_enthalpy")
    arguments = (
        mass,
        thickness,
        porosity,
        solid_heat_capacity,
        saturated_suction_magnitude,
        exponent_b,
    )
    validate_soil_inputs(*arguments)
    low = 250.0
    high = 320.0
    low_h = soil_enthalpy(low, *arguments)[0]
    high_h = soil_enthalpy(high, *arguments)[0]
    if target_enthalpy < low_h or target_enthalpy > high_h:
        raise DomainError("enthalpy does not bracket a native-domain temperature")
    midpoint = (low + high) / 2.0
    residual = math.inf
    for iteration in range(1, 97):
        midpoint = (low + high) / 2.0
        midpoint_h, liquid, ice, saturation = soil_enthalpy(midpoint, *arguments)
        residual = midpoint_h - target_enthalpy
        terms = (
            thickness * (1.0 - porosity) * solid_heat_capacity * (midpoint - TF),
            ice * CI * (midpoint - TF),
            liquid * (LF + CW * (midpoint - TF)),
        )
        tolerance = max(1.0e-6, 1.0e-12 * sum(abs(value) for value in terms))
        if high - low <= 1.0e-10 and abs(residual) <= tolerance:
            return midpoint, liquid, ice, saturation, iteration, residual
        if residual < 0.0:
            low = midpoint
        else:
            high = midpoint
    raise DomainError("soil enthalpy inversion did not meet both criteria")


def soil_conductivity(
    temperature_k: float,
    liquid: float,
    ice: float,
    thickness: float,
    porosity: float,
    solid_conductivity: float,
    dry_conductivity: float,
) -> tuple[float, float, float]:
    for value, name in (
        (solid_conductivity, "solid_conductivity"),
        (dry_conductivity, "dry_conductivity"),
    ):
        finite(value, name)
        if value <= 0.0:
            raise DomainError(f"{name} must be positive")
    saturation = saturation_ratio(liquid, ice, thickness, porosity)
    if saturation <= 1.0e-7:
        return dry_conductivity, saturation, 0.0
    theta_water = liquid / (RHO_WATER * thickness)
    theta_ice = ice / (RHO_ICE * thickness)
    water_fraction = theta_water / (theta_water + theta_ice)
    saturated_conductivity = (
        solid_conductivity ** (1.0 - porosity)
        * K_WATER ** (porosity * water_fraction)
        * K_ICE ** (porosity * (1.0 - water_fraction))
    )
    kersten = saturation if temperature_k < TF else max(0.0, 1.0 + math.log10(saturation))
    conductivity = dry_conductivity + kersten * (saturated_conductivity - dry_conductivity)
    if not conductivity > 0.0 or not math.isfinite(conductivity):
        raise DomainError("invalid soil conductivity")
    return conductivity, saturation, kersten


def conduction_bound(capacities: list[float], interface_conductances: list[float]) -> float:
    if len(interface_conductances) != len(capacities) - 1:
        raise DomainError("conduction topology mismatch")
    candidates: list[float] = []
    for index, capacity in enumerate(capacities):
        finite(capacity, "dry_capacity")
        if capacity <= 0.0:
            raise DomainError("dry capacity must be positive")
        incident = 0.0
        if index > 0:
            incident += interface_conductances[index - 1]
        if index < len(interface_conductances):
            incident += interface_conductances[index]
        if incident > 0.0:
            candidates.append(0.5 * capacity / incident)
    if not candidates:
        return math.inf
    return min(candidates)


def precipitation_packet(
    start_s: float,
    end_s: float,
    rain_rate: float,
    snow_rate: float,
    rain_temperature: float | None,
    snow_temperature: float | None,
    fresh_snow_density: float,
) -> dict[str, float]:
    for value, name in (
        (start_s, "start_s"),
        (end_s, "end_s"),
        (rain_rate, "rain_rate"),
        (snow_rate, "snow_rate"),
        (fresh_snow_density, "fresh_snow_density"),
    ):
        finite(value, name)
    if start_s < 0.0 or end_s <= start_s:
        raise DomainError("invalid precipitation interval")
    if rain_rate < 0.0 or snow_rate < 0.0 or fresh_snow_density <= 0.0:
        raise DomainError("invalid precipitation rate/density")
    if rain_rate > 0.0:
        if rain_temperature is None or not TF <= finite(rain_temperature, "rain_temperature") <= 320.0:
            raise DomainError("invalid positive-rain temperature")
    if snow_rate > 0.0:
        if snow_temperature is None or not 250.0 <= finite(snow_temperature, "snow_temperature") <= TF:
            raise DomainError("invalid positive-snow temperature")
    duration = end_s - start_s
    rain_mass = rain_rate * duration
    snow_mass = snow_rate * duration
    rain_enthalpy = 0.0 if rain_mass == 0.0 else rain_mass * h_liquid(rain_temperature)  # type: ignore[arg-type]
    snow_enthalpy = 0.0 if snow_mass == 0.0 else snow_mass * h_ice(snow_temperature)  # type: ignore[arg-type]
    return {
        "duration_s": duration,
        "rain_mass": rain_mass,
        "snow_mass": snow_mass,
        "rain_enthalpy": rain_enthalpy,
        "snow_enthalpy": snow_enthalpy,
        "total_mass": rain_mass + snow_mass,
        "total_enthalpy": rain_enthalpy + snow_enthalpy,
    }


def murphy_koop_ice_pressure(temperature_k: float) -> float:
    return math.exp(
        9.550426
        - 5723.265 / temperature_k
        + 3.53068 * math.log(temperature_k)
        - 0.00728332 * temperature_k
    )


def qsat(vapor_pressure: float, air_pressure: float) -> float:
    if not 0.0 <= vapor_pressure < air_pressure:
        raise DomainError("invalid saturation/pressure domain")
    return 0.622 * vapor_pressure / (air_pressure - 0.378 * vapor_pressure)


def expect_domain_error(callable_case) -> bool:  # type: ignore[no-untyped-def]
    try:
        callable_case()
    except DomainError:
        return True
    return False


def reconstruct_soil() -> dict[str, object]:
    parameters = {
        "thickness": 0.1,
        "porosity": 0.45,
        "solid_heat_capacity": 2.0e6,
        "saturated_suction_magnitude": 0.15,
        "exponent_b": 4.0,
    }
    mass = 20.0
    values: list[float] = []
    for index in range(7001):
        temperature = 250.0 + 70.0 * index / 7000.0
        values.append(soil_enthalpy(temperature, mass, *parameters.values())[0])
    minimum_increment = min(values[index + 1] - values[index] for index in range(len(values) - 1))
    assert minimum_increment > 0.0

    start_enthalpy = soil_enthalpy(TF, mass, *parameters.values())[0]
    received_mass = 1.0
    received_enthalpy = LF * received_mass
    inversion = invert_soil_enthalpy(
        start_enthalpy + received_enthalpy,
        mass + received_mass,
        *parameters.values(),
    )
    assert abs(inversion[0] - TF) < 1.0e-10
    assert abs(inversion[1] - (mass + received_mass)) < 1.0e-9
    assert inversion[2] == 0.0

    cold = soil_enthalpy(260.0, mass, *parameters.values())
    cold_inversion = invert_soil_enthalpy(cold[0], mass, *parameters.values())
    assert abs(cold_inversion[0] - 260.0) < 1.0e-9

    conductivity = soil_conductivity(
        260.0,
        cold[1],
        cold[2],
        parameters["thickness"],
        parameters["porosity"],
        solid_conductivity=2.5,
        dry_conductivity=0.25,
    )
    dry_conductivity = soil_conductivity(
        TF,
        0.0,
        0.0,
        parameters["thickness"],
        parameters["porosity"],
        solid_conductivity=2.5,
        dry_conductivity=0.25,
    )
    assert dry_conductivity == (0.25, 0.0, 0.0)

    no_heave_rejected = expect_domain_error(
        lambda: saturation_ratio(0.0, 50.0, parameters["thickness"], parameters["porosity"])
    )
    assert no_heave_rejected

    invalid_cases = [
        lambda: soil_enthalpy(TF, -1.0, *parameters.values()),
        lambda: soil_enthalpy(TF, mass, 0.0, 0.45, 2.0e6, 0.15, 4.0),
        lambda: soil_enthalpy(TF, mass, 0.1, 0.0, 2.0e6, 0.15, 4.0),
        lambda: soil_enthalpy(TF, mass, 0.1, 1.0, 2.0e6, 0.15, 4.0),
        lambda: soil_enthalpy(TF, mass, 0.1, 0.45, 0.0, 0.15, 4.0),
        lambda: soil_enthalpy(TF, mass, 0.1, 0.45, 2.0e6, 0.0, 4.0),
        lambda: soil_enthalpy(TF, mass, 0.1, 0.45, 2.0e6, 0.15, 0.0),
        lambda: soil_enthalpy(math.nan, mass, *parameters.values()),
        lambda: soil_conductivity(260.0, cold[1], cold[2], 0.1, 0.45, 0.0, 0.25),
    ]
    rejected = sum(expect_domain_error(case) for case in invalid_cases)
    assert rejected == len(invalid_cases)

    capacities = [36_000.0, 110_000.0, 120_000.0]
    interface_conductances = [2.625, 8.0]
    explicit_bound = conduction_bound(capacities, interface_conductances)
    assert explicit_bound > 0.0

    return {
        "monotonic_temperature_samples": len(values),
        "minimum_adjacent_enthalpy_increment_j_m2": minimum_increment,
        "tf_plus_1kg_inverted_temperature_k": inversion[0],
        "tf_plus_1kg_liquid_kg_m2": inversion[1],
        "tf_plus_1kg_ice_kg_m2": inversion[2],
        "cold_roundtrip_temperature_k": cold_inversion[0],
        "cold_liquid_kg_m2": cold[1],
        "cold_ice_kg_m2": cold[2],
        "cold_saturation_ratio": cold[3],
        "cold_conductivity_w_m_k": conductivity[0],
        "cold_kersten": conductivity[2],
        "dry_conductivity_w_m_k": dry_conductivity[0],
        "sr_above_one_rejected": no_heave_rejected,
        "invalid_input_cases_rejected": rejected,
        "invalid_input_cases_total": len(invalid_cases),
        "example_explicit_conduction_bound_s": explicit_bound,
    }


def reconstruct_precipitation_and_snow_adapter() -> dict[str, object]:
    packet = precipitation_packet(
        0.0,
        60.0,
        rain_rate=1.0 / 60.0,
        snow_rate=1.0 / 60.0,
        rain_temperature=TF,
        snow_temperature=263.0,
        fresh_snow_density=100.0,
    )
    assert packet["rain_mass"] == 1.0
    assert packet["snow_mass"] == 1.0
    assert packet["rain_enthalpy"] == LF
    rain_material = packet["rain_mass"] * LF
    rain_thermal_increment = packet["rain_enthalpy"] - rain_material
    assert rain_thermal_increment == 0.0

    zero_packet = precipitation_packet(0.0, 60.0, 0.0, 0.0, None, None, 100.0)
    assert zero_packet["total_mass"] == 0.0 and zero_packet["total_enthalpy"] == 0.0

    new_snow_mass = packet["snow_mass"]
    new_snow_temperature = 263.0
    new_snow_packet_h = packet["snow_enthalpy"]
    receiver_material_h = new_snow_mass * CP_STAGE3_ICE * (new_snow_temperature - TF)
    receiver_thermal_increment = new_snow_packet_h - receiver_material_h
    final_new_snow_h = receiver_material_h + receiver_thermal_increment
    new_snow_qcc = -final_new_snow_h
    new_snow_receiver_temperature = TF - new_snow_qcc / (CP_STAGE3_ICE * new_snow_mass)
    assert final_new_snow_h == new_snow_packet_h
    assert new_snow_qcc >= 0.0

    existing_ice_mass = 10.0
    active_qcc = 210_000.0
    actual_inventory_h_ice = -active_qcc / existing_ice_mass
    sublimated_mass = 0.1
    snow_temperature = 263.0
    sublimated_material = sublimated_mass * actual_inventory_h_ice
    sublimated_thermal = sublimated_mass * (h_vapor(snow_temperature) - actual_inventory_h_ice)
    sublimated_total = sublimated_material + sublimated_thermal
    assert abs(sublimated_total - sublimated_mass * h_vapor(snow_temperature)) < 1.0e-9
    poison_old_ls_plus_adapter = sublimated_total + sublimated_mass * (
        h_vapor(snow_temperature) - actual_inventory_h_ice
    )
    assert poison_old_ls_plus_adapter != sublimated_total

    invalid_precipitation = [
        lambda: precipitation_packet(1.0, 1.0, 0.0, 0.0, None, None, 100.0),
        lambda: precipitation_packet(0.0, 1.0, -1.0, 0.0, TF, None, 100.0),
        lambda: precipitation_packet(0.0, 1.0, 1.0, 0.0, None, None, 100.0),
        lambda: precipitation_packet(0.0, 1.0, 1.0, 0.0, TF - 1.0, None, 100.0),
        lambda: precipitation_packet(0.0, 1.0, 0.0, 1.0, None, TF + 1.0, 100.0),
        lambda: precipitation_packet(0.0, 1.0, 0.0, 1.0, None, 260.0, 0.0),
    ]
    rejected = sum(expect_domain_error(case) for case in invalid_precipitation)
    assert rejected == len(invalid_precipitation)

    dry_surface_temperature = 260.0
    canopy_vapor_state_temperature = 270.0
    pressure = 90_000.0
    dry_surface_qsat = qsat(murphy_koop_ice_pressure(dry_surface_temperature), pressure)
    canopy_q = qsat(murphy_koop_ice_pressure(canopy_vapor_state_temperature), pressure)
    unsupported_empty_dry_deposition = canopy_q > dry_surface_qsat
    assert unsupported_empty_dry_deposition

    capacity = 1.0
    liquid = 0.05
    ice = 1.20
    total_excess = max(liquid + ice - capacity, 0.0)
    liquid_excess = min(liquid, total_excess)
    solid_excess = total_excess - liquid_excess
    assert abs(total_excess - liquid_excess - solid_excess) < 1.0e-15
    overflow_temperature = 260.0
    liquid_overflow_h = liquid_excess * h_liquid(overflow_temperature)
    solid_overflow_h = solid_excess * h_ice(overflow_temperature)

    return {
        "rain_at_tf_mass_kg_m2": packet["rain_mass"],
        "rain_at_tf_packet_enthalpy_j_m2": packet["rain_enthalpy"],
        "rain_at_tf_thermal_increment_j_m2": rain_thermal_increment,
        "snow_packet_enthalpy_j_m2": new_snow_packet_h,
        "new_snow_receiver_material_j_m2": receiver_material_h,
        "new_snow_cross_caloric_thermal_increment_j_m2": receiver_thermal_increment,
        "new_snow_final_qcc_j_m2": new_snow_qcc,
        "new_snow_receiver_temperature_k": new_snow_receiver_temperature,
        "zero_rate_none_temperatures_accepted": True,
        "sublimation_material_j_m2": sublimated_material,
        "sublimation_thermal_j_m2": sublimated_thermal,
        "sublimation_total_hv_j_m2": sublimated_total,
        "poison_old_ls_plus_adapter_j_m2": poison_old_ls_plus_adapter,
        "poison_double_debit_difference_j_m2": poison_old_ls_plus_adapter - sublimated_total,
        "invalid_precipitation_cases_rejected": rejected,
        "invalid_precipitation_cases_total": len(invalid_precipitation),
        "empty_dry_surface_temperature_k": dry_surface_temperature,
        "dry_surface_qsat": dry_surface_qsat,
        "canopy_q": canopy_q,
        "empty_dry_deposition_guard_required": unsupported_empty_dry_deposition,
        "overflow_total_kg_m2": total_excess,
        "overflow_liquid_kg_m2": liquid_excess,
        "overflow_solid_kg_m2": solid_excess,
        "overflow_liquid_enthalpy_j_m2": liquid_overflow_h,
        "overflow_solid_enthalpy_j_m2": solid_overflow_h,
    }


def main() -> None:
    result = {
        "artifact_role": "independent reviewer reconstruction; not production implementation",
        "soil_receiver": reconstruct_soil(),
        "precipitation_and_snow_adapter": reconstruct_precipitation_and_snow_adapter(),
        "status": "PASS",
    }
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
