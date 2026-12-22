#!/usr/bin/env python3
"""Execute prescribed native receiver admission mutations on copied fixtures."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inventory(root):
    return {str(p.relative_to(root)): sha(p) for p in sorted(root.rglob('*')) if p.is_file()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('watershed', type=Path)
    parser.add_argument('hill', type=Path)
    parser.add_argument('build_record', type=Path)
    parser.add_argument('destination', type=Path)
    parser.add_argument('--case', action='append', dest='selected_cases')
    parser.add_argument('--bundle', type=Path)
    args = parser.parse_args()
    here = Path(__file__).resolve().parent
    source = args.bundle or here.parent / 'inputs'
    out = args.destination.resolve()
    out.mkdir(parents=True, exist_ok=False)
    before = inventory(source)
    cases = []

    def profile_case(name, field, value, error='CLIWAT-E-050'):
        cases.append(dict(name=name, kind='profile', field=field, value=value, error=error))

    for field, value in [('xks_m_s', 0.001), ('xsm_m', 0.0),
                         ('depression_storage_m', 0.01), ('cbase_m3_s_m2', 0.001),
                         ('start_utc', '1990-05-08T00:00:00Z'),
                         ('end_utc_exclusive', '1990-05-12T00:00:00Z'),
                         ('hillslope_id', 2), ('channel_id', 2), ('structure_element_id', 3)]:
        profile_case(field, field, value)
    profile_case('negative_zero_xks', 'xks_m_s', -0.0)
    profile_case('bed_area', 'channel_bed_area_m2', 11.0, 'CLIWAT-E-051')
    profile_case('foreign_run', 'native_run_id', 2026122199, 'CLIWAT-E-051')
    for field in ('p_m', 'plaint_m', 'resint_m', 'snowmelt_m', 'irrigation_m',
                  'evaporation_m', 'condensation_m'):
        cases.append(dict(name='nonzero_' + field, kind='day', field=field,
                          value=0.001, error='CLIWAT-E-050'))
    cases += [dict(name='extra_source', kind='extra_source', error='CLIWAT-E-050'),
              dict(name='stale_source_digest', kind='stale_source', error='CLIWAT-E-050')]
    # Zero-based exact line/token positions in the frozen, digest-bound source.
    for name, line, token, original, value in [
        ('ipeak', 2, 0, '3', '4'), ('ishape', 7, 0, '2', '3'), ('icntrl', 8, 0, '1', '2'),
        ('ienslp', 9, 0, '1', '2'), ('flgout', 10, 0, '0', '1'),
        ('chnz', 11, 0, '1.0', '1.1'), ('chnnbr', 11, 1, '0.04', '0.03'),
        ('chnn', 12, 0, '0.04', '0.05'), ('chnk', 12, 1, '0.0', '0.001'),
        ('negative_zero_chnk', 12, 1, '0.0', '-0.0'),
        ('chntcr', 12, 2, '19.0', '20.0'), ('chnedm', 12, 3, '0.0', '0.01'),
        ('chneds', 12, 4, '0.0', '0.01'), ('ctlslp', 13, 0, '0.02', '0.03'),
        ('ctlz', 13, 1, '1.0', '1.1'), ('ctln', 13, 2, '0.04', '0.05'),
    ]:
        cases.append(dict(name=name, kind='source', file='receiver.chn', line=line,
                          token=token, original=original, value=value, error='CLIWAT-E-051'))
    for name, line, token, original, value in [
        ('dtchr', 0, 1, '600', '300'),
        ('parsed_cbase', 1, 0, '0.0', '0.001'),
    ]:
        cases.append(dict(name=name, kind='source', file='chan.inp', line=line,
                          token=token, original=original, value=value, error='CLIWAT-E-051'))
    if args.selected_cases:
        wanted = set(args.selected_cases)
        if wanted - {case['name'] for case in cases}:
            raise RuntimeError('Unknown selected mutation')
        cases = [case for case in cases if case['name'] in wanted]
    shutil.copy2(Path(__file__), out / 'driver.executed.py')
    (out / 'planned-cases.json').write_text(json.dumps(cases, indent=2) + '\n')
    results = []
    for case in cases:
        root = out / case['name']
        root.mkdir()
        bundle = root / 'fixture'
        shutil.copytree(source, bundle)
        profile_path = bundle / 'receiver/receiver.json'
        profile = json.loads(profile_path.read_text())
        if case['kind'] == 'profile':
            profile[case['field']] = case['value']
        elif case['kind'] == 'day':
            profile['days'][0][case['field']] = case['value']
        elif case['kind'] == 'extra_source':
            profile['sources']['unexpected.source'] = '0' * 64
        elif case['kind'] == 'stale_source':
            profile['sources']['receiver.sol'] = '0' * 64
        else:
            path = bundle / 'receiver' / case['file']
            lines = path.read_text().splitlines()
            tokens = lines[case['line']].split()
            if tokens[case['token']] != case['original']:
                raise RuntimeError(f'Frozen source position changed: {case}')
            tokens[case['token']] = case['value']
            lines[case['line']] = ' '.join(tokens)
            path.write_text('\n'.join(lines) + '\n')
            profile['sources'][case['file']] = sha(path)
        profile_path.write_text(json.dumps(profile, indent=2, allow_nan=False) + '\n')
        argv = [sys.executable, str(here / 'run-bundle.py'), str(args.watershed),
                str(args.build_record), str(bundle), 'watershed/case.run', str(root / 'execution'),
                '--hill-binary', str(args.hill), '--argument=--policy', '--argument=compat']
        with (root / 'driver.stdout').open('wb') as stdout, (root / 'driver.stderr').open('wb') as stderr:
            command = subprocess.run(argv, stdout=stdout, stderr=stderr)
        run = json.loads((root / 'execution/result.json').read_text())
        stderr = (root / 'execution/stderr').read_text()
        passed = command.returncode != 0 and run['exit'] != 0 and run['execution_identity_unchanged'] and case['error'] in stderr
        results.append(dict(case=case, argv=argv, status='PASS_EXPECTED_REJECTION' if passed else 'FAIL',
                            execution_exit=run['exit'], stderr=stderr, wall_seconds=run['wall_seconds']))
        (out / 'results.json').write_text(json.dumps(results, indent=2) + '\n')
        print(case['name'], results[-1]['status'], flush=True)
    unchanged = before == inventory(source)
    (out / 'summary.json').write_text(json.dumps(dict(
        scope='receiver profile/source admission mutations only; not HBP/restart or package qualification',
        source_inputs_unchanged=unchanged, cases=len(results),
        passed=sum(row['status'] == 'PASS_EXPECTED_REJECTION' for row in results)), indent=2) + '\n')
    raise SystemExit(0 if unchanged and all(row['status'] == 'PASS_EXPECTED_REJECTION' for row in results) else 1)


if __name__ == '__main__':
    main()
