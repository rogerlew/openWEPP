#!/usr/bin/env python3
"""Nonphysical arithmetic discriminator for the renderer's D/HD hour fold.

This is deliberately not a trajectory: four positive synthetic receipts make
the binary64 grouping observable without asserting any physical forcing.
"""
import sys
from pathlib import Path
A=Path(__file__).resolve().parents[1]; sys.path.insert(0,str(A))
import native_b_phase_v3_audit as audit
receipts=(((1.0e16,1.0e16),(1.0,1.0)),((1.0,1.0),(1.0,1.0)))
mass,enthalpy=audit._renderer_inward_hour_fold(receipts)
flat_m=flat_h=0.
for pair in receipts:
    for item in pair:
        flat_m += item[0]; flat_h += item[1]
assert (mass,enthalpy)==(1.0000000000000002e16,1.0000000000000002e16)
assert (flat_m,flat_h)==(1.0e16,1.0e16)
assert (mass,enthalpy)!=(flat_m,flat_h)
# The same hour-folded result feeds the daily residual operands and their one
# endpoint scale term, `abs(total inward)`, for both D and HD.
assert abs(mass)==1.0000000000000002e16 and abs(enthalpy)==1.0000000000000002e16
print("inward-hour-fold-arithmetic: PASS (nonphysical grouping discriminator)")
