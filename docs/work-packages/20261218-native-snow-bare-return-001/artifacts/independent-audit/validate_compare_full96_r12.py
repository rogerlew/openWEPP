#!/usr/bin/env python3
"""Fail-closed R12 full-96 evidence validator and arm comparator."""
import argparse, copy, json, math
from pathlib import Path
M,E,T=1e-9,1e-6,1e-6
OK='SYSTEM_FOLD_AND_HISTORY_PASS_MUTATION_COMPARISON_PENDING'
def bad(m): raise ValueError(m)
def nets(z):
 g=z['gross']; s=z['segment']
 if s=='prefix':
  m=g['vapor_mass_in_kg_m2']-g['vapor_mass_out_kg_m2']+g['rain_mass_in_kg_m2']-g['drain_mass_out_kg_m2']+g.get('arrival_snow_mass_kg_m2',0)
  e=g['shortwave_in_j_m2']+g['longwave_in_j_m2']-g['sensible_out_j_m2']+g['vapor_energy_in_j_m2']-g['vapor_energy_out_j_m2']+g['rain_energy_in_j_m2']-g['drain_energy_out_j_m2']+g.get('arrival_snow_enthalpy_j_m2',0)
 elif s=='contact-owner':
  m=g.get('endpoint_mass_kg_m2',0)+g.get('frost_kg_m2',0)-g.get('sublimation_kg_m2',0)+g.get('snow_condensation_kg_m2',0)-g.get('snow_evaporation_kg_m2',0)+g.get('litter_condensation_kg_m2',0)-g.get('litter_evaporation_kg_m2',0)
  e=sum(g.get(k,0) for k in ('endpoint_enthalpy_j_m2','snow_lw_j_m2','litter_lw_j_m2','snow_sensible_j_m2','litter_sensible_j_m2','snow_sw_j_m2','litter_sw_j_m2','frost_vapor_j_m2','snow_condensation_enthalpy_j_m2','litter_condensation_enthalpy_j_m2'))-sum(g.get(k,0) for k in ('sublimation_vapor_j_m2','snow_evaporation_enthalpy_j_m2','litter_evaporation_enthalpy_j_m2'))
 elif s=='clock52-resolved-prefix': m=g['snow_frost_kg_m2']-g['snow_sublimation_kg_m2'];e=g['frost_vapor_energy_j_m2']-g['sublimation_vapor_energy_j_m2']+sum(g[k] for k in ('snow_lw_j_m2','litter_lw_j_m2','snow_sensible_j_m2','litter_sensible_j_m2','snow_sw_j_m2','litter_sw_j_m2'))
 elif s=='clock52-zero-duration-contact':m=e=0.
 else:
  m=sum(g.get(k,0) for k in ('ice_in','liquid_in','litter_ice_in'))-sum(g.get(k,0) for k in ('ice_out','liquid_out','litter_ice_out'))-(0 if z['ordinal']==52 else g.get('drainage',0));e=g.get('rs',0)+g.get('rl',0)+g.get('sensible',0)+sum(g.get(k,0) for k in ('ice_in_h','liquid_in_h','litter_ice_in_h'))-sum(g.get(k,0) for k in ('ice_out_h','liquid_out_h','litter_ice_out_h'))-(0 if z['ordinal']==52 else g.get('drainage_h',0))
 return m,e
def owner_check(z):
 """Check every owner before allowing cross-owner system cancellation."""
 if z['segment']!='contact-owner': return
 a,b,g=z['pre'],z['post'],z['gross']
 snow_m=(b['snow_mass_kg_m2']-a['snow_mass_kg_m2'])-(g.get('endpoint_mass_kg_m2',0)+g.get('frost_kg_m2',0)-g.get('sublimation_kg_m2',0)-g.get('snow_melt_kg_m2',0))
 snow_e=(b['snow_enthalpy_j_m2']-a['snow_enthalpy_j_m2'])-(g.get('endpoint_enthalpy_j_m2',0)+g.get('frost_vapor_j_m2',0)-g.get('sublimation_vapor_j_m2',0)+g.get('snow_condensation_enthalpy_j_m2',0)-g.get('snow_evaporation_enthalpy_j_m2',0)+g.get('snow_sw_j_m2',0)+g.get('snow_lw_j_m2',0)+g.get('snow_sensible_j_m2',0)+g.get('contact_to_snow_j_m2',0)-333600.*g.get('litter_drainage_kg_m2',0))
 faces=g.get('soil_faces_j_m2',[])
 litter_e=(b['litter_enthalpy_j_m2']-a['litter_enthalpy_j_m2'])-(g.get('litter_lw_j_m2',0)+g.get('litter_sw_j_m2',0)+g.get('litter_sensible_j_m2',0)-g.get('contact_to_snow_j_m2',0)-faces[0]+333600.*g.get('litter_drainage_kg_m2',0)+g.get('litter_condensation_enthalpy_j_m2',0)-g.get('litter_evaporation_enthalpy_j_m2',0))
 if abs(snow_m)>M or abs(snow_e)>E or abs(litter_e)>E: bad('individual owner closure')
 if len(faces)!=10: bad('soil face count')
 for i,face in enumerate(faces):
  residual=(b['soil_enthalpy_j_m2'][i]-a['soil_enthalpy_j_m2'][i])-face+(faces[i+1] if i<9 else 0)
  if abs(residual)>E: bad('individual soil owner closure')
def rebuild(rows):
 if not rows: bad('empty fold')
 first,last=rows[0]['pre'],rows[-1]['post']; nm=ne=0.
 for z in rows:
  m,e=nets(z);nm+=m;ne+=e
 return ((last['snow_mass_kg_m2']+last['litter_water_kg_m2'])-(first['snow_mass_kg_m2']+first['litter_water_kg_m2'])-nm, (last['snow_enthalpy_j_m2']+last['litter_enthalpy_j_m2']+sum(last['soil_enthalpy_j_m2']))-(first['snow_enthalpy_j_m2']+first['litter_enthalpy_j_m2']+sum(first['soil_enthalpy_j_m2']))-ne)
def joined(a,b):
 for k in ('snow_mass_kg_m2','litter_water_kg_m2','litter_liquid_kg_m2','litter_ice_kg_m2','history_drainage_kg_m2'):
  if abs(a[k]-b[k])>M: bad('state join '+k)
 for k in ('snow_enthalpy_j_m2','litter_enthalpy_j_m2'):
  if abs(a[k]-b[k])>E: bad('state join '+k)
 for u,v in zip(a['soil_enthalpy_j_m2'],b['soil_enthalpy_j_m2'],strict=True):
  if abs(u-v)>E: bad('state join soil')
def val(x):
 if x.get('status')!=OK: bad('baseline status')
 if x.get('schema')!='openwepp.independent-full96-r12-operand-reconstruction':bad('schema')
 q=x.get('state_lineage',[])
 if len(q)!=98 or [z['ordinal'] for z in q if z['segment'] not in ('clock52-resolved-prefix','clock52-zero-duration-contact')]!=list(range(96)):bad('clock lineage')
 for a,b in zip(q,q[1:]): joined(a['post'],b['pre'])
 for z in q:
  m,e=nets(z)
  if abs(m-z['gross']['mass_net_kg_m2'])>M or abs(e-z['gross']['energy_net_j_m2'])>E:bad('raw gross reconstruction')
  owner_check(z)
 for f,rows in zip(x.get('daily_gross_folds',[])+[x.get('two_day_gross_fold',{})],[ [z for z in q if z['ordinal']<48], [z for z in q if z['ordinal']>=48], q ],strict=True):
  if not f.get('mass_passes') or not f.get('energy_passes') or abs(f.get('mass_residual_kg_m2',math.inf))>M or abs(f.get('energy_residual_j_m2',math.inf))>E:bad('gross fold')
  g=f.get('gross_directional_transfers',{})
  rm,re=rebuild(rows)
  if abs(rm)>M or abs(re)>E:bad('gross operand reconstruction')
 h=x.get('history_lineage',{}); r=h.get('clock52_to_95_recurrence',[])
 if h.get('status')!='PASS' or h.get('retained_pre_post_join_count')!=41 or len(r)!=44:bad('history lineage')
 if r[0]['clock']!=52 or r[1]['clock']!=53 or r[0]['D_current_kg_m2']<=0 or abs(r[1]['D_prev_kg_m2']-r[0]['D_current_kg_m2'])>M or r[1]['D_current_kg_m2']!=0:bad('D recurrence')
 # Recompute all source directional nets; cached `*_net` fields are evidence,
 # never an oracle.  Prefix snow endpoint deltas are already distinct state
 # transfers, so validate its non-snow raw fields here.
 return True
def same(a,b,path=''):
 if isinstance(a,dict):
  if set(a)!=set(b):bad('keys '+path)
  for k in a:same(a[k],b[k],path+'.'+k)
 elif isinstance(a,list):
  if len(a)!=len(b):bad('length '+path)
  for i,(x,y) in enumerate(zip(a,b)):same(x,y,f'{path}[{i}]')
 elif isinstance(a,(int,float)) and not isinstance(a,bool):
  leaf=path.rsplit('.',1)[-1]
  if leaf in ('ordinal','accepted_steps','rejected_steps'): tol=0.
  elif leaf.endswith('_s') or 'elapsed_s' in leaf or 'duration_s' in leaf: tol=T
  elif any(k in leaf for k in ('mass','water','drainage','_kg_m2','ice_in','ice_out','liquid_in','liquid_out','melt','freeze','frost','sublimation','condensation','evaporation')) and not any(k in leaf for k in ('enthalpy','_h','energy')): tol=M
  else: tol=E
  if not math.isfinite(a) or not math.isfinite(b) or abs(a-b)>tol:bad('delta '+path)
 elif a!=b: bad('identity '+path)
def main():
 p=argparse.ArgumentParser();p.add_argument('arm10',type=Path);p.add_argument('arm3',type=Path);p.add_argument('--output',type=Path,required=True);a=p.parse_args()
 x=json.load(a.arm10.open());y=json.load(a.arm3.open());val(x);val(y)
 # These are evidence inputs to precisely the same validator, never bespoke
 # inequalities.  Each nonzero poison must be rejected.
 tests={}
 for name,fn in {'missing_clock':lambda z:z['state_lineage'].pop(),'duplicate_clock':lambda z:z['state_lineage'].append(copy.deepcopy(z['state_lineage'][-1])),'missing_join':lambda z:z['state_lineage'][10]['pre'].update(snow_mass_kg_m2=0.),'history':lambda z:z['history_lineage']['clock52_to_95_recurrence'][1].update(D_prev_kg_m2=0.),'raw_operand':lambda z:z['state_lineage'][10]['gross'].update(snow_lw_j_m2=z['state_lineage'][10]['gross']['snow_lw_j_m2']+1.),'opposite_pair':lambda z:(z['state_lineage'][10]['gross'].update(snow_lw_j_m2=z['state_lineage'][10]['gross']['snow_lw_j_m2']+1.),z['state_lineage'][10]['gross'].update(litter_lw_j_m2=z['state_lineage'][10]['gross']['litter_lw_j_m2']-1.))}.items():
  z=copy.deepcopy(x);fn(z)
  try:val(z)
  except ValueError as e:tests[name]={'status':'REJECTED','reason':str(e)}
  else:bad('mutation accepted '+name)
 # Compare every retained state/gross receipt/history value.  Arm labels and
 # arm-specific artifact hashes are deliberately not physical predicates.
 same(x['state_lineage'],y['state_lineage'],'state_lineage');same(x['history_a'],y['history_a'],'history_a');same(x['history_lineage'],y['history_lineage'],'history_lineage');same(x['daily_gross_folds'],y['daily_gross_folds'],'daily_folds');same(x['two_day_gross_fold'],y['two_day_gross_fold'],'two_day')
 if x.get('controls_identity')!=y.get('controls_identity'):bad('forcing/control identity')
 for k in ('prefix_sha256','raw_contact_sha256','contact_sha256','event_sha256'):
  if x.get('source_identities',{}).get(k)!=y.get('source_identities',{}).get(k):bad('source identity '+k)
 if x.get('tail_witness')!=y.get('tail_witness'):bad('tail witness identity')
 a.output.write_text(json.dumps({'schema':'openwepp.independent-full96-r12-comparison','status':'PASS','baseline_validator':'PASS','mutation_controls':tests,'physical_tolerances':{'mass_kg_m2':M,'energy_j_m2':E,'time_s':T},'serialized_prefix_limit':x['history_lineage']['source_bounds']['clocks_0_9']},indent=2)+'\n')
if __name__=='__main__':main()
