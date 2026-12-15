"""Independent sunrise readback of the publication and both cover clocks."""
from pathlib import Path
from copy import deepcopy
from math import exp,cos,pi,fsum,tanh
from hashlib import sha256
import sys,json
here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'noon'))
import audit as earlier
from audit import unique,require,close,keys
prior=json.loads((here.parent/'noon/noon.json').read_bytes(),object_pairs_hook=unique)
baseline=earlier.audit(prior)
oracle=json.loads((here/'oracle.json').read_bytes())
rows=earlier.earlier.rows

def donor(d):
    ta,q,_,_,p,rate = rows[12][:6]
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
    close(t-oracle['temp'],'dry bracket',5e-9)
    require(d['source']=='GFS-sflux-20240501T00Z-f013-RME-dry-endpoint' and
            d['support']=='tile:1:provider:2:clock:25:end:46800:event:57:kg_m2_tile','source')
    amount = rate*3600
    heat = amount*2106*dt
    require(amount==d['mass_kg_m2']==oracle['amount'],'input mass')
    close(heat-d['enthalpy_j_m2'],'input energy')
    close(heat-oracle['donor'],'independent donor')
    return amount, heat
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
    close(g['q_sw_j_m2']-fsum(x['litter_sw_j_m2'] for x in pair),'solar ground')
    for name,key,sign in [('q_lw_j_m2',keys[3],1),('sensible_out_j_m2',keys[4],-1),
                          ('snow_contact_out_j_m2',keys[5],1)]:
        close(g[name]-sign*fsum(r[key] for r in pair),name)
    faces=[x+y for x,y in zip(*(r['soil_faces_j_m2'] for r in pair),strict=True)]
    require(faces==[g['top_conduction_j_m2'],*g['internal_conduction_j_m2']]
            ==[g['top_litter_debit_j_m2'],*g['internal_owner_debits_j_m2']],'debit')
    require([-v for v in faces]==[g['top_soil_credit_j_m2'],*g['internal_receiver_credits_j_m2']],'credit')

def audit(a):
    require(a['noon']==prior and a['schema']=='openwepp-rme-may-sunrise-v1' and
            a['end_s']==46800 and a['completed_day'] is False,'prefix')
    require(all(a[k]==prior[k] for k in ('run_id','lane_id','hillslope_id')),'identity')
    amount,heat=donor(a['deposit'])
    prev=prior['hours'][-1]['clocks'][-1]
    hour=a['hour']
    require(hour['end_s']==46800,'hour')
    check_ground(hour)
    errors=[]
    max_diff=[0.,0.,0.]
    for i,c in enumerate(hour['clocks']):
        s,r,u=c['state'],c['thermal'],c['snow']
        start=prev['state']
        old=prev['snow']
        cover=c['cover']
        require(c['ordinal']==24+i and cover['next_clock']==25+i and
                cover['start_s']==(25+i)*1800 and cover['end_s']==(26+i)*1800,'ordinal')
        require(r['reversal_s'] is None and r['sublimation_kg_m2']==r['vapor_out_j_m2']==0 and
                r['accepted_pairs']>0 and r['rejected_pairs']>=0,'frost only')
        frost=r['frost_kg_m2']
        require(frost>0 and r['vapor_in_j_m2']>0,'gross')
        close(r['vapor_in_j_m2']-frost*(333600+2501000+1846*(rows[12][0]-273.15)),'air donor')
        close(r['snow_vapor_j_m2']-r['vapor_in_j_m2'],'net')
        f=prev['cover']['fraction']
        hist=max(prev['cover']['history_kg_m2'],old['mass_kg_m2'])
        if i:
            f=1-(1-tanh(.1*amount))*(1-f)
            hist=(old['mass_kg_m2']+amount)/(.5*(1+cos(pi*(1-f)**(1/8))))+amount
        require(cover['fraction']==f and cover['history_kg_m2']==hist+frost and
                cover['prior_drainage_kg_m2']==0,'cover and frost')
        require(u['event_id']==(57 if i else 29) and
                u['source']==(a['deposit']['source'] if i else old['source']),'endpoint')
        m,h=u['mass_kg_m2'],u['enthalpy_j_m2']
        require(u['liquid_m']==u['refrozen_m']==0 and u['density_kg_m3']==100 and
                h<0 and 4<=m/f<=11,'cold geometry')
        close(m-u['swe_m']*1000,'SWE',1e-9)
        close(m-u['thickness_m']*100,'depth',1e-9)
        close(h-2100*m*u['temperature_c'],'temperature')
        close(h+u['cold_content_j_m2'],'cold content')
        a1,b1=r['snow_sw_j_m2'],r['litter_sw_j_m2']
        require((i==0 and a1==b1==0) or
                (i==1 and min(a1,b1)>0 and a1+b1<=3600*sum(rows[12][-4:])),'solar')
        require(s['litter'][0]==start['litter'][0]==0,'dry')
        close(2600.1*(s['litter'][2]-273.15)-s['litter'][1],'litter temperature')
        faces=r['soil_faces_j_m2']
        require(len(s['soil'])==len(faces)==10,'soil count')
        ds=[]
        for j,(x,y) in enumerate(zip(start['soil'],s['soil'],strict=True)):
            require(x[0]==y[0] and y[2]>273.15,'soil water')
            ds.append(y[1]-x[1])
            close(ds[-1]-faces[j]+(faces[j+1] if j<9 else 0),'soil heat')
        flux=[r[key] for key in keys]
        dm=fsum([m,-old['mass_kg_m2'],-i*amount,-frost])
        dh=h-old['enthalpy_j_m2']-i*heat
        dl=s['litter'][1]-start['litter'][1]
        close(dm,'ice mass',1e-9)
        close(dh-a1-sum(flux[:3])-flux[5],'ice')
        close(dl-b1-sum(flux[3:5])+flux[5]+faces[0],'litter')
        balance=fsum([dh,dl,*ds,-a1,-b1,*(-v for v in flux[:5])])
        close(balance,'clock')
        errors.append((dm,balance))
        ref=oracle['clocks'][i].copy()
        if i:
            ref[0],ref[1],ref[-1]=oracle['mass'],oracle['heat'],oracle['age']
        vals=[m,h,s['litter'][1],*ds,0.,frost,*flux,*faces,r['vapor_in_j_m2'],0.,a1,b1,u['age_days']]
        for j,(x,y) in enumerate(zip(vals,ref,strict=True)):
            idx=0 if j in (0,13,14) else 2 if j==35 else 1
            close(x-y,('independent',i,j),1e-6 if idx==1 else 1e-9)
            max_diff[idx]=max(max_diff[idx],abs(x-y))
        prev=c
    for j,key in enumerate(['water_kg_m2','heat_j_m2']):
        err=fsum(x[j] for x in errors)
        tol=1e-6 if j else 1e-9
        close(err,key,tol)
        close(err+baseline[key],'prefix '+key,tol)
    return dict(water_kg_m2=baseline['water_kg_m2']+sum(x[0] for x in errors),
                heat_j_m2=baseline['heat_j_m2']+sum(x[1] for x in errors),max_mass_heat_age=max_diff)
if __name__=='__main__':
    path=Path(sys.argv[1])
    raw=path.read_bytes()
    data=json.loads(raw,object_pairs_hook=unique)
    print(audit(data))
    cases=[('ground','q_sw_j_m2'),('transport','gross_edges'),('state','soil',1,1),
           ('clocks',0,'ordinal'),('clocks',0,'thermal','snow_sw_j_m2'),
           ('clocks',1,'thermal','soil_faces_j_m2',9),('clocks',1,'snow','age_days'),
           ('clocks',1,'snow','mass_kg_m2'),('clocks',1,'cover','history_kg_m2'),
           ('clocks',0,'snow','event_id'),('clocks',1,'thermal','vapor_in_j_m2'),
           ('cancel',),('deposit','donor_temperature_k')]
    for route in cases:
        copy=deepcopy(data)
        current=copy if route[0]=='deposit' else copy['hour']
        if route[0]=='cancel':
            r=current['clocks'][1]['thermal']
            r['snow_sw_j_m2']+=1.
            r['snow_sensible_j_m2']-=1.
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
        require(manifest['schema']=='openwepp-rme-sunrise-manifest-v1','manifest')
        require(manifest['result_sha256']==sha256(raw).hexdigest(),'digest')
        require(Path(manifest['manifest_path'])==Path(name),'manifest path')
        require(Path(manifest['result_path'])==Path(name).parent/path.name,'result path')
        require(manifest['worker_hillslope_job_id']==(5 if Path(name).parent.name=='worker' else None),'worker')
        for k in ('run_id','hillslope_id','lane_id'):
            require(manifest[k]==data[k],k)
    print(len(cases), "mutations rejected including balanced bias, all supplied manifests verified")
