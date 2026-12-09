#!/usr/bin/env python3
"""Independent hourly phase-ledger extraction and frozen acceptance screen.

This supplemental reviewer artifact reads schema-2 correctness JSONL while
deliberately not decoding accepted-step records.  It retains every hourly
terminal receipt/state, verifies complete cell and interval lineage, and applies
the protocol's predeclared pairwise-reference arithmetic to gross and signed
litter and soil phase ledgers.  It does not change the scientific reconstructor,
thresholds, event policy, or producer output.
"""

from __future__ import annotations

import argparse
import gzip
import json
import math
import re
from itertools import combinations
from pathlib import Path
from typing import Any, Callable


class PhaseScreenError(ValueError):
    pass


RECORD_KIND = re.compile(r'"record_kind"\s*:\s*"([^"]+)"')


def require(condition: bool, message: str) -> None:
    if not condition:
        raise PhaseScreenError(message)


def mapping(value: Any, label: str) -> dict[str, Any]:
    require(isinstance(value, dict), f"{label} must be an object")
    return value


def sequence(value: Any, label: str) -> list[Any]:
    require(isinstance(value, list), f"{label} must be an array")
    return value


def text(value: Any, label: str) -> str:
    require(isinstance(value, str) and value, f"{label} must be nonempty text")
    return value


def integer(value: Any, label: str) -> int:
    require(isinstance(value, int) and not isinstance(value, bool), f"{label} must be integer")
    return value


def number(value: Any, label: str) -> float:
    require(isinstance(value, (int, float)) and not isinstance(value, bool), f"{label} must be numeric")
    result = float(value)
    require(math.isfinite(result), f"{label} must be finite")
    return result


def load_json(path: Path) -> dict[str, Any]:
    with path.open("rt", encoding="utf-8") as stream:
        return mapping(json.load(stream), str(path))


def record_kind(line: str, label: str) -> str:
    matches = RECORD_KIND.findall(line)
    require(len(matches) == 1, f"{label}: expected exactly one record_kind")
    kind = matches[0]
    require(
        kind in {"cell_start", "interval_start", "step", "interval_end", "cell_end"},
        f"{label}: unknown record_kind {kind!r}",
    )
    return kind


def parse_nonstep(line: str, label: str) -> dict[str, Any]:
    try:
        return mapping(json.loads(line), label)
    except json.JSONDecodeError as error:
        raise PhaseScreenError(f"{label}: invalid JSON: {error}") from error


def record_key(record: dict[str, Any], label: str) -> tuple[str, str]:
    return (
        text(record.get("case_id"), f"{label}.case_id"),
        text(record.get("profile_id"), f"{label}.profile_id"),
    )


def extract_hourly(
    protocol: dict[str, Any], raw_path: Path
) -> tuple[dict[tuple[str, str], list[dict[str, Any]]], int]:
    cases = [text(mapping(value, "case").get("id"), "case.id") for value in sequence(protocol.get("cases"), "cases")]
    profiles = [
        text(mapping(value, "profile").get("id"), "profile.id")
        for value in sequence(protocol.get("profiles"), "profiles")
    ]
    require(len(cases) == len(set(cases)), "duplicate protocol case id")
    require(len(profiles) == len(set(profiles)), "duplicate protocol profile id")
    expected = {(case_id, profile_id) for case_id in cases for profile_id in profiles}
    cells: dict[tuple[str, str], list[dict[str, Any]]] = {}
    active_key: tuple[str, str] | None = None
    active_hours: list[dict[str, Any]] | None = None
    active_interval: int | None = None
    active_step_count = 0
    observed_step_records = 0

    with gzip.open(raw_path, "rt", encoding="utf-8") as stream:
        for line_number, line in enumerate(stream, 1):
            require(line.endswith("\n"), f"{raw_path}:{line_number}: unterminated JSONL record")
            label = f"{raw_path}:{line_number}"
            kind = record_kind(line, label)
            if kind == "step":
                require(active_key is not None and active_interval is not None, f"{label}: step outside interval")
                active_step_count += 1
                observed_step_records += 1
                continue

            record = parse_nonstep(line, label)
            require(text(record.get("record_kind"), f"{label}.record_kind") == kind, f"{label}: record kind drift")
            key = record_key(record, label)
            if kind == "cell_start":
                require(active_key is None, f"{label}: nested cell")
                require(key in expected, f"{label}: unexpected cell {key}")
                require(key not in cells, f"{label}: duplicate cell {key}")
                require(integer(record.get("schema_version"), f"{label}.schema_version") == 2, f"{label}: schema version")
                require(record.get("execution_mode") == "correctness_trace", f"{label}: wrong mode")
                require(record.get("trace_enabled") is True, f"{label}: trace disabled")
                active_key = key
                active_hours = []
            else:
                require(active_key == key and active_hours is not None, f"{label}: record outside active cell")

            if kind == "interval_start":
                require(active_interval is None, f"{label}: nested interval")
                interval_id = integer(record.get("interval_id"), f"{label}.interval_id")
                require(interval_id == len(active_hours) + 1, f"{label}: noncontiguous interval")
                require(number(record.get("start_s"), f"{label}.start_s") == (interval_id - 1) * 3600.0, f"{label}: start support")
                require(number(record.get("duration_s"), f"{label}.duration_s") == 3600.0, f"{label}: duration")
                active_interval = interval_id
                active_step_count = 0
            elif kind == "interval_end":
                interval_id = integer(record.get("interval_id"), f"{label}.interval_id")
                require(active_interval == interval_id, f"{label}: interval end identity")
                require(number(record.get("completed_s"), f"{label}.completed_s") == interval_id * 3600.0, f"{label}: completed support")
                receipt = mapping(record.get("receipt"), f"{label}.receipt")
                require(active_step_count > 0, f"{label}: empty accepted trace")
                require(
                    integer(receipt.get("accepted_steps"), f"{label}.receipt.accepted_steps")
                    == active_step_count,
                    f"{label}: accepted-step count mismatch",
                )
                mapping(record.get("poststate"), f"{label}.poststate")
                active_hours.append(record)
                active_interval = None
                active_step_count = 0
            elif kind == "cell_end":
                require(active_interval is None, f"{label}: cell ended inside interval")
                require(record.get("status") == "SUCCESS", f"{label}: non-success cell")
                require(record.get("trace_equivalence") is True, f"{label}: trace equivalence")
                require(record.get("failure") is None, f"{label}: success has failure")
                require(integer(record.get("interval_count"), f"{label}.interval_count") == 168, f"{label}: interval count")
                require(number(record.get("completed_s"), f"{label}.completed_s") == 604800.0, f"{label}: incomplete cell")
                require(len(active_hours) == 168, f"{label}: hourly record count")
                cells[key] = active_hours
                active_key = None
                active_hours = None

    require(
        active_key is None and active_interval is None and active_step_count == 0,
        f"{raw_path}: truncated stream",
    )
    require(set(cells) == expected, f"{raw_path}: missing cells {sorted(expected - set(cells))}")
    return cells, observed_step_records


def phase_metrics(layer_count: int) -> dict[str, Callable[[dict[str, Any]], float]]:
    def ledger_value(hour: dict[str, Any], name: str) -> float:
        receipt = mapping(hour.get("receipt"), "hour.receipt")
        ledger = mapping(receipt.get("ledger"), "hour.receipt.ledger")
        value = number(ledger.get(name), f"ledger.{name}")
        require(value >= 0.0, f"ledger.{name} must be nonnegative")
        return value

    result: dict[str, Callable[[dict[str, Any]], float]] = {
        "litter.gross_melt": lambda hour: ledger_value(hour, "melt"),
        "litter.gross_freeze": lambda hour: ledger_value(hour, "freeze"),
        "litter.gross_evaporation": lambda hour: ledger_value(hour, "liquid_out"),
        "litter.gross_sublimation": lambda hour: ledger_value(hour, "ice_out"),
        "litter.gross_condensation": lambda hour: ledger_value(hour, "liquid_in"),
        "litter.gross_deposition": lambda hour: ledger_value(hour, "ice_in"),
        "litter.signed_melt_minus_freeze": lambda hour: ledger_value(hour, "melt")
        - ledger_value(hour, "freeze"),
        "litter.signed_condensation_minus_evaporation": lambda hour: ledger_value(hour, "liquid_in")
        - ledger_value(hour, "liquid_out"),
        "litter.signed_deposition_minus_sublimation": lambda hour: ledger_value(hour, "ice_in")
        - ledger_value(hour, "ice_out"),
    }

    def soil_value(hour: dict[str, Any], field: str, layer: int) -> float:
        receipt = mapping(hour.get("receipt"), "hour.receipt")
        values = sequence(receipt.get(field), f"hour.receipt.{field}")
        require(len(values) == layer_count, f"hour.receipt.{field}: layer count")
        value = number(values[layer], f"hour.receipt.{field}[{layer}]")
        require(value >= 0.0, f"hour.receipt.{field}[{layer}] must be nonnegative")
        return value

    for layer in range(layer_count):
        result[f"soil[{layer}].gross_melt"] = lambda hour, layer=layer: soil_value(hour, "soil_melt", layer)
        result[f"soil[{layer}].gross_freeze"] = lambda hour, layer=layer: soil_value(hour, "soil_freeze", layer)
        result[f"soil[{layer}].signed_melt_minus_freeze"] = (
            lambda hour, layer=layer: soil_value(hour, "soil_melt", layer)
            - soil_value(hour, "soil_freeze", layer)
        )
    return result


def screen(
    protocol: dict[str, Any],
    cells: dict[tuple[str, str], list[dict[str, Any]]],
    observed_step_records: int | None = None,
) -> dict[str, Any]:
    cases = [text(mapping(value, "case").get("id"), "case.id") for value in sequence(protocol.get("cases"), "cases")]
    profiles = [
        text(mapping(value, "profile").get("id"), "profile.id")
        for value in sequence(protocol.get("profiles"), "profiles")
    ]
    acceptance = mapping(protocol.get("acceptance"), "acceptance")
    budget = number(acceptance.get("phase_ledger_kg_m2"), "acceptance.phase_ledger_kg_m2")
    spread_fraction = number(acceptance.get("reference_spread_fraction"), "acceptance.reference_spread_fraction")
    designated = text(acceptance.get("reference_id"), "acceptance.reference_id")
    require(budget == 1.0, "frozen phase-ledger budget must be 1 kg/m2")
    require(spread_fraction == 0.2, "frozen reference-spread fraction must be 0.2")
    require("practical" in profiles and designated in profiles, "missing practical/designated profile")
    references = [profile for profile in profiles if profile != "practical"]
    require(len(references) == 4, "reference square must contain four profiles")
    geometry = mapping(protocol.get("geometry"), "geometry")
    layer_count = len(sequence(geometry.get("soil_layer_depths_m"), "soil depths"))
    metrics = phase_metrics(layer_count)
    aggregate_receipt_accepted_steps = sum(
        integer(
            mapping(hour.get("receipt"), "hour.receipt").get("accepted_steps"),
            "hour.receipt.accepted_steps",
        )
        for hours in cells.values()
        for hour in hours
    )
    if observed_step_records is not None:
        require(observed_step_records >= 0, "observed step-record count must be nonnegative")
        require(
            observed_step_records == aggregate_receipt_accepted_steps,
            "aggregate step-record/receipt accepted-step mismatch",
        )

    results: dict[str, Any] = {}
    incoming: dict[str, dict[str, dict[str, float]]] = {}
    for case_id in cases:
        daily: dict[str, dict[str, list[float]]] = {}
        incoming[case_id] = {}
        for profile_id in profiles:
            hours = cells[(case_id, profile_id)]
            daily[profile_id] = {
                name: [math.fsum(function(hour) for hour in hours[day * 24 : (day + 1) * 24]) for day in range(7)]
                for name, function in metrics.items()
            }
            incoming[case_id][profile_id] = {
                "condensation_liquid_in_kg_m2": math.fsum(
                    metrics["litter.gross_condensation"](hour) for hour in hours
                ),
                "deposition_ice_in_kg_m2": math.fsum(
                    metrics["litter.gross_deposition"](hour) for hour in hours
                ),
            }

        violations: list[dict[str, Any]] = []
        metric_maxima: dict[str, dict[str, float]] = {}
        max_u_fraction = 0.0
        max_eu_fraction = 0.0
        for metric_name in metrics:
            cumulative = {profile_id: 0.0 for profile_id in profiles}
            metric_u = 0.0
            metric_eu = 0.0
            for day in range(7):
                increments = {profile_id: daily[profile_id][metric_name][day] for profile_id in profiles}
                for profile_id in profiles:
                    cumulative[profile_id] = math.fsum((cumulative[profile_id], increments[profile_id]))
                for support_kind, sample in (("daily", increments), ("prefix", cumulative)):
                    ref_values = [sample[profile_id] for profile_id in references]
                    uncertainty = max(abs(left - right) for left, right in combinations(ref_values, 2))
                    error = abs(sample["practical"] - sample[designated])
                    u_fraction = uncertainty / budget
                    eu_fraction = (error + uncertainty) / budget
                    metric_u = max(metric_u, u_fraction)
                    metric_eu = max(metric_eu, eu_fraction)
                    max_u_fraction = max(max_u_fraction, u_fraction)
                    max_eu_fraction = max(max_eu_fraction, eu_fraction)
                    if uncertainty > spread_fraction * budget or error + uncertainty > budget:
                        violations.append(
                            {
                                "metric": metric_name,
                                "day": day + 1,
                                "support": support_kind,
                                "reference_uncertainty_kg_m2": uncertainty,
                                "practical_error_kg_m2": error,
                            }
                        )
            metric_maxima[metric_name] = {
                "max_reference_uncertainty_budget_fraction": metric_u,
                "max_error_plus_uncertainty_budget_fraction": metric_eu,
            }
        results[case_id] = {
            "status": "PASS" if not violations else "FAIL",
            "max_reference_uncertainty_budget_fraction": max_u_fraction,
            "max_error_plus_uncertainty_budget_fraction": max_eu_fraction,
            "metric_maxima": metric_maxima,
            "violations": violations,
        }

    wet_profiles = [
        profile_id
        for profile_id, totals in incoming.get("wet_warm", {}).items()
        if totals["condensation_liquid_in_kg_m2"] > 0.0
    ]
    frozen_profiles = [
        profile_id
        for profile_id, totals in incoming.get("frozen_ground", {}).items()
        if totals["deposition_ice_in_kg_m2"] > 0.0
    ]
    return {
        "status": "PASS" if all(value["status"] == "PASS" for value in results.values()) else "FAIL",
        "phase_budget_kg_m2": budget,
        "reference_spread_fraction": spread_fraction,
        "hourly_records": sum(len(hours) for hours in cells.values()),
        "observed_step_records": observed_step_records,
        "aggregate_receipt_accepted_steps": aggregate_receipt_accepted_steps,
        "cells": len(cells),
        "metric_count": len(metrics),
        "cases": results,
        "incoming_vapor_totals": incoming,
        "coverage_observations": {
            "condensation_wet_warm": {
                "profiles_with_positive_liquid_in": wet_profiles,
                "all_profiles_observed": len(wet_profiles) == len(profiles),
            },
            "deposition_frozen_ground": {
                "profiles_with_positive_ice_in": frozen_profiles,
                "all_profiles_observed": len(frozen_profiles) == len(profiles),
            },
        },
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--protocol", type=Path, required=True)
    parser.add_argument("--raw", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    protocol = load_json(args.protocol)
    cells, observed_step_records = extract_hourly(protocol, args.raw)
    result = screen(protocol, cells, observed_step_records)
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
