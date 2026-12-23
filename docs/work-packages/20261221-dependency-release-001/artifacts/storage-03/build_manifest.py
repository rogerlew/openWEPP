#!/usr/bin/env python3
"""Build a fresh, metadata-only selection manifest for the approved roots."""
import json
import os
import pathlib
import stat
import sys


def lstat_record(path):
    value = os.lstat(path)
    return {
        "path": str(path), "device": value.st_dev, "inode": value.st_ino,
        "uid": value.st_uid, "gid": value.st_gid, "mode": stat.S_IMODE(value.st_mode),
        "type": "regular" if stat.S_ISREG(value.st_mode) else "directory" if stat.S_ISDIR(value.st_mode) else "symlink" if stat.S_ISLNK(value.st_mode) else "other",
        "nlink": value.st_nlink, "size": value.st_size,
        "allocated": value.st_blocks * 512, "mtime_ns": value.st_mtime_ns,
    }


def reject_symlink_ancestors(root, path):
    relative = path.relative_to(root)
    current = root
    if stat.S_ISLNK(os.lstat(current).st_mode):
        raise SystemExit(f"symlink root: {root}")
    for part in relative.parts[:-1]:
        current /= part
        if stat.S_ISLNK(os.lstat(current).st_mode):
            raise SystemExit(f"symlink ancestor: {current}")


if len(sys.argv) != 4:
    raise SystemExit("usage: build_manifest.py ROOT_A ROOT_B OUTPUT")
roots = [pathlib.Path(arg).absolute() for arg in sys.argv[1:3]]
out = pathlib.Path(sys.argv[3]).absolute()
selection = []
protected = []
for root in roots:
    info = os.lstat(root)
    if stat.S_ISLNK(info.st_mode) or not stat.S_ISDIR(info.st_mode):
        raise SystemExit(f"reject non-directory or symlink root: {root}")
    root_device = info.st_dev
    for current, directories, names in os.walk(root, topdown=True, followlinks=False):
        current_path = pathlib.Path(current)
        reject_symlink_ancestors(root, current_path / "placeholder")
        retained_directories = []
        for directory in directories:
            directory_path = current_path / directory
            value = os.lstat(directory_path)
            if stat.S_ISLNK(value.st_mode):
                # Keep a non-traversed symlink in the protected inventory.
                protected.append(lstat_record(directory_path))
                continue
            if value.st_dev != root_device:
                raise SystemExit(f"cross-device directory: {directory_path}")
            retained_directories.append(directory)
        directories[:] = retained_directories
        for name in names:
            path = current_path / name
            reject_symlink_ancestors(root, path)
            value = os.lstat(path)
            if value.st_dev != root_device:
                raise SystemExit(f"cross-device file: {path}")
            record = lstat_record(path)
            if name == "native-test-binary" and stat.S_ISREG(value.st_mode) and value.st_nlink == 1:
                selection.append(record)
            else:
                protected.append(record)
selection.sort(key=lambda row: row["path"])
protected.sort(key=lambda row: row["path"])
payload = {
    "roots": [str(root) for root in roots],
    "selection": "regular single-link basename native-test-binary only; metadata-only manifest",
    "selection_rows": selection, "selection_count": len(selection),
    "selection_size": sum(row["size"] for row in selection),
    "selection_allocated": sum(row["allocated"] for row in selection),
    "protected_rows": protected, "protected_count": len(protected),
}
with out.open("x", encoding="utf-8") as stream:
    json.dump(payload, stream, indent=2, sort_keys=True)
    stream.write("\n")
    stream.flush()
    os.fsync(stream.fileno())
directory_fd = os.open(out.parent, os.O_RDONLY)
try:
    os.fsync(directory_fd)
finally:
    os.close(directory_fd)
