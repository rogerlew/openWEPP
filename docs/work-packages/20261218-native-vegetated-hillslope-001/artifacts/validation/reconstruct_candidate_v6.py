#!/usr/bin/env python3
"""Run the frozen V5 science oracle on an explicitly derived V6 projection.

This collector neither validates the V6 hydraulic witness nor qualifies native
readback, restart, or recovery. Those require their own executed evidence.
"""
import argparse
import hashlib
import json
import runpy
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ORACLE_SHA256 = "377fc217ef337691aad533fb2ef924ba772845ecb6af1d34af7764961260cd5e"


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"Duplicate JSON field: {key}")
        result[key] = value
    return result


def reject_constant(value):
    raise ValueError(f"Non-finite JSON constant: {value}")


def parse_json(raw):
    return json.loads(raw, object_pairs_hook=unique_object,
                      parse_constant=reject_constant)


def read_json(path):
    return parse_json(path.read_bytes())


def project_v6(sink, v5_fields):
    if not isinstance(sink, dict) or set(sink) != set(v5_fields) | {"hydraulic_witness"}:
        raise ValueError("V6 projection requires the exact inherited root plus hydraulic_witness")
    if (sink["schema"] != "openwepp.native-daily-sink"
            or type(sink["version"]) is not int or sink["version"] != 6
            or not isinstance(sink["hydraulic_witness"], dict)):
        raise ValueError("V6 projection requires a V6 record; V5 relabeling is not admission")
    # No scientific operand is recomputed, normalized, repaired, or substituted.
    return {key: 5 if key == "version" else sink[key] for key in v5_fields}


def candidate_custody(candidate, driver):
    execution = candidate / "execution.json"
    raw = execution.read_bytes()
    evidence = parse_json(raw)
    if not all(evidence.get(key) is True for key in
               ("source_unchanged", "retained_binary_unchanged", "driver_unchanged")):
        raise RuntimeError("Candidate execution custody failed")
    if (evidence.get("head") != evidence.get("base")
            or evidence.get("head_after") != evidence.get("base")
            or not evidence.get("base")):
        raise RuntimeError("Candidate HEAD freeze failed")
    before = candidate / "source.before.diff"
    after = candidate / "source.after.diff"
    before_bytes, after_bytes = before.read_bytes(), after.read_bytes()
    diff_sha = hashlib.sha256(before_bytes).hexdigest()
    if before_bytes != after_bytes or diff_sha != evidence.get("source_diff_sha256"):
        raise RuntimeError("Candidate source-diff freeze failed")
    driver_sha = sha(driver)
    if driver_sha != evidence.get("driver_sha256"):
        raise RuntimeError("Candidate execution driver identity changed")
    snapshot = {str(execution): hashlib.sha256(raw).hexdigest(),
                str(before): diff_sha, str(after): diff_sha, str(driver): driver_sha}
    return evidence, snapshot


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    candidate = args.candidate.resolve()
    driver = Path(__file__).resolve().with_name("run_scientific.py")
    evidence, custody = candidate_custody(candidate, driver)
    binary = candidate / "openwepp-cli-hill"
    if sha(binary) != evidence["binary_sha256"]:
        raise RuntimeError("Retained binary changed")
    oracle = Path(__file__).resolve().with_name("qa-trajectory-reference.py")
    if sha(oracle) != ORACLE_SHA256:
        raise RuntimeError("Frozen scientific oracle identity changed")
    v5_fields = runpy.run_path(str(oracle))["V5"]
    out = args.destination.resolve()
    out.mkdir(parents=True, exist_ok=False)
    record = {
        "utc": datetime.now(timezone.utc).isoformat(),
        "classification": "DERIVED V6 TO V5 SCIENTIFIC PROJECTION ONLY",
        "projection": {"version": "6 -> 5", "removed": ["hydraulic_witness"],
                       "other_fields": "Copied without changing scientific values"},
        "hydraulic_witness_validation": "NOT PERFORMED BY THIS COLLECTOR",
        "binary_sha256": evidence["binary_sha256"],
        "source_diff_sha256": evidence["source_diff_sha256"],
        "candidate_custody": custody,
        "collector_sha256": sha(Path(__file__)),
        "inputs": {},
    }
    for arm in ("limited", "sufficient"):
        if evidence["arms"].get(arm, {}).get("exit") != 0:
            raise RuntimeError(f"Positive {arm} workflow failed")
        projected = []
        record["inputs"][arm] = []
        for day in (1, 2):
            paths = list((candidate / arm).glob(f"native-days/*/lane-000/day-{day}.json"))
            if len(paths) != 1:
                raise RuntimeError(f"Missing or ambiguous {arm} day {day}")
            path = paths[0]
            raw = path.read_bytes()
            sink = parse_json(raw)
            if sink["identity"]["day_ordinal"] != day - 1:
                raise RuntimeError(f"Wrong day identity: {path}")
            projected.append(project_v6(sink, v5_fields))
            record["inputs"][arm].append({"path": str(path), "sha256": hashlib.sha256(raw).hexdigest()})
        projection = out / f"{arm}.projected-v5.json"
        projection.write_text(json.dumps(projected, allow_nan=False) + "\n")
        record.setdefault("projections", {})[arm] = {"path": str(projection), "sha256": sha(projection)}
    command = [sys.executable, str(oracle), "--limited",
               str(out / "limited.projected-v5.json"), "--sufficient",
               str(out / "sufficient.projected-v5.json")]
    result = subprocess.run(command, capture_output=True)
    (out / "stdout").write_bytes(result.stdout)
    (out / "stderr").write_bytes(result.stderr)
    unchanged = all(sha(Path(row["path"])) == row["sha256"]
                    for rows in record["inputs"].values() for row in rows)
    record.update(command=command, cwd=str(Path.cwd()), exit=result.returncode,
                  oracle_sha256=ORACLE_SHA256, oracle_unchanged=sha(oracle) == ORACLE_SHA256,
                  original_v6_records_unchanged=unchanged,
                  candidate_custody_unchanged=all(sha(Path(path)) == digest
                                                 for path, digest in custody.items()),
                  projections_unchanged=all(sha(Path(row["path"])) == row["sha256"]
                                            for row in record["projections"].values()),
                  binary_unchanged=sha(binary) == evidence["binary_sha256"],
                  collector_unchanged=sha(Path(__file__)) == record["collector_sha256"])
    (out / "execution.json").write_text(json.dumps(record, indent=2) + "\n")
    print(json.dumps(record, indent=2))
    print(result.stdout.decode(), end="")
    print(result.stderr.decode(), end="", file=sys.stderr)
    return 0 if result.returncode == 0 and unchanged and all(
        record[key] for key in ("oracle_unchanged", "binary_unchanged", "collector_unchanged", "projections_unchanged", "candidate_custody_unchanged")
    ) else 1


if __name__ == "__main__":
    raise SystemExit(main())
