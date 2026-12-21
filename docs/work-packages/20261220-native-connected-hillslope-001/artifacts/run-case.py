#!/usr/bin/env python3
"""Execute exactly one create-only CLI arm; retain timing and byte identities.

Execution evidence only. The caller supplies the build record identifying the
executable's source; this driver cannot infer source from a binary or qualify it.
"""
import argparse
import hashlib
import json
import resource
import shutil
import subprocess
import time
from datetime import datetime, timezone
from pathlib import Path


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--worker-binary', type=Path,
                        help='Use the supervised worker entry point with this CLI binary')
    parser.add_argument('binary', type=Path)
    parser.add_argument('build_record', type=Path)
    parser.add_argument('input_directory', type=Path)
    parser.add_argument('output_directory', type=Path)
    parser.add_argument('extra_arguments', nargs=argparse.REMAINDER)
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    worker = args.worker_binary.resolve(strict=True) if args.worker_binary else None
    build_record = args.build_record.resolve(strict=True)
    source = args.input_directory.resolve(strict=True)
    out = args.output_directory.resolve()
    out.mkdir(parents=True, exist_ok=False)
    shutil.copy2(build_record, out / 'build-record')
    inputs = {}
    for name in ('case.run', 'input.json'):
        shutil.copy2(source / name, out / name)
        inputs[name] = digest(out / name)
    extra = args.extra_arguments
    if extra[:1] == ['--']:
        extra = extra[1:]
    argv = [str(binary), '--run-dir', str(out), '--run-file', 'case.run',
            '--output-dir', str(out / 'output'), '--policy', 'compat', *extra]
    if worker:
        argv = [str(worker), 'run-hillslope', '--hillslope-binary', str(binary), *argv[1:]]
    record = {
        'status': 'execution only; scientific acceptance requires independent audit',
        'argv': argv, 'cwd': str(Path.cwd()), 'inputs': inputs,
        'binary': str(binary), 'binary_sha256_before': digest(binary),
        'worker': str(worker) if worker else None,
        'worker_sha256_before': digest(worker) if worker else None,
        'build_record': str(build_record), 'build_record_sha256': digest(build_record),
        'driver_sha256': digest(Path(__file__)),
        'start_utc': datetime.now(timezone.utc).isoformat(),
    }
    (out / 'started.json').write_text(json.dumps(record, indent=2) + '\n')
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    start = time.perf_counter()
    with (out / 'stdout').open('wb') as stdout, (out / 'stderr').open('wb') as stderr:
        result = subprocess.run(argv, stdout=stdout, stderr=stderr, check=False)
    wall = time.perf_counter() - start
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    record.update({
        'exit': result.returncode, 'wall_seconds': wall,
        'user_cpu_seconds': after.ru_utime - before.ru_utime,
        'system_cpu_seconds': after.ru_stime - before.ru_stime,
        'end_utc': datetime.now(timezone.utc).isoformat(),
        'binary_sha256_after': digest(binary),
        'worker_sha256_after': digest(worker) if worker else None,
        'input_sha256_after': {name: digest(out / name) for name in inputs},
        'public_output_sha256': {
            str(path.relative_to(out)): digest(path)
            for directory in ('native-days', 'output')
            for path in sorted((out / directory).rglob('*')) if path.is_file()
        },
    })
    record['execution_identity_unchanged'] = (
        record['binary_sha256_before'] == record['binary_sha256_after']
        and record['worker_sha256_before'] == record['worker_sha256_after']
        and record['input_sha256_after'] == inputs
        and record['driver_sha256'] == digest(Path(__file__))
        and record['build_record_sha256'] == digest(build_record))
    (out / 'result.json').write_text(json.dumps(record, indent=2) + '\n')
    print(json.dumps({key: record[key] for key in (
        'exit', 'wall_seconds', 'user_cpu_seconds', 'system_cpu_seconds',
        'execution_identity_unchanged')}, indent=2))
    raise SystemExit(0 if result.returncode == 0 and record['execution_identity_unchanged'] else 1)


if __name__ == '__main__':
    main()
