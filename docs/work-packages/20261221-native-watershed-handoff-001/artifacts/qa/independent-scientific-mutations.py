#!/usr/bin/env python3
"""Exercise unchanged independent scientific HBP checks with real mutations.

Usage: independent-scientific-mutations.py EVENT_ROOT NEW_DEST
The supervisor event directory is immutable. Copied JSON lives only in TMPDIR; NEW_DEST
contains reports and oracle logs, never a copied native tree.
"""

import copy
import hashlib
import importlib.util
import json
import math
import os
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
RAW, DECODER = (
    HERE / "hbp-raw-field-reconstruction.py",
    HERE / "native-hbp-independent-oracle.py",
)


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def load(p):
    return json.loads(p.read_text())


def dump(p, x):
    p.write_text(json.dumps(x, sort_keys=True, separators=(",", ":")) + "\n")


def need(x, s):
    if not x:
        raise RuntimeError(s)


def decoder():
    s = importlib.util.spec_from_file_location("independent_hbp_decoder", DECODER)
    m = importlib.util.module_from_spec(s)
    s.loader.exec_module(m)
    return m


def paths(root):
    h = list(root.glob("output/hillslope-jobs/*/*.hbp"))
    n = list(root.glob("output/hillslope-jobs/*/native-days/*"))
    need(
        len(h) == len(n) == 1,
        "EVENT_ROOT must contain exactly one HBP and native-days root",
    )
    return h[0], n[0]


def cmd(hbp, native, out):
    return [
        sys.executable,
        str(RAW),
        "--oracle",
        str(DECODER),
        "--hbp",
        str(hbp),
        "--native-root",
        str(native),
        "--out",
        str(out),
    ]


def raw(hbp, native, out, log):
    c = cmd(hbp, native, out)
    p = subprocess.run(c, text=True, capture_output=True)
    log.with_suffix(".stdout").write_text(p.stdout)
    log.with_suffix(".stderr").write_text(p.stderr)
    return c, p, load(out) if out.exists() else None


def pairp(root):
    return root / "connected-pair/day-1.json"


def terminal(pair):
    lower = pair["lane_bodies"][1]
    for h, (part, row) in enumerate(
        zip(
            lower["diagnostics"]["wb14_partitions"],
            lower["diagnostics"]["hourly"],
            strict=True,
        )
    ):
        top = next(
            (
                e
                for e in row["edges"]
                if e.get("kind") == "external_egress"
                and e.get("sink") == "TopSaturation"
            ),
            None,
        )
        lateral = next(
            (
                e
                for e in row["edges"]
                if e.get("kind") == "external_egress" and e.get("sink") == "Lateral"
            ),
            None,
        )
        if part["runoff_kg_m2"] > 0 and top:
            return h, part, top, lateral
    raise RuntimeError("real terminal WB14+TopSaturation hour unavailable")


def mutate(name, root):
    p = pairp(root)
    pair = load(p)
    upper, lower = pair["lane_bodies"]
    if name == "wrong-area":
        b = lower["binding"]
        old = b["area_m2"]
        b["area_m2"] = old * 2
        d = {
            "field": "lower.binding.area_m2",
            "before": old,
            "after": b["area_m2"],
            "delta_m2": old,
        }
    elif name == "duplicate-upper-transfer":
        # Use an actual upper terminal delivery, converted through its actual
        # source/terminal areas, as an additional terminal egress.
        h, _, edge, _ = terminal({"lane_bodies": [upper, upper]})
        a0, a1 = upper["binding"]["area_m2"], lower["binding"]["area_m2"]
        add = copy.deepcopy(edge)
        scale = a0 / a1
        for k in (
            "mass_kg_m2",
            "donor_debit_mass_kg_m2",
            "enthalpy_j_m2",
            "donor_debit_enthalpy_j_m2",
        ):
            add[k] *= scale
        lower["diagnostics"]["hourly"][h]["edges"].append(add)
        d = {
            "field": f"lower.hourly[{h}].edges += upper TopSaturation delivery",
            "upper_area_m2": a0,
            "terminal_area_m2": a1,
            "upper_mass_kg_m2": edge["mass_kg_m2"],
            "added_mass_kg_m2": add["mass_kg_m2"],
            "added_volume_m3": edge["mass_kg_m2"] * a0 / 1000,
        }
    elif name == "swapped-surface-lateral":
        h, part, top, _ = terminal(pair)
        row = lower["diagnostics"]["hourly"][h]
        top_edges = [
            e
            for e in row["edges"]
            if e.get("kind") == "external_egress" and e.get("sink") == "TopSaturation"
        ]
        lateral_edges = [
            e
            for e in row["edges"]
            if e.get("kind") == "external_egress" and e.get("sink") == "Lateral"
        ]
        old_surface = part["runoff_kg_m2"] + math.fsum(
            e["mass_kg_m2"] for e in top_edges
        )
        old_lateral = math.fsum(e["mass_kg_m2"] for e in lateral_edges)
        # Remove exactly the two physical terminal partitions, leave all other
        # egresses intact, then install their exchanged hourly operands.
        row["edges"] = [
            e for e in row["edges"] if e not in top_edges and e not in lateral_edges
        ]
        part["runoff_kg_m2"] = 0.0
        part["runoff_j_m2"] = 0.0
        new_top = copy.deepcopy(top)
        new_top["sink"] = "TopSaturation"
        new_top["receiver_lineage"] = "native-hydraulic-TopSaturation"
        new_lateral = copy.deepcopy(top)
        new_lateral["sink"] = "Lateral"
        new_lateral["receiver_lineage"] = "native-hydraulic-Lateral"
        ratio_top = old_lateral / top["mass_kg_m2"]
        ratio_lateral = old_surface / top["mass_kg_m2"]
        for k in (
            "mass_kg_m2",
            "donor_debit_mass_kg_m2",
            "enthalpy_j_m2",
            "donor_debit_enthalpy_j_m2",
        ):
            new_top[k] *= ratio_top
            new_lateral[k] *= ratio_lateral
        row["edges"] += [new_top, new_lateral]
        new_surface = part["runoff_kg_m2"] + new_top["mass_kg_m2"]
        new_lateral_total = new_lateral["mass_kg_m2"]
        need(
            math.fsum((old_surface, old_lateral))
            == math.fsum((new_surface, new_lateral_total)),
            "surface/lateral exchange changed aggregate",
        )
        d = {
            "fields": [
                f"lower.wb14_partitions[{h}].runoff_kg_m2",
                f"lower.hourly[{h}].TopSaturation.mass_kg_m2",
                f"lower.hourly[{h}].Lateral.mass_kg_m2",
            ],
            "old_surface_kg_m2": old_surface,
            "old_lateral_kg_m2": old_lateral,
            "new_surface_kg_m2": new_surface,
            "new_lateral_kg_m2": new_lateral_total,
            "aggregate_delta_kg_m2": 0.0,
        }
    elif name == "cancellation-hourly-lateral":
        found = []
        for h, row in enumerate(lower["diagnostics"]["hourly"]):
            e = next(
                (
                    e
                    for e in row["edges"]
                    if e.get("kind") == "external_egress"
                    and e.get("sink") == "Lateral"
                    and e["mass_kg_m2"] > 0
                ),
                None,
            )
            if e:
                found.append((h, e))
        need(
            len(found) >= 2 and found[0][1]["mass_kg_m2"] != found[1][1]["mass_kg_m2"],
            "two unequal real lateral operands unavailable",
        )
        (h0, e0), (h1, e1) = found[:2]
        before = [e0["mass_kg_m2"], e1["mass_kg_m2"]]
        for k in (
            "mass_kg_m2",
            "donor_debit_mass_kg_m2",
            "enthalpy_j_m2",
            "donor_debit_enthalpy_j_m2",
        ):
            e0[k], e1[k] = e1[k], e0[k]
        need(
            math.fsum(before) == math.fsum([e0["mass_kg_m2"], e1["mass_kg_m2"]]),
            "lateral aggregate changed",
        )
        d = {
            "fields": [
                f"lower.hourly[{h0}].Lateral.mass_kg_m2",
                f"lower.hourly[{h1}].Lateral.mass_kg_m2",
            ],
            "before_kg_m2": before,
            "after_kg_m2": [e0["mass_kg_m2"], e1["mass_kg_m2"]],
            "aggregate_delta_kg_m2": 0.0,
        }
    else:
        raise RuntimeError(name)
    dump(p, pair)
    return d


def rebuild(original, scalar, factor, out):
    m = decoder()
    data = original.read_bytes()
    c, ds, cs, strings = m.header(data)
    c.u32()
    years = c.u32()
    c.i32()
    c.u16()
    c.u16()
    c.u16()
    c.string()
    c.u16()
    c.u8()
    c.u16()
    m.parse_context(c.raw(c.u32()), cs, ds, strings)
    [c.f64() for _ in range(c.u32())]
    _, count = m.parse_years(c, years)
    m.parse_registry(c)
    start, end, entries = m.parse_directory(c, count)
    m.verify_footer(data, start, end, entries)
    entry = entries[0]
    body = bytearray(data[entry[4] : entry[4] + entry[5]])
    x = m.Cursor(body)
    x.u32()
    x.i32()
    x.u16()
    x.u8()
    x.u16()
    x.u16()
    x.string()
    x.raw(64)
    # The first two scalars are surface and lateral; duration and peak follow.
    pos = x.pos + (16 if scalar == "duration" else 24)
    before = struct.unpack_from("<d", body, pos)[0]
    after = before * factor
    struct.pack_into("<d", body, pos, after)
    bodies = [bytes(body)] + [data[e[4] : e[4] + e[5]] for e in entries[1:]]
    directory = bytearray(struct.pack("<I", len(entries)))
    offset = end
    for e, b in zip(entries, bodies, strict=True):
        directory += struct.pack(
            "<IiHBQII", e[0], e[1], e[2], e[3], offset, len(b), m.crc32c(b)
        )
        offset += len(b)
    result = bytearray(data[:start]) + directory + b"".join(bodies)
    result += struct.pack("<III8s", m.crc32c(directory), 0, len(entries), b"ENDHBP01")
    struct.pack_into("<I", result, len(result) - 16, m.crc32c(result))
    out.write_bytes(result)
    return {
        "field": f"day1.{scalar}",
        "payload_offset": entry[4] + pos,
        "before": before,
        "after": after,
        "delta": after - before,
        "crc_repaired_hbp_sha256": sha(out),
    }


def strs(c):
    return [str(x) for x in c]


def main():
    if len(sys.argv) != 3:
        raise SystemExit(
            "usage: independent-scientific-mutations.py EVENT_ROOT NEW_DEST"
        )
    root, dest = map(Path, sys.argv[1:])
    hbp, native = paths(root)
    need(not dest.exists(), f"NEW_DEST already exists: {dest}")
    dest.mkdir(parents=True)
    logs = dest / "logs"
    logs.mkdir()
    original = {
        "hbp": {"path": str(hbp), "sha256": sha(hbp)},
        "native_files": {
            str(p.relative_to(native)): sha(p) for p in sorted(native.rglob("*.json"))
        },
        "raw_oracle_sha256": sha(RAW),
        "decoder_sha256": sha(DECODER),
        "driver_sha256": sha(Path(__file__)),
    }
    baseout = dest / "authentic-positive.raw.json"
    bc, bp, br = raw(hbp, native, baseout, logs / "authentic-positive.raw")
    need(
        bp.returncode == 0 and br and br["status"] == "PASS",
        f"authentic original fails raw reconstruction: exit={bp.returncode}",
    )
    tmp = os.environ.get("TMPDIR")
    need(
        tmp and Path(tmp).is_absolute(),
        "set TMPDIR to an absolute external scratch directory",
    )
    Path(tmp).mkdir(parents=True, exist_ok=True)
    cases = {}
    with tempfile.TemporaryDirectory(prefix="science-mutations-", dir=tmp) as td:
        td = Path(td)
        for name, want in {
            "wrong-area": ["day1:surface", "day1:hourly_surface"],
            "duplicate-upper-transfer": ["day1:surface", "day1:hourly_surface"],
            "swapped-surface-lateral": ["day1:hourly_surface", "day1:hourly_lateral"],
            "cancellation-hourly-lateral": ["day1:hourly_lateral"],
        }.items():
            n = td / name
            shutil.copytree(native, n)
            detail = mutate(name, n)
            c, p, r = raw(hbp, n, td / (name + ".json"), logs / (name + ".raw"))
            fs = r["failures"] if r else []
            cases[name] = {
                "mutation": detail,
                "expected_raw_failures": want,
                "raw_command": strs(c),
                "raw_exit": p.returncode,
                "raw_status": r["status"] if r else None,
                "raw_failures": fs,
                "pass": p.returncode == 0
                and r
                and r["status"] == "FAIL"
                and all(x in fs for x in want),
            }
        for name, field, factor in (
            ("wrong-peak", "peak", 1.5),
            ("wrong-duration", "duration", 0.5),
        ):
            mh = td / (name + ".hbp")
            detail = rebuild(hbp, field, factor, mh)
            c, p, r = raw(mh, native, td / (name + ".json"), logs / (name + ".raw"))
            seen = p.stderr.rstrip().endswith(
                "independent_oracle.OracleError: peak/duration"
            )
            cases[name] = {
                "mutation": detail,
                "expected_decoder_exception": "peak/duration",
                "raw_command": strs(c),
                "raw_exit": p.returncode,
                "raw_report": r,
                "decoder_exception_observed": seen,
                "pass": p.returncode != 0 and r is None and seen,
            }
    unchanged = original["hbp"]["sha256"] == sha(hbp) and original["native_files"] == {
        str(p.relative_to(native)): sha(p) for p in sorted(native.rglob("*.json"))
    }
    report = {
        "audit": "independent-scientific-mutations-v2",
        "status": "PASS"
        if unchanged and all(v["pass"] for v in cases.values())
        else "FAIL",
        "protocol": "authentic original PASS; isolated mutations must fail the named unchanged independent checks",
        "source_root": str(root),
        "input_custody": original,
        "originals_unchanged": unchanged,
        "authentic_positive": {
            "raw_command": strs(bc),
            "raw_exit": bp.returncode,
            "raw_status": br["status"],
            "raw_failures": br["failures"],
        },
        "cases": cases,
    }
    dump(dest / "report.json", report)
    print(
        json.dumps(
            {"status": report["status"], "report": str(dest / "report.json")}, indent=2
        )
    )
    raise SystemExit(0 if report["status"] == "PASS" else 1)


if __name__ == "__main__":
    main()
