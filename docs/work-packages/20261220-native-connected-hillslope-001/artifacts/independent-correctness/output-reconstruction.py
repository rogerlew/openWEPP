#!/usr/bin/env python3
"""Independent V5/V6 native-day conservation reconstruction.

This audit reads only public sink JSON and execution manifests.  It rebuilds
hourly custody, daily authoritative totals, closure residuals/scales, absolute
lane budgets, cross-day continuity, and the three connected-transfer source
components without trusting producer-supplied residual values.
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
CASES = {
    "wet_upper": (PACKAGE / "artifacts/wet-upper-correction-02", 100.0),
    "isolated_lower": (PACKAGE / "artifacts/isolated-lower-control-01", 250.0),
}
ABSOLUTE = {"mass": 1e-9, "liquid": 1e-9, "ice": 1e-9, "energy": 1e-6}
LEDGER_AUTH = (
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


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def bits(value: float) -> str:
    return f"{struct.unpack('>Q', struct.pack('>d', float(value)))[0]:016x}"


def same_bits(left: float, right: float) -> bool:
    return bits(left) == bits(right)


def ordered_sum(values: list[float]) -> float:
    total = 0.0
    for value in values:
        total += value
    return total


def state_totals(state: dict[str, Any]) -> list[float]:
    litter = state["litter"]
    soil = state["soil"]
    return [
        litter["total_water_kg_m2"] + ordered_sum([x["total_water_kg_m2"] for x in soil]),
        litter["liquid_kg_m2"] + ordered_sum([x["liquid_kg_m2"] for x in soil]),
        litter["ice_kg_m2"] + ordered_sum([x["ice_kg_m2"] for x in soil]),
        litter["enthalpy_j_m2"] + ordered_sum([x["enthalpy_j_m2"] for x in soil]),
    ]


def energy_endpoint_scale(state: dict[str, Any]) -> float:
    return abs(state["litter"]["enthalpy_j_m2"]) + ordered_sum(
        [abs(x["enthalpy_j_m2"]) for x in state["soil"]]
    )


def json_bits_equal(left: Any, right: Any) -> bool:
    if isinstance(left, float) or isinstance(right, float):
        return isinstance(left, (int, float)) and isinstance(right, (int, float)) and same_bits(left, right)
    if type(left) is not type(right):
        return False
    if isinstance(left, dict):
        return left.keys() == right.keys() and all(json_bits_equal(left[k], right[k]) for k in left)
    if isinstance(left, list):
        return len(left) == len(right) and all(json_bits_equal(a, b) for a, b in zip(left, right))
    return left == right


def finite_number(value: Any, label: str) -> float:
    if not isinstance(value, (int, float)) or not math.isfinite(value):
        raise AssertionError(f"{label}: expected finite number")
    return float(value)


def component_record(mass: float, energy: float, area: float) -> dict[str, float]:
    return {
        "mass_kg_m2": mass,
        "enthalpy_j_m2": energy,
        "absolute_mass_kg": mass * area,
        "absolute_enthalpy_j": energy * area,
    }


def absolute_authoritative(auth: dict[str, float], area: float) -> dict[str, float]:
    """Area-scale every public authoritative areal operand without regrouping it."""
    return {
        key.replace("_kg_m2", "_kg").replace("_j_m2", "_j"): value * area
        for key, value in auth.items()
    }


def audit_day(path: Path, expected_area: float) -> tuple[dict[str, Any], dict[str, Any]]:
    value = json.loads(path.read_text())
    if value["schema"] != "openwepp.native-daily-sink" or value["version"] != 6:
        raise AssertionError(f"{path}: expected native V6 sink")
    area = finite_number(value["binding"]["area_m2"], "area")
    if not same_bits(area, expected_area):
        raise AssertionError(f"{path}: unexpected area {area}")
    hours = value["diagnostics"]["hourly"]
    partitions = value["diagnostics"]["wb14_partitions"]
    receipts = value["rain_receipts"]
    requests = value["requests"]
    if not (len(hours) == len(partitions) == len(receipts) == len(requests) == 24):
        raise AssertionError(f"{path}: hourly cardinality")

    auth = {key: 0.0 for _, key in LEDGER_AUTH}
    edge_totals = {
        "external_ingress_mass_kg_m2": 0.0,
        "external_ingress_energy_j_m2": 0.0,
        "external_egress_mass_kg_m2": 0.0,
        "external_egress_energy_j_m2": 0.0,
        "internal_debit_mass_kg_m2": 0.0,
        "internal_debit_energy_j_m2": 0.0,
        "internal_credit_mass_kg_m2": 0.0,
        "internal_credit_energy_j_m2": 0.0,
    }
    sink_totals = {sink: [0.0, 0.0] for sink in SINKS}
    transfer_by_hour: list[dict[str, Any]] = []
    positive_rain_by_hour: list[dict[str, Any]] = []
    scale = [0.0, 0.0, 0.0, 0.0]
    melt = freeze = vapor_in = vapor_out = top_conductive = internal_conductive = snow_contact = 0.0
    rain_exact = True
    edge_exact = True
    wb_closed = True

    for index, (hour, partition, receipt, request) in enumerate(zip(hours, partitions, receipts, requests)):
        ledger = hour["ledger"]
        if hour["hour_ordinal"] != index or partition["hour_ordinal"] != index:
            raise AssertionError(f"{path}: hour ordinal {index}")
        if hour["interval_id"] != request["interval_id"] or receipt["interval_id"] != request["interval_id"]:
            raise AssertionError(f"{path}: interval join {index}")
        if hour["receipt_id"] != receipt["receipt_id"]:
            raise AssertionError(f"{path}: receipt join {index}")
        rain_exact &= same_bits(ledger["rain_mass_in_kg_m2"], receipt["mass_kg_m2"])
        rain_exact &= same_bits(ledger["rain_energy_in_j_m2"], receipt["enthalpy_j_m2"])
        rain_exact &= same_bits(receipt["mass_kg_m2"], receipt["rain_rate_kg_m2_s"] * 3600.0)
        if receipt["mass_kg_m2"] > 0.0:
            positive_rain_by_hour.append({
                "hour_ordinal": index,
                "interval_id": hour["interval_id"],
                "rain_rate_kg_m2_s": receipt["rain_rate_kg_m2_s"],
                "mass_kg_m2": receipt["mass_kg_m2"],
                "enthalpy_j_m2": receipt["enthalpy_j_m2"],
                "absolute_mass_kg": receipt["mass_kg_m2"] * area,
                "absolute_enthalpy_j": receipt["enthalpy_j_m2"] * area,
            })

        for ledger_key, auth_key in LEDGER_AUTH:
            auth[auth_key] += ledger[ledger_key]
        vapor_in += ledger["vapor_energy_in_j_m2"]
        vapor_out += ledger["vapor_energy_out_j_m2"]
        if abs(ledger["vapor_energy_in_j_m2"] - ledger["liquid_energy_in_j_m2"] - ledger["ice_energy_in_j_m2"]) > 1e-6:
            raise AssertionError(f"{path}: vapor-in energy split {index}")
        if abs(ledger["vapor_energy_out_j_m2"] - ledger["liquid_energy_out_j_m2"] - ledger["ice_energy_out_j_m2"]) > 1e-6:
            raise AssertionError(f"{path}: vapor-out energy split {index}")

        scale[0] += ordered_sum([abs(ledger[k]) for k in (
            "liquid_in_kg_m2", "liquid_out_kg_m2", "ice_in_kg_m2", "ice_out_kg_m2",
            "rain_mass_in_kg_m2", "drain_mass_out_kg_m2")])
        scale[1] += ordered_sum([abs(ledger[k]) for k in (
            "liquid_in_kg_m2", "liquid_out_kg_m2", "rain_mass_in_kg_m2", "drain_mass_out_kg_m2")])
        scale[2] += abs(ledger["ice_in_kg_m2"]) + abs(ledger["ice_out_kg_m2"])
        owner_faces = ordered_sum(hour["internal_owner_debits_j_m2"])
        receiver_faces = ordered_sum(hour["internal_receiver_credits_j_m2"])
        top_conductive += hour["top_litter_debit_j_m2"] + hour["top_soil_credit_j_m2"]
        internal_conductive += owner_faces + receiver_faces
        snow_contact += hour["snow_contact_out_j_m2"]
        # Preserve the reader/sink's one ordered hourly energy-scale RHS.  Do not
        # regroup this sum: its bit pattern is part of the public receipt.
        hour_energy_scale = ordered_sum([abs(ledger[k]) for k in (
            "q_sw_j_m2", "q_lw_j_m2", "sensible_j_m2", "liquid_energy_in_j_m2",
            "liquid_energy_out_j_m2", "ice_energy_in_j_m2", "ice_energy_out_j_m2",
            "rain_energy_in_j_m2", "drain_energy_out_j_m2")])
        hour_energy_scale += abs(hour["top_litter_debit_j_m2"])
        hour_energy_scale += abs(hour["top_soil_credit_j_m2"])
        hour_energy_scale += ordered_sum([abs(x) for x in hour["internal_owner_debits_j_m2"]])
        hour_energy_scale += ordered_sum([abs(x) for x in hour["internal_receiver_credits_j_m2"]])
        hour_energy_scale += abs(hour["snow_contact_out_j_m2"])
        scale[3] += hour_energy_scale

        hour_sink = {sink: [0.0, 0.0] for sink in ("Lateral", "TopSaturation")}
        hour_ingress = [0.0, 0.0]
        for edge in hour["edges"]:
            mass = finite_number(edge["mass_kg_m2"], "edge mass")
            energy = finite_number(edge["enthalpy_j_m2"], "edge energy")
            kind = edge["kind"]
            if kind == "external_ingress":
                edge_exact &= edge["donor_debit_mass_kg_m2"] is None and edge["donor_debit_enthalpy_j_m2"] is None
                edge_exact &= same_bits(mass, edge["receiver_credit_mass_kg_m2"])
                edge_exact &= same_bits(energy, edge["receiver_credit_enthalpy_j_m2"])
                edge_totals["external_ingress_mass_kg_m2"] += mass
                edge_totals["external_ingress_energy_j_m2"] += energy
                hour_ingress[0] += mass
                hour_ingress[1] += energy
                scale[0] += abs(mass); scale[1] += abs(mass); scale[3] += abs(energy)
            elif kind == "external_egress":
                edge_exact &= same_bits(mass, edge["donor_debit_mass_kg_m2"])
                edge_exact &= same_bits(energy, edge["donor_debit_enthalpy_j_m2"])
                edge_exact &= edge["receiver_credit_mass_kg_m2"] is None and edge["receiver_credit_enthalpy_j_m2"] is None
                sink = edge["sink"]
                if sink not in sink_totals:
                    raise AssertionError(f"{path}: unknown sink {sink}")
                edge_exact &= edge["donor_lineage"] == f"soil-layer:{edge['donor_layer']}"
                edge_exact &= edge["receiver_lineage"] == f"native-hydraulic-{sink}"
                edge_totals["external_egress_mass_kg_m2"] += mass
                edge_totals["external_egress_energy_j_m2"] += energy
                sink_totals[sink][0] += mass; sink_totals[sink][1] += energy
                if sink in hour_sink:
                    hour_sink[sink][0] += mass; hour_sink[sink][1] += energy
                scale[0] += abs(mass); scale[1] += abs(mass); scale[3] += abs(energy)
            elif kind == "internal":
                edge_exact &= same_bits(mass, edge["donor_debit_mass_kg_m2"])
                edge_exact &= same_bits(mass, edge["receiver_credit_mass_kg_m2"])
                edge_exact &= same_bits(energy, edge["donor_debit_enthalpy_j_m2"])
                edge_exact &= same_bits(energy, edge["receiver_credit_enthalpy_j_m2"])
                edge_totals["internal_debit_mass_kg_m2"] += mass
                edge_totals["internal_debit_energy_j_m2"] += energy
                edge_totals["internal_credit_mass_kg_m2"] += mass
                edge_totals["internal_credit_energy_j_m2"] += energy
                scale[0] += abs(mass) + abs(mass); scale[1] += abs(mass) + abs(mass)
                scale[3] += abs(energy) + abs(energy)
            else:
                raise AssertionError(f"{path}: unknown edge kind {kind}")

        ingress_m = partition["ingress_kg_m2"]
        ingress_h = partition["ingress_j_m2"]
        runoff_m = partition["runoff_kg_m2"]
        runoff_h = partition["runoff_j_m2"]
        if not same_bits(ingress_m, hour_ingress[0]) or not same_bits(ingress_h, hour_ingress[1]):
            raise AssertionError(f"{path}: WB14 ingress-edge join {index}")
        for drain, ingress, infiltration, retention, runoff, absolute in (
            (ledger["drain_mass_out_kg_m2"], ingress_m, partition["infiltration_kg_m2"], partition["retention_kg_m2"], runoff_m, 1e-9),
            (ledger["drain_energy_out_j_m2"], ingress_h, partition["infiltration_j_m2"], partition["retention_j_m2"], runoff_h, 1e-6),
        ):
            wb_closed &= abs(ingress - infiltration - retention) <= absolute + 1e-8 * (abs(ingress) + abs(infiltration) + abs(retention))
            wb_closed &= abs(drain - ingress - runoff) <= absolute + 1e-8 * (abs(drain) + abs(ingress) + abs(runoff))
        if runoff_m != 0.0 or runoff_h != 0.0 or any(v[0] != 0.0 or v[1] != 0.0 for v in hour_sink.values()):
            transfer_by_hour.append({
                "hour_ordinal": index,
                "interval_id": hour["interval_id"],
                "wb14_runoff": component_record(runoff_m, runoff_h, area),
                "top_saturation": component_record(*hour_sink["TopSaturation"], area),
                "lateral": component_record(*hour_sink["Lateral"], area),
            })
        melt += ledger["litter_melt_kg_m2"] + ordered_sum(hour["soil_melt_kg_m2"]) + ordered_sum(hour["transport_soil_melt_kg_m2"])
        freeze += ledger["litter_freeze_kg_m2"] + ordered_sum(hour["soil_freeze_kg_m2"]) + ordered_sum(hour["transport_soil_freeze_kg_m2"])

    initial = state_totals(value["initial_state"])
    final = state_totals(value["final_state"])
    material_q = value["material"]["days"][-1]["flat_receiver"]["enthalpy_j_m2"]
    for key, amount in edge_totals.items():
        auth[key] = amount
    plant_m, plant_h = sink_totals["Plant"]
    auth.update({
        "plant_export_mass_debit_kg_m2": plant_m,
        "plant_export_mass_credit_kg_m2": plant_m,
        "plant_export_energy_debit_j_m2": plant_h,
        "plant_export_energy_credit_j_m2": plant_h,
        "material_product_enthalpy_out_j_m2": material_q,
    })
    residual = [
        final[0] - initial[0] - auth["vapor_liquid_mass_in_kg_m2"] - auth["rain_mass_in_kg_m2"]
        - auth["vapor_ice_mass_in_kg_m2"] + auth["vapor_liquid_mass_out_kg_m2"]
        + auth["vapor_ice_mass_out_kg_m2"] + auth["floor_drain_mass_out_kg_m2"]
        - auth["external_ingress_mass_kg_m2"] + auth["external_egress_mass_kg_m2"]
        + auth["internal_debit_mass_kg_m2"] - auth["internal_credit_mass_kg_m2"],
        final[1] - initial[1] - auth["vapor_liquid_mass_in_kg_m2"] - auth["rain_mass_in_kg_m2"]
        + auth["vapor_liquid_mass_out_kg_m2"] + auth["floor_drain_mass_out_kg_m2"]
        - auth["external_ingress_mass_kg_m2"] + auth["external_egress_mass_kg_m2"]
        + auth["internal_debit_mass_kg_m2"] - auth["internal_credit_mass_kg_m2"] - melt + freeze,
        final[2] - initial[2] - auth["vapor_ice_mass_in_kg_m2"] + auth["vapor_ice_mass_out_kg_m2"] + melt - freeze,
        final[3] - initial[3] - auth["q_sw_j_m2"] - auth["q_lw_j_m2"] + auth["sensible_j_m2"]
        - auth["liquid_energy_in_j_m2"] - auth["rain_energy_in_j_m2"] + auth["liquid_energy_out_j_m2"]
        - auth["ice_energy_in_j_m2"] + auth["ice_energy_out_j_m2"] + auth["floor_drain_energy_out_j_m2"]
        + top_conductive + internal_conductive + snow_contact - auth["external_ingress_energy_j_m2"]
        + auth["external_egress_energy_j_m2"] + auth["internal_debit_energy_j_m2"]
        - auth["internal_credit_energy_j_m2"] + material_q,
    ]
    scale[0] += abs(initial[0]) + abs(final[0])
    scale[1] += abs(initial[1]) + abs(final[1]) + abs(melt) + abs(freeze)
    scale[2] += abs(initial[2]) + abs(final[2]) + abs(melt) + abs(freeze)
    # Preserve closure_scoped's uncancelled endpoint operands and one ordered RHS.
    endpoint_energy_scale = abs(value["initial_state"]["litter"]["enthalpy_j_m2"])
    endpoint_energy_scale += ordered_sum([abs(x["enthalpy_j_m2"]) for x in value["initial_state"]["soil"]])
    endpoint_energy_scale += abs(value["final_state"]["litter"]["enthalpy_j_m2"])
    endpoint_energy_scale += ordered_sum([abs(x["enthalpy_j_m2"]) for x in value["final_state"]["soil"]])
    endpoint_energy_scale += 0.0
    endpoint_energy_scale += abs(material_q)
    scale[3] += endpoint_energy_scale
    axes = ("mass", "liquid", "ice", "energy")
    residual_exact = all(same_bits(residual[i], value["residuals"][f"{axis}_{'j_m2' if axis == 'energy' else 'kg_m2'}"]) for i, axis in enumerate(axes))
    scale_exact = all(same_bits(scale[i], value["residuals"][f"{axis}_scale_{'j_m2' if axis == 'energy' else 'kg_m2'}"]) for i, axis in enumerate(axes))
    auth_exact = all(key in value["authoritative"] and same_bits(amount, value["authoritative"][key]) for key, amount in auth.items())
    closure_pass = all(abs(residual[i]) <= ABSOLUTE[axis] + 1e-8 * scale[i] for i, axis in enumerate(axes))
    diagnostics_exact = (
        same_bits(melt, value["diagnostics"]["gross_melt_kg_m2"])
        and same_bits(freeze, value["diagnostics"]["gross_freeze_kg_m2"])
        and same_bits(vapor_in, value["diagnostics"]["vapor_energy_in_j_m2"])
        and same_bits(vapor_out, value["diagnostics"]["vapor_energy_out_j_m2"])
    )
    checks = {
        "rain_exact": rain_exact,
        "edge_exact": edge_exact,
        "wb_closed": wb_closed,
        "residual_exact": residual_exact,
        "scale_exact": scale_exact,
        "auth_exact": auth_exact,
        "closure_pass": closure_pass,
        "diagnostics_exact": diagnostics_exact,
    }
    if not all(checks.values()):
        raise AssertionError(f"{path}: reconstruction failure {checks}")

    runoff = [ordered_sum([p["runoff_kg_m2"] for p in partitions]), ordered_sum([p["runoff_j_m2"] for p in partitions])]
    components = {
        "wb14_runoff": component_record(*runoff, area),
        "top_saturation": component_record(*sink_totals["TopSaturation"], area),
        "lateral": component_record(*sink_totals["Lateral"], area),
    }
    components["three_component_total"] = component_record(
        runoff[0] + sink_totals["TopSaturation"][0] + sink_totals["Lateral"][0],
        runoff[1] + sink_totals["TopSaturation"][1] + sink_totals["Lateral"][1], area,
    )
    output_components = {
        "bottompercolation": component_record(*sink_totals["BottomPercolation"], area),
        "tiledrain": component_record(*sink_totals["TileDrain"], area),
        "plant": component_record(*sink_totals["Plant"], area),
    }
    output_components.update(components)
    reconstruction = {
        "output_sha256": sha256(path),
        "utc_date": value["identity"]["utc_date"],
        "day_ordinal": value["identity"]["day_ordinal"],
        "area_m2": area,
        "checks": {
            "exact_supplied_rain_custody": rain_exact,
            "exact_edge_debit_credit_and_lineage": edge_exact,
            "wb14_partition_closed": wb_closed,
            "ordered_authoritative_totals_bit_exact": auth_exact,
            "independent_residual_bit_exact": residual_exact,
            "independent_scale_bit_exact": scale_exact,
            "closure_within_canonical_bounds": closure_pass,
            "diagnostic_sums_bit_exact": diagnostics_exact,
        },
        "storage": {
            "initial_per_area": dict(zip(("water_kg_m2", "liquid_kg_m2", "ice_kg_m2", "enthalpy_j_m2"), initial)),
            "final_per_area": dict(zip(("water_kg_m2", "liquid_kg_m2", "ice_kg_m2", "enthalpy_j_m2"), final)),
            "initial_absolute": {"water_kg": initial[0] * area, "enthalpy_j": initial[3] * area},
            "final_absolute": {"water_kg": final[0] * area, "enthalpy_j": final[3] * area},
        },
        "reconstructed_residual_per_area": dict(zip(axes, residual)),
        "reconstructed_scale_per_area": dict(zip(axes, scale)),
        "absolute_residual": {"mass_kg": residual[0] * area, "liquid_kg": residual[1] * area, "ice_kg": residual[2] * area, "energy_j": residual[3] * area},
        "absolute_bound": {axis: area * (ABSOLUTE[axis] + 1e-8 * scale[i]) for i, axis in enumerate(axes)},
        "authoritative_operands_per_area": auth,
        "authoritative_operands_absolute": absolute_authoritative(auth, area),
        "positive_supplied_rain_hours": positive_rain_by_hour,
        "source_components": output_components,
        "three_component_nonzero_hours": transfer_by_hour,
        "terminal": {
            "next_date": value["next_day_seed"]["next_date"],
            "water_stress": value["next_day_seed"]["water_stress"],
        },
    }
    raw = {"value": value, "auth": auth, "residual": residual, "scale": scale, "area": area}
    return reconstruction, raw


def audit_case(case_name: str, root: Path, expected_area: float) -> dict[str, Any]:
    result = json.loads((root / "result.json").read_text())
    build_record_path = Path(result["build_record"])
    build_record = json.loads(build_record_path.read_text())
    run_manifest_path = root / "output/openwepp_hillslope_run_manifest.json"
    run_manifest = json.loads(run_manifest_path.read_text())
    days: list[dict[str, Any]] = []
    raw_days: list[dict[str, Any]] = []
    manifest_checks = (
        result["exit"] == 0
        and result["execution_identity_unchanged"] is True
        and result["binary_sha256_before"] == result["binary_sha256_after"]
        and result["binary_sha256_after"] == build_record["binary_sha256"]
        and result["build_record_sha256"] == sha256(build_record_path)
        and build_record["source_stable"] is True
    )
    for ordinal in (1, 2):
        relative = f"native-days/2026122001/lane-000/day-{ordinal}.json"
        day_path = root / relative
        manifest_path = day_path.with_name(f"day-{ordinal}.manifest.json")
        manifest = json.loads(manifest_path.read_text())
        actual_hash = sha256(day_path)
        manifest_checks &= manifest["sink_sha256"] == actual_hash
        manifest_checks &= result["public_output_sha256"][relative] == actual_hash
        manifest_checks &= run_manifest["output_checksums"][str(day_path)] == actual_hash
        day, raw = audit_day(day_path, expected_area)
        days.append(day); raw_days.append(raw)

    first = raw_days[0]["value"]
    second = raw_days[1]["value"]
    cross_day = {
        "state_bit_exact": json_bits_equal(first["final_state"], second["initial_state"]),
        "parameters_bit_exact": json_bits_equal(first["parameters_after"], second["parameters_before"]),
        "biology_bit_exact": json_bits_equal(first["next_day_seed"]["state"], second["vegetation"]["prior"]),
        "water_stress_bit_exact": same_bits(first["next_day_seed"]["water_stress"], second["vegetation"]["prior_water_stress"]),
        "date_exact": first["next_day_seed"]["next_date"] == second["identity"]["utc_date"],
        "day2_material_post_is_first_hour_pre_bit_exact": json_bits_equal(second["material"]["days"][-1]["post_native"], second["diagnostics"]["hourly"][0]["pre_state"]),
    }
    if not manifest_checks or not all(cross_day.values()):
        raise AssertionError(f"{case_name}: manifest/cross-day failure")

    axes = ("mass", "liquid", "ice", "energy")
    whole_residual = {axis: raw_days[0]["residual"][i] + raw_days[1]["residual"][i] for i, axis in enumerate(axes)}
    conservative_bound = {
        axis: ordered_sum([
            expected_area * (ABSOLUTE[axis] + 1e-8 * raw_days[d]["scale"][i]) for d in range(2)
        ]) for i, axis in enumerate(axes)
    }
    whole_absolute = {axis: whole_residual[axis] * expected_area for axis in axes}
    whole_pass = all(abs(whole_absolute[axis]) <= conservative_bound[axis] for axis in axes)
    component_names = ("wb14_runoff", "top_saturation", "lateral", "three_component_total", "bottompercolation", "tiledrain", "plant")
    whole_components: dict[str, Any] = {}
    for name in component_names:
        mass = ordered_sum([day["source_components"][name]["mass_kg_m2"] for day in days])
        energy = ordered_sum([day["source_components"][name]["enthalpy_j_m2"] for day in days])
        whole_components[name] = component_record(mass, energy, expected_area)
    whole_auth_per_area = {
        key: ordered_sum([raw["auth"][key] for raw in raw_days])
        for key in raw_days[0]["auth"]
    }

    return {
        "case": case_name,
        "root": str(root),
        "area_m2": expected_area,
        "binary_sha256": result["binary_sha256_after"],
        "build_record_sha256": result["build_record_sha256"],
        "source_base": build_record["base"],
        "source_patch_sha256": build_record["source_patch_sha256"],
        "native_ground_source": build_record["native_ground_source"],
        "input_sha256": result["inputs"],
        "run_manifest_sha256": sha256(run_manifest_path),
        "wall_seconds": result["wall_seconds"],
        "manifest_hashes_verified": manifest_checks,
        "days": days,
        "cross_day_handoff": cross_day,
        "whole_run": {
            "absolute_residual": whole_absolute,
            "conservative_sum_of_daily_bounds": conservative_bound,
            "closure_within_conservative_bound": whole_pass,
            "initial_absolute": days[0]["storage"]["initial_absolute"],
            "terminal_absolute": days[-1]["storage"]["final_absolute"],
            "source_and_terminal_components": whole_components,
            "authoritative_operands_per_area": whole_auth_per_area,
            "authoritative_operands_absolute": absolute_authoritative(whole_auth_per_area, expected_area),
            "terminal_seed": days[-1]["terminal"],
        },
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    cases = [audit_case(name, root, area) for name, (root, area) in CASES.items()]
    upper = cases[0]["whole_run"]["source_and_terminal_components"]
    positive_three = all(upper[name]["absolute_mass_kg"] > 0.0 and upper[name]["absolute_enthalpy_j"] > 0.0 for name in ("wb14_runoff", "top_saturation", "lateral"))
    lower = cases[1]["whole_run"]["source_and_terminal_components"]
    result = {
        "schema": "openwepp.independent-native-output-reconstruction.v1",
        "evidence_class": "independent public-operand reconstruction; no simulator execution",
        "cases": cases,
        "comparative_checks": {
            "upper_has_all_three_positive_transfer_source_components": positive_three,
            "isolated_lower_has_zero_three_component_inflow_or_outflow": all(lower[name]["absolute_mass_kg"] == 0.0 and lower[name]["absolute_enthalpy_j"] == 0.0 for name in ("wb14_runoff", "top_saturation", "lateral")),
            "connected_receiver_match_evaluated": False,
        },
        "scientific_limitations": [
            "These V6 controls establish upper donor and isolated-lower reference budgets only; no connected V4 receiver output is present.",
            "Upper WB14 runoff, TopSaturation, and Lateral are retained separately; no aggregate component substitution or inferred heat is used.",
            "Whole-run bounds are the conservative sum of existing area-scaled daily bounds; no new tolerance is introduced.",
        ],
    }
    encoded = json.dumps(result, indent=2, sort_keys=True, allow_nan=False) + "\n"
    if args.output:
        args.output.write_text(encoded)
    else:
        print(encoded, end="")


if __name__ == "__main__":
    main()
