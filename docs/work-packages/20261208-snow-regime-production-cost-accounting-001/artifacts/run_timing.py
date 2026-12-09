"""Frozen paired regime accounting; process CPU is not pure model CPU."""
import hashlib
import json
import math
import resource
import statistics
import subprocess
import time
from pathlib import Path
ART = Path(__file__).resolve().parent
PKG = ART.parent
PROTO = json.loads((ART / 'timing-protocol.json').read_text())
CUSTODY = json.loads((ART / 'experiment-custody.json').read_text())
COUNTERS = ('attempted_carrier_calls', 'accepted_trials', 'rejected_trials')
PHYSICAL = ('snow', 'litter_ice', 'litter_liquid', 'common_t_k', 'soil_t_k', 'f', 'wmax', 'volume_m3_m2', 'external_mass', 'external_heat_j_m2', 'source_mass', 'source_heat_j_m2', 'surface_heat_j_m2', 'snow_surface_heat_j_m2', 'soil_heat_j_m2', 'checksum', *COUNTERS)
OBS_COUNTS = ('phase_events', 'creation_boundaries', 'exhaustion_boundaries')
OBS_TIMES = ('accepted_snow_free_seconds', 'accepted_snow_covered_seconds', 'accepted_cover_seconds')

def verify_frozen():
    for row in CUSTODY['files']:
        if hashlib.sha256((PKG / row['package_path']).read_bytes()).hexdigest() != row['sha256']:
            raise RuntimeError(f"frozen input changed: {row['package_path']}")

def fields(line):
    return dict((token.split('=', 1) for token in line.split() if '=' in token))

def parse_output(stdout, regime, mode):
    header, days = ({}, [])
    for line in stdout.splitlines():
        row = fields(line)
        if 'day_index' in row:
            days.append(row)
        else:
            for key, value in row.items():
                if key in header:
                    raise RuntimeError(f'duplicate process field: {key}')
                header[key] = value
    count = PROTO['completed_days_per_process']
    if not (header['regime_id'] == regime and header['observation_mode'] == mode):
        raise RuntimeError("validation failed: header['regime_id'] == regime and header['observation_mode'] == mode")
    if not (int(header['days']) == count and len(days) == count):
        raise RuntimeError("validation failed: int(header['days']) == count and len(days) == count")
    if not float(header['completed_seconds_per_day']) == 86400:
        raise RuntimeError("validation failed: float(header['completed_seconds_per_day']) == 86400")
    expected_day = None
    for index, row in enumerate(days):
        if not int(row['day_index']) == index:
            raise RuntimeError("validation failed: int(row['day_index']) == index")
        if not (row['regime_id'] == regime and row['reset_id'] == regime + '_initial_fixture'):
            raise RuntimeError("validation failed: row['regime_id'] == regime and row['reset_id'] == regime + '_initial_fixture'")
        if not float(row['completed_seconds']) == 86400:
            raise RuntimeError("validation failed: float(row['completed_seconds']) == 86400")
        vals = {key: int(row[key]) for key in COUNTERS}
        if not (vals['accepted_trials'] > 0 and vals['rejected_trials'] >= 0):
            raise RuntimeError("validation failed: vals['accepted_trials'] > 0 and vals['rejected_trials'] >= 0")
        if not vals['attempted_carrier_calls'] == 3 * (vals['accepted_trials'] + vals['rejected_trials']):
            raise RuntimeError("validation failed: vals['attempted_carrier_calls'] == 3 * (vals['accepted_trials'] + vals['rejected_trials'])")
        stable = {key: value for key, value in row.items() if key != 'day_index'}
        if expected_day is None:
            expected_day = stable
        if not stable == expected_day:
            raise RuntimeError('repeated day drift or reset failure')
        if mode == 'on':
            free, covered, weighted = (float(row[key]) for key in OBS_TIMES)
            if not min(free, covered, weighted) >= 0:
                raise RuntimeError('validation failed: min(free, covered, weighted) >= 0')
            if not abs(free + covered - 86400) <= 1e-06:
                raise RuntimeError('validation failed: abs(free + covered - 86400) <= 1e-06')
            if not weighted <= covered + 1e-06:
                raise RuntimeError('validation failed: weighted <= covered + 1e-06')
            if not all((int(row[key]) >= 0 for key in OBS_COUNTS)):
                raise RuntimeError('validation failed: all((int(row[key]) >= 0 for key in OBS_COUNTS))')
            if regime == 'snow_free':
                if not (abs(free - 86400) <= 1e-06 and covered == 0 and (weighted == 0)):
                    raise RuntimeError('validation failed: abs(free - 86400) <= 1e-06 and covered == 0 and (weighted == 0)')
                if not float(row['min_snow_kg_m2']) == float(row['max_snow_kg_m2']) == 0:
                    raise RuntimeError("validation failed: float(row['min_snow_kg_m2']) == float(row['max_snow_kg_m2']) == 0")
                if not all((int(row[key]) == 0 for key in OBS_COUNTS)):
                    raise RuntimeError('validation failed: all((int(row[key]) == 0 for key in OBS_COUNTS))')
            elif regime == 'persistent_snow':
                if not (abs(covered - 86400) <= 1e-06 and free == 0 and (float(row['min_snow_kg_m2']) > 0)):
                    raise RuntimeError("validation failed: abs(covered - 86400) <= 1e-06 and free == 0 and (float(row['min_snow_kg_m2']) > 0)")
                if not all((int(row[key]) == 0 for key in OBS_COUNTS)):
                    raise RuntimeError('validation failed: all((int(row[key]) == 0 for key in OBS_COUNTS))')
            elif not int(row['phase_events']) > 0:
                raise RuntimeError("validation failed: int(row['phase_events']) > 0")
    for key in COUNTERS:
        if not int(header[key]) == sum((int(day[key]) for day in days)):
            raise RuntimeError('validation failed: int(header[key]) == sum((int(day[key]) for day in days))')
    for key in PHYSICAL:
        if not math.isfinite(float(header[key])):
            raise RuntimeError(f'nonfinite physical result {key}')
    if mode == 'on':
        for key in OBS_COUNTS:
            if not int(header[key]) == sum((int(day[key]) for day in days)):
                raise RuntimeError('validation failed: int(header[key]) == sum((int(day[key]) for day in days))')
        for key in OBS_TIMES:
            if not abs(float(header[key]) - sum((float(day[key]) for day in days))) <= count * 1e-06:
                raise RuntimeError('validation failed: abs(float(header[key]) - sum((float(day[key]) for day in days))) <= count * 1e-06')
        if regime == 'snow_free':
            if not int(header['attempted_source_calls']) == int(header['attempted_snow_flux_evals']) == 0:
                raise RuntimeError("validation failed: int(header['attempted_source_calls']) == int(header['attempted_snow_flux_evals']) == 0")
            if not int(header['attempted_reconcile_positive']) == 0:
                raise RuntimeError("validation failed: int(header['attempted_reconcile_positive']) == 0")
        if regime == 'persistent_snow':
            if not header['persistent_snow_at_observed_accepted_states'] == 'true':
                raise RuntimeError("validation failed: header['persistent_snow_at_observed_accepted_states'] == 'true'")
    return (header, days)
verify_frozen()
OUT = ART / 'timing'
OUT.mkdir(exist_ok=False)
results = []
references = {}
for cycle, regimes in enumerate(PROTO['process_order']):
    for regime in regimes:
        pair = {}
        for mode in PROTO['mode_order_by_cycle'][cycle]:
            verify_frozen()
            argv = [str(PKG / PROTO['binary_by_mode'][mode]), '--regime', regime, '--iterations', str(PROTO['completed_days_per_process'])]
            before = resource.getrusage(resource.RUSAGE_CHILDREN)
            start = time.perf_counter_ns()
            proc = subprocess.run(argv, cwd=PKG, text=True, capture_output=True, check=False)
            elapsed = time.perf_counter_ns() - start
            after = resource.getrusage(resource.RUSAGE_CHILDREN)
            stem = OUT / f'cycle-{cycle + 1}-{regime}-{mode}'
            stem.with_suffix('.stdout').write_text(proc.stdout)
            stem.with_suffix('.stderr').write_text(proc.stderr)
            row = dict(cycle=cycle + 1, regime=regime, mode=mode, argv=argv, exit_code=proc.returncode, user_cpu_s=after.ru_utime - before.ru_utime, system_cpu_s=after.ru_stime - before.ru_stime, process_wall_ns=elapsed, cumulative_child_peak_rss_kib=after.ru_maxrss)
            stem.with_suffix('.measurement.json').write_text(json.dumps(row, indent=2) + '\n')
            if proc.returncode or proc.stderr:
                raise RuntimeError(f'failed frozen process: {stem}; preserved')
            header, days = parse_output(proc.stdout, regime, mode)
            stable = {key: value for key, value in header.items() if key != 'internal_wall_ns'}
            key = (regime, mode)
            if key not in references:
                references[key] = stable
            if not references[key] == stable:
                raise RuntimeError('non-clock process drift')
            count = len(days)
            row.update(completed_days=count, reported_fields=header, day_records=days, cpu_us_per_day=(row['user_cpu_s'] + row['system_cpu_s']) * 1000000.0 / count, internal_wall_us_per_day=int(header['internal_wall_ns']) / 1000 / count, process_wall_us_per_day=elapsed / 1000 / count)
            stem.with_suffix('.measurement.json').write_text(json.dumps(row, indent=2) + '\n')
            results.append(row)
            pair[mode] = row
        if not {k: pair['on']['reported_fields'][k] for k in PHYSICAL} == {k: pair['off']['reported_fields'][k] for k in PHYSICAL}:
            raise RuntimeError('observation mode changed physics/work')
        if not [d['checksum'] for d in pair['on']['day_records']] == [d['checksum'] for d in pair['off']['day_records']]:
            raise RuntimeError("validation failed: [d['checksum'] for d in pair['on']['day_records']] == [d['checksum'] for d in pair['off']['day_records']]")
verify_frozen()
summary = dict(protocol='timing-protocol.json', custody='experiment-custody.json', processes=len(results), completed_diagnostic_days=sum((r['completed_days'] for r in results)), primary_cost_mode='off', model_only_cpu='NOT_SEPARATELY_MEASURED', representative_production='NOT_QUALIFIED', regimes={})
for regime in PROTO['regimes']:
    entry = {}
    for mode in PROTO['observation_modes']:
        rows = [r for r in results if r['regime'] == regime and r['mode'] == mode]
        if not len(rows) == PROTO['processes_per_regime']:
            raise RuntimeError("validation failed: len(rows) == PROTO['processes_per_regime']")
        entry[mode] = {metric: [r[metric] for r in rows] for metric in ('cpu_us_per_day', 'internal_wall_us_per_day', 'process_wall_us_per_day')}
        entry[mode]['medians'] = {metric: statistics.median(entry[mode][metric]) for metric in ('cpu_us_per_day', 'internal_wall_us_per_day', 'process_wall_us_per_day')}
        entry[mode]['per_day_counters'] = {key: int(rows[0]['reported_fields'][key]) // rows[0]['completed_days'] for key in COUNTERS}
    entry['paired_observation_cpu_overhead_us'] = [entry['on']['cpu_us_per_day'][i] - entry['off']['cpu_us_per_day'][i] for i in range(PROTO['processes_per_regime'])]
    for metric in ('internal_wall_us_per_day', 'process_wall_us_per_day'):
        entry['paired_observation_' + metric] = [entry['on'][metric][i] - entry['off'][metric][i] for i in range(PROTO['processes_per_regime'])]
    entry['observed_day'] = next((r['day_records'][0] for r in results if r['regime'] == regime and r['mode'] == 'on'))
    entry['observed_process_fields'] = references[regime, 'on']
    summary['regimes'][regime] = entry
summary['max_child_peak_rss_kib'] = max((r['cumulative_child_peak_rss_kib'] for r in results))
summary['rss_scope'] = 'Cumulative maximum child high-water across all regimes/modes; not per-regime or representative model memory.'
(OUT / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
print(json.dumps({r: summary['regimes'][r]['off']['medians'] for r in PROTO['regimes']}, indent=2))
