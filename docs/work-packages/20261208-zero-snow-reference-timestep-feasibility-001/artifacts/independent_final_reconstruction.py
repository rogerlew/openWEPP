"""Independent reconstruction of the frozen 132-cell zero-snow study.

No study runner/analyzer code is imported. Raw streams, endpoint conservation,
reference legs, screens, costs, and Pareto membership are independently rebuilt.
"""
import hashlib
import json
import math
import statistics
from pathlib import Path

ART = Path(__file__).resolve().parent
RESULTS = ART / "results"
TF, CS, CI, CW, LF = 273.15, 2100.0, 2106.0, 4218.0, 333_600.0
CD, SOIL_C = 2600.1, 180_000.0
REGIMES = ["snow_free", "persistent_snow", "transition"]
METRICS = ["cpu_us_per_day", "internal_wall_us_per_day", "process_wall_us_per_day"]
PHASE = ["phase_s_delta", "phase_i_delta", "phase_l_delta",
         "gross_melt_mass", "gross_refreeze_mass"]


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def fields(line, prefix=""):
    require(line.startswith(prefix), "line prefix")
    return {token.split("=", 1)[0]: token.split("=", 1)[1]
            for token in line[len(prefix):].split() if "=" in token}


def number(row, key):
    result = float(row[key])
    require(math.isfinite(result), "non-finite " + key)
    return result


def close(a, b, absolute=1e-12, relative=2e-12):
    return abs(a - b) <= absolute + relative * max(abs(a), abs(b))


def initial(regime):
    if regime == "snow_free":
        return dict(snow=0.0, litter_ice=0.0, litter_liquid=0.8,
                    common_t_k=TF + 2.0, soil_t_k=TF + 1.0)
    return dict(snow=0.25, litter_ice=0.55, litter_liquid=0.0,
                common_t_k=TF - 2.0, soil_t_k=TF - 1.0)


def endpoint(day):
    return {key: number(day, key) for key in
            ["snow", "litter_ice", "litter_liquid", "common_t_k", "soil_t_k"]}


def total_h(row):
    t = row["common_t_k"]
    return (CS * row["snow"] * (t - TF) + CD * (t - TF)
            + CI * row["litter_ice"] * (t - TF)
            + row["litter_liquid"] * (LF + CW * (t - TF))
            + SOIL_C * (row["soil_t_k"] - TF))


def difference(candidate, reference):
    if candidate is None or reference is None:
        return {"status": "UNAVAILABLE"}
    require(len(candidate) == len(reference), "unmatched comparison support")
    result = dict(status="AVAILABLE", storage_mm=0.0, temperature_k=0.0,
                  cover=0.0, cumulative_phase_mm=0.0,
                  max_water_error_percent=0.0,
                  water_error_percent_by_field={}, by_field={},
                  phase_cumulative_by_field={})
    ca = {key: 0.0 for key in PHASE}
    cr = {key: 0.0 for key in PHASE}
    compare_fields = ["snow", "litter_liquid", "litter_ice", "common_t_k",
                      "soil_t_k", "cover", "wmax", "source_mass",
                      "source_heat_j_m2", "external_heat_j_m2",
                      "snow_surface_heat_j_m2", "soil_heat_j_m2", *PHASE]
    for a, b in zip(candidate, reference):
        denominator = 0.8 + number(b, "source_mass")
        for key in compare_fields:
            delta = abs(number(a, key) - number(b, key))
            result["by_field"][key] = max(result["by_field"].get(key, 0.0), delta)
            if key in ["snow", "litter_liquid"]:
                result["storage_mm"] = max(result["storage_mm"], delta)
            if key in ["snow", "litter_liquid", "litter_ice"]:
                percent = 100.0 * delta / denominator
                result["max_water_error_percent"] = max(result["max_water_error_percent"], percent)
                result["water_error_percent_by_field"][key] = max(
                    result["water_error_percent_by_field"].get(key, 0.0), percent)
            if key in ["common_t_k", "soil_t_k"]:
                result["temperature_k"] = max(result["temperature_k"], delta)
            if key == "cover":
                result["cover"] = max(result["cover"], delta)
        for key in PHASE:
            ca[key] += number(a, key)
            cr[key] += number(b, key)
            delta = abs(ca[key] - cr[key])
            result["phase_cumulative_by_field"][key] = max(
                result["phase_cumulative_by_field"].get(key, 0.0), delta)
            result["cumulative_phase_mm"] = max(result["cumulative_phase_mm"], delta)
    return result


def screen(delta, reference_legs, band):
    if delta["status"] != "AVAILABLE" or any(x["status"] != "AVAILABLE" for x in reference_legs):
        return "UNRESOLVED"
    keys = ["storage_mm", "temperature_k", "cover", "cumulative_phase_mm"]
    if any(leg[key] > 0.1 * band[key] for leg in reference_legs for key in keys):
        return "UNRESOLVED"
    return "PASS" if all(delta[key] <= band[key] for key in keys) else "FAIL"


def pareto(configurations, costs):
    def vector(config):
        return [costs[config][regime]["medians"]["cpu_us_per_day"] for regime in REGIMES]

    def dominates(a, b):
        av, bv = vector(a), vector(b)
        return all(x <= y for x, y in zip(av, bv)) and any(x < y for x, y in zip(av, bv))

    return [config for config in configurations
            if not any(dominates(other, config) for other in configurations if other != config)]


def main():
    protocol = json.loads((ART / "protocol.json").read_text())
    index = json.loads((RESULTS / "index.json").read_text())
    analysis = json.loads((ART / "analysis.json").read_text())
    custody = json.loads((ART / "custody.json").read_text())
    for item in custody["files"]:
        require(sha(ART.parent / item["path"]) == item["sha256"], "custody " + item["path"])
    prefix = json.loads((ART / "interrupted-prefix-identity.json").read_text())
    for item in prefix:
        require(sha(ART / item["path"]) == item["sha256"], "prefix " + item["path"])
    require(len(protocol["cells"]) == index["cells"] == len(index["rows"]) == 132,
            "study dimension")

    rows = []
    status_counts = {"COMPLETE": 0, "TYPED_FAILURE": 0}
    completed_days = 0
    maxima = dict(mass_kg_m2=0.0, source_mass_increment_kg_m2=0.0,
                  source_heat_increment_j_m2=0.0, prescribed_heat_increment_j_m2=0.0,
                  system_energy_j_m2=0.0, soil_ledger_j_m2=0.0,
                  phase_kg_m2=0.0, gross_liquid_kg_m2=0.0)
    event_totals = dict(creation_boundaries=0, exhaustion_boundaries=0,
                        retained_records=0, omitted_records=0, truncated_days=0)
    failure_map = []

    for position, name in enumerate(index["rows"]):
        row = json.loads((RESULTS / name).read_text())
        rows.append(row)
        require(row["index"] == position and row["cell"] == protocol["cells"][position],
                "cell identity/order")
        require(row["status"] in status_counts, "row status")
        status_counts[row["status"]] += 1
        completed_days += row["completed_days"]
        require(row["completed_days"] == len(row["days"]), "completed-day count")

        raw_lines = (RESULTS / name.replace(".json", ".stdout")).read_text().splitlines()
        raw_stderr = (RESULTS / name.replace(".json", ".stderr")).read_text()
        raw_days = [fields(line, "daily_state ") for line in raw_lines if line.startswith("daily_state ")]
        raw_events = [fields(line, "event ") for line in raw_lines if line.startswith("event ")]
        raw_headers = [fields(line) for line in raw_lines if line.startswith("regime_id=")]
        require(raw_days == row["days"] and raw_events == row["events"], "raw parse " + name)
        require(len(raw_headers) == 1 and raw_headers[0] == row["header"], "header parse " + name)
        if row["status"] == "COMPLETE":
            require(row["returncode"] == 0 and raw_stderr == "", "complete process contract")
            require(row["completed_days"] == row["cell"]["days"], "complete support")
        else:
            metadata = "trace_norm history_operand=shared_history_mass raw_wmax_fields=full_wmax,two_wmax\n"
            require(row["returncode"] == 1 and raw_stderr.startswith(metadata)
                    and "typed_error=adaptive timestep below minimum" in raw_stderr,
                    "typed failure contract")
            failure_map.append({"index": position,
                                "configuration": row["cell"]["configuration"],
                                "completed_days": row["completed_days"],
                                "stderr": raw_stderr.strip()})

        if row["cell"]["lane"] == "timing":
            require(row["status"] == "COMPLETE", "timing failure")
            cost = [(row["user_cpu_s"] + row["system_cpu_s"]) * 1e6 / row["completed_days"],
                    int(row["header"]["internal_wall_ns"]) / 1000.0 / row["completed_days"],
                    row["process_wall_ns"] / 1000.0 / row["completed_days"]]
            for metric, reconstructed in zip(METRICS, cost):
                require(close(reconstructed, row["cost"][metric], 1e-10, 1e-12),
                        "cost row " + metric)

        regime = "transition" if row["cell"]["regime"] == "chronology" else row["cell"]["regime"]
        base = initial(regime)
        base_h = total_h(base)
        base_soil = SOIL_C * (base["soil_t_k"] - TF)
        previous = base
        previous_source_m = previous_source_h = previous_ext_h = 0.0
        for day_index, day in enumerate(row["days"]):
            if row["cell"]["regime"] != "chronology":
                previous = base
                previous_source_m = previous_source_h = previous_ext_h = 0.0
            require(int(day["day_index"]) == day_index and number(day, "completed_seconds") == 86400.0,
                    "daily support")
            out = endpoint(day)
            source_m = number(day, "source_mass")
            source_h = number(day, "source_heat_j_m2")
            ext_h = number(day, "external_heat_j_m2")
            soil_ledger = number(day, "soil_heat_j_m2")
            dm = source_m - previous_source_m
            dh = source_h - previous_source_h
            if row["cell"]["regime"] == "chronology":
                expected_dm = 0.000864
                expected_dh = CI * expected_dm * -5.0
                surface = 259_200.0 if day_index % 30 < 15 else -259_200.0
                maxima["prescribed_heat_increment_j_m2"] = max(
                    maxima["prescribed_heat_increment_j_m2"],
                    abs((ext_h - previous_ext_h) - (surface + expected_dh)))
            elif regime == "snow_free":
                expected_dm = expected_dh = 0.0
            else:
                expected_dm = 0.000648
                expected_dh = CI * (0.000432 * -8.0 + 0.000216 * -5.0)
            maxima["source_mass_increment_kg_m2"] = max(
                maxima["source_mass_increment_kg_m2"], abs(dm - expected_dm))
            maxima["source_heat_increment_j_m2"] = max(
                maxima["source_heat_increment_j_m2"], abs(dh - expected_dh))
            total_mass = out["snow"] + out["litter_ice"] + out["litter_liquid"]
            maxima["mass_kg_m2"] = max(maxima["mass_kg_m2"], abs(total_mass - 0.8 - source_m))
            maxima["system_energy_j_m2"] = max(
                maxima["system_energy_j_m2"], abs(total_h(out) - base_h - ext_h))
            maxima["soil_ledger_j_m2"] = max(
                maxima["soil_ledger_j_m2"],
                abs(SOIL_C * (out["soil_t_k"] - TF) - base_soil - soil_ledger))
            phase = [number(day, key) for key in PHASE[:3]]
            reconstructed_phase = [out["snow"] - previous["snow"] - dm,
                                   out["litter_ice"] - previous["litter_ice"],
                                   out["litter_liquid"] - previous["litter_liquid"]]
            maxima["phase_kg_m2"] = max(maxima["phase_kg_m2"], abs(sum(phase)),
                                         *(abs(a - b) for a, b in zip(phase, reconstructed_phase)))
            maxima["gross_liquid_kg_m2"] = max(
                maxima["gross_liquid_kg_m2"],
                abs(out["litter_liquid"] - previous["litter_liquid"]
                    - (number(day, "gross_melt_mass") - number(day, "gross_refreeze_mass"))))
            creations = int(day["creation_boundaries"])
            exhaustions = int(day["exhaustion_boundaries"])
            retained = int(day["event_records"])
            omitted = int(day["omitted_events"])
            require(retained + omitted == creations + exhaustions, "event count")
            require((day["events_truncated"] == "true") == (omitted > 0), "event truncation")
            event_totals["creation_boundaries"] += creations
            event_totals["exhaustion_boundaries"] += exhaustions
            event_totals["retained_records"] += retained
            event_totals["omitted_records"] += omitted
            event_totals["truncated_days"] += int(omitted > 0)
            previous, previous_source_m, previous_source_h, previous_ext_h = (
                out, source_m, source_h, ext_h)

    require(status_counts == {"COMPLETE": 129, "TYPED_FAILURE": 3}, "study status counts")
    require(completed_days == 2817, "study completed days")
    require([(x["index"], x["configuration"], x["completed_days"]) for x in failure_map]
            == [(3, "r0", 0), (7, "r1", 0), (11, "r2", 0)], "failure map")
    require(maxima["mass_kg_m2"] < 2e-9 and maxima["system_energy_j_m2"] < 1e-3,
            "physical closure")
    require(maxima["phase_kg_m2"] < 2e-9 and maxima["gross_liquid_kg_m2"] < 2e-9,
            "phase closure")

    def select(lane, regime, configuration):
        return [row for row in rows if row["cell"]["lane"] == lane
                and row["cell"]["regime"] == regime
                and row["cell"]["configuration"] == configuration]

    references = {}
    reference_legs = {}
    for regime in [*REGIMES, "chronology"]:
        refs = {config: select("reference", regime, config)[0] for config in ["r0", "r1", "r2"]}
        references[regime] = refs["r2"]["days"] if refs["r2"]["status"] == "COMPLETE" else None
        reference_legs[regime] = {
            "r0-r1": difference(refs["r0"]["days"] if refs["r0"]["status"] == "COMPLETE" else None,
                                refs["r1"]["days"] if refs["r1"]["status"] == "COMPLETE" else None),
            "r1-r2": difference(refs["r1"]["days"] if refs["r1"]["status"] == "COMPLETE" else None,
                                refs["r2"]["days"] if refs["r2"]["status"] == "COMPLETE" else None),
        }

    configurations = [item["id"] for item in protocol["candidate_configurations"]]
    costs = {}
    candidates = {}
    for config in configurations:
        costs[config] = {}
        candidates[config] = {"differences": {}, "screens": {}}
        for regime in REGIMES:
            trials = select("timing", regime, config)
            require(len(trials) == 3 and all(x["status"] == "COMPLETE" for x in trials), "timing triplet")
            require(trials[0]["days"][0] == trials[1]["days"][0] == trials[2]["days"][0],
                    "timing state drift")
            costs[config][regime] = {
                "medians": {metric: statistics.median(row["cost"][metric] for row in trials)
                            for metric in METRICS},
                "ranges": {metric: [min(row["cost"][metric] for row in trials),
                                    max(row["cost"][metric] for row in trials)] for metric in METRICS},
            }
            candidates[config]["differences"][regime] = difference(
                [trials[0]["days"][0]], references[regime])
        chronology = select("chronology", "chronology", config)[0]
        candidates[config]["differences"]["chronology"] = difference(
            chronology["days"] if chronology["status"] == "COMPLETE" else None,
            references["chronology"])
        for band in protocol["screens"]:
            by_regime = {regime: screen(candidates[config]["differences"][regime],
                                        list(reference_legs[regime].values()), band)
                         for regime in [*REGIMES, "chronology"]}
            one_values = [by_regime[x] for x in REGIMES]
            one = "FAIL" if "FAIL" in one_values else (
                "UNRESOLVED" if "UNRESOLVED" in one_values else "PASS")
            all_values = list(by_regime.values())
            full = "FAIL" if "FAIL" in all_values else (
                "UNRESOLVED" if "UNRESOLVED" in all_values else "PASS")
            candidates[config]["screens"][band["name"]] = {
                "by_regime": by_regime, "one_day": one, "full_90day": full}

    for regime in [*REGIMES, "chronology"]:
        for pair in ["r0-r1", "r1-r2"]:
            ours = reference_legs[regime][pair]
            theirs = analysis["reference_differences"][regime][pair]
            require(ours["status"] == theirs["status"], "reference status")
            if ours["status"] == "AVAILABLE":
                for key in ["storage_mm", "temperature_k", "cover", "cumulative_phase_mm",
                            "max_water_error_percent"]:
                    require(close(ours[key], theirs[key], 1e-15, 1e-12), "reference arithmetic")
    for config in configurations:
        for regime in REGIMES:
            for metric in METRICS:
                require(close(costs[config][regime]["medians"][metric],
                              analysis["costs"][config][regime]["medians"][metric], 1e-12, 1e-12),
                        "cost median")
            ours = candidates[config]["differences"][regime]
            theirs = analysis["candidates"][config]["differences"][regime]
            for key in ["storage_mm", "temperature_k", "cover", "cumulative_phase_mm",
                        "max_water_error_percent"]:
                require(close(ours[key], theirs[key], 1e-15, 1e-12), "candidate arithmetic")
        for band in protocol["screens"]:
            ours = candidates[config]["screens"][band["name"]]
            theirs = analysis["candidates"][config]["screens"][band["name"]]
            require(all(ours[key] == theirs[key] for key in ["by_regime", "one_day", "full_90day"]),
                    "screen classification")

    frontiers = {}
    for band in protocol["screens"]:
        name = band["name"]
        one = [x for x in configurations if candidates[x]["screens"][name]["one_day"] == "PASS"]
        full = [x for x in configurations if candidates[x]["screens"][name]["full_90day"] == "PASS"]
        frontiers[name] = {"one_day": pareto(one, costs), "full_90day": pareto(full, costs)}
        require(frontiers[name] == analysis["frontiers"][name], "Pareto frontier")

    compact_differences = {
        config: {regime: {key: value for key, value in delta.items()
                          if key in ["status", "storage_mm", "temperature_k", "cover",
                                     "cumulative_phase_mm", "max_water_error_percent"]}
                 for regime, delta in item["differences"].items()}
        for config, item in candidates.items()
    }
    output = {
        "verdict": "PASS",
        "study": {"cells": 132, "status_counts": status_counts,
                  "completed_days": completed_days, "failure_map": failure_map,
                  "continuation": index["continuation"]},
        "maximum_abs_physical_residuals": maxima,
        "event_totals": event_totals,
        "reference_legs": reference_legs,
        "candidate_numeric_differences": compact_differences,
        "screens": {config: item["screens"] for config, item in candidates.items()},
        "costs": costs,
        "frontiers": frontiers,
        "hashes": {"protocol": sha(ART / "protocol.json"),
                   "results_index": sha(RESULTS / "index.json"),
                   "analysis": sha(ART / "analysis.json")},
    }
    (ART / "independent_final_reconstruction.json").write_text(json.dumps(output, indent=2) + "\n")
    print(json.dumps({"verdict": output["verdict"], "study": output["study"],
                      "maximum_abs_physical_residuals": maxima,
                      "event_totals": event_totals, "frontiers": frontiers}, indent=2))


if __name__ == "__main__":
    main()
