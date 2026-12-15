"""Necessary sunset test only. No phase or qualification inference."""
from concurrent.futures import ThreadPoolExecutor
from fractions import Fraction as F
from pathlib import Path
import json
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parents[2]/'20261210-native-ground-default-adoption-001/artifacts/spatial'))
from screen import NODES, BANDS, WEIGHTS, unpack

DAY = '20240501'
HOURS = range(3,7)
if '--fetch' in sys.argv:
    import acquire
    acquire.CACHE = HERE/'cache'
    with ThreadPoolExecutor(4) as pool:
        list(pool.map(acquire.acquire_one,[(DAY,h,b) for h in range(1,25) for b in BANDS]))

for band in BANDS:
    centers, widths = [], []
    for h in HOURS:
        row = json.loads((HERE/'cache'/f'gfs-{DAY}-00-f{h:03}-{band}.json').read_bytes())
        centers.append([h*F(v,125) for v in unpack(row,DAY,band,h)])
        widths.append(F(h*2**row['metadata']['binaryScaleFactor'],2000))
    intervals = []
    for idx, prefix in zip(NODES,zip(*centers,strict=True),strict=True):
        low = max(x-w for x,w in zip(prefix,widths,strict=True))
        high = min(x+w for x,w in zip(prefix,widths,strict=True))
        print(band,idx,low,high,'empty' if low>=high else 'open')
        intervals.append((low,high))
    target = sum(w*x for w,x in zip(WEIGHTS,centers[-1],strict=True))
    lower,upper = (sum(w*x for w,x in zip(WEIGHTS,bound,strict=True))
                   for bound in zip(*intervals,strict=True))
    print(band,'necessary cells feasible',all(0<l<u for l,u in intervals) and lower<target<upper)
