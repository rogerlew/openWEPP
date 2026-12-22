#!/usr/bin/env python3
"""Functional-only self-check for the independent HBP oracle.

The bytes below are synthetic framing, all-zero physical operands, and are not
model output or scientific evidence.  They exercise native payload decoding,
positive-zero rules, and the kg/m closure path without production code.
"""
import importlib.util
import struct
from pathlib import Path

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("qa_oracle", HERE / "native-hbp-independent-oracle.py")
ORACLE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ORACLE)


def u8(x): return struct.pack("<B", x)
def u16(x): return struct.pack("<H", x)
def u32(x): return struct.pack("<I", x)
def f64(x): return struct.pack("<d", x)
def string(x):
    raw = x.encode(); return u32(len(raw)) + raw


def state(ident, unit, dims):
    body = u8(1) + u8(2) + u16(unit) + u8(len(dims))
    body += b"".join(u32(x) for x in dims) + b"".join(f64(0.0) for _ in range(__import__("math").prod(dims)))
    return u16(ident) + u32(len(body)) + body


def payload():
    out = u32(1) + struct.pack("<i", 2000) + u16(1) + u8(0) + u16(2) + u16(8)
    out += string("{}") + b"\0" * 64 + b"".join(f64(0.0) for _ in range(6))
    out += b"".join(u32(n) + b"".join(f64(0.0) for _ in range(n)) for n in (5, 5, 24, 24, 24))
    schema = {1000:(1000,[2]),1001:(1001,[2]),1002:(1000,[2,1]),1003:(1001,[2,1]),1004:(1002,[2]),1005:(1003,[2]),1006:(1002,[2]),1007:(1004,[2])}
    return out + b"".join(state(i, unit, dims) for i, (unit, dims) in schema.items())


raw = payload()
ORACLE.parse_payload(raw, (1, 2000, 1, 0, 0, len(raw), ORACLE.crc32c(raw)), 1, 10.0)
bad = bytearray(raw)
# The second five-vector is fractions; replace its first positive zero payload
# with negative zero. The decoder must reject zero-export fractions that are
# not positive-zero bits.
fraction_first = 15 + 4 + 2 + 64 + 48 + 4 + 40 + 4
bad[fraction_first:fraction_first + 8] = struct.pack("<d", -0.0)
try:
    ORACLE.parse_payload(bytes(bad), (1, 2000, 1, 0, 0, len(bad), ORACLE.crc32c(bad)), 1, 10.0)
except ORACLE.OracleError:
    print("PASS synthetic framing only")
else:
    raise SystemExit("negative-zero fraction accepted")
