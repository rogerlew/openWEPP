"""Run only this package's frozen candidate and bind raw output to its inputs.

This is an experiment-specific provenance wrapper, not a validation planner.
The final freeze is written only after source review and focused tests.
"""
import argparse
import hashlib
import gzip
import json
import subprocess
import tempfile
from pathlib import Path

PACKAGE=Path(__file__).resolve().parents[1]
ROOT=PACKAGE.parents[2]
MANDATORY_SOURCES=('prototype/src/lib.rs','prototype/Cargo.toml','prototype/Cargo.lock',
                   'source/candidate/native_ground_joint.rs','source/candidate/joint.rs',
                   'source/candidate/runner_native_ground_joint.rs','source/candidate/native_ground_campaign.rs',
                   'source/candidate/Cargo.toml','source/candidate/Cargo.lock')


def require(ok,message):
    if not ok: raise ValueError(message)


def digest(path):
    with Path(path).open('rb') as stream: return hashlib.file_digest(stream,'sha256').hexdigest()


def raw_digest(path):
    if path.suffix=='.gz':
        with gzip.open(path,'rb') as stream: return hashlib.file_digest(stream,'sha256').hexdigest()
    return digest(path)


def source_inventory():
    for relative in MANDATORY_SOURCES:
        require((PACKAGE/relative).is_file(),'missing candidate source: '+relative)
    paths={p for tree in ('prototype','source','tools') for p in (PACKAGE/tree).rglob('*')
           if p.is_file() and (p.suffix in ('.rs','.py','.toml','.lock'))}
    paths.update(p for p in (ROOT/'crates/openwepp-unit-boundary').rglob('*')
                 if p.is_file() and p.suffix in ('.rs','.toml','.lock'))
    paths.update(ROOT/name for name in ('Cargo.lock','tools/dev/nix-toolchain/flake.nix','tools/dev/nix-toolchain/flake.lock'))
    return {str(path.relative_to(ROOT)) for path in paths}


def frozen_inputs(freeze_path):
    require(freeze_path.resolve()==(PACKAGE/'inputs/freeze.json').resolve(),'noncanonical freeze manifest')
    freeze=json.loads(freeze_path.read_text())
    require(freeze['method']=='NG-JM-EXP-001' and freeze['schema_version']==1,'wrong frozen method/schema')
    require(freeze['status']=='FROZEN_PREMEASUREMENT','candidate not frozen')
    for kind in ('protocol','executable'):
        item=freeze[kind]
        require(digest(ROOT/item['path'])==item['sha256'],'frozen '+kind+' drift')
    require(set(freeze['source_files'])==source_inventory(),'incomplete or changed frozen source inventory')
    for relative,expected in freeze['source_files'].items():
        require(digest(ROOT/relative)==expected,'frozen source drift: '+relative)
    return freeze


def verify_run(raw,mode,receipt_path):
    receipt=json.loads(receipt_path.read_text())
    freeze_path=ROOT/receipt['freeze_path']
    require(digest(freeze_path)==receipt['freeze_sha256'],'run freeze identity drift')
    freeze=frozen_inputs(freeze_path)
    require(receipt['mode']==mode and receipt['exit_code']==0,'failed or wrong experiment command')
    require(receipt['postrun_identity_failure'] is None,'run identity check failed')
    require(receipt['raw_sha256']==raw_digest(raw),'raw output does not match run receipt')
    original_path=raw.with_suffix('') if raw.suffix=='.gz' else raw
    require(Path(receipt['raw_path'])==original_path.resolve().relative_to(ROOT),'raw path mismatch')
    expected=[str(ROOT/freeze['executable']['path']),str(ROOT/freeze['protocol']['path']),mode]
    require(receipt['argv']==expected,'wrong executable/protocol/mode command')
    return {'freeze_sha256':receipt['freeze_sha256'],'raw_sha256':receipt['raw_sha256'],'mode':mode}


def run(mode):
    freeze_path=PACKAGE/'inputs/freeze.json'
    freeze=frozen_inputs(freeze_path)
    freeze_sha=digest(freeze_path)
    raw=PACKAGE/f'artifacts/candidate-{mode}.jsonl'
    err=PACKAGE/f'artifacts/candidate-{mode}.stderr.log'
    receipt=PACKAGE/f'artifacts/candidate-{mode}.run.json'
    require(not any(p.exists() for p in (raw,err,receipt)),'preserve existing experiment result; archive before another run')
    argv=[str(ROOT/freeze['executable']['path']),str(ROOT/freeze['protocol']['path']),mode]
    with raw.open('wb') as out,err.open('wb') as error:
        result=subprocess.run(argv,cwd=ROOT,stdout=out,stderr=error,check=False)
    postcheck=None
    try:
        require(digest(freeze_path)==freeze_sha,'freeze changed during run')
        frozen_inputs(freeze_path)
    except ValueError as failure: postcheck=str(failure)
    record={'mode':mode,'argv':argv,'exit_code':result.returncode,
            'freeze_path':str(freeze_path.relative_to(ROOT)),'freeze_sha256':freeze_sha,
            'raw_path':str(raw.relative_to(ROOT)),'raw_sha256':digest(raw),
            'stderr_sha256':digest(err),'postrun_identity_failure':postcheck}
    receipt.write_text(json.dumps(record,indent=2)+'\n')
    require(postcheck is None,'source/input changed during run: '+str(postcheck))
    require(result.returncode==0,'candidate command failed; raw output and receipt retained')
    return record


def self_test():
    global ROOT,PACKAGE
    actual_root,actual_package=ROOT,PACKAGE
    try:
        with tempfile.TemporaryDirectory(prefix='joint-provenance-test-') as directory:
            ROOT=Path(directory)
            PACKAGE=ROOT/'package'
            for name in ('protocol','binary','raw','Cargo.lock','tools/dev/nix-toolchain/flake.nix','tools/dev/nix-toolchain/flake.lock',
                         *('package/'+name for name in MANDATORY_SOURCES)):
                path=ROOT/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(name)
            freeze={'method':'NG-JM-EXP-001','schema_version':1,'status':'FROZEN_PREMEASUREMENT',
                    'protocol':{'path':'protocol','sha256':digest(ROOT/'protocol')},
                    'executable':{'path':'binary','sha256':digest(ROOT/'binary')},
                    'source_files':{name:digest(ROOT/name) for name in source_inventory()}}
            freeze_path=PACKAGE/'inputs/freeze.json';freeze_path.parent.mkdir(parents=True)
            freeze_path.write_text(json.dumps(freeze))
            receipt={'freeze_path':str(freeze_path.relative_to(ROOT)),'freeze_sha256':digest(freeze_path),'mode':'correctness',
                     'exit_code':0,'raw_path':'raw','raw_sha256':digest(ROOT/'raw'),
                     'postrun_identity_failure':None,
                     'argv':[str(ROOT/'binary'),str(ROOT/'protocol'),'correctness']}
            (ROOT/'receipt').write_text(json.dumps(receipt))
            verify_run(ROOT/'raw','correctness',ROOT/'receipt')
            with gzip.open(ROOT/'raw.gz','wb') as stream: stream.write((ROOT/'raw').read_bytes())
            verify_run(ROOT/'raw.gz','correctness',ROOT/'receipt')
            for name in ('raw','package/source/candidate/joint.rs','protocol','binary','package/inputs/freeze.json'):
                path=ROOT/name; previous=path.read_bytes(); path.write_bytes(previous+b' drift')
                try: verify_run(ROOT/'raw','correctness',ROOT/'receipt')
                except ValueError: pass
                else: raise ValueError('provenance failed to detect '+name+' drift')
                finally: path.write_bytes(previous)
            alternate=ROOT/'alternate.json';alternate.write_text(json.dumps(freeze))
            try: frozen_inputs(alternate)
            except ValueError: pass
            else: raise ValueError('alternate valid freeze admitted')
            del freeze['source_files']['package/source/candidate/joint.rs']
            freeze_path.write_text(json.dumps(freeze))
            try: frozen_inputs(freeze_path)
            except ValueError: pass
            else: raise ValueError('omitted candidate source admitted')
    finally: ROOT,PACKAGE=actual_root,actual_package
    return {'status':'PASS','checks':['bound control','lossless compressed raw matches original byte identity','raw/source/protocol/executable/freeze drift rejected','alternate valid freeze rejected','omitted candidate implementation rejected']}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode',nargs='?',choices=('correctness','timing'))
    parser.add_argument('--self-test',action='store_true')
    args=parser.parse_args()
    require(args.self_test or args.mode is not None,'experiment mode required')
    print(json.dumps(self_test() if args.self_test else run(args.mode),indent=2))
