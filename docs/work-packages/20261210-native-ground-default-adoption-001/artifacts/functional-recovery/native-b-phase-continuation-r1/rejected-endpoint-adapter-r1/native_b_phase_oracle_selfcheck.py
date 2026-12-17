#!/usr/bin/env python3
"""Focused analytic adapter checks; no physical forcing or trajectory."""
import json, math
import numpy as np
import native_b_phase_oracle as phase

def rhs(_t,y):
    # H plus mass, gross energy and age-like coordinates: all must correct.
    if y[1] > 0: raise phase.ColdBoundary()
    return np.array([-2., 4., 3., -5., 7.])

def main():
    ya=np.array([10.,-2e-8,4.,9.,-3.])
    endpoint=phase.guarded_endpoint(rhs,0.,ya,1.,.1)
    assert endpoint.y[1] == 0. and endpoint.iterations <= 64
    expected=ya+endpoint.t*np.array([-2.,4.,3.,-5.,7.]); expected[1]=0.
    np.testing.assert_allclose(endpoint.y,expected,rtol=0,atol=1e-12)
    try: phase.guarded_endpoint(lambda _t,_y: (_ for _ in ()).throw(RuntimeError("other")),0.,ya,1.,.1)
    except RuntimeError: pass
    else: raise AssertionError("nonboundary error swallowed")
    print(json.dumps({"result":"PASS","trajectory":"NOT_RUN","dimensions":5,
        "endpoint_iterations":endpoint.iterations,"separate_caps":[10,3]},sort_keys=True))
if __name__=="__main__": main()
