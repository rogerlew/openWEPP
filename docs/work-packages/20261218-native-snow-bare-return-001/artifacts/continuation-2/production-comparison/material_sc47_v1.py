"""Independent material footer reconstruction from literal raw publication terms."""
import math
M=1e-9
class MaterialFailure(ValueError):pass
def check(a,b,scale,label):
 if not math.isfinite(a) or not math.isfinite(b) or abs(a-b)>M+1e-8*scale:raise MaterialFailure(label+f': {a-b}')
def total(s,k):return math.fsum([s['litter'][k]]+[v[k] for v in s['soil']])
def reconstruct(w):
 hourly=w['diagnostics']['hourly'];clocks=w['cold_snow']['clocks'];incoming=[];snowterms=[]
 for wr in clocks:
  kind=wr['kind'];r=wr['cold'] if kind=='cold_v2' else wr['phase'] if kind=='phase_v3' else wr['common_node'];ep=r['endpoint_receipt'];snowterms.append(0. if ep is None else -ep['mass_kg_m2'])
  if kind=='cold_v2':s=r['snow'];snowterms.extend([-s['frost_kg_m2'],s['sublimation_kg_m2']])
  elif kind=='phase_v3':s=r['integrals'];snowterms.extend([-s['frost_kg_m2'],s['sublimation_kg_m2'],s['melt_kg_m2']]);incoming.append(0. if r['litter_drainage'] is None else r['litter_drainage']['mass_kg_m2'])
  else:
   s=r['prefix_snow'];g=r['integrals'];m=r['contact_projection']['snow_to_litter_melt_kg_m2'];snowterms.extend([-s['frost_kg_m2'],s['sublimation_kg_m2'],m,-g['snow_ice_vapor_in_kg_m2'],g['snow_ice_vapor_out_kg_m2'],g['melt_kg_m2']]);incoming.extend([m,g['drainage_kg_m2']])
 axes={'mass':[],'liquid':[],'ice':[]};conversions=[]
 for h in hourly:
  l=h['ledger'];water=[-l['liquid_in_kg_m2'],l['liquid_out_kg_m2'],-l['rain_mass_in_kg_m2'],l['drain_mass_out_kg_m2']];ice=[-l['ice_in_kg_m2'],l['ice_out_kg_m2']];axes['mass'].extend(water+ice);axes['liquid'].extend(water);axes['ice'].extend(ice)
  melt=l['litter_melt_kg_m2']+math.fsum(h['soil_melt_kg_m2'])+math.fsum(h['transport_soil_melt_kg_m2']);freeze=l['litter_freeze_kg_m2']+math.fsum(h['soil_freeze_kg_m2'])+math.fsum(h['transport_soil_freeze_kg_m2']);conversions.append((melt,freeze))
  for e in h['edges']:
   if e['kind']=='external_ingress':values=[-e['receiver_credit_mass_kg_m2']]
   elif e['kind']=='external_egress':values=[e['donor_debit_mass_kg_m2']]
   else:values=[e['donor_debit_mass_kg_m2'],-e['receiver_credit_mass_kg_m2']]
   axes['mass'].extend(values);axes['liquid'].extend(values)
 dm=math.fsum(incoming);melt=math.fsum(x for x,_ in conversions);freeze=math.fsum(y for _,y in conversions);ground={}
 for axis,field in [('mass','total_water_kg_m2'),('liquid','liquid_kg_m2'),('ice','ice_kg_m2')]:
  pre=total(w['initial_state'],field);post=total(w['final_state'],field);values=axes[axis]+([-dm] if axis!='ice' else [])+([-melt,freeze] if axis=='liquid' else [melt,-freeze] if axis=='ice' else []);res=math.fsum([post,-pre]+values);scale=abs(pre)+abs(post)+math.fsum(abs(v) for v in values);check(res,0.,scale,'ground '+axis);ground[axis+'_kg_m2']=res;ground[axis+'_scale_kg_m2']=scale
 cold=w['cold_snow'];pre=0. if cold['initial_snow'] is None else cold['initial_snow']['mass_kg_m2'];post=0. if cold['final_snow'] is None else cold['final_snow']['mass_kg_m2'];r=math.fsum([post,-pre]+snowterms);scale=abs(pre)+abs(post)+math.fsum(abs(v) for v in snowterms);check(r,0,scale,'snow');snow=dict(mass_kg_m2=r,liquid_kg_m2=0.,ice_kg_m2=r,mass_scale_kg_m2=scale,liquid_scale_kg_m2=0.,ice_scale_kg_m2=scale);combined={k:ground[k]+snow[k] for k in ground}
 for name,actual,expected in [('ground',w['residuals'],ground),('snow',cold['snow_residuals'],snow),('combined',cold['combined_residuals'],combined)]:
  for k,v in expected.items():
   scale=v if 'scale' in k else expected[k.replace('_kg_m2','_scale_kg_m2')];check(actual[k],v,scale,name+'/'+k)
 return dict(ground=ground,snow=snow,combined=combined,original_axes=axes,snow_original_terms=snowterms,incoming_snow_material=incoming)
