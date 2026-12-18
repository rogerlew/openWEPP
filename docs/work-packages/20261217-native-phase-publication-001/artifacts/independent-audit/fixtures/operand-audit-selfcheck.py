#!/usr/bin/env python3
"""Negative-control checks for the independent operand reconstruction.

These fixture controls do not represent a physical day.  They exercise the
audit's predicate mechanics so a later actual mixed-day result cannot pass by
aliasing, rate/scale changes, or cancellation.
"""
from __future__ import annotations

import sys
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT))
from native_b_phase_v3_audit import PhaseUnsupported, _two_sided, ordered_binary64


def reject(action, label):
    try:
        action()
    except PhaseUnsupported:
        return
    raise AssertionError("accepted mutation: "+label)


def main():
    # Alias/cancellation: a large opposing pair must not make the expected
    # zero residual a scale-free acceptance condition.
    reject(lambda: _two_sided(1e-5,0.,1e-9,1e-12,"alias"), "alias")
    reject(lambda: _two_sided(2e-6,0.,1e-6,1e-12,"rate"), "rate")
    reject(lambda: _two_sided(2e-3,0.,1e-6,1e-12,"scale"), "scale")
    reject(lambda: _two_sided(1e-4,-1e-4,1e-6,1e-12,"cancellation"), "cancellation")
    # Valid null/cold values retain the exact zero conservation predicate.
    _two_sided(0.,0.,1e-9,1e-12,"null snow")
    _two_sided(0.,0.,1e-6,1e-12,"cold energy")
    # Ordered aggregation itself is a custody check; aliasing values cannot
    # substitute a compensated or reordered sum.
    if ordered_binary64((1e16,1.,-1e16)) != 0.:
        raise AssertionError("binary64 order fixture")
    print("operand-audit-selfcheck: PASS")


if __name__ == "__main__":
    main()
