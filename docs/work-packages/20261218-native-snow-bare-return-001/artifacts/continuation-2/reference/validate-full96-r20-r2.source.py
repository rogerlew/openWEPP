#!/usr/bin/env python3
"""Same-validator R20/R16 full96 strict check and mandatory chronology poisons."""
from __future__ import annotations

import copy
import hashlib
import importlib.util
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = HERE.parents[1] / "independent-audit/validate_compare_full96_r12.py"


def load_base():
    spec = importlib.util.spec_from_file_location("r20_full96_validator_base", BASE)
    if spec is None or spec.loader is None:
        raise RuntimeError("R20 full96 validator loader")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


base = load_base()


def evidence(arm):
    x = json.loads((HERE / f"full96-r20-r2-arm{arm}.json").read_text())
    if x.get("schema") != "openwepp.independent-full96-r20-raw-operand-reconstruction":
        raise ValueError("R20 schema")
    x["schema"] = "openwepp.independent-full96-r12-operand-reconstruction"
    return x


def rejected(x, mutate, name):
    y = copy.deepcopy(x)
    mutate(y)
    try:
        base.val(y)
    except ValueError as error:
        return {"status": "REJECTED", "reason": str(error)}
    raise ValueError(f"poison accepted {name}")


def main():
    left, right = evidence("10"), evidence("3")
    base.val(left)
    base.val(right)
    poisons = {
        "skipped_clock": rejected(left, lambda z: z["state_lineage"].pop(7), "skipped_clock"),
        "duplicate_clock": rejected(left, lambda z: z["state_lineage"].insert(7, copy.deepcopy(z["state_lineage"][7])), "duplicate_clock"),
        "reordered_clock": rejected(left, lambda z: z["state_lineage"].__setitem__(slice(7, 9), reversed(z["state_lineage"][7:9])), "reordered_clock"),
        "stale_history": rejected(left, lambda z: z["history_lineage"]["clock52_to_95_recurrence"][1].update(D_prev_kg_m2=0.), "stale_history"),
        "cancelled_owner_error": rejected(left, lambda z: (z["state_lineage"][10]["gross"].update(snow_lw_j_m2=z["state_lineage"][10]["gross"]["snow_lw_j_m2"]+1.), z["state_lineage"][10]["gross"].update(litter_lw_j_m2=z["state_lineage"][10]["gross"]["litter_lw_j_m2"]-1.)), "cancelled_owner_error"),
    }
    base.same(left["state_lineage"], right["state_lineage"], "state_lineage")
    base.same(left["history_a"], right["history_a"], "history_a")
    base.same(left["history_lineage"], right["history_lineage"], "history_lineage")
    print(json.dumps({"status": "PASS_PENDING_EPOCH_ENERGY_AND_RATE_AREA_POISONS", "poisons": poisons, "source_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest()}, sort_keys=True))


if __name__ == "__main__":
    main()
