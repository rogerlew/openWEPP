#!/usr/bin/env python3
"""Exact command/custody orchestration for SNOW-S1 v5, no production changes."""
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import time

ROOT = Path(__file__).resolve().parents[4]
P = Path(__file__).resolve().parent.parent
OUT = P / 'artifacts/results/snow-s1-v5'
TARGET = Path('/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-7d17adb821c3')
BIN = P / 'artifacts/snow_s1_v5'
ORACLE = P / 'probes/snow_s1_reconstruct.py'
ENV = dict(os.environ, CARGO_TARGET_DIR=str(TARGET))


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def save(name, data):
    with (OUT / name).open('w') as f:
        json.dump(data, f, indent=2, sort_keys=True)
        f.write('\n')
        f.flush()
        os.fsync(f.fileno())


def command(args, name):
    result = subprocess.run([str(v) for v in args], cwd=ROOT, env=ENV,
                            capture_output=True, text=True)
    (OUT / (name + '.stdout')).write_text(result.stdout)
    (OUT / (name + '.stderr')).write_text(result.stderr)
    save(name + '.command.json', {'argv': list(map(str, args)), 'cwd': str(ROOT),
                                'exit': result.returncode, 'CARGO_TARGET_DIR': str(TARGET)})
    if result.returncode:
        raise RuntimeError((name, result.returncode))
    return result.stdout


def sample(name):
    with (OUT / (name + '.json')).open('w') as stdout, (OUT / (name + '.stderr')).open('w') as stderr:
        start = time.perf_counter_ns()
        p = subprocess.Popen([str(BIN)], cwd=ROOT, stdout=stdout, stderr=stderr)
        _, status, usage = os.wait4(p.pid, 0)
        p.returncode = os.waitstatus_to_exitcode(status)
        elapsed = time.perf_counter_ns() - start
    metadata = {'exit': p.returncode, 'child_user_cpu_s': usage.ru_utime,
                'child_system_cpu_s': usage.ru_stime, 'launch_wall_ns': elapsed,
                'launch_child_maxrss_kib': usage.ru_maxrss}
    save(name + '.measurement.json', metadata)
    assert p.returncode == 0
    check = command([ROOT / '.venv/bin/python', ORACLE, OUT / (name + '.json')], name + '.reconstruction')
    assert json.loads(check)['status'] == 'PASS'
    values = json.loads((OUT / (name + '.json')).read_text())
    return metadata, values


def main():
    OUT.mkdir(parents=True, exist_ok=False)
    command([ROOT / '.venv/bin/python', P / 'probes/validate_input_inventory.py'], 'inventory')
    command([ROOT / 'tools/dev/develop', 'rustfmt', '--edition', '2021', '--check', P / 'probes/snow_s1/src/main.rs'], 'format')
    command([ROOT / 'tools/dev/develop', 'cargo', 'build', '--release', '--locked', '--manifest-path', P / 'probes/snow_s1/Cargo.toml'], 'build')
    shutil.copy2(TARGET / 'release/native-owners-snow-s1-probe', BIN)
    files = [Path(__file__).resolve(), ORACLE, P / 'probes/snow_s1/src/main.rs',
             P / 'probes/snow_s1/Cargo.toml', P / 'probes/snow_s1/Cargo.lock', BIN,
             P / 'artifacts/input-inventory.json', P / 'artifacts/missing-release-domain-inputs.json']
    tracked = command(['git', 'ls-files', 'crates'], 'dependency-paths').splitlines()
    dep_hashes = {s: sha(ROOT / s) for s in tracked if (ROOT / s).is_file()}
    save('dependency-source-hashes.json', dep_hashes)
    command(['git', 'diff', '--binary', '--', 'crates', 'tests', 'Cargo.toml', 'Cargo.lock'], 'production-diff')
    assert not (OUT / 'production-diff.stdout').read_text()
    head = command(['git', 'rev-parse', 'HEAD'], 'head').strip()
    toolchain = command([ROOT / 'tools/dev/develop', 'rustc', '-Vv'], 'toolchain')
    (OUT / 'cpuinfo.txt').write_text(Path('/proc/cpuinfo').read_text())
    protocol = {'id': 'SNOW-S1-v5', 'source_base': head, 'cwd': str(ROOT),
                'binary_command': [str(BIN)], 'oracle_command': [str(ROOT / '.venv/bin/python'), str(ORACLE), '<sample.json>'],
                'classification': 'ASSUMED_FOR_EXECUTION synthetic event plus refreeze control; not OFE-day',
                'work': 'one terminal-day API call and one refreeze-day API call per process; one correctness then five timings',
                'thresholds': {'event_mass_kg_m2': 1e-12, 'event_energy_j_m2': 1e-6,
                               'control_mass_kg_m2': 1e-12, 'time_arithmetic_s': 1e-9},
                'guards': 'two-sided finite independent operand balances; no residual-only acceptance; identical non-clock outputs',
                'clocks': 'parent perf_counter_ns launch wall; wait4 user+system CPU (OS resolution); Rust Instant case/loop wall',
                'memory_limit': 'launch/fork inherited high-water only, no primitive/target memory projection',
                'history': 'v1-v4 retained nonacceptance; vectors previously observed, no result-blind design claim',
                'unix_time_ns': time.time_ns(), 'host': platform.uname()._asdict(),
                'toolchain': toolchain, 'file_hashes': {str(p.relative_to(ROOT)): sha(p) for p in files},
                'dependency_hash_manifest_sha256': sha(OUT / 'dependency-source-hashes.json')}
    save('FROZEN_BEFORE_CORRECTNESS.json', protocol)
    correctness, reference = sample('correctness')
    physical = lambda d: {k: v for k, v in d.items() if not k.endswith('_ns')}
    samples = []
    for i in range(1, 6):
        metrics, values = sample(f'timing-{i}')
        assert physical(values) == physical(reference)
        samples.append({'index': i, **metrics, 'event_ns': values['event_ns'],
                        'control_ns': values['control_ns'], 'loop_ns': values['loop_ns']})
    assert all(sha(ROOT / s) == h for s, h in protocol['file_hashes'].items())
    assert all(sha(ROOT / s) == h for s, h in dep_hashes.items())
    save('summary.json', {'status': 'PASS', 'protocol_sha256': sha(OUT / 'FROZEN_BEFORE_CORRECTNESS.json'),
                          'correctness': correctness, 'samples': samples,
                          'science_claim': 'component accounting only; full target feasibility UNRESOLVED'})
    print('SNOW-S1-v5 PASS: correctness plus five fresh processes; no target feasibility claim')


if __name__ == '__main__':
    main()
