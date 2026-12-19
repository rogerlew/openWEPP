"""Additional actual-input mutations; all pass through the same full validator."""
from aliases_sc48_v1 import LEDGER_MAP,ZEROS,AGGREGATES,FACE_MAP
ROOT={'liquid_in_kg_m2':'vapor_liquid_mass_in_kg_m2','liquid_out_kg_m2':'vapor_liquid_mass_out_kg_m2','ice_in_kg_m2':'vapor_ice_mass_in_kg_m2','ice_out_kg_m2':'vapor_ice_mass_out_kg_m2','rain_mass_in_kg_m2':'rain_mass_in_kg_m2','drain_mass_out_kg_m2':'floor_drain_mass_out_kg_m2','liquid_energy_in_j_m2':'liquid_energy_in_j_m2','liquid_energy_out_j_m2':'liquid_energy_out_j_m2','ice_energy_in_j_m2':'ice_energy_in_j_m2','ice_energy_out_j_m2':'ice_energy_out_j_m2','rain_energy_in_j_m2':'rain_energy_in_j_m2','drain_energy_out_j_m2':'floor_drain_energy_out_j_m2','q_sw_j_m2':'q_sw_j_m2','q_lw_j_m2':'q_lw_j_m2','sensible_j_m2':'sensible_j_m2'}
def additions(days,d,k,base,energy):
 out=[]
 def m(path,op='add',value=1.):return dict(path=path,operation=op,value=value)
 def add(name,changes):out.append(dict(name=name,changes=changes))
 def masked_ledger(key,delta=1.):
  changes=[m(base+['common_ground','ledger',key],value=delta),m(base+['ground','ledger',key],value=delta),m([d,'diagnostics','hourly',k//2,'ledger',key],value=delta)]
  if key in ROOT:changes.append(m([d,'authoritative',ROOT[key]],value=delta))
  if key.startswith('vapor_energy_'):changes.append(m([d,'diagnostics',key],value=delta))
  if key in ('litter_melt_kg_m2','litter_freeze_kg_m2'):changes.append(m([d,'diagnostics','gross_'+('melt' if key=='litter_melt_kg_m2' else 'freeze')+'_kg_m2'],value=delta))
  return changes
 # Every ledger alias/zero is poisoned with its redundant descendants together.
 for key in list(LEDGER_MAP)+list(ZEROS)+['vapor_energy_'+d+'_j_m2' for d in AGGREGATES]:
  changes=masked_ledger(key)
  if key in ('liquid_energy_in_j_m2','ice_energy_in_j_m2'):changes+=masked_ledger('vapor_energy_in_j_m2')
  if key in ('liquid_energy_out_j_m2','ice_energy_out_j_m2'):changes+=masked_ledger('vapor_energy_out_j_m2')
  add('masked common literal '+key,changes)
 for key in FACE_MAP:
  partner='top_soil_credit_j_m2' if key=='top_litter_debit_j_m2' else 'top_litter_debit_j_m2'
  changes=[]
  for name,sign in [(key,1.),(partner,-1.)]:
   changes += [m(base+['common_ground',name],value=sign),m(base+['ground',name],value=sign),m([d,'diagnostics','hourly',k//2,name],value=sign)]
  add('masked common paired face '+key,changes)
 add('masked common contact',[m(base+['common_ground','snow_contact_out_j_m2']),m(base+['ground','snow_contact_out_j_m2']),m([d,'diagnostics','hourly',k//2,'snow_contact_out_j_m2'])])
 for key in ('snow_sensible_j_m2','litter_sensible_j_m2'):
  add('missing receiver '+key,[m(base+['integrals',key],'delete',None)])
  add('nonfinite receiver '+key,[m(base+['integrals',key],'set','not-a-number')])
 add('conflicting sensible aggregate',[m(base+['integrals','sensible_j_m2'])])
 # Total unchanged, corresponding literal copies changed, serialized scales stale.
 # Large opposite values make abs(components) exceed abs(total) without ambiguity.
 delta=1e6
 add('opposing sensible receivers stale uncancelled scales',[m(base+['integrals','snow_sensible_j_m2'],value=delta),m(base+['integrals','litter_sensible_j_m2'],value=-delta)]+masked_ledger('sensible_j_m2',delta))
 return out
