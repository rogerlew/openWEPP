#!/usr/bin/env python3
"""Baseline plus two-field compensation controls on committed r6 bytes."""
import copy,json,sys
from pathlib import Path
AUDIT=Path(__file__).resolve().parents[1]; ROOT=AUDIT.parent;sys.path.insert(0,str(AUDIT))
import native_b_phase_v3_audit as a
import native_b_phase_reference as r
sink=json.loads((ROOT/"mixed-control/run-r6/native-days/2026121701/lane-000/day-2.json").read_text())
_,support,controls=r.input_phase_day(ROOT/"mixed-control/run-r6/ng40-late-arrival-v2-r3.json",1)
a.audit_v3_sink(sink,controls,support);print("baseline: PASS")
def reject(label,mutate):
 v=copy.deepcopy(sink);mutate(v["cold_snow"]["clocks"][47]["phase"],v)
 try:a.audit_v3_sink(v,controls,support)
 except r.PhaseUnsupported:print(label+": REJECT");return
 raise AssertionError(label+" accepted")
e=1e-6;m=1e-8
reject("contact-energy-compensation",lambda p,_:(p["ground"].__setitem__("snow_contact_out_j_m2",p["ground"]["snow_contact_out_j_m2"]+e),p["integrals"].__setitem__("litter_to_snow_j_m2",p["integrals"]["litter_to_snow_j_m2"]+e)))
reject("drain-melt-compensation",lambda p,_:(p["integrals"].__setitem__("drainage_kg_m2",p["integrals"]["drainage_kg_m2"]+m),p["integrals"].__setitem__("melt_kg_m2",p["integrals"]["melt_kg_m2"]+m)))
reject("history-drain-compensation",lambda p,_:(p["age_history"].__setitem__("prior_drainage_next_clock_kg_m2",p["age_history"]["prior_drainage_next_clock_kg_m2"]+m),p["integrals"].__setitem__("drainage_kg_m2",p["integrals"]["drainage_kg_m2"]+m)))
reject("time-rate-compensation",lambda p,_:(p.__setitem__("prefix_elapsed_s",p["prefix_elapsed_s"]+1e-6),p.__setitem__("remainder_elapsed_s",p["remainder_elapsed_s"]-1e-6)))
reject("litter-total-ice-compensation",lambda p,_:(p["ground"]["post_state"]["litter"].__setitem__("total_water_kg_m2",p["ground"]["post_state"]["litter"]["total_water_kg_m2"]+m),p["ground"]["post_state"]["litter"].__setitem__("ice_kg_m2",p["ground"]["post_state"]["litter"]["ice_kg_m2"]+m)))
reject("soil-phase-compensation",lambda p,_:(p["ground"]["post_state"]["soil"][0].__setitem__("liquid_kg_m2",p["ground"]["post_state"]["soil"][0]["liquid_kg_m2"]+m),p["ground"]["post_state"]["soil"][0].__setitem__("ice_kg_m2",p["ground"]["post_state"]["soil"][0]["ice_kg_m2"]-m)))
reject("negative-paired-litter-phase",lambda p,_:(p["ground"]["ledger"].__setitem__("litter_melt_kg_m2",-m),p["ground"]["ledger"].__setitem__("litter_freeze_kg_m2",-m)))
reject("negative-paired-soil-phase",lambda p,_:(p["ground"]["soil_melt_kg_m2"].__setitem__(0,-m),p["ground"]["soil_freeze_kg_m2"].__setitem__(0,-m)))
reject("foreign-cover-cursor",lambda p,_:p["post_cover"]["next_clock"].__setitem__("tile",p["post_cover"]["next_clock"]["tile"]+1))
reject("foreign-cover-provider",lambda p,_:p["post_cover"]["next_clock"].__setitem__("provider",p["post_cover"]["next_clock"]["provider"]+1))
def short_soil_vector(p,_): p["ground"]["soil_melt_kg_m2"].pop()
reject("short-soil-phase-vector",short_soil_vector)
print("r6-phase-compensation-mutations: PASS")
