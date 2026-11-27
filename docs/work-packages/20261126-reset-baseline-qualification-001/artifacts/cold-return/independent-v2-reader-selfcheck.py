#!/usr/bin/env python3
"""Negative reader checks: schema v1 and missing v2 return must fail closed."""

import importlib.util
import json
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("independent_v2", ROOT / "independent-v2-reconstruct.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


def base_record():
    row = {
        "schema": module.SCHEMA, "sim_day_index": 1, "ofe_id": 1, "area_m2": 1.0,
        "recipient_area_m2": None, "incoming_upstream_area_ratio": 1.0,
        "incoming_surface_hourly_m_upstream_basis": [0.0] * 24,
        "incoming_lateral_hourly_m_upstream_basis": [0.0] * 24,
        "outgoing_surface_hourly_m_sender_basis": [0.0] * 24,
        "outgoing_lateral_hourly_m_sender_basis": [0.0] * 24,
        "evapotranspiration_storage_return_mm": 0.0,
    }
    for field in (
        "frost_net_liquid_delta_mm", "frost_exchange_frozen_after_mm",
        "frost_exchange_frozen_before_mm", "watpdg_mm", "watbtm_mm",
        "storage_pre_liquid_mm", "storage_pre_frozen_mm", "storage_post_layers_mm",
        "storage_post_frozen_layers_mm", "storage_post_frozen_mm",
        "storage_post_reconciled_mm", "interception_mm", "ep_mm", "es_mm",
        "er_mm", "dp_mm", "tile_mm", "outlet_surface_export_mm",
        "outlet_lateral_export_mm", "local_liquid_gross_mm",
    ):
        row[field] = 0.0
    return row


def must_reject(row, expected):
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / "case.jsonl"
        path.write_text(json.dumps(row) + "\n")
        try:
            module.reconstruct(path, 1, 1)
        except ValueError as error:
            assert expected in str(error), (expected, str(error))
        else:
            raise AssertionError(f"reader accepted invalid row; expected {expected}")


v1 = base_record()
v1["schema"] = "openwepp-hillslope-water-balance-provenance-v1"
must_reject(v1, "unsupported schema")

missing = base_record()
del missing["evapotranspiration_storage_return_mm"]
must_reject(missing, "missing mandatory operand evapotranspiration_storage_return_mm")

print("PASS: strict v2 reader rejects v1 and missing storage-return operand")
