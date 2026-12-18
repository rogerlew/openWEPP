#!/usr/bin/env python3
"""Independent arithmetic check for the analytic Plant wire fixture.

This reads the immutable fixture only.  It is not an NG40 trajectory or a
production validator.
"""
import hashlib
import json
from pathlib import Path


fixture = Path(__file__).parents[1] / "hydraulic-positive-fixture" / "plant-export.json"
value = json.loads(fixture.read_text())


def total(state, field):
    return state["litter"][field] + sum(layer[field] for layer in state["soil"])


initial, final = value["initial_state"], value["final_state"]
authoritative = value["authoritative"]
daily = value["phase_continuation"]["daily"]
stores = {
    name: (total(initial, field), total(final, field))
    for name, field in (("M", "total_water_kg_m2"), ("W", "liquid_kg_m2"),
                        ("I", "ice_kg_m2"), ("H", "enthalpy_j_m2"))
}
drainage = []
plant_edges = []
for clock_ordinal, wire in enumerate(value["cold_snow"]["clocks"]):
    clock = wire.get("phase", wire.get("cold", {}))
    if clock.get("litter_drainage") is not None:
        drainage.append((clock_ordinal, clock["litter_drainage"]))
for receipt in value["diagnostics"]["hourly"]:
    for edge in receipt["edges"]:
        if edge.get("sink") == "Plant":
            plant_edges.append((receipt["hour_ordinal"], edge))

m0, m1 = stores["M"]
w0, w1 = stores["W"]
i0, i1 = stores["I"]
h0, h1 = stores["H"]
drain_m = daily["drainage_kg_m2"]
drain_h = daily["drainage_enthalpy_j_m2"]
egress_m = authoritative["external_egress_mass_kg_m2"]
egress_h = authoritative["external_egress_energy_j_m2"]
closure = {
    "mass_kg_m2": m1 - m0 + egress_m - drain_m,
    "liquid_kg_m2": w1 - w0 - drain_m + egress_m,
    "ice_kg_m2": i1 - i0,
    "energy_j_m2": h1 - h0 - drain_h + egress_h,
}
scales = {
    "mass_scale_kg_m2": egress_m + abs(m0) + abs(m1) + drain_m,
    "liquid_scale_kg_m2": egress_m + abs(w0) + abs(w1) + drain_m,
    "ice_scale_kg_m2": abs(i0) + abs(i1),
    "energy_scale_j_m2": egress_h + abs(h0) + abs(h1) + drain_h,
}
assert len(drainage) == 1 and drainage[0][1] == {
    "receiver_id": "litter", "mass_kg_m2": 0.5, "enthalpy_j_m2": 166800.0
}
assert len(plant_edges) == 1
hour, edge = plant_edges[0]
assert hour == 23 and edge["mass_kg_m2"] == egress_m and edge["enthalpy_j_m2"] == egress_h
assert edge["donor_debit_mass_kg_m2"] == egress_m and edge["donor_debit_enthalpy_j_m2"] == egress_h
assert edge["receiver_credit_mass_kg_m2"] is None and edge["receiver_credit_enthalpy_j_m2"] is None
assert authoritative["plant_export_mass_debit_kg_m2"] == egress_m
assert authoritative["plant_export_energy_debit_j_m2"] == egress_h
assert authoritative["plant_export_mass_credit_kg_m2"] == 0.0
assert authoritative["plant_export_energy_credit_j_m2"] == 0.0
assert all(value["residuals"][key] == result for key, result in closure.items())
assert all(value["residuals"][key] == result for key, result in scales.items())
print(json.dumps({
    "classification": "analytic wire conservation only; not NG40 trajectory",
    "fixture_sha256": hashlib.sha256(fixture.read_bytes()).hexdigest(),
    "stores": stores,
    "single_litter_drainage": drainage,
    "single_plant_edge": {"hour_ordinal": hour, "edge": edge},
    "closure": closure,
    "scales": scales,
    "plant_authoritative": {key: authoritative[key] for key in sorted(authoritative) if key.startswith("plant_export_")},
}, sort_keys=True))
