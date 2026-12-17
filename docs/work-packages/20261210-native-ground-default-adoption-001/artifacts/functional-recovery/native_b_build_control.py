#!/usr/bin/env python3
"""Assemble the prospective prescribed V2 control; never execute the owner.

Physical initial data come from the existing Rust May model export. Hours1–5
and the first sealed P/H/T are retained. Later forcing is the prospectively
prescribed hour6 repeat, not a fitted or observed trajectory.
"""
import copy
import hashlib
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
SNOW = ROOT / "docs/work-packages/20261212-native-inputs-snow-composition-001"

def load(path):
    return json.loads(path.read_text())

def ordered(values):
    total = 0.0
    for value in values:
        total += value
    return total

def provenance(method, source):
    return {"producer_id": "native-b-prescribed-control", "source_uri": source,
            "method": method, "assumptions": ["ASSUMED_FOR_EXECUTION; not observed or calibrated"]}

def build():
    model = load(HERE / "native-b-model-input-export.json")
    arrival = load(SNOW / "artifacts/may/arrival.json")
    original = load(ROOT / "tests/fixtures/native_supplied/two_days.json")
    result = copy.deepcopy(original)
    result["version"] = 2
    result["days"] = result["days"][:1]
    binding = result["run_binding"]
    replacements = {"source": "native-b-prescribed-20240501", "provider": model["provider_id"],
                    "tile": model["tile_id"], "area": model["area_id"],
                    "2026-01-01": "2024-05-01", "2026-01-01T00:00:00Z": "2024-05-01T00:00:00Z"}
    def rebind(value):
        if isinstance(value, dict):
            return {key: (20240501 if key == "run_id" else 1.0 if key == "area_m2" else rebind(item))
                    for key, item in value.items()}
        if isinstance(value, list):
            return [rebind(item) for item in value]
        return replacements.get(value, value) if isinstance(value, str) else value
    result = rebind(result)
    binding = result["run_binding"]
    init = result["initial"]
    init["native_parameters"] = model["native_parameters"]
    init["mass_temperature_seed"] = model["mass_temperature_seed"]
    init["provenance"] = provenance(model["initial_column_method"], "native-b-model-input-export.json")
    seed = init["mass_temperature_seed"]
    assert len(seed["soil_total_water_kg_m2"]) == 10
    # Exact equality to the retained initial state is a source-custody check,
    # not numerical acceptance of a new trajectory.
    assert arrival["initial"]["litter"] == [seed["litter_total_water_kg_m2"], model["initial_enthalpy_j_m2"]["litter"], seed["litter_temperature_k"]]
    assert arrival["initial"]["soil"] == [list(x) for x in zip(seed["soil_total_water_kg_m2"], model["initial_enthalpy_j_m2"]["soil"], seed["soil_temperature_k"])]
    hydraulic = result["hydraulics"]
    hydraulic["layers"] = model["layers"]
    hydraulic["provenance"] = provenance(model["hydraulic_method"], "native-b-model-input-export.json")
    # Exact configuration from rme_plant_free::packet_from_sources and the
    # constructors it uses, explicitly serialized rather than runtime defaults.
    hydraulic["percolation"].update(soil_water_initial_m=ordered(seed["soil_total_water_kg_m2"])/1000.0,
                                   reconcile_legacy_soil_water_from_layers=False)
    hydraulic["subsurface"].update(avg_slope_1=math.tan(math.radians(13.2)), soil_depth_m=1.42,
                                  solwpv_mode=2006, mofe_hourly_carry_arrays_enabled=False, drain_depth_m=0.5)
    for layer, mass in zip(hydraulic["layers"], seed["soil_total_water_kg_m2"]):
        # NP15 explicitly specifies this projection/order from authoritative W.
        # The historical FC*depth path differs by one ulp in two layers; the
        # separate retained difference artifact reports that without changing W.
        layer["theta_m"] = mass/1000.0-layer["residual_theta_1"]*layer["depth_m"]
    day = result["days"][0]
    for plant in [result["plant_free"]["initial"], day["plant_free_day"]]:
        plant["provenance"] = provenance("explicit zero plant/operation/tissue control", "package.md#frozen-first-b-cold-day-input-prescription")
        plant["demand_witness"]["provenance"] = provenance("prescribed zero root demand and PT carrier", "package.md")
        plant["litter"]["provenance"] = provenance("unchanged modeled dry Napoly litter", "native-b-model-input-export.json")
    day["root_demand"]["provenance"] = provenance("prescribed zero root demand and PT carrier", "package.md")
    day["forcing_source"] = provenance("retained May hours1–5; prescribed hour6 repeat for hours6–24", "crates/openwepp-hillslope-orchestrator/src/direct_runtime/may_point.txt")
    rows = [list(map(float,line.split())) for line in (ROOT / "crates/openwepp-hillslope-orchestrator/src/direct_runtime/may_point.txt").read_text().splitlines()]
    for h, request in enumerate(day["requests"]):
        row = rows[h] if h < 5 else rows[5]
        air, q, u, v, pressure, _, lw, *sw = row
        request["boundary"].update(pressure_pa=pressure, wind_m_s=math.hypot(u,v), reference_height_m=10.0,
                                   displacement_m=0.0, momentum_roughness_m=0.01, ground_roughness_m=0.01,
                                   vis_albedo_1=0.10, nir_albedo_1=0.18, emissivity_1=0.96)
        request["forcing"].update(boundary_temperature_k=air, specific_humidity_kg_kg=q, lw_down_w_m2=lw,
                                  rain_kg_m2_s=0.0, ground_snow_kg_m2=0.0, terminal_packet=False)
        for key, power in zip(["sw_direct_vis_w_m2","sw_diffuse_vis_w_m2","sw_direct_nir_w_m2","sw_diffuse_nir_w_m2"],sw):
            request["forcing"][key] = power
        receipt = day["rain_receipts"][h]
        receipt["receipt_id"] = f"native-b-zero-rain-{h}"
        receipt["provenance"] = provenance("explicit zero liquid receipt", "package.md")
    layers = hydraulic["layers"]
    wb = day["wb14"]
    wb.update(effective_conductivity_m_s=layers[0]["conductivity_m_s"],
              matric_potential_m=layers[0]["depth_m"]*max(0.0,layers[0]["field_capacity_theta_1"]-layers[0]["residual_theta_1"]),
              storage_capacity_m=ordered(max(0.0,x["upper_limit_m"]-x["frozen_water_m"]-x["theta_m"]) for x in layers[:2]))
    wb["provenance"] = provenance("exact unadjusted RME WB14 input mapping", "rme_plant_free::packet_from_sources")
    result["cold_support"] = {
        "support_id":"native-b-cold-support", "material":{"density_kg_m3":100.0,"grain_radius_um":100.0},
        "site":{"provider_id":binding["provider_id"],"area_id":binding["area_id"],"latitude_deg":43.068584402488334,
                "longitude_deg":243.24110665529216,"elevation_m":1770.1371484375,"timezone":"UTC"},
        "cover":{"sigma_topo_m":25.0,"provenance":provenance("preserved prescribed May SnowCover parameter", "03_executor::install_may_arrival")},
        "raw_basis":{"basis_id":"OPENWEPP_COLD_RAW_BASIS_V1","sha256":"183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7","length_bytes":9227603}}
    clocks = []
    for k in range(48):
        clock = {"clock_ordinal":k,"start_epoch_s":1800*k,"end_epoch_s":1800*(k+1),
                 "thermal_interval_id":1000+2*k,"cover_proposal_id":1001+2*k,"right_endpoint_dry_snow":None}
        if k == 9 or k >= 11 and k % 2 == 1:
            first = k == 9
            receipt_id = f"native-b-dry-endpoint-{k}"
            clock["right_endpoint_dry_snow"] = {
                "receipt_id":receipt_id, **{key:binding[key] for key in ("run_id","source_id","provider_id","tile_id","area_id")},
                "utc_date":"2024-05-01","day_ordinal":0,"clock_ordinal":k,
                "start_epoch_s":clock["start_epoch_s"],"end_epoch_s":clock["end_epoch_s"],
                "phase":"dry_snow_v1","producer_profile":"EXTERNAL_HP_CALORIC_V1","caloric_model_id":"EXTERNAL_DRY_SNOW_V1",
                "mass_kg_m2":arrival["snow"]["mass_kg_m2"] if first else 0.0007199999999999999,
                "enthalpy_j_m2":arrival["snow"]["enthalpy_j_m2"] if first else -5.0267116295411896,
                "temperature_k":arrival["snow"]["donor_temperature_k"] if first else 269.83492690887067,
                "receiver_lineage":f"native-b-snow-material-{k}",
                "provenance":{"humidity_convention":"DirectVaporPressure",
                              "conversion_method":"External e=PS*q/(0.622+0.378*q); sealed P/H/T copied, no caloric regeneration",
                              "conversion_reference":"NOAA flux handbook PSD-311v3 specific humidity; retained May endpoint receipt",
                              "source_identity":receipt_id,
                              "support":f"run:20240501:tile-slot:0:provider-slot:0:clock:{k}:end:{1800*(k+1)}:kg_m2_tile;ASSUMED_FOR_EXECUTION",
                              "units":"Pa"}}
        clocks.append(clock)
    day["cold_snow"] = {"control":"ASSUMED_FOR_EXECUTION","support_id":"native-b-cold-support","clocks":clocks}
    # NP18 completes PC5 receipt custody; preserve every prior physical field.
    old = load(HERE / "native-b-cold-control-v2.json")
    assert result == old, "the prescribed physical control must not change"
    replay = load(HERE / "native-b-receipt-witness-replay-r2.json")
    witnesses = {x["receipt_id"]: x for x in replay["receipts"]}
    assert len(witnesses) == len(replay["receipts"]) == 20
    for clock in clocks:
        receipt = clock["right_endpoint_dry_snow"]
        if receipt is None:
            continue
        evidence = witnesses.pop(receipt["receipt_id"])
        for field in ("mass_kg_m2", "enthalpy_j_m2", "temperature_k"):
            assert receipt[field] == evidence[field], "sealed physical operand changed"
        assert evidence["physical_operands_bit_identical"] is True
        receipt["solver_witness"] = {**evidence["producer_input"], **evidence["solver_witness"]}
    assert not witnesses
    # Retain the prior metadata-complete draft verbatim. Correct only the two
    # canonical derived hydraulic aggregates before any physical measurement.
    previous = HERE / "native-b-cold-control-v2-witness.json"
    assert json.dumps(result,indent=2,allow_nan=False)+"\n" == previous.read_text()
    changes = []
    for obj, key, value, source in (
        (hydraulic["percolation"], "soil_water_initial_m",
         ordered(layer["theta_m"] for layer in hydraulic["layers"]),
         "ordered sum of layer theta_m; supplied_native.rs initial_hydraulics"),
        (hydraulic["subsurface"], "soil_depth_m",
         ordered(init["native_parameters"]["soil_depth_m"]),
         "ordered sum of native soil_depth_m; SC-NATIVEPARAM-001"),
    ):
        changes.append({"field":key,"previous":obj[key],"previous_hex":obj[key].hex(),
                        "corrected":value,"corrected_hex":value.hex(),"source":source})
        obj[key] = value
    out = HERE / "native-b-cold-control-v2-hydraulic-r3.json"
    out.write_text(json.dumps(result,indent=2,allow_nan=False)+"\n")
    (HERE / "native-b-hydraulic-aggregate-correction-r3.json").write_text(json.dumps({
        "status":"PREMEASUREMENT_DRAFT_CORRECTION_NO_TRAJECTORY",
        "previous_file":previous.name,"previous_sha256":hashlib.sha256(previous.read_bytes()).hexdigest(),
        "corrected_file":out.name,"corrected_sha256":hashlib.sha256(out.read_bytes()).hexdigest(),
        "changes":changes,"physical_seed_forcing_receipts_unchanged":True,
    },indent=2,allow_nan=False)+"\n")
    print(json.dumps({"path":str(out),"sha256":hashlib.sha256(out.read_bytes()).hexdigest(),
                      "initial_source_exact":True,"layers":10,"hours":24,"clocks":48,
                      "endpoint_receipts":sum(c["right_endpoint_dry_snow"] is not None for c in clocks),
                      "status":"DRAFT_INPUT_ONLY_NOT_EXECUTED"},indent=2))

if __name__ == "__main__":
    build()
