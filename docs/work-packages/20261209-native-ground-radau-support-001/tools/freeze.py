"""Freeze actual isolated support experiment inputs before execution."""
import argparse
import hashlib
import json
from pathlib import Path

P=Path(__file__).resolve().parents[1]
ROOT=P.parents[2]


def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()


def inventory():
    paths=set()
    for part in ('prototype','inputs','tools'):
        for p in (P/part).rglob('*'):
            if p.is_file() and '__pycache__' not in p.parts and p.name!='freeze.json':paths.add(p)
    prior=P.parent/'20261209-native-ground-radau-proof-001'
    for p in (prior/'prototype').rglob('*'):
        if p.is_file():paths.add(p)
    old=json.loads((prior/'inputs/freeze.json').read_text())
    # Canonical prior dependencies are also listed explicitly by the prior
    # inventory; current authority includes the new support appendix.
    for value in old.get('files',{}):
        p=ROOT/value
        if p.is_file():paths.add(p)
    paths.update(P/'artifacts'/name for name in ('focused-final.log','clippy-final.log','cargo-deny.log',
                 'authority-final.log','units-final.log','authority-contract-tests-final.log',
                 'release-build.log','reference-controls.json','metrics-controls.json'))
    paths.update([ROOT/'docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md',
                  ROOT/'docs/specifications/science-contracts/index.md',
                  ROOT/'Cargo.lock',P/'artifacts/native-ground-radau-support'])
    return {str(p.relative_to(ROOT)):sha(p) for p in sorted(paths)}


def main():
    parser=argparse.ArgumentParser();parser.add_argument('operation',choices=('create','verify'))
    args=parser.parse_args();path=P/'inputs/freeze.json'
    if args.operation=='create':
        if path.exists():raise ValueError('refusing overwrite of existing freeze')
        data={'schema_version':1,'base_commit':'faa1e51513c0440aea3b4171d7dc565616c3895a','files':inventory()}
        path.write_text(json.dumps(data,indent=2)+'\n')
    else:
        data=json.loads(path.read_text())
        for name,digest in data['files'].items():
            if sha(ROOT/name)!=digest:raise ValueError('frozen input drift '+name)
        if inventory()!=data['files']:raise ValueError('freeze inventory membership drift')
    print(json.dumps({'operation':args.operation,'status':'PASS','files':len(data['files']),'freeze_sha256':sha(path)}))


if __name__=='__main__':main()
