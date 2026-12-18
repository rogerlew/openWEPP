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
from datetime import date, datetime, timedelta, timezone
from math import exp, log, log10, sin, cos, pi
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from scipy.interpolate import BarycentricInterpolator
from scipy.integrate import solve_ivp

import native_b_daylight_optics as daylight_optics

SIGMA = 5.6703744191844294e-8
H = 6.62607015e-34
C = 299792458.0
KB = 1.380649e-23
TF = 273.15
EXPECTED_RAW_BASIS = "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7"
EXPECTED_THERMAL = "a6900d2ef80de17c857dbdeb319e71dac025e1e436c737706b5e26f0af662712"
AGE_INDEX = 32
SNOW_SW_INDEX = 33
LITTER_SW_INDEX = 34
DAYLIGHT_STATE_SIZE = 35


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
    frozen_tolerances = {
        "mass_kg_m2": 1e-9, "energy_j_m2": 1e-6,
        "age_moment_kg_day_m2": 1e-9, "cover_fraction": 1e-12,
        "history_kg_m2": 1e-9, "drainage_kg_m2": 1e-9,
        "refinement_mass_kg_m2": 1e-9,
        "refinement_energy_j_m2": 1e-6,
        "refinement_age_moment_kg_day_m2": 1e-9,
    }
    require_keys(case.comparison_tolerances, set(frozen_tolerances), "comparison_tolerances")
    if case.comparison_tolerances != frozen_tolerances:
        raise ValueError("comparison_tolerances must equal pre-result frozen quantity limits")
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
                   BarycentricInterpolator(mass, np.eye(33), rng=0), temperatures,
                   BarycentricInterpolator(temperatures, integrals, rng=0), {})

    def material_integral(self, temperature_k: float, mass: float) -> np.ndarray:
        if not 265. <= temperature_k <= 320.:
            raise ValueError("25-node oracle Planck preparation domain")
        return np.einsum("mc,m->c", self.material_integrals(temperature_k), self.mass_interpolator(mass))

    def sky_integral(self, lw_down_w_m2: float, mass: float) -> np.ndarray:
        if lw_down_w_m2 == 0.:
            return np.zeros(4)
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


def cold_rhs(basis: RawThermalBasis, forcing: ColdForcing, initial_mass: float,
             diagnostic_bounds: dict[str, float] | None = None):
    """Build independent extensive-state RHS: S,Hsnow,Hlitter,Hsoil[10], integrals."""
    if any(x.shape != (10,) for x in (forcing.soil_heat_capacity_j_m2_k,
                                      forcing.soil_resistance_m2_k_w,
                                      forcing.soil_water_kg_m2)):
        raise ValueError("cold support requires ten soil layers")
    scalar = (forcing.air_k, forcing.humidity_kg_kg, forcing.pressure_pa, forcing.wind_m_s,
              forcing.reference_height_m, forcing.displacement_m, forcing.momentum_roughness_m,
              forcing.ground_roughness_m, forcing.lw_down_w_m2, forcing.cover,
              forcing.covered_mass_kg_m2, forcing.contact_resistance_m2_k_w,
              forcing.litter_heat_capacity_j_m2_k)
    if not all(math.isfinite(value) for value in scalar):
        raise ValueError("nonfinite cold RHS forcing")
    if (not 250. <= forcing.air_k <= 320. or not 0. <= forcing.humidity_kg_kg < 1. or forcing.pressure_pa <= 0.
            or forcing.wind_m_s <= 0. or forcing.reference_height_m <= forcing.displacement_m
            or forcing.displacement_m < 0. or forcing.momentum_roughness_m <= 0.
            or forcing.ground_roughness_m <= 0. or forcing.reference_height_m - forcing.displacement_m <= forcing.momentum_roughness_m or forcing.lw_down_w_m2 < 0.
            or forcing.cover <= 0. or forcing.covered_mass_kg_m2 <= 0.):
        raise ValueError("cold RHS physical forcing domain")
    if (not all(np.isfinite(value).all() and np.all(value > 0.) for value in
                (forcing.soil_heat_capacity_j_m2_k, forcing.soil_resistance_m2_k_w, forcing.soil_water_kg_m2))
            or forcing.contact_resistance_m2_k_w <= 0.0 or forcing.litter_heat_capacity_j_m2_k <= 0.0):
        raise ValueError("cold resistance/capacity")
    ustar = .4 * forcing.wind_m_s / log((forcing.reference_height_m - forcing.displacement_m) / forcing.momentum_roughness_m)
    transfer = forcing.pressure_pa / (287.05 * forcing.air_k) * ustar
    # r23 snow neutral conductance is its own supported law, not bare-ground g.
    snow_transfer = forcing.pressure_pa / (287.05 * forcing.air_k) * forcing.cover * .16 * forcing.wind_m_s / log(1000.)**2
    bare_transfer = transfer * .4 / .13 * (forcing.ground_roughness_m * ustar / 1.5e-5) ** (-.45)
    if not math.isfinite(initial_mass) or initial_mass <= 0.:
        raise ValueError("initial cold mass")
    def rhs(_t: float, y: np.ndarray) -> np.ndarray:
        delta_mass = float(y[0])
        snow_mass, snow_h, litter_h = initial_mass + delta_mass, y[1], y[2]
        if diagnostic_bounds is not None:
            translated_scale = 1e-14 + 3e-13 * abs(delta_mass)
            absolute_scale = 1e-14 + 3e-13 * abs(snow_mass)
            for name, value in (("delta_mass", delta_mass),
                                ("physical_mass", snow_mass),
                                ("translated_error_scale", translated_scale),
                                ("absolute_error_scale", absolute_scale)):
                diagnostic_bounds[f"{name}_min"] = min(diagnostic_bounds[f"{name}_min"], value)
                diagnostic_bounds[f"{name}_max"] = max(diagnostic_bounds[f"{name}_max"], value)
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


def daylight_rhs(core_rhs, forcing: ColdForcing, initial_mass: float, solar_context):
    """Append NG39 SW integrals to the immutable 33-state cold thermal core."""
    solar_basis, hourly, mask, mu, clock_index, cache = solar_context
    key = daylight_optics.cache_key(solar_basis, forcing.cover, mu, hourly, mask)
    def rhs(t: float, y: np.ndarray) -> np.ndarray:
        if y.shape != (DAYLIGHT_STATE_SIZE,) or not math.isfinite(y[AGE_INDEX]):
            raise ValueError("daylight state/age")
        core = core_rhs(t, y[:33])
        if not any(hourly):
            return np.r_[core, 0., 0.]
        prepared = cache.get(key)
        if prepared is None:
            prepared = daylight_optics.prepare_shortwave_table(solar_basis, forcing.cover, mu, hourly, mask)
            cache[key] = prepared
        covered_mass = (initial_mass + float(y[0])) / forcing.cover
        snow_sw, litter_sw, bare_sw, occupied_minus_bare_sw = prepared.evaluate(covered_mass)[clock_index]
        if not (math.isfinite(snow_sw) and math.isfinite(litter_sw) and snow_sw >= 0. and litter_sw >= 0.):
            raise ValueError("daylight SW receipt")
        if abs(litter_sw - (bare_sw + occupied_minus_bare_sw)) > 1e-9:
            raise ValueError("litter bare-plus-delta reconstruction")
        out = np.r_[core, snow_sw, litter_sw]
        # The cold core has no SW term.  These are total occupied receiver
        # receipts, each applied once, while slots 33/34 retain their gross
        # integrals for independent publication comparison.
        out[1] += snow_sw
        out[2] += litter_sw
        return out
    return rhs


def _integrate_occupied_clock(basis: RawThermalBasis, forcing: ColdForcing, initial: np.ndarray,
                              max_step_s: float, solar_context=None) -> tuple[np.ndarray, dict]:
    """Independent DOP853 carry; callers apply endpoint P/H/cover exactly once."""
    size = 33 if solar_context is None else DAYLIGHT_STATE_SIZE
    if initial.shape != (size,) or max_step_s not in (10.0, 3.0):
        raise ValueError("oracle state/refinement contract")
    initial_mass = float(initial[0])
    coordinate = initial.copy()
    coordinate[0] = 0.
    bounds = {f"{name}_{edge}": (math.inf if edge == "min" else -math.inf)
              for name in ("delta_mass", "physical_mass", "translated_error_scale", "absolute_error_scale")
              for edge in ("min", "max")}
    core = cold_rhs(basis, forcing, initial_mass, bounds)
    rhs = core if solar_context is None else daylight_rhs(core, forcing, initial_mass, solar_context)
    result = solve_ivp(rhs, (0., 1800.), coordinate, method="DOP853",
                       rtol=3e-13, atol=1e-14, max_step=max_step_s)
    if not result.success or result.t[-1] != 1800.:
        raise ValueError(f"DOP853 failure: {result.message}")
    # Convert the coordinate only after all adaptive/RHS diagnostics have been
    # captured; mutating result.y before measuring would mix coordinate systems.
    terminal = result.y[:, -1].copy()
    terminal[0] += initial_mass
    return terminal, {"accepted_steps": int(result.t.size - 1), "nfev": int(result.nfev),
                      **{name: float(value) for name, value in bounds.items()}}

def integrate_occupied_clock(basis: RawThermalBasis, forcing: ColdForcing, initial: np.ndarray,
                             max_step_s: float, solar_context=None) -> np.ndarray:
    """Canonical DOP853 integration; callers receive absolute mass once."""
    return _integrate_occupied_clock(basis, forcing, initial, max_step_s, solar_context)[0]

def integrate_occupied_clock_diagnostics(basis: RawThermalBasis, forcing: ColdForcing, initial: np.ndarray,
                                         max_step_s: float, solar_context=None) -> tuple[np.ndarray, dict]:
    """The same canonical integration, exposing only executed-solver diagnostics."""
    return _integrate_occupied_clock(basis, forcing, initial, max_step_s, solar_context)


def apply_right_endpoint(state: np.ndarray, receipt_mass_kg_m2: float,
                         receipt_enthalpy_j_m2: float) -> np.ndarray:
    """The sole material credit for a sealed RightEndpoint dry receipt."""
    if state.shape not in ((33,), (DAYLIGHT_STATE_SIZE,)) or receipt_mass_kg_m2 < 0. or not np.isfinite(receipt_enthalpy_j_m2):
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


PROVENANCE_KEYS = {"producer_id", "source_uri", "method", "assumptions"}
BINDING_KEYS = {"run_id", "source_id", "provider_id", "tile_id", "area_id", "area_m2", "calendar", "epoch_utc"}
CALORIC_PROVENANCE_KEYS = {"humidity_convention", "conversion_method", "conversion_reference", "source_identity", "support", "units"}
DRY_RECEIPT_KEYS = {"receipt_id", "run_id", "source_id", "provider_id", "tile_id", "area_id", "utc_date", "day_ordinal", "clock_ordinal", "start_epoch_s", "end_epoch_s", "phase", "producer_profile", "caloric_model_id", "mass_kg_m2", "enthalpy_j_m2", "temperature_k", "receiver_lineage", "provenance", "solver_witness"}


def provenance(value: object, label: str) -> dict:
    """The V2 authority grammar has no open provenance extension point."""
    value = require_keys(value, PROVENANCE_KEYS, label)
    if (not all(isinstance(value[k], str) and value[k] for k in ("producer_id", "source_uri", "method"))
            or not isinstance(value["assumptions"], list) or not all(isinstance(x, str) for x in value["assumptions"])):
        raise ValueError(f"{label} closed provenance values")
    return value


def caloric_provenance(value: object, label: str) -> dict:
    value = require_keys(value, CALORIC_PROVENANCE_KEYS, label)
    if (not all(isinstance(value[key], str) and value[key] for key in CALORIC_PROVENANCE_KEYS)
            or value["humidity_convention"] not in {"DirectVaporPressure", "RelativeHumidityWater", "RelativeHumidityIce"}
            or value["units"] != "Pa"):
        raise ValueError(f"{label} caloric provenance")
    return value


def pc5_dry_residual(temperature_k: float, air_k: float, ea_pa: float) -> float:
    """PC5 scalar operation order from precipitation_caloric.rs/psychrometrics.rs."""
    t_c = temperature_k - TF
    diffusivity = 2.06e-5 * (air_k / TF) ** 1.75
    conductivity = .000063 * air_k + .00673
    latent = 1000. * (2834.1 - .29 * t_c - .004 * t_c**2)
    saturation = 611.15 * math.exp(22.452 * t_c / (272.55 + t_c))
    density = lambda pressure, temperature: .01801528 * pressure / (8.31441 * temperature)
    return density(saturation, temperature_k) + (conductivity / diffusivity) * (temperature_k - air_k) / latent - density(ea_pa, air_k)


def validate_pc5_witness(temperature: float, witness: dict, label: str) -> None:
    air, vapor = witness["air_temperature_k"], witness["actual_vapor_pressure_pa"]
    lo, hi = 250., TF
    flo, fhi = pc5_dry_residual(lo, air, vapor), pc5_dry_residual(hi, air, vapor)
    if not all(math.isfinite(v) for v in (flo, fhi)):
        raise ValueError(f"{label} residual finite")
    if flo == 0. or fhi == 0.:
        endpoint = lo if flo == 0. else hi
        if (temperature.hex() != endpoint.hex() or witness["evaluations"] != 2 or witness["midpoint_evaluations"] != 0
                or float(witness["half_width_k"]).hex() != ((hi-lo)/2.).hex() or float(witness["absolute_residual_kg_m3"]).hex() != (0.).hex()):
            raise ValueError(f"{label} endpoint witness")
        return
    if not (flo < 0. and fhi > 0. and 1 <= witness["midpoint_evaluations"] <= 40):
        raise ValueError(f"{label} witness bracket/count")
    for step in range(1, witness["midpoint_evaluations"] + 1):
        midpoint = (lo + hi) / 2.
        if midpoint == lo or midpoint == hi: raise ValueError(f"{label} witness stagnation")
        value, width = pc5_dry_residual(midpoint, air, vapor), (hi-lo)/4.
        if step == witness["midpoint_evaluations"]:
            if (temperature.hex() != midpoint.hex() or float(witness["half_width_k"]).hex() != width.hex()
                    or float(witness["absolute_residual_kg_m3"]).hex() != abs(value).hex()
                    or width > 5e-9 or abs(value) > 1e-12):
                raise ValueError(f"{label} terminal witness")
            return
        if temperature == midpoint or (width <= 5e-9 and abs(value) <= 1e-12):
            raise ValueError(f"{label} earlier termination")
        if temperature > midpoint:
            if value > 0.: raise ValueError(f"{label} witness path")
            lo = midpoint
        else:
            if value <= 0.: raise ValueError(f"{label} witness path")
            hi = midpoint


def dry_receipt(value: object, run: dict, identity: dict, clock: dict, label: str) -> dict:
    value = require_keys(value, DRY_RECEIPT_KEYS, label)
    if (any(value[key] != run[key] for key in ("run_id", "source_id", "provider_id", "tile_id", "area_id"))
            or any(value[key] != identity[key] for key in ("utc_date", "day_ordinal"))
            or any(value[key] != clock[key] for key in ("clock_ordinal", "start_epoch_s", "end_epoch_s"))
            or value["phase"] != "dry_snow_v1" or value["producer_profile"] != "EXTERNAL_HP_CALORIC_V1"
            or value["caloric_model_id"] != "EXTERNAL_DRY_SNOW_V1"
            or not isinstance(value["receipt_id"], str) or not value["receipt_id"]
            or not isinstance(value["receiver_lineage"], str) or not value["receiver_lineage"]):
        raise ValueError(f"{label} custody")
    caloric_provenance(value["provenance"], f"{label}.provenance")
    mass, enthalpy = num(value["mass_kg_m2"], f"{label}.mass"), num(value["enthalpy_j_m2"], f"{label}.enthalpy")
    witness = value["solver_witness"]
    if mass < 0.:
        raise ValueError(f"{label} negative mass")
    if mass == 0.:
        if enthalpy.hex() != (0.).hex() or value["temperature_k"] is not None or witness is not None:
            raise ValueError(f"{label} zero-envelope semantics")
        return value
    temperature = num(value["temperature_k"], f"{label}.temperature")
    if not 250. <= temperature <= TF or witness is None:
        raise ValueError(f"{label} positive-envelope semantics")
    require_keys(witness, {"air_temperature_k", "actual_vapor_pressure_pa", "evaluations", "midpoint_evaluations", "half_width_k", "absolute_residual_kg_m3"}, f"{label}.solver_witness")
    for key in ("air_temperature_k", "actual_vapor_pressure_pa", "half_width_k", "absolute_residual_kg_m3"):
        num(witness[key], f"{label}.solver_witness.{key}")
    if (not 250. <= witness["air_temperature_k"] <= 320. or witness["actual_vapor_pressure_pa"] < 0.
            or witness["half_width_k"] <= 0. or witness["absolute_residual_kg_m3"] < 0.
            or type(witness["evaluations"]) is not int or type(witness["midpoint_evaluations"]) is not int
            or witness["evaluations"] < 2 or witness["midpoint_evaluations"] < 0
            or witness["evaluations"] != witness["midpoint_evaluations"] + 2):
        raise ValueError(f"{label} solver witness")
    validate_pc5_witness(temperature, witness, label)
    if enthalpy.hex() != (mass * (2106.0 * (temperature - TF))).hex():
        raise ValueError(f"{label} sealed caloric enthalpy")
    return value


def plant_free(value: object, run: dict, label: str) -> None:
    keys = {"binding", "utc_date", "day_ordinal", "support_start_epoch_s", "support_end_epoch_s", "state", "operations", "tissues", "demand_witness", "carried_ws_1", "litter", "provenance"}
    value = require_keys(value, keys, label)
    if binding(value["binding"], f"{label}.binding") != run: raise ValueError(f"{label} binding")
    finite_closed(value["state"], {"pai_1", "lai_1", "root_depth_m", "root_biomass_kg_m2", "live_biomass_kg_m2", "standing_biomass_kg_m2", "flat_biomass_kg_m2", "pending_leaf_kg_m2", "pending_needle_kg_m2", "pending_fine_woody_kg_m2", "growth_state_projection_1"}, f"{label}.state")
    operations = require_keys(value["operations"], {"allocation_kg_m2", "gross_senescence_kg_m2", "decomposition_kg_m2", "harvest_kg_m2", "cut_kg_m2", "graze_kg_m2", "burn_kg_m2", "removal_kg_m2", "management_transition"}, f"{label}.operations")
    for key, item in operations.items():
        if key == "management_transition":
            if type(item) is not bool: raise ValueError(f"{label}.management transition")
        else: num(item, f"{label}.operations.{key}")
    tissues = require_keys(value["tissues"], {"incoming_leaf_kg_m2", "outgoing_leaf_kg_m2", "incoming_needle_kg_m2", "outgoing_needle_kg_m2", "incoming_fine_woody_kg_m2", "outgoing_fine_woody_kg_m2", "status"}, f"{label}.tissues")
    for key, item in tissues.items():
        if key == "status":
            if not isinstance(item, str): raise ValueError(f"{label}.tissue status")
        else: num(item, f"{label}.tissues.{key}")
    witness = require_keys(value["demand_witness"], {"root_depth_m", "lai_1", "ep_m", "transpiration_m", "withdrawal_m", "atmospheric_kind", "provenance"}, f"{label}.demand_witness")
    for key in ("root_depth_m", "lai_1", "ep_m", "transpiration_m", "withdrawal_m"): num(witness[key], f"{label}.demand.{key}")
    if not isinstance(witness["atmospheric_kind"], str): raise ValueError(f"{label}.atmospheric kind")
    provenance(witness["provenance"], f"{label}.demand provenance")
    litter = require_keys(value["litter"], {"material_source_id", "geometry_source_id", "dry_capacity_source_id", "unchanged", "provenance"}, f"{label}.litter")
    if (not all(isinstance(litter[k], str) and litter[k] for k in ("material_source_id", "geometry_source_id", "dry_capacity_source_id")) or type(litter["unchanged"]) is not bool): raise ValueError(f"{label}.litter values")
    provenance(litter["provenance"], f"{label}.litter provenance"); provenance(value["provenance"], f"{label}.provenance")


def binding(value: object, label: str) -> dict:
    value = require_keys(value, BINDING_KEYS, label)
    if (type(value["run_id"]) is not int or value["run_id"] < 0
            or any(not isinstance(value[k], str) or not value[k] for k in BINDING_KEYS - {"run_id", "area_m2"})
            or num(value["area_m2"], f"{label}.area_m2") <= 0
            or value["calendar"] != "proleptic_gregorian_utc"):
        raise ValueError(f"{label} domain")
    try:
        epoch = datetime.strptime(value["epoch_utc"], "%Y-%m-%dT%H:%M:%SZ")
    except (TypeError, ValueError) as error:
        raise ValueError(f"{label} UTC") from error
    if any((epoch.hour, epoch.minute, epoch.second)):
        raise ValueError(f"{label} epoch midnight")
    return value


def closed_v2_input_sections(wire: dict, run: dict) -> None:
    """Authority-derived V2 input grammar; never infer a schema from a producer."""
    initial = require_keys(wire["initial"], {"binding", "native_parameters", "mass_temperature_seed", "provenance"}, "initial")
    if binding(initial["binding"], "initial.binding") != run:
        raise ValueError("initial immutable binding")
    parameters = require_keys(initial["native_parameters"], {"litter_depth_m", "litter_dry_density_kg_m3", "litter_specific_heat_j_kg_k", "soil_b", "soil_depth_m", "soil_dry_k_w_m_k", "soil_porosity", "soil_solid_heat_capacity_j_m3_k", "soil_solid_k_w_m_k", "soil_suction_m"}, "native_parameters")
    seed = require_keys(initial["mass_temperature_seed"], {"litter_liquid_fraction_at_freezing", "litter_temperature_k", "litter_total_water_kg_m2", "soil_temperature_k", "soil_total_water_kg_m2"}, "mass_temperature_seed")
    provenance(initial["provenance"], "initial.provenance")
    for key, values in parameters.items():
        if key.startswith("soil_") and (not isinstance(values, list) or len(values) != 10):
            raise ValueError("native parameter ten-layer cardinality")
        if isinstance(values, list):
            for value in values: num(value, f"native parameter {key}")
        else: num(values, f"native parameter {key}")
    if (parameters["litter_depth_m"] <= 0. or parameters["litter_dry_density_kg_m3"] <= 0. or parameters["litter_specific_heat_j_kg_k"] <= 0.
            or any(value <= 0. for key in ("soil_depth_m", "soil_solid_heat_capacity_j_m3_k", "soil_suction_m", "soil_b", "soil_solid_k_w_m_k", "soil_dry_k_w_m_k") for value in parameters[key])
            or any(not 0. < value < 1. for value in parameters["soil_porosity"])): raise ValueError("native parameter domain")
    for key in ("soil_temperature_k", "soil_total_water_kg_m2"):
        if not isinstance(seed[key], list) or len(seed[key]) != 10:
            raise ValueError("native seed ten-layer cardinality")
        for value in seed[key]: num(value, f"native seed {key}")
    for key in ("litter_total_water_kg_m2", "litter_temperature_k"):
        num(seed[key], f"native seed {key}")
    freezing = seed["litter_liquid_fraction_at_freezing"]
    if freezing is not None: num(freezing, "native seed freezing fraction")
    if (seed["litter_total_water_kg_m2"] < 0. or any(value < 0. for value in seed["soil_total_water_kg_m2"])
            or (float(seed["litter_temperature_k"]).hex() == float(TF).hex()) != (freezing is not None)
            or freezing is not None and not 0. <= freezing <= 1.): raise ValueError("native seed domain")
    hydraulics = require_keys(wire["hydraulics"], {"percolation", "subsurface", "layers", "provenance"}, "hydraulics")
    percolation = require_keys(hydraulics["percolation"], {"water_balance_cadence", "soil_water_initial_m", "reconcile_legacy_soil_water_from_layers", "same_pass_infiltration_m", "same_pass_infiltration_lineage", "tillage_depth_m", "lane_substeps", "restrictive_layer_enabled", "restrictive_layer_conductivity_m_s", "restrictive_layer_thickness_m"}, "hydraulics.percolation")
    subsurface = require_keys(hydraulics["subsurface"], {"avg_slope_1", "slope_length_m", "lateral_anisotropy_ratio_1", "soil_depth_m", "solwpv_mode", "mofe_hourly_carry_arrays_enabled", "lane_substeps", "drainage_capacity_m", "drain_enabled", "drain_depth_m", "drain_spacing_m", "drain_diameter_m"}, "hydraulics.subsurface")
    for key in ("soil_water_initial_m", "same_pass_infiltration_m", "tillage_depth_m", "restrictive_layer_conductivity_m_s", "restrictive_layer_thickness_m"): num(percolation[key], f"percolation.{key}")
    if (percolation["water_balance_cadence"] != "hourly" or type(percolation["lane_substeps"]) is not int or percolation["lane_substeps"] != 24
            or any(type(percolation[key]) is not bool for key in ("reconcile_legacy_soil_water_from_layers", "same_pass_infiltration_lineage", "restrictive_layer_enabled"))
            or any(percolation[key] < 0. for key in ("soil_water_initial_m", "same_pass_infiltration_m", "tillage_depth_m", "restrictive_layer_conductivity_m_s", "restrictive_layer_thickness_m"))
            or percolation["restrictive_layer_enabled"] and percolation["restrictive_layer_thickness_m"] <= 1e-12): raise ValueError("percolation domain")
    for key in ("avg_slope_1", "slope_length_m", "lateral_anisotropy_ratio_1", "soil_depth_m", "drainage_capacity_m", "drain_depth_m", "drain_spacing_m", "drain_diameter_m"): num(subsurface[key], f"subsurface.{key}")
    if (type(subsurface["lane_substeps"]) is not int or subsurface["lane_substeps"] != 24 or type(subsurface["solwpv_mode"]) is not int or subsurface["solwpv_mode"] < 0
            or type(subsurface["mofe_hourly_carry_arrays_enabled"]) is not bool or type(subsurface["drain_enabled"]) is not bool or subsurface["avg_slope_1"] < 0.
            or subsurface["slope_length_m"] <= 1e-12 or subsurface["lateral_anisotropy_ratio_1"] <= 1e-12 or subsurface["soil_depth_m"] <= 1e-12
            or subsurface["drainage_capacity_m"] < 0. or any(subsurface[key] <= 1e-12 for key in ("drain_depth_m", "drain_spacing_m", "drain_diameter_m"))): raise ValueError("subsurface domain")
    if not isinstance(hydraulics["layers"], list) or len(hydraulics["layers"]) != 10:
        raise ValueError("hydraulic layer cardinality")
    layer_keys = {"coca_1", "conductivity_m_s", "depth_m", "field_capacity_m", "field_capacity_theta_1", "frozen_depth_m", "frozen_water_m", "lateral_conductivity_m_s", "porosity_1", "residual_theta_1", "theta_m", "upper_limit_m"}
    for i, layer in enumerate(hydraulics["layers"]):
        require_keys(layer, layer_keys, f"hydraulics.layers[{i}]")
        for key, value in layer.items(): num(value, f"hydraulics.layers[{i}].{key}")
        if (layer["depth_m"] <= 1e-12 or not 1e-12 < layer["porosity_1"] < 1. or not 0. <= layer["residual_theta_1"] < 1.
                or layer["field_capacity_m"] < 0. or layer["upper_limit_m"] <= 1e-12 or layer["conductivity_m_s"] <= 1e-12
                or not 1e-12 < layer["field_capacity_theta_1"] <= 1. or not 1e-12 < layer["coca_1"] <= 1.
                or layer["lateral_conductivity_m_s"] <= 1e-12 or layer["theta_m"] < 0. or layer["frozen_depth_m"] != 0. or layer["frozen_water_m"] != 0.
                or float(layer["depth_m"]).hex() != float(parameters["soil_depth_m"][i]).hex() or float(layer["porosity_1"]).hex() != float(parameters["soil_porosity"][i]).hex()
                or float(layer["field_capacity_m"]).hex() != float((layer["field_capacity_theta_1"] - layer["residual_theta_1"]) * layer["depth_m"]).hex()
                or float(layer["upper_limit_m"]).hex() != float(layer["porosity_1"] * layer["depth_m"] - layer["residual_theta_1"] * layer["depth_m"]).hex()
                or float(layer["theta_m"]).hex() != float(seed["soil_total_water_kg_m2"][i] / 1000. - layer["residual_theta_1"] * layer["depth_m"]).hex()):
            raise ValueError("hydraulic layer domain")
    def rust_left_fold(values: object) -> float:
        total = 0.0
        for value in values:
            total = total + num(value, "native/hydraulic projection")
        return total
    if (float(subsurface["soil_depth_m"]).hex() != rust_left_fold(parameters["soil_depth_m"]).hex()
            or float(percolation["soil_water_initial_m"]).hex() != rust_left_fold(layer["theta_m"] for layer in hydraulics["layers"]).hex()): raise ValueError("native/hydraulic projection")
    provenance(hydraulics["provenance"], "hydraulics.provenance")
    plant = require_keys(wire["plant_free"], {"initial"}, "plant_free")
    plant_free(plant["initial"], run, "plant_free.initial")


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


LEDGER_KEYS = {"liquid_in_kg_m2", "liquid_out_kg_m2", "ice_in_kg_m2", "ice_out_kg_m2", "rain_mass_in_kg_m2", "drain_mass_out_kg_m2", "liquid_energy_in_j_m2", "liquid_energy_out_j_m2", "ice_energy_in_j_m2", "ice_energy_out_j_m2", "rain_energy_in_j_m2", "drain_energy_out_j_m2", "vapor_energy_in_j_m2", "vapor_energy_out_j_m2", "litter_melt_kg_m2", "litter_freeze_kg_m2", "q_sw_j_m2", "q_lw_j_m2", "sensible_j_m2"}
RESIDUAL_KEYS = {"mass_kg_m2", "liquid_kg_m2", "ice_kg_m2", "energy_j_m2", "mass_scale_kg_m2", "liquid_scale_kg_m2", "ice_scale_kg_m2", "energy_scale_j_m2"}
AUTHORITATIVE_KEYS = {"vapor_liquid_mass_in_kg_m2", "vapor_liquid_mass_out_kg_m2", "vapor_ice_mass_in_kg_m2", "vapor_ice_mass_out_kg_m2", "rain_mass_in_kg_m2", "floor_drain_mass_out_kg_m2", "external_ingress_mass_kg_m2", "external_egress_mass_kg_m2", "internal_debit_mass_kg_m2", "internal_credit_mass_kg_m2", "liquid_energy_in_j_m2", "liquid_energy_out_j_m2", "ice_energy_in_j_m2", "ice_energy_out_j_m2", "rain_energy_in_j_m2", "floor_drain_energy_out_j_m2", "external_ingress_energy_j_m2", "external_egress_energy_j_m2", "internal_debit_energy_j_m2", "internal_credit_energy_j_m2", "q_sw_j_m2", "q_lw_j_m2", "sensible_j_m2", "plant_export_mass_debit_kg_m2", "plant_export_mass_credit_kg_m2", "plant_export_energy_debit_j_m2", "plant_export_energy_credit_j_m2"}


def finite_closed(value: object, keys: set[str], label: str) -> dict:
    value = require_keys(value, keys, label)
    for key in keys: num(value[key], f"{label}.{key}")
    return value


def column_state(value: object, label: str) -> dict:
    value = require_keys(value, {"litter", "soil"}, label)
    litter_keys = {"total_water_kg_m2", "capacity_state", "liquid_kg_m2", "ice_kg_m2", "enthalpy_j_m2", "temperature_k"}
    litter = require_keys(value["litter"], litter_keys, f"{label}.litter")
    for key in litter_keys - {"capacity_state"}: num(litter[key], f"{label}.litter.{key}")
    # capacity_state is a literal state tag, never a boolean/numeric surrogate.
    if value["litter"]["capacity_state"] not in ("Free", "CapacityActive"):
        raise ValueError(f"{label}.litter capacity state")
    if not isinstance(value["soil"], list) or len(value["soil"]) != 10:
        raise ValueError(f"{label}.soil cardinality")
    soil_keys = {"total_water_kg_m2", "liquid_kg_m2", "ice_kg_m2", "enthalpy_j_m2", "temperature_k"}
    for i, state in enumerate(value["soil"]): finite_closed(state, soil_keys, f"{label}.soil[{i}]")
    return value


def edge(value: object, label: str) -> None:
    common = {"kind", "mass_kg_m2", "enthalpy_j_m2", "donor_debit_mass_kg_m2", "donor_debit_enthalpy_j_m2", "receiver_credit_mass_kg_m2", "receiver_credit_enthalpy_j_m2"}
    kind = value.get("kind") if isinstance(value, dict) else None
    variants = {
        "external_ingress": common | {"receiver_layer", "donor_lineage"},
        "external_egress": common | {"donor_layer", "donor_lineage", "receiver_lineage", "sink"},
        "internal": common | {"donor_layer", "receiver_layer", "donor_lineage", "receiver_lineage", "source"},
    }
    if kind not in variants: raise ValueError(f"{label} kind")
    value = require_keys(value, variants[kind], label)
    for key in ("mass_kg_m2", "enthalpy_j_m2"):
        num(value[key], f"{label}.{key}")
    if kind == "external_ingress":
        if value["donor_debit_mass_kg_m2"] is not None or value["donor_debit_enthalpy_j_m2"] is not None: raise ValueError(f"{label} ingress nullable")
    elif kind == "external_egress":
        if value["receiver_credit_mass_kg_m2"] is not None or value["receiver_credit_enthalpy_j_m2"] is not None or value["sink"] not in ("BottomPercolation", "TileDrain", "Lateral", "TopSaturation", "Plant"): raise ValueError(f"{label} egress nullable")
    else:
        if value["source"] not in ("Percolation", "NativePoreCap"): raise ValueError(f"{label} internal source")
    for key in ("donor_debit_mass_kg_m2", "donor_debit_enthalpy_j_m2", "receiver_credit_mass_kg_m2", "receiver_credit_enthalpy_j_m2"):
        if value[key] is not None: num(value[key], f"{label}.{key}")


def validate_v2_sink_wire(sink: dict) -> None:
    """Exhaustive NG37 SinkV2 DTO admission before reconstruction/numerics."""
    require_keys(sink, {"schema", "version", "sink_id", "binding", "identity", "requests", "rain_receipts", "initial_state", "final_state", "authoritative", "diagnostics", "residuals", "plant_free", "cold_snow"}, "NativeDailySinkV2")
    if sink["schema"] != "openwepp.native-daily-sink" or sink["version"] != 2: raise ValueError("SinkV2 header")
    run = binding(sink["binding"], "SinkV2.binding")
    identity = require_keys(sink["identity"], {"source_id", "provider_id", "tile_id", "area_id", "day_ordinal", "utc_date", "start_epoch_s", "end_epoch_s", "day_interval_id"}, "SinkV2.identity")
    if any(identity[k] != run[k] for k in ("source_id", "provider_id", "tile_id", "area_id")): raise ValueError("SinkV2 identity binding")
    require_keys(sink["sink_id"], {"run_id", "lane_id", "day_ordinal", "day_interval_id"}, "SinkV2.sink_id")
    if sink["sink_id"] != {"run_id": run["run_id"], "lane_id": 0, "day_ordinal": identity["day_ordinal"], "day_interval_id": identity["day_interval_id"]}: raise ValueError("SinkV2 sink identity")
    if not isinstance(sink["requests"], list) or len(sink["requests"]) != 24 or not isinstance(sink["rain_receipts"], list) or len(sink["rain_receipts"]) != 24: raise ValueError("SinkV2 request/rain cardinality")
    seen_rain = set()
    request_keys = {"interval_id", "provider_id", "area_id", "start_epoch_s", "duration_s", "trace", "forcing", "boundary", "provenance"}
    rain_keys = {"receipt_id", "run_id", "source_id", "provider_id", "tile_id", "area_id", "utc_date", "day_ordinal", "hour_ordinal", "interval_id", "start_epoch_s", "end_epoch_s", "phase", "caloric_profile", "rain_rate_kg_m2_s", "mass_kg_m2", "enthalpy_j_m2", "temperature_k", "receiver_lineage", "provenance"}
    for h, (request, rain) in enumerate(zip(sink["requests"], sink["rain_receipts"])):
        require_keys(request, request_keys, f"SinkV2.request[{h}]"); provenance(request["provenance"], f"SinkV2.request[{h}].provenance")
        require_keys(request["forcing"], {"boundary_temperature_k", "specific_humidity_kg_kg", "sw_direct_vis_w_m2", "sw_diffuse_vis_w_m2", "sw_direct_nir_w_m2", "sw_diffuse_nir_w_m2", "lw_down_w_m2", "rain_kg_m2_s", "ground_snow_kg_m2", "terminal_packet"}, f"SinkV2.request[{h}].forcing")
        require_keys(request["boundary"], {"provider_id", "area_id", "pai_1", "canopy_provider_id", "pressure_pa", "wind_m_s", "reference_height_m", "displacement_m", "momentum_roughness_m", "ground_roughness_m", "vis_albedo_1", "nir_albedo_1", "emissivity_1", "neutral"}, f"SinkV2.request[{h}].boundary")
        forcing, boundary = request["forcing"], request["boundary"]
        if (request["provider_id"] != run["provider_id"] or request["area_id"] != run["area_id"]
                or request["start_epoch_s"] != identity["start_epoch_s"] + 3600*h or request["duration_s"] != 3600
                or request["interval_id"] != 24 * identity["day_ordinal"] + h + 1 or type(request["trace"]) is not bool or request["trace"]
                or boundary["provider_id"] != run["provider_id"] or boundary["area_id"] != run["area_id"]
                or forcing["rain_kg_m2_s"] != 0. or forcing["ground_snow_kg_m2"] != 0. or forcing["terminal_packet"] is not False
                or not 250. <= num(forcing["boundary_temperature_k"], "SinkV2 forcing temperature") <= 320.
                or not 0. <= num(forcing["specific_humidity_kg_kg"], "SinkV2 forcing humidity") < 1.
                or any(num(forcing[key], f"SinkV2 forcing {key}") < 0. for key in ("sw_direct_vis_w_m2", "sw_diffuse_vis_w_m2", "sw_direct_nir_w_m2", "sw_diffuse_nir_w_m2", "lw_down_w_m2"))
                or boundary["pai_1"] != 0. or boundary["canopy_provider_id"] is not None or boundary["neutral"] is not True
                or num(boundary["pressure_pa"], "SinkV2 pressure") <= 0. or num(boundary["wind_m_s"], "SinkV2 wind") <= 0.
                or num(boundary["reference_height_m"], "SinkV2 reference") <= num(boundary["displacement_m"], "SinkV2 displacement")
                or num(boundary["displacement_m"], "SinkV2 displacement") < 0. or num(boundary["momentum_roughness_m"], "SinkV2 momentum") <= 0.
                or num(boundary["ground_roughness_m"], "SinkV2 ground roughness") <= 0.
                or not 0. <= num(boundary["vis_albedo_1"], "SinkV2 VIS albedo") <= 1. or not 0. <= num(boundary["nir_albedo_1"], "SinkV2 NIR albedo") <= 1.
                or not 0. < num(boundary["emissivity_1"], "SinkV2 emissivity") <= 1.):
            raise ValueError("SinkV2 request custody/domain")
        require_keys(rain, rain_keys, f"SinkV2.rain[{h}]"); provenance(rain["provenance"], f"SinkV2.rain[{h}].provenance")
        if (rain["receipt_id"] in seen_rain or not isinstance(rain["receipt_id"], str) or not rain["receipt_id"]
                or any(rain[k] != run[k] for k in ("run_id", "source_id", "provider_id", "tile_id", "area_id"))
                or rain["utc_date"] != identity["utc_date"] or rain["day_ordinal"] != identity["day_ordinal"]
                or rain["interval_id"] != request["interval_id"] or rain["hour_ordinal"] != h
                or rain["start_epoch_s"] != request["start_epoch_s"] or rain["end_epoch_s"] != rain["start_epoch_s"] + 3600
                or rain["phase"] != "liquid_v1" or rain["caloric_profile"] != "liquid_v1" or rain["rain_rate_kg_m2_s"] != 0.
                or rain["mass_kg_m2"] != 0. or rain["enthalpy_j_m2"] != 0. or not 250. <= num(rain["temperature_k"], "SinkV2 rain temperature") <= 320.
                or not isinstance(rain["receiver_lineage"], str) or not rain["receiver_lineage"]): raise ValueError("SinkV2 rain identity")
        seen_rain.add(rain["receipt_id"])
    plant = sink["plant_free"]
    plant_free(plant, run, "SinkV2.plant_free")
    if (plant["utc_date"] != identity["utc_date"] or plant["day_ordinal"] != identity["day_ordinal"]
            or plant["support_start_epoch_s"] != identity["start_epoch_s"] or plant["support_end_epoch_s"] != identity["end_epoch_s"]
            or plant["carried_ws_1"] != 1. or any(num(value, "SinkV2 plant zero") != 0. for section in (plant["state"], plant["operations"], plant["tissues"], plant["demand_witness"])
                   for key, value in section.items() if key not in {"management_transition", "status", "atmospheric_kind", "provenance"})
            or plant["operations"]["management_transition"] is not False or plant["tissues"]["status"] != "complete_zero"
            or plant["demand_witness"]["atmospheric_kind"] != "pt" or plant["litter"]["unchanged"] is not True):
        raise ValueError("SinkV2 plant-free custody/zero")
    column_state(sink["initial_state"], "SinkV2.initial_state"); column_state(sink["final_state"], "SinkV2.final_state")
    finite_closed(sink["authoritative"], AUTHORITATIVE_KEYS, "SinkV2.authoritative"); finite_closed(sink["residuals"], RESIDUAL_KEYS, "SinkV2.residuals")
    diag = require_keys(sink["diagnostics"], {"hourly", "vapor_energy_in_j_m2", "vapor_energy_out_j_m2", "wb14_partitions", "gross_melt_kg_m2", "gross_freeze_kg_m2"}, "SinkV2.diagnostics")
    if num(diag["gross_melt_kg_m2"], "SinkV2 gross melt") < 0. or num(diag["gross_freeze_kg_m2"], "SinkV2 gross freeze") < 0.:
        raise ValueError("SinkV2 negative gross phase")
    if not isinstance(diag["hourly"], list) or len(diag["hourly"]) != 24 or not isinstance(diag["wb14_partitions"], list) or len(diag["wb14_partitions"]) != 24: raise ValueError("SinkV2 hourly cardinality")
    for h, record in enumerate(diag["hourly"]):
        keys = {"hour_ordinal", "interval_id", "receipt_id", "pre_state", "post_state", "ledger", "top_litter_debit_j_m2", "top_soil_credit_j_m2", "internal_owner_debits_j_m2", "internal_receiver_credits_j_m2", "soil_melt_kg_m2", "soil_freeze_kg_m2", "transport_soil_melt_kg_m2", "transport_soil_freeze_kg_m2", "snow_contact_out_j_m2", "edges"}
        require_keys(record, keys, f"SinkV2.hourly[{h}]"); column_state(record["pre_state"], f"hourly[{h}].pre"); column_state(record["post_state"], f"hourly[{h}].post"); finite_closed(record["ledger"], LEDGER_KEYS, f"hourly[{h}].ledger")
        if record["hour_ordinal"] != h or type(record["interval_id"]) is not int or type(record["receipt_id"]) is not str: raise ValueError("SinkV2 hourly identity")
        for key, length in (("internal_owner_debits_j_m2", 9), ("internal_receiver_credits_j_m2", 9), ("soil_melt_kg_m2", 10), ("soil_freeze_kg_m2", 10), ("transport_soil_melt_kg_m2", 10), ("transport_soil_freeze_kg_m2", 10)):
            if not isinstance(record[key], list) or len(record[key]) != length: raise ValueError(f"hourly {key} cardinality")
            for item in record[key]: num(item, f"hourly {key}")
        if (any(num(item, f"hourly {key}") < 0. for key in ("soil_melt_kg_m2", "soil_freeze_kg_m2", "transport_soil_melt_kg_m2", "transport_soil_freeze_kg_m2") for item in record[key])
                or num(record["ledger"]["litter_melt_kg_m2"], "hourly litter melt") < 0.
                or num(record["ledger"]["litter_freeze_kg_m2"], "hourly litter freeze") < 0.):
            raise ValueError("hourly negative gross phase")
        for key in ("top_litter_debit_j_m2", "top_soil_credit_j_m2", "snow_contact_out_j_m2"): num(record[key], f"hourly {key}")
        if not isinstance(record["edges"], list): raise ValueError("hourly edges")
        for i, item in enumerate(record["edges"]): edge(item, f"hourly[{h}].edges[{i}]")
    for h, part in enumerate(diag["wb14_partitions"]): finite_closed(part, {"hour_ordinal", "ingress_kg_m2", "infiltration_kg_m2", "retention_kg_m2", "runoff_kg_m2", "ingress_j_m2", "infiltration_j_m2", "retention_j_m2", "runoff_j_m2"}, f"partition[{h}]")
    cold = require_keys(sink["cold_snow"], {"control", "raw_basis_sha256", "initial_snow", "final_snow", "initial_cover", "final_cover", "clocks", "snow_residuals", "combined_residuals"}, "SinkV2.cold_snow")
    if cold["control"] != "GRAMMAR_ONLY" and cold["control"] != "ASSUMED_FOR_EXECUTION": raise ValueError("SinkV2 cold control")
    if not isinstance(cold["raw_basis_sha256"], str) or len(cold["raw_basis_sha256"]) != 64: raise ValueError("SinkV2 raw basis")
    snow_state(cold["initial_snow"], "SinkV2.initial_snow"); snow_state(cold["final_snow"], "SinkV2.final_snow")
    for name in ("initial_cover", "final_cover"):
        cover = require_keys(cold[name], COVER_KEYS, f"SinkV2.{name}")
        require_keys(cover["next_clock"], {"tile", "provider", "ordinal", "exact_start_seconds", "exact_end_seconds"}, f"SinkV2.{name}.cursor")
        for key in ("fraction", "history_kg_m2", "prior_drainage_kg_m2", "shape_exponent", "sigma_topo_m"): num(cover[key], f"SinkV2.{name}.{key}")
    if not isinstance(cold["clocks"], list) or len(cold["clocks"]) != 48: raise ValueError("SinkV2 cold clock cardinality")
    finite_closed(cold["snow_residuals"], RESIDUAL_KEYS, "SinkV2 snow residuals"); finite_closed(cold["combined_residuals"], RESIDUAL_KEYS, "SinkV2 combined residuals")


def check_v2_cold_sink(sink: dict) -> list[dict]:
    """Strictly admit V2 cold operands before any independent comparison."""
    validate_v2_sink_wire(sink)
    require_keys(sink, {"schema", "version", "sink_id", "binding", "identity", "requests", "rain_receipts",
                        "initial_state", "final_state", "authoritative", "diagnostics", "residuals",
                        "plant_free", "cold_snow"}, "NativeDailySinkV2")
    require_keys(sink["sink_id"], {"run_id", "lane_id", "day_ordinal", "day_interval_id"}, "SinkV2 sink_id")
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
        if identity["ordinal"] != 48 * sink["sink_id"]["day_ordinal"] + number or identity["exact_end_seconds"] - identity["exact_start_seconds"] != 1800:
            raise ValueError(f"clock[{number}] chronology")
        if prior_end is not None and identity["exact_start_seconds"] != prior_end:
            raise ValueError(f"clock[{number}] continuity")
        prior_end = identity["exact_end_seconds"]
        before, after = snow_state(clock["pre_snow"], f"clock[{number}].pre_snow"), snow_state(clock["post_snow"], f"clock[{number}].post_snow")
        require_keys(clock["pre_cover"], COVER_KEYS, f"clock[{number}].pre_cover")
        require_keys(clock["post_cover"], COVER_KEYS, f"clock[{number}].post_cover")
        ground, flux = require_keys(clock["ground"], GROUND_KEYS, f"clock[{number}].ground"), require_keys(clock["snow"], SNOW_FLUX_KEYS, f"clock[{number}].snow")
        column_state(ground["pre_state"], f"clock[{number}].ground.pre_state")
        column_state(ground["post_state"], f"clock[{number}].ground.post_state")
        finite_closed(ground["ledger"], LEDGER_KEYS, f"clock[{number}].ground.ledger")
        for key, length in (("internal_owner_debits_j_m2", 9), ("internal_receiver_credits_j_m2", 9), ("soil_melt_kg_m2", 10), ("soil_freeze_kg_m2", 10)):
            if not isinstance(ground[key], list) or len(ground[key]) != length:
                raise ValueError(f"clock[{number}].ground {key} cardinality")
            for item in ground[key]: num(item, f"clock[{number}].ground.{key}")
        for key in ("top_litter_debit_j_m2", "top_soil_credit_j_m2", "snow_contact_out_j_m2"):
            num(ground[key], f"clock[{number}].ground.{key}")
        if any(type(flux[k]) not in (int, float) or not np.isfinite(flux[k]) for k in SNOW_FLUX_KEYS):
            raise ValueError(f"clock[{number}] snow finite")
        if flux["frost_kg_m2"] < 0. or flux["sublimation_kg_m2"] < 0. or flux["vapor_in_j_m2"] < 0. or flux["vapor_out_j_m2"] < 0.:
            raise ValueError(f"clock[{number}] gross vapor")
        if flux["contact_in_j_m2"] != ground["snow_contact_out_j_m2"]:
            raise ValueError(f"clock[{number}] paired contact")
        if flux["sw_j_m2"] < 0. or ground["ledger"]["q_sw_j_m2"] < 0.:
            raise ValueError(f"clock[{number}] negative SW receiver")
        if before is None and flux["sw_j_m2"] != 0.:
            raise ValueError(f"clock[{number}] absent snow SW")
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
    if (cold["initial_snow"] != clocks[0]["pre_snow"] or cold["initial_cover"] != clocks[0]["pre_cover"]
            or cold["final_snow"] != clocks[-1]["post_snow"] or cold["final_cover"] != clocks[-1]["post_cover"]):
        raise ValueError("V2 cold top endpoints")
    return clocks


def extract_v2_control(input_wire: dict) -> tuple[dict, dict, list[dict]]:
    """Preflight the complete V2 wire before selecting an output day.

    The V2 layer count is ten; the run itself admits one or more consecutive
    days.  This deliberately returns all clocks: selection happens only after
    the sink has been bound to its enclosing immutable run/day identity.
    """
    require_keys(input_wire, {"schema", "version", "run_binding", "lane", "initial", "hydraulics", "plant_free", "cold_support", "days"}, "SuppliedNativeGroundRunV2")
    if input_wire["schema"] != "openwepp.supplied-native-ground" or input_wire["version"] != 2:
        raise ValueError("V2 input header")
    support = input_wire["cold_support"]
    require_keys(support, {"support_id", "material", "site", "raw_basis", "cover"}, "cold_support")
    require_keys(support["cover"], {"sigma_topo_m", "provenance"}, "cold support cover")
    if num(support["cover"]["sigma_topo_m"], "support sigma") < 0.:
        raise ValueError("cold support cover provenance")
    provenance(support["cover"]["provenance"], "cold support cover provenance")
    require_keys(support["site"], {"area_id", "provider_id", "latitude_deg", "longitude_deg", "elevation_m", "timezone"}, "cold support site")
    require_keys(support["raw_basis"], {"basis_id", "sha256", "length_bytes"}, "cold raw basis")
    if (support["raw_basis"] != {"basis_id": "OPENWEPP_COLD_RAW_BASIS_V1", "sha256": EXPECTED_RAW_BASIS, "length_bytes": 9227603}
            or support["material"] != {"density_kg_m3": 100.0, "grain_radius_um": 100.0}):
        raise ValueError("cold raw support")
    if (not -90. <= num(support["site"]["latitude_deg"], "cold site latitude") <= 90.
            or not 0. <= num(support["site"]["longitude_deg"], "cold site longitude") < 360.
            or not math.isfinite(num(support["site"]["elevation_m"], "cold site elevation"))
            or support["site"]["timezone"] != "UTC"):
        raise ValueError("cold site domain")
    binding = input_wire["run_binding"]
    binding = globals()["binding"](binding, "run binding")
    try:
        epoch = datetime.strptime(binding["epoch_utc"], "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)
    except (TypeError, ValueError) as error:
        raise ValueError("run binding UTC midnight") from error
    if epoch.hour or epoch.minute or epoch.second or support["site"]["provider_id"] != binding["provider_id"] or support["site"]["area_id"] != binding["area_id"]:
        raise ValueError("run/support binding")
    if input_wire["lane"] != {"lane_id": 0}:
        raise ValueError("V2 lane topology")
    closed_v2_input_sections(input_wire, binding)
    if num(support["cover"]["sigma_topo_m"], "support sigma") != 25.:
        raise ValueError("frozen cold-control sigma")
    days = input_wire["days"]
    if not isinstance(days, list) or not days:
        raise ValueError("V2 days")
    selected, clock_ids, proposal_ids, request_ids, rain_ids, endpoint_ids = [], set(), set(), set(), set(), set()
    for day_index, day in enumerate(days):
        require_keys(day, {"identity", "forcing_source", "requests", "rain_receipts", "wb14", "root_demand", "plant_free_day", "cold_snow"}, f"days[{day_index}]")
        identity = day["identity"]
        required_identity = {"source_id", "provider_id", "tile_id", "area_id", "day_ordinal", "utc_date", "start_epoch_s", "end_epoch_s", "day_interval_id"}
        require_keys(identity, required_identity, f"days[{day_index}].identity")
        d = identity["day_ordinal"]
        if type(d) is not int or d != day_index or any(identity[x] != binding[x] for x in ("source_id", "provider_id", "tile_id", "area_id")):
            raise ValueError("V2 day/run binding")
        start = 86400 * d
        if identity["start_epoch_s"] != start or identity["end_epoch_s"] != start + 86400 or identity["day_interval_id"] != d + 1 or identity["utc_date"] != (epoch + timedelta(seconds=start)).date().isoformat():
            raise ValueError("V2 day UTC/support")
        wb14 = require_keys(day["wb14"], {"identity", "tile_id", "receiver_lineage", "effective_conductivity_m_s", "matric_potential_m", "storage_capacity_m", "depression_storage_capacity_m", "provenance"}, f"days[{day_index}].wb14")
        if wb14["identity"] != identity or wb14["tile_id"] != binding["tile_id"] or not isinstance(wb14["receiver_lineage"], str): raise ValueError("WB14 day binding")
        for key in ("effective_conductivity_m_s", "matric_potential_m", "storage_capacity_m", "depression_storage_capacity_m"):
            if num(wb14[key], f"wb14.{key}") < 0.: raise ValueError("WB14 nonnegative domain")
        provenance(wb14["provenance"], "wb14 provenance")
        root = require_keys(day["root_demand"], {"identity", "source_lineage", "root_depth_m", "lai_1", "management_pltol", "demand", "ep_m", "transpiration_m", "withdrawal_m", "provenance"}, f"days[{day_index}].root_demand")
        if root["identity"] != identity or root["management_pltol"] is not None or not isinstance(root["source_lineage"], str): raise ValueError("root day binding")
        demand = require_keys(root["demand"], {"kind", "eu_m"}, "root demand")
        if demand["kind"] != "pt" or num(demand["eu_m"], "root demand eu") != 0.: raise ValueError("plant-free root demand kind")
        for key in ("root_depth_m", "lai_1", "ep_m", "transpiration_m", "withdrawal_m"):
            if num(root[key], f"root.{key}") != 0.: raise ValueError("plant-free root zero")
        provenance(root["provenance"], "root provenance")
        plant = day["plant_free_day"]
        plant_free(plant, binding, f"days[{day_index}].plant_free_day")
        if (plant["utc_date"] != identity["utc_date"] or plant["day_ordinal"] != d
                or plant["support_start_epoch_s"] != start or plant["support_end_epoch_s"] != start + 86400
                or plant["carried_ws_1"] != 1.
                or any(num(value, "plant-free zero") != 0. for section in (plant["state"], plant["operations"], plant["tissues"], plant["demand_witness"])
                       for key, value in section.items() if key not in {"management_transition", "status", "atmospheric_kind", "provenance"})
                or plant["operations"]["management_transition"] is not False or plant["tissues"]["status"] != "complete_zero"
                or plant["demand_witness"]["atmospheric_kind"] != "pt" or plant["litter"]["unchanged"] is not True):
            raise ValueError("plant-free day zero/support")
        cold = day["cold_snow"]
        require_keys(day["forcing_source"], PROVENANCE_KEYS, f"days[{day_index}].forcing_source")
        provenance(day["forcing_source"], f"days[{day_index}].forcing_source")
        if (not isinstance(day["rain_receipts"], list) or len(day["rain_receipts"]) != 24
                or not isinstance(day["requests"], list) or len(day["requests"]) != 24):
            raise ValueError("V2 day hourly cardinality")
        for h, request in enumerate(day["requests"]):
            require_keys(request, {"interval_id", "provider_id", "area_id", "start_epoch_s", "duration_s", "trace", "forcing", "boundary", "provenance"}, f"request[{day_index},{h}]")
            require_keys(request["forcing"], {"boundary_temperature_k", "specific_humidity_kg_kg", "sw_direct_vis_w_m2", "sw_diffuse_vis_w_m2", "sw_direct_nir_w_m2", "sw_diffuse_nir_w_m2", "lw_down_w_m2", "rain_kg_m2_s", "ground_snow_kg_m2", "terminal_packet"}, f"request forcing[{day_index},{h}]")
            require_keys(request["boundary"], {"provider_id", "area_id", "pai_1", "canopy_provider_id", "pressure_pa", "wind_m_s", "reference_height_m", "displacement_m", "momentum_roughness_m", "ground_roughness_m", "vis_albedo_1", "nir_albedo_1", "emissivity_1", "neutral"}, f"request boundary[{day_index},{h}]")
            provenance(request["provenance"], f"request provenance[{day_index},{h}]")
            if request["provider_id"] != binding["provider_id"] or request["area_id"] != binding["area_id"] or request["boundary"]["provider_id"] != binding["provider_id"] or request["boundary"]["area_id"] != binding["area_id"]:
                raise ValueError("request/boundary immutable binding")
            forcing, boundary = request["forcing"], request["boundary"]
            if (request["start_epoch_s"] != start + 3600*h or request["duration_s"] != 3600
                    or request["interval_id"] != 24*d+h+1 or type(request["trace"]) is not bool or request["trace"]
                    or type(forcing["terminal_packet"]) is not bool or forcing["terminal_packet"]
                    or forcing["rain_kg_m2_s"] != 0. or forcing["ground_snow_kg_m2"] != 0.
                    or not 250. <= num(forcing["boundary_temperature_k"], "forcing air") <= 320.
                    or not 0. <= num(forcing["specific_humidity_kg_kg"], "forcing humidity") < 1.
                    or any(num(forcing[key], f"forcing {key}") < 0. for key in ("sw_direct_vis_w_m2", "sw_diffuse_vis_w_m2", "sw_direct_nir_w_m2", "sw_diffuse_nir_w_m2", "lw_down_w_m2"))
                    or boundary["pai_1"] != 0. or boundary["canopy_provider_id"] is not None or boundary["neutral"] is not True
                    or num(boundary["pressure_pa"], "boundary pressure") <= 0. or num(boundary["wind_m_s"], "boundary wind") <= 0.
                    or num(boundary["reference_height_m"], "boundary reference") <= num(boundary["displacement_m"], "boundary displacement")
                    or num(boundary["displacement_m"], "boundary displacement") < 0. or num(boundary["momentum_roughness_m"], "boundary roughness") <= 0.
                    or num(boundary["ground_roughness_m"], "boundary ground roughness") <= 0.
                    or not 0. <= num(boundary["vis_albedo_1"], "boundary VIS albedo") <= 1.
                    or not 0. <= num(boundary["nir_albedo_1"], "boundary NIR albedo") <= 1.
                    or not 0. < num(boundary["emissivity_1"], "boundary emissivity") <= 1.):
                raise ValueError("request forcing/boundary domain")
        receipt_keys = {"receipt_id", "run_id", "source_id", "provider_id", "tile_id", "area_id", "utc_date", "day_ordinal", "hour_ordinal", "interval_id", "start_epoch_s", "end_epoch_s", "phase", "caloric_profile", "rain_rate_kg_m2_s", "mass_kg_m2", "enthalpy_j_m2", "temperature_k", "receiver_lineage", "provenance"}
        for h, receipt in enumerate(day["rain_receipts"]):
            require_keys(receipt, receipt_keys, f"rain receipt[{day_index},{h}]")
            provenance(receipt["provenance"], f"rain receipt provenance[{day_index},{h}]")
            if (any(receipt[k] != binding[k] for k in ("run_id", "source_id", "provider_id", "tile_id", "area_id"))
                    # SC-NATIVEPARAM-001: hour_ordinal is local h; only
                    # interval_id is global (24*d+h+1).  The retained copy
                    # incorrectly treated the receipt ordinal as global.
                    or receipt["hour_ordinal"] != h or receipt["interval_id"] != day["requests"][h]["interval_id"]
                    or receipt["start_epoch_s"] != day["requests"][h]["start_epoch_s"] or receipt["end_epoch_s"] != receipt["start_epoch_s"] + 3600
                    or receipt["utc_date"] != identity["utc_date"] or receipt["day_ordinal"] != d
                    or receipt["phase"] != "liquid_v1" or receipt["caloric_profile"] != "liquid_v1"
                    or receipt["rain_rate_kg_m2_s"] != 0. or receipt["mass_kg_m2"] != 0. or receipt["enthalpy_j_m2"] != 0.
                    or not 250. <= num(receipt["temperature_k"], "rain receipt temperature") <= 320.
                    or not isinstance(receipt["receiver_lineage"], str) or not receipt["receiver_lineage"] or receipt["receipt_id"] in rain_ids):
                raise ValueError("rain receipt immutable binding")
            rain_ids.add(receipt["receipt_id"])
        require_keys(cold, {"control", "support_id", "clocks"}, f"days[{day_index}].cold_snow")
        if cold["control"] != "ASSUMED_FOR_EXECUTION" or cold["support_id"] != support["support_id"]:
            raise ValueError("cold control custody")
        clocks = cold["clocks"]
        if not isinstance(clocks, list) or len(clocks) != 48 or len(day["requests"]) != 24:
            raise ValueError("V2 48/24 cardinality")
        for ordinal, clock in enumerate(clocks):
            require_keys(clock, {"clock_ordinal", "start_epoch_s", "end_epoch_s", "thermal_interval_id", "cover_proposal_id", "right_endpoint_dry_snow"}, f"clock[{day_index},{ordinal}]")
            global_ordinal = 48 * day["identity"]["day_ordinal"] + ordinal
            expected_start = start + 1800 * ordinal
            if (clock["clock_ordinal"] != global_ordinal or clock["start_epoch_s"] != expected_start
                    or clock["end_epoch_s"] != expected_start + 1800 or global_ordinal in clock_ids):
                raise ValueError("V2 clock chronology")
            clock_ids.add(global_ordinal)
            request = day["requests"][ordinal // 2]
            if (request["start_epoch_s"] != start + 3600 * (ordinal // 2) or request["duration_s"] != 3600
                    or request["interval_id"] != 24 * d + ordinal // 2 + 1 or (ordinal % 2 == 0 and request["interval_id"] in request_ids)
                    or not (request["start_epoch_s"] <= clock["start_epoch_s"] and clock["end_epoch_s"] <= request["start_epoch_s"] + request["duration_s"])):
                raise ValueError("clock/request containment")
            if ordinal % 2 == 0:
                request_ids.add(request["interval_id"])
            for name in ("thermal_interval_id", "cover_proposal_id"):
                value = clock[name]
                if type(value) is not int or value <= 0 or value in proposal_ids or value in request_ids:
                    raise ValueError("V2 combined interval namespace")
                proposal_ids.add(value)
            endpoint = clock["right_endpoint_dry_snow"]
            if endpoint is not None:
                if not isinstance(endpoint, dict) or endpoint.get("receipt_id") in endpoint_ids:
                    raise ValueError("V2 global endpoint receipt identity")
                dry_receipt(endpoint, binding, identity, clock, f"endpoint[{day_index},{ordinal}]")
                endpoint_ids.add(endpoint["receipt_id"])
            selected.append({"binding": binding, "day": day, "clock": clock, "request": request})
    if proposal_ids & request_ids:
        raise ValueError("V2 proposal/request namespace alias")
    return input_wire["initial"], support, selected


def validate_v2_join(controls: list[dict], clocks: list[dict], support: dict) -> None:
    """Binding-first exact one-day output join, before numerical reconstruction."""
    if len(controls) != len(clocks) or len(clocks) != 48:
        raise ValueError("V2 input/output clock bijection")
    seen_ids, seen_receipts = set(), set()
    previous_snow = None
    previous_cover = None
    have_previous = False
    binding = controls[0].get("binding") if controls else None
    day_ordinal = controls[0]["day"]["identity"]["day_ordinal"] if controls else None
    if day_ordinal == 0:
        initial_cover = clocks[0]["pre_cover"]
        initial_cursor = initial_cover["next_clock"]
        expected_shape = 200. / max(10., num(support["cover"]["sigma_topo_m"], "support sigma"))
        if (clocks[0]["pre_snow"] is not None or any(num(initial_cover[k], "initial cover") != 0. for k in ("fraction", "history_kg_m2", "prior_drainage_kg_m2"))
                or num(initial_cover["sigma_topo_m"], "initial sigma") != num(support["cover"]["sigma_topo_m"], "support sigma")
                or abs(num(initial_cover["shape_exponent"], "initial shape") - expected_shape) > 1e-12
                or initial_cursor != {"tile": 0, "provider": 0, "ordinal": 0, "exact_start_seconds": 0, "exact_end_seconds": 1800}):
            raise ValueError("required bare V2 initial cover/cursor")
    for local_ordinal, (control, output) in enumerate(zip(controls, clocks)):
        ordinal = 48 * day_ordinal + local_ordinal if day_ordinal is not None else local_ordinal
        inp, out = control["clock"], output["identity"]
        key = (out["tile"], out["provider"], out["ordinal"], out["exact_start_seconds"], out["exact_end_seconds"])
        if key in seen_ids or out["tile"] != 0 or out["provider"] != 0 or out["ordinal"] != ordinal or inp["clock_ordinal"] != ordinal:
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
            if not exact_wire_equal(receipt, incoming) or receipt["receipt_id"] in seen_receipts:
                raise ValueError("replayed or altered endpoint receipt")
            day = control["day"]["identity"]
            if binding is None:
                raise ValueError("endpoint binding absent")
            dry_receipt(receipt, binding, day, inp, "output DrySnowReceipt")
            seen_receipts.add(receipt["receipt_id"])
        radiation = output["radiation"]
        if radiation is not None and radiation["raw_basis_sha256"] != support["raw_basis"]["sha256"]:
            raise ValueError("foreign radiation raw basis")
        if radiation is not None:
            site = support["site"]
            if radiation["latitude_deg"] != site["latitude_deg"] or radiation["longitude_deg"] != site["longitude_deg"]:
                raise ValueError("foreign radiation site")
            if radiation["lw_down_w_m2"] != control["request"]["forcing"]["lw_down_w_m2"]:
                raise ValueError("radiation LW/forcing mismatch")
            if radiation["hour_start_epoch_s"] != control["request"]["start_epoch_s"]:
                raise ValueError("radiation clock/date support")
            if output["pre_snow"] is not None:
                forcing_sw = ("sw_direct_vis_w_m2", "sw_diffuse_vis_w_m2", "sw_direct_nir_w_m2", "sw_diffuse_nir_w_m2")
                expected_hourly = [control["request"]["forcing"][key] for key in forcing_sw]
                if (not exact_wire_equal(radiation["hourly_sw_w_m2"], expected_hourly)
                        or num(radiation["carried_fraction"], "radiation carried fraction") != num(output["pre_cover"]["fraction"], "pre-cover fraction")):
                    raise ValueError("occupied daylight SW/cover custody")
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
                if num(receipt["mass_kg_m2"], "zero envelope mass") == 0.:
                    if post is not None or any(output["post_cover"][key] != output["pre_cover"][key]
                                           for key in ("fraction", "history_kg_m2", "prior_drainage_kg_m2", "shape_exponent", "sigma_topo_m")):
                        raise ValueError("zero endpoint must not create material")
                    cursor = output["post_cover"]["next_clock"]
                    if (cursor["ordinal"] != ordinal + 1 or cursor["tile"] != 0 or cursor["provider"] != 0
                            or cursor["exact_start_seconds"] != out["exact_end_seconds"] or cursor["exact_end_seconds"] != out["exact_end_seconds"] + 1800):
                        raise ValueError("zero endpoint cursor")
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
        if (next_id["ordinal"] != ordinal + 1 or next_id["tile"] != 0 or next_id["provider"] != 0
                or next_id["exact_start_seconds"] != out["exact_end_seconds"] or next_id["exact_end_seconds"] != out["exact_end_seconds"] + 1800):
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
    ks = np.asarray(p["soil_solid_k_w_m_k"], dtype=float)
    if (not (0. < cover <= .04) or snow_mass <= 0. or np.any(~np.isfinite(dz))
            or np.any(~np.isfinite(phi)) or np.any(~np.isfinite(cs)) or np.any(~np.isfinite(kd))
            or np.any(~np.isfinite(ks)) or np.any(dz <= 0.) or np.any((phi <= 0.) | (phi >= 1.))
            or np.any(cs <= 0.) or np.any(kd <= 0.) or np.any(ks <= 0.)):
        raise ValueError("cold RHS material/cover domain")
    if any(num(x["ice_kg_m2"], "soil ice") != 0. for x in soil):
        raise ValueError("thawed soil required")
    capacity = dz * (1. - phi) * cs + 4218. * mass
    # The cold support is thawed: Ke=max(0,1+log10(Sr)); ksolid is required by NP16.
    sr = mass / (1000. * dz * phi)
    if np.any(sr < 0.) or np.any(sr > 1.):
        raise ValueError("soil saturation")
    conductivity = np.where(sr <= 1e-7, kd, kd + np.maximum(0., 1. + np.log10(sr)) * (ks ** (1. - phi) * .57 ** phi - kd))
    litter = column["litter"]
    if num(litter["liquid_kg_m2"], "litter liquid") != 0. or num(litter["ice_kg_m2"], "litter ice") != 0.:
        raise ValueError("dry litter required")
    lc = num(p["litter_depth_m"], "litter depth") * num(p["litter_dry_density_kg_m3"], "litter density") * num(p["litter_specific_heat_j_kg_k"], "litter heat")
    pressure, zref, displacement, z0m, z0g = (num(b[k], k) for k in ("pressure_pa", "reference_height_m", "displacement_m", "momentum_roughness_m", "ground_roughness_m"))
    if pressure <= 0. or zref <= displacement or z0m <= 0. or z0g <= 0. or lc <= 0. or np.any(capacity <= 0.) or np.any(conductivity <= 0.):
        raise ValueError("cold RHS atmospheric/resistance domain")
    return ColdForcing(num(met["boundary_temperature_k"], "Ta"), num(met["specific_humidity_kg_kg"], "q"), pressure, num(b["wind_m_s"], "wind"), zref, displacement, z0m, z0g, num(met["lw_down_w_m2"], "LW"), cover, snow_mass / cover, num(p["litter_depth_m"], "litter depth") / .1, lc, capacity, dz / conductivity, mass), mass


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


def v2_ground_fold(sink: dict, clocks: list[dict], phase_ground_closure=None) -> dict:
    """Independent signed-contact and 48-clock/24-hour ground operand fold.

    The optional validator is deliberately narrow: it admits the shared
    GroundClock receipt of a V3 phase clock for the final half-hour while the
    canonical V2 hourly hydraulic posting remains unchanged.  A phase clock
    has no V2 ``snow`` member, because its drainage is a separate paired
    receipt rather than a ground ledger term.
    """
    hourly = sink["diagnostics"]["hourly"]
    if len(hourly) != 24:
        raise ValueError("V2 hourly cardinality")
    contact_abs, contact_signed, detailed = [], [], []
    for h, receipt in enumerate(hourly):
        pair = clocks[2*h:2*h+2]
        first_ground, second_ground = pair[0]["ground"], pair[1]["ground"]
        # `hourly` is the full-hour combined receipt: its pre-state precedes
        # both thermal clocks.  Apply only its once-only hydraulic edges and
        # transport phase shift to thermal-1 poststate below.
        if (first_ground["pre_state"] != receipt["pre_state"]
                or first_ground["post_state"] != second_ground["pre_state"]):
            raise ValueError("V2 thermal/hydraulic bridge ordering")
        if second_ground["post_state"]["litter"] != receipt["post_state"]["litter"]:
            raise ValueError("V2 hydraulic bridge cannot alter litter")
        hydraulic = [{"mass": 0., "liquid": 0., "ice": 0., "energy": 0.} for _ in range(10)]
        for edge in receipt["edges"]:
            kind = edge["kind"]
            sides = (("receiver_layer", 1),) if kind == "external_ingress" else (("donor_layer", -1),) if kind == "external_egress" else (("donor_layer", -1), ("receiver_layer", 1))
            for layer_key, sign in sides:
                layer = edge[layer_key]
                hydraulic[layer]["mass"] += sign * num(edge["mass_kg_m2"], "hydraulic edge mass")
                hydraulic[layer]["liquid"] += sign * num(edge["mass_kg_m2"], "hydraulic edge liquid")
                hydraulic[layer]["energy"] += sign * num(edge["enthalpy_j_m2"], "hydraulic edge enthalpy")
        for layer in range(10):
            melt = num(receipt["transport_soil_melt_kg_m2"][layer], "transport melt")
            freeze = num(receipt["transport_soil_freeze_kg_m2"][layer], "transport freeze")
            hydraulic[layer]["liquid"] += melt - freeze
            hydraulic[layer]["ice"] += freeze - melt
            before, after = second_ground["post_state"]["soil"][layer], receipt["post_state"]["soil"][layer]
            expected = {"total_water_kg_m2": num(before["total_water_kg_m2"], "thermal soil mass") + hydraulic[layer]["mass"],
                        "liquid_kg_m2": num(before["liquid_kg_m2"], "thermal soil liquid") + hydraulic[layer]["liquid"],
                        "ice_kg_m2": num(before["ice_kg_m2"], "thermal soil ice") + hydraulic[layer]["ice"],
                        "enthalpy_j_m2": num(before["enthalpy_j_m2"], "thermal soil energy") + hydraulic[layer]["energy"]}
            limits = {"total_water_kg_m2": 1e-9, "liquid_kg_m2": 1e-9,
                      "ice_kg_m2": 1e-9, "enthalpy_j_m2": 1e-6}
            if any(abs(num(after[field], "hydraulic soil post") - value) > limits[field]
                   for field, value in expected.items()):
                raise ValueError("V2 once-only hydraulic edge/phase bridge")
        next_state = (clocks[2*h+2]["ground"]["pre_state"] if h < 23
                      else sink["final_state"])
        if receipt["post_state"] != next_state:
            raise ValueError("V2 hydraulic post-state continuation")
        values = [num(c["ground"]["snow_contact_out_j_m2"], "clock contact") for c in pair]
        reported = num(receipt["snow_contact_out_j_m2"], "hourly contact")
        if reported != values[0] + values[1]:
            raise ValueError(f"hour {h} V2 signed contact aggregate")
        # Thermal clocks own their gross conductive/radiative and phase terms.
        # The hourly hydraulic receipt may add only edges/transport phase later.
        for key in LEDGER_KEYS:
            if num(receipt["ledger"][key], f"hourly {key}") != sum(num(c["ground"]["ledger"][key], f"clock {key}") for c in pair):
                raise ValueError(f"V2 ordered thermal ledger aggregate {key}")
        for key in ("top_litter_debit_j_m2", "top_soil_credit_j_m2", "internal_owner_debits_j_m2", "internal_receiver_credits_j_m2", "soil_melt_kg_m2", "soil_freeze_kg_m2"):
            hourly_value = receipt[key]
            if isinstance(hourly_value, list):
                if any(num(hourly_value[i], f"hourly {key}") != sum(num(c["ground"][key][i], f"clock {key}") for c in pair) for i in range(len(hourly_value))): raise ValueError(f"V2 ordered thermal aggregate {key}")
            elif num(hourly_value, f"hourly {key}") != sum(num(c["ground"][key], f"clock {key}") for c in pair): raise ValueError(f"V2 ordered thermal aggregate {key}")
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
            if (num(g["ledger"]["litter_melt_kg_m2"], "litter melt") < 0.
                    or num(g["ledger"]["litter_freeze_kg_m2"], "litter freeze") < 0.):
                raise ValueError("negative litter phase operand")
            if "snow" not in c:
                if phase_ground_closure is None:
                    raise ValueError("phase ground validator required")
                phase_ground_closure(c)
                continue
            # Ground closure is deliberately snow-schema independent.  V3
            # phase clocks carry their snow operands under ``integrals``;
            # this fold only consumes the shared ground receipt.  Do not
            # require the V2-only, unused ``snow`` field here.
            pre, post = g["pre_state"], g["post_state"]
            # NG36 receiver equations, reconstructed without sink residuals.
            ledger = g["ledger"]
            liquid_net = math.fsum(num(ledger[k], k) * sign for k, sign in (
                ("liquid_in_kg_m2", 1), ("liquid_out_kg_m2", -1),
                ("rain_mass_in_kg_m2", 1), ("drain_mass_out_kg_m2", -1)))
            ice_net = num(ledger["ice_in_kg_m2"], "ice in") - num(ledger["ice_out_kg_m2"], "ice out")
            melt = num(ledger["litter_melt_kg_m2"], "litter melt")
            freeze = num(ledger["litter_freeze_kg_m2"], "litter freeze")
            for field, increment in (("total_water_kg_m2", liquid_net + ice_net),
                                     ("liquid_kg_m2", liquid_net + melt - freeze),
                                     ("ice_kg_m2", ice_net - melt + freeze)):
                if abs(math.fsum([num(post["litter"][field], field),
                                   -num(pre["litter"][field], field), -increment])) > 1e-9:
                    raise ValueError("detailed litter mass/phase closure")
            energy_net = math.fsum(num(ledger[k], k) * sign for k, sign in (
                ("liquid_energy_in_j_m2", 1), ("liquid_energy_out_j_m2", -1),
                ("ice_energy_in_j_m2", 1), ("ice_energy_out_j_m2", -1),
                ("rain_energy_in_j_m2", 1), ("drain_energy_out_j_m2", -1),
                ("q_sw_j_m2", 1), ("q_lw_j_m2", 1), ("sensible_j_m2", -1)))
            for direction in ("in", "out"):
                if abs(math.fsum([num(ledger[f"vapor_energy_{direction}_j_m2"], "vapor diagnostic"),
                                  -num(ledger[f"liquid_energy_{direction}_j_m2"], "liquid energy"),
                                  -num(ledger[f"ice_energy_{direction}_j_m2"], "ice energy")])) > 1e-6:
                    raise ValueError("detailed vapor diagnostic")
            rl = math.fsum([num(post["litter"]["enthalpy_j_m2"], "post litter"),
                            -num(pre["litter"]["enthalpy_j_m2"], "pre litter"), -energy_net,
                            num(g["snow_contact_out_j_m2"], "contact"),
                            num(g["top_litter_debit_j_m2"], "top litter")])
            if abs(rl) > 1e-6:
                raise ValueError("detailed litter energy closure")
            detailed.append(rl)
            for i, (before, after) in enumerate(zip(pre["soil"], post["soil"])):
                outgoing = 0. if i == 9 else num(owners[i], "owner debit")
                incoming = num(g["top_soil_credit_j_m2"], "top soil") if i == 0 else num(receivers[i - 1], "receiver credit")
                if abs(num(after["enthalpy_j_m2"], "post soil") - num(before["enthalpy_j_m2"], "pre soil") + outgoing + incoming) > 1e-6:
                    raise ValueError(f"detailed soil {i} energy closure")
                melt, freeze = num(g["soil_melt_kg_m2"][i], "thermal melt"), num(g["soil_freeze_kg_m2"][i], "thermal freeze")
                if (abs(num(after["total_water_kg_m2"], "post soil mass") - num(before["total_water_kg_m2"], "pre soil mass")) > 1e-9
                        or abs(num(after["liquid_kg_m2"], "post soil liquid") - num(before["liquid_kg_m2"], "pre soil liquid") - melt + freeze) > 1e-9
                        or abs(num(after["ice_kg_m2"], "post soil ice") - num(before["ice_kg_m2"], "pre soil ice") + melt - freeze) > 1e-9):
                    raise ValueError(f"detailed soil {i} thermal mass/phase closure")
    return {"signed_contact_j_m2": float(math.fsum(contact_signed)), "contact_sumabs_j_m2": float(math.fsum(contact_abs)), "detailed_litter_residual_j_m2": float(math.fsum(detailed))}


def fold_v2_day(clocks: list[dict], hourly: list[dict], snow: dict,
                published_snow: dict, ground: dict, published_ground: dict,
                combined: dict) -> dict:
    """Independent NG36 whole-day 48 thermal/24 hydraulic arithmetic fold.

    `ground` is the independently reconstructed V1 hydraulic posting result;
    no V2 term is allowed to alter its 24 once-only receipt/edge partition.
    """
    required = {"mass_kg_m2", "liquid_kg_m2", "ice_kg_m2", "energy_j_m2", "mass_scale_kg_m2", "liquid_scale_kg_m2", "ice_scale_kg_m2", "energy_scale_j_m2"}
    for name, value in (("snow", snow), ("published snow", published_snow),
                        ("ground", ground), ("published ground", published_ground),
                        ("combined", combined)):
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
    scientific_expected = {
        key: math.fsum([num(snow[key], f"snow {key}"), num(ground[key], f"ground {key}")])
        for key in required
    }
    published_expected = {
        key: num(published_snow[key], f"published snow {key}")
             + num(published_ground[key], f"published ground {key}")
        for key in required
    }
    for key, value in published_expected.items():
        if num(combined[key], f"combined {key}").hex() != value.hex():
            raise ValueError(f"combined {key}: published value omits/repeats V2 contact")
    for axis, unit, absolute_limit in (("mass", "kg_m2", 1e-9),
                                       ("liquid", "kg_m2", 1e-9),
                                       ("ice", "kg_m2", 1e-9),
                                       ("energy", "j_m2", 1e-6)):
        scale = scientific_expected[f"{axis}_scale_{unit}"]
        if scale < 0. or abs(scientific_expected[f"{axis}_{unit}"]) > absolute_limit + 1e-8 * scale:
            raise ValueError("whole-day combined relative closure")
    return {"signed_contact_j_m2": signed, "contact_sumabs_j_m2": absolute,
            **scientific_expected}


def audit_v2_ground(sink, clocks, seen_receipts=None, piece_counts=None, inward=None):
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
    require(inward is None or len(inward) == 24, "inward hourly cardinality")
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
        # V3 paired snow drainage is intentionally a separate receiver
        # posting, never merged into a signed ledger field before abs-scale
        # reconstruction.  ``None`` preserves V2 byte-for-byte behavior.
        if inward is not None:
            mass, energy = inward[h]
            require(math.isfinite(mass) and math.isfinite(energy) and mass >= 0., "inward phase receipt")
            posting["mass"].append(mass); posting["liquid"].append(mass); posting["energy"].append(energy)
            local[0]["mass"].append(mass); local[0]["liquid"].append(mass); local[0]["energy"].append(energy)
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


def ordered_f64_sum(values) -> float:
    """Reproduce a Rust iterator's chronological binary64 fold."""
    total = 0.0
    for value in values:
        total += value
    return total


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
    # Keep these compensated maps for independent scientific closure below.
    rm, re = math.fsum([s_final, -s_initial, *operands_m]), math.fsum([h_final, -h_initial, *operands_e])
    rebuilt = {"mass_kg_m2": rm, "liquid_kg_m2": 0., "ice_kg_m2": rm, "energy_j_m2": re, "mass_scale_kg_m2": abs(s_initial)+abs(s_final)+math.fsum(abs(x) for x in operands_m), "liquid_scale_kg_m2": 0., "ice_scale_kg_m2": abs(s_initial)+abs(s_final)+math.fsum(abs(x) for x in operands_m), "energy_scale_j_m2": abs(h_initial)+abs(h_final)+math.fsum(abs(x) for x in operands_e)}
    # Publication custody is a distinct binary64 grammar: Rust groups the
    # endpoint terms before its ordered iterator fold.  These expected values
    # still come solely from retained raw operands, never published residuals.
    ordered_mass = (s_final - s_initial) + ordered_f64_sum(operands_m)
    ordered_energy = (h_final - h_initial) + ordered_f64_sum(operands_e)
    ordered_mass_scale = (abs(s_initial) + abs(s_final)) + ordered_f64_sum(abs(x) for x in operands_m)
    ordered_energy_scale = (abs(h_initial) + abs(h_final)) + ordered_f64_sum(abs(x) for x in operands_e)
    published_rebuilt = {"mass_kg_m2": ordered_mass, "liquid_kg_m2": 0., "ice_kg_m2": ordered_mass, "energy_j_m2": ordered_energy, "mass_scale_kg_m2": ordered_mass_scale, "liquid_scale_kg_m2": 0., "ice_scale_kg_m2": ordered_mass_scale, "energy_scale_j_m2": ordered_energy_scale}
    for key, value in published_rebuilt.items():
        if num(snow[key], f"published snow {key}").hex() != value.hex():
            raise ValueError(f"published snow {key} differs from operands")
    contacts = math.fsum(num(c["ground"]["snow_contact_out_j_m2"], "contact") for c in clocks)
    scale = math.fsum(abs(num(c["ground"]["snow_contact_out_j_m2"], "contact")) for c in clocks)
    ground = audit_v2_ground(sink, clocks)
    # `audit_v2_ground` has independently checked this retained V1 ground map
    # under its existing scientific/roundoff obligations before it is used as
    # the producer's publication-side direct addend.
    published_ground = dict(sink["residuals"])
    return fold_v2_day(clocks, joined, rebuilt, published_rebuilt, ground,
                       published_ground, cold["combined_residuals"])


def assert_daylight_radiation(clock: dict, ordinal: int, request: dict,
                              binding: dict | None = None, day: dict | None = None) -> tuple[tuple[float, ...], tuple[bool, bool], float]:
    """Independently reconstruct actual SW allocation and NOAA geometry."""
    radiation = clock["radiation"]
    if radiation is None:
        return
    require_keys(radiation, {"raw_basis_sha256", "latitude_deg", "longitude_deg", "utc_year", "utc_day_of_year", "hour_start_epoch_s", "daylight_clock_mask", "effective_cosine", "hourly_sw_w_m2", "clock_sw_w_m2", "lw_down_w_m2", "carried_fraction"}, f"clock[{ordinal}].radiation")
    if (not isinstance(radiation["hourly_sw_w_m2"], list) or not isinstance(radiation["clock_sw_w_m2"], list)
            or len(radiation["hourly_sw_w_m2"]) != 4 or len(radiation["clock_sw_w_m2"]) != 4):
        raise ValueError("radiation SW group cardinality")
    if radiation["raw_basis_sha256"] != EXPECTED_RAW_BASIS:
        raise ValueError("radiation raw basis")
    lat, lon, year, doy = (num(radiation["latitude_deg"], "latitude"),
                           num(radiation["longitude_deg"], "longitude"),
                           radiation["utc_year"], radiation["utc_day_of_year"])
    if not (-90. <= lat <= 90. and 0. <= lon < 360. and type(year) is int
            and type(doy) is int and 1 <= year <= 9999):
        raise ValueError("NOAA site/calendar domain")
    divisor = 366 if year % 4 == 0 and (year % 100 != 0 or year % 400 == 0) else 365
    if not 1 <= doy <= divisor:
        raise ValueError("NOAA day-of-year domain")
    try:
        calendar_midnight = datetime(year, 1, 1, tzinfo=timezone.utc) + timedelta(days=doy - 1)
    except OverflowError as error:
        raise ValueError("NOAA site/calendar domain") from error
    clock_start = clock["identity"]["exact_start_seconds"]
    if type(clock_start) is not int or clock_start < 0:
        raise ValueError("NOAA clock support")
    hour_start = 3600 * (clock_start // 3600)
    if radiation["hour_start_epoch_s"] != hour_start:
        raise ValueError("NOAA hourly custody")
    # Binding is optional only for direct negative controls.  Construct an
    # independent UTC epoch in both modes so quadrature cannot inherit a
    # caller-local/undefined epoch.
    epoch = calendar_midnight - timedelta(seconds=(clock_start // 86400) * 86400)
    if binding is not None or day is not None:
        if binding is None or day is None:
            raise ValueError("incomplete radiation calendar custody")
        try:
            epoch = datetime.strptime(binding["epoch_utc"], "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)
        except (TypeError, ValueError) as error:
            raise ValueError("radiation binding epoch") from error
        instant = epoch + timedelta(seconds=clock_start)
        if (year != instant.year or doy != instant.timetuple().tm_yday
                or day["identity"]["utc_date"] != instant.date().isoformat()
                or calendar_midnight.date() != instant.date()):
            raise ValueError("NOAA UTC-relative calendar custody")
    def mean_cosine(rate: int) -> tuple[float, list[bool]]:
        values = []
        for i in range(3600 * rate):
            # Exact retained sunrise/optics.py NOAA path: UTC year controls
            # the 365/366 divisor, and longitude is east-positive [0,360).
            sample = epoch + timedelta(seconds=hour_start + (i + .5) / rate)
            minute = sample.hour*60. + sample.minute + sample.second/60. + sample.microsecond/6e7
            sample_divisor = 366. if sample.year % 4 == 0 and (sample.year % 100 != 0 or sample.year % 400 == 0) else 365.
            gamma = 2.*pi/sample_divisor*(sample.timetuple().tm_yday - 1. + (minute/60.-12.)/24.)
            equation = 229.18*(.000075+.001868*cos(gamma)-.032077*sin(gamma)-.014615*cos(2*gamma)-.040849*sin(2*gamma))
            decl = (.006918-.399912*cos(gamma)+.070257*sin(gamma)-.006758*cos(2*gamma)
                    +.000907*sin(2*gamma)-.002697*cos(3*gamma)+.00148*sin(3*gamma))
            angle = ((minute + equation + 4.*(lon-360.))/4.-180.)*pi/180.
            values.append(sin(lat*pi/180.)*sin(decl)+cos(lat*pi/180.)*cos(decl)*cos(angle))
        positive = [x > 0. for x in values]
        return (math.fsum(max(0., x)**2 for x in values) / math.fsum(max(0., x) for x in values) if any(positive) else 0., positive)
    m4, p4 = mean_cosine(4)
    m16, p16 = mean_cosine(16)
    if abs(m4-m16) > 1e-8:
        raise ValueError("NOAA 4/s versus 16/s refinement")
    supplied_mask = radiation["daylight_clock_mask"]
    if not isinstance(supplied_mask, list) or len(supplied_mask) != 2 or any(type(x) is not bool for x in supplied_mask):
        raise ValueError("daylight mask shape")
    expected_mask = [any(p16[:3600 * 8]), any(p16[3600 * 8:])]
    expected_mask4 = [any(p4[:1800 * 4]), any(p4[1800 * 4:])]
    if expected_mask4 != expected_mask:
        raise ValueError("NOAA 4/s versus 16/s daylight classification")
    if supplied_mask != expected_mask:
        raise ValueError("NOAA daylight mask")
    eff = radiation["effective_cosine"]
    if (eff is None) != (not any(expected_mask)) or (eff is not None and abs(num(eff, "effective cosine") - m16) > 1e-8):
        raise ValueError("NOAA effective cosine")
    forcing_keys = ("sw_direct_vis_w_m2", "sw_diffuse_vis_w_m2", "sw_direct_nir_w_m2", "sw_diffuse_nir_w_m2")
    hourly = tuple(num(request["forcing"][key], "input hourly SW") for key in forcing_keys)
    if not exact_wire_equal(radiation["hourly_sw_w_m2"], list(hourly)):
        raise ValueError("radiation/input hourly SW")
    allocated = daylight_optics.allocated_groups(hourly, tuple(expected_mask))[ordinal % 2]
    if not exact_wire_equal(radiation["clock_sw_w_m2"], list(allocated)):
        raise ValueError("radiation canonical clock allocation")
    if (allocated[0] > 0. or allocated[2] > 0.) and eff is None:
        raise ValueError("positive beam without cosine")
    return hourly, tuple(expected_mask), (1.0 if m16 == 0. else m16)


def hard_delta(label: str, actual: float, expected: float, tolerance: float, failures: list[dict]) -> None:
    delta = actual - expected
    if not math.isfinite(delta) or abs(delta) > tolerance:
        failures.append({"predicate": label, "actual": actual, "oracle": expected, "delta": delta, "tolerance": tolerance})


def gross_comparison_predicate(actual: float, published: float, tolerance: float) -> bool:
    """Actual per-gross comparison predicate; shared with the no-run mutation control."""
    return math.isfinite(actual) and math.isfinite(published) and abs(actual-published) <= tolerance


def litter_component_diagnostics(gross_increment: np.ndarray, bare_w_m2: float) -> dict:
    """21-gross mapping: appended litter SW is the final element (index 20)."""
    if len(gross_increment) != 21 or not math.isfinite(bare_w_m2):
        raise ValueError("twenty-one gross/litter component mapping")
    total_j = float(gross_increment[-1])
    bare_j = bare_w_m2 * 1800.
    delta_j = math.fsum((total_j, -bare_j))
    if abs(total_j - math.fsum((bare_j, delta_j))) > 1e-6:
        raise ValueError("litter total/bare/delta integral reconstruction")
    return {"total": total_j, "bare": bare_j, "occupied_minus_bare": delta_j}


def exact_wire_equal(left: object, right: object) -> bool:
    """Compare numeric wire values as binary64, retaining signed-zero custody."""
    if isinstance(left, dict) and isinstance(right, dict):
        return left.keys() == right.keys() and all(exact_wire_equal(left[k], right[k]) for k in left)
    if isinstance(left, list) and isinstance(right, list):
        return len(left) == len(right) and all(exact_wire_equal(a, b) for a, b in zip(left, right))
    if type(left) is float or type(right) is float:
        if type(left) not in (int, float) or type(right) not in (int, float):
            return False
        try:
            return float(left).hex() == float(right).hex()
        except OverflowError:
            return False
    return type(left) is type(right) and left == right


def require_sink_input_envelopes(sink: dict, input_day: dict) -> None:
    """Exact non-lossy DayV2 custody join, before any oracle reconstruction."""
    if any(not exact_wire_equal(sink.get(out), input_day[inp]) for out, inp in (
            ("requests", "requests"), ("rain_receipts", "rain_receipts"), ("plant_free", "plant_free_day"))):
        raise ValueError("SinkV2 non-lossy input envelope custody")


def run_v2(case: FrozenCase) -> dict:
    """Independent DOP853 10/3-s occupied carry, initialized only at first arrival."""
    if case.output_path is None:
        raise ValueError("comparison output binding absent")
    initial, support, controls = extract_v2_control(load_json(case.input_path))
    sink = load_json(case.output_path)
    finite_tree(sink)
    # Select only the sink day that is completely preflighted above; all other
    # V2 days remain in the custody/uniqueness preflight, never discarded.
    sink_day = sink.get("sink_id", {}).get("day_ordinal")
    selected = [item for item in controls if item["day"]["identity"]["day_ordinal"] == sink_day]
    if len(selected) != 48:
        raise ValueError("SinkV2 day not bijective to preflighted input")
    binding, day = selected[0]["binding"], selected[0]["day"]["identity"]
    if (sink.get("binding") != binding or sink.get("identity") != day
            or sink.get("sink_id") != {"run_id": binding["run_id"], "lane_id": 0,
                                        "day_ordinal": day["day_ordinal"], "day_interval_id": day["day_interval_id"]}):
        raise ValueError("SinkV2 immutable run/day binding")
    require_sink_input_envelopes(sink, selected[0]["day"])
    clocks = check_v2_cold_sink(sink)
    validate_v2_join(selected, clocks, support)
    basis = RawThermalBasis.load(case.thermal_path)
    solar_basis = daylight_optics.SolarBasis.load()
    solar_cache = {}
    own = None
    own_cover = None
    reports, failures = [], []
    prefix = np.zeros(21)
    for ordinal, (control, clock) in enumerate(zip(selected, clocks)):
        pre = snow_state(clock["pre_snow"], f"pre snow {ordinal}")
        if pre is None:
            continue
        hourly, mask, mu = assert_daylight_radiation(clock, ordinal, control["request"], control["binding"], control["day"])
        ground = clock["ground"]
        if own is None:
            column = ground["pre_state"]
            own = np.r_[pre["mass_kg_m2"], pre["enthalpy_j_m2"], column["litter"]["enthalpy_j_m2"],
                        [x["enthalpy_j_m2"] for x in column["soil"]], np.zeros(19),
                        pre["mass_kg_m2"] * pre["age_days"], 0., 0.]
            own_cover = {k: clock["pre_cover"][k] for k in ("fraction", "history_kg_m2", "prior_drainage_kg_m2", "shape_exponent", "sigma_topo_m")}
        assert own_cover is not None
        cover = num(own_cover["fraction"], "cover")
        start_mass = own[0]
        forcing, soil_mass = forcing_from_v2(initial, control["request"], cover, own[0], ground["pre_state"])
        frost_before = own[13]
        integral_before = own[13:32].copy()
        sw_before = own[SNOW_SW_INDEX:LITTER_SW_INDEX + 1].copy()
        solar_context = (solar_basis, hourly, mask, mu, ordinal % 2, solar_cache)
        coarse, fine = (integrate_occupied_clock(basis, forcing, own, step, solar_context) for step in (10., 3.))
        delta = np.abs(coarse - fine)
        # Age is carried as an extensive M*S moment.  Comparing a derived mean
        # age can hide compensating mass/moment error near small cover.
        if (np.max(delta[1:13]) > case.comparison_tolerances["refinement_energy_j_m2"]
                or np.max(delta[15:32]) > case.comparison_tolerances["refinement_energy_j_m2"]
                or np.max(delta[[0, 13, 14]]) > case.comparison_tolerances["refinement_mass_kg_m2"]
                or delta[AGE_INDEX] > case.comparison_tolerances["refinement_age_moment_kg_day_m2"]
                or np.max(delta[SNOW_SW_INDEX:LITTER_SW_INDEX + 1]) > case.comparison_tolerances["refinement_energy_j_m2"]):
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
        cover_tolerances = {"fraction": "cover_fraction", "history_kg_m2": "history_kg_m2",
                            "prior_drainage_kg_m2": "drainage_kg_m2"}
        for key, tolerance in cover_tolerances.items():
            hard_delta(f"clock[{ordinal}].cover.{key}", num(clock["post_cover"][key], "post cover"), own_cover[key], case.comparison_tolerances[tolerance], failures)
        if (clock["post_cover"]["sigma_topo_m"] != control["day"]["cold_snow"].get("sigma_topo_m", own_cover["sigma_topo_m"])
                or clock["post_cover"]["shape_exponent"] != 200. / max(10., own_cover["sigma_topo_m"])):
            failures.append({"predicate": f"clock[{ordinal}].cover.immutable_sigma_shape", "actual": clock["post_cover"], "oracle": own_cover, "delta": None, "tolerance": "exact"})
        hard_delta(f"clock[{ordinal}].snow_mass", post["mass_kg_m2"], own[0], case.comparison_tolerances["mass_kg_m2"], failures)
        hard_delta(f"clock[{ordinal}].snow_enthalpy", post["enthalpy_j_m2"], own[1], case.comparison_tolerances["energy_j_m2"], failures)
        hard_delta(f"clock[{ordinal}].litter_enthalpy", num(ground["post_state"]["litter"]["enthalpy_j_m2"], "post litter"), own[2], case.comparison_tolerances["energy_j_m2"], failures)
        for layer, state in enumerate(ground["post_state"]["soil"]):
            hard_delta(f"clock[{ordinal}].soil[{layer}].enthalpy", num(state["enthalpy_j_m2"], "post soil"), own[3 + layer], case.comparison_tolerances["energy_j_m2"], failures)
        hard_delta(f"clock[{ordinal}].age_moment", post["age_days"] * post["mass_kg_m2"], own[AGE_INDEX], case.comparison_tolerances["age_moment_kg_day_m2"], failures)
        inc = fine[13:32] - integral_before
        # Ground ledger sensible is outward-ground convention; RHS litter
        # integral is inward. Faces/debits share downward-positive orientation.
        inc = np.r_[inc, fine[SNOW_SW_INDEX] - sw_before[0], fine[LITTER_SW_INDEX] - sw_before[1]]
        expected = [clock["snow"]["frost_kg_m2"], clock["snow"]["sublimation_kg_m2"], clock["snow"]["vapor_in_j_m2"], clock["snow"]["vapor_out_j_m2"], clock["snow"]["lw_j_m2"], ground["ledger"]["q_lw_j_m2"], clock["snow"]["sensible_in_j_m2"], -ground["ledger"]["sensible_j_m2"], clock["snow"]["contact_in_j_m2"], ground["top_litter_debit_j_m2"], *ground["internal_owner_debits_j_m2"], clock["snow"]["sw_j_m2"], ground["ledger"]["q_sw_j_m2"]]
        if len(inc) != 21 or len(expected) != 21:
            raise ValueError("exact twenty-one gross-integral mapping")
        for index, (actual, published) in enumerate(zip(inc, expected)):
            tol = 1e-9 if index < 2 else 1e-6
            if not gross_comparison_predicate(actual, num(published, "published gross"), tol):
                hard_delta(f"clock[{ordinal}].gross[{index}]", num(published, "published gross"), actual, tol, failures)
            prefix[index] += actual - num(published, "published gross")
            if abs(prefix[index]) > tol:
                failures.append({"predicate": f"prefix[{ordinal}].gross[{index}]", "actual": float(prefix[index]), "oracle": 0., "delta": float(prefix[index]), "tolerance": tol})
        # Bare litter absorption is forcing/albedo-only for this clock.  The
        # state retains total occupied SW at index34; reconstruct its signed
        # occupied-minus-bare integral independently for review custody.
        components = solar_cache[daylight_optics.cache_key(solar_basis, cover, mu, hourly, mask)].evaluate((start_mass / cover))[ordinal % 2] if any(hourly) else (0., 0., 0., 0.)
        litter_components = litter_component_diagnostics(inc, components[2])
        reports.append({"clock": ordinal, "snow_mass_delta": own[0] - post["mass_kg_m2"], "snow_enthalpy_delta": own[1] - post["enthalpy_j_m2"], "gross_discrepancy": [float(x) for x in inc - np.asarray(expected)],
                        "litter_sw_components_j_m2": litter_components})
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
    # H1/H3/H5 DTO validator negatives use a 48-clock no-physics skeleton.
    support = {"raw_basis": {"sha256": EXPECTED_RAW_BASIS}, "site": {"latitude_deg":0., "longitude_deg":0.},
               "cover": {"sigma_topo_m": 0.}}
    day = {"identity": {"day_ordinal": 0}}
    controls, clocks = [], []
    for k in range(48):
        start = 1800*k
        controls.append({"day": day, "request": {"interval_id": k//2+1, "start_epoch_s": 3600 * (k//2), "forcing":{"lw_down_w_m2":213.7}}, "clock": {"clock_ordinal": k, "start_epoch_s": start, "end_epoch_s": start+1800, "thermal_interval_id": 100+k, "cover_proposal_id": 200+k, "right_endpoint_dry_snow": None}})
        pre_cover = {"fraction": 0., "history_kg_m2": 0., "prior_drainage_kg_m2": 0., "shape_exponent": 20., "sigma_topo_m": 0., "next_clock": {"tile": 0, "provider": 0, "ordinal": k, "exact_start_seconds": start, "exact_end_seconds": start+1800}}
        post_cover = {**pre_cover, "next_clock": {"tile": 0, "provider": 0, "ordinal": k+1, "exact_start_seconds": start+1800, "exact_end_seconds": start+3600}}
        clocks.append({"identity": {"tile": 0, "provider": 0, "ordinal": k, "exact_start_seconds": start, "exact_end_seconds": start+1800}, "request_interval_id": k//2+1, "thermal_interval_id": 100+k, "cover_proposal_id": 200+k, "pre_snow": None, "post_snow": None, "pre_cover": pre_cover, "post_cover": post_cover, "endpoint_receipt": None, "ground": {}, "snow": {x: 0. for x in SNOW_FLUX_KEYS}, "radiation": None})
    validate_v2_join(controls, clocks, support)
    clocks_rad = copy.deepcopy(clocks)
    clocks_rad[0]["radiation"] = {"raw_basis_sha256":EXPECTED_RAW_BASIS,"latitude_deg":0.,"longitude_deg":0.,"lw_down_w_m2":213.7,"hour_start_epoch_s":0}
    validate_v2_join(controls, clocks_rad, support)
    for field, value in (("latitude_deg", 1.), ("lw_down_w_m2", 200.)):
        bad = copy.deepcopy(clocks_rad); bad[0]["radiation"][field] = value
        try: validate_v2_join(controls, bad, support)
        except ValueError: continue
        raise AssertionError(f"radiation join mutation accepted: {field}")
    for label, mutate in (("identity", lambda c: c[3]["identity"].update(tile=1)), ("forcing", lambda c: c[3].update(request_interval_id=99)), ("proposal", lambda c: c[3].update(cover_proposal_id=9)), ("absentflux", lambda c: c[3]["snow"].update(lw_j_m2=1.)), ("chain", lambda c: c[4].update(pre_cover=dict(c[4]["pre_cover"], fraction=.1)))):
        bad = copy.deepcopy(clocks)
        mutate(bad)
        try:
            validate_v2_join(controls, bad, support)
        except ValueError:
            continue
        raise AssertionError(f"DTO negative accepted: {label}")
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
    folded = fold_v2_day(clocks, hourly, zero, zero, ground_with_contact,
                         ground_with_contact, combined)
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
            fold_v2_day(bad_clocks, bad_hourly, zero, zero, ground_with_contact,
                        ground_with_contact, bad_combined)
        except ValueError:
            continue
        raise AssertionError(f"corrupted {corrupt} fold accepted")
    # The frozen ordinary CLI vector exposed a real two-ULP distinction
    # between the publisher's ordered binary64 fold and compensated science.
    ordered_scale = float.fromhex("0x1.47144ba7af599p+13")
    compensated_scale = float.fromhex("0x1.47144ba7af597p+13")
    if (ordered_scale - compensated_scale != 2.0 * math.ulp(compensated_scale)
            or ordered_scale == compensated_scale):
        raise AssertionError("published ordered/compensated scale discriminator")
    if ordered_f64_sum([1.0e16, 1.0, -1.0e16]) == math.fsum([1.0e16, 1.0, -1.0e16]):
        raise AssertionError("ordered fold discriminator")
    frozen_sink = Path(__file__).with_name("native-b-original-cli-r1") / "native-days" / "20240501" / "lane-000" / "day-1.json"
    frozen = load_json(frozen_sink)
    fold_published_v2(frozen, frozen["cold_snow"]["clocks"])
    compensated = copy.deepcopy(frozen)
    compensated["cold_snow"]["snow_residuals"]["energy_scale_j_m2"] = compensated_scale
    try:
        fold_published_v2(compensated, compensated["cold_snow"]["clocks"])
    except ValueError:
        pass
    else:
        raise AssertionError("compensated publication scale accepted")
    raw_operand = copy.deepcopy(frozen)
    active_clock = next(index for index, clock in enumerate(raw_operand["cold_snow"]["clocks"])
                        if clock["post_snow"] is not None)
    raw_operand["cold_snow"]["clocks"][active_clock]["snow"]["lw_j_m2"] += 1.0
    try:
        fold_published_v2(raw_operand, raw_operand["cold_snow"]["clocks"])
    except ValueError:
        pass
    else:
        raise AssertionError("raw publication operand corruption accepted")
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
    # LW=0 is the contract's analytic sky limit, not an epsilon substitution.
    snow_lw, litter_lw = basis.fluxes(7.5, .0125, 270., 280., 0.)
    if not all(math.isfinite(x) for x in (snow_lw, litter_lw)):
        raise AssertionError("zero-LW analytic limit")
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
