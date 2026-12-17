#!/usr/bin/env python3
"""RawThermalBasis repeatability test; no oracle integration."""
import hashlib
import importlib.util
import json
import sys
from pathlib import Path
import numpy as np

HERE = Path(__file__).resolve().parent
THERMAL = HERE.parents[2] / "20261212-native-inputs-snow-composition-001/artifacts/resolved/thermal.npz"

def load(path, name):
    spec = importlib.util.spec_from_file_location(name, path); module = importlib.util.module_from_spec(spec); sys.modules[name] = module; spec.loader.exec_module(module); return module

def snapshot(module):
    basis = module.RawThermalBasis.load(THERMAL)
    return (basis.mass_interpolator.xi.copy(), basis.mass_interpolator.yi.copy(), basis.mass_interpolator.wi.copy(), basis.material_integrals.xi.copy(), basis.material_integrals.yi.copy(), basis.material_integrals.wi.copy(), basis.material_integral(278.3, 7.25), basis.sky_integral(213.7, 7.25))

def main():
    oracle = HERE / "native_b_oracle.py" if len(sys.argv) == 1 else Path(sys.argv[1])
    expected_nonrepeatable = len(sys.argv) == 3 and sys.argv[2] == "--expect-nonrepeatable"
    module = load(oracle, "deterministic_oracle")
    np.random.seed(17); first = snapshot(module); np.random.random(10007); second = snapshot(module)
    labels = ("mass_xi", "mass_yi", "mass_wi", "temperature_xi", "temperature_yi", "temperature_wi", "interior_material", "interior_sky")
    assert len(first) == len(second) == len(labels)
    assert all(np.isfinite(a).all() for a in (*first, *second))
    signature = lambda a: {"dtype": a.dtype.str, "shape": list(a.shape), "sha256": hashlib.sha256(a.tobytes(order="C")).hexdigest()}
    first_hashes = {label: signature(a) for label, a in zip(labels, first)}
    second_hashes = {label: signature(a) for label, a in zip(labels, second)}
    identical = first_hashes == second_hashes
    assert identical is not expected_nonrepeatable
    print(json.dumps({"result":"EXPECTED_NONREPEATABLE" if expected_nonrepeatable else "PASS", "python":__import__("sys").version.split()[0], "numpy":np.__version__, "scipy":__import__("scipy").__version__, "oracle_sha256":hashlib.sha256(oracle.read_bytes()).hexdigest(), "thermal_sha256":hashlib.sha256(THERMAL.read_bytes()).hexdigest(), "test_sha256":hashlib.sha256(Path(__file__).read_bytes()).hexdigest(), "first_arrays":first_hashes, "second_arrays":second_hashes, "interior_first":first[-1].tolist(), "interior_second":second[-1].tolist()}))

if __name__ == "__main__": main()
