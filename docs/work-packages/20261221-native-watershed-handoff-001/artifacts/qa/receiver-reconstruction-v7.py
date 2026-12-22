#!/usr/bin/env python3
"""Fail-closed, QA-only reconstruction of the experimental receiver receipt.

This is deliberately an independent consumer of the receipt, decoded HBP report,
profile/source bytes, and public ``chanwb`` Parquet.  It is not a routing model
and it must not be used to manufacture a receipt when one is absent.

Authority: SC-ROUTE-001 INV-ROUTE-015/019/021 and TOL-ROUTE-006..009.
"""
import argparse
import hashlib
import json
import math
import re
import struct
from pathlib import Path


class AuditError(ValueError):
    pass


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def need(obj, keys, where):
    missing = [key for key in keys if key not in obj]
    if missing:
        raise AuditError(f"{where}: missing {', '.join(missing)}")


def number(value, where, *, nonnegative=False):
    if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value):
        raise AuditError(f"{where}: finite numeric value required")
    if nonnegative and value < 0.0:
        raise AuditError(f"{where}: nonnegative value required")
    return float(value)


def close_volume(left, right, where, operands=()):
    # TOL-ROUTE-009: max(1e-9 m3, 1e-12 of largest finite volume operand).
    # The relative branch is scaled only by the physical volume operands, not
    # their aggregate side of a closure equation.
    scale = max((abs(value) for value in operands), default=max(abs(left), abs(right)))
    tolerance = max(1.0e-9, 1.0e-12 * scale)
    if abs(left - right) > tolerance:
        raise AuditError(f"{where}: {left!r} != {right!r} beyond TOL-ROUTE-009 ({tolerance:g})")


def close_mass(left, right, where, daily=False):
    tolerance = 1.0e-9  # TOL-ROUTE-006 and TOL-ROUTE-007, both kg.
    if abs(left - right) > tolerance:
        code = "TOL-ROUTE-007" if daily else "TOL-ROUTE-006"
        raise AuditError(f"{where}: {left!r} != {right!r} beyond {code}")


def source_roughness(receiver_chn, profile):
    """Read the uniquely matching slope/width/n row, rather than trust receipt n."""
    slope, width = profile["channel_slope"], profile["channel_bottom_width_m"]
    rows = []
    for line in receiver_chn.read_text(encoding="utf-8").splitlines():
        nums = [float(x) for x in re.findall(r"[-+]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?", line)]
        if len(nums) == 3 and nums[0] == slope and nums[1] == width and nums[2] > 0.0:
            rows.append(nums[2])
    if len(rows) != 1:
        raise AuditError("receiver.chn: expected one source slope/width/roughness row")
    return rows[0]


def rectangular_area(q, width, roughness, slope):
    """Independent bisection solve of Q=(1/n) A R^(2/3) sqrt(S)."""
    if q == 0.0:
        return 0.0
    def discharge(depth):
        area = width * depth
        radius = area / (width + 2.0 * depth)
        return area * radius ** (2.0 / 3.0) * math.sqrt(slope) / roughness
    lo, hi = 0.0, 1.0
    while discharge(hi) < q:
        hi *= 2.0
        if hi > 1.0e6:
            raise AuditError("Manning depth bracket failed")
    for _ in range(128):
        mid = (lo + hi) / 2.0
        if discharge(mid) < q:
            lo = mid
        else:
            hi = mid
    return width * ((lo + hi) / 2.0)


def parquet_rows(path):
    try:
        import pyarrow.parquet as pq
    except ImportError as exc:
        raise AuditError("pyarrow is required to independently read public Parquet") from exc
    table = pq.read_table(path)
    return [{str(key): value for key, value in row.items()} for row in table.to_pylist()]


def field(row, name):
    if name not in row:
        raise AuditError(f"public chanwb: missing {name!r} column")
    return number(row[name], f"public chanwb.{name}", nonnegative=True)


def matching_public_rows(path, profile, dates):
    rows = parquet_rows(path)
    result = []
    for date in dates:
        year, month, day = (int(piece) for piece in date.split("-"))
        matched = [row for row in rows if row.get("year") == year and row.get("month") == month
                   and row.get("day_of_month") == day and row.get("Elmt_ID") == profile["structure_element_id"]
                   and row.get("Chan_ID") == profile["channel_id"]]
        if len(matched) != 1:
            raise AuditError(f"public chanwb: expected exactly one receiver row for {date}, got {len(matched)}")
        result.append(matched[0])
    return result


def hbp_days(report, dates):
    if report.get("status") != "PASS":
        raise AuditError("HBP oracle report is not PASS")
    result = {}
    for day in report.get("days", []):
        identity = json.loads(day["identity"])
        date = identity["lower"]["utc_date"]
        if date in result:
            raise AuditError(f"HBP report duplicates {date}")
        result[date] = day
    if set(result) != set(dates):
        raise AuditError("HBP report day set does not match receiver profile")
    return result


def exact_f64(left, right, where):
    """Compare public JSON numbers by their IEEE-754 binary64 representation."""
    if isinstance(left, bool) or isinstance(right, bool) or not isinstance(left, (int, float)) or not isinstance(right, (int, float)):
        raise AuditError(f"{where}: binary64 numeric value required")
    if not math.isfinite(left) or not math.isfinite(right) or struct.pack("<d", float(left)) != struct.pack("<d", float(right)):
        raise AuditError(f"{where}: binary64 mismatch")


def exact_f64_array(actual, expected, where):
    if not isinstance(actual, list) or len(actual) != len(expected):
        raise AuditError(f"{where}: fixed scalar-array cardinality mismatch")
    for index, (left, right) in enumerate(zip(actual, expected, strict=True)):
        exact_f64(left, right, f"{where}[{index}]")


def audit_refusal_join(receipt_day, hbp_day, date):
    """Require a date-bound receiver projection of every decoded HBP refusal."""
    actual = receipt_day.get("wave1_diagnostic_refusals")
    expected = hbp_day.get("refusal_receipts")
    if not isinstance(actual, list) or not isinstance(expected, list):
        raise AuditError(f"{date}: wave1_diagnostic_refusals list required")
    if len(actual) != len(expected):
        raise AuditError(f"{date}: HBP/receiver refusal count mismatch")
    audited = []
    for index, (projection, source) in enumerate(zip(actual, expected, strict=True)):
        where = f"{date}: refusal {index}"
        if not isinstance(projection, dict):
            raise AuditError(f"{where}: receipt object required")
        expected_tags = {
            "hour": source["hour"], "upper_lane": 0, "refusing_lane": 1,
            "diagnostic": "erosion.wave1.flux_closure", "refusal_count": 1,
            "discarded_lane_quanta": 2, "upper_candidate_disposition": "discarded",
            "upper_active": source["upper_active"], "lower_result_status": "unavailable",
        }
        if set(projection) != set(expected_tags) | {"widths_m", "attempted_lower_inflow", "discarded_upper_totals"}:
            raise AuditError(f"{where}: refusal schema mismatch")
        for key, value in expected_tags.items():
            if projection.get(key) != value:
                raise AuditError(f"{where}: {key} mismatch")
        exact_f64_array(projection["widths_m"], source["widths_m"], f"{where}: widths_m")
        exact_f64_array(projection["attempted_lower_inflow"], source["attempted_lower_inflow"], f"{where}: attempted_lower_inflow")
        exact_f64_array(projection["discarded_upper_totals"], source["discarded_upper_totals"], f"{where}: discarded_upper_totals")
        audited.append({"hour": source["hour"], "upper_active": source["upper_active"], "scalar_bits":"matched"})
    return audited


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--profile", type=Path, required=True)
    parser.add_argument("--receiver-dir", type=Path, required=True)
    parser.add_argument("--receipt", type=Path, required=True)
    parser.add_argument("--hbp-oracle-report", type=Path, required=True)
    parser.add_argument("--public-chanwb", type=Path, required=True)
    parser.add_argument("--control-chanwb", type=Path)
    parser.add_argument("--control-audit-report", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    if args.control_chanwb and not args.control_audit_report:
        raise AuditError("complete comparison requires independently audited control report")
    if args.control_audit_report:
        control_audit = load(args.control_audit_report)
        if control_audit.get("audit") != "receiver-reconstruction-v7" or control_audit.get("conservation_status") != "PASS" or control_audit.get("public_chanwb_sha256") != digest(args.control_chanwb):
            raise AuditError("control audit report is not PASS/bound to supplied control Parquet")
        if not control_audit.get("receipt_sha256") or not control_audit.get("receiver_profile_sha256") or not control_audit.get("hbp_sha256") or not control_audit.get("dates") or not control_audit.get("receiver_identity"):
            raise AuditError("control audit lacks profile/HBP provenance bindings")
        if control_audit["dates"] != [day["date"] for day in load(args.profile)["days"]]:
            raise AuditError("control audit dates do not match event dates")
        event_identity = {key: load(args.receipt)[key] for key in ("hillslope_id", "channel_id", "structure_element_id")}
        if {key: control_audit["receiver_identity"].get(key) for key in event_identity} != event_identity:
            raise AuditError("control receiver identity does not match event receiver")

    profile, receipt, hbp = load(args.profile), load(args.receipt), load(args.hbp_oracle_report)
    need(profile, ["hillslope_id", "channel_id", "structure_element_id", "native_run_id", "sources", "days",
                   "channel_length_m", "channel_bottom_width_m", "channel_slope", "xks_m_s", "xsm_m",
                   "depression_storage_m", "cbase_m3_s_m2"], "receiver profile")
    need(receipt, ["schema", "version", "hbp_sha256", "receiver_profile_sha256", "native_run_id",
                   "hillslope_id", "channel_id", "structure_element_id", "days"], "receiver receipt")
    if receipt["receiver_profile_sha256"] != digest(args.profile):
        raise AuditError("receipt receiver_profile_sha256 does not bind supplied profile bytes")
    if receipt["hbp_sha256"] != hbp.get("hbp_sha256"):
        raise AuditError("receipt hbp_sha256 does not bind independent HBP report")
    for key in ("native_run_id", "hillslope_id", "channel_id", "structure_element_id"):
        if receipt[key] != profile[key]:
            raise AuditError(f"receipt {key} does not match receiver profile")
    for name, expected in profile["sources"].items():
        candidate = (args.receiver_dir / name).resolve()
        if candidate.parent != args.receiver_dir.resolve() or not candidate.is_file():
            raise AuditError(f"receiver source missing or escapes directory: {name}")
        if digest(candidate) != expected:
            raise AuditError(f"receiver source digest mismatch: {name}")
    dates = [day["date"] for day in profile["days"]]
    if len(dates) != 2 or dates != sorted(dates) or len(set(dates)) != 2:
        raise AuditError("profile must carry exactly two ordered, distinct receiver dates")
    if [day.get("date") for day in receipt["days"]] != dates:
        raise AuditError("receipt dates do not exactly match profile")
    for day in profile["days"]:
        for key in ("p_m", "plaint_m", "resint_m", "snowmelt_m", "irrigation_m", "evaporation_m", "condensation_m"):
            if day.get(key) != 0.0:
                raise AuditError(f"profile {day['date']} excluded local flux {key} is not exact zero")
    if (profile["xks_m_s"], profile["xsm_m"], profile["depression_storage_m"], profile["cbase_m3_s_m2"]) != (0.0, 0.1, 0.0, 0.0):
        raise AuditError("profile is not the prescribed impermeable receiver specialization")
    hbp_by_date = hbp_days(hbp, dates)
    roughness = source_roughness(args.receiver_dir / "receiver.chn", profile)
    public = matching_public_rows(args.public_chanwb, profile, dates)
    control = matching_public_rows(args.control_chanwb, profile, dates) if args.control_chanwb else None
    total = {key: 0.0 for key in ("surface", "lateral", "outlet", "loss")}
    prior_storage = None
    report_days = []
    for ordinal, (day, public_row) in enumerate(zip(receipt["days"], public, strict=True)):
        date = day["date"]
        need(day, ["physical_surface_inflow_m3", "physical_lateral_inflow_m3", "initial_storage_m3",
                   "final_storage_m3", "outlet_m3", "transmission_loss_m3", "baseflow_m3", "excluded_fluxes",
                   "intervals", "storage_closure_kind", "hourly_local_surface_m3", "hourly_local_lateral_m3", "transmission_receipt"], f"receipt {date}")
        vals = {key: number(day[key], f"receipt {date}.{key}", nonnegative=True) for key in
                ("physical_surface_inflow_m3", "physical_lateral_inflow_m3", "initial_storage_m3",
                 "final_storage_m3", "outlet_m3", "transmission_loss_m3", "baseflow_m3")}
        if vals["baseflow_m3"] != 0.0 or vals["transmission_loss_m3"] != 0.0:
            raise AuditError(f"receipt {date}: prescribed baseflow/loss must be exact zero")
        for key in ("p_m", "plaint_m", "resint_m", "snowmelt_m", "irrigation_m", "evaporation_m", "condensation_m"):
            if day["excluded_fluxes"].get(key) != 0.0:
                raise AuditError(f"receipt {date}: excluded receipt flux {key} is not exact zero")
        if prior_storage is not None:
            close_volume(vals["initial_storage_m3"], prior_storage, f"{date} storage carry")
        prior_storage = vals["final_storage_m3"]
        raw = hbp_by_date[date]
        refusal_audit = audit_refusal_join(day, raw, date)
        local_surface = day["hourly_local_surface_m3"]; local_lateral = day["hourly_local_lateral_m3"]
        if not isinstance(local_surface, list) or not isinstance(local_lateral, list) or len(local_surface) != 24 or len(local_lateral) != 24:
            raise AuditError(f"{date}: retained local hourly vectors required")
        for hour in range(24):
            close_volume(number(local_surface[hour], f"{date} local surface", nonnegative=True), number(raw["hourly_surface"][hour], f"HBP {date} surface", nonnegative=True), f"{date} local surface custody")
            close_volume(number(local_lateral[hour], f"{date} local lateral", nonnegative=True), number(raw["hourly_lateral"][hour], f"HBP {date} lateral", nonnegative=True), f"{date} local lateral custody")
        tr = day["transmission_receipt"]
        need(tr, ["profile_digest", "channel_id", "date", "external_volume_m3", "pre_routing_runoff_volume_m3", "transmission_loss_m3", "tstar", "potinf_m3", "avwat_m", "closure_residual_m3"], f"{date} transmission receipt")
        if tr["profile_digest"] != digest(args.profile) or tr["channel_id"] != profile["channel_id"] or tr["date"] != date:
            raise AuditError(f"{date}: transmission identity")
        close_volume(number(tr["external_volume_m3"], f"{date} V", nonnegative=True), vals["physical_surface_inflow_m3"] + vals["physical_lateral_inflow_m3"], f"{date} transmission V excludes Sinit")
        close_volume(number(tr["pre_routing_runoff_volume_m3"], f"{date} preroute", nonnegative=True), number(tr["external_volume_m3"], f"{date} V", nonnegative=True), f"{date} transmission preroute V")
        for key in ("transmission_loss_m3", "tstar", "potinf_m3", "avwat_m", "closure_residual_m3"):
            if tr[key] != 0.0: raise AuditError(f"{date}: transmission {key} must be exact zero")
        close_volume(vals["physical_surface_inflow_m3"], number(raw["surface"], f"HBP {date}.surface", nonnegative=True), f"{date} HBP surface")
        close_volume(vals["physical_lateral_inflow_m3"], number(raw["lateral"], f"HBP {date}.lateral", nonnegative=True), f"{date} HBP lateral")
        close_volume(vals["physical_surface_inflow_m3"] + vals["physical_lateral_inflow_m3"] + vals["initial_storage_m3"],
                     vals["outlet_m3"] + vals["transmission_loss_m3"] + vals["final_storage_m3"], f"{date} water closure",
                     (vals["physical_surface_inflow_m3"], vals["physical_lateral_inflow_m3"], vals["initial_storage_m3"], vals["outlet_m3"], vals["transmission_loss_m3"], vals["final_storage_m3"]))
        if ordinal == 0:
            intervals = day["intervals"]
            if not intervals:
                raise AuditError(f"{date}: empty routed interval grid")
            first = intervals[0]
            need(first, ["qin_m3_s", "qlat_m3_s"], f"{date} interval 0")
            inlet = number(first["qin_m3_s"], "first qin", nonnegative=True)
            outlet = inlet + number(first["qlat_m3_s"], "first qlat", nonnegative=True)
            derived_s0 = 0.5 * (rectangular_area(inlet, profile["channel_bottom_width_m"], roughness, profile["channel_slope"]) +
                                rectangular_area(outlet, profile["channel_bottom_width_m"], roughness, profile["channel_slope"])) * profile["channel_length_m"]
            close_volume(vals["initial_storage_m3"], derived_s0, "day 1 Manning S0 boundary mean")
        if day["storage_closure_kind"] == "kw_terminal_manning_mean":
            terminal_q = day.get("terminal_spatial_m3_s")
            if not isinstance(terminal_q, list) or not terminal_q:
                raise AuditError(f"{date}: KW terminal discharge evidence required")
            areas = [rectangular_area(number(q, f"{date} terminal discharge", nonnegative=True), profile["channel_bottom_width_m"], roughness, profile["channel_slope"]) for q in terminal_q]
            close_volume(vals["final_storage_m3"], sum(areas) / len(areas) * profile["channel_length_m"], f"{date} KW terminal Manning storage")
        elif day["storage_closure_kind"] == "zero_peak_retention":
            close_volume(vals["final_storage_m3"], vals["physical_surface_inflow_m3"] + vals["physical_lateral_inflow_m3"] + vals["initial_storage_m3"], f"{date} zero-peak retained storage")
        else:
            raise AuditError(f"{date}: unknown storage closure kind")
        expected_by_hour = [number(value, f"HBP {date}.S_h", nonnegative=True) for value in raw["hourly_sed"]]
        fractions = [number(value, f"HBP {date}.fraction", nonnegative=True) for value in raw["frac"]]
        if len(expected_by_hour) != 24 or len(fractions) != 5 or (sum(expected_by_hour) > 0.0 and abs(sum(fractions) - 1.0) > 1.0e-12) or (sum(expected_by_hour) == 0.0 and any(fractions)):
            raise AuditError(f"HBP {date}: malformed hourly/class projection source")
        intervals = day["intervals"]
        if len(intervals) != 144 or number(intervals[0].get("dt_s"), f"{date} dt_s", nonnegative=True) != 600.0:
            raise AuditError(f"{date}: frozen receiver grid must be 144 intervals of 600 s")
        projected = [[0.0] * 5 for _ in range(24)]
        water_surface = [0.0] * 24; water_lateral = [0.0] * 24
        daily = [[0.0] * 5 for _ in range(5)]
        for index, interval in enumerate(intervals):
            need(interval, ["index", "dt_s", "hbp_hour_index", "qin_m3_s", "qlat_m3_s", "qout_m3_s", "storage_change_m3",
                            "ingress_kg", "lateral_ingress_kg", "detachment_kg", "deposition_kg", "egress_kg"], f"{date} interval {index}")
            if interval["index"] != index or number(interval["dt_s"], f"{date} interval dt", nonnegative=True) != 600.0:
                raise AuditError(f"{date}: noncanonical interval index/duration")
            hour = interval["hbp_hour_index"]
            if not isinstance(hour, int) or hour != index // 6:
                raise AuditError(f"{date}: invalid HBP hour index")
            vectors = [interval[key] for key in ("ingress_kg", "lateral_ingress_kg", "detachment_kg", "deposition_kg", "egress_kg")]
            water_surface[hour] += number(interval["qin_m3_s"], f"{date} qin", nonnegative=True) * 600.0
            water_lateral[hour] += number(interval["qlat_m3_s"], f"{date} qlat", nonnegative=True) * 600.0
            if any(not isinstance(vector, list) or len(vector) != 5 for vector in vectors):
                raise AuditError(f"{date}: class vector cardinality")
            vectors = [[number(value, f"{date} interval {index}", nonnegative=True) for value in vector] for vector in vectors]
            for cls in range(5):
                close_mass(vectors[0][cls] + vectors[1][cls] + vectors[2][cls], vectors[3][cls] + vectors[4][cls], f"{date} interval {index} class {cls}")
                if vectors[0][cls] != 0.0: raise AuditError(f"{date}: upstream inlet sediment must be zero")
                projected[hour][cls] += vectors[1][cls]
                for group, value in enumerate(vectors): daily[group][cls] += value[cls]
        for hour in range(24):
            close_volume(water_surface[hour], 0.0, f"{date} hour {hour} upstream qin")
            close_volume(water_lateral[hour], number(raw["hourly_surface"][hour], f"HBP {date} V_h", nonnegative=True) + number(raw["hourly_lateral"][hour], f"HBP {date} L_h", nonnegative=True), f"{date} hour {hour} merged qlat projection")
            for cls in range(5):
                expected = expected_by_hour[hour] * fractions[cls]
                if expected_by_hour[hour] == 0.0:
                    if projected[hour][cls] != 0.0: raise AuditError(f"{date}: zero HBP hour projected nonzero ingress")
                elif abs(projected[hour][cls] - expected) > 1.0e-12 * expected_by_hour[hour]:
                    raise AuditError(f"{date}: HBP hourly class projection outside TOL-ROUTE-008")
        for cls in range(5):
            close_mass(daily[0][cls] + daily[1][cls] + daily[2][cls], daily[3][cls] + daily[4][cls], f"{date} daily class {cls}", daily=True)
        close_volume(field(public_row, "Inflow (m^3)"), vals["physical_surface_inflow_m3"] + vals["physical_lateral_inflow_m3"] + vals["initial_storage_m3"], f"{date} public Inflow")
        close_volume(field(public_row, "Outflow (m^3)"), vals["outlet_m3"], f"{date} public Outflow")
        close_volume(field(public_row, "Storage (m^3)"), vals["final_storage_m3"], f"{date} public Storage")
        close_volume(field(public_row, "Baseflow (m^3)"), 0.0, f"{date} public Baseflow")
        close_volume(field(public_row, "Loss (m^3)"), 0.0, f"{date} public Loss")
        for name, key in (("surface", "physical_surface_inflow_m3"), ("lateral", "physical_lateral_inflow_m3"), ("outlet", "outlet_m3"), ("loss", "transmission_loss_m3")):
            total[name] += vals[key]
        report_days.append({"date": date, "intervals": len(intervals), "manning_n": roughness, "surface_m3": vals["physical_surface_inflow_m3"], "lateral_m3": vals["physical_lateral_inflow_m3"], "initial_storage_m3": vals["initial_storage_m3"], "final_storage_m3": vals["final_storage_m3"], "outlet_m3": vals["outlet_m3"], "hourly_qin_m3": water_surface, "hourly_qlat_m3": water_lateral, "wave1_diagnostic_refusals": refusal_audit})
    close_volume(total["surface"] + total["lateral"] + receipt["days"][0]["initial_storage_m3"], total["outlet"] + total["loss"] + receipt["days"][-1]["final_storage_m3"], "two-day receiver water closure",
                 (total["surface"], total["lateral"], receipt["days"][0]["initial_storage_m3"], total["outlet"], total["loss"], receipt["days"][-1]["final_storage_m3"]))
    if args.control_chanwb is None:
        args.out.write_text(json.dumps({"audit":"receiver-reconstruction-v7","status":"PARTIAL_PENDING_COMPARISON","conservation_status":"PASS","public_chanwb_sha256":digest(args.public_chanwb),"receiver_profile_sha256":digest(args.profile),"hbp_sha256":receipt["hbp_sha256"],"receipt_sha256":digest(args.receipt),"dates":dates,"receiver_identity":{key:receipt[key] for key in ("native_run_id","hillslope_id","channel_id","structure_element_id")},"days":report_days}, indent=2)+"\n")
        return
    delta = sum(field(row, "Outflow (m^3)") for row in public) - sum(field(row, "Outflow (m^3)") for row in control)
    if delta < 0.001:
        raise AuditError("frozen event-control public outlet delta is below 0.001 m3")
    args.out.write_text(json.dumps({"audit": "receiver-reconstruction-v7", "status": "PASS", "conservation_status":"PASS", "public_chanwb_sha256":digest(args.public_chanwb), "receiver_profile_sha256":digest(args.profile), "hbp_sha256":receipt["hbp_sha256"], "receipt_sha256":digest(args.receipt), "dates":dates, "receiver_identity":{key:receipt[key] for key in ("native_run_id","hillslope_id","channel_id","structure_element_id")}, "authority": ["SC-ROUTE-001 INV-ROUTE-015/019/021", "TOL-ROUTE-006..009"], "days": report_days, "signed_event_minus_control_outlet_delta_m3": delta}, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
