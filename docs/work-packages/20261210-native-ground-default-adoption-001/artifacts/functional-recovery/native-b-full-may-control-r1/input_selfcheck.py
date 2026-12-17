#!/usr/bin/env python3
"""Source-custody self-check for the full-May artifact; does not run a model."""
import hashlib
import json
import math
import struct
import copy
from pathlib import Path

HERE = Path(__file__).resolve().parent
FR = HERE.parent
ROOT = HERE.parents[5]
WEATHER = ROOT / "crates/openwepp-hillslope-orchestrator/src/direct_runtime/may_point.txt"
SOURCE = FR / "native-b-cold-control-v2-hydraulic-r3.json"
MODEL = FR / "native-b-model-input-export.json"
OUT = HERE / "full-may-control-v2.json"
WITNESS = HERE / "full-may-receipt-witnesses.json"

def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def bits(value): return struct.pack(">d", value)
def ordered(values):
    total = 0.0
    for value in values: total += value
    return total
def main():
    source, out, witness, model = map(lambda p: json.loads(p.read_text()), (SOURCE, OUT, WITNESS, MODEL))
    rows = [list(map(float, line.split())) for line in WEATHER.read_text().splitlines() if line]
    assert len(rows) == len(out["days"][0]["requests"]) == 24
    # Frozen original V2 hydraulic projection and all non-weather state remain exact.
    for key in ("initial", "hydraulics", "plant_free", "cold_support", "run_binding"):
        assert out[key] == source[key], key
    source_day, out_day = source["days"][0], out["days"][0]
    for key in ("plant_free_day", "root_demand", "wb14"):
        assert out_day[key] == source_day[key], key
    assert out["initial"]["native_parameters"] == model["native_parameters"]
    assert out["initial"]["mass_temperature_seed"] == model["mass_temperature_seed"]
    expected_layers = copy.deepcopy(model["layers"])
    for layer, water in zip(expected_layers, model["mass_temperature_seed"]["soil_total_water_kg_m2"]):
        layer["theta_m"] = water/1000.0-layer["residual_theta_1"]*layer["depth_m"]
    assert out["hydraulics"]["layers"] == expected_layers
    assert out["hydraulics"]["percolation"]["soil_water_initial_m"] == ordered(layer["theta_m"] for layer in out["hydraulics"]["layers"])
    assert out["hydraulics"]["subsurface"]["soil_depth_m"] == ordered(out["initial"]["native_parameters"]["soil_depth_m"])
    positive = []
    identity = out_day["identity"]
    binding = out["run_binding"]
    assert identity == {"source_id":binding["source_id"], "provider_id":binding["provider_id"], "tile_id":binding["tile_id"],
                        "area_id":binding["area_id"], "day_ordinal":0, "utc_date":"2024-05-01",
                        "start_epoch_s":0, "end_epoch_s":86400, "day_interval_id":1}
    for hour, (row, request) in enumerate(zip(rows, out_day["requests"])):
        air, q, u, v, pressure, rate, lw, *sw = row
        assert request["boundary"]["pressure_pa"] == pressure
        assert request["boundary"]["wind_m_s"] == math.hypot(u, v)
        assert request["interval_id"] == hour + 1 and request["start_epoch_s"] == 3600*hour and request["duration_s"] == 3600
        request_provenance = request["provenance"]
        assert request_provenance["producer_id"] == "native-b-full-may-input-preparation-r1"
        assert request_provenance["source_uri"] == f"crates/openwepp-hillslope-orchestrator/src/direct_runtime/may_point.txt:row:{hour}"
        assert request_provenance["method"] == f"authenticated May weather row {hour} copied exactly; timing/phase prescribed separately"
        assert request_provenance["assumptions"] == ["ASSUMED_FOR_EXECUTION; weather source remains distinct"]
        assert request["forcing"]["boundary_temperature_k"] == air
        assert request["forcing"]["specific_humidity_kg_kg"] == q
        assert request["forcing"]["lw_down_w_m2"] == lw
        for key, value in zip(("sw_direct_vis_w_m2", "sw_diffuse_vis_w_m2", "sw_direct_nir_w_m2", "sw_diffuse_nir_w_m2"), sw): assert request["forcing"][key] == value
        assert request["forcing"]["rain_kg_m2_s"] == 0.0
        assert request["forcing"]["ground_snow_kg_m2"] == 0.0 and request["forcing"]["terminal_packet"] is False
        liquid = out_day["rain_receipts"][hour]
        assert liquid["receipt_id"] == f"native-b-zero-liquid-{hour}" and liquid["hour_ordinal"] == hour
        assert liquid["interval_id"] == hour+1 and liquid["start_epoch_s"] == 3600*hour and liquid["end_epoch_s"] == 3600*(hour+1)
        assert liquid["phase"] == liquid["caloric_profile"] == "liquid_v1" and liquid["rain_rate_kg_m2_s"] == liquid["mass_kg_m2"] == liquid["enthalpy_j_m2"] == 0
        assert liquid["provenance"]["producer_id"] == "native-b-full-may-input-preparation-r1"
        first, second = out_day["cold_snow"]["clocks"][2*hour:2*hour+2]
        assert first["right_endpoint_dry_snow"] is None
        receipt = second["right_endpoint_dry_snow"]
        if rate == 0.0: assert receipt is None
        else:
            assert receipt is not None and receipt["mass_kg_m2"] == rate * 3600.0
            assert receipt["enthalpy_j_m2"] is not None and receipt["temperature_k"] is not None
            positive.append(receipt["receipt_id"])
    forcing_provenance = out_day["forcing_source"]
    assert forcing_provenance["producer_id"] == "native-b-full-may-input-preparation-r1"
    assert forcing_provenance["source_uri"] == "crates/openwepp-hillslope-orchestrator/src/direct_runtime/may_point.txt"
    assert forcing_provenance["method"] == "all 24 authenticated May rows copied exactly; dry timing/phase prescribed separately"
    assert forcing_provenance["assumptions"] == ["ASSUMED_FOR_EXECUTION; weather source remains distinct"]
    witness_records = {r["receipt_id"]: r for r in witness["receipts"]}
    assert positive == list(witness_records)
    seen_clock_ids, seen_interval_ids, seen_receipt_ids = set(), set(), set()
    for clock in out_day["cold_snow"]["clocks"]:
        k = clock["clock_ordinal"]
        assert k not in seen_clock_ids and clock["start_epoch_s"] == 1800*k and clock["end_epoch_s"] == 1800*(k+1)
        seen_clock_ids.add(k)
        assert clock["thermal_interval_id"] == 1000+2*k and clock["cover_proposal_id"] == 1001+2*k
        assert clock["thermal_interval_id"] not in seen_interval_ids and clock["cover_proposal_id"] not in seen_interval_ids
        seen_interval_ids.update((clock["thermal_interval_id"], clock["cover_proposal_id"]))
        receipt = clock["right_endpoint_dry_snow"]
        if receipt is None: continue
        assert receipt["receipt_id"] not in seen_receipt_ids and receipt["clock_ordinal"] == k
        assert receipt["start_epoch_s"] == clock["start_epoch_s"] and receipt["end_epoch_s"] == clock["end_epoch_s"]
        assert receipt["utc_date"] == "2024-05-01" and receipt["day_ordinal"] == 0
        binding_keys = ("run_id", "source_id", "provider_id", "tile_id", "area_id")
        assert {key: receipt[key] for key in binding_keys} == {key: out["run_binding"][key] for key in binding_keys}
        assert receipt["phase"] == "dry_snow_v1" and receipt["producer_profile"] == "EXTERNAL_HP_CALORIC_V1"
        assert receipt["caloric_model_id"] == "EXTERNAL_DRY_SNOW_V1" and receipt["provenance"]["humidity_convention"] == "DirectVaporPressure"
        assert receipt["provenance"]["units"] == "Pa"
        hour = k // 2
        assert receipt["provenance"]["conversion_method"] == f"External e=PS*q/(0.622+0.378*q); May weather row {hour} P/q at matching hour"
        assert receipt["provenance"]["conversion_reference"] == "NOAA flux handbook PSD-311v3 specific humidity; crates/openwepp-hillslope-orchestrator/src/direct_runtime/may_point.txt"
        assert receipt["provenance"]["source_identity"] == receipt["receipt_id"]
        assert receipt["provenance"]["support"] == f"run:20240501:tile-slot:0:provider-slot:0:clock:{k}:end:{1800*(k+1)}:kg_m2_tile;ASSUMED_FOR_EXECUTION"
        assert receipt["receiver_lineage"] == f"native-b-full-may-snow-material-{k}"
        record = witness_records[receipt["receipt_id"]]
        for field in ("mass_kg_m2", "enthalpy_j_m2", "temperature_k"):
            assert receipt[field] == record[field]
        assert bits(receipt["enthalpy_j_m2"]) == bits(receipt["mass_kg_m2"] * (2106.0 * (receipt["temperature_k"] - 273.15)))
        assert receipt["solver_witness"] == {**record["producer_input"], **record["solver_witness"]}
        seen_receipt_ids.add(receipt["receipt_id"])
    assert seen_clock_ids == set(range(48)) and len(seen_interval_ids) == 96 and len(seen_receipt_ids) == len(witness_records)
    result = {"status":"PASS_ARTIFACT_INPUT_CUSTODY_ONLY_NOT_EXECUTED", "weather_rows":24, "clock_custody":48,
      "positive_dry_points":len(positive), "first_half_null":24,
      "source_hashes":{"may_point.txt":sha(WEATHER), "native-b-model-input-export.json":sha(MODEL),
        "validated_original_v2_hydraulic_projection":sha(SOURCE), "full-may-control-v2.json":sha(OUT),
        "canonical_external_witnesses":sha(WITNESS), "frozen_native_b_build_control.py":sha(FR / "native_b_build_control.py")},
      "assertions":{"all24_weather_rows_exact":True,"no_hour6_repeat":True,"no_sw_plateau":True,"no_hour16_reinitialization":True,
        "initial_material_cover_plantfree_hydraulics_unchanged":True,"positive_receipts_from_canonical_external_producer":True,
        "wind_identity_clock_receipt_provenance_witness_custody":True,
        "request_provenance_interval_and_h_bit_formula_custody":True,
        "complete_day_liquid_receipt_and_model_export_projection_custody":True}}
    (HERE / "input-selfcheck.json").write_text(json.dumps(result,indent=2)+"\n")
    print(json.dumps(result,indent=2))
if __name__ == "__main__": main()
