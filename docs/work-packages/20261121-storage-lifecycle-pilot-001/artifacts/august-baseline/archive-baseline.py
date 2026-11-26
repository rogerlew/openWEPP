#!/usr/bin/env python3
"""Manifest-bound, exact-byte archive and retirement of August baseline Cargo leaves."""

import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import stat
import sys

HERE = Path(__file__).resolve().parent
PRIOR = HERE.parents[2]/'20261005-cold-canopy-capture-readiness-001/artifacts'
TARGET = Path('/workdir/.cache/openwepp/targets/openwepp-baseline-92be78ce63b9')
COLD = Path('/workdir/.cache/openwepp/cold-storage/workspace-gate-baseline-20261121')
RUN = HERE/'run01'
LOCKS = [str(TARGET/'debug/.cargo-lock'),
         '/workdir/.cache/openwepp/locks/openwepp-baseline-92be78ce63b9.lock',
         '/workdir/.cache/openwepp/locks/host-heavy.lock']
NAME = re.compile(r'[A-Za-z_][A-Za-z0-9_-]*-[0-9a-f]{16}\Z')
REFS = HERE/'target-reference-scope.json'

sys.dont_write_bytecode = True


def load(name, path, expected):
    if hashlib.sha256(path.read_bytes()).hexdigest() != expected:
        raise ValueError(f'archive dependency changed: {path}')
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


legacy = load('archive', PRIOR/'cleanup-executables-20261014.py',
              '9428322aaad0071b948c3cda44f853d44163348cda3fbbba5baa5c28e3180f5e')
safe = load('custody', PRIOR/'storage-cleanup-20261120/prepare.py',
            '615b252c05ab06168950e7a1a129ae33c10dd59c8db088e9d53cc7c58ccd71f9')


def need(value, message):
    if not value:
        raise ValueError(message)


def roots():
    return (TARGET/'debug/deps', TARGET/'debug/examples')


def idle(locks):
    """Exclude only our three held lock descriptors from the target-user scan."""
    locks.check()
    own = {str(fd): str(path) for path, fd, _ in locks.items}
    for proc in Path('/proc').iterdir():
        if not proc.name.isdecimal():
            continue
        try:
            entries = [proc/'cwd', proc/'exe', *list((proc/'fd').iterdir())]
        except (FileNotFoundError, ProcessLookupError):
            continue
        for fd in entries:
            try:
                path = os.readlink(fd).removesuffix(' (deleted)')
            except (FileNotFoundError, ProcessLookupError):
                continue
            if int(proc.name) == os.getpid() and fd.parent.name == 'fd' and own.get(fd.name) == path:
                continue
            need(path != str(TARGET) and not path.startswith(str(TARGET)+'/'),
                 f'target used by PID {proc.name}: {path}')


def candidate(path):
    meta = safe.metadata(path)
    if (path.parent not in roots() or not NAME.fullmatch(path.name)
            or meta['type'] != stat.S_IFREG or meta['nlink'] != 1 or not meta['mode'] & 0o111):
        return None
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
    try:
        header = os.read(fd, 20)
        safe.verify_fd(path, fd, meta)
    finally:
        os.close(fd)
    if (len(header) == 20 and header[:6] == b'\x7fELF\x02\x01'
            and int.from_bytes(header[16:18], 'little') in (2, 3) and header[18:20] == b'\x3e\x00'):
        return {'cache': meta, 'stat': legacy.sig(path)}
    return None


def free():
    v = os.statvfs(TARGET)
    return v.f_bavail*v.f_frsize


def prepare(locks):
    need(not RUN.exists() and not COLD.exists(), 'operation already prepared')
    refs, reference_sha = safe.read_json_stable(REFS)
    need(refs['exact_target_scan_exit'] in (0, 1) and refs['owner_scan_exit'] in (0, 1)
         and refs['target'] == str(TARGET), 'reference scan absent or mismatched')
    ref = set(refs['protected_generated'])
    selected = []
    for directory in roots():
        safe.ancestors(directory)
        for path in sorted(directory.iterdir()):
            if path.name not in ref and NAME.fullmatch(path.name):
                row = candidate(path)
                if row:
                    selected.append(row)
    need(selected, 'empty selection')
    batches = []
    offset, count, size = 0, 0, 0
    for row in selected:
        n = row['stat']['size']
        if count and size+n > 13_000_000_000:
            batches.append(dict(offset=offset, count=count, raw_bytes=size))
            offset, count, size = offset+count, 0, 0
        count += 1
        size += n
    batches.append(dict(offset=offset, count=count, raw_bytes=size))
    protected = safe.snapshot([str(TARGET)], selected)
    idle(locks)
    RUN.mkdir(mode=0o700)
    safe.fsdir(RUN.parent)
    safe.write_new(RUN/'protected.json', protected)
    safe.write_new(RUN/'plan.json', dict(candidates=selected, batches=batches, archive_root=str(COLD),
                    protected_sha256=safe.sha(RUN/'protected.json'), reference_sha256=reference_sha,
                    operator_sha256=safe.sha(Path(__file__).absolute()), free_before=free()))


def operation(plan_sha, batch_index, *, live=True):
    plan, actual = safe.read_json_stable(RUN/'plan.json')
    need(actual == plan_sha and plan['operator_sha256'] == safe.sha(Path(__file__).absolute()),
         'unreviewed plan or operator drift')
    need(plan['reference_sha256'] == safe.sha(REFS) and plan['archive_root'] == str(COLD),
         'retention or archive root drift')
    pre, protected_sha = safe.read_json_stable(RUN/'protected.json')
    need(protected_sha == plan['protected_sha256'], 'protected snapshot drifted')
    need(0 <= batch_index < len(plan['batches']), 'batch index out of range')
    sub = plan['batches'][batch_index]
    offset, count = sub['offset'], sub['count']
    selected = plan['candidates'][offset:offset+count]
    need(len(selected) == count and len({r['cache']['path'] for r in selected}) == count,
         'invalid batch membership')
    if live:
        need(safe.snapshot([str(TARGET)], plan['candidates']) == pre, 'live protected state changed')
    return plan, sub, selected, pre, COLD/f'batch-{batch_index:02d}'


def archive(plan_sha, batch_index, locks):
    _, sub, selected, _, dest = operation(plan_sha, batch_index)
    pairs = []
    for row in selected:
        path = Path(row['cache']['path'])
        need(candidate(path) == row, f'archive row drift: {path}')
        pairs.append((path, row['stat']))
    if batch_index == 0:
        COLD.mkdir(mode=0o700)
        safe.fsdir(COLD.parent)
    safe.ancestors(COLD)
    need(COLD.stat().st_uid == 0 and stat.S_IMODE(COLD.stat().st_mode) == 0o700,
         'archive custody root is not private')
    legacy.idle = lambda: idle(locks)
    legacy.archive(pairs, dest, sub['offset'], sub['count'], plan_sha)
    for row in selected:
        need(candidate(Path(row['cache']['path'])) == row, 'original changed in archive operation')
    journal = dest/'journal.jsonl'
    rows = legacy.journal_rows(journal, RUN/'plan.json', plan_sha)
    proof = dest/'restore-probe'
    legacy.restore(rows[0], proof)
    probe_hash, probe_size = legacy.sha(proof)
    need((probe_hash, probe_size) == (rows[0]['raw_sha256'], rows[0]['raw_size']), 'restore proof changed')
    safe.write_new(dest/'restore-proof.json', dict(journal_sha256=safe.sha(journal),
                  original=rows[0]['original']['path'], sha256=probe_hash, bytes=probe_size,
                  mode=stat.S_IMODE(proof.stat().st_mode), mtime_ns=proof.stat().st_mtime_ns))
    proof.unlink()
    safe.fsdir(dest)
    idle(locks)


def prepared_archive(plan_sha, batch_index, journal_sha, *, live=True):
    plan, sub, selected, pre, dest = operation(plan_sha, batch_index, live=live)
    safe.ancestors(dest)
    need(dest.stat().st_uid == 0 and stat.S_IMODE(dest.stat().st_mode) == 0o700,
         'archive batch custody directory is not private')
    journal = dest/'journal.jsonl'
    need(safe.sha(journal) == journal_sha, 'unreviewed archive journal')
    rows = legacy.journal_rows(journal, RUN/'plan.json', plan_sha)
    need(len(rows) == sub['count'] and rows[0]['plan_index'] == sub['offset'], 'archive slice mismatch')
    proof, _ = safe.read_json_stable(dest/'restore-proof.json')
    first = rows[0]
    need(proof == dict(journal_sha256=journal_sha, original=first['original']['path'],
                       sha256=first['raw_sha256'], bytes=first['raw_size'],
                       mode=first['restore']['mode'], mtime_ns=first['restore']['mtime_ns']),
         'batch restore proof mismatch')
    return plan, selected, pre, dest, rows


def observe(selected, dest):
    journal = dest/'retirement.jsonl'
    expected = {r['cache']['path']: r['cache']['ino'] for r in selected}
    state = {}
    if journal.exists():
        with journal.open() as f:
            for line in f:
                event = json.loads(line)
                path, status = event['path'], event['event']
                need(path in expected and event['ino'] == expected[path], 'retirement journal entry outside manifest')
                prior = state.get(path)
                need((status == 'intent' and prior is None) or
                     (status in ('deleted', 'confirmed_absent') and prior == 'intent'),
                     f'invalid retirement status for {path}')
                state[path] = status
    absent = set()
    for row in selected:
        path = row['cache']['path']
        status = state.get(path)
        if os.path.lexists(path):
            need(status in (None, 'intent') and candidate(Path(path)) == row, f'present row drift: {path}')
        else:
            need(status in ('intent', 'deleted', 'confirmed_absent'), f'missing without intent: {path}')
            absent.add(path)
    return journal, state, absent


def retire(plan_sha, batch_index, journal_sha, action, locks):
    plan, selected, pre, dest, archived = prepared_archive(plan_sha, batch_index, journal_sha)
    journal, events, absent = observe(selected, dest)
    start_file = dest/'retirement-start.json'
    terminal = dest/'retirement-complete.json'
    start = dict(plan_sha256=plan_sha, journal_sha256=journal_sha)
    if action != 'retire':
        receipt, _ = safe.read_json_stable(start_file)
        need(all(receipt[k] == v for k, v in start.items()), 'start receipt drift')
    if action == 'reconcile':
        print(json.dumps(dict(absent=len(absent), remaining=len(selected)-len(absent),
                              unfinished=sum(events[p]=='intent' for p in absent),
                              protected_equal=True, complete=terminal.exists())))
        return
    need(not terminal.exists(), 'retirement already complete')
    if action == 'retire':
        need(not start_file.exists() and not journal.exists(), 'retirement already started; reconcile first')
        receipt = dict(start, free_before=free())
        safe.write_new(start_file, receipt)
    with journal.open('a' if journal.exists() else 'x') as stream:
        safe.fsdir(dest)
        def log(event, path, ino):
            stream.write(json.dumps(dict(event=event, path=path, ino=ino))+'\n')
            stream.flush()
            os.fsync(stream.fileno())
        for row, packed in zip(selected, archived, strict=True):
            path = Path(row['cache']['path'])
            need(packed['original'] == row['stat'], 'archive original mismatch')
            if str(path) in absent:
                if events[str(path)] == 'intent':
                    legacy.proof(packed)
                    log('confirmed_absent', str(path), row['cache']['ino'])
                continue
            idle(locks)
            need(legacy.sha(path) == (packed['raw_sha256'], packed['raw_size']), 'original content drift')
            legacy.proof(packed)
            if str(path) not in events:
                log('intent', str(path), row['cache']['ino'])
            idle(locks)
            need(candidate(path) == row, 'row changed immediately before retirement')
            fd = os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
            try:
                need(os.path.samestat(os.fstat(fd), path.parent.lstat()) and
                     safe.record(path, os.stat(path.name, dir_fd=fd, follow_symlinks=False)) == row['cache'],
                     'directory or leaf changed')
                os.unlink(path.name, dir_fd=fd)
                os.fsync(fd)
            finally:
                os.close(fd)
            log('deleted', str(path), row['cache']['ino'])
    _, _, now_absent = observe(selected, dest)
    need(len(now_absent) == len(selected), 'remaining original paths')
    need(safe.snapshot([str(TARGET)], plan['candidates']) == pre, 'protected state changed during retirement')
    safe.write_new(terminal, dict(start, deleted=len(now_absent), protected_equal=True,
                  protected_count=len(pre), free_before=receipt['free_before'], free_after=free(),
                  retirement_sha256=safe.sha(journal)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('prepare','archive','retire','reconcile','resume','restore'))
    parser.add_argument('--plan-sha256')
    parser.add_argument('--journal-sha256')
    parser.add_argument('--batch', type=int, default=0)
    parser.add_argument('--index', type=int)
    parser.add_argument('--to', type=Path)
    a = parser.parse_args()
    need(os.geteuid() == 0, 'root read access is required for the process scan')
    os.umask(0o077)
    legacy.ROOTS = tuple(map(str, roots()))
    if a.action == 'restore':
        _, _, _, _, rows = prepared_archive(a.plan_sha256, a.batch, a.journal_sha256, live=False)
        need(a.to is not None and a.index is not None and 0 <= a.index < len(rows),
             'restore requires --index within this batch and a fresh --to path')
        need(not a.to.absolute().is_relative_to(TARGET),
             'restore to a fresh destination outside the legacy target')
        legacy.restore(rows[a.index], a.to.absolute())
        return
    with safe.Locks(LOCKS) as locks:
        idle(locks)
        if a.action == 'prepare':
            prepare(locks)
        elif a.action == 'archive':
            archive(a.plan_sha256, a.batch, locks)
        else:
            retire(a.plan_sha256, a.batch, a.journal_sha256, a.action, locks)


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, RuntimeError) as exc:
        sys.exit(str(exc))
