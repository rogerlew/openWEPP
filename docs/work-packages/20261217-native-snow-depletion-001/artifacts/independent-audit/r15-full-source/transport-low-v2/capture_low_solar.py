"""Capture independent low-mass responses for every raw solar band.

This uses the retained 70-decimal mpmath boundary solver, not the Rust
fixed-256 implementation. Its operands are the authenticated V1 solar
triples (material properties, not a mass-response table); each band is
evaluated independently at the new 1--4 kg m^-2 nodes.
"""

from pathlib import Path
import hashlib
import struct
import sys

import numpy as np


REPO = Path(__file__).resolve().parents[5]
RETAINED = REPO / "docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts"
sys.path.insert(0, str(RETAINED / "solar"))

from finite_optics import OpticalProperties  # noqa: E402
from slab import boundary_response  # noqa: E402


HERE = Path(__file__).resolve().parent
MASS = 2.5 + 1.5 * np.cos(np.arange(33) * np.pi / 32)
V1 = REPO / "crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v1.bin"
V1_SHA256 = "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7"
V1_LEN = 9_227_603
HEADER = b"OPENWEPP_COLD_RAW_BASIS_V1\0"
WAVE_COUNT = 4_336
MASS_COUNT = 33
THERMAL_CHANNELS = 4


def scalar(data: bytes, offset: int) -> float:
    return struct.unpack_from("<d", data, offset)[0]


def primitives() -> list[list[tuple[float, float, float]]]:
    data = V1.read_bytes()
    if len(data) != V1_LEN or hashlib.sha256(data).hexdigest() != V1_SHA256:
        raise ValueError("V1 immutable digest")
    if not data.startswith(HEADER):
        raise ValueError("V1 header")
    offset = len(HEADER) + MASS_COUNT * 8 + WAVE_COUNT * 2 * 8
    offset += WAVE_COUNT * 2 * MASS_COUNT * THERMAL_CHANNELS * 8
    triples = []
    for _direction in range(2):
        row = []
        for _band in range(5):
            row.append(tuple(scalar(data, offset + 8 * i) for i in range(3)))
            offset += 24
        triples.append(row)
    # The trailing NIR weights are read through their final byte to prove the
    # binary layout before using the preceding band primitives.
    offset += 2 * 4 * 8
    if offset != len(data):
        raise ValueError("V1 layout")
    return triples


def response(mass: float, direct: bool, triple: tuple[float, float, float], albedo: float, cover_fraction: float, direct_mu: float) -> tuple[float, float, float]:
    extinction, omega, asymmetry = triple
    layer = OpticalProperties(extinction * mass, omega, asymmetry, cover_fraction)
    raw = boundary_response(
        [layer], direct_mu if direct else 1.0, albedo,
        1 if direct else 0, 0 if direct else 1,
    )
    reflected = 1.0 - raw.top_net
    if abs(raw.absorbed_integral - raw.absorbed) > 1e-40:
        raise ValueError("solar integral closure")
    return float(raw.absorbed_integral), float(raw.bottom_net - (1.0 - albedo)), float(reflected)


def main() -> None:
    triples = primitives()
    values = np.empty((len(MASS), 2, 5, 3))
    for node, mass in enumerate(MASS):
        for direction, direct in enumerate((True, False)):
            for band, triple in enumerate(triples[direction]):
                values[node, direction, band] = response(
                    float(mass), direct, triple, 0.10 if band == 0 else 0.18, 0.04,
                    0.503230284455169,
                )
    if not np.isfinite(values).all() or np.any(values[..., [0, 2]] < 0):
        raise ValueError("solar passivity")
    closure = values[..., 0] + values[..., 1] + values[..., 2]
    albedos = np.asarray([0.10, 0.18, 0.18, 0.18, 0.18])
    if np.max(np.abs(closure - albedos)) > 1e-12:
        raise ValueError("solar boundary closure")
    np.save(HERE / "solar-low-v2.npy", values)
    print(
        f"passive {values.shape} "
        f"boundary_closure={np.max(np.abs(closure - albedos)):.17g}"
    )


if __name__ == "__main__":
    main()
