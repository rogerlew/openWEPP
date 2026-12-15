"""Diagnostic 2024-05-01 RME source replay. No precipitation phase inference."""
import csv
from math import pi, sin, cos, radians, degrees, asin
from may import BANDS, DAY, NODES, HERE, WEIGHTS, F, json, sys, unpack
from screen import SITE
from hours import block

def elevation(m,lat,lon):
    g = 2*pi/366*(121+(m/60-12)/24)
    c = 229.18*(.000075+.001868*cos(g)-.032077*sin(g)-.014615*cos(2*g)-.040849*sin(2*g))
    d = (.006918-.399912*cos(g)+.070257*sin(g)-.006758*cos(2*g)
         +.000907*sin(2*g)-.002697*cos(3*g)+.00148*sin(3*g))
    a = radians((m+c+4*(lon-360))/4-180)
    return degrees(asin(sin(radians(lat))*sin(d)+cos(radians(lat))*cos(d)*cos(a)))

for lat,lon in [*NODES.values(),tuple(map(float,SITE))]:
    elevations=[elevation(m,lat,lon) for m in range(1441)]
    dark=max(elevations[180:721])
    print('03–12 UTC maximum',lat,lon,dark)
    if dark>=-.833 or any(max(elevations[h*60:h*60+61])<=0 for h in [0,1,2,*range(12,24)]):
        raise ValueError('darkness')

def sunset(rows,band):
    centers = [[h*F(x,125) for x in unpack(row,DAY,band,h)] for h,row in enumerate(rows,1)]
    radii = [F(h*2**row['metadata']['binaryScaleFactor'],2000) for h,row in enumerate(rows,1)]
    def site(v):
        return sum(w*x for w,x in zip(WEIGHTS,v,strict=True))
    lower,upper = [],[]
    for node in zip(*centers,strict=True):
        lower.append(max(x-r for x,r in zip(node[2:],radii[2:],strict=True)))
        upper.append(min(x+r for x,r in zip(node[2:],radii[2:],strict=True)))
    target=site(centers[-1])
    t=(target-site(lower))/(site(upper)-site(lower))
    if not 0<t<1:
        raise ValueError('site infeasible')
    ends=[a+t*(b-a) for a,b in zip(lower,upper,strict=True)]
    fitted=centers[:2]+[ends]*4
    last=[F(0)]*4
    rates=[]
    for prefix,encoded,r in zip(fitted,centers,radii,strict=True):
        if any(abs(x-y)>=r or x<z for x,y,z in zip(prefix,encoded,last,strict=True)):
            raise ValueError('node support')
        rates.append(site(prefix)-site(last))
        last=prefix
    if sum(rates)!=target:
        raise ValueError('endpoint')
    return rates

solar={}
for band in BANDS:
    values = []
    for start in range(0,24,6):
        rows=[json.loads((HERE/'cache'/f'gfs-{DAY}-00-f{h:03}-{band}.json').read_bytes())
              for h in range(start+1,start+7)]
        values.extend(sunset(rows,band) if start==0 else block(rows,DAY,start,band)[0])
    if any(values[3:12]) or min(values)<0:
        raise ValueError('dark radiation')
    solar[band]=values
    print(band,'J/m2',float(sum(values)*3600))

root=HERE.parents[1]
from reconstruct import reconstruct
means = reconstruct((root/'inputs/precision/packing.json').read_bytes())
rates = {(row['field'],row['hour']):F(row['hourly_mean']) for row in means}
path=root/'inputs/gfs/rme-gfs-sflux-20240501T00-f001-f024.csv'
from hashlib import sha256
if sha256(path.read_bytes()).hexdigest() != 'e04510c8e87e11948a15205f3c550414cc95b511c28d6e8cdba3379edb06b8b7':
    raise ValueError('source digest')
output=[]
with path.open() as file:
    for h,row in zip(range(1,25),csv.DictReader(file),strict=True):
        if int(row['forecast_hour'])!=h or any(v!='False' for k,v in row.items() if k.endswith('_is_grib_missing')):
            raise ValueError('hour or missing')
        scalar=[float(row[key+'_source']) for key in ('air_temperature_2m_k','specific_humidity_2m_kg_kg-1',
                'u_wind_10m_m_s-1','v_wind_10m_m_s-1','surface_pressure_pa')]
        flux=[rates[f,h] for f in ('precipitation_rate_kg_m-2_s-1','downwelling_longwave_w_m-2')]
        output.append(' '.join(map(str,scalar+list(map(float,flux+[solar[b][h-1] for b in BANDS])))))
for name,data in [('solar.json',json.dumps(solar,default=str,indent=2)+'\n'),
                  ('point.txt','\n'.join(output)+'\n')]:
    print(name,sha256(data.encode()).hexdigest())
    if '--save' in sys.argv:
        (HERE/name).write_text(data)
    elif (HERE/name).read_text()!=data:
        raise ValueError('artifact drift')
