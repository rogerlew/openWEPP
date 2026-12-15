"""Screen earlier operational forecasts for fixed endpoint / dark-hour support."""
import hashlib
import json
import sys
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timedelta
from fractions import Fraction as F
from pathlib import Path
from urllib.request import Request, urlopen

import eccodes as ec

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'precision'))
from reconstruct import FIELDS

BANDS = dict(zip(('VBDSF','VDDSF','NBDSF','NDDSF'), list(FIELDS)[2:], strict=True))

def fetch(args, valid_day=datetime(2024,5,1)):
    offset, h, name = args
    ref = valid_day - timedelta(hours=offset)
    lead = offset + h
    url = (f'https://noaa-gfs-bdp-pds.s3.amazonaws.com/gfs.{ref:%Y%m%d/%H}/atmos/'
           f'gfs.t{ref:%H}z.sfluxgrbf{lead:03d}.grib2')
    with urlopen(url+'.idx', timeout=45) as resp:
        idx = resp.read()
    lines = idx.decode().splitlines()
    start = (lead-1)//6*6
    level = 'top of atmosphere' if name=='DSWRF' else 'surface'
    label = f':{name}:{level}:{start}-{lead} hour ave fcst:'
    i, = (i for i, line in enumerate(lines) if line.endswith(label))
    a,b = int(lines[i].split(':')[1]),int(lines[i+1].split(':')[1])-1
    with urlopen(Request(url,headers={'Range': f'bytes={a}-{b}'}),timeout=90) as resp:
        msg = resp.read()
        if resp.status!=206 or len(msg)!=b-a+1 or not resp.headers['Content-Range'].startswith(f'bytes {a}-{b}/'):
            raise ValueError(url)
    g = ec.codes_new_from_message(msg)
    try:
        keys = ('packingType','binaryScaleFactor','decimalScaleFactor','referenceValue',
                'bitsPerValue','dataDate','dataTime','startStep','endStep','stepType',
                'units','discipline','parameterCategory','parameterNumber')
        row = {k:ec.codes_get(g,k) for k in keys}
        point = ec.codes_grib_find_nearest(g,43.068584402488334,243.24110665529216)[0]
        if (point.index!=1230876 or point.value==ec.codes_get(g,'missingValue') or
            (row['dataDate'],row['dataTime'],row['startStep'],row['endStep'])!=
            (int(ref.strftime('%Y%m%d')),ref.hour*100,start,lead)):
            raise ValueError(url)
        row.update(value=point.value,field='TOA' if name=='DSWRF' else BANDS[name])
        return dict(url=url,index_sha256=hashlib.sha256(idx).hexdigest(),line=lines[i],
                    span=[a,b],sha256=hashlib.sha256(msg).hexdigest(),point=point.index,**row)
    finally:
        ec.codes_release(g)

def check(rows, offset):
    failures = []
    for field in BANDS.values():
        cells = {}
        for r in rows:
            if r['field']==field:
                h = r['endStep']-offset
                ref = datetime(2024,5,1) - timedelta(hours=offset)
                if ((r['dataDate'],r['dataTime'],r['startStep'],r['stepType'],r['discipline'],
                     r['packingType'],r['referenceValue'],r['binaryScaleFactor'],r['decimalScaleFactor'])
                    != (int(ref.strftime('%Y%m%d')),ref.hour*100,offset,'avg',0,
                        'grid_complex_spatial_differencing',0,3,3)
                    or (r['parameterCategory'],r['parameterNumber'],r['units'])!=FIELDS[field]):
                    raise ValueError('unsupported source')
                q = F(8,1000)
                code = round(F(r['value'])/q)
                if code<0 or code*8*.001!=r['value']:
                    raise ValueError('lattice')
                v = code*q
                cells[h] = h*v,h*q/2
        if set(cells)!=set(range(3,7)):
            raise ValueError(field)
        for h in (3,4,5):
            v,radius = cells[h]
            if abs(cells[6][0]-v)>=radius:
                failures.append([field,h,str(v),str(radius),str(cells[6][0])])
    return failures

if __name__=='__main__':
    with ThreadPoolExecutor(6) as pool:
        for offset in map(int,sys.argv[1:]):
            rows = list(pool.map(fetch,[(offset,h,f) for h in range(3,7) for f in BANDS]))
            failures = check(rows,offset)
            Path(__file__).with_name(f'lead-{offset}.json').write_text(json.dumps(
                dict(offset=offset,rows=rows,failures=failures),indent=2)+'\n')
            print(offset,failures,flush=True)
