from pathlib import Path
import json, sys, shutil, hashlib
home, dest=map(Path,sys.argv[1:])
dest.mkdir(exist_ok=False)
def save(path):
    original=home/path
    target=dest/path
    assert original.is_file() and not original.is_symlink() and not target.exists()
    assert original.stat().st_size<15000000
    target.parent.mkdir(exist_ok=True,parents=True)
    shutil.copyfile(original,target)
    data=target.read_bytes()
    assert not data.startswith(b'\x7fELF') and data==original.read_bytes()
for path in ['publication-04.log','publication-capture-04.json','fresh-head-04','fresh-status-04','fresh-status-after-04',
             'fresh-checkout-04.log','fresh-build-04.console','fresh-build-05.console','toolchain-path-05.log',
             'fresh-04.console','fresh-05.console','pywrap.sh','run-common-04.sh','run-common-05.sh',
             'same-path-check.py','same-path-check-v3.py','compare-tables.py','compare-tables-v2.py','offset.py',
             'challenge-v3.py','fresh-status-after-05','commands.txt','retain-comparison.py']:
    save(path)
for sub in ['fresh-build-04','fresh-build-05','supervisor-check-04','comparison-04','common-04','common-05']:
    for path in (home/sub).iterdir():
        if path.is_file(): save(path.relative_to(home))
for label in ['qualified','fresh']:
    archive=home/'common-05'/label
    hashes=json.loads((archive.parent/(label+'.sha256.json')).read_bytes())
    for key,digest in hashes.items():
        p=Path(key)
        actual=archive/key
        assert hashlib.sha256(actual.read_bytes()).hexdigest()==digest
        if (len(p.parts)==1 and p.suffix=='.json' or
            p.name in ('H1.hbp','H1.hbp.creation-utc','H1.run.toml','H1.manifest.json','result.json','receiver-receipt.json') or
            p.parent.name in ('connected-pair','native-wave1-erosion') and p.name in ('day-1.json','day-2.json') or
            p.parent.name=='interchange' and p.suffix=='.parquet'):
            save(actual.relative_to(home))
print('Comparison files',len([p for p in dest.rglob('*') if p.is_file()]))
