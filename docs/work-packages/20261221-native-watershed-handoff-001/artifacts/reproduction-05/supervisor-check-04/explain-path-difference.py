import hashlib,json,sys
from pathlib import Path
def read(p): return json.loads(p.read_bytes())
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
home=Path(sys.argv[1])
results={}
for arm in ['event','control']:
    rows=[]
    for name in ['qualified-04','fresh-04']:
        base=home/name/'supervisor'/arm
        job=base/'output/hillslope-jobs/H1'
        path=job/'H1.run.toml'
        erosion=next(job.glob('native-days/*/native-wave1-erosion'))
        raw=[]
        for day in [1,2]:
            p=erosion/f'day-{day}.json'
            assert read(p)['runfile_sha256']==sha(path)
            raw.append(p.read_bytes())
        rows.append((base,path,raw))
    left,right=rows
    assert left[1].read_bytes().replace(bytes(left[0]),bytes(right[0]))==right[1].read_bytes()
    assert sha(left[1])!=sha(right[1])
    for l,r in zip(left[2],right[2],strict=True):
        assert l.count(sha(left[1]).encode())==1
        assert l.replace(sha(left[1]).encode(),sha(right[1]).encode())==r
    results[arm]=dict(qualified_path=str(left[0]),fresh_path=str(right[0]),qualified_runfile_sha256=sha(left[1]),fresh_runfile_sha256=sha(right[1]),changed_field='runfile_sha256',both_days_other_bytes_equal=True)
print(json.dumps(dict(scope='Diagnostic only, original separate-root comparison remains FAIL',arms=results),indent=2))
