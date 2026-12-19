#!/usr/bin/env python3
"""Strict physical comparison of the two independently propagated R20 arms."""
from __future__ import annotations

import hashlib
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
MASS, ENERGY, TIME = 1.e-9, 1.e-6, 1.e-6


def load(path):
    text = path.read_text()
    return json.loads(text[text.index("{"):])


def number(a, b, tolerance, name, worst):
    if not (math.isfinite(a) and math.isfinite(b)):
        raise ValueError(f"nonfinite {name}")
    delta = abs(a - b)
    worst[name] = delta
    if delta > tolerance:
        raise ValueError(f"strict delta {name} {delta} > {tolerance}")


def main():
    arms = [load(HERE / f"r20-arm{arm}.stdout") for arm in ("10", "3")]
    if any(x.get("status") != "DIAGNOSTIC_EXECUTED_52_THROUGH_95" or x.get("cap_s") != 900. or len(x.get("rows", [])) != 44 for x in arms):
        raise ValueError("arm status/cardinality/cap")
    worst = {}
    for a, b in zip(arms[0]["rows"], arms[1]["rows"], strict=True):
        if a["ordinal"] != b["ordinal"]:
            raise ValueError("reordered clock")
        for key in ("s", "b", "w", "i"):
            number(float(a["state"][key]), float(b["state"][key]), MASS, f"clock{a['ordinal']}.state.{key}", worst)
        number(float(a["state"]["h"]), float(b["state"]["h"]), ENERGY, f"clock{a['ordinal']}.state.h", worst)
        for i, (left, right) in enumerate(zip(a["state"]["soil_h"], b["state"]["soil_h"], strict=True)):
            number(float(left), float(right), ENERGY, f"clock{a['ordinal']}.soil{i}", worst)
        if a["ordinal"] == 52:
            number(float(a["s0_elapsed_s"]), float(b["s0_elapsed_s"]), TIME, "clock52.s0_elapsed_s", worst)
            number(float(a["bare_duration_s"]), float(b["bare_duration_s"]), TIME, "clock52.bare_duration_s", worst)
        else:
            number(float(a["duration_s"]), float(b["duration_s"]), TIME, f"clock{a['ordinal']}.duration_s", worst)
    print(json.dumps({"status":"PASS", "strict_tolerances":{"mass_kg_m2":MASS,"energy_j_m2":ENERGY,"time_s":TIME}, "maxima":worst, "source_sha256":hashlib.sha256(Path(__file__).read_bytes()).hexdigest()}, sort_keys=True))


if __name__ == "__main__":
    main()
