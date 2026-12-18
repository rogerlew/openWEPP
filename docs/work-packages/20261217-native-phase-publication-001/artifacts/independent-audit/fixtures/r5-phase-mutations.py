#!/usr/bin/env python3
"""Actual-r5 phase receipt mutation controls; candidate is never edited."""
import copy,json,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1];sys.path.insert(0,str(ROOT))
import native_b_phase_v3_audit as audit
import native_b_phase_reference as ref
sink=json.loads((ROOT.parent/"mixed-control/run-r5/native-days/2026121701/lane-000/day-2.json").read_text())
_,support,controls=ref.input_phase_day(ROOT.parent/"mixed-control/ng40-late-arrival-v2-r3.json",1)
def reject(label,change):
 s=copy.deepcopy(sink);change(s["cold_snow"]["clocks"][47]["phase"])
 try:audit.audit_v3_sink(s,controls,support)
 except Exception: print(label+": REJECT");return
 raise AssertionError(label+" accepted")
reject("paired-contact",lambda p:p["ground"].__setitem__("snow_contact_out_j_m2",p["ground"]["snow_contact_out_j_m2"]+1e-6))
reject("drainage-alias",lambda p:p["litter_drainage"].__setitem__("mass_kg_m2",p["litter_drainage"]["mass_kg_m2"]+1e-8))
reject("history-compensation",lambda p:p["age_history"].__setitem__("prior_drainage_next_clock_kg_m2",0.))
reject("time-scale",lambda p:p.__setitem__("remainder_elapsed_s",p["remainder_elapsed_s"]-1e-6))
print("r5-phase-mutations: PASS")
