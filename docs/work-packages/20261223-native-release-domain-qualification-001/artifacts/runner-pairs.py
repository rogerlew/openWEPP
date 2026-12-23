#!/usr/bin/env python3
"""Additional real-worker and fresh-process restart pairs for frozen controls.

No physics oracle or release acceptance inference. Compare authoritative daily
bytes against the current-source CLI run; keep every attempted command/result.
"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import resource
import shutil
import subprocess
import time


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def snapshot(root):
    return {str(p.relative_to(root)): sha(p) for p in sorted(root.rglob('*')) if p.is_file()}


def daily(root):
    return {str(p.relative_to(root)): sha(p) for p in sorted((root / 'native-days').rglob('day-*'))
            if p.is_file() and (p.name.endswith('.manifest.json') or
                               (p.name.count('.') == 1 and p.suffix == '.json'))}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('protected', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    protected = args.protected.resolve(strict=True)
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    record_path = protected / 'execution-record.json'
    record = json.loads(record_path.read_text())
    head = subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip()
    require(record['source_commit'] == head and record['source_stable'], 'Source/build identity mismatch')
    require(not subprocess.check_output(['git', 'diff', 'HEAD', '--binary']), 'Tracked source is dirty')
    binaries = {name: protected / 'bin' / name for name in ('openwepp-cli-hill', 'open_wepp_runner')}
    for name, path in binaries.items():
        require(sha(path) == record['binaries'][name]['sha256'], 'Unbound executable ' + name)
    driver = Path(__file__).resolve()
    identity = dict(head=head, driver_sha256=sha(driver), build_record_sha256=sha(record_path),
                    binaries={name: sha(path) for name, path in binaries.items()})
    (out / 'identity.json').write_text(json.dumps(identity, indent=2) + '\n')
    commands = []
    results = []

    def run(label, directory, extra=(), expected=0):
        argv = [str(binaries['open_wepp_runner']), 'run-hillslope', '--hillslope-binary',
                str(binaries['openwepp-cli-hill']), '--run-dir', str(directory),
                '--run-file', 'case.run', '--output-dir', str(directory / 'output'),
                '--policy', 'compat', *extra]
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        start = time.monotonic()
        row = dict(label=label, argv=argv, start_utc=datetime.now(timezone.utc).isoformat())
        with (out / (label + '.stdout')).open('wb') as stdout, (out / (label + '.stderr')).open('wb') as stderr:
            completed = subprocess.run(argv, stdout=stdout, stderr=stderr)
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        row.update(exit=completed.returncode, expected_exit=expected,
                   wall_seconds=time.monotonic() - start,
                   user_cpu_seconds=after.ru_utime - before.ru_utime,
                   system_cpu_seconds=after.ru_stime - before.ru_stime,
                   end_utc=datetime.now(timezone.utc).isoformat())
        commands.append(row)
        (out / 'commands.json').write_text(json.dumps(commands, indent=2) + '\n')
        require(completed.returncode == expected, label + ': unexpected exit')
        return (out / (label + '.stderr')).read_text()

    cases = [('dry', 'dry-snow/dry-uninterrupted', ('case.run', 'input.json')),
             ('snow', 'dry-snow/snow-uninterrupted', ('case.run', 'two-day-modeled-v2.json')),
             ('wheat-limited', 'wheat-limited', ('case.run', 'input.json')),
             ('wheat-sufficient', 'wheat-sufficient', ('case.run', 'input.json'))]
    for label, relative, names in cases:
        baseline = protected / 'protected' / relative
        expected = daily(baseline)
        require(len(expected) == 4, label + ': expected exactly two public days and manifests')
        inputs = {name: sha(baseline / name) for name in names}
        arms = []
        for suffix in ('uninterrupted', 'restart'):
            arm = out / (label + '-' + suffix)
            arm.mkdir()
            for name in names:
                shutil.copy2(baseline / name, arm / name)
            arms.append(arm)
        uninterrupted, restarted = arms
        run(label + '-uninterrupted', uninterrupted)
        require(daily(uninterrupted) == expected, label + ': CLI/worker public bytes differ')
        stderr = run(label + '-stop', restarted, ['--supplied-native-stop-after-commit'])
        receipts = []
        for line in stderr.splitlines():
            if line.startswith('{'):
                value = json.loads(line)
                if value.get('schema') == 'openwepp.supplied-native-checkpoint-ready-v1':
                    receipts.append(value)
        require(len(receipts) == 1, label + ': missing external checkpoint receipt')
        receipt = receipts[0]
        (out / (label + '-trusted-receipt.json')).write_text(json.dumps(receipt, indent=2) + '\n')
        checkpoints = list(restarted.glob('native-days/*/lane-000/day-1.restart.json'))
        require(len(checkpoints) == 1, label + ': missing checkpoint')
        checkpoint = checkpoints[0]
        digest = receipt['checkpoint_sha256']
        require(sha(checkpoint) == digest, label + ': untrusted checkpoint digest')
        require(not list(restarted.glob('native-days/*/lane-000/day-2*')), label + ': successor ran before stop')
        prefix = daily(restarted)
        extra = ['--supplied-native-resume', str(checkpoint), '--supplied-native-checkpoint-sha256', digest]
        stopped_snapshot = snapshot(restarted)
        bad_digest = [*extra[:-1], 'not-a-sha256']
        rejection = run(label + '-malformed-digest', restarted, bad_digest, expected=1)
        require('CLIHILL-E-020' in rejection, label + ': malformed digest did not reach canonical child admission')
        require(snapshot(restarted) == stopped_snapshot, label + ': malformed digest mutated committed files')
        run(label + '-resume', restarted, extra)
        require(daily(restarted) == expected, label + ': restart public bytes differ')
        require(all(sha(restarted / name) == value for name, value in prefix.items()), 'Committed prefix changed')
        completed_snapshot = snapshot(restarted)
        rejection = run(label + '-completed-replay', restarted, extra, expected=1)
        require('restart_completed' in rejection, label + ': wrong replay failure')
        require(snapshot(restarted) == completed_snapshot, label + ': replay mutated committed files')
        for arm in arms:
            require({name: sha(arm / name) for name in names} == inputs, label + ': input changed')
            require((arm / 'output/openwepp_hillslope_run_manifest.json').is_file(), label + ': missing public manifest')
        results.append(dict(case=label, inputs=inputs, daily=expected,
                            cli_worker_bytes_equal=True, fresh_process_restart_equal=True,
                            completed_replay_rejected_without_mutation=True))
        (out / 'results.json').write_text(json.dumps(results, indent=2) + '\n')
    require(sha(driver) == identity['driver_sha256'] and sha(record_path) == identity['build_record_sha256'], 'Driver/build record changed')
    require({name: sha(path) for name, path in binaries.items()} == identity['binaries'], 'Binary changed')
    require(subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip() == head, 'HEAD changed')
    require(not subprocess.check_output(['git', 'diff', 'HEAD', '--binary']), 'Tracked source changed')
    (out / 'summary.json').write_text(json.dumps(dict(status='PASS', scope='runner/restart byte comparisons only', results=results), indent=2) + '\n')


if __name__ == '__main__':
    main()
