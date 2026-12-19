#!/usr/bin/env python3
"""Input-only one-sided locator for the frozen S=f*1 candidate.

It modifies a copied inherited-reference function in memory only.  The copied
function halts before its strict optical support is crossed; it neither imports
production state nor evaluates a <=1 covered-mass optical response.
"""
from __future__ import annotations

import importlib.util
import inspect
import io
import json
import math
import os
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
OLD = HERE.parents[2] / "20261217-native-snow-restart-001" / "artifacts" / "independent-audit"


class ContactCandidate(RuntimeError):
    """A diagnostic transfer of a one-sided event record out of the driver."""


def lower_v2_limit(cold, t, y, threshold, base_mass):
    """Evaluate only r45's zero-duration m=1+ polynomial limit.

    `may_low_reference` owns the retained low-V2 polynomials.  Its public
    guards deliberately exclude m=1; this temporary call changes only those
    guards, evaluates the polynomial at its supplied lower knot, and restores
    them before returning.  It never supplies elapsed support at m <= 1.
    """
    low = sys.modules.get("may_low_reference")
    if low is None:
        raise RuntimeError("low-V2 module custody")
    original_choose = low.CompositeThermal.choose
    original_fluxes = low.CompositeThermal.fluxes
    original_evaluate = low.LowTable.evaluate

    def choose(self, mass):
        if mass == 1.0:
            return self.low
        return original_choose(self, mass)

    def fluxes(self, mass, cover, snow, litter, lw):
        if not (0.0 < cover <= 0.1 and 1.0 <= mass <= 11.0
                and 265.0 <= snow < low.base.phase.TF and 265.0 <= litter <= 320.0):
            raise ValueError("lower-limit thermal domain")
        sky = self.sky_integral(lw, mass)
        snow_i = self.material_integral(snow, mass)
        litter_i = self.material_integral(litter, mass)
        a, b, c, e = sky
        as_, bs, cs, _ = snow_i
        al, bl, cl, el = litter_i
        return (float(cover * (a - as_ + cl - cs)),
                float(0.96 * (lw - low.base.daylight.SIGMA * litter**4)
                      + cover * (b - 0.96 * e - bl + 0.96 * el - cl + cs)))

    def evaluate(self, mass):
        if mass >= 4.0:
            if self.high is None:
                raise ValueError("high solar cover support")
            return self.high.evaluate(mass)
        if not 1.0 <= mass < 4.0:
            raise ValueError("lower-limit solar support")
        return tuple(self.low_pair(mass, i) for i in range(2))

    endpoint = y.copy()
    endpoint[0] = threshold - base_mass
    low.CompositeThermal.choose = choose
    low.CompositeThermal.fluxes = fluxes
    low.LowTable.evaluate = evaluate
    try:
        return np.asarray(cold(t, endpoint), dtype=float)
    finally:
        low.CompositeThermal.choose = original_choose
        low.CompositeThermal.fluxes = original_fluxes
        low.LowTable.evaluate = original_evaluate


def mass_coordinate_event(cold, start, end, y0, current, cap, schema):
    """Independent r45 one-sided RK4 in x=(S0-S)/(S0-f)."""
    threshold = float(current.cover["fraction"])
    s0 = float(current.base_ice_mass + y0[0])
    span = s0 - threshold
    if not (span > 0.0 and y0[1] < 0.0):
        raise RuntimeError("r45 left-state precondition")

    def derivative(x, z, endpoint=False):
        t, y = float(z[0]), z[1:].copy()
        if endpoint:
            try:
                rate = lower_v2_limit(cold, t, y, threshold, current.base_ice_mass)
            except Exception as exc:
                raise RuntimeError(json.dumps({"endpoint_stage": True, "x": x, "time_s": t - start,
                                               "absolute_mass_kg_m2": current.base_ice_mass + float(y[0]),
                                               "covered_mass_kg_m2": (current.base_ice_mass + float(y[0])) / threshold,
                                               "snow_enthalpy_j_m2": float(y[1]),
                                               "litter_enthalpy_j_m2": float(y[2]),
                                               "wet_litter_water_kg_m2": float(y[-5])}, sort_keys=True)) from exc
        else:
            mass = float(current.base_ice_mass + y[0])
            if not (0.0 <= x < 1.0 and mass > threshold):
                raise RuntimeError("resolved positive-duration support")
            rate = np.asarray(cold(t, y), dtype=float)
        schema.validate(rate)
        v = float(rate[0])
        if not (math.isfinite(v) and v < 0.0 and y[1] < 0.0):
            raise RuntimeError("r45 nonmonotone mass/cold support")
        factor = span / -v
        return np.r_[factor, rate * factor]

    def rk4(z, x, h):
        k1 = derivative(x, z)
        k2 = derivative(x + h / 2.0, z + h * k1 / 2.0)
        k3 = derivative(x + h / 2.0, z + h * k2 / 2.0)
        k4 = derivative(x + h, z + h * k3, endpoint=(x + h == 1.0))
        out = z + h * (k1 + 2.0 * k2 + 2.0 * k3 + k4) / 6.0
        expected_mass = s0 - span * (x + h)
        if abs((current.base_ice_mass + float(out[1])) - expected_mass) > 1e-9:
            raise RuntimeError("r45 mass-coordinate RK4 identity")
        if x + h == 1.0 and abs((current.base_ice_mass + float(out[1])) - threshold) > 1e-9:
            raise RuntimeError("r45 endpoint mass identity")
        if not (start < out[0] <= end and out[2] < 0.0):
            raise RuntimeError("r45 competing H/clock event")
        return out

    def integrate(parts, midpoint=False):
        z = np.r_[start, y0.copy()]
        if midpoint:
            for x in np.linspace(0.0, 0.5, parts // 2 + 1)[:-1]:
                z = rk4(z, float(x), 1.0 / parts)
            for x in np.linspace(0.5, 1.0, parts // 2 + 1)[:-1]:
                z = rk4(z, float(x), 1.0 / parts)
        else:
            for i in range(parts):
                z = rk4(z, i / parts, 1.0 / parts)
        return z

    selected = None
    for parts in (2, 4, 8, 16, 32, 64, 128, 256, 512, 1024):
        full = integrate(parts)
        half = integrate(parts * 2)
        midpoint = integrate(parts * 2, midpoint=True)
        delta = half - full
        midpoint_delta = midpoint - half
        record = {"parts": parts, "full_time_s": float(full[0] - start),
                  "two_half_time_s": float(half[0] - start),
                  "midpoint_time_s": float(midpoint[0] - start),
                  "full_two_half_time_delta_s": float(delta[0]),
                  "midpoint_time_delta_s": float(midpoint_delta[0]),
                  "state_mass_max_delta_kg_m2": float(np.max(np.abs(delta[1:][[0, 13, 14]]))),
                  "state_energy_max_delta_j_m2": float(np.max(np.abs(delta[1:][[1, *range(2, 13), *range(15, 35)]])))}
        selected = (half, midpoint, record)
        if abs(delta[0]) <= 1e-6 and abs(midpoint_delta[0]) <= 1e-6:
            break
    event, midpoint, diagnostics = selected
    return {"ordinal": 52, "arm_cap_s": cap, "event_elapsed_s": float(event[0] - start),
            "midpoint_event_elapsed_s": float(midpoint[0] - start),
            "event_time_delta_s": float(event[0] - midpoint[0]),
            "threshold_mass_kg_m2": threshold, "event_state": event[1:].tolist(),
            "midpoint_event_state": midpoint[1:].tolist(), "r45_mass_rk4": diagnostics,
            "litter_water_kg_m2": float(current.litter_water_kg_m2),
            "litter_column": current.column["litter"], "base_ice_mass_kg_m2": float(current.base_ice_mass)}


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    if spec.loader is None:
        raise RuntimeError("frozen loader")
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def install_factory(base) -> object:
    """Install an in-memory copy with a mass-boundary stop at ordinal 52."""
    original = base.phase.cold_or_phase_factory
    source = inspect.getsource(original)
    needle = "        if y0[endpoint.H_INDEX] < 0.0:\n"
    if source.count(needle) != 1:
        raise RuntimeError("frozen factory seam")
    injected = '''        if ordinal == 52:
            if os.environ.get("CONTACT_CAPTURE_ONLY") == "1":
                raise ContactCandidate(json.dumps({"ordinal": ordinal, "arm_cap_s": cap,
                    "base_ice_mass_kg_m2": current.base_ice_mass,
                    "cold": y0.tolist(), "cover": current.cover,
                    "litter_water_kg_m2": current.litter_water_kg_m2,
                    "column": current.column}, sort_keys=True))
            payload = mass_coordinate_event(
                cold, start, end, y0, current, cap,
                WET_COLD_SCHEMA if wet_active else endpoint.NATIVE_B_PHASE_SCHEMA,
            )
            raise ContactCandidate(json.dumps(payload, sort_keys=True))
'''
    # Keep the phase module's live globals: may_low_reference installs its
    # low-support exact-Tf surface after this factory is prepared.  A copied
    # namespace would retain the old >=4 support and fabricate clock-34
    # endpoint nonconvergence before the contact clock.
    namespace = base.phase.__dict__
    namespace["ContactCandidate"] = ContactCandidate
    namespace["os"] = os
    namespace["mass_coordinate_event"] = mass_coordinate_event
    exec(source.replace(needle, injected + needle), namespace)
    return original


def main(control: str, thermal: str, bare: str) -> None:
    wrapper = load("frozen_two_day_wrapper", OLD / "two_day_carried_reference.py")
    wrapper_source = inspect.getsource(wrapper.main)
    needle = "    original_fluxes = low.CompositeThermal.fluxes\n"
    if wrapper_source.count(needle) != 1:
        raise RuntimeError("frozen wrapper seam")
    base_load = '    base = load("may_independent_reference", BASE_PATH)\n'
    if wrapper_source.count(base_load) != 1:
        raise RuntimeError("frozen base loader seam")
    wrapper_source = wrapper_source.replace(base_load, base_load + "    install_factory(base)\n")
    namespace = dict(wrapper.__dict__)
    namespace["ContactCandidate"] = ContactCandidate
    namespace["os"] = os
    namespace["install_factory"] = install_factory
    exec(wrapper_source, namespace)
    captured = io.StringIO()
    prior = sys.stdout
    sys.stdout = captured
    try:
        namespace["main"](control, thermal, bare)
    finally:
        sys.stdout = prior
    if os.environ.get("CONTACT_RAW_RESULT_PATH"):
        Path(os.environ["CONTACT_RAW_RESULT_PATH"]).write_text(captured.getvalue())
    result = json.loads(captured.getvalue())
    events = {}
    for arm, record in result.get("arms", {}).items():
        message = record.get("message", "")
        if "ContactCandidate:" not in message:
            raise RuntimeError(f"{arm} locator failure: {message}")
        events[arm] = json.loads(message.split("ContactCandidate: ", 1)[1])
    if set(events) != {"10", "3"}:
        raise RuntimeError(f"arm inventory: {result}")
    if os.environ.get("CONTACT_CAPTURE_ONLY") == "1":
        print(json.dumps(events, indent=2, sort_keys=True))
        return
    events["inter_arm_event_time_delta_s"] = (
        events["10"]["event_elapsed_s"] - events["3"]["event_elapsed_s"]
    )
    print(json.dumps(events, indent=2, sort_keys=True))


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit("usage: locate_contact_event.py CONTROL THERMAL BARE")
    main(*sys.argv[1:])
