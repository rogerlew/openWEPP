#!/usr/bin/env python3
"""Frozen-R8 clock-54 certificate/event regression (no continuation output)."""
import importlib.util
import json
from pathlib import Path
import numpy as np

HERE = Path(__file__).resolve().parent


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec and spec.loader
    spec.loader.exec_module(module)
    return module


def payload(path):
    text = path.read_text(); return json.JSONDecoder().raw_decode(text[text.find('{'):])[0]


def setup(mod):
    r8 = payload(HERE / "wet-bare-r8-arm10.json")
    state = r8["accepted_rows"][-1]["state"]
    x = mod.cn.State(state["s"], state["b"], state["w"], state["i"], state["h"], tuple(state["soil_h"]))
    wire = json.loads(mod.CONTROL.read_text())
    initial, support, sequence = mod.base.daylight.extract_v2_control(wire)
    event = json.loads(mod.EVENT.read_text())["10"]
    provider, cd, _, cfl = mod.provider_for(initial, support, sequence[54], float(event["threshold_mass_kg_m2"]), np.asarray(initial["mass_temperature_seed"]["soil_total_water_kg_m2"], float), np.load(mod.SOLAR_RAW))
    return x, provider, cd, cfl


def crossing(mod, x, provider, cd, cfl):
    # Raw frozen-map probes only locate the first warm-to-plateau candidate;
    # no clock result/ledger is committed by this regression.
    for _ in range(256):
        h = min(900., cfl(x))
        step, _ = mod.euler_step(provider, x, h, cd)
        if x.h - mod.cn.LF * x.b > 0. and step[0].h - mod.cn.LF * step[0].b <= 0.:
            return x, h, step
        x = step[0]
    raise AssertionError("clock-54 warm-to-plateau candidate not found")


def main():
    frozen = load("frozen_r8", HERE / "wet-bare-r8.source.py")
    current = load("working_r9", HERE / "wet_bare_continuation.py")
    old_start, h, old_candidate = crossing(frozen, *setup(frozen))
    try:
        frozen.checked_step(setup(frozen)[1], old_start, h, setup(frozen)[2], setup(frozen)[3])
    except frozen.cn.Failure as exc:
        assert str(exc) == "WarmWetSupportLimited", exc
        old_red = str(exc)
    else:
        raise AssertionError("frozen R8 admitted its crossing as ordinary warm")
    new_start, new_provider, new_cd, new_cfl = setup(current)
    # Advance current raw probes to identical crossing state; source math is
    # unchanged, only classifier ordering/case admission differs.
    new_start, new_h, _ = crossing(current, new_start, new_provider, new_cd, new_cfl)
    new_step, _ = current.checked_step(new_provider, new_start, new_h, new_cd, new_cfl)
    assert new_step[0].h - current.cn.LF * new_step[0].b <= 0.
    print(json.dumps({"schema": "openwepp.warm-wet-phase-crossing-regression", "status": "PASS", "frozen_r8_expected_red": old_red, "g_start": old_start.h-frozen.cn.LF*old_start.b, "g_end": old_candidate[0].h-frozen.cn.LF*old_candidate[0].b, "working_r9_crossed_endpoint_retained": True}, sort_keys=True))


if __name__ == "__main__":
    main()
