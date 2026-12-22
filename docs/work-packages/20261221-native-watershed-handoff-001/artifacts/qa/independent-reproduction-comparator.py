#!/usr/bin/env python3
"""Fail-closed comparison of two reproduce-watershed.py evidence directories.

Protocol frozen before measurement: both event/control arms must be PASS; every
native-day scientific file and public interchange parquet schema/rows must be
identical; manifests must retain matching immutable binary/source/input/output
joins.  HBP is compared as bytes except its documented created_utc receipt and
the integrity fields derived solely from that receipt (context digest, header
CRC and file CRC).  No paths, clocks, or file classes are silently excluded.
"""
import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

import pyarrow.parquet as pq


ARMS = ("event", "control")
DAILY = ("connected-pair", "native-wave1-erosion")
PUBLIC = ("chanwb.parquet", "chnwb.parquet", "chan.out.parquet",
          "ebe_pw0.parquet", "soil_pw0.parquet", "loss_pw0.hill.parquet",
          "loss_pw0.chn.parquet", "loss_pw0.out.parquet",
          "loss_pw0.class_data.parquet", "loss_pw0.all_years.hill.parquet",
          "loss_pw0.all_years.chn.parquet", "loss_pw0.all_years.out.parquet",
          "loss_pw0.all_years.class_data.parquet")
UTC = re.compile(rb"20[0-9]{2}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z")


def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def load(path): return json.loads(path.read_text())
def fail(errors, message): errors.append(message)


def hbp_scientific_bytes(path):
    """Remove only documented UTC provenance and dependent integrity fields."""
    data = bytearray(path.read_bytes())
    if data[:8] != b"WFPHBP01": raise ValueError(f"not native HBP: {path}")
    header_bytes = int.from_bytes(data[13:17], "little")
    if not (17 < header_bytes < len(data) - 16): raise ValueError("invalid HBP header size")
    # Header grammar: magic/u16/u16/u8/u32/digest/u8/four u32+strings/context-digest/crc.
    pos = 17 + 32 + 1
    strings = []
    for _ in range(4):
        n = int.from_bytes(data[pos:pos + 4], "little"); pos += 4
        strings.append((pos, n)); pos += n
    if pos + 36 != header_bytes: raise ValueError("unexpected HBP header grammar")
    if strings[2][1] != 20 or not UTC.fullmatch(data[strings[2][0]:strings[2][0] + 20]):
        raise ValueError("HBP header created_utc is not the sole allowed UTC receipt")
    # Context payload also contains the same created_utc.  Do not mask any other field.
    hits = list(UTC.finditer(data))
    if len(hits) != 2: raise ValueError(f"expected exactly two HBP UTC receipts, found {len(hits)}")
    for hit in hits: data[hit.start():hit.end()] = b"0" * 20
    # context SHA-256, header CRC32C, and whole-file CRC32C derive from masked UTC.
    data[pos:pos + 32] = b"\0" * 32
    data[pos + 32:pos + 36] = b"\0" * 4
    data[-12:-8] = b"\0" * 4
    return bytes(data)


def files(root):
    return {p.relative_to(root).as_posix(): p for p in root.rglob("*") if p.is_file()}


def compare_arm(left, right, arm, errors):
    a, b = left / arm, right / arm
    for root in (a, b):
        if not root.is_dir(): fail(errors, f"{arm}: missing arm directory {root}")
    if errors: return
    # The run bundle may deliberately omit six produced seed files, but each
    # arm still has to disclose the exact immutable input inventory it used.
    ia_in, ib_in = a / "inputs", b / "inputs"
    try:
        inputs_a, inputs_b = files(ia_in), files(ib_in)
        if not inputs_a or set(inputs_a) != set(inputs_b):
            fail(errors, f"{arm}: immutable input inventory differs or is empty")
        for name in set(inputs_a) & set(inputs_b):
            if inputs_a[name].read_bytes() != inputs_b[name].read_bytes():
                fail(errors, f"{arm}: immutable input bytes differ: {name}")
    except FileNotFoundError:
        fail(errors, f"{arm}: immutable input inventory is missing")
    for root in (a, b):
        result = load(root / "result.json")
        if result.get("exit") != 0 or result.get("execution_identity_unchanged") is not True:
            fail(errors, f"{arm}: execution did not exit cleanly with stable identity")
        for before, after in (("source_inputs_before", "source_inputs_after"),
                              ("copied_inputs_before", "copied_original_inputs_after")):
            if not result.get(before) or result.get(before) != result.get(after):
                fail(errors, f"{arm}: {before}/{after} inventory changed or missing")
    ra, rb = load(a / "result.json"), load(b / "result.json")
    if ra["source_inputs_before"] != rb["source_inputs_before"] or ra["copied_inputs_before"] != rb["copied_inputs_before"]:
        fail(errors, f"{arm}: retained source/copied input inventories differ")
    for result, root in ((ra, a), (rb, b)):
        record = root / "build-record"
        if not record.is_file() or result.get("build_record_sha256") != sha(record):
            fail(errors, f"{arm}: build-record digest join is missing")
        elif result.get("executables_match_build_record") is not True:
            fail(errors, f"{arm}: executable/build-record join is not asserted")
    if (sha(a / "build-record") != sha(b / "build-record")
            or ra.get("executable_sha256_before") != rb.get("executable_sha256_before")):
        fail(errors, f"{arm}: build identity differs")
    ja, jb = a / "output/hillslope-jobs/H1", b / "output/hillslope-jobs/H1"
    ma, mb = load(ja / "H1.manifest.json"), load(jb / "H1.manifest.json")
    for key in ("binary_sha256", "binary_sidecar_sha256", "source_commit", "input_checksums", "output_checksums"):
        if not ma.get(key) or ma.get(key) != mb.get(key): fail(errors, f"{arm}: manifest immutable join differs/missing: {key}")
    # Each manifest checksum must bind its extant path or known named output.
    for manifest, job in ((ma, ja), (mb, jb)):
        for name, digest in manifest["output_checksums"].items():
            if name == "native_hbp": path = job / "H1.hbp"
            elif name.startswith("native_erosion_day_"):
                path = next((p for p in job.rglob(f"native-wave1-erosion/day-{name.rsplit('_', 1)[1]}.json")), None)
            else: path = Path(name)
            if path is None or not path.is_file() or sha(path) != digest: fail(errors, f"{arm}: invalid output checksum {name}")
    for label in DAILY:
        fa, fb = files(next(ja.rglob(label)),), files(next(jb.rglob(label)),)
        if not fa or set(fa) != set(fb): fail(errors, f"{arm}: {label} set differs or is empty")
        for name in set(fa) & set(fb):
            if fa[name].read_bytes() != fb[name].read_bytes(): fail(errors, f"{arm}: {label}/{name} bytes differ")
    ha, hb = ja / "H1.hbp", jb / "H1.hbp"
    try:
        if hbp_scientific_bytes(ha) != hbp_scientific_bytes(hb): fail(errors, f"{arm}: HBP scientific bytes differ")
    except ValueError as exc: fail(errors, f"{arm}: HBP normalization refused: {exc}")
    ia, ib = a / "output/interchange", b / "output/interchange"
    for name in PUBLIC:
        pa, pb = ia / name, ib / name
        if not pa.is_file() or not pb.is_file(): fail(errors, f"{arm}: missing required public {name}"); continue
        ta, tb = pq.read_table(pa), pq.read_table(pb)
        if ta.schema != tb.schema or ta.to_pylist() != tb.to_pylist(): fail(errors, f"{arm}: public schema/rows/nulls differ: {name}")


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("qualified", type=Path); ap.add_argument("fresh", type=Path)
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args(); left, right = (p.resolve(strict=True) for p in (args.qualified, args.fresh))
    errors = []
    for root in (left, right):
        result = root / "result.json"
        if not result.is_file() or load(result).get("status") != "PASS": fail(errors, f"root result missing/non-PASS: {root}")
        if not (root / "commands.json").is_file() or not (root / "helpers.before.json").is_file() or not (root / "helpers.after.json").is_file(): fail(errors, f"root custody files missing: {root}")
        elif load(root / "helpers.before.json") != load(root / "helpers.after.json"): fail(errors, f"helpers changed during run: {root}")
    for arm in ARMS: compare_arm(left, right, arm, errors)
    for root in (left, right):
        signed = root / "signed-comparison.json"
        if not signed.is_file() or load(signed).get("status") != "PASS" or "signed_event_minus_control_outlet_delta_m3" not in load(signed): fail(errors, f"signed comparison missing/non-PASS: {root}")
    report = {"audit": "independent-reproduction-comparator-v1", "status": "PASS" if not errors else "FAIL", "qualified": str(left), "fresh": str(right), "errors": errors,
              "protocol": "both arms; nonempty daily bytes; HBP UTC-only normalization; public parquet schema/rows/nulls; manifest/build/input/output joins; signed delta"}
    args.out.parent.mkdir(parents=True, exist_ok=True); args.out.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"status": report["status"], "errors": errors}, indent=2)); raise SystemExit(bool(errors))

if __name__ == "__main__": main()
