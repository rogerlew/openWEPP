"""Freeze, build, and execute an unchanged-May terminal candidate pending independent qualification."""
from pathlib import Path
import hashlib
import json
import resource
import shutil
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[4]
ARTIFACTS = Path(__file__).resolve().parent
OUT = ARTIFACTS / ('may-candidate-' + sys.argv[1])
OUT.mkdir()

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT).decode().strip()

def source():
    names = set(git('ls-files', 'crates', 'tests', 'tools', 'Cargo.toml', 'Cargo.lock', '.cargo', '.config', 'nix-toolchain', 'docs/specifications/science-contracts').splitlines())
    names.update(git('ls-files', '--others', '--exclude-standard', 'crates', 'tests').splitlines())
    names.update(git('ls-files', 'docs/work-packages').splitlines())
    names = {n for n in names if not n.startswith('docs/work-packages/') or Path(n).suffix in ('.json', '.npz', '.bin')}
    names.add('docs/work-packages/20261217-native-snow-depletion-001/artifacts/late-cover-negative/ordinal94-p2.json')
    names.add(str(Path(__file__).resolve().relative_to(ROOT)))
    index = Path(git('rev-parse', '--git-path', 'index'))
    if not index.is_absolute():
        index = ROOT / index
    return {'head': git('rev-parse', 'HEAD'), 'index_sha256': sha(index), 'files_sha256': {n: sha(ROOT/n) for n in sorted(names) if (ROOT/n).is_file()}}

def execute(name, command):
    start = time.time()
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    with (OUT/(name+'.log')).open('xb') as log:
        result = subprocess.run(command, cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, check=False)
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    row = {'command': command, 'started_unix': start, 'wall_seconds': time.time()-start, 'user_cpu_seconds': after.ru_utime-before.ru_utime, 'system_cpu_seconds': after.ru_stime-before.ru_stime, 'exit': result.returncode}
    (OUT/(name+'-result.json')).write_text(json.dumps(row, indent=2)+'\n')
    print(name, json.dumps(row), flush=True)
    return result.returncode

shutil.copy2(Path(__file__), OUT/'run_may_terminal.executed.py')
before = source()
(OUT/'source.json').write_text(json.dumps(before, indent=2)+'\n')
(OUT/'source.patch').write_bytes(subprocess.check_output(['git', 'diff', '--binary', 'HEAD', '--', 'crates', 'tests', 'tools', 'docs/specifications/science-contracts'], cwd=ROOT))
shutil.copy2(ROOT/'crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v2.bin', OUT/'cold_raw_basis_v2.bin')
run = OUT/'run'
run.mkdir()
old = ROOT/'docs/work-packages/20261217-native-phase-publication-001/artifacts/may-terminal-r11/run'
inputs = {'case.run': 'a2ebbbd73023d27fd8251c2056cd70439d799a0a818b80775fc82961ed78eaa0', 'full-may-control-v2.json': '9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75'}
for name, expected in inputs.items():
    assert sha(old/name) == expected
    shutil.copy2(old/name, run/name)
(OUT/'intent.json').write_text(json.dumps({'status': 'UNQUALIFIED_TERMINAL_CANDIDATE', 'open_acceptance': ['reviewer-owned final reference fix verification', 'terminal independent source reviews', 'terminal full correctness and strict quality validation'], 'input_sha256': inputs}, indent=2)+'\n')
rc = execute('build', ['tools/dev/develop', 'tools/dev/heavy', 'cargo', 'build', '--locked', '--release', '-p', 'openwepp-runner', '--bin', 'openwepp-cli-hill'])
if rc == 0:
    target = Path('/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-7d17adb821c3/release/openwepp-cli-hill')
    binary = OUT/'openwepp-cli-hill'
    shutil.copy2(target, binary)
    digest = sha(binary)
    (OUT/'binary.json').write_text(json.dumps({'sha256': digest, 'source_patch_sha256': sha(OUT/'source.patch'), 'base': before['head']}, indent=2)+'\n')
    rc = execute('cli', [str(binary), '--run-dir', str(run), '--run-file', 'case.run', '--output-dir', str(run/'output'), '--policy', 'compat'])
    assert digest == sha(binary)
    (OUT/'outputs.json').write_text(json.dumps({str(p.relative_to(run)): sha(p) for p in sorted(run.rglob('*')) if p.is_file() and p.name not in inputs}, indent=2)+'\n')
after = source()
changed = [n for n in before['files_sha256'].keys() | after['files_sha256'].keys() if before['files_sha256'].get(n) != after['files_sha256'].get(n)]
verification = {'changed': sorted(changed), 'head_unchanged': before['head']==after['head'], 'index_unchanged': before['index_sha256']==after['index_sha256']}
(OUT/'post-run-source-verification.json').write_text(json.dumps(verification, indent=2)+'\n')
print(json.dumps(verification), flush=True)
sys.exit(int(rc != 0 or bool(changed) or not verification['head_unchanged'] or not verification['index_unchanged']))
