"""Execute the frozen, sequential component-day timing protocol (no warmup)."""
import hashlib
import json
import math
import resource
import statistics
import subprocess
import time
from pathlib import Path

ARTIFACTS = Path(__file__).resolve().parent
PACKAGE = ARTIFACTS.parent
PROTOCOL = json.loads((ARTIFACTS / 'timing-protocol.json').read_text())
CUSTODY = json.loads((ARTIFACTS / 'experiment-custody.json').read_text())


def verify_frozen():
    for entry in CUSTODY['files']:
        path = PACKAGE / entry['package_path']
        actual = hashlib.sha256(path.read_bytes()).hexdigest()
        if actual != entry['sha256']:
            raise RuntimeError(f'frozen input changed: {path}')


verify_frozen()
run_dir = ARTIFACTS / 'timing'
run_dir.mkdir(exist_ok=False)
rows = []
reference = None
for index in range(PROTOCOL['processes']):
    verify_frozen()
    argv = [str(PACKAGE / PROTOCOL['argv'][0]), *PROTOCOL['argv'][1:]]
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    start = time.perf_counter_ns()
    result = subprocess.run(argv, cwd=PACKAGE, capture_output=True, text=True, check=False)
    elapsed = time.perf_counter_ns() - start
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    stem = run_dir / f'process-{index + 1}'
    stem.with_suffix('.stdout').write_text(result.stdout)
    stem.with_suffix('.stderr').write_text(result.stderr)
    row = dict(index=index + 1, argv=argv, exit_code=result.returncode,
               user_cpu_s=after.ru_utime-before.ru_utime,
               system_cpu_s=after.ru_stime-before.ru_stime,
               process_wall_ns=elapsed,
               cumulative_children_peak_rss_kib=after.ru_maxrss)
    # Peak child RSS is cumulative over this sequential driver, not incremental RSS.
    fields = {}
    for token in result.stdout.split():
        if '=' in token:
            key, value = token.split('=', 1)
            fields[key] = value
    row['reported_fields'] = fields
    stem.with_suffix('.measurement.json').write_text(json.dumps(row, indent=2)+'\n')
    if result.returncode:
        raise RuntimeError(f'process {index+1} failed; raw output retained')
    days = int(fields['days'])
    if days != PROTOCOL['completed_days_per_process']:
        raise RuntimeError('completed-day denominator mismatch')
    if float(fields['completed_seconds_per_day']) != PROTOCOL['case_duration_simulated_s']:
        raise RuntimeError('incomplete diagnostic day')
    counter_keys = ('proposed_carrier_calls', 'accepted_trials', 'rejected_trials')
    counters = {key: int(fields[key]) for key in counter_keys}
    if counters['accepted_trials'] <= 0 or counters['rejected_trials'] < 0:
        raise RuntimeError('invalid adaptive trial counters')
    if counters['proposed_carrier_calls'] != 3 * (counters['accepted_trials'] + counters['rejected_trials']):
        raise RuntimeError('carrier count omits proposals or does not match selected step doubling')
    if any(value % days for value in counters.values()):
        raise RuntimeError('identical-day counters do not divide by completed days')
    for key, value in fields.items():
        if not math.isfinite(float(value)):
            raise RuntimeError(f'nonfinite reported field: {key}')
    row['adaptive_counters'] = counters
    row['adaptive_counters_per_day'] = {key: value // days for key, value in counters.items()}
    stable = dict(fields)
    internal_ns = int(stable.pop('internal_wall_ns'))
    if reference is None:
        reference = stable
    elif stable != reference:
        raise RuntimeError('non-clock output drift between frozen timing processes')
    row['cpu_us_per_completed_component_day'] = (row['user_cpu_s']+row['system_cpu_s'])*1e6/days
    row['process_wall_us_per_completed_component_day'] = elapsed/1e3/days
    row['internal_wall_us_per_completed_component_day'] = internal_ns/1e3/days
    rows.append(row)
    stem.with_suffix('.measurement.json').write_text(json.dumps(row, indent=2)+'\n')
verify_frozen()
median_cpu = statistics.median(r['cpu_us_per_completed_component_day'] for r in rows)
summary = dict(protocol='timing-protocol.json', source='experiment-custody.json',
               processes=len(rows), days_per_process=PROTOCOL['completed_days_per_process'],
               cpu_us_per_component_day=[r['cpu_us_per_completed_component_day'] for r in rows],
               internal_wall_us_per_component_day=[r['internal_wall_us_per_completed_component_day'] for r in rows],
               median_cpu_us=median_cpu,
               median_internal_wall_us=statistics.median(r['internal_wall_us_per_completed_component_day'] for r in rows),
               transition_cpu_ceiling_us=2500,
               component_cost_disposition='MISSES_TRANSITION_CEILING' if median_cpu>2500 else 'CONDITIONAL_COMPONENT_ONLY',
               adaptive_counters_per_process=[r['adaptive_counters'] for r in rows],
               adaptive_counters_per_day=rows[0]['adaptive_counters_per_day'],
               maximum_child_peak_rss_kib=max(r['cumulative_children_peak_rss_kib'] for r in rows),
               rss_semantics='maximum child high-water across this driver; individual rows are cumulative, not per-process RSS samples',
               rss_qualification='NOT_QUALIFIED: isolated component is not a representative multi-OFE run',
               representative_mean='NOT_QUALIFIED', complete_model='NOT_QUALIFIED')
(run_dir / 'summary.json').write_text(json.dumps(summary, indent=2)+'\n')
print(json.dumps(summary, indent=2))
