"""Compare candidate endpoints/phase totals with the pre-existing reference square.

This is not a stage-physics or conservation validator. Those obligations belong
in check_candidate.py. No producer implementation is imported here.
"""
import argparse
import copy
import hashlib
import importlib.util
import json
import sys
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
PRIOR = PACKAGE.parent / '20261208-native-coupled-consumer-admission-001'
REFERENCE_SHA = '839dcc11bd53eaac1a5aa12fcfc979268e7c14627bfdb896ddbdf048012cbb0c'


def require(ok, message):
    if not ok:
        raise ValueError(message)


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    loaded = importlib.util.module_from_spec(spec)
    sys.modules[name] = loaded
    spec.loader.exec_module(loaded)
    return loaded


BOUND_REFERENCES = {
    'inputs/protocol.json': 'fb03788cc2dd9896a1fc946dc59904735b3ae66cd4e7b283664e248045589f1f',
    'artifacts/independent_ground_reconstruction.py': 'da8bba775fc70a7e1c6a586bd5d531deca12a0d5b29cd4de9daa400af6b61fe0',
    'artifacts/independent_hourly_phase_screen.py': '521af2f32e1bf3d140911e65c3050e1287ea2ec732b0a56c7006c290269c9f83',
}
for relative, expected in BOUND_REFERENCES.items():
    require(hashlib.sha256((PRIOR/relative).read_bytes()).hexdigest() == expected,
            'frozen reference dependency drift: '+relative)

GROUND = module('prior_ground_independent', PRIOR/'artifacts/independent_ground_reconstruction.py')
PHASE = module('prior_phase_independent', PRIOR/'artifacts/independent_hourly_phase_screen.py')
PROTOCOL = json.loads((PRIOR/'inputs/protocol.json').read_text())


def collect(records, compacted=False):
    cells = {}
    active = None
    interval = None
    events = []
    steps = 0
    for row in records:
        key = (row['case_id'], row['profile_id'])
        kind = row['record_kind']
        if kind == 'cell_start':
            require(active is None and key not in cells, 'duplicate/nested cell')
            cells[key] = {'status':'RUNNING', 'intervals':[], 'seed':row['seed']}
            active = key
        else:
            require(key == active, 'record outside active cell')
            cell = cells[key]
            if kind == 'interval_start':
                require(interval is None, 'nested interval')
                interval = row['interval_id']
                require(interval == len(cell['intervals'])+1, 'noncontiguous interval')
                require(row['start_s'] == 3600*(interval-1) and row['duration_s'] == 3600, 'wrong interval support')
                events = []; steps = 0
            elif kind in ('step','observed_event'):
                require(interval is not None and row['interval_id'] == interval, 'event/step identity')
                if kind == 'observed_event':
                    require(compacted, 'candidate cannot substitute compacted event records for steps')
                    trace = row
                else:
                    trace = row['trace']; steps += 1
                if trace['event_keys']:
                    events.append({'event_keys':trace['event_keys'], 'event_time_s':trace['event_time_s']})
            elif kind == 'interval_end':
                require(interval is not None and row['interval_id'] == interval, 'endpoint identity')
                require(row['completed_s'] == 3600*interval, 'incomplete endpoint support')
                if not compacted:
                    require(steps == row['receipt']['accepted_steps'], 'trace/accepted-step mismatch')
                cell['intervals'].append(dict(row, trace=events))
                interval = None
            elif kind == 'cell_end':
                require(row['status'] in ('SUCCESS','TYPED_FAILURE'), 'unknown cell status')
                require(row['completed_s'] == 3600*len(cell['intervals']), 'terminal completed denominator')
                if row['status'] == 'SUCCESS':
                    require(interval is None and len(cell['intervals']) == 168, 'incomplete successful cell')
                    require(row['trace_equivalence'] is True and row['failure'] is None, 'success lacks paired trace evidence')
                else:
                    require(row['failure']['rollback_equal'] is True, 'failure lacks rollback')
                cell.update(status=row['status'], completed_s=row['completed_s'], failure=row['failure'])
                active = None; interval = None
            else:
                raise ValueError(f'unknown record kind {kind}')
    require(active is None and interval is None, 'unterminated candidate cell')
    return cells


def references():
    path = PACKAGE/'inputs/reference-hourly.json'
    require(hashlib.sha256(path.read_bytes()).hexdigest() == REFERENCE_SHA, 'reference extract drift')
    return collect(json.loads(path.read_text())['records'], compacted=True)


def compare(candidate):
    expected = {(c['id'],'practical') for c in PROTOCOL['cases']}
    require(set(candidate) == expected, 'candidate case/profile inventory mismatch')
    all_cells = references()
    all_cells.update(candidate)
    state_screens = GROUND._reference_screen(all_cells, PROTOCOL)
    phase_screens = {}
    for case in PROTOCOL['cases']:
        name = case['id']
        if candidate[(name,'practical')]['status'] != 'SUCCESS':
            phase_screens[name] = {'status':'UNRESOLVED','reason':'candidate typed failure'}
            continue
        local_protocol = dict(PROTOCOL, cases=[case])
        phase_screens[name] = PHASE.screen(local_protocol, {k:v['intervals'] for k,v in all_cells.items() if k[0] == name})
        screen = state_screens[name]
        topology = lambda profile: [(e['interval_id'],e['kind'],e['layer']) for e in screen['event_chronology'][profile]]
        screen['candidate_event_topology'] = ('MATCH' if screen['event_topology'] == 'MATCH' and topology('practical') == topology(PROTOCOL['acceptance']['reference_id']) else 'UNRESOLVED')
    passed = all(x['status'] == 'PASS' and x.get('candidate_event_topology') == 'MATCH' for x in state_screens.values()) and all(x['status'] == 'PASS' for x in phase_screens.values())
    return {'status':'PASS' if passed else 'NOT_QUALIFIED', 'scope':'hourly phase stores/temperatures, daily and cumulative-prefix gross/signed phase/vapor receipts, observed event topology; no across-method microsecond event-time accuracy claim', 'state_and_litter':state_screens,'all_phase_ledgers':phase_screens}


def self_test():
    baseline = {k:v for k,v in references().items() if k[1] == 'practical'}
    require(compare(baseline)['status'] == 'PASS', 'unchanged prior practical control must pass')
    bad = copy.deepcopy(baseline)
    bad[('dry_warm','practical')]['intervals'][0]['poststate']['litter']['temperature_k'] += 10
    require(compare(bad)['status'] != 'PASS', 'temperature perturbation escaped')
    bad = copy.deepcopy(baseline)
    bad[('wet_warm','practical')]['intervals'][0]['receipt']['soil_melt'][0] += 2
    require(compare(bad)['status'] != 'PASS', 'soil gross-phase perturbation escaped')
    bad = copy.deepcopy(baseline)
    bad[('dry_warm','practical')]['intervals'][0]['trace'].append(
        {'event_keys':[{'kind':'litter_freeze_transition'}],'event_time_s':1.})
    require(compare(bad)['status'] != 'PASS', 'event topology perturbation escaped')
    bad = dict(baseline); del bad[('dry_warm','practical')]
    try:
        compare(bad)
    except ValueError:
        pass
    else:
        raise ValueError('missing case escaped')
    return {'status':'PASS','checks':['prior practical control','temperature perturbation','soil gross-phase perturbation','event topology perturbation','missing case']}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--self-test', action='store_true')
    parser.add_argument('candidate', nargs='?', type=Path)
    args = parser.parse_args()
    if args.self_test:
        result = self_test()
    else:
        require(args.candidate is not None, 'candidate JSONL path required')
        with args.candidate.open() as stream:
            result = compare(collect(json.loads(line) for line in stream if line.strip()))
    print(json.dumps(result, indent=2))
