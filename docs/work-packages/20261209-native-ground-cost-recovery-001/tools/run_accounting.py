"""Freeze and run this bounded unchanged-method accounting experiment."""
import argparse
import hashlib
import json
import subprocess
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
ROOT = PACKAGE.parents[2]
PRIOR = PACKAGE.parent / '20261209-native-ground-joint-method-feasibility-001'
FREEZE = PACKAGE / 'inputs/freeze.json'


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def inventory():
    paths = {p for name in ('source', 'prototype', 'tools') for p in (PACKAGE / name).rglob('*')
             if p.is_file() and p.suffix in ('.rs', '.py', '.toml', '.lock')}
    paths.update(p for p in (ROOT / 'crates/openwepp-unit-boundary').rglob('*')
                 if p.is_file() and p.suffix in ('.rs', '.toml', '.lock'))
    paths.update(ROOT / p for p in ('Cargo.lock', 'tools/dev/nix-toolchain/flake.nix', 'tools/dev/nix-toolchain/flake.lock'))
    paths.add(PACKAGE / 'inputs/retrospective.json')
    paths.add(PACKAGE / 'inputs/candidate-protocol.json')
    retrospective = json.loads((PACKAGE / 'inputs/retrospective.json').read_text())
    paths.update(ROOT / name for name in retrospective['files'])
    paths.add(ROOT / retrospective['raw_path'])
    paths.update((PRIOR / 'inputs/candidate-protocol.json', PRIOR / 'inputs/freeze.json',
                  PRIOR / 'artifacts/candidate-correctness.run.json',
                  PACKAGE / 'artifacts/native-ground-control/native-ground-joint-campaign', PACKAGE / 'artifacts/native-ground-diagnostics/native-ground-joint-campaign'))
    return {str(p.relative_to(ROOT)): digest(p) for p in sorted(paths)}


def freeze():
    if FREEZE.exists():
        raise ValueError('refuse to overwrite frozen evidence')
    data = {'schema_version': 1, 'status': 'FROZEN_PREMEASUREMENT',
            'scope': 'unchanged NG-JM-EXP-001 diagnostic accounting; no scientific qualification',
            'files': inventory(),
            'runs': {'control': ['native-ground-control/native-ground-joint-campaign', 'correctness'],
                     'instrumented': ['native-ground-diagnostics/native-ground-joint-campaign', 'correctness'],
                     'accounting': ['native-ground-diagnostics/native-ground-joint-campaign', 'diagnostics']}}
    FREEZE.parent.mkdir(parents=True, exist_ok=True)
    FREEZE.write_text(json.dumps(data, indent=2) + '\n')
    return {'status': 'FROZEN', 'sha256': digest(FREEZE)}


def validate():
    data = json.loads(FREEZE.read_text())
    if data['files'] != inventory():
        raise ValueError('frozen source/executable/protocol drift')
    return data


def run(mode):
    frozen = validate()
    name, arg = frozen['runs'][mode]
    argv = [str(PACKAGE / 'artifacts' / name), str(PRIOR / 'inputs/candidate-protocol.json'), arg]
    raw = PACKAGE / 'artifacts' / (mode + '.jsonl')
    err = raw.with_suffix('.stderr.log')
    receipt = raw.with_suffix('.run.json')
    if any(p.exists() for p in (raw, err, receipt)):
        raise ValueError('refuse to overwrite run evidence')
    with raw.open('wb') as output, err.open('wb') as error:
        result = subprocess.run(argv, stdout=output, stderr=error, check=False)
    drift = None
    try:
        validate()
    except (ValueError, OSError) as error:
        drift = str(error)
    record = {'mode': mode, 'argv': argv, 'exit_code': result.returncode,
              'freeze_sha256': digest(FREEZE), 'raw_sha256': digest(raw),
              'raw_bytes': raw.stat().st_size, 'postrun_identity_failure': drift}
    receipt.write_text(json.dumps(record, indent=2) + '\n')
    if result.returncode or drift:
        raise ValueError('run failed; retained receipt and output')
    return record


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=('freeze', 'control', 'instrumented', 'accounting'))
    args = parser.parse_args()
    print(json.dumps(freeze() if args.mode == 'freeze' else run(args.mode), indent=2))
