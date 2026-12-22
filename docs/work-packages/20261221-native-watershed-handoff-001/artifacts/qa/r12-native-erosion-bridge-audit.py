#!/usr/bin/env python3
"""Independent bridge diagnostic for the frozen r12 native erosion JSON.

This is deliberately a JSON/fixture consumer, not an invocation of openWEPP.
It checks only operands represented by the durable native-day output and the
source slope files named by the frozen handoff.  In particular, inactive
sediment hours are allowed to publish zero qout while the hydraulic receipt
retains a (possibly tiny) physical surface/lateral water flux.
"""
import argparse
import hashlib
import json
import math
from pathlib import Path


def load(path):
    def no_dupes(pairs):
        out = {}
        for k, v in pairs:
            if k in out:
                raise ValueError(f"duplicate JSON key {k!r} in {path}")
            out[k] = v
        return out
    with path.open() as f:
        return json.load(f, object_pairs_hook=no_dupes)


def total(edges, kind, tag):
    return sum(e["mass_kg_m2"] for e in edges
               if e.get("kind") == kind and e.get("sink") == tag)


def near(a, b, scale=1.0, rel=2e-12):
    return abs(a - b) <= rel * max(scale, abs(a), abs(b), 1.0)


def slope_width(path, area):
    # Frozen WEPP slope line 3 carries the planform width; area / length is
    # independently required to equal it for these rectangular fixtures.
    lines = [x.split() for x in path.read_text().splitlines() if x.strip()]
    width, length = float(lines[2][1]), float(lines[3][1])
    if not near(width * length, area):
        raise ValueError(f"source geometry is not rectangular: {path}")
    return width


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--native-days", type=Path, required=True)
    p.add_argument("--handoff", type=Path, required=True)
    p.add_argument("--manifest", type=Path)
    p.add_argument("--out", type=Path, required=True)
    a = p.parse_args()
    handoff = load(a.handoff)
    lanes = handoff["lanes"]
    root = a.native_days / "2026122101"
    report = {"audit": "r12-native-erosion-bridge-v1", "status": "PASS", "days": [],
              "limitations": [
                  "No per-class incoming lower-lane sediment mass is emitted; class-level chain closure cannot be independently reconstructed.",
                  "No explicit sediment initial-state object is emitted; rfcum/daydis/rill-width initial values are only checked against the frozen fixture expectation.",
                  "Inactive sediment qout is intentionally not compared to hydraulic surface flux.",
              ]}
    widths = []
    for lane in lanes:
        area = lane["binding"]["area_m2"]
        slope = (a.handoff.parent / lane["slope_path"]).resolve()
        digest = hashlib.sha256(slope.read_bytes()).hexdigest()
        if digest != lane["slope_sha256"]:
            raise ValueError(f"slope digest mismatch: {slope}")
        widths.append(slope_width(slope, area))
    if a.manifest:
        manifest = load(a.manifest)
        report["manifest"] = {k: manifest.get(k) for k in ("source_commit", "binary_sha256", "input_checksums", "output_checksums")}
    prior_carries = None
    for day in (1, 2):
        pair = load(root / "connected-pair" / f"day-{day}.json")
        erosion = load(root / "native-wave1-erosion" / f"day-{day}.json")
        if len(erosion["hours"]["upper"]) != 24 or len(erosion["hours"]["lower"]) != 24:
            raise ValueError(f"day {day}: does not contain 24 upper/lower sediment states")
        for i, lane in enumerate(lanes):
            actual = erosion["source_lineage"][i]
            if actual["area_m2"] != lane["binding"]["area_m2"] or actual["area_id"] != lane["binding"]["area_id"]:
                raise ValueError(f"day {day}: source lineage lane {i} differs from frozen handoff")
        if erosion["supplied_v4_sha256"] != handoff["supplied_v4_sha256"]:
            raise ValueError(f"day {day}: V4 identity differs from frozen handoff")
        for i, classes in enumerate(erosion["per_ofe_particle_classes"]):
            if not classes or not near(sum(c["source_fraction"] for c in classes), 1.0):
                raise ValueError(f"day {day}: lane {i} particle source fractions are not normalized")
            if any(c["diameter_m"] <= 0.0 or c["specific_gravity"] <= 0.0 or c["fall_velocity_m_s"] < 0.0 for c in classes):
                raise ValueError(f"day {day}: lane {i} invalid particle source operand")
        if day == 1:
            # Prescribed before execution for this fixture.
            for carry in erosion["carries_after_day"]:
                if carry["daydis"] != 91 or carry["rill_width_m"] != .15:
                    raise ValueError("day 1 carry does not advance daydis from 90 or retain width .15")
            if erosion["carries_after_day"][1]["rfcum_m"] != .175:
                raise ValueError("lower rfcum should remain the frozen .175 m")
        if prior_carries is not None:
            for i in range(2):
                if erosion["identity"]["day_ordinal"] != day - 1:
                    raise ValueError("nonconsecutive day ordinal")
                # Day 2 output confirms the chain continues: daydis increments;
                # rill width and lower rfcum remain unchanged in this no-rain lane.
                if erosion["carries_after_day"][i]["daydis"] != prior_carries[i]["daydis"] + 1:
                    raise ValueError("daydis carry discontinuity")
                if erosion["carries_after_day"][i]["rill_width_m"] != prior_carries[i]["rill_width_m"]:
                    raise ValueError("rill-width carry discontinuity")
        prior_carries = erosion["carries_after_day"]
        metrics = {"surface_volume_m3": [0.0, 0.0], "terminal_lateral_m3": [0.0, 0.0],
                   "detachment_kg": [0.0, 0.0], "deposition_kg": [0.0, 0.0],
                   "exit_kg": [0.0, 0.0], "refused_quanta": 0, "active_qout_checks": 0}
        for h in range(24):
            for i, side in enumerate(("upper", "lower")):
                body = pair["lane_bodies"][i]
                hourly = body["diagnostics"]["hourly"][h]
                wb = body["diagnostics"]["wb14_partitions"][h]
                surface = (wb["runoff_kg_m2"] + total(hourly["edges"], "external_egress", "TopSaturation")) * body["binding"]["area_m2"] / 1000.0
                lateral = total(hourly["edges"], "external_egress", "Lateral") * body["binding"]["area_m2"] / 1000.0
                metrics["surface_volume_m3"][i] += surface
                metrics["terminal_lateral_m3"][i] += lateral
                sed = erosion["hours"][side][h]
                for x in (sed["exported_sediment_kg_m"], sed["inflow_sediment_kg_m"], sed["qout_m2_s"], sed["total_detachment_kg"], sed["total_deposition_kg"]):
                    if not math.isfinite(x):
                        raise ValueError(f"day {day} hour {h} {side}: non-finite sediment operand")
                metrics["detachment_kg"][i] += sed["total_detachment_kg"]
                metrics["deposition_kg"][i] += sed["total_deposition_kg"]
                metrics["exit_kg"][i] += sed["exported_sediment_kg_m"] * widths[i]
                metrics["refused_quanta"] += sed["flux_refused_quanta"]
                local_mass = (sed["exported_sediment_kg_m"] - sed["inflow_sediment_kg_m"]) * widths[i]
                if not near(sed["total_detachment_kg"] - sed["total_deposition_kg"], local_mass):
                    raise ValueError(f"day {day} hour {h} {side}: sediment D/P/flux closure failure")
                if sed["active"]:
                    expected_q = surface / widths[i] / 3600.0
                    if not near(sed["qout_m2_s"], expected_q, scale=expected_q):
                        raise ValueError(f"day {day} hour {h} {side}: active qout does not match WB14+TopSaturation surface receipt")
                    metrics["active_qout_checks"] += 1
                    fractions = sed["exit_class_fractions"]
                    if fractions is None:
                        raise ValueError(f"day {day} hour {h} {side}: active particle fractions missing")
                    fraction_sum = sum(fractions)
                    if not (near(fraction_sum, 0.0) or near(fraction_sum, 1.0)):
                        raise ValueError(f"day {day} hour {h} {side}: active particle fractions neither zero nor normalized")
                elif sed["exit_class_fractions"] is not None:
                    raise ValueError(f"day {day} hour {h} {side}: inactive fractions must be null")
            upper, lower = erosion["hours"]["upper"][h], erosion["hours"]["lower"][h]
            if not near(upper["exported_sediment_kg_m"] * widths[0], lower["inflow_sediment_kg_m"] * widths[1]):
                raise ValueError(f"day {day} hour {h}: upper/lower sediment handoff width scaling failure")
        report["days"].append({"day": day, "metrics": metrics,
                               "carries_after_day": erosion["carries_after_day"]})
    a.out.parent.mkdir(parents=True, exist_ok=True)
    a.out.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
