"""Assemble the NG45 immutable [0,1] finite-slab basis.

The thermal factors are the captured order-32 finite-slab response.  The
five-band solar material tail is copied byte-for-byte from the authenticated
V1 basis: it contains material primitives, not a mass response.  This script
does not qualify the resulting asset; qualification is a separate protocol.
"""

from __future__ import annotations

import hashlib
from pathlib import Path
import struct
import zipfile

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
V1 = REPO / "crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v1.bin"
THERMAL = HERE / "unresolved-common-node-sqrt65-thermal-order32.npz"
OUT = REPO / "crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v3.bin"
V1_HEADER = b"OPENWEPP_COLD_RAW_BASIS_V1\0"
V3_HEADER = b"OPENWEPP_COLD_RAW_BASIS_V3\0"
MASS_COUNT = 65
V1_MASS_COUNT = 33
# The new capture is 32-point per panel (twice V1/V2's 16-point count).
WAVE_COUNT = 8_672
THERMAL_CHANNELS = 4


def main() -> None:
    mass = npy_f64(THERMAL, "mass.npy", (MASS_COUNT,))
    nodes = npy_f64(THERMAL, "nodes.npy", (WAVE_COUNT, 2))
    factors = npy_f64(
        THERMAL, "factors.npy", (WAVE_COUNT, 2, MASS_COUNT, THERMAL_CHANNELS)
    )
    if not all(value == value and abs(value) != float("inf") for value in factors):
        raise ValueError("unresolved order32 thermal layout")
    original = V1.read_bytes()
    if not original.startswith(V1_HEADER):
        raise ValueError("V1 header")
    v1_wave_count = 4_336
    thermal_offset = len(V1_HEADER) + V1_MASS_COUNT * 8 + v1_wave_count * 2 * 8
    trailer_offset = thermal_offset + v1_wave_count * 2 * V1_MASS_COUNT * THERMAL_CHANNELS * 8
    trailer_len = 2 * 5 * 3 * 8 + 2 * 4 * 8
    if len(original) != trailer_offset + trailer_len:
        raise ValueError("V1 layout")
    encoded = b"".join((
        V3_HEADER,
        struct.pack(f"<{MASS_COUNT}d", *mass),
        struct.pack(f"<{WAVE_COUNT * 2}d", *nodes),
        struct.pack(f"<{WAVE_COUNT * 2 * MASS_COUNT * THERMAL_CHANNELS}d", *factors),
        original[trailer_offset:],
    ))
    expected_len = (len(V3_HEADER) + MASS_COUNT * 8 + WAVE_COUNT * 2 * 8
                    + WAVE_COUNT * 2 * MASS_COUNT * THERMAL_CHANNELS * 8 + trailer_len)
    if len(encoded) != expected_len:
        raise ValueError("V3 length")
    OUT.write_bytes(encoded)
    print(f"wrote {OUT} bytes={len(encoded)} sha256={hashlib.sha256(encoded).hexdigest()}")


def npy_f64(npz: Path, member: str, shape: tuple[int, ...]) -> tuple[float, ...]:
    """Read the captured little-endian f64 NPY payload without an environment dependency."""
    with zipfile.ZipFile(npz) as archive:
        payload = archive.read(member)
    if payload[:6] != b"\x93NUMPY" or payload[6:8] not in (b"\x01\x00", b"\x02\x00"):
        raise ValueError(f"{member}: NPY version")
    header_size = 2 if payload[6] == 1 else 4
    header_len = int.from_bytes(payload[8:8 + header_size], "little")
    offset = 8 + header_size + header_len
    header = payload[8 + header_size:offset].decode("latin1")
    expected_shape = repr(shape)
    if "'descr': '<f8'" not in header or "'fortran_order': False" not in header or expected_shape not in header:
        raise ValueError(f"{member}: captured layout")
    count = 1
    for axis in shape:
        count *= axis
    raw = payload[offset:]
    if len(raw) != count * 8:
        raise ValueError(f"{member}: captured length")
    return struct.unpack(f"<{count}d", raw)


if __name__ == "__main__":
    main()
