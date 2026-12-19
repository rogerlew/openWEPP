"""Two explicit validation layers: conservation and gross/reference comparison.
Raw equal directional histories cannot be distinguished by conservation alone.
Those candidate changes are rejected by comparing each normalized gross operand
to the unchanged independent reference, not by hashes or invented residuals.
"""
import copy, importlib.util, json, pathlib, sys, time
P=pathlib.Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location('reconstruct',P/'reconstruct_v5.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
def validate_normalized(result):
 rows=result['rows'];b=m.Builder([])
 for r in rows:b.add(r['clock'],r['segment'],r['start_s'],r['end_s'],r['pre'],r['post'],r['terms'],r['source'])
 m.require(sorted(set(r['clock'] for r in rows))==list(range(96)),'normalized complete chronology')
 m.require([r['segment'] for r in rows if r['clock']==52]==['resolved','projection','joint_ingress','joint','retirement','bare'],'normalized clock52 sequence')
 b.periods()
def compare(reference,candidate,path=()):
 if isinstance(reference,dict):
  m.require(isinstance(candidate,dict) and reference.keys()==candidate.keys(),'reference schema '+str(path))
  for key in reference:
   if key not in ('residuals','gross_scales','periods','status','limitations'):compare(reference[key],candidate[key],path+(key,))
 elif isinstance(reference,(tuple,list)):
  m.require(isinstance(candidate,(tuple,list)) and len(reference)==len(candidate),'reference vector '+str(path))
  for i,(a,b) in enumerate(zip(reference,candidate,strict=True)):compare(a,b,path+(str(i),))
 elif isinstance(reference,(int,float)) and not isinstance(reference,bool):
  label='/'.join(path);tol=m.E if '.H' in label else m.T if label.endswith('_s') else 1e-12 if 'fraction' in label else m.M
  m.check(candidate-reference,tol,'normalized reference '+label)
 else:m.require(reference==candidate,'normalized reference identity '+str(path))
def run():
 data={k:m.load(p) for k,p in m.PATHS.items()};references={a:m.proof(data,a) for a in ('10','3')}
 for a,r in references.items():validate_normalized(r);compare(r,m.proof(data,a))
 cases=[]
 def add(name,path,op='add',value=1.,layer='raw'):cases.append({'name':name,'changes':[(path,op,value)],'layer':layer})
 pr=['prefix','rows_by_producer_profile_arm','10',0,'accepted_step_trace',0];rr=['r16','arms','10','rows']
 add('prefix rate',pr+['fine_first_operands','shortwave_w_m2'])
 add('prefix duration',pr+['duration_s'])
 add('prefix missing vector',pr+['state_mid_j_m2'],'delete')
 add('prefix wrong area',['input','initial','binding','area_m2'],'set',2.)
 add('prefix missing face',pr+['fine_first_operands','interfaces_downward_w_m2',4],'delete')
 add('prefix clock order',['prefix','rows_by_producer_profile_arm','10',1,'clock'],'set',2)
 add('R16 missing wet vector',rr+[38,'owner_wet_vectors'],'delete')
 add('R16 missing vapor',rr+[38,'owner_wet_vectors','final_wet',38],'delete')
 add('R16 raw drainage H',rr+[24,'integrals','drainage_enthalpy_j_m2'])
 add('R16 phase vapor',rr+[24,'owner_wet_vectors','prefix_wet',36],'add',.001)
 add('R16 wrong area',rr+[1,'endpoint_receipt','area_id'],'set','covered-snow')
 add('R16 duration',['input','days',0,'cold_snow','clocks',10,'end_epoch_s'])
 add('R16 stale history',rr+[30,'post','cover','prior_drainage_kg_m2'],'add',.001)
 add('R16 missing face',rr+[0,'full_clock_closure','post_state',26],'delete')
 add('event contact',['event','10','event_state',21])
 add('event face',['event','10','event_state',26])
 add('event missing face',['event','10','event_state',26],'delete')
 add('event duration',['event','10','event_elapsed_s'])
 add('event projection melt',['projection','10','melt_kg_m2'],'add',.001)
 add('event projection heat',['projection','10','contact_heat_litter_to_snow_j_m2'])
 add('tail missing S0',['tail10','rows',0,'s0_state'],'delete')
 add('tail S0 join',['tail10','rows',0,'s0_state','h'])
 add('tail duration',['tail10','rows',0,'bare_duration_s'])
 add('tail missing face',['tail10','rows',2,'ledger','soil_faces',3],'delete')
 add('tail incoming vapor',['tail10','rows',2,'ledger','liquid_in'],'add',.001)
 add('tail chronology',['tail10','rows',2,'ordinal'],'set',55)
 add('tail duplicate clock',['tail10','rows',1],'set',data['tail10']['rows'][0])
 cases.append({'name':'R16 opposite owner energy','layer':'raw','changes':[(rr+[0,'post','snow_enthalpy_j_m2'],'add',1.),(rr+[0,'full_clock_closure','post_state',2],'add',-1.)]})
 cases.append({'name':'tail swapped faces','layer':'raw','changes':[(['tail10','rows',2,'ledger','soil_faces',i],'set',data['tail10']['rows'][2]['ledger']['soil_faces'][j]) for i,j in [(3,4),(4,3)]]})
 cases.append({'name':'tail directional net cancellation','layer':'raw','changes':[(['tail10','rows',2,'ledger',k],'add',v) for k,v in [('liquid_in',.001),('liquid_out',.001),('liquid_in_h',3000.),('liquid_out_h',3000.)]]})
 cases.append({'name':'R16 directional net cancellation','layer':'raw','changes':[(rr+[38,'owner_wet_vectors','final_wet',k],'add',v) for k,v in [(36,.001),(37,.001),(38,3000.),(39,3000.)]]})
 for seg,name,op in [('projection','duplicate projection','insert'),('retirement','missing retirement','delete')]:
  i=next(i for i,r in enumerate(references['10']['rows']) if r['segment']==seg)
  add(name,['rows',i],op,copy.deepcopy(references['10']['rows'][i]),'normalized')
 i=next(i for i,r in enumerate(references['10']['rows']) if r['clock']==48)
 add('day boundary mismatch',['rows',i,'pre','litter.H'],'add',1.,'normalized')
 identity={'runner_sha256':m.sha(pathlib.Path(__file__)),'reconstructor_sha256':m.sha(P/'reconstruct_v5.py'),'inputs':{k:m.sha(p) for k,p in m.PATHS.items()},'cases':cases,'tolerances':{'mass':m.M,'energy':m.E,'time':m.T}}
 m.write(P/'v5-validation.premeasurement.json',identity);results=[]
 for case in cases:
  candidate=copy.deepcopy(data if case['layer']=='raw' else references['10'])
  for path,op,value in case['changes']:
   x=candidate
   for key in path[:-1]:x=x[key]
   key=path[-1]
   if op=='delete':del x[key]
   elif op=='insert':x.insert(key,copy.deepcopy(value))
   elif op=='set':x[key]=copy.deepcopy(value)
   else:x[key]+=value
  stage='reconstruction';start=time.monotonic();error=None
  try:
   if case['layer']=='raw':candidate=m.proof(candidate,'10')
   validate_normalized(candidate);stage='normalized individual gross comparison';compare(references['10'],candidate)
  except (m.Invalid,KeyError,TypeError,IndexError) as e:error=f'{type(e).__name__}: {e}'
  row={'case':case['name'],'status':'REJECTED' if error else 'ACCEPTED_POISON','rejection_layer':stage if error else None,'first_failure':error,'elapsed_s':time.monotonic()-start};results.append(row);print(json.dumps(row),flush=True)
 m.write(P/'v5-validation.results.json',{'status':'PASS' if all(r['status']=='REJECTED' for r in results) else 'FAIL','baseline_arms':2,'baseline_rows_per_arm':len(references['10']['rows']),'cases':results,'unexecuted_raw_case_limitations':['Projection/retirement are derived ownership transactions; their duplication/omission tests mutate normalized input to the same record validator. Raw files contain no separate transaction list.'],'source_sha256':identity['runner_sha256']})
 if any(r['status']!='REJECTED' for r in results):raise SystemExit(1)
if __name__=='__main__':run()
