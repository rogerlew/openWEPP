#!/usr/bin/env python3
"""Independent Native-B raw spectral/time-domain oracle.

This is intentionally non-result-bearing until a root-frozen manifest supplies
the exact input, output, and source identities.  It contains no Rust imports,
no historical-reference imports, and no production terminal-state constants.
"""
from __future__ import annotations

import argparse
import copy
import importlib.util
import hashlib
import json
import math
from math import exp, log, log10, sin, cos, pi
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from scipy.interpolate import BarycentricInterpolator
from scipy.integrate import solve_ivp

SIGMA = 5.6703744191844294e-8
H = 6.62607015e-34
C = 299792458.0
KB = 1.380649e-23
TF = 273.15
EXPECTED_RAW_BASIS = "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7"
EXPECTED_THERMAL = "a6900d2ef80de17c857dbdeb319e71dac025e1e436c737706b5e26f0af662712"


@dataclass(frozen=True)
class FrozenCase:
    source_commit: str
    source_diff_sha256: str
    input_path: Path
    input_sha256: str
    output_path: Path | None
    output_sha256: str | None
    thermal_path: Path
    raw_basis_sha256: str
    comparison_tolerances: dict


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def unique_object(pairs: list[tuple[str, object]]) -> dict:
    """JSON object hook: duplicate keys are evidence corruption, never overwrite."""
    out: dict = {}
    for key, value in pairs:
        if key in out:
            raise ValueError(f"duplicate JSON key: {key}")
        out[key] = value
    return out


def load_json(path: Path) -> dict:
    value = json.loads(path.read_text(), object_pairs_hook=unique_object)
    if not isinstance(value, dict):
        raise ValueError(f"JSON object required: {path}")
    return value


def finite_number(value: object, label: str) -> float:
    # bool is an int in Python but never an admitted JSON number here.
    if type(value) not in (int, float) or not math.isfinite(value):
        raise ValueError(f"finite non-bool number required: {label}")
    return float(value)


def finite_tree(value: object, label: str = "root") -> None:
    if isinstance(value, dict):
        for key, child in value.items():
            finite_tree(child, f"{label}.{key}")
    elif isinstance(value, list):
        for index, child in enumerate(value):
            finite_tree(child, f"{label}[{index}]")
    elif type(value) in (int, float):
        finite_number(value, label)


def frozen_case(path: Path) -> FrozenCase:
    """Load only an explicitly complete root-issued fixture manifest."""
    raw = load_json(path)
    required = {
        "source_commit", "source_diff_sha256", "input_path", "input_sha256",
        "thermal_path", "raw_basis_sha256", "comparison_tolerances",
    }
    optional = {"output_path", "output_sha256"}
    unknown = set(raw) - required - optional
    missing = required - set(raw)
    if unknown or missing or ("output_path" in raw) != ("output_sha256" in raw):
        raise ValueError(f"frozen manifest keys: missing={sorted(missing)} unknown={sorted(unknown)}")
    case = FrozenCase(**{**raw, "input_path": Path(raw["input_path"]),
                         "output_path": None if "output_path" not in raw else Path(raw["output_path"]),
                         "output_sha256": raw.get("output_sha256"), "thermal_path": Path(raw["thermal_path"])})
    for name in ("source_diff_sha256", "input_sha256", "raw_basis_sha256"):
        value = getattr(case, name)
        if len(value) != 64 or any(ch not in "0123456789abcdef" for ch in value):
            raise ValueError(f"invalid {name}")
    if case.raw_basis_sha256 != EXPECTED_RAW_BASIS:
        raise ValueError("unexpected raw basis identity")
    items = ((case.input_path, case.input_sha256), (case.thermal_path, EXPECTED_THERMAL))
    if case.output_path is not None:
        if case.output_sha256 is None or len(case.output_sha256) != 64 or any(ch not in "0123456789abcdef" for ch in case.output_sha256):
            raise ValueError("invalid output_sha256")
        items += ((case.output_path, case.output_sha256),)
    for item, expected in items:
        if not item.is_file() or sha256(item) != expected:
            raise ValueError(f"identity failure: {item}")
    require_keys(case.comparison_tolerances,
                 {"mass_kg_m2", "energy_j_m2", "age_moment_kg_day_m2"},
                 "comparison_tolerances")
    for key, value in case.comparison_tolerances.items():
        if finite_number(value, f"comparison_tolerances.{key}") <= 0.:
            raise ValueError("positive frozen comparison tolerance")
    return case


def planck_exitance_um(temperature_k: float, wavelength_um: np.ndarray) -> np.ndarray:
    """Planck exitance: positivity is physical; material fit bounds are external."""
    if not np.isfinite(temperature_k) or temperature_k <= 0.0:
        raise ValueError("nonpositive Planck temperature")
    wavelength_m = wavelength_um * 1.0e-6
    x = H * C / (wavelength_m * KB * temperature_k)
    return 2.0 * np.pi * H * C**2 * 1.0e-6 / wavelength_m**5 / np.expm1(x)


@dataclass(frozen=True)
class RawThermalBasis:
    """Cached independent raw support: 4,336 wavelengths and 33 mass nodes."""
    mass: np.ndarray
    wavelength_um: np.ndarray
    weight_um: np.ndarray
    factors: np.ndarray
    mass_interpolator: BarycentricInterpolator
    temperature_nodes_k: np.ndarray
    material_integrals: BarycentricInterpolator
    sky_integral_cache: dict

    @classmethod
    def load(cls, path: Path) -> "RawThermalBasis":
        if sha256(path) != EXPECTED_THERMAL:
            raise ValueError("thermal source identity")
        with np.load(path, allow_pickle=False) as archive:
            mass, nodes, result = archive["mass"], archive["nodes"], archive["result"]
        if (mass.shape, nodes.shape, result.shape) != ((33,), (4336, 2), (4336, 2, 33, 4)):
            raise ValueError("raw thermal shape")
        if not all(a.dtype.str == "<f8" and a.flags.c_contiguous and np.isfinite(a).all()
                   for a in (mass, nodes, result)):
            raise ValueError("raw thermal representation")
        # Oracle preparation is deliberately unlike runtime's 17-node/truncated
        # Chebyshev response: full raw 33-mass barycentric factors and a 25-node
        # Planck table over the entire admitted sky/material range.
        # Chebyshev--Lobatto material preparation on its admitted 265--320 K
        # domain.  Contract wavelength/factor data once, before RHS calls.
        temperatures = 292.5 + 27.5 * np.cos(np.pi * np.arange(25) / 24.)
        factors = result[:, 1, :, :3]
        integrals = np.array([np.c_[np.einsum("w,wmc,w->mc", nodes[:, 1], factors,
                                               planck_exitance_um(t, nodes[:, 0])),
                                      np.full((33, 1), np.dot(nodes[:, 1], planck_exitance_um(t, nodes[:, 0])))] for t in temperatures])
        return cls(mass, nodes[:, 0], nodes[:, 1], result[:, 1, :, :3],
                   BarycentricInterpolator(mass, np.eye(33)), temperatures,
                   BarycentricInterpolator(temperatures, integrals), {})

    def material_integral(self, temperature_k: float, mass: float) -> np.ndarray:
        if not 265. <= temperature_k <= 320.:
            raise ValueError("25-node oracle Planck preparation domain")
        return np.einsum("mc,m->c", self.material_integrals(temperature_k), self.mass_interpolator(mass))

    def sky_integral(self, lw_down_w_m2: float, mass: float) -> np.ndarray:
        if lw_down_w_m2 == 0.:
            return np.zeros(3)
        # Sky is not a material fit. Evaluate direct Planck at actual Tsky and
        # cache full raw contractions per forcing, with no imposed sky bound.
        if lw_down_w_m2 not in self.sky_integral_cache:
            sky = planck_exitance_um((lw_down_w_m2 / SIGMA) ** .25, self.wavelength_um)
            self.sky_integral_cache[lw_down_w_m2] = np.c_[np.einsum("w,wmc,w->mc", self.weight_um, self.factors, sky),
                                                            np.full((33, 1), np.dot(self.weight_um, sky))]
        return np.einsum("mc,m->c", self.sky_integral_cache[lw_down_w_m2], self.mass_interpolator(mass))

    def fluxes(self, covered_mass: float, cover: float, snow_k: float,
               litter_k: float, lw_down_w_m2: float) -> tuple[float, float]:
        """All-node signed snow/litter LW; sky has no emission-fit material bound."""
        if not (0.0 < cover <= 0.04 and 4.0 <= covered_mass <= 11.0):
            raise ValueError("cold material/cover domain")
        if not (265.0 <= snow_k < TF and 265.0 <= litter_k <= 320.0):
            raise ValueError("cold material temperature domain")
        if not np.isfinite(lw_down_w_m2) or lw_down_w_m2 < 0.0:
            raise ValueError("LW domain")
        # LW=0 has the admitted analytic limit B_sky=0; no epsilon/clamp.
        sky = self.sky_integral(lw_down_w_m2, covered_mass)
        snow = self.material_integral(snow_k, covered_mass)
        litter = self.material_integral(litter_k, covered_mass)
        a_sky, b_sky, c_sky, e_sky = sky
        a_snow, b_snow, c_snow, _ = snow
        a_litter, b_litter, c_litter, e_litter = litter
        snow_lw = cover * (a_sky - a_snow + c_litter - c_snow)
        # .96 terms are already included in raw b/c definitions; direct form
        # retains the analytic bare-litter exchange exactly once.
        litter_lw = .96 * (lw_down_w_m2 - SIGMA * litter_k**4) + cover * (b_sky - .96 * e_sky - b_litter + .96 * e_litter - c_litter + c_snow)
        return float(snow_lw), float(litter_lw)


@dataclass(frozen=True)
class ColdForcing:
    air_k: float
    humidity_kg_kg: float
    pressure_pa: float
    wind_m_s: float
    reference_height_m: float
    displacement_m: float
    momentum_roughness_m: float
    ground_roughness_m: float
    lw_down_w_m2: float
    cover: float
    covered_mass_kg_m2: float
    contact_resistance_m2_k_w: float
    litter_heat_capacity_j_m2_k: float
    soil_heat_capacity_j_m2_k: np.ndarray
    soil_resistance_m2_k_w: np.ndarray
    soil_water_kg_m2: np.ndarray


def qsat_ice(temperature_k: float, pressure_pa: float) -> float:
    """Independent ice saturation conversion used by the cold vapor receiver."""
    ln_e = 9.550426 - 5723.265 / temperature_k + 3.53068 * log(temperature_k) - .00728332 * temperature_k
    e = exp(ln_e)
    if not 0.0 < e < pressure_pa:
        raise ValueError("ice saturation pressure")
    return .622 * e / (pressure_pa - .378 * e)


def snow_conductivity(temperature_k: float, pressure_pa: float) -> float:
    r = 273.16 / (temperature_k + .01)
    es = 610.71 * 10.0 ** (-9.09718 * (r - 1.) - 3.56654 * log10(r) + .876793 * (1. - 1. / r))
    latent = 2.5e6 - 2955.73 * (temperature_k - TF) + 333600. + 166.67 * (TF - temperature_k)
    k = 4.186798188 * .0077 * .1**2 + latent * .65 * 101324.6 / pressure_pa * r**-14 * 1e-4 * 18.0153 / 28.9644 * es / (pressure_pa - es)
    if not np.isfinite(k) or k <= 0.0:
        raise ValueError("snow conductivity")
    return k


def soil_temperature(enthalpy_j_m2: np.ndarray, total_capacity_j_m2_k: np.ndarray,
                     water_kg_m2: np.ndarray) -> np.ndarray:
    """NG36 thawed-soil inverse on the native latent reference."""
    return TF + (enthalpy_j_m2 - 333600. * water_kg_m2) / total_capacity_j_m2_k


def cold_rhs(basis: RawThermalBasis, forcing: ColdForcing):
    """Build independent extensive-state RHS: S,Hsnow,Hlitter,Hsoil[10], integrals."""
    if any(x.shape != (10,) for x in (forcing.soil_heat_capacity_j_m2_k,
                                      forcing.soil_resistance_m2_k_w,
                                      forcing.soil_water_kg_m2)):
        raise ValueError("cold support requires ten soil layers")
    if forcing.contact_resistance_m2_k_w <= 0.0 or forcing.litter_heat_capacity_j_m2_k <= 0.0:
        raise ValueError("cold resistance/capacity")
    ustar = .4 * forcing.wind_m_s / log((forcing.reference_height_m - forcing.displacement_m) / forcing.momentum_roughness_m)
    transfer = forcing.pressure_pa / (287.05 * forcing.air_k) * ustar
    # r23 snow neutral conductance is its own supported law, not bare-ground g.
    snow_transfer = forcing.pressure_pa / (287.05 * forcing.air_k) * forcing.cover * .16 * forcing.wind_m_s / log(1000.)**2
    bare_transfer = transfer * .4 / .13 * (forcing.ground_roughness_m * ustar / 1.5e-5) ** (-.45)
    def rhs(_t: float, y: np.ndarray) -> np.ndarray:
        snow_mass, snow_h, litter_h = y[:3]
        if snow_mass <= 0.0:
            raise ValueError("phase/disappearance outside first-cold support")
        snow_k = TF + snow_h / (2100. * snow_mass)
        litter_k = TF + litter_h / forcing.litter_heat_capacity_j_m2_k
        # H is relative to Tf.  Keep the explicit Cdry + cw*M inverse here so
        # a future caller cannot silently drop liquid heat capacity.
        soil_k = soil_temperature(y[3:13], forcing.soil_heat_capacity_j_m2_k, forcing.soil_water_kg_m2)
        if not (265. <= snow_k < TF and 265. <= litter_k <= 320. and np.all(soil_k > TF)):
            raise ValueError("cold state domain")
        covered_mass = snow_mass / forcing.cover
        snow_lw, litter_lw = basis.fluxes(covered_mass, forcing.cover, snow_k, litter_k, forcing.lw_down_w_m2)
        vapor = snow_transfer * (forcing.humidity_kg_kg - qsat_ice(snow_k, forcing.pressure_pa))
        snow_sensible = snow_transfer * 1004.64 * (forcing.air_k - snow_k)
        vapor_heat = (333600. + 2501000. + 1846. * ((snow_k if vapor < 0. else forcing.air_k) - TF)) * vapor
        contact = 2. * forcing.cover * (litter_k - snow_k) / (forcing.contact_resistance_m2_k_w + covered_mass / 100. / snow_conductivity(snow_k, forcing.pressure_pa))
        faces = np.r_[(litter_k - soil_k[0]) / (forcing.contact_resistance_m2_k_w + forcing.soil_resistance_m2_k_w[0]),
                      2. * (soil_k[:-1] - soil_k[1:]) / (forcing.soil_resistance_m2_k_w[:-1] + forcing.soil_resistance_m2_k_w[1:]), 0.]
        litter_sensible = (1. - forcing.cover) * bare_transfer * 1004.64 * (forcing.air_k - litter_k)
        # State plus gross frost,sublimation,Vin,Vout,LW_s,LW_l,sensible_s,sensible_l,contact,faces,age-moment.
        return np.r_[vapor, snow_lw + snow_sensible + vapor_heat + contact,
                     litter_lw + litter_sensible - contact - faces[0], -np.diff(faces),
                     max(vapor, 0.), max(-vapor, 0.), max(vapor_heat, 0.), max(-vapor_heat, 0.),
                     snow_lw, litter_lw, snow_sensible, litter_sensible, contact, faces[:10],
                     snow_mass / 86400. + min(vapor, 0.) * y[-1] / snow_mass]
    return rhs


def integrate_occupied_clock(basis: RawThermalBasis, forcing: ColdForcing, initial: np.ndarray,
                             max_step_s: float) -> np.ndarray:
    """Independent DOP853 carry; callers apply endpoint P/H/cover exactly once."""
    if initial.shape != (33,) or max_step_s not in (10.0, 3.0):
        raise ValueError("oracle state/refinement contract")
    result = solve_ivp(cold_rhs(basis, forcing), (0., 1800.), initial, method="DOP853",
                       rtol=3e-13, atol=1e-14, max_step=max_step_s)
    if not result.success or result.t[-1] != 1800.:
        raise ValueError(f"DOP853 failure: {result.message}")
    return result.y[:, -1]


def apply_right_endpoint(state: np.ndarray, receipt_mass_kg_m2: float,
                         receipt_enthalpy_j_m2: float) -> np.ndarray:
    """The sole material credit for a sealed RightEndpoint dry receipt."""
    if state.shape != (33,) or receipt_mass_kg_m2 < 0. or not np.isfinite(receipt_enthalpy_j_m2):
        raise ValueError("endpoint material")
    if receipt_mass_kg_m2 == 0. and receipt_enthalpy_j_m2 != 0.:
        raise ValueError("zero endpoint caloric receipt")
    out = state.copy()
    out[0] += receipt_mass_kg_m2
    out[1] += receipt_enthalpy_j_m2
    return out


def snow_closure(pre_mass: float, post_mass: float, endpoint_mass: float,
                 frost: float, sublimation: float, pre_h: float, post_h: float,
                 endpoint_h: float, vapor_in: float, vapor_out: float, sw: float,
                 lw: float, sensible: float, contact: float) -> tuple[float, float]:
    """NG36 receiver residuals; used for sink evidence and corruption controls."""
    return (post_mass - pre_mass - endpoint_mass - frost + sublimation,
            post_h - pre_h - endpoint_h - vapor_in + vapor_out - sw - lw - sensible - contact)


def require_keys(value: object, keys: set[str], label: str) -> dict:
    if not isinstance(value, dict) or set(value) != keys:
        got = sorted(value) if isinstance(value, dict) else type(value).__name__
        raise ValueError(f"{label} closed schema: {got}")
    return value


SNOW_STATE_KEYS = {"mass_kg_m2", "enthalpy_j_m2", "temperature_k", "thickness_m", "density_kg_m3", "age_days"}
COVER_KEYS = {"fraction", "history_kg_m2", "prior_drainage_kg_m2", "shape_exponent", "sigma_topo_m", "next_clock"}
CLOCK_KEYS = {"identity", "request_interval_id", "thermal_interval_id", "cover_proposal_id", "pre_snow", "post_snow", "pre_cover", "post_cover", "endpoint_receipt", "ground", "snow", "radiation"}
SNOW_FLUX_KEYS = {"frost_kg_m2", "sublimation_kg_m2", "vapor_in_j_m2", "vapor_out_j_m2", "sw_j_m2", "lw_j_m2", "sensible_in_j_m2", "contact_in_j_m2"}
GROUND_KEYS = {"pre_state", "post_state", "ledger", "top_litter_debit_j_m2", "top_soil_credit_j_m2", "internal_owner_debits_j_m2", "internal_receiver_credits_j_m2", "soil_melt_kg_m2", "soil_freeze_kg_m2", "snow_contact_out_j_m2"}


def snow_state(value: object, label: str) -> dict | None:
    if value is None:
        return None
    state = require_keys(value, SNOW_STATE_KEYS, label)
    if not all(type(x) in (int, float) and np.isfinite(x) for x in state.values()):
        raise ValueError(f"{label} finite fields")
    if state["mass_kg_m2"] <= 0. or state["density_kg_m3"] != 100.:
        raise ValueError(f"{label} material")
    if state["thickness_m"] != state["mass_kg_m2"] / 100.:
        raise ValueError(f"{label} tile thickness")
    if not (265. <= state["temperature_k"] < TF):
        raise ValueError(f"{label} temperature")
    return state


def check_v2_cold_sink(sink: dict) -> list[dict]:
    """Strictly admit V2 cold operands before any independent comparison."""
    cold = sink.get("cold_snow")
    cold = require_keys(cold, {"control", "raw_basis_sha256", "initial_snow", "final_snow", "initial_cover", "final_cover", "clocks", "snow_residuals", "combined_residuals"}, "cold_snow")
    if sink.get("version") != 2 or cold["control"] != "ASSUMED_FOR_EXECUTION" or cold["raw_basis_sha256"] != EXPECTED_RAW_BASIS:
        raise ValueError("V2 cold header/custody")
    snow_state(cold["initial_snow"], "initial_snow")
    snow_state(cold["final_snow"], "final_snow")
    require_keys(cold["initial_cover"], COVER_KEYS, "initial_cover")
    require_keys(cold["final_cover"], COVER_KEYS, "final_cover")
    clocks = cold["clocks"]
    if not isinstance(clocks, list) or len(clocks) != 48:
        raise ValueError("V2 cold clock count")
    prior_end = None
    for number, clock in enumerate(clocks):
        clock = require_keys(clock, CLOCK_KEYS, f"clock[{number}]")
        identity = require_keys(clock["identity"], {"tile", "provider", "ordinal", "exact_start_seconds", "exact_end_seconds"}, f"clock[{number}].identity")
        if identity["ordinal"] != number or identity["exact_end_seconds"] - identity["exact_start_seconds"] != 1800:
            raise ValueError(f"clock[{number}] chronology")
        if prior_end is not None and identity["exact_start_seconds"] != prior_end:
            raise ValueError(f"clock[{number}] continuity")
        prior_end = identity["exact_end_seconds"]
        before, after = snow_state(clock["pre_snow"], f"clock[{number}].pre_snow"), snow_state(clock["post_snow"], f"clock[{number}].post_snow")
        require_keys(clock["pre_cover"], COVER_KEYS, f"clock[{number}].pre_cover")
        require_keys(clock["post_cover"], COVER_KEYS, f"clock[{number}].post_cover")
        ground, flux = require_keys(clock["ground"], GROUND_KEYS, f"clock[{number}].ground"), require_keys(clock["snow"], SNOW_FLUX_KEYS, f"clock[{number}].snow")
        if any(type(flux[k]) not in (int, float) or not np.isfinite(flux[k]) for k in SNOW_FLUX_KEYS):
            raise ValueError(f"clock[{number}] snow finite")
        if flux["frost_kg_m2"] < 0. or flux["sublimation_kg_m2"] < 0. or flux["vapor_in_j_m2"] < 0. or flux["vapor_out_j_m2"] < 0.:
            raise ValueError(f"clock[{number}] gross vapor")
        if flux["contact_in_j_m2"] != ground["snow_contact_out_j_m2"]:
            raise ValueError(f"clock[{number}] paired contact")
        if before is None and clock["radiation"] is not None:
            raise ValueError(f"clock[{number}] absent radiation")
        if before is not None and clock["radiation"] is None:
            raise ValueError(f"clock[{number}] missing radiation")
        if before is not None:
            if after is None:
                raise ValueError(f"clock[{number}] unsupported disappearance")
            receipt = clock["endpoint_receipt"]
            p = 0. if receipt is None else receipt["mass_kg_m2"]
            hp = 0. if receipt is None else receipt["enthalpy_j_m2"]
            mass_residual, energy_residual = snow_closure(before["mass_kg_m2"], after["mass_kg_m2"], p, flux["frost_kg_m2"], flux["sublimation_kg_m2"], before["enthalpy_j_m2"], after["enthalpy_j_m2"], hp, flux["vapor_in_j_m2"], flux["vapor_out_j_m2"], flux["sw_j_m2"], flux["lw_j_m2"], flux["sensible_in_j_m2"], flux["contact_in_j_m2"])
            if abs(mass_residual) > 1e-9 or abs(energy_residual) > 1e-6:
                raise ValueError(f"clock[{number}] independently reconstructed snow closure")
    return clocks


def extract_v2_control(input_wire: dict) -> tuple[dict, dict, list[dict]]:
    """Bind closed NG36/NP16 V2 input operands, without date/ordinal selection."""
    require_keys(input_wire, {"schema", "version", "run_binding", "lane", "initial", "hydraulics", "plant_free", "cold_support", "days"}, "SuppliedNativeGroundRunV2")
    if input_wire["schema"] != "openwepp.supplied-native-ground" or input_wire["version"] != 2:
        raise ValueError("V2 input header")
    support = input_wire["cold_support"]
    require_keys(support, {"support_id", "material", "site", "raw_basis"}, "cold_support")
    if support["raw_basis"]["sha256"] != EXPECTED_RAW_BASIS or support["material"] != {"density_kg_m3": 100.0, "grain_radius_um": 100.0}:
        raise ValueError("cold raw support")
    days = input_wire["days"]
    if not isinstance(days, list) or not days:
        raise ValueError("V2 days")
    selected = []
    for day in days:
        cold = day["cold_snow"]
        if cold["control"] != "ASSUMED_FOR_EXECUTION" or cold["support_id"] != support["support_id"]:
            raise ValueError("cold control custody")
        clocks = cold["clocks"]
        if len(clocks) != 48 or len(day["requests"]) != 24:
            raise ValueError("V2 48/24 cardinality")
        for ordinal, clock in enumerate(clocks):
            if clock["clock_ordinal"] != ordinal or clock["end_epoch_s"] - clock["start_epoch_s"] != 1800:
                raise ValueError("V2 clock chronology")
            request = day["requests"][ordinal // 2]
            if not (request["start_epoch_s"] <= clock["start_epoch_s"] and clock["end_epoch_s"] <= request["start_epoch_s"] + request["duration_s"]):
                raise ValueError("clock/request containment")
            selected.append({"day": day, "clock": clock, "request": request})
    return input_wire["initial"], support, selected


def validate_v2_join(controls: list[dict], clocks: list[dict], support: dict) -> None:
    """H1 exact 48-clock custody join, before any numerical reconstruction."""
    if len(controls) != len(clocks) or len(clocks) != 48:
        raise ValueError("V2 input/output clock bijection")
    seen_ids, seen_receipts = set(), set()
    previous_snow = None
    previous_cover = None
    have_previous = False
    for ordinal, (control, output) in enumerate(zip(controls, clocks)):
        inp, out = control["clock"], output["identity"]
        key = (out["tile"], out["provider"], out["ordinal"], out["exact_start_seconds"], out["exact_end_seconds"])
        if key in seen_ids or out["ordinal"] != ordinal or inp["clock_ordinal"] != ordinal:
            raise ValueError("duplicate/reordered output clock identity")
        seen_ids.add(key)
        if inp["start_epoch_s"] != out["exact_start_seconds"] or inp["end_epoch_s"] != out["exact_end_seconds"]:
            raise ValueError("input/output clock support mismatch")
        if output["request_interval_id"] != control["request"]["interval_id"]:
            raise ValueError("foreign forcing interval")
        if output["thermal_interval_id"] != inp["thermal_interval_id"] or output["cover_proposal_id"] != inp["cover_proposal_id"]:
            raise ValueError("thermal/cover proposal identity mismatch")
        receipt = output["endpoint_receipt"]
        incoming = inp["right_endpoint_dry_snow"]
        if (receipt is None) != (incoming is None):
            raise ValueError("omitted/foreign endpoint receipt")
        if receipt is not None:
            required = {"receipt_id", "run_id", "source_id", "provider_id", "tile_id", "area_id", "utc_date", "day_ordinal", "clock_ordinal", "start_epoch_s", "end_epoch_s", "phase", "producer_profile", "caloric_model_id", "mass_kg_m2", "enthalpy_j_m2", "temperature_k", "receiver_lineage", "provenance"}
            require_keys(receipt, required, "output DrySnowReceipt")
            if receipt != incoming or receipt["receipt_id"] in seen_receipts:
                raise ValueError("replayed or altered endpoint receipt")
            if receipt["clock_ordinal"] != ordinal or receipt["start_epoch_s"] != out["exact_start_seconds"] or receipt["end_epoch_s"] != out["exact_end_seconds"]:
                raise ValueError("endpoint receipt support")
            binding = control["day"]["identity"]
            if receipt["day_ordinal"] != binding["day_ordinal"]:
                raise ValueError("endpoint day binding")
            if receipt["phase"] != "dry_snow_v1" or receipt["producer_profile"] != "EXTERNAL_HP_CALORIC_V1" or receipt["caloric_model_id"] != "EXTERNAL_DRY_SNOW_V1":
                raise ValueError("endpoint caloric provenance")
            if not isinstance(receipt["provenance"], dict) or not receipt["provenance"]:
                raise ValueError("missing endpoint provenance")
            seen_receipts.add(receipt["receipt_id"])
        radiation = output["radiation"]
        if radiation is not None and radiation["raw_basis_sha256"] != support["raw_basis"]["sha256"]:
            raise ValueError("foreign radiation raw basis")
        if have_previous and output["pre_snow"] != previous_snow:
            raise ValueError("snow post/pre discontinuity")
        if previous_cover is not None and output["pre_cover"] != previous_cover:
            raise ValueError("cover post/pre discontinuity")
        pre, post, flux = output["pre_snow"], output["post_snow"], output["snow"]
        if pre is None:
            if any(num(flux[k], "absent snow flux") != 0. for k in SNOW_FLUX_KEYS):
                raise ValueError("absent clock has snow flux")
            if receipt is None:
                if post is not None:
                    raise ValueError("snow created without endpoint receipt")
            else:
                # Bare endpoint arrival has no positive-duration snow exchange:
                # material is exactly the sealed P/H once, and cover completion
                # is the endpoint proposal result, never a second credit.
                if post is None or num(post["mass_kg_m2"], "arrival S") != num(receipt["mass_kg_m2"], "arrival P") or num(post["enthalpy_j_m2"], "arrival H") != num(receipt["enthalpy_j_m2"], "arrival Hp"):
                    raise ValueError("bare endpoint arrival/double credit")
                arrival_cover = advance_cover({k: output["pre_cover"][k] for k in ("fraction", "history_kg_m2", "prior_drainage_kg_m2", "shape_exponent", "sigma_topo_m")}, 0., num(receipt["mass_kg_m2"], "arrival P"), num(post["mass_kg_m2"], "arrival S"), 0.)
                for field in arrival_cover:
                    if abs(num(output["post_cover"][field], "arrival cover") - arrival_cover[field]) > (1e-9 if field.endswith("kg_m2") else 1e-12):
                        raise ValueError("bare arrival cover completion")
        if post is not None:
            if post["age_days"] < 0. or post["temperature_k"] != TF + post["enthalpy_j_m2"] / (2100. * post["mass_kg_m2"]):
                raise ValueError("snow temperature/age projection")
        next_id = output["post_cover"]["next_clock"]
        if next_id["ordinal"] != ordinal + 1 or next_id["tile"] != out["tile"] or next_id["provider"] != out["provider"] or next_id["exact_start_seconds"] != out["exact_end_seconds"]:
            raise ValueError("cover next-clock cursor")
        previous_snow, previous_cover, have_previous = post, output["post_cover"], True


def num(value: object, label: str) -> float:
    return finite_number(value, label)


def forcing_from_v2(initial: dict, request: dict, cover: float, snow_mass: float,
                    column: dict) -> tuple[ColdForcing, np.ndarray]:
    """Closed NP16 request/seed extraction for one occupied NG36 clock."""
    p, b, met = initial["native_parameters"], request["boundary"], request["forcing"]
    soil = column["soil"]
    if len(soil) != 10 or any(len(p[k]) != 10 for k in ("soil_depth_m", "soil_porosity", "soil_solid_heat_capacity_j_m3_k", "soil_dry_k_w_m_k")):
        raise ValueError("ten-layer cold support")
    dz, phi, cs, kd = (np.asarray(p[k], dtype=float) for k in ("soil_depth_m", "soil_porosity", "soil_solid_heat_capacity_j_m3_k", "soil_dry_k_w_m_k"))
    mass = np.array([num(x["total_water_kg_m2"], "soil mass") for x in soil])
    if any(num(x["ice_kg_m2"], "soil ice") != 0. for x in soil):
        raise ValueError("thawed soil required")
    capacity = dz * (1. - phi) * cs + 4218. * mass
    # The cold support is thawed: Ke=max(0,1+log10(Sr)); ksolid is required by NP16.
    ks = np.asarray(p["soil_solid_k_w_m_k"], dtype=float)
    sr = mass / (1000. * dz * phi)
    if np.any(sr < 0.) or np.any(sr > 1.):
        raise ValueError("soil saturation")
    conductivity = np.where(sr <= 1e-7, kd, kd + np.maximum(0., 1. + np.log10(sr)) * (ks ** (1. - phi) * .57 ** phi - kd))
    litter = column["litter"]
    if num(litter["liquid_kg_m2"], "litter liquid") != 0. or num(litter["ice_kg_m2"], "litter ice") != 0.:
        raise ValueError("dry litter required")
    lc = num(p["litter_depth_m"], "litter depth") * num(p["litter_dry_density_kg_m3"], "litter density") * num(p["litter_specific_heat_j_kg_k"], "litter heat")
    return ColdForcing(num(met["boundary_temperature_k"], "Ta"), num(met["specific_humidity_kg_kg"], "q"), num(b["pressure_pa"], "P"), num(b["wind_m_s"], "wind"), num(b["reference_height_m"], "zref"), num(b["displacement_m"], "d"), num(b["momentum_roughness_m"], "z0m"), num(b["ground_roughness_m"], "z0g"), num(met["lw_down_w_m2"], "LW"), cover, snow_mass / cover, num(p["litter_depth_m"], "litter depth") / .1, lc, capacity, dz / conductivity, mass), mass


def advance_cover(cover: dict, pre_mass: float, snowfall: float, post_mass: float,
                  gross_frost: float = 0.) -> dict:
    """SC-SNOWCOVER-001 begin/inverse/history/complete; history is not mass."""
    f, a, drain, n = (num(cover[k], f"cover {k}") for k in ("fraction", "history_kg_m2", "prior_drainage_kg_m2", "shape_exponent"))
    if drain != 0.:
        raise ValueError("drainage outside first-cold support")
    sigma = num(cover["sigma_topo_m"], "cover sigma")
    if sigma < 0. or gross_frost < 0.:
        raise ValueError("cover site/frost domain")
    n = 200. / max(10., sigma)
    if abs(n - num(cover["shape_exponent"], "cover N")) > 1e-12:
        raise ValueError("cover shape exponent/site mismatch")
    a = max(a, pre_mass)
    if pre_mass > 0. and drain > 0.:
        r = pre_mass / min(a, 2000.)
        if not 0. <= r <= 1.:
            raise ValueError("cover drainage inverse domain")
        f = 1. - (np.arccos(2. * r - 1.) / np.pi) ** n
    elif pre_mass == 0.:
        f = 0.
    if snowfall > 0.:
        f = 1. - (1. - np.tanh(.1 * snowfall)) * (1. - f) if pre_mass > 0. else np.tanh(.1 * snowfall)
        inverse = .5 * (np.cos(np.pi * (1. - max(f, 1.e-6)) ** (1. / n)) + 1.)
        a = min(1.e8, (pre_mass + snowfall) / inverse) + snowfall
    if post_mass == 0.:
        return {"fraction": 0., "history_kg_m2": 0., "prior_drainage_kg_m2": 0., "shape_exponent": n}
    return {"fraction": float(f), "history_kg_m2": float(a + gross_frost), "prior_drainage_kg_m2": 0., "shape_exponent": n, "sigma_topo_m": sigma}


def v2_ground_fold(sink: dict, clocks: list[dict]) -> dict:
    """Independent signed-contact and 48-clock/24-hour V2 operand fold."""
    hourly = sink["diagnostics"]["hourly"]
    if len(hourly) != 24:
        raise ValueError("V2 hourly cardinality")
    contact_abs, contact_signed, detailed = [], [], []
    for h, receipt in enumerate(hourly):
        pair = clocks[2*h:2*h+2]
        values = [num(c["ground"]["snow_contact_out_j_m2"], "clock contact") for c in pair]
        reported = num(receipt["snow_contact_out_j_m2"], "hourly contact")
        if reported != values[0] + values[1]:
            raise ValueError(f"hour {h} V2 signed contact aggregate")
        contact_signed.append(reported)
        contact_abs.extend(abs(x) for x in values)
        for c in pair:
            g = c["ground"]
            owners, receivers = g["internal_owner_debits_j_m2"], g["internal_receiver_credits_j_m2"]
            if len(owners) != 9 or len(receivers) != 9 or len(g["soil_melt_kg_m2"]) != 10 or len(g["soil_freeze_kg_m2"]) != 10:
                raise ValueError("V2 layer operand cardinality")
            if abs(num(g["top_litter_debit_j_m2"], "top debit") + num(g["top_soil_credit_j_m2"], "top credit")) > 1e-6:
                raise ValueError("top conductive pairing")
            if any(abs(num(a, "owner debit") + num(b, "receiver credit")) > 1e-6 for a, b in zip(owners, receivers)):
                raise ValueError("internal conductive pairing")
            if any(num(x, "soil melt/freeze") < 0. for x in [*g["soil_melt_kg_m2"], *g["soil_freeze_kg_m2"]]):
                raise ValueError("negative ground phase operand")
            pre, post, snow = g["pre_state"], g["post_state"], c["snow"]
            # NG36 receiver equations, reconstructed without sink residuals.
            ledger = g["ledger"]
            rl = (num(post["litter"]["enthalpy_j_m2"], "post litter") - num(pre["litter"]["enthalpy_j_m2"], "pre litter")
                  - num(ledger["q_sw_j_m2"], "litter SW") - num(ledger["q_lw_j_m2"], "litter LW") + num(ledger["sensible_j_m2"], "ground sensible")
                  + num(snow["contact_in_j_m2"], "contact") + num(g["top_litter_debit_j_m2"], "top litter"))
            if abs(rl) > 1e-6:
                raise ValueError("detailed litter energy closure")
            detailed.append(rl)
            for i, (before, after) in enumerate(zip(pre["soil"], post["soil"])):
                outgoing = 0. if i == 9 else num(owners[i], "owner debit")
                incoming = num(g["top_soil_credit_j_m2"], "top soil") if i == 0 else num(receivers[i - 1], "receiver credit")
                if abs(num(after["enthalpy_j_m2"], "post soil") - num(before["enthalpy_j_m2"], "pre soil") + outgoing + incoming) > 1e-6:
                    raise ValueError(f"detailed soil {i} energy closure")
    return {"signed_contact_j_m2": float(math.fsum(contact_signed)), "contact_sumabs_j_m2": float(math.fsum(contact_abs)), "detailed_litter_residual_j_m2": float(math.fsum(detailed))}


def fold_v2_day(clocks: list[dict], hourly: list[dict], snow: dict, ground: dict,
                combined: dict) -> dict:
    """Independent NG36 whole-day 48 thermal/24 hydraulic arithmetic fold.

    `ground` is the independently reconstructed V1 hydraulic posting result;
    no V2 term is allowed to alter its 24 once-only receipt/edge partition.
    """
    required = {"mass_kg_m2", "liquid_kg_m2", "ice_kg_m2", "energy_j_m2", "mass_scale_kg_m2", "liquid_scale_kg_m2", "ice_scale_kg_m2", "energy_scale_j_m2"}
    for name, value in (("snow", snow), ("ground", ground), ("combined", combined)):
        require_keys(value, required, f"{name} residual")
        for key in required:
            finite_number(value[key], f"{name}.{key}")
    if len(clocks) != 48 or len(hourly) != 24:
        raise ValueError("whole-day 48/24 cardinality")
    contacts = []
    for h in range(24):
        pair = clocks[2*h:2*h+2]
        values = [num(c["ground"]["snow_contact_out_j_m2"], "detailed contact") for c in pair]
        if num(hourly[h]["snow_contact_out_j_m2"], "hourly contact") != math.fsum(values):
            raise ValueError("hourly signed contact is not exactly two detailed clocks")
        # Preserve once-only hydraulic edges/partitions: source V1 arithmetic is
        # rechecked as ingress=infiltration+retention and drain=ingress+runoff.
        ledger, partition = hourly[h]["ledger"], hourly[h]["partition"]
        for suffix in ("kg_m2", "j_m2"):
            ingress = num(partition[f"ingress_{suffix}"], "partition ingress")
            if abs(ingress - num(partition[f"infiltration_{suffix}"], "partition infiltration") - num(partition[f"retention_{suffix}"], "partition retention")) > (1e-9 if suffix == "kg_m2" else 1e-6):
                raise ValueError("hydraulic ingress partition")
            drain_key = "drain_mass_out_kg_m2" if suffix == "kg_m2" else "drain_energy_out_j_m2"
            if abs(num(ledger[drain_key], "drain") - ingress - num(partition[f"runoff_{suffix}"], "partition runoff")) > (1e-9 if suffix == "kg_m2" else 1e-6):
                raise ValueError("hydraulic floor partition")
        contacts.extend(values)
    signed, absolute = math.fsum(contacts), math.fsum(abs(x) for x in contacts)
    expected = {"mass_kg_m2": snow["mass_kg_m2"] + ground["mass_kg_m2"],
                "liquid_kg_m2": snow["liquid_kg_m2"] + ground["liquid_kg_m2"],
                "ice_kg_m2": snow["ice_kg_m2"] + ground["ice_kg_m2"],
                "energy_j_m2": snow["energy_j_m2"] + ground["energy_j_m2"],
                "mass_scale_kg_m2": snow["mass_scale_kg_m2"] + ground["mass_scale_kg_m2"],
                "liquid_scale_kg_m2": snow["liquid_scale_kg_m2"] + ground["liquid_scale_kg_m2"],
                "ice_scale_kg_m2": snow["ice_scale_kg_m2"] + ground["ice_scale_kg_m2"],
                "energy_scale_j_m2": snow["energy_scale_j_m2"] + ground["energy_scale_j_m2"]}
    for key, value in expected.items():
        if abs(combined[key] - value) > 1e-12:
            raise ValueError(f"combined {key}: published value omits/repeats V2 contact")
    if any(abs(combined[x]) > 1e-9 for x in ("mass_kg_m2", "liquid_kg_m2", "ice_kg_m2")) or abs(combined["energy_j_m2"]) > 1e-6:
        raise ValueError("whole-day combined closure")
    return {"signed_contact_j_m2": signed, "contact_sumabs_j_m2": absolute, **expected}


def audit_v2_ground(sink, clocks, seen_receipts=None, piece_counts=None):
    """V1 independent posting audit adapted only for exact V2 contact custody."""
    spec = importlib.util.spec_from_file_location("native_b_v1_primitives", Path(__file__).with_name("reconstruct.py"))
    if spec is None or spec.loader is None:
        raise ValueError("V1 primitive loader")
    primitives = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(primitives)
    require = primitives.require
    identity, stores = primitives.identity, primitives.stores
    rain_custody, edge_topology = primitives.rain_custody, primitives.edge_topology
    close, same = primitives.close, primitives.same
    ordered_binary64_fold, sum_roundoff = primitives.ordered_binary64_fold, primitives.sum_roundoff
    require(len(clocks) == 48, "V2 clock count")
    contact_scale_adjustment = 0.0
    finite_tree(sink)
    require(sink["schema"] == "openwepp.native-daily-sink" and sink["version"] == 2,
            "wrong native sink schema")
    binding, day = identity(sink)
    require(piece_counts is None or len(piece_counts) == 24, "piece evidence cardinality")
    hourly = sink["diagnostics"]["hourly"]
    parts = sink["diagnostics"]["wb14_partitions"]
    require(all(len(v) == 24 for v in (hourly, parts, sink["requests"],
                                      sink["rain_receipts"])), "hour cardinality")
    first, last = stores(sink["initial_state"]), stores(sink["final_state"])
    n = len(sink["initial_state"]["soil"])
    require(all(len(state["soil"]) == n for state in
                [sink["final_state"], *(r["pre_state"] for r in hourly),
                 *(r["post_state"] for r in hourly)]), "state layer cardinality")
    require(all(v == 0 for k, v in sink["authoritative"].items() if k.startswith("plant_export_")),
            "nonzero plant-free export")
    # All postings use positive values for stock increases, negative for losses.
    posting = {key: [] for key in ("mass", "liquid", "ice", "energy")}
    totals = {key: [] for key in sink["authoritative"]}
    phases = {"melt": [], "freeze": []}
    previous = sink["initial_state"]
    ids = set() if seen_receipts is None else seen_receipts.copy()
    ledger_map = {
        "liquid_in_kg_m2": ("vapor_liquid_mass_in_kg_m2", 1, ("mass", "liquid")),
        "liquid_out_kg_m2": ("vapor_liquid_mass_out_kg_m2", -1, ("mass", "liquid")),
        "ice_in_kg_m2": ("vapor_ice_mass_in_kg_m2", 1, ("mass", "ice")),
        "ice_out_kg_m2": ("vapor_ice_mass_out_kg_m2", -1, ("mass", "ice")),
        "rain_mass_in_kg_m2": ("rain_mass_in_kg_m2", 1, ("mass", "liquid")),
        "drain_mass_out_kg_m2": ("floor_drain_mass_out_kg_m2", -1, ("mass", "liquid")),
        "liquid_energy_in_j_m2": ("liquid_energy_in_j_m2", 1, ("energy",)),
        "liquid_energy_out_j_m2": ("liquid_energy_out_j_m2", -1, ("energy",)),
        "ice_energy_in_j_m2": ("ice_energy_in_j_m2", 1, ("energy",)),
        "ice_energy_out_j_m2": ("ice_energy_out_j_m2", -1, ("energy",)),
        "rain_energy_in_j_m2": ("rain_energy_in_j_m2", 1, ("energy",)),
        "drain_energy_out_j_m2": ("floor_drain_energy_out_j_m2", -1, ("energy",)),
        "q_sw_j_m2": ("q_sw_j_m2", 1, ("energy",)),
        "q_lw_j_m2": ("q_lw_j_m2", 1, ("energy",)),
        "sensible_j_m2": ("sensible_j_m2", -1, ("energy",)),
    }
    for h, (receipt, partition, request, rain) in enumerate(zip(
            hourly, parts, sink["requests"], sink["rain_receipts"])):
        ordinal = sink["sink_id"]["day_ordinal"]
        interval = 24 * ordinal + h + 1
        require(receipt["hour_ordinal"] == partition["hour_ordinal"] == h,
                "hour ordering")
        require(receipt["interval_id"] == request["interval_id"] ==
                rain["interval_id"] == interval, "interval custody")
        require(receipt["receipt_id"] == rain["receipt_id"] and
                receipt["receipt_id"] not in ids, "receipt custody/replay")
        ids.add(receipt["receipt_id"])
        require(receipt["pre_state"] == previous, "hour state discontinuity")
        stores(receipt["pre_state"])
        stores(receipt["post_state"])
        previous = receipt["post_state"]
        detailed_contacts = [num(c["ground"]["snow_contact_out_j_m2"], "detailed contact")
                             for c in clocks[2*h:2*h+2]]
        contact = num(receipt["snow_contact_out_j_m2"], "hour contact")
        require(contact == detailed_contacts[0] + detailed_contacts[1], "V2 contact aggregation")
        contact_scale_adjustment += math.fsum(abs(c) for c in detailed_contacts) - abs(contact)
        ledger = receipt["ledger"]
        rain_custody(binding, day, h, request, rain, ledger,
                     None if piece_counts is None else piece_counts[h])
        local = [{axis: [] for axis in posting} for _ in range(n + 1)]
        posting["energy"].append(-contact)
        local[0]["energy"].append(-contact)
        for name, (aggregate, sign, axes) in ledger_map.items():
            value = ledger[name]
            totals[aggregate].append(value)
            for axis in axes:
                posting[axis].append(sign * value)
                local[0][axis].append(sign * value)
        for phase in phases:
            values = [ledger[f"litter_{phase}_kg_m2"]]
            for prefix in ("soil", "transport_soil"):
                vector = receipt[f"{prefix}_{phase}_kg_m2"]
                require(len(vector) == n, "phase layer cardinality")
                values.extend(vector)
            require(all(v >= 0 for v in values), "negative gross phase change")
            phases[phase].extend(values)
            sign = 1 if phase == "melt" else -1
            local[0]["liquid"].append(sign * values[0])
            local[0]["ice"].append(-sign * values[0])
            for layer in range(n):
                amounts = [receipt[f"{prefix}_{phase}_kg_m2"][layer]
                           for prefix in ("soil", "transport_soil")]
                local[layer + 1]["liquid"].extend(sign * x for x in amounts)
                local[layer + 1]["ice"].extend(-sign * x for x in amounts)
        for direction in ("in", "out"):
            # NativeGround closure explicitly admits 1e-6 J/m2 diagnostic
            # reassociation error (native_ground.rs:4808-4811). This diagnostic
            # is non-additive and never becomes a global balance operand.
            require(abs(ledger[f"vapor_energy_{direction}_j_m2"] -
                        ledger[f"liquid_energy_{direction}_j_m2"] -
                        ledger[f"ice_energy_{direction}_j_m2"]) <= 1e-6,
                    "vapor diagnostic")
        top = [receipt["top_litter_debit_j_m2"], receipt["top_soil_credit_j_m2"]]
        close(top, True, "top conductive pairing")
        posting["energy"].extend(-x for x in top)
        local[0]["energy"].append(-top[0])
        local[1]["energy"].append(-top[1])
        donors, receivers = (receipt["internal_owner_debits_j_m2"],
                             receipt["internal_receiver_credits_j_m2"])
        require(len(donors) == len(receivers) == n - 1, "face cardinality")
        for face, (debit, credit) in enumerate(zip(donors, receivers)):
            close([debit, credit], True, "internal conductive pairing")
            posting["energy"].extend([-debit, -credit])
            local[face + 1]["energy"].append(-debit)
            local[face + 2]["energy"].append(-credit)
        for edge in receipt["edges"]:
            edge_topology(edge, n)
            kind = edge["kind"]
            require(kind in ("external_ingress", "external_egress", "internal"),
                    "edge kind")
            for index in ("donor_layer", "receiver_layer"):
                if index in edge:
                    require(0 <= edge[index] < n, "edge index")
            if kind == "internal":
                require(edge["donor_layer"] != edge["receiver_layer"], "self edge")
                sides = [("donor_debit", "internal_debit", -1),
                         ("receiver_credit", "internal_credit", 1)]
            elif kind == "external_ingress":
                sides = [("receiver_credit", "external_ingress", 1)]
            else:
                sides = [("donor_debit", "external_egress", -1)]
            for side, aggregate, sign in sides:
                for unit, field, axes in (("kg_m2", "mass", ("mass", "liquid")),
                                          ("j_m2", "enthalpy", ("energy",))):
                    value = edge[f"{side}_{field}_{unit}"]
                    require(value == edge[f"{field}_{unit}"], "gross edge custody")
                    target = "energy" if field == "enthalpy" else "mass"
                    totals[f"{aggregate}_{target}_{unit}"].append(value)
                    for axis in axes:
                        posting[axis].append(sign * value)
                        layer = edge["donor_layer" if side == "donor_debit" else "receiver_layer"]
                        local[layer + 1][axis].append(sign * value)
            if kind == "external_egress" and edge["sink"] == "Plant":
                for unit, field in (("kg_m2", "mass"), ("j_m2", "energy")):
                    value = edge[f"{'enthalpy' if field == 'energy' else field}_{unit}"]
                    for side in ("debit", "credit"):
                        totals[f"plant_export_{field}_{side}_{unit}"].append(value)
        before = [receipt["pre_state"]["litter"], *receipt["pre_state"]["soil"]]
        after = [receipt["post_state"]["litter"], *receipt["post_state"]["soil"]]
        for owner, (pre, post) in enumerate(zip(before, after)):
            for axis, field in (("mass", "total_water_kg_m2"), ("liquid", "liquid_kg_m2"),
                                ("ice", "ice_kg_m2"), ("energy", "enthalpy_j_m2")):
                close([post[field], -pre[field], *(-x for x in local[owner][axis])],
                      axis == "energy", f"hour {h} owner {owner} {axis}")
        for unit, energy in (("kg_m2", False), ("j_m2", True)):
            close([partition[f"ingress_{unit}"], -partition[f"infiltration_{unit}"],
                   -partition[f"retention_{unit}"]], energy, "WB14 partition")
            drain = "drain_energy_out_j_m2" if energy else "drain_mass_out_kg_m2"
            close([ledger[drain], -partition[f"ingress_{unit}"],
                   -partition[f"runoff_{unit}"]], energy, "floor partition")
    require(previous == sink["final_state"], "final state discontinuity")
    for name, values in totals.items():
        same(sink["authoritative"][name], ordered_binary64_fold(values), name)
    melt, freeze = (math.fsum(phases[p]) for p in ("melt", "freeze"))
    for phase in phases:
        expected = ordered_binary64_fold(r["ledger"][f"litter_{phase}_kg_m2"] +
                        ordered_binary64_fold(r[f"soil_{phase}_kg_m2"]) +
                        ordered_binary64_fold(r[f"transport_soil_{phase}_kg_m2"]) for r in hourly)
        same(sink["diagnostics"][f"gross_{phase}_kg_m2"], expected, phase)
    for direction in ("in", "out"):
        key = f"vapor_energy_{direction}_j_m2"
        same(sink["diagnostics"][key], ordered_binary64_fold(r["ledger"][key] for r in hourly), key)
    result = {}
    for axis, field in (("mass", "total_water_kg_m2"), ("liquid", "liquid_kg_m2"),
                        ("ice", "ice_kg_m2"), ("energy", "enthalpy_j_m2")):
        values = posting[axis]
        residual = math.fsum([last[field], -first[field], *(-x for x in values)])
        scale = math.fsum(abs(x) for x in values)
        if axis == "energy":
            scale += contact_scale_adjustment
            scale += math.fsum(abs(o[field]) for state in
                (sink["initial_state"], sink["final_state"])
                for o in [state["litter"], *state["soil"]])
        else:
            scale += abs(first[field]) + abs(last[field])
        if axis in ("liquid", "ice"):
            residual += (-melt + freeze) if axis == "liquid" else (melt - freeze)
            scale += abs(melt) + abs(freeze)
        limit = (1e-6 if axis == "energy" else 1e-9) + 1e-8 * scale
        require(abs(residual) <= limit, f"daily {axis} closure: {residual} > {limit}")
        unit = "j_m2" if axis == "energy" else "kg_m2"
        same(sink["residuals"][f"{axis}_{unit}"], residual, f"{axis} residual", roundoff=sum_roundoff(scale, len(values) + 2*n + 6))
        same(sink["residuals"][f"{axis}_scale_{unit}"], scale, f"{axis} scale",
             roundoff=sum_roundoff(scale, len(values) + 2*n + 6))
        result[axis] = {"residual": residual, "scale": scale, "limit": limit}
    if seen_receipts is not None:
        seen_receipts.update(ids)
    return {f"{axis}_{unit}": result[axis]["residual"]
            for axis, unit in (("mass", "kg_m2"), ("liquid", "kg_m2"), ("ice", "kg_m2"), ("energy", "j_m2"))} | {
                f"{axis}_scale_{unit}": result[axis]["scale"]
                for axis, unit in (("mass", "kg_m2"), ("liquid", "kg_m2"), ("ice", "kg_m2"), ("energy", "j_m2"))}


def fold_published_v2(sink: dict, clocks: list[dict]) -> dict:
    """Map exact NG36 V2 fields into the independent full-day fold."""
    cold, diagnostics = sink["cold_snow"], sink["diagnostics"]
    hourly, partitions = diagnostics["hourly"], diagnostics["wb14_partitions"]
    if len(partitions) != 24:
        raise ValueError("V2 WB14 partition cardinality")
    joined = []
    for h, (hour, partition) in enumerate(zip(hourly, partitions)):
        if partition["hour_ordinal"] != h or hour["hour_ordinal"] != h:
            raise ValueError("V2 hourly/partition chronology")
        joined.append({**hour, "partition": partition})
    # Rebuild snow residual/scale from raw clock operands, never its published
    # residual fields. Absent clocks must be zero by check_v2_cold_sink.
    operands_m, operands_e = [], []
    prefix_m, prefix_e = [], []
    first_state = cold["initial_snow"]
    prefix_s0, prefix_h0 = (0., 0.) if first_state is None else (num(first_state["mass_kg_m2"], "initial S"), num(first_state["enthalpy_j_m2"], "initial H"))
    for clock in clocks:
        before, after = clock["pre_snow"], clock["post_snow"]
        if after is None:
            continue
        flux, receipt = clock["snow"], clock["endpoint_receipt"]
        p = 0. if receipt is None else num(receipt["mass_kg_m2"], "P")
        hp = 0. if receipt is None else num(receipt["enthalpy_j_m2"], "Hp")
        s0, h0 = (0., 0.) if before is None else (num(before["mass_kg_m2"], "S0"), num(before["enthalpy_j_m2"], "H0"))
        rm, re = snow_closure(s0, num(after["mass_kg_m2"], "S1"), p, num(flux["frost_kg_m2"], "F"), num(flux["sublimation_kg_m2"], "L"), h0, num(after["enthalpy_j_m2"], "H1"), hp, num(flux["vapor_in_j_m2"], "Vin"), num(flux["vapor_out_j_m2"], "Vout"), num(flux["sw_j_m2"], "SW"), num(flux["lw_j_m2"], "LW"), num(flux["sensible_in_j_m2"], "Qs"), num(flux["contact_in_j_m2"], "C"))
        operands_m.extend((-p, -num(flux["frost_kg_m2"], "F"), num(flux["sublimation_kg_m2"], "L")))
        operands_e.extend((-hp, -num(flux["vapor_in_j_m2"], "Vin"), num(flux["vapor_out_j_m2"], "Vout"), -num(flux["sw_j_m2"], "SW"), -num(flux["lw_j_m2"], "LW"), -num(flux["sensible_in_j_m2"], "Qs"), -num(flux["contact_in_j_m2"], "C")))
        prefix_m.extend((-p, -num(flux["frost_kg_m2"], "F"), num(flux["sublimation_kg_m2"], "L")))
        prefix_e.extend((-hp, -num(flux["vapor_in_j_m2"], "Vin"), num(flux["vapor_out_j_m2"], "Vout"), -num(flux["sw_j_m2"], "SW"), -num(flux["lw_j_m2"], "LW"), -num(flux["sensible_in_j_m2"], "Qs"), -num(flux["contact_in_j_m2"], "C")))
        # Absolute prefix reconstruction has its own endpoint scale: never
        # sum intermediate endpoint scales into the daily scale.
        pr_m = math.fsum([num(after["mass_kg_m2"], "prefix S"), -prefix_s0, *prefix_m])
        pr_e = math.fsum([num(after["enthalpy_j_m2"], "prefix H"), -prefix_h0, *prefix_e])
        if abs(pr_m) > 1e-9 or abs(pr_e) > 1e-6:
            raise ValueError("snow absolute prefix closure")
    snow = dict(cold["snow_residuals"])
    initial_s, final_s = cold["initial_snow"], cold["final_snow"]
    s_initial, h_initial = (0., 0.) if initial_s is None else (num(initial_s["mass_kg_m2"], "initial S"), num(initial_s["enthalpy_j_m2"], "initial H"))
    s_final, h_final = (0., 0.) if final_s is None else (num(final_s["mass_kg_m2"], "final S"), num(final_s["enthalpy_j_m2"], "final H"))
    rm, re = math.fsum([s_final, -s_initial, *operands_m]), math.fsum([h_final, -h_initial, *operands_e])
    rebuilt = {"mass_kg_m2": rm, "liquid_kg_m2": 0., "ice_kg_m2": rm, "energy_j_m2": re, "mass_scale_kg_m2": abs(s_initial)+abs(s_final)+math.fsum(abs(x) for x in operands_m), "liquid_scale_kg_m2": 0., "ice_scale_kg_m2": abs(s_initial)+abs(s_final)+math.fsum(abs(x) for x in operands_m), "energy_scale_j_m2": abs(h_initial)+abs(h_final)+math.fsum(abs(x) for x in operands_e)}
    for key, value in rebuilt.items():
        if abs(snow[key] - value) > 1e-12:
            raise ValueError(f"published snow {key} differs from operands")
    contacts = math.fsum(num(c["ground"]["snow_contact_out_j_m2"], "contact") for c in clocks)
    scale = math.fsum(abs(num(c["ground"]["snow_contact_out_j_m2"], "contact")) for c in clocks)
    ground = audit_v2_ground(sink, clocks)
    return fold_v2_day(clocks, joined, rebuilt, ground, cold["combined_residuals"])


def assert_dark_radiation(clock: dict, ordinal: int) -> None:
    """Fail closed: this thermal oracle cannot silently discard solar energy."""
    radiation = clock["radiation"]
    if radiation is None:
        return
    require_keys(radiation, {"raw_basis_sha256", "latitude_deg", "longitude_deg", "utc_year", "utc_day_of_year", "hour_start_epoch_s", "daylight_clock_mask", "effective_cosine", "hourly_sw_w_m2", "clock_sw_w_m2", "lw_down_w_m2", "carried_fraction"}, f"clock[{ordinal}].radiation")
    if radiation["raw_basis_sha256"] != EXPECTED_RAW_BASIS or any(num(x, "SW") != 0. for x in [*radiation["hourly_sw_w_m2"], *radiation["clock_sw_w_m2"]]):
        raise ValueError("illuminated clock: separate solar control/oracle required")
    lat, lon, doy = num(radiation["latitude_deg"], "latitude"), num(radiation["longitude_deg"], "longitude"), radiation["utc_day_of_year"]
    if not (-90. <= lat <= 90. and 0. <= lon < 360. and type(doy) is int and 1 <= doy <= 366):
        raise ValueError("NOAA site/calendar domain")
    def mean_cosine(rate: int) -> tuple[float, list[bool]]:
        gamma = 2.*pi/365.*(doy-1.)
        decl = .006918-.399912*cos(gamma)+.070257*sin(gamma)-.006758*cos(2*gamma)+.000907*sin(2*gamma)-.002697*cos(3*gamma)+.00148*sin(3*gamma)
        values = []
        for i in range(rate):
            utc_hour = ((clock["identity"]["exact_start_seconds"] + (i+.5)*1800./rate)/3600.) % 24.
            values.append(sin(lat*pi/180.)*sin(decl)+cos(lat*pi/180.)*cos(decl)*cos((utc_hour+lon/15.-12.)*pi/12.))
        positive = [x > 0. for x in values]
        return (sum(max(0., x)**2 for x in values) / sum(max(0., x) for x in values) if any(positive) else 0., positive)
    m4, _ = mean_cosine(4)
    m16, p16 = mean_cosine(16)
    if abs(m4-m16) > 1e-8:
        raise ValueError("NOAA 4/s versus 16/s refinement")
    supplied_mask = radiation["daylight_clock_mask"]
    if not isinstance(supplied_mask, list) or len(supplied_mask) != 2 or any(type(x) is not bool for x in supplied_mask):
        raise ValueError("daylight mask shape")
    expected_mask = [any(p16[:8]), any(p16[8:])]
    if supplied_mask != expected_mask:
        raise ValueError("NOAA daylight mask")
    eff = radiation["effective_cosine"]
    if (eff is None) != (not any(expected_mask)) or (eff is not None and abs(num(eff, "effective cosine") - m16) > 1e-8):
        raise ValueError("NOAA effective cosine")


def hard_delta(label: str, actual: float, expected: float, tolerance: float, failures: list[dict]) -> None:
    delta = actual - expected
    if not math.isfinite(delta) or abs(delta) > tolerance:
        failures.append({"predicate": label, "actual": actual, "oracle": expected, "delta": delta, "tolerance": tolerance})


def run_v2(case: FrozenCase) -> dict:
    """Independent DOP853 10/3-s occupied carry, initialized only at first arrival."""
    if case.output_path is None:
        raise ValueError("comparison output binding absent")
    initial, support, controls = extract_v2_control(load_json(case.input_path))
    sink = load_json(case.output_path)
    finite_tree(sink)
    clocks = check_v2_cold_sink(sink)
    validate_v2_join(controls, clocks, support)
    if len(controls) != 48:
        raise ValueError("one-day V2 control required")
    basis = RawThermalBasis.load(case.thermal_path)
    own = None
    own_cover = None
    reports, failures = [], []
    prefix = np.zeros(19)
    for ordinal, (control, clock) in enumerate(zip(controls, clocks)):
        pre = snow_state(clock["pre_snow"], f"pre snow {ordinal}")
        if pre is None:
            continue
        assert_dark_radiation(clock, ordinal)
        ground = clock["ground"]
        if own is None:
            column = ground["pre_state"]
            own = np.r_[pre["mass_kg_m2"], pre["enthalpy_j_m2"], column["litter"]["enthalpy_j_m2"], [x["enthalpy_j_m2"] for x in column["soil"]], np.zeros(19), pre["mass_kg_m2"] * pre["age_days"]]
            own_cover = {k: clock["pre_cover"][k] for k in ("fraction", "history_kg_m2", "prior_drainage_kg_m2", "shape_exponent", "sigma_topo_m")}
        assert own_cover is not None
        cover = num(own_cover["fraction"], "cover")
        start_mass = own[0]
        forcing, soil_mass = forcing_from_v2(initial, control["request"], cover, own[0], ground["pre_state"])
        frost_before = own[13]
        integral_before = own[13:32].copy()
        coarse, fine = (integrate_occupied_clock(basis, forcing, own, step) for step in (10., 3.))
        delta = np.abs(coarse - fine)
        if np.max(delta[1:13]) > 1e-6 or np.max(delta[15:32]) > 1e-6 or np.max(delta[[0, 13, 14]]) > 1e-9 or abs(coarse[-1] / coarse[0] - fine[-1] / fine[0]) > 1e-9:
            raise ValueError(f"DOP853 refinement clock {ordinal}")
        receipt = clock["endpoint_receipt"]
        p = 0. if receipt is None else num(receipt["mass_kg_m2"], "endpoint mass")
        h = 0. if receipt is None else num(receipt["enthalpy_j_m2"], "endpoint enthalpy")
        own = apply_right_endpoint(fine, p, h)
        post = snow_state(clock["post_snow"], f"post snow {ordinal}")
        if post is None:
            raise ValueError("unsupported cold disappearance")
        # RightEndpoint P changes only the following clock's carried geometry.
        own_cover = advance_cover(own_cover, start_mass, p, own[0], fine[13] - frost_before)
        for key in ("fraction", "history_kg_m2", "prior_drainage_kg_m2", "shape_exponent", "sigma_topo_m"):
            hard_delta(f"clock[{ordinal}].cover.{key}", num(clock["post_cover"][key], "post cover"), own_cover[key], case.comparison_tolerances["mass_kg_m2"], failures)
        hard_delta(f"clock[{ordinal}].snow_mass", post["mass_kg_m2"], own[0], case.comparison_tolerances["mass_kg_m2"], failures)
        hard_delta(f"clock[{ordinal}].snow_enthalpy", post["enthalpy_j_m2"], own[1], case.comparison_tolerances["energy_j_m2"], failures)
        hard_delta(f"clock[{ordinal}].litter_enthalpy", num(ground["post_state"]["litter"]["enthalpy_j_m2"], "post litter"), own[2], case.comparison_tolerances["energy_j_m2"], failures)
        for layer, state in enumerate(ground["post_state"]["soil"]):
            hard_delta(f"clock[{ordinal}].soil[{layer}].enthalpy", num(state["enthalpy_j_m2"], "post soil"), own[3 + layer], case.comparison_tolerances["energy_j_m2"], failures)
        hard_delta(f"clock[{ordinal}].age_moment", post["age_days"] * post["mass_kg_m2"], own[-1], case.comparison_tolerances["age_moment_kg_day_m2"], failures)
        inc = fine[13:32] - integral_before
        # Ground ledger sensible is outward-ground convention; RHS litter
        # integral is inward. Faces/debits share downward-positive orientation.
        expected = [clock["snow"]["frost_kg_m2"], clock["snow"]["sublimation_kg_m2"], clock["snow"]["vapor_in_j_m2"], clock["snow"]["vapor_out_j_m2"], clock["snow"]["lw_j_m2"], ground["ledger"]["q_lw_j_m2"], clock["snow"]["sensible_in_j_m2"], -ground["ledger"]["sensible_j_m2"], clock["snow"]["contact_in_j_m2"], ground["top_litter_debit_j_m2"], *ground["internal_owner_debits_j_m2"]]
        if len(inc) != 19 or len(expected) != 19:
            raise ValueError("exact nineteen gross-integral mapping")
        for index, (actual, published) in enumerate(zip(inc, expected)):
            tol = 1e-9 if index < 2 else 1e-6
            hard_delta(f"clock[{ordinal}].gross[{index}]", num(published, "published gross"), actual, tol, failures)
            prefix[index] += actual - num(published, "published gross")
            if abs(prefix[index]) > tol:
                failures.append({"predicate": f"prefix[{ordinal}].gross[{index}]", "actual": float(prefix[index]), "oracle": 0., "delta": float(prefix[index]), "tolerance": tol})
        reports.append({"clock": ordinal, "snow_mass_delta": own[0] - post["mass_kg_m2"], "snow_enthalpy_delta": own[1] - post["enthalpy_j_m2"], "gross_discrepancy": [float(x) for x in inc - np.asarray(expected)]})
    if not reports:
        raise ValueError("no occupied clocks")
    fold = v2_ground_fold(sink, clocks)
    fold["whole_day"] = fold_published_v2(sink, clocks)
    return {"result": "PASS" if not failures else "FAIL", "failed_predicates": failures,
            "occupied_clocks": reports, "ground_fold": fold}


def ground_posting_selfcheck() -> None:
    """Algebraic V2 contact extension of an accepted V1 ground record, not a run."""
    path = Path(__file__).with_name("ordinary-cli-evidence-r7") / "positive-output-snapshot/day-1.json"
    sink = load_json(path)
    sink["version"] = 2
    clocks = [{"ground": {"snow_contact_out_j_m2": 0.}} for _ in range(48)]
    baseline = audit_v2_ground(sink, clocks)
    # Preserve physical states; add equal atmospheric credit/contact debit to
    # exercise posting arithmetic with a nonzero signed hourly contact. This
    # synthetic record makes no claim about constitutive forcing response.
    first = sink["diagnostics"]["hourly"][0]
    old_lw = first["ledger"]["q_lw_j_m2"]
    first["ledger"]["q_lw_j_m2"] += 2.
    first["snow_contact_out_j_m2"] = 2.
    clocks[0]["ground"]["snow_contact_out_j_m2"] = 3.
    clocks[1]["ground"]["snow_contact_out_j_m2"] = -1.
    lw_total = 0.
    for hour in sink["diagnostics"]["hourly"]:
        lw_total += hour["ledger"]["q_lw_j_m2"]
    sink["authoritative"]["q_lw_j_m2"] = lw_total
    expected_scale_delta = abs(old_lw + 2.) - abs(old_lw) + 4.
    sink["residuals"]["energy_scale_j_m2"] += expected_scale_delta
    actual = audit_v2_ground(sink, clocks)
    if abs(actual["energy_scale_j_m2"] - baseline["energy_scale_j_m2"] - expected_scale_delta) > 1e-8:
        raise AssertionError("detailed signed contact scale")
    for corruption in ("local_contact", "daily_scale", "paired_edge"):
        bad, bad_clocks = copy.deepcopy(sink), copy.deepcopy(clocks)
        if corruption == "local_contact":
            bad["diagnostics"]["hourly"][0]["snow_contact_out_j_m2"] = 0.
            bad_clocks[0]["ground"]["snow_contact_out_j_m2"] = 0.
            bad_clocks[1]["ground"]["snow_contact_out_j_m2"] = 0.
        elif corruption == "daily_scale":
            bad["residuals"]["energy_scale_j_m2"] += 1.
        else:
            bad["diagnostics"]["hourly"][0]["edges"].append({
                "kind": "internal", "source": "Percolation", "donor_layer": 0, "receiver_layer": 1,
                "donor_lineage": "native-hydraulic-Percolation-donor:0",
                "receiver_lineage": "native-hydraulic-Percolation-receiver:1",
                "mass_kg_m2": 1., "enthalpy_j_m2": 0.,
                "donor_debit_mass_kg_m2": 1., "receiver_credit_mass_kg_m2": 1.,
                "donor_debit_enthalpy_j_m2": 0., "receiver_credit_enthalpy_j_m2": 0.})
        try:
            audit_v2_ground(bad, bad_clocks)
        except ValueError:
            continue
        raise AssertionError(f"ground posting corruption accepted: {corruption}")
    print("GROUND POSTING SELFTEST PASS: real contact, uncancelled scale, local/scale/edge negatives")


def selfcheck(thermal_path: Path) -> None:
    """Focused executable negative controls; never a producer trajectory."""
    ground_posting_selfcheck()
    basis = RawThermalBasis.load(thermal_path)
    # A real 48/24 synthetic fold: alternating contacts prove the signed sum
    # may cancel while the uncancelled scale retains both directions.
    clocks = [{"ground": {"snow_contact_out_j_m2": 2. if i == 0 else -2. if i == 1 else 0.}} for i in range(48)]
    hourly = []
    for h in range(24):
        contact = clocks[2*h]["ground"]["snow_contact_out_j_m2"] + clocks[2*h+1]["ground"]["snow_contact_out_j_m2"]
        hourly.append({"snow_contact_out_j_m2": contact,
                       "ledger": {"drain_mass_out_kg_m2": 0., "drain_energy_out_j_m2": 0.},
                       "partition": {"ingress_kg_m2": 0., "infiltration_kg_m2": 0., "retention_kg_m2": 0., "runoff_kg_m2": 0., "ingress_j_m2": 0., "infiltration_j_m2": 0., "retention_j_m2": 0., "runoff_j_m2": 0.}})
    zero = {"mass_kg_m2": 0., "liquid_kg_m2": 0., "ice_kg_m2": 0., "energy_j_m2": 0., "mass_scale_kg_m2": 1., "liquid_scale_kg_m2": 1., "ice_scale_kg_m2": 1., "energy_scale_j_m2": 1.}
    combined = {"mass_kg_m2": 0., "liquid_kg_m2": 0., "ice_kg_m2": 0., "energy_j_m2": 0., "mass_scale_kg_m2": 2., "liquid_scale_kg_m2": 2., "ice_scale_kg_m2": 2., "energy_scale_j_m2": 6.}
    ground_with_contact = {**zero, "energy_scale_j_m2": 5.}
    folded = fold_v2_day(clocks, hourly, zero, ground_with_contact, combined)
    if folded["signed_contact_j_m2"] != 0. or folded["contact_sumabs_j_m2"] != 4.:
        raise AssertionError("opposite contact fold")
    cover0 = {"fraction": .1, "history_kg_m2": 3., "prior_drainage_kg_m2": 0., "shape_exponent": 20., "sigma_topo_m": 0.}
    cover_start = advance_cover(cover0, 3., .2, 2.9, .05)
    cover_wrong_start = advance_cover(cover0, 2.8, .2, 2.9, .05)
    if cover_start == cover_wrong_start or cover_start["history_kg_m2"] <= 0.:
        raise AssertionError("cover begin must use start mass and retain gross frost")
    for corrupt in ("contact", "edge", "scale"):
        bad_clocks = [{"ground": dict(c["ground"])} for c in clocks]
        bad_hourly = [{**x, "ledger": dict(x["ledger"]), "partition": dict(x["partition"])} for x in hourly]
        bad_combined = dict(combined)
        if corrupt == "contact": bad_hourly[0]["snow_contact_out_j_m2"] = 1.
        elif corrupt == "edge": bad_hourly[0]["partition"]["retention_kg_m2"] = 1.
        else: bad_combined["energy_scale_j_m2"] = 1.
        try:
            fold_v2_day(bad_clocks, bad_hourly, zero, ground_with_contact, bad_combined)
        except ValueError:
            continue
        raise AssertionError(f"corrupted {corrupt} fold accepted")
    # Required bilateral pure controls: all snow/litter ordering and sky sides.
    for ts in (270.,):
        for tl in (265., 270., 280.):
            for sky in (250., 300.):
                lw = SIGMA * sky**4
                snow_lw, litter_lw = basis.fluxes(7.5, .0125, ts, tl, lw)
                # Direct raw reference for this fixed bilateral vector.
                weights = basis.mass_interpolator(7.5)
                a, b, c = np.einsum("wmc,m->wc", basis.factors, weights).T
                bs, bl, bk = (planck_exitance_um(t, basis.wavelength_um) for t in (ts, tl, sky))
                raw_s = .0125 * np.sum(basis.weight_um * (a * (bk-bs) + c * (bl-bs)))
                raw_l = .96 * (lw-SIGMA*tl**4) + .0125*np.sum(basis.weight_um*((b-.96)*(bk-bl)-c*(bl-bs)))
                if max(abs(snow_lw-raw_s), abs(litter_lw-raw_l)) > 1e-7:
                    raise AssertionError("prepared bilateral raw-LW mismatch")
                if not all(math.isfinite(x) for x in (snow_lw, litter_lw)):
                    raise AssertionError("nonfinite bilateral raw LW")
    # Endpoint receipt is exactly once: a duplicated credit leaves a detectable
    # mass and caloric closure, rather than being normalized away.
    r0 = snow_closure(1., 1.1, .1, 0., 0., -100., -90., 10., 0., 0., 0., 0., 0., 0.)
    r1 = snow_closure(1., 1.2, .1, 0., 0., -100., -80., 10., 0., 0., 0., 0., 0., 0.)
    if max(abs(x) for x in r0) > 1e-12 or max(abs(x) for x in r1) < 1e-6:
        raise AssertionError("endpoint closure corruption was not detected")
    # Same-net gross corruption and an omitted arrival both fail independent
    # endpoint/operand reconstruction (not merely a final net check).
    good = snow_closure(0., .1, .1, 0., 0., 0., -5., -5., 0., 0., 0., 0., 0., 0.)
    wrong_gross = snow_closure(0., .1, .1, .01, .01, 0., -5., -5., 2., 2., 0., 0., 0., 0.)
    missed_arrival = snow_closure(0., .1, 0., 0., 0., 0., -5., 0., 0., 0., 0., 0., 0., 0.)
    if max(abs(x) for x in good) > 1e-12 or max(abs(x) for x in wrong_gross) > 1e-12 or max(abs(x) for x in missed_arrival) < 1e-6:
        raise AssertionError("snow gross/arrival negative controls")
    # A contact sign flip must violate its independently reconstructed energy.
    _, e_ok = snow_closure(1., 1., 0., 0., 0., -100., -95., 0., 0., 0., 0., 2., 3., 0.)
    _, e_bad = snow_closure(1., 1., 0., 0., 0., -100., -95., 0., 0., 0., 0., 2., -3., 0.)
    if abs(e_ok) > 1e-12 or abs(e_bad) < 1e-6:
        raise AssertionError("contact corruption was not detected")
    # Explicit inverse verifies the Cdry + cw*M caloric capacity, guarding the
    # historical omission of liquid mass heat capacity.
    cdry, water, delta_t = 120000., 17.5, 1.75
    capacity = cdry + 4218. * water
    enthalpy = 333600. * water + capacity * delta_t
    actual = soil_temperature(np.array([enthalpy]), np.array([capacity]), np.array([water]))[0] - TF
    if abs(actual - delta_t) > 1e-14 or abs(enthalpy / capacity - delta_t) < 1e-3:
        raise AssertionError("soil latent/sensible inverse guard")
    try:
        load_json(Path("/dev/null"))
    except ValueError:
        pass
    print("SELFTEST PASS: bilateral-LW endpoint/contact/soil-inverse controls")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--frozen-manifest", type=Path,
                        help="root-issued exact source/input/output identity manifest")
    parser.add_argument("--run", action="store_true", help="validate frozen V2 cold operands before numerical execution")
    parser.add_argument("--selftest", action="store_true", help="run oracle algebraic negative controls only")
    parser.add_argument("--thermal", type=Path, help="pinned thermal.npz for --selftest")
    args = parser.parse_args()
    if args.selftest:
        if args.thermal is None:
            raise SystemExit("--selftest requires --thermal")
        selfcheck(args.thermal)
        return
    if args.frozen_manifest is None:
        raise SystemExit("NOT RUN: root has not supplied exact input/output/source identities")
    case = frozen_case(args.frozen_manifest)
    extract_v2_control(load_json(case.input_path))
    if args.run:
        if case.output_path is None:
            raise SystemExit("NOT RUN: comparison binding must add exact producer output after producer execution")
        report = run_v2(case)
        print(json.dumps(report, sort_keys=True))
        if report["result"] != "PASS":
            raise SystemExit(1)
        return
    print("IDENTITY PREFLIGHT PASS; trajectory intentionally not executed")


if __name__ == "__main__":
    main()
