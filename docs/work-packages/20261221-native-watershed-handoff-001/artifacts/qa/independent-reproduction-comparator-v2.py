#!/usr/bin/env python3
"""V2 cross-build comparator: local provenance validity plus immutable science equality."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path

import pyarrow.parquet as pq

HERE = Path(__file__).resolve().parent
V1 = HERE / "independent-reproduction-comparator.py"
SPEC = importlib.util.spec_from_file_location("repro_v1", V1)
BASE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BASE)


def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def load(path): return json.loads(path.read_text())
def fail(errors, text): errors.append(text)
def local(path, root):
    """Absolute provenance paths are never followed outside the run root."""
    try: return path.resolve().is_relative_to(root.resolve())
    except FileNotFoundError: return False


def validate_build(arm, root, result, manifest, job, errors):
    record_path = root / "build-record"
    if not record_path.is_file() or result.get("build_record_sha256") != sha(record_path):
        fail(errors, f"{arm}: build-record digest is invalid"); return {}
    record = load(record_path)
    if result.get("executables_match_build_record") is not True:
        fail(errors, f"{arm}: build-record executable assertion absent")
    actual = result.get("executable_sha256_before")
    binaries = record.get("binaries", {})
    for label, manifest_key in (("hill", "binary_sha256"), ("entry", None)):
        if not actual or not actual.get(label) or (label == "hill" and actual[label] != manifest.get(manifest_key)):
            fail(errors, f"{arm}: local executable identity is missing/mismatched: {label}")
        if label == "hill" and binaries.get("openwepp-cli-hill", {}).get("sha256") != actual.get(label):
            fail(errors, f"{arm}: build-record hill digest differs")
        if label == "entry" and binaries.get("openwepp-cli-watershed", {}).get("sha256") != actual.get(label):
            fail(errors, f"{arm}: build-record entry digest differs")
    for path_key, hash_key in (("binary_path", "binary_sha256"), ("binary_sidecar_path", "binary_sidecar_sha256")):
        recorded = Path(manifest.get(path_key, ""))
        if not recorded.is_file() or sha(recorded) != manifest.get(hash_key):
            fail(errors, f"{arm}: recorded {path_key} does not locally hash-match")
    sidecar = manifest.get("binary_sidecar_path")
    if not sidecar or not manifest.get("binary_sidecar_sha256"):
        fail(errors, f"{arm}: binary sidecar identity missing")
    else:
        # Sidecars may be cache-resident.  Verify only their recorded digest
        # relationship; never dereference an absolute cache path across builds.
        if manifest["binary_sidecar_sha256"] == manifest["binary_sha256"]:
            fail(errors, f"{arm}: sidecar cannot alias executable digest")
    return {key: record.get(key, "<absent>") for key in ("source_record_sha256", "patch_sha256", "source_files", "additional_source_files")}


def validate_manifest(arm, manifest, job, errors):
    for key in ("binary_sha256", "binary_sidecar_sha256", "source_commit", "input_checksums", "output_checksums"):
        if not manifest.get(key): fail(errors, f"{arm}: manifest missing {key}")
    for name, digest in manifest.get("output_checksums", {}).items():
        if name == "native_hbp": path = job / "H1.hbp"
        elif name.startswith("native_erosion_day_"):
            n = name.rsplit("_", 1)[1]; path = next(job.rglob(f"native-wave1-erosion/day-{n}.json"), None)
        else:
            candidate = Path(name)
            path = candidate if candidate.is_absolute() and local(candidate, job) else None
        if path is None or not path.is_file() or sha(path) != digest:
            fail(errors, f"{arm}: local output checksum invalid: {name}")


def compare_arm(left, right, arm, errors, provenance):
    a, b = left / arm, right / arm
    if not a.is_dir() or not b.is_dir(): fail(errors, f"{arm}: missing arm"); return
    ra, rb = load(a / "result.json"), load(b / "result.json")
    for result in (ra, rb):
        if result.get("exit") != 0 or result.get("execution_identity_unchanged") is not True:
            fail(errors, f"{arm}: non-successful or unstable execution")
        for before, after in (("source_inputs_before", "source_inputs_after"), ("copied_inputs_before", "copied_original_inputs_after")):
            if not result.get(before) or result.get(before) != result.get(after): fail(errors, f"{arm}: unstable {before}")
    if ra.get("source_inputs_before") != rb.get("source_inputs_before") or ra.get("copied_inputs_before") != rb.get("copied_inputs_before"):
        fail(errors, f"{arm}: run input inventories differ")
    inputs_a, inputs_b = BASE.files(a / "inputs"), BASE.files(b / "inputs")
    if not inputs_a or set(inputs_a) != set(inputs_b): fail(errors, f"{arm}: copied input set differs/empty")
    for name in set(inputs_a) & set(inputs_b):
        if inputs_a[name].read_bytes() != inputs_b[name].read_bytes(): fail(errors, f"{arm}: copied input differs: {name}")
    ja, jb = a / "output/hillslope-jobs/H1", b / "output/hillslope-jobs/H1"
    ma, mb = load(ja / "H1.manifest.json"), load(jb / "H1.manifest.json")
    provenance[arm] = [validate_build(arm, a, ra, ma, ja, errors), validate_build(arm, b, rb, mb, jb, errors)]
    validate_manifest(arm, ma, ja, errors); validate_manifest(arm, mb, jb, errors)
    for family in BASE.DAILY:
        fa, fb = BASE.files(next(ja.rglob(family))), BASE.files(next(jb.rglob(family)))
        required = {"day-1.json", "day-2.json"}
        if set(fa) != required or set(fb) != required: fail(errors, f"{arm}: {family} must contain exactly day-1/day-2")
        for name in required & set(fa) & set(fb):
            if fa[name].read_bytes() != fb[name].read_bytes(): fail(errors, f"{arm}: scientific {family}/{name} differs")
    try:
        if BASE.hbp_scientific_bytes(ja / "H1.hbp") != BASE.hbp_scientific_bytes(jb / "H1.hbp"):
            fail(errors, f"{arm}: HBP scientific bytes differ")
    except ValueError as exc: fail(errors, f"{arm}: HBP normalization refused: {exc}")
    for name in BASE.PUBLIC:
        pa, pb = a / "output/interchange" / name, b / "output/interchange" / name
        if not pa.is_file() or not pb.is_file(): fail(errors, f"{arm}: missing public {name}"); continue
        ta, tb = pq.read_table(pa), pq.read_table(pb)
        if ta.schema != tb.schema or ta.to_pylist() != tb.to_pylist(): fail(errors, f"{arm}: public rows/schema/nulls differ: {name}")


def main():
    ap = argparse.ArgumentParser(description=__doc__); ap.add_argument("qualified", type=Path); ap.add_argument("fresh", type=Path); ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args(); left, right = (p.resolve(strict=True) for p in (args.qualified, args.fresh)); errors, provenance = [], {}
    for root in (left, right):
        for name in ("result.json", "commands.json", "helpers.before.json", "helpers.after.json", "signed-comparison.json"):
            if not (root / name).is_file(): fail(errors, f"root missing {name}: {root}")
        if (root / "helpers.before.json").is_file() and load(root / "helpers.before.json") != load(root / "helpers.after.json"): fail(errors, f"helpers changed: {root}")
        if (root / "result.json").is_file() and load(root / "result.json").get("status") != "PASS": fail(errors, f"root is non-PASS: {root}")
        if (root / "signed-comparison.json").is_file():
            signed = load(root / "signed-comparison.json")
            if signed.get("status") != "PASS" or "signed_event_minus_control_outlet_delta_m3" not in signed: fail(errors, f"signed delta missing/non-PASS: {root}")
    for arm in BASE.ARMS: compare_arm(left, right, arm, errors, provenance)
    report = {"audit": "independent-reproduction-comparator-v2", "status": "PASS" if not errors else "FAIL", "errors": errors, "provenance_records": provenance,
              "note": "build records are locally validated then recorded, not byte-compared; cross-run equality is limited to inputs, daily science, normalized HBP and public outputs"}
    args.out.parent.mkdir(parents=True, exist_ok=True); args.out.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n"); print(json.dumps({"status": report["status"], "errors": errors}, indent=2)); raise SystemExit(bool(errors))
if __name__ == "__main__": main()
