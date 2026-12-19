#!/usr/bin/env python3
"""Collect unchanged actual V5 records and invoke the independent QA oracle.

This is an evidence collector, not a validation planner or acceptance authority.
It never repairs records. The owning package dispositions the oracle result.
"""
import argparse
import hashlib
import json
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    candidate = args.candidate.resolve()
    evidence = json.loads((candidate / "execution.json").read_text())
    if not evidence["source_unchanged"] or not evidence["retained_binary_unchanged"]:
        raise RuntimeError("Candidate source or binary custody failed")
    if sha(candidate / "openwepp-cli-hill") != evidence["binary_sha256"]:
        raise RuntimeError("Retained binary changed")
    out = args.destination.resolve()
    out.mkdir(parents=True, exist_ok=False)
    record = {
        "utc": datetime.now(timezone.utc).isoformat(),
        "binary_sha256": evidence["binary_sha256"],
        "source_diff_sha256": evidence["source_diff_sha256"],
        "classification": "Actual unmodified runtime records; package acceptance remains separate",
        "inputs": {},
    }
    for arm in ("limited", "sufficient"):
        if evidence["arms"].get(arm, {}).get("exit") != 0:
            raise RuntimeError(f"Positive {arm} workflow did not succeed")
        sinks = []
        record["inputs"][arm] = []
        for day in (1, 2):
            files = list((candidate / arm).glob(f"native-days/*/lane-000/day-{day}.json"))
            if len(files) != 1:
                raise RuntimeError(f"Missing or ambiguous {arm} day {day}")
            path = files[0]
            sink = json.loads(path.read_text())
            if sink.get("schema") != "openwepp.native-daily-sink" or sink.get("version") != 5:
                raise RuntimeError(f"Noncanonical V5 sink: {path}")
            if sink["identity"]["day_ordinal"] != day - 1:
                raise RuntimeError(f"Wrong day identity: {path}")
            sinks.append(sink)
            record["inputs"][arm].append({"path": str(path), "sha256": sha(path)})
        (out / f"{arm}.json").write_text(json.dumps(sinks) + "\n")
    oracle = Path(__file__).resolve().with_name("qa-trajectory-reference.py")
    before = sha(oracle)
    command = [sys.executable, str(oracle), "--limited", str(out / "limited.json"),
               "--sufficient", str(out / "sufficient.json")]
    result = subprocess.run(command, capture_output=True)
    (out / "stdout").write_bytes(result.stdout)
    (out / "stderr").write_bytes(result.stderr)
    record.update(command=command, cwd=str(Path.cwd()), exit=result.returncode,
                  oracle_sha256=before, oracle_unchanged=before == sha(oracle))
    record["runtime_records_unchanged"] = all(
        sha(Path(item["path"])) == item["sha256"]
        for rows in record["inputs"].values() for item in rows
    )
    (out / "execution.json").write_text(json.dumps(record, indent=2) + "\n")
    print(json.dumps(record, indent=2))
    print(result.stdout.decode(), end="")
    print(result.stderr.decode(), end="", file=sys.stderr)
    return 0 if result.returncode == 0 and record["oracle_unchanged"] and record["runtime_records_unchanged"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
