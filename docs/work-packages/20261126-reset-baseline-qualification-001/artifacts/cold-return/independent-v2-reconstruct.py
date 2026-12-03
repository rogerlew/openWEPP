#!/usr/bin/env python3
"""Strict independent reconstruction for WB provenance schema v2.

The reader has no v1 compatibility path and requires the authoritative PMET
condensation storage-return operand on every row.
"""

import argparse
import hashlib
import json
from decimal import Decimal, getcontext
from pathlib import Path

getcontext().prec = 100
D = Decimal
SCHEMA = "openwepp-hillslope-water-balance-provenance-v2"
TOL_ELEMENT_MM = D("1e-11")
TOL_HILLSLOPE_MM = D("1e-9")


def number(row, key, *, nonnegative=False):
    if key not in row:
        raise ValueError(f"missing mandatory operand {key}")
    value = row[key]
    if isinstance(value, bool) or not isinstance(value, Decimal) or not value.is_finite():
        raise ValueError(f"invalid finite numeric operand {key}: {value!r}")
    if nonnegative and value < 0:
        raise ValueError(f"negative physical operand {key}: {value}")
    return value


def hours(row, key):
    if key not in row:
        raise ValueError(f"missing mandatory operand {key}")
    values = row[key]
    if not isinstance(values, list) or len(values) != 24:
        raise ValueError(f"{key} must contain 24 independent hourly values")
    return [number({key: value}, key, nonnegative=True) * D(1000) for value in values]


def reconstruct(path, ofes, days):
    maxima = {name: (D(0), None) for name in (
        "per_element_mm", "adjacent_transfer_mm", "internal_cancellation_mm",
        "hillslope_mm", "layer_vs_reconciled_mm", "liquid_carry_mm",
        "frozen_carry_mm", "frozen_layer_lineage_mm",
    )}
    failures = []
    previous_day = {}
    cohort = []
    count = 0
    nonzero_storage_return_rows = 0
    maximum_storage_return = (D(0), None)

    def observe(name, value, tolerance, key):
        magnitude = abs(value)
        if magnitude > maxima[name][0]:
            maxima[name] = (magnitude, key)
        if tolerance is not None and magnitude > tolerance:
            failures.append({"identity": name, "key": key, "residual_mm": str(value), "tolerance_mm": str(tolerance)})

    with Path(path).open() as stream:
        for line_number, line in enumerate(stream, 1):
            row = json.loads(line, parse_float=D, parse_int=D, parse_constant=lambda token: (_ for _ in ()).throw(ValueError(f"nonfinite JSON token {token}")))
            if row.get("schema") != SCHEMA:
                raise ValueError(f"unsupported schema at line {line_number}: {row.get('schema')!r}; required {SCHEMA}")
            expected = (count // ofes + 1, count % ofes + 1)
            key = (int(number(row, "sim_day_index")), int(number(row, "ofe_id")))
            if key != expected:
                raise ValueError(f"coverage/order mismatch: expected {expected}, got {key}")

            area = number(row, "area_m2", nonnegative=True)
            if area == 0:
                raise ValueError(f"nonpositive OFE area at {key}")
            ratio = number(row, "incoming_upstream_area_ratio", nonnegative=True)
            storage_return = number(row, "evapotranspiration_storage_return_mm", nonnegative=True)
            if storage_return > 0:
                nonzero_storage_return_rows += 1
            if storage_return > maximum_storage_return[0]:
                maximum_storage_return = (storage_return, key)
            incoming = [[value * ratio for value in hours(row, f"incoming_{kind}_hourly_m_upstream_basis")] for kind in ("surface", "lateral")]
            outgoing = [hours(row, f"outgoing_{kind}_hourly_m_sender_basis") for kind in ("surface", "lateral")]
            incoming_depth = sum((value for component in incoming for value in component), D(0))
            outgoing_depth = sum((value for component in outgoing for value in component), D(0))
            frost = (
                number(row, "frost_net_liquid_delta_mm")
                + number(row, "frost_exchange_frozen_after_mm", nonnegative=True)
                - number(row, "frost_exchange_frozen_before_mm", nonnegative=True)
                + number(row, "watpdg_mm", nonnegative=True)
            )
            number(row, "watbtm_mm", nonnegative=True)
            stores = (
                number(row, "storage_pre_liquid_mm", nonnegative=True)
                + number(row, "storage_pre_frozen_mm", nonnegative=True)
                - number(row, "storage_post_layers_mm", nonnegative=True)
                - number(row, "storage_post_frozen_layers_mm", nonnegative=True)
            )
            losses = sum((number(row, field, nonnegative=True) for field in (
                "interception_mm", "ep_mm", "es_mm", "er_mm", "dp_mm", "tile_mm",
                "watpdg_mm", "outlet_surface_export_mm", "outlet_lateral_export_mm",
            )), D(0))
            # The PMET return is an external positive storage input exactly once.
            external_net = number(row, "local_liquid_gross_mm", nonnegative=True) + storage_return + frost + stores - losses
            observe("per_element_mm", external_net + incoming_depth - outgoing_depth, TOL_ELEMENT_MM, key)
            observe("frozen_layer_lineage_mm", number(row, "storage_post_frozen_layers_mm", nonnegative=True) - number(row, "storage_post_frozen_mm", nonnegative=True), TOL_ELEMENT_MM, key)
            observe("layer_vs_reconciled_mm", number(row, "storage_post_layers_mm", nonnegative=True) - number(row, "storage_post_reconciled_mm", nonnegative=True), None, key)
            if key[1] in previous_day:
                prior_liquid, prior_frozen = previous_day[key[1]]
                observe("liquid_carry_mm", number(row, "storage_pre_liquid_mm", nonnegative=True) - prior_liquid, None, key)
                observe("frozen_carry_mm", number(row, "storage_pre_frozen_mm", nonnegative=True) - prior_frozen, None, key)
            previous_day[key[1]] = (number(row, "storage_post_reconciled_mm", nonnegative=True), number(row, "storage_post_frozen_mm", nonnegative=True))

            if cohort:
                prior = cohort[-1]
                recipient = prior["row"].get("recipient_area_m2")
                if not isinstance(recipient, Decimal) or recipient != area:
                    raise ValueError(f"recipient area differs from actual receiver at {key}")
                for component in range(2):
                    for hour in range(24):
                        volume_error = prior["outgoing"][component][hour] * prior["area"] - incoming[component][hour] * area
                        observe("adjacent_transfer_mm", volume_error / area, TOL_ELEMENT_MM, (*key, component, hour))
            else:
                for component in incoming:
                    for value in component:
                        observe("adjacent_transfer_mm", value, TOL_ELEMENT_MM, key)
            cohort.append({"row": row, "area": area, "external_volume": external_net * area, "internal_volume": (outgoing_depth - incoming_depth) * area, "outgoing": outgoing})
            count += 1
            if len(cohort) == ofes:
                total_area = sum((item["area"] for item in cohort), D(0))
                observe("hillslope_mm", sum((item["external_volume"] for item in cohort), D(0)) / total_area, TOL_HILLSLOPE_MM, key[0])
                observe("internal_cancellation_mm", sum((item["internal_volume"] for item in cohort), D(0)) / total_area, TOL_ELEMENT_MM, key[0])
                cohort.clear()

    if cohort or count != ofes * days:
        raise ValueError(f"incomplete coverage: {count} rows, expected {ofes * days}")
    source = Path(path)
    return {
        "schema_required": SCHEMA,
        "source": str(source),
        "source_sha256": hashlib.sha256(source.read_bytes()).hexdigest(),
        "rows": count, "days": days, "ofes": ofes,
        "storage_return_observation": {
            "nonzero_rows": nonzero_storage_return_rows,
            "maximum_mm": str(maximum_storage_return[0]),
            "maximum_key": maximum_storage_return[1],
        },
        "maxima": {name: {"abs_mm": str(value), "key": key} for name, (value, key) in maxima.items()},
        "failures": failures, "status": "FAIL" if failures else "PASS",
        "limits": "Serialized-operand arithmetic; no empirical-validation claim. Carry and layer-vs-reconciled maxima are observations without independently assigned tolerances.",
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", type=Path)
    parser.add_argument("--ofes", type=int, required=True)
    parser.add_argument("--days", type=int, required=True)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if args.ofes <= 0 or args.days <= 0:
        parser.error("ofes and days must be positive")
    result = reconstruct(args.path, args.ofes, args.days)
    payload = json.dumps(result, indent=2) + "\n"
    if args.output:
        args.output.write_text(payload)
    print(payload, end="")
    raise SystemExit(0 if result["status"] == "PASS" else 1)
