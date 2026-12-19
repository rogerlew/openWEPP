"""Verify an evidence-only commit and the documented old-base recovery route."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def git(*args, env=None, data=None):
    return subprocess.check_output(["git", *args], env=env, input=data)


recovery = Path(sys.argv[1]).resolve()
commit = git("rev-parse", sys.argv[2]).decode().strip()
out = Path(sys.argv[3])
copy_receipt = Path(sys.argv[4])
copied = json.loads(copy_receipt.read_text())
record = json.loads((recovery / "recovery.json").read_text())
package = "docs/work-packages/20261218-native-vegetated-hillslope-001"
package_status = git("status", "--porcelain", "--untracked-files=all", "--", package)
if package_status:
    raise SystemExit(f"Package evidence is not completely committed: {package_status.decode()}")
if git("diff", "--name-only", commit, "--", package):
    raise SystemExit("Package working bytes do not match the evidence commit")
out.mkdir(parents=False, exist_ok=False)
allowed = [".gitattributes", "docs/ROADMAP.md", package]
names = [os.fsdecode(p) for p in git("diff", "--name-only", "-z", record["base"], commit).split(b"\0") if p]
if any(p not in allowed and not p.startswith(package + "/") for p in names):
    raise SystemExit("Commit contains paths outside evidence-only scope")
def verify_file_mode(commit, name, recorded_mode):
    rows = [row for row in git("ls-tree", "-z", commit, "--", name).split(b"\0") if row]
    if len(rows) != 1:
        raise SystemExit(f"Missing or ambiguous committed evidence path: {name}")
    metadata, actual_name = rows[0].split(b"\t", 1)
    mode, kind, _oid = metadata.split()
    expected_mode = b"100755" if recorded_mode & 0o111 else b"100644"
    if actual_name != os.fsencode(name) or kind != b"blob" or mode != expected_mode:
        raise SystemExit(f"Committed evidence mode differs from source inventory: {name}")


for name, expected in copied["files"].items():
    if hashlib.sha256(git("show", f"{commit}:{name}")).hexdigest() != expected["sha256"]:
        raise SystemExit(f"Committed evidence bytes differ from source inventory: {name}")
    verify_file_mode(commit, name, expected["mode"])
copy_relative = str(copy_receipt.resolve().relative_to(Path.cwd().resolve()))
committed_names = {
    os.fsdecode(name) for name in git("ls-tree", "-r", "--name-only", "-z", commit, "--", *allowed).split(b"\0") if name
}
if committed_names != set(copied["files"]) | {copy_relative}:
    raise SystemExit("Committed evidence file set differs from the complete copy inventory")
if git("show", f"{commit}:{copy_relative}") != copy_receipt.read_bytes():
    raise SystemExit("Committed copy receipt differs")
verify_file_mode(commit, copy_relative, 0o644)
patch = (recovery / "implementation.patch").read_bytes()
if hashlib.sha256(patch).hexdigest() != record["patch_sha256"]:
    raise SystemExit("Recovery patch changed")
with tempfile.TemporaryDirectory(prefix="ow-overlay-", dir="/workdir") as scratch:
    env = dict(os.environ, GIT_INDEX_FILE=f"{scratch}/index")
    git("read-tree", record["base"], env=env)
    git("apply", "--cached", "--binary", str(recovery / "implementation.patch"), env=env)
    rows = git("ls-tree", "-r", "-z", commit, "--", *allowed).split(b"\0")
    entries = []
    for row in filter(None, rows):
        metadata, name = row.split(b"\t", 1)
        mode, kind, oid = metadata.split()
        if kind != b"blob":
            raise SystemExit("Non-file evidence entry")
        entries.append(mode + b" " + oid + b"\t" + name + b"\0")
    git("update-index", "-z", "--index-info", env=env, data=b"".join(entries))
    tree = git("write-tree", env=env).decode().strip()
    for name, expected in (record["files"] | record["literal_embedded_inputs"]).items():
        if expected is None:
            if git("ls-tree", tree, "--", name):
                raise SystemExit(f"Deleted implementation path restored by evidence: {name}")
        elif hashlib.sha256(git("show", f"{tree}:{name}")).hexdigest() != expected:
            raise SystemExit(f"Evidence overlay changed build input: {name}")
result = {
    "status": "PASS_EVIDENCE_SCOPE_AND_RECOVERY_OVERLAY",
    "evidence_commit": commit,
    "implementation_base": record["base"],
    "implementation_patch_sha256": record["patch_sha256"],
    "combined_tree": tree,
    "changed_evidence_files": len(names),
    "source_inventory_files_verified_in_commit": len(copied["files"]),
    "package_status_before_verification": "clean, including all nonignored untracked files",
    "qualification": "Recovery verification only; unfinished implementation remains unqualified.",
}
(out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps(result))
