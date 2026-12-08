#!/usr/bin/env python3
"""Independent operand reconstruction from the retained probe's full Debug payload."""
import json
import re
import sys

payload = json.load(open(sys.argv[1]))

def number(text, field):
    match = re.search(rf"\b{re.escape(field)}: (-?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:e[+-]?[0-9]+)?)", text)
    if not match:
        raise AssertionError(field)
    return float(match.group(1))

event = payload["event"]
control = payload["control"]
terminal = event.split("terminal_event: Some(", 1)[1]
control_outer = control.split("terminal_intervals:", 1)[0]
event_fields = (
    "start_ice_kg_m2", "start_liquid_kg_m2", "end_ice_kg_m2", "terminal_liquid_kg_m2",
    "refrozen_kg_m2", "deposition_kg_m2", "sublimation_kg_m2", "melt_kg_m2",
    "complete_energy_j_m2", "cold_energy_change_j_m2", "terminal_unallocated_energy_j_m2",
    "evaluated_seconds", "unevaluated_seconds", "requested_seconds",
)
e = {field: number(terminal, field) for field in event_fields}
c = {field: number(control_outer, field) for field in (
    "start_ice_kg_m2", "start_retained_liquid_kg_m2", "snowfall_kg_m2",
    "external_liquid_kg_m2", "deposition_kg_m2", "sublimation_kg_m2", "melt_kg_m2",
    "refrozen_kg_m2", "end_ice_kg_m2", "end_retained_liquid_kg_m2",
    "unresolved_liquid_kg_m2",
)}
residuals = {
    "event_solid": e["start_ice_kg_m2"] + e["refrozen_kg_m2"] + e["deposition_kg_m2"] - e["sublimation_kg_m2"] - e["melt_kg_m2"] - e["end_ice_kg_m2"],
    "event_liquid": e["start_liquid_kg_m2"] + e["melt_kg_m2"] - e["refrozen_kg_m2"] - e["terminal_liquid_kg_m2"],
    "event_energy": e["complete_energy_j_m2"] - e["cold_energy_change_j_m2"] - 333600.0 * e["melt_kg_m2"] + 333600.0 * e["refrozen_kg_m2"] - e["terminal_unallocated_energy_j_m2"],
    "event_time": e["evaluated_seconds"] + e["unevaluated_seconds"] - e["requested_seconds"],
    "control_water": c["start_ice_kg_m2"] + c["start_retained_liquid_kg_m2"] + c["snowfall_kg_m2"] + c["external_liquid_kg_m2"] + c["deposition_kg_m2"] - c["sublimation_kg_m2"] - c["unresolved_liquid_kg_m2"] - c["end_ice_kg_m2"] - c["end_retained_liquid_kg_m2"],
}
for key, value in residuals.items():
    assert abs(value) <= 1e-6, (key, value)
assert payload["accepted"] == 76765 and payload["rejected"] == 33
print(json.dumps({"status": "PASS", "residuals": residuals}, sort_keys=True))
