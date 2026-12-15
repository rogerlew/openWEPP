"""Independent June-only checks. Preserve 8/32/2 ULP mass/soil H/litter H bounds."""
from decimal import Decimal as D, getcontext
import hashlib
import json
from pathlib import Path
import re
import struct
import sys

getcontext().prec = 52
here = Path(__file__).resolve().parent
archive = here.parents[1]/'inputs/data-review'
source = (archive/'rme-owner-20261211/douglas-fir-nrp1-selected-inputs.json').read_bytes()
if hashlib.sha256(source).hexdigest()!='bf805cb3be568720ab1ccad0fef7783377785f40ff31dd3a37f120ec8cdae929':
    raise ValueError('soil source')
soil = json.loads(source)['rows']
lines = (here/'column.log').read_text().splitlines()
tsoil = [D(line.split()[-1]).quantize(D('.01')) for line in lines if ':TSOIL:' in line]
skin, = [D(line.split()[-1]).quantize(D('.01')) for line in lines if ':TMP:surface:' in line]
if len(tsoil)!=4 or min(tsoil+[skin])<=D('273.15'):
    raise ValueError('temperature support')
initial = json.loads((here/'0.json').read_text())['initial']
mass = [0]+[layer['total_water'] for layer in initial]
energy = [layer['enthalpy'] for layer in initial]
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
    print(i,expected_m,expected_h, "ULP",distance(m,expected_m,8),distance(h,expected_h,32))
    top = bottom
    total_m += expected_m
    total_h += expected_h
if top!=D('1.42'):
    raise ValueError('total depth')
print('soil kg/m2 and J/m2',total_m,total_h)
