#!/usr/bin/env python3
"""Inject prefix raw rate/area poisons through the R20 full reconstruction."""
from __future__ import annotations

import copy
import importlib.util
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
PKG = HERE.parents[2]
AUDIT = PKG / "artifacts/independent-audit"
VALIDATION = PKG / "artifacts/validation"
PREFIX = Path("/workdir/.cache/openwepp/reference-inputs/native-snow-bare-return-20261218/may-bare-prefix-r13.json")
M, E = 1.e-9, 1.e-6


def module():
    spec = importlib.util.spec_from_file_location("r20_prefix_rebuild", AUDIT / "assemble_full96_r12_reference.py")
    if spec is None or spec.loader is None:
        raise RuntimeError("raw prefix rebuild loader")
    x = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = x
    spec.loader.exec_module(x)
    x.PREFIX = PREFIX
    x.RAW = AUDIT / "contact-event-r45-r16-owner-vectors.raw.json"
    x.OWNER = VALIDATION / "r16-owner-operands-arm{}.json"
    x.CONTACT = AUDIT / "contact-r16-independent-seeds.json"
    x.EVENT = AUDIT / "contact-event-r45-r16-owner-vectors.json"
    x.TAIL = HERE / "r20-arm{}.stdout"
    return x


def raw_units(prefix):
    for rows in prefix["rows_by_producer_profile_arm"].values():
        for row in rows:
            for step in row["accepted_step_trace"]:
                dt = step["duration_s"] / 2.
                for side in ("fine_first", "fine_second"):
                    for total, key in zip(step[f"{side}_external_components"], step["component_keys"], strict=True):
                        rate = step[f"{side}_operands"]["interfaces_downward_w_m2"][0] if key == "top_conduction_w_m2" else step[f"{side}_operands"][key]
                        if abs(total - rate * dt) > (M if "mass" in key else E):
                            raise ValueError(f"raw unit basis {key}")


def rebuild(prefix):
    x = module(); old = x.load
    def load(path):
        value = old(path)
        if Path(path) == PREFIX:
            return prefix
        if Path(path).parent == VALIDATION and Path(path).name.startswith("r16-owner-operands-arm"):
            value["authenticated_sentinel"] = "REFERENCE_FAILURE + ContactCandidate on both retained arms"
        return value
    x.load = load
    return x.assemble("10")


def reject(prefix, mutate):
    trial = copy.deepcopy(prefix); mutate(trial)
    try:
        raw_units(trial)
        result = rebuild(trial)
    except ValueError as error:
        return {"status":"REJECTED", "reason":str(error)}
    if result["status"] != "SYSTEM_FOLD_AND_HISTORY_PASS_MUTATION_COMPARISON_PENDING":
        return {"status":"REJECTED", "reason":"full reconstruction status " + result["status"]}
    raise ValueError("raw poison accepted by full reconstruction")


def first(prefix):
    return prefix["rows_by_producer_profile_arm"]["10"][0]["accepted_step_trace"][0]


def main():
    import json, hashlib
    prefix = json.loads(PREFIX.read_text())
    raw_units(prefix)
    baseline = rebuild(prefix)
    if baseline["status"] != "SYSTEM_FOLD_AND_HISTORY_PASS_MUTATION_COMPARISON_PENDING":
        raise ValueError("baseline full reconstruction")
    rate = first(prefix)["fine_first_operands"]["shortwave_w_m2"]
    poisons = {
      "rate_as_total": reject(prefix, lambda z:first(z)["fine_first_external_components"].__setitem__(0,rate)),
      "wrong_area": reject(prefix, lambda z:first(z)["fine_first_external_components"].__setitem__(0,first(z)["fine_first_external_components"][0]*2.)),
    }
    print(json.dumps({"status":"PASS_RAW_PREFIX_THROUGH_FULL_RECONSTRUCTION", "poisons":poisons, "source_sha256":hashlib.sha256(Path(__file__).read_bytes()).hexdigest()},sort_keys=True))


if __name__ == "__main__":
    main()
