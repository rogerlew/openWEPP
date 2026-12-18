#!/usr/bin/env python3
"""Reject the former alternate exact-addition tree without a tolerance escape."""
import copy,json,sys
from pathlib import Path
A=Path(__file__).resolve().parents[1]; R=A.parent; sys.path.insert(0,str(A))
import native_b_phase_reference as ref
import native_b_phase_v3_audit as audit
p=R/"functional-r7/two-phase/native-days/2026121701/lane-000/day-2.json"
sink=json.loads(p.read_text()); audit.reconstruct_v3_whole_daily(sink); print("baseline: PASS")
bad=copy.deepcopy(sink)
# This is the old Direct-only candidate tree.  It is a distinct binary64
# value from the renderer's one-RHS-per-hour contact expression, while its
# paired combined footer remains internally self-consistent.
bad["residuals"]["energy_scale_j_m2"]=394809756.0109576
bad["cold_snow"]["combined_residuals"]["energy_scale_j_m2"]=394813461.6522229
try: audit.reconstruct_v3_whole_daily(bad)
except ref.PhaseUnsupported: print("alternate-tree-footer: REJECT")
else: raise AssertionError("alternate-tree-footer accepted")
print("r7-scale-order-mutation: PASS")
