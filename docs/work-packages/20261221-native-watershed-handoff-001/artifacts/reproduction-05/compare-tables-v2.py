"""Report per-file comparison across execution roots and builds, including metadata."""
from pathlib import Path
import hashlib, importlib.util, json, sys
import pyarrow.parquet as pq
h=Path(sys.argv[1])
spec=importlib.util.spec_from_file_location('qa',Path(sys.argv[2])/'independent-reproduction-comparator.py')
qa=importlib.util.module_from_spec(spec)
spec.loader.exec_module(qa)
def sha(b):return hashlib.sha256(b).hexdigest()
def load(p):return json.loads(p.read_bytes())
report={}
for arm in ['event','control']:
    roots=[h/'qualified-04/supervisor'/arm,h/'fresh-04/supervisor'/arm,h/'common-04/qualified'/arm,h/'common-04/fresh'/arm,h/'fresh-05/supervisor'/arm,h/'common-05/qualified'/arm,h/'common-05/fresh'/arm]
    rows={}
    for name in qa.PUBLIC:
        paths=[p/'output/interchange'/name for p in roots]
        tables=[pq.read_table(p) for p in paths]
        first=tables[0]
        assert all(first.schema.equals(t.schema,check_metadata=True) and first.to_pylist()==t.to_pylist() for t in tables[1:]),name
        rows[name]=dict(row_count=first.num_rows,column_count=first.num_columns,table_and_schema_equal=True,
            hashes=[sha(p.read_bytes()) for p in paths])
    jobs=[p/'output/hillslope-jobs/H1' for p in roots]
    for pair in [jobs[2:4],jobs[5:7]]:
        assert len(set((p/'H1.run.toml').read_bytes() for p in pair))==1
    raw={}
    for family in qa.DAILY:
        for n in [1,2]:
            files=[next(p.glob('native-days/*/'+family+'/day-'+str(n)+'.json')) for p in jobs]
            expected=files[-1].read_bytes()
            assert files[2].read_bytes()==files[3].read_bytes()
            assert files[5].read_bytes()==expected
            if family=='native-wave1-erosion':
                for i,path in enumerate(files):
                    assert load(path)['runfile_sha256']==sha((jobs[i]/'H1.run.toml').read_bytes())
            else:
                assert all(f.read_bytes()==expected for f in files)
            raw[family+'/'+files[-1].name]=sha(expected)
    # Full HBP comparison including independent CRC checks is a separate report.
    report[arm]=dict(public=rows,common_daily_hashes=raw,common_runfile_sha256=sha((jobs[-1]/'H1.run.toml').read_bytes()))
print(json.dumps(dict(status='PASS',roots=['qualified-04','fresh-04','common-04/qualified','common-04/fresh','fresh-05','common-05/qualified','common-05/fresh'],arms=report),indent=2))
