#!/usr/bin/env python3
"""Independent NG39 optics assembled from the reviewed mp slab reference."""
from __future__ import annotations
import hashlib
import importlib.util
import math
import struct
import sys
from dataclasses import dataclass
from pathlib import Path

import mpmath as mp
from scipy.interpolate import BarycentricInterpolator

HERE = Path(__file__).resolve().parent
# This directory is an audit-fixture custody copy, not the historic artifact
# layout.  The raw basis remains an immutable repository asset.
ROOT = HERE.parents[6]
REFERENCE = HERE / "solar_reference.py"
REFERENCE_SHA256 = "f2f6dd7c952b63db0423cb6db9edcc92666748e8fac1266d5673bdfc462ee9e2"
ASSET = ROOT / "crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v1.bin"
ASSET_SHA256 = "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7"
HEADER = b"OPENWEPP_COLD_RAW_BASIS_V1\0"
SOLAR_OFFSET, WEIGHTS_OFFSET, TOTAL_BYTES = 9_227_299, 9_227_539, 9_227_603
ALBEDOS = (0.1, 0.1, 0.18, 0.18)

class OpticsError(ValueError): pass
def _sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def _require(ok, message):
    if not ok: raise OpticsError(message)

def _reference():
    """The equations belong to this reviewed, hash-pinned source; never copy them."""
    _require(_sha(REFERENCE) == REFERENCE_SHA256, "reviewed solar reference custody")
    spec = importlib.util.spec_from_file_location("daylight_reviewed_solar_reference", REFERENCE)
    mod = importlib.util.module_from_spec(spec); sys.modules[spec.name] = mod
    assert spec.loader is not None; spec.loader.exec_module(mod)
    return mod

@dataclass(frozen=True)
class SolarBasis:
    bands: tuple
    weights: tuple
    mass_nodes: tuple
    @classmethod
    def load(cls, path=ASSET):
        raw = path.read_bytes()
        _require(len(raw) == TOTAL_BYTES and raw.startswith(HEADER) and _sha(path) == ASSET_SHA256,
                 "raw solar basis custody")
        ref = _reference()
        with mp.workdps(100):
            nodes = tuple(struct.unpack_from("<d", raw, len(HEADER)+8*i)[0] for i in range(33))
            _require(all(math.isfinite(v) for v in nodes) and nodes == tuple(sorted(nodes, reverse=True))
                     and nodes[0] == 11. and nodes[-1] == 4., "raw covered-mass nodes")
            levels = ref.raw_bands(raw)
            return cls(tuple(row[0] for row in levels), tuple(row[1] for row in levels), nodes)

def allocated_groups(hourly, mask):
    """Hourly energy is allocated to actual illuminated clocks exactly once."""
    _require(len(hourly) == 4 and all(math.isfinite(v) and v >= 0 for v in hourly), "SW forcing")
    _require(len(mask) == 2 and all(type(v) is bool for v in mask), "daylight mask")
    if not any(mask):
        _require(not any(hourly), "shortwave without daylight")
        return ((0.,)*4, (0.,)*4)
    if all(mask): return (tuple(hourly), tuple(hourly))
    lit = tuple(2.*v for v in hourly)
    return (lit, (0.,)*4) if mask[0] else ((0.,)*4, lit)

def _receipts(ref, bands, weights, mass, cover, mu, groups):
    """All input, weighting, slab calls and sums are mp at 100 dps."""
    _require(4. <= mass <= 11. and 0. < cover <= .04 and 0. < mu <= 1., "covered mass/geometry")
    with mp.workdps(100):
        m, f, direct_mu = mp.mpf(mass), mp.mpf(cover), mp.mpf(mu)
        flux = tuple(mp.mpf(v) for v in groups)
        snow = litter = bare = mp.mpf(0)
        # VIS band 0.  Direct is a beam at actual mu; diffuse is diffuse at mu=1.
        for level, value, albedo, beam in ((0, flux[0], ALBEDOS[0], True), (1, flux[1], ALBEDOS[1], False)):
            ext, omega, asymmetry = bands[level][0]
            out = ref.boundary(ext*m, omega, asymmetry, direct_mu if beam else mp.mpf(1),
                               f, mp.mpf(albedo), value if beam else mp.mpf(0),
                               mp.mpf(0) if beam else value)
            snow += out["snow_absorbed_integral"]; litter += out["floor_net"]
            bare += (1-mp.mpf(albedo))*value
        # NIR bands 1..4 each carry their separately-normalized raw weights.
        for level, value, albedo, beam in ((0, flux[2], ALBEDOS[2], True), (1, flux[3], ALBEDOS[3], False)):
            for (ext, omega, asymmetry), weight in zip(bands[level][1:], weights[level], strict=True):
                part = value*weight
                out = ref.boundary(ext*m, omega, asymmetry, direct_mu if beam else mp.mpf(1),
                                   f, mp.mpf(albedo), part if beam else mp.mpf(0),
                                   mp.mpf(0) if beam else part)
                snow += out["snow_absorbed_integral"]; litter += out["floor_net"]
                bare += (1-mp.mpf(albedo))*part
        delta = litter-bare
        _require(mp.isfinite(snow) and mp.isfinite(litter) and mp.isfinite(bare) and mp.isfinite(delta)
                 and snow >= 0 and litter >= 0 and bare >= 0
                 and abs(litter-(bare+delta)) <= mp.mpf("1e-80"),
                 "nonpassive aggregate SW")
        return float(snow), float(litter), float(bare), float(delta)

@dataclass(frozen=True)
class PreparedShortwave:
    mass_nodes: tuple
    snow_nodes: tuple
    litter_nodes: tuple
    bare_scalar: tuple
    delta_nodes: tuple
    snow_interpolators: tuple
    litter_interpolators: tuple
    delta_interpolators: tuple
    def evaluate(self, covered_mass):
        _require(math.isfinite(covered_mass) and 4. <= covered_mass <= 11., "interpolation mass domain")
        answer = tuple((float(self.snow_interpolators[k](covered_mass)),
                        float(self.litter_interpolators[k](covered_mass)),
                        self.bare_scalar[k],
                        float(self.delta_interpolators[k](covered_mass))) for k in range(2))
        _require(all(math.isfinite(pair[0]) and math.isfinite(pair[1]) and math.isfinite(pair[2]) and math.isfinite(pair[3])
                     and pair[0] >= 0 and pair[1] >= 0 and pair[2] >= 0 for pair in answer), "nonpassive interpolation")
        return answer

def prepare_shortwave_table(basis, cover, mu, hourly, mask):
    """Run mp.expm only for 33 raw nodes, then cache seeded interpolators."""
    ref = _reference(); per_clock = allocated_groups(hourly, mask)
    rows = [tuple(_receipts(ref, basis.bands, basis.weights, node, cover, mu, group)
                  for group in per_clock) for node in basis.mass_nodes]
    snow = tuple(tuple(row[k][0] for row in rows) for k in range(2))
    litter = tuple(tuple(row[k][1] for row in rows) for k in range(2))
    bare = tuple(tuple(row[k][2] for row in rows) for k in range(2))
    _require(all(all(value == row[0] for value in row) for row in bare),
             "analytic bare receiver must be mass-independent")
    delta = tuple(tuple(row[k][3] for row in rows) for k in range(2))
    return PreparedShortwave(basis.mass_nodes, snow, litter, tuple(row[0] for row in bare), delta,
        tuple(BarycentricInterpolator(basis.mass_nodes, row, rng=0) for row in snow),
        tuple(BarycentricInterpolator(basis.mass_nodes, row, rng=0) for row in litter),
        tuple(BarycentricInterpolator(basis.mass_nodes, row, rng=0) for row in delta))

def cache_key(basis, cover, mu, hourly, mask):
    return (ASSET_SHA256, float(cover), float(mu), tuple(map(float, hourly)), tuple(mask), ALBEDOS)
