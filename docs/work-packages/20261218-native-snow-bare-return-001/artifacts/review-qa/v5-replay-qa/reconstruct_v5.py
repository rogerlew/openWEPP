"""Independent signed-operand reconstruction. Fixed tolerances; raw inputs only.
Each quantity has an explicit pre/post store and individually retained increments.
Periods recompute endpoint telescopes from original increments, never residuals.
"""
import copy, hashlib, json, math, pathlib, sys
HERE=pathlib.Path(__file__).resolve().parent
ROOT=HERE.parents[5]
AUDIT=HERE.parents[1]/'independent-audit'
INPUT=ROOT/'docs/work-packages/20261217-native-snow-restart-001/inputs/two-day-modeled-v2.json'
PATHS={'prefix':pathlib.Path('/workdir/.cache/openwepp/reference-inputs/native-snow-bare-return-20261218/may-bare-prefix-r13.json'),'r16':AUDIT/'contact-event-r45-r16-owner-vectors.raw.json','event':AUDIT/'contact-event-r45-r16-owner-vectors.json','projection':AUDIT/'contact-r16-independent-seeds.json','input':INPUT,**{'tail'+a:HERE.parent/'reference'/('r20-arm'+a+'.stdout') for a in ('10','3')}}
LF=333600.; M=1e-9; E=1e-6; T=1e-6
class Invalid(ValueError):pass
def check(x,t,label):
 if not math.isfinite(x) or abs(x)>t:raise Invalid(f'{label}: {x:.17g}, limit {t}')
def require(b,label):
 if not b:raise Invalid(label)
def load(p):
 s=p.read_text(); return json.JSONDecoder().raw_decode(s[s.index('{'):])[0]
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def write(p,x):p.write_text(json.dumps(x,indent=2,allow_nan=False)+'\n')
def state(s,sh,w,i,lh,soil,masses,joint=False):
 require(len(soil)==len(masses)==10,'ten soil owners')
 z={'snow.I':s,'snow.W':0.,'snow.M':s,'snow.H':sh,'litter.W':w,'litter.I':i,'litter.M':w+i,'litter.H':0. if joint else lh,'joint.H':lh if joint else 0.}
 for k,(h,m) in enumerate(zip(soil,masses,strict=True)):
  require(h>LF*m,'soil endpoint warm restriction')
  for q,v in [('M',m),('W',m),('I',0.),('H',h)]:z[f'soil{k}.{q}']=v
 return z
class Builder:
 def __init__(self,masses):self.rows=[];self.masses=masses
 def add(self,c,kind,start,end,pre,post,terms,source):
  require(end>=start,'negative segment duration')
  require(set(pre)==set(post),'owner schema')
  if self.rows:
   old=self.rows[-1];check(start-old['end_s'],T,'segment time join')
   for k in pre:check(pre[k]-old['post'][k],E if k.endswith('.H') else M,'state join '+k)
  terms=copy.deepcopy(terms)
  for owner in ['snow','litter']+[f'soil{k}' for k in range(10)]:
   terms[owner+'.M']=terms.get(owner+'.W',[])+terms.get(owner+'.I',[])
  residuals={};scales={}
  for k in pre:
   xs=[post[k],-pre[k]]+[-v for _,v,_ in terms.get(k,[])]
   r=math.fsum(xs);check(r,E if k.endswith('.H') else M,f'{c}/{kind}/{k}')
   residuals[k]=r;scales[k]=math.fsum(abs(x) for x in xs)
  # Pair proof occurs before exterior closure, including ownership transforms.
  pairs={}
  for k,items in terms.items():
   if not (k.endswith('.H') or k.endswith('.M')):continue
   for n,v,scope in items:
    if scope!='external':pairs.setdefault((scope,k[-1]),[]).append(v)
  for (scope,q),xs in pairs.items():check(math.fsum(xs),E if q=='H' else M,'internal pair '+scope)
  for q,tol in [('H',E),('M',M)]:
   keys=[k for k in pre if k.endswith('.'+q)]
   xs=[post[k] for k in keys]+[-pre[k] for k in keys]+[-v for k in keys for _,v,s in terms.get(k,[]) if s=='external']
   check(math.fsum(xs),tol,f'{c}/{kind}/system.{q}')
  self.rows.append(dict(clock=c,segment=kind,start_s=start,end_s=end,source=source,area='kg/m2 and J/m2 OFE-ground; no area multiplier',pre=pre,post=post,terms=terms,residuals=residuals,gross_scales=scales))
 def periods(self):
  out={}
  for name,lo,hi in [('day1',0,48),('day2',48,96),('two_day',0,96)]:
   rs=[r for r in self.rows if lo<=r['clock']<hi];pre=rs[0]['pre'];post=rs[-1]['post'];owners={}
   for k in pre:
    terms=[(f"{r['clock']}/{r['segment']}/{n}",v,s) for r in rs for n,v,s in r['terms'].get(k,[])]
    xs=[post[k],-pre[k]]+[-v for _,v,_ in terms];res=math.fsum(xs)
    check(res,E if k.endswith('.H') else M,name+'/'+k)
    owners[k]={'pre':pre[k],'post':post[k],'increments':terms,'residual':res,'gross_scale':math.fsum(abs(x) for x in xs)}
   system={}
   for q,tol in [('H',E),('M',M)]:
    ks=[k for k in pre if k.endswith('.'+q)];ext=[(k,n,v) for k in ks for n,v,s in owners[k]['increments'] if s=='external'];xs=[post[k] for k in ks]+[-pre[k] for k in ks]+[-v for _,_,v in ext];res=math.fsum(xs);check(res,tol,name+'/system.'+q)
    system[q]={'pre_stores':{k:pre[k] for k in ks},'post_stores':{k:post[k] for k in ks},'external_terms':ext,'residual':res,'gross_scale':math.fsum(abs(x) for x in xs)}
   out[name]={'owners':owners,'system':system,'duration_s':rs[-1]['end_s']-rs[0]['start_s']}
  return out

def term(d,k,name,v,scope='external'):d.setdefault(k,[]).append((name,float(v),scope))
def pair(d,a,b,name,v):term(d,a,name,-v,name);term(d,b,name,v,name)
def faces(d,f):
 require(len(f)==10,'missing soil face')
 for k,v in enumerate(f):pair(d,'litter.H' if k==0 else f'soil{k-1}.H',f'soil{k}.H','face'+str(k),v)
def make_cover(old,pre,post,arrival,drain,frost,cond):
 f,a,D=old;n=8.;a=max(a,pre)
 if pre>0:
  if D>0:f=1-(math.acos(2*pre/min(a,2000.)-1)/math.pi)**n
  if arrival>0:
   f=1-(1-math.tanh(.1*arrival))*(1-f);inv=.5*(math.cos(math.pi*(1-max(f,1e-6))**(1/n))+1);a=min(1e8,(pre+arrival)/inv)+arrival
 elif arrival>0:
  f=math.tanh(.1*arrival);inv=.5*(math.cos(math.pi*(1-max(f,1e-6))**(1/n))+1);a=min(1e8,arrival/inv)+arrival
 else:f=0.
 a+=frost+cond
 if post==0:f=a=0.
 return f,a,drain

def proof(data,arm):
 inp,p,raw,event,seed,tail=[data[k] for k in ('input','prefix','r16','event','projection','tail'+arm)]
 require(inp['initial']['binding']['area_id']=='OFE-ground' and inp['initial']['binding']['area_m2']==1.,'input area basis')
 clocks=[c for day in inp['days'] for c in day['cold_snow']['clocks']]
 require([c['clock_ordinal'] for c in clocks]==list(range(96)),'input clock order')
 for c in clocks:require(c['end_epoch_s']-c['start_epoch_s']==1800 and c['start_epoch_s']==1800*c['clock_ordinal'],'input clock duration')
 require(all(c['right_endpoint_dry_snow'] is None for c in clocks[52:]),'tail endpoint absence')
 masses=inp['initial']['mass_temperature_seed']['soil_total_water_kg_m2'];b=Builder(masses);history=[]
 par=inp['initial']['native_parameters'];seed0=inp['initial']['mass_temperature_seed'];expected_h=[par['litter_depth_m']*par['litter_dry_density_kg_m3']*par['litter_specific_heat_j_kg_k']*(seed0['litter_temperature_k']-273.15)]
 for k,(mass,temp) in enumerate(zip(masses,seed0['soil_temperature_k'],strict=True)):
  require(temp>273.15,'initial all-liquid soil');dry=par['soil_depth_m'][k]*(1-par['soil_porosity'][k])*par['soil_solid_heat_capacity_j_m3_k'][k];expected_h.append(mass*(LF+4218.*(temp-273.15))+dry*(temp-273.15))
 for a,z in zip(expected_h,p['rows_by_producer_profile_arm'][arm][0]['accepted_step_trace'][0]['state_pre_j_m2'],strict=True):check(a-z,E,'independent initial caloric seed')
 rows=p['rows_by_producer_profile_arm'][arm];require([r['clock'] for r in rows]==list(range(10)),'prefix chronology')
 for r in rows:
  c=r['clock'];elapsed=0.;trace=r['accepted_step_trace'];require(trace,'prefix missing vector')
  for j,q in enumerate(trace):
   dt=q['duration_s']/2;require(dt>0,'prefix duration');check(q['start_s']-elapsed-2*dt,T,'prefix mislabeled end coordinate')
   for half,left,right in [('fine_first','state_pre_j_m2','state_mid_j_m2'),('fine_second','state_mid_j_m2','state_post_j_m2')]:
    pre=state(0.,0.,0.,0.,q[left][0],q[left][1:],masses);post=state(0.,0.,0.,0.,q[right][0],q[right][1:],masses)
    g=q[half+'_operands'];ints=q[half+'_external_components'];keys=q['component_keys'];require(len(keys)==len(ints)==12,'prefix component cardinality')
    for k,v in zip(keys,ints,strict=True):check(g[k]*dt-v,M if 'mass' in k else E,'prefix rate-integral '+k)
    terms={}
    for key,sgn in [('shortwave_w_m2',1),('longwave_w_m2',1),('sensible_out_w_m2',-1),('vapor_energy_in_w_m2',1),('vapor_energy_out_w_m2',-1),('rain_energy_in_w_m2',1),('drain_energy_out_w_m2',-1)]:term(terms,'litter.H',key,sgn*g[key]*dt)
    for key,sgn in [('vapor_mass_in_kg_m2_s',1),('vapor_mass_out_kg_m2_s',-1),('rain_mass_in_kg_m2_s',1),('drain_mass_out_kg_m2_s',-1)]:term(terms,'litter.W',key,sgn*g[key]*dt)
    f=[v*dt for v in g['interfaces_downward_w_m2']];check(f[0]-g['top_conduction_w_m2']*dt,E,'prefix face0');faces(terms,f)
    b.add(c,'prefix_'+str(j)+'_'+half,c*1800+elapsed,c*1800+elapsed+dt,pre,post,terms,f'prefix/rows_by_producer_profile_arm/{arm}/{c}/accepted_step_trace/{j}/{half}');elapsed+=dt
  check(elapsed-1800,T,'prefix physical duration');post=b.rows[-1]['post'];check(post['litter.H']-r['litter_enthalpy_j_m2'],E,'prefix endpoint litter')
  for k,v in enumerate(r['soil_enthalpy_j_m2']):check(post[f'soil{k}.H']-v,E,'prefix endpoint soil')
  am=p['arrival']['mass_kg_m2'] if c==9 else 0.;ah=p['arrival']['enthalpy_j_m2'] if c==9 else 0.
  a=clocks[c]['right_endpoint_dry_snow'];check(am-(0. if a is None else a['mass_kg_m2']),M,'prefix input arrival');check(ah-(0. if a is None else a['enthalpy_j_m2']),E,'prefix input arrival H')
  check(am-r['endpoint_mass_kg_m2'],M,'prefix endpoint mass');check(ah-r['endpoint_enthalpy_j_m2'],E,'prefix endpoint H')
  nxt=dict(post);nxt['snow.I']=nxt['snow.M']=am;nxt['snow.H']=ah;terms={};term(terms,'snow.I','endpoint snow',am);term(terms,'snow.H','endpoint snow H',ah);b.add(c,'right_endpoint',1800*(c+1),1800*(c+1),post,nxt,terms,f'prefix/arrival@{c}')
 history.extend({'clock':c,'post_f_A_D':(0.,0.,0.),'provenance':'derived bare initial recurrence; not observed'} for c in range(9))
 cover=make_cover((0.,0.,0.),0.,am,am,0.,0.,0.);history.append({'clock':9,'post_f_A_D':cover,'provenance':'derived arrival recurrence from original input; not observed'})
 for x,y,t in zip(cover,[p['arrival']['fraction'],p['arrival']['history_kg_m2'],p['arrival']['prior_drainage_kg_m2']],[1e-12,M,M]):check(x-y,t,'prefix history')
 rows=raw['arms'][arm]['rows'];require([r['ordinal'] for r in rows]==list(range(10,52)),'R16 chronology')
 def resolved(c,v,w,vap,liq,post_s,post_sh,arrival,arrival_h,duration,source):
  pre=b.rows[-1]['post'];post=state(post_s,post_sh,w,0.,v[2],v[3:13],masses);terms={};cond,evap,melt,drain,ch,eh=liq
  for k,n,x in [('snow.I','frost',v[13]),('snow.I','sublimation',-v[14]),('snow.I','arrival',arrival),('snow.W','condensation',cond),('snow.W','evaporation',-evap),('snow.H','arrivalH',arrival_h),('snow.H','SW',v[33]),('snow.H','LW',v[17]),('snow.H','sensible',v[19]),('snow.H','frostH',v[15]),('snow.H','sublimationH',-v[16]),('snow.H','condensationH',ch),('snow.H','evaporationH',-eh),('litter.W','condensation',vap[0]),('litter.W','evaporation',-vap[1]),('litter.H','SW',v[34]),('litter.H','LW',v[18]),('litter.H','sensible',v[20]),('litter.H','condensationH',vap[2]),('litter.H','evaporationH',-vap[3])]:term(terms,k,n,x)
  pair(terms,'snow.I','snow.W','snow melt',melt);pair(terms,'snow.W','litter.W','snow drainage',drain);pair(terms,'snow.H','litter.H','drainage H',LF*drain);pair(terms,'litter.H','snow.H','contact',v[21]);faces(terms,v[22:32]);b.add(c,'resolved',1800*c,1800*c+duration,pre,post,terms,source)
  return post
 for r in rows:
  c=r['ordinal'];hyd=r['hydraulic_no_flow'];require(hyd['drain_enabled'] is False and all(hyd[k]==0. for k in ('drainage_capacity_m','ground_snow_kg_m2','rain_kg_m2_s','root_transpiration_m','root_withdrawal_m')),'R16 hydraulic no-flow')
  require(len(hyd['layers'])==10,'R16 hydraulic layer count')
  for k,layer in enumerate(hyd['layers']):
   check(layer['water_kg_m2']-masses[k],M,'R16 input-derived fixed soil mass');require(layer['frozen_water_m']==layer['percolation_excess_m']==0.,'R16 hydraulic phase/no-flow')
  v=r['full_clock_closure']['post_state'];require(len(v) in (35,46),'R16 vector');wet=r.get('owner_wet_vectors');vap=[0.]*4;liq=[0.]*6
  pre=b.rows[-1]['post'];check(r['pre']['absolute_snow_mass_kg_m2']-pre['snow.I'],M,'R16 explicit pre snow');check(r['pre']['snow_enthalpy_j_m2']-pre['snow.H'],E,'R16 explicit pre H');check(r['pre']['cover_fraction']-cover[0],1e-12,'R16 cover pre');check(r['pre']['history_kg_m2']-cover[1],M,'R16 history pre')
  if wet is None:
   require(r['outcome']=='ColdComplete' and pre['litter.M']==0.,'R16 missing wet vector');w=0.
  else:
   z=wet['initial_wet'];require(len(z)==40,'R16 initial wet vector');check(z[35]-pre['litter.W'],M,'R16 initial water')
   for k in range(36,40):check(z[k],M if k<38 else E,'R16 initial counters')
   if wet['kind']=='cold_complete':
    end=wet['final_wet'];require(len(end)==40,'R16 wet final vector');w=end[35];vap=[end[k]-z[k] for k in range(36,40)]
   else:
    require(wet['kind']=='phase','R16 wet kind');end=wet['final_phase'];prefix=wet['prefix_wet'];require(len(end)==46 and len(prefix)==40,'R16 phase vectors');w=end[41];vap=[prefix[k]-z[k]+end[k+6] for k in range(36,40)];liq=end[35:41]
    check(r['phase_onset_elapsed_s']+r['remainder_elapsed_s']-1800.,T,'R16 phase duration sum');require(r['phase_onset_elapsed_s']>=0. and r['remainder_elapsed_s']>=0.,'R16 phase duration signs')
    check(r['integrals']['drainage_kg_m2']-liq[3],M,'R16 original drainage mass');check(r['integrals']['drainage_enthalpy_j_m2']-LF*liq[3],E,'R16 original drainage H')
  a=r['endpoint_receipt'];require(a==clocks[c]['right_endpoint_dry_snow'],'R16 original endpoint receipt binding');am=ah=0.
  if a is not None:
   require(a['area_id']=='OFE-ground' and a['clock_ordinal']==c and a['start_epoch_s']==c*1800 and a['end_epoch_s']==(c+1)*1800,'R16 receipt identity');am=a['mass_kg_m2'];ah=a['enthalpy_j_m2']
  post=resolved(c,v,w,vap,liq,r['post']['absolute_snow_mass_kg_m2']-am,r['post']['snow_enthalpy_j_m2']-ah,0.,0.,1800.,f'r16/arms/{arm}/rows/{c-10}')
  before_endpoint=post;post=dict(post);post['snow.M']+=am;post['snow.I']+=am;post['snow.H']+=ah;terms={};term(terms,'snow.I','endpoint snow',am);term(terms,'snow.H','endpoint snow H',ah);b.add(c,'right_endpoint',1800*(c+1),1800*(c+1),before_endpoint,post,terms,f'r16/arms/{arm}/rows/{c-10}/endpoint_receipt')
  cover=make_cover(cover,pre['snow.M'],post['snow.M'],am,liq[3],v[13],liq[0]);observed=r['post']['cover']
  for x,y,t in zip(cover,[observed['fraction'],observed['history_kg_m2'],observed['prior_drainage_kg_m2']],[1e-12,M,M]):check(x-y,t,'R16 history recurrence')
  check(r['post']['prior_drainage_next_clock_kg_m2']-cover[2],M,'R16 Dprev');history.append({'clock':c,'post_f_A_D':cover,'observed':observed})
 # Resolved event counters start from zero by cold_or_phase_factory y0[13:32]/[33:].
 e=event[arm];v=e['event_state'];require(len(v)==40 and e['ordinal']==52,'event vector');check(v[35]-b.rows[-1]['post']['litter.W']-v[36]+v[37],M,'event wet mass')
 post=resolved(52,v,v[35],v[36:40],[0.]*6,e['base_ice_mass_kg_m2']+v[0],v[1],0.,0.,e['event_elapsed_s'],f'event/{arm}/event_state');check(post['snow.M']-cover[0],M,'event threshold')
 sd=seed[arm];check(sd['elapsed_s']-e['event_elapsed_s'],T,'projection time');check(sd['remaining_s']+sd['elapsed_s']-1800,T,'projection remainder');t=52*1800+e['event_elapsed_s'];pre=post
 post=dict(pre);post['snow.I']=post['snow.M']=sd['snow_after_kg_m2'];post['snow.H']=sd['snow_enthalpy_after_j_m2'];post['litter.W']=post['litter.M']=sd['litter_water_after_kg_m2'];post['litter.H']=sd['litter_enthalpy_after_j_m2'];terms={};m=sd['melt_kg_m2'];check(sd['meltwater_enthalpy_to_litter_j_m2']-LF*m,E,'projection latent')
 check(m-(pre['snow.H']+pre['litter.H']-LF*pre['litter.W'])/LF,M,'independent projection melt equation');require(0.<m<pre['snow.M'],'projection partial melt domain');check(post['litter.H']-LF*post['litter.W'],E,'projected litter Tf');check(post['snow.H'],E,'projected snow Tf')
 pair(terms,'snow.I','litter.W','projection melt',m);pair(terms,'litter.H','snow.H','projection contact',sd['contact_heat_litter_to_snow_j_m2']);pair(terms,'snow.H','litter.H','projection meltwaterH',sd['meltwater_enthalpy_to_litter_j_m2']);b.add(52,'projection',t,t,pre,post,terms,f'projection/{arm}')
 pre=post;post=dict(pre);post['joint.H']=pre['snow.H']+pre['litter.H'];post['snow.H']=post['litter.H']=0.;terms={};pair(terms,'snow.H','joint.H','snow ownership ingress',pre['snow.H']);pair(terms,'litter.H','joint.H','litter ownership ingress',pre['litter.H']);b.add(52,'joint_ingress',t,t,pre,post,terms,'derived exact ownership ingress')
 rows=tail['rows'];require([r['ordinal'] for r in rows]==list(range(52,96)),'tail chronology')
 def tailstate(x,joint):
  check(x['b']-x['w']-x['i'],M,'tail B=W+I');return state(x['s'],0.,x['w'],x['i'],x['h'],x['soil_h'],masses,joint)
 def tailseg(c,kind,g,x,duration):
  pre=b.rows[-1]['post'];post=tailstate(x,kind=='joint');terms={};check(g['rs']-g['snow_sw'],E,'tail snow radiation aggregate');check(g['rl']-g['snow_lw']-g['litter_sw']-g['litter_lw'],E,'tail litter radiation aggregate');check(g['sensible']-g['covered_sensible']-g['bare_sensible'],E,'tail sensible aggregate')
  for key in ('ice_in','ice_out','liquid_in','liquid_out','litter_ice_in','litter_ice_out','melt','freeze','drainage'):require(g[key]>=0.,'tail directional sign '+key)
  owner='joint.H' if kind=='joint' else 'litter.H'
  for key in ['snow_sw','snow_lw','litter_sw','litter_lw','covered_sensible','bare_sensible']:term(terms,owner,key,g[key])
  for vapor,store in [('ice','snow.I'),('liquid','litter.W'),('litter_ice','litter.I')]:
   for direction,sign in [('in',1),('out',-1)]:
    key=vapor+'_'+direction;term(terms,store,key,sign*g[key]);term(terms,owner,key+'_h',sign*g[key+'_h'])
  if kind=='joint':
   pair(terms,'snow.I','litter.W','common melt',g['melt']);pair(terms,'litter.W','litter.I','litter freeze',g['freeze']);check(g['melt']-g['drainage'],M,'common drainage');check(g['drainage_h']-LF*g['drainage'],E,'common drainageH')
  else:
   require(g['drainage']==g['drainage_h']==0.,'bare no drainage');pair(terms,'litter.I','litter.W','litter melt',g['melt']);pair(terms,'litter.W','litter.I','litter freeze',g['freeze'])
  f=g['soil_faces'];require(len(f)==10,'tail missing face');check(g['soil_debit']-f[0],E,'tail face debit');check(g['soil_credit']+f[0],E,'tail face credit')
  for k,v in enumerate(f):pair(terms,owner if k==0 else f'soil{k-1}.H',f'soil{k}.H','face'+str(k),v)
  start=b.rows[-1]['end_s'];b.add(c,kind,start,start+duration,pre,post,terms,f'tail{arm}/rows/{c-52}/{kind}')
 for r in rows:
  c=r['ordinal']
  if c==52:
   cp=tailstate(r['common_pre_state'],True)
   for k in cp:check(cp[k]-b.rows[-1]['post'][k],E if k.endswith('.H') else M,'common pre join '+k)
   check(r['contact_elapsed_s']-e['event_elapsed_s'],T,'tail contact time');tailseg(c,'joint',r['common_ledger'],r['s0_state'],r['s0_elapsed_s']);pre=b.rows[-1]['post'];require(pre['snow.M']==0.,'S0 exact retirement');post=dict(pre);post['litter.H']=pre['joint.H'];post['joint.H']=0.;terms={};pair(terms,'joint.H','litter.H','retirement',pre['joint.H']);t=b.rows[-1]['end_s'];b.add(c,'retirement',t,t,pre,post,terms,'derived exact S0 ownership copy');tailseg(c,'bare',r['bare_ledger'],r['state'],r['bare_duration_s']);D=sd['melt_kg_m2']+r['common_ledger']['drainage'];cover=(0.,0.,D)
  else:tailseg(c,'bare',r['ledger'],r['state'],r['duration_s']);cover=(0.,0.,0.)
  check(b.rows[-1]['end_s']-(c+1)*1800,T,'tail clock duration');history.append({'clock':c,'post_f_A_D':cover,'provenance':'derived from exact snow exhaustion, no later snow, once-only D52; not observed'})
 require([r['segment'] for r in b.rows if r['clock']==52]==['resolved','projection','joint_ingress','joint','retirement','bare'],'clock52 owner sequence')
 return {'status':'RECONSTRUCTED_AWAITING_SOURCE_AND_INDEPENDENT_REVIEW','arm':arm,'rows':b.rows,'periods':b.periods(),'history':history,'limitations':['Soil face pairs are signed views of one shared independently integrated face, not separately measured receiver records.','All-stage warm restrictions require the retained source provenance certificate; endpoints alone do not prove zero gross soil phase.','R16 continuous endpoint is independently reconstructed by removing the original right-endpoint receipt from the final owner stores.']}

def main():
 data={k:load(p) for k,p in PATHS.items()};ident={'source':sha(pathlib.Path(__file__)),'inputs':{k:{'path':str(p),'sha256':sha(p)} for k,p in PATHS.items()},'tolerances':{'mass':M,'energy':E,'time':T}}
 write(HERE/'v5.premeasurement.json',ident)
 for arm in ('10','3'):
  try:
   result=proof(data,arm);write(HERE/f'v5.arm{arm}.json',result);print(arm,'reconstructed',len(result['rows']))
  except (ValueError,KeyError,TypeError) as e:
   write(HERE/f'v5.arm{arm}.failure.json',{'status':'FAIL','failure':str(e),'source':ident['source']});raise
if __name__=='__main__':main()
