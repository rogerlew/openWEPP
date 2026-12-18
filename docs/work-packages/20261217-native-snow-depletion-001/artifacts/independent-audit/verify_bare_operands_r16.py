"""Independent raw half-scale and signed receiver verification; no state seeds."""
from pathlib import Path
import copy,datetime,hashlib,json,math
HERE=Path(__file__).resolve().parent
BARE=HERE/'may-bare-prefix-canonical-euler-r13.json'
PRODUCER=HERE.parent/'may-candidate-r8/run/native-days/20240501/lane-000/day-1.json'
OUT=HERE/'r16-bare-operands';OUT.mkdir()
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
pre={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'files':{str(p):sha(p) for p in (Path(__file__),BARE,PRODUCER)},'criteria':{'serialized_half_residual_and_tolerance':'exact reconstructed binary64 equality','signed_receiver_pairs':'exact zero signed sum','zero_material_branches':'exact zero every retained half operand','bare_post_owner_difference_j_m2':1e-6}}
(OUT/'pre-execution.json').write_text(json.dumps(pre,indent=2)+'\n')
(OUT/'verify_bare_operands_r16.executed.py').write_bytes(Path(__file__).read_bytes())
ZERO=('vapor_energy_in_w_m2','vapor_energy_out_w_m2','rain_energy_in_w_m2','drain_energy_out_w_m2','vapor_mass_in_kg_m2_s','vapor_mass_out_kg_m2_s','rain_mass_in_kg_m2_s','drain_mass_out_kg_m2_s')
def half_check(trace,which):
 before=trace['state_pre_j_m2' if which=='first' else 'state_mid_j_m2'];after=trace['state_mid_j_m2' if which=='first' else 'state_post_j_m2']
 operand=trace['fine_'+which+'_operands'];faces=operand['interfaces_downward_w_m2'];half=trace['duration_s']/2
 sw=operand['shortwave_w_m2'];lw=operand['longwave_w_m2'];sensible=operand['sensible_out_w_m2']
 rates=[sw+lw-sensible-faces[0]]+[faces[i]-faces[i+1] for i in range(9)]+[faces[9]]
 scales=[abs(sw)+abs(lw)+abs(sensible)+abs(faces[0])]+[abs(faces[i])+abs(faces[i+1]) for i in range(9)]+[abs(faces[9])]
 residual=[(end-start)-half*rate for start,end,rate in zip(before,after,rates,strict=True)]
 tolerance=[1e-6+1e-8*(abs(start)+abs(end)+half*scale) for start,end,scale in zip(before,after,scales,strict=True)]
 expected_r=trace[which+'_half_owner_closure_residual_j_m2'];expected_t=trace[which+'_half_owner_closure_tolerance_j_m2']
 breaches=[]
 for i,(r,t,er,et) in enumerate(zip(residual,tolerance,expected_r,expected_t,strict=True)):
  if not all(map(math.isfinite,(r,t,er,et))) or r!=er or t!=et or abs(r)>t:breaches.append({'owner':i,'residual':r,'stored_residual':er,'tolerance':t,'stored_tolerance':et})
 zeros={key:operand[key] for key in ZERO}
 if any(value!=0 for value in zeros.values()) or operand['selected_vapor_margin_kg_kg']<0:breaches.append({'zero_branch':zeros,'vapor_margin':operand['selected_vapor_margin_kg_kg']})
 return breaches,residual,tolerance,scales

def signed_check(ground):
 pairs=[ground['top_litter_debit_j_m2']+ground['top_soil_credit_j_m2']]+[a+b for a,b in zip(ground['internal_owner_debits_j_m2'],ground['internal_receiver_credits_j_m2'],strict=True)]
 return [dict(pair=i,signed_sum=value) for i,value in enumerate(pairs) if not math.isfinite(value) or value!=0],pairs
bare=json.loads(BARE.read_text());produced=json.loads(PRODUCER.read_text())['cold_snow']['clocks'];arms={}
for arm,rows in bare['rows_by_producer_profile_arm'].items():
 bad=[];records=[];pairs_count=0
 for row in rows:
  ground=produced[row['clock']]['cold']['ground'];fail,pairs=signed_check(ground);bad.extend([{'clock':row['clock'],**b} for b in fail]);pairs_count+=len(pairs)
  clock_duration=0.;half_records=[]
  for index,trace in enumerate(row['accepted_step_trace']):
   clock_duration+=trace['duration_s']
   for which in ('first','second'):
    fail,residual,tolerance,scales=half_check(trace,which);bad.extend([{'clock':row['clock'],'step':index,'half':which,**b} for b in fail])
    half_records.append({'step':index,'half':which,'reconstructed_residual_j_m2':residual,'reconstructed_tolerance_j_m2':tolerance,'uncancelled_rate_magnitude_w_m2':scales})
  post=ground['post_state'];expected=[post['litter']['enthalpy_j_m2']]+[layer['enthalpy_j_m2'] for layer in post['soil']]
  actual=[row['litter_enthalpy_j_m2']]+row['soil_enthalpy_j_m2'];deltas=[a-b for a,b in zip(actual,expected,strict=True)]
  if clock_duration!=1800:bad.append({'clock':row['clock'],'duration_s':clock_duration})
  if any(not math.isfinite(d) or abs(d)>1e-6 for d in deltas):bad.append({'clock':row['clock'],'post_owner_deltas':deltas})
  records.append({'clock':row['clock'],'duration_s':clock_duration,'signed_receiver_sums_j_m2':pairs,'post_owner_deltas_j_m2':deltas,'halves':half_records})
 arms[arm]={'breaches':bad,'signed_pairs_checked':pairs_count,'half_records_checked':sum(len(r['halves']) for r in records),'clocks':records}
# Alias-separating negative controls exercise every newly calculated predicate.
trace=bare['rows_by_producer_profile_arm']['10'][0]['accepted_step_trace'][0];mutations={}
for name,key in [('residual','first_half_owner_closure_residual_j_m2'),('scale','first_half_owner_closure_tolerance_j_m2')]:
 changed=copy.deepcopy(trace);changed[key][0]+=1.;mutations[name]=bool(half_check(changed,'first')[0])
changed=copy.deepcopy(trace);changed['fine_first_operands']['rain_mass_in_kg_m2_s']=1.;mutations['nonzero_branch']=bool(half_check(changed,'first')[0])
ground=copy.deepcopy(produced[0]['cold']['ground']);ground['internal_receiver_credits_j_m2'][0]+=1.;mutations['receiver_sign']=bool(signed_check(ground)[0])
report={'arms':arms,'mutations_rejected':mutations,'trace_timestamp_note':'Duration-fold chronology is authoritative here; historical start_s trace label is not used as a state seed or clock timestamp.','source_unchanged':all(sha(Path(p))==digest for p,digest in pre['files'].items())}
report['status']='PASS' if not any(a['breaches'] for a in arms.values()) and all(mutations.values()) and report['source_unchanged'] else 'FAIL'
(OUT/'result.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps({'status':report['status'],'arms':{a:{'breaches':len(r['breaches']),'half_records_checked':r['half_records_checked'],'signed_pairs_checked':r['signed_pairs_checked']} for a,r in arms.items()},'mutations_rejected':mutations}),flush=True)
raise SystemExit(report['status']!='PASS')
