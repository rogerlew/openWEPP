#!/usr/bin/env python3
"""Independent operand accounting for synthetic SNOW-S1; not a physics oracle."""
import json
import math
import sys

v = json.load(open(sys.argv[1]))
assert all(isinstance(x, (int, float)) and math.isfinite(x) for x in v.values())
residuals = {}


def check(name, value, tolerance):
    residuals[name] = value
    assert abs(value) <= tolerance, (name, value, tolerance)


# Fixed-case closure uses stricter absolute 1e-12 kg/m2 and 1e-6 J/m2
# than the scale-aware canonical maximum. LTE tolerances are separate.
check("event_ice", v["start_ice"] + v["refrozen"] + v["deposition"]
      - v["sublimation"] - v["melt"] - v["end_ice"], 1e-12)
check("event_liquid", v["start_liquid"] + v["external"] + v["melt"]
      - v["refrozen"] - v["terminal_liquid"], 1e-12)
check("event_energy", v["complete_energy"] - v["cold_change"]
      - 333600 * (v["melt"] - v["refrozen"]) - v["terminal_energy"], 1e-6)
check("energy_components", v["complete_energy"] - sum(v[k] for k in
      ("shortwave_energy", "longwave_energy", "sensible_energy", "latent_energy", "advected_energy")), 1e-6)
check("cold_change", v["cold_change"] - (v["start_cold"] - v["end_cold"]), 1e-6)
check("time", v["evaluated_s"] + v["unevaluated_s"] - v["requested_s"], 1e-9)
assert v["requested_s"] == 3600 and v["entry_solid"] == 0
assert v["evaluated_s"] > 0 and v["unevaluated_s"] > 0
assert v["accepted"] >= 1 and v["rejected"] >= 0
assert v["start_ice"] == 0.6 and v["start_liquid"] == 0 and v["end_ice"] == 0
assert v["control_start_ice"] == 0.6 and v["control_start_liquid"] == 0.1
assert v["control_refrozen"] > 0
check("control_ice", v["control_start_ice"] + v["control_snowfall"]
      + v["control_deposition"] + v["control_refrozen"]
      - v["control_sublimation"] - v["control_melt"] - v["control_end_ice"], 1e-12)
check("control_water", v["control_start_ice"] + v["control_start_liquid"]
      + v["control_snowfall"] + v["control_external"] + v["control_deposition"]
      - v["control_sublimation"] - v["control_unresolved_liquid"]
      - v["control_end_ice"] - v["control_end_liquid"], 1e-12)
h0 = -v["start_cold"] + 333600 * v["start_liquid"]
h1 = -v["end_cold"] + 333600 * v["terminal_liquid"]
check("enthalpy", (h1-h0) - (v["complete_energy"]-v["terminal_energy"]+333600*v["external"]), 1e-6)
assert v["control_interval_count"] == 24 and v["control_requested_s"] == 86400
check("control_time", v["control_evaluated_s"]+v["control_unevaluated_s"]-v["control_requested_s"], 1e-9)
assert v["control_unevaluated_s"] == 0
lo, hi = v["event_bracket_lower_seconds"], v["event_bracket_upper_seconds"]
assert 0 <= lo <= hi and hi-lo <= 1e-6
check("bracket_width", hi-lo-v["event_bracket_width_seconds"], 1e-12)
root_tol = max(1e-12, 1e-12*v["start_ice"])
assert v["event_bracket_lower_solid_kg_m2"] > 0
assert 0 <= v["event_bracket_upper_solid_kg_m2"] <= root_tol
errors = []
for suffix in ("ice_kg_m2", "liquid_kg_m2", "cold_content_j_m2", "complete_energy_j_m2", "unallocated_energy_j_m2"):
    a, b = v["lte_coarse_"+suffix], v["lte_fine_"+suffix]
    absolute = 1e-9 if suffix.endswith("kg_m2") else 1e-6
    errors.append(abs(a-b)/(absolute+1e-8*max(abs(a),abs(b))))
assert max(errors) <= 1
check("lte_report", max(errors)-v["maximum_scaled_error"], 1e-12)
print(json.dumps({"status": "PASS", "residuals": residuals}, sort_keys=True))
