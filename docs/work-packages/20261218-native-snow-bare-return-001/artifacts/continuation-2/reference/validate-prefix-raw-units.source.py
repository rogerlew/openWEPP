#!/usr/bin/env python3
"""Raw prefix rate-to-total/area-basis guards used by the R20 full96 proof."""
from __future__ import annotations

import copy
import hashlib
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
PREFIX = Path("/workdir/.cache/openwepp/reference-inputs/native-snow-bare-return-20261218/may-bare-prefix-r13.json")


def validate(data):
    for arm, rows in data["rows_by_producer_profile_arm"].items():
        for row in rows:
            for step in row["accepted_step_trace"]:
                dt = step["duration_s"] / 2.
                if not math.isfinite(dt) or dt <= 0.:
                    raise ValueError("duration")
                for side in ("fine_first", "fine_second"):
                    totals = step[f"{side}_external_components"]
                    rates = step[f"{side}_operands"]
                    keys = step["component_keys"]
                    if len(totals) != len(keys):
                        raise ValueError("component cardinality")
                    for total, key in zip(totals, keys, strict=True):
                        if key == "top_conduction_w_m2":
                            rate = rates["interfaces_downward_w_m2"][0]
                        else:
                            rate = rates[key]
                        if not math.isfinite(total) or not math.isfinite(rate) or abs(total - rate * dt) > 1.e-6:
                            raise ValueError(f"raw total/rate/area basis {arm}:{row['clock']}:{side}:{key}")


def rejected(data, mutate):
    trial = copy.deepcopy(data)
    mutate(trial)
    try:
        validate(trial)
    except ValueError as error:
        return {"status": "REJECTED", "reason": str(error)}
    raise ValueError("poison accepted")


def first(data):
    return data["rows_by_producer_profile_arm"]["10"][0]["accepted_step_trace"][0]


def main():
    data = json.loads(PREFIX.read_text())
    validate(data)
    rate = first(data)["fine_first_operands"]["shortwave_w_m2"]
    poisons = {
        "rate_as_total": rejected(data, lambda z: first(z)["fine_first_external_components"].__setitem__(0, rate)),
        "wrong_area": rejected(data, lambda z: first(z)["fine_first_external_components"].__setitem__(0, first(z)["fine_first_external_components"][0] * 2.)),
    }
    print(json.dumps({"status": "PASS", "poisons": poisons, "prefix_sha256": hashlib.sha256(PREFIX.read_bytes()).hexdigest(), "source_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest()}, sort_keys=True))


if __name__ == "__main__":
    main()
