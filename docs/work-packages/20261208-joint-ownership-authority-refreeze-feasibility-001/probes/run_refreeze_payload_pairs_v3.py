#!/usr/bin/env python3
"""Run a frozen baseline/candidate process-pair campaign and compare non-clock output."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parents[4]
PACKAGE = Path(__file__).resolve().parent.parent
OUT = PACKAGE / "artifacts" / os.environ.get("REFREEZE_ARTIFACT_DIR", "refreeze-payload-elision-v3")
BASELINE = OUT / "baseline-probe"
CANDIDATE = OUT / "candidate-probe"

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def run(binary, label):
    stdout = OUT / f"{label}.json"
    stderr = OUT / f"{label}.stderr"
    start = time.perf_counter_ns()
    with stdout.open("w") as out, stderr.open("w") as err:
        process = subprocess.Popen([str(binary)], cwd=ROOT, stdout=out, stderr=err)
        _, status, usage = os.wait4(process.pid, 0)
        process.returncode = os.waitstatus_to_exitcode(status)
    wall_ns = time.perf_counter_ns() - start
    exit_code = process.returncode
    metadata = {"label": label, "exit": exit_code, "parent_launch_wall_ns": wall_ns,
                "child_user_cpu_s": usage.ru_utime, "child_system_cpu_s": usage.ru_stime,
                "child_maxrss_kib": usage.ru_maxrss, "binary_sha256": sha(binary),
                "rss_note": "launch/fork inherited high-water; not isolated primitive RSS"}
    (OUT / f"{label}.measurement.json").write_text(
        json.dumps(metadata, indent=2, sort_keys=True) + "\n")
    if exit_code:
        raise RuntimeError(f"{label}: exit {exit_code}")
    values = json.loads(stdout.read_text())
    nonclock = {k: v for k, v in values.items() if not k.endswith("_ns")}
    return {**metadata,
            "nonclock_sha256": hashlib.sha256(json.dumps(nonclock, sort_keys=True).encode()).hexdigest(),
            "nonclock": nonclock}

def main():
    protocol = json.loads((OUT / "FROZEN_PROTOCOL.json").read_text())
    if sha(BASELINE) != protocol["baseline_binary_sha256"] or sha(CANDIDATE) != protocol["candidate_binary_sha256"]:
        raise RuntimeError("binary identity differs from frozen protocol")
    correct_baseline = run(BASELINE, "correctness-baseline")
    correct_candidate = run(CANDIDATE, "correctness-candidate")
    if correct_baseline["nonclock"] != correct_candidate["nonclock"]:
        raise RuntimeError("correctness pair: non-clock mismatch")
    pairs = []
    for index in range(1, 6):
        first, second = (BASELINE, CANDIDATE) if index % 2 else (CANDIDATE, BASELINE)
        left = run(first, f"pair-{index}-{first.name}")
        right = run(second, f"pair-{index}-{second.name}")
        if left["nonclock"] != right["nonclock"]:
            raise RuntimeError(f"pair {index}: non-clock output mismatch")
        pairs.append({"index": index, "order": [first.name, second.name], "first": {k:v for k,v in left.items() if k != "nonclock"}, "second": {k:v for k,v in right.items() if k != "nonclock"}})
    result = {"status": "PASS", "protocol_sha256": sha(OUT / "FROZEN_PROTOCOL.json"), "pairs": pairs}
    (OUT / "pairs-summary.json").write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")

if __name__ == "__main__":
    main()
