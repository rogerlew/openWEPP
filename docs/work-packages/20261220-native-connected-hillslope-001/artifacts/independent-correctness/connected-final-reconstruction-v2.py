#!/usr/bin/env python3
"""Corrected operation-order entry point for the final connected audit.

The retained v1 script grouped the soil-layer storage sum before adding litter.
The public builder and its semantic reader accumulate litter and then each soil
layer in wire order.  This wrapper changes only that storage accumulation order;
all other independent reconstruction remains the retained v1 implementation.
It does not import production Rust code or execute a simulator.
"""

from __future__ import annotations

import importlib.util
import math
from pathlib import Path
from typing import Any


HERE = Path(__file__).resolve().parent
V1_PATH = HERE / "connected-final-reconstruction.py"


def load_v1() -> Any:
    spec = importlib.util.spec_from_file_location("connected_final_audit_v1", V1_PATH)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"cannot load retained audit {V1_PATH}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


V1 = load_v1()


def sequential_state_storage(state: dict[str, Any], area: float) -> dict[str, float]:
    litter = state["litter"]
    mass = V1.finite(litter["total_water_kg_m2"], "litter storage mass")
    energy = V1.finite(litter["enthalpy_j_m2"], "litter storage enthalpy")
    for layer in state["soil"]:
        mass += V1.finite(layer["total_water_kg_m2"], "soil storage mass")
        energy += V1.finite(layer["enthalpy_j_m2"], "soil storage enthalpy")
    mass *= area
    energy *= area
    if not math.isfinite(mass) or not math.isfinite(energy):
        raise AssertionError("state storage area projection is nonfinite")
    return {"mass_kg": mass, "enthalpy_j": energy}


V1.state_storage = sequential_state_storage


if __name__ == "__main__":
    V1.main()
