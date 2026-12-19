#!/usr/bin/env python3
"""R2: common-node melt/drainage enthalpy is internal, never external."""
from __future__ import annotations

import importlib.util
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
R1 = HERE / "validate-owner-epochs-r20.source.py"


def load():
    spec = importlib.util.spec_from_file_location("r20_epoch_r1", R1)
    if spec is None or spec.loader is None:
        raise RuntimeError("R20 epoch R2 loader")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


r1 = load()


def ledger_energy(ledger):
    incoming = sum(ledger.get(k, 0.) for k in ("ice_in_h", "liquid_in_h", "litter_ice_in_h"))
    # `drainage_h` at common contact is the paired snow-to-joint melt term.
    # It is retained grossly but must not be exported from the owner epoch.
    outgoing = sum(ledger.get(k, 0.) for k in ("ice_out_h", "liquid_out_h", "litter_ice_out_h"))
    return ledger["rl"] + ledger["rs"] + ledger["sensible"] + incoming - outgoing


r1.ledger_energy = ledger_energy

if __name__ == "__main__":
    r1.main()
