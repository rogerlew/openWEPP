#!/usr/bin/env python3
"""R5 binds each in-memory raw-prefix poison to the assembler's actual input."""
from __future__ import annotations

import copy
import importlib.util
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
R3 = HERE / "validate-full96-r20-raw-prefix-r3.source.py"


def load():
    spec = importlib.util.spec_from_file_location("r20_prefix_r3_r5", R3)
    if spec is None or spec.loader is None:
        raise RuntimeError("raw prefix R5 loader")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


r3 = load()


def rebuild(prefix):
    poison_path = HERE / ".raw-prefix-r5-poison.json"
    poison_path.write_text(json.dumps(prefix))
    try:
        x = r3.module()
        x.PREFIX = poison_path
        old = x.load
        def source_load(path):
            value = old(path)
            if Path(path).parent == r3.VALIDATION and Path(path).name.startswith("r16-owner-operands-arm"):
                value["authenticated_sentinel"] = "REFERENCE_FAILURE + ContactCandidate on both retained arms"
            return value
        x.load = source_load
        return x.assemble("10")
    finally:
        poison_path.unlink(missing_ok=True)


def reject(prefix, mutate):
    trial = copy.deepcopy(prefix)
    mutate(trial)
    try:
        result = rebuild(trial)
    except Exception as error:
        return {"status":"REJECTED", "reason":"full reconstruction " + type(error).__name__ + ": " + str(error)}
    if result["status"] != "SYSTEM_FOLD_AND_HISTORY_PASS_MUTATION_COMPARISON_PENDING":
        return {"status":"REJECTED", "reason":"full reconstruction status " + result["status"]}
    try:
        r3.raw_units(trial)
    except ValueError as error:
        return {"status":"REJECTED", "reason":"raw unit basis after full reconstruction", "raw_unit_guard":str(error)}
    raise ValueError("raw poison accepted")


r3.rebuild = rebuild
r3.reject = reject

if __name__ == "__main__":
    r3.main()
