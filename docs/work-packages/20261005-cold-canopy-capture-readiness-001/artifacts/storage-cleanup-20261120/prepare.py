#!/usr/bin/env python3
"""One manifest-bound LFS-cache eviction; preserve materialized and backup bytes."""
import argparse
import contextlib
import errno
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys

class Refusal(Exception):
    pass

def ancestors(path):
    path = Path(path).absolute()
    for p in reversed((path, *path.parents)):
        if stat.S_ISLNK(p.lstat().st_mode):
            raise Refusal(f'symlink in required path: {p}')

def record(path, s):
    return dict(path=str(path), dev=s.st_dev, ino=s.st_ino, mode=stat.S_IMODE(s.st_mode),
                uid=s.st_uid, gid=s.st_gid, nlink=s.st_nlink, size=s.st_size,
                allocated=s.st_blocks*512, mtime_ns=s.st_mtime_ns, ctime_ns=s.st_ctime_ns,
                type=stat.S_IFMT(s.st_mode))

def metadata(path):
    path = Path(path).absolute()
    ancestors(path)
    return record(path, path.lstat())

def sha_fd(fd):
    os.lseek(fd, 0, os.SEEK_SET)
    h = hashlib.sha256()
    while chunk := os.read(fd, 1024*1024):
        h.update(chunk)
    return h.hexdigest()

def checked_fd(path):
    path = Path(path).absolute()
    ancestors(path)
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
    s = os.fstat(fd)
    if not stat.S_ISREG(s.st_mode) or s.st_nlink != 1 or s.st_mode & 0o111:
        os.close(fd)
        raise Refusal(f'not single-link non-executable regular file: {path}')
    return fd, record(path, s)

def verify_fd(path, fd, before):
    if record(path, os.fstat(fd)) != before or metadata(path) != before:
        raise Refusal(f'file changed while held: {path}')

def stable_file(path):
    path = Path(path).absolute()
    fd, before = checked_fd(path)
    try:
        digest = sha_fd(fd)
        verify_fd(path, fd, before)
        return dict(before, sha256=digest)
    finally:
        os.close(fd)

file = stable_file

def read_json_stable(path):
    path = Path(path).absolute()
    fd, before = checked_fd(path)
    try:
        chunks = []
        while chunk := os.read(fd, 1024*1024):
            chunks.append(chunk)
        raw = b''.join(chunks)
        verify_fd(path, fd, before)
        return json.loads(raw), hashlib.sha256(raw).hexdigest()
    finally:
        os.close(fd)

def sha(path):
    return stable_file(path)['sha256']

def fsdir(path):
    ancestors(Path(path))
    fd = os.open(path, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)

def write_new(path, value):
    path = Path(path)
    ancestors(path.parent)
    with os.fdopen(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600), 'w') as f:
        json.dump(value, f, sort_keys=True)
        f.write('\n')
        f.flush()
        os.fsync(f.fileno())
    fsdir(path.parent)

def oidpath(root, oid):
    if not re.fullmatch('[0-9a-f]{64}', oid):
        raise Refusal('invalid OID')
    return Path(root)/oid[:2]/oid[2:4]/oid

def tracked(source):
    result = {}
    for line in subprocess.check_output(['git', '-C', str(source), 'lfs', 'ls-files', '-l'], text=True).splitlines():
        oid, marker, path = line.split(maxsplit=2)
        if marker == '*':
            result[oid] = path
    return result

def scopes(cfg):
    return sorted({str(Path(c['source'])) for c in cfg['cohorts']} |
                  {str(Path(c['backup']).parents[2]) for c in cfg['cohorts']})

def users(roots):
    def check(path, pid):
        try:
            target = os.readlink(path)
        except OSError as e:
            if e.errno in (errno.ENOENT, errno.ESRCH):
                return
            raise Refusal(f'cannot inspect process {pid}: {e}') from e
        if any(target == r or target.startswith(r + '/') for r in roots):
            raise Refusal(f'active process {pid}: {path} -> {target}')
    for pid in Path('/proc').iterdir():
        if not pid.name.isdigit():
            continue
        for kind in ('cwd', 'exe'):
            check(pid/kind, pid.name)
        try:
            fds = list((pid/'fd').iterdir())
        except OSError as e:
            if e.errno in (errno.ENOENT, errno.ESRCH):
                continue
            raise Refusal(f'cannot inspect process descriptors: {pid}') from e
        for fd in fds:
            check(fd, pid.name)

def process_start(pid):
    try:
        return Path('/proc', str(pid), 'stat').read_text().rsplit(')', 1)[1].split()[19]
    except FileNotFoundError:
        return None

class Locks:
    def __init__(self, paths):
        self.paths, self.items = sorted(set(paths)), []
    def __enter__(self):
        try:
            for path in self.paths:
                path = Path(path)
                ancestors(path)
                fd = os.open(path, os.O_RDWR | os.O_NOFOLLOW)
                self.items.append((path, fd, None))
                try:
                    fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                except OSError as e:
                    raise Refusal(f'contended lock: {path}') from e
                s = os.fstat(fd)
                if not stat.S_ISREG(s.st_mode) or s.st_nlink != 1:
                    raise Refusal(f'invalid ownership lock: {path}')
                identity = (s.st_dev, s.st_ino)
                self.items[-1] = (path, fd, identity)
                self.check()
                text = os.read(fd, 4096).decode().strip()
                if text:
                    match = re.fullmatch(r'(\d+)\s+(\d+)', text)
                    if not match:
                        raise Refusal(f'ambiguous lock owner: {path}')
                    if process_start(match[1]) == match[2]:
                        raise Refusal(f'live lock owner: {path}')
                self.check()
            return self
        except BaseException:
            self.__exit__(None, None, None)
            raise
    def check(self):
        for path, fd, identity in self.items:
            ancestors(path)
            a, b = os.fstat(fd), path.lstat()
            if identity != (a.st_dev, a.st_ino) or identity != (b.st_dev, b.st_ino):
                raise Refusal(f'ownership lock replaced: {path}')
    def __exit__(self, *args):
        for _, fd, _ in reversed(self.items):
            os.close(fd)
        self.items = []

def snapshot(roots, selected):
    omitted = {r['cache']['path'] for r in selected}
    changed_dirs = {str(Path(p).parent) for p in omitted}
    result = {}
    def add(path):
        if str(path) in omitted:
            return
        s = path.lstat()
        row = record(path, s)
        if stat.S_ISLNK(s.st_mode):
            row['link_target'] = os.readlink(path)
        if str(path) in changed_dirs:
            for k in ('size', 'allocated', 'mtime_ns', 'ctime_ns'):
                row.pop(k)
        result[str(path)] = row
    for root in roots:
        ancestors(Path(root))
        for base, dirs, files in os.walk(root, followlinks=False):
            dirs.sort()
            add(Path(base))
            for name in dirs:
                p = Path(base)/name
                if p.is_symlink():
                    add(p)
            for name in sorted(files):
                add(Path(base)/name)
    return result

def without_hash(row):
    return {k: v for k, v in row.items() if k != 'sha256'}

def restore_copy(row, destination):
    """Same no-overwrite procedure for proofs and later cache rehydration."""
    backup, expected = Path(row['backup']['path']), row['cache']
    destination = Path(destination).absolute()
    ancestors(destination.parent)
    fd, before = checked_fd(backup)
    try:
        if before != without_hash(row['backup']):
            raise Refusal('backup metadata drift')
        with os.fdopen(os.open(destination, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600), 'wb') as out:
            h = hashlib.sha256()
            while chunk := os.read(fd, 1024*1024):
                out.write(chunk)
                h.update(chunk)
            out.flush()
            verify_fd(backup, fd, before)
            if h.hexdigest() != row['oid']:
                raise Refusal('restore input digest mismatch')
            os.fchown(out.fileno(), expected['uid'], expected['gid'])
            os.fchmod(out.fileno(), expected['mode'])
            os.utime(out.fileno(), ns=(expected['mtime_ns'], expected['mtime_ns']))
            os.fsync(out.fileno())
    finally:
        os.close(fd)
    actual = stable_file(destination)
    if any(actual[k] != expected[k] for k in ('size', 'uid', 'gid', 'mode', 'mtime_ns', 'sha256')):
        raise Refusal('restored cache metadata/content mismatch')
    fsdir(destination.parent)
    return actual

def capacities(cfg):
    result = {}
    for c in cfg['cohorts']:
        p = Path(c['cache'])
        s, v = p.stat(), os.statvfs(p)
        result[str(s.st_dev)] = {'path': str(p), 'device': s.st_dev, 'free_bytes': v.f_bavail*v.f_frsize}
    return result

def prepare(a):
    cfg, cfgsha = read_json_stable(a.config)
    ancestors(a.out.parent)
    if a.out.exists() or a.out.is_symlink():
        raise Refusal('preparation output already exists')
    roots = scopes(cfg)
    with Locks(cfg['locks']) as locks:
        users(roots)
        rows = []
        for ci, c in enumerate(cfg['cohorts']):
            mapping = tracked(c['source'])
            for oid in c['oids']:
                if oid not in mapping:
                    raise Refusal('OID not materialized in current checkout')
                paths = (oidpath(c['cache'], oid), Path(c['source'])/mapping[oid], oidpath(c['backup'], oid))
                values = [stable_file(p) for p in paths]
                if any(v['sha256'] != oid for v in values):
                    raise Refusal('OID/content mismatch')
                rows.append(dict(cohort=ci, oid=oid, cache=values[0], worktree=values[1], backup=values[2]))
        if len({r['cache']['path'] for r in rows}) != len(rows):
            raise Refusal('duplicate selected path')
        if a.out.parent.stat().st_dev != Path(cfg['cohorts'][0]['cache']).stat().st_dev:
            raise Refusal('restore probes must be on WORK device')
        pre = snapshot(roots, rows)
        a.out.mkdir(mode=0o700)
        fsdir(a.out.parent)
        proofs = []
        for i, row in enumerate(rows):
            locks.check()
            users(roots)
            dest = a.out/f'restore-proof-{i:02d}'
            verified = restore_copy(row, dest)
            proofs.append({'index': i, 'verified_destination': verified, 'backup': row['backup']['path']})
            os.unlink(dest)
            fsdir(a.out)
        if snapshot(roots, rows) != pre:
            raise Refusal('protected state changed during preparation')
        for row in rows:
            for kind in ('cache', 'worktree', 'backup'):
                if metadata(row[kind]['path']) != without_hash(row[kind]):
                    raise Refusal('manifest row drift during preparation')
        write_new(a.out/'protected.json', pre)
        manifest = dict(phase='PREPARED', config_sha256=cfgsha, operator_sha256=sha(Path(__file__).absolute()),
                        protected_sha256=sha(a.out/'protected.json'), selected=rows, restore_proofs=proofs,
                        roots=roots, capacities=capacities(cfg))
        write_new(a.out/'manifest.json', manifest)
        write_new(a.out/'prepare-complete.json', {'manifest_sha256': sha(a.out/'manifest.json'), 'count': len(rows)})

def bound(a):
    m, digest = read_json_stable(a.out/'manifest.json')
    cfg, cfgsha = read_json_stable(a.config)
    if digest != a.manifest_sha256 or cfgsha != m['config_sha256'] or m['phase'] != 'PREPARED':
        raise Refusal('reviewed manifest/config identity mismatch')
    if sha(Path(__file__).absolute()) != m['operator_sha256']:
        raise Refusal('operator changed after preparation')
    pre, digest = read_json_stable(a.out/'protected.json')
    if digest != m['protected_sha256']:
        raise Refusal('protected inventory identity mismatch')
    return m, cfg, pre

def execute(a):
    m, cfg, pre = bound(a)
    if (a.out/'execute-start.json').exists() or list(a.out.glob('intent-*.json')):
        raise Refusal('one-use execution already started; reconcile, never replay')
    with Locks(cfg['locks']) as locks:
        users(m['roots'])
        if snapshot(m['roots'], m['selected']) != pre:
            raise Refusal('protected state changed since preparation')
        # All recovery/selected bytes qualify before the first mutation.
        for row in m['selected']:
            for kind in ('cache', 'worktree', 'backup'):
                if stable_file(row[kind]['path']) != row[kind]:
                    raise Refusal('selected or retained row drift')
        write_new(a.out/'execute-start.json', {'manifest_sha256': a.manifest_sha256, 'capacities': capacities(cfg)})
        done, observations = [], []
        for ci, _ in enumerate(cfg['cohorts']):
            observation = {'cohort': ci, 'when': 'before', 'devices': capacities(cfg)}
            write_new(a.out/f'capacity-{ci:02d}-before.json', observation)
            observations.append(observation)
            for i, row in enumerate(m['selected']):
                if row['cohort'] != ci:
                    continue
                # Slow content reads precede the final immediate metadata/user checks.
                for kind in ('worktree', 'backup'):
                    if stable_file(row[kind]['path']) != row[kind]:
                        raise Refusal('retained recovery changed')
                write_new(a.out/f'intent-{i:02d}.json', {'index': i, 'row': row, 'manifest_sha256': a.manifest_sha256})
                path = Path(row['cache']['path'])
                ancestors(path.parent)
                users(m['roots'])
                parent_fd = os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
                try:
                    locks.check()
                    for kind in ('cache', 'worktree', 'backup'):
                        if metadata(row[kind]['path']) != without_hash(row[kind]):
                            raise Refusal('row changed immediately before unlink')
                    ps = path.parent.stat()
                    fs = os.fstat(parent_fd)
                    if (ps.st_dev, ps.st_ino) != (fs.st_dev, fs.st_ino):
                        raise Refusal('cache parent replaced')
                    os.unlink(path.name, dir_fd=parent_fd)
                    os.fsync(parent_fd)
                finally:
                    os.close(parent_fd)
                result = {'index': i, 'oid': row['oid'], 'path': str(path), 'deleted': True}
                write_new(a.out/f'deleted-{i:02d}.json', result)
                done.append(result)
            if snapshot(m['roots'], m['selected']) != pre:
                raise Refusal('protected state changed during cohort')
            observation = {'cohort': ci, 'when': 'after', 'devices': capacities(cfg)}
            write_new(a.out/f'capacity-{ci:02d}-after.json', observation)
            observations.append(observation)
        write_new(a.out/'execute-complete.json', {'phase': 'DELETED', 'manifest_sha256': a.manifest_sha256,
                  'rows': done, 'protected_equal': True, 'protected_count': len(pre), 'capacity_observations': observations})

def reconcile(a):
    m, cfg, pre = bound(a)
    result = []
    with Locks(cfg['locks']) as locks:
        users(m['roots'])
        for i, row in enumerate(m['selected']):
            intent, receipt = a.out/f'intent-{i:02d}.json', a.out/f'deleted-{i:02d}.json'
            has_intent, has_receipt = intent.exists(), receipt.exists()
            if has_intent:
                value, _ = read_json_stable(intent)
                if value != {'index': i, 'row': row, 'manifest_sha256': a.manifest_sha256}:
                    raise Refusal('unbound intent')
            if has_receipt:
                value, _ = read_json_stable(receipt)
                if value != {'index': i, 'oid': row['oid'], 'path': row['cache']['path'], 'deleted': True}:
                    raise Refusal('unbound deletion receipt')
            try:
                present = stable_file(row['cache']['path']) == row['cache']
                state = 'PRESENT' if present and not has_receipt else 'UNCERTAIN'
            except FileNotFoundError:
                state = 'DELETED' if has_intent and has_receipt else 'ABSENT_AFTER_INTENT' if has_intent else 'UNCERTAIN'
            except (Refusal, OSError):
                state = 'UNCERTAIN'
            result.append({'index': i, 'path': row['cache']['path'], 'state': state})
        report = {'phase': 'READ_ONLY_RECONCILIATION', 'manifest_sha256': a.manifest_sha256, 'rows': result,
                  'protected_equal': snapshot(m['roots'], m['selected']) == pre,
                  'instruction': 'Never replay execute. ABSENT_AFTER_INTENT needs review; retained bytes remain available to restore.'}
    print(json.dumps(report, sort_keys=True))
    return report

def restore(a):
    m, cfg, _ = bound(a)
    row = m['selected'][a.index]
    with Locks(cfg['locks']) as locks:
        users(m['roots'])
        locks.check()
        proof = restore_copy(row, Path(row['cache']['path']))
        write_new(a.out/f'restored-{a.index:02d}.json', proof)

def main():
    ap = argparse.ArgumentParser(description=__doc__)
    sub = ap.add_subparsers(dest='cmd', required=True)
    for command in ('prepare', 'execute', 'reconcile', 'restore'):
        p = sub.add_parser(command)
        p.add_argument('--config', type=Path, required=True)
        p.add_argument('--out', type=Path, required=True)
        if command != 'prepare':
            p.add_argument('--manifest-sha256', required=True)
        if command == 'restore':
            p.add_argument('--index', type=int, required=True)
    args = ap.parse_args()
    globals()[args.cmd](args)

if __name__ == '__main__':
    try:
        main()
    except (Refusal, OSError, ValueError, subprocess.CalledProcessError) as exc:
        print(f'REFUSED: {exc}', file=sys.stderr)
        sys.exit(2)
