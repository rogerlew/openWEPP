"""Build the exact release libtest binary for the fixed 2191-day selected-p313 trajectory protocol."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path('/workdir/openWEPP-ecohydrology-reset')
ART = Path(__file__).resolve().parent
SOURCE = sys.argv[1]
SCOPE = ['crates', 'tests', 'Cargo.toml', 'Cargo.lock', 'docs/specifications/science-contracts/contracts', 'tools/dev', '.config', 'rust-toolchain.toml', 'flake.nix', 'flake.lock']
SCOPE += [str(Path(__file__).with_name(name).relative_to(ROOT)) for name in ('build.py', 'measure.py', 'validate_outputs.py')]

def clean_source():
    head = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    dirty = subprocess.check_output(['git', 'status', '--porcelain', '--untracked-files=all', '--', *SCOPE], cwd=ROOT, text=True).strip()
    if head != SOURCE or dirty:
        raise SystemExit('source is not the clean frozen commit')

clean_source()
if not os.environ.get('OPENWEPP_NIX_TOOLCHAIN_ID'):
    raise SystemExit('must run within tools/dev/develop pinned environment')
environment = {
    'cargo_Vv': subprocess.check_output(['cargo', '-Vv'], text=True),
    'rustc_Vv': subprocess.check_output(['rustc', '-Vv'], text=True),
    'cargo_path': subprocess.check_output(['which', 'cargo'], text=True).strip(),
    'rustc_path': subprocess.check_output(['which', 'rustc'], text=True).strip(),
    'nix': {k: os.environ.get(k) for k in ('OPENWEPP_NIX_TOOLCHAIN_ID', 'OPENWEPP_NIX_STAGED_INPUT', 'OPENWEPP_NIX_PROFILE')},
    'input_sha256': {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in (ROOT / 'tools/dev').rglob('*') if p.is_file() and '.git' not in p.parts},
}
argv = ['tools/dev/heavy', 'cargo', 'test', '--release', '--no-run', '--lib', '-p', 'openwepp-runner', '--message-format=json']
jsonl = ART / 'trajectory-release-build.jsonl'
stderr = ART / 'trajectory-release-build.stderr'
with jsonl.open('x') as stdout, stderr.open('x') as err:
    completed = subprocess.run(argv, cwd=ROOT, stdout=stdout, stderr=err)
clean_source()
binaries = {}
for line in jsonl.read_text().splitlines():
    row = json.loads(line)
    if row.get('reason') == 'compiler-artifact' and row.get('executable'):
        path = Path(row['executable'])
        if row.get('profile', {}).get('debug_assertions') is not False:
            raise SystemExit('compiler artifact has debug assertions enabled')
        binaries[str(path)] = hashlib.sha256(path.read_bytes()).hexdigest()
manifest = {
    'build_environment': environment, 'source_commit': SOURCE, 'argv': argv, 'exit_code': completed.returncode,
    'jsonl_sha256': hashlib.sha256(jsonl.read_bytes()).hexdigest(), 'binary_sha256': binaries,
    'cargo_target_dir': os.environ.get('CARGO_TARGET_DIR'), 'tmpdir': os.environ.get('TMPDIR'),
    'cargo_version': subprocess.check_output(['cargo', '--version'], text=True).strip(),
}
with (ART / 'trajectory-release-build-source.json').open('x') as stream:
    json.dump(manifest, stream, indent=2)
print(json.dumps(manifest, indent=2))
raise SystemExit(completed.returncode)
