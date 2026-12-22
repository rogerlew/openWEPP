#!/usr/bin/env python3
"""Independent exact-custody extension for the r12 bridge diagnostic.

This consumes only retained native-day JSON, its supplied V4 input, and the
named slope sources.  It deliberately has no HBP reader and no numerical
tolerance: each asserted receipt is a direct handoff/identity obligation.
"""
import argparse
import hashlib
import json
from pathlib import Path


def load(path):
    def no_dupes(pairs):
        out = {}
        for key, value in pairs:
            if key in out:
                raise ValueError(f"duplicate JSON key {key!r} in {path}")
            out[key] = value
        return out
    return json.loads(path.read_text(), object_pairs_hook=no_dupes)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def fail(report, message):
    report["status"] = "FAIL"
    report["failures"].append(message)


def zeroes(values):
    return all(value == 0.0 for value in values)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--native-days", type=Path, required=True)
    parser.add_argument("--input", type=Path, required=True)
    parser.add_argument("--slope-dir", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()

    supplied = load(args.input)
    root = args.native_days / str(supplied["lanes"][0]["initial"]["binding"]["run_id"])
    report = {
        "audit": "r12-native-erosion-bridge-v2-exact-receipt-custody",
        "scope": "intermediate raw native/erosion JSON only; HBP explicitly excluded",
        "status": "PASS",
        "failures": [],
        "input_sha256": digest(args.input),
        "source_hashes": {},
        "days": [],
        "limitations": [
            "This does not establish HBP framing, HBP provenance, receiver acceptance, or frozen-build custody.",
            "Per-class incoming mass is not emitted, so full per-class hill-chain mass closure remains unproved.",
            "The supplied V4 JSON contains management text but no decoded erosion-IC object; run-start IC values below are checked against the documented selected raw management tokens and the emitted first-day carry.",
        ],
    }
    lanes = supplied["lanes"]
    if len(lanes) != 2 or [lane["lane"]["lane_id"] for lane in lanes] != [0, 1]:
        fail(report, "input does not declare distinct ordered source lanes 0 and 1")
    expected_initial = []
    source_slopes = []
    for index, lane in enumerate(lanes):
        management = lane["vegetated"]["management_utf8"]
        # The selected initial scenario text names 175 mm since tillage and
        # has daydis 90; the native adapter converts only the former to metres.
        if "175 mm of rain since last tillage" not in management or "1.10000 0.20000 90 150" not in management:
            fail(report, f"lane {index}: selected management IC tokens not found")
        expected_initial.append({"rfcum_m": 0.175, "daydis": 90.0,
                                 "rill_width_m": 0.15, "ifrost": 0})
        slope = args.slope_dir / f"lane-{index}.slp"
        report["source_hashes"][str(slope)] = digest(slope)
        rows = [line.split() for line in slope.read_text().splitlines() if line.strip()]
        if len(rows) < 5 or float(rows[4][1]) != lane["hydraulics"]["subsurface"]["avg_slope_1"] or float(rows[4][3]) != lane["hydraulics"]["subsurface"]["avg_slope_1"]:
            fail(report, f"lane {index}: source slope endpoints do not equal supplied average slope")
        source_slopes.append(lane["hydraulics"]["subsurface"]["avg_slope_1"])

    previous_after = None
    previous_identity = None
    for day in (1, 2):
        erosion_path = root / "native-wave1-erosion" / f"day-{day}.json"
        pair_path = root / "connected-pair" / f"day-{day}.json"
        erosion, pair = load(erosion_path), load(pair_path)
        report["source_hashes"][str(erosion_path)] = digest(erosion_path)
        report["source_hashes"][str(pair_path)] = digest(pair_path)
        ident = erosion["identity"]
        if pair["identity"] != ident:
            fail(report, f"day {day}: connected-pair identity differs from erosion identity")
        if previous_identity is not None:
            if ident["day_ordinal"] != previous_identity["day_ordinal"] + 1 or ident["day_interval_id"] != previous_identity["day_interval_id"] + 1:
                fail(report, f"day {day}: nonconsecutive identity chronology")
        previous_identity = ident
        if len(erosion["source_lineage"]) != 2:
            fail(report, f"day {day}: source lineage does not have two lanes")
        for index, lane in enumerate(lanes):
            binding = lane["initial"]["binding"]
            lineage = erosion["source_lineage"][index]
            for key in ("area_id", "area_m2", "provider_id", "source_id", "tile_id"):
                if lineage.get(key) != binding.get(key):
                    fail(report, f"day {day} lane {index}: lineage {key} differs from supplied input")
            if pair["lane_bodies"][index]["binding"] != binding:
                fail(report, f"day {day} lane {index}: connected pair binding differs from supplied input")
        if erosion["source_lineage"][0]["area_id"] == erosion["source_lineage"][1]["area_id"] or erosion["source_lineage"][0]["provider_id"] == erosion["source_lineage"][1]["provider_id"]:
            fail(report, f"day {day}: distinct-lane proof missing (area or provider duplicated)")
        before, after = erosion["carries_before_day"], erosion["carries_after_day"]
        if day == 1 and before != expected_initial:
            fail(report, "day 1: carries_before_day differs from selected management IC")
        if previous_after is not None and before != previous_after:
            fail(report, f"day {day}: carries_before_day does not exactly equal prior carries_after_day")
        previous_after = after

        upper, lower, receipts = erosion["hours"]["upper"], erosion["hours"]["lower"], erosion["lower_received_inflow_operands"]
        if not (len(upper) == len(lower) == len(receipts) == 24):
            fail(report, f"day {day}: expected 24 upper, lower, and receipt entries")
            continue
        checked = {"qin_exact": 0, "qsout_exact": 0, "fractions_exact": 0,
                   "coefficients_exact": 0, "slopes_exact": 0, "lower_mass_exact": 0}
        for hour, (up, down, receipt) in enumerate(zip(upper, lower, receipts)):
            # INV-SED-016(b): receiver qin must be the prior erosion qout,
            # not merely a numerically-close independently recomputed value.
            if receipt["qin_m2_s"] != up["qout_m2_s"]:
                fail(report, f"day {day} hour {hour}: receipt qin != upper qout ({receipt['qin_m2_s']!r} != {up['qout_m2_s']!r})")
            else:
                checked["qin_exact"] += 1
            # The published state is already kg/m.  The source receipt builds
            # qsout from that per-width value / 3600; equivalently it is total
            # S/(fwidth*3600) after reconstructing total S.
            expected_qsout = up["exported_sediment_kg_m"] / 3600.0
            if receipt["qsout_kg_m_s"] != expected_qsout:
                fail(report, f"day {day} hour {hour}: receipt qsout != upper S/(fwidth*3600)")
            else:
                checked["qsout_exact"] += 1
            expected_fractions = up["exit_class_fractions"] if receipt["qin_m2_s"] > 0.0 else [0.0] * 5
            if expected_fractions is None:
                fail(report, f"day {day} hour {hour}: positive receipt qin has no upper exit fractions")
            elif receipt["exit_fractions"] != expected_fractions:
                fail(report, f"day {day} hour {hour}: receipt fractions differ from upper exit fractions/zero-flow rule")
            else:
                checked["fractions_exact"] += 1
            if receipt["prior_end_shear"] != up["end_shear_coefficients"] or receipt["prior_end_transport"] != up["end_transport_coefficients"]:
                fail(report, f"day {day} hour {hour}: receipt prior coefficients differ from upper end coefficients")
            else:
                checked["coefficients_exact"] += 1
            if receipt["prior_cnslp"] != source_slopes[0] or receipt["prior_slpend"] != source_slopes[0]:
                fail(report, f"day {day} hour {hour}: receipt slopes differ from upper source slope")
            else:
                checked["slopes_exact"] += 1
            if down["inflow_sediment_kg_m"] != up["exported_sediment_kg_m"]:
                fail(report, f"day {day} hour {hour}: lower inflow sediment differs from upper exported sediment")
            else:
                checked["lower_mass_exact"] += 1
        report["days"].append({"day": day, "identity": ident,
                               "carries_before_day": before, "carries_after_day": after,
                               "receipt_checks": checked})
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
