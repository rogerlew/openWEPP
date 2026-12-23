#!/usr/bin/env python3
"""Fail-closed cross-build comparison after a same-path execution is archived.

This checker does not alter evidence.  It reuses the v2 comparator predicates,
but in memory maps only absolute H1 manifest output-checksum keys from the
now-absent ``COMMON_04_ROOT/run`` to the corresponding immutable archive.
"""
import argparse
import hashlib
import importlib.util
import json
import os
import stat
from pathlib import Path, PurePosixPath


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load(path):
    return json.loads(path.read_text())


def fail(errors, text):
    errors.append(text)


def import_v2(qa_dir):
    v2_path = qa_dir / "independent-reproduction-comparator-v2.py"
    if not v2_path.is_file() or (qa_dir / "independent-reproduction-comparator.py").is_file() is False:
        raise ValueError("QA_DIR does not contain v2 and its unchanged v1 dependency")
    spec = importlib.util.spec_from_file_location("same_path_v2", v2_path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def no_symlinks_and_manifest(archive, manifest_path, label, errors):
    """Require an exact POSIX relative-path -> SHA-256 archive inventory."""
    if archive.is_symlink() or not archive.is_dir():
        fail(errors, f"{label}: archive is missing, not a directory, or a symlink")
        return
    try:
        recorded = load(manifest_path)
    except (OSError, json.JSONDecodeError) as exc:
        fail(errors, f"{label}: invalid archive SHA256 manifest: {exc}")
        return
    if not isinstance(recorded, dict) or not recorded:
        fail(errors, f"{label}: archive SHA256 manifest must be a nonempty object")
        return
    actual = {}
    try:
        for base, dirs, names in os.walk(archive, followlinks=False):
            base_path = Path(base)
            for name in dirs + names:
                candidate = base_path / name
                if stat.S_ISLNK(os.lstat(candidate).st_mode):
                    raise ValueError(f"symlink present: {candidate}")
            for name in names:
                candidate = base_path / name
                mode = os.lstat(candidate).st_mode
                if not stat.S_ISREG(mode):
                    raise ValueError(f"non-regular archive entry: {candidate}")
                actual[candidate.relative_to(archive).as_posix()] = sha(candidate)
    except (OSError, ValueError) as exc:
        fail(errors, f"{label}: archive tree is unsafe: {exc}")
        return
    normalized = {}
    for key, digest in recorded.items():
        if not isinstance(key, str) or not isinstance(digest, str):
            fail(errors, f"{label}: archive manifest has non-string entry")
            continue
        pure = PurePosixPath(key)
        if pure.is_absolute() or not key or "\\" in key or any(part in ("", ".", "..") for part in pure.parts):
            fail(errors, f"{label}: archive manifest has non-POSIX/escaping key: {key!r}")
            continue
        if pure.as_posix() != key or len(digest) != 64 or any(c not in "0123456789abcdef" for c in digest):
            fail(errors, f"{label}: archive manifest has malformed entry: {key!r}")
            continue
        if key in normalized:
            fail(errors, f"{label}: archive manifest path collision: {key!r}")
        normalized[key] = digest
    if normalized != actual:
        fail(errors, f"{label}: archive SHA256 manifest does not exactly match archive files")


def bind_execution_record(common_root, archive, name, errors):
    """Bind both archived arm records to the authentic, verified build record."""
    build_root = common_root.parent / f"{name}-04"
    record = build_root / "execution-record.json"
    verified = build_root / "execution-verified.json"
    if build_root.is_symlink() or not record.is_file() or not verified.is_file():
        fail(errors, f"{name}: authentic execution record or verification receipt is missing")
        return
    try:
        execution = load(record)
        receipt = load(verified)
    except (OSError, json.JSONDecodeError) as exc:
        fail(errors, f"{name}: invalid execution record/receipt: {exc}")
        return
    if receipt.get("execution_record_sha256") != sha(record):
        fail(errors, f"{name}: execution-record digest does not match execution-verified receipt")
    if execution.get("source_stable") is not True or not isinstance(execution.get("binaries"), dict):
        fail(errors, f"{name}: execution record is not an authentic stable binary record")
    for arm in ("event", "control"):
        copied = archive / arm / "build-record"
        if not copied.is_file() or sha(copied) != sha(record):
            fail(errors, f"{name}/{arm}: archived build-record is not byte-bound to {record}")


def relocated_manifest(v2, common_root, archive, arm, manifest, errors, relocations):
    """Return an in-memory manifest with the sole permitted archive relocation."""
    checksums = manifest.get("output_checksums")
    if not isinstance(checksums, dict):
        fail(errors, f"{arm}: manifest output_checksums is not an object")
        return manifest
    changed = dict(manifest)
    moved = {}
    live_job = common_root / "run" / arm / "output" / "hillslope-jobs" / "H1"
    archive_job = archive / arm / "output" / "hillslope-jobs" / "H1"
    relocated_here = 0
    for key, digest in checksums.items():
        if not isinstance(key, str) or not isinstance(digest, str):
            fail(errors, f"{arm}: manifest output checksum has non-string key/digest")
            continue
        candidate = Path(key)
        if not candidate.is_absolute():
            moved[key] = digest
            continue
        # Lexical containment is intentional: the original live path no longer
        # exists after atomic rename, so it must never be dereferenced here.
        if ".." in candidate.parts:
            fail(errors, f"{arm}: absolute manifest key escapes through '..': {key}")
            continue
        try:
            suffix = candidate.relative_to(live_job)
        except ValueError:
            fail(errors, f"{arm}: unexpected absolute manifest output key: {key}")
            continue
        if not suffix.parts or suffix == Path("."):
            fail(errors, f"{arm}: absolute manifest output key names the job directory: {key}")
            continue
        relocated = archive_job / suffix
        if relocated.is_symlink() or not relocated.is_file():
            fail(errors, f"{arm}: relocated output is missing/not regular: {relocated}")
            continue
        if sha(relocated) != digest:
            fail(errors, f"{arm}: relocated output digest mismatch: {key}")
            continue
        new_key = str(relocated)
        if new_key in moved:
            fail(errors, f"{arm}: relocation collision at {new_key}")
            continue
        moved[new_key] = digest
        relocated_here += 1
        relocations.append({"arm": arm, "original_absolute_path": key,
                            "archive_path": new_key, "sha256": digest})
    if not relocated_here:
        fail(errors, f"{arm}: manifest has no relocatable absolute output checksum key")
    changed["output_checksums"] = moved
    return changed


def compare_arm(v2, common_root, left, right, arm, errors, provenance, relocations):
    """v2.compare_arm verbatim in predicate, except its manifest load is relocated."""
    a, b = left / arm, right / arm
    if not a.is_dir() or not b.is_dir():
        fail(errors, f"{arm}: missing arm")
        return
    try:
        ra, rb = load(a / "result.json"), load(b / "result.json")
    except (OSError, json.JSONDecodeError) as exc:
        fail(errors, f"{arm}: invalid result record: {exc}")
        return
    for result in (ra, rb):
        if result.get("exit") != 0 or result.get("execution_identity_unchanged") is not True:
            fail(errors, f"{arm}: non-successful or unstable execution")
        for before, after in (("source_inputs_before", "source_inputs_after"), ("copied_inputs_before", "copied_original_inputs_after")):
            if not result.get(before) or result.get(before) != result.get(after):
                fail(errors, f"{arm}: unstable {before}")
    if ra.get("source_inputs_before") != rb.get("source_inputs_before") or ra.get("copied_inputs_before") != rb.get("copied_inputs_before"):
        fail(errors, f"{arm}: run input inventories differ")
    inputs_a, inputs_b = v2.BASE.files(a / "inputs"), v2.BASE.files(b / "inputs")
    if not inputs_a or set(inputs_a) != set(inputs_b):
        fail(errors, f"{arm}: copied input set differs/empty")
    for name in set(inputs_a) & set(inputs_b):
        if inputs_a[name].read_bytes() != inputs_b[name].read_bytes():
            fail(errors, f"{arm}: copied input differs: {name}")
    ja, jb = a / "output/hillslope-jobs/H1", b / "output/hillslope-jobs/H1"
    try:
        ma = relocated_manifest(v2, common_root, left, arm, load(ja / "H1.manifest.json"), errors, relocations)
        mb = relocated_manifest(v2, common_root, right, arm, load(jb / "H1.manifest.json"), errors, relocations)
    except (OSError, json.JSONDecodeError) as exc:
        fail(errors, f"{arm}: invalid H1 manifest: {exc}")
        return
    provenance[arm] = [v2.validate_build(arm, a, ra, ma, ja, errors), v2.validate_build(arm, b, rb, mb, jb, errors)]
    v2.validate_manifest(arm, ma, ja, errors)
    v2.validate_manifest(arm, mb, jb, errors)
    run_a, run_b = ja / "H1.run.toml", jb / "H1.run.toml"
    if not run_a.is_file() or not run_b.is_file():
        fail(errors, f"{arm}: original H1.run.toml is missing")
    elif run_a.read_bytes() != run_b.read_bytes():
        fail(errors, f"{arm}: original H1.run.toml bytes differ")
    for family in v2.BASE.DAILY:
        try:
            fa, fb = v2.BASE.files(next(ja.rglob(family))), v2.BASE.files(next(jb.rglob(family)))
        except StopIteration:
            fail(errors, f"{arm}: missing scientific family {family}")
            continue
        required = {"day-1.json", "day-2.json"}
        if set(fa) != required or set(fb) != required:
            fail(errors, f"{arm}: {family} must contain exactly day-1/day-2")
        for name in required & set(fa) & set(fb):
            if fa[name].read_bytes() != fb[name].read_bytes():
                fail(errors, f"{arm}: scientific {family}/{name} differs")
    try:
        if v2.BASE.hbp_scientific_bytes(ja / "H1.hbp") != v2.BASE.hbp_scientific_bytes(jb / "H1.hbp"):
            fail(errors, f"{arm}: HBP scientific bytes differ")
    except ValueError as exc:
        fail(errors, f"{arm}: HBP normalization refused: {exc}")
    for name in v2.BASE.PUBLIC:
        pa, pb = a / "output/interchange" / name, b / "output/interchange" / name
        if not pa.is_file() or not pb.is_file():
            fail(errors, f"{arm}: missing public {name}")
            continue
        ta, tb = v2.pq.read_table(pa), v2.pq.read_table(pb)
        if ta.schema != tb.schema or ta.to_pylist() != tb.to_pylist():
            fail(errors, f"{arm}: public rows/schema/nulls differ: {name}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("qa_dir", type=Path, metavar="QA_DIR")
    parser.add_argument("common_04_root", type=Path, metavar="COMMON_04_ROOT")
    parser.add_argument("new_result", type=Path, metavar="NEW_RESULT")
    args = parser.parse_args()
    if args.new_result.exists() or not args.new_result.parent.is_dir() or args.new_result.parent.is_symlink():
        raise SystemExit("NEW_RESULT must not exist and its parent must be a real existing directory")
    errors, provenance, relocations = [], {}, []
    try:
        if args.common_04_root.is_symlink() or args.qa_dir.is_symlink():
            raise ValueError("QA_DIR and COMMON_04_ROOT must not be symlinks")
        qa_dir, common = args.qa_dir.resolve(strict=True), args.common_04_root.resolve(strict=True)
        v2 = import_v2(qa_dir)
        archives = {"qualified": common / "qualified", "fresh": common / "fresh"}
        for name, archive in archives.items():
            no_symlinks_and_manifest(archive, common / f"{name}.sha256.json", name, errors)
            bind_execution_record(common, archive, name, errors)
        for root in archives.values():
            for name in ("result.json", "commands.json", "helpers.before.json", "helpers.after.json", "signed-comparison.json"):
                if not (root / name).is_file():
                    fail(errors, f"root missing {name}: {root}")
            if (root / "helpers.before.json").is_file() and load(root / "helpers.before.json") != load(root / "helpers.after.json"):
                fail(errors, f"helpers changed: {root}")
            if (root / "result.json").is_file() and load(root / "result.json").get("status") != "PASS":
                fail(errors, f"root is non-PASS: {root}")
            if (root / "signed-comparison.json").is_file():
                signed = load(root / "signed-comparison.json")
                if signed.get("status") != "PASS" or "signed_event_minus_control_outlet_delta_m3" not in signed:
                    fail(errors, f"signed delta missing/non-PASS: {root}")
        for arm in v2.BASE.ARMS:
            compare_arm(v2, common, archives["qualified"], archives["fresh"], arm, errors, provenance, relocations)
    except (OSError, ValueError, json.JSONDecodeError) as exc:
        fail(errors, f"precondition/inspection failure: {exc}")
    report = {"audit": "same-path-check-v1", "status": "PASS" if not errors else "FAIL", "errors": errors,
              "qa_dir": str(args.qa_dir), "common_04_root": str(args.common_04_root),
              "provenance_records": provenance, "manifest_output_checksum_relocations": relocations,
              "protocol": "v2 predicates retained; only in-memory absolute manifest output checksum keys beneath common-04/run/{event,control}/output/hillslope-jobs/H1 are relocated to the corresponding archive; archives exactly match SHA256 manifests and contain no symlinks"}
    with args.new_result.open("x") as out:
        json.dump(report, out, indent=2, sort_keys=True)
        out.write("\n")
    print(json.dumps({"status": report["status"], "errors": errors}, indent=2))
    raise SystemExit(bool(errors))


if __name__ == "__main__":
    main()
