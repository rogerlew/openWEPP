#!/usr/bin/env python3
"""Actual committed r6 V3 mutation controls; no input/output mutation."""
import copy,json,sys
from pathlib import Path
AUDIT=Path(__file__).resolve().parents[1]; ROOT=AUDIT.parent
sys.path.insert(0,str(AUDIT))
import native_b_phase_v3_audit as audit
import native_b_phase_reference as ref
sink=json.loads((ROOT/"mixed-control/run-r6/native-days/2026121701/lane-000/day-2.json").read_text())
_,support,controls=ref.input_phase_day(ROOT/"mixed-control/run-r6/ng40-late-arrival-v2-r3.json",1)
def reject(label,fn):
    value=copy.deepcopy(sink); fn(value["cold_snow"]["clocks"][47]["phase"])
    try: audit.audit_v3_sink(value,controls,support)
    except Exception: print(label+": REJECT"); return
    raise AssertionError(label+" accepted")
reject("paired-contact",lambda p:p["ground"].__setitem__("snow_contact_out_j_m2",p["ground"]["snow_contact_out_j_m2"]+1e-6))
reject("drainage-alias",lambda p:p["litter_drainage"].__setitem__("mass_kg_m2",p["litter_drainage"]["mass_kg_m2"]+1e-8))
reject("history-compensation",lambda p:p["age_history"].__setitem__("prior_drainage_next_clock_kg_m2",0.))
reject("time-scale",lambda p:p.__setitem__("remainder_elapsed_s",p["remainder_elapsed_s"]-1e-6))
print("r6-phase-mutations: PASS")
