#!/usr/bin/env python3
import json, re, sys
p=json.load(open(sys.argv[1]))
def records(s):
    out=[]; pos=0
    while True:
        i=s.find('DirectSnowTerminalEventResult {',pos)
        if i<0: return out
        depth=0; j=i
        while j<len(s):
            if s[j]=='{': depth+=1
            elif s[j]=='}':
                depth-=1
                if depth==0: break
            j+=1
        out.append(s[i:j+1]); pos=j+1
def val(s,k):
    m=re.search(r'\b'+re.escape(k)+r': (-?[0-9.eE+-]+)',s)
    assert m,k
    return float(m.group(1))
def chk(name,x,t):
    assert abs(x)<=t,(name,x,t); return x
def check_event(r):
    a={k:val(r,k) for k in ['start_ice_kg_m2','start_liquid_kg_m2','end_ice_kg_m2','terminal_liquid_kg_m2','refrozen_kg_m2','deposition_kg_m2','sublimation_kg_m2','melt_kg_m2','complete_energy_j_m2','cold_energy_change_j_m2','terminal_unallocated_energy_j_m2','shortwave_energy_j_m2','longwave_energy_j_m2','sensible_energy_j_m2','latent_energy_j_m2','advected_energy_j_m2','evaluated_seconds','unevaluated_seconds','requested_seconds']}
    return {'solid':chk('solid',a['start_ice_kg_m2']+a['refrozen_kg_m2']+a['deposition_kg_m2']-a['sublimation_kg_m2']-a['melt_kg_m2']-a['end_ice_kg_m2'],1e-12),'liquid':chk('liquid',a['start_liquid_kg_m2']+a['melt_kg_m2']-a['refrozen_kg_m2']-a['terminal_liquid_kg_m2'],1e-12),'energy':chk('energy',a['complete_energy_j_m2']-a['cold_energy_change_j_m2']-333600*a['melt_kg_m2']+333600*a['refrozen_kg_m2']-a['terminal_unallocated_energy_j_m2'],1e-6),'components':chk('components',a['complete_energy_j_m2']-sum(a[k] for k in ['shortwave_energy_j_m2','longwave_energy_j_m2','sensible_energy_j_m2','latent_energy_j_m2','advected_energy_j_m2']),1e-6),'time':chk('time',a['evaluated_seconds']+a['unevaluated_seconds']-a['requested_seconds'],1e-9)}
e=records(p['event']); c=records(p['control']); assert len(e)>=1 and len(c)>=24,(len(e),len(c))
res={'event':check_event(e[0]),'control':[check_event(r) for r in c[-24:]]}
assert p['accepted']==76765 and p['rejected']==33
print(json.dumps({'status':'PASS','intervals':24,'residuals':res},sort_keys=True))
