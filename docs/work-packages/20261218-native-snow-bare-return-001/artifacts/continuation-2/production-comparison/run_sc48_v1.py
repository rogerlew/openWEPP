"""Actual-wire SC47 baseline, both independent arms, and genuine mutations."""
import argparse,copy,hashlib,json,pathlib,sys,time
import audit_sc48_v1 as audit
import compare_sc48_v1 as trajectory
P=pathlib.Path(__file__).resolve().parent
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def write(p,x):p.write_text(json.dumps(x,indent=2,allow_nan=False)+'\n')
def validate(days,refs,raw):
 proof=audit.audit(days);comparisons={a:trajectory.run(days,refs[a],raw,a) for a in refs}
 for arm,c in comparisons.items():
  if c['status']!='PASS':raise audit.Failure('independent trajectory '+arm+': '+str(c['first_failures'][:1])+str(c['missing'][:1])+str(c['schema_failures'][:1]))
 return proof,comparisons

def main():
 ap=argparse.ArgumentParser();ap.add_argument('--days',type=pathlib.Path,required=True);ap.add_argument('--out',type=pathlib.Path,required=True);a=ap.parse_args();a.out.mkdir(parents=True,exist_ok=False)
 sources=[P/n for n in ('run_sc48_v1.py','audit_sc48_v1.py','aliases_sc48_v1.py','material_sc47_v1.py','schema_sc48_v1.py','compare_sc48_v1.py','poisons_sc48_v1.py','sc48-protocol-v1.md','sc47-protocol-v2.md','sc47-protocol-v1.md')];inputs=[a.days/f'day-{i}.json' for i in (1,2)]+[trajectory.REF/f'v5.arm{x}.json' for x in ('10','3')]+[trajectory.RAW,trajectory.AUTH,trajectory.INPUT,trajectory.EVENT,trajectory.ROOT/'docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md']
 write(a.out/'premeasurement.json',{'sources':{str(p):sha(p) for p in sources},'inputs':{str(p):sha(p) for p in inputs},'protocol':'SC48 raw energy/material reconstruction then unchanged independent trajectory predicates; actual-input mutation execution'})
 days=[json.load(open(a.days/f'day-{i}.json')) for i in (1,2)];refs={x:json.load(open(trajectory.REF/f'v5.arm{x}.json')) for x in ('10','3')};raw=json.load(open(trajectory.RAW))
 try:proof,comparisons=validate(days,refs,raw)
 except (ValueError,KeyError,TypeError,IndexError) as exc:write(a.out/'baseline-failure.json',{'status':'FAIL','first_failure':str(exc),'type':type(exc).__name__,'poisons':'NOT RUN: baseline must pass'});print('FAIL',str(exc));raise SystemExit(1)
 write(a.out/'raw-publication-proof.json',proof)
 for arm,value in comparisons.items():write(a.out/f'trajectory-arm{arm}.json',value)
 d,k=next((d,k) for d,day in enumerate(days) for k,w in enumerate(day['cold_snow']['clocks']) if w['kind']=='common_node_v4');base=[d,'cold_snow','clocks',k,'common_node'];energy=[d,'energy_accounting'];cases=[]
 def case(name,changes):cases.append({'name':name,'changes':changes})
 def mutate(path,op,value=None):return {'path':path,'operation':op,'value':value}
 case('nonzero common contact',[mutate(base+['common_ground','snow_contact_out_j_m2'],'add',1.)])
 case('altered projection heat',[mutate(base+['contact_projection','litter_to_snow_heat_j_m2'],'add',1.)])
 case('dropped directional vapor',[mutate(base+['integrals','ice_vapor_out_j_m2'],'set',0.)])
 case('missing transfer',[mutate(energy+['ownership_transfers',0],'delete')])
 case('duplicate transfer',[mutate(energy+['ownership_transfers',0],'insert',days[d]['energy_accounting']['ownership_transfers'][0])])
 case('reordered transforms',[mutate(energy+['ownership_transfers'],'set',list(reversed(days[d]['energy_accounting']['ownership_transfers'])))])
 case('bad owner null',[mutate(energy+['clocks',k,'balances','joint_surface'],'set',None)])
 case('bad owner tag',[mutate(base+['common_ground','energy_owner'],'set','ordinary_litter')])
 case('bad hourly scope',[mutate([d,'diagnostics','hourly',k//2,'energy_scope'],'set','separate_litter')])
 case('bad transfer ID',[mutate(energy+['ownership_transfers',0,'identity','ordinal'],'add',1)])
 case('bad transfer time',[mutate(energy+['ownership_transfers',0,'elapsed_s'],'add',1.)])
 case('missing soil owner',[mutate(energy+['clocks',k,'balances','soil',9],'delete')])
 case('opposite owner cancellation',[mutate(base+['contact_snow','enthalpy_j_m2'],'add',1.),mutate(base+['prefix_ground','post_state','litter','enthalpy_j_m2'],'add',-1.)])
 case('opposite segment cancellation',[mutate(base+['prefix_ground','ledger','q_lw_j_m2'],'add',1.),mutate(base+['bare_remainder','ground','ledger','q_lw_j_m2'],'add',-1.)])
 case('bad root literal assertion',[mutate([d,'authoritative','q_sw_j_m2'],'add',1.)])
 case('unknown energy field',[mutate(energy+['unexpected'],'set',0.)])
 case('joint melt external',[mutate(base+['integrals','drainage_enthalpy_j_m2'],'add',333600.*days[d]['cold_snow']['clocks'][k]['common_node']['integrals']['melt_kg_m2'])])
 from poisons_sc48_v1 import additions
 cases.extend(additions(days,d,k,base,energy));write(a.out/'poison-protocol.json',cases);results=[]
 for c in cases:
  changed=copy.deepcopy(days)
  for m in c['changes']:
   node=changed
   for q in m['path'][:-1]:node=node[q]
   key=m['path'][-1];op=m['operation']
   if op=='delete':del node[key]
   elif op=='insert':node.insert(key,copy.deepcopy(m['value']))
   elif op=='set':node[key]=copy.deepcopy(m['value'])
   else:node[key]+=m['value']
  begin=time.monotonic();failure=None
  try:validate(changed,refs,raw)
  except (ValueError,KeyError,TypeError,IndexError) as exc:failure=type(exc).__name__+': '+str(exc)
  results.append({'name':c['name'],'status':'REJECTED' if failure else 'ACCEPTED_POISON','first_failure':failure,'elapsed_s':time.monotonic()-begin})
 write(a.out/'poison-results.json',results);ok=all(x['status']=='REJECTED' for x in results);write(a.out/'summary.json',{'status':'PASS' if ok else 'FAIL','actual_production_directory':str(a.days),'poisons':len(results),'rejected':sum(x['status']=='REJECTED' for x in results),'independent_arms':2,'clock_count':96});print('PASS' if ok else 'FAIL');raise SystemExit(0 if ok else 1)
if __name__=='__main__':main()
