#!/usr/bin/env python3
"""Diagnostic-only postprocessing for the review-gated GenericCold RK4 harness."""
import json
import math
import sys
import hashlib


ARMS = {"baseline_60s": 60.0, "dyadic_1800_2048": 1800.0 / 2048.0,
        "dyadic_1800_4096": 1800.0 / 4096.0}


def arms(path):
    for line in open(path, encoding="utf-8"):
        if line.startswith("RK4_TEMPORAL_SUPPORT_RAW="):
            yield json.loads(line.split("=", 1)[1])


def reference(path):
    payload = json.load(open(path, encoding="utf-8"))
    return {name: {row["clock"]: row for row in payload[name]["clocks"]}
            for name in ("coarse", "fine")}


def denominator(fraction, exponent):
    if not (math.isfinite(fraction) and math.isfinite(exponent) and exponent > 0):
        raise ValueError("invalid reported cover denominator operands")
    return .5 * (math.cos(math.pi * (1 - max(fraction, 1e-6)) ** (1 / exponent)) + 1)


def require(condition, message):
    if not condition:
        raise ValueError(message)


def main(raw_path, ref_path):
    refs = reference(ref_path)
    out = []
    raw_arms = list(arms(raw_path))
    require(len(raw_arms) == 3, "exactly three arms required")
    require({arm["arm"] for arm in raw_arms} == set(ARMS), "arm inventory")
    for arm in raw_arms:
        require(arm["cap_s"] == ARMS[arm["arm"]], "cap identity")
        rows = arm["clocks"]
        require([row["clock"] for row in rows] == list(range(10, 16)), "clock inventory")
        cumulative = []
        for row in rows:
            numeric = [value for key, value in row.items() if isinstance(value, (int, float))]
            require(all(math.isfinite(value) for value in numeric), "nonfinite raw operand")
            require(row["accepted_pairs"] > 0 and row["accepted_support_min_s"] <= row["accepted_support_max_s"] <= arm["cap_s"], "mesh custody")
            clock = row["clock"]
            comparisons = {}
            for name, values in refs.items():
                ref = values.get(clock)
                require(ref is not None, f"missing {name} clock")
                previous = values.get(clock - 1)
                require(previous is not None, f"missing {name} prior clock")
                comparisons[name] = {"mass_delta": row["post_mass_kg_m2"] - ref["snow_mass_kg_m2"], "history_delta": row["post_cover_history_kg_m2"] - ref["cover"]["history_kg_m2"], "reference_pre_mass": previous["snow_mass_kg_m2"]}
            reconstructed = row["pre_mass_kg_m2"] + (row["endpoint_mass_kg_m2"] or 0.0) + row["frost_kg_m2"] - row["sublimation_kg_m2"]
            require(abs(reconstructed - row["post_mass_kg_m2"]) <= 1e-9, "mass reconstruction")
            if row["endpoint_mass_kg_m2"] is None:
                inverse = {"applicable": False, "reason": f"{row['endpoint_seal']}_endpoint_no_inverse_update"}
            else:
                require(row["endpoint_mass_kg_m2"] > 0, "positive endpoint mass")
                producer_d = denominator(row["post_cover_fraction"], row["shape_exponent"])
                inverse = {"applicable": True, "producer_denominator_reconstructed": producer_d, "comparisons": {}}
                for name, comparison in comparisons.items():
                    reference_d = denominator(refs[name][clock]["cover"]["fraction"], refs[name][clock]["cover"]["shape_exponent"])
                    predicted = (row["pre_mass_kg_m2"] - comparison["reference_pre_mass"]) / producer_d
                    inverse["comparisons"][name] = {"reference_denominator_reconstructed": reference_d, "constant_d_prediction": predicted, "actual_minus_prediction_remainder": comparison["history_delta"] - predicted}
            out.append({"arm": arm["arm"], "clock": clock, "raw": row, "comparisons": comparisons, "mass_reconstruction": reconstructed, "inverse_cover": inverse, "qualification": "NOT_ASSESSED"})
            cumulative.append(reconstructed - row["pre_mass_kg_m2"])
        out.append({"arm": arm["arm"], "cumulative_mass_change": sum(cumulative), "qualification": "NOT_ASSESSED"})
    custody = {"raw_sha256": hashlib.sha256(open(raw_path,"rb").read()).hexdigest(), "reference_sha256": hashlib.sha256(open(ref_path,"rb").read()).hexdigest(), "postprocessor_sha256": hashlib.sha256(open(__file__,"rb").read()).hexdigest()}
    json.dump({"custody": custody, "rows": out, "qualification": "NOT_ASSESSED"}, sys.stdout, indent=2, sort_keys=True)


if __name__ == "__main__":
    if sys.argv[1:] == ["--selftest"]:
        for bad in [(False, "duplicate arm"), (False, "duplicate clock")]:
            try:
                require(*bad)
            except ValueError:
                pass
            else:
                raise AssertionError("corruption accepted")
        for fraction, exponent in [(float("nan"), 8.0), (0.1, 0.0)]:
            try:
                denominator(fraction, exponent)
            except ValueError:
                pass
            else:
                raise AssertionError("bad denominator accepted")
    else:
        main(sys.argv[1], sys.argv[2])
