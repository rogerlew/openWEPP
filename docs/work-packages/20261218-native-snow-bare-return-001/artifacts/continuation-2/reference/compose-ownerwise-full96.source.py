#!/usr/bin/env python3
"""Composed all-period ownerwise raw fold for the R16/R20 independent path."""
from __future__ import annotations
import copy, hashlib, json, math
from pathlib import Path

HERE=Path(__file__).resolve().parent; ROOT=HERE.parents[4]
PFX=Path('/workdir/.cache/openwepp/reference-inputs/native-snow-bare-return-20261218/may-bare-prefix-r13.json')
OWN=ROOT/'docs/work-packages/20261218-native-snow-bare-return-001/artifacts/validation/r16-owner-operands-arm{}.json'
FULL=HERE/'full96-r20-r2-arm{}.json'; TAIL=HERE/'r20-arm{}.stdout'
M,E=1e-9,1e-6
def load(p):
 t=Path(p).read_text(); return json.loads(t[t.index('{'):])
def close(v,n):
 if not math.isfinite(v) or abs(v)>E: raise ValueError(f'{n} {v}')
def fs(xs): return math.fsum(xs)
def soil(pre,post,faces,label):
 out=[]
 for i in range(10):
  r=post[i]-pre[i]-faces[i]+(faces[i+1] if i<9 else 0.);close(r,f'{label}.soil{i}');out.append(r)
 return out
def state(z): return z['snow_enthalpy_j_m2'],z['litter_enthalpy_j_m2'],z['soil_enthalpy_j_m2']
def prefix_rows(prefix,arm):
 out=[]
 for r in prefix['rows_by_producer_profile_arm'][arm]:
  tr=r['accepted_step_trace']; pre=tr[0]['state_pre_j_m2']; post=[r['litter_enthalpy_j_m2'],*r['soil_enthalpy_j_m2']]
  # raw fine operands: atmospheric remainder belongs to litter; face0 enters soil.
  ext=0.; faces=[0.]*10
  for s in tr:
   for side in ('fine_first','fine_second'):
    q=s[side+'_external_components']; ext+=q[0]+q[1]-q[2]+q[4]-q[5]+q[6]-q[7]
    dt=s['duration_s']/2.; f=s[side+'_operands']['interfaces_downward_w_m2']; faces=[a+dt*b for a,b in zip(faces,f,strict=True)]
  snow=r['endpoint_enthalpy_j_m2']; lr=post[0]-pre[0]-(ext-faces[0]); sr=soil(pre[1:],post[1:],faces,f'prefix{r["clock"]}')
  close(lr,f'prefix{r["clock"]}.litter');out.append((r['clock'],'separate',{'snow':0.,'litter':lr,'soil':sr,'faces':faces,'terms':{'external_litter_j_m2':ext,'arrival_snow_h_j_m2':snow}}))
 return out
def owner_rows(owners):
 out=[]
 for r in owners['rows']:
  a,b,g=r['raw_pre'],r['raw_post'],r['gross_operands'];f=g['soil_faces_j_m2']
  snow=(b['snow_enthalpy_j_m2']-a['snow_enthalpy_j_m2'])-(g['endpoint_enthalpy_j_m2']+g['frost_vapor_j_m2']-g['sublimation_vapor_j_m2']+g['snow_lw_j_m2']+g['snow_sensible_j_m2']+g['snow_sw_j_m2']+g['contact_to_snow_j_m2']-333600.*g.get('litter_drainage_kg_m2',0.))
  lit=(b['litter_enthalpy_j_m2']-a['litter_enthalpy_j_m2'])-(g['litter_lw_j_m2']+g['litter_sensible_j_m2']+g['litter_sw_j_m2']-g['contact_to_snow_j_m2']-f[0]+333600.*g.get('litter_drainage_kg_m2',0.))
  close(snow,f'owner{r["ordinal"]}.snow');close(lit,f'owner{r["ordinal"]}.litter');out.append((r['ordinal'],'separate',{'snow':snow,'litter':lit,'soil':soil(a['soil_enthalpy_j_m2'],b['soil_enthalpy_j_m2'],f,f'owner{r["ordinal"]}'),'faces':f,'terms':g}))
 return out
def tail_rows(full,tail):
 # exact common/s0/bare subsegments at 52, then raw tail ledgers 53--95.
 w=tail['rows']; r=w[0]; out=[]
 def conv(x): return {'snow_enthalpy_j_m2':0.,'litter_enthalpy_j_m2':x['h'],'soil_enthalpy_j_m2':x['soil_h']}
 a,b,c=map(conv,(r['common_pre_state'],r['s0_state'],r['state']))
 for label,pre,post,g in [('joint-common',a,b,r['common_ledger']),('bare52',b,c,r['bare_ledger'])]:
  ext=g['rl']+g['rs']+g['sensible']-g.get('ice_out_h',0.)-g.get('liquid_out_h',0.)-g.get('litter_ice_out_h',0.)
  resid=post['litter_enthalpy_j_m2']-pre['litter_enthalpy_j_m2']-(ext-g['soil_faces'][0]);close(resid,label+'.joint_litter');out.append((52,label,{'snow':0.,'litter':resid,'soil':soil(pre['soil_enthalpy_j_m2'],post['soil_enthalpy_j_m2'],g['soil_faces'],label),'faces':g['soil_faces'],'terms':g}))
 prev=c
 for r in w[1:]:
  post=conv(r['state']);g=r['ledger'];f=g['soil_faces'];ext=g['rl']+g['rs']+g['sensible']-g.get('ice_out_h',0.)-g.get('liquid_out_h',0.)-g.get('litter_ice_out_h',0.)-g.get('drainage_h',0.)
  resid=post['litter_enthalpy_j_m2']-prev['litter_enthalpy_j_m2']-(ext-f[0]);close(resid,f'bare{r["ordinal"]}.litter');out.append((r['ordinal'],'bare',{'snow':0.,'litter':resid,'soil':soil(prev['soil_enthalpy_j_m2'],post['soil_enthalpy_j_m2'],f,f'bare{r["ordinal"]}'),'faces':f,'terms':g}));prev=post
 return out
def compose(arm):
 p=load(PFX);o=load(OWN.with_name(OWN.name.format(arm)));f=load(FULL.with_name(FULL.name.format(arm)));t=load(TAIL.with_name(TAIL.name.format(arm)))
 rows=prefix_rows(p,arm)+owner_rows(o)+tail_rows(f,t)
 if [x[0] for x in rows if x[1] not in ('joint-common','bare52')]!=list(range(96)): raise ValueError('clock composition')
 periods={}
 for name,pred in {'day1':lambda n:n<48,'day2':lambda n:n>=48,'two-day':lambda n:True}.items():
  q=[v for n,_,v in rows if pred(n)]; periods[name]={'snow_residual_j_m2':fs(v['snow'] for v in q),'litter_or_joint_residual_j_m2':fs(v['litter'] for v in q),'soil_residuals_j_m2':[fs(v['soil'][i] for v in q) for i in range(10)],'faces_j_m2':[fs(v['faces'][i] for v in q) for i in range(10)],'raw_term_row_count':len(q)}
  close(periods[name]['snow_residual_j_m2'],name+'.snow');close(periods[name]['litter_or_joint_residual_j_m2'],name+'.litter')
  for i,x in enumerate(periods[name]['soil_residuals_j_m2']):close(x,f'{name}.soil{i}')
 return {'arm':arm,'periods':periods,'rows':len(rows),'source_hashes':{str(PFX):hashlib.sha256(PFX.read_bytes()).hexdigest(),str(OWN.with_name(OWN.name.format(arm))):hashlib.sha256(OWN.with_name(OWN.name.format(arm)).read_bytes()).hexdigest(),str(TAIL.with_name(TAIL.name.format(arm))):hashlib.sha256(TAIL.with_name(TAIL.name.format(arm)).read_bytes()).hexdigest()}}
def main():
 out={'status':'PASS_COMPOSED_OWNERWISE_RAW_FOLDS','arms':{a:compose(a) for a in ('10','3')},'source_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest()}
 (HERE/'composed-ownerwise-full96.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n');print(json.dumps({'status':out['status'],'output':str(HERE/'composed-ownerwise-full96.json'),'source_sha256':out['source_sha256']}))
if __name__=='__main__':main()
