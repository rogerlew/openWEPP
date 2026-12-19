#!/usr/bin/env python3
"""Focused red vectors for revision-45 warm-wet support ordering/certificate."""
import importlib.util
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("wet_bare_r8", HERE / "wet_bare_continuation.py")
mod = importlib.util.module_from_spec(spec)
assert spec and spec.loader
spec.loader.exec_module(mod)


def main():
    # This invokes the equality/one-ULP, active-vapor precedence, endpoint
    # rejection, fresh-CFL and existing event/receipt red vectors.  It reads no
    # trajectory/output and writes no result-bearing state.
    mod.synthetic_self_check()
    print(json.dumps({
        "schema": "openwepp.independent-warm-wet-support-red-tests",
        "status": "PASS",
        "vectors": [
            "inclusive-deadband-edges", "one-ulp-deadband-excursions",
            "active-vapor-precedes-withdrawal", "endpoint-certificate-retry",
            "fresh-second-half-cfl", "warm-plateau-event", "phase-bookkeeping",
        ],
    }, sort_keys=True))


if __name__ == "__main__":
    main()
