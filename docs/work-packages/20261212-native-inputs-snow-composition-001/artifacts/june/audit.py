"""Independent June-only checks. Preserve 8/32/2 ULP mass/soil H/litter H bounds."""
from decimal import Decimal as D, getcontext
from fractions import Fraction as Q
import hashlib
import json
from pathlib import Path
import re
import struct
import sys

getcontext().prec = 52
here = Path(__file__).resolve().parent
root = here.parents[1]/'inputs/summer'
sys.path.insert(0, str(root))
from custody import verify

verify()
archive = here.parents[2]/'20261210-native-ground-default-adoption-001/inputs/data-review'
soil = json.loads(next(archive.glob('rme-owner-20261211/douglas*.json')).read_text())['rows']
lines = (root/'first.log').read_text().splitlines()
tsoil = [D(line.split()[-1]) for line in lines if ':TSOIL:' in line]
skin, = [D(line.split()[-1]) for line in lines if ':TMP:surface:' in line]
if len(tsoil)!=4 or min(tsoil+[skin])<=D('273.15'):
    raise ValueError('temperature support')
seed, = set(line for line in (here/'join2.log').read_text().splitlines() if line.startswith('seed '))
energy = list(map(float, re.findall(r'AreaEnergy\(([^)]+)\)', seed)))
mass = list(map(float, re.findall(r'AreaMass\(([^)]+)\)', seed)))
if mass[:2]!=[0,0] or len(mass)!=12 or len(energy)!=11:
    raise ValueError('seed')
def distance(actual, expected, limit):
    def bits(value):
        return int.from_bytes(struct.pack('>d', value), 'big')
    ulp = abs(bits(actual)-bits(expected))
    if ulp>limit:
        raise ValueError(('ULP',actual,expected,ulp,limit))
    return ulp

litter = D('1.35')*1926*(skin-D('273.15'))
print('litter J/m2, ULP', litter, distance(energy[0],litter,2))
top = D(0)
total_m = total_h = D(0)
for i, (r,m,h) in enumerate(zip(soil,mass[2:],energy[1:],strict=True),1):
    s,c = D(r['%Sand'])/100,D(r['%Clay'])/100
    v = D(r['%Coarse Fraction by Volume (cm3/cm3 x 100)'])/100
    o = D(r[' %Soil Organic Material by Weight (g SOM/g Soil x100)'])
    z = D(r['Horizon Depth (m)'])
    bottom = top+z
    def polynomial(coefficients):
        return sum(x*D(y) for x,y in zip((1,s,c,o,s*o,c*o,s*c),coefficients.split(),strict=True))/1000
    a = polynomial('299 -251 195 11 6 -27 452')
    fc = (1283*a*a+626*a-15)/1000
    drain = (1636*polynomial('78 278 34 22 -18 -27 -584')-64-97*s)/1000
    phi,capacity = (fc+drain)*(1-v),fc*(1-v)
    organic = D(r['Total Sample Soil Organic Carbon (kg C/m2)'])/(130*z)
    solid = 1000*((1-organic)*(2128*s+2385*c)/(s+c)+2500*organic)
    # Integrate over analysis cells using cumulative overlaps.
    def integral(depth):
        bounds = list(map(D,['0','.1','.4','1','2']))
        return sum((min(b,depth)-min(a,depth))*(t-D('273.15'))
                   for a,b,t in zip(bounds[:-1],bounds[1:],tsoil,strict=True))
    expected_m = 1000*z*capacity
    expected_h = expected_m*333600 + ((1-phi)*solid+4218000*capacity)*(integral(bottom)-integral(top))
    print('layer', i, 'mass and H ULP', distance(m,expected_m,8), distance(h,expected_h,32))
    top = bottom
    total_m += expected_m
    total_h += expected_h
if top!=D('1.42'):
    raise ValueError('total depth')
print('soil kg/m2 and J/m2',total_m,total_h)

# Re-sum the actual rational series in time order, without solving the projection.
series = {l.split()[0]:list(map(Q,l.split()[1:])) for l in lines[-7:] if len(l.split())==25}
point = (here/'point.txt').read_text().splitlines()[11:]
if len(series)!=6 or len(point)!=24:
    raise ValueError('incomplete input')
names = ['TMP','SPFH','UGRD','VGRD','PRES','PRATE','DLWRF','VBDSF','VDDSF','NBDSF','NDDSF','CPOFP']
for h,record in enumerate(point,1):
    rows = json.loads((root/f'20240630/{h}.json').read_text())
    idx = (root/f'20240630/{h}.idx').read_bytes()
    if [r['line'].split(':')[3] for r in rows]!=names:
        raise ValueError('field order')
    supplied = list(map(float,record.split()))
    for i,r in enumerate(rows):
        mean = 5<=i<11
        start = (h-1)//6*6 if mean else h
        if (r['gridType'],r['point'],r['dataDate'],r['dataTime'],r['startStep'],r['endStep'],r['stepType'])!=(
                'regular_gg',1230876,20240630,0,start,h,'avg' if mean else 'instant'):
            raise ValueError(('source',h,i))
        if r['index_sha256']!=hashlib.sha256(idx).hexdigest() or r['line'] not in idx.decode().splitlines():
            raise ValueError('index')
        if i<5 and supplied[i]!=r['value']:
            raise ValueError('meteorology')
        if mean:
            values = series[r['field']]
            if supplied[i]!=float(values[h-1]) or values[h-1]<0:
                raise ValueError('hourly value')
            scale = Q(10)**r['decimalScaleFactor']
            lattice = Q(2)**r['binaryScaleFactor']
            origin = Q(r['referenceValue'])
            n = round((Q(r['value'])*scale-origin)/lattice)
            expected = (origin+n*lattice)/scale
            actual = sum(values[start:h])/(h-start)
            if abs(expected-actual)>=lattice/(2*scale) or (h%6==0 and expected!=actual):
                raise ValueError(('prefix',h,i))
print('288 record identities, 144 packing cells, 24 fixed endpoints')
for key,values in series.items():
    print(key,'integrated SI',sum(values)*3600)
