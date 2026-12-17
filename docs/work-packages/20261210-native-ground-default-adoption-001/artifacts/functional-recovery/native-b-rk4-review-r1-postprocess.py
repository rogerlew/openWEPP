#!/usr/bin/env python3
"""Diagnostic-only postprocessing for the review-gated GenericCold RK4 harness."""
import json
import math
import sys


def rows(path):
    for line in open(path, encoding="utf-8"):
        if line.startswith("RK4_TEMPORAL_SUPPORT_RAW="):
            yield from json.loads(line.split("=", 1)[1])


def reference(path):
    payload = json.load(open(path, encoding="utf-8"))
    return {name: {row["clock"]: row for row in payload[name]["clocks"]}
            for name in ("coarse", "fine")}


def denominator(fraction, exponent):
    if not (math.isfinite(fraction) and math.isfinite(exponent) and exponent > 0):
        raise ValueError("invalid reported cover denominator operands")
    return .5 * (math.cos(math.pi * (1 - max(fraction, 1e-6)) ** (1 / exponent)) + 1)


def main(raw_path, ref_path):
    refs = reference(ref_path)
    out = []
    for row in rows(raw_path):
        clock = row["clock"]
        ref = {name: values.get(clock) for name, values in refs.items()}
        result = {"clock": clock, "raw": row, "references": ref,
                  "qualification": "NOT_ASSESSED"}
        if row["endpoint_mass_kg_m2"] is None:
            result["inverse_cover"] = {"reason": "no endpoint inverse update", "denominator": None, "prediction": None}
        else:
            d = denominator(row["post_cover_fraction"], row["shape_exponent"])
            if not (math.isfinite(d) and d > 0):
                raise ValueError("nonpositive reconstructed denominator")
            # Holds D constant and excludes frost/cover variation by design.
            producer_pre = row["pre_mass_kg_m2"]
            reference_pre = ref["fine"]["snow_mass_kg_m2"] if ref["fine"] else None
            result["inverse_cover"] = {"producer_denominator_reconstructed": d,
                "reference_denominator": None, "predicted_history_difference": None if reference_pre is None else (producer_pre-reference_pre)/d,
                "actual_history_difference": None if ref["fine"] is None else row["post_cover_history_kg_m2"]-ref["fine"]["cover"]["history_kg_m2"],
                "remainder": None, "method": "constant-D mass-only diagnostic"}
        result["mass_reconstruction"] = row["pre_mass_kg_m2"] + (row["endpoint_mass_kg_m2"] or 0) + row["frost_kg_m2"] - row["sublimation_kg_m2"]
        out.append(result)
    json.dump(out, sys.stdout, indent=2, sort_keys=True)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
