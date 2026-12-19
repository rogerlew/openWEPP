"""Capture and verify an unfinished implementation without activating it in Git."""

import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def git(*args, env=None):
    return subprocess.check_output(["git", *args], env=env)


out = Path(sys.argv[1]).resolve()
out.mkdir(parents=False, exist_ok=False)
package = "docs/work-packages/20261218-native-vegetated-hillslope-001"
package_build_inputs = [
    f"{package}/inputs", f"{package}/artifacts/native-material-golden.json",
    f"{package}/runs/native-full-v5-r1/limited/native-days/2026121801/lane-000/day-1.json",
]
build_input_roots = [
    "src", "crates", "tests", "tools", ".cargo", "build.rs",
    "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", *package_build_inputs,
]
untracked = git("ls-files", "--others", "--exclude-standard", "--", *build_input_roots)
if untracked:
    raise SystemExit(f"Uncaptured build inputs: {untracked.decode()}")
base = git("rev-parse", "HEAD").decode().strip()
# Capture every actual tracked change outside the explicit evidence publication
# scope. This includes root source/build/tool changes without a fixed allowlist.
all_changed = [os.fsdecode(p) for p in git("diff", "--name-only", "-z", base).split(b"\0") if p]
publication_only = {".gitattributes", "docs/ROADMAP.md"}
paths = sorted({
    p for p in all_changed
    if p not in publication_only and not p.startswith(package + "/")
} | {
    p for p in all_changed
    if any(p == root or p.startswith(root + "/") for root in package_build_inputs)
})
if not paths:
    raise SystemExit("No implementation changes to capture")
# Verify literal Rust compile-time inputs even when Git ignore rules hide them.
# Resolve literal dependencies and the established manifest-directory concat
# form. Check complete invocations, including multiline argument changes.
embedded_inputs = {}
for name in paths:
    path = Path(name)
    if path.suffix != ".rs" or not path.is_file():
        continue
    source = path.read_text()
    for invocation in re.finditer(r'\binclude(?:_(?:bytes|str))?!\s*\(', source):
        match = re.match(r'\s*"([^"\\]+)"\s*,?\s*\)', source[invocation.end():])
        if match is not None:
            embedded = (path.parent / match.group(1)).resolve()
        else:
            manifest_match = re.match(r'\s*concat!\(\s*env!\(\s*"CARGO_MANIFEST_DIR"\s*\)\s*,\s*"([^"\\]+)"\s*,?\s*\)\s*\)', source[invocation.end():])
            if manifest_match is None:
                raise SystemExit(f"Unresolved embedded input requires explicit review: {name}:{invocation.start()}")
            crate_dir = next((parent for parent in path.resolve().parents if (parent / "Cargo.toml").is_file()), None)
            if crate_dir is None:
                raise SystemExit(f"No manifest directory: {name}")
            embedded = Path(str(crate_dir) + manifest_match.group(1)).resolve()
        relative = str(embedded.relative_to(Path.cwd().resolve()))
        git("ls-files", "--error-unmatch", "--", relative)
        embedded_inputs[relative] = hashlib.sha256(embedded.read_bytes()).hexdigest()
ignored = git("ls-files", "--others", "--ignored", "--exclude-standard", "-z", "--", "src", "crates", "tests", "tools", ".cargo")
ignored_sources = [os.fsdecode(p) for p in ignored.split(b"\0") if p and Path(os.fsdecode(p)).suffix in {".rs", ".toml", ".c", ".h"}]
if ignored_sources:
    raise SystemExit(f"Ignored build sources require explicit custody review: {ignored_sources}")
patch = git("diff", "--binary", base, "--", *paths)
(out / "implementation.patch").write_bytes(patch)
changed = git("diff", "--name-only", "-z", base, "--", *paths).split(b"\0")
inventory = {}
for raw in filter(None, changed):
    name = os.fsdecode(raw)
    path = Path(name)
    inventory[name] = hashlib.sha256(path.read_bytes()).hexdigest() if path.exists() else None
with tempfile.TemporaryDirectory(prefix="ow-recovery-", dir="/workdir") as scratch:
    env = dict(os.environ, GIT_INDEX_FILE=f"{scratch}/index")
    git("read-tree", base, env=env)
    git("apply", "--cached", "--binary", str(out / "implementation.patch"), env=env)
    tree = git("write-tree", env=env).decode().strip()
    for name, expected in (inventory | embedded_inputs).items():
        if expected is not None:
            actual = hashlib.sha256(git("show", f"{tree}:{name}")).hexdigest()
            if actual != expected:
                raise SystemExit(f"Recovery mismatch: {name}")
    rebuilt = git("diff", "--cached", "--binary", base, "--", *paths, env=env)
    if rebuilt != patch:
        raise SystemExit("Recovered patch differs")
if git("diff", "--binary", base, "--", *paths) != patch:
    raise SystemExit("Source changed during recovery capture")
record = {
    "status": "RECOVERABLE_UNQUALIFIED_IMPLEMENTATION",
    "base": base,
    "patch_sha256": hashlib.sha256(patch).hexdigest(),
    "reconstructed_tree": tree,
    "verification": "Applied patch to an isolated index; compared every changed file SHA-256 and exact patch bytes.",
    "paths": paths,
    "files": inventory,
    "literal_embedded_inputs": embedded_inputs,
    "resume": "Use a detached checkout at the recorded base, apply implementation.patch, then copy the package evidence subtree from the evidence-only commit. Do not apply this overlapping patch directly to the evidence-only commit. The isolated-index verification proves the base-plus-patch route.",
    "qualification": "This recovery check is not compilation, scientific acceptance, or functional validation.",
}
(out / "recovery.json").write_text(json.dumps(record, indent=2) + "\n")
print(json.dumps({"base": base, "patch_sha256": record["patch_sha256"], "files": len(inventory)}))
