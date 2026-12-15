"""Independently check signed thermal, deposition and hydraulic transactions on the real result."""
from copy import deepcopy
from hashlib import sha256
from math import cos, pi, fsum, exp, isfinite, tanh
from pathlib import Path
import sys
import json

here = Path(__file__).resolve().parent
oracle = json.loads((here/'oracle.json').read_bytes())
night = json.loads((here.parent/'night/night.json').read_bytes())
rows = [list(map(float,row.split())) for row in
        (here.parent/'snow-input/point.txt').read_text().splitlines()]
fluxes = ['snow_lw_j_m2', 'snow_sensible_j_m2', 'snow_vapor_j_m2',
          'litter_lw_j_m2', 'litter_sensible_j_m2', 'litter_to_snow_j_m2']

def unique(items):
    require(len(dict(items))==len(items),'duplicate key')
    return dict(items)

def require(ok,key):
    if not ok:
        raise ValueError(key)

def close(value,key,bound=1e-6):
    require(isfinite(value) and abs(value)<=bound,(key,value,bound))

def donor(d):
    ta,q,_,_,p,rate = rows[5][:6]
    require(d['phase']=='prescribed_dry_snow' and d['humidity_convention']=='DirectVaporPressure'
            and d['humidity_units']=='Pa' and d['humidity_conversion']=='External e=PS*q/(0.622+0.378*q)'
            and d['humidity_reference']=='NOAA flux handbook PSD-311v3 specific humidity','provenance')
    t = d['donor_temperature_k']
    dt = t-273.15
    e = p*q/(.622+.378*q)
    ei = 611.15*exp(22.452*dt/(272.55+dt))
    residual = .01801528/8.31441*(ei/t-e/ta)+(.000063*ta+.00673)*(t-ta)/(
        2.06e-5*(ta/273.15)**1.75*1000*(2834.1-.29*dt-.004*dt*dt))
    close(residual,'dry caloric residual',1e-12)
    close(t-oracle['temperature_k'],'dry bracket',5e-9)
    require(d['source']=='GFS-sflux-20240501T00Z-f006-RME-dry-endpoint' and
            d['support']=='tile:1:provider:2:clock:11:end:21600:event:29:kg_m2_tile','source')
    amount = rate*3600
    heat = amount*2106*dt
    require(amount==d['mass_kg_m2']==oracle['mass_in'],'input mass')
    close(heat-d['enthalpy_j_m2'],'input energy')
    close(heat-oracle['heat_in'],'independent donor')
    return amount, heat

def layers(state):
    require(len(state['soil'])==10,'layer count')
    return [state['litter'],*state['soil']]

def audit(a):
    require(a['schema']=='openwepp-rme-may-six-v1' and a['completed_day'] is False,'schema')
    require(a['night']==night,'prior changed')
    require(all(a[k]==night[k] for k in ('run_id','lane_id','hillslope_id')),'identity')
    report=a['thermal']
    cover=a['cover']
    require((a['end_s'],cover['next_clock'],cover['prior_drainage_kg_m2'],
             cover['start_s'],cover['end_s'])==(21600,12,0,21600,23400),'clock')
    require(report['accepted_pairs']>0 and report['rejected_pairs']>=0,'step count')
    amount, heat = donor(a['deposit'])
    old, snow = night['snow'], a['snow']
    require(snow['event_id']==29 and snow['source']==a['deposit']['source'],'event')
    mass, h = snow['mass_kg_m2'], snow['enthalpy_j_m2']
    lost = report['sublimation_kg_m2']
    require(0<lost<old['mass_kg_m2'] and h<0 and snow['liquid_m']==snow['refrozen_m']==0,'phase')
    close(mass-oracle['mass'],'final ice',1e-9)
    close(h-oracle['heat'],'final enthalpy')
    close(snow['swe_m']*1000-mass,'SWE',1e-9)
    close(snow['temperature_c']*2100*mass-h,'ice temperature')
    require(snow['cold_content_j_m2']==-h and snow['density_kg_m3']==100 and
            snow['thickness_m']==mass/100,'ice geometry')
    close(snow['age_days']-(mass-amount)/mass/24,'age',1e-15)
    # Accumulation history uses clock-start material, not the sublimated survivor.
    fraction=1-(1-tanh(.1*amount))*(1-night['cover_fraction'])
    inverse=(old['mass_kg_m2']+amount)/(.5*(1+cos(pi*(1-fraction)**(1/8))))
    require(0<inverse<1e8 and cover['history_kg_m2']==inverse+amount,'history')
    require(fraction==cover['fraction'] and 4<=mass/fraction<=11,'cover')
    close(fraction-oracle['fraction'],'independent fraction',1e-15)
    before = night['post']
    after = a['thermal_state']
    require(after==a['state'],'transport identity')
    require(after['litter'][0]==before['litter'][0]==0,'dry litter')
    close(2600.1*(after['litter'][2]-273.15)-after['litter'][1],'dry capacity')
    faces = report['soil_faces_j_m2']
    require(len(faces)==10,'face count')
    deltas=[]
    for i,(x,y) in enumerate(zip(before['soil'],after['soil'],strict=True)):
        require(x[0]==y[0] and y[2]>273.15,'unfrozen soil')
        deltas.append(y[1]-x[1])
        close(deltas[-1]-faces[i]+(faces[i+1] if i<9 else 0),'soil divergence')
    powers=[report[k] for k in fluxes]
    require(powers[2]<0 and powers[5]>0,'vapor/contact direction')
    ds=h-old['enthalpy_j_m2']-heat
    dl=after['litter'][1]-before['litter'][1]
    close(ds-fsum(powers[:3])-powers[5],'snow heat')
    close(dl-fsum(powers[3:5])+powers[5]+faces[0],'litter heat')
    close(fsum([ds,dl,*deltas,*(-v for v in powers[:5])]),'second half heat')
    close(mass-old['mass_kg_m2']+lost-amount,'second half water',1e-9)
    values=[mass-amount,h-heat,after['litter'][1],*deltas,lost,0.,*powers,*faces]
    errors=[]
    for i,(v,r) in enumerate(zip(values,oracle['second'],strict=True)):
        close(v-r,('independent thermal',i),1e-9 if i in (0,13,14) else 1e-6)
        errors.append(abs(v-r))
    # Independent balance for the enclosing hour including snow and the real hydraulic poststate.
    start=night['arrival']
    prior=start['hours'][-1]['post']
    start_mass=start['snow']['mass_kg_m2']
    start_heat=start['snow']['enthalpy_j_m2']
    ground=list(zip(layers(prior),layers(after),strict=True))
    hour_water=fsum([*(y[0]-x[0] for x,y in ground),mass,-start_mass,lost,
                     night['sublimation_kg_m2'],-amount])
    hour_heat=fsum([*(y[1]-x[1] for x,y in ground),h,-start_heat,-heat,
                    *(-night[k] for k in fluxes[:5]),*(-v for v in powers[:5])])
    close(hour_water,'hour six water',1e-9)
    close(hour_heat,'hour six heat')
    total_faces=[x+y for x,y in zip(night['soil_faces_j_m2'],faces,strict=True)]
    g=a['ground']
    require(g['q_sw_j_m2']==0 and g['accepted_steps']==night['accepted_pairs']+report['accepted_pairs'],'ground counts')
    close(g['q_lw_j_m2']-night[fluxes[3]]-powers[3],'ground LW')
    close(g['sensible_out_j_m2']+night[fluxes[4]]+powers[4],'ground sensible')
    close(g['snow_contact_out_j_m2']-night[fluxes[5]]-powers[5],'paired contact')
    require(total_faces==[g['top_conduction_j_m2'],*g['internal_conduction_j_m2']]
            ==[g['top_litter_debit_j_m2'],*g['internal_owner_debits_j_m2']],'debits')
    require([-v for v in total_faces]==[g['top_soil_credit_j_m2'],*g['internal_receiver_credits_j_m2']],'credits')
    t=a['transport']
    require(t['zero_edge_plan'] is True and t['gross_edges']==t['edge_count']==t['accepted_lambda_steps']==0,'empty transfers')
    require(t['ingress_kg_m2']==t['ingress_j_m2']==t['runoff_kg_m2']==t['runoff_j_m2']==0,'WB14 dry')
    require(t['energy_residual_j_m2']==t['mass_residual_kg_m2']==0,'hydraulic closure')
    for txn in (g,t):
        require(txn['soil_melt_kg_m2']==txn['soil_freeze_kg_m2']==[0.]*10,'no phase change')
    for i,(x,y) in enumerate(ground[1:]):
        close(y[1]-x[1]-total_faces[i]+(total_faces[i+1] if i<9 else 0),'hour six soil')
    litter_in=fsum((night[fluxes[3]],night[fluxes[4]],-night[fluxes[5]],
                    powers[3],powers[4],-powers[5],-total_faces[0]))
    close(after['litter'][1]-prior['litter'][1]-litter_in,'hour six litter')
    close(h-start_heat-heat-fsum([night[k] for k in fluxes[:3]]+
          powers[:3]+[night[fluxes[5]],powers[5]]),'hour six snow')
    pairs=list(zip(layers(start['initial']),layers(after),strict=True))
    net=[fsum([hour['q_sw_j_m2'],hour['q_lw_j_m2'],-hour['sensible_out_j_m2']])
         for hour in start['hours']]
    water=fsum([*(y[0]-x[0] for x,y in pairs),mass,lost,night['sublimation_kg_m2'],
                -amount,-rows[4][5]*3600])
    energy=fsum([*(y[1]-x[1] for x,y in pairs),h,-heat,-start['snow']['enthalpy_j_m2'],
                 *(-v for v in net),*(-night[k] for k in fluxes[:5]),*(-v for v in powers[:5])])
    close(water,'six hour water',1e-9)
    close(energy,'six hour energy')
    return dict(hour_water=hour_water,hour_heat=hour_heat,water_kg_m2=water,heat_j_m2=energy,max_heat_error=max(errors[1:13]+errors[15:]),
                max_water_error=max(errors[0],errors[13]),accepted=report['accepted_pairs'])

if __name__=='__main__':
    path=Path(sys.argv[1])
    raw=path.read_bytes()
    data=json.loads(raw,object_pairs_hook=unique)
    print(audit(data))
    mutations=[
        ('cover','history_kg_m2'), ('cover','fraction'), ('cover','next_clock'),
        ('thermal','sublimation_kg_m2'), ('thermal','litter_to_snow_j_m2'),
        ('snow','mass_kg_m2'), ('snow','enthalpy_j_m2'), ('snow','age_days'),
        ('deposit','donor_temperature_k'), ('deposit','enthalpy_j_m2'), ('deposit','mass_kg_m2'),
        ('thermal','soil_faces_j_m2',4), ('state','soil',0,1), ('night','end_s'),
        ('ground','snow_contact_out_j_m2'), ('ground','internal_owner_debits_j_m2',3),
        ('transport','edge_count'), ('transport','ingress_kg_m2'), ('paired_bias',)]
    for keys in mutations:
        trace=corrupt=deepcopy(data)
        if keys[0]=='paired_bias':
            trace['thermal']['snow_lw_j_m2']+=1.
            trace['thermal']['snow_vapor_j_m2']-=1.
        else:
            for key in keys[:-1]:
                trace=trace[key]
            trace[keys[-1]]+=1
        try:
            audit(corrupt)
        except ValueError:
            continue
        raise ValueError(('missed mutation',keys))
    for name in sys.argv[2:]:
        manifest=json.loads(Path(name).read_bytes(),object_pairs_hook=unique)
        require(manifest['schema']=='openwepp-rme-six-manifest-v1','manifest')
        require(manifest['result_sha256']==sha256(raw).hexdigest(),'digest')
        require(Path(manifest['manifest_path'])==Path(name),'manifest path')
        require(Path(manifest['result_path'])==Path(name).parent/path.name,'result path')
        require(manifest['worker_hillslope_job_id']==(5 if Path(name).parent.name=='worker' else None),'worker')
        for k in ('run_id','hillslope_id','lane_id'):
            require(manifest[k]==data[k],k)
    print(len(mutations), "mutations rejected including balanced bias, all supplied manifests verified")
