"""Build frozen release probes and retain exact-source compiler/binary custody."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path('/workdir/openWEPP-ecohydrology-reset')
art = root / 'docs/work-packages/20261126-reset-baseline-qualification-001/artifacts/completion'
source = sys.argv[1]
scope = ['crates', 'tests', 'Cargo.toml', 'Cargo.lock', 'docs/specifications/science-contracts/contracts']
def verify_source():
    head = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip()
    dirty = subprocess.check_output(['git', 'status', '--porcelain', '--untracked-files=all', '--', *scope], cwd=root, text=True).strip()
    if head != source or dirty:
        raise SystemExit('source is not the clean frozen commit')
verify_source()
argv = ['tools/dev/heavy', 'cargo', 'test', '--release', '--no-run', '--lib', '-p', 'openwepp-runner', '-p', 'openwepp-hillslope-orchestrator', '--message-format=json']
output = art / 'zero-k-release-build.jsonl'
with output.open('x') as stdout, (art / 'zero-k-release-build.stderr').open('x') as stderr:
    result = subprocess.run(argv, cwd=root, stdout=stdout, stderr=stderr)
verify_source()
binaries = {}
for line in output.read_text().splitlines():
    row = json.loads(line)
    if row.get('reason') == 'compiler-artifact' and row.get('executable'):
        path = Path(row['executable'])
        with path.open('rb') as stream:
            binaries[str(path)] = hashlib.file_digest(stream, 'sha256').hexdigest()
manifest = dict(source_commit=source, argv=argv, exit_code=result.returncode,
    jsonl_sha256=hashlib.sha256(output.read_bytes()).hexdigest(), binary_sha256=binaries,
    cargo_target_dir=os.environ.get('CARGO_TARGET_DIR'), tmpdir=os.environ.get('TMPDIR'),
    cargo_version=subprocess.check_output(['cargo', '--version'], text=True).strip())
with (art / 'zero-k-release-build-source.json').open('x') as stream:
    json.dump(manifest, stream, indent=2)
print(json.dumps(manifest, indent=2))
raise SystemExit(result.returncode)
