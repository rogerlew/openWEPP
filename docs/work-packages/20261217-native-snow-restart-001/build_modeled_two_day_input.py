#!/usr/bin/env python3
"""Create the frozen, explicitly modeled two-day V2 restart input.

The second day is not observed May 2 weather. It reuses the validated May 1
radiative/meteorological packet under regenerated May-2 clock identities; it
does not invent forcing perturbations, relabel snow receipts, or claim weather.
"""
import copy
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SOURCE = ROOT / "docs/work-packages/20261217-native-snow-depletion-001/artifacts/may-candidate-r9/run/full-may-control-v2.json"
OUT = Path(__file__).resolve().parent / "inputs/two-day-modeled-v2.json"

wire = json.loads(SOURCE.read_text())
assert wire["version"] == 2 and len(wire["days"]) == 1
second = copy.deepcopy(wire["days"][0])
identity = second["identity"]
identity.update({"day_ordinal": 1, "utc_date": "2024-05-02", "start_epoch_s": 86400,
                 "end_epoch_s": 172800, "day_interval_id": 2})
for joined in (second["wb14"], second["root_demand"]):
    joined["identity"] = copy.deepcopy(identity)
for hour, request in enumerate(second["requests"]):
    request["interval_id"] += 24
    request["start_epoch_s"] += 86400
    request["forcing"]["terminal_packet"] = False
    request["provenance"]["method"] = "ASSUMED_FOR_EXECUTION modeled cold continuation: validated May-1 forcing carried under regenerated May-2 UTC identities; not observed May-2 weather"
    request["provenance"]["assumptions"] = ["ASSUMED_FOR_EXECUTION; modeled plant-free cold continuation, not observation"]
for hour, receipt in enumerate(second["rain_receipts"]):
    receipt.update({"utc_date": "2024-05-02", "day_ordinal": 1, "hour_ordinal": hour,
                    "interval_id": receipt["interval_id"] + 24,
                    "start_epoch_s": receipt["start_epoch_s"] + 86400,
                    "end_epoch_s": receipt["end_epoch_s"] + 86400,
                    "receipt_id": f"native-b-modeled-zero-liquid-{hour + 24}"})
    receipt["provenance"]["method"] = "ASSUMED_FOR_EXECUTION modeled cold continuation; no observed May-2 liquid receipt"
    receipt["provenance"]["assumptions"] = ["ASSUMED_FOR_EXECUTION; modeled plant-free cold continuation, not observation"]
second["plant_free_day"]["day_ordinal"] = 1
second["plant_free_day"]["utc_date"] = "2024-05-02"
second["plant_free_day"]["support_start_epoch_s"] = 86400
second["plant_free_day"]["support_end_epoch_s"] = 172800
for clock in second["cold_snow"]["clocks"]:
    clock["clock_ordinal"] += 48
    clock["start_epoch_s"] += 86400
    clock["end_epoch_s"] += 86400
    clock["thermal_interval_id"] += 96
    clock["cover_proposal_id"] += 96
    # The modeled continuation carries the committed cold pack but does not
    # relabel May-1 dry-snow receipts as observed May-2 deposition.
    clock["right_endpoint_dry_snow"] = None
wire["days"].append(second)
OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_text(json.dumps(wire, indent=2, sort_keys=True) + "\n")
