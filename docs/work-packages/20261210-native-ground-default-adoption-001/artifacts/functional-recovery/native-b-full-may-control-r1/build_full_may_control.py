#!/usr/bin/env python3
"""Prepare, then seal, the artifact-only ordinary full-May V2 control.

This never invokes the runtime.  The canonical Rust precipitation producer
supplies receipt T/H and convergence; this script only wires its result.
"""
import copy
import hashlib
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
FR = HERE.parent
ROOT = HERE.parents[5]
WEATHER = ROOT / "crates/openwepp-hillslope-orchestrator/src/direct_runtime/may_point.txt"
SOURCE = FR / "native-b-cold-control-v2-hydraulic-r3.json"
MODEL = FR / "native-b-model-input-export.json"
HYDRAULIC = FR / "native-b-initial-hydraulic-projection-difference.json"

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def provenance(method, source):
    return {"producer_id": "native-b-full-may-input-preparation-r1", "source_uri": source,
            "method": method, "assumptions": ["ASSUMED_FOR_EXECUTION; weather source remains distinct"]}

def weather_rows():
    rows = [list(map(float, line.split())) for line in WEATHER.read_text().splitlines() if line]
    assert len(rows) == 24 and all(len(row) == 11 for row in rows)
    return rows

def prepare():
    result = copy.deepcopy(json.loads(SOURCE.read_text()))
    rows = weather_rows()
    day = result["days"][0]
    day["forcing_source"] = provenance(
        "all 24 authenticated May rows copied exactly; dry timing/phase prescribed separately",
        "crates/openwepp-hillslope-orchestrator/src/direct_runtime/may_point.txt")
    for h, (request, row) in enumerate(zip(day["requests"], rows)):
        air, q, u, v, pressure, rate, lw, *sw = row
        request["boundary"].update(pressure_pa=pressure, wind_m_s=math.hypot(u, v))
        request["forcing"].update(boundary_temperature_k=air, specific_humidity_kg_kg=q,
            lw_down_w_m2=lw, rain_kg_m2_s=0.0, ground_snow_kg_m2=0.0, terminal_packet=False)
        for key, value in zip(("sw_direct_vis_w_m2", "sw_diffuse_vis_w_m2", "sw_direct_nir_w_m2", "sw_diffuse_nir_w_m2"), sw):
            request["forcing"][key] = value
        request["provenance"] = provenance(
            f"authenticated May weather row {h} copied exactly; timing/phase prescribed separately",
            f"crates/openwepp-hillslope-orchestrator/src/direct_runtime/may_point.txt:row:{h}")
        day["rain_receipts"][h].update(receipt_id=f"native-b-zero-liquid-{h}",
            provenance=provenance("explicit zero liquid receipt; snow is external dry point", "may_point.txt"))
        assert rate >= 0.0
    clocks = []
    for h, row in enumerate(rows):
        for half in range(2):
            k = 2*h + half
            clock = {"clock_ordinal": k, "start_epoch_s": 1800*k, "end_epoch_s": 1800*(k+1),
                "thermal_interval_id": 1000+2*k, "cover_proposal_id": 1001+2*k,
                "right_endpoint_dry_snow": None}
            if half == 1 and row[5] > 0.0:
                receipt_id = f"native-b-full-may-dry-endpoint-{k}"
                binding = result["run_binding"]
                clock["right_endpoint_dry_snow"] = {
                    "receipt_id": receipt_id, **{key: binding[key] for key in ("run_id", "source_id", "provider_id", "tile_id", "area_id")},
                    "utc_date": "2024-05-01", "day_ordinal": 0, "clock_ordinal": k,
                    "start_epoch_s": clock["start_epoch_s"], "end_epoch_s": clock["end_epoch_s"],
                    "phase": "dry_snow_v1", "producer_profile": "EXTERNAL_HP_CALORIC_V1",
                    "caloric_model_id": "EXTERNAL_DRY_SNOW_V1", "mass_kg_m2": row[5] * 3600.0,
                    "enthalpy_j_m2": None, "temperature_k": None,
                    "receiver_lineage": f"native-b-full-may-snow-material-{k}",
                    "provenance": {"humidity_convention": "DirectVaporPressure",
                        "conversion_method": f"External e=PS*q/(0.622+0.378*q); May weather row {h} P/q at matching hour",
                        "conversion_reference": "NOAA flux handbook PSD-311v3 specific humidity; crates/openwepp-hillslope-orchestrator/src/direct_runtime/may_point.txt",
                        "source_identity": receipt_id,
                        "support": f"run:20240501:tile-slot:0:provider-slot:0:clock:{k}:end:{1800*(k+1)}:kg_m2_tile;ASSUMED_FOR_EXECUTION",
                        "units": "Pa"}}
            clocks.append(clock)
    day["cold_snow"] = {"control": "ASSUMED_FOR_EXECUTION", "support_id": result["cold_support"]["support_id"], "clocks": clocks}
    out = HERE / "full-may-stage.json"
    out.write_text(json.dumps(result, indent=2, allow_nan=False) + "\n")
    return out

def seal():
    stage = json.loads((HERE / "full-may-stage.json").read_text())
    witness = json.loads((HERE / "full-may-receipt-witnesses.json").read_text())
    records = {r["receipt_id"]: r for r in witness["receipts"]}
    for clock in stage["days"][0]["cold_snow"]["clocks"]:
        receipt = clock["right_endpoint_dry_snow"]
        if receipt is not None:
            record = records.pop(receipt["receipt_id"])
            assert receipt["mass_kg_m2"].hex() == record["mass_kg_m2"].hex()
            receipt["enthalpy_j_m2"] = record["enthalpy_j_m2"]
            receipt["temperature_k"] = record["temperature_k"]
            receipt["solver_witness"] = {**record["producer_input"], **record["solver_witness"]}
    assert not records
    out = HERE / "full-may-control-v2.json"
    out.write_text(json.dumps(stage, indent=2, allow_nan=False) + "\n")
    return out

if __name__ == "__main__":
    import sys
    if sys.argv[1:] == ["prepare"]:
        out = prepare()
    elif sys.argv[1:] == ["seal"]:
        out = seal()
    else:
        raise SystemExit("usage: build_full_may_control.py prepare|seal")
    print(json.dumps({"path": str(out), "sha256": digest(out)}, indent=2))
