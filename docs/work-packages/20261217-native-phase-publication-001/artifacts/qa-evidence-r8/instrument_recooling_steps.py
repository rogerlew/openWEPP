#!/usr/bin/env python3
"""Observe accepted DOP853 intervals in the frozen recooling audit driver.

The frozen driver is run unchanged in-process.  Its manifest write is
suppressed; this file only reports observed solver supports.
"""
from __future__ import annotations

import json
import pathlib
import runpy

import scipy.integrate


original = scipy.integrate.DOP853
instances: list["TracedDOP853"] = []


class TracedDOP853(original):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.initial_t = float(self.t)
        self.bound_t = float(self.t_bound)
        self.accepted_dt: list[float] = []
        instances.append(self)

    def step(self):
        before = self.t
        result = super().step()
        if self.t > before:
            self.accepted_dt.append(float(self.t - before))
        return result


scipy.integrate.DOP853 = TracedDOP853
original_write_text = pathlib.Path.write_text


def no_manifest_write(path: pathlib.Path, data: str, *args, **kwargs):
    if path.name == "recooling-timing-execution-manifest.json":
        return len(data)
    return original_write_text(path, data, *args, **kwargs)


pathlib.Path.write_text = no_manifest_write
runpy.run_path(
    "docs/work-packages/20261217-native-phase-publication-001/artifacts/independent-audit/run-recooling-timing-audit.py",
    run_name="__main__",
)
print(json.dumps({
    "schema": "openwepp.qa-r8.recooling-step-observation.v1",
    "source": "independent-audit/run-recooling-timing-audit.py",
    "writes_to_frozen_manifest": False,
    "instances": [
        {
            "index": index,
            "initial_t_s": item.initial_t,
            "bound_t_s": item.bound_t,
            "accepted_steps": len(item.accepted_dt),
            "accepted_dt_max_s": max(item.accepted_dt, default=0.0),
            "accepted_dt_min_s": min(item.accepted_dt, default=0.0),
            "accepted_dt_at_or_above_3s": sum(dt >= 3.0 for dt in item.accepted_dt),
        }
        for index, item in enumerate(instances)
    ],
}, sort_keys=True))
