#!/usr/bin/env python3
"""Frozen v3 custody, arithmetic, and process measurement harness for C3 probe."""
import hashlib
import json
import os
import platform
import resource
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
PACKAGE = ROOT / "docs/work-packages/20261208-native-owners-release-feasibility-001"
PROBE = PACKAGE / "probes/c3_fvcb_medlyn_primitive.rs"
ORACLE = PACKAGE / "probes/c3_fvcb_medlyn_reconstruct.py"
INVENTORY = PACKAGE / "artifacts/input-inventory.json"
MISSING = PACKAGE / "artifacts/missing-release-domain-inputs.json"
VALIDATOR = PACKAGE / "probes/validate_input_inventory.py"
OUT = PACKAGE / "artifacts/results/c3-v3"
BINARY = PACKAGE / "artifacts/c3_fvcb_medlyn_primitive_v3"


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_text_if_present(path):
    try:
        return Path(path).read_text().strip()
    except OSError:
        return "UNAVAILABLE"


def run(argv, name):
    completed = subprocess.run(argv, cwd=ROOT, text=True, capture_output=True)
    (OUT / f"{name}.stdout").write_text(completed.stdout)
    (OUT / f"{name}.stderr").write_text(completed.stderr)
    if completed.returncode:
        raise RuntimeError(f"{name} exit {completed.returncode}")
    return completed


def measured_run(index):
    launch_start_ns = time.perf_counter_ns()
    process = subprocess.Popen([str(BINARY)], cwd=ROOT, text=True,
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    _, status, usage = os.wait4(process.pid, 0)
    process.returncode = os.waitstatus_to_exitcode(status)
    stdout, stderr = process.stdout.read(), process.stderr.read()
    (OUT / f"timing-{index}.stdout").write_text(stdout)
    (OUT / f"timing-{index}.stderr").write_text(stderr)
    if process.returncode:
        raise RuntimeError(f"timing-{index} exit {process.returncode}")
    loop_lines = [line for line in stderr.splitlines() if line.startswith("in_loop_elapsed_ns=")]
    if len(loop_lines) != 1:
        raise RuntimeError(f"timing-{index} missing unique loop clock")
    return {
        "index": index,
        "exit": process.returncode,
        "child_user_cpu_ns": round(usage.ru_utime * 1_000_000_000),
        "child_system_cpu_ns": round(usage.ru_stime * 1_000_000_000),
        "child_cpu_ns": round((usage.ru_utime + usage.ru_stime) * 1_000_000_000),
        "child_maxrss_kib": usage.ru_maxrss,
        "parent_launch_to_wait4_elapsed_ns": time.perf_counter_ns() - launch_start_ns,
        "in_loop_elapsed_ns": int(loop_lines[0].split("=", 1)[1]),
        "stdout": f"timing-{index}.stdout",
        "stderr": f"timing-{index}.stderr",
    }


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    validator = run([str(ROOT / ".venv/bin/python"), str(VALIDATOR)], "inventory-validation")
    if validator.stdout.strip() != "PASS":
        raise RuntimeError("input inventory did not emit PASS")
    build = run([str(ROOT / "tools/dev/develop"), "rustc", "--edition=2021", "-O",
                 str(PROBE.relative_to(ROOT)), "-o", str(BINARY.relative_to(ROOT))], "build")
    run(["objdump", "-d", "--demangle", str(BINARY)], "disassembly")
    receipts = {
        "schema": "native-owners-c3-partial-primitive-v3",
        "status": "FROZEN_BEFORE_CORRECTNESS",
        "timestamp_utc": datetime.now(timezone.utc).isoformat(),
        "cwd": str(ROOT),
        "commands": {
            "inventory_validation": [str(ROOT / ".venv/bin/python"), str(VALIDATOR)],
            "build": [str(ROOT / "tools/dev/develop"), "rustc", "--edition=2021", "-O", str(PROBE.relative_to(ROOT)), "-o", str(BINARY.relative_to(ROOT))],
            "disassembly": ["objdump", "-d", "--demangle", str(BINARY)],
            "correctness": [str(BINARY)],
            "oracle": [str(ROOT / ".venv/bin/python"), str(ORACLE), "--rust-output", str(OUT / "correctness-rust.jsonl")],
            "timing": [str(BINARY)],
        },
        "identity": {
            "git_head": run(["git", "rev-parse", "HEAD"], "git-head").stdout.strip(),
            "probe_sha256": sha256(PROBE), "oracle_sha256": sha256(ORACLE),
            "harness_sha256": sha256(Path(__file__)), "binary_sha256": sha256(BINARY),
            "input_inventory_sha256": sha256(INVENTORY), "missing_domain_inputs_sha256": sha256(MISSING),
            "validator_sha256": sha256(VALIDATOR),
        },
        "host": {"uname": platform.uname()._asdict(), "python": sys.version,
                 "cpu_governor": read_text_if_present("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor"),
                 "rustc_vv": run([str(ROOT / "tools/dev/develop"), "rustc", "-Vv"], "rustc-vv").stdout},
        "build_exit": build.returncode,
        "work": "100000 four-vector batches/process; isolated arithmetic only; never an OFE-day",
        "v1_v2": "INVALID_OR_PROVISIONAL_FOR_ACCEPTANCE; retained outside this v3 result directory",
    }
    run(["git", "diff", "--binary"], "git-diff-binary")
    correctness = run([str(BINARY)], "correctness-rust")
    (OUT / "correctness-rust.jsonl").write_text(correctness.stdout)
    oracle = run([str(ROOT / ".venv/bin/python"), str(ORACLE), "--rust-output", str(OUT / "correctness-rust.jsonl")], "correctness-oracle")
    receipts["correctness"] = {"rust_exit": correctness.returncode, "oracle_exit": oracle.returncode,
                               "rust_output": "correctness-rust.jsonl", "oracle_output": "correctness-oracle.stdout"}
    receipts["timing"] = [measured_run(index) for index in range(1, 6)]
    receipts["status"] = "PASS"
    (OUT / "summary.json").write_text(json.dumps(receipts, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
