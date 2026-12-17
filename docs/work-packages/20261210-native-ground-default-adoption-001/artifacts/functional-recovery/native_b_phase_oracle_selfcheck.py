#!/usr/bin/env python3
"""Focused protocol mutations only; no forcing, May trajectory, or acceptance claim."""
from __future__ import annotations
import json
import numpy as np
import native_b_phase_oracle as phase


def reject(call, label):
    try:
        call()
    except ValueError:
        return
    raise AssertionError(label + " accepted")


def rhs(_t, y):
    # Dedicated pre-optics trial hook; exact H=0 remains legal one-sided RHS.
    if y[phase.H_INDEX] > 0.0:
        raise phase.ColdBoundaryTrial()
    out = np.zeros(phase.STATE_SIZE)
    out[0], out[1], out[2], out[13], out[14] = 2., 1., -3., 4., -5.
    out[15:] = np.arange(1., phase.STATE_SIZE - 14.)
    return out


def closure(y):
    """Independent synthetic receiver/column reconstruction with two operands."""
    return np.array([y[0] - 2.*y[15], y[13] - 2.*y[0]]), np.array([1e-9, 1e-9])


def main():
    ya = np.zeros(phase.STATE_SIZE); ya[phase.H_INDEX] = -5e-8
    arms = {cap: phase.find_endpoint(rhs, 0., ya, 20., cap, closure) for cap in (10., 3.)}
    record = arms[10.]
    assert record.first.y[phase.H_INDEX] == record.second.y[phase.H_INDEX] == 0.
    assert record.first.residual.shape == (35,) and np.isfinite(record.first.residual[phase.H_INDEX])
    assert record.closer_t == record.half_target == record.original_t + record.first.dt*.5
    np.testing.assert_allclose(record.first.y, record.second.y, rtol=0, atol=1e-12)
    np.testing.assert_allclose(arms[10.].second.y, arms[3.].second.y, rtol=0, atol=1e-12)
    # A synthetic one-shot *inside solver.step* exercises snapshot/discard/restart.
    trial = [True]
    def boundary_once(t, y):
        if trial[0] and t > 0.:
            trial[0] = False
            raise phase.ColdBoundaryTrial()
        return rhs(t, y)
    _, _, retried = phase.guarded_advance(boundary_once, 0., ya, 1e-8, .1)
    assert len(retried.boundary_rejections) == 1
    # Model retained adaptive history smaller than the accepted physical cap:
    # verify retry uses exactly half solver.h_abs, rather than half that cap.
    real_dop853, starts, attempts = phase.DOP853, [], [0]
    class SmallerAdaptiveAttempt:
        def __init__(self, _fun, t0, y0, bound, **kwargs):
            self.t, self.y, self.bound = t0, y0.copy(), bound
            self.h_abs, self.status = .025, "running"
            starts.append(kwargs["first_step"])
        def step(self):
            attempts[0] += 1
            if attempts[0] == 1:
                raise phase.ColdBoundaryTrial()
            self.t = self.bound
    phase.DOP853 = SmallerAdaptiveAttempt
    long = np.zeros(phase.STATE_SIZE); long[phase.H_INDEX] = -1.
    _, _, adaptive = phase.guarded_advance(rhs, 0., long, .1, 10.)
    phase.DOP853 = real_dop853
    assert adaptive.boundary_rejections == (("ColdBoundaryTrial", 0., .025),)
    assert starts == [.1, .0125]
    huge = 1e20
    reject(lambda: phase.guarded_advance(rhs, huge, ya, np.nextafter(huge, np.inf), .1), "unrepresentable progress")
    reject(lambda: phase.find_endpoint(rhs, 0., np.zeros(5), 1., .1, closure), "35-state schema")
    reject(lambda: phase.endpoint_corrector(rhs, .99999999, ya, 1., 1., closure), "endpoint clock containment")
    reject(lambda: phase.find_endpoint(rhs, 0., ya, 1., .1, None), "missing closure")
    reject(lambda: phase.find_endpoint(rhs, 0., ya, 1., .1,
        lambda _y: (np.array([1e-3]), np.array([1e-6]))), "corrupt closure")
    original = phase.endpoint_corrector
    calls = [0]
    def mismatch(*args, **kwargs):
        value = original(*args, **kwargs)
        calls[0] += 1
        if calls[0] == 2:
            y = value.y.copy(); y[15] += 2e-6
            return phase.EndpointCandidate(value.t, y, value.iterations, value.dt, value.dt_change,
                value.fixed_point_seconds, value.residual, value.residual_scale, value.iterate_scale,
                value.closure_residual, value.closure_scale)
        return value
    phase.endpoint_corrector = mismatch
    reject(lambda: phase.find_endpoint(rhs, 0., ya, 1., .1, closure), "gross all-component disagreement")
    phase.endpoint_corrector = original
    try:
        phase.find_endpoint(lambda _t, _y: (_ for _ in ()).throw(RuntimeError("other")), 0., ya, 1., .1, closure)
    except RuntimeError:
        pass
    else:
        raise AssertionError("nonboundary error swallowed")
    print(json.dumps({"result":"PASS", "trajectory":"NOT_RUN", "state_size":35,
        "endpoint_iterations":[record.first.iterations, record.second.iterations],
        "boundary_rejections":len(record.main_guard.boundary_rejections),
        "negative_controls":9, "executed_caps_s":[10.,3.],
        "adaptive_retry_proof":{"attempted_h_s":.025,"restart_first_step_s":.0125}}, sort_keys=True))


if __name__ == "__main__":
    main()
