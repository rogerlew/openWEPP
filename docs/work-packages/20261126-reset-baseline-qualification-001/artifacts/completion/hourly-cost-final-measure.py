"""Frozen one-warmup + 5x2000 full direct-day synthetic cost protocol."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import time

ROOT = Path('/workdir/openWEPP-ecohydrology-reset')
ART = ROOT / 'docs/work-packages/20261126-reset-baseline-qualification-001/artifacts/completion'
source = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
assert source.startswith('8b079d2bf'), source
subprocess.run(['git', 'diff', '--exit-code', 'HEAD', '--', 'crates', 'tests', 'Cargo.toml', 'Cargo.lock'], cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
binaries = []
for line in (ART / 'hourly-release-final-build.jsonl').read_text().splitlines():
    try:
        row = json.loads(line)
    except json.JSONDecodeError:
        continue
    if row.get('reason') == 'compiler-artifact' and row.get('executable') and row.get('target', {}).get('name') == 'openwepp_hillslope_orchestrator':
        binaries.append(Path(row['executable']))
assert len(binaries) == 1, binaries
built = binaries[0]
with built.open('rb') as stream:
    digest = hashlib.file_digest(stream, 'sha256').hexdigest()
retained = Path('/workdir/.cache/openwepp/retained/r0-hourly-8b079d2bf') / (digest + '-libtest')
retained.parent.mkdir(parents=True, exist_ok=True)
if retained.exists():
    with retained.open('rb') as stream:
        assert hashlib.file_digest(stream, 'sha256').hexdigest() == digest
else:
    shutil.copy2(built, retained)
argv = [str(retained), '--ignored', '--exact', 'direct_runtime::hourly_coupling_tests::hphys0321_fixed_release_cost', '--nocapture', '--test-threads=1']
freeze = {'source_commit': source, 'built_binary': str(built), 'retained_binary': str(retained), 'binary_sha256': digest, 'binary_bytes': retained.stat().st_size, 'argv': argv, 'cwd': str(ROOT), 'warmup_calls': 1, 'batches': 5, 'calls_per_batch': 2000, 'measured_completed_ofe_days': 10000, 'cpu_definition': 'wait4 child user+system, includes binary startup/test harness/warmup, no subtraction', 'limits': 'one-OFE warm synthetic direct day; not cold/scaling/authentic/whole-run qualification'}
freeze_path = ART / 'hourly-cost-final-frozen.json'
assert not freeze_path.exists(), 'Never overwrite a result-bearing freeze'
with freeze_path.open('x') as stream:
    json.dump(freeze, stream, indent=2)
    stream.flush()
    os.fsync(stream.fileno())
output_path = ART / 'hourly-cost-final-run.log'
with output_path.open('x') as stream:
    started = time.perf_counter()
    process = subprocess.Popen(argv, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT)
    _, status, usage = os.wait4(process.pid, 0)
    process.returncode = os.waitstatus_to_exitcode(status)
    elapsed = time.perf_counter() - started
output = output_path.read_text()
batches = [{'batch': int(b), 'completed_ofe_days': int(n), 'wall_ns': int(ns), 'wall_us_per_completed_ofe_day': int(ns)/int(n)/1000} for b, n, ns in re.findall(r'batch=(\d+) completed_ofe_days=(\d+) wall_ns=(\d+)', output)]
result = {'exit_code': process.returncode, 'batches': batches, 'process_wall_seconds': elapsed, 'process_user_seconds': usage.ru_utime, 'process_system_seconds': usage.ru_stime, 'process_cpu_us_per_measured_completed_ofe_day_upper_bound': (usage.ru_utime+usage.ru_stime)*1e6/10000, 'peak_child_rss_mib': usage.ru_maxrss/1024, 'protocol_valid': process.returncode == 0 and len(batches) == 5 and sum(b['completed_ofe_days'] for b in batches) == 10000}
(ART / 'hourly-cost-final-result.json').write_text(json.dumps(result, indent=2)+'\n')
print(json.dumps(result, indent=2))
raise SystemExit(0 if result['protocol_valid'] else 1)
