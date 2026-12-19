#!/usr/bin/env python3
"""Join independent r13/r11/wet-bare records into strict 0..95 custody."""
import argparse, gzip, hashlib, json
from pathlib import Path
HERE=Path(__file__).resolve().parent; M,E,T=1e-9,1e-6,1e-6
P=HERE/'inputs/may-bare-prefix-canonical-euler-r13.json.gz'; C=HERE/'contact-event-r45-r11.raw.json'; Z=HERE/'contact-r11-parent-reconstruction.json'
def load(p):
 s=p.read_text(); return json.JSONDecoder().raw_decode(s[s.find('{'):])[0]
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def ok(c):
 for k,z in (('mass_residual_kg_m2',M),('energy_residual_j_m2',E)):
  if k in c and abs(c[k])>z: raise ValueError('closure '+k)
def residuals(x,out):
 if isinstance(x,dict):
  for k,v in x.items():
   if 'residual' in k and isinstance(v,(int,float)):out.append((k,abs(v)))
   else:residuals(v,out)
 elif isinstance(x,list):
  for v in x:residuals(v,out)
def main():
 q=argparse.ArgumentParser();q.add_argument('--arm',choices=('10','3'),required=True);q.add_argument('--tail',type=Path,required=True);q.add_argument('--output',type=Path,required=True);a=q.parse_args()
 p=json.load(gzip.open(P,'rt'));c=load(C);z=load(Z);w=load(a.tail)
 if w.get('status')!='DIAGNOSTIC_EXECUTED_52_THROUGH_95' or len(w.get('rows',[]))!=44:raise ValueError('tail status/cardinality')
 r0=p['rows_by_producer_profile_arm'][a.arm];r1=c['arms'][a.arm]['rows'];r2=w['rows']
 if [x['clock'] for x in r0]!=list(range(10)) or [x['ordinal'] for x in r1]!=list(range(10,52)) or [x['ordinal'] for x in r2]!=list(range(52,96)):raise ValueError('96 chronology')
 for x in r1:
  for k in ('closure','prefix_closure','remainder_closure','full_clock_closure'):
   if k in x:ok(x[k])
 for x in r2:ok(x['bare_closure'] if x['ordinal']==52 else x['closure'])
 # D52 is real cover-history custody: zero-duration contact melt plus finite
 # common-node melt. It feeds clock53 even though S52 ends absent; D53 is zero.
 d_contact=z[a.arm]['melt_kg_m2']; d_common=r2[0]['common_ledger']['melt']; d52=d_contact+d_common; d53=r2[1]['ledger']['drainage']
 if not d52>0 or d53!=0:raise ValueError('next-clock drainage history')
 timeline=[{'ordinal':x['clock'],'segment':'r13-prefix'} for x in r0]+[{'ordinal':x['ordinal'],'segment':'r11-contact'} for x in r1]+[{'ordinal':x['ordinal'],'segment':'wet-bare'} for x in r2]
 days=[]
 for label,rows in (('day0',r0+r1[:38]),('day1',r1[38:]+r2)):
  found=[]
  for row in rows:residuals(row,found)
  days.append({'day':label,'uncancelled_residual_count':len(found),'max_mass_residual_kg_m2':max((v for k,v in found if 'mass' in k),default=0.),'max_energy_residual_j_m2':max((v for k,v in found if 'energy' in k or 'receiver' in k),default=0.)})
 out={'schema':'openwepp.independent-full96-lineage','status':'PASS','arm_s':float(a.arm),'timeline':timeline,'history_a':{'D52_contact_zero_duration_melt_kg_m2':d_contact,'D52_common_finite_melt_kg_m2':d_common,'D52_kg_m2':d52,'D53_kg_m2':d53,'tail_witness':w['next_clock_witness'],'contact_boundary':c['arms'][a.arm]['first_boundary_ordinal']},'daily_uncancelled_closure':days,'two_day_uncancelled_closure':{'max_mass_residual_kg_m2':max(x['max_mass_residual_kg_m2'] for x in days),'max_energy_residual_j_m2':max(x['max_energy_residual_j_m2'] for x in days)},'segments':{'r13_prefix_sha256':sha(P),'r11_contact_sha256':sha(C),'contact_zero_sha256':sha(Z),'wet_bare_sha256':sha(a.tail)},'predicates':{'mass_kg_m2':M,'energy_j_m2':E,'time_s':T}}
 a.output.write_text(json.dumps(out,indent=2,sort_keys=True)+'\n');print(json.dumps({'status':'PASS','output':str(a.output),'sha256':sha(a.output)},sort_keys=True))
if __name__=='__main__':main()
