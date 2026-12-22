#!/usr/bin/env python3
"""Execute one create-only native bundle and retain identities; no acceptance inference."""
import argparse
import hashlib
import json
from pathlib import Path
import resource
import shutil
import subprocess
import time
from datetime import datetime, timezone


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inventory(root):
    return {str(p.relative_to(root)): digest(p)
            for p in sorted(root.rglob('*')) if p.is_file()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=Path)
    parser.add_argument('build_record', type=Path)
    parser.add_argument('bundle', type=Path)
    parser.add_argument('runfile', type=Path, help='Path relative to input bundle')
    parser.add_argument('destination', type=Path)
    parser.add_argument('--hill-binary', type=Path)
    parser.add_argument('--argument', action='append', default=[])
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    source = args.bundle.resolve(strict=True)
    build = args.build_record.resolve(strict=True)
    if args.runfile.is_absolute() or '..' in args.runfile.parts:
        parser.error('runfile must remain within the input bundle')
    (source / args.runfile).resolve(strict=True).relative_to(source)
    destination = args.destination.resolve()
    destination.mkdir(parents=True, exist_ok=False)
    run_root = destination / 'inputs'
    source_before = inventory(source)
    shutil.copytree(source, run_root, symlinks=False)
    shutil.copyfile(build, destination / 'build-record')
    binaries = {'entry': binary}
    if args.hill_binary:
        binaries['hill'] = args.hill_binary.resolve(strict=True)
    executable_before = {name: digest(path) for name, path in binaries.items()}
    build_identity = json.loads(build.read_text())
    recorded_binaries = build_identity.get('binaries', {})
    recorded_hashes = {item.get('sha256') for item in recorded_binaries.values()}
    if (not (build_identity.get('source_unchanged') or build_identity.get('source_stable'))
            or not set(executable_before.values()).issubset(recorded_hashes)):
        raise RuntimeError('Executable bytes are not bound by this stable-source build record')
    argv = [str(binary), '--run-dir', str(run_root / args.runfile.parent),
            '--run-file', args.runfile.name, '--output-dir',
            str(destination / 'output'), *args.argument]
    if args.hill_binary:
        argv.extend(['--hillslope-binary', str(binaries['hill'])])
    record = {
        'status': 'execution only; not scientific qualification',
        'argv': argv, 'cwd': str(Path.cwd()),
        'source_bundle': str(source), 'source_inputs_before': source_before,
        'copied_inputs_before': inventory(run_root),
        'executables': {name: str(path) for name, path in binaries.items()},
        'executable_sha256_before': executable_before,
        'build_record': str(build), 'build_record_sha256': digest(build),
        'executables_match_build_record': True,
        'driver_sha256': digest(Path(__file__)),
        'start_utc': datetime.now(timezone.utc).isoformat(),
    }
    (destination / 'started.json').write_text(json.dumps(record, indent=2) + '\n')
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    started = time.perf_counter()
    with (destination / 'stdout').open('wb') as stdout, (destination / 'stderr').open('wb') as stderr:
        result = subprocess.run(argv, stdout=stdout, stderr=stderr, check=False)
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    record.update({
        'exit': result.returncode, 'wall_seconds': time.perf_counter() - started,
        'user_cpu_seconds': after.ru_utime - before.ru_utime,
        'system_cpu_seconds': after.ru_stime - before.ru_stime,
        'end_utc': datetime.now(timezone.utc).isoformat(),
        'source_inputs_after': inventory(source),
        'copied_original_inputs_after': {
            name: digest(run_root / name) if (run_root / name).is_file() else None
            for name in source_before},
        'executable_sha256_after': {name: digest(path) for name, path in binaries.items()},
        'files_after': inventory(destination),
    })
    record['execution_identity_unchanged'] = (
        source_before == record['source_inputs_after']
        and source_before == record['copied_inputs_before']
        and source_before == record['copied_original_inputs_after']
        and executable_before == record['executable_sha256_after']
        and record['build_record_sha256'] == digest(build)
        and record['driver_sha256'] == digest(Path(__file__)))
    (destination / 'result.json').write_text(json.dumps(record, indent=2) + '\n')
    print(json.dumps({key: record[key] for key in (
        'exit', 'wall_seconds', 'user_cpu_seconds', 'system_cpu_seconds',
        'execution_identity_unchanged')}, indent=2))
    raise SystemExit(0 if result.returncode == 0 and record['execution_identity_unchanged'] else 1)


if __name__ == '__main__':
    main()
