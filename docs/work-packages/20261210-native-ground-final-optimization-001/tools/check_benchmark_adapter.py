"""Actual short-trajectory adapter controls; no day cost or accuracy claim."""
import argparse
import copy
import json
from pathlib import Path
import subprocess

from freeze import P, sha
from metrics import require


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('binary', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    binary = args.binary.resolve()
    args.output.mkdir(exist_ok=False)
    seed_path = P / 'artifacts/development-day-boundary.json'
    seed = json.loads(seed_path.read_text())
    seed['case_id'] = 'benchmark_adapter_ten_seconds'
    seed['trace'] = False
    seed['forcing'] = seed['forcing'][:1]
    seed['forcing'][0]['duration_s'] = 10.0
    sources = [binary, seed_path, Path(__file__), *sorted((P / 'prototype').rglob('*.rs')),
               *sorted((P / 'prototype').rglob('Cargo.*'))]
    identities = {str(p.resolve()): sha(p) for p in sources}
    (args.output / 'source-identities.json').write_text(json.dumps(identities, indent=2)+'\n')

    def run(label, inp, n):
        path = args.output / (label + '-input.json')
        path.write_text(json.dumps(inp, allow_nan=False)+'\n')
        proc = subprocess.run([str(binary), 'trajectory-bench', '--input', str(path),
                               '--iterations', str(n)], capture_output=True, text=True)
        (args.output / (label + '.json')).write_text(proc.stdout)
        (args.output / (label + '.stderr')).write_text(proc.stderr)
        require(proc.returncode == 0 and not proc.stderr, 'adapter process failure')
        row = json.loads(proc.stdout)
        require(row['iterations'] == n and row['case_id'] == inp['case_id'], 'lineage')
        require(all(type(row[k]) is int and row[k] >= 0 for k in ('cpu_ns', 'wall_ns'))
                and row['wall_ns'] > 0, 'clocks')
        return row

    one = run('one', seed, 1)
    two = run('two', seed, 2)
    require(one['status'] == two['status'] == 'SUCCESS', 'actual short trajectory failed')
    require(one['completed_days'] == two['completed_days'] == 0, 'partial trajectory labeled day')
    require(one['work']['committed_s'] == 10.0 and two['work']['committed_s'] == 20.0, 'duration aggregate')
    require(one['work']['elementary_solves'] > 0, 'no actual solve')
    require(one['work'].keys() == two['work'].keys(), 'work schema drift')
    require(all(two['work'][k] == 2 * v for k, v in one['work'].items()), 'work not aggregated')
    require(isinstance(one['output_digest'], str) and len(one['output_digest']) == 16
            and one['output_digest'] == two['output_digest'], 'last-output digest drift')

    bad = copy.deepcopy(seed)
    bad['z0'][0] = -1.0
    failure = run('typed-failure', bad, 2)
    require(failure['status'] == 'TYPED_FAILURE' and failure['completed_days'] == 0
            and failure['output_digest'] is None, 'failed run published success')
    payload = failure['failure']['NumericalFailure']
    require(payload['rollback'] is True and payload['attempted_work'] == failure['work'], 'failure work/rollback')
    require(failure['work']['stage_evaluations'] == 1
            and failure['work']['elementary_solves'] == 0
            and failure['work']['committed_s'] == 0, 'initial failed-stage accounting')
    require(all(sha(Path(p)) == value for p, value in identities.items()), 'source drift')
    result = {'status': 'PASS', 'scope': 'Actual ten-second n=1/n=2 aggregate/digest and typed-failure controls; not a day benchmark',
              'binary_sha256': sha(binary)}
    (args.output / 'summary.json').write_text(json.dumps(result, indent=2)+'\n')
    print(json.dumps(result))


if __name__ == '__main__':
    main()
