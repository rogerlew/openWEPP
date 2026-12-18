#!/usr/bin/env python3
"""Small negative checks for r7 canonical admission predicates."""
import json
from pathlib import Path
import numpy as np
def lte(c,f): return bool(np.all(np.abs(c-f)/(1.+.01*np.maximum(np.abs(c),np.abs(f)))<=1.))
def close(r,s): return bool(np.all(np.abs(r)<=1.e-6+1.e-8*s))
checks={"opposed_half_residuals_do_not_cancel":not(close(np.array([2e-6]),np.array([0.])) and close(np.array([-2e-6]),np.array([0.]))),"top_conduction_component_detected":not lte(np.array([0.,0.,0.,20.]),np.zeros(4)),"gross_in_out_same_net_detected":not lte(np.array([2.,-2.]),np.zeros(2)),"small_scale_rejects":not close(np.array([1.1e-6]),np.array([0.])),"large_scale_rejects":not close(np.array([3e-6]),np.array([100.]))}
out={"schema":"openwepp.r7-negative-predicate-checks","checks":checks,"pass":all(checks.values())}
Path(__file__).with_suffix('.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
if not out["pass"]: raise SystemExit(1)
