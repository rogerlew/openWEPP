"""Reconcile frozen diagnostics and summarize observational primitive costs."""
import hashlib
import json
from pathlib import Path
from statistics import median

def require(condition, detail):
    if not condition:
        raise RuntimeError(f"Diagnostic evidence check failed: {detail}")

PACKAGE = Path(__file__).resolve().parents[1]
ARTIFACTS = PACKAGE / 'artifacts'
prior = PACKAGE.parent / '20261208-native-coupled-consumer-admission-001/artifacts'
load = lambda p: json.loads(p.read_text())
paired = load(ARTIFACTS / 'paired.json')
primitive = load(ARTIFACTS / 'primitive.json')
freeze = load(ARTIFACTS / 'measurement-freeze.json')
for path, digest in freeze['sha256'].items():
    require(hashlib.sha256((PACKAGE/path).read_bytes()).hexdigest() == digest, 'hashlib.sha256((PACKAGE/path).read_bytes()).hexdigest() == digest')
old = {x['case_id']: x for x in load(prior/'v2-work-accounting.json')['cells'] if x['profile_id'] == 'practical'}
old_cost = load(prior/'v2-timing-summary.json')['cases']
expected = ['dry_warm', 'wet_warm', 'frozen_ground', 'freeze_thaw']
require([x['case_id'] for x in paired['cases']] == expected, "[x['case_id'] for x in paired['cases']] == expected")
require([x['case_id'] for x in primitive['cases']] == expected, "[x['case_id'] for x in primitive['cases']] == expected")
clock = primitive['clock_probe']['positive_increments_ns']
require(clock and min(clock) > 0, 'clock and min(clock) > 0')

def timing(t):
    require(len(t['repetitions']) == len(t['empty_loop_repetitions']) == 7, "len(t['repetitions']) == len(t['empty_loop_repetitions']) == 7")
    require(not t['cap_below_50ms'], "not t['cap_below_50ms']")
    require(t['calibration'][-1]['wall_ns'] >= 50_000_000, "t['calibration'][-1]['wall_ns'] >= 50_000_000")
    require(all(x['calls'] == t['selected_calls'] for x in t['repetitions']), "all(x['calls'] == t['selected_calls'] for x in t['repetitions'])")
    cpu = [x['thread_cpu_ns']/x['calls'] for x in t['repetitions']]
    wall = [x['wall_ns']/x['calls'] for x in t['repetitions']]
    require(min(cpu) > 0, 'min(cpu) > 0')
    return {'cpu_ns_median': median(cpu), 'cpu_ns_range': [min(cpu), max(cpu)],
            'wall_ns_median': median(wall), 'wall_ns_range': [min(wall), max(wall)],
            'minimum_cpu_batch_ns': min(x['thread_cpu_ns'] for x in t['repetitions']),
            'empty_loop_cpu_ns_median': median(x['thread_cpu_ns']/x['calls'] for x in t['empty_loop_repetitions']),
            'minimum_cpu_batch_over_largest_observed_clock_update': min(x['thread_cpu_ns'] for x in t['repetitions'])/max(clock)}

rows = []
for a, b in zip(paired['cases'], primitive['cases'], strict=True):
    name = a['case_id']; c = a['counters']
    require(a['exact'] and a['hourly_reports'] == 168, "a['exact'] and a['hourly_reports'] == 168")
    require(a['accepted_fine_steps'] == old[name]['accepted_fine_steps'] == 2*c['accepted_proposals'], "a['accepted_fine_steps'] == old[name]['accepted_fine_steps'] == 2*c['accepted_proposals']")
    require(a['events'] == ({'LitterFreezeTransition': 14, 'LitterMeltTransition':14} if name == 'freeze_thaw' else {}), "a['events'] == ({'LitterFreezeTransition': 14, 'LitterMeltTransition':14} if name == 'freeze_thaw' else {})")
    require(c['proposals'] == c['accepted_proposals'] + sum(c[k] for k in c if k.startswith('rejected_')), "c['proposals'] == c['accepted_proposals'] + sum(c[k] for k in c if k.startswith('rejected_'))")
    require(c['proposals'] == sum(c[k] for k in c if k.startswith('proposal_limited_by_')), "c['proposals'] == sum(c[k] for k in c if k.startswith('proposal_limited_by_'))")
    require(c['elementary_coarse'] == c['accepted_proposals'] + c['rejected_coarse_support'] + c['rejected_lte'], "c['elementary_coarse'] == c['accepted_proposals'] + c['rejected_coarse_support'] + c['rejected_lte']")
    require([s['hour'] for s in b['samples']] == [0,6,12,18,48,84,120,167], "[s['hour'] for s in b['samples']] == [0,6,12,18,48,84,120,167]")
    samples = []
    for s in b['samples']:
        require(s['h_s'] == 1.0, "s['h_s'] == 1.0")
        require([x['layer'] for x in s['inverse_operands']] == [0,1,2], "[x['layer'] for x in s['inverse_operands']] == [0,1,2]")
        samples.append({'hour':s['hour'], 'elementary_outcome':s['elementary_outcome'],
                        'elementary':timing(s['elementary']),
                        'inverse':[dict(layer=x['layer'], **timing(x['timing'])) for x in s['inverse_operands']]})
    inv = [x['cpu_ns_median'] for s in samples for x in s['inverse']]
    elem = [s['elementary']['cpu_ns_median'] for s in samples if s['elementary_outcome']=='Complete']
    cpu = old_cost[name]['cpu_us_per_completed_ground_day_median']
    budget = 250 if name in ('dry_warm','wet_warm') else (750 if name == 'frozen_ground' else 2500)
    actual_elementary = sum(c[k] for k in ('elementary_coarse','elementary_fine','elementary_localization'))
    rows.append({'case_id':name, 'counts':c, 'reconciliation':'PASS', 'samples':samples,
                 'lte_reject_fraction':c['rejected_lte']/c['proposals'],
                 'actual_elementary_calls_per_day':actual_elementary/7,
                 'elementary_calls_per_accepted_proposal':actual_elementary/c['accepted_proposals'],
                 'sample_inverse_cpu_ns_median':median(inv), 'sample_inverse_median_range_ns':[min(inv),max(inv)],
                 'sample_complete_elementary_cpu_ns_median':median(elem) if elem else None,
                 'sample_complete_elementary_median_range_ns':[min(elem),max(elem)] if elem else None,
                 'sample_outcomes':[s['elementary_outcome'] for s in samples],
                 'prior_ground_cpu_us_per_day':cpu, 'generous_ground_budget_us_per_day':budget,
                 'prior_cost_over_budget':cpu/budget,
                 'inverse_count_times_sample_median_us_per_day_ESTIMATE':c['soil_inverse_calls']/7*median(inv)/1000,
                 'fine_only_count_times_minimum_complete_sample_us_per_day_ESTIMATE':a['accepted_fine_steps']/7*min(elem)/1000 if elem else None})
result={'status':'PASS', 'interpretation':'Primitive costs are retained hourly reconstruction/fixed1s samples, not the adaptive operand distribution. Count products are illustrative estimates, not measured additive time attribution or rigorous runtime bounds. No subtraction of nested inverse from elementary or empty loop. Prior whole-day timings remain deployment evidence.', 'clock_probe':primitive['clock_probe'], 'rows':rows}
(ARTIFACTS/'cost-summary.json').write_text(json.dumps(result,indent=2)+'\n')
for r in rows:
    print(r['case_id'], 'inverse_ns',round(r['sample_inverse_cpu_ns_median'],2),'elementary_ns',round(r['sample_complete_elementary_cpu_ns_median'],2), 'LTE_reject%',round(r['lte_reject_fraction']*100,2),'calls/accepted',round(r['elementary_calls_per_accepted_proposal'],2),'fine_only_EST_us/day',round(r['fine_only_count_times_minimum_complete_sample_us_per_day_ESTIMATE'],2))
