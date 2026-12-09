"""Independent printed-law admission-mode fixtures, including absent phases."""
import copy,json,math
from pathlib import Path
import reference as R
P=Path(__file__).resolve().parents[1]
source=json.loads((R.PRIOR/'inputs/physical.json').read_text())
rows=[]
def add(name,z,f,g,threshold=None):
    params=R.G._parameters_from_protocol({**R.physics.PROTOCOL,'geometry':g})
    l=R.G.litter_inverse(z[0],z[1],params.litter_dry_capacity_j_m2_k,params.litter_capacity_kg_m2)
    modes=[];bounds=[]
    for phase in ('liquid','ice'):
        theta=l.ice_kg_m2/params.litter_capacity_kg_m2 if phase=='ice' else (l.liquid_kg_m2/(params.litter_capacity_kg_m2-l.ice_kg_m2) if params.litter_capacity_kg_m2>l.ice_kg_m2 else 0.)
        upper=R.G.saturation_specific_humidity(l.temperature_k,f['pressure_pa'],phase)
        lower=.5*(1-math.cos(math.pi*theta))*upper
        q=f['specific_humidity_kg_kg']
        modes.append('Outgoing' if q<lower else 'Incoming' if q>upper else 'Deadband')
        bounds.append([lower,upper])
    rows.append(dict(case_id=name,geometry=g,forcing=f,z0=z,start_s=0.,target_s=1.,expected_modes=modes,bounds=bounds,threshold=threshold))
boundary={k:v for k,v in source['boundary'].items() if k not in ('provider','terminal_packet')}
for sample in source['samples']:
    f={**sample['forcing'],**boundary,'provider_id':source['boundary']['provider'],'canopy_provider_id':None,'start_s':0.,'duration_s':1.,'interval_id':1}
    add(sample['case_id'],sample['z'],f,sample.get('geometry',source['geometry']))
canonical_count=len(rows)
for base in [rows[0],rows[16],next(r for r in rows if r['case_id']=='mixed'),next(r for r in rows if r['case_id']=='dry')]:
    for phase in range(2):
        for endpoint in range(2):
            threshold=base['bounds'][phase][endpoint]
            for direction,q in [('below',math.nextafter(threshold,-math.inf)),('equal',threshold),('above',math.nextafter(threshold,math.inf))]:
                if q<0:continue
                f=copy.deepcopy(base['forcing']);f['specific_humidity_kg_kg']=q
                add(f"{base['case_id']}_{phase}_{endpoint}_{direction}",base['z0'],f,base['geometry'],[phase,endpoint,direction])
(P/'inputs/mode-controls.json').write_text(json.dumps({'canonical_count':canonical_count,'rows':rows},indent=2,allow_nan=False)+'\n')
print(json.dumps({'canonical':canonical_count,'total':len(rows)}))
