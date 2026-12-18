#!/usr/bin/env python3
"""Independent time-domain DOP853 cold-endpoint adapter; no trajectory entrypoint."""
from __future__ import annotations

from dataclasses import dataclass, field
import math
from typing import Callable
import numpy as np
from scipy.integrate import DOP853

H_INDEX, STATE_SIZE = 1, 35
MAX_RETRIES = MAX_ITERATIONS = 64
RTOL, ATOL, ENDPOINT_DT, DT_TOL = 3e-13, 1e-14, 1e-7, 1e-10


class ColdBoundaryTrial(RuntimeError):
    """The only retryable pre-optics attempted-stage condition (H >= 0)."""


# Exact independent daylight-oracle coordinate map, including 21 gross receipts.
NAMES = ("delta_mass_kg_m2", "snow_enthalpy_j_m2", "litter_enthalpy_j_m2",
         *(f"soil_{i}_enthalpy_j_m2" for i in range(10)),
         "gross_frost_kg_m2", "gross_sublimation_kg_m2",
         "gross_vapor_in_j_m2", "gross_vapor_out_j_m2", "gross_snow_lw_j_m2",
         "gross_litter_lw_j_m2", "gross_snow_sensible_j_m2", "gross_litter_sensible_j_m2",
         "gross_contact_j_m2", *(f"gross_soil_face_{i}_j_m2" for i in range(10)),
         "age_moment_kg_day_m2", "gross_snow_sw_j_m2", "gross_litter_sw_j_m2")
TOLERANCES = np.array((1e-9, 1e-6, *(1e-6 for _ in range(11)), 1e-9, 1e-9,
                       *(1e-6 for _ in range(17)), 1e-9, 1e-6, 1e-6), dtype=float)


@dataclass(frozen=True)
class PhaseSchema:
    names: tuple[str, ...] = NAMES
    tolerances: np.ndarray = field(default_factory=lambda: TOLERANCES.copy())

    def validate(self, y: np.ndarray) -> None:
        if (y.shape != (STATE_SIZE,) or len(self.names) != STATE_SIZE or self.tolerances.shape != (STATE_SIZE,)
                or not np.all(np.isfinite(y)) or not np.all(np.isfinite(self.tolerances)) or not np.all(self.tolerances > 0)):
            raise ValueError("phase state/schema mismatch")


NATIVE_B_PHASE_SCHEMA = PhaseSchema()


@dataclass(frozen=True)
class GuardDiagnostics:
    accepted_steps: int
    boundary_rejections: tuple[tuple[str, float, float], ...]


@dataclass(frozen=True)
class EndpointCandidate:
    t: float
    y: np.ndarray
    iterations: int
    dt: float
    dt_change: float
    fixed_point_seconds: float
    residual: np.ndarray                 # includes H residual, J m-2
    residual_scale: float
    iterate_scale: float
    closure_residual: np.ndarray
    closure_scale: float


@dataclass(frozen=True)
class EndpointRecord:
    clock_end: float
    original_t: float
    original_y: np.ndarray
    first: EndpointCandidate
    half_target: float
    closer_t: float
    closer_y: np.ndarray
    second: EndpointCandidate            # only qualified remainder handoff
    main_guard: GuardDiagnostics
    half_guard: GuardDiagnostics


def _array(rhs: Callable, t: float, y: np.ndarray, schema: PhaseSchema) -> np.ndarray:
    value = np.asarray(rhs(t, y.copy()), dtype=float)
    schema.validate(value)
    return value


def _scale(value: np.ndarray, tolerances: np.ndarray) -> float:
    return float(np.max(np.abs(value) / tolerances))


def _support(t: float, y: np.ndarray, f: np.ndarray, end: float, max_step: float) -> float:
    value = min(max_step, end - t)
    if y[H_INDEX] < 0.0 and f[H_INDEX] > 0.0:
        value = min(value, .5 * (-float(y[H_INDEX]) / float(f[H_INDEX])))
    if not (math.isfinite(value) and value > 0.0 and t + value > t):
        raise ValueError("unrepresentable guarded progress")
    return value


def guarded_advance(rhs: Callable, t0: float, y0: np.ndarray, target: float, max_step: float,
                    schema: PhaseSchema = NATIVE_B_PHASE_SCHEMA,
                    stop: Callable[[float, np.ndarray], bool] | None = None) -> tuple[float, np.ndarray, GuardDiagnostics]:
    """Low-level DOP853 custody: retain accepted solver; discard only named trial."""
    schema.validate(y0)
    if not (math.isfinite(t0) and math.isfinite(target) and t0 < target and max_step > 0.0):
        raise ValueError("guarded clock bounds")
    t, y, solver, retry = float(t0), y0.copy(), None, None
    retries = accepted = 0
    rejected: list[tuple[str, float, float]] = []
    while t < target:
        saved_t, saved_y = t, y.copy()  # immutable complete accepted snapshot
        f = _array(rhs, saved_t, saved_y, schema)
        support = _support(saved_t, saved_y, f, target, max_step)
        if retry is not None:
            support = min(support, retry)
            if not saved_t + support > saved_t:
                raise ValueError("unrepresentable boundary retry")
        if solver is None:
            solver = DOP853(rhs, saved_t, saved_y.copy(), target, rtol=RTOL, atol=ATOL,
                            max_step=max_step, first_step=support)
        else:
            # Existing accepted K/work/dense buffers remain owned by solver.
            solver.max_step = support
            solver.h_abs = min(float(solver.h_abs), support)
        # This is the actual DOP853 proposal after accepted adaptive history,
        # not merely the external physical cap used to limit it.
        attempted_h = min(float(solver.h_abs), support)
        if not (attempted_h > 0.0 and saved_t + attempted_h > saved_t):
            raise ValueError("unrepresentable attempted progress")
        try:
            solver.step()
        except ColdBoundaryTrial:
            retries += 1; rejected.append(("ColdBoundaryTrial", saved_t, attempted_h))
            if retries > MAX_RETRIES:
                raise ValueError("boundary retry limit")
            retry = attempted_h * .5
            if not (retry > 0.0 and saved_t + retry > saved_t):
                raise ValueError("unrepresentable boundary retry")
            solver, t, y = None, saved_t, saved_y  # discard all trial buffers
            continue
        if solver.status == "failed" or not (saved_t < solver.t <= target):
            raise ValueError("DOP853 accepted progress")
        next_y = np.asarray(solver.y, dtype=float).copy(); schema.validate(next_y)
        if next_y[H_INDEX] >= 0.0:
            raise ValueError("unintercepted cold boundary")
        t, y, retry, retries = float(solver.t), next_y, None, 0
        accepted += 1
        if stop is not None and stop(t, y):
            return t, y, GuardDiagnostics(accepted, tuple(rejected))
    return t, y, GuardDiagnostics(accepted, tuple(rejected))


def endpoint_corrector(rhs: Callable, ta: float, ya: np.ndarray, qa: float, clock_end: float,
                       closure: Callable[[np.ndarray], tuple[np.ndarray, np.ndarray]],
                       schema: PhaseSchema = NATIVE_B_PHASE_SCHEMA) -> EndpointCandidate:
    """Exact-H=0 coupled trapezoid over a physical tail no greater than 1e-7 s."""
    schema.validate(ya)
    if not callable(closure):
        raise ValueError("independent receiver/column closure required")
    if not (ya[H_INDEX] < 0.0 and math.isfinite(qa) and qa > 0.0 and ta < clock_end):
        raise ValueError("physical cold endpoint precondition")
    fa = _array(rhs, ta, ya, schema)
    if fa[H_INDEX] != qa:
        raise ValueError("accepted endpoint power custody")
    dt, y = -float(ya[H_INDEX]) / qa, ya.copy()
    if not 0.0 < dt <= ENDPOINT_DT or ta + dt > clock_end:
        raise ValueError("endpoint tail/clock support")
    y[H_INDEX] = 0.0
    for iteration in range(1, MAX_ITERATIONS + 1):
        guess = _array(rhs, ta + dt, y, schema); qe = float(guess[H_INDEX])
        if not (math.isfinite(qe) and qe > 0.0):
            raise ValueError("endpoint one-sided power")
        next_dt = -2.0 * float(ya[H_INDEX]) / (qa + qe)
        if not 0.0 < next_dt <= ENDPOINT_DT or ta + next_dt > clock_end:
            raise ValueError("endpoint dt/clock")
        next_y = ya + next_dt * .5 * (fa + guess); next_y[H_INDEX] = 0.0; schema.validate(next_y)
        fe = _array(rhs, ta + next_dt, next_y, schema)
        residual = next_y - ya - next_dt * .5 * (fa + fe)  # H remains energy, never overwritten
        fixed = next_dt + 2.0 * float(ya[H_INDEX]) / (qa + float(fe[H_INDEX]))
        cr, ct = closure(next_y.copy())
        cr, ct = np.asarray(cr, dtype=float), np.asarray(ct, dtype=float)
        if (cr.ndim != 1 or cr.size == 0 or cr.shape != ct.shape or not np.all(np.isfinite(cr))
                or not np.all(np.isfinite(ct)) or not np.all(ct > 0.0)):
            raise ValueError("closure predicate schema")
        residual_scale, iterate_scale = _scale(residual, schema.tolerances), _scale(next_y-y, schema.tolerances)
        closure_scale = 0.0 if not len(cr) else _scale(cr, ct)
        change = abs(next_dt - dt)
        if change <= DT_TOL and abs(fixed) <= DT_TOL and residual_scale <= 1.0 and iterate_scale <= 1.0 and closure_scale <= 1.0:
            return EndpointCandidate(ta+next_dt, next_y, iteration, next_dt, change, fixed, residual,
                                     residual_scale, iterate_scale, cr, closure_scale)
        dt, y = next_dt, next_y
    raise ValueError("endpoint corrector nonconvergence")


def find_endpoint(rhs: Callable, t0: float, y0: np.ndarray, clock_end: float, max_step: float,
                  closure: Callable[[np.ndarray], tuple[np.ndarray, np.ndarray]],
                  schema: PhaseSchema = NATIVE_B_PHASE_SCHEMA) -> EndpointRecord:
    """Two independent endpoint solves; only the closer second result may be posted."""
    schema.validate(y0)
    def near(t: float, y: np.ndarray) -> bool:
        f = _array(rhs, t, y, schema)
        return y[H_INDEX] < 0.0 and f[H_INDEX] > 0.0 and -float(y[H_INDEX])/float(f[H_INDEX]) <= ENDPOINT_DT
    ta, ya, main = guarded_advance(rhs, t0, y0, clock_end, max_step, schema, near)
    if not near(ta, ya):
        raise ValueError("clock ended before endpoint")
    qa = float(_array(rhs, ta, ya, schema)[H_INDEX])
    first = endpoint_corrector(rhs, ta, ya, qa, clock_end, closure, schema)
    half_target = ta + first.dt*.5
    closer_t, closer_y, half = guarded_advance(rhs, ta, ya, half_target, max_step, schema)
    if closer_t != half_target or not closer_y[H_INDEX] < 0.0:
        raise ValueError("closer physical prefix")
    closer_q = float(_array(rhs, closer_t, closer_y, schema)[H_INDEX])
    second = endpoint_corrector(rhs, closer_t, closer_y, closer_q, clock_end, closure, schema)
    if abs(first.t-second.t) > ENDPOINT_DT or _scale(first.y-second.y, schema.tolerances) > 1.0:
        raise ValueError("independent endpoint disagreement")
    return EndpointRecord(clock_end, ta, ya.copy(), first, half_target, closer_t, closer_y.copy(), second, main, half)


def guarded_endpoint(rhs: Callable, t0: float, y0: np.ndarray, clock_end: float, max_step: float,
                     closure: Callable[[np.ndarray], tuple[np.ndarray, np.ndarray]],
                     schema: PhaseSchema = NATIVE_B_PHASE_SCHEMA) -> EndpointRecord:
    """Named public adapter entrypoint retained for the phase-reference caller."""
    return find_endpoint(rhs, t0, y0, clock_end, max_step, closure, schema)
