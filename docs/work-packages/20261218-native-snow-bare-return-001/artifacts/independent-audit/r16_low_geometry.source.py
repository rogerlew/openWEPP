"""Corrected low-solar asset router for the retained independent reference.

The inherited low table selected its direct capture from a forcing tuple and
therefore accidentally replayed day 122 geometry during day 123.  This module
keeps the retained physics/thermal code intact while making the capture choice
an explicit property of the currently executing V2 control.  It is audit-only.
"""
from __future__ import annotations

import hashlib
import importlib.util
import math
import sys
from pathlib import Path

import numpy as np
from scipy.interpolate import BarycentricInterpolator

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
OLD = ROOT / "docs/work-packages/20261217-native-snow-depletion-001/artifacts/independent-audit"
TRANSPORT = OLD.parent / "transport-low-v2"
LEGACY_PATH = OLD / "may_low_reference.py"
DAY122 = TRANSPORT / "solar-low-v3-actual-may.npz"
DAY123 = TRANSPORT / "solar-low-v4-actual-may-day123.npz"
DAY122_SHA = "7aa109b1835bd1c74da154170c36cc7f50158138f4ee72c68cac25111939b8d0"
DAY123_SHA = "b9fca41790da23c584804f1ccb97d5e33ca66ad7d234facd8e0185d67990b065"
MU_TOL = 1.0e-8
CURRENT_CONTROL = None


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load_legacy():
    spec = importlib.util.spec_from_file_location("r16_legacy_low", LEGACY_PATH)
    module = importlib.util.module_from_spec(spec)
    if spec.loader is None:
        raise RuntimeError("legacy low loader")
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


legacy = load_legacy()
# The two-day wrapper observes these retained public names while it installs
# its one-sided contact locator.  They remain the legacy thermal physics;
# only the shortwave table class below is replaced.
CompositeThermal = legacy.CompositeThermal
base = legacy.base


def selected_capture(control):
    """Choose only by the V2 absolute clock day and clock hour."""
    if control is None:
        raise ValueError("missing explicit low-solar control context")
    start = int(control["clock"]["start_epoch_s"])
    end = int(control["clock"]["end_epoch_s"])
    if end - start != 1800 or start < 0 or start % 1800:
        raise ValueError("low-solar control clock geometry")
    day, second = divmod(start, 86400)
    hour = second // 3600
    if day == 0:
        path, digest = DAY122, DAY122_SHA
    elif day == 1:
        path, digest = DAY123, DAY123_SHA
    else:
        raise ValueError("low-solar unsupported V2 day")
    if sha(path) != digest:
        raise ValueError("low-solar capture custody")
    return day, hour, np.load(path)


class GeometryLowTable:
    """Low-table evaluator with an explicit day/hour/cosine receipt."""
    def __init__(self, high, _hour, cover, mu, groups, _data, basis):
        day, hour, data = selected_capture(CURRENT_CONTROL)
        self.high, self.cover, self.mu, self.groups, self.data, self.basis = high, cover, mu, groups, data, basis
        self.mass = data["mass"]
        self.covers = data["covers"]
        self.hours = list(map(int, data["hours"]))
        self.direct = data["result"]
        self.primitive = np.load(TRANSPORT / "solar-low-v2.npy")
        if hour not in self.hours or not (0.0 < cover <= 0.1):
            raise ValueError("low-solar day/hour or cover domain")
        h = self.hours.index(hour)
        captured_mu = float(data["direct_mu"][h])
        if not math.isfinite(float(mu)) or abs(float(mu) - captured_mu) > MU_TOL:
            raise ValueError(f"low-solar quadrature cosine mismatch day={day} hour={hour} supplied={mu:.17g} captured={captured_mu:.17g}")
        mid = 1
        self.direct_mass = [[BarycentricInterpolator(self.mass, self.direct[:, h, mid, band, component] * (cover / self.covers[mid]), rng=0)
                             for component in range(2)] for band in range(5)]
        self.diffuse_mass = [[BarycentricInterpolator(self.mass, self.primitive[:, 1, band, component] * (cover / .04), rng=0)
                              for component in range(2)] for band in range(5)]

    def low_pair(self, mass, index):
        group = self.groups[index]
        bare = .9 * group[0] + .9 * group[1] + .82 * group[2] + .82 * group[3]
        actual = lambda band, component: float(self.direct_mass[band][component](mass))
        diffuse = lambda band, component: float(self.diffuse_mass[band][component](mass))
        wd = [float(x) for x in self.basis.weights[0]]
        wf = [float(x) for x in self.basis.weights[1]]
        snow = group[0] * actual(0, 0) + group[1] * diffuse(0, 0) + group[2] * sum(w * actual(i + 1, 0) for i, w in enumerate(wd)) + group[3] * sum(w * diffuse(i + 1, 0) for i, w in enumerate(wf))
        delta = group[0] * actual(0, 1) + group[1] * diffuse(0, 1) + group[2] * sum(w * actual(i + 1, 1) for i, w in enumerate(wd)) + group[3] * sum(w * diffuse(i + 1, 1) for i, w in enumerate(wf))
        return snow, bare + delta, bare, delta

    def evaluate(self, mass):
        if mass >= 4.:
            if self.high is None:
                raise ValueError("high solar cover support")
            return self.high.evaluate(mass)
        if not 1. < mass < 4.:
            raise ValueError("low solar support")
        return tuple(self.low_pair(mass, i) for i in range(2))


def install() -> None:
    """Patch retained low globals and bracket every factory callback by control."""
    legacy.LowTable = GeometryLowTable
    globals()["LowTable"] = GeometryLowTable
    original_factory = legacy.base.phase.cold_or_phase_factory

    def contextual_factory(*args, **kwargs):
        concrete = original_factory(*args, **kwargs)
        def contextual(control, current, cap):
            global CURRENT_CONTROL
            prior = CURRENT_CONTROL
            CURRENT_CONTROL = control
            try:
                return concrete(control, current, cap)
            finally:
                CURRENT_CONTROL = prior
        return contextual
    legacy.base.phase.cold_or_phase_factory = contextual_factory


def main(control, thermal, bare):
    if sha(DAY122) != DAY122_SHA or sha(DAY123) != DAY123_SHA:
        raise ValueError("low-solar capture custody")
    install()
    return legacy.main(control, thermal, bare)
