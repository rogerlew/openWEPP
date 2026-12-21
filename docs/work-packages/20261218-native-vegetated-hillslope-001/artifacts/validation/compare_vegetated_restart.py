#!/usr/bin/env python3
"""Compare a new fresh-process restart against an existing frozen two-day run."""
import argparse
import hashlib
import json
from pathlib import Path
import resource
import shutil
import subprocess
import time


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('candidate', type=Path, help='Completed run_scientific.py directory')
    parser.add_argument('destination', type=Path, help='New restart evidence directory')
    args = parser.parse_args()
    candidate = args.candidate.resolve()
    out = args.destination.resolve()
    record = json.loads((candidate / 'execution.json').read_text())
    candidate_identity = dict(execution_sha256=sha(candidate / 'execution.json'), base=record['base'], head=record['head'], source_diff_sha256=record['source_diff_sha256'], inputs={arm: record['arms'][arm]['inputs'] for arm in ('limited', 'sufficient')})
    driver = Path(__file__).resolve()
    driver_sha = sha(driver)
    require(record['source_unchanged'] and record['retained_binary_unchanged'], 'Candidate source/binary freeze failed')
    require(all(record['arms'].get(arm, {}).get('exit') == 0 for arm in ('limited', 'sufficient')), 'Both uninterrupted arms must succeed')
    binary = candidate / 'openwepp-cli-hill'
    binary_sha = record['binary_sha256']
    require(sha(binary) == binary_sha, 'Candidate binary changed')
    out.mkdir(parents=True, exist_ok=False)
    commands = []
    summary = []

    def invoke(label, run, extra, expected):
        command = [str(binary), '--run-dir', str(run), '--run-file', 'case.run', '--output-dir', str(run / 'output'), '--policy', 'compat'] + extra
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        start = time.monotonic()
        with (out / (label + '.stdout')).open('wb') as stdout, (out / (label + '.stderr')).open('wb') as stderr:
            result = subprocess.run(command, stdout=stdout, stderr=stderr)
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        commands.append(dict(label=label, argv=command, cwd=str(Path.cwd()), exit=result.returncode, expected_exit=expected, binary_sha256=binary_sha, wall_s=time.monotonic()-start, user_cpu_s=after.ru_utime-before.ru_utime, system_cpu_s=after.ru_stime-before.ru_stime))
        (out / 'commands-results.json').write_text(json.dumps(commands, indent=2) + '\n')
        require(result.returncode == expected, f'{label}: unexpected exit {result.returncode}')
        require(sha(binary) == binary_sha, 'Binary changed during run')
        return (out / (label + '.stderr')).read_text()

    def only(root, pattern):
        paths = list(root.glob(pattern))
        require(len(paths) == 1, f'Expected one {pattern}; got {len(paths)}')
        return paths[0]

    def snapshot(root):
        return {str(path.relative_to(root)): sha(path) for path in root.rglob('*') if path.is_file()}

    def manifest(root):
        value = json.loads((root / 'output/openwepp_hillslope_run_manifest.json').read_text())
        for key in ('argv', 'invoked_utc'):
            value.pop(key, None)
        return json.loads(json.dumps(value).replace(str(root), '$RUN'))

    for arm in ('limited', 'sufficient'):
        baseline = candidate / arm
        run = out / arm
        run.mkdir()
        for name in ('input.json', 'case.run'):
            require(sha(baseline / name) == record['arms'][arm]['inputs'][name], f'{arm}/{name} changed')
            shutil.copy2(baseline / name, run / name)
        stderr = invoke(arm + '-stop', run, ['--supplied-native-stop-after-commit'], 0)
        receipts = []
        for line in stderr.splitlines():
            if line.startswith('{'):
                value = json.loads(line)
                if value.get('schema') == 'openwepp.supplied-native-checkpoint-ready-v1':
                    receipts.append(value)
        require(len(receipts) == 1, 'Missing unique external checkpoint receipt')
        receipt = receipts[0]
        (out / (arm + '-trusted-receipt.json')).write_text(json.dumps(receipt, indent=2) + '\n')
        checkpoint = only(run, 'native-days/*/lane-000/day-1.restart.json')
        digest = receipt['checkpoint_sha256']
        require(sha(checkpoint) == digest, 'Checkpoint disagrees with external digest')
        wrapper = json.loads(checkpoint.read_text())
        required_fields = {'schema', 'version', 'binding', 'runfile_sha256', 'supplied_json_sha256', 'management_sha256', 'sidecar_sha256', 'hydraulics', 'committed_day', 'native_midnight_bytes', 'committed_daily', 'published', 'next_day_seed', 'committed'}
        require(set(wrapper) == required_fields, 'CheckpointV4 closed wrapper fields differ from contract')
        require(wrapper['schema'] == 'openwepp.supplied-native-ground.checkpoint' and type(wrapper['version']) is int and wrapper['version'] == 4 and wrapper['committed'] is True, 'Wrong CheckpointV4 schema/version/commit state')
        daily = wrapper['committed_daily']
        daily_fields = {'schema', 'version', 'sink_id', 'binding', 'identity', 'requests', 'rain_receipts', 'initial_state', 'final_state', 'authoritative', 'diagnostics', 'residuals', 'parameters_before', 'parameters_after', 'vegetation', 'material', 'next_day_seed', 'hydraulic_witness'}
        require(isinstance(daily, dict) and set(daily) == daily_fields, 'CheckpointV4 requires the closed V6 daily root')
        require(daily['schema'] == 'openwepp.native-daily-sink' and type(daily['version']) is int and daily['version'] == 6, 'CheckpointV4 requires NativeDailySinkV6')
        require(not list(run.glob('native-days/*/lane-000/day-2*')), 'Stop executed successor day')
        prefix = {str(path.relative_to(run)): sha(path) for path in run.glob('native-days/*/lane-000/day-1*') if path.is_file()}
        extra = ['--supplied-native-resume', str(checkpoint), '--supplied-native-checkpoint-sha256', digest]
        invoke(arm + '-resume', run, extra, 0)
        require(prefix == {name: sha(run / name) for name in prefix}, 'Committed prefix changed during resume')
        for day in (1, 2):
            for suffix in ('json', 'manifest.json'):
                pattern = f'native-days/*/lane-000/day-{day}.{suffix}'
                require(only(baseline, pattern).read_bytes() == only(run, pattern).read_bytes(), f'{arm} day {day} {suffix}: bytes differ')
        require(manifest(baseline) == manifest(run), 'Final manifests differ beyond argv/time/run root')
        completed = snapshot(run)
        stderr = invoke(arm + '-completed-replay', run, extra, 1)
        require('restart_completed' in stderr, 'Replay failed for an unexpected reason')
        require(completed == snapshot(run), 'Completed replay mutated files')
        summary.append(dict(arm=arm, daily_bytes_equal=True, prefix_unchanged=True, completed_replay_rejected=True))
    require(sha(candidate / 'execution.json') == candidate_identity['execution_sha256'] and sha(driver) == driver_sha, 'Candidate execution record or driver changed')
    (out / 'comparison.json').write_text(json.dumps(dict(binary_sha256=binary_sha, candidate_identity=candidate_identity, driver_sha256=driver_sha, results=summary, limits='Exact bytes establish successor state identity; scientific reconstruction and fault injection are separate checks'), indent=2) + '\n')
    print(json.dumps(summary))


if __name__ == '__main__':
    main()
