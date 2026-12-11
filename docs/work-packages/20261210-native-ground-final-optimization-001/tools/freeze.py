"""Bind final candidate, baseline, inputs, code and evidence before held-out runs."""
import hashlib,json,subprocess,sys
from pathlib import Path
P=Path(__file__).resolve().parents[1]
ROOT=P.parents[2]
FREEZE=P/'inputs/final-freeze.json'
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def git(*args):return subprocess.check_output(['git',*args],cwd=ROOT,text=True).strip()
def files():
    paths=[]
    for base,extensions in ((P/'prototype',{'.rs','.toml','.lock'}),(P/'tools',{'.py'}),(P/'inputs',{'.json'})):
        paths.extend(p for p in base.rglob('*') if p.is_file() and p.suffix in extensions and 'target' not in p.parts and p!=FREEZE)
    paths.extend(P/'artifacts'/n for n in ('native-ground-radau-support','native-ground-baseline','inherited-hourly-reference.jsonl','reference-daily-observables.json','reference-normalization.json','baseline-input-equivalence.json','focused-crossing-reference.jsonl','focused-crossing-reference.json'))
    paths.extend((P/'artifacts').glob('baseline-describe-*.json'))
    paths.extend(ROOT/p for p in ('docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md','Cargo.toml','Cargo.lock'))
    for name in ('20261209-native-ground-radau-optimization-001','20261209-native-ground-radau-proof-001','20261209-native-ground-joint-method-feasibility-001'):
        paths.extend((P.parent/name/'tools').glob('*.py'))
    historical=P.parent/'20261209-native-ground-radau-optimization-001'
    paths.extend(historical/name for name in ('inputs/cases.json','artifacts/candidate-run/raw.jsonl'))
    paths.extend(P/'artifacts/fixed-regression'/name for name in ('raw.jsonl','summary.json','source-identities.json'))
    paths.append(P.parent/'20261208-native-coupled-consumer-admission-001/artifacts/independent_ground_reconstruction.py')
    # Bind every retained physical reconstruction dependency, including its
    # protocol JSON rather than only the Python import graph.
    reference=json.loads((P/'artifacts/focused-crossing-reference.json').read_text())
    paths.extend(ROOT/name for name in reference['physics_identities'])
    return sorted(set(paths))
def verify():
    f=json.loads(FREEZE.read_text())
    git('merge-base','--is-ancestor',f['base_commit'],'HEAD')
    if git('diff',f['base_commit'],'--','crates','Cargo.toml','Cargo.lock'):raise ValueError('baseline differs from frozen base')
    if git('status','--porcelain','--','crates','Cargo.toml','Cargo.lock'):raise ValueError('baseline production source drift')
    required={str(p.relative_to(P)) if p.is_relative_to(P) else str(Path('../../../')/p.relative_to(ROOT)) for p in files()}
    if {x['path'] for x in f['files']}!=required:raise ValueError('freeze coverage drift')
    for x in f['files']:
        if sha(P/x['path'])!=x['sha256']:raise ValueError('freeze content drift '+x['path'])
    equivalence=json.loads((P/'artifacts/baseline-input-equivalence.json').read_text())
    if equivalence['status']!='PASS' or equivalence['baseline_binary_sha256']!=sha(P/'artifacts/native-ground-baseline'):raise ValueError('baseline equivalence binary drift')
    regression=P/'artifacts/fixed-regression'
    result=json.loads((regression/'summary.json').read_text())
    if result['status']!='PASS' or not result['source_unchanged']:raise ValueError('historical fixed-support regression not passed')
    if result['raw_sha256']!=sha(regression/'raw.jsonl'):raise ValueError('fixed-support regression raw drift')
    if result['binary_sha256']!=sha(P/'artifacts/native-ground-radau-support'):raise ValueError('fixed-support regression binary drift')
    for name,identity in json.loads((regression/'source-identities.json').read_text()).items():
        if sha(ROOT/name)!=identity:raise ValueError('fixed-support regression source drift '+name)
    return f
def main():
    if sys.argv[1:] == ['create']:
        if FREEZE.exists():raise ValueError('refuse overwrite frozen measurement source')
        if git('status','--porcelain','--','crates','Cargo.toml','Cargo.lock'):raise ValueError('baseline source not pristine')
        entries=[{'path':str(p.relative_to(P)) if p.is_relative_to(P) else str(Path('../../../')/p.relative_to(ROOT)),'sha256':sha(p)} for p in files()]
        FREEZE.write_text(json.dumps({'schema':1,'base_commit':git('rev-parse','HEAD'),'files':entries},indent=2)+'\n')
    f=verify();print(json.dumps({'status':'PASS','files':len(f['files']),'freeze_sha256':sha(FREEZE)}))
if __name__=='__main__':main()
