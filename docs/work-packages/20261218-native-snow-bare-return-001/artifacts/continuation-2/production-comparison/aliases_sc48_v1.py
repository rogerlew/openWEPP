"""Revision48 literal common aliases. No production implementation dependency."""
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
 for key,value in expected.items():
  req(isinstance(ledger[key],(int,float)) and not isinstance(ledger[key],bool) and math.isfinite(ledger[key]),'common literal numeric '+key);exact(ledger[key],value,'common literal alias ledger/'+key)
 for key,source in FACE_MAP.items():exact(ground[key],g[source],'common literal alias '+key)
 exact(ground['snow_contact_out_j_m2'],0.,'common required zero contact')
 # Internal faces/soil phase are independent primary receipts, not aliases.
 return expected
