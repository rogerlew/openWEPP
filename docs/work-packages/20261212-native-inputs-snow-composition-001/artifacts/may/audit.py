"""Independent May point, caloric, cover and thermal receipt checks in SI units."""
from math import cos, pi, exp, fsum, isfinite
from pathlib import Path
from hashlib import sha256
from copy import deepcopy
import json
import sys

here=Path(__file__).resolve().parent
rows=[list(map(float,l.split())) for l in (here.parent/'snow-input/point.txt').read_text().splitlines()]
def require(test, detail):
    if not test:
        raise ValueError(detail)

def close(value, key, bound=1e-6):
    require(isfinite(value) and abs(value)<=bound,(key,value,bound))

def layers(state):
    require(len(state['soil'])==10,'layer count')
    return [state['litter'],*state['soil']]

def audit(result):
    require(result['schema']=='openwepp-rme-may-arrival-v1' and result['completed_day'] is False,'schema')
    require((result['run_id'],result['hillslope_id'],result['lane_id'])==(20240501,1,1),'identity')
    require(result['start_utc']=='2024-05-01T00:00:00Z' and result['end_s']==18000,'time')
    require(result['state_columns']==['water_kg_m2','enthalpy_j_m2','temperature_k'],'units')
    first=cursor=layers(result['initial'])
    require(first[0][0]==0 and all(r[5]==0 for r in rows[:4]),'dry prefix')
    steps=0
    net=[]
    for w,h in zip(rows[:5],result['hours'],strict=True):
        steps+=h['accepted_steps']
        require(h['accepted_steps']>0 and h['accepted_steps']%2==0,'accepted steps')
        sw=3600*fsum((.9*w[7],.9*w[8],.82*w[9],.82*w[10]))
        close(h['q_sw_j_m2']-sw,'absorbed shortwave')
        heat=fsum([sw,h['q_lw_j_m2'],-h['sensible_out_j_m2']])
        net.append(heat)
        post=layers(h['post'])
        require(h['thermal']==h['post'],'hydraulic identity')
        debit=[h['litter_debit_j_m2'],*h['internal_debits_j_m2']]
        credit=[h['soil_credit_j_m2'],*h['internal_credits_j_m2']]
        require(len(debit)==len(credit)==10,'face count')
        for a,b in zip(debit,credit,strict=True):
            close(a+b,'paired face')
        for i,(a,b) in enumerate(zip(cursor,post,strict=True)):
            require(a[0]==b[0],'dry water balance')
            close(b[1]-a[1]+(credit[i-1] if i else -heat)+(debit[i] if i<10 else 0),'layer heat')
        close(fsum(b[1]-a[1] for a,b in zip(cursor,post,strict=True))-heat,'hourly heat')
        cursor=post
    snow=result['snow']
    require((snow['event_id'],snow['next_clock'],snow['phase'])==(25,10,'prescribed_dry_snow'),'event')
    require(snow['source']=='GFS-sflux-20240501T00Z-f005-RME-dry-endpoint' and
            snow['support']=='tile:1:provider:2:clock:9:end:18000:event:25:kg_m2_tile','provenance')
    ta,q,_,_,p,rate=rows[4][:6]
    mass=rate*3600
    t=snow['donor_temperature_k']
    dt=t-273.15
    require(250<=t<=273.15,'dry domain')
    e=p*q/(.622+.378*q)
    ei=611.15*exp(22.452*dt/(272.55+dt))
    residual=.01801528/8.31441*(ei/t-e/ta)+(.000063*ta+.00673)*(t-ta)/(
        2.06e-5*(ta/273.15)**1.75*1000*(2834.1-.29*dt-.004*dt*dt))
    close(residual,'dry H&P residual',1e-12)
    enthalpy=mass*2106*dt
    require(mass==snow['mass_kg_m2']==snow['upper_mass_kg_m2']
            ==snow['swe_m']*1000 and snow['lower_mass_kg_m2'] is None,'one mass')
    fraction=(exp(.2*mass)-1)/(exp(.2*mass)+1)
    close(snow['cover_fraction']-fraction,'new cover',1e-15)
    # CTSM accumulation history is an inverse cover curve, never a store.
    history=mass/(.5*(1+cos(pi*(1-fraction)**(1/8))))+mass
    require(history==snow['history_kg_m2'],'cover history')
    require(snow['density_kg_m3']==100 and snow['thickness_m']==mass/100
            and mass/fraction>1 and mass/100/fraction<.25,'volume selection')
    for h in [snow['enthalpy_j_m2'],snow['upper_enthalpy_j_m2'],-snow['cold_content_j_m2'],
              snow['layer_temperature_c']*2100*mass]:
        close(h-enthalpy,'signed snow heat')
    dm=fsum([*(b[0]-a[0] for a,b in zip(first,cursor,strict=True)),snow['swe_m']*1000,-mass])
    dh=fsum([*(b[1]-a[1] for a,b in zip(first,cursor,strict=True)),-snow['cold_content_j_m2'],
             -enthalpy,*(-v for v in net)])
    close(dm,'total water',1e-9)
    close(dh,'total heat')
    return dict(steps=steps,water_residual_kg_m2=dm,energy_residual_j_m2=dh,
                caloric_residual_kg_m3=residual,covered_mass_kg_m2=mass/fraction)

def unique(items):
    require(len(dict(items))==len(items),'duplicate key')
    return dict(items)

if __name__=='__main__':
    path=Path(sys.argv[1])
    raw=path.read_bytes()
    data=json.loads(raw,object_pairs_hook=unique)
    print(audit(data))
    for key in ('history_kg_m2','event_id','enthalpy_j_m2','cover_fraction','mass_kg_m2','next_clock','donor_temperature_k'):
        corrupt=deepcopy(data)
        corrupt['snow'][key]+=1
        try:
            audit(corrupt)
        except ValueError:
            continue
        raise ValueError('undetected mutation '+key)
    for name in sys.argv[2:]:
        manifest=json.loads(Path(name).read_bytes(),object_pairs_hook=unique)
        require(manifest['schema']=='openwepp-rme-arrival-manifest-v1','manifest')
        require(manifest['result_sha256']==sha256(raw).hexdigest(),'digest')
        require(Path(manifest['manifest_path'])==Path(name),'manifest path')
        require(Path(manifest['result_path'])==Path(name).parent/path.name,'result path')
        require(manifest['worker_hillslope_job_id']==(5 if Path(name).parent.name=='worker' else None),'worker')
        for k in ('run_id','hillslope_id','lane_id'):
            require(manifest[k]==data[k],k)
    print('seven mutations rejected and all manifests verified')
