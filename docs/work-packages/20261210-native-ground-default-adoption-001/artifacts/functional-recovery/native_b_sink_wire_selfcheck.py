#!/usr/bin/env python3
"""Synthetic SinkV2 grammar checks only; this is not a physical trajectory."""
from copy import deepcopy
from pathlib import Path

import native_b_oracle as audit


HERE = Path(__file__).resolve().parent


def fixture():
    wire = audit.load_json(HERE / "native-b-cold-control-v2-hydraulic-r3.json")
    run, day = wire["run_binding"], wire["days"][0]
    ident = day["identity"]
    soil = {key: 0.0 for key in ("total_water_kg_m2", "liquid_kg_m2", "ice_kg_m2", "enthalpy_j_m2", "temperature_k")}
    column = {"litter": {**soil, "capacity_state": "Free"}, "soil": [dict(soil) for _ in range(10)]}
    ledger = {key: 0.0 for key in audit.LEDGER_KEYS}
    residual = {key: 0.0 for key in audit.RESIDUAL_KEYS}
    authoritative = {key: 0.0 for key in audit.AUTHORITATIVE_KEYS}
    cover = lambda ordinal: {"fraction": 0.0, "history_kg_m2": 0.0, "prior_drainage_kg_m2": 0.0,
                             "shape_exponent": 8.0, "sigma_topo_m": 25.0,
                             "next_clock": {"tile": 0, "provider": 0, "ordinal": ordinal,
                                            "exact_start_seconds": ordinal * 1800,
                                            "exact_end_seconds": (ordinal + 1) * 1800}}
    clocks = []
    for k in range(48):
        clocks.append({"identity": {"tile": 0, "provider": 0, "ordinal": k,
                                     "exact_start_seconds": k * 1800, "exact_end_seconds": (k + 1) * 1800},
                       "request_interval_id": k // 2 + 1, "thermal_interval_id": 1000 + 2*k,
                       "cover_proposal_id": 1001 + 2*k, "pre_snow": None, "post_snow": None,
                       "pre_cover": cover(k), "post_cover": cover(k + 1), "endpoint_receipt": None,
                       "ground": {"pre_state": deepcopy(column), "post_state": deepcopy(column), "ledger": dict(ledger),
                                  "top_litter_debit_j_m2": 0.0, "top_soil_credit_j_m2": 0.0,
                                  "internal_owner_debits_j_m2": [0.0]*9, "internal_receiver_credits_j_m2": [0.0]*9,
                                  "soil_melt_kg_m2": [0.0]*10, "soil_freeze_kg_m2": [0.0]*10,
                                  "snow_contact_out_j_m2": 0.0},
                       "snow": {key: 0.0 for key in audit.SNOW_FLUX_KEYS}, "radiation": None})
    hourly = []
    partitions = []
    for h in range(24):
        hourly.append({"hour_ordinal": h, "interval_id": h + 1, "receipt_id": day["rain_receipts"][h]["receipt_id"],
                       "pre_state": deepcopy(column), "post_state": deepcopy(column), "ledger": dict(ledger),
                       "top_litter_debit_j_m2": 0.0, "top_soil_credit_j_m2": 0.0,
                       "internal_owner_debits_j_m2": [0.0]*9, "internal_receiver_credits_j_m2": [0.0]*9,
                       "soil_melt_kg_m2": [0.0]*10, "soil_freeze_kg_m2": [0.0]*10,
                       "transport_soil_melt_kg_m2": [0.0]*10, "transport_soil_freeze_kg_m2": [0.0]*10,
                       "snow_contact_out_j_m2": 0.0, "edges": []})
        partitions.append({"hour_ordinal": float(h), "ingress_kg_m2": 0.0, "infiltration_kg_m2": 0.0,
                           "retention_kg_m2": 0.0, "runoff_kg_m2": 0.0, "ingress_j_m2": 0.0,
                           "infiltration_j_m2": 0.0, "retention_j_m2": 0.0, "runoff_j_m2": 0.0})
    sink = {"schema": "openwepp.native-daily-sink", "version": 2,
            "sink_id": {"run_id": run["run_id"], "lane_id": 0, "day_ordinal": 0, "day_interval_id": 1},
            "binding": deepcopy(run), "identity": deepcopy(ident), "requests": deepcopy(day["requests"]),
            "rain_receipts": deepcopy(day["rain_receipts"]), "initial_state": deepcopy(column), "final_state": deepcopy(column),
            "authoritative": authoritative,
            "diagnostics": {"hourly": hourly, "vapor_energy_in_j_m2": 0.0, "vapor_energy_out_j_m2": 0.0,
                            "wb14_partitions": partitions, "gross_melt_kg_m2": 0.0, "gross_freeze_kg_m2": 0.0},
            "residuals": dict(residual), "plant_free": deepcopy(day["plant_free_day"]),
            "cold_snow": {"control": "ASSUMED_FOR_EXECUTION", "raw_basis_sha256": audit.EXPECTED_RAW_BASIS,
                          "initial_snow": None, "final_snow": None, "initial_cover": cover(0), "final_cover": cover(48),
                          "clocks": clocks, "snow_residuals": dict(residual), "combined_residuals": dict(residual)}}
    return wire, sink


def main() -> None:
    _, sink = fixture()
    audit.check_v2_cold_sink(sink)
    print("PASS synthetic 10-layer SinkV2 grammar only; NOT a physical trajectory")
    tests = [
        ("request unknown", lambda x: x["requests"][0].update(unknown=0)),
        ("request terminal type", lambda x: x["requests"][0]["forcing"].update(terminal_packet=0)),
        ("rain support", lambda x: x["rain_receipts"][0].update(end_epoch_s=1)),
        ("plant support", lambda x: x["plant_free"].update(support_end_epoch_s=1)),
        ("plant unknown", lambda x: x["plant_free"]["state"].update(unknown=0)),
        ("cold initial endpoint", lambda x: x["cold_snow"].update(initial_cover=deepcopy(sink["cold_snow"]["clocks"][1]["pre_cover"]))),
        ("cold final endpoint", lambda x: x["cold_snow"].update(final_snow={"bad": 0})),
    ]
    for label, mutate in tests:
        bad = deepcopy(sink); mutate(bad)
        try:
            audit.check_v2_cold_sink(bad)
        except ValueError:
            print("REJECTED", label)
            continue
        raise AssertionError(f"accepted {label}")


if __name__ == "__main__":
    main()
