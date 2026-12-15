"""Independent warm June checks. Quantities per horizontal m². No solver calls."""
import copy
import json
import math
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
june = here.parent/'june'
weather = [list(map(float,x.split())) for x in (june/'point.txt').read_text().splitlines()[11:]]
rain = [x.split() for x in (june/'rain.log').read_text().splitlines()[:24]]
seed, = {line for line in (here.parent/'dated/replay.log').read_text().splitlines()
         if line.startswith('seed ')}
initial_h = list(map(float, re.findall(r'AreaEnergy\(([^)]+)\)', seed)))
initial_m = list(map(float, re.findall(r'AreaMass\(([^)]+)\)', seed)))[1:]
fsum = math.fsum


ENERGY = {f'{phase}_energy_{direction}' for phase in ('vapor','ice','liquid')
          for direction in ('in','out')}
LEDGER = ENERGY | set('liquid_in liquid_out ice_in ice_out rain_mass_in rain_energy_in '
                      'drain_mass_out drain_energy_out melt freeze'.split())
WB = {f'wb14_{edge}_{unit}' for edge in ('ingress','retention','runoff') for unit in ('mass','energy')}
WB_HOUR = WB | {'wb14_infiltration_mass','wb14_infiltration_energy','recorder_ingress_mass'}
DAILY_ZERO = ENERGY | WB | set('floor_drain_mass_out floor_drain_energy_out gross_melt gross_freeze '
                               'vapor_liquid_mass_in vapor_liquid_mass_out vapor_ice_mass_in '
                               'vapor_ice_mass_out plant_export_energy_credit plant_export_mass_credit '
                               'plant_export_energy_debit plant_export_mass_debit'.split())


class InvalidInventory(ValueError):
    pass


def require(ok, context):
    if not ok:
        raise InvalidInventory(context)


def audit(d):
    maxima = {'kg':0., 'J':0.}
    def close(delta, units, label):
        require(abs(delta) <= {'kg':1e-9, 'J':1e-6}[units], (label,delta,units))
        maxima[units] = max(maxima[units], abs(delta))

    def change(before, after, key):
        return fsum(b[key]-a[key] for a,b in zip(before, after, strict=True))

    def warm(state):
        require(len(state)==11 and all(x['temperature']>273.15 for x in state), 'warm grid')
        l = state[0]
        require(l['ice']==0 and l['liquid']==l['total_water'] and 0<=l['liquid']<=3.6,'litter')
        dt = l['temperature']-273.15
        close(l['enthalpy']-(2600.1*dt+l['liquid']*(333600+4218*dt)), 'J','litter caloric')
        for a,b in zip(d['initial'][1:],state[1:], strict=True):
            require(a['total_water']==b['total_water'], 'soil mass')
            latent = 333600*a['total_water']
            heat_capacity = (a['enthalpy']-latent)/(a['temperature']-273.15)
            require(heat_capacity > 0,'soil capacity')
            close(b['enthalpy']-latent-heat_capacity*(b['temperature']-273.15),'J','warm capacity')

    initial = d['initial']
    require([l['total_water'] for l in initial]==initial_m and
            [l['enthalpy'] for l in initial]==initial_h, 'independently checked June seed')
    warm(initial)
    require((d['ep'],d['ws'],d['plant_edges'])==(0,1,0),'plant')
    require(len(d['hours'])==24, 'clock')
    cursor = initial
    totals = {k:[] for k in ('q_sw','q_lw','sensible','top_litter_debit','top_soil_credit',
                             'internal_owner_debits','internal_receiver_credits',
                             'rain_mass_in','rain_energy_in')}
    for i,(h,w,row) in enumerate(zip(d['hours'],weather,rain,strict=True)):
        require((h['lane_index'],h['hour_index'],h['interval'],h['start_time_s'],h['duration_s'],
                 h['day_start_s'],h['day_end_s'])==(0,i,i+1,i*3600,3600,0,86400)
                and h['steps']>0 and h['steps']%2==0,'clock')
        t,q,u,v,p,rate,lw,vb,vd,nb,nd=w
        require(h['forcing']==dict(boundary_temperature=t,specific_humidity_kg_kg=q,
                rain_kg_m2_s=0,ground_snow_kg_m2=0,lw_down_w_m2=lw,sw_direct_vis_w_m2=vb,
                sw_diffuse_vis_w_m2=vd,sw_direct_nir_w_m2=nb,sw_diffuse_nir_w_m2=nd),'forcing')
        bound=h['boundary']
        require(abs(math.hypot(u,v)-bound['wind_m_s'])<=math.ulp(bound['wind_m_s']) and
                (bound['pressure_pa'],bound['pai'],bound['emissivity'],
                 bound['vis_albedo'],bound['nir_albedo'])==(p,0,.96,.10,.18),'bare boundary')
        mass, heat = rate*3600, float(row[3])
        require(int(row[0])==i+1 and mass==float(row[1]) and
                h['rain']==dict(mass=mass,enthalpy=heat,temperature=float(row[2]) if mass else 273.15),
                'rain source')
        sw=(.9*(vb+vd)+.82*(nb+nd))*3600
        close(h['q_sw']-sw,'J','solar')
        ledger=h['ledger']
        require(set(ledger)==LEDGER and set(h['wb'])==WB_HOUR,'hourly schema')
        close(ledger['rain_mass_in']-mass,'kg','precipitation')
        close(ledger['rain_energy_in']-heat,'J','supplied heat')
        require(all(x==0 for k,x in ledger.items() if k not in ('rain_mass_in','rain_energy_in'))
                and len(h['wb'])==9 and not any(h['wb'].values())
                and h['edges']==h['transport_edges']==0,'unexpected flux')
        for k in ('soil_melt','soil_freeze','transport_soil_melt','transport_soil_freeze'):
            require(h[k]==[0]*10,'soil phase')
        require(cursor==h['pre'] and h['post']==h['thermal'],'state custody')
        post=h['post']
        warm(post)
        delta=fsum((sw,h['q_lw'],-h['sensible'],heat))
        debits=[h['top_litter_debit']]+h['internal_owner_debits']
        credits=[h['top_soil_credit']]+h['internal_receiver_credits']
        require(len(debits)==len(credits)==10,'interfaces')
        for j,(outgoing,incoming) in enumerate(zip(debits,credits,strict=True)):
            close(outgoing+incoming,'J','face')
            close(post[j+1]['enthalpy']-cursor[j+1]['enthalpy']+incoming+
                  (debits[j+1] if j<9 else 0),'J','soil energy')
        close(post[0]['enthalpy']-cursor[0]['enthalpy']+debits[0]-delta,'J','litter energy')
        close(change(cursor,post,'total_water')-mass,'kg','hourly water')
        close(change(cursor,post,'enthalpy')-delta,'J','hourly heat')
        for k in totals:
            if k.startswith('internal_'):
                totals[k].extend(h[k])
            elif k in ('rain_mass_in','rain_energy_in','q_sw'):
                totals[k].append({'rain_mass_in':mass,'rain_energy_in':heat,'q_sw':sw}[k])
            else:
                totals[k].append(h[k])
        cursor=post
    require(cursor==d['final'],'terminal state')
    x={k:fsum(v) for k,v in totals.items()}
    require(set(x)|DAILY_ZERO==d['daily'].keys(),'daily keys')
    for k,value in d['daily'].items():
        if k in x:
            close(value-x[k],'kg' if k=='rain_mass_in' else 'J',k)
        else:
            require(value==0,k)
    net=fsum((x['rain_energy_in'],x['q_sw'],x['q_lw'],-x['sensible']))
    dm=change(initial,cursor,'total_water')
    dh=change(initial,cursor,'enthalpy')
    close(dm-x['rain_mass_in'],'kg','daily water')
    close(dh-net,'J','daily heat')
    return dict(accepted=sum(h['steps'] for h in d['hours']),maximum_absolute_errors=maxima,
                delta_mass=dm,delta_heat=dh,mass_residual=dm-x['rain_mass_in'],
                heat_residual=dh-net,fluxes=x)


if __name__=='__main__':
    data=json.loads(Path(sys.argv[1]).read_text())
    print(json.dumps(audit(data),indent=2))
    for path in [('hours',23,'duration_s'), ('hours',14,'ledger','rain_energy_in'),
                 ('hours',15,'rain','mass'), ('hours',2,'internal_owner_debits',4),
                 ('hours',0,'pre',1,'total_water'), ('hours',1,'wb','wb14_runoff_mass'),
                 ('daily','q_lw'),('final',9,'enthalpy')]:
        altered=copy.deepcopy(data)
        field=altered
        for k in path[:-1]:
            field=field[k]
        field[path[-1]]+=1
        try:
            audit(altered)
        except InvalidInventory as err:
            print('rejected',path,err)
        else:
            raise AssertionError(path)

    for path in [('daily','gross_freeze'),('hours',14,'ledger','drain_mass_out'),
                 ('hours',23,'wb','wb14_retention_mass')]:
        altered=copy.deepcopy(data)
        field=altered
        for k in path[:-1]:
            field=field[k]
        del field[path[-1]]
        try:
            audit(altered)
        except InvalidInventory as err:
            print('rejected omission',path,err)
        else:
            raise AssertionError(path)
