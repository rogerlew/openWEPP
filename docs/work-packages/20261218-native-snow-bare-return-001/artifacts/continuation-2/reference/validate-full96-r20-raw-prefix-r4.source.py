#!/usr/bin/env python3
"""R4 runs raw prefix poisons through full assembly before unit disposition."""
from __future__ import annotations

import copy
import importlib.util
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
R3 = HERE / "validate-full96-r20-raw-prefix-r3.source.py"


def load():
    spec = importlib.util.spec_from_file_location("r20_prefix_r3", R3)
    if spec is None or spec.loader is None:
        raise RuntimeError("raw prefix R4 loader")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


r3 = load()


def reject(prefix, mutate):
    trial = copy.deepcopy(prefix)
    mutate(trial)
    reconstruction = None
    reconstruction_error = None
    try:
        reconstruction = r3.rebuild(trial)
    except Exception as error:  # frozen source's fail-closed reconstruction
        reconstruction_error = f"{type(error).__name__}: {error}"
    try:
        r3.raw_units(trial)
    except ValueError as error:
        unit_error = str(error)
    else:
        unit_error = None
    if reconstruction_error is not None:
        return {"status":"REJECTED", "reason":"full reconstruction " + reconstruction_error, "raw_unit_guard":unit_error}
    if reconstruction["status"] != "SYSTEM_FOLD_AND_HISTORY_PASS_MUTATION_COMPARISON_PENDING":
        return {"status":"REJECTED", "reason":"full reconstruction status " + reconstruction["status"], "raw_unit_guard":unit_error}
    if unit_error is not None:
        return {"status":"REJECTED", "reason":"raw unit basis after reconstructed baseline", "raw_unit_guard":unit_error}
    raise ValueError("raw poison accepted by full reconstruction")


r3.reject = reject

if __name__ == "__main__":
    r3.main()
