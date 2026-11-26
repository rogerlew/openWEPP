#!/usr/bin/env python3
"""Independent volume-form reconstruction; never consumes producer residuals.

Authority: SC-WATBAL-001 M-E4-REDO / M-I, TOL-WATBAL-007/008.
Reads only the declared raw evidence fields; missing/nonfinite data fails.
"""
import argparse
import json
import math
from pathlib import Path

TOL_ELEMENT_MM = 1e-11
TOL_HILLSLOPE_MM = 1e-9
SCHEMA = "openwepp-hillslope-water-balance-provenance-v1"


def number(row, key):
    value = row[key]
    if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value):
        raise ValueError(f"invalid finite numeric operand {key}: {value!r}")
    return float(value)


def hours(row, key):
    values = row[key]
    if not isinstance(values, list) or len(values) != 24:
        raise ValueError(f"{key} must contain 24 independent hourly values")
    result = [number({key: value}, key) for value in values]
    if any(value < 0 for value in result):
        raise ValueError(f"negative transfer depth in {key}")
    return [value * 1000.0 for value in result]


def reconstruct(path, ofes, days):
    maxima = {name: 0.0 for name in ("per_element_mm", "adjacent_transfer_mm", "internal_cancellation_mm", "hillslope_mm", "layer_vs_reconciled_mm", "liquid_carry_mm", "frozen_carry_mm", "frozen_layer_lineage_mm")}
    failures = []
    previous_day = {}
    cohort = []
    count = 0

    def check(name, value, tolerance, key):
        if not math.isfinite(value):
            raise ValueError(f"nonfinite reconstructed {name} at {key}")
        maxima[name] = max(maxima[name], abs(value))
        if tolerance is not None and abs(value) > tolerance:
            failures.append({"identity": name, "key": key, "residual_mm": value, "tolerance_mm": tolerance})

    with Path(path).open() as stream:
        for line_number, line in enumerate(stream, 1):
            row = json.loads(line)
            if row["schema"] != SCHEMA:
                raise ValueError(f"unsupported schema at line {line_number}")
            expected = (count // ofes + 1, count % ofes + 1)
            key = (row["sim_day_index"], row["ofe_id"])
            if key != expected:
                raise ValueError(f"coverage/order mismatch: expected {expected}, got {key}")
            for field, value in row.items():
                if field.endswith("_mm") and not field.endswith("_hourly_mm") and field != "frost_net_liquid_delta_mm":
                    if number(row, field) < 0:
                        raise ValueError(f"negative physical operand {field} at {key}")
            area = number(row, "area_m2")
            if area <= 0:
                raise ValueError(f"nonpositive OFE area at {key}")
            ratio = number(row, "incoming_upstream_area_ratio")
            if ratio < 0:
                raise ValueError(f"negative incoming area ratio at {key}")
            incoming = [[value * ratio for value in hours(row, f"incoming_{kind}_hourly_m_upstream_basis")] for kind in ("surface", "lateral")]
            outgoing = [hours(row, f"outgoing_{kind}_hourly_m_sender_basis") for kind in ("surface", "lateral")]
            incoming_depth = math.fsum(value for component in incoming for value in component)
            outgoing_depth = math.fsum(value for component in outgoing for value in component)
            frost = math.fsum([number(row, "frost_net_liquid_delta_mm"), number(row, "frost_exchange_frozen_after_mm"), -number(row, "frost_exchange_frozen_before_mm"), number(row, "watpdg_mm")])
            # Read lower overflow explicitly; it is already Dp-owned and is not
            # an additional output or frost-adjustment input.
            number(row, "watbtm_mm")
            stores = [number(row, "storage_pre_liquid_mm"), number(row, "storage_pre_frozen_mm"), -number(row, "storage_post_layers_mm"), -number(row, "storage_post_frozen_layers_mm")]
            losses = [number(row, field) for field in ("interception_mm", "ep_mm", "es_mm", "er_mm", "dp_mm", "tile_mm", "watpdg_mm", "outlet_surface_export_mm", "outlet_lateral_export_mm")]
            external_net = math.fsum([number(row, "local_liquid_gross_mm"), frost, *stores, *(-value for value in losses)])
            check("per_element_mm", math.fsum([external_net, incoming_depth, -outgoing_depth]), TOL_ELEMENT_MM, key)
            check("frozen_layer_lineage_mm", number(row, "storage_post_frozen_layers_mm") - number(row, "storage_post_frozen_mm"), TOL_ELEMENT_MM, key)
            check("layer_vs_reconciled_mm", number(row, "storage_post_layers_mm") - number(row, "storage_post_reconciled_mm"), None, key)
            if key[1] in previous_day:
                previous = previous_day[key[1]]
                check("liquid_carry_mm", number(row, "storage_pre_liquid_mm") - previous[0], None, key)
                check("frozen_carry_mm", number(row, "storage_pre_frozen_mm") - previous[1], None, key)
            previous_day[key[1]] = (number(row, "storage_post_reconciled_mm"), number(row, "storage_post_frozen_mm"))
            if cohort:
                prior = cohort[-1]
                if number(prior["row"], "recipient_area_m2") != area:
                    raise ValueError(f"recipient area differs from actual receiver at {key}")
                for component in range(2):
                    for hour in range(24):
                        volume_error = math.fsum([prior["outgoing"][component][hour] * prior["area"], -incoming[component][hour] * area])
                        check("adjacent_transfer_mm", volume_error / area, TOL_ELEMENT_MM, (*key, component, hour))
            else:
                for component in incoming:
                    for value in component:
                        check("adjacent_transfer_mm", value, TOL_ELEMENT_MM, key)
            cohort.append({"row": row, "area": area, "external_volume": external_net * area, "internal_volume": (outgoing_depth - incoming_depth) * area, "outgoing": outgoing})
            count += 1
            if len(cohort) == ofes:
                total_area = math.fsum(item["area"] for item in cohort)
                check("hillslope_mm", math.fsum(item["external_volume"] for item in cohort) / total_area, TOL_HILLSLOPE_MM, key[0])
                check("internal_cancellation_mm", math.fsum(item["internal_volume"] for item in cohort) / total_area, TOL_ELEMENT_MM, key[0])
                cohort.clear()
    if cohort or count != ofes * days:
        raise ValueError(f"incomplete coverage: {count} rows, expected {ofes * days}")
    return {"source": str(path), "rows": count, "days": days, "ofes": ofes, "maxima": maxima, "failures": failures, "status": "FAIL" if failures else "PASS", "limits": "layer-vs-reconciled and carry differences are observations, not independently adjudicated tolerances; no empirical-validation claim"}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", type=Path)
    parser.add_argument("--ofes", type=int, required=True)
    parser.add_argument("--days", type=int, required=True)
    args = parser.parse_args()
    if args.ofes <= 0 or args.days <= 0:
        parser.error("ofes and days must be positive")
    result = reconstruct(args.path, args.ofes, args.days)
    print(json.dumps(result, indent=2, allow_nan=False))
    raise SystemExit(0 if result["status"] == "PASS" else 1)
