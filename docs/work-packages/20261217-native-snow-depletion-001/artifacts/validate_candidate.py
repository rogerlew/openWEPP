#!/usr/bin/env python3
"""Execute the package's declared commands and retain exact-source evidence."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[4]
ARTIFACTS = Path(__file__).resolve().parent
BASE = "a38384255d825295a3778b6e24a69c7f882cd520"

def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT).decode().strip()

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def source():
    paths = set(git("ls-files", "crates", "tests", "Cargo.toml", "Cargo.lock", ".cargo", ".config", "nix-toolchain", "tools", "docs/specifications/science-contracts").splitlines())
    paths.update(git("ls-files", "--others", "--exclude-standard", "crates", "tests").splitlines())
    # Include package JSON/NPZ/BIN fixtures referenced at compile time or as
    # constitutive data. Exclude mutable run/evidence outputs outside these roots.
    for name in git("ls-files", "docs/work-packages").splitlines():
        if Path(name).suffix in (".json", ".npz", ".bin"):
            paths.add(name)
    # The new negative is an untracked compile-time include until publication.
    paths.add("docs/work-packages/20261217-native-snow-depletion-001/artifacts/late-cover-negative/ordinal94-p2.json")
    paths.add(str(Path(__file__).resolve().relative_to(ROOT)))
    index = Path(git("rev-parse", "--git-path", "index"))
    if not index.is_absolute():
        index = ROOT / index
    return {"head": git("rev-parse", "HEAD"), "index_sha256": sha(index),
            "files_sha256": {name: sha(ROOT/name) for name in sorted(paths) if (ROOT/name).is_file()}}

parser = argparse.ArgumentParser()
parser.add_argument("mode", choices=("metadata", "focused", "quality", "full"))
parser.add_argument("label")
args = parser.parse_args()
out = ARTIFACTS / (args.mode + "-" + args.label)
out.mkdir()
commands = []
if args.mode == "metadata":
    commands = [("diff", ["git", "diff", "--check", BASE]),
        ("admission", ["bash", "tools/release/check_science_contract_admission.sh", "--base-ref", BASE, "--worktree"]),
        ("anti-evasion", ["bash", "tools/release/check_authority_suite_antievasion.sh"])]
    for name in ("NATIVEGROUND", "NATIVEPARAM", "SNOWCOVER"):
        path = "docs/specifications/science-contracts/contracts/SC-"+name+"-001.md"
        commands += [(name+"-exposure", [".venv/bin/python", "tools/check_sc_binding_exposure.py", "--strict", path]),
                     (name+"-units", [".venv/bin/python", "tools/release/check_sc_unit_compliance.py", "--path", path])]
else:
    if args.mode == "focused":
        commands = [("affected", ["cargo", "nextest", "run", "--locked", "-p", "openwepp-hillslope-orchestrator", "-p", "openwepp-hillslope-output", "-p", "openwepp-runner", "-p", "openwepp-meteorology", "--status-level", "fail"]),
          ("integration", ["cargo", "nextest", "run", "--locked", "--test", "cli01_runner_hillslope_integration", "--test", "cli03_runner_contract_derived_tests", "--test", "auth11_required_suite_obligation_guards_contract", "--status-level", "fail"])]
    elif args.mode == "quality":
        commands = [("format", ["cargo", "fmt", "--all", "--", "--check"]),
          ("clippy", ["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"]),
          ("doctests", ["cargo", "test", "--workspace", "--doc", "--locked"])]
    else:
        commands = [("full-workspace", ["cargo", "nextest", "run", "--locked", "--workspace", "--profile", "full", "--status-level", "fail"])]
    # Short private Unix-socket paths; retain scratch until custody inspected.
    scratch = tempfile.mkdtemp(prefix="sd", dir="/tmp")
    commands = [(name, ["tools/dev/develop", "bash", "-eu", "-c", 'export TMPDIR="$1"; shift; exec tools/dev/heavy "$@"', "validation", scratch, *cmd]) for name, cmd in commands]

before = source()
(out/"source.json").write_text(json.dumps(before, indent=2)+"\n")
(out/"source.patch").write_bytes(subprocess.check_output(["git", "diff", "--binary", "--", "crates", "tests", "docs/specifications/science-contracts"], cwd=ROOT))
results = []
for name, cmd in commands:
    start = time.time()
    with (out/(name+".log")).open("xb") as stream:
        result = subprocess.run(cmd, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT, check=False)
    item = {"name": name, "command": cmd, "cwd": str(ROOT), "started_unix": start,
            "wall_seconds": time.time()-start, "exit": result.returncode}
    results.append(item)
    (out/"results.json").write_text(json.dumps(results, indent=2)+"\n")
    print(json.dumps(item), flush=True)
    if args.mode == "full":
        junit = ROOT/"target/nextest/full/junit.xml"
        if junit.is_file() and junit.stat().st_mtime >= start:
            shutil.copy2(junit, out/"full-junit.xml")
after = source()
changed = [name for name in before["files_sha256"].keys() | after["files_sha256"].keys()
           if before["files_sha256"].get(name) != after["files_sha256"].get(name)]
verification = {"changed": sorted(changed), "head_unchanged": before["head"] == after["head"],
                "index_unchanged": before["index_sha256"] == after["index_sha256"]}
(out/"post-run-source-verification.json").write_text(json.dumps(verification, indent=2)+"\n")
print(json.dumps(verification), flush=True)
raise SystemExit(int(any(r["exit"] for r in results) or changed or not verification["head_unchanged"] or not verification["index_unchanged"]))
