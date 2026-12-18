#!/usr/bin/env python3
"""V2 day0 → V3 day1 raw receipt carry through global clock 95 seed."""
import json,sys
from pathlib import Path
A=Path(__file__).resolve().parent;R=A.parent;sys.path.insert(0,str(A))
import native_b_phase_reference as ref
import native_b_phase_v3_audit as audit
control=R/"mixed-control/run-r6/ng40-late-arrival-v2-r3.json"; d=R/"mixed-control/run-r6/native-days/2026121701/lane-000"
day0=json.loads((d/"day-1.json").read_text()); day1=json.loads((d/"day-2.json").read_text())
input_wire=json.loads(control.read_text())
_,support,c0=ref.input_phase_day(control,0);_,_,c1=ref.input_phase_day(control,1)
initial_anchor=audit.anchor_thawed_initial_ground_from_input(input_wire,day0["initial_state"])
fold=audit.verify_v2_bare_receipt_day(day0,c0,support)
rows=audit.audit_v3_sink(day1,c1,support)
day1_ground=[wire["cold"] if wire["kind"] == "cold_v2" else wire["phase"]
             for wire in day1["cold_snow"]["clocks"]]
# Reuse the canonical raw hourly hydraulic fold with the V3 phase clock's
# shared ground receipt.  The copied dependency deliberately has no snow
# schema dependency in this path; all 24 hourly edges are therefore checked,
# including the hour containing global clock 95.
day1_hydraulic= audit.daylight.v2_ground_fold(day1,day1_ground,audit._phase_ground_closure)
daily=audit.reconstruct_independent_daily(day1,c1,support)
if day0["final_state"] != day1["initial_state"]: raise ref.PhaseUnsupported("day boundary raw state custody")
arrival=day1["cold_snow"]["clocks"][46]["cold"]; phase=day1["cold_snow"]["clocks"][47]["phase"]
if arrival["post_snow"] != phase["pre_snow"] or arrival["post_cover"] != phase["pre_cover"]: raise ref.PhaseUnsupported("endpoint95 carry continuity")
receipt=c1[46]["clock"]["right_endpoint_dry_snow"]
if arrival["endpoint_receipt"] != receipt: raise ref.PhaseUnsupported("endpoint94 input receipt custody")
print(json.dumps({"day0_input_initial_ground_anchor":initial_anchor,"day0_fold":fold,"day1_hourly_hydraulic_fold":day1_hydraulic,
"day1_cold_prefix_clock_count":47,"day_boundary":"PASS",
"endpoint94_input_receipt":"PASS","global95_phase_prestate":"PASS",
"phase_row":rows[0],"daily_reconstruction":daily,
"claim":"input+raw receipt/caloric/hydraulic carry through global95; not bare numerical trajectory"},default=list,sort_keys=True))
