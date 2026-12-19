from pathlib import Path
P=Path(__file__).resolve().parent

def save(name,text):
 with (P/name).open('x') as f:f.write(text)

save('aliases_sc48_v1.py','''"""Revision48 literal common aliases. No production implementation dependency."""
import math
# Every common-ground ledger key has precisely one mapping or required zero.
LEDGER_MAP={
 'liquid_in_kg_m2':('litter_liquid_vapor_in_kg_m2',1),
 'liquid_out_kg_m2':('litter_liquid_vapor_out_kg_m2',1),
 'ice_in_kg_m2':('litter_ice_vapor_in_kg_m2',1),
 'ice_out_kg_m2':('litter_ice_vapor_out_kg_m2',1),
 'liquid_energy_in_j_m2':('liquid_vapor_in_j_m2',1),
 'liquid_energy_out_j_m2':('liquid_vapor_out_j_m2',1),
 'ice_energy_in_j_m2':('litter_ice_vapor_in_j_m2',1),
 'ice_energy_out_j_m2':('litter_ice_vapor_out_j_m2',1),
 'litter_freeze_kg_m2':('freeze_kg_m2',1),
 'q_sw_j_m2':('litter_sw_j_m2',1),
 'q_lw_j_m2':('litter_lw_j_m2',1),
 'sensible_j_m2':('litter_sensible_j_m2',-1)}
ZEROS=('rain_mass_in_kg_m2','drain_mass_out_kg_m2','rain_energy_in_j_m2','drain_energy_out_j_m2','litter_melt_kg_m2')
AGGREGATES={d:('liquid_vapor_'+d+'_j_m2','litter_ice_vapor_'+d+'_j_m2') for d in ('in','out')}
FACE_MAP={'top_litter_debit_j_m2':'soil_top_debit_j_m2','top_soil_credit_j_m2':'soil_top_credit_j_m2'}
def expected_ledger(g):
 out={k:sign*g[name] for k,(name,sign) in LEDGER_MAP.items()}
 out.update({k:0. for k in ZEROS})
 out.update({'vapor_energy_'+d+'_j_m2':g[a]+g[b] for d,(a,b) in AGGREGATES.items()})
 return out

def validate(r,req,exact,close):
 g=r['integrals'];ground=r['common_ground'];ledger=ground['ledger']
 for key,value in g.items():
  req(isinstance(value,(int,float)) and not isinstance(value,bool) and math.isfinite(value),'common integral finite '+key)
  if 'vapor_' in key or key in ('melt_kg_m2','freeze_kg_m2','drainage_kg_m2','drainage_enthalpy_j_m2'):req(value>=0,'common directional nonnegative '+key)
 components=[g['sensible_j_m2'],g['snow_sensible_j_m2'],g['litter_sensible_j_m2']]
 close(components[0],components[1]+components[2],1e-6+1e-8*math.fsum(abs(x) for x in components),'common sensible receiver sum')
 expected=expected_ledger(g);req(set(ledger)==set(expected),'common alias complete ledger')
 for key,value in expected.items():exact(ledger[key],value,'common literal alias ledger/'+key)
 for key,source in FACE_MAP.items():exact(ground[key],g[source],'common literal alias '+key)
 exact(ground['snow_contact_out_j_m2'],0.,'common required zero contact')
 # Internal faces/soil phase are independent primary receipts, not aliases.
 return expected
''')
s=(P/'schema_sc47_v2.py').read_text().replace('sensible_j_m2 soil_top_debit_j_m2','sensible_j_m2 snow_sensible_j_m2 litter_sensible_j_m2 soil_top_debit_j_m2')
save('schema_sc48_v1.py',s)
s=(P/'audit_sc47_v2.py').read_text().replace('from schema_sc47_v2','from schema_sc48_v1').replace('HERE=pathlib','from aliases_sc48_v1 import validate as common_aliases\nHERE=pathlib')
s=s.replace('def bal(starts,ends,terms,label):','def bal(starts,ends,terms,label,scale_terms=None):').replace("math.fsum(abs(v) for v in atoms)","math.fsum(abs(v) for v in list(ends)+list(starts)+(list(terms) if scale_terms is None else list(scale_terms)))")
s=s.replace('def leaf(self,o,a,b,terms,label):','def leaf(self,o,a,b,terms,label,scale_terms=None):').replace('proof=bal([a],[b],terms,label);','scale_terms=list(terms) if scale_terms is None else list(scale_terms);proof=bal([a],[b],terms,label,scale_terms);').replace('terms=terms,label=label,proof=proof','terms=terms,scale_terms=scale_terms,label=label,proof=proof')
s=s.replace('aa=[];bb=[];terms=[]','aa=[];bb=[];terms=[];scale_terms=[]').replace("terms.extend(v for x in seq for v in x['terms'])","terms.extend(v for x in seq for v in x['terms']);scale_terms.extend(v for x in seq for v in x['scale_terms'])").replace("out[o]=bal(aa,bb,terms,label+'/'+o)","out[o]=bal(aa,bb,terms,label+'/'+o,scale_terms)").replace("label+'/system');return out","label+'/system',[v for x in leaves for v in x['scale_terms']]);return out")
s=s.replace("req('energy_scope' not in r,label+' forbidden common scope');","common_aliases(r,req,exact,close);req('energy_scope' not in r,label+' forbidden common scope');")
s=s.replace("terms,label+'/joint');self.soils", "terms,label+'/joint',terms[:4]+[-g['snow_sensible_j_m2'],-g['litter_sensible_j_m2']]+terms[5:]);self.soils")
save('audit_sc48_v1.py',s)
s=(P/'compare_sc47_v1.py').read_text()
s=s.replace("for key in ('snow_sw','snow_lw','litter_sw','litter_lw'):maps[key+'_j_m2']=('joint.H',key,1)","for key in ('snow_sw','snow_lw','litter_sw','litter_lw'):maps[key+'_j_m2']=('joint.H',key,1)\n   maps['snow_sensible_j_m2']=('joint.H','covered_sensible',1);maps['litter_sensible_j_m2']=('joint.H','bare_sensible',1)")
save('compare_sc48_v1.py',s)
s=(P/'run_sc47_v3.py').read_text().replace('import audit_sc47_v2 as audit','import audit_sc48_v1 as audit').replace('import compare_sc47_v1 as trajectory','import compare_sc48_v1 as trajectory')
s=s.replace("('run_sc47_v3.py','audit_sc47_v2.py','material_sc47_v1.py','schema_sc47_v2.py','compare_sc47_v1.py','sc47-protocol-v2.md','sc47-protocol-v1.md')","('run_sc48_v1.py','audit_sc48_v1.py','aliases_sc48_v1.py','material_sc47_v1.py','schema_sc48_v1.py','compare_sc48_v1.py','poisons_sc48_v1.py','sc48-protocol-v1.md','sc47-protocol-v2.md','sc47-protocol-v1.md')")
s=s.replace("write(a.out/'poison-protocol.json',cases);results=[]","from poisons_sc48_v1 import additions\n cases.extend(additions(days,d,k,base,energy));write(a.out/'poison-protocol.json',cases);results=[]")
s=s.replace("'protocol':'SC47 raw", "'protocol':'SC48 raw")
save('run_sc48_v1.py',s)
