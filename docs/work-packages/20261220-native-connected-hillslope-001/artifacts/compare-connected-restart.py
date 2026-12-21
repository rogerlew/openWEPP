#!/usr/bin/env python3
"""Run one fresh-process connected restart and compare public pair bytes.

This proves byte equivalence and prefix preservation. Solver no-replay requires
the separately recorded instrumented transaction tests; timing is not proof.
"""
import argparse
import hashlib
import json
from pathlib import Path
import resource
import shutil
import subprocess
import time
from datetime import datetime, timezone


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('candidate', type=Path, help='Successful run-case.py output directory')
    parser.add_argument('destination', type=Path)
    args = parser.parse_args()
    candidate = args.candidate.resolve(strict=True)
    baseline_record = candidate / 'result.json'
    record = json.loads(baseline_record.read_text())
    baseline_sha = sha(baseline_record)
    require(record['exit'] == 0 and record['execution_identity_unchanged'], 'Unqualified execution identity')
    binary = Path(record['binary'])
    binary_sha = record['binary_sha256_after']
    require(sha(binary) == binary_sha, 'Binary changed')
    driver_sha = sha(Path(__file__))
    out = args.destination.resolve()
    out.mkdir(parents=True, exist_ok=False)
    run = out / 'run'
    run.mkdir()
    for name, digest in record['inputs'].items():
        require(sha(candidate / name) == digest, f'Input changed: {name}')
        shutil.copy2(candidate / name, run / name)
    inputs = json.loads((run / 'input.json').read_text())
    require(inputs['version'] == 4 and len(inputs['lanes']) == 2, 'Expected connected V4')
    days = inputs['lanes'][0]['days']
    require(len(days) == 2, 'Frozen experiment has two days')
    intervals = [day['identity']['day_interval_id'] for day in days]
    commands = []

    def invoke(label, extra, expected):
        argv = [str(binary), '--run-dir', str(run), '--run-file', 'case.run',
                '--output-dir', str(run / 'output'), '--policy', 'compat', *extra]
        start_utc = datetime.now(timezone.utc).isoformat()
        start = time.perf_counter()
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        with (out / f'{label}.stdout').open('wb') as stdout, (out / f'{label}.stderr').open('wb') as stderr:
            result = subprocess.run(argv, stdout=stdout, stderr=stderr, check=False)
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        commands.append(dict(label=label, argv=argv, exit=result.returncode,
                             expected_exit=expected, start_utc=start_utc,
                             end_utc=datetime.now(timezone.utc).isoformat(),
                             wall_seconds=time.perf_counter() - start,
                             user_cpu_seconds=after.ru_utime - before.ru_utime,
                             system_cpu_seconds=after.ru_stime - before.ru_stime))
        (out / 'commands.json').write_text(json.dumps(commands, indent=2) + '\n')
        require(result.returncode == expected, f'{label} returned {result.returncode}')
        require(sha(binary) == binary_sha, 'Binary changed during execution')
        return (out / f'{label}.stderr').read_text()

    def pair(root, interval):
        paths = list(root.glob(f'native-days/*/connected-pair/day-{interval}.json'))
        require(len(paths) == 1, f'Expected unique pair day {interval}')
        return paths[0]

    def snapshot():
        return {str(p.relative_to(run)): sha(p) for p in run.rglob('*') if p.is_file()}

    stderr = invoke('stop', ['--supplied-native-stop-after-commit'], 0)
    receipts = []
    for line in stderr.splitlines():
        if line.startswith('{'):
            value = json.loads(line)
            if value.get('schema') == 'openwepp.supplied-native-checkpoint-ready-v1':
                receipts.append(value)
    require(len(receipts) == 1, 'Expected one externally emitted checkpoint receipt')
    receipt = receipts[0]
    (out / 'trusted-receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')
    checkpoint_digest = receipt['checkpoint_sha256']
    candidates = [p for p in run.rglob('*.restart.json') if sha(p) == checkpoint_digest]
    require(len(candidates) == 1, 'No unique checkpoint matching external receipt')
    checkpoint = candidates[0]
    wrapper = json.loads(checkpoint.read_text())
    require(wrapper['version'] == 5, 'Connected restart requires CheckpointV5')
    require(receipt['committed_day_interval_id'] == intervals[0], 'Wrong stopped day')
    first = pair(run, intervals[0])
    require(first.read_bytes() == pair(candidate, intervals[0]).read_bytes(), 'Stopped day differs')
    require(not list(run.glob(f'native-days/*/connected-pair/day-{intervals[1]}*')), 'Stop advanced successor')
    public_prefix_names = (first.name, f'day-{intervals[0]}.manifest.json')
    prefix = {str(p.relative_to(run)): sha(p) for name in public_prefix_names
              if (p := first.parent / name).is_file()}
    resume = ['--supplied-native-resume', str(checkpoint),
              '--supplied-native-checkpoint-sha256', checkpoint_digest]
    invoke('resume', resume, 0)
    require(all((run / name).is_file() and sha(run / name) == digest for name, digest in prefix.items()),
            'Committed prefix changed')
    for interval in intervals:
        require(pair(run, interval).read_bytes() == pair(candidate, interval).read_bytes(), 'Daily pair bytes differ')
    def manifest(root):
        value = json.loads((root / 'output/openwepp_hillslope_run_manifest.json').read_text())
        for volatile in ('argv', 'invoked_utc'):
            value.pop(volatile, None)
        return json.loads(json.dumps(value).replace(str(root), '$RUN'))

    require(manifest(run) == manifest(candidate), 'Final manifests differ beyond argv, time and run root')
    completed = snapshot()
    replay_stderr = invoke('completed-replay', resume, 1)
    require('completed' in replay_stderr, 'Completed replay failed for an unrelated reason')
    require(snapshot() == completed, 'Rejected completed replay changed files')
    require(all(sha(run / name) == digest for name, digest in record['inputs'].items()), 'Inputs changed')
    require(sha(baseline_record) == baseline_sha and sha(Path(__file__)) == driver_sha, 'Evidence identity changed')
    summary = dict(binary_sha256=binary_sha, baseline_record_sha256=baseline_sha,
                   driver_sha256=driver_sha, daily_pair_bytes_equal=True,
                   final_manifests_equal_except_declared_volatile_fields=True,
                   committed_prefix_unchanged=True, completed_replay_rejected_without_mutation=True,
                   limits=__doc__)
    (out / 'comparison.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps(summary, indent=2))


if __name__ == '__main__':
    main()
