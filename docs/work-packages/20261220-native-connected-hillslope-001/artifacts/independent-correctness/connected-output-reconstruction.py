#!/usr/bin/env python3
"""Independent reconstruction of the frozen two-lane connected V4 outputs.

Reads only public pair/lane JSON, immutable execution manifests, and the
previously frozen isolated-lower control.  It does not execute the simulator.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import struct
from pathlib import Path
from typing import Any


PACKAGE = Path(__file__).resolve().parents[2]
CONNECTED = PACKAGE / "artifacts/connected-cli-01"
ISOLATED = PACKAGE / "artifacts/isolated-lower-control-01"
PAIR_REL = "native-days/2026122001/connected-pair/day-{day}.json"
LANE_AREAS = (100.0, 250.0)
ABS = (1e-9, 1e-9, 1e-9, 1e-6)
AUTH_FIELDS = (
    ("liquid_in_kg_m2", "vapor_liquid_mass_in_kg_m2"),
    ("liquid_out_kg_m2", "vapor_liquid_mass_out_kg_m2"),
    ("ice_in_kg_m2", "vapor_ice_mass_in_kg_m2"),
    ("ice_out_kg_m2", "vapor_ice_mass_out_kg_m2"),
    ("rain_mass_in_kg_m2", "rain_mass_in_kg_m2"),
    ("drain_mass_out_kg_m2", "floor_drain_mass_out_kg_m2"),
    ("liquid_energy_in_j_m2", "liquid_energy_in_j_m2"),
    ("liquid_energy_out_j_m2", "liquid_energy_out_j_m2"),
    ("ice_energy_in_j_m2", "ice_energy_in_j_m2"),
    ("ice_energy_out_j_m2", "ice_energy_out_j_m2"),
    ("rain_energy_in_j_m2", "rain_energy_in_j_m2"),
    ("drain_energy_out_j_m2", "floor_drain_energy_out_j_m2"),
    ("q_sw_j_m2", "q_sw_j_m2"),
    ("q_lw_j_m2", "q_lw_j_m2"),
    ("sensible_j_m2", "sensible_j_m2"),
)
SINKS = ("BottomPercolation", "TileDrain", "Lateral", "TopSaturation", "Plant")


def bits(x: float) -> int:
    return struct.unpack(">Q", struct.pack(">d", float(x)))[0]


def same(a: float, b: float) -> bool:
    return bits(a) == bits(b)


def ordered(values: list[float]) -> float:
    out = 0.0
    for value in values:
        out += value
    return out


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def exact_json(a: Any, b: Any) -> bool:
    if isinstance(a, float) or isinstance(b, float):
        return isinstance(a, (int, float)) and isinstance(b, (int, float)) and same(a, b)
    if type(a) is not type(b):
        return False
    if isinstance(a, dict):
        return a.keys() == b.keys() and all(exact_json(a[k], b[k]) for k in a)
    if isinstance(a, list):
        return len(a) == len(b) and all(exact_json(x, y) for x, y in zip(a, b))
    return a == b


def state_totals(state: dict[str, Any]) -> list[float]:
    litter, soil = state["litter"], state["soil"]
    fields = ("total_water_kg_m2", "liquid_kg_m2", "ice_kg_m2", "enthalpy_j_m2")
    return [litter[f] + ordered([layer[f] for layer in soil]) for f in fields]


def component(mass: float, energy: float, area: float) -> dict[str, float]:
    return {
        "mass_kg_m2": mass,
        "enthalpy_j_m2": energy,
        "absolute_mass_kg": mass * area,
        "absolute_enthalpy_j": energy * area,
    }


def audit_lane(
    body: dict[str, Any], area: float, runon: list[tuple[float, float]], label: str
) -> tuple[dict[str, Any], dict[str, Any]]:
    if body["schema"] != "openwepp.native-connected-lane" or body["version"] != 1:
        raise AssertionError(f"{label}: lane schema")
    if not same(body["binding"]["area_m2"], area):
        raise AssertionError(f"{label}: lane area")
    hours = body["diagnostics"]["hourly"]
    parts = body["diagnostics"]["wb14_partitions"]
    receipts = body["rain_receipts"]
    requests = body["requests"]
    if not all(len(x) == 24 for x in (hours, parts, receipts, requests)) or len(runon) != 24:
        raise AssertionError(f"{label}: hourly cardinality")

    auth = {key: 0.0 for _, key in AUTH_FIELDS}
    edge = {key: 0.0 for key in (
        "external_ingress_mass_kg_m2", "external_ingress_energy_j_m2",
        "external_egress_mass_kg_m2", "external_egress_energy_j_m2",
        "internal_debit_mass_kg_m2", "internal_debit_energy_j_m2",
        "internal_credit_mass_kg_m2", "internal_credit_energy_j_m2",
    )}
    sinks = {sink: [0.0, 0.0] for sink in SINKS}
    scale = [0.0, 0.0, 0.0, 0.0]
    melt = freeze = top_q = internal_q = snow_q = vapor_in = vapor_out = 0.0
    checks = {"rain": True, "edges": True, "wb14": True}
    ingress_by_hour: list[tuple[float, float]] = []

    for index, (hour, part, rain, request, incoming) in enumerate(zip(hours, parts, receipts, requests, runon)):
        ledger = hour["ledger"]
        if hour["hour_ordinal"] != index or part["hour_ordinal"] != index:
            raise AssertionError(f"{label}: hour ordinal {index}")
        if hour["interval_id"] != request["interval_id"] or rain["interval_id"] != request["interval_id"]:
            raise AssertionError(f"{label}: interval {index}")
        checks["rain"] &= same(ledger["rain_mass_in_kg_m2"], rain["mass_kg_m2"])
        checks["rain"] &= same(ledger["rain_energy_in_j_m2"], rain["enthalpy_j_m2"])
        checks["rain"] &= same(rain["mass_kg_m2"], rain["rain_rate_kg_m2_s"] * 3600.0)
        for ledger_key, auth_key in AUTH_FIELDS:
            auth[auth_key] += ledger[ledger_key]
        vapor_in += ledger["vapor_energy_in_j_m2"]
        vapor_out += ledger["vapor_energy_out_j_m2"]

        scale[0] += ordered([abs(ledger[k]) for k in (
            "liquid_in_kg_m2", "liquid_out_kg_m2", "ice_in_kg_m2", "ice_out_kg_m2",
            "rain_mass_in_kg_m2", "drain_mass_out_kg_m2")])
        scale[1] += ordered([abs(ledger[k]) for k in (
            "liquid_in_kg_m2", "liquid_out_kg_m2", "rain_mass_in_kg_m2", "drain_mass_out_kg_m2")])
        scale[2] += abs(ledger["ice_in_kg_m2"]) + abs(ledger["ice_out_kg_m2"])
        hour_energy_scale = ordered([abs(ledger[k]) for k in (
            "q_sw_j_m2", "q_lw_j_m2", "sensible_j_m2", "liquid_energy_in_j_m2",
            "liquid_energy_out_j_m2", "ice_energy_in_j_m2", "ice_energy_out_j_m2",
            "rain_energy_in_j_m2", "drain_energy_out_j_m2")])
        hour_energy_scale += abs(hour["top_litter_debit_j_m2"])
        hour_energy_scale += abs(hour["top_soil_credit_j_m2"])
        hour_energy_scale += ordered([abs(x) for x in hour["internal_owner_debits_j_m2"]])
        hour_energy_scale += ordered([abs(x) for x in hour["internal_receiver_credits_j_m2"]])
        hour_energy_scale += abs(hour["snow_contact_out_j_m2"])
        scale[3] += hour_energy_scale
        top_q += hour["top_litter_debit_j_m2"] + hour["top_soil_credit_j_m2"]
        internal_q += ordered(hour["internal_owner_debits_j_m2"]) + ordered(hour["internal_receiver_credits_j_m2"])
        snow_q += hour["snow_contact_out_j_m2"]
        melt += ledger["litter_melt_kg_m2"] + ordered(hour["soil_melt_kg_m2"]) + ordered(hour["transport_soil_melt_kg_m2"])
        freeze += ledger["litter_freeze_kg_m2"] + ordered(hour["soil_freeze_kg_m2"]) + ordered(hour["transport_soil_freeze_kg_m2"])

        ingress = [0.0, 0.0]
        for e in hour["edges"]:
            mass, energy = e["mass_kg_m2"], e["enthalpy_j_m2"]
            if not (math.isfinite(mass) and math.isfinite(energy) and mass >= 0.0):
                raise AssertionError(f"{label}: edge finite {index}")
            if e["kind"] == "external_ingress":
                checks["edges"] &= e["donor_debit_mass_kg_m2"] is None and e["donor_debit_enthalpy_j_m2"] is None
                checks["edges"] &= same(mass, e["receiver_credit_mass_kg_m2"]) and same(energy, e["receiver_credit_enthalpy_j_m2"])
                edge["external_ingress_mass_kg_m2"] += mass; edge["external_ingress_energy_j_m2"] += energy
                ingress[0] += mass; ingress[1] += energy
                scale[0] += abs(mass); scale[1] += abs(mass); scale[3] += abs(energy)
            elif e["kind"] == "external_egress":
                checks["edges"] &= same(mass, e["donor_debit_mass_kg_m2"]) and same(energy, e["donor_debit_enthalpy_j_m2"])
                checks["edges"] &= e["receiver_credit_mass_kg_m2"] is None and e["receiver_credit_enthalpy_j_m2"] is None
                checks["edges"] &= e["donor_lineage"] == f"soil-layer:{e['donor_layer']}" and e["receiver_lineage"] == f"native-hydraulic-{e['sink']}"
                edge["external_egress_mass_kg_m2"] += mass; edge["external_egress_energy_j_m2"] += energy
                sinks[e["sink"]][0] += mass; sinks[e["sink"]][1] += energy
                scale[0] += abs(mass); scale[1] += abs(mass); scale[3] += abs(energy)
            elif e["kind"] == "internal":
                checks["edges"] &= all(same(mass, e[k]) for k in ("donor_debit_mass_kg_m2", "receiver_credit_mass_kg_m2"))
                checks["edges"] &= all(same(energy, e[k]) for k in ("donor_debit_enthalpy_j_m2", "receiver_credit_enthalpy_j_m2"))
                for prefix in ("debit", "credit"):
                    edge[f"internal_{prefix}_mass_kg_m2"] += mass; edge[f"internal_{prefix}_energy_j_m2"] += energy
                scale[0] += abs(mass) + abs(mass); scale[1] += abs(mass) + abs(mass); scale[3] += abs(energy) + abs(energy)
            else:
                raise AssertionError(f"{label}: edge kind")
        ingress_by_hour.append((ingress[0], ingress[1]))
        checks["wb14"] &= same(part["ingress_kg_m2"], ingress[0]) and same(part["ingress_j_m2"], ingress[1])
        for suffix, absolute, runon_value in (("kg_m2", 1e-9, incoming[0]), ("j_m2", 1e-6, incoming[1])):
            p_in, p_i, p_r, p_q = (part[f"ingress_{suffix}"], part[f"infiltration_{suffix}"], part[f"retention_{suffix}"], part[f"runoff_{suffix}"])
            drain = ledger["drain_mass_out_kg_m2" if suffix == "kg_m2" else "drain_energy_out_j_m2"]
            checks["wb14"] &= abs(p_in - p_i - p_r) <= absolute + 1e-8 * (abs(p_in) + abs(p_i) + abs(p_r))
            checks["wb14"] &= abs(drain + runon_value - p_in - p_q) <= absolute + 1e-8 * (abs(drain) + abs(runon_value) + abs(p_in) + abs(p_q))

    auth.update(edge)
    auth.update({
        "plant_export_mass_debit_kg_m2": sinks["Plant"][0],
        "plant_export_mass_credit_kg_m2": sinks["Plant"][0],
        "plant_export_energy_debit_j_m2": sinks["Plant"][1],
        "plant_export_energy_credit_j_m2": sinks["Plant"][1],
        "material_product_enthalpy_out_j_m2": body["material"]["days"][-1]["flat_receiver"]["enthalpy_j_m2"],
    })
    checks["authoritative"] = all(k in body["authoritative"] and same(v, body["authoritative"][k]) for k, v in auth.items())
    checks["diagnostics"] = all((
        same(melt, body["diagnostics"]["gross_melt_kg_m2"]),
        same(freeze, body["diagnostics"]["gross_freeze_kg_m2"]),
        same(vapor_in, body["diagnostics"]["vapor_energy_in_j_m2"]),
        same(vapor_out, body["diagnostics"]["vapor_energy_out_j_m2"]),
    ))
    initial, final = state_totals(body["initial_state"]), state_totals(body["final_state"])
    q_flat = auth["material_product_enthalpy_out_j_m2"]
    residual = [
        final[0]-initial[0]-auth["vapor_liquid_mass_in_kg_m2"]-auth["rain_mass_in_kg_m2"]-auth["vapor_ice_mass_in_kg_m2"]+auth["vapor_liquid_mass_out_kg_m2"]+auth["vapor_ice_mass_out_kg_m2"]+auth["floor_drain_mass_out_kg_m2"]-edge["external_ingress_mass_kg_m2"]+edge["external_egress_mass_kg_m2"]+edge["internal_debit_mass_kg_m2"]-edge["internal_credit_mass_kg_m2"],
        final[1]-initial[1]-auth["vapor_liquid_mass_in_kg_m2"]-auth["rain_mass_in_kg_m2"]+auth["vapor_liquid_mass_out_kg_m2"]+auth["floor_drain_mass_out_kg_m2"]-edge["external_ingress_mass_kg_m2"]+edge["external_egress_mass_kg_m2"]+edge["internal_debit_mass_kg_m2"]-edge["internal_credit_mass_kg_m2"]-melt+freeze,
        final[2]-initial[2]-auth["vapor_ice_mass_in_kg_m2"]+auth["vapor_ice_mass_out_kg_m2"]+melt-freeze,
        final[3]-initial[3]-auth["q_sw_j_m2"]-auth["q_lw_j_m2"]+auth["sensible_j_m2"]-auth["liquid_energy_in_j_m2"]-auth["rain_energy_in_j_m2"]+auth["liquid_energy_out_j_m2"]-auth["ice_energy_in_j_m2"]+auth["ice_energy_out_j_m2"]+auth["floor_drain_energy_out_j_m2"]+top_q+internal_q+snow_q-edge["external_ingress_energy_j_m2"]+edge["external_egress_energy_j_m2"]+edge["internal_debit_energy_j_m2"]-edge["internal_credit_energy_j_m2"]+q_flat,
    ]
    scale[0] += abs(initial[0]) + abs(final[0])
    scale[1] += abs(initial[1]) + abs(final[1]) + abs(melt) + abs(freeze)
    scale[2] += abs(initial[2]) + abs(final[2]) + abs(melt) + abs(freeze)
    endpoint = abs(body["initial_state"]["litter"]["enthalpy_j_m2"])
    endpoint += ordered([abs(x["enthalpy_j_m2"]) for x in body["initial_state"]["soil"]])
    endpoint += abs(body["final_state"]["litter"]["enthalpy_j_m2"])
    endpoint += ordered([abs(x["enthalpy_j_m2"]) for x in body["final_state"]["soil"]])
    endpoint += 0.0; endpoint += abs(q_flat); scale[3] += endpoint
    names = ("mass", "liquid", "ice", "energy")
    checks["residual"] = all(same(residual[i], body["residuals"][f"{name}_{'j_m2' if name == 'energy' else 'kg_m2'}"]) for i, name in enumerate(names))
    checks["scale"] = all(same(scale[i], body["residuals"][f"{name}_scale_{'j_m2' if name == 'energy' else 'kg_m2'}"]) for i, name in enumerate(names))
    checks["closure"] = all(abs(residual[i]) <= ABS[i] + 1e-8 * scale[i] for i in range(4))
    if not all(checks.values()):
        raise AssertionError(f"{label}: {checks}")
    return ({
        "checks": checks,
        "initial_absolute": {"water_kg": initial[0]*area, "enthalpy_j": initial[3]*area},
        "final_absolute": {"water_kg": final[0]*area, "enthalpy_j": final[3]*area},
        "absolute_residual": {name: residual[i]*area for i, name in enumerate(names)},
        "absolute_bound": {name: area*(ABS[i]+1e-8*scale[i]) for i, name in enumerate(names)},
        "rain": component(auth["rain_mass_in_kg_m2"], auth["rain_energy_in_j_m2"], area),
        "terminal_exports": {sink: component(*values, area) for sink, values in sinks.items()},
        "wb14_runoff": component(ordered([p["runoff_kg_m2"] for p in parts]), ordered([p["runoff_j_m2"] for p in parts]), area),
        "runon": component(ordered([x[0] for x in runon]), ordered([x[1] for x in runon]), area),
        "next_day_seed": body["next_day_seed"],
    }, {"body": body, "residual": residual, "scale": scale, "sinks": sinks, "auth": auth})


def audit_pair(path: Path) -> tuple[dict[str, Any], list[dict[str, Any]]]:
    pair = json.loads(path.read_text())
    if pair["schema"] != "openwepp-native-connected-day-pair-v1" or pair["version"] != 1:
        raise AssertionError(f"{path}: pair schema")
    ratio = LANE_AREAS[0] / LANE_AREAS[1]
    if not same(pair["receiver_area_ratio"], ratio) or len(pair["transfers"]) != 24 or len(pair["lane_bodies"]) != 2:
        raise AssertionError(f"{path}: pair cardinality/ratio")
    for lane, (meta, body, area) in enumerate(zip(pair["lanes"], pair["lane_bodies"], LANE_AREAS)):
        if meta["lane_id"] != lane or not same(meta["area_m2"], area):
            raise AssertionError(f"{path}: lane metadata")
        for key in ("source_id", "provider_id", "tile_id", "area_id"):
            if meta[key] != body["binding"][key] or body["identity"][key] != meta[key]:
                raise AssertionError(f"{path}: lane binding {lane} {key}")
    upper = pair["lane_bodies"][0]
    donor_by_hour = []
    receiver_by_hour = []
    transfer_checks = True
    for index, transfer in enumerate(pair["transfers"]):
        uhour = upper["diagnostics"]["hourly"][index]
        upart = upper["diagnostics"]["wb14_partitions"][index]
        source = {
            "wb14_runoff": (upart["runoff_kg_m2"], upart["runoff_j_m2"]),
            "top_saturation": (
                ordered([e["mass_kg_m2"] for e in uhour["edges"] if e.get("sink") == "TopSaturation"]),
                ordered([e["enthalpy_j_m2"] for e in uhour["edges"] if e.get("sink") == "TopSaturation"]),
            ),
            "lateral": (
                ordered([e["mass_kg_m2"] for e in uhour["edges"] if e.get("sink") == "Lateral"]),
                ordered([e["enthalpy_j_m2"] for e in uhour["edges"] if e.get("sink") == "Lateral"]),
            ),
        }
        if transfer["hour_ordinal"] != index:
            transfer_checks = False
        donor_total = [0.0, 0.0]; receiver_total = [0.0, 0.0]
        for name, actual in source.items():
            declared = transfer[name]
            transfer_checks &= same(declared["mass_kg_m2_donor"], actual[0]) and same(declared["enthalpy_j_m2_donor"], actual[1])
            transfer_checks &= same(declared["mass_kg_m2_receiver"], actual[0]*ratio) and same(declared["enthalpy_j_m2_receiver"], actual[1]*ratio)
            donor_total[0] += actual[0]; donor_total[1] += actual[1]
            receiver_total[0] += declared["mass_kg_m2_receiver"]; receiver_total[1] += declared["enthalpy_j_m2_receiver"]
        donor_by_hour.append(tuple(donor_total)); receiver_by_hour.append(tuple(receiver_total))
    if not transfer_checks:
        raise AssertionError(f"{path}: component transfer custody")
    upper_audit, upper_raw = audit_lane(pair["lane_bodies"][0], LANE_AREAS[0], [(0.0, 0.0)]*24, f"{path}:upper")
    lower_audit, lower_raw = audit_lane(pair["lane_bodies"][1], LANE_AREAS[1], receiver_by_hour, f"{path}:lower")
    donor_abs = component(ordered([x[0] for x in donor_by_hour]), ordered([x[1] for x in donor_by_hour]), LANE_AREAS[0])
    receiver_abs = component(ordered([x[0] for x in receiver_by_hour]), ordered([x[1] for x in receiver_by_hour]), LANE_AREAS[1])
    absolute_delta = {
        "mass_kg": receiver_abs["absolute_mass_kg"] - donor_abs["absolute_mass_kg"],
        "enthalpy_j": receiver_abs["absolute_enthalpy_j"] - donor_abs["absolute_enthalpy_j"],
    }
    absolute_join = (
        abs(absolute_delta["mass_kg"]) <= 1e-9 + 1e-8 * (abs(donor_abs["absolute_mass_kg"]) + abs(receiver_abs["absolute_mass_kg"]))
        and abs(absolute_delta["enthalpy_j"]) <= 1e-6 + 1e-8 * (abs(donor_abs["absolute_enthalpy_j"]) + abs(receiver_abs["absolute_enthalpy_j"]))
    )
    if not absolute_join:
        raise AssertionError(f"{path}: absolute donor receiver join")
    hill_residual = {name: upper_audit["absolute_residual"][name] + lower_audit["absolute_residual"][name] for name in ("mass", "liquid", "ice", "energy")}
    hill_bound = {name: upper_audit["absolute_bound"][name] + lower_audit["absolute_bound"][name] for name in hill_residual}
    return ({
        "path": str(path), "sha256": sha256(path), "identity": pair["identity"],
        "checks": {"bindings": True, "component_hour_ratio": transfer_checks, "absolute_donor_receiver_join": absolute_join},
        "donor_transfer": donor_abs, "receiver_transfer": receiver_abs, "receiver_minus_donor_absolute": absolute_delta,
        "lanes": [upper_audit, lower_audit],
        "hillslope_absolute_residual": hill_residual,
        "hillslope_conservative_bound": hill_bound,
        "hillslope_closure": all(abs(hill_residual[k]) <= hill_bound[k] for k in hill_residual),
    }, [upper_raw, lower_raw])


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    execution = json.loads((CONNECTED / "result.json").read_text())
    build_path = Path(execution["build_record"])
    build = json.loads(build_path.read_text())
    manifest_path = CONNECTED / "output/openwepp_hillslope_run_manifest.json"
    manifest = json.loads(manifest_path.read_text())
    pairs, raws = [], []
    hashes_ok = execution["exit"] == 0 and execution["binary_sha256_after"] == build["binaries"]["openwepp-cli-hill"]["sha256"]
    hashes_ok &= execution["build_record_sha256"] == sha256(build_path) and build["source_stable"] is True
    for day in (1, 2):
        path = CONNECTED / PAIR_REL.format(day=day)
        relative = PAIR_REL.format(day=day)
        hashes_ok &= execution["public_output_sha256"][relative] == sha256(path)
        hashes_ok &= manifest["output_checksums"][str(path)] == sha256(path)
        pair, raw = audit_pair(path); pairs.append(pair); raws.append(raw)
    if not hashes_ok:
        raise AssertionError("execution/source/output hash custody")

    handoff = []
    for lane in range(2):
        first, second = raws[0][lane]["body"], raws[1][lane]["body"]
        checks = {
            "state": exact_json(first["final_state"], second["initial_state"]),
            "parameters": exact_json(first["parameters_after"], second["parameters_before"]),
            "biology": exact_json(first["next_day_seed"]["state"], second["vegetation"]["prior"]),
            "stress": same(first["next_day_seed"]["water_stress"], second["vegetation"]["prior_water_stress"]),
            "date": first["next_day_seed"]["next_date"] == second["identity"]["utc_date"],
        }
        if not all(checks.values()): raise AssertionError(f"lane {lane} handoff {checks}")
        handoff.append(checks)

    isolated_final = []
    response = []
    control_identity = []
    for day in (1, 2):
        isolated_body = json.loads((ISOLATED / f"native-days/2026122001/lane-000/day-{day}.json").read_text())
        connected_body = raws[day-1][1]["body"]
        upper_control = json.loads((PACKAGE / f"artifacts/wet-upper-correction-02/native-days/2026122001/lane-000/day-{day}.json").read_text())
        upper_body = raws[day-1][0]["body"]
        isolated_water = state_totals(isolated_body["final_state"])[0]
        connected_water = state_totals(connected_body["final_state"])[0]
        delta = connected_water - isolated_water
        isolated_final.append(isolated_water)
        response.append({"day": day, "connected_minus_isolated_final_water_kg_m2": delta, "exceeds_1e_6_kg_m2": abs(delta) > 1e-6})
        control_identity.append({
            "day": day,
            "upper_physics_matches_frozen_control": all(exact_json(upper_body[key], upper_control[key]) for key in ("initial_state", "final_state", "authoritative", "diagnostics", "residuals", "material", "next_day_seed", "vegetation")),
            "lower_local_requests_match_isolated": exact_json(connected_body["requests"], isolated_body["requests"]),
            "lower_local_rain_matches_isolated": exact_json(connected_body["rain_receipts"], isolated_body["rain_receipts"]),
            "lower_parameters_match_isolated": exact_json(connected_body["parameters_before"], isolated_body["parameters_before"]),
            "lower_day1_initial_matches_isolated": day != 1 or exact_json(connected_body["initial_state"], isolated_body["initial_state"]),
        })
    if not all(all(value for key, value in row.items() if key != "day") for row in control_identity):
        raise AssertionError(f"control identity {control_identity}")

    whole_residual = {name: ordered([p["hillslope_absolute_residual"][name] for p in pairs]) for name in ("mass", "liquid", "ice", "energy")}
    whole_bound = {name: ordered([p["hillslope_conservative_bound"][name] for p in pairs]) for name in whole_residual}
    lower_terminal = {}
    for name in (*SINKS, "wb14_runoff"):
        rows = [p["lanes"][1]["terminal_exports"].get(name, p["lanes"][1]["wb14_runoff"]) for p in pairs]
        lower_terminal[name] = {
            "absolute_mass_kg": ordered([r["absolute_mass_kg"] for r in rows]),
            "absolute_enthalpy_j": ordered([r["absolute_enthalpy_j"] for r in rows]),
        }
    hydraulic_names = ("BottomPercolation", "TileDrain", "Lateral", "TopSaturation", "wb14_runoff")
    hydraulic_outlet = {
        "absolute_mass_kg": ordered([lower_terminal[name]["absolute_mass_kg"] for name in hydraulic_names]),
        "absolute_enthalpy_j": ordered([lower_terminal[name]["absolute_enthalpy_j"] for name in hydraulic_names]),
    }
    result = {
        "schema": "openwepp.independent-connected-output-reconstruction.v1",
        "evidence_class": "independent public-operand reconstruction; no simulator execution",
        "source_identity": {"binary_sha256": execution["binary_sha256_after"], "build_record_sha256": execution["build_record_sha256"], "source_patch_sha256": build["source_patch_sha256"], "input_sha256": execution["inputs"], "manifest_sha256": sha256(manifest_path), "hashes_verified": hashes_ok, "wall_seconds": execution["wall_seconds"], "user_cpu_seconds": execution["user_cpu_seconds"]},
        "pairs": pairs, "cross_day_handoff": handoff, "control_identity": control_identity, "lower_response": response,
        "whole_hillslope": {"absolute_residual": whole_residual, "conservative_bound": whole_bound, "closure": all(abs(whole_residual[k]) <= whole_bound[k] for k in whole_residual), "terminal_outlet_lane_exports_derived": lower_terminal, "terminal_hydraulic_outlet_total_derived": hydraulic_outlet, "plant_export_kept_separate": lower_terminal["Plant"]},
        "public_schema_findings": ["The pair publishes no explicit outer terminal-outlet total; this audit can only derive it from the outlet lane body."],
        "limitations": ["Outer component declarations are accepted only after exact joins to upper raw producer operands, one area conversion, and lower aggregate WB14 closure.", "Restart/replay was not evaluated by this output-only audit."],
    }
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()
