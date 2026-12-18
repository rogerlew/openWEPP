#!/usr/bin/env python3
"""Record accepted DOP853 intervals for the frozen physical-arms driver.

This executes its unchanged source in-process.  The driver's normal result
write is suppressed so this QA observation cannot alter its frozen evidence.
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


def no_frozen_result_write(path: pathlib.Path, data: str, *args, **kwargs):
    if path.name == "physical-arms-results.json":
        return len(data)
    return original_write_text(path, data, *args, **kwargs)


pathlib.Path.write_text = no_frozen_result_write
runpy.run_path(
    "docs/work-packages/20261217-native-phase-publication-001/artifacts/physical-matrix-design/physical_arms.py",
    run_name="__main__",
)
labels = [
    "outward-10", "outward-3", "zero-10", "zero-3", "inward-10", "inward-3",
    "rejected-arm-1", "rejected-arm-2",
]
if len(instances) != len(labels):
    raise RuntimeError(f"unexpected solver-instance count: {len(instances)}")
print(json.dumps({
    "schema": "openwepp.qa-r8.physical-arms-step-observation.v1",
    "source": "physical-matrix-design/physical_arms.py",
    "writes_to_frozen_results": False,
    "arms": [
        {
            "arm": label,
            "accepted_steps": len(item.accepted_dt),
            "accepted_dt_max_s": max(item.accepted_dt, default=0.0),
            "accepted_dt_min_s": min(item.accepted_dt, default=0.0),
            "accepted_dt_at_or_above_3s": sum(dt >= 3.0 for dt in item.accepted_dt),
        }
        for label, item in zip(labels, instances, strict=True)
    ],
}, sort_keys=True))
