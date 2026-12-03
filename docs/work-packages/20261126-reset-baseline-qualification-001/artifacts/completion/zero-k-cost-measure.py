"""Zero-K fixed release probes: 1 warmup + 5 x 2000 per distinct denominator; earlier measurements retained."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import time
import sys

ROOT = Path('/workdir/openWEPP-ecohydrology-reset')
ART = ROOT / 'docs/work-packages/20261126-reset-baseline-qualification-001/artifacts/completion'
SOURCE = sys.argv[1]
if subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip() != SOURCE:
    raise SystemExit('HEAD differs from frozen source')
build = json.loads((ART / 'zero-k-release-build-source.json').read_text())
if build.get('source_commit') != SOURCE or build.get('exit_code') != 0 or '--release' not in build.get('argv', []):
    raise SystemExit('release build custody does not match frozen source')
if hashlib.sha256((ART / 'zero-k-release-build.jsonl').read_bytes()).hexdigest() != build.get('jsonl_sha256'):
    raise SystemExit('release compiler artifact log changed')
subprocess.run(['git', 'diff', '--exit-code', 'HEAD', '--', 'crates', 'tests', 'Cargo.toml', 'Cargo.lock', 'docs/specifications/science-contracts/contracts'], cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
if subprocess.check_output(['git', 'status', '--porcelain', '--untracked-files=all', '--', 'crates', 'tests', 'Cargo.toml', 'Cargo.lock', 'docs/specifications/science-contracts/contracts'], cwd=ROOT, text=True).strip():
    raise SystemExit('scoped source has tracked or untracked changes')
binaries = {}
for line in (ART / 'zero-k-release-build.jsonl').read_text().splitlines():
    try:
        row = json.loads(line)
    except json.JSONDecodeError:
        continue
    if row.get('reason') == 'compiler-artifact' and row.get('executable'):
        if row.get('profile', {}).get('debug_assertions') is not False:
            raise SystemExit('selected compiler artifact has debug assertions enabled')
        binaries[row['target']['name']] = Path(row['executable'])
probes = [
 ('warm-control', 'openwepp_hillslope_orchestrator', 'direct_runtime::hourly_coupling_tests::hphys0321_fixed_release_cost', 'completed_ofe_days', 5),
 ('baseline-builder', 'openwepp_runner', 'hillslope::tests::baseline_idat_tlive_fixed_release_builder_cost', 'input_builds', 5),
]
allowed_cpus = sorted(os.sched_getaffinity(0))
os.sched_setaffinity(0, {allowed_cpus[0]})
for name, target, test, unit, batch_count in probes:
    built = binaries[target]
    with built.open('rb') as stream:
        digest = hashlib.file_digest(stream, 'sha256').hexdigest()
    if build.get('binary_sha256', {}).get(str(built)) != digest:
        raise SystemExit('binary differs from exact-source release build custody')
    retained = Path('/workdir/.cache/openwepp/retained') / ('zero-k-' + SOURCE[:12]) / (digest + '-libtest')
    retained.parent.mkdir(parents=True, exist_ok=True)
    if retained.exists():
        with retained.open('rb') as stream:
            if hashlib.file_digest(stream, 'sha256').hexdigest() != digest:
                raise SystemExit('retained binary digest mismatch')
    else:
        shutil.copy2(built, retained)
    argv = [str(retained), '--ignored', '--exact', test, '--nocapture', '--test-threads=1']
    freeze = dict(source_commit=SOURCE, built_binary=str(built), retained_binary=str(retained), binary_sha256=digest, binary_bytes=retained.stat().st_size, argv=argv, cwd=str(ROOT), batches=batch_count, calls_per_batch=2000, warmups=1, denominator=unit, cpu_definition='wait4 child user+system including setup/startup/warmup; no subtraction', limits='fixed warm control or baseline-IDAT fresh builder/day0 with capture disabled; test harness/setup overhead included without subtraction; not authentic/cold/scaling/whole-run qualification or new-mode completed-day measurement', cpu_affinity=sorted(os.sched_getaffinity(0)))
    with (ART / f'zero-k-cost-{name}-frozen.json').open('x') as stream:
        json.dump(freeze, stream, indent=2)
        stream.flush()
        os.fsync(stream.fileno())
    log = ART / f'zero-k-cost-{name}-run.log'
    with log.open('x') as stream:
        started = time.perf_counter()
        process = subprocess.Popen(argv, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT)
        _, status, usage = os.wait4(process.pid, 0)
        process.returncode = os.waitstatus_to_exitcode(status)
        elapsed = time.perf_counter() - started
    pattern = rf'(?:scenario=(\w+) )?batch=(\d+) {unit}=(\d+) wall_ns=(\d+)'
    batches = [dict(scenario=s or name, batch=int(b), count=int(n), wall_ns=int(ns), wall_us_per_unit=int(ns)/int(n)/1000) for s,b,n,ns in re.findall(pattern,log.read_text())]
    valid = process.returncode == 0 and len(batches)==batch_count and all(b['count']==2000 for b in batches)
    result = dict(exit_code=process.returncode, denominator=unit, batches=batches, process_wall_seconds=elapsed, user_seconds=usage.ru_utime, system_seconds=usage.ru_stime, process_cpu_us_per_measured_unit_upper_bound=(usage.ru_utime+usage.ru_stime)*1e6/(batch_count*2000), peak_child_rss_mib=usage.ru_maxrss/1024, protocol_valid=valid)
    with (ART / f'zero-k-cost-{name}-result.json').open('x') as stream:
        json.dump(result, stream, indent=2)
    print(json.dumps({'probe': name, **result}, indent=2))
    if not valid:
        raise SystemExit(1)
