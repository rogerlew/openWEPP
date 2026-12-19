#!/usr/bin/env python3
"""Preserved pre-fix R11 extractor (diagnostic only; superseded by v3)."""
import argparse, gzip, hashlib, json
from pathlib import Path
HERE=Path(__file__).resolve().parent; RAW=HERE/'contact-event-r45-r11.raw.json'; PREFIX=HERE/'inputs/may-bare-prefix-canonical-euler-r13.json.gz'
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
 q=argparse.ArgumentParser();q.add_argument('--arm',choices=('10','3'),required=True);q.add_argument('--output',type=Path,required=True);a=q.parse_args()
 x=json.load(open(RAW));p=json.load(gzip.open(PREFIX,'rt'));rows=x['arms'][a.arm]['rows']
 if x['status']!='REFERENCE_FAILURE' or len(rows)!=42 or [r['ordinal'] for r in rows]!=list(range(10,52)):raise ValueError('r11 expected ContactCandidate subset')
 pre0=x['arms'][a.arm]['attempt_prestate']; carry={'snow_m':pre0['absolute_snow_mass_kg_m2'],'snow_h':pre0['snow_enthalpy_j_m2'],'litter_h':p['arm_terminal'][a.arm]['litter_enthalpy_j_m2'],'soil_h':p['arm_terminal'][a.arm]['soil_enthalpy_j_m2']};out=[]
 for r in rows:
  post=r['full_clock_closure']['post_state'];op=r['full_clock_closure']['operands'];f=post[22:32]
  gross={**op,'litter_lw_j_m2':post[18],'litter_sensible_j_m2':post[20],'litter_sw_j_m2':post[34],**{f'soil_face_{i}_j_m2':f[i] for i in range(10)}}
  residual={'snow_mass_kg_m2':post[0]-carry['snow_m']-op['endpoint_mass_kg_m2']-post[13]+post[14],'snow_energy_j_m2':post[1]-carry['snow_h']-op['endpoint_enthalpy_j_m2']-post[15]+post[16]-post[33]-post[17]-post[19]-post[21],'litter_energy_j_m2':post[2]-carry['litter_h']-post[18]-post[34]-post[20]+post[21]+f[0],'soil_energy_j_m2':[post[3+i]-carry['soil_h'][i]-f[i]+(f[i+1] if i<9 else 0.) for i in range(10)]}
  out.append({'ordinal':r['ordinal'],'outcome':r['outcome'],'pre':carry.copy(),'post':{'snow_m':post[0],'snow_h':post[1],'litter_h':post[2],'soil_h':post[3:13]},'gross_transfers':gross,'reconstructed_residuals':residual})
  carry={'snow_m':post[0],'snow_h':post[1],'litter_h':post[2],'soil_h':post[3:13]}
 result={'schema':'openwepp.r11-owner-operand-extract','arm_s':float(a.arm),'raw_sha256':sha(RAW),'status':'PASS','rows':out,'source_vector_slots':{'13':'frost mass','14':'sublimation mass','15':'frost vapor energy','16':'sublimation vapor energy','17':'snow LW','18':'litter LW','19':'snow sensible','20':'litter sensible','21':'contact to snow','22..31':'soil faces','33':'snow SW','34':'litter SW'}}
 a.output.write_text(json.dumps(result,indent=2,sort_keys=True)+'\n');print(json.dumps({'status':'PASS','output':str(a.output)},sort_keys=True))
if __name__=='__main__':main()
