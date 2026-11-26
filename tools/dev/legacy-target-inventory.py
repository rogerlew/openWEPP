#!/usr/bin/env python3
"""Read-only inventory of explicitly supplied legacy openWEPP cache roots.

This command never creates, changes, locks persistently, or removes a cache
object.  A missing or stale ownership record is reported only as an inventory
fact; it is never a retirement decision.
"""

import argparse
import datetime
import fcntl
import json
import os
from pathlib import Path
import stat
import subprocess
import sys


SCHEMA = 'openwepp-legacy-target-inventory-v1'


def physical_dir(value, description):
    path = Path(value)
    if not path.is_absolute() or path.is_symlink() or not path.is_dir() or path.resolve() != path:
        raise ValueError(f'{description} must be an existing physical absolute directory: {value}')
    return path


def proc_start(pid):
    """Return Linux /proc start ticks, None for a gone process, or raise on uncertainty."""
    try:
        tail = (Path('/proc') / str(pid) / 'stat').read_text().rsplit(')', 1)[1].split()
    except FileNotFoundError:
        return None
    if len(tail) < 20:
        raise ValueError(f'/proc/{pid}/stat is malformed')
    return tail[19]


def lock_observation(lock):
    """Read an existing lock and briefly probe its advisory exclusion without writing."""
    try:
        info = lock.lstat()
        if not stat.S_ISREG(info.st_mode):
            return None, 'ambiguous', 'lock is not a regular file'
        fd = os.open(lock, os.O_RDONLY | os.O_NOFOLLOW)
    except FileNotFoundError:
        return None, 'absent', None
    except OSError as exc:
        return None, 'ambiguous', f'cannot read lock: {exc}'
    acquired = False
    try:
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            acquired = True
        except BlockingIOError:
            # Do not parse bytes while the owner may be rewriting the record.
            if not os.path.samestat(os.fstat(fd), lock.lstat()):
                return None, 'ambiguous', 'contended lock path changed while inspecting'
            return None, 'held', 'lock is contended; owner record intentionally not read'
        if not os.path.samestat(os.fstat(fd), lock.lstat()):
            return None, 'ambiguous', 'lock path changed while inspecting'
        raw = os.read(fd, 4096)
        if os.read(fd, 1):
            return None, 'ambiguous', 'lock record exceeds 4096 bytes'
        if not os.path.samestat(os.fstat(fd), lock.lstat()):
            return None, 'ambiguous', 'lock path changed while reading record'
    except OSError as exc:
        return None, 'ambiguous', f'cannot inspect lock: {exc}'
    finally:
        if acquired:
            fcntl.flock(fd, fcntl.LOCK_UN)
        os.close(fd)
    try:
        fields = raw.decode('ascii', 'strict').split()
    except UnicodeDecodeError:
        return None, 'ambiguous', 'owner record is not ASCII'
    if len(fields) != 2 or not all(value.isdecimal() and int(value) > 0 for value in fields):
        return None, 'ambiguous', 'owner record must be exactly positive PID and start ticks'
    return {'pid': int(fields[0]), 'start_ticks': fields[1], 'lock_held': False}, None, None


def owner_status(lock):
    if lock is None:
        return {'status': 'absent', 'reason': 'ownership namespace locks/ is absent', 'owner': None}
    record, fixed, reason = lock_observation(lock)
    if fixed:
        return {'status': fixed, 'reason': reason, 'owner': None}
    try:
        actual = proc_start(record['pid'])
    except (OSError, ValueError) as exc:
        return {'status': 'ambiguous', 'reason': f'cannot inspect owner: {exc}', 'owner': record}
    if actual != record['start_ticks']:
        if record['lock_held']:
            return {'status': 'ambiguous', 'reason': 'lock is held but recorded owner is not live', 'owner': record}
        return {'status': 'stale', 'reason': 'recorded PID/start is not a live process', 'owner': record}
    return {'status': 'held' if record['lock_held'] else 'live', 'reason': None, 'owner': record}


def target_users(targets):
    """Best-effort /proc cwd/exe/fd evidence, with every coverage failure retained."""
    users = {str(path): [] for path in targets}
    gaps = []
    try:
        processes = list(Path('/proc').iterdir())
    except OSError as exc:
        return users, [f'cannot enumerate /proc: {exc}']
    for proc in processes:
        if not proc.name.isdecimal() or int(proc.name) == os.getpid():
            continue
        evidence = []
        denied = False
        for label, entry in [('cwd', proc/'cwd'), ('exe', proc/'exe')]:
            try:
                evidence.append((label, os.readlink(entry)))
            except FileNotFoundError:
                pass
            except PermissionError:
                denied = True
            except OSError as exc:
                gaps.append(f'PID {proc.name} {label}: {exc}')
        try:
            fds = list((proc/'fd').iterdir())
        except FileNotFoundError:
            fds = []
        except PermissionError:
            fds = []
            denied = True
        except OSError as exc:
            fds = []
            gaps.append(f'PID {proc.name} fd: {exc}')
        for fd in fds:
            try:
                evidence.append((f'fd/{fd.name}', os.readlink(fd)))
            except FileNotFoundError:
                pass
            except PermissionError:
                denied = True
            except OSError as exc:
                gaps.append(f'PID {proc.name} fd/{fd.name}: {exc}')
        if denied:
            gaps.append(f'PID {proc.name}: permission denied while scanning cwd/exe/fd')
        for label, value in evidence:
            value = value.removesuffix(' (deleted)')
            for target in targets:
                try:
                    if os.path.commonpath((value, str(target))) == str(target):
                        item = {'pid': int(proc.name), 'via': label, 'path': value}
                        if item not in users[str(target)]:
                            users[str(target)].append(item)
                except ValueError:
                    continue
    return users, gaps


def inventory(cache_roots):
    if not cache_roots:
        raise ValueError('at least one --cache-root is required')
    roots = [physical_dir(value, '--cache-root') for value in cache_roots]
    if len(set(roots)) != len(roots):
        raise ValueError('--cache-root values must be unique')
    pools, errors, all_targets = [], [], []
    for root in roots:
        targets_dir = physical_dir(root/'targets', f'{root}/targets')
        try:
            locks_dir = physical_dir(root/'locks', f'{root}/locks')
        except ValueError as exc:
            locks_dir = None
            errors.append(f'{root}: missing or invalid ownership namespace: {exc}')
        targets = []
        try:
            children = sorted(targets_dir.iterdir(), key=lambda item: item.name)
        except OSError as exc:
            children = []
            errors.append(f'{root}/targets: {exc}')
        for child in children:
            try:
                mode = child.lstat().st_mode
            except OSError as exc:
                errors.append(f'{child}: {exc}')
                continue
            if stat.S_ISDIR(mode):
                targets.append(child)
            else:
                errors.append(f'{child}: target leaf is not a physical directory')
        all_targets.extend(targets)
        pools.append({'root': root, 'targets_dir': targets_dir, 'locks_dir': locks_dir,
                      'targets': targets, 'allocations': {}})

    # Exactly one filesystem-bounded du invocation per cache pool. GNU du deduplicates
    # hardlinks across its argument list; individual leaf totals can therefore be
    # non-additive and are deliberately reported as an attribution limitation.
    for pool in pools:
        targets = pool['targets']
        if not targets:
            continue
        result = subprocess.run(['du', '-s', '-x', '-B1', '-0', '--', *map(str, targets)],
                                capture_output=True, env=dict(os.environ, LC_ALL='C'))
        for line in result.stdout.split(b'\0'):
            if not line:
                continue
            try:
                amount, name = line.split(b'\t', 1)
                pool['allocations'][Path(os.fsdecode(name))] = int(amount)
            except (UnicodeDecodeError, ValueError) as exc:
                errors.append(f'{pool["root"]}: malformed du output: {exc}')
        if result.returncode:
            errors.append(f'{pool["root"]}: du exited {result.returncode}; allocation is incomplete')
            errors.extend(os.fsdecode(result.stderr).splitlines()[:3])
        for target in targets:
            if target not in pool['allocations']:
                errors.append(f'{target}: no allocation reported')

    users, coverage_gaps = target_users(all_targets)
    errors.extend(coverage_gaps)
    output_pools = []
    for pool in pools:
        rows = []
        for target in pool['targets']:
            lock = None if pool['locks_dir'] is None else pool['locks_dir'] / f'{target.name}.lock'
            owner = owner_status(lock)
            rows.append({'name': target.name, 'path': str(target),
                         'allocated_bytes': pool['allocations'].get(target),
                         'owner': owner, 'observable_users': users[str(target)]})
        output_pools.append({'cache_root': str(pool['root']), 'targets': rows,
                             'allocated_bytes': sum(pool['allocations'].values()),
                             'hardlink_note': 'one du invocation deduplicates hardlinks across target leaves; per-target totals may not sum'})
    return {'schema': SCHEMA, 'observed_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
            'read_only': True, 'complete': not errors, 'errors': errors,
            'user_scan': {'coverage': 'best effort /proc cwd, exe, and fd links',
                          'gaps': coverage_gaps}, 'pools': output_pools,
            'retirement_decision': 'not made'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--cache-root', action='append', required=True)
    args = parser.parse_args()
    try:
        report = inventory(args.cache_root)
    except (OSError, ValueError, UnicodeDecodeError) as exc:
        print(f'legacy-target-inventory: {exc}', file=sys.stderr)
        return 2
    print(json.dumps(report, sort_keys=True))
    return 0 if report['complete'] else 1


if __name__ == '__main__':
    sys.exit(main())
