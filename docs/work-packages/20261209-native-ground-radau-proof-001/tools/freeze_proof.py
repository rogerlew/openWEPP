"""Bind exact detached proof sources, protocols, authority and executable."""
import argparse
import hashlib
import json
from pathlib import Path

P=Path(__file__).resolve().parents[1]
ROOT=P.parents[2]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inventory(binary):
    paths={binary}
    for directory in ('prototype','tools','inputs','tests','source'):
        paths.update(path for path in (P/directory).rglob('*')
                     if path.is_file() and 'target' not in path.parts and '__pycache__' not in path.parts
                     and path.suffix in ('.rs','.py','.toml','.lock','.json','.sh','.md')
                     and path.name!='freeze.json')
    paths.update(ROOT/name for name in ('docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md',
        'tools/dev/nix-toolchain/flake.nix','tools/dev/nix-toolchain/flake.lock','Cargo.lock','docs/specifications/science-contracts/index.md'))
    paths.update(P/'artifacts'/name for name in ('focused-final.log','clippy-final.log','cargo-deny.log','dependency-identity.json','authority-final.log','units-final.log','authority-contract-tests-final.log','release-build.log'))
    # Inherited independent source identities must remain bound as well.
    physical=json.loads((P/'inputs/physical.json').read_text())
    paths.update(ROOT/name for name in physical['reference_identities'])
    return {str(path.relative_to(ROOT)):sha(path) for path in sorted(paths)}


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('operation',choices=('freeze','verify'))
    parser.add_argument('--binary',type=Path)
    args=parser.parse_args()
    receipt=P/'inputs/freeze.json'
    if args.operation=='freeze':
        if receipt.exists():raise ValueError('refuse to overwrite freeze')
        binary=args.binary.resolve()
        if not binary.is_relative_to(P/'artifacts'):
            raise ValueError('required binary must be retained in package artifacts')
        data={'schema_version':1,'status':'FROZEN_PREMEASUREMENT','binary':str(binary.relative_to(ROOT)),
              'files':inventory(binary)}
        receipt.write_text(json.dumps(data,indent=2)+'\n')
    else:
        data=json.loads(receipt.read_text())
        actual=inventory(ROOT/data['binary'])
        if actual!=data['files']:
            raise ValueError('source/protocol/executable drift: '+str(sorted(k for k in set(actual)|set(data['files']) if actual.get(k)!=data['files'].get(k))))
    print(json.dumps({'operation':args.operation,'status':'PASS','files':len(data['files']),'freeze_sha256':sha(receipt)}))


if __name__=='__main__':main()
