#!/usr/bin/env python3
"""Strict canonical wet/bare arm comparison; runner banners are tolerated."""
import argparse,json,math
from pathlib import Path
M,E,T=1e-9,1e-6,1e-6
MF={'s','b','w','i','ice_in','ice_out','liquid_in','liquid_out','litter_ice_in','litter_ice_out','melt','freeze','drainage'}
CRm={'mass_residual_kg_m2','liquid_phase_residual_kg_m2','ice_phase_residual_kg_m2'}; CRe={'energy_residual_j_m2','radiation_component_residual_j_m2','sensible_component_residual_j_m2','soil_receiver_max_residual_j_m2'}
def load(p):
 s=p.read_text(); i=s.find('{')
 if i<0: raise ValueError('no JSON after runner banner')
 return json.JSONDecoder().raw_decode(s[i:])[0]
def add(o,p,k,a=None,b=None):o.append((p,k,a,b))
def tree(a,b,p,o):
 if type(a)!=type(b):return add(o,p,'type',type(a).__name__,type(b).__name__)
 if isinstance(a,dict):
  if set(a)!=set(b):add(o,p,'keys',sorted(a),sorted(b))
  for k in set(a)&set(b):tree(a[k],b[k],p+'.'+k,o)
 elif isinstance(a,list):
  if len(a)!=len(b):add(o,p,'cardinality',len(a),len(b))
  for n,(x,y) in enumerate(zip(a,b)):tree(x,y,f'{p}[{n}]',o)
 elif isinstance(a,(int,float)) and not isinstance(a,bool):
  if not math.isfinite(a) or not math.isfinite(b):add(o,p,'nonfinite',a,b)
  elif abs(a-b)>(M if p.rsplit('.',1)[-1] in MF else E):add(o,p,'delta',a-b,M if p.rsplit('.',1)[-1] in MF else E)
 elif a!=b:add(o,p,'identity',a,b)
def close(x,p,o,bare=False):
 for k in (CRm if bare else {'mass_residual_kg_m2'})|CRe:
  if k not in x:add(o,p+'.'+k,'missing');continue
  v=x[k]; z=M if k in CRm else E
  if not isinstance(v,(int,float)) or not math.isfinite(v):add(o,p+'.'+k,'nonfinite',v)
  elif abs(v)>z:add(o,p+'.'+k,'absolute-closure',v,z)
def events(a,b,p,o):
 a=a.get('localized_events',[]) if isinstance(a,dict) else []
 b=b.get('localized_events',[]) if isinstance(b,dict) else []
 if len(a)!=len(b):add(o,p,'cardinality',len(a),len(b))
 for n,(x,y) in enumerate(zip(a,b)):
  q=f'{p}[{n}]'
  for k in ('kind','simultaneous_candidates'):
   if x.get(k)!=y.get(k):add(o,q+'.'+k,'identity',x.get(k),y.get(k))
  xv,yv=x.get('elapsed_s'),y.get('elapsed_s')
  if not all(isinstance(v,(int,float)) and math.isfinite(v) for v in (xv,yv)):add(o,q+'.elapsed_s','nonfinite',xv,yv)
  elif abs(xv-yv)>T:add(o,q+'.elapsed_s','time-delta',xv-yv,T)
def main():
 q=argparse.ArgumentParser();q.add_argument('arm10',type=Path);q.add_argument('arm3',type=Path);z=q.parse_args();a,b=load(z.arm10),load(z.arm3);o=[]
 if a.get('status')!='DIAGNOSTIC_EXECUTED_52_THROUGH_95' or b.get('status')!='DIAGNOSTIC_EXECUTED_52_THROUGH_95':add(o,'status','incomplete',a.get('status'),b.get('status'))
 if a.get('cap_s')!=900. or b.get('cap_s')!=900.:add(o,'cap_s','canonical-cap',a.get('cap_s'),b.get('cap_s'))
 if a.get('contact_arm_s')!=10. or b.get('contact_arm_s')!=3.:add(o,'contact_arm_s','distinct-canonical-arms',a.get('contact_arm_s'),b.get('contact_arm_s'))
 if len(a.get('rows',[]))!=44 or len(b.get('rows',[]))!=44:add(o,'rows','required-cardinality',len(a.get('rows',[])),len(b.get('rows',[])))
 for k in ('schema','version','method','input_sha256','raw_thermal_sha256','raw_solar_sha256','contact_sha256','event_sha256','source_sha256'):
  if k not in a or k not in b:add(o,'identity.'+k,'missing',k in a,k in b)
  elif a[k]!=b[k]:add(o,'identity.'+k,'identity',a[k],b[k])
 for n,(x,y) in enumerate(zip(a.get('rows',[]),b.get('rows',[]))):
  p=f'rows[{n}]'; keys=('state','common_ledger','bare_ledger') if n==0 else ('state','ledger'); cs=('common_closure','bare_closure') if n==0 else ('closure',); ts=('contact_elapsed_s','s0_elapsed_s','bare_duration_s') if n==0 else ('duration_s',)
  if x.get('ordinal')!=52+n or y.get('ordinal')!=52+n:add(o,p+'.ordinal','chronology',x.get('ordinal'),y.get('ordinal'))
  for k in keys:
   if k not in x or k not in y:add(o,p+'.'+k,'missing',k in x,k in y)
   else:tree(x[k],y[k],p+'.'+k,o)
  for k in cs:
   if k not in x or k not in y:add(o,p+'.'+k,'missing',k in x,k in y)
   else:close(x[k],p+'.'+k+'.arm10',o,k=='bare_closure' or n>0);close(y[k],p+'.'+k+'.arm3',o,k=='bare_closure' or n>0);tree({i:j for i,j in x[k].items() if 'scale' not in i},{i:j for i,j in y[k].items() if 'scale' not in i},p+'.'+k,o)
  for k in ts:
   if k not in x or k not in y:add(o,p+'.'+k,'missing',k in x,k in y)
   elif not all(isinstance(v,(int,float)) and math.isfinite(v) for v in (x[k],y[k])):add(o,p+'.'+k,'nonfinite',x[k],y[k])
   elif abs(x[k]-y[k])>T:add(o,p+'.'+k,'time-delta',x[k]-y[k],T)
  events(x.get('trace',{}),y.get('trace',{}),p+'.events',o)
 tree(a.get('final_state'),b.get('final_state'),'final_state',o)
 for label,v in (('arm10',a.get('next_clock_witness')),('arm3',b.get('next_clock_witness'))):
  if not isinstance(v,dict):add(o,'next_clock_witness.'+label,'missing',v)
  else:
   if v.get('ordinal')!=96:add(o,'next_clock_witness.'+label+'.ordinal','identity',v.get('ordinal'),96)
   if v.get('snow_mass_kg_m2')!=0. or v.get('cover_complete') is not True:add(o,'next_clock_witness.'+label+'.cover','history-cover',v.get('snow_mass_kg_m2'),v.get('cover_complete'))
   if v.get('history_replayed') is not False:add(o,'next_clock_witness.'+label+'.history_replayed','history-binding',v.get('history_replayed'),False)
 tree(a.get('next_clock_witness'),b.get('next_clock_witness'),'next_clock_witness',o)
 physical=[x for x in o if x[1] in ('delta','absolute-closure','time-delta','nonfinite')]
 protocol=[x for x in o if x not in physical]
 print(json.dumps({'schema':'openwepp.wet-bare-canonical-arm-comparison','status':'PASS' if not o else 'FAIL','first_failure':None if not o else o[0],'failure_count':len(o),'physical_delta_count':len(physical),'protocol_failure_count':len(protocol),'physical_deltas':physical,'protocol_failures':protocol,'mass_tolerance_kg_m2':M,'energy_tolerance_j_m2':E,'event_time_tolerance_s':T},indent=2));raise SystemExit(bool(o))
if __name__=='__main__':main()
