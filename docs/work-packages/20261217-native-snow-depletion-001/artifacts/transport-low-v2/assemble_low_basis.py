"""Assemble immutable V2 [1,4] thermal material data; preserve V1 unchanged."""

from pathlib import Path
import struct

import numpy as np

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[4]
V1 = REPO / "crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v1.bin"
OUT = REPO / "crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v2.bin"
LOW = HERE / "thermal-low-v2.npz"
V1_HEADER = b"OPENWEPP_COLD_RAW_BASIS_V1\0"
V2_HEADER = b"OPENWEPP_COLD_RAW_BASIS_V2\0"
MASS_COUNT = 33
WAVE_COUNT = 4_336
THERMAL_CHANNELS = 4


def main() -> None:
    with np.load(LOW) as low:
        mass, nodes, result = low["mass"], low["nodes"], low["result"]
    expected = 2.5 + 1.5 * np.cos(np.arange(MASS_COUNT) * np.pi / 32)
    if (mass.shape != (MASS_COUNT,) or nodes.shape != (WAVE_COUNT, 2)
            or result.shape != (WAVE_COUNT, 2, MASS_COUNT, THERMAL_CHANNELS)
            or not np.array_equal(mass, expected) or not np.isfinite(result).all()):
        raise ValueError("qualified low array layout")
    original = V1.read_bytes()
    if not original.startswith(V1_HEADER):
        raise ValueError("V1 header")
    thermal = len(V1_HEADER) + MASS_COUNT * 8 + WAVE_COUNT * 2 * 8
    trailer = thermal + WAVE_COUNT * 2 * MASS_COUNT * THERMAL_CHANNELS * 8
    if len(original) != trailer + 2 * 5 * 3 * 8 + 2 * 4 * 8:
        raise ValueError("V1 layout")
    encoded = b"".join((
        V2_HEADER,
        struct.pack(f"<{MASS_COUNT}d", *mass),
        struct.pack(f"<{WAVE_COUNT * 2}d", *nodes.ravel()),
        struct.pack(f"<{WAVE_COUNT * 2 * MASS_COUNT * THERMAL_CHANNELS}d", *result.ravel()),
        original[trailer:],
    ))
    if len(encoded) != len(original):
        raise ValueError("V2 length")
    OUT.write_bytes(encoded)
    print(f"wrote {OUT} bytes={len(encoded)}")


if __name__ == "__main__":
    main()
