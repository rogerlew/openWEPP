"""Build the exact release libtest binary for the fixed 83-day p313 prefix protocol."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path('/workdir/openWEPP-ecohydrology-reset')
ART = ROOT / 'docs/work-packages/20261126-reset-baseline-qualification-001/artifacts/completion'
SOURCE = sys.argv[1]
SCOPE = ['crates', 'tests', 'Cargo.toml', 'Cargo.lock', 'docs/specifications/science-contracts/contracts']

def clean_source():
    head = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    dirty = subprocess.check_output(['git', 'status', '--porcelain', '--untracked-files=all', '--', *SCOPE], cwd=ROOT, text=True).strip()
    if head != SOURCE or dirty:
        raise SystemExit('source is not the clean frozen commit')

clean_source()
argv = ['tools/dev/heavy', 'cargo', 'test', '--release', '--no-run', '--lib', '-p', 'openwepp-runner', '-p', 'openwepp-hillslope-orchestrator', '--message-format=json']
jsonl = ART / 'frozen-compat-final-prefix-cost-release-build.jsonl'
stderr = ART / 'frozen-compat-final-prefix-cost-release-build.stderr'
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
    'source_commit': SOURCE, 'argv': argv, 'exit_code': completed.returncode,
    'jsonl_sha256': hashlib.sha256(jsonl.read_bytes()).hexdigest(), 'binary_sha256': binaries,
    'cargo_target_dir': os.environ.get('CARGO_TARGET_DIR'), 'tmpdir': os.environ.get('TMPDIR'),
    'cargo_version': subprocess.check_output(['cargo', '--version'], text=True).strip(),
}
with (ART / 'frozen-compat-final-prefix-cost-release-build-source.json').open('x') as stream:
    json.dump(manifest, stream, indent=2)
print(json.dumps(manifest, indent=2))
raise SystemExit(completed.returncode)
