"""Reconstruct May night balances from the committed CLI and supervisor output."""
from math import fsum, isfinite
from pathlib import Path
from hashlib import sha256
from copy import deepcopy
import json
import sys

here=Path(__file__).resolve().parent
ref=json.loads((here/'reference.json').read_bytes())
arrival=json.loads((here.parent/'may/arrival.json').read_bytes())
def require(ok,why):
    if not ok:
        raise ValueError(why)
def close(value,key,bound=1e-6):
    require(isfinite(value) and abs(value)<=bound,(key,value,bound))
def unique(items):
    require(len(dict(items))==len(items),'duplicate field')
    return dict(items)
def audit(a):
    require(a['schema']=='openwepp-rme-may-night-v1' and a['completed_day'] is False,'schema')
    require(a['arrival']==arrival,'changed arrival')
    require(all(a[k]==arrival[k] for k in ['run_id','lane_id','hillslope_id']),'identity')
    require((a['end_s'],a['next_clock'],a['prior_drainage_kg_m2'])==(19800,11,0),'clock')
    require(a['accepted_pairs']>0 and a['rejected_pairs']>=0,'step count')
    old=arrival['snow']
    post=a['snow']
    require(all(a[k]==old[k] for k in ['cover_fraction','history_kg_m2']),'history')
    require(all(post[k]==old[k] for k in ['source','event_id','density_kg_m3']),'donor')
    require(post['age_days']==1800/86400 and post['refrozen_m']==post['liquid_m']==0,'age/phase')
    ice=post['mass_kg_m2']
    h=post['enthalpy_j_m2']
    lost=a['sublimation_kg_m2']
    require(0<ice<old['mass_kg_m2'] and h<old['enthalpy_j_m2']<0 and lost>0,'sublimation')
    require(post['thickness_m']==ice/100 and post['cold_content_j_m2']==-h,'geometry')
    close(post['swe_m']*1000-ice,'SWE',1e-9)
    close(post['temperature_c']*2100*ice-h,'ice temperature')
    before=arrival['hours'][-1]['post']
    after=a['post']
    require(before['litter'][0]==after['litter'][0]==0 and after['litter'][2]<273.15,'dry litter')
    close(2600.1*(after['litter'][2]-273.15)-after['litter'][1],'litter temperature')
    dl=after['litter'][1]-before['litter'][1]
    ds=h-old['enthalpy_j_m2']
    water=fsum((ice,-old['mass_kg_m2'],lost))
    close(water,'water',1e-9)
    faces=a['soil_faces_j_m2']
    require(len(faces)==10,'face count')
    deltas=[]
    for i,(x,y) in enumerate(zip(before['soil'],after['soil'],strict=True)):
        require(x[0]==y[0] and y[2]>273.15,'unfrozen soil')
        deltas.append(y[1]-x[1])
        close(deltas[-1]-faces[i]+(faces[i+1] if i<9 else 0),'soil divergence')
    powers=[a[k+'_j_m2'] for k in ['snow_lw','snow_sensible','snow_vapor','litter_lw','litter_sensible','litter_to_snow']]
    require(powers[2]<0 and powers[5]>0,'transfer direction')
    close(ds-fsum(powers[:3])-powers[5],'snow ledger')
    close(dl-fsum(powers[3:5])+powers[5]+faces[0],'litter ledger')
    heat=fsum([ds,dl,*deltas,*(-v for v in powers[:5])])
    close(heat,'whole heat')
    result=[ice,h,after['litter'][1],*deltas,lost,0.,*powers,*faces]
    errors=[]
    for i,(x,y) in enumerate(zip(result,ref,strict=True)):
        close(x-y,('independent DOP853',i),1e-9 if i in (0,13,14) else 1e-6)
        errors.append(abs(x-y))
    return dict(water_kg_m2=water,heat_j_m2=heat,max_energy_difference=max(errors[1:13]+errors[15:]),
                max_mass_difference=max(errors[0],errors[13]),sublimation_kg_m2=lost,accepted=a['accepted_pairs'])
if __name__=='__main__':
    path=Path(sys.argv[1])
    raw=path.read_bytes()
    data=json.loads(raw,object_pairs_hook=unique)
    print(audit(data))
    for key in ('snow_vapor_j_m2','litter_lw_j_m2','history_kg_m2','next_clock',
                'sublimation_kg_m2','litter_to_snow_j_m2','soil_faces_j_m2','paired_bias'):
        corrupt=deepcopy(data)
        if key=='paired_bias':
            corrupt['snow_lw_j_m2']+=1.
            corrupt['snow_vapor_j_m2']-=1.
        elif key=='soil_faces_j_m2':
            corrupt[key][4]+=1.
        else:
            corrupt[key]+=1.
        try:
            audit(corrupt)
        except ValueError:
            continue
        raise ValueError('missed mutation '+key)
    for name in sys.argv[2:]:
        manifest=json.loads(Path(name).read_bytes(),object_pairs_hook=unique)
        require(manifest['schema']=='openwepp-rme-night-manifest-v1','manifest')
        require(manifest['result_sha256']==sha256(raw).hexdigest(),'digest')
        require(Path(manifest['manifest_path'])==Path(name),'manifest path')
        require(Path(manifest['result_path'])==Path(name).parent/path.name,'result path')
        require(manifest['worker_hillslope_job_id']==(5 if Path(name).parent.name=='worker' else None),'worker')
        for k in ('run_id','hillslope_id','lane_id'):
            require(manifest[k]==data[k],k)
    print('eight mutations rejected including balanced bias, all supplied manifests verified')
