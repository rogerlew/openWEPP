"""Execute frozen linear witnesses and compare candidate to independent Decimal math."""
import argparse
import hashlib
import json
import math
import subprocess
import tempfile
from pathlib import Path
from linear_reference import reconstruct, self_check

P = Path(__file__).resolve().parents[1]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('binary', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    self_check()
    binary = args.binary.resolve()
    frozen = P/'inputs/linear.json'
    protocol = json.loads(frozen.read_text())
    identities = {str(p): digest(p) for p in (binary, frozen, Path(__file__), P/'tools/linear_reference.py')}
    args.output.mkdir(parents=True, exist_ok=False)
    rows = []
    with tempfile.TemporaryDirectory(prefix='radau-linear-') as tmp:
        case_path = Path(tmp)/'case.json'
        for case in protocol['cases']:
            candidate_input={key:case[key] for key in ('case_id','h','a','b','k_receipts','c_receipts','y0','a0')}
            case_path.write_text(json.dumps(candidate_input, sort_keys=True)+'\n')
            proc = subprocess.run([str(binary), 'linear-eval', '--input', str(case_path)], capture_output=True, text=True)
            raw = {'case_id': case['case_id'], 'input_sha256': digest(case_path), 'exit': proc.returncode,
                   'stdout': proc.stdout, 'stderr': proc.stderr}
            with (args.output/'raw.jsonl').open('a') as out:
                out.write(json.dumps(raw)+'\n')
            row = {'case_id': case['case_id'], 'family': case['family']}
            try:
                if proc.returncode:
                    raise ValueError('candidate nonzero exit')
                result = json.loads(proc.stdout)
                if result.get('error'):
                    raise ValueError('candidate typed failure: '+str(result['error']))
                for key in ('high_y','raw_defect_y','estimated_error_y'):
                    if len(result[key])!=5:raise ValueError('invalid physical cardinality '+key)
                for key in ('passive_receipts','raw_defect_passive','estimated_error_passive'):
                    if len(result[key])!=len(case['a0']):raise ValueError('invalid passive cardinality '+key)
                ref80, ref120 = reconstruct(case, 80), reconstruct(case, 120)
                actual = {'high': result['high_y']+result['passive_receipts'],
                          'defect': result['raw_defect_y']+result['raw_defect_passive'],
                          'estimate': result['estimated_error_y']+result['estimated_error_passive']}
                start = case['y0']+case['a0']
                exact = list(map(float, ref120['exact']))
                scales = [1e-6+1e-3*max(abs(x), abs(y)) for x,y in zip(start,exact,strict=True)]
                uncertainty = max(float(abs(x-y))/s for key in ('exact','high','defect','estimate') for x,y,s in zip(ref80[key],ref120[key],scales,strict=True))
                if uncertainty > 1e-8:
                    raise ValueError('unresolved reference')
                algebra = 0.0
                for key, values in actual.items():
                    if len(values) != len(start) or not all(math.isfinite(x) for x in values):
                        raise ValueError('invalid output shape/nonfinite')
                    # Roundoff-only algebra check; unrelated to physical accuracy targets.
                    for x,y in zip(values,ref120[key],strict=True):
                        algebra = max(algebra, abs(x-float(y))/(1e-10+2e-10*max(abs(x),abs(float(y)))))
                eta = max(abs(x)/s for x,s in zip(actual['estimate'],scales,strict=True))
                error = max(abs(x-y)/s for x,y,s in zip(actual['high'],exact,scales,strict=True))
                row.update(eta=eta, error=error, gain=eta/error if error else None,
                           reference_uncertainty=uncertainty, algebra_normalized=algebra,
                           false_admission=eta<=1 and error>1+1e-8,
                           execution=('UNRESOLVED_ADMISSION' if eta<=1 and 1-1e-8<=error<=1+1e-8 else 'PASS') if algebra<=1 else 'FAIL_ALGEBRA')
            except (ValueError, KeyError, ArithmeticError, TypeError) as exc:
                row.update(execution='FAIL', reason=str(exc))
            rows.append(row)
    unchanged = all(digest(Path(p)) == value for p,value in identities.items())
    execution = unchanged and all(row['execution']=='PASS' for row in rows)
    summary = {'identities': identities, 'identities_unchanged': unchanged, 'cases': len(rows),
               'execution': 'PASS' if execution else 'FAIL',
               'false_admissions': sum(row.get('false_admission',False) for row in rows),
               'rows': rows}
    summary['scientific_outcome'] = ('FINITE_WITNESS_PASS' if summary['false_admissions']==0 else 'DIVERGES') if execution else 'NOT_EVALUATED'
    (args.output/'summary.json').write_text(json.dumps(summary, indent=2)+'\n')
    print(json.dumps({key:value for key,value in summary.items() if key not in ('rows','identities')}))
    return 0 if execution else 1


if __name__ == '__main__':
    raise SystemExit(main())
