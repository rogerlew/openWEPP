#!/usr/bin/env python3
"""Execute the frozen functional experiment and protected controls once.

This records execution, comparisons and independent reconstruction. It does not
replace source review, instrumented fault tests or full workspace qualification.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys
from datetime import datetime, timezone


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('cli', type=Path)
    parser.add_argument('worker', type=Path)
    parser.add_argument('build_record', type=Path)
    parser.add_argument('destination', type=Path)
    args = parser.parse_args()
    repo = Path.cwd()
    package = repo / 'docs/work-packages/20261220-native-connected-hillslope-001'
    artifacts = package / 'artifacts'
    wheat = repo / 'docs/work-packages/20261218-native-vegetated-hillslope-001'
    cli, worker, build = (p.resolve(strict=True) for p in
                          (args.cli, args.worker, args.build_record))
    out = args.destination.resolve()
    out.mkdir(parents=True, exist_ok=False)
    python = str(repo / '.venv/bin/python')
    commands = []
    helpers = [
        artifacts / 'run-case.py', artifacts / 'compare-connected-restart.py',
        artifacts / 'independent-correctness/connected-final-reconstruction-v2.py',
        artifacts / 'independent-correctness/connected-final-reconstruction.py',
        artifacts / 'independent-correctness/connected-output-reconstruction.py',
        repo / 'docs/work-packages/20261218-native-snow-bare-return-001/artifacts/validation/cli_compare.py',
        wheat / 'artifacts/validation/compare_protected_bytes.py',
    ]
    fixture_roots = [
        package / 'inputs', wheat / 'inputs', wheat / 'runs/baseline-dry',
        wheat / 'artifacts/closure-20261220/fresh-reproduction-r1/candidate',
        repo / 'docs/work-packages/20261217-native-snow-restart-001/inputs',
        repo / 'docs/work-packages/20261218-native-snow-bare-return-001/artifacts/validation/v4-qualified-cli-r9/snow-uninterrupted',
    ]

    def git(*argv):
        return subprocess.check_output(['git', *argv], text=True)

    def identity():
        paths = git('ls-files', 'crates', 'src', 'tests', 'tools', '.cargo',
                    '.config', 'Cargo.toml', 'Cargo.lock', 'build.rs',
                    'rust-toolchain.toml', 'docs/specifications/science-contracts',
                    str(package.relative_to(repo) / 'inputs')).splitlines()
        return dict(head=git('rev-parse', 'HEAD').strip(),
                    tracked_diff=git('diff', 'HEAD', '--binary'),
                    source_files={p: sha(repo / p) for p in paths
                                  if (repo / p).is_file()},
                    helper_files={str(p.relative_to(repo)): sha(p) for p in helpers},
                    fixture_files={str(p.relative_to(repo)): sha(p)
                                   for root in fixture_roots for p in sorted(root.rglob('*'))
                                   if p.is_file()},
                    cli_sha256=sha(cli), worker_sha256=sha(worker),
                    build_record_sha256=sha(build), driver_sha256=sha(Path(__file__)))

    before = identity()
    require(not before['tracked_diff'], 'Reproduction requires clean tracked source')
    build_value = json.loads(build.read_text())
    require(build_value['source_commit'] == before['head'], 'Build source commit mismatch')
    require(build_value['source_files'] == before['source_files'], 'Build source files mismatch')
    require(build_value['source_stable'] is True, 'Build source was not stable')
    require(build_value['orchestrator_features']
            and all(features == [] for features in build_value['orchestrator_features']),
            'Release build must omit test instrumentation')
    for name, binary in (('openwepp-cli-hill', cli), ('open_wepp_runner', worker)):
        recorded = build_value['binaries'][name]
        require(Path(recorded['path']).resolve(strict=True) == binary,
                f'Build binary path mismatch: {name}')
        require(recorded['sha256'] == sha(binary), f'Build binary digest mismatch: {name}')
    (out / 'identity.before.json').write_text(json.dumps(before, indent=2) + '\n')

    def run(label, argv):
        started = datetime.now(timezone.utc).isoformat()
        with (out / f'{label}.stdout').open('wb') as stdout, \
                (out / f'{label}.stderr').open('wb') as stderr:
            result = subprocess.run([str(x) for x in argv], stdout=stdout,
                                    stderr=stderr, check=False)
        commands.append(dict(label=label, argv=[str(x) for x in argv],
                             cwd=str(repo), start_utc=started,
                             end_utc=datetime.now(timezone.utc).isoformat(),
                             exit=result.returncode))
        (out / 'commands.json').write_text(json.dumps(commands, indent=2) + '\n')
        require(result.returncode == 0, f'{label} failed: {result.returncode}')

    def case(label, inputs, supervised=False):
        argv = [python, artifacts / 'run-case.py']
        if supervised:
            argv += ['--worker-binary', worker]
        run(label, argv + [cli, build, inputs, out / label])

    case('connected-cli', package / 'inputs/connected')
    case('connected-worker', package / 'inputs/connected', True)
    case('upper-control', package / 'inputs/upstream-control')
    case('isolated-lower', package / 'inputs/isolated-lower')
    run('restart', [python, artifacts / 'compare-connected-restart.py',
                    out / 'connected-cli', out / 'restart'])
    run('reconstruction', [python, artifacts / 'independent-correctness/connected-final-reconstruction-v2.py',
                           '--candidate-dir', out / 'connected-cli',
                           '--output', out / 'reconstruction.json',
                           '--expected-run-id', '2026122001', '--expected-days', '2',
                           '--expected-upper-area-m2', '100',
                           '--expected-lower-area-m2', '250',
                           '--upper-control-dir', out / 'upper-control',
                           '--isolated-lower-dir', out / 'isolated-lower'])
    comparisons = []
    for day in (1, 2):
        relative = f'native-days/2026122001/connected-pair/day-{day}.json'
        a, b = out / 'connected-cli' / relative, out / 'connected-worker' / relative
        require(a.read_bytes() == b.read_bytes(), f'CLI/worker day {day} differs')
        comparisons.append(dict(kind='CLI/worker', day=day, sha256=sha(a)))
    for arm in ('limited', 'sufficient'):
        case(f'wheat-{arm}', wheat / 'inputs' / arm)
        for day in (1, 2):
            relative = f'native-days/2026121801/lane-000/day-{day}.json'
            baseline = wheat / 'artifacts/closure-20261220/fresh-reproduction-r1/candidate' / arm / relative
            actual = out / f'wheat-{arm}' / relative
            require(actual.read_bytes() == baseline.read_bytes(), f'Wheat {arm} day {day} changed')
            comparisons.append(dict(kind=f'wheat-{arm}', day=day, sha256=sha(actual),
                                    baseline=str(baseline)))
    run('dry-snow', [python, repo / 'docs/work-packages/20261218-native-snow-bare-return-001/artifacts/validation/cli_compare.py',
                     cli, out / 'dry-snow'])
    run('dry-snow-protected', [python, wheat / 'artifacts/validation/compare_protected_bytes.py',
                               out / 'dry-snow'])
    after = identity()
    (out / 'identity.after.json').write_text(json.dumps(after, indent=2) + '\n')
    require(before == after, 'Source or executable identity changed during reproduction')
    (out / 'verification.json').write_text(json.dumps(dict(
        status='PASS: functional execution and byte comparisons; not full qualification',
        source_identity_unchanged=True, comparisons=comparisons,
        source_files=before['source_files']), indent=2) + '\n')
    print('PASS: connected CLI, worker, fresh-process restart, reconstruction and protected controls')


if __name__ == '__main__':
    main()
