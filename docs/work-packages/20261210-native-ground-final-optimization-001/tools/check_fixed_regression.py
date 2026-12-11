"""Exact historical fixed-support regression; no adaptive qualification claim."""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import subprocess
import sys

P = Path(__file__).resolve().parents[1]
ROOT = P.parents[2]
OLD = P.parent / '20261209-native-ground-radau-optimization-001'
# This executable intentionally imports the historical auditor and its dependencies.
sys.path.insert(0, str(OLD / 'tools'))
import run_supports as historical


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def require(ok, message):
    if not ok:
        raise ValueError(message)


def historical_view(output):
    result = copy.deepcopy(output)
    for stage in result['stage_outputs']:
        # New diagnostic metadata is the sole permitted schema extension.
        stage.pop('selected_regimes', None)
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('binary', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    binary = args.binary.resolve()
    args.output.mkdir(parents=True, exist_ok=False)
    raw_path = args.output / 'raw.jsonl'
    raw_path.touch(exist_ok=False)
    cases_path = OLD / 'inputs/cases.json'
    old_raw = OLD / 'artifacts/candidate-run/raw.jsonl'
    templates = json.loads(cases_path.read_text())['cases']
    prior = [json.loads(line) for line in old_raw.read_text().splitlines()]
    require(len(prior) == len(templates) == 13, 'case cardinality')
    require([r['case_id'] for r in prior] == [r['case_id'] for r in templates], 'case inventory/order')
    sources = [binary, cases_path, old_raw, Path(__file__).resolve(),
               *sorted((P / 'prototype').rglob('*.rs')),
               *sorted((P / 'prototype').rglob('Cargo.*'))]
    # Bind the historical auditor's imported physics and protocol dependencies.
    sources += [Path(m.__file__).resolve() for m in list(sys.modules.values())
                if getattr(m, '__file__', None) and
                str(P.parent) in str(Path(m.__file__).resolve())]
    sources += [P.parents[2] / name for name in historical.R.physics.IDENTITIES]
    identities = {str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path): sha(path)
                  for path in set(sources)}
    (args.output / 'source-identities.json').write_text(json.dumps(identities, indent=2)+'\n')
    completed = {}
    results = []
    for template, baseline in zip(templates, prior, strict=True):
        case = copy.deepcopy(template)
        name = case['case_id']
        row = {'case_id': name}
        try:
            if 'start_from_case' in case:
                left = completed[case['start_from_case']]
                require(left['physical_admission'] == 'Admitted', 'chain source not admitted')
                case['z0'] = left['endpoint_z']
            payload = args.output / (name + '.json')
            payload.write_text(json.dumps(case, allow_nan=False)+'\n')
            require(sha(payload) == baseline['input_sha256'], 'historical input binding')
            proc = subprocess.run([str(binary), 'support-eval', '--input', str(payload.resolve())],
                                  capture_output=True, text=True)
            raw = {'case_id': name, 'input_sha256': sha(payload), 'exit': proc.returncode,
                   'stdout': proc.stdout, 'stderr': proc.stderr}
            with raw_path.open('a') as stream:
                stream.write(json.dumps(raw)+'\n')
            require(proc.returncode == baseline['exit'] == 0 and not proc.stderr, 'execution status/stderr')
            out = json.loads(proc.stdout)
            require(historical_view(out) == json.loads(baseline['stdout']), 'historical output changed')
            row['audit'] = historical.audit(case, out)
            completed[name] = out
            row['status'] = 'PASS'
        except (ValueError, KeyError, TypeError) as error:
            row.update(status='FAIL', reason=str(error))
        results.append(row)
    unchanged = all(sha(ROOT / path) == identity for path, identity in identities.items())
    report = {'status': 'PASS' if unchanged and all(r['status'] == 'PASS' for r in results) else 'FAIL',
              'cases': results, 'source_unchanged': unchanged,
              'raw_sha256': sha(raw_path), 'binary_sha256': sha(binary),
              'scope': 'Historical fixed-support regression only; not adaptive accuracy or day qualification'}
    (args.output / 'summary.json').write_text(json.dumps(report, indent=2)+'\n')
    print(json.dumps(report))
    return 0 if report['status'] == 'PASS' else 1


if __name__ == '__main__':
    sys.exit(main())
