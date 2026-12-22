#!/usr/bin/env python3
"""Link a small workflow driver against exact build-record-bound production code."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import time


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('source', type=Path)
    ap.add_argument('crate', choices=['openwepp_runner', 'openwepp_input_contract'])
    ap.add_argument('build_record', type=Path)
    ap.add_argument('destination', type=Path)
    args = ap.parse_args()
    source, build = args.source.resolve(strict=True), args.build_record.resolve(strict=True)
    record = json.loads(build.read_text())
    library = record['libraries'][args.crate]
    rlib = Path(library['path']).resolve(strict=True)
    if sha(rlib) != library['sha256'] or not (record.get('source_stable') or record.get('source_unchanged')):
        raise RuntimeError('Production library not bound to stable build')
    if datetime.now(timezone.utc) >= datetime(2026, 12, 22, 0, 37, tzinfo=timezone.utc):
        raise RuntimeError('Owner execution ceiling reached')
    out = args.destination.resolve()
    out.mkdir(parents=True, exist_ok=False)
    target = out / 'probe'
    inputs = {str(p): sha(p) for p in (source, build, rlib, Path(__file__).resolve())}
    shutil.copyfile(source, out / 'source.executed.rs')
    shutil.copyfile(build, out / 'production-build-record.json')
    argv = ['tools/dev/heavy', 'rustc', '--edition=2024', '-C', 'lto=thin', '-C', 'opt-level=3',
            '--crate-name', 'native_production_probe', str(source), '-L', 'dependency=' + str(rlib.parent),
            '--extern', args.crate + '=' + str(rlib), '-o', str(target)]
    result = dict(argv=argv, inputs_before=inputs, source_sha256=sha(source),
                  rustc=subprocess.check_output(['rustc', '-Vv'], text=True),
                  start_utc=datetime.now(timezone.utc).isoformat())
    (out / 'started.json').write_text(json.dumps(result, indent=2) + '\n')
    start = time.monotonic()
    with (out / 'build.log').open('wb') as log:
        command = subprocess.run(argv, stdout=log, stderr=subprocess.STDOUT, check=False)
    result.update(exit=command.returncode, wall_seconds=time.monotonic() - start,
                  end_utc=datetime.now(timezone.utc).isoformat(),
                  inputs_after={p: sha(Path(p)) for p in inputs})
    result['inputs_unchanged'] = result['inputs_before'] == result['inputs_after']
    if command.returncode == 0:
        target.chmod(0o555)
        result.update(output_sha256=sha(target), output_path=str(target))
    (out / 'result.json').write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps({k: result[k] for k in ('exit', 'wall_seconds', 'inputs_unchanged')}))
    raise SystemExit(0 if command.returncode == 0 and result['inputs_unchanged'] else 1)


if __name__ == '__main__':
    main()
