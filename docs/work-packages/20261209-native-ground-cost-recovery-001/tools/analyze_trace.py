"""Read retained accepted work; never turn failed prefixes into per-day costs."""
import collections
import gzip
import hashlib
import json
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
PRIOR = PACKAGE.parent / '20261209-native-ground-joint-method-feasibility-001'


def require(condition, message):
    if not condition:
        raise ValueError(message)

def analyze():
    root = PACKAGE.parents[2]
    identity = json.loads((PACKAGE / 'inputs/retrospective.json').read_text())
    for name, value in identity['files'].items():
        require(hashlib.sha256((root / name).read_bytes()).hexdigest() == value, 'retrospective dependency drift')
    raw = root / identity['raw_path']
    expected = identity['raw_uncompressed_sha256']
    with gzip.open(raw, 'rb') as stream:
        require(hashlib.file_digest(stream, 'sha256').hexdigest() == expected, 'raw identity drift')
    cases = {}
    with gzip.open(raw, 'rt') as stream:
        for line in stream:
            r = json.loads(line)
            case = r['case_id']
            if r['record_kind'] == 'cell_start':
                require(case not in cases, 'duplicate case')
                cases[case] = {'steps': [], 'hours': collections.Counter(), 'events': 0}
            c = cases[case]
            if r['record_kind'] == 'step':
                dt = r['trace']['dt_s']
                require(dt > 0, 'nonpositive support')
                c['steps'].append(dt)
                c['hours'][r['interval_id']] += 1
                c['events'] += len(r['trace']['event_keys'])
            elif r['record_kind'] == 'cell_end':
                require('terminal' not in c, 'duplicate terminal')
                c['terminal'] = r
    require(set(cases) == {'dry_warm', 'wet_warm', 'frozen_ground', 'freeze_thaw'}, 'case matrix')
    result = {}
    for case, c in cases.items():
        t = c['terminal']
        require(len(c['hours']) == t['interval_count'], 'completed hour count')
        dt = c['steps']
        require(abs(sum(dt) - t['completed_s']) <= 1e-5, 'completed support')
        row = {'terminal_status': t['status'], 'completed_hours': t['interval_count'],
               'accepted_steps_in_committed_prefix': len(dt), 'observed_events': c['events'],
               'minimum_accepted_step_s': min(dt),
               'steps_below_threshold_s': {str(x): sum(d < x for d in dt) for x in (1e-6, 1e-3, 1., 10.)},
               'most_steps_per_hour': c['hours'].most_common(5)}
        if t['status'] == 'SUCCESS':
            require(t['completed_s'] == 604800., 'successful seven-day support')
            row['accepted_steps_per_complete_day'] = len(dt) / 7
            row['generous_post_et_budget_ns_per_accepted_step'] = (500000 if case == 'frozen_ground' else 250000) / (len(dt) / 7)
        result[case] = row
    return {'scope': 'retained committed prefixes only; rejected work and failed interval attempts absent; no new trajectory or CPU measurement',
            'raw_sha256': expected, 'cases': result}


if __name__ == '__main__':
    print(json.dumps(analyze(), indent=2))
