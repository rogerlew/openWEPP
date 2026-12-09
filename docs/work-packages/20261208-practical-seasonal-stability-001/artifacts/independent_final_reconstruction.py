"""Independent reconstruction of the practical seasonal-stability study.

This script imports neither the collector nor analyzer. It reparses the five new
and six reused raw trajectories, reconstructs physical closure for all 990 daily
rows, and recomputes every scientific comparison and classification.
"""
import hashlib
import itertools
import json
import math
from pathlib import Path

ART = Path(__file__).resolve().parent
ROOT = ART.parents[3]
RESULTS = ART / "results"
TF, CS, CI, CW, LF = 273.15, 2100.0, 2106.0, 4218.0, 333_600.0
CD, SOIL_C = 2600.1, 180_000.0
INITIAL = {
    "snow": 0.25,
    "litter_ice": 0.55,
    "litter_liquid": 0.0,
    "common_t_k": TF - 2.0,
    "soil_t_k": TF - 1.0,
}
STATE = ["snow", "litter_liquid", "litter_ice", "common_t_k", "soil_t_k", "cover"]
PHASE = ["phase_s_delta", "phase_i_delta", "phase_l_delta",
         "gross_melt_mass", "gross_refreeze_mass"]
METRICS = STATE + [x + "_daily_increment" for x in PHASE] + [
    x + "_cumulative_prefix" for x in PHASE]


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def parse_fields(line, prefix):
    require(line.startswith(prefix), "record prefix " + prefix)
    result = {}
    for token in line[len(prefix):].split():
        require("=" in token, "malformed token")
        key, value = token.split("=", 1)
        require(key not in result and value != "", "duplicate/empty token " + key)
        result[key] = value
    return result


def parse_stdout(path):
    days, events, header, state, ledgers = [], [], None, None, None
    for line in path.read_text().splitlines():
        if line.startswith("daily_state "):
            days.append(parse_fields(line, "daily_state "))
        elif line.startswith("event "):
            events.append(parse_fields(line, "event "))
        elif line.startswith("regime_id="):
            require(header is None, "duplicate header")
            header = parse_fields(line, "")
        elif line.startswith("state "):
            require(state is None, "duplicate state")
            state = parse_fields(line, "state ")
        elif line.startswith("ledgers "):
            require(ledgers is None, "duplicate ledgers")
            ledgers = parse_fields(line, "ledgers ")
        else:
            raise RuntimeError("unknown raw record " + line.split(maxsplit=1)[0])
    require(header is not None and state is not None and ledgers is not None,
            "missing terminal records")
    return days, events, header, state, ledgers


def number(row, key):
    value = float(row[key])
    require(math.isfinite(value), "nonfinite " + key)
    return value


def close(a, b, absolute=1e-12, relative=2e-12):
    return abs(a - b) <= absolute + relative * max(abs(a), abs(b))


def endpoint(day):
    return {key: number(day, key) for key in
            ["snow", "litter_ice", "litter_liquid", "common_t_k", "soil_t_k"]}


def total_h(row):
    t = row["common_t_k"]
    return (CS * row["snow"] * (t - TF) + CD * (t - TF)
            + CI * row["litter_ice"] * (t - TF)
            + row["litter_liquid"] * (LF + CW * (t - TF))
            + SOIL_C * (row["soil_t_k"] - TF))


def maxabs(a, b, key):
    require(len(a) == len(b), "unaligned comparison")
    return max(abs(number(x, key) - number(y, key)) for x, y in zip(a, b))


def prefix_maxabs(a, b, key):
    ca = cb = best = 0.0
    for x, y in zip(a, b):
        ca += number(x, key)
        cb += number(y, key)
        best = max(best, abs(ca - cb))
    return best


def metric_value(a, b, metric):
    if metric in STATE:
        return maxabs(a, b, metric)
    key = metric.removesuffix("_daily_increment").removesuffix("_cumulative_prefix")
    return maxabs(a, b, key) if metric.endswith("_daily_increment") else prefix_maxabs(a, b, key)


def shared_history(day_a, day_b):
    wa, wb = number(day_a, "wmax"), number(day_b, "wmax")
    sa, sb = number(day_a, "snow"), number(day_b, "snow")
    if wa == 0.0 or wb == 0.0:
        return 0.0
    ratio = min(sa / wa, sb / wb)
    return abs(wa * ratio - wb * ratio)


def comparison(a, b, protocol):
    require(a["status"] == b["status"] == "COMPLETE", "incomplete comparison")
    da, db = a["days"], b["days"]
    require(len(da) == len(db) == protocol["days"], "comparison support")

    def cycle(day):
        return {
            "state_signed": {key: number(da[day - 1], key) - number(db[day - 1], key)
                             for key in STATE},
            "phase_prefix_signed": {
                key: sum(number(x, key) for x in da[:day])
                - sum(number(x, key) for x in db[:day]) for key in PHASE},
        }

    covered_a = [number(x, "cover") >= protocol["covered_endpoint_threshold"] for x in da]
    covered_b = [number(x, "cover") >= protocol["covered_endpoint_threshold"] for x in db]
    truncated = any(x["events_truncated"] == "true" for x in da + db)
    result = {
        "status": "AVAILABLE",
        "metrics": {metric: metric_value(da, db, metric) for metric in METRICS},
        "cycle_ends": {str(day): cycle(day) for day in [30, 60, 90]},
        "final_signed": cycle(90),
        "raw_wmax_max_abs": maxabs(da, db, "wmax"),
        "shared_history_mass_consequence_max_abs": max(
            shared_history(x, y) for x, y in zip(da, db)),
        "cover_endpoint": {
            "reference_count": sum(covered_b),
            "candidate_count": sum(covered_a),
            "changed_days": [i for i, (x, y) in enumerate(zip(covered_a, covered_b)) if x != y],
            "classification": "MATCH" if covered_a == covered_b else "DISAGREE",
        },
        "subdaily_events": {
            "status": "UNRESOLVED_TRUNCATED" if truncated else "VISIBLE_NOT_ACCEPTANCE",
            "candidate_records": len(a["events"]),
            "reference_records": len(b["events"]),
        },
    }
    result["water_percent_max_known_initial_0p8mm"] = max(
        100.0 * abs(number(x, key) - number(y, key)) / (0.8 + number(y, "source_mass"))
        for x, y in zip(da, db) for key in ["snow", "litter_liquid", "litter_ice"])
    return result


def budget(protocol, metric):
    key = metric.removesuffix("_daily_increment").removesuffix("_cumulative_prefix")
    suffix = "_mm" if key in PHASE or key in {"snow", "litter_liquid", "litter_ice"} else ""
    return protocol["budgets"][key + suffix]


def grid_report(rows, reference, protocol):
    by = {(x["cell"]["multiplier"], x["cell"]["max_step_s"]): x for x in rows}
    edges = []
    for multiplier in [1e3, 1e4, 1e5]:
        for low, high in [(60, 225), (225, 900)]:
            edges.append({"axis": "cap", "from": [multiplier, low],
                          "to": [multiplier, high],
                          "comparison": comparison(by[(multiplier, high)],
                                                   by[(multiplier, low)], protocol)})
    for cap in [60, 225, 900]:
        for low, high in [(1e3, 1e4), (1e4, 1e5)]:
            edges.append({"axis": "multiplier", "from": [low, cap], "to": [high, cap],
                          "comparison": comparison(by[(high, cap)], by[(low, cap)], protocol)})
    labels = {metric: [] for metric in METRICS}
    for edge in edges:
        for metric, value in edge["comparison"]["metrics"].items():
            labels[metric].append({"edge": [edge["from"], edge["to"]],
                                   "label": "PLATEAU" if value == 0.0 else "CHANGE",
                                   "value": value})
    trends = []
    for axis, fixeds, levels in [
            ("cap", [1e3, 1e4, 1e5], [900, 225, 60]),
            ("multiplier", [60, 225, 900], [1e5, 1e4, 1e3])]:
        for fixed in fixeds:
            keys = [(fixed, value) if axis == "cap" else (value, fixed) for value in levels]
            comps = [comparison(by[key], reference, protocol) for key in keys]
            for metric in METRICS:
                values = [item["metrics"][metric] for item in comps]
                d1, d2 = values[1] - values[0], values[2] - values[1]
                if d1 * d2 < 0.0:
                    label = "REVERSAL"
                elif d1 == d2 == 0.0:
                    label = "EXACT_PLATEAU"
                elif d1 <= 0.0 and d2 <= 0.0:
                    label = "NONINCREASING_ERROR_ON_REFINEMENT"
                else:
                    require(d1 >= 0.0 and d2 >= 0.0, "unclassified grid trend")
                    label = "NONDECREASING_ERROR_ON_REFINEMENT"
                trends.append({"axis": axis, "fixed": fixed, "metric": metric,
                               "levels": levels, "E": values, "deltas": [d1, d2],
                               "label": label})
    return {"edges": edges, "metric_edge_labels": labels, "trends": trends,
            "interpretation": "Exact E-to-R three-level trend labels; no tolerance, fitted order, or continuum extrapolation."}


def compare_nested(ours, theirs, path="root"):
    require(type(ours) is type(theirs) or isinstance(ours, (int, float))
            and isinstance(theirs, (int, float)), "type mismatch " + path)
    if isinstance(ours, dict):
        require(set(ours) == set(theirs), "keys mismatch " + path)
        for key in ours:
            compare_nested(ours[key], theirs[key], path + "." + str(key))
    elif isinstance(ours, list):
        require(len(ours) == len(theirs), "length mismatch " + path)
        for index, (a, b) in enumerate(zip(ours, theirs)):
            compare_nested(a, b, path + f"[{index}]")
    elif isinstance(ours, float):
        require(close(ours, float(theirs), 2e-15, 2e-12), "float mismatch " + path)
    else:
        require(ours == theirs, "value mismatch " + path)


def main():
    protocol = json.loads((ART / "protocol.json").read_text())
    index = json.loads((RESULTS / "index.json").read_text())
    analysis = json.loads((ART / "analysis.json").read_text())
    custody = json.loads((ART / "custody.json").read_text())
    require(len(custody["files"]) == 29, "custody count")
    for item in custody["files"]:
        require(sha(ROOT / item["path"]) == item["sha256"], "custody " + item["path"])
    require(index["schema"] == protocol["schema"] and len(index["rows"]) == 11,
            "study dimension")
    require(not any("timing" in key.lower() and "population" not in key.lower()
                    for key in index if key != "fresh_timing_population"), "unexpected timing claim")

    maxima = {
        "mass_kg_m2": 0.0,
        "source_mass_increment_kg_m2": 0.0,
        "source_heat_increment_j_m2": 0.0,
        "prescribed_heat_increment_j_m2": 0.0,
        "system_energy_j_m2": 0.0,
        "soil_ledger_j_m2": 0.0,
        "phase_kg_m2": 0.0,
        "gross_liquid_kg_m2": 0.0,
        "terminal_source_mass_error_kg_m2": 0.0,
        "terminal_source_heat_error_j_m2": 0.0,
    }
    event_totals = {"creation_boundaries": 0, "exhaustion_boundaries": 0,
                    "retained_records": 0, "omitted_records": 0, "truncated_days": 0}
    rows = []
    input_hashes = {"custody": sha(ART / "custody.json"),
                    "protocol": sha(ART / "protocol.json"),
                    "results_index": sha(RESULTS / "index.json"),
                    "analysis": sha(ART / "analysis.json")}
    fresh_hashes = {}
    reused_hashes = {}
    max_endpoint_cover = 0.0
    base_h = total_h(INITIAL)
    base_soil = SOIL_C * (INITIAL["soil_t_k"] - TF)

    for position, (cell, retained) in enumerate(zip(protocol["cells"], index["rows"])):
        require(retained["cell"] == cell and retained["origin"] == cell["origin"],
                "cell identity/order")
        require(retained["status"] == "COMPLETE" and retained["returncode"] == 0,
                "cell completion")
        if cell["origin"] == "fresh":
            stem = RESULTS / cell["id"]
            raw_json = json.loads(stem.with_suffix(".json").read_text())
            require(raw_json == retained, "fresh index/json identity")
            stdout_path, stderr_path = stem.with_suffix(".stdout"), stem.with_suffix(".stderr")
            expected_argv = [str((ART.parent / protocol["binary"]).resolve()), "--regime",
                             protocol["regime"], "--iterations", str(protocol["days"]),
                             "--multiplier", str(cell["multiplier"]), "--max-step",
                             str(cell["max_step_s"])]
            require(retained["argv"] == expected_argv, "fresh argv")
            fresh_hashes[cell["id"]] = {kind: sha(stem.with_suffix("." + kind))
                                        for kind in ["json", "stdout", "stderr"]}
        else:
            prior = retained["prior"]
            stdout_path = ROOT / prior["stdout"]
            stderr_path = ROOT / prior["stderr"]
            json_path = ROOT / prior["json"]
            hashes = {"json": sha(json_path), "stdout": sha(stdout_path),
                      "stderr": sha(stderr_path)}
            require(hashes == prior["sha256"], "reused retained hashes")
            reused_hashes[cell["id"]] = hashes
            require(json.loads(json_path.read_text())["cell"]["configuration"] == cell["id"],
                    "reused configuration identity")
        require(stderr_path.read_text() == "", "nonempty successful stderr")
        raw_days, raw_events, raw_header, raw_state, raw_ledgers = parse_stdout(stdout_path)
        require(raw_days == retained["days"] and raw_events == retained["events"]
                and raw_header == retained["header"], "raw/index identity")
        require(len(raw_days) == 90 and raw_header["completed_days"] == "90", "daily support")
        require(float(raw_state["f"]) == number(raw_days[-1], "cover"), "terminal cover")
        require(float(raw_ledgers["source_mass"]) == number(raw_days[-1], "source_mass"),
                "terminal source ledger")

        retained = dict(retained)
        retained["days"], retained["events"] = raw_days, raw_events
        rows.append(retained)
        previous = dict(INITIAL)
        previous_source_m = previous_source_h = previous_ext_h = 0.0
        events_by_day = {day: [] for day in range(90)}
        for event in raw_events:
            events_by_day[int(event["day_index"])].append(event)
        checksum = 0
        for day_index, day in enumerate(raw_days):
            require(int(day["day_index"]) == day_index
                    and number(day, "completed_seconds") == 86400.0
                    and day["carried_state"] == "true", "daily support/order")
            out = endpoint(day)
            max_endpoint_cover = max(max_endpoint_cover, number(day, "cover"))
            source_m, source_h = number(day, "source_mass"), number(day, "source_heat_j_m2")
            ext_h, soil_h = number(day, "external_heat_j_m2"), number(day, "soil_heat_j_m2")
            dm, dh = source_m - previous_source_m, source_h - previous_source_h
            expected_dm = 0.000864
            expected_dh = CI * expected_dm * -5.0
            surface = 259_200.0 if day_index % 30 < 15 else -259_200.0
            maxima["source_mass_increment_kg_m2"] = max(
                maxima["source_mass_increment_kg_m2"], abs(dm - expected_dm))
            maxima["source_heat_increment_j_m2"] = max(
                maxima["source_heat_increment_j_m2"], abs(dh - expected_dh))
            maxima["prescribed_heat_increment_j_m2"] = max(
                maxima["prescribed_heat_increment_j_m2"],
                abs((ext_h - previous_ext_h) - (surface + expected_dh)))
            mass = out["snow"] + out["litter_ice"] + out["litter_liquid"]
            maxima["mass_kg_m2"] = max(maxima["mass_kg_m2"], abs(mass - 0.8 - source_m))
            maxima["system_energy_j_m2"] = max(
                maxima["system_energy_j_m2"], abs(total_h(out) - base_h - ext_h))
            maxima["soil_ledger_j_m2"] = max(
                maxima["soil_ledger_j_m2"],
                abs(SOIL_C * (out["soil_t_k"] - TF) - base_soil - soil_h))
            observed_phase = [number(day, key) for key in PHASE[:3]]
            reconstructed_phase = [out["snow"] - previous["snow"] - dm,
                                   out["litter_ice"] - previous["litter_ice"],
                                   out["litter_liquid"] - previous["litter_liquid"]]
            maxima["phase_kg_m2"] = max(
                maxima["phase_kg_m2"], abs(sum(observed_phase)),
                *(abs(x - y) for x, y in zip(observed_phase, reconstructed_phase)))
            maxima["gross_liquid_kg_m2"] = max(
                maxima["gross_liquid_kg_m2"],
                abs(out["litter_liquid"] - previous["litter_liquid"]
                    - (number(day, "gross_melt_mass")
                       - number(day, "gross_refreeze_mass"))))
            creation, exhaustion = int(day["creation_boundaries"]), int(day["exhaustion_boundaries"])
            retained_events, omitted = int(day["event_records"]), int(day["omitted_events"])
            require(retained_events == len(events_by_day[day_index])
                    and retained_events + omitted == creation + exhaustion, "event accounting")
            require((day["events_truncated"] == "true") == (omitted > 0), "truncation")
            event_totals["creation_boundaries"] += creation
            event_totals["exhaustion_boundaries"] += exhaustion
            event_totals["retained_records"] += retained_events
            event_totals["omitted_records"] += omitted
            event_totals["truncated_days"] += int(omitted > 0)
            checksum = (checksum * 0x517CC1B727220A95 + int(day["checksum"])) & ((1 << 64) - 1)
            previous, previous_source_m, previous_source_h, previous_ext_h = (
                out, source_m, source_h, ext_h)
        require(checksum == int(raw_header["checksum"]), "rolling checksum")
        maxima["terminal_source_mass_error_kg_m2"] = max(
            maxima["terminal_source_mass_error_kg_m2"], abs(previous_source_m - 0.07776))
        maxima["terminal_source_heat_error_j_m2"] = max(
            maxima["terminal_source_heat_error_j_m2"],
            abs(previous_source_h - CI * 0.07776 * -5.0))

    require(len(rows) == 11 and sum(len(x["days"]) for x in rows) == 990, "990-day support")
    require(maxima["mass_kg_m2"] < 2e-9 and maxima["system_energy_j_m2"] < 1e-3,
            "mass/energy closure")
    require(maxima["phase_kg_m2"] < 2e-9 and maxima["gross_liquid_kg_m2"] < 2e-9,
            "phase closure")

    by_id = {row["cell"]["id"]: row for row in rows}
    reference = by_id[protocol["reference"]["id"]]
    square = [by_id[key] for key in protocol["inner_square"]]
    pair_comparisons = [comparison(a, b, protocol) for a, b in itertools.combinations(square, 2)]
    spread = {metric: max(item["metrics"][metric] for item in pair_comparisons)
              for metric in METRICS}
    square_cover = "MATCH" if all(
        item["cover_endpoint"]["classification"] == "MATCH" for item in pair_comparisons
    ) else "UNRESOLVED"
    candidates = {}
    max_budget_fraction = {}
    for cell in protocol["cells"]:
        identifier = cell["id"]
        delta = comparison(by_id[identifier], reference, protocol)
        screens = {}
        fractions = {}
        for metric in METRICS:
            band = budget(protocol, metric)
            if spread[metric] > 0.2 * band:
                screens[metric] = "UNRESOLVED"
            else:
                screens[metric] = "PASS" if delta["metrics"][metric] + spread[metric] <= band else "FAIL"
            fractions[metric] = (delta["metrics"][metric] + spread[metric]) / band
        numeric = "UNRESOLVED" if "UNRESOLVED" in screens.values() else (
            "FAIL" if "FAIL" in screens.values() else "PASS")
        endpoint_status = ("UNRESOLVED" if square_cover == "UNRESOLVED"
                           else delta["cover_endpoint"]["classification"])
        combined = ("UNRESOLVED" if endpoint_status == "UNRESOLVED" or numeric == "UNRESOLVED"
                    else "FAIL" if endpoint_status == "DISAGREE" or numeric == "FAIL"
                    else "PASS")
        candidates[identifier] = {"E_vs_R": delta, "screens": screens,
                                  "numeric_stability": numeric,
                                  "endpoint_cover": endpoint_status,
                                  "combined_stability": combined}
        limiting = max(fractions, key=fractions.get)
        max_budget_fraction[identifier] = {"metric": limiting, "fraction": fractions[limiting]}

    reconstructed_analysis = {
        "schema": protocol["schema"],
        "reference_spread_U": spread,
        "inner_square_cover": square_cover,
        "candidates": candidates,
        "grid": grid_report(rows, reference, protocol),
        "timing": "No fresh timing population is constructed here; reused timing remains separate provenance only.",
    }
    compare_nested(reconstructed_analysis, analysis)
    require(all(item["combined_stability"] == "PASS" for item in candidates.values()),
            "combined candidate status")

    trend_counts = {}
    for item in reconstructed_analysis["grid"]["trends"]:
        trend_counts[item["label"]] = trend_counts.get(item["label"], 0) + 1
    endpoint_summary = {
        key: {"covered_days": value["E_vs_R"]["cover_endpoint"]["candidate_count"],
              "changed_days": value["E_vs_R"]["cover_endpoint"]["changed_days"]}
        for key, value in candidates.items()
    }
    covered_endpoint_count = sum(item["covered_days"] for item in endpoint_summary.values())
    cycle_summary = {
        key: value["E_vs_R"]["cycle_ends"] for key, value in candidates.items()
    }
    history_summary = {
        key: {"raw_wmax_max_abs": value["E_vs_R"]["raw_wmax_max_abs"],
              "shared_history_mass_consequence_max_abs":
                  value["E_vs_R"]["shared_history_mass_consequence_max_abs"]}
        for key, value in candidates.items()
    }
    selected_errors = {}
    for key in ["m1000000-c900", "m1000000-c3600"]:
        delta = candidates[key]["E_vs_R"]
        selected_errors[key] = {
            "max_store_mm": max(delta["metrics"][x]
                                for x in ["snow", "litter_liquid", "litter_ice"]),
            "max_temperature_k": max(delta["metrics"][x]
                                     for x in ["common_t_k", "soil_t_k"]),
            "cover": delta["metrics"]["cover"],
            "max_cumulative_phase_mm": max(
                delta["metrics"][x + "_cumulative_prefix"] for x in PHASE),
            "max_daily_phase_mm": max(
                delta["metrics"][x + "_daily_increment"] for x in PHASE),
            "max_water_difference_percent":
                delta["water_percent_max_known_initial_0p8mm"],
        }
    output = {
        "verdict": "PASS",
        "study": {"cells": 11, "fresh": 5, "reused": 6, "completed": 11,
                  "daily_rows": 990},
        "maximum_abs_physical_residuals": maxima,
        "event_totals": event_totals,
        "reference_spread_U": spread,
        "candidate_max_budget_fraction": max_budget_fraction,
        "endpoint_summary": endpoint_summary,
        "coverage": {"threshold": protocol["covered_endpoint_threshold"],
                     "covered_endpoint_count": covered_endpoint_count,
                     "max_endpoint_cover": max_endpoint_cover},
        "selected_candidate_errors": selected_errors,
        "cycle_end_differences": cycle_summary,
        "history_differences": history_summary,
        "trend_label_counts": trend_counts,
        "combined_status": {key: value["combined_stability"]
                            for key, value in candidates.items()},
        "hashes": input_hashes,
        "fresh_raw_hashes": fresh_hashes,
        "reused_raw_hashes": reused_hashes,
    }
    (ART / "independent_final_reconstruction.json").write_text(
        json.dumps(output, indent=2) + "\n")
    print(json.dumps({key: output[key] for key in [
        "verdict", "study", "maximum_abs_physical_residuals", "event_totals",
        "candidate_max_budget_fraction", "endpoint_summary", "trend_label_counts",
        "combined_status"]}, indent=2))


if __name__ == "__main__":
    main()
