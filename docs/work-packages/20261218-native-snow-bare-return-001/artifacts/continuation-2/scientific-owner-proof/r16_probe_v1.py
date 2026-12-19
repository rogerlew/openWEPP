"""Frozen diagnostic: reconstruct R16 local owners from raw vectors, never residuals."""
import json, math, pathlib, hashlib
P=pathlib.Path(__file__).resolve().parents[2]/'independent-audit'
def load(p):return json.load(open(p))
raw=load(P/'contact-event-r45-r16-owner-vectors.raw.json')
pfx=load(pathlib.Path(raw['manifest']['bare']))
results=[]
for arm in ('10','3'):
 prev=pfx['rows_by_producer_profile_arm'][arm][-1]
 pre={'s':prev['endpoint_mass_kg_m2'],'sh':prev['endpoint_enthalpy_j_m2'],'lh':prev['litter_enthalpy_j_m2'],'soil':prev['soil_enthalpy_j_m2'],'w':0.}
 for r in raw['arms'][arm]['rows']:
  v=r['full_clock_closure']['post_state']; wet=r.get('owner_wet_vectors'); vap=[0.]*4; snowliq=[0.]*6
  if wet is None:w=0.
  elif wet['kind']=='cold_complete':
   z=wet['final_wet'];w=z[35];vap=[z[k]-wet['initial_wet'][k] for k in range(36,40)]
  else:
   z=wet['final_phase'];w=z[41];vap=[wet['prefix_wet'][k]-wet['initial_wet'][k]+z[k+6] for k in range(36,40)];snowliq=z[35:41]
  cond,evap,melt,drain,condh,evaph=snowliq
  post={'s':r['post']['absolute_snow_mass_kg_m2'],'sh':r['post']['snow_enthalpy_j_m2'],'lh':v[2],'soil':v[3:13],'w':w}
  a=r['endpoint_receipt'];am=0. if a is None else a['mass_kg_m2'];ah=0. if a is None else a['enthalpy_j_m2']
  operands={
   'snow_I':[post['s'],-pre['s'],-am,-v[13],v[14],melt],
   'snow_W':[0.,-melt,-cond,evap,drain],
   'snow_H':[post['sh'],-pre['sh'],-ah,-v[33],-v[17],-v[19],-v[21],-v[15],v[16],-condh,evaph,333600.*drain],
   'litter_W':[w,-pre['w'],-vap[0],vap[1],-drain],
   'litter_H':[post['lh'],-pre['lh'],-v[34],-v[18],-v[20],v[21],v[22],-333600.*drain,-vap[2],vap[3]],
  }
  for i in range(10):operands['soil%d_H'%i]=[post['soil'][i],-pre['soil'][i],-v[22+i],v[23+i] if i<9 else 0.]
  residuals={k:math.fsum(a) for k,a in operands.items()}
  bad={k:v for k,v in residuals.items() if abs(v)>(1e-6 if k.endswith('H') else 1e-9)}
  results.append({'arm':arm,'clock':r['ordinal'],'residuals':residuals,'bad':bad,'operands':operands})
  pre=post
out={'source_sha256':hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest(),'status':'DIAGNOSTIC_ONLY','rows':results}
pathlib.Path(__file__).with_suffix('.result.json').write_text(json.dumps(out,indent=2)+'\n')
print(json.dumps({'rows':len(results),'failures':[(r['arm'],r['clock'],r['bad']) for r in results if r['bad']]}))
