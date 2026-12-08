#!/usr/bin/env python3
"""Validate package input inventory hashes from repository root."""
import hashlib
import json
import pathlib
import sys

root = pathlib.Path.cwd()
inventory = root / "docs/work-packages/20261208-native-owners-release-feasibility-001/artifacts/input-inventory.json"
data = json.loads(inventory.read_text())
bad = []
for entry in data["entries"]:
    base = root / entry["path"]
    for name, expected in entry["files_sha256"].items():
        path = root / name if name.startswith("tests/") else base / name
        for prefix, external_base in entry.get("external_file_bases", {}).items():
            if name.startswith(prefix):
                path = root / external_base / name.removeprefix(prefix)
                break
        actual = hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else "MISSING"
        if actual != expected:
            bad.append(f"{entry['id']} {path.relative_to(root) if path.exists() else path}: {actual}")
if bad:
    print("FAIL\n" + "\n".join(bad)); sys.exit(1)
print("PASS")
