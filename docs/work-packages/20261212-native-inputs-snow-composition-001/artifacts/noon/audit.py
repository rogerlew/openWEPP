"""Reconstruct the noon receipt chain independently of the production integrator."""
from pathlib import Path
import json, sys
from copy import deepcopy
from hashlib import sha256
from math import fsum, isfinite
here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'six'))
from importlib.util import spec_from_file_location, module_from_spec
spec=spec_from_file_location("six_audit",here.parent/"six/audit.py")
earlier=module_from_spec(spec)
spec.loader.exec_module(earlier)

def require(ok,why):
    if not ok:
        raise ValueError(why)

def close(x,why,tol=1e-6):
    require(isfinite(x) and abs(x)<=tol,(why,x,tol))

def unique(items):
    require(len(dict(items))==len(items),'duplicate JSON key')
    return dict(items)

prior=json.loads((here.parent/'six/six.json').read_bytes())
baseline=earlier.audit(prior)
oracle=json.loads((here/'oracle.json').read_bytes())
keys=earlier.fluxes

def check_ground(hour):
    pair=[c['thermal'] for c in hour['clocks']]
    require(len(pair)==2,'two clocks')
    g=hour['ground']
    t=hour['transport']
    require(t['zero_edge_plan'] is True and t['gross_edges']==t['edge_count']==t['accepted_lambda_steps']==0,'transfers')
    require(t['ingress_kg_m2']==t['ingress_j_m2']==t['runoff_kg_m2']==t['runoff_j_m2']==0,'WB14')
    require(t['energy_residual_j_m2']==t['mass_residual_kg_m2']==0,'transport')
    require(hour['state']==hour['clocks'][-1]['state'],'thermal/transport')
    for phase in (g,t):
        require(phase['soil_melt_kg_m2']==phase['soil_freeze_kg_m2']==[0.]*10,'soil phase')
    require(g['accepted_steps']==sum(r['accepted_pairs'] for r in pair),'step count')
    require(g['q_sw_j_m2']==0,'night solar')
    for name,key,sign in [('q_lw_j_m2',keys[3],1),('sensible_out_j_m2',keys[4],-1),
                          ('snow_contact_out_j_m2',keys[5],1)]:
        close(g[name]-sign*fsum(r[key] for r in pair),name)
    faces=[x+y for x,y in zip(*(r['soil_faces_j_m2'] for r in pair),strict=True)]
    require(faces==[g['top_conduction_j_m2'],*g['internal_conduction_j_m2']]
            ==[g['top_litter_debit_j_m2'],*g['internal_owner_debits_j_m2']],'debit')
    require([-v for v in faces]==[g['top_soil_credit_j_m2'],*g['internal_receiver_credits_j_m2']],'credit')

def audit(a):
    require(a['six']==prior and len(a['hours'])==6,'prefix')
    require(a['schema']=='openwepp-rme-may-noon-v1' and a['completed_day'] is False and a['end_s']==43200,'schema')
    require(all(a[k]==prior[k] for k in ('run_id','lane_id','hillslope_id')),'identity')
    before=prior['state']
    ice=prior['snow']
    history=prior['cover']['history_kg_m2']
    residuals=[]
    max_energy=max_mass=max_age=0.
    sublimated=frost=0.
    for index,hour in enumerate(a['hours'],7):
        require(hour['end_s']==index*3600,'hour clock')
        check_ground(hour)
        for part,c in enumerate(hour['clocks']):
            ordinal=2*index-2+part
            ref=oracle[ordinal-12]
            r=c['thermal']
            u=c['snow']
            cover=c['cover']
            after=c['state']
            require(c['ordinal']==ordinal==ref['ordinal'] and cover['next_clock']==ordinal+1,'ordinal')
            require(cover['start_s']==1800*(ordinal+1) and cover['end_s']==1800*(ordinal+2),'clock')
            require(r['accepted_pairs']>0 and r['rejected_pairs']>=0,'steps')
            loss=r['sublimation_kg_m2']
            gain=r['frost_kg_m2']
            incoming=r['vapor_in_j_m2']
            outgoing=r['vapor_out_j_m2']
            require((loss>0)==(outgoing>0)==(ordinal<=18) and
                    (gain>0)==(incoming>0)==(ordinal>=18) and min(loss,gain,incoming,outgoing)>=0,'direction')
            close(r['snow_vapor_j_m2']-incoming+outgoing,'directional enthalpy')
            if ordinal==18:
                close(r['reversal_s']-ref['event_s'],'event')
            else:
                require(r['reversal_s'] is None,'extra event')
            history=max(history,ice['mass_kg_m2'])+gain
            require(cover['fraction']==prior['cover']['fraction'] and cover['prior_drainage_kg_m2']==0
                    and history==cover['history_kg_m2'],'gross history')
            mass=u['mass_kg_m2']
            heat=u['enthalpy_j_m2']
            require(heat<0 and mass>0 and u['source']==ice['source'] and u['event_id']==29,'mixed store')
            require(u['liquid_m']==u['refrozen_m']==0 and u['density_kg_m3']==100,'dry')
            close(u['swe_m']*1000-mass,'SWE',1e-9)
            close(u['thickness_m']*100-mass,'depth',1e-9)
            close(u['temperature_c']*2100*mass-heat,'temperature')
            close(u['cold_content_j_m2']+heat,'cold content')
            require(after['litter'][0]==before['litter'][0]==0,'litter water')
            close(2600.1*(after['litter'][2]-273.15)-after['litter'][1],'litter heat')
            faces=r['soil_faces_j_m2']
            require(len(faces)==len(after['soil'])==10,'soil layers')
            delta=[]
            for i,(x,y) in enumerate(zip(before['soil'],after['soil'],strict=True)):
                require(x[0]==y[0] and y[2]>273.15,'soil water')
                delta.append(y[1]-x[1])
                close(delta[-1]-faces[i]+(faces[i+1] if i<9 else 0),'soil heat')
            flux=[r[k] for k in keys]
            dl=after['litter'][1]-before['litter'][1]
            ds=heat-ice['enthalpy_j_m2']
            close(ds-fsum(flux[:3])-flux[5],'snow')
            close(dl-fsum(flux[3:5])+flux[5]+faces[0],'litter')
            dm=fsum([mass,-ice['mass_kg_m2'],loss,-gain])
            dh=fsum([ds,dl,*delta,*(-v for v in flux[:5])])
            close(dm,'water',1e-9)
            close(dh,'heat')
            residuals.append((dm,dh))
            sublimated+=loss
            frost+=gain
            values=[mass,heat,after['litter'][1],*delta,loss,gain,*flux,*faces,incoming,outgoing,u['age_days']]
            for k,(v,w) in enumerate(zip(values,ref['values'],strict=True)):
                diff=abs(v-w)
                if k in (0,13,14):
                    max_mass=max(max_mass,diff)
                elif k==33:
                    max_age=max(max_age,diff)
                else:
                    max_energy=max(max_energy,diff)
                close(diff,('independent clock',ordinal,k),1e-9 if k in (0,13,14,33) else 1e-6)
            before=after
            ice=u
        close(fsum(x[0] for x in residuals[-2:]),'hour water',1e-9)
        close(fsum(x[1] for x in residuals[-2:]),'hour heat')
    water=fsum([baseline['water_kg_m2'],*(x[0] for x in residuals)])
    energy=fsum([baseline['heat_j_m2'],*(x[1] for x in residuals)])
    close(water,'noon water',1e-9)
    close(energy,'noon energy')
    return dict(water_kg_m2=water,heat_j_m2=energy,max_mass=max_mass,max_heat=max_energy,
                max_age=max_age,frost=frost,sublimated=sublimated)

if __name__=='__main__':
    path=Path(sys.argv[1])
    raw=path.read_bytes()
    data=json.loads(raw,object_pairs_hook=unique)
    print(audit(data))
    cases=[('ground','snow_contact_out_j_m2'),('transport','gross_edges'),('state','soil',1,1),
           ('clocks',0,'ordinal'),('clocks',0,'thermal','reversal_s'),('clocks',0,'thermal','vapor_out_j_m2'),
           ('clocks',0,'thermal','soil_faces_j_m2',8),('clocks',0,'snow','age_days'),
           ('clocks',0,'snow','mass_kg_m2'),('clocks',0,'cover','history_kg_m2'),
           ('cancel',),('net_only',)]
    for route in cases:
        copy=deepcopy(data)
        current=copy['hours'][3]
        r=current['clocks'][0]['thermal']
        if route[0]=='cancel':
            r['snow_lw_j_m2']+=1.
            r['snow_sensible_j_m2']-=1.
        elif route[0]=='net_only':
            r['frost_kg_m2']-=r['sublimation_kg_m2']
            r['sublimation_kg_m2']=0
        else:
            for k in route[:-1]:
                current=current[k]
            current[route[-1]]+=1
        try:
            audit(copy)
        except ValueError:
            continue
        raise ValueError(('missed corruption',route))
    for name in sys.argv[2:]:
        manifest=json.loads(Path(name).read_bytes(),object_pairs_hook=unique)
        require(manifest['schema']=='openwepp-rme-noon-manifest-v1','manifest')
        require(manifest['result_sha256']==sha256(raw).hexdigest(),'digest')
        require(Path(manifest['manifest_path'])==Path(name),'manifest path')
        require(Path(manifest['result_path'])==Path(name).parent/path.name,'result path')
        require(manifest['worker_hillslope_job_id']==(5 if Path(name).parent.name=='worker' else None),'worker')
        for k in ('run_id','hillslope_id','lane_id'):
            require(manifest[k]==data[k],k)
    print(len(cases), "mutations rejected including balanced bias, all supplied manifests verified")
