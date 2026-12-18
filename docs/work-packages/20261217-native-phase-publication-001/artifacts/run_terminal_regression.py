#!/usr/bin/env python3
"""Freeze candidate inputs, run full correctness, and verify unchanged custody."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import time
import tempfile

root = Path(__file__).resolve().parents[4]
artifacts = Path(__file__).resolve().parent
out = artifacts / f'validation-{sys.argv[1]}'
out.mkdir()
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
git = lambda *args: subprocess.check_output(['git', *args], cwd=root).decode().strip()
paths = set(git('diff', '--name-only').splitlines())
paths.update(str(p.relative_to(root)) for p in artifacts.rglob('*.json') if out not in p.parents)
paths.update(('Cargo.toml', 'Cargo.lock'))
paths.add(str(Path(__file__).resolve().relative_to(root)))
index = Path(git('rev-parse', '--git-path', 'index'))
if not index.is_absolute():
    index = root / index
manifest = dict(head=git('rev-parse', 'HEAD'), index_sha256=sha(index), files_sha256={p:sha(root/p) for p in sorted(paths)})
(out/'source.json').write_text(json.dumps(manifest, indent=2)+'\n')
(out/'source.patch').write_bytes(subprocess.check_output(['git','diff','--binary','--','crates'],cwd=root))
scratch = Path(tempfile.mkdtemp(prefix='np', dir='/tmp'))
command = ['tools/dev/develop', 'bash', '-eu', '-c', 'export TMPDIR="$1"; tools/dev/heavy cargo nextest run --locked --workspace --profile full --status-level fail', 'terminal-regression', str(scratch)]
started = time.time()
with (out/'full-workspace.log').open('xb') as stream:
    stream.write((json.dumps(dict(command=command, started_unix=started))+'\n').encode()); stream.flush()
    result = subprocess.run(command, cwd=root, stdout=stream, stderr=subprocess.STDOUT, check=False)
changed = {p:dict(expected=digest, actual=sha(root/p) if (root/p).is_file() else None) for p,digest in manifest['files_sha256'].items() if not (root/p).is_file() or sha(root/p)!=digest}
verification = dict(exit=result.returncode, elapsed_wall_s=time.time()-started, changed=changed, head_unchanged=git('rev-parse','HEAD')==manifest['head'], index_unchanged=sha(index)==manifest['index_sha256'])
junit = root/'target/nextest/full/junit.xml'
if junit.is_file() and junit.stat().st_mtime >= started:
    shutil.copy2(junit,out/'full-junit.xml')
    verification['junit_sha256']=sha(out/'full-junit.xml')
(out/'post-run-source-verification.json').write_text(json.dumps(verification,indent=2)+'\n')
print(json.dumps(verification,indent=2))
sys.exit(result.returncode if result.returncode else (1 if changed or not verification['head_unchanged'] or not verification['index_unchanged'] else 0))
