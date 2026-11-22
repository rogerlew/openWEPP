#!/usr/bin/env python3
"""Opt-in budget for newly allocated, regenerable Cargo development targets."""

import argparse
from contextlib import contextmanager
import fcntl
import importlib.util
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('validation_target', Path(__file__).with_name('validation-target.py'))
storage = importlib.util.module_from_spec(spec)
spec.loader.exec_module(storage)

SCHEMA = 'openwepp-development-cache-v1'
STATE = 'pool.json'
LEASE = 'pool.lock'


def save(pool, state):
    with tempfile.NamedTemporaryFile(mode='w', dir=pool, delete=False) as f:
        json.dump(state, f, indent=2)
        f.write('\n')
        f.flush()
        os.fsync(f.fileno())
        path = f.name
    os.replace(path, pool/STATE)
    storage.sync_directory(pool)


def available(pool):
    fs = os.statvfs(pool)
    return fs.f_bavail * fs.f_frsize


def initialize(a):
    pool = a.pool.absolute()
    storage.canonical_dir(pool.parent)
    if a.budget_bytes <= 0 or a.reserve_bytes < 0:
        raise ValueError('budget must be positive and reserve must be nonnegative')
    pool.mkdir(mode=0o700)  # Existing directories cannot be registered.
    with (pool/LEASE).open('xb') as f:
        os.fsync(f.fileno())
    save(pool, dict(schema=SCHEMA, identity=storage.identity(pool.stat()),
                    budget_bytes=a.budget_bytes, reserve_bytes=a.reserve_bytes, entries={}))
    storage.sync_directory(pool.parent)


@contextmanager
def locked_pool(path):
    pool = storage.canonical_dir(path)
    owner = pool.stat()
    if owner.st_uid != os.geteuid() or stat.S_IMODE(owner.st_mode) != 0o700:
        raise ValueError('managed pool must be user-owned with mode 0700')
    fd = os.open(pool/LEASE, os.O_RDWR | os.O_NOFOLLOW)
    try:
        lease = os.fstat(fd)
        if (not stat.S_ISREG(lease.st_mode) or lease.st_nlink != 1
                or lease.st_uid != os.geteuid()):
            raise ValueError('invalid pool lease')
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if not os.path.samestat(lease, (pool/LEASE).lstat()):
            raise ValueError('pool lease changed')
        sf = os.open(pool/STATE, os.O_RDONLY | os.O_NOFOLLOW)
        with os.fdopen(sf) as state_file:
            if not stat.S_ISREG(os.fstat(state_file.fileno()).st_mode):
                raise ValueError('invalid pool state file')
            state = json.load(state_file)
        if state['schema'] != SCHEMA or state['identity'] != storage.identity(pool.stat()):
            raise ValueError('pool identity or schema changed')
        yield pool, state, fd
    finally:
        os.close(fd)


def target_path(pool, state, entry):
    name = entry['target']
    if not isinstance(name, str) or Path(name).name != name or not name.startswith('cache-'):
        raise ValueError('invalid registered target name')
    target = pool/name
    info = target.lstat()
    if (not stat.S_ISDIR(info.st_mode) or storage.identity(info) != entry['identity']
            or info.st_dev != state['identity'][0] or info.st_uid != os.geteuid()
            or stat.S_IMODE(info.st_mode) != 0o700):
        raise ValueError(f'registered target identity or mode changed: {target}')
    storage.check_mounts(target)
    return target


def snapshot(pool, state):
    entries = state['entries']
    known = {STATE, LEASE}
    sizes = {}
    for key, entry in entries.items():
        if entry['phase'] != 'ready':
            raise ValueError(f'cache {key} is {entry["phase"]}; review the pool state before reuse')
        target = target_path(pool, state, entry)
        if target.name in known:
            raise ValueError('duplicate target in pool')
        known.add(target.name)
        sizes[key] = storage.allocation(target)
    unknown = {p.name for p in pool.iterdir()} - known
    if unknown:
        raise ValueError(f'unregistered pool objects: {", ".join(sorted(unknown))}')
    return sizes


def evict(pool, state, key):
    entry = state['entries'][key]
    if entry['phase'] != 'ready':
        raise ValueError(f'cache {key} is unavailable for eviction')
    target = target_path(pool, state, entry)
    storage.check_users(target, -1)
    quarantine = Path(tempfile.mkdtemp(prefix='release-', dir=pool))
    storage.sync_directory(pool)
    entry.update(phase='releasing', quarantine=quarantine.name,
                 quarantine_identity=storage.identity(quarantine.lstat()))
    save(pool, state)
    storage.release(pool, target, quarantine, dict(
        scratch_identity=state['identity'], target_identity=entry['identity'],
        quarantine_identity=entry['quarantine_identity']))
    del state['entries'][key]
    save(pool, state)
    print(f'development-cache: evicted {key}', file=sys.stderr)


def fit(pool, state, growth, keep):
    while True:
        sizes = snapshot(pool, state)
        free = available(pool)
        total = sum(sizes.values())
        if total + growth <= state['budget_bytes'] and free - growth >= state['reserve_bytes']:
            return sizes
        order = sorted((state['entries'][k]['used_ns'], k) for k in sizes if k != keep)
        reclaimable = sum(sizes[k] for _, k in order)
        if (not order or total-reclaimable+growth > state['budget_bytes']
                or free+reclaimable-growth < state['reserve_bytes']):
            raise ValueError('managed budget or filesystem reserve cannot fit the requested growth')
        evict(pool, state, order[0][1])


def run(a):
    if a.growth_bytes < 0 or a.expected_target_bytes < 0:
        raise ValueError('storage forecasts must be nonnegative')
    if not a.key or a.key.startswith('-'):
        raise ValueError('cache key must be nonempty and cannot start with a dash')
    command = a.command[1:] if a.command[:1] == ['--'] else []
    if (len(command) < 2 or Path(command[0]).name != 'cargo'
            or command[1] not in {'check', 'build', 'clippy'}
            or any(arg in {'--config', '--target-dir', '--manifest-path'}
                   or arg.startswith(('--config=', '--target-dir=', '--manifest-path='))
                   for arg in command[2:])):
        raise ValueError('pass direct cargo check/build/clippy without output or workspace overrides after --')
    workspace = subprocess.check_output(['git', 'rev-parse', '--show-toplevel'], text=True).strip()
    storage.become_subreaper()
    with locked_pool(a.pool) as (pool, state, lease):
        if a.growth_bytes > state['budget_bytes']:
            raise ValueError('declared growth exceeds the entire cache budget')
        previous = state['entries'].get(a.key)
        if previous and previous['workspace'] != workspace:
            raise ValueError('cache key belongs to a different checkout')
        current_size = storage.allocation(target_path(pool, state, previous)) if previous else 0
        growth = max(a.growth_bytes, a.expected_target_bytes - current_size)
        fit(pool, state, growth, keep=a.key)
        if previous is None:
            target = Path(tempfile.mkdtemp(prefix='cache-', dir=pool))
            storage.sync_directory(pool)
            previous = dict(target=target.name, identity=storage.identity(target.lstat()),
                            workspace=workspace)
            state['entries'][a.key] = previous
        else:
            target = target_path(pool, state, previous)
            storage.check_users(target, -1)
        previous.update(phase='running', used_ns=time.time_ns())
        save(pool, state)
        # Give each routine Cargo invocation a private scratch root below its
        # managed target. A held/interrupted entry therefore remains described
        # by the pool state and is released with the target's identity checks.
        scratch = Path(tempfile.mkdtemp(prefix='.openwepp-cargo-', dir=target))
        quarantine = Path(tempfile.mkdtemp(prefix='.openwepp-cargo-release-', dir=target))
        scratch_identity = storage.identity(scratch.lstat())
        quarantine_identity = storage.identity(quarantine.lstat())
        storage.check_mounts(scratch)
        storage.check_mounts(quarantine)
        previous.update(scratch=scratch.name, scratch_identity=scratch_identity,
                        quarantine=quarantine.name, quarantine_identity=quarantine_identity)
        save(pool, state)
        env = dict(os.environ, CARGO_TARGET_DIR=str(target), TMPDIR=str(scratch))
        child = subprocess.Popen(command, env=env, start_new_session=True, pass_fds=(lease,))
        result = child.wait()
        if result < 0:
            previous.update(phase='held', exit_code=result)
            save(pool, state)
            return 128 - result
        target_path(pool, state, previous)
        storage.check_users(target, child.pid)
        storage.release(target, scratch, quarantine, dict(
            scratch_identity=previous['identity'],
            target_identity=scratch_identity,
            quarantine_identity=quarantine_identity))
        previous.pop('scratch', None)
        previous.pop('scratch_identity', None)
        previous.pop('quarantine', None)
        previous.pop('quarantine_identity', None)
        target_path(pool, state, previous)
        previous.update(phase='ready', exit_code=result, used_ns=time.time_ns())
        save(pool, state)
        # Prefer the just-used target. If it cannot fit by itself, evict it too.
        sizes = snapshot(pool, state)
        used_after_build = sum(sizes.values())
        if (used_after_build > state['budget_bytes'] or available(pool) < state['reserve_bytes']):
            try:
                sizes = fit(pool, state, 0, keep=a.key)
            except ValueError:
                # Reconfirm the whole pool is understood before permitting current-key removal.
                snapshot(pool, state)
                sizes = fit(pool, state, 0, keep=None)
        print(f'development-cache: allocated {used_after_build} after build, '
              f'{sum(sizes.values())} after budget closeout bytes', file=sys.stderr)
        if command[1] == 'build' and result == 0:
            if a.key not in sizes:
                print('development-cache: build outputs exceeded storage policy and were released; '
                      'use an explicit CARGO_TARGET_DIR for a larger build', file=sys.stderr)
                return 125
            print(f'development-cache: target {target}', file=sys.stderr)
        return result


def prune(a):
    if a.max_idle_days <= 0:
        raise ValueError('maximum idle days must be positive')
    cutoff = time.time_ns() - a.max_idle_days * 86_400_000_000_000
    with locked_pool(a.pool) as (pool, state, _):
        sizes = snapshot(pool, state)
        expired = []
        for key, entry in state['entries'].items():
            last_use = entry['used_ns']
            if type(last_use) is not int or last_use <= 0:
                raise ValueError(f'invalid last use for cache {key}')
            if last_use <= cutoff:
                expired.append(key)
        for key in expired:
            evict(pool, state, key)
        remaining = fit(pool, state, 0, keep=None)
        print(json.dumps(dict(evicted=len(sizes) - len(remaining),
                              allocated_before=sum(sizes.values()),
                              allocated_after=sum(remaining.values()))))


def status(a):
    with locked_pool(a.pool) as (pool, state, _):
        try:
            sizes = snapshot(pool, state)
            print(json.dumps(dict(state, complete=True, allocated_bytes=sum(sizes.values()),
                                  entry_bytes=sizes, available_bytes=available(pool))))
        except (OSError, ValueError) as exc:
            print(json.dumps(dict(state, complete=False, reason=str(exc),
                                  available_bytes=available(pool))))
            return 125
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    actions = parser.add_subparsers(dest='action', required=True)
    init = actions.add_parser('init')
    init.add_argument('--budget-bytes', required=True, type=int)
    init.add_argument('--reserve-bytes', required=True, type=int)
    invoke = actions.add_parser('run')
    invoke.add_argument('--key', required=True)
    invoke.add_argument('--growth-bytes', required=True, type=int)
    invoke.add_argument('--expected-target-bytes', type=int, default=0,
                        help='estimated total size of the active target after this command')
    sweep = actions.add_parser('prune')
    sweep.add_argument('--max-idle-days', required=True, type=int)
    for command in (init, invoke, sweep, actions.add_parser('status')):
        command.add_argument('--pool', type=Path, required=True)
    invoke.add_argument('command', nargs=argparse.REMAINDER)
    a = parser.parse_args()
    if os.geteuid() == 0:
        parser.exit(125, 'development-cache: use the ordinary development user\n')
    try:
        return {'init': initialize, 'run': run, 'prune': prune, 'status': status}[a.action](a) or 0
    except BlockingIOError:
        print('development-cache: pool is currently leased', file=sys.stderr)
        return 75
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError, KeyboardInterrupt) as exc:
        print(f'development-cache: {exc}', file=sys.stderr)
        return 125


if __name__ == '__main__':
    sys.exit(main())
