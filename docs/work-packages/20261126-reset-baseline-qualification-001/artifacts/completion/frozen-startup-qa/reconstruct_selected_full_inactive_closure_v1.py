#!/usr/bin/env python3
"""Independent stdlib audit of retained selected-startup JSONL provenance."""
import hashlib
import json
import math
from pathlib import Path

PATH = Path("docs/work-packages/20261126-reset-baseline-qualification-001/artifacts/completion/frozen-startup-selected-full-1dbc72888/output/H313.water-balance-provenance.jsonl")


def main():
    raw = PATH.read_bytes()
    rows = [json.loads(line) for line in raw.splitlines()]
    assert rows and [row["sim_day_index"] for row in rows] == list(range(1, len(rows) + 1))
    assert {row["ofe_id"] for row in rows} == {1}
    assert all(row["schema"] == "openwepp-hillslope-water-balance-provenance-v2" for row in rows)
    assert all(not row["active_router_owned"] for row in rows)
    residuals = []
    for row in rows:
        storage_delta = (row["storage_post_layers_mm"] + row["storage_post_frozen_layers_mm"]
                         - row["storage_pre_liquid_mm"] - row["storage_pre_frozen_mm"])
        frost_delta = (row["frost_net_liquid_delta_mm"] + row["frost_exchange_frozen_after_mm"]
                       - row["frost_exchange_frozen_before_mm"])
        residuals.append(
            row["local_liquid_gross_mm"] + frost_delta + row["evapotranspiration_storage_return_mm"]
            - row["interception_mm"] - row["ep_mm"] - row["es_mm"] - row["er_mm"]
            - row["dp_mm"] - row["tile_mm"] - storage_delta
            - row["outlet_lateral_export_mm"] - row["outlet_surface_export_mm"]
        )
    result = {
        "input_sha256": hashlib.sha256(raw).hexdigest(),
        "rows": len(rows), "index_range": [rows[0]["sim_day_index"], rows[-1]["sim_day_index"]],
        "ofe_ids": sorted({row["ofe_id"] for row in rows}),
        "inactive_router_only": all(not row["active_router_owned"] for row in rows),
        "frozen_fields_all_zero": all(
            row[key] == 0.0 for row in rows for key in (
                "storage_pre_frozen_mm", "storage_post_frozen_mm", "storage_post_frozen_layers_mm",
                "frost_exchange_frozen_before_mm", "frost_exchange_frozen_after_mm", "frost_net_liquid_delta_mm")),
        "max_abs_inactive_single_ofe_raw_residual_mm": max(map(abs, residuals)),
        "sum_raw_residual_mm": math.fsum(residuals),
        "max_abs_pre_to_prior_post_liquid_mm": max(
            abs(rows[index]["storage_pre_liquid_mm"] - rows[index - 1]["storage_post_layers_mm"])
            for index in range(1, len(rows))),
        "scope": "one preserved direct-production process only; no selector comparison or repeat-run determinism claim",
    }
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
