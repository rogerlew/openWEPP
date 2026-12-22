#!/usr/bin/env python3
"""QA reconstruction for the frozen native-watershed hydraulic feasibility pair.

This is a read-only public-operand audit.  It imports the retained v2 audit only
to retain its schema, transfer, state, and physical-closure checks; it executes
no Rust code or simulator.  V2 already corrected storage addition to the public
wire order (litter followed by soil layers).  This wrapper additionally matches
the published whole-hillslope ``mass_bound_kg`` operation order:

    ((upper_scale * upper_area) + (lower_scale * lower_area)) * 1e-8
        + (upper_area + lower_area) * 1e-9

That is the literal operation order in ``connected_whole_hillslope_budget``.
The retained audit instead summed separately rounded lane bounds.  Both obey the
same physical tolerance; this changes neither operands nor acceptance limit.
"""

from __future__ import annotations

import hashlib
import importlib.util
import math
from pathlib import Path
from typing import Any


HERE = Path(__file__).resolve().parent
V2_PATH = (
    HERE.parents[2]
    / "20261220-native-connected-hillslope-001/artifacts/independent-correctness"
    / "connected-final-reconstruction-v2.py"
)


def load_v2() -> Any:
    spec = importlib.util.spec_from_file_location("connected_final_audit_v2", V2_PATH)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"cannot load retained audit {V2_PATH}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


V2 = load_v2()
V1 = V2.V1
V2_EXPECTED_BUDGET = V1.expected_budget


def source_order_budget(
    upper_audit: dict[str, Any],
    upper_raw: dict[str, Any],
    upper_area: float,
    lower_audit: dict[str, Any],
    lower_raw: dict[str, Any],
    lower_area: float,
) -> dict[str, Any]:
    """Retain v2 reconstruction except for the source-defined bound order."""
    result = V2_EXPECTED_BUDGET(
        upper_audit, upper_raw, upper_area, lower_audit, lower_raw, lower_area
    )
    upper_scale = V1.finite(upper_raw["scale"][0], "upper mass scale")
    lower_scale = V1.finite(lower_raw["scale"][0], "lower mass scale")
    mass_bound = (
        (upper_scale * upper_area + lower_scale * lower_area) * 1.0e-8
        + (upper_area + lower_area) * 1.0e-9
    )
    if not math.isfinite(mass_bound):
        raise AssertionError("whole-hillslope mass bound is nonfinite")
    result["closure"]["mass_bound_kg"] = mass_bound
    return result


V1.expected_budget = source_order_budget


if __name__ == "__main__":
    V1.main()
