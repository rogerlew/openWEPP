#!/usr/bin/env python3
"""Independent public native-sink receipt accounting, SC-NATIVEGROUND-001 v35.

Evidence-only checker: signed postings and math.fsum, no engine imports.
Not a substitute for constitutive, schema, or production transaction gates.
Usage: .venv/bin/python reconstruct.py day-1.json [day-2.json ...]
"""
import argparse
import hashlib
import re
import json
import math
import sys
from pathlib import Path
from datetime import datetime, timedelta, timezone


class InvalidEvidence(ValueError):
    pass


class AuditUnavailable(ValueError):
    """Missing supplementary evidence is not a model-physics failure."""



def require(ok, label):
    if not ok:
        raise InvalidEvidence(label)


def require_evidence(ok, label):
    if not ok:
        raise AuditUnavailable(label)


def unique_object(pairs):
    obj = {}
    for key, value in pairs:
        require(key not in obj, f"duplicate JSON key: {key}")
        obj[key] = value
    return obj


def finite_tree(value):
    if isinstance(value, float):
        require(math.isfinite(value), "nonfinite number")
    elif isinstance(value, dict):
        for item in value.values():
            finite_tree(item)
    elif isinstance(value, list):
        for item in value:
            finite_tree(item)


def close(terms, energy=False, label="closure"):
    residual = math.fsum(terms)
    scale = math.fsum(abs(x) for x in terms)
    require(abs(residual) <= (1e-6 if energy else 1e-9) + 1e-8 * scale,
            f"{label}: residual={residual:.17g}, scale={scale:.17g}")
    return residual, scale


def same(value, expected, label, roundoff=0.0):
    # Exact custody by default; only summed results accept an explicitly
    # operation-count-derived rounding bound, never a physical tolerance.
    require(abs(value - expected) <= roundoff,
            f"{label}: reported={value:.17g}, rebuilt={expected:.17g}, roundoff={roundoff:.17g}")


def ordered_binary64_fold(values):
    """Reproduce published Rust += custody; physical closure still uses fsum."""
    total = 0.0
    for value in values:
        total = total + value
    return total


def sum_roundoff(scale, operand_count):
    # Two summation paths, each bounded by at most two additions/subtractions
    # per operand plus endpoint/phase bookkeeping. Every rounding error is at
    # most one ULP of the uncancelled magnitude scale. This conservative bound
    # is separate from the physical conservation limit.
    return (4 * operand_count + 16) * math.ulp(scale)


def identity(sink):
    binding, day, sid = sink["binding"], sink["identity"], sink["sink_id"]
    d = day["day_ordinal"]
    require(type(d) is int and 0 <= d < (2**64 - 1) // 86400, "day range")
    require(sid == dict(run_id=binding["run_id"], lane_id=0, day_ordinal=d,
                        day_interval_id=d+1), "sink identity")
    for key in ("source_id", "provider_id", "tile_id", "area_id"):
        require(day[key] == binding[key], f"day {key}")
    require(day["day_interval_id"] == d+1 and day["start_epoch_s"] == d*86400 and
            day["end_epoch_s"] == (d+1)*86400, "day interval/support")
    require(binding["calendar"] == "proleptic_gregorian_utc", "calendar")
    epoch = datetime.fromisoformat(binding["epoch_utc"].replace("Z", "+00:00"))
    require(epoch.tzinfo == timezone.utc and epoch.hour == epoch.minute == epoch.second ==
            epoch.microsecond == 0, "UTC epoch midnight")
    require(day["utc_date"] == (epoch + timedelta(days=d)).date().isoformat(), "UTC date")
    return binding, day


def rain_custody(binding, day, h, request, rain, ledger, accepted_steps):
    for key in ("source_id", "provider_id", "tile_id", "area_id", "run_id"):
        require(rain[key] == binding[key], f"rain {key}")
    for key in ("day_ordinal", "utc_date"):
        require(rain[key] == day[key], f"rain {key}")
    start = day["start_epoch_s"] + h*3600
    require(rain["hour_ordinal"] == h and rain["start_epoch_s"] == start and
            rain["end_epoch_s"] == start+3600, "rain time support")
    require(request["start_epoch_s"] == start and request["duration_s"] == 3600,
            "request time support")
    for key in ("provider_id", "area_id"):
        require(request[key] == request["boundary"][key] == binding[key], f"request {key}")
    require(request["forcing"]["rain_kg_m2_s"] == 0, "duplicate raw rain")
    require(rain["phase"] == rain["caloric_profile"] == "liquid_v1", "rain profile")
    require(rain["rain_rate_kg_m2_s"] >= 0 and rain["mass_kg_m2"] ==
            rain["rain_rate_kg_m2_s"]*3600, "rain rate/mass")
    if rain["mass_kg_m2"] == 0:
        require(rain["enthalpy_j_m2"] == ledger["rain_mass_in_kg_m2"] ==
                ledger["rain_energy_in_j_m2"] == 0, "zero rain receipt/ledger")
    else:
        if accepted_steps is None:
            raise AuditUnavailable("positive-rain audit needs bound accepted-piece evidence")
        require(type(accepted_steps) is int and 0 < accepted_steps <= 2**64-1,
                "accepted piece count domain")
        # Each accepted leaf divides supplied M/H by 3600, multiplies by its
        # support and participates in the binary receipt-addition tree. Allow
        # also support subtraction/addition: eight roundings per leaf plus 32
        # fixed operations conservatively covers these paths. A rounding is
        # bounded by one ULP at the uncancelled supplied/accumulated magnitude.
        # Counts are final accepted_steps, never rejected proposal work.
        operations = 8*accepted_steps + 32
        if operations * 2**-53 >= 1:
            raise AuditUnavailable("accepted piece count cannot support finite roundoff bound")
        for raw, accumulated in ((rain["mass_kg_m2"], ledger["rain_mass_in_kg_m2"]),
                                 (rain["enthalpy_j_m2"], ledger["rain_energy_in_j_m2"])):
            magnitude = max(abs(raw), abs(accumulated))
            bound = operations * math.ulp(magnitude) / (1 - operations * 2**-53)
            same(accumulated, raw, "rain receipt/ledger", roundoff=bound)


def edge_topology(edge, n):
    kind = edge["kind"]
    mass = edge["mass_kg_m2"]
    require(mass >= 0 if kind == "external_ingress" else mass > 0, "edge mass domain")
    if kind == "external_ingress":
        require(edge["donor_lineage"] == "native-wb14-ingress", "ingress lineage")
        require(edge["donor_debit_mass_kg_m2"] is None and
                edge["donor_debit_enthalpy_j_m2"] is None, "ingress donor custody")
    elif kind == "external_egress":
        donor, destination = edge["donor_layer"], edge["sink"]
        require(destination in ("BottomPercolation", "TileDrain", "Lateral", "TopSaturation"),
                "plant-free external sink")
        require((destination != "BottomPercolation" or donor == n-1) and
                (destination != "TopSaturation" or donor == 0), "egress topology")
        require(edge["donor_lineage"] == f"soil-layer:{donor}" and
                edge["receiver_lineage"] == f"native-hydraulic-{destination}", "egress lineage")
        require(edge["receiver_credit_mass_kg_m2"] is None and
                edge["receiver_credit_enthalpy_j_m2"] is None, "egress receiver custody")
    else:
        source, donor, receiver = edge["source"], edge["donor_layer"], edge["receiver_layer"]
        require((source == "Percolation" and receiver == donor+1) or
                (source == "NativePoreCap" and donor > 0 and receiver == donor-1), "internal topology")
        require(edge["donor_lineage"] == f"native-hydraulic-{source}-donor:{donor}" and
                edge["receiver_lineage"] == f"native-hydraulic-{source}-receiver:{receiver}", "internal lineage")


def stores(state):
    owners = [state["litter"], *state["soil"]]
    require(len(owners) > 1, "empty soil column")
    for owner in owners:
        for name in ("total_water_kg_m2", "liquid_kg_m2", "ice_kg_m2"):
            require(owner[name] >= 0, f"negative {name}")
        close([owner["total_water_kg_m2"], -owner["liquid_kg_m2"],
               -owner["ice_kg_m2"]], label="owner phase partition")
    return {key: math.fsum(o[key] for o in owners) for key in
            ("total_water_kg_m2", "liquid_kg_m2", "ice_kg_m2", "enthalpy_j_m2")}


def check(sink, seen_receipts=None, piece_counts=None):
    finite_tree(sink)
    require(sink["schema"] == "openwepp.native-daily-sink" and sink["version"] == 1,
            "wrong native sink schema")
    binding, day = identity(sink)
    require(piece_counts is None or len(piece_counts) == 24, "piece evidence cardinality")
    hourly = sink["diagnostics"]["hourly"]
    parts = sink["diagnostics"]["wb14_partitions"]
    require(all(len(v) == 24 for v in (hourly, parts, sink["requests"],
                                      sink["rain_receipts"])), "hour cardinality")
    first, last = stores(sink["initial_state"]), stores(sink["final_state"])
    n = len(sink["initial_state"]["soil"])
    require(all(len(state["soil"]) == n for state in
                [sink["final_state"], *(r["pre_state"] for r in hourly),
                 *(r["post_state"] for r in hourly)]), "state layer cardinality")
    require(all(v == 0 for k, v in sink["authoritative"].items() if k.startswith("plant_export_")),
            "nonzero plant-free export")
    # All postings use positive values for stock increases, negative for losses.
    posting = {key: [] for key in ("mass", "liquid", "ice", "energy")}
    totals = {key: [] for key in sink["authoritative"]}
    phases = {"melt": [], "freeze": []}
    previous = sink["initial_state"]
    ids = set() if seen_receipts is None else seen_receipts.copy()
    ledger_map = {
        "liquid_in_kg_m2": ("vapor_liquid_mass_in_kg_m2", 1, ("mass", "liquid")),
        "liquid_out_kg_m2": ("vapor_liquid_mass_out_kg_m2", -1, ("mass", "liquid")),
        "ice_in_kg_m2": ("vapor_ice_mass_in_kg_m2", 1, ("mass", "ice")),
        "ice_out_kg_m2": ("vapor_ice_mass_out_kg_m2", -1, ("mass", "ice")),
        "rain_mass_in_kg_m2": ("rain_mass_in_kg_m2", 1, ("mass", "liquid")),
        "drain_mass_out_kg_m2": ("floor_drain_mass_out_kg_m2", -1, ("mass", "liquid")),
        "liquid_energy_in_j_m2": ("liquid_energy_in_j_m2", 1, ("energy",)),
        "liquid_energy_out_j_m2": ("liquid_energy_out_j_m2", -1, ("energy",)),
        "ice_energy_in_j_m2": ("ice_energy_in_j_m2", 1, ("energy",)),
        "ice_energy_out_j_m2": ("ice_energy_out_j_m2", -1, ("energy",)),
        "rain_energy_in_j_m2": ("rain_energy_in_j_m2", 1, ("energy",)),
        "drain_energy_out_j_m2": ("floor_drain_energy_out_j_m2", -1, ("energy",)),
        "q_sw_j_m2": ("q_sw_j_m2", 1, ("energy",)),
        "q_lw_j_m2": ("q_lw_j_m2", 1, ("energy",)),
        "sensible_j_m2": ("sensible_j_m2", -1, ("energy",)),
    }
    for h, (receipt, partition, request, rain) in enumerate(zip(
            hourly, parts, sink["requests"], sink["rain_receipts"])):
        ordinal = sink["sink_id"]["day_ordinal"]
        interval = 24 * ordinal + h + 1
        require(receipt["hour_ordinal"] == partition["hour_ordinal"] == h,
                "hour ordering")
        require(receipt["interval_id"] == request["interval_id"] ==
                rain["interval_id"] == interval, "interval custody")
        require(receipt["receipt_id"] == rain["receipt_id"] and
                receipt["receipt_id"] not in ids, "receipt custody/replay")
        ids.add(receipt["receipt_id"])
        require(receipt["pre_state"] == previous, "hour state discontinuity")
        stores(receipt["pre_state"])
        stores(receipt["post_state"])
        previous = receipt["post_state"]
        require(receipt["snow_contact_out_j_m2"] == 0, "unsupported snow contact")
        ledger = receipt["ledger"]
        rain_custody(binding, day, h, request, rain, ledger,
                     None if piece_counts is None else piece_counts[h])
        local = [{axis: [] for axis in posting} for _ in range(n + 1)]
        for name, (aggregate, sign, axes) in ledger_map.items():
            value = ledger[name]
            totals[aggregate].append(value)
            for axis in axes:
                posting[axis].append(sign * value)
                local[0][axis].append(sign * value)
        for phase in phases:
            values = [ledger[f"litter_{phase}_kg_m2"]]
            for prefix in ("soil", "transport_soil"):
                vector = receipt[f"{prefix}_{phase}_kg_m2"]
                require(len(vector) == n, "phase layer cardinality")
                values.extend(vector)
            require(all(v >= 0 for v in values), "negative gross phase change")
            phases[phase].extend(values)
            sign = 1 if phase == "melt" else -1
            local[0]["liquid"].append(sign * values[0])
            local[0]["ice"].append(-sign * values[0])
            for layer in range(n):
                amounts = [receipt[f"{prefix}_{phase}_kg_m2"][layer]
                           for prefix in ("soil", "transport_soil")]
                local[layer + 1]["liquid"].extend(sign * x for x in amounts)
                local[layer + 1]["ice"].extend(-sign * x for x in amounts)
        for direction in ("in", "out"):
            # NativeGround closure explicitly admits 1e-6 J/m2 diagnostic
            # reassociation error (native_ground.rs:4808-4811). This diagnostic
            # is non-additive and never becomes a global balance operand.
            require(abs(ledger[f"vapor_energy_{direction}_j_m2"] -
                        ledger[f"liquid_energy_{direction}_j_m2"] -
                        ledger[f"ice_energy_{direction}_j_m2"]) <= 1e-6,
                    "vapor diagnostic")
        top = [receipt["top_litter_debit_j_m2"], receipt["top_soil_credit_j_m2"]]
        close(top, True, "top conductive pairing")
        posting["energy"].extend(-x for x in top)
        local[0]["energy"].append(-top[0])
        local[1]["energy"].append(-top[1])
        donors, receivers = (receipt["internal_owner_debits_j_m2"],
                             receipt["internal_receiver_credits_j_m2"])
        require(len(donors) == len(receivers) == n - 1, "face cardinality")
        for face, (debit, credit) in enumerate(zip(donors, receivers)):
            close([debit, credit], True, "internal conductive pairing")
            posting["energy"].extend([-debit, -credit])
            local[face + 1]["energy"].append(-debit)
            local[face + 2]["energy"].append(-credit)
        for edge in receipt["edges"]:
            edge_topology(edge, n)
            kind = edge["kind"]
            require(kind in ("external_ingress", "external_egress", "internal"),
                    "edge kind")
            for index in ("donor_layer", "receiver_layer"):
                if index in edge:
                    require(0 <= edge[index] < n, "edge index")
            if kind == "internal":
                require(edge["donor_layer"] != edge["receiver_layer"], "self edge")
                sides = [("donor_debit", "internal_debit", -1),
                         ("receiver_credit", "internal_credit", 1)]
            elif kind == "external_ingress":
                sides = [("receiver_credit", "external_ingress", 1)]
            else:
                sides = [("donor_debit", "external_egress", -1)]
            for side, aggregate, sign in sides:
                for unit, field, axes in (("kg_m2", "mass", ("mass", "liquid")),
                                          ("j_m2", "enthalpy", ("energy",))):
                    value = edge[f"{side}_{field}_{unit}"]
                    require(value == edge[f"{field}_{unit}"], "gross edge custody")
                    target = "energy" if field == "enthalpy" else "mass"
                    totals[f"{aggregate}_{target}_{unit}"].append(value)
                    for axis in axes:
                        posting[axis].append(sign * value)
                        layer = edge["donor_layer" if side == "donor_debit" else "receiver_layer"]
                        local[layer + 1][axis].append(sign * value)
            if kind == "external_egress" and edge["sink"] == "Plant":
                for unit, field in (("kg_m2", "mass"), ("j_m2", "energy")):
                    value = edge[f"{'enthalpy' if field == 'energy' else field}_{unit}"]
                    for side in ("debit", "credit"):
                        totals[f"plant_export_{field}_{side}_{unit}"].append(value)
        before = [receipt["pre_state"]["litter"], *receipt["pre_state"]["soil"]]
        after = [receipt["post_state"]["litter"], *receipt["post_state"]["soil"]]
        for owner, (pre, post) in enumerate(zip(before, after)):
            for axis, field in (("mass", "total_water_kg_m2"), ("liquid", "liquid_kg_m2"),
                                ("ice", "ice_kg_m2"), ("energy", "enthalpy_j_m2")):
                close([post[field], -pre[field], *(-x for x in local[owner][axis])],
                      axis == "energy", f"hour {h} owner {owner} {axis}")
        for unit, energy in (("kg_m2", False), ("j_m2", True)):
            close([partition[f"ingress_{unit}"], -partition[f"infiltration_{unit}"],
                   -partition[f"retention_{unit}"]], energy, "WB14 partition")
            drain = "drain_energy_out_j_m2" if energy else "drain_mass_out_kg_m2"
            close([ledger[drain], -partition[f"ingress_{unit}"],
                   -partition[f"runoff_{unit}"]], energy, "floor partition")
    require(previous == sink["final_state"], "final state discontinuity")
    for name, values in totals.items():
        same(sink["authoritative"][name], ordered_binary64_fold(values), name)
    melt, freeze = (math.fsum(phases[p]) for p in ("melt", "freeze"))
    for phase in phases:
        expected = ordered_binary64_fold(r["ledger"][f"litter_{phase}_kg_m2"] +
                        ordered_binary64_fold(r[f"soil_{phase}_kg_m2"]) +
                        ordered_binary64_fold(r[f"transport_soil_{phase}_kg_m2"]) for r in hourly)
        same(sink["diagnostics"][f"gross_{phase}_kg_m2"], expected, phase)
    for direction in ("in", "out"):
        key = f"vapor_energy_{direction}_j_m2"
        same(sink["diagnostics"][key], ordered_binary64_fold(r["ledger"][key] for r in hourly), key)
    result = {}
    for axis, field in (("mass", "total_water_kg_m2"), ("liquid", "liquid_kg_m2"),
                        ("ice", "ice_kg_m2"), ("energy", "enthalpy_j_m2")):
        values = posting[axis]
        residual = math.fsum([last[field], -first[field], *(-x for x in values)])
        scale = math.fsum(abs(x) for x in values)
        if axis == "energy":
            scale += math.fsum(abs(o[field]) for state in
                (sink["initial_state"], sink["final_state"])
                for o in [state["litter"], *state["soil"]])
        else:
            scale += abs(first[field]) + abs(last[field])
        if axis in ("liquid", "ice"):
            residual += (-melt + freeze) if axis == "liquid" else (melt - freeze)
            scale += abs(melt) + abs(freeze)
        limit = (1e-6 if axis == "energy" else 1e-9) + 1e-8 * scale
        require(abs(residual) <= limit, f"daily {axis} closure: {residual} > {limit}")
        unit = "j_m2" if axis == "energy" else "kg_m2"
        same(sink["residuals"][f"{axis}_{unit}"], residual, f"{axis} residual", roundoff=sum_roundoff(scale, len(values) + 2*n + 6))
        same(sink["residuals"][f"{axis}_scale_{unit}"], scale, f"{axis} scale",
             roundoff=sum_roundoff(scale, len(values) + 2*n + 6))
        result[axis] = {"residual": residual, "scale": scale, "limit": limit}
    if seen_receipts is not None:
        seen_receipts.update(ids)
    return result


def load_evidence(path, expected_source):
    try:
        evidence = json.loads(Path(path).read_text(), object_pairs_hook=unique_object)
        require_evidence(type(evidence) is dict and set(evidence) ==
                         {"schema", "version", "source_commit", "sinks"}, "piece evidence top-level shape")
        require_evidence(evidence["schema"] == "openwepp.native-piece-count-audit" and
                         type(evidence["version"]) is int and evidence["version"] == 1, "piece evidence schema")
        require_evidence(expected_source is not None and re.fullmatch(r"[0-9a-f]{40}", expected_source) and
                         evidence["source_commit"] == expected_source, "piece evidence source")
        require_evidence(type(evidence["sinks"]) is list and bool(evidence["sinks"]), "piece evidence sinks")
        for entry in evidence["sinks"]:
            require_evidence(type(entry) is dict and set(entry) == {"sink_sha256", "sink_id", "hourly"},
                             "piece evidence entry shape")
            require_evidence(type(entry["sink_sha256"]) is str and
                             re.fullmatch(r"[0-9a-f]{64}", entry["sink_sha256"]), "piece evidence digest")
            sid = entry["sink_id"]
            require_evidence(type(sid) is dict and set(sid) ==
                             {"run_id", "lane_id", "day_ordinal", "day_interval_id"}, "piece evidence sink identity shape")
            require_evidence(all(type(v) is int and 0 <= v <= 2**64-1 for v in sid.values()) and
                             sid["lane_id"] == 0 and sid["day_interval_id"] > 0, "piece evidence sink identity domain")
            require_evidence(type(entry["hourly"]) is list and len(entry["hourly"]) == 24,
                             "piece evidence hourly shape")
            for item in entry["hourly"]:
                require_evidence(type(item) is dict and set(item) ==
                                 {"hour_ordinal", "interval_id", "accepted_steps"}, "piece evidence hour shape")
                require_evidence(all(type(v) is int and 0 <= v <= 2**64-1 for v in item.values()) and
                                 item["hour_ordinal"] < 24 and item["interval_id"] > 0 and
                                 item["accepted_steps"] > 0, "piece evidence hour domain")
        hashes = [entry["sink_sha256"] for entry in evidence["sinks"]]
        require_evidence(len(hashes) == len(set(hashes)), "duplicate piece evidence sink")
        return evidence
    except AuditUnavailable:
        raise
    except (OSError, KeyError, IndexError, TypeError, ValueError) as error:
        raise AuditUnavailable(f"malformed or unreadable piece evidence: {error}") from error


def main(paths, evidence_path=None, expected_source=None):
    require(bool(paths), "supply at least one native daily sink JSON path")
    evidence = None if evidence_path is None else load_evidence(evidence_path, expected_source)
    previous = None
    ids = set()
    for path in paths:
        raw = Path(path).read_bytes()
        sink = json.loads(raw, object_pairs_hook=unique_object)
        counts = None
        if evidence is not None:
            digest = hashlib.sha256(raw).hexdigest()
            entries = [entry for entry in evidence["sinks"] if entry["sink_sha256"] == digest]
            if not entries:
                raise AuditUnavailable(f"piece evidence not bound to exact sink bytes: {path}")
            entry = entries[0]
            require_evidence(entry["sink_id"] == sink["sink_id"] and len(entry["hourly"]) == 24,
                    "piece evidence day identity")
            counts = []
            for h, item in enumerate(entry["hourly"]):
                require_evidence(item["hour_ordinal"] == h and item["interval_id"] ==
                        24*sink["sink_id"]["day_ordinal"]+h+1, "piece evidence interval identity")
                require_evidence(type(item["accepted_steps"]) is int and 0 < item["accepted_steps"] <= 2**64-1,
                        "piece evidence count")
                counts.append(item["accepted_steps"])
        result = check(sink, ids, counts)
        if previous is not None:
            require(previous["binding"] == sink["binding"], "cross-day binding")
            require(previous["final_state"] == sink["initial_state"], "cross-day stores")
            require(previous["sink_id"]["day_ordinal"] + 1 ==
                    sink["sink_id"]["day_ordinal"], "cross-day ordinal")
        previous = sink
        print(json.dumps({"path": path, "status": "PASS", "reconstruction": result}))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--evidence", help="accepted-piece audit sidecar; mandatory for positive rain")
    parser.add_argument("--source-commit", help="expected source commit bound in the evidence")
    parser.add_argument("paths", nargs="+")
    args = parser.parse_args()
    try:
        main(args.paths, args.evidence, args.source_commit)
    except AuditUnavailable as error:
        print(f"AUDIT UNAVAILABLE: {error}", file=sys.stderr)
        sys.exit(2)
    except (InvalidEvidence, KeyError, IndexError, OverflowError, TypeError, ValueError, OSError) as error:
        print(f"FAIL: {error}", file=sys.stderr)
        sys.exit(1)
