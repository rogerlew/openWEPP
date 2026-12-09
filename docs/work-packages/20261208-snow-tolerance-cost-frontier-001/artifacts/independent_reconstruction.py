"""Independent result reconstruction for the frozen tolerance/cost study.

This deliberately does not import the study runner or analyzer.  It reconstructs
physical ledgers from endpoint rows and independently recomputes numeric screens,
cost medians, and Pareto membership.
"""
from __future__ import annotations

import hashlib
import json
import math
import statistics
from pathlib import Path

ART = Path(__file__).resolve().parent
RESULTS = ART / "results"
TF = 273.15
LF = 333_600.0
CS = 2100.0
CI = 2106.0
CW = 4218.0
CD = 2600.1
SOIL_C = 180_000.0
REGIMES = ["snow_free", "persistent_snow", "transition"]
SCALES = [1, 10, 100, 1000, 10_000, 100_000, 1_000_000, 10_000_000, 100_000_000]
METRICS = ["cpu_us_per_day", "internal_wall_us_per_day", "process_wall_us_per_day"]
PHASE = ["phase_s_delta", "phase_i_delta", "phase_l_delta", "gross_melt_mass", "gross_refreeze_mass"]


def require(condition: bool, message: str) -> None:
    if not condition:
        raise RuntimeError(message)


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def numeric(day: dict, field: str) -> float:
    value = float(day[field])
    require(math.isfinite(value), f"non-finite {field}")
    return value


def parse_fields(line: str, prefix: str) -> dict:
    require(line.startswith(prefix), f"expected {prefix}")
    fields = {}
    for token in line[len(prefix):].strip().split():
        require("=" in token, f"malformed token {token}")
        key, value = token.split("=", 1)
        fields[key] = value
    return fields


def initial(regime: str) -> dict:
    if regime == "snow_free":
        return dict(snow=0.0, litter_ice=0.0, litter_liquid=0.8,
                    common_t_k=TF + 2.0, soil_t_k=TF + 1.0)
    return dict(snow=0.25, litter_ice=0.55, litter_liquid=0.0,
                common_t_k=TF - 2.0, soil_t_k=TF - 1.0)


def joint_h(state: dict) -> float:
    t = state["common_t_k"]
    return (CS * state["snow"] * (t - TF)
            + CD * (t - TF)
            + CI * state["litter_ice"] * (t - TF)
            + state["litter_liquid"] * (LF + CW * (t - TF)))


def soil_h(state: dict) -> float:
    return SOIL_C * (state["soil_t_k"] - TF)


def endpoint(day: dict) -> dict:
    return {key: numeric(day, key) for key in
            ["snow", "litter_ice", "litter_liquid", "common_t_k", "soil_t_k"]}


def close(a: float, b: float, absolute: float = 1e-8, relative: float = 2e-8) -> bool:
    return abs(a - b) <= absolute + relative * max(abs(a), abs(b))


def difference(candidate: list[dict] | None, reference: list[dict] | None) -> dict:
    if candidate is None or reference is None:
        return {"status": "UNAVAILABLE"}
    require(len(candidate) == len(reference), "difference support mismatch")
    result = dict(status="AVAILABLE", storage_mm=0.0, temperature_k=0.0,
                  cover=0.0, cumulative_phase_mm=0.0,
                  max_water_error_percent=0.0, water_error_percent_by_field={},
                  by_field={}, phase_cumulative_by_field={})
    ca = {key: 0.0 for key in PHASE}
    cr = {key: 0.0 for key in PHASE}
    fields = ["snow", "litter_liquid", "litter_ice", "common_t_k", "soil_t_k",
              "cover", "wmax", "source_mass", "source_heat_j_m2",
              "external_heat_j_m2", "snow_surface_heat_j_m2", "soil_heat_j_m2", *PHASE]
    for a, b in zip(candidate, reference):
        denominator = 0.8 + numeric(b, "source_mass")
        for field in fields:
            delta = abs(numeric(a, field) - numeric(b, field))
            result["by_field"][field] = max(result["by_field"].get(field, 0.0), delta)
            if field in ("snow", "litter_liquid"):
                result["storage_mm"] = max(result["storage_mm"], delta)
            if field in ("snow", "litter_liquid", "litter_ice"):
                percent = 100.0 * delta / denominator
                result["max_water_error_percent"] = max(result["max_water_error_percent"], percent)
                result["water_error_percent_by_field"][field] = max(
                    result["water_error_percent_by_field"].get(field, 0.0), percent)
            if field in ("common_t_k", "soil_t_k"):
                result["temperature_k"] = max(result["temperature_k"], delta)
            if field == "cover":
                result["cover"] = max(result["cover"], delta)
        for field in PHASE:
            ca[field] += numeric(a, field)
            cr[field] += numeric(b, field)
            delta = abs(ca[field] - cr[field])
            result["phase_cumulative_by_field"][field] = max(
                result["phase_cumulative_by_field"].get(field, 0.0), delta)
            result["cumulative_phase_mm"] = max(result["cumulative_phase_mm"], delta)
    return result


def screen(delta: dict, ref_delta: dict, band: dict) -> str:
    if delta["status"] != "AVAILABLE" or ref_delta["status"] != "AVAILABLE":
        return "UNRESOLVED"
    keys = ["storage_mm", "temperature_k", "cover", "cumulative_phase_mm"]
    if any(ref_delta[key] > 0.1 * band[key] for key in keys):
        return "UNRESOLVED"
    return "PASS" if all(delta[key] <= band[key] for key in keys) else "FAIL"


def pareto(scales: list[int], costs: dict) -> list[int]:
    def vector(scale: int) -> list[float]:
        return [costs[str(scale)][regime]["medians"]["cpu_us_per_day"] for regime in REGIMES]

    def dominates(a: int, b: int) -> bool:
        av, bv = vector(a), vector(b)
        return all(x <= y for x, y in zip(av, bv)) and any(x < y for x, y in zip(av, bv))

    return [scale for scale in scales
            if not any(dominates(other, scale) for other in scales if other != scale)]


def main() -> None:
    protocol = json.loads((ART / "protocol.json").read_text())
    analysis = json.loads((ART / "analysis.json").read_text())
    index = json.loads((RESULTS / "index.json").read_text())
    custody = json.loads((ART / "custody.json").read_text())
    for item in custody["files"]:
        path = ART.parent / item["path"]
        require(sha(path) == item["sha256"], f"custody mismatch {item['path']}")

    require(index["cells"] == 98 == len(protocol["cells"]), "matrix cell count")
    require(len(index["rows"]) == 98, "index row count")
    rows = []
    status_counts = {"COMPLETE": 0, "TYPED_FAILURE": 0}
    completed_days = 0
    physical_rows = 0
    mass_max = source_mass_max = source_heat_max = energy_max = soil_max = phase_max = gross_max = 0.0
    min_snow = math.inf
    max_snow = -math.inf
    truncated_days = 0
    retained_event_records = 0
    creation_boundaries = exhaustion_boundaries = omitted_event_records = 0
    failure_map = []

    for position, name in enumerate(index["rows"]):
        row = json.loads((RESULTS / name).read_text())
        rows.append(row)
        require(row["index"] == position and row["cell"] == protocol["cells"][position], "cell order/identity")
        require(row["status"] in status_counts, "unexpected status")
        status_counts[row["status"]] += 1
        completed_days += row["completed_days"]
        require(row["completed_days"] == len(row["days"]), "completed day mismatch")

        stdout_lines = (RESULTS / name.replace(".json", ".stdout")).read_text().splitlines()
        stderr_text = (RESULTS / name.replace(".json", ".stderr")).read_text().strip()
        raw_days = [parse_fields(line, "daily_state ") for line in stdout_lines if line.startswith("daily_state ")]
        raw_events = [parse_fields(line, "event ") for line in stdout_lines if line.startswith("event ")]
        raw_headers = [parse_fields(line, "") for line in stdout_lines if line.startswith("regime_id=")]
        require(raw_days == row["days"] and raw_events == row["events"], f"raw/result parse drift {name}")
        require(len(raw_headers) == 1 and raw_headers[0] == row["header"], "raw/header parse drift")
        if row["status"] == "COMPLETE":
            require(row["returncode"] == 0 and not stderr_text, "complete process contract")
            require(row["completed_days"] == row["cell"]["days"], "incomplete successful cell")
        else:
            require(row["returncode"] == 1 and "typed_error=adaptive timestep below minimum" in stderr_text,
                    "typed MinStep failure contract")
            failure_map.append(dict(multiplier=row["cell"]["multiplier"],
                                    completed_days=row["completed_days"], error=stderr_text))

        if row["cell"]["lane"] == "timing":
            require(row["status"] == "COMPLETE", "timing cell failure")
            cpu = 1e6 * (row["user_cpu_s"] + row["system_cpu_s"]) / row["completed_days"]
            internal = float(row["header"]["internal_wall_ns"]) / 1000.0 / row["completed_days"]
            process = row["process_wall_ns"] / 1000.0 / row["completed_days"]
            for key, value in zip(METRICS, [cpu, internal, process]):
                require(close(value, row["cost"][key], 1e-10, 1e-12), f"cost reconstruction {key}")

        regime = "transition" if row["cell"]["regime"] == "chronology" else row["cell"]["regime"]
        base = initial(regime)
        base_joint = joint_h(base)
        base_soil = soil_h(base)
        previous = base
        previous_source_m = previous_source_h = previous_ext_h = previous_soil_h = 0.0
        for day_number, day in enumerate(row["days"]):
            if row["cell"]["regime"] != "chronology":
                previous = base
                previous_source_m = previous_source_h = previous_ext_h = previous_soil_h = 0.0
            physical_rows += 1
            require(int(day["day_index"]) == day_number and float(day["completed_seconds"]) == 86400.0,
                    "daily support")
            out = endpoint(day)
            snow = out["snow"]
            min_snow, max_snow = min(min_snow, snow), max(max_snow, snow)
            require(snow >= 0.0 and snow < 1.0, "snow bound")

            source_m = numeric(day, "source_mass")
            source_h_value = numeric(day, "source_heat_j_m2")
            ext_h = numeric(day, "external_heat_j_m2")
            soil_ledger = numeric(day, "soil_heat_j_m2")
            if row["cell"]["regime"] == "chronology":
                expected_dm = 0.000864
                expected_dh = CI * expected_dm * -5.0
                surface = 259_200.0 if day_number % 30 < 15 else -259_200.0
                expected_ext_increment = expected_dh + surface
            elif regime == "snow_free":
                expected_dm = expected_dh = 0.0
                expected_ext_increment = None
            else:
                expected_dm = 0.000648
                expected_dh = CI * (0.000432 * -8.0 + 0.000216 * -5.0)
                expected_ext_increment = None

            dm = source_m - previous_source_m
            dh = source_h_value - previous_source_h
            source_mass_max = max(source_mass_max, abs(dm - expected_dm))
            source_heat_max = max(source_heat_max, abs(dh - expected_dh))
            if expected_ext_increment is not None:
                require(close(ext_h - previous_ext_h, expected_ext_increment, 1e-4, 1e-11),
                        "chronology prescribed heat increment")

            total = out["snow"] + out["litter_ice"] + out["litter_liquid"]
            mass_residual = total - 0.8 - source_m
            mass_max = max(mass_max, abs(mass_residual))
            system_h = joint_h(out) + soil_h(out)
            energy_residual = system_h - (base_joint + base_soil) - ext_h
            energy_max = max(energy_max, abs(energy_residual))
            soil_residual = (soil_h(out) - base_soil) - soil_ledger
            soil_max = max(soil_max, abs(soil_residual))

            observed_phase = [numeric(day, key) for key in PHASE[:3]]
            reconstructed_phase = [out["snow"] - previous["snow"] - dm,
                                   out["litter_ice"] - previous["litter_ice"],
                                   out["litter_liquid"] - previous["litter_liquid"]]
            phase_max = max(phase_max, *(abs(a - b) for a, b in zip(observed_phase, reconstructed_phase)),
                            abs(sum(observed_phase)))
            gross_residual = ((out["litter_liquid"] - previous["litter_liquid"])
                              - (numeric(day, "gross_melt_mass") - numeric(day, "gross_refreeze_mass")))
            gross_max = max(gross_max, abs(gross_residual))

            records = int(day["event_records"])
            omitted = int(day["omitted_events"])
            creations = int(day["creation_boundaries"])
            exhaustions = int(day["exhaustion_boundaries"])
            total_events = creations + exhaustions
            require(records + omitted == total_events, "event total reconstruction")
            require((day["events_truncated"] == "true") == (omitted > 0), "event truncation flag")
            truncated_days += int(omitted > 0)
            retained_event_records += records
            creation_boundaries += creations
            exhaustion_boundaries += exhaustions
            omitted_event_records += omitted
            previous, previous_source_m, previous_source_h = out, source_m, source_h_value
            previous_ext_h, previous_soil_h = ext_h, soil_ledger

    require(status_counts == {"COMPLETE": 91, "TYPED_FAILURE": 7}, "study outcome counts")
    require(completed_days == physical_rows == 1692, "study completed-day total")
    require(index["complete"] == 91 and index["typed_failures"] == 7 and index["completed_days"] == 1692,
            "index summary")
    expected_failures = [(0.1, 0), (0.01, 0), (1, 0), (10, 0), (100, 0), (1000, 0), (10000, 30)]
    require([(x["multiplier"], x["completed_days"]) for x in failure_map] == expected_failures,
            "chronology failure map")
    require(mass_max < 2e-9 and source_mass_max < 2e-12 and source_heat_max < 2e-8,
            f"mass/source reconstruction tolerance {mass_max} {source_mass_max} {source_heat_max}")
    require(energy_max < 0.05 and soil_max < 0.05, "energy reconstruction tolerance")
    require(phase_max < 2e-9 and gross_max < 2e-9, "phase reconstruction tolerance")

    def selected(lane: str, regime: str, multiplier: float) -> list[dict]:
        return [row for row in rows if row["cell"]["lane"] == lane
                and row["cell"]["regime"] == regime and row["cell"]["multiplier"] == multiplier]

    references = {}
    reference_differences = {}
    for regime in [*REGIMES, "chronology"]:
        lane = "chronology" if regime == "chronology" else "reference"
        fine = selected(lane, regime, 0.01)[0]
        coarse = selected(lane, regime, 0.1)[0]
        references[regime] = fine["days"] if fine["status"] == "COMPLETE" else None
        coarse_days = coarse["days"] if coarse["status"] == "COMPLETE" else None
        reference_differences[regime] = difference(coarse_days, references[regime])

    costs = {}
    candidates = {}
    screen_summary = {}
    for scale in SCALES:
        costs[str(scale)] = {}
        candidates[str(scale)] = {"differences": {}, "screens": {}}
        for regime in REGIMES:
            trials = selected("timing", regime, scale)
            require(len(trials) == 3 and all(row["status"] == "COMPLETE" for row in trials), "timing triplet")
            first_days = [row["days"][0] for row in trials]
            require(first_days[0] == first_days[1] == first_days[2], "replicate state drift")
            costs[str(scale)][regime] = {
                "medians": {metric: statistics.median(row["cost"][metric] for row in trials)
                            for metric in METRICS},
                "ranges": {metric: [min(row["cost"][metric] for row in trials),
                                    max(row["cost"][metric] for row in trials)] for metric in METRICS},
            }
            candidates[str(scale)]["differences"][regime] = difference([first_days[0]], references[regime])
        chrono = selected("chronology", "chronology", scale)[0]
        chrono_days = chrono["days"] if chrono["status"] == "COMPLETE" else None
        candidates[str(scale)]["differences"]["chronology"] = difference(chrono_days, references["chronology"])
        for band in protocol["screens"]:
            by_regime = {regime: screen(candidates[str(scale)]["differences"][regime],
                                        reference_differences[regime], band)
                         for regime in [*REGIMES, "chronology"]}
            one_day = "FAIL" if "FAIL" in [by_regime[r] for r in REGIMES] else (
                "UNRESOLVED" if "UNRESOLVED" in [by_regime[r] for r in REGIMES] else "PASS")
            full = "FAIL" if "FAIL" in by_regime.values() else (
                "UNRESOLVED" if "UNRESOLVED" in by_regime.values() else "PASS")
            candidates[str(scale)]["screens"][band["name"]] = {
                "by_regime": by_regime, "one_day": one_day, "full_90day": full}

    for regime, reconstructed in reference_differences.items():
        reported = analysis["reference_differences"][regime]
        require(reconstructed["status"] == reported["status"], "reference status drift")
        if reconstructed["status"] == "AVAILABLE":
            for key in ["storage_mm", "temperature_k", "cover", "cumulative_phase_mm",
                        "max_water_error_percent"]:
                require(close(reconstructed[key], reported[key], 1e-15, 1e-12), f"reference delta {regime} {key}")

    for scale in SCALES:
        for regime in REGIMES:
            for metric in METRICS:
                require(close(costs[str(scale)][regime]["medians"][metric],
                              analysis["costs"][str(scale)][regime]["medians"][metric], 1e-12, 1e-12),
                        "analysis cost median drift")
            for key in ["storage_mm", "temperature_k", "cover", "cumulative_phase_mm",
                        "max_water_error_percent"]:
                require(close(candidates[str(scale)]["differences"][regime][key],
                              analysis["candidates"][str(scale)]["differences"][regime][key], 1e-15, 1e-12),
                        "analysis candidate difference drift")
        for band in protocol["screens"]:
            actual = candidates[str(scale)]["screens"][band["name"]]
            reported = analysis["candidates"][str(scale)]["screens"][band["name"]]
            require(all(actual[key] == reported[key] for key in ["by_regime", "one_day", "full_90day"]),
                    "analysis screen drift")

    frontiers = {}
    for band in protocol["screens"]:
        name = band["name"]
        one_day = [scale for scale in SCALES if candidates[str(scale)]["screens"][name]["one_day"] == "PASS"]
        full = [scale for scale in SCALES if candidates[str(scale)]["screens"][name]["full_90day"] == "PASS"]
        frontiers[name] = {"one_day": pareto(one_day, costs), "full_90day": pareto(full, costs)}
        require(frontiers[name] == analysis["frontiers"][name], "Pareto frontier drift")
        screen_summary[name] = {
            "one_day": {str(scale): candidates[str(scale)]["screens"][name]["one_day"] for scale in SCALES},
            "full_90day": {str(scale): candidates[str(scale)]["screens"][name]["full_90day"] for scale in SCALES},
        }

    output = {
        "verdict": "PASS",
        "evidence": "independent endpoint-ledger/raw/error/cost reconstruction",
        "study": {"cells": 98, "status_counts": status_counts, "completed_days": completed_days,
                  "failure_map": failure_map},
        "physical_reconstruction": {
            "rows_checked": physical_rows,
            "max_abs_mass_closure_kg_m2": mass_max,
            "max_abs_source_increment_kg_m2": source_mass_max,
            "max_abs_source_heat_increment_j_m2": source_heat_max,
            "max_abs_system_energy_closure_j_m2": energy_max,
            "max_abs_soil_ledger_closure_j_m2": soil_max,
            "max_abs_phase_reconstruction_kg_m2": phase_max,
            "max_abs_gross_liquid_reconstruction_kg_m2": gross_max,
            "snow_range_kg_m2": [min_snow, max_snow],
            "truncated_days": truncated_days,
            "retained_event_records": retained_event_records,
            "omitted_event_records": omitted_event_records,
            "creation_boundaries": creation_boundaries,
            "exhaustion_boundaries": exhaustion_boundaries,
        },
        "reference_status": {key: value["status"] for key, value in reference_differences.items()},
        "reference_numeric_differences": reference_differences,
        "candidate_numeric_differences": {
            scale: {
                regime: {key: value for key, value in delta.items()
                         if key in ["status", "storage_mm", "temperature_k", "cover",
                                    "cumulative_phase_mm", "max_water_error_percent"]}
                for regime, delta in entry["differences"].items()
            }
            for scale, entry in candidates.items()
        },
        "screens": screen_summary,
        "costs": costs,
        "frontiers": frontiers,
        "custody": {"protocol_sha256": sha(ART / "protocol.json"),
                    "analysis_sha256": sha(ART / "analysis.json"),
                    "results_index_sha256": sha(RESULTS / "index.json")},
    }
    (ART / "independent_reconstruction.json").write_text(json.dumps(output, indent=2) + "\n")
    print(json.dumps({"verdict": output["verdict"], "study": output["study"],
                      "physical_reconstruction": output["physical_reconstruction"],
                      "frontiers": frontiers}, indent=2))


if __name__ == "__main__":
    main()
