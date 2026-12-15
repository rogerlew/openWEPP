"""Screen intact GFS forecasts at RME for sunset packing violations."""
from datetime import datetime, timedelta
from fractions import Fraction as Q
from pathlib import Path
import sys
import json

here = Path(__file__).resolve().parent
data = here.parents[2]/'20261212-native-inputs-snow-composition-001/inputs'
sys.path.insert(0, str(data/'cycles'))
import screen


def mean(row):
    q = Q(2)**row['binaryScaleFactor'] / Q(10)**row['decimalScaleFactor']
    code = round(Q(row['value']) / q)
    if (row['referenceValue'] != 0 or row['stepType'] != 'avg' or row['point'] != 1230876 or
            row['value'] < 0 or q != Q(8,1000) or code*8*.001 != row['value'] or
            (row['parameterCategory'], row['parameterNumber'], row['units']) != screen.FIELDS[row['field']]):
        raise ValueError(row)
    return code*q, q


def check(r, end):
    v, q = mean(r)
    h = r['endStep'] - r['startStep']
    target = 6 * mean(end)[0]
    if (end['endStep'] - end['startStep'] != 6 or h not in (4, 5) or
            any(r[k] != end[k] for k in ('startStep','dataDate','dataTime','field'))):
        raise ValueError('crossed forecast')
    difference = abs(target - h*v)
    bound = h*q/2
    return difference < bound



from concurrent.futures import ThreadPoolExecutor

def candidate(item):
    day,offset=item
    cycle=day-timedelta(hours=offset)
    source=here/f'{day:%Y%m%d}-{offset:03d}.json'
    rows=[] if '--fetch' in sys.argv and not source.exists() else json.loads(source.read_text())
    for field in screen.BANDS:
        subset={r['endStep']-offset:r for r in rows if r['field']==screen.BANDS[field]}
        for h in (4,6,5):
            if h not in subset:
                if '--fetch' not in sys.argv: raise ValueError('incomplete')
                subset[h]=screen.fetch((offset,h,field), day)
                rows.append(subset[h])
                source.write_text(json.dumps(rows,indent=2)+'\n')
            r=subset[h]
            if (r['dataDate'],r['dataTime'],r['startStep'])!=(int(cycle.strftime('%Y%m%d')),cycle.hour*100,offset):
                raise ValueError('cycle')
            if h==6 and not check(subset[4],subset[6]): return field+'-4'
            if h==5 and not check(subset[5],subset[6]): return field+'-5'
    return 'candidate'

def run(items):
    with ThreadPoolExecutor(6) as pool:
        for (day,h), result in zip(items,pool.map(candidate,items),strict=True):
            print(day.strftime('%Y%m%d'),h,result,flush=True)

if __name__=='__main__':
    start=datetime.strptime(sys.argv[1],'%Y%m%d')
    for i in range(int(sys.argv[2])):
        run([(start+timedelta(days=i),int(h)) for h in sys.argv[3:] if h.isdigit()])
