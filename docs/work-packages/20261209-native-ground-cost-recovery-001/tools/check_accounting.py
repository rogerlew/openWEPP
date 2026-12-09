"""Verify frozen replay identity and describe observational work accounting."""
import argparse
import copy
import math
import gzip
import hashlib
import json
from pathlib import Path
from analyze_trace import analyze, require
from run_accounting import PACKAGE, PRIOR, FREEZE, validate, digest


def raw_path(mode):
    plain = PACKAGE / 'artifacts' / (mode + '.jsonl')
    return plain if plain.exists() else plain.with_suffix('.jsonl.gz')


def raw_digest(path):
    opener = gzip.open if path.suffix == '.gz' else open
    with opener(path, 'rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def verify(mode):
    frozen = validate()
    r = json.loads((PACKAGE / 'artifacts' / (mode + '.run.json')).read_text())
    name, argument = frozen['runs'][mode]
    require(r['argv'] == [str(PACKAGE / 'artifacts' / name), str(PRIOR / 'inputs/candidate-protocol.json'), argument], 'run argv')
    require(r['mode'] == mode and r['exit_code'] == 0 and r['postrun_identity_failure'] is None, 'run execution')
    require(r['freeze_sha256'] == digest(FREEZE), 'freeze receipt')
    require(raw_digest(raw_path(mode)) == r['raw_sha256'], 'raw receipt')
    return r


def validate_counts(d, cats, committed):
    values = [d['accepted_steps'], d['proposal_rejections'], d['lte_rejections'],
              d['inverse_evaluations'], *d['rejection_classes'].values()]
    require(all(type(v) is int and v >= 0 for v in values), 'nonnegative integer accounting counters')
    require(committed <= d['accepted_steps'] <= cats['proposal']['calls'], 'accepted/proposal accounting')
    require(sum(d['rejection_classes'].values()) == d['proposal_rejections'] + d['lte_rejections'], 'rejection accounting')
    require(d['accepted_steps'] > 0, 'expected nonempty retained case')


def self_test():
    control = {'accepted_steps': 10, 'proposal_rejections': 3, 'lte_rejections': 1,
               'inverse_evaluations': 70, 'rejection_classes': {'vapor': 3, 'lte': 1}}
    cats = {'proposal': {'calls': 14}}
    validate_counts(control, cats, 8)
    for mutate in (lambda d: d.update(accepted_steps=15),
                   lambda d: d['rejection_classes'].update(vapor=-1, lte=5),
                   lambda d: d.update(proposal_rejections=3.0)):
        bad = copy.deepcopy(control); mutate(bad)
        try:
            validate_counts(bad, cats, 8)
        except ValueError:
            continue
        raise ValueError('malformed accounting admitted')
    return {'status': 'PASS', 'checks': ['valid partial-prefix accounting', 'inflated accepted count rejected',
                                       'negative cancelling class rejected', 'noninteger total rejected']}


def check():
    receipts = {name: verify(name) for name in ('control', 'instrumented', 'accounting')}
    expected = json.loads((PACKAGE / 'inputs/retrospective.json').read_text())['raw_uncompressed_sha256']
    require(receipts['control']['raw_sha256'] == receipts['instrumented']['raw_sha256'] == expected, 'exact prior/control/instrumented correctness identity')
    retained = analyze()['cases']
    prior_cost = json.loads((PRIOR / 'artifacts/candidate-timing-summary.json').read_text())['cases']
    path = raw_path('accounting')
    opener = gzip.open if path.suffix == '.gz' else open
    with opener(path, 'rt') as stream:
        rows = [json.loads(line) for line in stream if line.strip()]
    require(len(rows) == 4 and {r['case_id'] for r in rows} == set(retained), 'accounting case matrix')
    result = {}
    for r in rows:
        case = r['case_id']; old = retained[case]; d = r['diagnostics']
        require(r['record_kind'] == 'diagnostic_accounting' and r['schema_version'] == 1, 'accounting schema')
        require(r['execution_mode'] == 'diagnostics_trace_off' and r['trace_enabled'] is False, 'accounting mode')
        require(r['status'] == old['terminal_status'], 'terminal status drift')
        require(r['completed_intervals'] == old['completed_hours'] and r['completed_s'] == old['completed_hours'] * 3600, 'completed support drift')
        committed = old['accepted_steps_in_committed_prefix']
        cats = {c['name']: c for c in d['categories']}
        require(len(cats) == len(d['categories']), 'duplicate categories')
        for c in cats.values():
            require(type(c['calls']) is int and c['calls'] >= 0 and type(c['inclusive_wall_ns']) is int and c['inclusive_wall_ns'] >= 0, 'category count/time')
            require(c['exclusive_wall_ns'] is None, 'exclusive time is not measured')
        validate_counts(d, cats, committed)
        wall = r['trajectory_wall_ns']
        calibration = r['scope_overhead_calibration']
        require(type(wall) is int and wall > 0, 'trajectory wall time')
        require(calibration['scope_pairs'] == 10000 and type(calibration['wall_ns']) is int and calibration['wall_ns'] >= 0 and calibration['correction_applied'] is False, 'scope overhead observation')
        require(all(c['inclusive_wall_ns'] <= wall for c in cats.values()), 'category exceeds nonrecursive enclosing trajectory')
        require(isinstance(d['minimum_attempted_support_s'], (float, int)) and math.isfinite(d['minimum_attempted_support_s']) and d['minimum_attempted_support_s'] >= 0, 'minimum attempted support')
        require('overlap' in d['timer_semantics'] or 'not be summed' in d['timer_semantics'], 'inclusive semantics')
        if case == 'dry_warm':
            require(d['root_failure'] == 'advance:nonadvancing_support' and d['last_rejection'] is not None, 'unmasked dry terminal diagnostic')
        if case == 'freeze_thaw':
            require(isinstance(d['root_failure'], str) and d['root_failure'].startswith('dense_cubic_roots:'), 'dense helper subtype diagnostic')
        n = cats['advance']['calls']
        require(n == r['completed_intervals'] + (r['status'] != 'SUCCESS'), 'advance attempts')
        require(cats['proposal']['calls'] == cats['probe']['calls'], 'probe/proposal calls')
        record = {'status': r['status'], 'completed_intervals': r['completed_intervals'],
                  'committed_accepted_steps': committed, 'internal_accepted_steps': d['accepted_steps'],
                  'uncommitted_accepted_steps': d['accepted_steps'] - committed,
                  'rejection_classes': d['rejection_classes'], 'last_rejection': d['last_rejection'],
                  'root_failure': d['root_failure'], 'minimum_attempted_support_s': d['minimum_attempted_support_s'],
                  'trajectory_observational_wall_ns': wall, 'scope_overhead_calibration': calibration,
                  'inclusive_category_fractions_of_observational_wall': {name: c['inclusive_wall_ns']/wall for name, c in cats.items()},
                  'categories': list(cats.values()), 'inverse_evaluations': d['inverse_evaluations'],
                  'proposal_calls_per_internal_accepted_step': cats['proposal']['calls'] / d['accepted_steps']}
        if r['status'] == 'SUCCESS':
            require(r['failure'] is None and not r['failed_interval_work'] and d['accepted_steps'] == committed, 'successful support')
            required_factor = prior_cost[case]['cpu_us_per_completed_ground_day']['median'] / (500 if case == 'frozen_ground' else 250)
            record.update(successful_complete_days=7, required_cpu_speedup_from_prior=required_factor,
                          required_fraction_of_prior_cpu_removed=1-1/required_factor,
                          rhs_calls_per_day=cats['rhs']['calls']/7, inverse_calls_per_day=cats['soil_inverse']['calls']/7)
        else:
            require(r['failed_interval_work'] and r['failure']['rollback_equal'], 'failed interval rollback')
            record['successful_complete_days_for_cost'] = 0
        result[case] = record
    return {'status': 'PASS_DIAGNOSTIC_EQUIVALENCE_AND_ACCOUNTING',
            'scientific_qualification': 'UNCHANGED_NOT_QUALIFIED', 'cpu_qualification': 'NOT_MEASURED',
            'scope': 'single observational replay; inclusive nested wall times overlap and include instrumentation overhead; no sum, CPU attribution, lower-bound or speedup forecast',
            'correctness_uncompressed_sha256': expected, 'cases': result}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    print(json.dumps(self_test() if args.self_test else check(), indent=2))
