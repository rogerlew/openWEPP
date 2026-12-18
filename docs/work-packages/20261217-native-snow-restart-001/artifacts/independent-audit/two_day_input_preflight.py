#!/usr/bin/env python3
"""Input-only admission record for the independent 96-clock snow reference.

This deliberately knows nothing about checkpoint serialization or produced
states.  It freezes a complete physical-input sequence before the independent
trajectory is allowed to run.
"""
from __future__ import annotations

import hashlib
import json
import math
import sys
from pathlib import Path


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def finite(value: object, name: str) -> float:
    number = float(value)
    if not math.isfinite(number):
        raise ValueError(f"nonfinite {name}")
    return number


def main(input_path: str) -> None:
    path = Path(input_path)
    wire = json.loads(path.read_text())
    if wire.get("schema") != "openwepp.supplied-native-ground" or wire.get("version") != 2:
        raise ValueError("requires supplied-native-ground V2")
    days = wire.get("days")
    if not isinstance(days, list) or len(days) != 2:
        raise ValueError("requires exactly two supplied days")
    run = wire["run_binding"]
    expected_start = None
    records = []
    all_requests = []
    for expected_day, day in enumerate(days):
        identity = day["identity"]
        if int(identity["day_ordinal"]) != expected_day:
            raise ValueError("nonconsecutive day ordinal")
        start, end = int(identity["start_epoch_s"]), int(identity["end_epoch_s"])
        if end - start != 86400:
            raise ValueError("day is not 86400 s")
        if expected_start is not None and start != expected_start:
            raise ValueError("day boundary is not contiguous")
        # These distinct receivers are a deliberate anti-alias check: copying
        # a day-one object while changing only the enclosing day identity would
        # otherwise produce a superficially chronological two-day wire.
        for receiver in ("wb14", "root_demand"):
            if day[receiver]["identity"] != identity:
                raise ValueError(f"{receiver} day binding")
        plant = day["plant_free_day"]
        if (plant["day_ordinal"] != expected_day or plant["utc_date"] != identity["utc_date"]
                or plant["support_start_epoch_s"] != start or plant["support_end_epoch_s"] != end):
            raise ValueError("plant-free day binding")
        requests = day["requests"]
        if len(requests) != 24:
            raise ValueError("requires 24 hourly requests per day")
        day_records = []
        for offset, request in enumerate(requests):
            req_start = int(request["start_epoch_s"])
            duration = int(request["duration_s"])
            if duration != 3600 or req_start != start + 3600 * offset:
                raise ValueError("noncontiguous hourly request chronology")
            forcing = request["forcing"]
            if forcing["terminal_packet"] is not False:
                raise ValueError("terminal packet is not admitted in the independent V2 reference")
            for key in ("boundary_temperature_k", "specific_humidity_kg_kg", "lw_down_w_m2",
                        "rain_kg_m2_s", "ground_snow_kg_m2"):
                finite(forcing[key], f"day {expected_day} hour {offset} {key}")
            if finite(forcing["rain_kg_m2_s"], "rain") < 0 or finite(forcing["ground_snow_kg_m2"], "snow") < 0:
                raise ValueError("negative material forcing")
            for key in ("sw_direct_vis_w_m2", "sw_diffuse_vis_w_m2", "sw_direct_nir_w_m2", "sw_diffuse_nir_w_m2"):
                if finite(forcing[key], key) < 0:
                    raise ValueError("negative shortwave forcing")
            receipt = {"start_epoch_s": req_start, "duration_s": duration,
                       "interval_id": request["interval_id"],
                       "ground_snow_kg_m2": finite(forcing["ground_snow_kg_m2"], "snow")}
            day_records.append(receipt)
            all_requests.append(receipt)
        records.append({"day_ordinal": expected_day, "utc_date": identity["utc_date"],
                        "start_epoch_s": start, "end_epoch_s": end,
                        "receiver_bindings": {"wb14": True, "root_demand": True, "plant_free_day": True},
                        "requests": day_records})
        expected_start = end
    print(json.dumps({
        "schema": "openwepp.independent-snow-restart-input-preflight",
        "version": 1,
        "status": "PASS",
        "input": str(path), "input_sha256": digest(path),
        "run_binding": {key: run[key] for key in ("run_id", "source_id", "provider_id", "tile_id", "area_id", "area_m2", "calendar", "epoch_utc")},
        "days": records,
        "physical_clock_count": len(all_requests) * 2,
        "hourly_request_count": len(all_requests),
        "checkpoint_not_read": True,
        "publication_not_read": True,
    }, indent=2, sort_keys=True))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("usage: two_day_input_preflight.py SUPPLIED_V2_INPUT")
    main(sys.argv[1])
