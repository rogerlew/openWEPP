"""Account retained work; does not independently validate physical correctness."""
import argparse
from collections import Counter
import gzip
import hashlib
import json
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--raw', type=Path, required=True)
parser.add_argument('--cost', type=Path, required=True)
parser.add_argument('--output', type=Path, required=True)
args = parser.parse_args()
cost = json.loads(args.cost.read_text())['cases']
cells = {}
current = None
with gzip.open(args.raw, 'rb') as stream:
    for line in stream:
        is_step = b'"record_kind":"step"' in line
        if is_step and current['profile_id'] != 'practical':
            continue
        row = json.loads(line)
        kind = row['record_kind']
        if kind == 'cell_start':
            assert current is None
            key = (row['case_id'], row['profile_id'])
            assert key not in cells
            current = dict(case_id=key[0], profile_id=key[1], intervals=0,
                           accepted_fine_steps=0, practical_trace_steps=0,
                           fine_support_min_s=None, fine_support_max_s=None,
                           fine_support_sum_s=0., events=Counter(),
                           cold_post_layer_inversions=0)
        elif kind == 'interval_end':
            current['intervals'] += 1
            current['accepted_fine_steps'] += row['receipt']['accepted_steps']
        elif kind == 'step':
            t = row['trace']; dt = t['dt_s']
            current['practical_trace_steps'] += 1
            current['fine_support_sum_s'] += dt
            low = current['fine_support_min_s']; high = current['fine_support_max_s']
            current['fine_support_min_s'] = dt if low is None else min(low, dt)
            current['fine_support_max_s'] = dt if high is None else max(high, dt)
            current['cold_post_layer_inversions'] += sum(s['temperature_k'] < 273.15 for s in t['post']['soil'])
            current['events'].update(json.dumps(e, sort_keys=True) for e in t['event_keys'])
        elif kind == 'cell_end':
            current.update(status=row['status'], completed_s=row['completed_s'],
                           failure=row['failure'], trace_equivalence=row['trace_equivalence'])
            days = row['completed_s'] / 86400
            current['accepted_proposals_per_completed_day'] = current['accepted_fine_steps'] / (2 * days) if days else None
            if current['profile_id'] == 'practical' and row['status'] == 'SUCCESS':
                assert current['practical_trace_steps'] == current['accepted_fine_steps']
                proposals = current['accepted_proposals_per_completed_day']
                current['effective_cpu_us_per_accepted_proposal_including_all_overheads'] = cost[current['case_id']]['cpu_us_per_completed_ground_day_median'] / proposals
                budget = {'dry_warm':250, 'wet_warm':250, 'frozen_ground':750, 'freeze_thaw':2500}[current['case_id']]
                current['generous_budget_us_per_accepted_proposal'] = budget / proposals
                current['cold_fine_stage_constitutive_evaluation_lower_bound'] = 39 * current['cold_post_layer_inversions']
            cells[key] = current; current = None
assert current is None, 'missing terminal cell'
assert len(cells) == 20, f'expected20cells, got{len(cells)}'
with args.raw.open('rb') as source:
    digest = hashlib.file_digest(source, 'sha256').hexdigest()
args.output.write_text(json.dumps(dict(raw_sha256=digest,
    evidence='Observed accepted work only; rejects/localization/coarse inversions absent. Effective cost includes all work; cold39 lower bound is source-derived, not a profile. Warm ceiling reserves ET250us; frozen/transition generously use whole-OFE budgets.',
    cells=list(cells.values())), indent=2) + '\n')
