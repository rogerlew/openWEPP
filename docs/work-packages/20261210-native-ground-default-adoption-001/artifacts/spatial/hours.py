"""Build the RME candidate using one cycle, exact cell checks and site integrals."""
from fractions import Fraction as F
from pathlib import Path
from hashlib import sha256
import json
import sys
from screen import BANDS, WEIGHTS, ROOT, Invalid, Infeasible, unpack, solve, daylight

sys.path.insert(0, str(ROOT.parents[2]/'20261212-native-inputs-snow-composition-001/inputs/precision'))
from reconstruct import project

SCALARS = {
    'TMP': (0,0,'K','2 m above ground'),
    'SPFH': (1,0,'kg kg**-1','2 m above ground'),
    'UGRD': (2,2,'m s**-1','10 m above ground'),
    'VGRD': (2,3,'m s**-1','10 m above ground'),
    'PRES': (3,0,'Pa','surface'),
    'PRATE': (1,7,'kg m**-2 s**-1','surface'),
    'DLWRF': (5,192,'W m**-2','surface'),
}
MEANS = ('PRATE','DLWRF',*BANDS)


def read(day, h, name):
    return json.loads((ROOT/'cache'/f'gfs-{day}-00-f{h:03}-{name}.json').read_bytes())


def scalar(row, day, h, name):
    cat,num,units,level = SCALARS[name]
    mean = name in MEANS
    start = ((h-1)//6)*6 if mean else h
    support = f'{start}-{h} hour ave' if mean else f'{h} hour'
    m = row['metadata']
    required = dict(discipline=0, dataDate=int(day), dataTime=0, parameterCategory=cat,
                    parameterNumber=num, units=units, gridType='regular_gg', Ni=3072,
                    Nj=1536, startStep=start, endStep=h, stepType='avg' if mean else 'instant')
    pts = [pt for pt in row['points'] if pt['index'] == 1230876]
    if (row['field'] != name or len(pts) != 1 or any(m[k] != v for k,v in required.items())
            or not row['index_line'].endswith(f':d={day}00:{name}:{level}:{support} fcst:')):
        raise Invalid((name,h,row['index_line']))
    y = pts[0]['value']
    if not mean:
        return y
    ref, d, step = F(m['referenceValue']), m['decimalScaleFactor'], F(2)**m['binaryScaleFactor']
    scale = F(10)**(-d)
    n = round((F(y)/scale-ref)/step)
    v = ref+n*step
    factor = 1.0
    for _ in range(d):
        factor /= 10
    if n < 0 or v < 0 or float(v)*factor != y:
        raise Invalid(('lattice',h,name))
    return v*scale, step*scale


def block(rows, day, start, name):
    if name in BANDS:
        values = [unpack(r,day,name,start+j) for j,r in enumerate(rows,1)]
        series = [[j*F(v,125) for j,v in enumerate(node,1)] for node in zip(*values,strict=True)]
        radii = [F(h*2**row['metadata']['binaryScaleFactor'],2000)
                 for h,row in enumerate(rows,1)]
        weights = WEIGHTS
    else:
        values = [scalar(r,day,start+j,name) for j,r in enumerate(rows,1)]
        series = [[j*v for j,(v,_) in enumerate(values,1)]]
        radii = [j*q/2 for j,(_,q) in enumerate(values,1)]
        weights = [F(1)]
    if start in (0,24) and name in BANDS:
        ends = solve(weights, [[v*125 for v in node[3:]] for node in series])
        fitted = [s[:3]+[end/125]*3 for s,end in zip(series,ends,strict=True)]
    else:
        fitted = [project(s,radii) for s in series]
    rates = [F(0)]*6
    for w,s,f in zip(weights,series,fitted,strict=True):
        last = F(0)
        for j,(v,encoded,radius) in enumerate(zip(f,s,radii,strict=True)):
            if abs(v-encoded) >= radius or v < last:
                raise Infeasible((name,start,j+1,v,encoded))
            rates[j] += w*(v-last)
            last = v
    if sum(rates) != sum(w*node[-1] for w,node in zip(weights,series,strict=True)):
        raise Infeasible('site endpoint')
    if name in BANDS and any(v and 4 <= (start+j)%24 < 12 for j,v in enumerate(rates)):
        raise Infeasible('dark')
    return rates, fitted


def verify_projection(encoded, exact):
    # Decode the actual text consumed by Rust. Every rate must be the unique
    # nearest-even binary64 projection of its exact rational site value.
    from math import nextafter, inf
    rows = [line.split() for line in encoded.decode('ascii').splitlines()]
    if len(rows) != 48 or any(len(row) != 11 for row in rows):
        raise Invalid('point shape')
    for col, name in enumerate(MEANS, 5):
        for start in range(0,48,6):
            expected = list(map(F,exact[name][start:start+6]))
            actual = [float(row[col]) for row in rows[start:start+6]]
            for rate, target in zip(actual,expected,strict=True):
                if rate.hex() != float(target).hex():
                    raise Invalid(('roundtrip',name,start))
                if target == 0 and rate != 0:
                    raise Invalid('zero support')
                for side in (-inf,inf):
                    adjacent = F(nextafter(rate,side))
                    if abs(F(rate)-target) > abs(adjacent-target):
                        raise Invalid('nearest')
            # Account for the exact signed conversion error, including zero.
            error = sum(map(F,actual))-sum(expected)
            print('binary64 minus exact',name,start,str(error))


def build(day):
    print("dark maxima", daylight(day))
    values, proof = {}, {}
    for name in MEANS:
        values[name], proof[name] = [], []
        for start in range(0,48,6):
            rows = [read(day,start+j,name) for j in range(1,7)]
            rates, nodes = block(rows,day,start,name)
            values[name].extend(rates)
            proof[name].append(nodes)
        print(name, 'SI totals', *(float(sum(values[name][j:j+24])*3600) for j in (0,24)))
    output = []
    for h in range(1,49):
        meteorology = [scalar(read(day,h,n),day,h,n) for n in SCALARS if n not in MEANS]
        if not (250<=meteorology[0]<=320 and 0<=meteorology[1]<1 and meteorology[4]>0):
            raise Invalid(('met',h))
        if values['PRATE'][h-1]:
            print('wet hour',h,meteorology[0],float(values['PRATE'][h-1]*3600))
        output.append(' '.join(map(str, meteorology+[float(values[n][h-1]) for n in MEANS])))
    encoded = ('\n'.join(output)+'\n').encode()
    print('forcing SHA256',sha256(encoded).hexdigest())
    canonical = json.dumps(values,default=str,indent=2)+'\n'
    verify_projection(encoded,json.loads(canonical))
    return encoded, json.dumps(proof,default=str,indent=2)+'\n', canonical


if __name__ == '__main__':
    date = sys.argv[1]
    data, trace, exact = build(date)
    if '--save' in sys.argv:
        (ROOT/date/'exact.json').write_text(exact)
        (ROOT/date/'point.txt').write_bytes(data)
        (ROOT/date/'prefixes.json').write_text(trace)
    elif ((ROOT/date/'point.txt').read_bytes()!=data or (ROOT/date/'prefixes.json').read_text()!=trace
          or (ROOT/date/'exact.json').read_text()!=exact):
        raise Invalid('artifact drift')
