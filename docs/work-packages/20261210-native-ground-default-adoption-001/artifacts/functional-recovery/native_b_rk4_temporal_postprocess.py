#!/usr/bin/env python3
"""Fail-closed, diagnostic-only postprocessor for the GenericCold RK4 batch."""
import hashlib
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
INPUT = HERE / "native-b-cold-control-v2-hydraulic-r3.json"
OUTPUT = HERE / "native-b-original-cli-r1/native-days/20240501/lane-000/day-1.json"
REFERENCE = HERE / "native-b-history-carried-refinement-r2.log"
SOLVER = HERE.parents[4] / "crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs"
ARMS = {"baseline_60s": 60.0, "dyadic_1800_2048": 1800.0 / 2048.0, "dyadic_1800_4096": 1800.0 / 4096.0}
EXPECTED_SHA256 = {"original_input": "a16502c784db2123f97606e0d27908019e3c6f55720619516039442eb46a7f22", "original_output": "59bafa4cd4431738fdfd2e6c9f0bbc833b141f2367a28076426c1c845ce061dd", "reference": "2286fc14611711bb770f25d96e0d6c841e83836604b700b40fe8870f5bccd375", "solver": "f1fe08b4c115eb495bdc90af8f1c5b5ef7686fde731d110c6f26efdec7290496"}
CLOCKS, TOL, CAP = list(range(10, 16)), 1e-9, 1e8
ROW_KEYS = {"clock", "pre_mass_kg_m2", "post_mass_kg_m2", "pre_enthalpy_j_m2", "post_enthalpy_j_m2", "pre_age_days", "post_age_days", "pre_cover_fraction", "post_cover_fraction", "pre_cover_history_kg_m2", "post_cover_history_kg_m2", "pre_prior_drainage_kg_m2", "post_prior_drainage_kg_m2", "pre_shape_exponent", "shape_exponent", "pre_sigma_topo_m", "sigma_topo_m", "frost_kg_m2", "sublimation_kg_m2", "vapor_in_j_m2", "vapor_out_j_m2", "snow_sw_j_m2", "snow_lw_j_m2", "snow_sensible_j_m2", "snow_vapor_j_m2", "litter_lw_j_m2", "litter_sensible_j_m2", "contact_j_m2", "litter_enthalpy_j_m2", "soil_enthalpy_j_m2", "endpoint_mass_kg_m2", "endpoint_enthalpy_j_m2", "endpoint_seal", "accepted_pairs", "rejected_pairs", "accepted_support_min_s", "accepted_support_max_s"}

def require(ok, message):
    if not ok:
        raise ValueError(message)

def num(value, label):
    require(isinstance(value, (int, float)) and not isinstance(value, bool), f"{label}: number")
    value = float(value); require(math.isfinite(value), f"{label}: finite")
    return value

def finite(value, label="root"):
    if isinstance(value, dict):
        for key, item in value.items(): finite(item, f"{label}.{key}")
    elif isinstance(value, list):
        for index, item in enumerate(value): finite(item, f"{label}[{index}]")
    elif isinstance(value, (int, float)) and not isinstance(value, bool): num(value, label)

def digest(path): return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def custody(raw, ref, input_path, output, solver):
    paths = {"raw": raw, "reference": ref, "original_input": input_path, "original_output": output, "solver": solver, "postprocessor": __file__}
    hashes = {name: digest(path) for name, path in paths.items()}
    for name, expected in EXPECTED_SHA256.items(): require(hashes[name] == expected, f"frozen custody mismatch: {name}")
    return hashes

def denominator(fraction, exponent):
    fraction, exponent = num(fraction, "cover fraction"), num(exponent, "shape exponent")
    require(0.0 <= fraction <= 1.0 and exponent > 0.0, "invalid cover denominator operands")
    answer = .5 * (math.cos(math.pi * (1.0 - max(fraction, 1e-6)) ** (1.0 / exponent)) + 1.0)
    require(math.isfinite(answer) and answer > 0.0, "invalid reconstructed denominator")
    return answer

def load_raw(path):
    answer = []
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        if line.startswith("RK4_TEMPORAL_SUPPORT_RAW="):
            try: answer.append(json.loads(line.split("=", 1)[1]))
            except json.JSONDecodeError as error: raise ValueError("invalid raw JSON") from error
    require(answer, "missing raw envelopes")
    return answer

def references(path):
    try: payload = json.loads(Path(path).read_text(encoding="utf-8"))
    except json.JSONDecodeError as error: raise ValueError("invalid reference JSON") from error
    require(isinstance(payload, dict) and set(payload) >= {"coarse", "fine"}, "reference arms")
    answer = {}
    for name in ("coarse", "fine"):
        arm = payload[name]; require(isinstance(arm, dict) and isinstance(arm.get("clocks"), list), f"{name} clocks")
        finite(arm, name); rows = {}
        for row in arm["clocks"]:
            require(isinstance(row, dict) and isinstance(row.get("clock"), int) and not isinstance(row["clock"], bool), f"{name} clock type")
            clock = row["clock"]; require(clock not in rows and isinstance(row.get("cover"), dict), f"duplicate or bad {name} clock {clock}")
            for key in ("snow_mass_kg_m2", "snow_enthalpy_j_m2"): num(row.get(key), f"{name}.{clock}.{key}")
            if clock in CLOCKS:
                for key in ("age_moment_kg_day_m2", "litter_enthalpy_j_m2"): num(row.get(key), f"{name}.{clock}.{key}")
                require(isinstance(row.get("soil_enthalpy_j_m2"), list), f"{name}.{clock}.soil")
                for index, value in enumerate(row["soil_enthalpy_j_m2"]): num(value, f"{name}.{clock}.soil[{index}]")
            for key in ("fraction", "history_kg_m2", "prior_drainage_kg_m2", "shape_exponent", "sigma_topo_m"): num(row["cover"].get(key), f"{name}.{clock}.cover.{key}")
            rows[clock] = row
        require(set([9] + CLOCKS).issubset(rows), f"missing {name} reference clocks")
        answer[name] = rows
    return answer

def validate_row(row, cap):
    require(isinstance(row, dict) and set(row) == ROW_KEYS, "raw row schema")
    require(isinstance(row["clock"], int) and not isinstance(row["clock"], bool), "clock type")
    skipped = {"clock", "endpoint_seal", "endpoint_mass_kg_m2", "endpoint_enthalpy_j_m2", "accepted_pairs", "rejected_pairs", "soil_enthalpy_j_m2"}
    for key in ROW_KEYS - skipped: num(row[key], key)
    for key in ("accepted_pairs", "rejected_pairs"): require(isinstance(row[key], int) and not isinstance(row[key], bool) and row[key] >= 0, f"{key} type")
    require(isinstance(row["soil_enthalpy_j_m2"], list) and row["soil_enthalpy_j_m2"], "soil enthalpy vector")
    for index, value in enumerate(row["soil_enthalpy_j_m2"]): num(value, f"soil enthalpy[{index}]")
    require(row["accepted_pairs"] > 0 and 0 < row["accepted_support_min_s"] <= row["accepted_support_max_s"] <= cap, "mesh cap")
    seal, mass, enthalpy = row["endpoint_seal"], row["endpoint_mass_kg_m2"], row["endpoint_enthalpy_j_m2"]
    require(seal in {"positive", "zero", "null"}, "endpoint seal")
    if seal == "positive": require(num(mass, "endpoint mass") > 0 and math.isfinite(num(enthalpy, "endpoint enthalpy")), "positive endpoint payload")
    else: require(mass is None and enthalpy is None, f"{seal} endpoint payload")
    for key in ("pre_mass_kg_m2", "post_mass_kg_m2", "pre_enthalpy_j_m2", "post_enthalpy_j_m2", "pre_age_days", "post_age_days"): require(row[key] is not None, f"occupied {key}")
    denominator(row["post_cover_fraction"], row["shape_exponent"])

def arms(envelopes):
    require(len(envelopes) == 3, "exactly three arms required"); answer = {}
    for envelope in envelopes:
        require(isinstance(envelope, dict) and set(envelope) == {"arm", "cap_s", "clocks", "qualification"}, "raw arm schema")
        name = envelope["arm"]; require(name in ARMS and name not in answer and num(envelope["cap_s"], "arm cap") == ARMS[name], "arm/cap inventory")
        require(envelope["qualification"] == "NOT_ASSESSED" and isinstance(envelope["clocks"], list), "raw qualification/clocks")
        rows = {}; cap = ARMS[name]
        for row in envelope["clocks"]:
            validate_row(row, cap); clock = row["clock"]; require(clock in CLOCKS and clock not in rows, "clock inventory"); rows[clock] = row
        require(set(rows) == set(CLOCKS), "clock inventory"); answer[name] = rows
    require(set(answer) == set(ARMS), "arm inventory")
    return answer

def endpoint_expected(clock):
    receipt = clock["endpoint_receipt"]
    if receipt is None: return "null", None, None
    return ("positive", receipt["mass_kg_m2"], receipt["enthalpy_j_m2"]) if receipt["mass_kg_m2"] > 0 else ("zero", None, None)

def baseline(rows, output):
    for ordinal in CLOCKS:
        row, expected = rows[ordinal], output["cold_snow"]["clocks"][ordinal]
        for prefix, source in (("pre", expected["pre_snow"]), ("post", expected["post_snow"])):
            for raw_key, key in (("mass_kg_m2", "mass_kg_m2"), ("enthalpy_j_m2", "enthalpy_j_m2"), ("age_days", "age_days")): require(row[f"{prefix}_{raw_key}"] == source[key], f"baseline {ordinal} {prefix} {raw_key}")
        for prefix, source in (("pre", expected["pre_cover"]), ("post", expected["post_cover"])):
            for raw_key, key in (("cover_fraction", "fraction"), ("cover_history_kg_m2", "history_kg_m2")): require(row[f"{prefix}_{raw_key}"] == source[key], f"baseline {ordinal} {prefix} {raw_key}")
        for raw_key, source, key in (("pre_prior_drainage_kg_m2", expected["pre_cover"], "prior_drainage_kg_m2"), ("post_prior_drainage_kg_m2", expected["post_cover"], "prior_drainage_kg_m2"), ("pre_shape_exponent", expected["pre_cover"], "shape_exponent"), ("shape_exponent", expected["post_cover"], "shape_exponent"), ("pre_sigma_topo_m", expected["pre_cover"], "sigma_topo_m"), ("sigma_topo_m", expected["post_cover"], "sigma_topo_m")):
            require(row[raw_key] == source[key], f"baseline {ordinal} {raw_key}")
        snow, ground = expected["snow"], expected["ground"]
        for raw_key, key in (("frost_kg_m2", "frost_kg_m2"), ("sublimation_kg_m2", "sublimation_kg_m2"), ("vapor_in_j_m2", "vapor_in_j_m2"), ("vapor_out_j_m2", "vapor_out_j_m2"), ("snow_sw_j_m2", "sw_j_m2"), ("snow_lw_j_m2", "lw_j_m2"), ("snow_sensible_j_m2", "sensible_in_j_m2"), ("contact_j_m2", "contact_in_j_m2")): require(row[raw_key] == snow[key], f"baseline {ordinal} {raw_key}")
        require(abs(row["snow_vapor_j_m2"] - (snow["vapor_in_j_m2"] - snow["vapor_out_j_m2"])) <= 1e-6, f"baseline {ordinal} reconstructed snow vapor")
        require(row["litter_lw_j_m2"] == ground["ledger"]["q_lw_j_m2"] and row["litter_sensible_j_m2"] == -ground["ledger"]["sensible_j_m2"], f"baseline {ordinal} litter flux")
        require(row["litter_enthalpy_j_m2"] == ground["post_state"]["litter"]["enthalpy_j_m2"], f"baseline {ordinal} litter H")
        require(row["soil_enthalpy_j_m2"] == [layer["enthalpy_j_m2"] for layer in ground["post_state"]["soil"]], f"baseline {ordinal} soil H")
        require((row["endpoint_seal"], row["endpoint_mass_kg_m2"], row["endpoint_enthalpy_j_m2"]) == endpoint_expected(expected), f"baseline {ordinal} endpoint")

def comparison(row, ref, prior):
    answer = {"mass_delta": row["post_mass_kg_m2"] - ref["snow_mass_kg_m2"], "enthalpy_delta": row["post_enthalpy_j_m2"] - ref["snow_enthalpy_j_m2"], "age_moment_delta": row["post_mass_kg_m2"] * row["post_age_days"] - ref["age_moment_kg_day_m2"], "cover_fraction_delta": row["post_cover_fraction"] - ref["cover"]["fraction"], "history_delta": row["post_cover_history_kg_m2"] - ref["cover"]["history_kg_m2"], "litter_enthalpy_delta": row["litter_enthalpy_j_m2"] - ref["litter_enthalpy_j_m2"], "soil_enthalpy_delta": [a - b for a, b in zip(row["soil_enthalpy_j_m2"], ref["soil_enthalpy_j_m2"])], "reference_pre_mass": prior["snow_mass_kg_m2"]}
    require(len(row["soil_enthalpy_j_m2"]) == len(ref["soil_enthalpy_j_m2"]), "reference soil cardinality")
    if row["endpoint_seal"] == "null": answer["inverse_cover"] = {"applicable": False, "reason": "null_endpoint_no_inverse_update"}; return answer
    if row["endpoint_seal"] == "zero": answer["inverse_cover"] = {"applicable": False, "reason": "zero_endpoint_no_inverse_update"}; return answer
    pd, rd = denominator(row["post_cover_fraction"], row["shape_exponent"]), denominator(ref["cover"]["fraction"], ref["cover"]["shape_exponent"])
    endpoint_mass = row["endpoint_mass_kg_m2"]
    if ((row["pre_mass_kg_m2"] + endpoint_mass) / pd >= CAP
            or (prior["snow_mass_kg_m2"] + endpoint_mass) / rd >= CAP):
        answer["inverse_cover"] = {"applicable": False, "reason": "history_cap_inverse_inapplicable", "producer_denominator_reconstructed": pd, "reference_denominator_reconstructed": rd}
        return answer
    prediction = (row["pre_mass_kg_m2"] - prior["snow_mass_kg_m2"]) / pd
    answer["inverse_cover"] = {"applicable": True, "producer_denominator_reconstructed": pd, "reference_denominator_reconstructed": rd, "constant_d_prediction": prediction, "actual_minus_prediction_remainder": answer["history_delta"] - prediction}; return answer

def cumulative_comparisons(initial, final, refs):
    producer_change = final - initial
    reference_change = {name: values[15]["snow_mass_kg_m2"] - values[9]["snow_mass_kg_m2"] for name, values in refs.items()}
    return producer_change, reference_change, {name: producer_change - change for name, change in reference_change.items()}

def postprocess(raw_path, ref_path=REFERENCE, input_path=INPUT, output_path=OUTPUT, solver_path=SOLVER):
    hashes = custody(raw_path, ref_path, input_path, output_path, solver_path); refs = references(ref_path); produced = arms(load_raw(raw_path)); baseline(produced["baseline_60s"], json.loads(Path(output_path).read_text(encoding="utf-8"))); report = []
    for arm, rows in produced.items():
        initial, final, changes, final_deltas = rows[10]["pre_mass_kg_m2"], rows[15]["post_mass_kg_m2"], [], {}
        for clock in CLOCKS:
            row = rows[clock]; reconstructed = row["pre_mass_kg_m2"] + (row["endpoint_mass_kg_m2"] or 0.0) + row["frost_kg_m2"] - row["sublimation_kg_m2"]; residual = reconstructed - row["post_mass_kg_m2"]
            require(abs(residual) <= TOL, f"mass reconstruction clock {clock}")
            if clock > 10:
                prior = rows[clock - 1]
                for pre, post in (("pre_mass_kg_m2", "post_mass_kg_m2"), ("pre_enthalpy_j_m2", "post_enthalpy_j_m2"), ("pre_age_days", "post_age_days"), ("pre_cover_fraction", "post_cover_fraction"), ("pre_cover_history_kg_m2", "post_cover_history_kg_m2"), ("pre_prior_drainage_kg_m2", "post_prior_drainage_kg_m2"), ("pre_shape_exponent", "shape_exponent"), ("pre_sigma_topo_m", "sigma_topo_m")):
                    require(row[pre] == prior[post], f"producer chain {clock} {pre}")
            comparisons = {name: comparison(row, values[clock], values[clock - 1]) for name, values in refs.items()}; final_deltas = {name: data["mass_delta"] for name, data in comparisons.items()}; changes.append(math.fsum((row["endpoint_mass_kg_m2"] or 0.0, row["frost_kg_m2"], -row["sublimation_kg_m2"])))
            report.append({"arm": arm, "clock": clock, "mass_reconstruction": {"reconstructed_post_mass_kg_m2": reconstructed, "residual_kg_m2": residual}, "comparisons": comparisons, "qualification": "NOT_ASSESSED"})
        total = math.fsum(changes); residual = total - (final - initial); require(abs(residual) <= TOL, f"cumulative mass reconstruction {arm}")
        producer_change, reference_change, change_delta = cumulative_comparisons(initial, final, refs)
        report.append({"arm": arm, "cumulative_mass": {"sum_clock_changes_kg_m2": total, "producer_final_minus_initial_kg_m2": producer_change, "reference_final_minus_initial_kg_m2": reference_change, "reference_producer_change_delta_kg_m2": change_delta, "reference_final_mass_delta_kg_m2": final_deltas, "residual_kg_m2": residual}, "qualification": "NOT_ASSESSED"})
    return {"custody_sha256": hashes, "rows": report, "qualification": "NOT_ASSESSED"}

def main(argv):
    if len(argv) not in (2, 6): raise SystemExit(f"usage: {Path(argv[0]).name} RAW_LOG [REFERENCE INPUT OUTPUT SOLVER]")
    paths = argv[1:] if len(argv) == 6 else (argv[1], REFERENCE, INPUT, OUTPUT, SOLVER)
    json.dump(postprocess(*paths), sys.stdout, indent=2, sort_keys=True); sys.stdout.write("\n")

if __name__ == "__main__": main(sys.argv)
