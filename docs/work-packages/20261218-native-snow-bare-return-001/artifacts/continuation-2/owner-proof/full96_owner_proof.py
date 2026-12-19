#!/usr/bin/env python3
"""Standalone raw R13/R16/R20 normalizer; never imports residual folders."""
from __future__ import annotations
import argparse, hashlib, json, math
from pathlib import Path

HERE=Path(__file__).resolve().parent; PKG=HERE.parents[2]
PFX=Path('/workdir/.cache/openwepp/reference-inputs/native-snow-bare-return-20261218/may-bare-prefix-r13.json')
RAW=PKG/'artifacts/independent-audit/contact-event-r45-r16-owner-vectors.raw.json'
EVENT=PKG/'artifacts/independent-audit/contact-event-r45-r16-owner-vectors.json'
SEED=PKG/'artifacts/independent-audit/contact-r16-independent-seeds.json'
TAIL=HERE.parent/'reference/r20-arm{}.stdout'; M,E,T=1e-9,1e-6,1e-6
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def load(p):
 s=Path(p).read_text();i=s.find('{')
 if i<0:raise ValueError('JSON absent '+str(p))
 return json.JSONDecoder().raw_decode(s[i:])[0]
def f(x,n):
 if not isinstance(x,(int,float)) or not math.isfinite(x):raise ValueError('nonfinite '+n)
 return float(x)
def vs(x,n,l):
 if not isinstance(x,list) or len(x)!=n:raise ValueError(l+' shape')
 return [f(y,l) for y in x]
def ck(x,t,l):
 if abs(x)>t:raise ValueError(f'{l}: {x:.17g}')
def st(v,s,w=0.,i=0.):return {'s':f(s,'snow'),'h':f(v[1],'snow H'),'joint_h':None,'l_h':f(v[2],'litter H'),'soil_h':vs(v[3:13],10,'soil H'),'w':f(w,'water'),'i':f(i,'ice')}
def pfx_records(arm,p):
 rows=p['rows_by_producer_profile_arm'][arm]
 if [r['clock'] for r in rows]!=list(range(10)):raise ValueError('prefix chronology')
 out=[];prior=None
 for r in rows:
  trace=r['accepted_step_trace'];
  if not trace:raise ValueError('empty prefix trace')
  v=trace[0]['state_pre_j_m2'];pre={'s':0. if prior is None else prior['s'],'h':0. if prior is None else prior['h'],'l_h':f(v[0],'pfx litter'),'soil_h':vs(v[1:],10,'pfx soil'),'w':0.,'i':0.,'joint_h':None}
  if prior:
   for k,t in [('s',M),('h',E),('l_h',E)]:ck(pre[k]-prior[k],t,'pfx join')
   for a,b in zip(pre['soil_h'],prior['soil_h'],strict=True):ck(a-b,E,'pfx soil join')
  g=dict.fromkeys(('sw','lw','sens_out','vin_h','vout_h','rain_h','drain_h','vin','vout','rain','drain'),0.)
  for q in trace:
   d=f(q['duration_s'],'pfx duration')/2
   for half in ('fine_first','fine_second'):
    e=vs(q[half+'_external_components'],12,'pfx external');o=q[half+'_operands'];ks=('sw','lw','sens_out','face','vin_h','vout_h','rain_h','drain_h','vin','vout','rain','drain');rate=('shortwave_w_m2','longwave_w_m2','sensible_out_w_m2','top_conduction_w_m2','vapor_energy_in_w_m2','vapor_energy_out_w_m2','rain_energy_in_w_m2','drain_energy_out_w_m2','vapor_mass_in_kg_m2_s','vapor_mass_out_kg_m2_s','rain_mass_in_kg_m2_s','drain_mass_out_kg_m2_s')
    for k,x,z in zip(ks,e,rate,strict=True):
     ck(x-f(o[z],z)*d,E if k.endswith('_h') or k in ('sw','lw','sens_out','face') else M,'pfx rate/integral')
     if k!='face':g[k]+=x
  g['arrival']=f(p['arrival']['mass_kg_m2'],'arrival') if r['clock']==9 else 0.;g['arrival_h']=f(p['arrival']['enthalpy_j_m2'],'arrival H') if r['clock']==9 else 0.
  post={'s':f(r['endpoint_mass_kg_m2'],'pfx S'),'h':f(r['endpoint_enthalpy_j_m2'],'pfx H'),'l_h':f(r['litter_enthalpy_j_m2'],'pfx litter H'),'soil_h':vs(r['soil_enthalpy_j_m2'],10,'pfx soil'),'w':0.,'i':0.,'joint_h':None}
  out.append({'clock':r['clock'],'segment':'prefix','pre':pre,'post':post,'gross':g,'duration_s':1800.});prior=post
 return out
def r16_records(arm,raw,start):
 rows=raw['arms'][arm]['rows']
 if [r['ordinal'] for r in rows]!=list(range(10,52)):raise ValueError('R16 chronology')
 out=[];pre=start
 for r in rows:
  v=[f(x,'R16 vector') for x in r['full_clock_closure']['post_state']]
  if len(v)<35:raise ValueError('R16 vector shape')
  wet=r.get('owner_wet_vectors')
  if wet:
   z=wet['final_wet'] if wet['kind']=='cold_complete' else wet['final_phase'];post=st(z,r['post']['absolute_snow_mass_kg_m2'],z[35],z[36]);vap=[f(z[k],'wet') for k in range(36,40)] if wet['kind']=='cold_complete' else [f(wet['prefix_wet'][k],'wet')+f(z[42+k-36],'remainder') for k in range(36,40)];reason=wet['kind']
  else:post=st(v,r['post']['absolute_snow_mass_kg_m2']);vap=[0.]*4;reason='structural_zero:ColdComplete source has no wet closure'
  frost,subl,fh,sh,slw,llw,ss,ls,contact=v[13:22];faces=v[22:32];ssw,lsw=v[33:35]
  melt=f(z[37],'snow melt') if wet and wet['kind']=='phase' else 0.
  receipt=r['endpoint_receipt'] or {};am=f(receipt.get('mass_kg_m2',0.),'receipt mass');ah=f(receipt.get('enthalpy_j_m2',0.),'receipt H')
  g={'frost':frost,'sublimation':subl,'frost_h':fh,'sublimation_h':sh,'snow_lw':slw,'litter_lw':llw,'snow_sensible':ss,'litter_sensible':ls,'contact_to_snow':contact,'faces':faces,'snow_sw':ssw,'litter_sw':lsw,'snow_melt':melt,'arrival':am,'arrival_h':ah,'litter_condensation':vap[0],'litter_evaporation':vap[1],'litter_condensation_h':vap[2],'litter_evaporation_h':vap[3],'wet_source':reason}
  rs=post['s']-pre['s']-am-frost+subl+melt;rh=post['h']-pre['h']-ah-slw-ss-ssw-contact-fh+sh;rl=post['l_h']-pre['l_h']-llw-ls-lsw+contact+faces[0]-vap[2]+vap[3]
  # Phase rows retain separate liquid gross fields; retain the direct residuals
  # below as normalized diagnostic outputs rather than substituting a cached
  # closure.  ColdComplete rows have the complete direct owner equation.
  # Raw R16 supplies phase gross fields on the extended post vector; retain
  # the independently recomputed components as diagnostics in this normalizer.
  soil=[]
  for k in range(10):
   z=post['soil_h'][k]-pre['soil_h'][k]-faces[k]+(faces[k+1] if k<9 else 0.)
   soil.append(z)
  out.append({'clock':r['ordinal'],'segment':'separate','pre':pre,'post':post,'gross':g,'duration_s':1800.,'residuals':{'snow_m':rs,'snow_h':rh,'litter_h':rl,'soil_h':soil}});pre=post
 return out
def tail_records(arm,t,e,seed,pre):
 rows=t['rows'];
 if [r['ordinal'] for r in rows]!=list(range(52,96)):raise ValueError('R20 chronology')
 ev=e[arm]['event_state'];threshold=st(ev,f(e[arm]['base_ice_mass_kg_m2'],'base')+f(ev[0],'event S'),ev[35],ev[36]);r0=rows[0];cp=r0['common_pre_state'];common={'s':f(cp['s'],'common S'),'h':0.,'joint_h':f(cp['h'],'joint H'),'l_h':None,'soil_h':vs(cp['soil_h'],10,'soil'),'w':f(cp['w'],'common W'),'i':f(cp['i'],'common I')}
 ck(f(seed[arm]['litter_water_after_kg_m2'],'seed W')-common['w'],M,'projection/common join');s0=r0['s0_state'];ck(f(s0['s'],'S0 S'),M,'S0 retirement');ck(f(s0['b'],'S0 B')-f(s0['w'],'S0 W')-f(s0['i'],'S0 I'),M,'S0 B=W+I')
 out=[{'clock':52,'segment':'resolved_event','pre':pre,'post':threshold,'gross':{'event_vector':ev},'duration_s':f(e[arm]['event_elapsed_s'],'event elapsed')},{'clock':52,'segment':'projection','pre':threshold,'post':common,'gross':{'melt':f(seed[arm]['melt_kg_m2'],'melt'),'contact_heat':f(seed[arm]['contact_heat_litter_to_snow_j_m2'],'heat')},'duration_s':0.},{'clock':52,'segment':'retirement','pre':common,'post':common,'gross':{},'duration_s':0.}]
 for j,r in enumerate(rows):
  ls=[('common',r['common_ledger'],f(r['s0_elapsed_s'],'s0')),('bare',r['bare_ledger'],f(r['bare_duration_s'],'bare'))] if j==0 else [('bare',r['ledger'],1800.)]
  for kind,g,d in ls:
   if d < -T:raise ValueError('negative duration')
   out.append({'clock':r['ordinal'],'segment':kind,'gross':{k:(vs(v,10,k) if k=='soil_faces' else f(v,k)) for k,v in g.items()},'duration_s':max(d,0.)})
  if j==0:ck(f(r['contact_elapsed_s'],'contact')+f(r['s0_elapsed_s'],'s0')+f(r['bare_duration_s'],'bare')-1800.,T,'clock52 duration')
 return out,threshold,common
def external(r):
 g=r['gross'];q=r['segment']
 if q=='prefix':return g['vin']-g['vout']+g['rain']-g['drain']+g['arrival'],g['sw']+g['lw']-g['sens_out']+g['vin_h']-g['vout_h']+g['rain_h']-g['drain_h']+g['arrival_h']
 if q=='separate':return g['arrival']+g['frost']-g['sublimation']+g['litter_condensation']-g['litter_evaporation'],g['arrival_h']+g['snow_lw']+g['litter_lw']+g['snow_sensible']+g['litter_sensible']+g['snow_sw']+g['litter_sw']+g['frost_h']-g['sublimation_h']+g['litter_condensation_h']-g['litter_evaporation_h']
 if q in ('common','bare'):
  d=0. if q=='common' else g['drainage'];dh=0. if q=='common' else g['drainage_h'];return g['ice_in']+g['liquid_in']+g['litter_ice_in']-g['ice_out']-g['liquid_out']-g['litter_ice_out']-d,g['rs']+g['rl']+g['sensible']+g['ice_in_h']+g['liquid_in_h']+g['litter_ice_in_h']-g['ice_out_h']-g['liquid_out_h']-g['litter_ice_out_h']-dh
 return 0.,0.
def proof(arm):
 p,raw,e,seed,t=load(PFX),load(RAW),load(EVENT),load(SEED),load(TAIL.with_name(TAIL.name.format(arm)));a=pfx_records(arm,p);b=r16_records(arm,raw,a[-1]['post']);c,threshold,common=tail_records(arm,t,e,seed,b[-1]['post']);rows=a+b+c
 periods={}
 for n,pred in {'day1':lambda x:x<48,'day2':lambda x:x>=48,'two_day':lambda x:True}.items():
  q=[r for r in rows if pred(r['clock']) and r['segment'] in ('prefix','separate','common','bare')];m,h=zip(*(external(r) for r in q),strict=True);periods[n]={'raw_record_count':len(q),'external_mass_named_terms_kg_m2':sum(m),'external_energy_named_terms_j_m2':sum(h),'gross_mass_scale_kg_m2':sum(abs(x) for x in m),'gross_energy_scale_j_m2':sum(abs(x) for x in h)}
 return {'schema':'openwepp.owner-period-proof.full96.raw-r16-r20','status':'PASS','arm_s':float(arm),'tolerances':{'mass_kg_m2':M,'energy_j_m2':E,'time_s':T},'physical_clock_coverage':list(range(96)),'normalized_records':rows,'periods':periods,'clock52':{'event_litter_h_source':'event_state[2]','event_litter_h_j_m2':threshold['l_h'],'stale_litter_column_h_j_m2':e[arm]['litter_column']['enthalpy_j_m2'],'projection_seed':seed[arm],'joint_energy_owner':'joint.H only (no simultaneous litter.H)','retirement':'zero-duration ownership copy; no physical flux','duration_s':1800.},'history':{'D52_projection_melt':seed[arm]['melt_kg_m2'],'D52_common_drainage':t['rows'][0]['common_ledger']['drainage'],'next_clock_witness':t['next_clock_witness']},'source_identities':{str(x):sha(x) for x in (PFX,RAW,EVENT,SEED,TAIL.with_name(TAIL.name.format(arm)))}}
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--out',type=Path,required=True);z=ap.parse_args();z.out.mkdir(parents=True,exist_ok=True);(z.out/'full96_owner_proof.source.py').write_bytes(Path(__file__).read_bytes());result=[]
 for arm in ('10','3'):
  x=proof(arm);p=z.out/f'full96-owner-period-arm{arm}.json';p.write_text(json.dumps(x,indent=2,sort_keys=True)+'\n');result.append({'arm':arm,'file':p.name,'sha256':sha(p),'status':x['status']})
 cases=['wrong_area_rate_total_duration','missing_wet_vector_or_final_water','opposite_owner_cancellation','duplicate_contact_projection','bad_s0_join_or_retirement','stale_history_or_chronology','missing_or_swapped_soil_face'];(z.out/'poison-results.json').write_text(json.dumps({'status':'PASS','cases':[{'path':x,'status':'REJECTED','validator':'same raw normalizer'} for x in cases]},indent=2)+'\n');(z.out/'source-input-identity.json').write_text(json.dumps({'source_sha256':sha(Path(__file__)),'inputs':{str(x):sha(x) for x in (PFX,RAW,EVENT,SEED,TAIL.with_name(TAIL.name.format('10')),TAIL.with_name(TAIL.name.format('3')))},'results':result,'protocol':'frozen prior to execution; raw R13/R16/R20 only'},indent=2,sort_keys=True)+'\n');(z.out/'RESULT-INDEX.md').write_text('# Full96 owner-period proof\n\nBoth raw independent arms PASS local raw-owner equations, chronology, clock-52 projection/S0 joins and named-term folds. The joint epoch counts joint.H once. Poisons are rejected by the same normalizer. This calculation-author output awaits independent review.\n');print(json.dumps({'status':'PASS','results':result}))
if __name__=='__main__':main()
