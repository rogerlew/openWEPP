"""Challenge strict receipt, checksum and producer verification using disposable copies."""
from pathlib import Path
import importlib.util
import json
import sys
import tempfile

h, qa, foreign_build = map(Path, sys.argv[1:])
common = h/'common-05'
spec = importlib.util.spec_from_file_location('checker',h/'same-path-check-v3.py')
v3 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(v3)
same = v3.load_module('mapping',h/'same-path-check.py')
oracle = v3.load_module('native',qa/'native-hbp-independent-oracle.py')
base = same.import_v2(qa).BASE
hill = same.sha(h/'qualified-04/bin/openwepp-cli-hill')
assert hill == same.sha(h/'fresh-05/bin/openwepp-cli-hill')
other = same.sha(foreign_build/'bin/openwepp-cli-hill')
assert other != hill
events = {}
def check_hbp(path, expected):
    return v3.parse_structural_hbp(oracle,path,expected,[])
def reject(path,expected,label,reason):
    try:
        check_hbp(path,expected)
    except oracle.OracleError as e:
        assert reason in str(e),e
        events[label] = str(e)
    else:
        raise AssertionError(label)
job = Path('event/output/hillslope-jobs/H1')
real = common/'qualified'/job/'H1.hbp'
foreign = foreign_build/'supervisor'/job/'H1.hbp'
assert check_hbp(real,hill)[0] != check_hbp(foreign,other)[0]
reject(foreign,hill,'different_real_producer','producer digest')
with tempfile.TemporaryDirectory() as tmp:
    p = Path(tmp)/'mutated.hbp'
    for i,label,reason in [(-12,'record_count','footer fields'),(-16,'whole_crc','file CRC32C'),(-21,'payload','file CRC32C'),(20,'header','header CRC32C')]:
        data = bytearray(real.read_bytes())
        data[i] ^= 1
        p.write_bytes(data)
        reject(p,hill,label,reason)
    archive = Path(tmp)
    live = common/'run'/job
    (archive/job).mkdir(parents=True)
    (archive/job/'probe').write_bytes(b'data')
    digest = same.sha(archive/job/'probe')
    for suffix,value,reason in [('probe',digest,''),('missing',digest,'missing'),('probe','a'*64,'digest mismatch'),('../probe',digest,'escapes'),('/foreign/probe',digest,'unexpected absolute')]:
        errors = []
        mapped = same.relocated_manifest(None,common,archive,'event',{'output_checksums':{str(live/suffix):value}},errors,[])
        if not reason:
            assert not errors and mapped['output_checksums']=={str(archive/job/'probe'):digest}
        else:
            assert any(reason in x for x in errors),errors
            events['manifest_'+reason] = reason
offsets = {}
for arm in ['event','control']:
    paths = [common/root/arm/'output/hillslope-jobs/H1/H1.hbp' for root in ['qualified','fresh']]
    a,b = [base.hbp_scientific_bytes(p) for p in paths]
    assert len(a)==len(b)
    offsets[arm] = [i-len(a) for i in range(len(a)) if a[i]!=b[i]]
    assert offsets[arm] and set(offsets[arm]) <= set(range(-16,-12))
    assert check_hbp(paths[0],hill)==check_hbp(paths[1],hill)
print(json.dumps(dict(status='PASS',rejections=events,legacy_mask_remaining_differences_from_end=offsets),indent=2))
