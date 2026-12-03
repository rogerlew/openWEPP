"""Frozen actual 2191-day selected-p313 trajectory protocol: 1 warmup and 5 independent processes."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time

ROOT = Path('/workdir/openWEPP-ecohydrology-reset')
ART = Path(__file__).resolve().parent
SOURCE = sys.argv[1]
TEST = 'hillslope::tests::baseline_idat_tlive_fixed_release_p313_trajectory_cost'
TRAJECTORY_DAYS = 2191
REPETITIONS = 5
TIMEOUT_SECONDS = 300
SCOPE = ['crates', 'tests', 'Cargo.toml', 'Cargo.lock', 'docs/specifications/science-contracts/contracts', 'tools/dev', '.config', 'rust-toolchain.toml', 'flake.nix', 'flake.lock']
SCOPE += [str(Path(__file__).with_name(name).relative_to(ROOT)) for name in ('build.py', 'measure.py', 'validate_outputs.py')]

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def clean_source():
    head = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    dirty = subprocess.check_output(['git', 'status', '--porcelain', '--untracked-files=all', '--', *SCOPE], cwd=ROOT, text=True).strip()
    if head != SOURCE or dirty:
        raise SystemExit('source is not the clean frozen commit')

def fixture_hashes():
    fixture = ROOT / 'tests/fixtures/disturbed_burn/forest_high_severity_loam'
    return {str(path.relative_to(ROOT)): sha(path) for path in sorted(fixture.rglob('*')) if path.is_file()}

# Only development-environment bookkeeping may enter the default-model run.
ENV_ALLOWLIST = {'OPENWEPP_REPO_ROOT', 'OPENWEPP_CACHE_ROOT', 'OPENWEPP_TASK_ID',
    'OPENWEPP_TARGET_OWNER_FILE', 'OPENWEPP_NIX_TOOLCHAIN_ID',
    'OPENWEPP_NIX_STAGED_INPUT', 'OPENWEPP_NIX_PROFILE'}
model_environment = {key: value for key, value in os.environ.items()
    if key.startswith(('OPENWEPP_', 'NEXTEST_OPENWEPP_'))}
unexpected_environment = set(model_environment) - ENV_ALLOWLIST
if unexpected_environment:
    raise SystemExit('unfrozen model/diagnostic environment: ' + ', '.join(sorted(unexpected_environment)))
if not os.environ.get('OPENWEPP_NIX_TOOLCHAIN_ID'):
    raise SystemExit('measurement requires tools/dev/develop pinned environment')
clean_source()
build_path = ART / 'trajectory-release-build-source.json'
build = json.loads(build_path.read_text())
if os.environ['OPENWEPP_NIX_TOOLCHAIN_ID'] != build['build_environment']['nix']['OPENWEPP_NIX_TOOLCHAIN_ID']:
    raise SystemExit('measurement/build Nix identity mismatch')
from validate_outputs import validate
import pyarrow
validator_environment = {'python': sys.version, 'pyarrow': pyarrow.__version__, 'nix_toolchain': os.environ['OPENWEPP_NIX_TOOLCHAIN_ID']}

jsonl = ART / 'trajectory-release-build.jsonl'
if build.get('source_commit') != SOURCE or build.get('exit_code') != 0 or sha(jsonl) != build.get('jsonl_sha256'):
    raise SystemExit('release build custody does not match frozen source')
runner = None
for line in jsonl.read_text().splitlines():
    row = json.loads(line)
    if row.get('reason') == 'compiler-artifact' and row.get('target', {}).get('name') == 'openwepp_runner':
        runner = Path(row['executable'])
if runner is None or sha(runner) != build.get('binary_sha256', {}).get(str(runner)):
    raise SystemExit('exact release runner libtest binary is unavailable')
retained = Path('/workdir/.cache/openwepp/retained') / ('selected-p313-trajectory-' + SOURCE[:12]) / (sha(runner) + '-libtest')
retained.parent.mkdir(parents=True, exist_ok=True)
if retained.exists() and sha(retained) != sha(runner):
    raise SystemExit('retained binary digest mismatch')
if not retained.exists():
    shutil.copy2(runner, retained)
allowed = sorted(os.sched_getaffinity(0))
if not allowed:
    raise SystemExit('no allowed CPU')
os.sched_setaffinity(0, {allowed[0]})
preflight = subprocess.run([str(retained), '--ignored', '--exact', TEST, '--list'], cwd=ROOT, capture_output=True, text=True)
(ART / 'test-discovery.log').write_text(preflight.stdout + preflight.stderr)
if preflight.returncode or preflight.stdout.count(TEST + ': test') != 1:
    raise SystemExit('exact full-trajectory test discovery failed')
argv = [str(retained), '--ignored', '--exact', TEST, '--nocapture', '--test-threads=1']
freeze = {
    'openwepp_environment': model_environment, 'environment_allowlist': sorted(ENV_ALLOWLIST),
    'validator_environment': validator_environment, 'source_commit': SOURCE, 'fixture_sha256': fixture_hashes(), 'built_binary': str(runner),
    'retained_binary': str(retained), 'binary_sha256': sha(retained), 'binary_bytes': retained.stat().st_size,
    'argv': argv, 'cwd': str(ROOT), 'correctness_warmups': 1, 'independent_repetitions': REPETITIONS,
    'completed_ofe_days_per_process': TRAJECTORY_DAYS, 'cpu_affinity': [allowed[0]],
    'cpu_definition': 'wait4 child user+system per measured process; process startup and test setup included; no subtraction',
    'limits': 'complete selected one-OFE p313 2191-day streaming trajectory only; not authentic campaign, native, cold, scaling, ten-OFE century or release qualification',
}
with (ART / 'trajectory-cost-frozen.json').open('x') as stream:
    json.dump(freeze, stream, indent=2)
    stream.flush()
    os.fsync(stream.fileno())

def run(label):
    log = ART / f'trajectory-cost-{label}.log'
    with log.open('x') as stream:
        started = time.perf_counter()
        process = subprocess.Popen(argv, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT)
        timed_out = False
        while True:
            pid, status, usage = os.wait4(process.pid, os.WNOHANG)
            if pid:
                break
            if time.perf_counter() - started >= TIMEOUT_SECONDS:
                timed_out = True
                process.kill()
                _, status, usage = os.wait4(process.pid, 0)
                break
            time.sleep(0.01)
        elapsed = time.perf_counter() - started
    exit_code = os.waitstatus_to_exitcode(status)
    # wait4 reaped the child directly; keep Popen's state consistent so its
    # destructor never attempts a second reap.
    process.returncode = exit_code
    text = log.read_text()
    marker = f'completed_ofe_days={TRAJECTORY_DAYS}'
    output_marker = 'trajectory_output_dir='
    output_lines = [line[len(output_marker):] for line in text.splitlines() if line.startswith(output_marker)]
    outputs = {}
    retained_outputs = {}
    if len(output_lines) == 1:
        output_dir = Path(output_lines[0])
        output_destination = ART / 'trajectory-cost-outputs' / label
        output_destination.mkdir(parents=True, exist_ok=False)
        for name in ['trajectory.wat.parquet', 'trajectory.pass.parquet', 'trajectory.water-balance.jsonl']:
            path = output_dir / name
            outputs[name] = sha(path) if path.is_file() else None
            if path.is_file():
                destination = output_destination / name
                shutil.copy2(path, destination)
                retained_outputs[name] = str(destination)
    output_validation = validate(ART / 'trajectory-cost-outputs' / label)
    (ART / f'output-validation-{label}.json').write_text(json.dumps(output_validation, indent=2) + '\n')
    return {'output_validation': output_validation, 'label': label, 'exit_code': exit_code, 'timed_out': timed_out, 'marker_count': text.count(marker),
            'output_dir_marker_count': len(output_lines), 'output_sha256': outputs,
            'retained_outputs': retained_outputs,
            'wall_seconds': elapsed, 'user_seconds': usage.ru_utime, 'system_seconds': usage.ru_stime,
            'cpu_us_per_completed_ofe_day': ((usage.ru_utime + usage.ru_stime) * 1e6 / TRAJECTORY_DAYS if exit_code == 0 and not timed_out and text.count(marker) == 1 else None),
            'wall_us_per_completed_ofe_day': (elapsed * 1e6 / TRAJECTORY_DAYS if exit_code == 0 and not timed_out and text.count(marker) == 1 else None),
            'peak_child_rss_mib': usage.ru_maxrss / 1024, 'log': str(log)}

warmup = run('warmup')
results = {'freeze': freeze, 'warmup': warmup, 'runs': []}
if not warmup['output_validation']['pass'] or warmup['exit_code'] != 0 or warmup['timed_out'] or warmup['marker_count'] != 1 or warmup['output_dir_marker_count'] != 1 or any(value is None for value in warmup['output_sha256'].values()):
    results['protocol_valid'] = False
    results['first_failure'] = 'warmup'
    with (ART / 'trajectory-cost-result.json').open('x') as stream: json.dump(results, stream, indent=2)
    raise SystemExit(1)
for index in range(REPETITIONS):
    result = run(f'run-{index}')
    results['runs'].append(result)
    if not result['output_validation']['pass'] or result['exit_code'] != 0 or result['timed_out'] or result['marker_count'] != 1 or result['output_dir_marker_count'] != 1 or any(value is None for value in result['output_sha256'].values()):
        results['protocol_valid'] = False
        results['first_failure'] = f'run-{index}'
        with (ART / 'trajectory-cost-result.json').open('x') as stream: json.dump(results, stream, indent=2)
        raise SystemExit(1)
    if result['output_sha256'] != warmup['output_sha256']:
        results['protocol_valid'] = False
        results['first_failure'] = f'output_hash_mismatch_run-{index}'
        with (ART / 'trajectory-cost-result.json').open('x') as stream: json.dump(results, stream, indent=2)
        raise SystemExit(1)
results['protocol_valid'] = True
results['cpu_us_per_completed_ofe_day_mean'] = sum(run['user_seconds'] + run['system_seconds'] for run in results['runs']) * 1e6 / (REPETITIONS * TRAJECTORY_DAYS)
results['targets'] = {'cpu_us_per_day': 500, 'wall_us_per_day': 550, 'rss_mib': 144}
results['budget_disposition'] = {
    'cpu_all_processes_meet': all(r['cpu_us_per_completed_ofe_day'] <= 500 for r in results['runs']),
    'wall_all_processes_meet': all(r['wall_us_per_completed_ofe_day'] <= 550 for r in results['runs']),
    'rss_all_processes_meet': all(r['peak_child_rss_mib'] <= 144 for r in results['runs']),
}
results['outputs_identical'] = all(run['output_sha256'] == warmup['output_sha256'] for run in results['runs'])
try:
    clean_source()
    results['source_and_fixture_unchanged_after_runs'] = fixture_hashes() == freeze['fixture_sha256']
except SystemExit:
    results['source_and_fixture_unchanged_after_runs'] = False
if not results['source_and_fixture_unchanged_after_runs']:
    results['protocol_valid'] = False
    results['first_failure'] = 'source_or_fixture_changed_after_runs'
if not results['outputs_identical']:
    results['protocol_valid'] = False
    results['first_failure'] = 'output_hash_mismatch'
with (ART / 'trajectory-cost-result.json').open('x') as stream:
    json.dump(results, stream, indent=2)
print(json.dumps(results, indent=2))
if not results['protocol_valid']:
    raise SystemExit(1)
