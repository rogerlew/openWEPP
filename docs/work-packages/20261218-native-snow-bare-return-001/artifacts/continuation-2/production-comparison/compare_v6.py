"""Frozen all96 physical-coordinate comparison; missing mappings fail closed."""
import argparse,collections,hashlib,json,math,pathlib,sys
HERE=pathlib.Path(__file__).resolve().parent;ART=HERE.parents[1];ROOT=HERE.parents[5]
REF=HERE.parent/'scientific-owner-proof';RAW=ART/'independent-audit/contact-event-r45-r16-owner-vectors.raw.json'
AUTH=ROOT/'docs/work-packages/20261217-native-phase-publication-001/artifacts/independent-audit/native_b_phase_reference.py'
INPUT=ROOT/'docs/work-packages/20261217-native-snow-restart-001/inputs/two-day-modeled-v2.json'
EVENT=ART/'independent-audit/contact-event-r45-r16-owner-vectors.json'
WIRE=json.load(open(INPUT));PARAM=WIRE['initial']['native_parameters']
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def read(p):return json.load(open(p))
def write(p,x):p.write_text(json.dumps(x,indent=2,allow_nan=False)+'\n')
class Compare:
 def __init__(self):self.rows=[];self.missing=[];self.schema=[];self.channels=[]
 def ck(self,path,actual,expected,unit):
  tol={'H':1e-6,'M':1e-9,'f':1e-12,'t':1e-6,'id':0}[unit]
  if not isinstance(actual,(int,float)) or not isinstance(expected,(int,float)) or not math.isfinite(actual) or not math.isfinite(expected):self.missing.append({'path':path,'reason':'missing/nonfinite scalar','actual':actual});return
  d=actual-expected;self.rows.append({'path':path,'actual':actual,'reference':expected,'delta':d,'limit':tol,'unit':unit,'pass':abs(d)<=tol})
 def field(self,obj,key,path,expected,unit,sign=1.):
  if key not in obj:self.missing.append({'path':path+'/'+key,'reason':'missing required producer field'});return
  self.ck(path+'/'+key,sign*obj[key],expected,unit)
 def ground(self,g,refs,path,clock,segment):
  for side in ('pre','post'):
   st=refs[0]['pre'] if side=='pre' else refs[-1]['post'];wire=g[side+'_state'];self.ck(path+'/'+side+'/soil_count',len(wire['soil']),10,'id')
   for owner,w in [('litter',wire['litter'])]+[(f'soil{i}',z) for i,z in enumerate(wire['soil'])]:
    if owner=='litter':
     dry=PARAM['litter_depth_m']*PARAM['litter_dry_density_kg_m3']*PARAM['litter_specific_heat_j_kg_k'];h=st['litter.H'];water=st['litter.M'];temp=273.15+h/(dry+2106.*water) if h<0 else 273.15 if h<=333600.*water else 273.15+(h-333600.*water)/(dry+4218.*water)
     self.ck(path+'/'+side+'/litter/capacity_state_Free',int(w.get('capacity_state')=='Free'),int(water<1000.*.12*PARAM['litter_depth_m']),'id')
    else:
     i=int(owner[4:]);water=st[owner+'.M'];dry=PARAM['soil_depth_m'][i]*(1-PARAM['soil_porosity'][i])*PARAM['soil_solid_heat_capacity_j_m3_k'][i];temp=273.15+(st[owner+'.H']-333600.*water)/(dry+4218.*water)
    self.field(w,'temperature_k',path+'/'+side+'/'+owner,temp,'M')
    for q,k in [('M','total_water_kg_m2'),('W','liquid_kg_m2'),('I','ice_kg_m2'),('H','enthalpy_j_m2')]:self.field(w,k,path+'/'+side+'/'+owner,st[owner+'.'+q], 'H' if q=='H' else 'M')
  def total(owner,names):return math.fsum(v for r in refs for n,v,_ in r['terms'].get(owner,[]) if n in names)
  aliases={'q_sw_j_m2':('litter.H',('SW','litter_sw','shortwave_w_m2'),1),'q_lw_j_m2':('litter.H',('LW','litter_lw','longwave_w_m2'),1),'sensible_j_m2':('litter.H',('sensible','bare_sensible','sensible_out_w_m2'),-1),'vapor_energy_in_j_m2':('litter.H',('condensationH','liquid_in_h','litter_ice_in_h','vapor_energy_in_w_m2'),1),'vapor_energy_out_j_m2':('litter.H',('evaporationH','liquid_out_h','litter_ice_out_h','vapor_energy_out_w_m2'),-1),'liquid_in_kg_m2':('litter.W',('condensation','liquid_in','vapor_mass_in_kg_m2_s'),1),'liquid_out_kg_m2':('litter.W',('evaporation','liquid_out','vapor_mass_out_kg_m2_s'),-1),'ice_in_kg_m2':('litter.I',('litter_ice_in',),1),'ice_out_kg_m2':('litter.I',('litter_ice_out',),-1),'litter_melt_kg_m2':('litter.W',('litter melt',),1),'litter_freeze_kg_m2':('litter.I',('litter freeze',),1),'rain_mass_in_kg_m2':('litter.W',('rain_mass_in_kg_m2_s',),1),'rain_energy_in_j_m2':('litter.H',('rain_energy_in_w_m2',),1),'drain_mass_out_kg_m2':('litter.W',('drain_mass_out_kg_m2_s',),-1),'drain_energy_out_j_m2':('litter.H',('drain_energy_out_w_m2',),-1)}
  for key,(owner,names,sgn) in aliases.items():
   value=total(owner,names)*sgn;unit='H' if owner.endswith('.H') else 'M';self.field(g['ledger'],key,path+'/gross',value,unit)
   if key in g['ledger']:self.channels.append({'clock':clock,'segment':segment,'channel':key,'actual':g['ledger'][key],'reference':value,'unit':unit})
  for key,expected in [('soil_melt_kg_m2',10),('soil_freeze_kg_m2',10),('internal_owner_debits_j_m2',9),('internal_receiver_credits_j_m2',9)]:self.ck(path+'/'+key+'/cardinality',len(g[key]),expected,'id')
  for key in ('ice_energy_in_j_m2','ice_energy_out_j_m2','liquid_energy_in_j_m2','liquid_energy_out_j_m2'):self.field(g['ledger'],key,path+'/no_external_material_energy',0.,'H')
  for i in range(10):
   f=total(f'soil{i}.H',('face'+str(i),));a=-g['top_soil_credit_j_m2'] if i==0 else g['internal_owner_debits_j_m2'][i-1]
   self.ck(path+'/face'+str(i),a,f,'H');self.channels.append({'clock':clock,'segment':segment,'channel':'face'+str(i),'actual':a,'reference':f,'unit':'H'})
   if i:self.ck(path+'/paired_face'+str(i),g['internal_receiver_credits_j_m2'][i-1],-f,'H')
   self.ck(path+'/soil_melt'+str(i),g['soil_melt_kg_m2'][i],0.,'M');self.ck(path+'/soil_freeze'+str(i),g['soil_freeze_kg_m2'][i],0.,'M')
  self.ck(path+'/top_litter_debit',g['top_litter_debit_j_m2'],total('soil0.H',('face0',)),'H')
  self.ck(path+'/snow_contact',g['snow_contact_out_j_m2'],-total('litter.H',('contact',)),'H')
 def snow(self,wire,state,path):
  if wire is not None:
   mass=state['snow.M'];self.field(wire,'temperature_k',path,273.15+state['snow.H']/(2100.*mass),'M');self.field(wire,'density_kg_m3',path,100.,'M');self.field(wire,'thickness_m',path,mass/100.,'M')
  for q,key in [('M','mass_kg_m2'),('H','enthalpy_j_m2')]:self.ck(path+'/'+key,0. if wire is None else wire[key],state['snow.'+q],q)
 def finish(self):
  periods={}
  for name,lo,hi in [('day1',0,48),('day2',48,96),('two_day',0,96)]:
   selected=[r for r in self.channels if lo<=r['clock']<hi];folds={}
   for channel in sorted(set(r['channel'] for r in selected)):
    rs=[r for r in selected if r['channel']==channel];a=math.fsum(r['actual'] for r in rs);b=math.fsum(r['reference'] for r in rs);folds[channel]={'actual':a,'reference':b,'delta':a-b,'actual_gross_scale':math.fsum(abs(r['actual']) for r in rs),'reference_gross_scale':math.fsum(abs(r['reference']) for r in rs),'original_terms':rs};self.ck('period/'+name+'/'+channel,a,b,rs[0]['unit'])
   periods[name]=folds
  bad=[r for r in self.rows if not r['pass']];worst={u:max((r for r in self.rows if r['unit']==u),key=lambda r:abs(r['delta']),default=None) for u in ('H','M','f','t')}
  return {'status':'FAIL' if bad or self.schema else 'BLOCKED' if self.missing else 'PASS','checked_coordinates':len(self.rows),'numerical_failures':len(bad),'first_failures':bad[:30],'worst':worst,'missing':self.missing,'schema_failures':self.schema,'all_coordinates':self.rows,'channel_period_folds':periods}
def run(days,reference,raw,arm):
 c=Compare();rs=reference['rows'];history={r['clock']:r['post_f_A_D'] for r in reference['history']};clocks=[r for day in days for r in day['cold_snow']['clocks']]
 c.ck('clock_count',len(clocks),96,'id')
 age={9:0.}
 for rr in raw['arms'][arm]['rows']:
  age[rr['ordinal']]=rr['full_clock_closure']['post_state'][32]/rr['post']['absolute_snow_mass_kg_m2']
 for n,wr in enumerate(clocks):
  if n>=96:break
  rows=[r for r in rs if r['clock']==n];path=f'clock{n}';kind=wr['kind'];r=wr['common_node'] if kind=='common_node_v4' else wr['phase'] if kind=='phase_v3' else wr['cold']
  ident=r['identity']
  for k,v in [('ordinal',n),('exact_start_seconds',1800*n),('exact_end_seconds',1800*(n+1)),('tile',0),('provider',0)]:c.field(ident,k,path+'/identity',v,'id')
  for k,v,u in zip(('fraction','history_kg_m2','prior_drainage_kg_m2'),history[n],('f','M','M')):c.field(r['post_cover'],k,path+'/post_cover',v,u)
  before=(0.,0.,0.) if n==0 else history[n-1]
  for k,v,u in zip(('fraction','history_kg_m2','prior_drainage_kg_m2'),before,('f','M','M')):c.field(r['pre_cover'],k,path+'/pre_cover',v,u)
  original_clock=WIRE['days'][n//48]['cold_snow']['clocks'][n%48]
  for key in ('cover_proposal_id','thermal_interval_id'):c.field(r,key,path,original_clock[key],'id')
  c.field(r,'request_interval_id',path,WIRE['days'][n//48]['requests'][n%48//2]['interval_id'],'id')
  if r['endpoint_receipt']!=original_clock['right_endpoint_dry_snow']:c.schema.append({'path':path+'/endpoint_receipt','reason':'original supplied full receipt identity/content mismatch'})
  for key,value in [('ordinal',n+1),('exact_start_seconds',(n+1)*1800),('exact_end_seconds',(n+2)*1800),('tile',0),('provider',0)]:c.field(r['post_cover']['next_clock'],key,path+'/history_next_clock',value,'id')
  ep=r['endpoint_receipt'];er=[z for z in rows if z['segment']=='right_endpoint'];am=math.fsum(v for z in er for key,items in z['terms'].items() if key=='snow.I' for _,v,_ in items);ah=math.fsum(v for z in er for key,items in z['terms'].items() if key=='snow.H' for _,v,_ in items)
  c.ck(path+'/endpoint_mass',0. if ep is None else ep['mass_kg_m2'],am,'M');c.ck(path+'/endpoint_H',0. if ep is None else ep['enthalpy_j_m2'],ah,'H')
  for q,v,key in [('M',am,'mass_kg_m2'),('H',ah,'enthalpy_j_m2')]:c.channels.append({'clock':n,'segment':'right_endpoint','channel':'endpoint.'+q,'actual':0. if ep is None else ep[key],'reference':v,'unit':q})
  if kind!='common_node_v4':
   c.ground(r['ground'],rows,path,n,'clock');c.snow(r['pre_snow'],rows[0]['pre'],path+'/pre_snow');c.snow(r['post_snow'],rows[-1]['post'],path+'/post_snow')
   for side,idx in [('pre',n-1),('post',n)]:
    if r[side+'_snow'] is not None and idx in age:c.field(r[side+'_snow'],'age_days',path+'/'+side+'_snow',age[idx],'M')
   if kind=='phase_v3':
    rr=raw['arms'][arm]['rows'][n-10]
    for k,value in rr['integrals'].items():c.field(r['integrals'],k,path+'/phase',value,'H' if k.endswith('j_m2') else 'M');c.channels.append({'clock':n,'segment':'phase','channel':'snow.'+k,'actual':r['integrals'][k],'reference':value,'unit':'H' if k.endswith('j_m2') else 'M'})
    wet=rr['owner_wet_vectors'];onset=wet['prefix_wet'];mass=rr['pre']['absolute_snow_mass_kg_m2']+onset[0]-wet['initial_wet'][0];onsetstate=dict(rows[0]['pre']);onsetstate['snow.M']=mass;onsetstate['snow.H']=onset[1];c.snow(r['onset_snow'],onsetstate,path+'/phase_onset_snow');c.field(r['onset_snow'],'age_days',path+'/phase_onset_snow',onset[32]/mass,'M')
    for k in ('phase_onset_elapsed_s','remainder_elapsed_s'):c.field(r,k,path,rr[k],'t')
   else:
    mapping={'contact_in_j_m2':('snow.H','contact',1),'frost_kg_m2':('snow.I','frost',1),'sublimation_kg_m2':('snow.I','sublimation',-1),'sw_j_m2':('snow.H','SW',1),'lw_j_m2':('snow.H','LW',1),'sensible_in_j_m2':('snow.H','sensible',1),'vapor_in_j_m2':('snow.H','frostH',1),'vapor_out_j_m2':('snow.H','sublimationH',-1)}
    for k,(owner,name,sgn) in mapping.items():value=sgn*math.fsum(v for z in rows for nm,v,_ in z['terms'].get(owner,[]) if nm==name);c.field(r['snow'],k,path+'/snow_gross',value,'H' if k.endswith('j_m2') else 'M');c.channels.append({'clock':n,'segment':'cold','channel':'snow.'+k,'actual':r['snow'][k],'reference':value,'unit':'H' if k.endswith('j_m2') else 'M'})
  else:
   by={z['segment']:z for z in rows};c.ground(r['prefix_ground'],[by['resolved']],path+'/resolved',n,'resolved');c.ground(r['bare_remainder']['ground'],[by['bare']],path+'/bare',n,'bare')
   c.snow(r['pre']['snow'],by['resolved']['pre'],path+'/pre_snow');c.field(r['pre']['snow'],'age_days',path+'/pre_snow',age[51],'M');c.snow(r['contact_snow'],by['resolved']['post'],path+'/contact_snow');ev=read(EVENT)[arm]['event_state'];c.field(r['contact_snow'],'age_days',path+'/contact_snow',ev[32]/by['resolved']['post']['snow.M'],'M')
   for field,owner,name,sgn in [('contact_in_j_m2','snow.H','contact',1),('frost_kg_m2','snow.I','frost',1),('sublimation_kg_m2','snow.I','sublimation',-1),('sw_j_m2','snow.H','SW',1),('lw_j_m2','snow.H','LW',1),('sensible_in_j_m2','snow.H','sensible',1),('vapor_in_j_m2','snow.H','frostH',1),('vapor_out_j_m2','snow.H','sublimationH',-1)]:
    value=sgn*math.fsum(v for nm,v,_ in by['resolved']['terms'].get(owner,[]) if nm==name);unit='H' if field.endswith('j_m2') else 'M';c.field(r['prefix_snow'],field,path+'/resolved_snow',value,unit);c.channels.append({'clock':n,'segment':'resolved','channel':'snow.'+field,'actual':r['prefix_snow'][field],'reference':value,'unit':unit})
   for key,seg in [('prefix_elapsed_s','resolved'),('common_elapsed_s','joint'),('remainder_elapsed_s','bare')]:c.field(r,key,path,by[seg]['end_s']-by[seg]['start_s'],'t')
   p=by['projection'];maps={'snow_to_litter_melt_kg_m2':('snow.I','projection melt',-1),'litter_to_snow_heat_j_m2':('snow.H','projection contact',1),'meltwater_enthalpy_to_litter_j_m2':('litter.H','projection meltwaterH',1)}
   for key,(owner,name,sgn) in maps.items():c.field(r['contact_projection'],key,path+'/projection',sgn*math.fsum(v for nm,v,_ in p['terms'][owner] if nm==name),'H' if key.endswith('j_m2') else 'M')
   for key,(owner,name,sgn) in maps.items():c.channels.append({'clock':n,'segment':'projection','channel':'projection.'+key,'actual':r['contact_projection'][key],'reference':sgn*math.fsum(v for nm,v,_ in p['terms'][owner] if nm==name),'unit':'H' if key.endswith('j_m2') else 'M'})
   for key,seg,side in [('event','joint','pre'),('post','joint','post')]:
    s=by[seg][side]
    for field,q in [('snow_ice_kg_m2','snow.I'),('litter_total_kg_m2','litter.M'),('litter_liquid_kg_m2','litter.W'),('litter_ice_kg_m2','litter.I'),('enthalpy_j_m2','joint.H')]:c.field(r[key],field,path+'/'+key,s[q],'H' if q.endswith('.H') else 'M')
   for label,column,state in [('event_ground',r['event_ground'],by['joint']['pre']),('common_ground/pre',r['common_ground']['pre_state'],by['joint']['pre']),('common_ground/post',r['common_ground']['post_state'],by['joint']['post'])]:
    c.ck(path+'/'+label+'/soil_count',len(column['soil']),10,'id')
    for owner,item in [('litter',column['litter'])]+[(f'soil{i}',item) for i,item in enumerate(column['soil'])]:
     for q,key in [('M','total_water_kg_m2'),('W','liquid_kg_m2'),('I','ice_kg_m2'),('H','enthalpy_j_m2')]:c.field(item,key,path+'/'+label+'/'+owner,state['joint.H'] if owner=='litter' and q=='H' else state[owner+'.'+q],'H' if q=='H' else 'M')
   for i in range(9):c.ck(path+'/joint/receiver_pair'+str(i),r['common_ground']['internal_receiver_credits_j_m2'][i],-r['common_ground']['internal_owner_debits_j_m2'][i],'H')
   c.ck(path+'/joint/top_pair',r['common_ground']['top_soil_credit_j_m2'],-r['common_ground']['top_litter_debit_j_m2'],'H')
   j=by['joint'];maps={'snow_ice_vapor_in_kg_m2':('snow.I','ice_in',1),'snow_ice_vapor_out_kg_m2':('snow.I','ice_out',-1),'litter_liquid_vapor_in_kg_m2':('litter.W','liquid_in',1),'litter_liquid_vapor_out_kg_m2':('litter.W','liquid_out',-1),'litter_ice_vapor_in_kg_m2':('litter.I','litter_ice_in',1),'litter_ice_vapor_out_kg_m2':('litter.I','litter_ice_out',-1),'melt_kg_m2':('snow.I','common melt',-1),'freeze_kg_m2':('litter.I','litter freeze',1)}
   for phase in ('ice','liquid','litter_ice'):
    for direction,sgn in [('in',1),('out',-1)]:maps[phase+'_vapor_'+direction+'_j_m2']=('joint.H',phase+'_'+direction+'_h',sgn)
   for key in ('snow_sw','snow_lw','litter_sw','litter_lw'):maps[key+'_j_m2']=('joint.H',key,1)
   for field,(owner,name,sgn) in maps.items():c.field(r['integrals'],field,path+'/joint',sgn*math.fsum(v for nm,v,_ in j['terms'].get(owner,[]) if nm==name),'H' if field.endswith('j_m2') else 'M')
   for field,(owner,name,sgn) in maps.items():c.channels.append({'clock':n,'segment':'joint','channel':'joint.'+field,'actual':r['integrals'][field],'reference':sgn*math.fsum(v for nm,v,_ in j['terms'].get(owner,[]) if nm==name),'unit':'H' if field.endswith('j_m2') else 'M'})
   for i in range(10):
    expected=math.fsum(v for nm,v,_ in j['terms']['soil'+str(i)+'.H'] if nm=='face'+str(i));actual=r['common_ground']['top_litter_debit_j_m2'] if i==0 else r['common_ground']['internal_owner_debits_j_m2'][i-1];c.ck(path+'/joint/face'+str(i),actual,expected,'H');c.channels.append({'clock':n,'segment':'joint','channel':'face'+str(i),'actual':actual,'reference':expected,'unit':'H'})
   c.field(r['integrals'],'sensible_j_m2',path+'/joint',math.fsum(v for nm,v,_ in j['terms']['joint.H'] if nm in ('covered_sensible','bare_sensible')),'H')
   melt=math.fsum(v for nm,v,_ in j['terms']['litter.W'] if nm=='common melt')
   c.field(r['integrals'],'drainage_kg_m2',path+'/joint',melt,'M');c.field(r['integrals'],'drainage_enthalpy_j_m2',path+'/joint',333600.*melt,'H')
   contact=r['common_ground']['snow_contact_out_j_m2'];c.ck(path+'/forbidden_common_contact',contact,0.,'H')
   c.schema.append({'path':path,'reason':'Historical V4 lacks explicit joint merge/retirement energy-owner receipts; common_ground falsely assigns joint H to ordinary litter','synthetic_contact_j_m2':contact})
   c.missing.extend({'path':path+'/'+k,'reason':'SC47 owner receipt absent; never synthesized'} for k in ('merge','retirement'))
 for period,lo,hi in [('day1',0,47),('day2',48,95),('two_day',0,95)]:
  first=clocks[lo];last=clocks[hi];pa=first['phase'] if first['kind']=='phase_v3' else first['cold'];pb=last['phase'] if last['kind']=='phase_v3' else last['cold'];ra=next(z for z in rs if z['clock']==lo)['pre'];rb=[z for z in rs if z['clock']==hi][-1]['post']
  for owner,a,b in [('litter',pa['ground']['pre_state']['litter'],pb['ground']['post_state']['litter'])]+[(f'soil{i}',a,b) for i,(a,b) in enumerate(zip(pa['ground']['pre_state']['soil'],pb['ground']['post_state']['soil'],strict=True))]:
   for q,key in [('M','total_water_kg_m2'),('W','liquid_kg_m2'),('I','ice_kg_m2'),('H','enthalpy_j_m2')]:c.ck('period/'+period+'/endpoint_delta/'+owner+'.'+q,b[key]-a[key],rb[owner+'.'+q]-ra[owner+'.'+q],'H' if q=='H' else 'M')
  for q,key in [('M','mass_kg_m2'),('H','enthalpy_j_m2')]:c.ck('period/'+period+'/endpoint_delta/snow.'+q,(0. if pb['post_snow'] is None else pb['post_snow'][key])-(0. if pa['pre_snow'] is None else pa['pre_snow'][key]),rb['snow.'+q]-ra['snow.'+q],q)
 for day,wire in enumerate(days):
  if wire['binding']!=WIRE['initial']['binding']:c.schema.append({'path':f'day{day+1}/binding','reason':'original supplied full binding mismatch'})
  for k,v in [('area_m2',1.)]:c.field(wire['binding'],k,f'day{day+1}/binding',v,'id')
  for k,v in [('area_id','OFE-ground')]:
   if wire['binding'].get(k)!=v:c.schema.append({'path':f'day{day+1}/binding/{k}','reason':'wrong area identity'})
 c.missing.extend({'path':p,'reason':reason} for p,reason in [('clock52/common_ground separate litter energy ownership','Material/soil state aliases checked, but physical energy ownership requires SC47 receipts'),('root.authoritative','Published global daily owner totals cannot be qualified with incompatible historical common owner')])
 c.missing.append({'path':'period/system_external_and_owner_folds','reason':'SC47 joint owner mapping required before full published daily balance reconstruction; mapped ground channels are folded separately'})
 return c.finish()
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--days',type=pathlib.Path,required=True);ap.add_argument('--out',type=pathlib.Path,required=True);a=ap.parse_args();a.out.mkdir(parents=True,exist_ok=False)
 paths=[a.days/f'day-{i}.json' for i in (1,2)]+[REF/f'v5.arm{x}.json' for x in ('10','3')]+[RAW,AUTH,INPUT,EVENT,HERE/'protocol-v6.md',pathlib.Path(__file__)]
 raw=read(RAW)
 if sha(AUTH)!=raw['manifest']['sha256']['phase_reference']:raise ValueError('inherited tolerance source lineage drift')
 write(a.out/'frozen-input-source-identity.json',{'files':{str(p):sha(p) for p in paths},'trajectory_predicates':'native_b_phase_reference._comparison_tolerance; no relative comparison allowance','protocol':'protocol-v6.md'})
 days=[read(a.days/f'day-{i}.json') for i in (1,2)];summary={}
 for arm in ('10','3'):
  result=run(days,read(REF/f'v5.arm{arm}.json'),raw,arm);write(a.out/f'arm{arm}.json',result);summary[arm]={k:result[k] for k in ('status','checked_coordinates','numerical_failures','worst','missing','schema_failures')}
 write(a.out/'summary.json',summary);print(json.dumps({a:{k:v[k] for k in ('status','checked_coordinates','numerical_failures')} for a,v in summary.items()}));sys.exit(1 if any(v['status']!='PASS' for v in summary.values()) else 0)
if __name__=='__main__':main()
