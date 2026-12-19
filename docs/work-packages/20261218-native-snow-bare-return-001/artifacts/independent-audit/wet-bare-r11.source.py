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


def warm_zero_vapor_envelope(q_air, availability, qsat_min, qsat_max):
    """Inclusive revision-45 certificate; deliberately no numerical slack."""
    return availability * qsat_max <= q_air <= qsat_min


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
    sigma = 5.6703744191844294e-8

    def warm_free_shape(x):
        """Revision-45 immutable-start predicate; no date/clock selector."""
        if not (x.s == 0. and 0. < x.b < capacity and x.w == x.b and x.i == 0.):
            return False
        if cn.common_temperature(x, cd) < cn.TF:
            return False
        soil = base.daylight.soil_temperature(np.asarray(x.soil_h), forcing.soil_heat_capacity_j_m2_k, forcing.soil_water_kg_m2)
        return bool(np.isfinite(soil).all() and np.all(soil >= cn.TF))

    def warm_branch_start(x, stage_rate):
        """Case selection at H-LfM=0 follows the actual H tendency exactly."""
        if not warm_free_shape(x):
            return False
        g = x.h - cn.LF * x.b
        return g > 0. or (g == 0. and stage_rate.p() > 0.)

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
            litter_lw = .96 * (forcing.lw_down_w_m2 - sigma * (temp * temp) * (temp * temp))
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
        # At exact snow absence ordinary bare exchange is whole-tile.
        bare_fraction = 1. - cover if (x.s > 0 or common_endpoint) else 1.
        sensible_out = -bare_fraction * bare_transfer * 1004.64 * (forcing.air_k - temp)
        return cn.native_rate_adapter(f=cover if x.s > 0 or common_endpoint else 0., rs=snow_sw,
            rl=snow_lw + litter_lw + litter_sw, soil_faces=tuple(map(float, faces[:10])),
            covered_sensible=covered_sensible, bare_sensible_out=sensible_out,
            dry_ice_rate=dry_ice, native_el_out=el, native_ei_out=ei,
            hv_ice=phase.hv(forcing.air_k if dry_ice >= 0 else temp),
            hv_liquid=phase.hv(temp if el >= 0 else forcing.air_k),
            hv_litter_ice=phase.hv(temp if ei >= 0 else forcing.air_k),
            snow_sw=snow_sw, snow_lw=snow_lw, litter_sw=litter_sw, litter_lw=litter_lw)

    def warm_zero_vapor_certificate(start, candidate, stage_rate):
        """Exact binary64 revision-45 endpoint certificate for one Euler piece."""
        if not warm_branch_start(start, stage_rate):
            return
        # Rates were evaluated by euler_step before this predicate.  A nonzero
        # vapor edge is unsupported, never made zero or retried by halving.
        warm_active_vapor_check(start, stage_rate)
        if not (candidate.s == 0. and candidate.b == start.b and candidate.b < capacity):
            raise cn.Failure("WarmWetSupportLimited")
        g0, g1 = start.h - cn.LF * start.b, candidate.h - cn.LF * candidate.b
        # Case 2: preserve this physical crossed fine endpoint solely for the
        # existing two-half event selector/localizer.  It is never ordinary
        # warm admission, and its warm prefix has its own exact certificate.
        if g0 > 0. and g1 <= 0.:
            t0 = cn.common_temperature(start, cd)
            soil0 = base.daylight.soil_temperature(np.asarray(start.soil_h), forcing.soil_heat_capacity_j_m2_k, forcing.soil_water_kg_m2)
            soil1 = base.daylight.soil_temperature(np.asarray(candidate.soil_h), forcing.soil_heat_capacity_j_m2_k, forcing.soil_water_kg_m2)
            a = .5 * (1. - math.cos(math.pi * start.b / capacity))
            if not (cn.TF < t0 <= 320. and np.isfinite(soil0).all() and np.isfinite(soil1).all()
                    and np.all(soil0 >= cn.TF) and np.all(soil0 <= 320.) and np.all(soil1 >= cn.TF) and np.all(soil1 <= 320.)
                    and warm_zero_vapor_envelope(forcing.humidity_kg_kg, a,
                                                  phase.qsat_water(cn.TF, forcing.pressure_pa),
                                                  phase.qsat_water(t0, forcing.pressure_pa))):
                raise cn.Failure("WarmWetSupportLimited")
            return
        if not (candidate.w == candidate.b and candidate.i == 0.):
            raise cn.Failure("WarmWetSupportLimited")
        t0, t1 = cn.common_temperature(start, cd), cn.common_temperature(candidate, cd)
        tmin, tmax = min(t0, t1), max(t0, t1)
        soil0 = base.daylight.soil_temperature(np.asarray(start.soil_h), forcing.soil_heat_capacity_j_m2_k, forcing.soil_water_kg_m2)
        soil1 = base.daylight.soil_temperature(np.asarray(candidate.soil_h), forcing.soil_heat_capacity_j_m2_k, forcing.soil_water_kg_m2)
        a = .5 * (1. - math.cos(math.pi * start.b / capacity))
        if not (cn.TF <= tmin <= tmax <= 320. and np.isfinite(soil0).all() and np.isfinite(soil1).all()
                and np.all(soil0 >= cn.TF) and np.all(soil0 <= 320.) and np.all(soil1 >= cn.TF) and np.all(soil1 <= 320.)
                and warm_zero_vapor_envelope(forcing.humidity_kg_kg, a,
                                              phase.qsat_water(tmin, forcing.pressure_pa),
                                              phase.qsat_water(tmax, forcing.pressure_pa))):
            raise cn.Failure("WarmWetSupportLimited")

    def warm_active_vapor_check(start, stage_rate):
        """Ordered before Euler raw withdrawal/inversion per revision 45."""
        if warm_branch_start(start, stage_rate) and (stage_rate.q_lw != 0. or stage_rate.q_li != 0. or stage_rate.q_si != 0.):
            raise cn.Failure("NG-E-003 active vapor warm-wet start")
    def cfl(x):
        """Native all-owner conduction CFL for the current caloric branch."""
        kl = .1 + .03 * x.w / (1000. * depth)
        conductance = [1. / (depth / kl + forcing.soil_resistance_m2_k_w[0])]
        conductance += [2. / (forcing.soil_resistance_m2_k_w[k] + forcing.soil_resistance_m2_k_w[k + 1]) for k in range(9)]
        # SC-NATIVEGROUND-001's native CFL is the dry litter capacity only;
        # phase/water capacity belongs to caloric event localization, not this
        # conductive explicit-step bound.
        values = [.5 * cd / conductance[0]]
        if warm_free_shape(x) and x.h > cn.LF * x.b:
            values.append(.5 * cd / (conductance[0] + bare_transfer * 1004.64 + 4. * .96 * sigma * 320. ** 3))
        for k, heat in enumerate(forcing.soil_heat_capacity_j_m2_k):
            values.append(.5 * heat / (conductance[k] + (conductance[k + 1] if k < 9 else 0.)))
        out = min(values)
        if not math.isfinite(out) or out <= 0.:
            raise cn.Failure("native bare CFL domain")
        return out
    rate.warm_zero_vapor_certificate = warm_zero_vapor_certificate
    rate.warm_active_vapor_check = warm_active_vapor_check
    rate.warm_cfl_limit = lambda x, r: (.5 * cd / (1. / (depth / (.1 + .03 * x.w / (1000. * depth)) + forcing.soil_resistance_m2_k_w[0]) + bare_transfer * 1004.64 + 4. * .96 * sigma * 320. ** 3)) if warm_branch_start(x, r) else math.inf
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


def euler_step(provider, state, dt, cd, stage_rate=None):
    rate = provider(0., state) if stage_rate is None else stage_rate
    if state.s == 0.:
        faces = np.asarray(rate.faces, float)
        soil_rhs = np.asarray([faces[k] - (faces[k + 1] if k + 1 < len(faces) else 0.) for k in range(len(faces))])
        wraw, iraw = state.w + dt * rate.q_lw, state.i + dt * rate.q_li
        if (state.w > 0. and wraw <= 0.) or (state.i > 0. and iraw <= 0.):
            raise cn.Failure("WithdrawalSupportLimited")
        if wraw < 0. or iraw < 0.:
            raise cn.Failure("native bare raw phase domain")
        y = native_bare_inverse(wraw + iraw, state.h + dt * rate.p(),
                                tuple(np.asarray(state.soil_h, float) + dt * soil_rhs))
        y.check()
        return (y, max(y.w - wraw, 0.) / dt, max(wraw - y.w, 0.) / dt, 0.), rate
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
    return item


def receipt_vector(rate, step, dt):
    """The independent, gross receipt vector for one Euler piece."""
    return cn._ledger_vector(rate, step[1], step[2], step[3]) * dt


def receipt_tolerances(vector):
    # q_si, q_lw, q_li directional edges, conversion and drainage are mass;
    # the remaining independent operands (including every face) are energy.
    out = np.full(len(vector), LTE_ENERGY)
    out[:9] = LTE_MASS
    return out


def checked_step(provider, state, dt, cd, cfl):
    """One Euler piece with its own current-state CFL certificate."""
    # Evaluate canonical rates/candidate before support classification so a
    # nonzero warm-start vapor flux keeps its NG-E-003 precedence.
    rate = provider(0., state)
    active_check = getattr(provider, "warm_active_vapor_check", None)
    if active_check is not None:
        active_check(state, rate)
    warm_cfl = getattr(provider, "warm_cfl_limit", None)
    if dt > cfl(state) or (warm_cfl is not None and dt > warm_cfl(state, rate)):
        raise cn.Failure("CFLSupportLimited")
    step, rate = euler_step(provider, state, dt, cd, rate)
    certificate = getattr(provider, "warm_zero_vapor_certificate", None)
    if certificate is not None:
        certificate(state, step[0], rate)
    return step, rate


def piece_closure(pre, post, rate, step, dt):
    """Closure is checked per committed fine half, never only interval-net."""
    ledger = add_ledger(cn.Ledger(), rate, dt, step[1], step[2], step[3])
    # cn.closure reconstructs total mass, enthalpy, radiation/sensible and all
    # soil faces.  The bare carrier additionally has two owned phase stores,
    # so expose their raw-vapor plus conversion identities independently.
    w_residual = post.w - pre.w - dt * (rate.q_lw + step[1] - step[2])
    i_residual = post.i - pre.i - dt * (rate.q_li - step[1] + step[2])
    if abs(w_residual) > MTOL or abs(i_residual) > MTOL:
        raise cn.Failure("native bare W/I phase closure")
    closure = cn.closure(pre, post, ledger)
    closure.update({"liquid_phase_residual_kg_m2": w_residual,
                    "ice_phase_residual_kg_m2": i_residual})
    return ledger, closure


def phase_closure(pre, post, ledger):
    """Clock-level W/I reconstruction from retained gross accepted receipts."""
    w = post.w - pre.w - (ledger.liquid_in - ledger.liquid_out + ledger.melt - ledger.freeze)
    i = post.i - pre.i - (ledger.litter_ice_in - ledger.litter_ice_out - ledger.melt + ledger.freeze)
    if abs(w) > MTOL or abs(i) > MTOL:
        raise cn.Failure("native bare clock W/I phase closure")
    return {"liquid_phase_residual_kg_m2": w, "ice_phase_residual_kg_m2": i}


def interval(provider, initial, duration, cd, capacity, cfl, cap, ordinal):
    """Euler full/two-half LTE, preserving every gross receipt in the fine arm."""
    current, elapsed, proposal, total = initial, 0., min(cap, 900., cfl(initial), duration), cn.Ledger()
    accepted = rejected = 0
    worst = 0.
    localized = []
    def fine_trial(start, span):
        first, rfirst = checked_step(provider, start, span / 2., cd, cfl)
        final, rfinal = checked_step(provider, first[0], span / 2., cd, cfl)
        return first, rfirst, final, rfinal

    def retry(h, why):
        nonlocal proposal, rejected
        proposal = h / 2.
        rejected += 1
        if proposal < HMIN or rejected > 64:
            raise cn.Failure(f"NG-E-004 bare Euler {why} exhaustion")

    def event_candidates(start, span, trial):
        """Chronological candidates from both sequential fine half steps."""
        checkpoints = ((0., start), (span / 2., trial[0][0]), (span, trial[2][0]))
        definitions = (
            ("liquid-to-ice", lambda y: y.h, "down", 0.),
            ("ice-to-plateau", lambda y: y.h, "up", 0.),
            ("warm-to-plateau", lambda y: y.h - cn.LF * y.b, "down", None),
            ("ice-exhaustion", lambda y: y.h - cn.LF * y.b, "up", None),
            ("capacity", lambda y: capacity - y.b, "down", None),
        )
        out = []
        for name, fun, direction, exact in definitions:
            for (lo_t, lo), (hi_t, hi) in zip((checkpoints[0], checkpoints[1]), (checkpoints[1], checkpoints[2]), strict=True):
                a, b = fun(lo), fun(hi)
                crossed = (direction == "down" and a > 0. and b <= 0.) or (direction == "up" and a < 0. and b >= 0.)
                if not crossed:
                    continue
                low, high = lo_t, hi_t
                # Replay always begins from immutable start; no bisection state
                # or receipt may enter a later candidate.
                for _ in range(64):
                    mid = (low + high) / 2.
                    candidate = fine_trial(start, mid)
                    value = fun(candidate[2][0])
                    same_side = value > 0. if direction == "down" else value < 0.
                    if same_side:
                        low = mid
                    else:
                        high = mid
                    # The authority requires a 1e-6 s *certificate*; retain
                    # additional bisection precision so the independently
                    # reconstructed caloric residual still meets 1e-6 J m-2.
                    if high - low <= 1.e-12:
                        break
                else:
                    raise cn.Failure(f"ordinal {ordinal}: {name} localization exhaustion")
                out.append((high, name, fun, exact))
                break
        return out

    def lte_ok(coarse, rc, first, r1, fine, r2, h):
        a, b = cn.vec(coarse[0]), cn.vec(fine[0])
        owner_tol = np.asarray((LTE_MASS, LTE_MASS, LTE_MASS, LTE_MASS, LTE_ENERGY,
                                *([LTE_ENERGY] * len(current.soil_h)))) + REL * np.maximum(np.abs(a), np.abs(b))
        coarse_receipts = receipt_vector(rc, coarse, h)
        fine_receipts = receipt_vector(r1, first, h / 2.) + receipt_vector(r2, fine, h / 2.)
        receipt_scaled = np.abs(coarse_receipts - fine_receipts) / (receipt_tolerances(coarse_receipts) + REL * np.maximum(np.abs(coarse_receipts), np.abs(fine_receipts)))
        return not (np.any(np.abs(a - b) / owner_tol > 1.) or np.any(receipt_scaled > 1.)), float(np.max(np.abs(a - b) / owner_tol))
    while elapsed < duration:
        # Canonical fresh proposal: evaluate the actual outer-stage rate before
        # either coarse or fine candidate, preserving active-vapor precedence.
        actual_rate = provider(0., current)
        active_check = getattr(provider, "warm_active_vapor_check", None)
        if active_check is not None:
            active_check(current, actual_rate)
        warm_limit = getattr(provider, "warm_cfl_limit", None)
        warm_bound = math.inf if warm_limit is None else warm_limit(current, actual_rate)
        h = min(proposal, duration - elapsed, 900., cfl(current), warm_bound)
        if h < HMIN:
            raise cn.Failure("NG-E-004 bare Euler minimum support")
        if current.b >= capacity:
            raise cn.Failure("NG-E-003 unsupported native bare capacity contact")
        try:
            coarse, rc = checked_step(provider, current, h, cd, cfl)
            half, r1, fine, r2 = fine_trial(current, h)
        except cn.Failure as exc:
            if str(exc) in ("CFLSupportLimited", "WithdrawalSupportLimited", "WarmWetSupportLimited"):
                retry(h, str(exc)); continue
            raise
        # Fine is the only physical trajectory: both half-step endpoints are
        # inspected before any LTE decision.
        try:
            candidates = event_candidates(current, h, (half, r1, fine, r2))
        except cn.Failure as exc:
            if str(exc) in ("CFLSupportLimited", "WithdrawalSupportLimited", "WarmWetSupportLimited"):
                retry(h, f"localizer {exc}"); continue
            raise
        if candidates:
            # This bounded reference has no capacity-active branch.  A capacity
            # contact therefore cannot be committed as an ordinary free Euler
            # state; the real arms are separately bound to have no such event.
            if any(item[1] == "capacity" for item in candidates):
                raise cn.Failure("NG-E-003 unsupported native bare capacity contact")
            first_time = min(item[0] for item in candidates)
            simultaneous = [item for item in candidates if item[0] - first_time <= 1.e-6]
            priority = {"liquid-to-ice": 0, "ice-to-plateau": 0,
                        "warm-to-plateau": 0, "ice-exhaustion": 0, "capacity": 1}
            high, event_name, function, exact = min(simultaneous, key=lambda item: (priority[item[1]], item[1]))
            try:
                coarse_event, rc_event = checked_step(provider, current, high, cd, cfl)
                first, er1, fine_event, er2 = fine_trial(current, high)
            except cn.Failure as exc:
                if str(exc) in ("CFLSupportLimited", "WithdrawalSupportLimited", "WarmWetSupportLimited"):
                    retry(high, str(exc)); continue
                raise
            ok, scaled_event = lte_ok(coarse_event, rc_event, first, er1, fine_event, er2, high)
            if not ok:
                retry(high, "localized LTE"); continue
            raw = fine_event[0]
            endpoint_error = abs(function(raw))
            # A simultaneous group is an atomic admission: every constraint
            # retained by the 1e-6 s event grouping must hold at this endpoint.
            for _, name, grouped_function, _ in simultaneous:
                residual = abs(grouped_function(raw))
                tolerance = MTOL if name == "capacity" else ETOL
                if residual > tolerance:
                    raise cn.Failure(f"ordinal {ordinal}: unsupported simultaneous {name} residual {residual:.17g}")
            l1, c1 = piece_closure(current, first[0], er1, first, high / 2.)
            l2, c2 = piece_closure(first[0], raw, er2, fine_event, high / 2.)
            cn.plus(total, l1); cn.plus(total, l2)
            current = raw; elapsed += high; accepted += 1; rejected = 0; worst = max(worst, scaled_event)
            localized_events = ",".join(item[1] for item in simultaneous)
            localized.append({"kind": event_name, "simultaneous_candidates": localized_events, "elapsed_s": elapsed, "endpoint_residual": endpoint_error, "half_closures": (c1, c2)})
            # Canonical controller: a localized accepted Euler event is an
            # accepted step, so its next trial starts at twice that step.
            proposal = min(cap, 900., cfl(current), 2. * high, duration - elapsed)
            continue
        ok, scaled = lte_ok(coarse, rc, half, r1, fine, r2, h)
        if not ok:
            retry(h, "LTE"); continue
        l1, _ = piece_closure(current, half[0], r1, half, h / 2.)
        l2, _ = piece_closure(half[0], fine[0], r2, fine, h / 2.)
        cn.plus(total, l1); cn.plus(total, l2)
        current = fine[0]; elapsed += h; accepted += 1; rejected = 0; worst = max(worst, scaled)
        proposal = min(cap, 900., cfl(current), 2. * h, duration - elapsed)
    return current, total, {"accepted_steps": accepted, "rejected_steps": rejected, "max_scaled_lte": worst, "localized_events": localized}


def synthetic_self_check():
    """Focused controller regressions; no forcing wire or trajectory is read."""
    def rate(p=0., ql=0., qi=0.):
        # p = rl here, with every separate face/receipt explicitly zero.
        return cn.Rates(0., ql, qi, 0., p, 0., 0., 0., 0., 0., 0., (0.,), litter_lw=p)

    # Revision-45's inclusive deadband is binary64-exact: equality is valid,
    # while one ULP beyond either edge is an ordinary support rejection.
    low, high = .2, .4
    assert warm_zero_vapor_envelope(low, .5, high, high)
    assert warm_zero_vapor_envelope(high, 1., high, high)
    assert not warm_zero_vapor_envelope(math.nextafter(low, -math.inf), .5, high, high)
    assert not warm_zero_vapor_envelope(math.nextafter(high, math.inf), 1., high, high)
    cert_state = cn.State(0., .1, .1, 0., cn.LF * .1 + 1., (0.,))
    def active_provider(_t, _x): return rate(0., ql=.01)
    def reject_active(_start, stage):
        if stage.q_lw != 0.: raise cn.Failure("NG-E-003 active vapor warm-wet start")
    active_provider.warm_active_vapor_check = reject_active
    try:
        checked_step(active_provider, cert_state, .1, 1., lambda _x: 1.)
    except cn.Failure as exc:
        assert str(exc) == "NG-E-003 active vapor warm-wet start"
    else:
        raise AssertionError("active warm-start vapor was retried")
    def endpoint_provider(_t, _x): return rate(0.)
    endpoint_provider.warm_zero_vapor_certificate = lambda _start, _end, _stage: (_ for _ in ()).throw(cn.Failure("WarmWetSupportLimited"))
    try:
        checked_step(endpoint_provider, cert_state, .1, 1., lambda _x: 1.)
    except cn.Failure as exc:
        assert str(exc) == "WarmWetSupportLimited"
    else:
        raise AssertionError("warm endpoint certificate did not reject")

    # The first physical crossing is warm-liquid -> plateau (H-LfB), not the
    # later H=0 crossing.  It lies within a fine half, exercising chronology.
    warm = cn.State(0., .1, .1, 0., cn.LF * .1 + 10., (0.,))
    out, _, trace = interval(lambda _t, _x: rate(-10.), warm, 2., 1., 1., lambda _x: 100., 2., 0)
    assert trace["localized_events"] and trace["localized_events"][0]["kind"] == "warm-to-plateau"
    assert abs(out.h - (cn.LF * out.b - 10.)) < 1.e-6

    # Raw phase accounting uses W_raw/I_raw before inversion: ice deposition
    # plus matching energy melts ice, and is not mislabeled as vapor receipt.
    start = cn.State(0., .1, .1, 0., cn.LF * .1, (0.,))
    (post, *conversion), _ = euler_step(lambda _t, _x: rate(cn.LF * .01, qi=.01), start, 1., 1.)
    assert abs(post.w - .11) < 1.e-12 and abs(conversion[0] - .01) < 1.e-12 and conversion[1] == 0.
    try:
        euler_step(lambda _t, _x: rate(0., ql=-.1), start, 1., 1.)
    except cn.Failure as exc:
        assert str(exc) == "WithdrawalSupportLimited"
    else:
        raise AssertionError("raw liquid withdrawal was allowed through inverse")

    # State agreement alone cannot admit a proposal: receipts are compared
    # independently (the two vectors deliberately have identical owner state).
    left, right = receipt_vector(rate(1.), (start, 0., 0., 0.), 1.), receipt_vector(rate(3.), (start, 0., 0., 0.), 1.)
    assert np.any(np.abs(left - right) / (receipt_tolerances(left) + REL * np.maximum(abs(left), abs(right))) > 1.)

    # A second fine half gets a fresh CFL, forcing a support replay rather than
    # silently taking the initial state's allowance.
    cold = cn.State(0., .1, .1, 0., 0., (0.,))
    def cfl_after_first(x): return 100. if x.h == 0. else .1
    out, _, trace = interval(lambda _t, _x: rate(1.), cold, 1., 1., 1., cfl_after_first, 1., 0)
    assert out.h > 0. and trace["rejected_steps"] == 0
    try:
        interval(lambda _t, _x: rate(1., ql=.01), cn.State(0., 1., 1., 0., cn.LF, (0.,)), .1, 1., 1., lambda _x: 10., .1, 0)
    except cn.Failure as exc:
        assert str(exc) == "NG-E-003 unsupported native bare capacity contact"
    else:
        raise AssertionError("capacity contact was admitted into free Euler")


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
    s0_committed = False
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
            close.update(phase_closure(s0_state, x, ledger))
            s0_committed = s0_elapsed >= 0. and s0_state.s == 0. and x.s == 0.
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
                closure.update(phase_closure(pre, x, ledger))
            except cn.Failure as exc:
                raise cn.Failure(f"ordinal {global_ordinal}: {exc}; pre_h={pre.h:.17g} post_h={x.h:.17g} ledger_rs={ledger.rs:.17g} ledger_rl={ledger.rl:.17g} ledger_sensible={ledger.sensible:.17g}") from exc
            rows.append({"ordinal": global_ordinal, "duration_s": 1800., "closure": closure, "ledger": asdict(ledger), "state": asdict(x), "trace": trace})
    # V2 carries no surface-snow receipt after the contact.  History completion
    # occurs once at S=0; the audit records the next-clock witness explicitly.
    no_later_snow = all(float(row["state"]["s"]) == 0. for row in rows)
    history_replayed = not (s0_committed and no_later_snow and len(rows) == 44)
    return {"schema": "openwepp.independent-wet-bare-continuation", "version": 1,
            "status": "DIAGNOSTIC_EXECUTED_52_THROUGH_95", "method": "Euler full/two-half; common-node contact separate",
            "cap_s": cap, "contact_arm_s": float(contact_arm), "input_sha256": sha(CONTROL), "raw_thermal_sha256": sha(RAW), "raw_solar_sha256": sha(SOLAR_RAW),
            "contact_sha256": sha(CONTACT), "event_sha256": sha(EVENT), "source_sha256": sha(Path(__file__)),
            "rows": rows, "final_state": asdict(x),
            "next_clock_witness": {"ordinal": 96, "snow_mass_kg_m2": x.s, "cover_complete": x.s == 0., "history_replayed": history_replayed,
                                   "s0_committed": s0_committed, "no_later_snow": no_later_snow,
                                   "floor_drainage_kg_m2": 0., "hydraulic_no_flow": "input-checked; no ingress or enabled drain"}}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--cap", type=float, default=900.)
    parser.add_argument("--contact-arm", choices=("10", "3"), default="10")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        synthetic_self_check()
        print("wet-bare controller synthetic checks: PASS")
        return
    try:
        print(json.dumps(run(args.cap, args.contact_arm), indent=2, sort_keys=True))
    except Exception as exc:
        print(json.dumps({"schema": "openwepp.independent-wet-bare-continuation", "status": "FIRST_FAILURE",
                          "exception": type(exc).__name__, "message": str(exc), "source_sha256": sha(Path(__file__))}, indent=2, sort_keys=True))
        raise


if __name__ == "__main__":
    main()
