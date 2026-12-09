"""Conditional scalar accounting; these weights are assumptions, not weather data."""
import json
import math
from pathlib import Path
ART = Path(__file__).resolve().parent
protocol = json.loads((ART / 'timing-protocol.json').read_text())
summary = json.loads((ART / 'timing/summary.json').read_text())
regimes = protocol['regimes']
metrics = ('cpu_us_per_day', 'internal_wall_us_per_day', 'process_wall_us_per_day')
costs = {r: summary['regimes'][r]['off']['medians'] for r in regimes}
settings = protocol['mixture_accounting']
result = dict(evidence='MEASURED_SYNTHETIC_COMPONENT_COSTS_WITH_ASSUMED_WEIGHTS', representative_production='NOT_QUALIFIED', observed_native_workload_weights='UNESTABLISHED', model_only_cpu='NOT_SEPARATELY_MEASURED', century_ofe_days=settings['century_ofe_days'], costs=costs, synthetic_case_bounds={}, conditional_mixtures=[], edge_feasibility={})
for metric in metrics:
    result['synthetic_case_bounds'][metric] = dict(min=min((costs[r][metric] for r in regimes)), max=max((costs[r][metric] for r in regimes)))
for weights in settings['cases']:
    if not (set(weights) == set(regimes) and min(weights.values()) >= 0):
        raise RuntimeError('validation failed: set(weights) == set(regimes) and min(weights.values()) >= 0')
    if not math.isclose(sum(weights.values()), 1.0, abs_tol=1e-14):
        raise RuntimeError('validation failed: math.isclose(sum(weights.values()), 1.0, abs_tol=1e-14)')
    row = dict(assumed_weights=weights, mean={}, century_seconds={}, margin_to_mean_target_us={}, margin_to_century_target_s={})
    for metric in metrics:
        value = sum((weights[r] * costs[r][metric] for r in regimes))
        century = value * settings['century_ofe_days'] / 1000000.0
        cpu = metric == 'cpu_us_per_day'
        row['mean'][metric] = value
        row['century_seconds'][metric] = century
        row['margin_to_mean_target_us'][metric] = (500 if cpu else 550) - value
        row['margin_to_century_target_s'][metric] = (182.625 if cpu else 210) - century
    result['conditional_mixtures'].append(row)
for other in regimes[1:]:
    edge = {}
    for metric in metrics:
        target = 500 if metric == 'cpu_us_per_day' else 550
        base = costs['snow_free'][metric]
        slope = costs[other][metric] - base
        if slope == 0:
            feasible = [0.0, 1.0] if base <= target else None
        elif slope > 0:
            upper = min(1.0, (target - base) / slope)
            feasible = [0.0, upper] if upper >= 0 else None
        else:
            lower = max(0.0, (target - base) / slope)
            feasible = [lower, 1.0] if lower <= 1 else None
        edge[metric] = dict(target_us=target, feasible_other_weight_interval=feasible)
    result['edge_feasibility'][other] = edge
result['allocation_comparison'] = {r: dict(cpu_us=costs[r]['cpu_us_per_day'], reference_us=protocol['acceptance']['regime_allocation_comparison'][r]['reference_cpu_us'], ratio=costs[r]['cpu_us_per_day'] / protocol['acceptance']['regime_allocation_comparison'][r]['reference_cpu_us'], meaning=protocol['acceptance']['regime_allocation_comparison'][r]['meaning']) for r in regimes}
(ART / 'conditional-accounting.json').write_text(json.dumps(result, indent=2) + '\n')
print(json.dumps(result, indent=2))
