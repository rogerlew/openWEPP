#!/usr/bin/env python3
"""Fail-closed common-path archive comparison with structural HBP provenance."""
import argparse
import hashlib
import importlib.util
import json
import re
from pathlib import Path


UTC = re.compile(rb"20[0-9]{2}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z")


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def sha_bytes(data):
    return hashlib.sha256(data).hexdigest()


def parse_structural_hbp(oracle, path, expected_hill, evidence):
    """Validate raw HBP framing before permitting its three derived bytes to mask."""
    data = path.read_bytes()
    c, descriptor_sha, context_sha, strings = oracle.header(data)
    hillslope, nyear = c.u32(), c.u32()
    c.i32(); npart, nofe, max_layers = c.u16(), c.u16(), c.u16()
    c.string(); c.u16(); simulation = c.u8()
    profile, raw_context = c.u16(), c.raw(c.u32())
    if (profile, npart, nofe, simulation) != (1, 5, 2, 1):
        raise oracle.OracleError("native dimensions")
    context = oracle.parse_context(raw_context, context_sha, descriptor_sha, strings)
    if context["hillslope_id"] != hillslope:
        raise oracle.OracleError("hillslope context identity")
    if context["producer_binary_sha256"] != expected_hill:
        raise oracle.OracleError("context producer digest does not match actual hill binary")
    if strings[1] != "sha256:" + expected_hill:
        raise oracle.OracleError("header producer digest does not match actual hill binary")
    diameters = [c.f64() for _ in range(c.u32())]
    if len(diameters) != 5:
        raise oracle.OracleError("diameter count")
    years, expected_count = oracle.parse_years(c, nyear)
    oracle.parse_registry(c)
    directory_start, directory_end, entries = oracle.parse_directory(c, expected_count)
    oracle.verify_footer(data, directory_start, directory_end, entries)
    if len(entries) != 2 or len(context["expected_days"]) != 2:
        raise oracle.OracleError("expected two-day native chronology")
    header_bytes = int.from_bytes(data[13:17], "little")
    header_utc = strings[2].encode("ascii")
    context_utc = context["created_utc"].encode("ascii")
    hits = list(UTC.finditer(data))
    if (len(header_utc) != 20 or len(context_utc) != 20 or header_utc != context_utc
            or len(hits) != 2 or any(hit.group() != header_utc for hit in hits)):
        raise oracle.OracleError("creation receipt is not exactly the two matching UTC fields")
    if header_bytes < 36 or len(data) < 20:
        raise oracle.OracleError("invalid integrity field locations")
    normalized = bytearray(data)
    for hit in hits:
        normalized[hit.start():hit.end()] = b"0" * 20
    # Only dependent integrity values are masked. Footer count [-12:-8] stays.
    normalized[header_bytes - 36:header_bytes - 4] = b"\0" * 32
    normalized[header_bytes - 4:header_bytes] = b"\0" * 4
    normalized[-16:-12] = b"\0" * 4
    evidence.append({"path": str(path), "raw_sha256": sha_bytes(data),
                     "normalized_sha256": sha_bytes(normalized),
                     "header_created_utc": strings[2], "context_created_utc": context["created_utc"],
                     "producer_header_sha256": strings[1][7:],
                     "producer_context_sha256": context["producer_binary_sha256"],
                     "day_count": len(entries), "checks": ["oracle.header", "oracle.parse_context", "oracle.verify_footer", "producer_binary_binding", "two_matching_UTC_receipts", "count_preserved"]})
    return bytes(normalized), context["producer_binary_sha256"]


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("qa_dir", type=Path, metavar="QA_DIR")
    ap.add_argument("common_root", type=Path, metavar="COMMON_ROOT")
    ap.add_argument("new_result", type=Path, metavar="NEW_RESULT")
    args = ap.parse_args()
    if args.new_result.exists() or not args.new_result.parent.is_dir() or args.new_result.parent.is_symlink():
        raise SystemExit("NEW_RESULT must not exist and its parent must be a real existing directory")
    errors, provenance, relocations, hbp_evidence = [], {}, [], []
    try:
        if args.qa_dir.is_symlink() or args.common_root.is_symlink():
            raise ValueError("QA_DIR and COMMON_ROOT must not be symlinks")
        qa, common = args.qa_dir.resolve(strict=True), args.common_root.resolve(strict=True)
        same = load_module("same_path_check_v1", common.parent / "same-path-check.py")
        oracle = load_module("native_hbp_independent_oracle", qa / "native-hbp-independent-oracle.py")
        v2 = same.import_v2(qa)
        archives = {"qualified": common / "qualified", "fresh": common / "fresh"}
        for name, archive in archives.items():
            same.no_symlinks_and_manifest(archive, common / f"{name}.sha256.json", name, errors)
            # common-05 qualified intentionally remains bound to qualified-04.
            record_name = "qualified-04" if name == "qualified" else "fresh-05"
            build_root = common.parent / record_name
            original_parent = common.parent
            # Reuse the v1 binding by temporarily presenting its expected -04 name.
            expected = original_parent / f"{name}-04"
            if build_root != expected:
                # Fresh-05 has a distinct required identity; inline the same binding.
                record, receipt = build_root / "execution-record.json", build_root / "execution-verified.json"
                if build_root.is_symlink() or not record.is_file() or not receipt.is_file():
                    same.fail(errors, f"{name}: authentic execution record or verification receipt is missing")
                elif json.loads(receipt.read_text()).get("execution_record_sha256") != same.sha(record):
                    same.fail(errors, f"{name}: execution-record digest does not match execution-verified receipt")
                else:
                    execution = json.loads(record.read_text())
                    if execution.get("source_stable") is not True or not isinstance(execution.get("binaries"), dict):
                        same.fail(errors, f"{name}: execution record is not an authentic stable binary record")
                    for arm in ("event", "control"):
                        copied = archive / arm / "build-record"
                        if not copied.is_file() or same.sha(copied) != same.sha(record):
                            same.fail(errors, f"{name}/{arm}: archived build-record is not byte-bound to {record}")
            else:
                same.bind_execution_record(common, archive, name, errors)
        for root in archives.values():
            for name in ("result.json", "commands.json", "helpers.before.json", "helpers.after.json", "signed-comparison.json"):
                if not (root / name).is_file(): same.fail(errors, f"root missing {name}: {root}")
            if (root / "helpers.before.json").is_file() and json.loads((root / "helpers.before.json").read_text()) != json.loads((root / "helpers.after.json").read_text()): same.fail(errors, f"helpers changed: {root}")
            if (root / "result.json").is_file() and json.loads((root / "result.json").read_text()).get("status") != "PASS": same.fail(errors, f"root is non-PASS: {root}")
            if (root / "signed-comparison.json").is_file():
                signed = json.loads((root / "signed-comparison.json").read_text())
                if signed.get("status") != "PASS" or "signed_event_minus_control_outlet_delta_m3" not in signed: same.fail(errors, f"signed delta missing/non-PASS: {root}")
        producer_hashes, normalized = [], {}
        # Decode every actual HBP before any cross-build byte comparison, so a
        # malformed first file cannot suppress inspection of its counterpart.
        for archive_name, archive in archives.items():
            record_name = "qualified-04" if archive_name == "qualified" else "fresh-05"
            try:
                record = json.loads((common.parent / record_name / "execution-record.json").read_text())
                expected = record["binaries"]["openwepp-cli-hill"]["sha256"]
            except (OSError, json.JSONDecodeError, KeyError) as exc:
                same.fail(errors, f"{archive_name}: cannot bind HBP producer binary: {exc}")
                continue
            for arm in v2.BASE.ARMS:
                path = archive / arm / "output/hillslope-jobs/H1/H1.hbp"
                try:
                    masked, producer = parse_structural_hbp(oracle, path, expected, hbp_evidence)
                    normalized[path.resolve()] = masked
                    producer_hashes.append(producer)
                except (OSError, ValueError) as exc:
                    same.fail(errors, f"{archive_name}/{arm}: HBP structural validation failed: {exc}")
        def strict_hbp(path):
            path = Path(path).resolve(strict=True)
            if path not in normalized:
                raise ValueError(f"HBP was not structurally validated: {path}")
            return normalized[path]
        # Preserve every v2 comparison predicate while replacing only its faulty
        # byte normalizer with the structural, footer-correct normalizer above.
        v2.BASE.hbp_scientific_bytes = strict_hbp
        for arm in v2.BASE.ARMS:
            same.compare_arm(v2, common, archives["qualified"], archives["fresh"], arm, errors, provenance, relocations)
        if len(producer_hashes) != 4 or len(set(producer_hashes)) != 1:
            same.fail(errors, "HBP producer digest is absent or differs across builds/arms")
    except (OSError, ValueError, json.JSONDecodeError, KeyError) as exc:
        errors.append(f"precondition/inspection failure: {exc}")
    report = {"audit": "same-path-check-v3", "status": "PASS" if not errors else "FAIL", "errors": errors,
              "qa_dir": str(args.qa_dir), "common_root": str(args.common_root), "provenance_records": provenance,
              "manifest_output_checksum_relocations": relocations, "hbp_structural_evidence": hbp_evidence,
              "protocol": "v2 predicates retained with exact runfile/output correspondence; HBP uses the unmodified independent oracle header/context/footer checks, validates both producer digest fields against each build hill binary, requires one producer digest across builds, and masks only two matching UTC receipts, context SHA, header CRC, and actual file CRC [-16:-12]"}
    with args.new_result.open("x") as f:
        json.dump(report, f, indent=2, sort_keys=True); f.write("\n")
    print(json.dumps({"status": report["status"], "errors": errors}, indent=2))
    raise SystemExit(bool(errors))


if __name__ == "__main__":
    main()
