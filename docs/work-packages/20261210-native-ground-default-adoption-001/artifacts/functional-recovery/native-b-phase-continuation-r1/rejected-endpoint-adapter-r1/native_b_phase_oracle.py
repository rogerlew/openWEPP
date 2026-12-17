#!/usr/bin/env python3
"""Reference-only DOP853 cold-endpoint adapter; no May trajectory interface."""
from __future__ import annotations
from dataclasses import dataclass
import math
import numpy as np
from scipy.integrate import DOP853

H_INDEX = 1
MAX_RETRIES = MAX_ITERATIONS = 64
RTOL, ATOL, ENDPOINT_DT = 3e-13, 1e-14, 1e-7

class ColdBoundary(RuntimeError):
    """Only permitted retry cause: pre-optics attempted H >= 0."""

@dataclass(frozen=True)
class Endpoint:
    t: float
    y: np.ndarray
    iterations: int
    max_residual: float

def _predicate(index: int) -> float:
    return 1e-9 if index in (0, 13, 14) else 1e-6

def endpoint_corrector(rhs, ta, ya, qa):
    """Coupled trapezoid with exact H=0, all coordinates/grosses corrected."""
    if not (ya[H_INDEX] < 0 and qa > 0 and math.isfinite(qa)):
        raise ValueError("physical cold endpoint precondition")
    dt = -ya[H_INDEX] / qa
    if not 0 < dt <= ENDPOINT_DT: raise ValueError("endpoint tail support")
    y = ya.copy(); y[H_INDEX] = 0.
    for iteration in range(1, MAX_ITERATIONS + 1):
        fe = rhs(ta + dt, y)
        qe = fe[H_INDEX]
        if not math.isfinite(qe) or qe <= 0: raise ValueError("endpoint one-sided power")
        next_dt = -2.*ya[H_INDEX]/(qa+qe)
        if not 0 < next_dt <= ENDPOINT_DT: raise ValueError("endpoint dt")
        next_y = ya + next_dt*.5*(rhs(ta, ya)+fe); next_y[H_INDEX] = 0.
        residual = next_y-ya-next_dt*.5*(rhs(ta,ya)+rhs(ta+next_dt,next_y))
        residual[H_INDEX] = next_dt + 2.*ya[H_INDEX]/(qa+rhs(ta+next_dt,next_y)[H_INDEX])
        scale = max(abs(residual[i])/_predicate(i) for i in range(len(y)))
        change = max(abs(next_y[i]-y[i])/_predicate(i) for i in range(len(y)))
        if abs(next_dt-dt) <= 1e-10 and scale <= 1. and change <= 1.:
            return Endpoint(ta+next_dt, next_y, iteration, float(max(scale,change)))
        dt, y = next_dt, next_y
    raise ValueError("endpoint corrector nonconvergence")

def guarded_endpoint(rhs, t0, y0, t_bound, max_step):
    """Low-level DOP853 snapshot/discard/restart with no broad error recovery."""
    t, y, first_step, retries = float(t0), y0.copy(), min(max_step, t_bound-t0), 0
    while t < t_bound:
        if not math.isfinite(t) or not (first_step > 0 and t+first_step > t): raise ValueError("unrepresentable progress")
        # The cap is evaluated from an accepted state before DOP853 owns work.
        fa = rhs(t, y); q = fa[H_INDEX]
        if y[H_INDEX] < 0 and q > 0: first_step = min(first_step, .5*(-y[H_INDEX]/q), t_bound-t)
        solver = DOP853(rhs, t, y.copy(), t_bound, rtol=RTOL, atol=ATOL, max_step=max_step, first_step=first_step)
        try:
            solver.step()
        except ColdBoundary:
            retries += 1
            if retries > MAX_RETRIES: raise ValueError("boundary retry limit")
            first_step *= .5
            continue
        if solver.status == "failed": raise ValueError("DOP853 failure")
        if solver.y[H_INDEX] >= 0:
            # A named boundary must have been raised before raw optics; this is
            # a guard against an RHS that violates the adapter contract.
            raise ValueError("unintercepted cold boundary")
        retries = 0
        t, y = float(solver.t), solver.y.copy()
        if -y[H_INDEX]/rhs(t,y)[H_INDEX] <= ENDPOINT_DT:
            first = endpoint_corrector(rhs, t, y, rhs(t,y)[H_INDEX])
            # Independent closer repeat begins from original physical ya.
            half_target = t + (first.t-t)/2.
            if not half_target > t: raise ValueError("closer-tail progress")
            closer_t, closer_y = guarded_advance(rhs, t, y, half_target, max_step)
            second = endpoint_corrector(rhs, closer_t, closer_y, rhs(closer_t,closer_y)[H_INDEX])
            if abs(first.t-second.t) > ENDPOINT_DT: raise ValueError("independent endpoint disagreement")
            return second
    raise ValueError("clock ended before endpoint")

def guarded_advance(rhs, t0, y0, target, max_step):
    """Physical accepted prefix advance used only by the independent half-tail."""
    t, y = float(t0), y0.copy()
    while t < target:
        f = rhs(t,y); q=f[H_INDEX]; first=min(max_step,target-t)
        if y[H_INDEX] < 0 and q > 0: first=min(first,.5*(-y[H_INDEX]/q))
        solver=DOP853(rhs,t,y.copy(),target,rtol=RTOL,atol=ATOL,max_step=max_step,first_step=first)
        try: solver.step()
        except ColdBoundary: raise ValueError("half-tail cold boundary")
        if solver.status == "failed" or solver.y[H_INDEX] >= 0: raise ValueError("half-tail physical support")
        t,y=float(solver.t),solver.y.copy()
    return t,y
