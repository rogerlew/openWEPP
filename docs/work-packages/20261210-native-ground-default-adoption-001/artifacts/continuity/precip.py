"""Independent PRATE endpoint screen for a candidate. No phase assumption."""
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime,timedelta
from fractions import Fraction as F
import hashlib
import json
from pathlib import Path
import sys
from urllib.request import Request,urlopen

root=Path(__file__).resolve().parent
def fetch(cycle,lead):
    import eccodes as ec
    url=f'https://noaa-gfs-bdp-pds.s3.amazonaws.com/gfs.{cycle:%Y%m%d/%H}/atmos/gfs.t{cycle:%H}z.sfluxgrbf{lead:03d}.grib2'
    with urlopen(url+'.idx',timeout=60) as f: idx=f.read()
    lines=idx.decode().splitlines()
    start=(lead-1)//6*6
    i,=[i for i,line in enumerate(lines) if line.endswith(f':PRATE:surface:{start}-{lead} hour ave fcst:')]
    a,b=[int(x.split(':')[1]) for x in lines[i:i+2]]
    with urlopen(Request(url, headers={'Range':f'bytes={a}-{b-1}'}),timeout=90) as f:
        raw=f.read()
        if f.status!=206 or len(raw)!=b-a or not f.headers['Content-Range'].startswith(f'bytes {a}-{b-1}/'):
            raise ValueError('range')
    g=ec.codes_new_from_message(raw)
    try:
        row={k:ec.codes_get(g,k) for k in ('dataDate','dataTime','startStep','endStep','stepType','parameterCategory','parameterNumber','units','referenceValue','binaryScaleFactor','decimalScaleFactor')}
        point=ec.codes_grib_find_nearest(g,43.068584402488334,243.24110665529216)[0]
        if point.index!=1230876 or point.value==ec.codes_get(g,'missingValue'): raise ValueError('point')
        row.update(url=url,idx=hashlib.sha256(idx).hexdigest(),sha256=hashlib.sha256(raw).hexdigest(),line=lines[i],span=[a,b-1],point=point.index,value=point.value)
        return row
    finally:
        ec.codes_release(g)

def amount(row,cycle,lead):
    if tuple(row[k] for k in ('dataDate','dataTime','startStep','endStep','stepType','parameterCategory','parameterNumber','units','point'))!=(int(cycle.strftime('%Y%m%d')),cycle.hour*100,lead-6,lead,'avg',1,7,'kg m**-2 s**-1',1230876):
        raise ValueError('source')
    ref=F(row['referenceValue'])
    step=F(2)**row['binaryScaleFactor']
    factor=F(10)**-row['decimalScaleFactor']
    code=round((F(row['value'])/factor-ref)/step)
    v=ref+code*step
    scale=1.
    for _ in range(row['decimalScaleFactor']):scale/=10.
    if code<0 or v<0 or float(v)*scale!=row['value']: raise ValueError('lattice')
    return v*factor*21600

day=datetime.strptime(sys.argv[1],'%Y%m%d')
offset=int(sys.argv[2])
cycle=day-timedelta(hours=offset)
path=root/f'precip-{day:%Y%m%d}-{offset}.json'
ends=range(offset+6,offset+25,6)
if '--fetch' in sys.argv:
    with ThreadPoolExecutor(4) as pool: rows=list(pool.map(lambda h:fetch(cycle,h),ends))
    path.write_text(json.dumps(rows,indent=2)+'\n')
blocks=[amount(r,cycle,h) for r,h in zip(json.loads(path.read_text()),ends,strict=True)]
print(day,cycle,blocks,float(sum(blocks)),'kg/m2')
