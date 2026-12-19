#!/usr/bin/env python3
"""R19 frozen correction to R18's synthetic warm-boundary vector.

R18 remains preserved after its failed synthetic assertion.  This source loads
the same R18 implementation and changes neither support nor trajectory math;
it corrects only the test's warm initial enthalpy to be above Lf*M.
"""
from __future__ import annotations

import importlib.util
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
R18 = HERE / "wet-bare-r18-rev46.source.py"


def load():
    spec = importlib.util.spec_from_file_location("wet_bare_r19_r18", R18)
    if spec is None or spec.loader is None:
        raise RuntimeError("R19 retained R18 loader")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


r18 = load()
base = r18.base
base.__file__ = str(Path(__file__).resolve())


def synthetic_self_check():
    r18.original_synthetic()
    tau = r18.earliest_directed_tau
    assert tau(-2., 1., np.asarray((280.,)), np.asarray((0.,)), np.asarray((1.,)), 1., "frozen", 3.) == 2.
    assert tau(r18.cn.LF + 5., -2., np.asarray((280.,)), np.asarray((0.,)), np.asarray((1.,)), 1., "warm", 3.) == 2.5
    assert tau(-2., 1., np.asarray((274.,)), np.asarray((-2.,)), np.asarray((2.,)), 1., "frozen", 3.) == 1.
    assert tau(-2., 1., np.asarray((274.,)), np.asarray((-2.,)), np.asarray((2.,)), 1., "frozen", .5) == .5
    assert tau(-2., 1., np.asarray((r18.TF,)), np.asarray((-2.,)), np.asarray((2.,)), 1., "frozen", 1.) == 1.


base.synthetic_self_check = synthetic_self_check

if __name__ == "__main__":
    base.main()
