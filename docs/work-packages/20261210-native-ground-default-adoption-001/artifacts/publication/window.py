"""Reject a candidate July 1 continuation when a dark hour forces a packing tie."""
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
    print(r['dataDate'], r['startStep'], r['field'], h, 'distance', difference, 'exclusive bound', bound)
    return difference < bound


day = datetime(2024,7,1)
prior = json.loads((data/'summer/20240701.surface.json').read_text())['rows']
print('July 1 analysis cycle')
if check(*prior[-2:]):
    raise AssertionError('expected strict boundary rejection')
for offset in (6, 12, 18, 24):
    cycle = day - timedelta(hours=offset)
    print('Forecast reference', cycle, flush=True)
    source = here / f'day-two-{offset}.json'
    rows = [] if '--fetch' in sys.argv else json.loads(source.read_text())
    for field in screen.BANDS:
        if '--fetch' in sys.argv:
            for h in (4,6,5):
                rows.append(screen.fetch((offset,h,field), day))
            source.write_text(json.dumps(rows, indent=2)+'\n')
        subset = {r['endStep']-offset:r for r in rows if r['field']==screen.BANDS[field]}
        if any((r['dataDate'],r['dataTime'],r['startStep'])!=(20240630,cycle.hour*100,offset)
               for r in subset.values()):
            raise ValueError('cycle')
        if not all(check(subset[h],subset[6]) for h in (4,5)):
            print('Candidate rejected at',field)
            break
    else:
        print('Initial screen only. Full day unqualified.')
