#!/usr/bin/env python3
"""Discriminate frozen-input initial-ground custody from caloric consistency."""
import copy,json,sys
from pathlib import Path

AUDIT=Path(__file__).resolve().parents[1]
ROOT=AUDIT.parent
sys.path.insert(0,str(AUDIT))
import native_b_phase_v3_audit as audit
import native_b_phase_reference as ref

control=ROOT/"mixed-control/run-r6/ng40-late-arrival-v2-r3.json"
input_wire=json.loads(control.read_text())
day0=json.loads((ROOT/"mixed-control/run-r6/native-days/2026121701/lane-000/day-1.json").read_text())
audit.anchor_thawed_initial_ground_from_input(input_wire,day0["initial_state"])
print("baseline: PASS")

def reject(label,mutate):
    source,state=copy.deepcopy(input_wire),copy.deepcopy(day0["initial_state"])
    mutate(source,state)
    try:
        audit.anchor_thawed_initial_ground_from_input(source,state)
    except ref.PhaseUnsupported:
        print(label+": REJECT")
        return
    raise AssertionError(label+" accepted")

reject("seed-temperature-divergence",lambda source,_:source["initial"]["mass_temperature_seed"]["soil_temperature_k"].__setitem__(0,281.))
reject("output-enthalpy-divergence",lambda _,state:state["litter"].__setitem__("enthalpy_j_m2",state["litter"]["enthalpy_j_m2"]+1.))
def caloric_but_wrong_seed(_,state):
    # Preserve the output litter's own H/T relation while violating frozen seed.
    state["litter"]["temperature_k"] += 1.
    state["litter"]["enthalpy_j_m2"] += 2000.
reject("caloric-h-t-compensation-wrong-seed",caloric_but_wrong_seed)
print("r6-initial-ground-anchor-mutations: PASS")
