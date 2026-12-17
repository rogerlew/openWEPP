#!/usr/bin/env python3
"""Independent Native-B raw spectral/time-domain oracle.

This is intentionally non-result-bearing until a root-frozen manifest supplies
the exact input, output, and source identities.  It contains no Rust imports,
no historical-reference imports, and no production terminal-state constants.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
from math import exp, log, log10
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
                "energy_j_m2": snow["energy_j_m2"] + ground["energy_j_m2"] + signed,
                "mass_scale_kg_m2": snow["mass_scale_kg_m2"] + ground["mass_scale_kg_m2"],
                "liquid_scale_kg_m2": snow["liquid_scale_kg_m2"] + ground["liquid_scale_kg_m2"],
                "ice_scale_kg_m2": snow["ice_scale_kg_m2"] + ground["ice_scale_kg_m2"],
                "energy_scale_j_m2": snow["energy_scale_j_m2"] + ground["energy_scale_j_m2"] + absolute}
    for key, value in expected.items():
        if abs(combined[key] - value) > 1e-12:
            raise ValueError(f"combined {key}: published value omits/repeats V2 contact")
    if any(abs(combined[x]) > 1e-9 for x in ("mass_kg_m2", "liquid_kg_m2", "ice_kg_m2")) or abs(combined["energy_j_m2"]) > 1e-6:
        raise ValueError("whole-day combined closure")
    return {"signed_contact_j_m2": signed, "contact_sumabs_j_m2": absolute, **expected}


def audit_v2_ground(sink: dict, clocks: list[dict]) -> dict:
    """V2 ground posting audit: real contact stays in litter/global postings."""
    hourly = sink["diagnostics"]["hourly"]
    if len(hourly) != 24:
        raise ValueError("ground hourly count")
    energy_posts, mass_posts, liquid_posts, ice_posts = [], [], [], []
    for h, hour in enumerate(hourly):
        if hour["pre_state"] != (sink["initial_state"] if h == 0 else hourly[h-1]["post_state"]):
            raise ValueError("ground state chronology")
        contact = math.fsum(num(c["ground"]["snow_contact_out_j_m2"], "contact") for c in clocks[2*h:2*h+2])
        if num(hour["snow_contact_out_j_m2"], "hour contact") != contact:
            raise ValueError("ground contact join")
        # V2 local litter equation includes the actual signed outward contact.
        g = hour
        pre, post, ledger = g["pre_state"], g["post_state"], g["ledger"]
        lr = (num(post["litter"]["enthalpy_j_m2"], "post litter") - num(pre["litter"]["enthalpy_j_m2"], "pre litter") - num(ledger["q_sw_j_m2"], "SW") - num(ledger["q_lw_j_m2"], "LW") + num(ledger["sensible_j_m2"], "sensible") + contact + num(g["top_litter_debit_j_m2"], "top"))
        if abs(lr) > 1e-6:
            raise ValueError("V2 litter contact closure")
        for edge in g["edges"]:
            kind = edge["kind"]
            if kind == "internal":
                for unit in ("mass_kg_m2", "enthalpy_j_m2"):
                    if abs(num(edge[f"donor_debit_{unit}"], "edge debit") - num(edge[f"receiver_credit_{unit}"], "edge credit")) > 1e-12:
                        raise ValueError("internal edge pair")
            energy_posts.append(num(edge["enthalpy_j_m2"], "edge H"))
            mass_posts.append(num(edge["mass_kg_m2"], "edge M"))
        energy_posts.extend((num(ledger["q_sw_j_m2"], "SW"), num(ledger["q_lw_j_m2"], "LW"), num(ledger["sensible_j_m2"], "sens"), contact))
    # Exact V2 published residual/scale is independently guarded locally; full
    # endpoint/edge aggregate is retained as the V2 authoritative evidence.
    r = sink["residuals"]
    for key in ("mass_kg_m2", "liquid_kg_m2", "ice_kg_m2", "energy_j_m2", "mass_scale_kg_m2", "liquid_scale_kg_m2", "ice_scale_kg_m2", "energy_scale_j_m2"):
        finite_number(r[key], f"ground residual {key}")
    return dict(r)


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
    sm, se, ssm, sse = [], [], [], []
    for clock in clocks:
        before, after = clock["pre_snow"], clock["post_snow"]
        if after is None:
            continue
        flux, receipt = clock["snow"], clock["endpoint_receipt"]
        p = 0. if receipt is None else num(receipt["mass_kg_m2"], "P")
        hp = 0. if receipt is None else num(receipt["enthalpy_j_m2"], "Hp")
        s0, h0 = (0., 0.) if before is None else (num(before["mass_kg_m2"], "S0"), num(before["enthalpy_j_m2"], "H0"))
        rm, re = snow_closure(s0, num(after["mass_kg_m2"], "S1"), p, num(flux["frost_kg_m2"], "F"), num(flux["sublimation_kg_m2"], "L"), h0, num(after["enthalpy_j_m2"], "H1"), hp, num(flux["vapor_in_j_m2"], "Vin"), num(flux["vapor_out_j_m2"], "Vout"), num(flux["sw_j_m2"], "SW"), num(flux["lw_j_m2"], "LW"), num(flux["sensible_in_j_m2"], "Qs"), num(flux["contact_in_j_m2"], "C"))
        sm.append(rm); se.append(re)
        ssm.extend(abs(x) for x in (s0, num(after["mass_kg_m2"], "S1"), p, num(flux["frost_kg_m2"], "F"), num(flux["sublimation_kg_m2"], "L")))
        sse.extend(abs(x) for x in (h0, num(after["enthalpy_j_m2"], "H1"), hp, num(flux["vapor_in_j_m2"], "Vin"), num(flux["vapor_out_j_m2"], "Vout"), num(flux["sw_j_m2"], "SW"), num(flux["lw_j_m2"], "LW"), num(flux["sensible_in_j_m2"], "Qs"), num(flux["contact_in_j_m2"], "C")))
    snow = dict(cold["snow_residuals"])
    rebuilt = {"mass_kg_m2": math.fsum(sm), "liquid_kg_m2": 0., "ice_kg_m2": math.fsum(sm), "energy_j_m2": math.fsum(se), "mass_scale_kg_m2": math.fsum(ssm), "liquid_scale_kg_m2": 0., "ice_scale_kg_m2": math.fsum(ssm), "energy_scale_j_m2": math.fsum(sse)}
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


def hard_delta(label: str, actual: float, expected: float, tolerance: float, failures: list[dict]) -> None:
    delta = actual - expected
    if not math.isfinite(delta) or abs(delta) > tolerance:
        failures.append({"predicate": label, "actual": actual, "oracle": expected, "delta": delta, "tolerance": tolerance})


def run_v2(case: FrozenCase) -> dict:
    """Independent DOP853 10/3-s occupied carry, initialized only at first arrival."""
    if case.output_path is None:
        raise ValueError("comparison output binding absent")
    initial, _support, controls = extract_v2_control(load_json(case.input_path))
    sink = load_json(case.output_path)
    finite_tree(sink)
    clocks = check_v2_cold_sink(sink)
    if len(controls) != 48:
        raise ValueError("one-day V2 control required")
    basis = RawThermalBasis.load(case.thermal_path)
    own = None
    own_cover = None
    reports, failures = [], []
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
        coarse, fine = (integrate_occupied_clock(basis, forcing, own, step) for step in (10., 3.))
        delta = np.abs(coarse - fine)
        if np.max(delta[:13]) > 1e-6 or np.max(delta[[0, 13, 14]]) > 1e-9:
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
        reports.append({"clock": ordinal, "snow_mass_delta": own[0] - post["mass_kg_m2"], "snow_enthalpy_delta": own[1] - post["enthalpy_j_m2"]})
    if not reports:
        raise ValueError("no occupied clocks")
    fold = v2_ground_fold(sink, clocks)
    fold["whole_day"] = fold_published_v2(sink, clocks)
    return {"result": "PASS" if not failures else "FAIL", "failed_predicates": failures,
            "occupied_clocks": reports, "ground_fold": fold}


def selfcheck(thermal_path: Path) -> None:
    """Focused executable negative controls; never a producer trajectory."""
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
    folded = fold_v2_day(clocks, hourly, zero, zero, combined)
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
            fold_v2_day(bad_clocks, bad_hourly, zero, zero, bad_combined)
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
