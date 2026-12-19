#!/usr/bin/env python3
"""Independent R18 continuation: SC-NATIVEGROUND-001 revision-46 support.

This is a new, frozen-before-run reference source.  It loads the restored R17
canonical-LTE lineage and replaces only the reference fixed-mass support
certificate/ceiling.  It never reads production output, checkpoint state, or a
post-run R17 variant.
"""
from __future__ import annotations

import importlib.util
import math
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
AUDIT = HERE.parents[1] / "independent-audit"
R17 = AUDIT / "wet-bare-r17-canonical-lte.source.py"


def load_r17():
    spec = importlib.util.spec_from_file_location("wet_bare_r18_r17", R17)
    if spec is None or spec.loader is None:
        raise RuntimeError("R18 retained R17 loader")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


r17 = load_r17()
base = r17.base
cn = base.cn
phase = base.phase
daylight = base.base.daylight
TF = cn.TF


def finite_positive(x, message):
    if not math.isfinite(x) or x <= 0.:
        raise cn.Failure(message)
    return x


def earliest_directed_tau(start_h, litter_rate, soil_t, soil_rhs, soil_capacity, b, branch, h):
    """Revision-46 certificate-only earliest directed boundary, in (0,h]."""
    times = []
    if branch == "frozen" and start_h < 0. and litter_rate > 0.:
        t = -start_h / litter_rate
        if 0. < t <= h:
            times.append(t)
    if branch == "warm":
        g = start_h - cn.LF * b
        if g > 0. and litter_rate < 0.:
            t = -g / litter_rate
            if 0. < t <= h:
                times.append(t)
    for temperature, rhs, capacity in zip(soil_t, soil_rhs, soil_capacity, strict=True):
        if temperature > TF and rhs < 0.:
            t = (TF - temperature) * capacity / rhs
            if 0. < t <= h:
                times.append(t)
    return min(times, default=h)


def install_rev46():
    original_provider_for = base.provider_for

    def provider_for(initial, support, control, cover, soil_water, rawsolar):
        rate, cd, capacity, cfl = original_provider_for(initial, support, control, cover, soil_water, rawsolar)
        forcing = base.forcing_for(initial, support, control, cover, soil_water)
        depth = forcing.contact_resistance_m2_k_w * .1
        sigma = 5.6703744191844294e-8
        old_active = rate.warm_active_vapor_check

        def soil_terms(x, stage):
            temperatures = daylight.soil_temperature(np.asarray(x.soil_h, float), forcing.soil_heat_capacity_j_m2_k, forcing.soil_water_kg_m2)
            faces = np.asarray(stage.faces, float)
            rhs = np.asarray([faces[k] - (faces[k + 1] if k + 1 < len(faces) else 0.) for k in range(len(faces))])
            caps = np.asarray(forcing.soil_heat_capacity_j_m2_k, float)
            if not (np.isfinite(temperatures).all() and np.isfinite(rhs).all() and np.isfinite(caps).all() and np.all(caps > 0.)):
                raise cn.Failure("native bare CFL domain")
            return temperatures, rhs, caps

        def soil_warm_selected(x, stage):
            temperatures, rhs, caps = soil_terms(x, stage)
            for temperature, tendency in zip(temperatures, rhs / caps, strict=True):
                if temperature > TF:
                    continue
                if temperature == TF and tendency > 0.:
                    continue
                return False
            return True

        def fixed_branch(x, stage):
            if not (x.s == 0. and 0. < x.b < capacity):
                return None
            if stage.q_lw != 0. or stage.q_li != 0. or stage.q_si != 0.:
                return None
            if not soil_warm_selected(x, stage):
                return None
            if x.i == x.b and x.w == 0. and (x.h < 0. or (x.h == 0. and stage.p() < 0.)):
                return "frozen"
            if x.w == x.b and x.i == 0. and (x.h > cn.LF * x.b or (x.h == cn.LF * x.b and stage.p() > 0.)):
                return "warm"
            return None

        def support_limit(x, stage):
            branch = fixed_branch(x, stage)
            if branch is None:
                return math.inf
            kl = .1 + .03 * x.w / (1000. * depth)
            ktop = finite_positive(1. / (depth / kl + forcing.soil_resistance_m2_k_w[0]), "native bare CFL domain")
            atmospheric = forcing.pressure_pa / (287.05 * forcing.air_k) * (.4 * forcing.wind_m_s / math.log((forcing.reference_height_m - forcing.displacement_m) / forcing.momentum_roughness_m)) * .4 / .13 * (forcing.ground_roughness_m * (.4 * forcing.wind_m_s / math.log((forcing.reference_height_m - forcing.displacement_m) / forcing.momentum_roughness_m)) / 1.5e-5) ** (-.45) * 1004.64
            rmax = 4. * .96 * sigma * 320. ** 3
            return .5 * cd / finite_positive(ktop + atmospheric + rmax, "native bare CFL domain")

        def certificate_with_duration(start, candidate, stage, dt):
            branch = fixed_branch(start, stage)
            if branch is None:
                return
            if not (candidate.s == 0. and candidate.b == start.b and candidate.b < capacity):
                raise cn.Failure("WarmWetSupportLimited")
            temperatures, rhs, caps = soil_terms(start, stage)
            tau = earliest_directed_tau(start.h, stage.p(), temperatures, rhs, caps, start.b, branch, dt)
            h_tau = start.h + tau * stage.p()
            soil_h_tau = tuple(np.asarray(start.soil_h, float) + tau * rhs)
            if branch == "frozen":
                probe = cn.State(0., start.b, 0., start.b, h_tau, soil_h_tau)
                qsat = base.base.daylight.qsat_ice
                low, high = 250., TF
            else:
                probe = cn.State(0., start.b, start.b, 0., h_tau, soil_h_tau)
                qsat = phase.qsat_water
                low, high = TF, 320.
            t0, t1 = cn.common_temperature(start, cd), cn.common_temperature(probe, cd)
            tmin, tmax = min(t0, t1), max(t0, t1)
            soil_tau = daylight.soil_temperature(np.asarray(soil_h_tau, float), caps, forcing.soil_water_kg_m2)
            a = .5 * (1. - math.cos(math.pi * start.b / capacity))
            if not (low <= tmin <= tmax <= high and np.isfinite(soil_tau).all() and np.all(temperatures >= TF) and np.all(temperatures <= 320.) and np.all(soil_tau >= TF) and np.all(soil_tau <= 320.) and base.warm_zero_vapor_envelope(forcing.humidity_kg_kg, a, qsat(tmin, forcing.pressure_pa), qsat(tmax, forcing.pressure_pa))):
                raise cn.Failure("WarmWetSupportLimited")

        def active_check(start, stage):
            # Revision 46 deliberately retains the old warm active-vapor hard
            # guard; excluded cold active-vapor states take their old route.
            old_active(start, stage)

        rate.warm_active_vapor_check = active_check
        rate.warm_cfl_limit = support_limit
        # The inherited warm endpoint certificate is superseded by the shared
        # R46 certificate below; it has no duration argument and therefore
        # cannot express the first litter/soil prefix.
        rate.warm_zero_vapor_certificate = lambda _start, _candidate, _stage: None
        rate.r18_certificate_with_duration = certificate_with_duration
        return rate, cd, capacity, cfl

    base.provider_for = provider_for
    original_checked = base.checked_step

    def checked_step(provider, state, dt, cd, cfl):
        step, stage = original_checked(provider, state, dt, cd, cfl)
        cert = getattr(provider, "r18_certificate_with_duration", None)
        if cert is not None:
            cert(state, step[0], stage, dt)
        return step, stage

    base.checked_step = checked_step


def synthetic_rev46_check():
    # Pure certificate-boundary arithmetic, before forcing or trajectory work.
    assert earliest_directed_tau(-2., 1., np.asarray((280.,)), np.asarray((0.,)), np.asarray((1.,)), 1., "frozen", 3.) == 2.
    assert earliest_directed_tau(5., -2., np.asarray((280.,)), np.asarray((0.,)), np.asarray((1.,)), 1., "warm", 3.) == 2.5
    assert earliest_directed_tau(-2., 1., np.asarray((274.,)), np.asarray((-2.,)), np.asarray((2.,)), 1., "frozen", 3.) == 1.
    assert earliest_directed_tau(-2., 1., np.asarray((274.,)), np.asarray((-2.,)), np.asarray((2.,)), 1., "frozen", .5) == .5
    assert earliest_directed_tau(-2., 1., np.asarray((TF,)), np.asarray((-2.,)), np.asarray((2.,)), 1., "frozen", 1.) == 1.


install_rev46()
original_synthetic = base.synthetic_self_check


def synthetic_self_check():
    original_synthetic()
    synthetic_rev46_check()


base.synthetic_self_check = synthetic_self_check

if __name__ == "__main__":
    base.main()
