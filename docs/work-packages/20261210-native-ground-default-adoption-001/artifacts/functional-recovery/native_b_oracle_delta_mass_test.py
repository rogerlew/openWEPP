#!/usr/bin/env python3
"""Focused coordinate-RHS equivalence checks; no oracle trajectory."""
import importlib.util
import sys
from pathlib import Path

import numpy as np


HERE = Path(__file__).resolve().parent
THERMAL = HERE.parents[2] / "20261212-native-inputs-snow-composition-001/artifacts/resolved/thermal.npz"


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


def main():
    coordinate_oracle = load("coordinate_oracle", HERE / "native_b_oracle.py")
    absolute_oracle = load("absolute_oracle", HERE / "native_b_oracle_absolute_mass_rng0.py")
    basis = coordinate_oracle.RawThermalBasis.load(THERMAL)
    forcing = coordinate_oracle.ColdForcing(
        271.8, .0027, 81973., 4.4, 10., 0., .01, .01, 213.7, .02, 8., .02,
        100., np.full(10, 1e6), np.full(10, .1), np.full(10, 10.),
    )
    physical_initial = np.r_[.16, -1000., -100., np.full(10, 3400000.), np.zeros(19)]
    physical_initial[-1] = .01  # Nonzero snow-age moment.
    initial_before = physical_initial.copy()
    coordinate_rhs = coordinate_oracle.cold_rhs(basis, forcing, physical_initial[0])
    absolute_rhs = absolute_oracle.cold_rhs(basis, forcing)

    for delta_mass in (-.02, .001, .005):
        coordinate = physical_initial.copy()
        coordinate[0] = delta_mass
        physical = physical_initial.copy()
        physical[0] = physical_initial[0] + delta_mass
        coordinate_before = coordinate.copy()
        physical_before = physical.copy()
        translated = coordinate_rhs(0., coordinate)
        absolute = absolute_rhs(0., physical)
        assert translated.shape == absolute.shape == (33,)
        assert np.isfinite(translated).all()
        np.testing.assert_array_equal(translated, absolute)
        assert np.array_equal(coordinate, coordinate_before)
        assert np.array_equal(physical, physical_before)

    rejected = physical_initial.copy()
    rejected[0] = -physical_initial[0]
    try:
        coordinate_rhs(0., rejected)
    except ValueError as error:
        assert "phase/disappearance" in str(error)
    else:
        raise AssertionError("reconstructed nonpositive mass accepted")
    assert np.array_equal(physical_initial, initial_before)
    print("PASS: archived physical RHS matches all 33 translated derivatives at three nonzero deltas; "
          "nonzero age, domain rejection, and coordinate/physical-input immutability verified")


if __name__ == "__main__":
    main()
