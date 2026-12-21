#!/usr/bin/env python3
"""External CheckpointV4 rejection/file atomicity, not deep semantic-guard coverage."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import time

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def require(value, message):
    if not value:
        raise RuntimeError(message)

def only(root, pattern):
    paths = list(root.glob(pattern))
    require(len(paths) == 1, f'Expected one {pattern}, found {len(paths)}')
    return paths[0]

def snapshot(root):
    return {str(p.relative_to(root)): sha(p) for p in sorted(root.rglob('*')) if p.is_file()}

def main():
    ap = argparse.ArgumentParser(description=__doc__)
    for name in ('candidate', 'positive_restart', 'destination'):
        ap.add_argument(name, type=Path)
    args = ap.parse_args()
    candidate, positive, out = [p.resolve() for p in (args.candidate, args.positive_restart, args.destination)]
    evidence = json.loads((candidate / 'execution.json').read_text())
    comparison = json.loads((positive / 'comparison.json').read_text())
    candidate_identity = dict(execution_sha256=sha(candidate / 'execution.json'), base=evidence['base'], head=evidence['head'], source_diff_sha256=evidence['source_diff_sha256'], inputs={arm: evidence['arms'][arm]['inputs'] for arm in ('limited', 'sufficient')})
    comparison_sha = sha(positive / 'comparison.json')
    compare_driver = Path(__file__).resolve().with_name('compare_vegetated_restart.py')
    compare_driver_sha = sha(compare_driver)
    require(comparison.get('driver_sha256') == compare_driver_sha, 'Restart comparison used another driver')
    require(comparison.get('candidate_identity') == candidate_identity, 'Restart comparison belongs to another candidate')
    binary = candidate / 'openwepp-cli-hill'
    driver = Path(__file__).resolve()
    bs, ds = sha(binary), sha(driver)
    require(evidence['source_unchanged'] and evidence['retained_binary_unchanged'], 'Failed source freeze')
    require(bs == evidence['binary_sha256'] == comparison['binary_sha256'], 'Binary mismatch')
    require(all(evidence['arms'].get(a, {}).get('exit') == 0 for a in ('limited', 'sufficient')), 'Missing positive arm')
    require({r['arm'] for r in comparison['results']} == {'limited', 'sufficient'}, 'Missing positive restart')
    require(all(r['daily_bytes_equal'] and r['prefix_unchanged'] and r['completed_replay_rejected'] for r in comparison['results']), 'Positive restart failed')
    out.mkdir(parents=True, exist_ok=False)
    rows = []
    def save():
        (out / 'commands-results.json').write_text(json.dumps(rows, indent=2) + '\n')
    def invoke(label, run, extra):
        cmd = [str(binary), '--run-dir', str(run), '--run-file', 'case.run', '--output-dir', str(run / 'output'), '--policy', 'compat', *extra]
        start, utc = time.monotonic(), datetime.now(timezone.utc).isoformat()
        with (out / f'{label}.stdout').open('wb') as stdout, (out / f'{label}.stderr').open('wb') as stderr:
            proc = subprocess.run(cmd, cwd=Path.cwd(), stdout=stdout, stderr=stderr)
        row = dict(label=label, argv=cmd, cwd=str(Path.cwd()), start_utc=utc, end_utc=datetime.now(timezone.utc).isoformat(), wall_s=time.monotonic()-start, exit=proc.returncode, binary_sha256=bs, driver_sha256=ds)
        rows.append(row); save()
        require(sha(binary) == bs and sha(driver) == ds, 'Execution bytes changed')
        return row, (out / f'{label}.stderr').read_text()
    def resume(checkpoint, digest):
        return ['--supplied-native-resume', str(checkpoint), '--supplied-native-checkpoint-sha256', digest]
    for arm in ('limited', 'sufficient'):
        original, template = candidate / arm, out / f'{arm}-stopped'
        template.mkdir()
        for name in ('case.run', 'input.json'):
            require(sha(original / name) == evidence['arms'][arm]['inputs'][name], f'Changed {arm}/{name}')
            shutil.copy2(original / name, template / name)
        row, stderr = invoke(f'{arm}-stop', template, ['--supplied-native-stop-after-commit'])
        require(row['exit'] == 0, 'Stop failed')
        receipts = [json.loads(line) for line in stderr.splitlines() if line.startswith('{')]
        receipts = [r for r in receipts if r.get('schema') == 'openwepp.supplied-native-checkpoint-ready-v1']
        require(len(receipts) == 1, 'Missing unique external receipt')
        checkpoint = only(template, 'native-days/*/lane-000/day-1.restart.json')
        relative, trusted = checkpoint.relative_to(template), receipts[0]['checkpoint_sha256']
        require(sha(checkpoint) == trusted, 'External digest mismatch')
        require(not list(template.glob('native-days/*/lane-000/day-2*')), 'Stop consumed successor')
        (out / f'{arm}-trusted-receipt.json').write_text(json.dumps(receipts[0], indent=2) + '\n')
        control = out / f'{arm}-clone-control'; shutil.copytree(template, control)
        row, _ = invoke(f'{arm}-clone-control', control, resume(control / relative, trusted))
        require(row['exit'] == 0, 'Cloned-prefix positive control failed')
        for day in (1, 2):
            for suffix in ('json', 'manifest.json'):
                pattern = f'native-days/*/lane-000/day-{day}.{suffix}'
                require(only(control, pattern).read_bytes() == only(original, pattern).read_bytes(), 'Clone parity failed')
        for label in ('wrong-trust', 'missing-trust', 'input-bytes', 'runfile-bytes', 'prefix-sink', 'prefix-manifest', 'wrapper-source', 'wrapper-seed', 'wrapper-unknown', 'wrapper-prefix', 'wrapper-daily-version', 'wrapper-witness-missing', 'wrapper-witness-extra', 'wrapper-witness-scratch', 'wrapper-witness-endpoint'):
            run = out / f'{arm}-{label}'; shutil.copytree(template, run)
            checkpoint, digest = run / relative, trusted
            if label in ('input-bytes', 'runfile-bytes', 'prefix-sink', 'prefix-manifest'):
                path = {'input-bytes': run / 'input.json', 'runfile-bytes': run / 'case.run', 'prefix-sink': checkpoint.with_name('day-1.json'), 'prefix-manifest': checkpoint.with_name('day-1.manifest.json')}[label]
                with path.open('ab') as stream:
                    stream.write(b'\n')
            elif label.startswith('wrapper-'):
                wrapper = json.loads(checkpoint.read_text())
                require(type(wrapper['version']) is int and wrapper['version'] == 4, 'Expected CheckpointV4')
                if label == 'wrapper-source':
                    wrapper['management_sha256'] = '0' * 64
                elif label == 'wrapper-seed':
                    wrapper['next_day_seed']['water_stress'] = -0.125
                elif label == 'wrapper-unknown':
                    wrapper['unexpected_custody'] = True
                elif label == 'wrapper-prefix':
                    wrapper['published'] = []
                elif label == 'wrapper-daily-version':
                    wrapper['committed_daily']['version'] = 5
                elif label == 'wrapper-witness-missing':
                    del wrapper['committed_daily']['hydraulic_witness']
                elif label == 'wrapper-witness-extra':
                    wrapper['committed_daily']['hydraulic_witness']['unexpected'] = True
                elif label == 'wrapper-witness-scratch':
                    wrapper['committed_daily']['hydraulic_witness']['uptake']['demand_scratch_m'][0] += 0.001
                elif label == 'wrapper-witness-endpoint':
                    wrapper['committed_daily']['hydraulic_witness']['hours'][23]['thermal_post_state']['soil'][0]['liquid_kg_m2'] += 1.0
                checkpoint.write_text(json.dumps(wrapper, separators=(',', ':')) + '\n')
                digest = sha(checkpoint)
            elif label == 'wrong-trust':
                digest = '0' * 64 if trusted != '0' * 64 else 'f' * 64
            extra = resume(checkpoint, digest)
            if label == 'missing-trust':
                extra = extra[:2]
            before = snapshot(run)
            row, stderr = invoke(f'{arm}-{label}', run, extra)
            after = snapshot(run)
            row.update(before=before, after=after, files_unchanged=before == after, typed_rejection='CLIHILL-E-020' in stderr or 'CLIHILL-E-021' in stderr)
            save()
            require(row['exit'] == 1 and row['typed_rejection'] and row['files_unchanged'], f'{arm}/{label}: rejection/atomicity failed')
    require(sha(candidate / 'execution.json') == candidate_identity['execution_sha256'] and sha(positive / 'comparison.json') == comparison_sha, 'Prerequisite evidence changed')
    require(sha(compare_driver) == compare_driver_sha, 'Restart comparison driver changed')
    (out / 'result.json').write_text(json.dumps(dict(candidate_identity=candidate_identity, positive_comparison_sha256=comparison_sha, result='PASS', negative_cases=30, binary_sha256=bs, driver_sha256=ds, limits='External rejection/file atomicity only. Wrapper mutations may fail retained envelope integrity before deep semantics; core semantic mutations remain required.'), indent=2) + '\n')

if __name__ == '__main__':
    main()
