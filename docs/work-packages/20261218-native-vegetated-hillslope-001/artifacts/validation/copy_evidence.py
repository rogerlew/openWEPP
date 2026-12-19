"""Copy the explicit evidence scope to an isolated checkout, with byte checks."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys


source = Path.cwd().resolve()
destination = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2])
package = "docs/work-packages/20261218-native-vegetated-hillslope-001"
if out.is_absolute() or ".." in out.parts or not str(out).startswith(package + "/"):
    raise SystemExit("Receipt directory must be relative and inside the package")
if destination == source:
    raise SystemExit("Publication requires a separate checkout")
out.mkdir(parents=False, exist_ok=False)
allowed = [".gitattributes", "docs/ROADMAP.md", package]


def candidates(root=source):
    raw = subprocess.check_output(["git", "-C", str(root), "ls-files", "--cached", "--others", "--exclude-standard", "-z", "--", *allowed])
    return sorted({os.fsdecode(name) for name in raw.split(b"\0") if name})


names = candidates()
inventory = {}
for name in names:
    path = source / name
    if path.is_symlink() or not path.is_file():
        raise SystemExit(f"Evidence is not a regular file: {name}")
    inventory[name] = {"sha256": hashlib.sha256(path.read_bytes()).hexdigest(), "mode": stat.S_IMODE(path.stat().st_mode)}
for name in names:
    target = destination / name
    if target.is_symlink():
        raise SystemExit(f"Destination is a symlink: {name}")
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source / name, target)
if candidates() != names:
    raise SystemExit("Evidence file set changed during copy")
if candidates(destination) != names:
    raise SystemExit("Publication evidence contains missing or extra files")
for name, expected in inventory.items():
    for root in [source, destination]:
        path = root / name
        actual = {"sha256": hashlib.sha256(path.read_bytes()).hexdigest(), "mode": stat.S_IMODE(path.stat().st_mode)}
        if actual != expected:
            raise SystemExit(f"Evidence changed or copy differs: {root / name}")
record = {
    "status": "PASS_COMPLETE_EVIDENCE_COPY",
    "source": str(source), "destination": str(destination),
    "allowed": allowed, "files": inventory,
    "receipt_note": "This result is written and copied after inventory verification; it is not self-hashed.",
}
result = out / "result.json"
result.write_text(json.dumps(record, indent=2) + "\n")
target = destination / result
target.parent.mkdir(parents=True, exist_ok=True)
shutil.copy2(result, target)
if candidates(source) != sorted([*names, str(result)]) or candidates(destination) != sorted([*names, str(result)]):
    raise SystemExit("Post-receipt evidence file sets differ")
if result.read_bytes() != target.read_bytes():
    raise SystemExit("Copy receipt bytes differ")
print(json.dumps({"status": record["status"], "files": len(inventory)}))
