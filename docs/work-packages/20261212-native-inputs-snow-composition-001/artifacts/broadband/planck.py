"""High-precision Planck helpers for the bounded dry-sky experiment.

This is experiment evidence, not a production radiation implementation.
"""

from __future__ import annotations

import hashlib
import json
import math
from pathlib import Path
from typing import Any

from mpmath import mp


mp.dps = max(mp.dps, 75)

# Exact SI definitions, represented from their exact terminating decimals.
H = mp.mpf("6.62607015e-34")
C = mp.mpf("299792458")
K = mp.mpf("1.380649e-23")

_PACKAGE = Path(__file__).resolve().parents[2]
_WORKER = _PACKAGE / "artifacts/history/worker1/inventory.json"
_CLI = _PACKAGE / "artifacts/history/read-cli3/inventory.json"
_WORKER_SHA256 = "3ff655ae4d68dfc13f96e474b9d77141d625ffe00fc2a61d48bd7a3cbef58e72"
_CLI_SHA256 = _WORKER_SHA256


class PlanckInputError(ValueError):
    """A supplied physical value or retained forcing receipt is invalid."""


def _positive_finite(value: Any, name: str) -> mp.mpf:
    try:
        result = mp.mpf(value)
    except (TypeError, ValueError) as error:
        raise PlanckInputError(f"{name} is not numeric") from error
    if not mp.isfinite(result) or result <= 0:
        raise PlanckInputError(f"{name} must be finite and positive")
    return result


def sigma() -> mp.mpf:
    """Return the SI Stefan--Boltzmann constant derived from ``H``, ``C``, ``K``."""
    return 2 * mp.pi**5 * K**4 / (15 * H**3 * C**2)


def temperature(longwave_w_m2: Any) -> mp.mpf:
    """Invert a positive finite Lambertian longwave irradiance to kelvin."""
    longwave = _positive_finite(longwave_w_m2, "longwave_w_m2")
    return mp.root(longwave / sigma(), 4)


def power(wavelength_um: Any, temperature_k: Any) -> mp.mpf:
    """Return blackbody hemispheric spectral exitance in W m^-2 um^-1."""
    wavelength = _positive_finite(wavelength_um, "wavelength_um")
    temp = _positive_finite(temperature_k, "temperature_k")
    wavelength_m = wavelength * mp.mpf("1e-6")
    exponent = H * C / (wavelength_m * K * temp)
    radiance_per_m = 2 * H * C**2 / wavelength_m**5 / mp.expm1(exponent)
    return mp.pi * radiance_per_m * mp.mpf("1e-6")


def tails(temperature_k: Any) -> tuple[mp.mpf, mp.mpf]:
    """Return Planck power below 2.5 um and above 1000 um, respectively."""
    temp = _positive_finite(temperature_k, "temperature_k")
    coefficient = 2 * mp.pi * (K * temp) ** 4 / (H**3 * C**2)

    def dimensionless(x: mp.mpf) -> mp.mpf:
        return x**3 / mp.expm1(x)

    x_short = H * C / (mp.mpf("2.5e-6") * K * temp)
    x_long = H * C / (mp.mpf("1000e-6") * K * temp)
    return (
        coefficient * mp.quad(dimensionless, [x_short, mp.inf]),
        coefficient * mp.quad(dimensionless, [mp.mpf("0"), x_long]),
    )


def _verified_json(path: Path, expected_sha256: str) -> dict[str, Any]:
    try:
        raw = path.read_bytes()
    except OSError as error:
        raise PlanckInputError(f"missing retained inventory: {path}") from error
    if hashlib.sha256(raw).hexdigest() != expected_sha256:
        raise PlanckInputError(f"retained inventory hash mismatch: {path}")
    try:
        value = json.loads(raw)
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise PlanckInputError(f"invalid retained inventory: {path}") from error
    if not isinstance(value, dict):
        raise PlanckInputError(f"invalid retained inventory root: {path}")
    return value


def _hourly_longwave(inventory: dict[str, Any]) -> list[mp.mpf]:
    hours = inventory.get("hours")
    if not isinstance(hours, list) or len(hours) != 24:
        raise PlanckInputError("retained inventory must contain 24 hourly receipts")
    values: list[mp.mpf] = []
    for index, hour in enumerate(hours):
        try:
            if (
                hour["hour_index"] != float(index)
                or hour["interval"] != index + 1
                or hour["start_time_s"] != index * 3600
                or hour["day_start_s"] != 0.0
                or hour["day_end_s"] != 86400.0
                or hour["duration_s"] != 3600.0
            ):
                raise PlanckInputError(f"invalid hourly clock at index {index}")
            value = hour["forcing"]["lw_down_w_m2"]
        except (KeyError, TypeError) as error:
            raise PlanckInputError(f"invalid hourly receipt at index {index}") from error
        if not isinstance(value, float):
            raise PlanckInputError(f"DLWRF is not retained binary64 at index {index}")
        if not math.isfinite(value) or value <= 0.0:
            raise PlanckInputError(f"DLWRF must be finite and positive at index {index}")
        values.append(mp.mpf(value))
    return values


def forcing() -> list[mp.mpf]:
    """Return the hash-bound, clock-checked 24 hourly binary64 DLWRF operands."""
    worker = _hourly_longwave(_verified_json(_WORKER, _WORKER_SHA256))
    cli = _hourly_longwave(_verified_json(_CLI, _CLI_SHA256))
    if worker != cli:
        raise PlanckInputError("worker and CLI DLWRF inventories differ")
    return worker
