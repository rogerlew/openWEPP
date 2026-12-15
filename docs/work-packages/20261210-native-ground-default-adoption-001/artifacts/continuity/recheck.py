"""Replay the shortwave rejection screen with integer packing codes, offline."""
from collections import Counter
from datetime import datetime, timedelta
import gzip
import hashlib
import json
from pathlib import Path
import re
import sys

root = Path(__file__).resolve().parent
archive = root / 'sunset.json.gz'
if sys.argv[1:] == ['--pack']:
    inputs = {f.stem: json.loads(f.read_text()) for f in sorted(root.glob('20??????-???.json'))}
    data = gzip.compress(json.dumps(inputs, separators=(',', ':')).encode(), mtime=0)
elif sys.argv[1:]:
    raise ValueError('unknown argument')
else:
    data = archive.read_bytes()
cases = json.loads(gzip.decompress(data))
counts = Counter()
days = set()
bands = [('VBDSF','visible_beam'),('VDDSF','visible_diffuse'),
         ('NBDSF','near_ir_beam'),('NDDSF','near_ir_diffuse')]


def check(name, rows):
    date, lag = name.split('-')
    lag = int(lag)
    day = datetime.strptime(date,'%Y%m%d')
    base = day - timedelta(hours=lag)
    if not 0 <= lag <= 96 or lag % 6 or not rows:
        raise ValueError(name)
    points = {}
    for r in rows:
        h = r['endStep'] - lag
        field = r['parameterNumber'] - 200
        if not 0 <= field <= 3 or h not in (4,5,6) or (field,h) in points:
            raise ValueError(name)
        short, label = bands[field]
        url = f'https://noaa-gfs-bdp-pds.s3.amazonaws.com/gfs.{base:%Y%m%d/%H}/atmos/gfs.t{base:%H}z.sfluxgrbf{lag+h:03d}.grib2'
        suffix=f":{r['span'][0]}:d={base:%Y%m%d%H}:{short}:surface:{lag}-{lag+h} hour ave fcst:"
        if (r['url'] != url or not r['line'].endswith(suffix)
            or r['dataDate'] != int(base.strftime('%Y%m%d')) or r['dataTime'] != base.hour*100
            or r['field'] != label+'_downwelling_w_m-2' or r['startStep'] != lag
            or r['span'][1] <= r['span'][0] or r['packingType'] != 'grid_complex_spatial_differencing'
            or r['point'] != 1230876 or r['parameterCategory'] != 4 or r['discipline'] != 0
            or r['stepType'] != 'avg' or r['units'] != 'W m**-2'
            or (r['referenceValue'], r['binaryScaleFactor'], r['decimalScaleFactor']) != (0,3,3)
            or not all(re.fullmatch('[0-9a-f]{64}',r[key]) for key in ('index_sha256','sha256'))):
            raise ValueError((name,r))
        code = round(r['value'] * 125)
        if code < 0 or code * 8 * .001 != r['value']:
            raise ValueError('packing')
        points[field,h] = code
    for j,(short,_) in enumerate(bands):
        for h in (4,5):
            if 2 * abs(6*points[j,6] - h*points[j,h]) >= h:
                return f'{short}-{h}'
    days.add(day)
    print('initial candidate',name)
    return 'candidate'


for name,rows in cases.items():
    counts[check(name, rows)] += 1
print('archive',hashlib.sha256(data).hexdigest())
print('forecasts',sum(counts.values()),'point records',sum(map(len,cases.values())))
print('first failure or initial candidate',sorted(counts.items()))
print('consecutive starts',sorted(d.strftime('%Y%m%d') for d in days if d+timedelta(days=1) in days))
if datetime(2024,6,30) not in days:
    raise ValueError('missing positive control')
for day in sorted(days):
    for shift in (-1, 1):
        neighbor = day + timedelta(days=shift)
        for lag in range(0,97,6):
            key = f'{neighbor:%Y%m%d}-{lag:03d}'
            if key not in cases:
                raise ValueError(f'missing neighbor {key}')
print('each of',len(days),'dates has all 17 offsets checked on both neighboring dates')
if sys.argv[1:] == ['--pack']:
    archive.write_bytes(data)
