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


def main():
    ya = np.zeros(phase.STATE_SIZE); ya[phase.H_INDEX] = -5e-8
    record = phase.find_endpoint(rhs, 0., ya, 1., .1)
    assert record.first.y[phase.H_INDEX] == record.second.y[phase.H_INDEX] == 0.
    assert record.first.residual.shape == (35,) and np.isfinite(record.first.residual[phase.H_INDEX])
    assert record.closer_t == record.half_target == record.original_t + record.first.dt*.5
    np.testing.assert_allclose(record.first.y, record.second.y, rtol=0, atol=1e-12)
    # A synthetic one-shot *inside solver.step* exercises snapshot/discard/restart.
    trial = [True]
    def boundary_once(t, y):
        if trial[0] and t > 0.:
            trial[0] = False
            raise phase.ColdBoundaryTrial()
        return rhs(t, y)
    _, _, retried = phase.guarded_advance(boundary_once, 0., ya, 1e-8, .1)
    assert len(retried.boundary_rejections) == 1
    huge = 1e20
    reject(lambda: phase.guarded_advance(rhs, huge, ya, np.nextafter(huge, np.inf), .1), "unrepresentable progress")
    reject(lambda: phase.find_endpoint(rhs, 0., np.zeros(5), 1., .1), "35-state schema")
    reject(lambda: phase.endpoint_corrector(rhs, .99999999, ya, 1., 1.), "endpoint clock containment")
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
    reject(lambda: phase.find_endpoint(rhs, 0., ya, 1., .1), "gross all-component disagreement")
    phase.endpoint_corrector = original
    try:
        phase.find_endpoint(lambda _t, _y: (_ for _ in ()).throw(RuntimeError("other")), 0., ya, 1., .1)
    except RuntimeError:
        pass
    else:
        raise AssertionError("nonboundary error swallowed")
    print(json.dumps({"result":"PASS", "trajectory":"NOT_RUN", "state_size":35,
        "endpoint_iterations":[record.first.iterations, record.second.iterations],
        "boundary_rejections":len(record.main_guard.boundary_rejections),
        "negative_controls":6, "separate_caps":[10,3]}, sort_keys=True))


if __name__ == "__main__":
    main()
