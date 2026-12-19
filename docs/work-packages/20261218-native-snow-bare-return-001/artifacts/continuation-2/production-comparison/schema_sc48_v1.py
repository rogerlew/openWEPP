"""Closed public shapes transcribed from canonical SC-NATIVEGROUND-001."""
import math
class SchemaFailure(ValueError):pass
def keys(x,s,label):
 if not isinstance(x,dict) or set(x)!=set(s.split()):raise SchemaFailure(label+' fields')
def seq(x,n,label):
 if not isinstance(x,list) or len(x)!=n:raise SchemaFailure(label+' cardinality')
def finite_tree(x,label):
 if isinstance(x,dict):
  for k,v in x.items():finite_tree(v,label+'/'+k)
 elif isinstance(x,list):
  for i,v in enumerate(x):finite_tree(v,label+'/'+str(i))
 elif isinstance(x,(int,float)) and not isinstance(x,bool) and not math.isfinite(x):raise SchemaFailure(label+' nonfinite')
LEDGER='liquid_in_kg_m2 liquid_out_kg_m2 ice_in_kg_m2 ice_out_kg_m2 rain_mass_in_kg_m2 drain_mass_out_kg_m2 liquid_energy_in_j_m2 liquid_energy_out_j_m2 ice_energy_in_j_m2 ice_energy_out_j_m2 rain_energy_in_j_m2 drain_energy_out_j_m2 vapor_energy_in_j_m2 vapor_energy_out_j_m2 litter_melt_kg_m2 litter_freeze_kg_m2 q_sw_j_m2 q_lw_j_m2 sensible_j_m2'
GROUND='pre_state post_state ledger top_litter_debit_j_m2 top_soil_credit_j_m2 internal_owner_debits_j_m2 internal_receiver_credits_j_m2 soil_melt_kg_m2 soil_freeze_kg_m2 snow_contact_out_j_m2'
def column(c,label):
 keys(c,'litter soil',label);keys(c['litter'],'total_water_kg_m2 capacity_state liquid_kg_m2 ice_kg_m2 enthalpy_j_m2 temperature_k',label+'/litter');seq(c['soil'],10,label+'/soil')
 for s in c['soil']:keys(s,'total_water_kg_m2 liquid_kg_m2 ice_kg_m2 enthalpy_j_m2 temperature_k',label+'/soil')
def ground(g,label,owner=False):
 keys(g,GROUND+(' energy_owner' if owner else ''),label);column(g['pre_state'],label+'/pre');column(g['post_state'],label+'/post');keys(g['ledger'],LEDGER,label+'/ledger')
 for k,n in [('internal_owner_debits_j_m2',9),('internal_receiver_credits_j_m2',9),('soil_melt_kg_m2',10),('soil_freeze_kg_m2',10)]:seq(g[k],n,label+'/'+k)
def validate(w):
 finite_tree(w,'root');v4='energy_accounting' in w or any(x['kind']=='common_node_v4' for x in w['cold_snow']['clocks'])
 if v4:keys(w,'schema version sink_id binding identity requests rain_receipts initial_state final_state authoritative diagnostics residuals plant_free cold_snow common_node_continuation energy_accounting','root')
 keys(w['cold_snow'],'control raw_basis_sha256 initial_snow final_snow initial_cover final_cover clocks snow_residuals combined_residuals','cold_snow');column(w['initial_state'],'initial');column(w['final_state'],'final');seq(w['requests'],24,'requests');seq(w['rain_receipts'],24,'rain_receipts');seq(w['cold_snow']['clocks'],48,'clocks')
 keys(w['diagnostics'],'hourly vapor_energy_in_j_m2 vapor_energy_out_j_m2 wb14_partitions gross_melt_kg_m2 gross_freeze_kg_m2','diagnostics');seq(w['diagnostics']['hourly'],24,'hourly');seq(w['diagnostics']['wb14_partitions'],24,'partitions')
 for h in w['diagnostics']['hourly']:
  keys(h,GROUND+' hour_ordinal interval_id receipt_id edges transport_soil_melt_kg_m2 transport_soil_freeze_kg_m2'+(' energy_scope' if v4 else ''),'hour');keys(h['ledger'],LEDGER,'hour ledger');column(h['pre_state'],'hour pre');column(h['post_state'],'hour post')
 for p in w['diagnostics']['wb14_partitions']:keys(p,'hour_ordinal ingress_kg_m2 infiltration_kg_m2 retention_kg_m2 runoff_kg_m2 ingress_j_m2 infiltration_j_m2 retention_j_m2 runoff_j_m2','partition')
 for x in w['cold_snow']['clocks']:
  k=x['kind'];field={'cold_v2':'cold','phase_v3':'phase','common_node_v4':'common_node'}.get(k)
  if field is None:raise SchemaFailure('clock variant')
  keys(x,'kind '+field,'clock');r=x[field]
  if k=='common_node_v4':
   keys(r,'identity thermal_interval_id request_interval_id cover_proposal_id pre_cover post_cover pre contact_snow contact_projection event event_ground common_ground prefix_ground prefix_snow prefix_elapsed_s common_elapsed_s remainder_elapsed_s post integrals litter_drainage ground bare_remainder endpoint_receipt basis radiation','common')
   ground(r['ground'],'common whole',True);ground(r['common_ground'],'joint ground',True);ground(r['prefix_ground'],'prefix');column(r['event_ground'],'event column')
   if r['bare_remainder'] is not None:keys(r['bare_remainder'],'elapsed_s ground','bare');ground(r['bare_remainder']['ground'],'bare ground')
   for a in ('event','post'):keys(r[a],'snow_ice_kg_m2 litter_total_kg_m2 litter_liquid_kg_m2 litter_ice_kg_m2 enthalpy_j_m2 temperature_k','joint state')
   keys(r['contact_projection'],'litter_freeze_kg_m2 litter_to_snow_heat_j_m2 meltwater_enthalpy_to_litter_j_m2 snow_to_litter_melt_kg_m2','projection')
   keys(r['integrals'],'snow_ice_vapor_in_kg_m2 snow_ice_vapor_out_kg_m2 litter_liquid_vapor_in_kg_m2 litter_liquid_vapor_out_kg_m2 litter_ice_vapor_in_kg_m2 litter_ice_vapor_out_kg_m2 melt_kg_m2 freeze_kg_m2 drainage_kg_m2 drainage_enthalpy_j_m2 snow_sw_j_m2 snow_lw_j_m2 litter_sw_j_m2 litter_lw_j_m2 sensible_j_m2 snow_sensible_j_m2 litter_sensible_j_m2 soil_top_debit_j_m2 soil_top_credit_j_m2 ice_vapor_in_j_m2 ice_vapor_out_j_m2 liquid_vapor_in_j_m2 liquid_vapor_out_j_m2 litter_ice_vapor_in_j_m2 litter_ice_vapor_out_j_m2','joint integrals')
  else:
   if k=='cold_v2':keys(r,'cover_proposal_id endpoint_receipt ground identity post_cover post_snow pre_cover pre_snow radiation request_interval_id snow thermal_interval_id','cold clock')
   else:keys(r,'age_history cover_proposal_id endpoint_receipt ground identity integrals litter_drainage onset_snow phase_onset_elapsed_s post_cover post_snow pre_cover pre_snow prefix_elapsed_s radiation remainder_elapsed_s request_interval_id thermal_interval_id','phase clock')
   ground(r['ground'],'ordinary ground')
