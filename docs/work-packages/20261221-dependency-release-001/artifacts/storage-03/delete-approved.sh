#!/usr/bin/env bash
# Review-gated manifest-bound release. Default mode never mutates anything.
set -euo pipefail

storage_dir=$(cd -- "$(dirname -- "$0")" && pwd -P)
manifest=${1:?usage: delete-approved.sh MANIFEST JOURNAL --execute-after-independent-approval}
journal=${2:?usage: delete-approved.sh MANIFEST JOURNAL --execute-after-independent-approval}
mode=${3:-}
root_a=/tmp/owc.zYs3sr
root_b=/tmp/owc.NZ5EbA

if [[ "$mode" != --execute-after-independent-approval ]]; then
  echo "NO DELETION: pass --execute-after-independent-approval only after independent approval."
  exit 0
fi
[[ ! -e "$journal" ]] || { echo "refusing existing journal: $journal" >&2; exit 1; }
mkdir -p "$storage_dir/locks"
# No existing owner lock applies to these completed, isolated runtime-copy roots:
# their lock inventory is empty. q03's Cargo target and host-heavy lock govern a
# distinct target/root, so taking either would not protect this mutation.
exec 8>"$storage_dir/locks/old-q01-q02-cleanup.lock"
flock -n 8 || { echo "cleanup lock in use; no deletion" >&2; exit 75; }

python3 - "$manifest" "$journal" "$root_a" "$root_b" <<'PY'
import hashlib, json, os, pathlib, stat, sys

manifest_path, journal_path, *root_args = map(pathlib.Path, sys.argv[1:])
roots = [path.absolute() for path in root_args]
data = json.loads(manifest_path.read_text(encoding="utf-8"))
if data["roots"] != [str(root) for root in roots] or journal_path.exists():
    raise SystemExit("manifest root mismatch or journal exists")

def identity(path):
    value = os.lstat(path)
    return (value.st_dev, value.st_ino, value.st_uid, value.st_gid,
            stat.S_IMODE(value.st_mode), value.st_nlink, value.st_size,
            value.st_blocks * 512, value.st_mtime_ns)

def expected(row):
    return (row["device"], row["inode"], row["uid"], row["gid"], row["mode"],
            row["nlink"], row["size"], row["allocated"], row["mtime_ns"])

def ancestors_safe(root, path):
    if path != root and root not in path.parents:
        raise SystemExit(f"path escaped root: {path}")
    current = root
    if stat.S_ISLNK(os.lstat(current).st_mode):
        raise SystemExit(f"symlink root: {root}")
    for item in path.relative_to(root).parts[:-1]:
        current /= item
        if stat.S_ISLNK(os.lstat(current).st_mode):
            raise SystemExit(f"symlink ancestor: {current}")

def active_users(root):
    hits = []
    root_text = str(root)
    for proc in pathlib.Path("/proc").iterdir():
        if not proc.name.isdigit():
            continue
        for field in ("cwd", "exe"):
            try: target = os.readlink(proc / field)
            except OSError: continue
            if target == root_text or target.startswith(root_text + "/"):
                hits.append((proc.name, field, target))
        try: fds = list((proc / "fd").iterdir())
        except OSError: continue
        for fd in fds:
            try: target = os.readlink(fd)
            except OSError: continue
            if target == root_text or target.startswith(root_text + "/"):
                hits.append((proc.name, f"fd/{fd.name}", target))
    return hits

def verify_protected(rows, selected):
    for row in rows:
        path = pathlib.Path(row["path"])
        if str(path) in selected or not path.exists() and not path.is_symlink():
            raise SystemExit(f"protected path overlap/missing: {path}")
        value = os.lstat(path)
        observed = {"device": value.st_dev, "inode": value.st_ino, "uid": value.st_uid,
                    "gid": value.st_gid, "mode": stat.S_IMODE(value.st_mode),
                    "type": "regular" if stat.S_ISREG(value.st_mode) else "directory" if stat.S_ISDIR(value.st_mode) else "symlink" if stat.S_ISLNK(value.st_mode) else "other",
                    "nlink": value.st_nlink, "size": value.st_size,
                    "allocated": value.st_blocks * 512, "mtime_ns": value.st_mtime_ns}
        if observed != {key: row[key] for key in observed}:
            raise SystemExit(f"protected identity drift: {path}")

def write_inventory(path, rows):
    payload = json.dumps(rows, indent=2, sort_keys=True).encode() + b"\n"
    with path.open("xb") as stream:
        stream.write(payload); stream.flush(); os.fsync(stream.fileno())
    return hashlib.sha256(payload).hexdigest()

for root in roots:
    info = os.lstat(root)
    if not stat.S_ISDIR(info.st_mode) or stat.S_ISLNK(info.st_mode) or active_users(root):
        raise SystemExit(f"root invalid or in active use: {root}")
selected = {row["path"] for row in data["selection_rows"]}
verify_protected(data["protected_rows"], selected)
before_inventory = journal_path.with_name(journal_path.name + ".protected-before.json")
after_inventory = journal_path.with_name(journal_path.name + ".protected-after.json")
if before_inventory.exists() or after_inventory.exists():
    raise SystemExit("protected inventory output already exists")
before_hash = write_inventory(before_inventory, data["protected_rows"])
free_before = os.statvfs(roots[0]).f_bavail * os.statvfs(roots[0]).f_frsize

with journal_path.open("x", encoding="utf-8") as journal:
    def record(event):
        journal.write(json.dumps(event, sort_keys=True) + "\n")
        journal.flush(); os.fsync(journal.fileno())
    record({"event": "start", "manifest": str(manifest_path), "free_bytes_before": free_before})
    for row in data["selection_rows"]:
        path = pathlib.Path(row["path"])
        root = next(root for root in roots if path == root or root in path.parents)
        ancestors_safe(root, path)
        value = os.lstat(path)
        if (path.name != "native-test-binary" or not stat.S_ISREG(value.st_mode)
                or stat.S_ISLNK(value.st_mode) or value.st_nlink != 1
                or identity(path) != expected(row) or active_users(root)):
            raise SystemExit(f"selection changed or active before mutation: {path}")
        record({"event": "verified", "path": str(path), "identity": expected(row)})
        os.unlink(path)
        directory_fd = os.open(path.parent, os.O_RDONLY)
        try: os.fsync(directory_fd)
        finally: os.close(directory_fd)
        record({"event": "deleted", "path": str(path)})
    verify_protected(data["protected_rows"], selected)
    after_hash = write_inventory(after_inventory, data["protected_rows"])
    if before_hash != after_hash:
        raise SystemExit("protected inventory mismatch")
    free_after = os.statvfs(roots[0]).f_bavail * os.statvfs(roots[0]).f_frsize
    record({"event": "complete", "free_bytes_after": free_after,
            "protected_before_sha256": before_hash, "protected_after_sha256": after_hash})
directory_fd = os.open(journal_path.parent, os.O_RDONLY)
try: os.fsync(directory_fd)
finally: os.close(directory_fd)
PY
