#!/usr/bin/env python3
"""Opt-in lifecycle for reproducible development validation targets (Linux)."""

import argparse
import ctypes
import datetime
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import tomllib

PREFIX = 'openwepp-validation-'
SCHEMA = 'openwepp-disposable-target-v1'


def canonical_dir(path):
    path = path.absolute()
    if path != path.resolve(strict=True) or not path.is_dir():
        raise ValueError(f'expected an existing physical directory: {path}')
    return path


def sync_directory(path):
    fd = os.open(path, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def publish(run, record, phase, **details):
    record.update(phase=phase, updated_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                  **details)
    with tempfile.NamedTemporaryFile(mode='w', dir=run, delete=False) as stream:
        json.dump(record, stream, indent=2)
        stream.write('\n')
        stream.flush()
        os.fsync(stream.fileno())
        temporary = stream.name
    os.replace(temporary, run/'run.json')
    sync_directory(run)


def identity(s):
    return [s.st_dev, s.st_ino, s.st_uid]


def allocation(path):
    """Observed allocated bytes, counting hardlinks within this target once."""
    todo, seen, size = [path], set(), 0
    while todo:
        item = todo.pop()
        try:
            info = item.lstat()
            key = (info.st_dev, info.st_ino)
            if key in seen:
                continue
            seen.add(key)
            size += info.st_blocks * 512
            if stat.S_ISDIR(info.st_mode):
                todo.extend(item.iterdir())
        except FileNotFoundError:
            continue  # Cargo can replace generated files while sampling.
    return size


def become_subreaper():
    # Linux PR_SET_CHILD_SUBREAPER. Detached descendants are adopted by the
    # wrapper when the validation command exits, even after setsid().
    libc = ctypes.CDLL(None, use_errno=True)
    if libc.prctl(36, 1, 0, 0, 0) != 0:
        error = ctypes.get_errno()
        raise OSError(error, os.strerror(error))


def check_users(target, group):
    """Refuse surviving run descendants and visible users of the private tree."""
    for proc in Path('/proc').iterdir():
        if not proc.name.isdecimal() or int(proc.name) == os.getpid():
            continue
        try:
            fields = (proc/'stat').read_text().rsplit(')', 1)[1].split()
            if fields[0] in ('Z', 'X'):
                continue
            if int(fields[2]) == group:
                raise ValueError(f'validation process group still active at PID {proc.name}')
            if int(fields[1]) == os.getpid():
                raise ValueError(f'validation descendant still active at PID {proc.name}')
            uid = next(line.split()[1:5] for line in (proc/'status').read_text().splitlines()
                       if line.startswith('Uid:'))
            if str(os.getuid()) not in uid:
                continue
            for link in (proc/'cwd', proc/'exe', *list((proc/'fd').iterdir())):
                try:
                    aim = os.readlink(link).removesuffix(' (deleted)')
                except (FileNotFoundError, ProcessLookupError, PermissionError):
                    continue
                if aim == str(target) or aim.startswith(str(target) + '/'):
                    raise ValueError(f'target still used by PID {proc.name}: {aim}')
        except (FileNotFoundError, ProcessLookupError, PermissionError):
            continue


def retain(target, run, selected):
    artifacts = []
    for relative in selected:
        candidate = target/relative
        source = candidate.resolve(strict=True)
        if candidate != source or not source.is_file():
            raise ValueError(f'evidence selection must be a regular file: {relative}')
        destination = run/'retained'/relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        with source.open('rb') as original, destination.open('xb') as copy:
            shutil.copyfileobj(original, copy)
            mode = stat.S_IMODE(os.fstat(original.fileno()).st_mode) & 0o777
            os.fchmod(copy.fileno(), mode)
            copy.flush()
            os.fsync(copy.fileno())
            original.seek(0)
            digest = hashlib.file_digest(original, 'sha256').hexdigest()
        with destination.open('rb') as copy:
            if hashlib.file_digest(copy, 'sha256').hexdigest() != digest:
                raise ValueError(f'could not verify retained file: {relative}')
        artifacts.append(dict(path=str(relative), mode=mode, sha256=digest,
                              bytes=destination.stat().st_size))
        for parent in destination.parents:
            sync_directory(parent)
            if parent == run:
                break
    return artifacts


def release(scratch, target, quarantine, record):
    if not shutil.rmtree.avoids_symlink_attacks:
        raise ValueError('fd-based tree removal is unavailable')
    fd = os.open(scratch, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        if identity(os.fstat(fd)) != record['scratch_identity']:
            raise ValueError('scratch root identity changed')
        s = os.stat(target.name, dir_fd=fd, follow_symlinks=False)
        if identity(s) != record['target_identity'] or not stat.S_ISDIR(s.st_mode):
            raise ValueError('target identity changed')
        qfd = os.open(quarantine.name, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=fd)
        try:
            if identity(os.fstat(qfd)) != record['quarantine_identity']:
                raise ValueError('quarantine identity changed')
            check_mounts(target)
            # Move by name once, then authorize deletion against the object
            # that actually arrived in an otherwise empty, private directory.
            os.rename(target.name, 'target', src_dir_fd=fd, dst_dir_fd=qfd)
            os.fsync(fd)
            os.fsync(qfd)
            moved = os.stat('target', dir_fd=qfd, follow_symlinks=False)
            if identity(moved) != record['target_identity'] or not stat.S_ISDIR(moved.st_mode):
                raise ValueError(f'target changed during move, preserved in {quarantine}')
            check_mounts(quarantine/'target')
            shutil.rmtree('target', dir_fd=qfd)
            os.fsync(qfd)
        finally:
            os.close(qfd)
        os.rmdir(quarantine.name, dir_fd=fd)
        os.fsync(fd)
    finally:
        os.close(fd)


def check_mounts(path):
    for line in Path('/proc/self/mountinfo').read_text().splitlines():
        mount = re.sub(r'\\([0-7]{3})', lambda m: chr(int(m[1], 8)), line.split()[4])
        if Path(mount).is_relative_to(path):
            raise ValueError(f'mount inside disposable target: {mount}')


def nextest_config(source, target, run):
    """Change only Nextest's report store, which is separate from Cargo's target."""
    text = source.read_text()
    original = tomllib.loads(text)
    store = re.search(r'(?m)^\[store\][ \t]*(?:#.*)?\n([^\[]*)', text)
    if not store:
        raise ValueError('expected an explicit [store] section in Nextest config')
    directory = json.dumps(str(target/'nextest'), ensure_ascii=False)
    body, count = re.subn(r'(?m)^dir[ \t]*=.*$', f'dir = {directory}', store[1])
    if count != 1:
        raise ValueError('expected one store.dir assignment in Nextest config')
    updated = text[:store.start(1)] + body + text[store.end(1):]
    original['store']['dir'] = str(target/'nextest')
    if tomllib.loads(updated) != original:
        raise ValueError('Nextest config changed outside store.dir')
    path = run/'nextest.toml'
    with path.open('x') as f:
        f.write(updated)
        f.flush()
        os.fsync(f.fileno())
    return path


def run_validation(a):
    registry = canonical_dir(a.registry)
    scratch = canonical_dir(a.scratch)
    temp_root = Path('/tmp').resolve()
    if registry.is_relative_to(temp_root) or registry.is_relative_to(scratch):
        raise ValueError('evidence registry must be durable and outside the scratch root')
    if os.geteuid() == 0:
        raise ValueError('run as the ordinary development user')
    if not a.command or a.command[0] != '--' or len(a.command) < 2:
        raise ValueError('pass the validation command after --')
    command = a.command[1:]
    nextest = Path(command[0]).name == 'cargo' and command[1:3] == ['nextest', 'run']
    if nextest != bool(a.nextest_config):
        raise ValueError('direct cargo nextest run requires --nextest-config, for other commands omit it')
    if nextest and any(v == '--config-file' or v.startswith('--config-file=') for v in command[3:]):
        raise ValueError('the pilot supplies the isolated Nextest config')
    if a.minimum_free < 0:
        raise ValueError('minimum free bytes must be nonnegative')
    selected = [Path(name) for name in a.retain]
    if any(p.is_absolute() or '..' in p.parts or not p.parts for p in selected):
        raise ValueError('retained paths must be relative to the target')
    if len(set(selected)) != len(selected):
        raise ValueError('duplicate retained path')
    fs = os.statvfs(scratch)
    before = fs.f_bavail * fs.f_frsize
    if before < a.minimum_free:
        raise ValueError(f'scratch capacity {before} below required {a.minimum_free} bytes')
    become_subreaper()

    run = Path(tempfile.mkdtemp(prefix='run-', dir=registry))
    sync_directory(registry)
    record = dict(schema=SCHEMA, cwd=os.getcwd(), command=a.command[1:], retained=a.retain,
                  scratch=str(scratch), scratch_identity=identity(scratch.stat()),
                  scratch_free_before_bytes=before)
    publish(run, record, 'allocating')
    target = Path(tempfile.mkdtemp(prefix=PREFIX, dir=scratch))
    sync_directory(scratch)
    routine_tmp = None
    if a.routine:
        routine_tmp = Path(tempfile.mkdtemp(prefix='.openwepp-nextest-', dir=target))
        sync_directory(target)
        record.update(routine_tmp=str(routine_tmp))
    record.update(target=str(target), target_identity=identity(target.lstat()),
                  observed_peak_allocated_bytes=allocation(target), sample_seconds=2)
    publish(run, record, 'running')
    print(run, flush=True)

    with (run/'lease.lock').open('xb') as lease, (run/'stdout.log').open('xb') as stdout, \
         (run/'stderr.log').open('xb') as stderr:
        fcntl.flock(lease, fcntl.LOCK_EX)
        sync_directory(run)
        env = os.environ.copy()
        env['CARGO_TARGET_DIR'] = str(target)
        if routine_tmp is not None:
            env['TMPDIR'] = str(routine_tmp)
        try:
            if nextest:
                config = nextest_config(a.nextest_config, target, run)
                record['executed_command'] = [*command[:3], '--config-file', str(config), *command[3:]]
                publish(run, record, 'running')
            child = subprocess.Popen(record.get('executed_command', command), stdout=stdout, stderr=stderr, env=env,
                                     start_new_session=True, pass_fds=(lease.fileno(),))
            publish(run, record, 'running', child_group=child.pid)
            while True:
                try:
                    result = child.wait(timeout=record['sample_seconds'])
                    break
                except subprocess.TimeoutExpired:
                    peak = max(record['observed_peak_allocated_bytes'], allocation(target))
                    record['observed_peak_allocated_bytes'] = peak
            for stream in (stdout, stderr):
                stream.flush()
                os.fsync(stream.fileno())
            peak = max(record['observed_peak_allocated_bytes'], allocation(target))
            publish(run, record, 'exited', exit_code=result, observed_peak_allocated_bytes=peak)
            if result < 0:
                raise ValueError('command was terminated by a signal')
            check_users(target, child.pid)
            artifacts = retain(target, run, selected)
            quarantine = Path(tempfile.mkdtemp(prefix=PREFIX+'release-', dir=scratch))
            sync_directory(scratch)
            publish(run, record, 'releasing', retained_files=artifacts, quarantine=str(quarantine),
                    quarantine_identity=identity(quarantine.lstat()))
            release(scratch, target, quarantine, record)
            publish(run, record, 'released')
            return result
        except (OSError, ValueError, KeyboardInterrupt) as e:
            publish(run, record, 'held', reason=str(e))
            print(f'{run}: target lifecycle held: {e}', file=sys.stderr)
            return 125


def report(registry):
    for run in sorted(canonical_dir(registry).glob('run-*')):
        if not run.is_dir() or run.is_symlink():
            continue
        try:
            with (run/'run.json').open() as handle:
                row = json.load(handle)
        except (OSError, ValueError) as e:
            print(json.dumps({'run': str(run), 'phase': 'unreadable', 'reason': str(e)}))
            continue
        if row.get('schema') == SCHEMA:
            lease = 'unavailable'
            try:
                fd = os.open(run/'lease.lock', os.O_RDONLY | os.O_NOFOLLOW)
                try:
                    fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    lease = 'idle'
                except BlockingIOError:
                    lease = 'active'
                finally:
                    os.close(fd)
            except FileNotFoundError:
                pass
            print(json.dumps(dict(row, run=str(run), lease=lease)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    actions = parser.add_subparsers(dest='action', required=True)
    run = actions.add_parser('run')
    run.add_argument('--registry', type=Path, required=True)
    run.add_argument('--scratch', type=Path, default=Path('/tmp'))
    run.add_argument('--minimum-free', type=int, default=0, metavar='BYTES')
    run.add_argument('--retain', action='append', default=[], metavar='TARGET_RELATIVE_FILE')
    run.add_argument('--nextest-config', type=Path, metavar='TOML')
    run.add_argument('--routine', action='store_true',
                     help='mark this disposable run as routine development work')
    run.add_argument('command', nargs=argparse.REMAINDER)
    actions.add_parser('report').add_argument('--registry', type=Path, required=True)
    a = parser.parse_args()
    try:
        if a.action == 'report':
            report(a.registry)
            return 0
        return run_validation(a)
    except (OSError, ValueError) as exc:
        print(f'validation-target: {exc}', file=sys.stderr)
        return 125


if __name__ == '__main__':
    sys.exit(main())
