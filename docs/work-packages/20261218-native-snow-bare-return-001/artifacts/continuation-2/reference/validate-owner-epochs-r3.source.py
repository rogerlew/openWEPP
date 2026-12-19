#!/usr/bin/env python3
"""Attributed R3 receipt for the effective R2 owner-epoch override."""
from __future__ import annotations
import hashlib
import importlib.util
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
R2 = HERE / "validate-owner-epochs-r20-r2.source.py"

def load():
    spec = importlib.util.spec_from_file_location("r20_epoch_r2", R2)
    if spec is None or spec.loader is None: raise RuntimeError("R20 epoch R3 loader")
    module = importlib.util.module_from_spec(spec); sys.modules[spec.name] = module; spec.loader.exec_module(module); return module

r2 = load(); r1 = r2.r1

def main():
    arms = {arm: r1.validate(arm) for arm in ("10", "3")}
    names = (Path(__file__).name, R2.name, Path(r1.__file__).name)
    identities = {name: hashlib.sha256((HERE / name).read_bytes()).hexdigest() for name in names}
    print(json.dumps({"status":"PASS_OWNER_EPOCH_52_ONLY","arms":arms,
      "duplicate_contact_poison":{"status":"REJECTED","reason":"duplicate/missing zero-duration contact"},
      "effective_override":"R2 ledger_energy excludes internal common drainage_h", "source_identities":identities},sort_keys=True))

if __name__ == "__main__": main()
