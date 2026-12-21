#!/usr/bin/env python3
"""Independent reconstruction of final connected V4 public outputs.

This extends, but does not modify, connected-output-reconstruction.py.  It
reads only public bytes and frozen controls; it never imports production Rust
helpers or executes a simulator.  Strict mode requires the final closed pair
schema.  ``--probe01-compat`` is only a regression check of operands that the
historical probe01 schema already contained and must not be cited as evidence
for fields added after probe01.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import math
import re
from pathlib import Path
from typing import Any


HERE = Path(__file__).resolve().parent
LEGACY_PATH = HERE / "connected-output-reconstruction.py"


def load_legacy() -> Any:
    spec = importlib.util.spec_from_file_location("connected_probe01_audit", LEGACY_PATH)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"cannot load retained audit {LEGACY_PATH}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


LEGACY = load_legacy()

PAIR_KEYS = {
    "schema",
    "version",
    "run_id",
    "identity",
    "lanes",
    "lane_bodies",
    "receiver_area_ratio",
    "transfers",
    "hydraulic_outlet",
    "whole_hillslope_budget",
}
IDENTITY_KEYS = {"day_ordinal", "day_interval_id", "utc_date"}
LANE_KEYS = {"lane_id", "area_m2", "source_id", "provider_id", "tile_id", "area_id"}
TRANSFER_KEYS = {"hour_ordinal", "interval_id", "wb14_runoff", "top_saturation", "lateral"}

# These two sets are synchronized with the final writer cut before strict
# evidence is accepted.  Keeping them centralized makes schema drift obvious.
TRANSFER_COMPONENT_KEYS = {
    "depth_m_donor",
    "mass_kg_m2_donor",
    "enthalpy_j_m2_donor",
    "depth_m_receiver",
    "mass_kg_m2_receiver",
    "enthalpy_j_m2_receiver",
}
BUDGET_KEYS = {
    "initial_storage",
    "final_storage",
    "rain",
    "vapor",
    "plant_export",
    "deep_loss",
    "hydraulic_outlet",
    "closure",
}


def reject_duplicates(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate JSON key: {key}")
        result[key] = value
    return result


def load_json(path: Path) -> Any:
    return json.loads(path.read_text(), object_pairs_hook=reject_duplicates)


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def finite(value: Any, label: str) -> float:
    if not isinstance(value, (int, float)) or isinstance(value, bool):
        raise AssertionError(f"{label}: not a number")
    number = float(value)
    if not math.isfinite(number):
        raise AssertionError(f"{label}: nonfinite")
    return number


def exact_keys(value: Any, expected: set[str], label: str) -> dict[str, Any]:
    if not isinstance(value, dict) or set(value) != expected:
        actual = set(value) if isinstance(value, dict) else type(value).__name__
        raise AssertionError(f"{label}: keys {actual!r}, expected {expected!r}")
    return value


def add(values: list[float]) -> float:
    result = LEGACY.ordered(values)
    if not math.isfinite(result):
        raise AssertionError("independent aggregate is nonfinite")
    return result


def component(mass: float, energy: float, area: float) -> dict[str, float]:
    result = {
        "mass_kg_m2": mass,
        "enthalpy_j_m2": energy,
        "mass_kg": mass * area,
        "enthalpy_j": energy * area,
    }
    if not all(math.isfinite(value) for value in result.values()):
        raise AssertionError("component area projection is nonfinite")
    return result


def state_storage(state: dict[str, Any], area: float) -> dict[str, float]:
    totals = LEGACY.state_totals(state)
    water = totals[0] * area
    energy = totals[3] * area
    if not math.isfinite(water) or not math.isfinite(energy):
        raise AssertionError("state storage area projection is nonfinite")
    return {"mass_kg": water, "enthalpy_j": energy}


def absolute_sink(raw: dict[str, Any], sink: str, area: float) -> dict[str, float]:
    mass, energy = raw["sinks"][sink]
    return component(mass, energy, area)


def deep_loss(raw: dict[str, Any], area: float) -> dict[str, float]:
    mass = 0.0
    energy = 0.0
    for hour in raw["body"]["diagnostics"]["hourly"]:
        for edge in hour["edges"]:
            if edge.get("kind") == "external_egress" and edge.get("sink") in {
                "BottomPercolation",
                "TileDrain",
            }:
                mass += finite(edge["mass_kg_m2"], "deep-loss mass")
                energy += finite(edge["enthalpy_j_m2"], "deep-loss enthalpy")
    return component(mass, energy, area)


def expected_hydraulic_outlet(lower_raw: dict[str, Any], area: float) -> dict[str, Any]:
    body = lower_raw["body"]
    wb14 = component(
        add([part["runoff_kg_m2"] for part in body["diagnostics"]["wb14_partitions"]]),
        add([part["runoff_j_m2"] for part in body["diagnostics"]["wb14_partitions"]]),
        area,
    )
    top = absolute_sink(lower_raw, "TopSaturation", area)
    lateral = absolute_sink(lower_raw, "Lateral", area)
    values = {
        "wb14_runoff": {"mass_kg": wb14["mass_kg"], "enthalpy_j": wb14["enthalpy_j"]},
        "top_saturation": {"mass_kg": top["mass_kg"], "enthalpy_j": top["enthalpy_j"]},
        "lateral": {"mass_kg": lateral["mass_kg"], "enthalpy_j": lateral["enthalpy_j"]},
    }
    values["total"] = {
        "mass_kg": add([item["mass_kg"] for item in values.values()]),
        "enthalpy_j": add([item["enthalpy_j"] for item in values.values()]),
    }
    return values


def sum_lane_auth(
    upper_raw: dict[str, Any],
    upper_area: float,
    lower_raw: dict[str, Any],
    lower_area: float,
    key: str,
) -> float:
    result = upper_raw["auth"][key] * upper_area + lower_raw["auth"][key] * lower_area
    if not math.isfinite(result):
        raise AssertionError(f"authoritative aggregate {key} is nonfinite")
    return result


def expected_budget(
    upper_audit: dict[str, Any],
    upper_raw: dict[str, Any],
    upper_area: float,
    lower_audit: dict[str, Any],
    lower_raw: dict[str, Any],
    lower_area: float,
) -> dict[str, Any]:
    initial = {
        key: add([
            state_storage(upper_raw["body"]["initial_state"], upper_area)[key],
            state_storage(lower_raw["body"]["initial_state"], lower_area)[key],
        ])
        for key in ("mass_kg", "enthalpy_j")
    }
    final = {
        key: add([
            state_storage(upper_raw["body"]["final_state"], upper_area)[key],
            state_storage(lower_raw["body"]["final_state"], lower_area)[key],
        ])
        for key in ("mass_kg", "enthalpy_j")
    }
    deep_parts = [deep_loss(upper_raw, upper_area), deep_loss(lower_raw, lower_area)]
    deep = {
        "mass_kg": add([item["mass_kg"] for item in deep_parts]),
        "enthalpy_j": add([item["enthalpy_j"] for item in deep_parts]),
    }
    outlet = expected_hydraulic_outlet(lower_raw, lower_area)
    residual_mass = add([
        upper_audit["absolute_residual"]["mass"],
        lower_audit["absolute_residual"]["mass"],
    ])
    residual_energy = add([
        upper_audit["absolute_residual"]["energy"],
        lower_audit["absolute_residual"]["energy"],
    ])
    bound_mass = add([
        upper_audit["absolute_bound"]["mass"],
        lower_audit["absolute_bound"]["mass"],
    ])
    bound_energy = add([
        upper_audit["absolute_bound"]["energy"],
        lower_audit["absolute_bound"]["energy"],
    ])
    auth = lambda key: sum_lane_auth(upper_raw, upper_area, lower_raw, lower_area, key)
    return {
        "initial_storage": initial,
        "final_storage": final,
        "rain": {
            "mass_kg": auth("rain_mass_in_kg_m2"),
            "enthalpy_j": auth("rain_energy_in_j_m2"),
        },
        "vapor": {
            "mass_in_kg": auth("vapor_liquid_mass_in_kg_m2")
            + auth("vapor_ice_mass_in_kg_m2"),
            "mass_out_kg": auth("vapor_liquid_mass_out_kg_m2")
            + auth("vapor_ice_mass_out_kg_m2"),
            "enthalpy_in_j": auth("liquid_energy_in_j_m2")
            + auth("ice_energy_in_j_m2"),
            "enthalpy_out_j": auth("liquid_energy_out_j_m2")
            + auth("ice_energy_out_j_m2"),
        },
        "plant_export": {
            "mass_kg": auth("plant_export_mass_debit_kg_m2"),
            "enthalpy_j": auth("plant_export_energy_debit_j_m2"),
        },
        "deep_loss": deep,
        "hydraulic_outlet": outlet,
        "closure": {
            "mass_residual_kg": residual_mass,
            "enthalpy_residual_j": residual_energy,
            "mass_bound_kg": bound_mass,
            "enthalpy_bound_j": bound_energy,
        },
    }


def transfer_source(body: dict[str, Any], hour: int, name: str) -> tuple[float, float]:
    if name == "wb14_runoff":
        partition = body["diagnostics"]["wb14_partitions"][hour]
        mass = finite(partition["runoff_kg_m2"], f"hour {hour} WB14 mass")
        energy = finite(partition["runoff_j_m2"], f"hour {hour} WB14 energy")
    else:
        sink = "TopSaturation" if name == "top_saturation" else "Lateral"
        edges = [
            edge
            for edge in body["diagnostics"]["hourly"][hour]["edges"]
            if edge.get("kind") == "external_egress" and edge.get("sink") == sink
        ]
        mass = add([finite(edge["mass_kg_m2"], f"hour {hour} {sink} mass") for edge in edges])
        energy = add([
            finite(edge["enthalpy_j_m2"], f"hour {hour} {sink} energy") for edge in edges
        ])
    return mass, energy


def verify_transfer_table(
    pair: dict[str, Any], ratio: float, strict: bool
) -> tuple[list[tuple[float, float]], list[tuple[float, float]], dict[str, Any]]:
    upper, lower = pair["lane_bodies"]
    upper_imports = upper.get("inter_ofe_liquid_receipts")
    lower_imports = lower.get("inter_ofe_liquid_receipts")
    if strict and (
        not isinstance(upper_imports, list)
        or not isinstance(lower_imports, list)
        or len(upper_imports) != 24
        or len(lower_imports) != 24
    ):
        raise AssertionError("final component-table cardinality")
    if len(pair["transfers"]) != 24:
        raise AssertionError("transfer/import cardinality")
    donor_by_hour: list[tuple[float, float]] = []
    receiver_by_hour: list[tuple[float, float]] = []
    rows: list[dict[str, Any]] = []
    for hour, declared in enumerate(pair["transfers"]):
        if strict:
            upper_row = upper_imports[hour]
            lower_row = lower_imports[hour]
            if upper_row["hour_ordinal"] != hour or upper_row["components"] != []:
                raise AssertionError(f"upper import row {hour}")
            exact_keys(
                lower_row,
                {"hour_ordinal", "interval_id", "components"},
                f"lower row {hour}",
            )
            if lower_row["hour_ordinal"] != hour or len(lower_row["components"]) != 3:
                raise AssertionError(f"lower import row {hour}")
        if strict:
            exact_keys(declared, TRANSFER_KEYS, f"transfer row {hour}")
            expected_interval = upper["requests"][hour]["interval_id"]
            if declared["interval_id"] != expected_interval:
                raise AssertionError(f"transfer interval {hour}")
        elif set(declared) != {"hour_ordinal", "wb14_runoff", "top_saturation", "lateral"}:
            raise AssertionError(f"legacy transfer row {hour}")
        if declared["hour_ordinal"] != hour:
            raise AssertionError(f"transfer ordinal {hour}")
        donor = [0.0, 0.0]
        receiver = [0.0, 0.0]
        row_summary: dict[str, Any] = {"hour_ordinal": hour, "components": {}}
        for component_index, (name, lineage_label) in enumerate(
            (("wb14_runoff", "wb14-runoff"), ("top_saturation", "top-saturation"), ("lateral", "lateral"))
        ):
            source_mass, source_energy = transfer_source(upper, hour, name)
            item = declared[name]
            expected_receiver_mass = source_mass * ratio
            expected_receiver_energy = source_energy * ratio
            if strict:
                receipt = lower_row["components"][component_index]
                if receipt["component"] != name:
                    raise AssertionError(f"lower component order {hour}:{name}")
                expected_lineage = (
                    f"native-connected-v4:lane0-to-lane1:{lineage_label}:hour{hour}"
                )
                if receipt["receiver_lineage"] != expected_lineage:
                    raise AssertionError(f"lower lineage {hour}:{name}")
                if not LEGACY.same(
                    receipt["mass_kg_m2"], expected_receiver_mass
                ) or not LEGACY.same(receipt["enthalpy_j_m2"], expected_receiver_energy):
                    raise AssertionError(f"lower receipt M/H {hour}:{name}")
                exact_keys(item, TRANSFER_COMPONENT_KEYS, f"transfer component {hour}:{name}")
                source_depth = finite(item["depth_m_donor"], f"donor depth {hour}:{name}")
                if source_depth < 0.0 or not LEGACY.same(source_depth * 1000.0, source_mass):
                    raise AssertionError(f"forward depth-to-mass identity {hour}:{name}")
                expected_receiver_depth = source_depth * ratio
                comparisons = (
                    (item["mass_kg_m2_donor"], source_mass, "donor mass"),
                    (item["enthalpy_j_m2_donor"], source_energy, "donor energy"),
                    (item["depth_m_receiver"], expected_receiver_depth, "receiver depth"),
                    (item["mass_kg_m2_receiver"], expected_receiver_mass, "receiver mass"),
                    (item["enthalpy_j_m2_receiver"], expected_receiver_energy, "receiver energy"),
                )
            else:
                comparisons = (
                    (item["mass_kg_m2_donor"], source_mass, "donor mass"),
                    (item["enthalpy_j_m2_donor"], source_energy, "donor energy"),
                    (item["mass_kg_m2_receiver"], expected_receiver_mass, "receiver mass"),
                    (item["enthalpy_j_m2_receiver"], expected_receiver_energy, "receiver energy"),
                )
            for actual, expected, label in comparisons:
                if not LEGACY.same(actual, expected):
                    raise AssertionError(f"{label} {hour}:{name}: {actual!r} != {expected!r}")
            donor[0] += source_mass
            donor[1] += source_energy
            receiver[0] += expected_receiver_mass
            receiver[1] += expected_receiver_energy
            row_summary["components"][name] = {
                "donor_mass_kg_m2": source_mass,
                "donor_enthalpy_j_m2": source_energy,
                "receiver_mass_kg_m2": expected_receiver_mass,
                "receiver_enthalpy_j_m2": expected_receiver_energy,
            }
            if strict:
                row_summary["components"][name]["donor_depth_m"] = source_depth
                row_summary["components"][name]["receiver_depth_m"] = expected_receiver_depth
        donor_by_hour.append((donor[0], donor[1]))
        receiver_by_hour.append((receiver[0], receiver[1]))
        rows.append(row_summary)
    return donor_by_hour, receiver_by_hour, {"hours": rows}


def audit_pair(
    path: Path,
    expected_run_id: int,
    upper_area: float,
    lower_area: float,
    probe01_compat: bool,
) -> tuple[dict[str, Any], list[dict[str, Any]]]:
    pair = load_json(path)
    strict = not probe01_compat
    expected_pair_keys = PAIR_KEYS if strict else PAIR_KEYS - {"hydraulic_outlet", "whole_hillslope_budget"}
    exact_keys(pair, expected_pair_keys, f"{path}: pair")
    if pair["schema"] != "openwepp-native-connected-day-pair-v1" or pair["version"] != 1:
        raise AssertionError(f"{path}: pair schema")
    if pair["run_id"] != expected_run_id:
        raise AssertionError(f"{path}: run id")
    exact_keys(pair["identity"], IDENTITY_KEYS, f"{path}: identity")
    if len(pair["lanes"]) != 2 or len(pair["lane_bodies"]) != 2:
        raise AssertionError(f"{path}: lane cardinality")
    for lane_index, (metadata, area) in enumerate(zip(pair["lanes"], (upper_area, lower_area))):
        exact_keys(metadata, LANE_KEYS, f"{path}: lane {lane_index}")
        if metadata["lane_id"] != lane_index or not LEGACY.same(metadata["area_m2"], area):
            raise AssertionError(f"{path}: lane {lane_index} identity/area")
        body = pair["lane_bodies"][lane_index]
        if body["sink_id"]["lane_id"] != lane_index or not LEGACY.same(body["binding"]["area_m2"], area):
            raise AssertionError(f"{path}: body lane {lane_index}")
        for key in ("source_id", "provider_id", "tile_id", "area_id"):
            if metadata[key] != body["binding"][key] or body["identity"][key] != metadata[key]:
                raise AssertionError(f"{path}: lane binding {lane_index} {key}")
    ratio = upper_area / lower_area
    if not LEGACY.same(pair["receiver_area_ratio"], ratio):
        raise AssertionError(f"{path}: area ratio")
    donor_by_hour, receiver_by_hour, transfer_detail = verify_transfer_table(pair, ratio, strict)
    upper_audit, upper_raw = LEGACY.audit_lane(
        pair["lane_bodies"][0], upper_area, [(0.0, 0.0)] * 24, f"{path}:upper"
    )
    lower_audit, lower_raw = LEGACY.audit_lane(
        pair["lane_bodies"][1], lower_area, receiver_by_hour, f"{path}:lower"
    )
    donor_abs = component(
        add([value[0] for value in donor_by_hour]),
        add([value[1] for value in donor_by_hour]),
        upper_area,
    )
    receiver_abs = component(
        add([value[0] for value in receiver_by_hour]),
        add([value[1] for value in receiver_by_hour]),
        lower_area,
    )
    delta = {
        "mass_kg": receiver_abs["mass_kg"] - donor_abs["mass_kg"],
        "enthalpy_j": receiver_abs["enthalpy_j"] - donor_abs["enthalpy_j"],
    }
    if abs(delta["mass_kg"]) > 1e-9 + 1e-8 * (
        abs(receiver_abs["mass_kg"]) + abs(donor_abs["mass_kg"])
    ) or abs(delta["enthalpy_j"]) > 1e-6 + 1e-8 * (
        abs(receiver_abs["enthalpy_j"]) + abs(donor_abs["enthalpy_j"])
    ):
        raise AssertionError(f"{path}: donor/receiver absolute join")
    outlet = expected_hydraulic_outlet(lower_raw, lower_area)
    deep_by_lane = {
        "upper": deep_loss(upper_raw, upper_area),
        "lower": deep_loss(lower_raw, lower_area),
    }
    budget = expected_budget(
        upper_audit, upper_raw, upper_area, lower_audit, lower_raw, lower_area
    )
    if strict:
        exact_keys(pair["whole_hillslope_budget"], BUDGET_KEYS, f"{path}: budget")
        if not LEGACY.exact_json(pair["hydraulic_outlet"], outlet):
            raise AssertionError(f"{path}: hydraulic outlet")
        if not LEGACY.exact_json(pair["whole_hillslope_budget"], budget):
            raise AssertionError(f"{path}: whole hillslope budget")
    hill_residual = {
        name: upper_audit["absolute_residual"][name] + lower_audit["absolute_residual"][name]
        for name in ("mass", "liquid", "ice", "energy")
    }
    hill_bound = {
        name: upper_audit["absolute_bound"][name] + lower_audit["absolute_bound"][name]
        for name in hill_residual
    }
    result = {
        "path": str(path),
        "sha256": sha256(path),
        "identity": pair["identity"],
        "transfers": transfer_detail,
        "donor_transfer": donor_abs,
        "receiver_transfer": receiver_abs,
        "receiver_minus_donor_absolute": delta,
        "lanes": [upper_audit, lower_audit],
        "hydraulic_outlet": outlet,
        "deep_loss_by_lane": deep_by_lane,
        "whole_hillslope_budget": budget,
        "hillslope_absolute_residual": hill_residual,
        "hillslope_conservative_bound": hill_bound,
        "hillslope_closure": all(abs(hill_residual[key]) <= hill_bound[key] for key in hill_residual),
        "final_public_fields_verified": strict,
    }
    return result, [upper_raw, lower_raw]


def find_pair_paths(candidate: Path, run_id: int, expected_days: int) -> list[Path]:
    pair_dir = candidate / "native-days" / str(run_id) / "connected-pair"
    basename = re.compile(r"^day-[0-9]+\.json$")
    paths = [path for path in pair_dir.iterdir() if path.is_file() and basename.fullmatch(path.name)] if pair_dir.is_dir() else []
    if not paths:
        raise AssertionError(f"no connected pairs under {pair_dir}")
    identified = [(load_json(path)["identity"]["day_ordinal"], path) for path in paths]
    identified.sort(key=lambda item: item[0])
    if [ordinal for ordinal, _ in identified] != list(range(expected_days)):
        raise AssertionError(
            f"connected pair inventory is not the exact {expected_days}-day completed run"
        )
    return [path for _, path in identified]


def find_control(root: Path, run_id: int, interval: int) -> Path:
    direct = root / "native-days" / str(run_id) / "lane-000" / f"day-{interval}.json"
    if direct.is_file():
        return direct
    candidates = list(root.rglob(f"day-{interval}.json"))
    if len(candidates) != 1:
        raise AssertionError(f"control day-{interval}.json under {root}: {candidates}")
    return candidates[0]


def verify_manifest(
    candidate: Path, pairs: list[Path], explicit: Path | None, required: bool
) -> dict[str, Any]:
    path = explicit or candidate / "output" / "openwepp_hillslope_run_manifest.json"
    if not path.is_file():
        if required:
            raise AssertionError(f"completed strict audit requires final manifest {path}")
        return {"present": False, "path": str(path)}
    manifest = load_json(path)
    checksums = manifest.get("output_checksums")
    if not isinstance(checksums, dict):
        raise AssertionError("manifest output_checksums")
    for pair in pairs:
        expected = sha256(pair)
        suffix = Path("native-days") / pair.parent.parent.name / "connected-pair" / pair.name
        matching = [
            value
            for key, value in checksums.items()
            if str(Path(key)).endswith(str(suffix))
        ]
        if matching != [expected]:
            raise AssertionError(f"manifest pair hash {pair}")
    return {"present": True, "path": str(path), "sha256": sha256(path)}


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--candidate-dir", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--expected-run-id", type=int, required=True)
    parser.add_argument("--expected-days", type=int, required=True)
    parser.add_argument("--expected-upper-area-m2", type=float, required=True)
    parser.add_argument("--expected-lower-area-m2", type=float, required=True)
    parser.add_argument("--upper-control-dir", type=Path)
    parser.add_argument("--isolated-lower-dir", type=Path)
    parser.add_argument("--manifest", type=Path)
    parser.add_argument("--probe01-compat", action="store_true")
    args = parser.parse_args()
    if not all(
        math.isfinite(value) and value > 0.0
        for value in (args.expected_upper_area_m2, args.expected_lower_area_m2)
    ):
        raise AssertionError("expected areas must be finite and positive")
    if args.expected_days <= 0:
        raise AssertionError("expected days must be positive")
    pair_paths = find_pair_paths(
        args.candidate_dir, args.expected_run_id, args.expected_days
    )
    pairs: list[dict[str, Any]] = []
    raws: list[list[dict[str, Any]]] = []
    for path in pair_paths:
        pair, raw = audit_pair(
            path,
            args.expected_run_id,
            args.expected_upper_area_m2,
            args.expected_lower_area_m2,
            args.probe01_compat,
        )
        pairs.append(pair)
        raws.append(raw)
    handoff: list[dict[str, Any]] = []
    for day in range(1, len(raws)):
        per_lane: list[dict[str, bool]] = []
        for lane in range(2):
            first = raws[day - 1][lane]["body"]
            second = raws[day][lane]["body"]
            checks = {
                "state": LEGACY.exact_json(first["final_state"], second["initial_state"]),
                "parameters": LEGACY.exact_json(
                    first["parameters_after"], second["parameters_before"]
                ),
                "biology": LEGACY.exact_json(
                    first["next_day_seed"]["state"], second["vegetation"]["prior"]
                ),
                "stress": LEGACY.same(
                    first["next_day_seed"]["water_stress"],
                    second["vegetation"]["prior_water_stress"],
                ),
                "date": first["next_day_seed"]["next_date"] == second["identity"]["utc_date"],
            }
            if not all(checks.values()):
                raise AssertionError(f"cross-day handoff day {day} lane {lane}: {checks}")
            per_lane.append(checks)
        handoff.append({"to_day_ordinal": day, "lanes": per_lane})
    controls: list[dict[str, Any]] = []
    response: list[dict[str, Any]] = []
    for pair, raw in zip(pairs, raws):
        interval = pair["identity"]["day_interval_id"]
        control_row: dict[str, Any] = {"day_interval_id": interval}
        if args.upper_control_dir:
            upper_control = load_json(
                find_control(args.upper_control_dir, args.expected_run_id, interval)
            )
            upper = raw[0]["body"]
            control_row["upper_physics_matches_frozen_control"] = all(
                LEGACY.exact_json(upper[key], upper_control[key])
                for key in (
                    "initial_state",
                    "final_state",
                    "authoritative",
                    "diagnostics",
                    "residuals",
                    "material",
                    "next_day_seed",
                    "vegetation",
                )
            )
            if not control_row["upper_physics_matches_frozen_control"]:
                raise AssertionError(f"upper control mismatch {interval}")
        if args.isolated_lower_dir:
            isolated = load_json(
                find_control(args.isolated_lower_dir, args.expected_run_id, interval)
            )
            lower = raw[1]["body"]
            checks = {
                "local_requests": LEGACY.exact_json(lower["requests"], isolated["requests"]),
                "local_rain": LEGACY.exact_json(lower["rain_receipts"], isolated["rain_receipts"]),
                "parameters": LEGACY.exact_json(
                    lower["parameters_before"], isolated["parameters_before"]
                ),
            }
            if pair["identity"]["day_ordinal"] == 0:
                checks["initial_state"] = LEGACY.exact_json(
                    lower["initial_state"], isolated["initial_state"]
                )
            if not all(checks.values()):
                raise AssertionError(f"isolated lower identity mismatch {interval}: {checks}")
            control_row["lower_local_inputs_match_isolated"] = checks
            connected_final = LEGACY.state_totals(lower["final_state"])[0]
            isolated_final = LEGACY.state_totals(isolated["final_state"])[0]
            delta = connected_final - isolated_final
            response_row = {
                "day_interval_id": interval,
                "connected_minus_isolated_final_water_kg_m2": delta,
                "exceeds_1e_6_kg_m2": abs(delta) > 1e-6,
            }
            if not response_row["exceeds_1e_6_kg_m2"]:
                raise AssertionError(f"downstream response absent {interval}")
            response.append(response_row)
        controls.append(control_row)
    whole_residual = {
        name: add([pair["hillslope_absolute_residual"][name] for pair in pairs])
        for name in ("mass", "liquid", "ice", "energy")
    }
    whole_bound = {
        name: add([pair["hillslope_conservative_bound"][name] for pair in pairs])
        for name in whole_residual
    }
    result = {
        "schema": "openwepp.independent-connected-final-reconstruction.v1",
        "evidence_class": "independent public-operand reconstruction; no simulator execution",
        "candidate_dir": str(args.candidate_dir.resolve()),
        "probe01_compat": args.probe01_compat,
        "final_public_fields_verified": not args.probe01_compat,
        "retained_audit_dependency": {
            "path": str(LEGACY_PATH),
            "sha256": sha256(LEGACY_PATH),
        },
        "pairs": pairs,
        "cross_day_handoff": handoff,
        "controls": controls,
        "lower_response": response,
        "manifest": verify_manifest(
            args.candidate_dir,
            pair_paths,
            args.manifest,
            required=not args.probe01_compat,
        ),
        "whole_run": {
            "initial_storage": pairs[0]["whole_hillslope_budget"]["initial_storage"],
            "final_storage": pairs[-1]["whole_hillslope_budget"]["final_storage"],
            "absolute_residual": whole_residual,
            "conservative_bound": whole_bound,
            "closure": all(abs(whole_residual[key]) <= whole_bound[key] for key in whole_residual),
            "donor_transfer": {
                "mass_kg": add([pair["donor_transfer"]["mass_kg"] for pair in pairs]),
                "enthalpy_j": add([pair["donor_transfer"]["enthalpy_j"] for pair in pairs]),
            },
            "receiver_transfer": {
                "mass_kg": add([pair["receiver_transfer"]["mass_kg"] for pair in pairs]),
                "enthalpy_j": add([pair["receiver_transfer"]["enthalpy_j"] for pair in pairs]),
            },
            "hydraulic_outlet": {
                "mass_kg": add([
                    pair["hydraulic_outlet"]["total"]["mass_kg"] for pair in pairs
                ]),
                "enthalpy_j": add([
                    pair["hydraulic_outlet"]["total"]["enthalpy_j"] for pair in pairs
                ]),
            },
            "deep_loss": {
                "mass_kg": add([
                    pair["whole_hillslope_budget"]["deep_loss"]["mass_kg"] for pair in pairs
                ]),
                "enthalpy_j": add([
                    pair["whole_hillslope_budget"]["deep_loss"]["enthalpy_j"]
                    for pair in pairs
                ]),
            },
            "deep_loss_by_lane": {
                lane: {
                    "mass_kg": add([
                        pair["deep_loss_by_lane"][lane]["mass_kg"] for pair in pairs
                    ]),
                    "enthalpy_j": add([
                        pair["deep_loss_by_lane"][lane]["enthalpy_j"] for pair in pairs
                    ]),
                }
                for lane in ("upper", "lower")
            },
        },
        "limitations": [
            "This operand audit does not authenticate source, input, or binary/build custody; the caller must join it to the frozen run-case evidence.",
        ]
        + (
            [
                "Probe01 compatibility verifies only pre-existing raw operands; it does not verify final transfer interval/depth or public outlet/budget fields.",
                "Historical probe01 hydraulic total is numerically unchanged, but the final canonical label excludes deep loss and reports deep separately.",
            ]
            if args.probe01_compat
            else []
        ),
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()
