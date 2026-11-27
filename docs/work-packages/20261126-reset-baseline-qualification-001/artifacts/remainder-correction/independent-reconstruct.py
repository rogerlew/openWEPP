#!/usr/bin/env python3
"""Independent Decimal reconstruction from serialized WB provenance operands.

This consumer deliberately ignores producer identity statuses and maxima. JSON
numbers are parsed directly as Decimal values, so the reconstruction uses the
serialized operands rather than binary floating-point re-evaluation.
"""

import argparse
import hashlib
import json
from decimal import Decimal, getcontext
from pathlib import Path


getcontext().prec = 100
SCHEMA = "openwepp-hillslope-water-balance-provenance-v1"
TOL_ELEMENT_MM = Decimal("1e-11")


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def decimal_json(path: Path):
    return json.loads(path.read_text(), parse_float=Decimal, parse_int=Decimal)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("provenance", type=Path)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--excerpt", type=Path, required=True)
    parser.add_argument("--source-patch", type=Path, required=True)
    args = parser.parse_args()

    manifest = decimal_json(args.manifest)
    provenance_entries = [
        (path, digest)
        for path, digest in manifest["output_checksums"].items()
        if Path(path).name == args.provenance.name
    ]
    if len(provenance_entries) != 1:
        raise ValueError("manifest does not identify exactly one provenance output")
    recorded_provenance_path, expected_hash = provenance_entries[0]
    observed_hash = sha256(args.provenance)
    if observed_hash != expected_hash:
        raise SystemExit("provenance checksum does not match manifest custody")

    maxima = {
        "per_element_mm": (Decimal(0), None),
        "hillslope_mm": (Decimal(0), None),
        "layer_vs_reconciled_mm": (Decimal(0), None),
        "liquid_carry_mm": (Decimal(0), None),
        "frozen_carry_mm": (Decimal(0), None),
        "frozen_layer_lineage_mm": (Decimal(0), None),
    }
    day202 = None
    previous_post = None
    rows = 0
    operand_keys = None
    frost_nonzero_rows = 0
    frozen_storage_nonzero_rows = 0
    raw_excerpt = []

    def observe(name, value, day):
        magnitude = abs(value)
        if magnitude > maxima[name][0]:
            maxima[name] = (magnitude, day)

    with args.provenance.open() as stream:
        for line_number, line in enumerate(stream, 1):
            row = json.loads(line, parse_float=Decimal, parse_int=Decimal)
            if row.get("schema") != SCHEMA:
                raise ValueError(f"unexpected schema on line {line_number}")
            day = int(row["sim_day_index"])
            ofe = int(row["ofe_id"])
            if ofe != 1 or day != line_number:
                raise ValueError(f"noncanonical 1-OFE coverage at line {line_number}")
            if operand_keys is None:
                operand_keys = sorted(row)
            elif sorted(row) != operand_keys:
                raise ValueError(f"schema drift at line {line_number}")

            incoming_mm = sum(
                sum(row[f"incoming_{kind}_hourly_m_upstream_basis"], Decimal(0))
                * row["incoming_upstream_area_ratio"]
                * Decimal(1000)
                for kind in ("surface", "lateral")
            )
            outgoing_mm = sum(
                sum(row[f"outgoing_{kind}_hourly_m_sender_basis"], Decimal(0))
                * Decimal(1000)
                for kind in ("surface", "lateral")
            )
            frost_mm = (
                row["frost_net_liquid_delta_mm"]
                + row["frost_exchange_frozen_after_mm"]
                - row["frost_exchange_frozen_before_mm"]
                + row["watpdg_mm"]
            )
            losses_mm = sum(
                (row[field] for field in (
                    "interception_mm", "ep_mm", "es_mm", "er_mm", "dp_mm",
                    "tile_mm", "watpdg_mm", "outlet_surface_export_mm",
                    "outlet_lateral_export_mm",
                )),
                Decimal(0),
            )
            residual_mm = (
                row["local_liquid_gross_mm"]
                + frost_mm
                + row["storage_pre_liquid_mm"]
                + row["storage_pre_frozen_mm"]
                - row["storage_post_layers_mm"]
                - row["storage_post_frozen_layers_mm"]
                - losses_mm
                + incoming_mm
                - outgoing_mm
            )
            observe("per_element_mm", residual_mm, day)
            # A one-OFE hillslope has the same area-normalized residual.
            observe("hillslope_mm", residual_mm, day)
            observe(
                "layer_vs_reconciled_mm",
                row["storage_post_layers_mm"] - row["storage_post_reconciled_mm"],
                day,
            )
            observe(
                "frozen_layer_lineage_mm",
                row["storage_post_frozen_layers_mm"] - row["storage_post_frozen_mm"],
                day,
            )
            if previous_post is not None:
                observe("liquid_carry_mm", row["storage_pre_liquid_mm"] - previous_post[0], day)
                observe("frozen_carry_mm", row["storage_pre_frozen_mm"] - previous_post[1], day)
            previous_post = (
                row["storage_post_reconciled_mm"],
                row["storage_post_frozen_mm"],
            )
            if day == 202:
                day202 = {
                    "residual_mm": residual_mm,
                    "storage_pre_liquid_mm": row["storage_pre_liquid_mm"],
                    "storage_post_layers_mm": row["storage_post_layers_mm"],
                    "es_mm": row["es_mm"],
                }
            if day in (201, 202):
                raw_excerpt.append(line)
            if any(row[field] != 0 for field in (
                "frost_net_liquid_delta_mm", "frost_exchange_frozen_after_mm",
                "frost_exchange_frozen_before_mm", "watpdg_mm",
            )):
                frost_nonzero_rows += 1
            if any(row[field] != 0 for field in (
                "storage_pre_frozen_mm", "storage_post_frozen_mm",
                "storage_post_frozen_layers_mm",
            )):
                frozen_storage_nonzero_rows += 1
            rows += 1

    if rows != int(manifest["execution_provenance"]["executed_day_count"]):
        raise ValueError("serialized row count differs from manifest execution count")
    if day202 is None:
        raise ValueError("day 202 absent")
    if len(raw_excerpt) != 2:
        raise ValueError("day 201/202 excerpt is incomplete")
    args.excerpt.write_text("".join(raw_excerpt))

    retained_root = args.manifest.parent.parent
    custody = []
    for category in ("input_checksums", "output_checksums"):
        for recorded_path, expected in manifest[category].items():
            recorded = Path(recorded_path)
            retained = (
                retained_root / "output" / recorded.name
                if category == "output_checksums"
                else retained_root / recorded.name
            )
            observed = sha256(retained)
            custody.append({
                "category": category,
                "recorded_path": recorded_path,
                "retained_path": str(retained),
                "expected_sha256": expected,
                "observed_sha256": observed,
                "match": observed == expected,
            })
    if not all(item["match"] for item in custody):
        raise ValueError("retained case checksum custody mismatch")

    forbidden_aliases = [
        key for key in operand_keys
        if "identity" in key or "residual" in key or key.endswith("status")
    ]
    result = {
        "evidence_class": "independent Decimal reconstruction of serialized operands",
        "source": str(args.provenance),
        "manifest": str(args.manifest),
        "source_base_and_patch": {
            "manifest_reported_base_commit": manifest["source_commit"],
            "corrected_source_patch": str(args.source_patch),
            "corrected_source_patch_sha256": sha256(args.source_patch),
        },
        "rows": rows,
        "ofes": 1,
        "provenance_sha256": observed_hash,
        "manifest_recorded_provenance_path": recorded_provenance_path,
        "manifest_recorded_provenance_sha256": expected_hash,
        "manifest_sha256": sha256(args.manifest),
        "retained_case_checksum_custody": custody,
        "day201_day202_excerpt": str(args.excerpt),
        "day201_day202_excerpt_sha256": sha256(args.excerpt),
        "no_producer_identity_or_residual_fields_consumed": not forbidden_aliases,
        "forbidden_alias_fields_present": forbidden_aliases,
        "maxima": {
            name: {"abs_mm": str(value), "sim_day_index": day}
            for name, (value, day) in maxima.items()
        },
        "day202": {key: str(value) for key, value in day202.items()},
        "frost_nonzero_rows": frost_nonzero_rows,
        "frozen_storage_nonzero_rows": frozen_storage_nonzero_rows,
        "per_element_tolerance_mm": str(TOL_ELEMENT_MM),
        "numeric_semantics": (
            "100-digit Decimal arithmetic over exact serialized JSON numeric tokens; "
            "this is distinct from replaying the producer's pre-serialization binary64 values"
        ),
        "status": "PASS" if maxima["per_element_mm"][0] <= TOL_ELEMENT_MM else "FAIL",
        "limits": (
            "Single-OFE daily consumer: hillslope residual equals the per-element residual and "
            "no adjacent-transfer behavior is exercised. Frost operands occur observationally, "
            "but this run does not replace the outstanding dedicated frost/thaw gate. This is "
            "arithmetic closure evidence, not empirical physics validation."
        ),
    }
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))
    return 0 if result["status"] == "PASS" else 1


if __name__ == "__main__":
    raise SystemExit(main())
