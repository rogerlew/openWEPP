#!/usr/bin/env python3
"""Run the reviewed Cargo archive/retire protocol for one explicit legacy target."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import sys
import types

HERE = Path(__file__).resolve()
ENGINE = HERE.parents[2]/'docs/work-packages/20261121-storage-lifecycle-pilot-001/artifacts/august-baseline/archive-baseline.py'
ENGINE_SHA256 = '4c3c58c0e2395dfa4e93476e56581acaa9054bb92eed48ed183c7b893a3e5fc7'
SCHEMA = 'openwepp-cargo-retirement-scope-v1'


def need(value, message):
    if not value:
        raise ValueError(message)


def load_engine():
    raw = ENGINE.read_bytes()
    need(hashlib.sha256(raw).hexdigest() == ENGINE_SHA256, 'archive engine differs from reviewed source')
    engine = types.ModuleType('cargo_archive_engine')
    engine.__file__ = str(ENGINE)
    exec(compile(raw, str(ENGINE), 'exec'), engine.__dict__)
    return engine


def physical(value):
    path = Path(value)
    need(path.is_absolute() and path.resolve(strict=True) == path and path.is_dir(),
         f'expected an existing physical directory: {value}')
    return path


def leaf(value):
    need(isinstance(value, str) and not value.startswith('.') and re.fullmatch(r'[A-Za-z0-9_.-]+', value),
         f'expected a single nonhidden leaf name: {value}')
    return value


def free(path):
    s = os.statvfs(path)
    return s.f_bavail*s.f_frsize


def shape(a, engine):
    safe = engine.safe
    config_path = a.config.absolute()
    config, sha = safe.read_json_stable(config_path)
    need(sha == a.config_sha256 and set(config) == {'cache_root', 'target_name', 'cold_root',
         'archive_name', 'records_name', 'reference_file', 'host_lock_paths'}, 'config identity or keys mismatch')
    target_name = leaf(config['target_name'])
    cold = physical(config['cold_root'])
    archive = cold/leaf(config['archive_name'])
    records = config_path.parent/leaf(config['records_name'])
    references = config_path.parent/leaf(config['reference_file'])
    cache = Path(config['cache_root'])
    need(cache.is_absolute() and '..' not in cache.parts, 'cache root must be absolute and canonical')
    target = cache/'targets'/target_name
    live = a.action != 'restore'
    if live:
        physical(cache)
        physical(cache/'targets')
        physical(target)
        physical(cache/'locks')
    need(all(not left.is_relative_to(right) and not right.is_relative_to(left)
             for left, right in ((target, cold), (target, config_path.parent), (archive, config_path.parent))),
         'source, archive and record roots overlap')
    if live:
        hosts = config['host_lock_paths']
        need(isinstance(hosts, list) and hosts and
             all(Path(p).is_absolute() and Path(p).name == 'host-heavy.lock' for p in hosts),
             'supply the actual host-heavy lock paths')
        locks = [str(target/'debug/.cargo-lock'), str(cache/'locks'/f'{target_name}.lock'), *hosts]
        need(len(set(locks)) == len(locks), 'duplicate custody lock')
    else:
        locks = []
    refs, _ = safe.read_json_stable(references)
    need(refs.get('target') == str(target), 'reference record names a different target')
    engine.TARGET, engine.COLD, engine.RUN, engine.REFS = target, archive, records, references
    engine.legacy.ROOTS = tuple(map(str, engine.roots()))
    scope = dict(schema=SCHEMA, config_sha256=sha, entrypoint_sha256=safe.sha(HERE),
                 engine_sha256=ENGINE_SHA256, archive_parent_identity=[
                     cold.stat().st_dev, cold.stat().st_ino, cold.stat().st_uid],
                 target=str(target))
    if live:
        s = target.stat()
        scope['source_identity'] = [s.st_dev, s.st_ino, s.st_uid]
        scope['locks'] = locks
    return scope, locks, cold


def run(a):
    engine = load_engine()
    safe = engine.safe
    scope, lock_paths, cold = shape(a, engine)
    bind = engine.RUN/'scope.json'
    if a.action == 'prepare':
        with safe.Locks(lock_paths) as locks:
            engine.idle(locks)
            engine.prepare(locks)
            scope.update(plan_sha256=safe.sha(engine.RUN/'plan.json'),
                         archive_parent_free_bytes=free(cold))
            safe.write_new(bind, scope)
        print(json.dumps(scope, sort_keys=True))
        return
    actual, _ = safe.read_json_stable(bind)
    need(all(actual.get(k) == v for k, v in scope.items())
         and actual.get('plan_sha256') == a.plan_sha256, 'prepared scope or plan changed')
    if a.action == 'restore':
        _, _, _, _, rows = engine.prepared_archive(a.plan_sha256, a.batch, a.journal_sha256, live=False)
        need(a.to is not None and a.index is not None and 0 <= a.index < len(rows),
             'restore requires an in-range --index and a fresh --to path')
        to = a.to.absolute()
        need(not to.is_relative_to(engine.TARGET) and not to.is_relative_to(engine.COLD),
             'restore to a fresh path outside the managed target and archive')
        engine.legacy.restore(rows[a.index], to)
        return

    with safe.Locks(lock_paths) as locks:
        engine.idle(locks)
        if a.action == 'archive':
            engine.archive(a.plan_sha256, a.batch, locks)
        else:
            engine.retire(a.plan_sha256, a.batch, a.journal_sha256, a.action, locks)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('prepare', 'archive', 'retire', 'reconcile', 'resume', 'restore'))
    parser.add_argument('--config', type=Path, required=True)
    parser.add_argument('--config-sha256', required=True)
    parser.add_argument('--plan-sha256')
    parser.add_argument('--journal-sha256')
    parser.add_argument('--batch', type=int, default=0)
    parser.add_argument('--index', type=int)
    parser.add_argument('--to', type=Path)
    a = parser.parse_args()
    need(os.geteuid() == 0, 'root read access is required for complete legacy process inspection')
    os.umask(0o077)
    run(a)


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, RuntimeError, KeyError, TypeError) as exc:
        sys.exit(f'cargo-target-retirement: {exc}')
