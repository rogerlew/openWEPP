#!/usr/bin/env python3
"""R20 frozen correction to the R19 soil-crossing synthetic expectation."""
from __future__ import annotations

import importlib.util
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
R19 = HERE / "wet-bare-r19-rev46.source.py"


def load():
    spec = importlib.util.spec_from_file_location("wet_bare_r20_r19", R19)
    if spec is None or spec.loader is None:
        raise RuntimeError("R20 retained R19 loader")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


r19 = load()
base = r19.base
base.__file__ = str(Path(__file__).resolve())


def synthetic_self_check():
    r19.r18.original_synthetic()
    tau = r19.r18.earliest_directed_tau
    assert tau(-2., 1., np.asarray((280.,)), np.asarray((0.,)), np.asarray((1.,)), 1., "frozen", 3.) == 2.
    assert tau(r19.r18.cn.LF + 5., -2., np.asarray((280.,)), np.asarray((0.,)), np.asarray((1.,)), 1., "warm", 3.) == 2.5
    assert abs(tau(-2., 1., np.asarray((274.,)), np.asarray((-2.,)), np.asarray((2.,)), 1., "frozen", 3.) - .85) < 1.e-12
    assert tau(-2., 1., np.asarray((274.,)), np.asarray((-2.,)), np.asarray((2.,)), 1., "frozen", .5) == .5
    assert tau(-2., 1., np.asarray((r19.r18.TF,)), np.asarray((-2.,)), np.asarray((2.,)), 1., "frozen", 1.) == 1.


base.synthetic_self_check = synthetic_self_check

if __name__ == "__main__":
    base.main()
