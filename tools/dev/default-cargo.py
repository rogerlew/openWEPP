#!/usr/bin/env python3
"""Storage policy for direct routine Cargo commands sent to tools/dev/develop."""

import fcntl
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile

DEV = Path(__file__).resolve().parent
GIB = 1024**3
POOL_BYTES = 8 * GIB
FREE_RESERVE = 2 * GIB
INITIAL_GROWTH = GIB
BUILD_BYTES = 6 * GIB
OUTPUT_OVERRIDES = {
    "--target-dir", "--manifest-path", "--config", "--config-file", "--artifact-dir", "--out-dir",
}


def run_cached(cache, command):
    pool = cache / "managed-routine-v2"
    lock = cache / "locks" / "managed-routine-init-v2.lock"
    helper = [sys.executable, str(DEV / "development-cache.py")]
    with os.fdopen(os.open(lock, os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW, 0o600), "r+") as lease:
        meta = os.fstat(lease.fileno())
        if not stat.S_ISREG(meta.st_mode) or meta.st_uid != os.geteuid() or meta.st_nlink != 1:
            raise ValueError("invalid managed-pool initialization lock")
        fcntl.flock(lease, fcntl.LOCK_EX)
        if not os.path.samestat(meta, lock.lstat()):
            raise ValueError("managed-pool initialization lock was replaced")
        if not os.path.lexists(pool):
            subprocess.run([*helper, "init", "--pool", str(pool), "--budget-bytes", str(POOL_BYTES),
                            "--reserve-bytes", str(FREE_RESERVE)], check=True)
    checkout = subprocess.check_output(["git", "rev-parse", "--show-toplevel"]).strip()
    key = hashlib.sha256(checkout).hexdigest()
    growth = int(os.environ.get("OPENWEPP_DEVELOP_GROWTH_BYTES", INITIAL_GROWTH))
    expected = BUILD_BYTES if command[1] == "build" else 0
    return subprocess.call([*helper, "run", "--pool", str(pool), "--key", key,
                            "--growth-bytes", str(growth), "--expected-target-bytes", str(expected),
                            "--", *command])


def run_nextest(cache, command):
    # Preserve held validation records for interrupted or ambiguous runs.
    registry = Path(tempfile.mkdtemp(prefix="routine-nextest-", dir=cache))
    finished = False
    try:
        checkout = Path(os.environ["OPENWEPP_REPO_ROOT"])
        result = subprocess.call([
            sys.executable, str(DEV / "validation-target.py"), "run",
            "--registry", str(registry), "--minimum-free", str(FREE_RESERVE),
            "--routine",
            "--nextest-config", str(checkout / ".config/nextest.toml"), "--", *command,
        ], stdout=subprocess.DEVNULL)
        runs = list(registry.iterdir())
        if len(runs) != 1:
            raise RuntimeError("routine Nextest did not publish its run record")
        run = runs[0]
        record = json.loads((run / "run.json").read_text())
        for name, output in (("stdout.log", sys.stdout), ("stderr.log", sys.stderr)):
            path = run / name
            if path.is_file():
                with path.open("rb") as stream:
                    shutil.copyfileobj(stream, output.buffer)
                output.flush()
        finished = record["phase"] == "released"
        return result
    finally:
        if finished or not any(registry.iterdir()):
            shutil.rmtree(registry)
        else:
            print(f"Routine Nextest lifecycle evidence: {registry}", file=sys.stderr)


def main():
    cache = Path(os.environ["OPENWEPP_CACHE_ROOT"])
    command = sys.argv[1:]
    nextest = command[:3] == ["cargo", "nextest", "run"]
    options = {value.split("=", 1)[0] for value in command[2:]}
    shell_default = str(cache / "targets" / os.environ["OPENWEPP_TASK_ID"])
    target_override = os.environ.get("CARGO_TARGET_DIR") not in (None, "", shell_default)
    if (target_override or options & OUTPUT_OVERRIDES
            or (nextest and options & {"--profile", "--release", "--workspace"})
            or (not nextest and command[1:2] not in (["check"], ["clippy"], ["build"]))):
        os.execvp(command[0], command)
    if os.geteuid() == 0:
        raise ValueError("run routine Cargo commands as the development user")
    if cache.resolve(strict=True) != cache:
        raise ValueError("routine Cargo requires the physical cache root")
    if nextest:
        return run_nextest(cache, command)
    return run_cached(cache, command)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, RuntimeError, subprocess.CalledProcessError) as error:
        print(f"default-cargo: {error}", file=sys.stderr)
        sys.exit(125)
