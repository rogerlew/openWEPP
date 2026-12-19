#!/usr/bin/env python3
"""Later-day mutation CLI negatives; no published prefix may survive rejection.

This observes publication only. Unit tests must separately prove rejection before
native mutation. Inputs are negative copies, never replacements for frozen arms.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import resource
import shutil
import subprocess
import time

PKG = Path(__file__).resolve().parents[2]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def mutations():
    cases = []
    def put(label, path, value):
        def mutate(document):
            target = document['days'][1]
            for part in path[:-1]:
                target = target[part]
            target[path[-1]] = value
        cases.append((label, mutate))
    put('request-provider', ['requests', 23, 'provider_id'], 'foreign-provider')
    put('request-area', ['requests', 23, 'area_id'], 'foreign-area')
    put('request-support', ['requests', 23, 'start_epoch_s'], 86400)
    put('request-interval-reuse', ['requests', 23, 'interval_id'], 25)
    put('boundary-provider', ['requests', 23, 'boundary', 'provider_id'], 'foreign-provider')
    put('boundary-canopy', ['requests', 23, 'boundary', 'canopy_provider_id'], 'foreign-canopy')
    put('boundary-pai', ['requests', 23, 'boundary', 'pai_1'], 0)
    put('boundary-neutral', ['requests', 23, 'boundary', 'neutral'], False)
    put('boundary-pai-declaration-mismatch', ['requests', 23, 'boundary', 'pai_1'], 1.1)
    put('rain-provider', ['rain_receipts', 23, 'provider_id'], 'foreign-provider')
    put('rain-day', ['rain_receipts', 23, 'day_ordinal'], 0)
    put('rain-receipt-reuse', ['rain_receipts', 23, 'receipt_id'], 'r25')
    put('rain-cross-day-receipt-reuse', ['rain_receipts', 23, 'receipt_id'], 'r1')
    put('rain-mass-vs-rate', ['rain_receipts', 23, 'mass_kg_m2'], 1)
    put('rain-caloric-vs-mass', ['rain_receipts', 23, 'enthalpy_j_m2'], 1)
    put('wb14-day', ['wb14', 'identity', 'day_ordinal'], 0)
    put('wb14-tile', ['wb14', 'tile_id'], 'foreign-tile')
    put('wb14-lineage', ['wb14', 'receiver_lineage'], '')
    put('wb14-provenance', ['wb14', 'provenance', 'producer_id'], '')
    put('wb14-conductivity-domain', ['wb14', 'effective_conductivity_m_s'], -1)
    put('wb14-matric-domain', ['wb14', 'matric_potential_m'], -1)
    put('wb14-storage-domain', ['wb14', 'storage_capacity_m'], -1)
    put('wb14-depression-domain', ['wb14', 'depression_storage_capacity_m'], -1)
    put('pmet-digest', ['pmet_atmosphere', 'sidecar_sha256'], '0' * 64)
    put('pmet-association', ['pmet_atmosphere', 'management_crop_name'], 'WHEAT')
    put('pmet-coefficient-domain', ['pmet_atmosphere', 'wind10m_m_s'], -1)
    put('growth-radiation-domain', ['growth_weather', 'radiation_mj_m2'], -1)
    for label, text in (
        ('pmet-four-fields', '2\nCORN,1.20,0.55,1,default\nWHEAT,1.05,0.45,2\n'),
        ('pmet-six-fields', '2\nCORN,1.20,0.55,1,default\nWHEAT,1.05,0.45,2,cover,extra\n'),
        ('pmet-wrong-count', '3\nCORN,1.20,0.55,1,default\nWHEAT,1.05,0.45,2,cover\n'),
        ('pmet-duplicate-key', '2\nWHEAT,1.20,0.55,1,default\nWHEAT,1.05,0.45,2,cover\n'),
    ):
        def mutate(document, text=text):
            # Rehash malformed bytes on every day to isolate grammar rejection
            # from cross-day sidecar identity and digest checks.
            for day in document['days']:
                day['pmet_atmosphere']['sidecar_utf8'] = text
                day['pmet_atmosphere']['sidecar_sha256'] = hashlib.sha256(text.encode()).hexdigest()
        cases.append((label, mutate))
    return cases


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('candidate', type=Path, help='Successful frozen run_scientific.py candidate')
    parser.add_argument('destination', type=Path)
    parser.add_argument('--list', action='store_true')
    args = parser.parse_args()
    if args.list:
        print(json.dumps([label for label, _ in mutations()], indent=2))
        return
    candidate = args.candidate.resolve()
    evidence = json.loads((candidate / 'execution.json').read_text())
    if not evidence['source_unchanged'] or not evidence['retained_binary_unchanged'] or any(evidence['arms'].get(arm, {}).get('exit') != 0 for arm in ('limited', 'sufficient')):
        raise RuntimeError('Both frozen positive controls must succeed before negative evidence')
    binary = candidate / 'openwepp-cli-hill'
    binary_sha = sha(binary)
    if binary_sha != evidence['binary_sha256']:
        raise RuntimeError('Candidate binary changed')
    source = candidate / 'limited'
    for name in ('input.json', 'case.run'):
        if sha(source / name) != evidence['arms']['limited']['inputs'][name]:
            raise RuntimeError('Positive control input changed')
    original = json.loads((source / 'input.json').read_text())
    out = args.destination.resolve()
    out.mkdir(parents=True, exist_ok=False)
    records = []
    failed = False
    for label, mutate in mutations():
        run = out / label
        run.mkdir()
        value = copy.deepcopy(original)
        mutate(value)
        (run / 'input.json').write_text(json.dumps(value, indent=2) + '\n')
        shutil.copy2(source / 'case.run', run / 'case.run')
        command = [str(binary), '--run-dir', str(run), '--run-file', 'case.run', '--output-dir', str(run / 'output'), '--policy', 'compat']
        start = time.monotonic()
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        with (run / 'stdout.log').open('wb') as stdout, (run / 'stderr.log').open('wb') as stderr:
            result = subprocess.run(command, stdout=stdout, stderr=stderr)
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        publication = sorted(str(path.relative_to(run)) for path in run.glob('native-days/**/*') if path.is_file())
        final_manifest = (run / 'output/openwepp_hillslope_run_manifest.json').exists()
        reason = (run / 'stderr.log').read_text()
        typed_rejection = 'CLIHILL-E-020' in reason or 'CLIHILL-E-021' in reason
        passed = typed_rejection and result.returncode == 1 and not publication and not final_manifest and sha(binary) == binary_sha
        records.append(dict(label=label, argv=command, cwd=str(Path.cwd()), input_sha256=sha(run/'input.json'), binary_sha256=binary_sha, exit=result.returncode, typed_stderr=reason, published_files=publication, final_manifest_exists=final_manifest, passed=passed, wall_s=time.monotonic()-start, user_cpu_s=after.ru_utime-before.ru_utime, system_cpu_s=after.ru_stime-before.ru_stime))
        (out / 'results.json').write_text(json.dumps(records, indent=2) + '\n')
        if not passed:
            failed = True
            break
    print(json.dumps(dict(passed=not failed, cases_run=len(records), planned_cases=len(mutations()), limits='Publication negative only; inspect typed stderr reason and separate pre-mutation unit evidence')))
    raise SystemExit(1 if failed else 0)


if __name__ == '__main__':
    main()
