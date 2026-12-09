#!/usr/bin/env python3
"""Independent native-ground constitutive and closure reconstruction.

This reviewer-owned artifact intentionally re-expresses the selected equations
without importing the Rust producer.  It is not a production simulator, solver,
or authority source.  Its gzip/JSONL adapter reconstructs accepted fine steps
from the package protocol and producer observations, then applies the frozen
reference-spread/error arithmetic without importing producer code.

Selected authority basis (2026-12-08):

* retained Boone/Napoly litter storage, availability, exchange, and conduction;
* Murphy--Koop liquid/ice saturation vapor pressure;
* retained VEG-v6 neutral ground conductance;
* retained SOIL-v31 Niu--Yang phase equilibrium and CLM thermal conductivity;
* package-selected material-enthalpy and uncancelled closure conventions.

All extensive quantities are per square metre of the declared tile.
"""

from __future__ import annotations

import argparse
import gzip
import json
import math
from itertools import combinations
from pathlib import Path
from dataclasses import asdict, dataclass
from typing import Any, Iterable, Sequence


TF_K = 273.15
LF_J_KG = 333_600.0
CI_J_KG_K = 2_106.0
CW_J_KG_K = 4_218.0
CPV_J_KG_K = 1_846.0
LV_TF_J_KG = 2_501_000.0
CP_AIR_J_KG_K = 1_004.64
R_DRY_AIR_J_KG_K = 287.05
RHO_W_KG_M3 = 1_000.0
RHO_I_KG_M3 = 917.0
K_WATER_W_M_K = 0.57
K_ICE_W_M_K = 2.29
GRAVITY_M_S2 = 9.80616
KAPPA = 0.4
AIR_KINEMATIC_VISCOSITY_M2_S = 1.5e-5
LITTER_HOLDING_FRACTION = 0.12
SIGMA_W_M2_K4 = 5.670_374_419e-8

MASS_ABS_CLOSURE_KG_M2 = 1e-9
ENERGY_ABS_CLOSURE_J_M2 = 1e-6
CLOSURE_RELATIVE = 1e-8


class ReconstructionError(ValueError):
    """A domain, inversion, or evidence-shape failure."""


def _require(condition: bool, message: str) -> None:
    if not condition:
        raise ReconstructionError(message)


def _finite(*values: float) -> bool:
    return all(math.isfinite(value) for value in values)


def _nonnegative(value: float, name: str) -> None:
    _require(math.isfinite(value) and value >= 0.0, f"{name} must be finite/nonnegative")


def h_ice(temperature_k: float) -> float:
    return CI_J_KG_K * (temperature_k - TF_K)


def h_liquid(temperature_k: float) -> float:
    return LF_J_KG + CW_J_KG_K * (temperature_k - TF_K)


def h_vapor(temperature_k: float) -> float:
    return LF_J_KG + LV_TF_J_KG + CPV_J_KG_K * (temperature_k - TF_K)


def litter_capacity_kg_m2(depth_m: float) -> float:
    _require(math.isfinite(depth_m) and depth_m > 0.0, "litter depth must be positive")
    return RHO_W_KG_M3 * LITTER_HOLDING_FRACTION * depth_m


def litter_dry_capacity_j_m2_k(
    depth_m: float, dry_density_kg_m3: float, dry_specific_heat_j_kg_k: float
) -> float:
    _require(
        _finite(depth_m, dry_density_kg_m3, dry_specific_heat_j_kg_k)
        and depth_m > 0.0
        and dry_density_kg_m3 > 0.0
        and dry_specific_heat_j_kg_k > 0.0,
        "invalid litter dry-capacity operands",
    )
    return depth_m * dry_density_kg_m3 * dry_specific_heat_j_kg_k


@dataclass(frozen=True)
class PhaseState:
    liquid_kg_m2: float
    ice_kg_m2: float
    enthalpy_j_m2: float
    temperature_k: float

    @property
    def total_mass_kg_m2(self) -> float:
        return self.liquid_kg_m2 + self.ice_kg_m2


def litter_enthalpy_j_m2(
    liquid_kg_m2: float,
    ice_kg_m2: float,
    temperature_k: float,
    dry_capacity_j_m2_k: float,
) -> float:
    _nonnegative(liquid_kg_m2, "litter liquid")
    _nonnegative(ice_kg_m2, "litter ice")
    _require(
        _finite(temperature_k, dry_capacity_j_m2_k) and dry_capacity_j_m2_k > 0.0,
        "invalid litter caloric operands",
    )
    return (
        dry_capacity_j_m2_k * (temperature_k - TF_K)
        + ice_kg_m2 * h_ice(temperature_k)
        + liquid_kg_m2 * h_liquid(temperature_k)
    )


def litter_inverse(
    total_mass_kg_m2: float,
    enthalpy_j_m2: float,
    dry_capacity_j_m2_k: float,
    capacity_kg_m2: float,
) -> PhaseState:
    _nonnegative(total_mass_kg_m2, "litter total mass")
    _require(
        _finite(enthalpy_j_m2, dry_capacity_j_m2_k, capacity_kg_m2)
        and dry_capacity_j_m2_k > 0.0
        and capacity_kg_m2 > 0.0,
        "invalid litter inversion operands",
    )
    _require(total_mass_kg_m2 <= capacity_kg_m2, "litter capacity exceeded")

    if total_mass_kg_m2 == 0.0:
        temperature_k = TF_K + enthalpy_j_m2 / dry_capacity_j_m2_k
        return PhaseState(0.0, 0.0, enthalpy_j_m2, temperature_k)

    upper = LF_J_KG * total_mass_kg_m2
    if enthalpy_j_m2 <= 0.0:
        temperature_k = TF_K + enthalpy_j_m2 / (
            dry_capacity_j_m2_k + CI_J_KG_K * total_mass_kg_m2
        )
        return PhaseState(0.0, total_mass_kg_m2, enthalpy_j_m2, temperature_k)
    if enthalpy_j_m2 >= upper:
        temperature_k = TF_K + (enthalpy_j_m2 - upper) / (
            dry_capacity_j_m2_k + CW_J_KG_K * total_mass_kg_m2
        )
        return PhaseState(total_mass_kg_m2, 0.0, enthalpy_j_m2, temperature_k)

    liquid = enthalpy_j_m2 / LF_J_KG
    return PhaseState(liquid, total_mass_kg_m2 - liquid, enthalpy_j_m2, TF_K)


def litter_seed_from_mass_temperature(
    total_mass_kg_m2: float,
    temperature_k: float,
    dry_capacity_j_m2_k: float,
    capacity_kg_m2: float,
) -> PhaseState:
    """Project a non-Tf `(M,T)` seed onto the selected equilibrium curve.

    At exactly Tf, total mass plus temperature does not select a unique phase
    split; callers must instead provide compatible `(M,H)` or explicit W/I.
    """

    _nonnegative(total_mass_kg_m2, "litter seed mass")
    _require(math.isfinite(temperature_k), "nonfinite litter seed temperature")
    _require(total_mass_kg_m2 <= capacity_kg_m2, "litter seed exceeds capacity")
    if total_mass_kg_m2 == 0.0:
        enthalpy = dry_capacity_j_m2_k * (temperature_k - TF_K)
        return PhaseState(0.0, 0.0, enthalpy, temperature_k)
    _require(temperature_k != TF_K, "Tf litter seed requires phase split or enthalpy")
    if temperature_k < TF_K:
        liquid, ice = 0.0, total_mass_kg_m2
    else:
        liquid, ice = total_mass_kg_m2, 0.0
    enthalpy = litter_enthalpy_j_m2(liquid, ice, temperature_k, dry_capacity_j_m2_k)
    return PhaseState(liquid, ice, enthalpy, temperature_k)


def litter_conductivity_w_m_k(liquid_kg_m2: float, depth_m: float) -> float:
    _nonnegative(liquid_kg_m2, "litter liquid")
    _require(math.isfinite(depth_m) and depth_m > 0.0, "invalid litter depth")
    return 0.1 + 0.03 * liquid_kg_m2 / (RHO_W_KG_M3 * depth_m)


def murphy_koop_saturation_pressure_pa(temperature_k: float, phase: str) -> float:
    _require(math.isfinite(temperature_k) and temperature_k > 0.0, "invalid saturation T")
    log_t = math.log(temperature_k)
    if phase == "ice":
        log_e = (
            9.550426
            - 5723.265 / temperature_k
            + 3.53068 * log_t
            - 0.00728332 * temperature_k
        )
    elif phase == "liquid":
        log_e = (
            54.842763
            - 6763.22 / temperature_k
            - 4.210 * log_t
            + 0.000367 * temperature_k
            + math.tanh(0.0415 * (temperature_k - 218.8))
            * (
                53.878
                - 1331.22 / temperature_k
                - 9.44523 * log_t
                + 0.014025 * temperature_k
            )
        )
    else:
        raise ReconstructionError("phase must be 'liquid' or 'ice'")
    return math.exp(log_e)


def saturation_specific_humidity(
    temperature_k: float, pressure_pa: float, phase: str
) -> float:
    _require(math.isfinite(pressure_pa) and pressure_pa > 0.0, "invalid pressure")
    vapor_pressure = murphy_koop_saturation_pressure_pa(temperature_k, phase)
    _require(pressure_pa > vapor_pressure, "pressure must exceed saturation pressure")
    return 0.622 * vapor_pressure / (pressure_pa - 0.378 * vapor_pressure)


def neutral_ground_conductance_m_s(
    wind_m_s: float,
    reference_height_m: float,
    displacement_m: float,
    momentum_roughness_m: float,
    ground_roughness_m: float,
    pai: float,
) -> float:
    _require(
        _finite(
            wind_m_s,
            reference_height_m,
            displacement_m,
            momentum_roughness_m,
            ground_roughness_m,
            pai,
        )
        and wind_m_s > 0.0
        and momentum_roughness_m > 0.0
        and ground_roughness_m > 0.0
        and pai >= 0.0,
        "invalid neutral-conductance operands",
    )
    height = reference_height_m - displacement_m
    _require(height > momentum_roughness_m, "invalid neutral log geometry")
    friction_velocity = KAPPA * wind_m_s / math.log(height / momentum_roughness_m)
    _require(friction_velocity > 0.0, "nonpositive friction velocity")
    cs_bare = (KAPPA / 0.13) * (
        ground_roughness_m * friction_velocity / AIR_KINEMATIC_VISCOSITY_M2_S
    ) ** -0.45
    cs = math.exp(-pai) * cs_bare + (1.0 - math.exp(-pai)) * 0.004
    conductance = cs * friction_velocity
    _require(math.isfinite(conductance) and conductance > 0.0, "invalid conductance")
    return conductance


@dataclass(frozen=True)
class VaporPhaseFlux:
    phase: str
    mass_outward_kg_m2_s: float
    enthalpy_outward_w_m2: float
    availability: float
    saturation_specific_humidity: float


def _availability_exchange(q_boundary: float, q_saturation: float, availability: float) -> float:
    if q_boundary < availability * q_saturation:
        return availability * q_saturation - q_boundary
    if q_boundary <= q_saturation:
        return 0.0
    return q_saturation - q_boundary


def litter_phase_vapor_fluxes(
    state: PhaseState,
    capacity_kg_m2: float,
    boundary_temperature_k: float,
    boundary_specific_humidity: float,
    pressure_pa: float,
    ground_conductance_m_s: float,
) -> tuple[VaporPhaseFlux, VaporPhaseFlux]:
    """Return liquid and ice vapor exchange, positive outward.

    Incoming vapor uses boundary donor enthalpy. Outgoing vapor uses litter
    donor enthalpy. Availability suppresses false evaporation/sublimation but
    does not suppress supersaturated condensation/deposition.
    """

    _require(
        _finite(
            capacity_kg_m2,
            boundary_temperature_k,
            boundary_specific_humidity,
            pressure_pa,
            ground_conductance_m_s,
            state.temperature_k,
        )
        and capacity_kg_m2 > 0.0
        and 0.0 <= boundary_specific_humidity < 1.0
        and pressure_pa > 0.0
        and ground_conductance_m_s > 0.0,
        "invalid vapor operands",
    )
    total = state.total_mass_kg_m2
    _require(total <= capacity_kg_m2, "litter state exceeds capacity")
    if total > 0.0:
        ice_fraction = state.ice_kg_m2 / total
    else:
        ice_fraction = 1.0 if state.temperature_k < TF_K else 0.0
    liquid_fraction = 1.0 - ice_fraction

    liquid_denominator = capacity_kg_m2 - state.ice_kg_m2
    theta_liquid = (
        state.liquid_kg_m2 / liquid_denominator if liquid_denominator > 0.0 else 0.0
    )
    theta_ice = state.ice_kg_m2 / capacity_kg_m2
    _require(
        -1e-15 <= theta_liquid <= 1.0 + 1e-15 and -1e-15 <= theta_ice <= 1.0 + 1e-15,
        "invalid litter availability coordinate",
    )
    theta_liquid = min(1.0, max(0.0, theta_liquid))
    theta_ice = min(1.0, max(0.0, theta_ice))
    availability_liquid = 0.5 * (1.0 - math.cos(math.pi * theta_liquid))
    availability_ice = 0.5 * (1.0 - math.cos(math.pi * theta_ice))

    density = pressure_pa / (R_DRY_AIR_J_KG_K * boundary_temperature_k)
    results: list[VaporPhaseFlux] = []
    for phase, fraction, availability in (
        ("liquid", liquid_fraction, availability_liquid),
        ("ice", ice_fraction, availability_ice),
    ):
        q_saturation = saturation_specific_humidity(state.temperature_k, pressure_pa, phase)
        gradient = _availability_exchange(
            boundary_specific_humidity, q_saturation, availability
        )
        mass_flux = density * ground_conductance_m_s * fraction * gradient
        donor_temperature = state.temperature_k if mass_flux >= 0.0 else boundary_temperature_k
        results.append(
            VaporPhaseFlux(
                phase,
                mass_flux,
                mass_flux * h_vapor(donor_temperature),
                availability,
                q_saturation,
            )
        )
    return results[0], results[1]


@dataclass(frozen=True)
class SoilParameters:
    depth_m: float
    porosity: float
    solid_volumetric_heat_capacity_j_m3_k: float
    saturated_suction_m: float
    clapp_hornberger_b: float
    solid_conductivity_w_m_k: float
    dry_conductivity_w_m_k: float

    def validate(self) -> None:
        _require(
            _finite(*asdict(self).values())
            and self.depth_m > 0.0
            and 0.0 < self.porosity < 1.0
            and self.solid_volumetric_heat_capacity_j_m3_k > 0.0
            and self.saturated_suction_m > 0.0
            and self.clapp_hornberger_b > 0.0
            and self.solid_conductivity_w_m_k > 0.0
            and self.dry_conductivity_w_m_k > 0.0,
            "invalid soil parameters",
        )

    @property
    def dry_capacity_j_m2_k(self) -> float:
        self.validate()
        return (
            self.depth_m
            * (1.0 - self.porosity)
            * self.solid_volumetric_heat_capacity_j_m3_k
        )


def soil_phase_from_mass_temperature(
    total_mass_kg_m2: float, temperature_k: float, parameters: SoilParameters
) -> PhaseState:
    parameters.validate()
    _nonnegative(total_mass_kg_m2, "soil mass")
    _require(math.isfinite(temperature_k) and temperature_k > 0.0, "invalid soil T")
    if total_mass_kg_m2 == 0.0 or temperature_k >= TF_K:
        liquid = total_mass_kg_m2
    else:
        x_value = LF_J_KG * (TF_K - temperature_k) / (
            GRAVITY_M_S2 * temperature_k * parameters.saturated_suction_m
        )
        _require(x_value > 0.0, "invalid freezing-depression coordinate")
        log_capacity = (
            math.log(RHO_W_KG_M3 * parameters.depth_m * parameters.porosity)
            - math.log(x_value) / parameters.clapp_hornberger_b
        )
        if log_capacity >= math.log(total_mass_kg_m2):
            liquid = total_mass_kg_m2
        else:
            liquid = math.exp(log_capacity)
    ice = total_mass_kg_m2 - liquid
    enthalpy = (
        parameters.dry_capacity_j_m2_k * (temperature_k - TF_K)
        + ice * h_ice(temperature_k)
        + liquid * h_liquid(temperature_k)
    )
    return PhaseState(liquid, ice, enthalpy, temperature_k)


def soil_inverse(
    total_mass_kg_m2: float,
    enthalpy_j_m2: float,
    parameters: SoilParameters,
    lower_temperature_k: float = 250.0,
    upper_temperature_k: float = 320.0,
) -> PhaseState:
    parameters.validate()
    _nonnegative(total_mass_kg_m2, "soil mass")
    _require(_finite(enthalpy_j_m2, lower_temperature_k, upper_temperature_k), "invalid soil inversion")
    _require(0.0 < lower_temperature_k < upper_temperature_k, "invalid soil bracket")
    if total_mass_kg_m2 == 0.0:
        temperature = TF_K + enthalpy_j_m2 / parameters.dry_capacity_j_m2_k
        _require(lower_temperature_k <= temperature <= upper_temperature_k, "dry soil unbracketed")
        return PhaseState(0.0, 0.0, enthalpy_j_m2, temperature)

    def residual(temperature: float) -> float:
        return (
            soil_phase_from_mass_temperature(total_mass_kg_m2, temperature, parameters).enthalpy_j_m2
            - enthalpy_j_m2
        )

    low = lower_temperature_k
    high = upper_temperature_k
    f_low = residual(low)
    f_high = residual(high)
    _require(f_low <= 0.0 <= f_high, "soil enthalpy is outside inversion bracket")
    for _ in range(96):
        middle = 0.5 * (low + high)
        state = soil_phase_from_mass_temperature(total_mass_kg_m2, middle, parameters)
        f_middle = state.enthalpy_j_m2 - enthalpy_j_m2
        delta_t = middle - TF_K
        sum_abs = (
            abs(parameters.dry_capacity_j_m2_k * delta_t)
            + abs(state.ice_kg_m2 * h_ice(middle))
            + abs(state.liquid_kg_m2 * h_liquid(middle))
            + abs(enthalpy_j_m2)
        )
        tolerance = max(1e-6, 1e-12 * sum_abs)
        if high - low <= 1e-10 and abs(f_middle) <= tolerance:
            return PhaseState(
                state.liquid_kg_m2,
                state.ice_kg_m2,
                enthalpy_j_m2,
                middle,
            )
        if f_middle < 0.0:
            low = middle
        else:
            high = middle
    raise ReconstructionError("soil inversion did not satisfy width and residual")


def soil_conductivity_w_m_k(state: PhaseState, parameters: SoilParameters) -> float:
    parameters.validate()
    theta_water = state.liquid_kg_m2 / (RHO_W_KG_M3 * parameters.depth_m)
    theta_ice = state.ice_kg_m2 / (RHO_I_KG_M3 * parameters.depth_m)
    saturation = (theta_water + theta_ice) / parameters.porosity
    _require(-1e-15 <= saturation <= 1.0 + 1e-15, "soil fixed-grid saturation outside [0,1]")
    saturation = min(1.0, max(0.0, saturation))
    if saturation <= 1e-7:
        return parameters.dry_conductivity_w_m_k
    phase_volume = theta_water + theta_ice
    _require(phase_volume > 0.0, "positive saturation has zero phase volume")
    liquid_fraction = theta_water / phase_volume
    saturated_conductivity = (
        parameters.solid_conductivity_w_m_k ** (1.0 - parameters.porosity)
        * K_WATER_W_M_K ** (parameters.porosity * liquid_fraction)
        * K_ICE_W_M_K ** (parameters.porosity * (1.0 - liquid_fraction))
    )
    if state.temperature_k < TF_K:
        kersten = saturation
    else:
        kersten = max(0.0, 1.0 + math.log10(saturation))
    return parameters.dry_conductivity_w_m_k + kersten * (
        saturated_conductivity - parameters.dry_conductivity_w_m_k
    )


def litter_soil_flux_w_m2(
    litter_temperature_k: float,
    soil_temperature_k: float,
    litter_depth_m: float,
    litter_conductivity_w_m_k_value: float,
    soil_depth_m: float,
    soil_conductivity_w_m_k_value: float,
) -> float:
    _require(
        _finite(
            litter_temperature_k,
            soil_temperature_k,
            litter_depth_m,
            litter_conductivity_w_m_k_value,
            soil_depth_m,
            soil_conductivity_w_m_k_value,
        )
        and litter_depth_m > 0.0
        and soil_depth_m > 0.0
        and litter_conductivity_w_m_k_value > 0.0
        and soil_conductivity_w_m_k_value > 0.0,
        "invalid litter-soil interface operands",
    )
    resistance = (
        litter_depth_m / litter_conductivity_w_m_k_value
        + soil_depth_m / soil_conductivity_w_m_k_value
    )
    return (litter_temperature_k - soil_temperature_k) / resistance


def internal_soil_flux_w_m2(
    upper_temperature_k: float,
    lower_temperature_k: float,
    upper_depth_m: float,
    lower_depth_m: float,
    upper_conductivity_w_m_k: float,
    lower_conductivity_w_m_k: float,
) -> float:
    _require(
        _finite(
            upper_temperature_k,
            lower_temperature_k,
            upper_depth_m,
            lower_depth_m,
            upper_conductivity_w_m_k,
            lower_conductivity_w_m_k,
        )
        and upper_depth_m > 0.0
        and lower_depth_m > 0.0
        and upper_conductivity_w_m_k > 0.0
        and lower_conductivity_w_m_k > 0.0,
        "invalid internal-soil interface operands",
    )
    resistance = (
        upper_depth_m / (2.0 * upper_conductivity_w_m_k)
        + lower_depth_m / (2.0 * lower_conductivity_w_m_k)
    )
    return (upper_temperature_k - lower_temperature_k) / resistance


@dataclass(frozen=True)
class ClosureResult:
    residual: float
    tolerance: float
    sum_abs: float
    passed: bool


def closure_result(terms: Iterable[float], absolute: float) -> ClosureResult:
    term_list = list(terms)
    _require(term_list and _finite(*term_list, absolute), "invalid closure terms")
    sum_abs = math.fsum(abs(value) for value in term_list)
    residual = math.fsum(term_list)
    tolerance = absolute + CLOSURE_RELATIVE * sum_abs
    return ClosureResult(residual, tolerance, sum_abs, abs(residual) <= tolerance)


def litter_mass_closure(
    pre: PhaseState,
    post: PhaseState,
    liquid_out_kg_m2: float,
    ice_out_kg_m2: float,
    liquid_in_kg_m2: float,
    ice_in_kg_m2: float,
) -> ClosureResult:
    return closure_result(
        (
            post.total_mass_kg_m2,
            -pre.total_mass_kg_m2,
            liquid_out_kg_m2,
            ice_out_kg_m2,
            -liquid_in_kg_m2,
            -ice_in_kg_m2,
        ),
        MASS_ABS_CLOSURE_KG_M2,
    )


def litter_energy_closure(
    pre: PhaseState,
    post: PhaseState,
    shortwave_in_j_m2: float,
    longwave_in_j_m2: float,
    sensible_out_j_m2: float,
    vapor_out_j_m2: float,
    vapor_in_j_m2: float,
    conduction_to_soil_j_m2: float,
) -> ClosureResult:
    return closure_result(
        (
            post.enthalpy_j_m2,
            -pre.enthalpy_j_m2,
            -shortwave_in_j_m2,
            -longwave_in_j_m2,
            sensible_out_j_m2,
            vapor_out_j_m2,
            -vapor_in_j_m2,
            conduction_to_soil_j_m2,
        ),
        ENERGY_ABS_CLOSURE_J_M2,
    )


def phase_mass_closures(
    pre: PhaseState,
    post: PhaseState,
    melt_kg_m2: float,
    freeze_kg_m2: float,
    evaporation_kg_m2: float,
    sublimation_kg_m2: float,
    condensation_kg_m2: float,
    deposition_kg_m2: float,
) -> tuple[ClosureResult, ClosureResult]:
    liquid = closure_result(
        (
            post.liquid_kg_m2,
            -pre.liquid_kg_m2,
            -melt_kg_m2,
            freeze_kg_m2,
            evaporation_kg_m2,
            -condensation_kg_m2,
        ),
        MASS_ABS_CLOSURE_KG_M2,
    )
    ice = closure_result(
        (
            post.ice_kg_m2,
            -pre.ice_kg_m2,
            melt_kg_m2,
            -freeze_kg_m2,
            sublimation_kg_m2,
            -deposition_kg_m2,
        ),
        MASS_ABS_CLOSURE_KG_M2,
    )
    return liquid, ice


def soil_layer_energy_closure(
    pre: PhaseState,
    post: PhaseState,
    conduction_from_above_j_m2: float,
    conduction_to_below_j_m2: float,
) -> ClosureResult:
    return closure_result(
        (
            post.enthalpy_j_m2,
            -pre.enthalpy_j_m2,
            -conduction_from_above_j_m2,
            conduction_to_below_j_m2,
        ),
        ENERGY_ABS_CLOSURE_J_M2,
    )


def system_energy_closure(
    pre_litter: PhaseState,
    post_litter: PhaseState,
    pre_soil: Sequence[PhaseState],
    post_soil: Sequence[PhaseState],
    shortwave_in_j_m2: float,
    longwave_in_j_m2: float,
    sensible_out_j_m2: float,
    vapor_out_j_m2: float,
    vapor_in_j_m2: float,
) -> ClosureResult:
    _require(len(pre_soil) == len(post_soil), "soil layer-count mismatch")
    terms = [post_litter.enthalpy_j_m2, -pre_litter.enthalpy_j_m2]
    for before, after in zip(pre_soil, post_soil, strict=True):
        terms.extend((after.enthalpy_j_m2, -before.enthalpy_j_m2))
    terms.extend(
        (
            -shortwave_in_j_m2,
            -longwave_in_j_m2,
            sensible_out_j_m2,
            vapor_out_j_m2,
            -vapor_in_j_m2,
        )
    )
    return closure_result(terms, ENERGY_ABS_CLOSURE_J_M2)


def _mapping(value: Any, label: str) -> dict[str, Any]:
    _require(isinstance(value, dict), f"{label} must be an object")
    return value


def _sequence(value: Any, label: str) -> list[Any]:
    _require(isinstance(value, list), f"{label} must be an array")
    return value


def _number(value: Any, label: str) -> float:
    _require(isinstance(value, (int, float)) and not isinstance(value, bool), f"{label} must be numeric")
    result = float(value)
    _require(math.isfinite(result), f"{label} must be finite")
    return result


def _integer(value: Any, label: str) -> int:
    _require(isinstance(value, int) and not isinstance(value, bool), f"{label} must be an integer")
    return value


def _text(value: Any, label: str) -> str:
    _require(isinstance(value, str) and value, f"{label} must be a nonempty string")
    return value


def _load_json(path: Path) -> dict[str, Any]:
    with path.open("rt", encoding="utf-8") as stream:
        return _mapping(json.load(stream), str(path))


def _iter_jsonl(path: Path) -> Iterable[dict[str, Any]]:
    opener = gzip.open if path.suffix == ".gz" else open
    found = False
    with opener(path, "rt", encoding="utf-8") as stream:
        for line_number, line in enumerate(stream, 1):
            if not line.strip():
                continue
            found = True
            try:
                yield _mapping(json.loads(line), f"{path}:{line_number}")
            except json.JSONDecodeError as error:
                raise ReconstructionError(f"{path}:{line_number}: invalid JSON: {error}") from error
    _require(found, f"{path} contains no records")


@dataclass
class EvidenceStats:
    comparisons: int = 0
    accepted_steps: int = 0
    intervals: int = 0
    events: int = 0
    max_ratio: float = 0.0
    max_ratio_label: str = ""
    max_abs_mass_residual_kg_m2: float = 0.0
    max_abs_energy_residual_j_m2: float = 0.0
    max_abs_temperature_residual_k: float = 0.0

    def compare(self, actual: float, expected: float, absolute: float, label: str) -> None:
        _require(_finite(actual, expected, absolute) and absolute > 0.0, f"invalid comparison {label}")
        difference = abs(actual - expected)
        tolerance = absolute + CLOSURE_RELATIVE * (abs(actual) + abs(expected))
        ratio = difference / tolerance
        self.comparisons += 1
        if ratio > self.max_ratio:
            self.max_ratio = ratio
            self.max_ratio_label = label
        if absolute == MASS_ABS_CLOSURE_KG_M2:
            self.max_abs_mass_residual_kg_m2 = max(self.max_abs_mass_residual_kg_m2, difference)
        elif absolute == ENERGY_ABS_CLOSURE_J_M2:
            self.max_abs_energy_residual_j_m2 = max(self.max_abs_energy_residual_j_m2, difference)
        else:
            self.max_abs_temperature_residual_k = max(self.max_abs_temperature_residual_k, difference)
        _require(ratio <= 1.0, f"{label} mismatch: {actual!r} vs {expected!r}, ratio={ratio!r}")

    def closure(self, result: ClosureResult, label: str, quantity: str) -> None:
        ratio = abs(result.residual) / result.tolerance
        if ratio > self.max_ratio:
            self.max_ratio = ratio
            self.max_ratio_label = label
        if quantity == "mass":
            self.max_abs_mass_residual_kg_m2 = max(
                self.max_abs_mass_residual_kg_m2, abs(result.residual)
            )
        else:
            self.max_abs_energy_residual_j_m2 = max(
                self.max_abs_energy_residual_j_m2, abs(result.residual)
            )
        _require(result.passed, f"{label} closure failed: {asdict(result)}")


@dataclass(frozen=True)
class ReconstructionParameters:
    litter_depth_m: float
    litter_dry_capacity_j_m2_k: float
    litter_capacity_kg_m2: float
    soil: tuple[SoilParameters, ...]


def _parameters_from_protocol(protocol: dict[str, Any]) -> ReconstructionParameters:
    geometry = _mapping(protocol.get("geometry"), "protocol.geometry")
    depth = _number(geometry.get("litter_depth_m"), "geometry.litter_depth_m")
    dry_capacity = litter_dry_capacity_j_m2_k(
        depth,
        _number(geometry.get("litter_dry_density_kg_m3"), "geometry.litter_dry_density_kg_m3"),
        _number(
            geometry.get("litter_dry_specific_heat_j_kg_k"),
            "geometry.litter_dry_specific_heat_j_kg_k",
        ),
    )
    depths = _sequence(geometry.get("soil_layer_depths_m"), "geometry.soil_layer_depths_m")
    _require(depths, "at least one soil layer is required")
    soils = tuple(
        SoilParameters(
            _number(layer_depth, f"soil depth[{index}]"),
            _number(geometry.get("soil_porosity"), "geometry.soil_porosity"),
            _number(
                geometry.get("soil_solid_volumetric_heat_capacity_j_m3_k"),
                "geometry.soil_solid_volumetric_heat_capacity_j_m3_k",
            ),
            _number(geometry.get("soil_saturated_suction_m"), "geometry.soil_saturated_suction_m"),
            _number(geometry.get("soil_clapp_hornberger_b"), "geometry.soil_clapp_hornberger_b"),
            _number(
                geometry.get("soil_solid_conductivity_w_m_k"),
                "geometry.soil_solid_conductivity_w_m_k",
            ),
            _number(
                geometry.get("soil_dry_conductivity_w_m_k"),
                "geometry.soil_dry_conductivity_w_m_k",
            ),
        )
        for index, layer_depth in enumerate(depths)
    )
    for soil in soils:
        soil.validate()
    return ReconstructionParameters(depth, dry_capacity, litter_capacity_kg_m2(depth), soils)


def _phase_state_from_json(
    value: Any,
    label: str,
    stats: EvidenceStats,
    dry_capacity: float | None = None,
    soil_parameters: SoilParameters | None = None,
) -> PhaseState:
    row = _mapping(value, label)
    liquid = _number(row.get("liquid_kg_m2"), f"{label}.liquid_kg_m2")
    ice = _number(row.get("ice_kg_m2"), f"{label}.ice_kg_m2")
    enthalpy = _number(row.get("enthalpy_j_m2"), f"{label}.enthalpy_j_m2")
    temperature = _number(row.get("temperature_k"), f"{label}.temperature_k")
    _nonnegative(liquid, f"{label}.liquid")
    _nonnegative(ice, f"{label}.ice")
    state = PhaseState(liquid, ice, enthalpy, temperature)
    if dry_capacity is not None:
        expected_h = litter_enthalpy_j_m2(liquid, ice, temperature, dry_capacity)
        stats.compare(enthalpy, expected_h, ENERGY_ABS_CLOSURE_J_M2, f"{label}.litter_caloric")
    else:
        _require(soil_parameters is not None, f"{label}: soil parameters missing")
        total = _number(row.get("total_water_kg_m2"), f"{label}.total_water_kg_m2")
        canonical = soil_phase_from_mass_temperature(total, temperature, soil_parameters)
        stats.compare(liquid, canonical.liquid_kg_m2, MASS_ABS_CLOSURE_KG_M2, f"{label}.soil_liquid")
        stats.compare(ice, canonical.ice_kg_m2, MASS_ABS_CLOSURE_KG_M2, f"{label}.soil_ice")
        stats.compare(enthalpy, canonical.enthalpy_j_m2, ENERGY_ABS_CLOSURE_J_M2, f"{label}.soil_caloric")
        stats.compare(total, liquid + ice, MASS_ABS_CLOSURE_KG_M2, f"{label}.soil_total")
    return state


def _state_from_json(
    value: Any, label: str, parameters: ReconstructionParameters, stats: EvidenceStats
) -> tuple[PhaseState, list[PhaseState]]:
    row = _mapping(value, label)
    litter = _phase_state_from_json(
        row.get("litter"), f"{label}.litter", stats, dry_capacity=parameters.litter_dry_capacity_j_m2_k
    )
    soil_rows = _sequence(row.get("soil"), f"{label}.soil")
    _require(len(soil_rows) == len(parameters.soil), f"{label}: soil layer count mismatch")
    soil = [
        _phase_state_from_json(
            layer,
            f"{label}.soil[{index}]",
            stats,
            soil_parameters=soil_parameters,
        )
        for index, (layer, soil_parameters) in enumerate(zip(soil_rows, parameters.soil, strict=True))
    ]
    return litter, soil


ENERGY_RECEIPT_SCALARS = (
    "q_sw",
    "q_lw",
    "sensible",
    "top_conduction",
    "top_litter_debit",
    "top_soil_credit",
)
ENERGY_RECEIPT_ARRAYS = (
    "internal_conduction",
    "internal_owner_debits",
    "internal_receiver_credits",
)
MASS_RECEIPT_ARRAYS = ("soil_melt", "soil_freeze")
MASS_LEDGER_FIELDS = ("liquid_in", "liquid_out", "ice_in", "ice_out", "melt", "freeze")
ENERGY_LEDGER_FIELDS = (
    "vapor_energy_in",
    "vapor_energy_out",
    "liquid_energy_in",
    "liquid_energy_out",
    "ice_energy_in",
    "ice_energy_out",
)


def _receipt(value: Any, label: str, layer_count: int) -> dict[str, Any]:
    row = _mapping(value, label)
    result: dict[str, Any] = {
        field: _number(row.get(field), f"{label}.{field}") for field in ENERGY_RECEIPT_SCALARS
    }
    for field in ENERGY_RECEIPT_ARRAYS:
        values = [
            _number(item, f"{label}.{field}[{index}]")
            for index, item in enumerate(_sequence(row.get(field), f"{label}.{field}"))
        ]
        _require(len(values) == layer_count - 1, f"{label}.{field} length mismatch")
        result[field] = values
    for field in MASS_RECEIPT_ARRAYS:
        values = [
            _number(item, f"{label}.{field}[{index}]")
            for index, item in enumerate(_sequence(row.get(field), f"{label}.{field}"))
        ]
        _require(len(values) == layer_count, f"{label}.{field} length mismatch")
        result[field] = values
    ledger_row = _mapping(row.get("ledger"), f"{label}.ledger")
    result["ledger"] = {
        field: _number(ledger_row.get(field), f"{label}.ledger.{field}")
        for field in MASS_LEDGER_FIELDS + ENERGY_LEDGER_FIELDS
    }
    accepted_steps = _integer(row.get("accepted_steps"), f"{label}.accepted_steps")
    _require(accepted_steps >= 0, f"{label}.accepted_steps must be nonnegative")
    result["accepted_steps"] = accepted_steps
    return result


def _zero_receipt(layer_count: int) -> dict[str, Any]:
    result: dict[str, Any] = {field: 0.0 for field in ENERGY_RECEIPT_SCALARS}
    result.update({field: [0.0] * (layer_count - 1) for field in ENERGY_RECEIPT_ARRAYS})
    result.update({field: [0.0] * layer_count for field in MASS_RECEIPT_ARRAYS})
    result["ledger"] = {field: 0.0 for field in MASS_LEDGER_FIELDS + ENERGY_LEDGER_FIELDS}
    result["accepted_steps"] = 0
    return result


def _add_receipt_in_place(total: dict[str, Any], receipt: dict[str, Any]) -> None:
    for field in ENERGY_RECEIPT_SCALARS:
        total[field] = math.fsum((total[field], receipt[field]))
    for field in ENERGY_RECEIPT_ARRAYS + MASS_RECEIPT_ARRAYS:
        for index, value in enumerate(receipt[field]):
            total[field][index] = math.fsum((total[field][index], value))
    for field in MASS_LEDGER_FIELDS + ENERGY_LEDGER_FIELDS:
        total["ledger"][field] = math.fsum((total["ledger"][field], receipt["ledger"][field]))
    total["accepted_steps"] += receipt["accepted_steps"]


def _compare_receipts(
    actual: dict[str, Any], expected: dict[str, Any], stats: EvidenceStats, label: str
) -> None:
    for field in ENERGY_RECEIPT_SCALARS:
        stats.compare(actual[field], expected[field], ENERGY_ABS_CLOSURE_J_M2, f"{label}.{field}")
    for field in ENERGY_RECEIPT_ARRAYS:
        _require(len(actual[field]) == len(expected[field]), f"{label}.{field} length mismatch")
        for index, (left, right) in enumerate(zip(actual[field], expected[field], strict=True)):
            stats.compare(left, right, ENERGY_ABS_CLOSURE_J_M2, f"{label}.{field}[{index}]")
    for field in MASS_RECEIPT_ARRAYS:
        _require(len(actual[field]) == len(expected[field]), f"{label}.{field} length mismatch")
        for index, (left, right) in enumerate(zip(actual[field], expected[field], strict=True)):
            stats.compare(left, right, MASS_ABS_CLOSURE_KG_M2, f"{label}.{field}[{index}]")
    for field in MASS_LEDGER_FIELDS:
        stats.compare(
            actual["ledger"][field],
            expected["ledger"][field],
            MASS_ABS_CLOSURE_KG_M2,
            f"{label}.ledger.{field}",
        )
    for field in ENERGY_LEDGER_FIELDS:
        stats.compare(
            actual["ledger"][field],
            expected["ledger"][field],
            ENERGY_ABS_CLOSURE_J_M2,
            f"{label}.ledger.{field}",
        )
    _require(actual["accepted_steps"] == expected["accepted_steps"], f"{label}.accepted_steps mismatch")


def _compare_states(
    actual: tuple[PhaseState, Sequence[PhaseState]],
    expected: tuple[PhaseState, Sequence[PhaseState]],
    stats: EvidenceStats,
    label: str,
) -> None:
    actual_litter, actual_soil = actual
    expected_litter, expected_soil = expected
    for field in ("liquid_kg_m2", "ice_kg_m2"):
        stats.compare(
            getattr(actual_litter, field),
            getattr(expected_litter, field),
            MASS_ABS_CLOSURE_KG_M2,
            f"{label}.litter.{field}",
        )
    stats.compare(
        actual_litter.enthalpy_j_m2,
        expected_litter.enthalpy_j_m2,
        ENERGY_ABS_CLOSURE_J_M2,
        f"{label}.litter.enthalpy",
    )
    stats.compare(actual_litter.temperature_k, expected_litter.temperature_k, 2e-9, f"{label}.litter.temperature")
    _require(len(actual_soil) == len(expected_soil), f"{label}.soil length mismatch")
    for index, (left, right) in enumerate(zip(actual_soil, expected_soil, strict=True)):
        for field in ("liquid_kg_m2", "ice_kg_m2"):
            stats.compare(
                getattr(left, field),
                getattr(right, field),
                MASS_ABS_CLOSURE_KG_M2,
                f"{label}.soil[{index}].{field}",
            )
        stats.compare(
            left.enthalpy_j_m2,
            right.enthalpy_j_m2,
            ENERGY_ABS_CLOSURE_J_M2,
            f"{label}.soil[{index}].enthalpy",
        )
        stats.compare(left.temperature_k, right.temperature_k, 2e-9, f"{label}.soil[{index}].temperature")


def _reconstruct_step(
    value: Any,
    forcing_value: Any,
    boundary: dict[str, Any],
    parameters: ReconstructionParameters,
    stats: EvidenceStats,
    label: str,
) -> tuple[tuple[PhaseState, list[PhaseState]], tuple[PhaseState, list[PhaseState]], dict[str, Any], float]:
    row = _mapping(value, label)
    forcing = _mapping(forcing_value, f"{label}.forcing")
    dt = _number(row.get("dt_s"), f"{label}.dt_s")
    _require(dt > 0.0, f"{label}.dt_s must be positive")
    pre = _state_from_json(row.get("pre"), f"{label}.pre", parameters, stats)
    post = _state_from_json(row.get("post"), f"{label}.post", parameters, stats)
    actual_receipt = _receipt(row.get("receipt"), f"{label}.receipt", len(parameters.soil))

    litter_pre, soil_pre = pre
    litter_post, soil_post = post
    boundary_temperature = _number(forcing.get("temperature_k"), f"{label}.forcing.temperature_k")
    pressure = _number(boundary.get("pressure_pa"), "boundary.pressure_pa")
    conductance = neutral_ground_conductance_m_s(
        _number(boundary.get("wind_m_s"), "boundary.wind_m_s"),
        _number(boundary.get("reference_height_m"), "boundary.reference_height_m"),
        _number(boundary.get("displacement_m"), "boundary.displacement_m"),
        _number(boundary.get("momentum_roughness_m"), "boundary.momentum_roughness_m"),
        _number(boundary.get("ground_roughness_m"), "boundary.ground_roughness_m"),
        _number(boundary.get("pai"), "boundary.pai"),
    )
    density = pressure / (R_DRY_AIR_J_KG_K * boundary_temperature)
    visible = _number(forcing.get("sw_direct_vis_w_m2"), f"{label}.forcing.sw_direct_vis_w_m2") + _number(
        forcing.get("sw_diffuse_vis_w_m2"), f"{label}.forcing.sw_diffuse_vis_w_m2"
    )
    near_ir = _number(forcing.get("sw_direct_nir_w_m2"), f"{label}.forcing.sw_direct_nir_w_m2") + _number(
        forcing.get("sw_diffuse_nir_w_m2"), f"{label}.forcing.sw_diffuse_nir_w_m2"
    )
    q_sw = (1.0 - _number(boundary.get("vis_albedo"), "boundary.vis_albedo")) * visible + (
        1.0 - _number(boundary.get("nir_albedo"), "boundary.nir_albedo")
    ) * near_ir
    q_lw = _number(boundary.get("emissivity"), "boundary.emissivity") * (
        _number(forcing.get("lw_down_w_m2"), f"{label}.forcing.lw_down_w_m2")
        - SIGMA_W_M2_K4 * litter_pre.temperature_k**4
    )
    sensible = density * CP_AIR_J_KG_K * conductance * (
        litter_pre.temperature_k - boundary_temperature
    )
    liquid_flux, ice_flux = litter_phase_vapor_fluxes(
        litter_pre,
        parameters.litter_capacity_kg_m2,
        boundary_temperature,
        _number(forcing.get("specific_humidity_kg_kg"), f"{label}.forcing.specific_humidity_kg_kg"),
        pressure,
        conductance,
    )
    liquid_transfer = liquid_flux.mass_outward_kg_m2_s * dt
    ice_transfer = ice_flux.mass_outward_kg_m2_s * dt
    raw_liquid = litter_pre.liquid_kg_m2 - liquid_transfer
    raw_ice = litter_pre.ice_kg_m2 - ice_transfer
    _require(raw_liquid >= 0.0 and raw_ice >= 0.0, f"{label}: accepted step withdrew unavailable phase")

    litter_k = litter_conductivity_w_m_k(
        litter_pre.liquid_kg_m2, parameters.litter_depth_m
    )
    soil_k = [
        soil_conductivity_w_m_k(state, soil_parameters)
        for state, soil_parameters in zip(soil_pre, parameters.soil, strict=True)
    ]
    faces = [
        litter_soil_flux_w_m2(
            litter_pre.temperature_k,
            soil_pre[0].temperature_k,
            parameters.litter_depth_m,
            litter_k,
            parameters.soil[0].depth_m,
            soil_k[0],
        )
    ]
    for index in range(len(soil_pre) - 1):
        faces.append(
            internal_soil_flux_w_m2(
                soil_pre[index].temperature_k,
                soil_pre[index + 1].temperature_k,
                parameters.soil[index].depth_m,
                parameters.soil[index + 1].depth_m,
                soil_k[index],
                soil_k[index + 1],
            )
        )

    vapor_energy_outward = liquid_flux.enthalpy_outward_w_m2 + ice_flux.enthalpy_outward_w_m2
    litter_h = litter_pre.enthalpy_j_m2 + dt * (
        q_sw + q_lw - sensible - faces[0] - vapor_energy_outward
    )
    expected_litter = litter_inverse(
        raw_liquid + raw_ice,
        litter_h,
        parameters.litter_dry_capacity_j_m2_k,
        parameters.litter_capacity_kg_m2,
    )
    expected_soil: list[PhaseState] = []
    for index, before in enumerate(soil_pre):
        outward = faces[index + 1] if index + 1 < len(faces) else 0.0
        soil_h = before.enthalpy_j_m2 + dt * (faces[index] - outward)
        # The soil caloric law is monotone on the admitted bracket.  Substituting
        # the observed post temperature into that independently evaluated law
        # and matching the reconstructed candidate H proves the unique inverse
        # without repeating a costly bisection for every retained half-step.
        canonical_post = soil_phase_from_mass_temperature(
            before.total_mass_kg_m2,
            soil_post[index].temperature_k,
            parameters.soil[index],
        )
        stats.compare(
            canonical_post.enthalpy_j_m2,
            soil_h,
            ENERGY_ABS_CLOSURE_J_M2,
            f"{label}.soil[{index}].inverse_substitution",
        )
        expected_soil.append(
            PhaseState(
                canonical_post.liquid_kg_m2,
                canonical_post.ice_kg_m2,
                soil_h,
                canonical_post.temperature_k,
            )
        )
    expected_post = (expected_litter, expected_soil)
    _compare_states(post, expected_post, stats, f"{label}.constitutive_post")

    melt = max(litter_post.liquid_kg_m2 - raw_liquid, 0.0)
    freeze = max(raw_liquid - litter_post.liquid_kg_m2, 0.0)
    soil_melt = [max(after.liquid_kg_m2 - before.liquid_kg_m2, 0.0) for before, after in zip(soil_pre, soil_post, strict=True)]
    soil_freeze = [max(before.liquid_kg_m2 - after.liquid_kg_m2, 0.0) for before, after in zip(soil_pre, soil_post, strict=True)]
    expected_receipt = _zero_receipt(len(parameters.soil))
    expected_receipt.update(
        {
            "q_sw": q_sw * dt,
            "q_lw": q_lw * dt,
            "sensible": sensible * dt,
            "top_conduction": faces[0] * dt,
            "top_litter_debit": faces[0] * dt,
            "top_soil_credit": -faces[0] * dt,
            "internal_conduction": [face * dt for face in faces[1:]],
            "internal_owner_debits": [face * dt for face in faces[1:]],
            "internal_receiver_credits": [-face * dt for face in faces[1:]],
            "soil_melt": soil_melt,
            "soil_freeze": soil_freeze,
            "accepted_steps": 1,
        }
    )
    liquid_energy = liquid_flux.enthalpy_outward_w_m2 * dt
    ice_energy = ice_flux.enthalpy_outward_w_m2 * dt
    expected_receipt["ledger"] = {
        "liquid_in": max(-liquid_transfer, 0.0),
        "liquid_out": max(liquid_transfer, 0.0),
        "ice_in": max(-ice_transfer, 0.0),
        "ice_out": max(ice_transfer, 0.0),
        "melt": melt,
        "freeze": freeze,
        "vapor_energy_in": max(-liquid_energy, 0.0) + max(-ice_energy, 0.0),
        "vapor_energy_out": max(liquid_energy, 0.0) + max(ice_energy, 0.0),
        "liquid_energy_in": max(-liquid_energy, 0.0),
        "liquid_energy_out": max(liquid_energy, 0.0),
        "ice_energy_in": max(-ice_energy, 0.0),
        "ice_energy_out": max(ice_energy, 0.0),
    }
    _compare_receipts(actual_receipt, expected_receipt, stats, f"{label}.physical_receipt")

    ledger = actual_receipt["ledger"]
    stats.closure(
        litter_mass_closure(
            litter_pre,
            litter_post,
            ledger["liquid_out"],
            ledger["ice_out"],
            ledger["liquid_in"],
            ledger["ice_in"],
        ),
        f"{label}.litter_mass",
        "mass",
    )
    stats.closure(
        litter_energy_closure(
            litter_pre,
            litter_post,
            actual_receipt["q_sw"],
            actual_receipt["q_lw"],
            actual_receipt["sensible"],
            ledger["vapor_energy_out"],
            ledger["vapor_energy_in"],
            actual_receipt["top_conduction"],
        ),
        f"{label}.litter_energy",
        "energy",
    )
    liquid_closure, ice_closure = phase_mass_closures(
        litter_pre,
        litter_post,
        ledger["melt"],
        ledger["freeze"],
        ledger["liquid_out"],
        ledger["ice_out"],
        ledger["liquid_in"],
        ledger["ice_in"],
    )
    stats.closure(liquid_closure, f"{label}.litter_liquid", "mass")
    stats.closure(ice_closure, f"{label}.litter_ice", "mass")
    for index, (before, after) in enumerate(zip(soil_pre, soil_post, strict=True)):
        outward = actual_receipt["internal_conduction"][index] if index < len(soil_pre) - 1 else 0.0
        stats.closure(
            soil_layer_energy_closure(before, after, faces[index] * dt, outward),
            f"{label}.soil[{index}].energy",
            "energy",
        )
        soil_liquid, soil_ice = phase_mass_closures(
            before,
            after,
            actual_receipt["soil_melt"][index],
            actual_receipt["soil_freeze"][index],
            0.0,
            0.0,
            0.0,
            0.0,
        )
        stats.closure(soil_liquid, f"{label}.soil[{index}].liquid", "mass")
        stats.closure(soil_ice, f"{label}.soil[{index}].ice", "mass")
    stats.closure(
        system_energy_closure(
            litter_pre,
            litter_post,
            soil_pre,
            soil_post,
            actual_receipt["q_sw"],
            actual_receipt["q_lw"],
            actual_receipt["sensible"],
            ledger["vapor_energy_out"],
            ledger["vapor_energy_in"],
        ),
        f"{label}.system_energy",
        "energy",
    )
    system_mass_terms = [
        litter_post.total_mass_kg_m2,
        -litter_pre.total_mass_kg_m2,
        ledger["liquid_out"],
        ledger["ice_out"],
        -ledger["liquid_in"],
        -ledger["ice_in"],
    ]
    for before, after in zip(soil_pre, soil_post, strict=True):
        system_mass_terms.extend((after.total_mass_kg_m2, -before.total_mass_kg_m2))
    stats.closure(
        closure_result(system_mass_terms, MASS_ABS_CLOSURE_KG_M2),
        f"{label}.system_mass",
        "mass",
    )
    stats.closure(
        closure_result(
            (actual_receipt["top_litter_debit"], actual_receipt["top_soil_credit"]),
            ENERGY_ABS_CLOSURE_J_M2,
        ),
        f"{label}.top_interface_pair",
        "energy",
    )
    for index, (owner, receiver) in enumerate(
        zip(
            actual_receipt["internal_owner_debits"],
            actual_receipt["internal_receiver_credits"],
            strict=True,
        )
    ):
        stats.closure(
            closure_result((owner, receiver), ENERGY_ABS_CLOSURE_J_M2),
            f"{label}.internal_interface_pair[{index}]",
            "energy",
        )

    events = _sequence(row.get("event_keys"), f"{label}.event_keys")
    allowed = {
        "litter_freeze_transition",
        "litter_melt_transition",
        "litter_capacity",
        "soil_freeze_transition",
        "soil_ice_onset",
    }
    for event_index, event_value in enumerate(events):
        event = _mapping(event_value, f"{label}.event_keys[{event_index}]")
        kind = _text(event.get("kind"), f"{label}.event_keys[{event_index}].kind")
        _require(kind in allowed, f"{label}: unknown event kind {kind}")
        if kind.startswith("soil_"):
            layer = _integer(event.get("layer"), f"{label}.event_keys[{event_index}].layer")
            _require(0 <= layer < len(parameters.soil), f"{label}: event layer out of range")
        stats.events += 1
    event_time = row.get("event_time_s")
    if events:
        _number(event_time, f"{label}.event_time_s")
    else:
        _require(event_time is None, f"{label}: event_time_s without events")
    stats.accepted_steps += 1
    return pre, post, actual_receipt, dt


def _case_map(protocol: dict[str, Any]) -> dict[str, dict[str, Any]]:
    cases = [_mapping(value, "protocol.cases[]") for value in _sequence(protocol.get("cases"), "protocol.cases")]
    result = {_text(case.get("id"), "case.id"): case for case in cases}
    _require(len(result) == len(cases), "duplicate protocol case id")
    return result


def _profile_map(protocol: dict[str, Any]) -> dict[str, dict[str, Any]]:
    profiles = [
        _mapping(value, "protocol.profiles[]")
        for value in _sequence(protocol.get("profiles"), "protocol.profiles")
    ]
    result = {_text(profile.get("id"), "profile.id"): profile for profile in profiles}
    _require(len(result) == len(profiles), "duplicate protocol profile id")
    return result


def _protocol_schedule(case: dict[str, Any]) -> list[dict[str, Any]]:
    _require(_integer(case.get("repeat_days"), "case.repeat_days") == 7, "case must repeat seven days")
    day = [
        _mapping(value, "case.daily_forcing_intervals[]")
        for value in _sequence(case.get("daily_forcing_intervals"), "case.daily_forcing_intervals")
    ]
    _require(len(day) == 24, "case must have 24 daily forcing intervals")
    for hour, forcing in enumerate(day):
        _require(_integer(forcing.get("interval_id"), f"forcing[{hour}].interval_id") == hour + 1, "daily interval id mismatch")
        _require(_number(forcing.get("start_s"), f"forcing[{hour}].start_s") == hour * 3600.0, "daily start mismatch")
        _require(_number(forcing.get("duration_s"), f"forcing[{hour}].duration_s") == 3600.0, "daily duration mismatch")
    return day


def _expected_seed(
    protocol: dict[str, Any], case: dict[str, Any], parameters: ReconstructionParameters
) -> tuple[PhaseState, list[PhaseState]]:
    litter = litter_seed_from_mass_temperature(
        _number(case.get("initial_litter_total_mass_kg_m2"), "case.initial_litter_total_mass_kg_m2"),
        _number(case.get("initial_litter_temperature_k"), "case.initial_litter_temperature_k"),
        parameters.litter_dry_capacity_j_m2_k,
        parameters.litter_capacity_kg_m2,
    )
    soil_temperatures = _sequence(case.get("initial_soil_temperature_k"), "case.initial_soil_temperature_k")
    geometry = _mapping(protocol.get("geometry"), "protocol.geometry")
    soil_masses = _sequence(geometry.get("soil_total_water_kg_m2"), "geometry.soil_total_water_kg_m2")
    _require(
        len(soil_temperatures) == len(parameters.soil) == len(soil_masses),
        "seed soil dimensions mismatch",
    )
    soil = [
        soil_phase_from_mass_temperature(
            _number(mass, f"soil seed mass[{index}]"),
            _number(temperature, f"soil seed temperature[{index}]"),
            soil_parameters,
        )
        for index, (mass, temperature, soil_parameters) in enumerate(
            zip(soil_masses, soil_temperatures, parameters.soil, strict=True)
        )
    ]
    return litter, soil


def _forcing_matches(actual: dict[str, Any], expected: dict[str, Any], label: str) -> None:
    _require(set(actual) == set(expected), f"{label}: forcing keys differ from protocol")
    for key, value in expected.items():
        if isinstance(value, (int, float)) and not isinstance(value, bool):
            _require(_number(actual.get(key), f"{label}.{key}") == float(value), f"{label}.{key} differs from protocol")
        else:
            _require(actual.get(key) == value, f"{label}.{key} differs from protocol")


class CellAccumulator:
    """Bounded-memory reconstruction of one schema-1 or schema-2 cell."""

    def __init__(
        self,
        protocol: dict[str, Any],
        case_id: str,
        parameters: ReconstructionParameters,
        stats: EvidenceStats,
    ) -> None:
        self.protocol = protocol
        self.case_id = case_id
        self.case = _case_map(protocol)[case_id]
        self.parameters = parameters
        self.stats = stats
        self.previous = _expected_seed(protocol, self.case, parameters)
        self.day_schedule = _protocol_schedule(self.case)
        self.intervals: list[dict[str, Any]] = []
        self.current: dict[str, Any] | None = None
        self.initialization_failure: dict[str, Any] | None = None

    @property
    def label(self) -> str:
        return f"{self.case_id}/streaming"

    def observe_seed(self, value: Any) -> None:
        seed = _state_from_json(value, f"{self.label}.seed", self.parameters, self.stats)
        _compare_states(seed, _expected_seed(self.protocol, self.case, self.parameters), self.stats, f"{self.label}.seed_projection")

    def start_interval(self, value: Any) -> None:
        _require(self.current is None, f"{self.label}: nested interval")
        interval = _mapping(value, f"{self.label}.interval_start")
        index = len(self.intervals)
        interval_id = _integer(interval.get("interval_id"), f"{self.label}.interval_id")
        _require(interval_id == index + 1, f"{self.label}: interval lineage is not contiguous")
        _require(interval.get("provider_id") == self.case.get("provider_id"), f"{self.label}: provider lineage mismatch")
        _require(interval.get("area_id") == self.case.get("area_id"), f"{self.label}: area lineage mismatch")
        start = _number(interval.get("start_s"), f"{self.label}.start_s")
        duration = _number(interval.get("duration_s"), f"{self.label}.duration_s")
        _require(start == index * 3600.0 and duration == 3600.0, f"{self.label}: hourly support mismatch")
        forcing = _mapping(interval.get("forcing"), f"{self.label}.forcing")
        _forcing_matches(forcing, self.day_schedule[index % 24], f"{self.label}.forcing")
        self.current = {
            "interval_id": interval_id,
            "start_s": start,
            "duration_s": duration,
            "forcing": forcing,
            "receipt_sum": _zero_receipt(len(self.parameters.soil)),
            "support": 0.0,
            "step_count": 0,
            "trace": [],
        }

    def observe_step(self, value: Any) -> None:
        _require(self.current is not None, f"{self.label}: step outside interval")
        step_index = self.current["step_count"]
        step_pre, step_post, step_receipt, dt = _reconstruct_step(
            value,
            self.current["forcing"],
            _mapping(self.protocol.get("boundary"), "protocol.boundary"),
            self.parameters,
            self.stats,
            f"{self.label}.intervals[{len(self.intervals)}].trace[{step_index}]",
        )
        _compare_states(step_pre, self.previous, self.stats, f"{self.label}.intervals[{len(self.intervals)}].trace[{step_index}].chain_pre")
        self.current["support"] = math.fsum((self.current["support"], dt))
        step = _mapping(value, f"{self.label}.step")
        events = _sequence(step.get("event_keys"), f"{self.label}.event_keys")
        if events:
            event_time = _number(step.get("event_time_s"), f"{self.label}.event_time_s")
            _require(abs(event_time - self.current["support"]) <= 1e-6, f"{self.label}: event time is not the accepted endpoint")
            self.current["trace"].append({"event_keys": events, "event_time_s": event_time})
        _add_receipt_in_place(self.current["receipt_sum"], step_receipt)
        self.current["step_count"] += 1
        self.previous = step_post

    def end_interval(self, value: Any) -> None:
        _require(self.current is not None, f"{self.label}: interval end without start")
        end = _mapping(value, f"{self.label}.interval_end")
        _require(
            _integer(end.get("interval_id"), f"{self.label}.interval_end.interval_id")
            == self.current["interval_id"],
            f"{self.label}: interval end identity mismatch",
        )
        _require(self.current["step_count"] > 0, f"{self.label}: empty accepted trace")
        _require(
            abs(self.current["support"] - self.current["duration_s"])
            <= max(1e-9, 64.0 * math.ulp(self.current["duration_s"])),
            f"{self.label}: trace support mismatch",
        )
        completed = _number(end.get("completed_s"), f"{self.label}.completed_s")
        _require(
            completed == self.current["start_s"] + self.current["duration_s"],
            f"{self.label}: completed_s must be absolute interval endpoint",
        )
        receipt_value = end.get("receipt")
        receipt = _receipt(receipt_value, f"{self.label}.interval_receipt", len(self.parameters.soil))
        _compare_receipts(receipt, self.current["receipt_sum"], self.stats, f"{self.label}.receipt_sum")
        poststate_value = end.get("poststate")
        poststate = _state_from_json(poststate_value, f"{self.label}.poststate", self.parameters, self.stats)
        _compare_states(poststate, self.previous, self.stats, f"{self.label}.terminal_state")
        self.intervals.append(
            {
                "poststate": poststate_value,
                "receipt": receipt_value,
                "trace": self.current["trace"],
            }
        )
        self.stats.intervals += 1
        self.current = None

    def finish(self, metadata: dict[str, Any]) -> tuple[tuple[str, str], dict[str, Any]]:
        _require(self.current is None, f"{self.label}: unterminated interval")
        profile_id = _text(metadata.get("profile_id"), f"{self.label}.profile_id")
        label = f"{self.case_id}/{profile_id}"
        _require(metadata.get("execution_mode") == "correctness_trace", f"{label}: wrong execution mode")
        _require(metadata.get("trace_enabled") is True, f"{label}: trace must be enabled")
        completed_s = _number(metadata.get("completed_s"), f"{label}.completed_s")
        _require(completed_s == len(self.intervals) * 3600.0, f"{label}: top completed_s mismatch")
        if "interval_count" in metadata:
            _require(
                _integer(metadata.get("interval_count"), f"{label}.interval_count") == len(self.intervals),
                f"{label}: terminal interval count mismatch",
            )
        status = metadata.get("status")
        failure = metadata.get("failure")
        if self.initialization_failure is not None:
            failure = _mapping(failure, f"{label}.failure")
            _require(status == "TYPED_FAILURE", f"{label}: initialization failure status")
            _require(not self.intervals and completed_s == 0.0, f"{label}: initialization failure has trajectory")
            _require(metadata.get("trace_equivalence") is False, f"{label}: initialization trace equivalence must be false")
            _require(
                metadata.get("trace_equivalence_status") == "NOT_RUN_INITIALIZATION_FAILED",
                f"{label}: initialization equivalence status",
            )
            _require(failure == self.initialization_failure, f"{label}: initialization failure payload drift")
            _require(failure.get("stage") == "initialization", f"{label}: missing initialization stage")
            code = _text(failure.get("code"), f"{label}.failure.code")
            _require(code in {"NG-E-001", "NG-E-002", "NG-E-003", "NG-E-004"}, f"{label}: unknown error code")
            _text(failure.get("message"), f"{label}.failure.message")
            _require(failure.get("interval_id") is None, f"{label}: initialization has interval identity")
            _require(_number(failure.get("start_s"), f"{label}.failure.start_s") == 0.0, f"{label}: initialization start")
            _require(_number(failure.get("committed_s"), f"{label}.failure.committed_s") == 0.0, f"{label}: initialization commit")
            _require(failure.get("rollback_equal") is True, f"{label}: initialization rollback marker")
        elif status == "SUCCESS":
            _require(metadata.get("trace_equivalence") is True, f"{label}: trace equivalence not established")
            _require(failure is None, f"{label}: success has failure payload")
            _require(len(self.intervals) == 168 and completed_s == 604800.0, f"{label}: incomplete success")
        elif status == "TYPED_FAILURE":
            _require(metadata.get("trace_equivalence") is True, f"{label}: trace equivalence not established")
            failure = _mapping(failure, f"{label}.failure")
            code = _text(failure.get("code"), f"{label}.failure.code")
            _require(code in {"NG-E-001", "NG-E-002", "NG-E-003", "NG-E-004"}, f"{label}: unknown error code")
            _text(failure.get("message"), f"{label}.failure.message")
            _require(failure.get("rollback_equal") is True, f"{label}: failed interval rollback not equal")
            _require(_integer(failure.get("interval_id"), f"{label}.failure.interval_id") == len(self.intervals) + 1, f"{label}: failure interval lineage mismatch")
            _require(_number(failure.get("start_s"), f"{label}.failure.start_s") == completed_s, f"{label}: failure start support mismatch")
            _require(_number(failure.get("committed_s"), f"{label}.failure.committed_s") == completed_s, f"{label}: failure committed_s mismatch")
            _require(len(self.intervals) < 168, f"{label}: failure after complete support")
        else:
            raise ReconstructionError(f"{label}: unknown status {status!r}")
        return (self.case_id, profile_id), {
            "case_id": self.case_id,
            "profile_id": profile_id,
            "status": status,
            "completed_s": completed_s,
            "intervals": self.intervals,
            "failure": failure,
        }


def _endpoint_value(interval: dict[str, Any], field: tuple[str, int | None, str]) -> float:
    owner, index, name = field
    state = _mapping(interval.get("poststate"), "interval.poststate")
    if owner == "litter":
        return _number(_mapping(state.get("litter"), "poststate.litter").get(name), f"litter.{name}")
    soil = _sequence(state.get("soil"), "poststate.soil")
    _require(index is not None and 0 <= index < len(soil), "soil field index")
    return _number(_mapping(soil[index], f"poststate.soil[{index}]").get(name), f"soil[{index}].{name}")


def _reference_screen(
    records: dict[tuple[str, str], dict[str, Any]], protocol: dict[str, Any]
) -> dict[str, Any]:
    acceptance = _mapping(protocol.get("acceptance"), "protocol.acceptance")
    cases = _case_map(protocol)
    profiles = _profile_map(protocol)
    practical = "practical"
    designated = _text(acceptance.get("reference_id"), "acceptance.reference_id")
    references = [profile for profile in profiles if profile != practical]
    _require(len(references) == 4 and designated in references, "reference square/profile ids mismatch")
    spread_fraction = _number(acceptance.get("reference_spread_fraction"), "acceptance.reference_spread_fraction")
    fields: list[tuple[str, int | None, str, float]] = [
        ("litter", None, "liquid_kg_m2", _number(acceptance.get("water_store_kg_m2"), "water budget")),
        ("litter", None, "ice_kg_m2", _number(acceptance.get("water_store_kg_m2"), "water budget")),
        ("litter", None, "temperature_k", _number(acceptance.get("temperature_k"), "temperature budget")),
    ]
    layer_count = len(_sequence(_mapping(protocol.get("geometry"), "geometry").get("soil_layer_depths_m"), "soil depths"))
    for index in range(layer_count):
        fields.extend(
            [
                ("soil", index, "liquid_kg_m2", _number(acceptance.get("water_store_kg_m2"), "water budget")),
                ("soil", index, "ice_kg_m2", _number(acceptance.get("water_store_kg_m2"), "water budget")),
                ("soil", index, "temperature_k", _number(acceptance.get("temperature_k"), "temperature budget")),
            ]
        )
    result: dict[str, Any] = {}
    for case_id in cases:
        cell_records = {profile: records[(case_id, profile)] for profile in profiles}
        if any(record.get("status") != "SUCCESS" for record in cell_records.values()):
            result[case_id] = {"status": "UNRESOLVED", "reason": "one or more required cells failed"}
            continue
        max_u_fraction = 0.0
        max_e_plus_u_fraction = 0.0
        violations: list[str] = []
        for interval_index in range(168):
            for owner, layer, field_name, budget in fields:
                key = (owner, layer, field_name)
                ref_values = [
                    _endpoint_value(_sequence(cell_records[profile].get("intervals"), "intervals")[interval_index], key)
                    for profile in references
                ]
                uncertainty = max(abs(left - right) for left, right in combinations(ref_values, 2))
                error = abs(
                    _endpoint_value(_sequence(cell_records[practical].get("intervals"), "intervals")[interval_index], key)
                    - _endpoint_value(_sequence(cell_records[designated].get("intervals"), "intervals")[interval_index], key)
                )
                max_u_fraction = max(max_u_fraction, uncertainty / budget)
                max_e_plus_u_fraction = max(max_e_plus_u_fraction, (error + uncertainty) / budget)
                if uncertainty > spread_fraction * budget or error + uncertainty > budget:
                    violations.append(f"hour={interval_index + 1}:{owner}[{layer}].{field_name}")

        phase_map = {
            "melt": "melt",
            "freeze": "freeze",
            "evaporation": "liquid_out",
            "sublimation": "ice_out",
            "condensation": "liquid_in",
            "deposition": "ice_in",
        }
        phase_budget = _number(acceptance.get("phase_ledger_kg_m2"), "phase budget")
        phase_profiles: dict[str, dict[str, list[float]]] = {}
        for profile, cell in cell_records.items():
            daily = {name: [0.0] * 7 for name in phase_map}
            for interval_index, interval in enumerate(_sequence(cell.get("intervals"), "intervals")):
                ledger = _mapping(_mapping(interval.get("receipt"), "receipt").get("ledger"), "receipt.ledger")
                for name, ledger_name in phase_map.items():
                    daily[name][interval_index // 24] += _number(ledger.get(ledger_name), f"ledger.{ledger_name}")
            phase_profiles[profile] = daily
        for name in phase_map:
            cumulative = {profile: 0.0 for profile in profiles}
            for day in range(7):
                values = {profile: phase_profiles[profile][name][day] for profile in profiles}
                for profile in profiles:
                    cumulative[profile] += values[profile]
                for kind, sample in (("daily", values), ("prefix", cumulative)):
                    ref_values = [sample[profile] for profile in references]
                    uncertainty = max(abs(left - right) for left, right in combinations(ref_values, 2))
                    error = abs(sample[practical] - sample[designated])
                    max_u_fraction = max(max_u_fraction, uncertainty / phase_budget)
                    max_e_plus_u_fraction = max(max_e_plus_u_fraction, (error + uncertainty) / phase_budget)
                    if uncertainty > spread_fraction * phase_budget or error + uncertainty > phase_budget:
                        violations.append(f"day={day + 1}:{kind}:{name}")

        all_events: dict[str, list[tuple[int, str, int | None, float]]] = {}
        for profile in profiles:
            topology: list[tuple[int, str, int | None, float]] = []
            for interval_index, interval in enumerate(_sequence(cell_records[profile].get("intervals"), "intervals")):
                for step in _sequence(_mapping(interval, "interval").get("trace"), "trace"):
                    step_row = _mapping(step, "step")
                    for event_value in _sequence(step_row.get("event_keys"), "event_keys"):
                        event = _mapping(event_value, "event")
                        topology.append(
                            (
                                interval_index + 1,
                                _text(event.get("kind"), "event.kind"),
                                event.get("layer"),
                                _number(step_row.get("event_time_s"), "event_time_s"),
                            )
                        )
            all_events[profile] = topology
        reference_topology = [event[:3] for event in all_events[references[0]]]
        topology_match = all(
            [event[:3] for event in all_events[profile]] == reference_topology
            for profile in references[1:]
        )
        result[case_id] = {
            "status": "PASS" if not violations else "FAIL",
            "max_reference_uncertainty_budget_fraction": max_u_fraction,
            "max_error_plus_uncertainty_budget_fraction": max_e_plus_u_fraction,
            "violations": violations,
            "event_topology": "MATCH" if topology_match else "UNRESOLVED",
            "event_counts": {profile: len(events) for profile, events in all_events.items()},
            "event_chronology": {
                profile: [
                    {
                        "interval_id": interval_id,
                        "event_time_s": event_time_s,
                        "kind": kind,
                        "layer": layer,
                    }
                    for interval_id, kind, layer, event_time_s in events
                ]
                for profile, events in all_events.items()
            },
        }
    return result


def _capture_ijson_value(events: Any, first: tuple[str, str, Any]) -> Any:
    try:
        from ijson.common import ObjectBuilder
    except ImportError as error:
        raise ReconstructionError("ijson is required for bounded schema-1 parsing") from error
    builder = ObjectBuilder()
    _, first_event, first_value = first
    builder.event(first_event, first_value)
    depth = 1
    for _, event, value in events:
        builder.event(event, value)
        if event in {"start_map", "start_array"}:
            depth += 1
        elif event in {"end_map", "end_array"}:
            depth -= 1
            if depth == 0:
                return builder.value
    raise ReconstructionError("truncated JSON while capturing nested value")


def _open_binary(path: Path) -> Any:
    return gzip.open(path, "rb") if path.suffix == ".gz" else path.open("rb")


def _is_schema2(path: Path) -> bool:
    with _open_binary(path) as stream:
        prefix = stream.read(65_536)
    return b'"record_kind"' in prefix


def _parse_schema1(
    path: Path,
    protocol: dict[str, Any],
    parameters: ReconstructionParameters,
    stats: EvidenceStats,
) -> Iterable[tuple[tuple[str, str], dict[str, Any]]]:
    try:
        import ijson
    except ImportError as error:
        raise ReconstructionError("ijson is required for bounded schema-1 parsing") from error
    with _open_binary(path) as stream:
        events = iter(ijson.parse(stream, multiple_values=True, use_float=True))
        metadata: dict[str, Any] | None = None
        interval: dict[str, Any] | None = None
        accumulator: CellAccumulator | None = None
        case_id: str | None = None
        for item in events:
            prefix, event, value = item
            if prefix == "" and event == "start_map":
                _require(metadata is None and interval is None and accumulator is None, f"{path}: nested root record")
                metadata = {}
            elif prefix == "case_id" and event == "string":
                _require(metadata is not None, f"{path}: case outside record")
                case_id = _text(value, "record.case_id")
                metadata["case_id"] = case_id
            elif prefix in {
                "profile_id",
                "execution_mode",
                "status",
            } and event == "string":
                _require(metadata is not None, f"{path}: scalar outside record")
                metadata[prefix] = value
            elif prefix in {"schema_version"} and event == "number":
                _require(metadata is not None, f"{path}: scalar outside record")
                metadata[prefix] = int(value)
            elif prefix in {"completed_s"} and event == "number":
                _require(metadata is not None, f"{path}: scalar outside record")
                metadata[prefix] = float(value)
            elif prefix in {"trace_enabled", "trace_equivalence"} and event == "boolean":
                _require(metadata is not None, f"{path}: scalar outside record")
                metadata[prefix] = value
            elif prefix == "failure" and event == "null":
                _require(metadata is not None, f"{path}: failure outside record")
                metadata["failure"] = None
            elif prefix == "failure" and event == "start_map":
                _require(metadata is not None, f"{path}: failure outside record")
                metadata["failure"] = _capture_ijson_value(events, item)
            elif prefix == "intervals.item" and event == "start_map":
                _require(case_id is not None and interval is None, f"{path}: interval before case or nested")
                if accumulator is None:
                    accumulator = CellAccumulator(protocol, case_id, parameters, stats)
                interval = {}
            elif prefix.startswith("intervals.item.") and interval is not None:
                relative = prefix.removeprefix("intervals.item.")
                if relative in {"interval_id"} and event == "number":
                    interval[relative] = int(value)
                elif relative in {"start_s", "duration_s", "completed_s"} and event == "number":
                    interval[relative] = float(value)
                elif relative in {"provider_id", "area_id"} and event == "string":
                    interval[relative] = value
                elif relative == "forcing" and event == "start_map":
                    interval["forcing"] = _capture_ijson_value(events, item)
                elif relative == "poststate" and event == "start_map":
                    interval["poststate"] = _capture_ijson_value(events, item)
                elif relative == "receipt" and event == "start_map":
                    interval["receipt"] = _capture_ijson_value(events, item)
                elif relative == "trace" and event == "start_array":
                    accumulator.start_interval(interval)
                elif relative == "trace.item" and event == "start_map":
                    accumulator.observe_step(_capture_ijson_value(events, item))
            elif prefix == "intervals.item" and event == "end_map":
                _require(accumulator is not None and interval is not None, f"{path}: interval end without start")
                accumulator.end_interval(interval)
                interval = None
            elif prefix == "seed" and event == "start_map":
                _require(case_id is not None, f"{path}: seed before case")
                if accumulator is None:
                    accumulator = CellAccumulator(protocol, case_id, parameters, stats)
                accumulator.observe_seed(_capture_ijson_value(events, item))
            elif prefix == "" and event == "end_map":
                _require(metadata is not None and case_id is not None and accumulator is not None, f"{path}: incomplete root")
                _require(metadata.get("schema_version") == 1, f"{path}: expected schema version1")
                yield accumulator.finish(metadata)
                metadata = None
                interval = None
                accumulator = None
                case_id = None
        _require(metadata is None and interval is None and accumulator is None, f"{path}: truncated schema-1 record")


def _parse_schema2(
    path: Path,
    protocol: dict[str, Any],
    parameters: ReconstructionParameters,
    stats: EvidenceStats,
) -> Iterable[tuple[tuple[str, str], dict[str, Any]]]:
    accumulator: CellAccumulator | None = None
    cell_key: tuple[str, str] | None = None
    current_interval: int | None = None
    for record in _iter_jsonl(path):
        kind = _text(record.get("record_kind"), f"{path}.record_kind")
        record_key = (
            _text(record.get("case_id"), f"{path}.case_id"),
            _text(record.get("profile_id"), f"{path}.profile_id"),
        )
        if kind == "cell_start":
            _require(accumulator is None and cell_key is None, f"{path}: nested cell")
            _require(_integer(record.get("schema_version"), f"{path}.schema_version") == 2, f"{path}: schema version")
            accumulator = CellAccumulator(protocol, record_key[0], parameters, stats)
            if record.get("seed") is None:
                accumulator.initialization_failure = _mapping(
                    record.get("initialization_failure"), f"{path}.initialization_failure"
                )
            else:
                _require(
                    record.get("initialization_failure") is None,
                    f"{path}: seeded cell has initialization failure",
                )
                accumulator.observe_seed(record.get("seed"))
            cell_key = record_key
        else:
            _require(accumulator is not None and cell_key == record_key, f"{path}: record outside active cell")
            if kind == "interval_start":
                _require(current_interval is None, f"{path}: nested interval")
                current_interval = _integer(record.get("interval_id"), f"{path}.interval_id")
                accumulator.start_interval(record)
            elif kind == "step":
                _require(
                    current_interval == _integer(record.get("interval_id"), f"{path}.interval_id"),
                    f"{path}: step interval identity mismatch",
                )
                accumulator.observe_step(record.get("trace"))
            elif kind == "interval_end":
                _require(
                    current_interval == _integer(record.get("interval_id"), f"{path}.interval_id"),
                    f"{path}: interval end identity mismatch",
                )
                accumulator.end_interval(record)
                current_interval = None
            elif kind == "cell_end":
                _require(current_interval is None, f"{path}: cell ended inside interval")
                yield accumulator.finish(record)
                accumulator = None
                cell_key = None
            else:
                raise ReconstructionError(f"{path}: unknown record_kind {kind!r}")
    _require(accumulator is None and cell_key is None and current_interval is None, f"{path}: truncated schema-2 stream")


def reconstruct_raw(protocol_path: Path, raw_paths: Sequence[Path]) -> dict[str, Any]:
    protocol = _load_json(protocol_path)
    cases = _case_map(protocol)
    profiles = _profile_map(protocol)
    parameters = _parameters_from_protocol(protocol)
    expected_cells = {(case, profile) for case in cases for profile in profiles}
    records: dict[tuple[str, str], dict[str, Any]] = {}
    stats = EvidenceStats()
    _require(raw_paths, "at least one raw input is required")
    schemas: dict[str, int] = {}
    for raw_path in raw_paths:
        schema = 2 if _is_schema2(raw_path) else 1
        schemas[str(raw_path)] = schema
        parser = _parse_schema2 if schema == 2 else _parse_schema1
        for key, record in parser(raw_path, protocol, parameters, stats):
            _require(key in expected_cells, f"unexpected raw cell {key}")
            _require(key not in records, f"duplicate terminal raw cell {key}")
            records[key] = record
    _require(set(records) == expected_cells, "missing raw cells")
    return {
        "status": "PASS",
        "protocol": str(protocol_path),
        "raw": [str(path) for path in raw_paths],
        "raw_schema_versions": schemas,
        "records": len(records),
        "cells": [
            {
                "case_id": key[0],
                "profile_id": key[1],
                "status": records[key]["status"],
                "completed_s": records[key]["completed_s"],
                "interval_count": len(records[key]["intervals"]),
                "failure": records[key]["failure"],
            }
            for key in sorted(records)
        ],
        "intervals": stats.intervals,
        "accepted_fine_steps": stats.accepted_steps,
        "events": stats.events,
        "comparisons": stats.comparisons,
        "max_ratio": stats.max_ratio,
        "max_ratio_label": stats.max_ratio_label,
        "max_abs_mass_residual_kg_m2": stats.max_abs_mass_residual_kg_m2,
        "max_abs_energy_residual_j_m2": stats.max_abs_energy_residual_j_m2,
        "max_abs_temperature_residual_k": stats.max_abs_temperature_residual_k,
        "screens": _reference_screen(records, protocol),
    }


def _assert_close(actual: float, expected: float, tolerance: float = 1e-10) -> None:
    if not math.isclose(actual, expected, rel_tol=tolerance, abs_tol=tolerance):
        raise AssertionError(f"{actual!r} != {expected!r}")


def self_test() -> dict[str, object]:
    depth = 0.02
    dry_capacity = litter_dry_capacity_j_m2_k(depth, 100.0, 1_500.0)
    capacity = litter_capacity_kg_m2(depth)
    _assert_close(capacity, 2.4)

    litter_states = [
        litter_seed_from_mass_temperature(0.0, 283.0, dry_capacity, capacity),
        litter_seed_from_mass_temperature(0.8, 268.0, dry_capacity, capacity),
        litter_seed_from_mass_temperature(0.8, 280.0, dry_capacity, capacity),
        litter_inverse(0.8, 0.3 * LF_J_KG, dry_capacity, capacity),
    ]
    for state in litter_states:
        inverted = litter_inverse(
            state.total_mass_kg_m2, state.enthalpy_j_m2, dry_capacity, capacity
        )
        _assert_close(inverted.liquid_kg_m2, state.liquid_kg_m2, 1e-9)
        _assert_close(inverted.ice_kg_m2, state.ice_kg_m2, 1e-9)
        _assert_close(inverted.temperature_k, state.temperature_k, 1e-9)

    soil = SoilParameters(0.1, 0.45, 2_000_000.0, 0.2, 4.0, 2.5, 0.2)
    soil_states = [
        soil_phase_from_mass_temperature(20.0, 268.0, soil),
        soil_phase_from_mass_temperature(20.0, TF_K, soil),
        soil_phase_from_mass_temperature(20.0, 280.0, soil),
    ]
    for state in soil_states:
        inverted = soil_inverse(state.total_mass_kg_m2, state.enthalpy_j_m2, soil)
        _assert_close(inverted.temperature_k, state.temperature_k, 2e-9)
        _assert_close(inverted.liquid_kg_m2, state.liquid_kg_m2, 2e-7)
        _assert_close(inverted.ice_kg_m2, state.ice_kg_m2, 2e-7)
        conductivity = soil_conductivity_w_m_k(state, soil)
        _require(math.isfinite(conductivity) and conductivity > 0.0, "bad soil k")

    conductance = neutral_ground_conductance_m_s(2.0, 2.0, 0.0, 0.1, 0.01, 0.0)
    wet = litter_seed_from_mass_temperature(0.8, 280.0, dry_capacity, capacity)
    wet_fluxes = litter_phase_vapor_fluxes(wet, capacity, 278.3044818699548, 0.009, 101_325.0, conductance)
    _require(wet_fluxes[0].mass_outward_kg_m2_s < 0.0, "wet humid case must condense")
    frozen = litter_seed_from_mass_temperature(0.8, 268.0, dry_capacity, capacity)
    frozen_fluxes = litter_phase_vapor_fluxes(frozen, capacity, 265.15224093497744, 0.004, 101_325.0, conductance)
    _require(frozen_fluxes[1].mass_outward_kg_m2_s < 0.0, "cold humid case must deposit")
    dry = litter_seed_from_mass_temperature(0.0, 283.0, dry_capacity, capacity)
    dry_fluxes = litter_phase_vapor_fluxes(dry, capacity, 281.0, 0.003, 101_325.0, conductance)
    _assert_close(sum(flux.mass_outward_kg_m2_s for flux in dry_fluxes), 0.0)

    removed_mass = 0.01
    removed_enthalpy = removed_mass * h_vapor(wet.temperature_k)
    synthetic_post = litter_inverse(
        wet.total_mass_kg_m2 - removed_mass,
        wet.enthalpy_j_m2 - removed_enthalpy,
        dry_capacity,
        capacity,
    )
    mass_check = litter_mass_closure(
        wet, synthetic_post, removed_mass, 0.0, 0.0, 0.0
    )
    energy_check = litter_energy_closure(
        wet, synthetic_post, 0.0, 0.0, 0.0, removed_enthalpy, 0.0, 0.0
    )
    _require(mass_check.passed and energy_check.passed, "synthetic closure failed")

    return {
        "status": "PASS",
        "litter_capacity_kg_m2": capacity,
        "neutral_ground_conductance_m_s": conductance,
        "wet_initial_vapor_kg_m2_s": sum(
            flux.mass_outward_kg_m2_s for flux in wet_fluxes
        ),
        "frozen_initial_vapor_kg_m2_s": sum(
            flux.mass_outward_kg_m2_s for flux in frozen_fluxes
        ),
        "soil_roundtrips": len(soil_states),
        "litter_roundtrips": len(litter_states),
        "mass_closure": asdict(mass_check),
        "energy_closure": asdict(energy_check),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="run deterministic elementary constitutive and closure checks",
    )
    parser.add_argument("--protocol", type=Path, help="frozen campaign protocol JSON")
    parser.add_argument(
        "--raw",
        type=Path,
        action="append",
        help="correctness JSONL or JSONL.gz; repeat to combine schema-1 and schema-2 custody",
    )
    parser.add_argument("--output", type=Path, help="write reconstruction JSON here")
    args = parser.parse_args()
    if args.self_test:
        _require(args.protocol is None and args.raw is None, "--self-test cannot be combined with raw input")
        result = self_test()
    else:
        if args.protocol is None or args.raw is None:
            parser.error("--protocol and --raw are required unless --self-test is used")
        result = reconstruct_raw(args.protocol, args.raw)
    encoded = json.dumps(result, indent=2, sort_keys=True) + "\n"
    if args.output is None:
        print(encoded, end="")
    else:
        args.output.write_text(encoded, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
