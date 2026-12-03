"""Synthetic analysis self-check only; not model or qualification evidence."""
import importlib.util
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("reconstruction", ROOT / "reconstruct-water-balance.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


def record(ofe, area, initial, final, gross, interception, ep, incoming, outgoing, outlet):
    return {
        "schema": module.SCHEMA, "sim_day_index": 1, "ofe_id": ofe,
        "area_m2": area, "recipient_area_m2": 30.0 if ofe == 1 else None,
        "storage_pre_liquid_mm": initial, "storage_pre_frozen_mm": 0.0,
        "storage_post_layers_mm": final, "storage_post_reconciled_mm": final,
        "storage_post_frozen_mm": 0.0, "storage_post_frozen_layers_mm": 0.0,
        "incoming_upstream_area_ratio": 1.0 if ofe == 1 else 10.0 / area, "frost_net_liquid_delta_mm": 0.0,
        "frost_exchange_frozen_before_mm": 0.0, "frost_exchange_frozen_after_mm": 0.0,
        "watpdg_mm": 0.0, "watbtm_mm": 0.0, "local_liquid_gross_mm": gross,
        "interception_mm": interception, "ep_mm": ep, "es_mm": 0.0, "er_mm": 0.0,
        "dp_mm": 0.0, "tile_mm": 0.0, "outlet_surface_export_mm": outlet,
        "outlet_lateral_export_mm": 0.0,
        "incoming_surface_hourly_m_upstream_basis": [incoming[0] / (1.0 if ofe == 1 else 10.0 / area) / 1000.0] + [0.0] * 23,
        "incoming_lateral_hourly_m_upstream_basis": [incoming[1] / (1.0 if ofe == 1 else 10.0 / area) / 1000.0] + [0.0] * 23,
        "outgoing_surface_hourly_m_sender_basis": [outgoing[0] / 1000.0] + [0.0] * 23,
        "outgoing_lateral_hourly_m_sender_basis": [outgoing[1] / 1000.0] + [0.0] * 23,
    }


rows = [record(1, 10.0, 3.0, 4.2, 5.0, 1.0, 1.0, (0.0, 0.0), (1.5, 0.3), 0.0),
        record(2, 30.0, 2.0, 4.6, 3.0, 0.0, 0.0, (0.5, 0.1), (0.0, 0.0), 1.0)]
path = ROOT / "reconstruction-synthetic.jsonl"
path.write_text("".join(json.dumps(row) + "\n" for row in rows))
valid = module.reconstruct(path, 2, 1)
assert valid["status"] == "PASS", valid
rows[1]["storage_pre_liquid_mm"] += 0.01
invalid_path = ROOT / "reconstruction-synthetic-perturbed.jsonl"
invalid_path.write_text("".join(json.dumps(row) + "\n" for row in rows))
invalid = module.reconstruct(invalid_path, 2, 1)
assert invalid["status"] == "FAIL", invalid
assert {failure["identity"] for failure in invalid["failures"]} == {"per_element_mm", "hillslope_mm"}
report = {"evidence_class": "synthetic analysis self-check, not model execution", "valid": valid, "perturbed": invalid}
(ROOT / "reconstruction-selfcheck.json").write_text(json.dumps(report, indent=2) + "\n")
print("PASS: independent volume reconstruction and perturbed pre-state rejection")
