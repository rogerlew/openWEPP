"""Bind independent reference inputs separately while candidate body is authored."""
import argparse
import hashlib
import json
from pathlib import Path
import reference as R

P=Path(__file__).resolve().parents[1];ROOT=P.parents[2]


def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()


def main():
    parser=argparse.ArgumentParser();parser.add_argument('operation',choices=('create','verify'));args=parser.parse_args()
    receipt=P/'inputs/reference-freeze.json'
    names=['reference.py','prepare_cases.py','metrics.py','compare.py','check_reference.py','check_metrics.py','reference_freeze.py','run_supports.py','freeze.py']
    paths=[P/'tools'/n for n in names]+[P/'inputs/cases.json',R.PRIOR/'tools/prepare_physical.py',R.PRIOR/'inputs/physical.json']
    paths += [ROOT/name for name in R.physics.IDENTITIES]
    paths += [ROOT/'docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md']
    actual={str(p.relative_to(ROOT)):sha(p) for p in sorted(set(paths))}
    if args.operation=='create':
        if receipt.exists():raise ValueError('refuse reference-freeze overwrite')
        receipt.write_text(json.dumps({'files':actual,'scope':'independent reference and comparison predicates before results'},indent=2)+'\n')
    else:
        if actual!=json.loads(receipt.read_text())['files']:raise ValueError('reference source/input/predicate drift')
    print(json.dumps({'status':'PASS','operation':args.operation,'files':len(actual),'sha256':sha(receipt)}))


if __name__=='__main__':main()
