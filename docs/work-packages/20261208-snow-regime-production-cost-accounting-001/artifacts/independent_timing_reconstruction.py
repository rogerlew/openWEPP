#!/usr/bin/env python3
"""Independent reconstruction of raw timing rows and conditional accounting."""

from __future__ import annotations

import hashlib
import json
import math
import statistics
from pathlib import Path


HERE = Path(__file__).resolve().parent
PKG = HERE.parent
TIMING = HERE / "timing"
METRICS = ("cpu_us_per_day", "internal_wall_us_per_day", "process_wall_us_per_day")
COUNTERS = ("attempted_carrier_calls", "accepted_trials", "rejected_trials")
PHYSICAL = (
    "snow",
    "litter_ice",
    "litter_liquid",
    "common_t_k",
    "soil_t_k",
    "f",
    "wmax",
    "volume_m3_m2",
    "external_mass",
    "external_heat_j_m2",
    "source_mass",
    "source_heat_j_m2",
    "surface_heat_j_m2",
    "snow_surface_heat_j_m2",
    "soil_heat_j_m2",
    "checksum",
    *COUNTERS,
)


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def close(a: float, b: float) -> bool:
    return math.isclose(a, b, rel_tol=1e-13, abs_tol=1e-9)


def fields(line: str) -> dict[str, str]:
    tokens = [token.split("=", 1) for token in line.split() if "=" in token]
    if len(tokens) != len({key for key, _ in tokens}):
        raise RuntimeError("duplicate field within raw output line")
    return dict(tokens)


def parse_stdout(path: Path) -> tuple[dict[str, str], list[dict[str, str]]]:
    header: dict[str, str] = {}
    days: list[dict[str, str]] = []
    for line in path.read_text(encoding="utf-8").splitlines():
        row = fields(line)
        if "day_index" in row:
            days.append(row)
        else:
            overlap = set(header) & set(row)
            if overlap:
                raise RuntimeError(f"duplicate raw header fields: {sorted(overlap)}")
            header.update(row)
    return header, days


def main() -> None:
    protocol = json.loads((HERE / "timing-protocol.json").read_text())
    custody = json.loads((HERE / "experiment-custody.json").read_text())
    summary = json.loads((TIMING / "summary.json").read_text())
    accounting = json.loads((HERE / "conditional-accounting.json").read_text())

    custody_ok = all(
        sha256(PKG / row["package_path"]) == row["sha256"] for row in custody["files"]
    )
    rows: dict[tuple[int, str, str], dict[str, object]] = {}
    all_day_rows = 0
    all_stderr_empty = True
    raw_measurement_identity = True
    normalized_measurements = True
    day_guards = True
    regime_predicates = True
    exact_order = True

    for cycle_index, regime_order in enumerate(protocol["process_order"], start=1):
        for regime in regime_order:
            for mode_index, mode in enumerate(protocol["mode_order_by_cycle"][cycle_index - 1]):
                stem = TIMING / f"cycle-{cycle_index}-{regime}-{mode}"
                measurement = json.loads(stem.with_suffix(".measurement.json").read_text())
                header, days = parse_stdout(stem.with_suffix(".stdout"))
                all_stderr_empty &= stem.with_suffix(".stderr").read_bytes() == b""
                raw_measurement_identity &= (
                    measurement["exit_code"] == 0
                    and measurement["reported_fields"] == header
                    and measurement["day_records"] == days
                )
                exact_order &= (
                    measurement["cycle"] == cycle_index
                    and measurement["regime"] == regime
                    and measurement["mode"] == mode
                    and protocol["mode_order_by_cycle"][cycle_index - 1][mode_index] == mode
                )
                count = protocol["completed_days_per_process"]
                all_day_rows += len(days)
                cpu = (measurement["user_cpu_s"] + measurement["system_cpu_s"]) * 1e6 / count
                internal = int(header["internal_wall_ns"]) / 1000 / count
                process = measurement["process_wall_ns"] / 1000 / count
                normalized_measurements &= all(
                    close(measurement[key], value)
                    for key, value in zip(METRICS, (cpu, internal, process), strict=True)
                )
                stable = None
                for index, day in enumerate(days):
                    carrier, accepted, rejected = (int(day[key]) for key in COUNTERS)
                    current = {key: value for key, value in day.items() if key != "day_index"}
                    day_guards &= (
                        len(days) == count
                        and int(day["day_index"]) == index
                        and day["regime_id"] == regime
                        and day["reset_id"] == f"{regime}_initial_fixture"
                        and float(day["completed_seconds"]) == 86400
                        and carrier == 3 * (accepted + rejected)
                        and accepted > 0
                        and rejected >= 0
                        and (stable is None or current == stable)
                    )
                    stable = current
                    if mode == "on":
                        free = float(day["accepted_snow_free_seconds"])
                        covered = float(day["accepted_snow_covered_seconds"])
                        cover = float(day["accepted_cover_seconds"])
                        regime_predicates &= (
                            close(free + covered, 86400)
                            and 0 <= cover <= covered
                            and int(day["creation_boundaries"]) >= 0
                            and int(day["exhaustion_boundaries"]) >= 0
                        )
                        if regime == "snow_free":
                            regime_predicates &= (
                                free == 86400
                                and covered == 0
                                and cover == 0
                                and float(day["min_snow_kg_m2"]) == 0
                                and float(day["max_snow_kg_m2"]) == 0
                                and int(day["phase_events"]) == 0
                            )
                        elif regime == "persistent_snow":
                            regime_predicates &= (
                                free == 0
                                and covered == 86400
                                and float(day["min_snow_kg_m2"]) > 0
                                and int(day["phase_events"]) == 0
                            )
                        else:
                            regime_predicates &= (
                                free == 0
                                and covered == 86400
                                and int(day["phase_events"]) > 0
                                and (carrier, accepted, rejected) == (391650, 65512, 65038)
                                and int(day["checksum"]) == 6521398806942098498
                            )
                rows[cycle_index, regime, mode] = measurement

    paired_physical_exact = True
    for cycle_index, regime_order in enumerate(protocol["process_order"], start=1):
        for regime in regime_order:
            on = rows[cycle_index, regime, "on"]
            off = rows[cycle_index, regime, "off"]
            paired_physical_exact &= (
                {key: on["reported_fields"][key] for key in PHYSICAL}
                == {key: off["reported_fields"][key] for key in PHYSICAL}
                and [day["checksum"] for day in on["day_records"]]
                == [day["checksum"] for day in off["day_records"]]
            )

    medians: dict[str, dict[str, dict[str, float]]] = {}
    summary_exact = summary["processes"] == 30 and summary["completed_diagnostic_days"] == 960
    overhead_exact = True
    for regime in protocol["regimes"]:
        medians[regime] = {}
        for mode in protocol["observation_modes"]:
            samples = [rows[cycle, regime, mode] for cycle in range(1, 6)]
            medians[regime][mode] = {
                metric: statistics.median([sample[metric] for sample in samples])
                for metric in METRICS
            }
            for metric in METRICS:
                reported = summary["regimes"][regime][mode][metric]
                actual = [sample[metric] for sample in samples]
                summary_exact &= all(close(a, b) for a, b in zip(reported, actual, strict=True))
                summary_exact &= close(
                    summary["regimes"][regime][mode]["medians"][metric],
                    medians[regime][mode][metric],
                )
        for metric in METRICS:
            key = "paired_observation_" + ("cpu_overhead_us" if metric == "cpu_us_per_day" else metric)
            actual = [
                rows[cycle, regime, "on"][metric] - rows[cycle, regime, "off"][metric]
                for cycle in range(1, 6)
            ]
            overhead_exact &= all(
                close(a, b)
                for a, b in zip(summary["regimes"][regime][key], actual, strict=True)
            )

    costs = {regime: medians[regime]["off"] for regime in protocol["regimes"]}
    accounting_exact = (
        accounting["observed_native_workload_weights"] == "UNESTABLISHED"
        and accounting["representative_production"] == "NOT_QUALIFIED"
        and accounting["century_ofe_days"] == 365250
    )
    for regime in protocol["regimes"]:
        accounting_exact &= all(
            close(accounting["costs"][regime][metric], costs[regime][metric])
            for metric in METRICS
        )
    for weights, reported in zip(
        protocol["mixture_accounting"]["cases"],
        accounting["conditional_mixtures"],
        strict=True,
    ):
        accounting_exact &= reported["assumed_weights"] == weights
        for metric in METRICS:
            mean = sum(weights[r] * costs[r][metric] for r in protocol["regimes"])
            century = mean * 365250 / 1e6
            target_mean = 500 if metric == "cpu_us_per_day" else 550
            target_century = 182.625 if metric == "cpu_us_per_day" else 210
            accounting_exact &= all(
                (
                    close(reported["mean"][metric], mean),
                    close(reported["century_seconds"][metric], century),
                    close(reported["margin_to_mean_target_us"][metric], target_mean - mean),
                    close(reported["margin_to_century_target_s"][metric], target_century - century),
                )
            )

    bounds_edges_allocations = True
    for metric in METRICS:
        values = [costs[regime][metric] for regime in protocol["regimes"]]
        bounds_edges_allocations &= close(
            accounting["synthetic_case_bounds"][metric]["min"], min(values)
        ) and close(accounting["synthetic_case_bounds"][metric]["max"], max(values))
    for other in protocol["regimes"][1:]:
        for metric in METRICS:
            target = 500 if metric == "cpu_us_per_day" else 550
            base = costs["snow_free"][metric]
            slope = costs[other][metric] - base
            if slope == 0:
                expected = [0.0, 1.0] if base <= target else None
            elif slope > 0:
                upper = min(1.0, (target - base) / slope)
                expected = [0.0, upper] if upper >= 0 else None
            else:
                lower = max(0.0, (target - base) / slope)
                expected = [lower, 1.0] if lower <= 1 else None
            reported = accounting["edge_feasibility"][other][metric]
            bounds_edges_allocations &= reported["target_us"] == target
            if expected is None:
                bounds_edges_allocations &= reported["feasible_other_weight_interval"] is None
            else:
                bounds_edges_allocations &= all(
                    close(a, b)
                    for a, b in zip(
                        reported["feasible_other_weight_interval"], expected, strict=True
                    )
                )
    for regime in protocol["regimes"]:
        reference = protocol["acceptance"]["regime_allocation_comparison"][regime][
            "reference_cpu_us"
        ]
        reported = accounting["allocation_comparison"][regime]
        bounds_edges_allocations &= (
            reported["reference_us"] == reference
            and close(reported["cpu_us"], costs[regime]["cpu_us_per_day"])
            and close(reported["ratio"], costs[regime]["cpu_us_per_day"] / reference)
        )

    result = {
        "identity": "independent-snow-regime-timing-reconstruction-v1",
        "checks": {
            "frozen_custody_unchanged": custody_ok,
            "thirty_measurements_and_960_day_rows": len(rows) == 30 and all_day_rows == 960,
            "all_processes_exit_zero_and_stderr_empty": raw_measurement_identity and all_stderr_empty,
            "raw_stdout_matches_measurement_json": raw_measurement_identity,
            "declared_process_and_mode_order": exact_order,
            "normalization_recomputed": normalized_measurements,
            "all_per_day_guards": day_guards,
            "all_regime_predicates": regime_predicates,
            "paired_on_off_physical_exact": paired_physical_exact,
            "summary_samples_and_medians_recomputed": summary_exact,
            "paired_observation_overhead_recomputed": overhead_exact,
            "conditional_mixtures_and_century_arithmetic_recomputed": accounting_exact,
            "bounds_edges_and_allocation_ratios_recomputed": bounds_edges_allocations,
            "no_empirical_weight_or_production_claim": accounting["observed_native_workload_weights"] == "UNESTABLISHED" and accounting["representative_production"] == "NOT_QUALIFIED",
        },
        "primary_off_medians_us_per_day": costs,
        "allocation_ratios_cpu": {
            regime: costs[regime]["cpu_us_per_day"]
            / protocol["acceptance"]["regime_allocation_comparison"][regime]["reference_cpu_us"]
            for regime in protocol["regimes"]
        },
        "all_checks_pass": False,
    }
    result["all_checks_pass"] = all(result["checks"].values())
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
