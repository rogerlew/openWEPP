#!/usr/bin/env python3
"""Input-only wet-litter/bare continuation after the clock-52 contact event.

This is an independent audit program, not a production adapter.  It consumes
the frozen r11 contact operands, the V2 forcing wire, and the raw order-64
unresolved slab only.  In particular it never reads a checkpoint, a Direct
result, or a public state.  The post-contact bare carrier is forward Euler
with an immutable full/two-half replay; it deliberately does not reuse the
older RK4 diagnostic for positive-duration bare time.
"""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import math
import sys
from dataclasses import asdict
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
CONTROL = ROOT / "docs/work-packages/20261217-native-snow-restart-001/inputs/two-day-modeled-v2.json"
RAW = ROOT / "docs/work-packages/20261218-native-snow-bare-return-001/artifacts/unresolved-common-node-sqrt65-thermal-order64-raw.npz"
SOLAR_RAW = ROOT / "docs/work-packages/20261218-native-snow-bare-return-001/artifacts/unresolved-solar-raw.npz"
CONTACT = HERE / "contact-r11-parent-reconstruction.json"
EVENT = HERE / "contact-event-r45-r11.json"


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec and spec.loader
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


cn = load("wet_bare_common_node", HERE / "common_node_reference.py")
base = load("wet_bare_input", ROOT / "docs/work-packages/20261217-native-snow-depletion-001/artifacts/independent-audit/may_independent_reference.py")
phase = load("wet_bare_phase", ROOT / "docs/work-packages/20261217-native-phase-publication-001/artifacts/independent-audit/native_b_phase_reference.py")
solar = load("wet_bare_solar", ROOT / "docs/work-packages/20261217-native-snow-depletion-001/artifacts/transport-low-v2/capture_low_solar.py")

MTOL, ETOL, REL, HMIN = 1.0e-9, 1.0e-6, 1.0e-2, 1.0e-9
LTE_MASS, LTE_ENERGY = 1.0e-3, 1.0


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def controls(wire: dict) -> list[dict]:
    """Flatten both days and assert the actual clock geometry once."""
    out = []
    for day in wire["days"]:
        clocks = day["cold_snow"]["clocks"]
        if len(clocks) != 48:
            raise cn.Failure("two-day V2 clock cardinality")
        for clock in clocks:
            ordinal = int(clock["clock_ordinal"])
            request = day["requests"][ordinal // 2]
            out.append({"clock": clock, "request": request, "binding": {"epoch_utc": day["cold_snow"]["epoch_utc"]} if "epoch_utc" in day["cold_snow"] else request.get("trace", {})})
    if len(out) != 96 or any(int(c["clock"]["clock_ordinal"]) != n % 48 for n, c in enumerate(out)):
        raise cn.Failure("two-day V2 clock identity")
    return out


def solar_rates(groups, mu, mass, cover, raw):
    """Direct 0..1 raw-slab SW receiver evaluation; no produced table."""
    mi = int(np.flatnonzero(raw["mu"] == mu)[0])
    wm = cn._bary(2 * math.sqrt(mass) - 1, 2 * np.sqrt(raw["mass"]) - 1)
    values = np.einsum("m,mdbc->dbc", wm, raw["nodes"][mi], optimize=True)
    data = solar.V1.read_bytes()
    off = len(solar.HEADER) + solar.MASS_COUNT * 8 + solar.WAVE_COUNT * 2 * 8 + solar.WAVE_COUNT * 2 * solar.MASS_COUNT * solar.THERMAL_CHANNELS * 8 + 2 * 5 * 24
    weights = np.frombuffer(data, dtype="<f8", count=8, offset=off).reshape(2, 4)
    snow = delta = 0.0
    for direction, direct in enumerate((True, False)):
        flux = (groups[0], groups[2]) if direct else (groups[1], groups[3])
        for group, value in enumerate(flux):
            bands = ((0, 1.0),) if group == 0 else tuple((i + 1, float(weights[direction, i])) for i in range(4))
            for band, weight in bands:
                a, d = values[direction, band, :2]
                snow += cover * value * weight * a
                delta += cover * value * weight * d
    bare = .9 * (groups[0] + groups[1]) + .82 * (groups[2] + groups[3])
    return float(snow), float(bare + delta)


def forcing_for(initial, support, control, cover, soil_water):
    # The retained constructor checks immutable atmospheric/native operands but
    # is dry-only.  Give it a synthetic dry column solely for those operands;
    # wet state is represented only in ``State`` below.
    column = {"litter": {"liquid_kg_m2": 0., "ice_kg_m2": 0., "enthalpy_j_m2": 0.},
              "soil": [{"total_water_kg_m2": float(w), "ice_kg_m2": 0.} for w in soil_water]}
    return base.daylight.forcing_from_v2(initial, control["request"], cover, cover, column)[0]


def hydraulic_no_flow(wire, control, soil_water):
    """Reconstruct the actual no-flow branch for this clock, not a flag."""
    if any(float(control["request"]["forcing"][key]) != 0. for key in ("rain_kg_m2_s", "ground_snow_kg_m2")):
        raise cn.Failure("hydraulic ingress input")
    for layer, water in zip(wire["hydraulics"]["layers"], soil_water, strict=True):
        depth, residual = float(layer["depth_m"]), float(layer["residual_theta_1"]) * float(layer["depth_m"])
        storage = float(water) / 1000. - min(float(water) / 1000., residual)
        field = float(layer["field_capacity_m"]) + residual - min(float(water) / 1000., residual)
        upper = float(layer["upper_limit_m"]) + residual - min(float(water) / 1000., residual)
        if not (depth > 0. and float(layer["coca_1"]) == 1. and float(layer["frozen_water_m"]) == 0. and storage <= field <= upper and field >= 0.):
            raise cn.Failure("hydraulic no-flow support")
        if max(storage - field, 0.) != 0.:
            raise cn.Failure("hydraulic INV001/017")


def provider_for(initial, support, control, cover, soil_water, rawsolar):
    """Wet-litter/soil native stage provider for one actual forcing clock."""
    forcing = forcing_for(initial, support, control, cover, soil_water)
    hourly, mask, mu = base.solar_context(control, initial, support)
    groups = base.optics.allocated_groups(hourly, mask)[int(control["clock"]["clock_ordinal"]) % 2]
    depth = forcing.contact_resistance_m2_k_w * .1
    capacity = 1000. * .12 * depth
    ustar = .4 * forcing.wind_m_s / math.log((forcing.reference_height_m - forcing.displacement_m) / forcing.momentum_roughness_m)
    covered_transfer = forcing.pressure_pa / (287.05 * forcing.air_k) * .16 * forcing.wind_m_s / math.log(1000.) ** 2
    bare_transfer = forcing.pressure_pa / (287.05 * forcing.air_k) * ustar * .4 / .13 * (forcing.ground_roughness_m * ustar / 1.5e-5) ** (-.45)
    cd = float(forcing.litter_heat_capacity_j_m2_k)

    def rate(_elapsed, x, *, common_endpoint=False):
        if not (0. <= x.w <= capacity + MTOL):
            raise cn.Failure("wet litter capacity support")
        temp = cn.common_temperature(x, cd)
        soil = base.daylight.soil_temperature(np.asarray(x.soil_h), forcing.soil_heat_capacity_j_m2_k, forcing.soil_water_kg_m2)
        if np.any(~np.isfinite(soil)) or np.any(soil <= cn.TF):
            raise cn.Failure("soil caloric phase support")
        kl = .1 + .03 * x.w / (1000. * depth)
        faces = np.r_[(temp - soil[0]) / (depth / kl + forcing.soil_resistance_m2_k_w[0]),
                      2 * (soil[:-1] - soil[1:]) / (forcing.soil_resistance_m2_k_w[:-1] + forcing.soil_resistance_m2_k_w[1:]), 0.]
        if x.s > 0 or common_endpoint:
            snow_lw, litter_lw = cn.thermal_finite_slab(RAW, forcing.lw_down_w_m2, temp, temp, x.s / cover, cover)
            snow_sw, litter_sw = solar_rates(groups, mu, x.s / cover, cover, rawsolar)
            dry_ice = covered_transfer * (forcing.humidity_kg_kg - base.daylight.qsat_ice(temp, forcing.pressure_pa))
            covered_sensible = cover * covered_transfer * 1004.64 * (forcing.air_k - temp)
        else:
            snow_lw = snow_sw = dry_ice = covered_sensible = 0.
            litter_sw = .9 * (groups[0] + groups[1]) + .82 * (groups[2] + groups[3])
            litter_lw = .96 * (forcing.lw_down_w_m2 - 5.6703744191844294e-8 * (temp * temp) * (temp * temp))
        def phase_rate(qsat, share, theta):
            availability = .5 * (1. - math.cos(math.pi * theta))
            if forcing.humidity_kg_kg < availability * qsat:
                exchange = availability * qsat - forcing.humidity_kg_kg
            elif forcing.humidity_kg_kg <= qsat:
                exchange = 0.
            else:
                exchange = qsat - forcing.humidity_kg_kg
            return bare_transfer * share * exchange
        total = x.b
        liquid_share = 1. if total == 0. and temp >= cn.TF else 0. if total == 0. else x.w / total
        ice_share = 1. - liquid_share
        theta_l = x.w / (capacity - x.i) if capacity > x.i else 0.
        theta_i = x.i / capacity
        ql = phase.qsat_water(temp, forcing.pressure_pa)
        el = phase_rate(ql, liquid_share, theta_l)
        ei = phase_rate(base.daylight.qsat_ice(temp, forcing.pressure_pa), ice_share, theta_i)
        sensible_out = -(1. - cover) * bare_transfer * 1004.64 * (forcing.air_k - temp)
        return cn.native_rate_adapter(f=cover if x.s > 0 or common_endpoint else 0., rs=snow_sw,
            rl=snow_lw + litter_lw + litter_sw, soil_faces=tuple(map(float, faces[:10])),
            covered_sensible=covered_sensible, bare_sensible_out=sensible_out,
            dry_ice_rate=dry_ice, native_el_out=el, native_ei_out=ei,
            hv_ice=phase.hv(forcing.air_k if dry_ice >= 0 else temp),
            hv_liquid=phase.hv(temp if el >= 0 else forcing.air_k),
            hv_litter_ice=phase.hv(temp if ei >= 0 else forcing.air_k),
            snow_sw=snow_sw, snow_lw=snow_lw, litter_sw=litter_sw, litter_lw=litter_lw)
    def cfl(x):
        """Native all-owner conduction CFL for the current caloric branch."""
        kl = .1 + .03 * x.w / (1000. * depth)
        conductance = [1. / (depth / kl + forcing.soil_resistance_m2_k_w[0])]
        conductance += [2. / (forcing.soil_resistance_m2_k_w[k] + forcing.soil_resistance_m2_k_w[k + 1]) for k in range(9)]
        # SC-NATIVEGROUND-001's native CFL is the dry litter capacity only;
        # phase/water capacity belongs to caloric event localization, not this
        # conductive explicit-step bound.
        values = [.5 * cd / conductance[0]]
        for k, heat in enumerate(forcing.soil_heat_capacity_j_m2_k):
            values.append(.5 * heat / (conductance[k] + (conductance[k + 1] if k < 9 else 0.)))
        out = min(values)
        if not math.isfinite(out) or out <= 0.:
            raise cn.Failure("native bare CFL domain")
        return out
    return rate, cd, capacity, cfl


def native_bare_inverse(b, h, soil_h):
    """Native bare caloric inverse: dry ice, mixed plateau, then warm liquid."""
    if not np.isfinite((b, h)).all() or b < 0.:
        raise cn.Failure("native bare caloric domain")
    if h < 0.:
        return cn.State(0., b, 0., b, h, soil_h)
    if h <= cn.LF * b:
        return cn.State(0., b, h / cn.LF, b - h / cn.LF, h, soil_h)
    return cn.State(0., b, b, 0., h, soil_h)


def euler_step(provider, state, dt, cd):
    rate = provider(0., state)
    if state.s == 0.:
        faces = np.asarray(rate.faces, float)
        soil_rhs = np.asarray([faces[k] - (faces[k + 1] if k + 1 < len(faces) else 0.) for k in range(len(faces))])
        y = native_bare_inverse(state.b + dt * (rate.q_lw + rate.q_li), state.h + dt * rate.p(),
                                tuple(np.asarray(state.soil_h, float) + dt * soil_rhs))
        y.check()
        return (y, max(state.i - y.i, 0.) / dt, max(y.i - state.i, 0.) / dt, 0.), rate
    projected = cn.project(state, rate, dt, cd)
    # ``common_node_reference.project`` intentionally owns only the shared
    # snow/litter inverse.  The independent bare carrier owns the native face
    # divergence, so retain all ten soil extensive states here.
    faces = np.asarray(rate.faces, float)
    soil_rhs = np.asarray([faces[k] - (faces[k + 1] if k + 1 < len(faces) else 0.) for k in range(len(faces))])
    y, melt, freeze, drain = projected
    y = cn.State(y.s, y.b, y.w, y.i, y.h, tuple(np.asarray(state.soil_h, float) + dt * soil_rhs))
    y.check()
    return (y, melt, freeze, drain), rate


def add_ledger(total, rate, dt, melt, freeze, drain):
    item = cn.Ledger(); item.add(rate, dt, melt, freeze, drain)
    cn.plus(total, item)


def interval(provider, initial, duration, cd, capacity, cfl, cap, ordinal):
    """Euler full/two-half LTE, preserving every gross receipt in the fine arm."""
    current, elapsed, proposal, total = initial, 0., min(cap, 900., cfl(initial), duration), cn.Ledger()
    accepted = rejected = 0
    worst = 0.
    localized = []
    def fine_trial(start, span):
        first, rfirst = euler_step(provider, start, span / 2., cd)
        final, rfinal = euler_step(provider, first[0], span / 2., cd)
        return first, rfirst, final, rfinal
    while elapsed < duration:
        h = min(proposal, duration - elapsed, 900., cfl(current))
        if h < HMIN:
            raise cn.Failure("NG-E-004 bare Euler minimum support")
        coarse, rc = euler_step(provider, current, h, cd)
        half, r1, fine, r2 = fine_trial(current, h)
        # A phase/capacity crossing is an event, never a permitted Euler leap.
        candidates = []
        if current.h > 0 and fine[0].h <= 0: candidates.append(("liquid-to-ice", lambda y: y.h, 0.))
        if current.h < 0 <= fine[0].h: candidates.append(("ice-to-plateau", lambda y: y.h, 0.))
        if current.h - cn.LF * current.b < 0. and fine[0].h - cn.LF * fine[0].b >= 0.:
            candidates.append(("ice-exhaustion", lambda y: y.h - cn.LF * y.b, None))
        if candidates:
            # Every candidate is bracketed from the immutable fine trajectory.
            # A cold trajectory may cross H=0 and H-LfB in one proposal; H=0
            # is physically first and must not be discarded as a duplicate.
            candidate_roots = []
            for name, function, boundary in candidates:
                low, high = 0., h; sign0 = function(current); final_pair = None
                for _ in range(64):
                    mid = (low + high) / 2.; candidate = fine_trial(current, mid); value = function(candidate[2][0])
                    if (sign0 > 0. and value > 0.) or (sign0 < 0. and value < 0.): low = mid
                    else: high, final_pair = mid, candidate
                    if high - low <= 1.e-12: break
                if final_pair is None: raise cn.Failure(f"ordinal {ordinal}: {name} localization failure")
                candidate_roots.append((high, name, boundary, final_pair))
            first_time = min(item[0] for item in candidate_roots)
            simultaneous = [item for item in candidate_roots if item[0] - first_time <= 1.e-6]
            high, event_name, boundary, final_pair = min(simultaneous, key=lambda item: item[0])
            coarse_event, _ = euler_step(provider, current, high, cd)
            first, er1, fine_event, er2 = final_pair
            a, b = cn.vec(coarse_event[0]), cn.vec(fine_event[0])
            tol = np.asarray((LTE_MASS, LTE_MASS, LTE_MASS, LTE_MASS, LTE_ENERGY, *([LTE_ENERGY] * len(current.soil_h)))) + REL * np.maximum(np.abs(a), np.abs(b))
            if np.any(np.abs(a - b) / tol > 1.):
                proposal = high / 2.; rejected += 1
                continue
            raw = fine_event[0]
            exact_h = boundary if boundary == 0. else cn.LF * raw.b
            endpoint_error = abs(raw.h - exact_h)
            if endpoint_error > ETOL:
                raise cn.Failure(f"ordinal {ordinal}: caloric endpoint energy residual {endpoint_error:.17g} J m-2")
            current = native_bare_inverse(raw.b, exact_h, raw.soil_h)
            add_ledger(total, er1, high / 2., first[1], first[2], first[3])
            add_ledger(total, er2, high / 2., fine_event[1], fine_event[2], fine_event[3])
            elapsed += high; accepted += 1
            localized_events = ",".join(item[1] for item in simultaneous)
            localized.append({"kind": event_name, "simultaneous_candidates": localized_events, "elapsed_s": elapsed, "endpoint_energy_residual_j_m2": endpoint_error})
            proposal = min(cap, 900., cfl(current), duration - elapsed)
            continue
        if fine[0].w > capacity + MTOL:
            raise cn.Failure(f"ordinal {ordinal} elapsed {elapsed:.9f}s: unlocalized litter-capacity event")
        a, b = cn.vec(coarse[0]), cn.vec(fine[0])
        tol = np.asarray((LTE_MASS, LTE_MASS, LTE_MASS, LTE_MASS, LTE_ENERGY, *([LTE_ENERGY] * len(current.soil_h)))) + REL * np.maximum(np.abs(a), np.abs(b))
        scaled = np.abs(a - b) / tol
        if np.any(scaled > 1.):
            proposal = h / 2.; rejected += 1
            if rejected > 64:
                raise cn.Failure("NG-E-004 bare Euler LTE exhaustion")
            continue
        current = fine[0]; elapsed += h; accepted += 1; worst = max(worst, float(scaled.max()))
        add_ledger(total, r1, h / 2., half[1], half[2], half[3])
        add_ledger(total, r2, h / 2., fine[1], fine[2], fine[3])
        proposal = min(cap, 900., cfl(current), 2. * h, duration - elapsed)
    return current, total, {"accepted_steps": accepted, "rejected_steps": rejected, "max_scaled_lte": worst, "localized_events": localized}


def run(cap: float, contact_arm: str):
    wire = json.loads(CONTROL.read_text())
    initial, support, sequence = base.daylight.extract_v2_control(wire)
    if len(sequence) != 96:
        raise cn.Failure("two-day extracted V2 controls")
    contact = json.loads(CONTACT.read_text())[contact_arm]
    event = json.loads(EVENT.read_text())[contact_arm]
    cover = float(event["threshold_mass_kg_m2"])
    cold = np.asarray(event["event_state"], float)
    x = cn.State(float(contact["snow_after_kg_m2"]), float(contact["litter_water_after_kg_m2"]),
                 float(contact["litter_water_after_kg_m2"]), 0., float(contact["joint_h_j_m2"]), tuple(map(float, cold[3:13])))
    soil_water = np.asarray(initial["mass_temperature_seed"]["soil_total_water_kg_m2"], float)
    rawsolar = np.load(SOLAR_RAW)
    def partial(exc):
        return {"schema": "openwepp.independent-wet-bare-continuation", "version": 1, "status": "FIRST_FAILURE",
                "contact_arm_s": float(contact_arm), "cap_s": cap, "first_exception": type(exc).__name__, "message": str(exc),
                "accepted_rows": rows, "input_sha256": sha(CONTROL), "raw_thermal_sha256": sha(RAW),
                "contact_sha256": sha(CONTACT), "event_sha256": sha(EVENT), "source_sha256": sha(Path(__file__))}
    for layer in wire["hydraulics"]["layers"]:
        if float(layer["frozen_water_m"]) != 0. or abs(float(layer["theta_m"]) - float(layer["field_capacity_m"])) > 1.e-15:
            raise cn.Failure("hydraulic no-flow support")
    if wire["hydraulics"]["subsurface"]["drain_enabled"] or float(wire["hydraulics"]["subsurface"]["drainage_capacity_m"]) != 0.:
        raise cn.Failure("hydraulic drainage support")
    rows = []
    # Clock 52 is index 52 in the global two-day wire.  Its only permitted
    # seed is the input-only r11 contact event; common-node exhaustion stays
    # an independent finite-slab calculation.
    for global_ordinal in range(52, 96):
        control = sequence[global_ordinal]
        hydraulic_no_flow(wire, control, soil_water)
        provider, cd, capacity, cfl = provider_for(initial, support, control, cover, soil_water, rawsolar)
        if global_ordinal == 52:
            s0_elapsed, s0_state, s0_ledger, _ = cn.localize_s0(provider, x, cd, 2048)
            if s0_elapsed > float(contact["remaining_s"]):
                raise cn.Failure("clock-52 S=0 outside remaining interval")
            preclose = cn.closure(x, s0_state, s0_ledger)
            try:
                x, ledger, trace = interval(provider, s0_state, float(contact["remaining_s"]) - s0_elapsed, cd, capacity, cfl, cap, global_ordinal)
            except Exception as exc:
                return partial(exc)
            close = cn.closure(s0_state, x, ledger)
            rows.append({"ordinal": global_ordinal, "contact_elapsed_s": float(contact["elapsed_s"]), "s0_elapsed_s": s0_elapsed,
                         "bare_duration_s": float(contact["remaining_s"]) - s0_elapsed, "common_closure": preclose,
                         "common_ledger": asdict(s0_ledger), "bare_closure": close, "bare_ledger": asdict(ledger), "state": asdict(x), "trace": trace})
        else:
            pre = x
            try:
                x, ledger, trace = interval(provider, x, 1800., cd, capacity, cfl, cap, global_ordinal)
            except Exception as exc:
                return partial(exc)
            try:
                closure = cn.closure(pre, x, ledger)
            except cn.Failure as exc:
                raise cn.Failure(f"ordinal {global_ordinal}: {exc}; pre_h={pre.h:.17g} post_h={x.h:.17g} ledger_rs={ledger.rs:.17g} ledger_rl={ledger.rl:.17g} ledger_sensible={ledger.sensible:.17g}") from exc
            rows.append({"ordinal": global_ordinal, "duration_s": 1800., "closure": closure, "ledger": asdict(ledger), "state": asdict(x), "trace": trace})
    # V2 carries no surface-snow receipt after the contact.  History completion
    # occurs once at S=0; the audit records the next-clock witness explicitly.
    return {"schema": "openwepp.independent-wet-bare-continuation", "version": 1,
            "status": "DIAGNOSTIC_EXECUTED_52_THROUGH_95", "method": "Euler full/two-half; common-node contact separate",
            "cap_s": cap, "contact_arm_s": float(contact_arm), "input_sha256": sha(CONTROL), "raw_thermal_sha256": sha(RAW), "raw_solar_sha256": sha(SOLAR_RAW),
            "contact_sha256": sha(CONTACT), "event_sha256": sha(EVENT), "source_sha256": sha(Path(__file__)),
            "rows": rows, "final_state": asdict(x),
            "next_clock_witness": {"ordinal": 96, "snow_mass_kg_m2": x.s, "cover_complete": x.s == 0., "history_replayed": False,
                                   "floor_drainage_kg_m2": 0., "hydraulic_no_flow": "input-checked; no ingress or enabled drain"}}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--cap", type=float, default=900.)
    parser.add_argument("--contact-arm", choices=("10", "3"), default="10")
    args = parser.parse_args()
    try:
        print(json.dumps(run(args.cap, args.contact_arm), indent=2, sort_keys=True))
    except Exception as exc:
        print(json.dumps({"schema": "openwepp.independent-wet-bare-continuation", "status": "FIRST_FAILURE",
                          "exception": type(exc).__name__, "message": str(exc), "source_sha256": sha(Path(__file__))}, indent=2, sort_keys=True))
        raise


if __name__ == "__main__":
    main()
