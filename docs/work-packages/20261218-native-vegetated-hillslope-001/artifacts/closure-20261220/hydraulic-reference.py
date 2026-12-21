#!/usr/bin/env python3
"""Independent, review-only V6 hydraulic witness calculation.

This is deliberately not a producer helper, thermal solver, transport replay,
or a V6 reader.  It consumes a *candidate* NativeDailySinkV6 and its fresh V3
source input and recalculates the hour-24 PMET/SWU arithmetic from the proposed
NG13 witness: thermal endpoint -> Ra, original demand scratch, and pre-SWU
scratch.  It fails closed on the V5/wrong-version/missing-witness cases.

``--synthetic`` labels the output only; it never upgrades a structural wrapper
to a scientific V6 execution.  A real run must omit it.  The V6 native reader
still owns complete forward hydraulic chronology and receipt validation.  A
passing calculation is admissible only together with successful native-V6
reader validation and the unchanged V5 biology/source readback on the same
candidate and fresh-source bytes; this script does not attest either predicate.
"""
from __future__ import annotations

import argparse
import json
import math
import struct
import sys
from pathlib import Path

V5_ROOT = {
    "schema", "version", "sink_id", "binding", "identity", "requests",
    "rain_receipts", "initial_state", "final_state", "authoritative",
    "diagnostics", "residuals", "parameters_before", "parameters_after",
    "vegetation", "material", "next_day_seed",
}
HOUR_FIELDS = {"hour_ordinal", "interval_id", "thermal_post_state", "receipt_extra", "tile_drainage_after_m"}
UPTAKE_FIELDS = {"hour_ordinal", "interval_id", "demand_scratch_m", "pre_swu_scratch_m"}
RECEIPT_EXTRA_FIELDS = {"energy_ownership", "inward_snow_drain_mass_kg_m2", "inward_snow_drain_energy_j_m2"}
SWU_UB = 3.065
SWU_UOB = 0.953346
TINY_UPTAKE_M = 1.0e-10
# Fixed predeclared cross-language numeric comparison envelope.  It applies to
# all derived f64 values (not merely transcendentals), never to physical closure.
REL_TRANSCENDENTAL = 2.0e-12
ABS_TRANSCENDENTAL_M = 2.0e-13


def fail(message: str) -> None:
    raise ValueError(message)


def finite(value: object, where: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value):
        fail(f"{where}: finite number required")
    return float(value)


def nonnegative(value: object, where: str) -> float:
    value = finite(value, where)
    if value < 0.0:
        fail(f"{where}: non-negative value required")
    return value


def exact(a: float, b: float) -> bool:
    return struct.pack(">d", a) == struct.pack(">d", b)


def close(a: float, b: float) -> bool:
    return abs(a - b) <= ABS_TRANSCENDENTAL_M + REL_TRANSCENDENTAL * max(abs(a), abs(b))


def object_at(value: object, keys: list[str], where: str) -> dict:
    if not isinstance(value, dict):
        fail(f"{where}: object required")
    current: object = value
    for key in keys:
        if not isinstance(current, dict) or key not in current:
            fail(f"{where}: missing {'.'.join(keys)}")
        current = current[key]
    if not isinstance(current, dict):
        fail(f"{where}: object required at {'.'.join(keys)}")
    return current


def value_at(value: object, keys: list[str], where: str) -> object:
    current: object = value
    for key in keys:
        if not isinstance(current, dict) or key not in current:
            fail(f"{where}: missing {'.'.join(keys)}")
        current = current[key]
    return current


def require_exact_fields(value: object, fields: set[str], where: str) -> dict:
    if not isinstance(value, dict):
        fail(f"{where}: object required")
    if set(value) != fields:
        fail(f"{where}: closed fields differ; missing={sorted(fields-set(value))} extra={sorted(set(value)-fields)}")
    return value


def unsigned(value: object, maximum: int, where: str) -> int:
    if type(value) is not int or value < 0 or value > maximum:
        fail(f"{where}: exact unsigned integer required")
    return value


def load(path: Path) -> object:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        fail(f"{path}: cannot read JSON: {exc}")


def source_layers(source: object) -> list[dict]:
    layers = value_at(source, ["hydraulics", "layers"], "source")
    if not isinstance(layers, list) or not layers:
        fail("source.hydraulics.layers: nonempty array required")
    out: list[dict] = []
    for i, layer in enumerate(layers):
        if not isinstance(layer, dict):
            fail(f"source.hydraulics.layers[{i}]: object required")
        depth = finite(layer.get("depth_m"), f"source layer {i}.depth_m")
        porosity = finite(layer.get("porosity_1"), f"source layer {i}.porosity_1")
        residual_theta = finite(layer.get("residual_theta_1"), f"source layer {i}.residual_theta_1")
        fc = nonnegative(layer.get("field_capacity_m"), f"source layer {i}.field_capacity_m")
        reported_ul = nonnegative(layer.get("upper_limit_m"), f"source layer {i}.upper_limit_m")
        if depth <= 0.0 or not 0.0 < porosity < 1.0 or residual_theta < 0.0:
            fail(f"source layer {i}: invalid hydraulic geometry")
        r0 = residual_theta * depth
        ul0 = porosity * depth - r0
        if ul0 < 0.0 or not exact(reported_ul, ul0) or fc > ul0:
            fail(f"source layer {i}: FC0 exceeds pore depth minus R0")
        out.append({"depth": depth, "porosity": porosity, "r0": r0, "fc0": fc, "ul0": ul0})
    return out


def v6_witness(sink: object, n: int) -> tuple[list[dict], dict]:
    if not isinstance(sink, dict):
        fail("sink: object required")
    if sink.get("schema") != "openwepp.native-daily-sink" or type(sink.get("version")) is not int or sink["version"] != 6:
        fail("sink: NativeDailySinkV6 literal schema/version required")
    if set(sink) != V5_ROOT | {"hydraulic_witness"}:
        fail("sink: V6 root must be exact V5 root plus hydraulic_witness")
    witness = sink["hydraulic_witness"]
    if not isinstance(witness, dict) or set(witness) != {"hours", "uptake"}:
        fail("hydraulic_witness: exact hours/uptake fields required")
    hours = witness["hours"]
    if not isinstance(hours, list) or len(hours) != 24:
        fail("hydraulic_witness.hours: exactly 24 entries required")
    requests, rains = sink.get("requests"), sink.get("rain_receipts")
    diagnostics = sink.get("diagnostics")
    hourly = diagnostics.get("hourly") if isinstance(diagnostics, dict) else None
    if not all(isinstance(values, list) and len(values) == 24 for values in (requests, rains, hourly)):
        fail("sink inherited requests/rain_receipts/diagnostics.hourly: exactly 24 entries required")
    prior_tile = 0.0
    for ordinal, hour in enumerate(hours):
        hour = require_exact_fields(hour, HOUR_FIELDS, f"hydraulic_witness.hours[{ordinal}]")
        if unsigned(hour["hour_ordinal"], 255, f"hydraulic_witness.hours[{ordinal}].hour_ordinal") != ordinal:
            fail(f"hydraulic_witness.hours[{ordinal}]: noncanonical hour ordinal")
        interval = unsigned(hour["interval_id"], (1 << 64) - 1, f"hydraulic_witness.hours[{ordinal}].interval_id")
        for name, inherited in (("request", requests[ordinal]), ("rain", rains[ordinal]), ("diagnostic", hourly[ordinal])):
            if not isinstance(inherited, dict):
                fail(f"inherited {name}[{ordinal}]: object required")
            if unsigned(inherited.get("interval_id"), (1 << 64) - 1, f"inherited {name}[{ordinal}].interval_id") != interval:
                fail(f"hydraulic witness interval does not join inherited {name} at hour {ordinal}")
            if name != "request" and unsigned(inherited.get("hour_ordinal"), 255, f"inherited {name}[{ordinal}].hour_ordinal") != ordinal:
                fail(f"inherited {name} hour order mismatch at {ordinal}")
        extra = require_exact_fields(hour["receipt_extra"], RECEIPT_EXTRA_FIELDS, f"hydraulic_witness.hours[{ordinal}].receipt_extra")
        if extra["energy_ownership"] != "SeparateLitter":
            fail(f"hydraulic_witness.hours[{ordinal}]: noncanonical energy ownership")
        for key in ("inward_snow_drain_mass_kg_m2", "inward_snow_drain_energy_j_m2"):
            if finite(extra[key], f"hydraulic_witness.hours[{ordinal}].receipt_extra.{key}") != 0.0:
                fail(f"hydraulic_witness.hours[{ordinal}]: fixed bare-regime {key} must be zero")
        state = hour["thermal_post_state"]
        if not isinstance(state, dict) or not isinstance(state.get("soil"), list) or len(state["soil"]) != n:
            fail(f"hydraulic_witness.hours[{ordinal}]: thermal endpoint layer cardinality mismatch")
        # Only the liquid endpoint is consumed here; native V6 reader separately
        # validates the complete ColumnState/receipt grammar and thermal closure.
        for i, soil in enumerate(state["soil"]):
            if not isinstance(soil, dict):
                fail(f"hydraulic_witness.hours[{ordinal}].soil[{i}]: object required")
            nonnegative(soil.get("liquid_kg_m2"), f"hydraulic_witness.hours[{ordinal}].soil[{i}].liquid_kg_m2")
        tile = nonnegative(hour["tile_drainage_after_m"], f"hydraulic_witness.hours[{ordinal}].tile_drainage_after_m")
        if tile < prior_tile:
            fail(f"hydraulic_witness.hours[{ordinal}]: cumulative tile drainage decreases")
        prior_tile = tile
    uptake = require_exact_fields(witness["uptake"], UPTAKE_FIELDS, "hydraulic_witness.uptake")
    if unsigned(uptake["hour_ordinal"], 255, "hydraulic_witness.uptake.hour_ordinal") != 23 or unsigned(uptake["interval_id"], (1 << 64) - 1, "hydraulic_witness.uptake.interval_id") != hours[23]["interval_id"]:
        fail("hydraulic_witness.uptake: hour-24 identity required")
    for field in ("demand_scratch_m", "pre_swu_scratch_m"):
        values = uptake[field]
        if not isinstance(values, list) or len(values) != n:
            fail(f"hydraulic_witness.uptake.{field}: source-layer cardinality mismatch")
        for i, value in enumerate(values):
            nonnegative(value, f"hydraulic_witness.uptake.{field}[{i}]")
    return hours, uptake


def check_source_binding(sink: dict, source: object, layers: list[dict]) -> None:
    source_identity = value_at(source, ["days"], "source")
    if not isinstance(source_identity, list):
        fail("source.days: array required")
    identity = sink.get("identity")
    if not isinstance(identity, dict):
        fail("sink.identity: object required")
    matching = [day for day in source_identity if isinstance(day, dict) and isinstance(day.get("identity"), dict) and day["identity"] == identity]
    if len(matching) != 1:
        fail("source: require exactly one fresh day with full inherited identity equality")
    parameters = value_at(sink, ["parameters_before"], "sink")
    depths = value_at(parameters, ["soil_depth_m"], "sink.parameters_before")
    porosity = value_at(parameters, ["soil_porosity"], "sink.parameters_before")
    if not isinstance(depths, list) or not isinstance(porosity, list) or len(depths) != len(layers) or len(porosity) != len(layers):
        fail("sink.parameters_before: source geometry cardinality mismatch")
    for i, layer in enumerate(layers):
        if not exact(finite(depths[i], f"sink parameters depth {i}"), layer["depth"]):
            fail(f"sink.parameters_before: source depth binding mismatch at layer {i}")
        if not exact(finite(porosity[i], f"sink parameters porosity {i}"), layer["porosity"]):
            fail(f"sink.parameters_before: source porosity binding mismatch at layer {i}")


def plant_inputs(sink: dict) -> tuple[dict, list[dict], float, float, float, float, float, float]:
    vegetation = object_at(sink, ["vegetation"], "sink")
    post = object_at(vegetation, ["post"], "sink.vegetation")
    pmet = object_at(vegetation, ["pmet"], "sink.vegetation")
    uptake = vegetation.get("uptake")
    if not isinstance(uptake, list):
        fail("sink.vegetation.uptake: array required")
    root = nonnegative(post.get("root_depth_m"), "sink.vegetation.post.root_depth_m")
    lai = nonnegative(post.get("leaf_area_index"), "sink.vegetation.post.leaf_area_index")
    eto = finite(pmet.get("eto_mm_day"), "sink.vegetation.pmet.eto_mm_day")
    kcb = finite(pmet.get("kcb_adjusted"), "sink.vegetation.pmet.kcb_adjusted")
    rawp = finite(pmet.get("source_rawp"), "sink.vegetation.pmet.source_rawp")
    pltol = finite(pmet.get("management_pltol"), "sink.vegetation.pmet.management_pltol")
    return pmet, uptake, root, lai, eto, kcb, rawp, pltol


def calculation(sink: dict, source: object) -> dict:
    layers = source_layers(source)
    check_source_binding(sink, source, layers)
    hours, witness = v6_witness(sink, len(layers))
    pmet, published, root_depth, lai, eto, kcb, rawp, pltol = plant_inputs(sink)
    if len(published) != len(layers):
        fail("sink.vegetation.uptake: source-layer cardinality mismatch")
    endpoint = hours[23]["thermal_post_state"]["soil"]
    anchors = [min(nonnegative(endpoint[i]["liquid_kg_m2"], f"endpoint liquid {i}") / 1000.0, layers[i]["r0"]) for i in range(len(layers))]
    demand_liquid = [anchors[i] + nonnegative(witness["demand_scratch_m"][i], f"demand scratch {i}") for i in range(len(layers))]
    pre_swu_liquid = [anchors[i] + nonnegative(witness["pre_swu_scratch_m"][i], f"pre-SWU scratch {i}") for i in range(len(layers))]
    profile_depth = sum(row["depth"] for row in layers)
    effective_root = min(root_depth, profile_depth)
    upper = 0.0
    ar_mm = taw_mm = 0.0
    for i, layer in enumerate(layers):
        lower = upper + layer["depth"]
        overlap = max(min(lower, effective_root) - upper, 0.0)
        fraction = overlap / layer["depth"]
        ar_mm += 1000.0 * (fraction * max(demand_liquid[i] - layer["r0"], 0.0))
        taw_mm += 1000.0 * (fraction * layer["fc0"])
        upper = lower
    kcbcon = kcb * (1.0 - math.exp(-0.45 * lai))
    raw_mm = (rawp + 0.04 * (5.0 - kcb * eto)) * taw_mm
    ks = 1.0 if taw_mm - raw_mm <= 0.0 or taw_mm - ar_mm <= raw_mm else ar_mm / (taw_mm - raw_mm)
    demand = 0.0 if root_depth <= 0.0 or lai <= 0.0 else max(0.001 * (eto * (ks * kcbcon)), 0.0)
    if not close(nonnegative(pmet.get("potential_demand_m"), "published potential demand"), demand):
        fail("PMET demand differs from independent demand-stage arithmetic")
    actual_total = 0.0
    layers_result = []
    upper = 0.0
    effective_pltol = min(max(pltol if pltol > 0.0 else 0.25, 0.1), 0.4)
    for i, layer in enumerate(layers):
        lower = upper + layer["depth"]
        overlap = max(min(lower, effective_root) - upper, 0.0)
        if demand <= 0.0 or effective_root <= 0.0 or upper >= effective_root:
            potential = actual = 0.0
        else:
            g = min(lower, effective_root)
            ratio = g / effective_root
            exponent = -SWU_UB * ratio
            cumulative = (demand * (1.0 - math.exp(exponent))) / SWU_UOB
            potential = cumulative - actual_total
            available = max(pre_swu_liquid[i] - layer["r0"], 0.0)
            rplant = min(pre_swu_liquid[i], layer["r0"])
            ulplant = layer["porosity"] * layer["depth"] - rplant
            if potential < 0.0 or available < 0.0 or ulplant < 0.0:
                fail(f"canonical SWU domain failure before cutoff at layer {i}")
            threshold = effective_pltol * ulplant
            factor = min(available / threshold, 1.0) if threshold > 0.0 else 1.0
            remaining = demand - actual_total
            if factor < 0.0 or remaining < 0.0:
                fail(f"canonical SWU domain failure before cutoff at layer {i}")
            actual = min(potential, potential * factor, available, remaining)
            if actual < 0.0:
                fail(f"canonical SWU uptake failure before cutoff at layer {i}")
            if actual < TINY_UPTAKE_M:
                actual = 0.0
            actual_total += actual
        record = published[i]
        if not isinstance(record, dict):
            fail(f"published uptake {i}: object required")
        if unsigned(record.get("layer_index"), (1 << 64) - 1, f"published uptake {i}.layer_index") != i:
            fail(f"SWU layer order differs at layer {i}")
        if not close(nonnegative(record.get("root_overlap_m"), f"published overlap {i}"), overlap):
            fail(f"SWU root overlap differs at layer {i}")
        if not close(nonnegative(record.get("pre_liquid_kg_m2"), f"published pre-liquid {i}") / 1000.0, pre_swu_liquid[i]):
            fail(f"SWU pre-liquid differs at layer {i}")
        if not exact(nonnegative(record.get("pre_ice_kg_m2"), f"published pre-ice {i}"), nonnegative(endpoint[i].get("ice_kg_m2"), f"endpoint ice {i}")):
            fail(f"SWU pre-ice differs from hour-24 endpoint at layer {i}")
        for field, expected in (("residual_water_m", layer["r0"]), ("field_capacity_m", layer["fc0"]), ("upper_limit_m", layer["ul0"])):
            if not exact(nonnegative(record.get(field), f"published {field} {i}"), expected):
                fail(f"SWU {field} differs from fresh source at layer {i}")
        if not close(nonnegative(record.get("potential_uptake_m"), f"published potential {i}"), potential):
            fail(f"SWU potential uptake differs at layer {i}")
        if not close(nonnegative(record.get("actual_uptake_m"), f"published actual {i}"), actual):
            fail(f"SWU actual uptake differs at layer {i}")
        layers_result.append({"layer": i, "root_overlap_m": overlap, "demand_liquid_m": demand_liquid[i], "pre_swu_liquid_m": pre_swu_liquid[i], "potential_uptake_m": potential, "actual_uptake_m": actual})
        upper = lower
    published_ep = nonnegative(pmet.get("actual_transpiration_m"), "published actual transpiration")
    final_ws = finite(vegetation_value(sink, "final_water_stress"), "published final water stress")
    ws = 1.0 if demand <= 1.0e-12 else actual_total / demand
    if not close(published_ep, actual_total) or not close(final_ws, ws):
        fail("daily transpiration or stress differs from independent SWU recurrence")
    capacity = nonnegative(value_at(source, ["hydraulics", "subsurface", "drainage_capacity_m"], "source"), "source drainage capacity")
    for i, hour in enumerate(hours):
        if hour["tile_drainage_after_m"] > capacity:
            fail(f"tile drainage exceeds fresh capacity at hour {i}")
    return {"classification": "review calculation; real candidate", "ar_mm": ar_mm, "taw_mm": taw_mm, "raw_mm": raw_mm, "ks": ks, "kcbcon": kcbcon, "demand_m": demand, "ep_m": actual_total, "ws": ws, "layers": layers_result,
            "tile_capacity_review": {"source_capacity_m": capacity, "hourly_after_m": [h["tile_drainage_after_m"] for h in hours], "scope": "monotone/bounded chronology only; not a full carried-tail replay or original-depth-bit proof"},
            "comparison": {"exact_checks": "source geometry/audit immutable operands and typed inherited interval joins", "derived_comparison": "fixed predeclared numeric envelope for derived metre, millimetre, and dimensionless values", "relative": REL_TRANSCENDENTAL, "absolute": {"metres_or_millimetres": ABS_TRANSCENDENTAL_M, "dimensionless": ABS_TRANSCENDENTAL_M}},
            "required_external_evidence": "Successful native V6 reader and unchanged V5 biology/source readback on the same candidate and fresh-source bytes are mandatory; this calculator does not attest either."}


def vegetation_value(sink: dict, key: str) -> object:
    vegetation = sink.get("vegetation")
    if not isinstance(vegetation, dict) or key not in vegetation:
        fail(f"sink.vegetation.{key}: missing")
    return vegetation[key]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sink", type=Path, help="candidate NativeDailySinkV6 JSON")
    parser.add_argument("--source", type=Path, help="fresh supplied-native V3 input JSON")
    parser.add_argument("--synthetic", action="store_true", help="label supplied wrapper as synthetic, never an execution")
    args = parser.parse_args()
    if args.sink is None or args.source is None:
        print(json.dumps({"status": "NO V6 EXECUTION SUPPLIED", "requires": ["--sink NativeDailySinkV6", "--source fresh V3 input"], "classification": "no result; no V6 output exists"}, indent=2))
        return 0
    result = calculation(load(args.sink), load(args.source))
    if args.synthetic:
        result["classification"] = "synthetic structural wrapper; NOT V6 scientific execution evidence"
    print(json.dumps(result, indent=2, sort_keys=True, allow_nan=False))
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except ValueError as exc:
        print(f"hydraulic-reference: FAIL: {exc}", file=sys.stderr)
        raise SystemExit(2)
