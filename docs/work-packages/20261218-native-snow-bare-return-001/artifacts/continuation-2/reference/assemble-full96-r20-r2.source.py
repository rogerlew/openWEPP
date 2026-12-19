#!/usr/bin/env python3
"""R2 assembly: authenticate retained R16 owner metadata without R12 aliasing."""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
PKG = HERE.parents[2]
AUDIT = PKG / "artifacts/independent-audit"
VALIDATION = PKG / "artifacts/validation"


def load_module(path):
    spec = importlib.util.spec_from_file_location("r20_full96_r2_base", path)
    if spec is None or spec.loader is None:
        raise RuntimeError("R20 full96 R2 loader")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


base = load_module(AUDIT / "assemble_full96_r12_reference.py")
base.PREFIX = Path("/workdir/.cache/openwepp/reference-inputs/native-snow-bare-return-20261218/may-bare-prefix-r13.json")
base.RAW = AUDIT / "contact-event-r45-r16-owner-vectors.raw.json"
base.OWNER = VALIDATION / "r16-owner-operands-arm{}.json"
base.CONTACT = AUDIT / "contact-r16-independent-seeds.json"
base.EVENT = AUDIT / "contact-event-r45-r16-owner-vectors.json"
base.TAIL = HERE / "r20-arm{}.stdout"
original_load = base.load


def load(path):
    value = original_load(path)
    if Path(path).parent == VALIDATION and Path(path).name.startswith("r16-owner-operands-arm"):
        if value.get("execution") != "PASS" or value.get("balance_status") != "PASS" or value.get("negative_operand_mutation", {}).get("execution") != "PASS":
            base.fail("R16 owner authentication")
        value["authenticated_sentinel"] = "REFERENCE_FAILURE + ContactCandidate on both retained arms"
    return value


base.load = load


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--arm", choices=("10", "3"), required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    result = base.assemble(args.arm)
    result["schema"] = "openwepp.independent-full96-r20-raw-operand-reconstruction"
    result["r20_source_sha256"] = hashlib.sha256((HERE / "wet-bare-r20-rev46.source.py").read_bytes()).hexdigest()
    result["qualification"] = "R20/R16 source-bound raw operand assembly; epoch-separated energy/poison validator remains follow-on"
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"status": result["status"], "rows": len(result["state_lineage"]), "output": str(args.output)}))


if __name__ == "__main__":
    main()
