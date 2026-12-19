"""Independent SC47 raw publication audit. No production reducer imports."""
import argparse,copy,hashlib,json,math,pathlib,sys
from material_sc47_v1 import reconstruct as material_reconstruct, MaterialFailure
from schema_sc48_v1 import validate as schema_validate, SchemaFailure
from aliases_sc48_v1 import validate as common_aliases
HERE=pathlib.Path(__file__).resolve().parent
E,M,T=1e-6,1e-9,1e-6
class Failure(ValueError):pass
def req(ok,label):
 if not ok:raise Failure(label)
def close(a,b,t,label):
 req(all(isinstance(v,(int,float)) and not isinstance(v,bool) and math.isfinite(v) for v in (a,b)),label+' finite');req(abs(a-b)<=t,f'{label}: delta={a-b:.17g} limit={t}')
def exact(a,b,label):req(a==b,label+' exact custody')
def keys(x,w,label):req(isinstance(x,dict) and set(x)==set(w.split()),label+' closed schema')
def bal(starts,ends,terms,label,scale_terms=None):
 atoms=list(ends)+[-v for v in starts]+list(terms);r=math.fsum(atoms);close(r,0,E,label);return {'residual_j_m2':r,'scale_j_m2':math.fsum(abs(v) for v in list(ends)+list(starts)+(list(terms) if scale_terms is None else list(scale_terms)))}
def assertion(a,b,label):
 keys(a,'residual_j_m2 scale_j_m2',label);req(a['scale_j_m2']>=0,label+' scale');close(a['residual_j_m2'],0,E,label+' closure')
 for k in b:close(a[k],b[k],E,label+'/'+k)
def payload(w):return w[{'cold_v2':'cold','phase_v3':'phase','common_node_v4':'common_node'}[w['kind']]]
def hs(s):return 0. if s is None else s['enthalpy_j_m2']
def H(c):req(len(c['soil'])==10,'ten soils');return [c['litter']['enthalpy_j_m2']]+[x['enthalpy_j_m2'] for x in c['soil']]
def join(a,b,label):
 req(len(a['soil'])==len(b['soil'])==10,label+' ten soils')
 for x,y in [(a['litter'],b['litter'])]+list(zip(a['soil'],b['soil'],strict=True)):
  for k in ('enthalpy_j_m2','total_water_kg_m2','liquid_kg_m2','ice_kg_m2','temperature_k'):close(x[k],y[k],E if k=='enthalpy_j_m2' else M,label+'/'+k)
def material_schema(x,label):
 keys(x,'mass_kg_m2 liquid_kg_m2 ice_kg_m2 mass_scale_kg_m2 liquid_scale_kg_m2 ice_scale_kg_m2',label)
 for k,v in x.items():
  req(isinstance(v,(float,int)) and math.isfinite(v),label+' finite')
  if 'scale' in k:req(v>=0,label+' scale')
  else:close(v,0,M+1e-8*x[k.replace('_kg_m2','_scale_kg_m2')],label+'/'+k)
class Audit:
 def __init__(self):self.leaves=[];self.epoch={o:0 for o in ['snow','litter','joint_surface']+[f'soil{i}' for i in range(10)]};self.transfers=[];self.hours=[]
 def leaf(self,o,a,b,terms,label,scale_terms=None):
  scale_terms=list(terms) if scale_terms is None else list(scale_terms);proof=bal([a],[b],terms,label,scale_terms);self.leaves.append(dict(owner=o,epoch=self.epoch[o],pre=a,post=b,terms=terms,scale_terms=scale_terms,label=label,proof=proof))
 def fold(self,leaves,start,end,label):
  out={}
  for o in self.epoch:
   ls=[x for x in leaves if x['owner']==o];aa=[];bb=[];terms=[];scale_terms=[]
   if not ls:out[o]=None;continue
   for e in sorted(set(x['epoch'] for x in ls)):
    seq=[x for x in ls if x['epoch']==e];aa.append(seq[0]['pre']);bb.append(seq[-1]['post'])
    for x,y in zip(seq,seq[1:]):close(x['post'],y['pre'],E,label+'/'+o+' join')
    terms.extend(v for x in seq for v in x['terms']);scale_terms.extend(v for x in seq for v in x['scale_terms'])
   out[o]=bal(aa,bb,terms,label+'/'+o,scale_terms)
  out['soil']=[out.pop(f'soil{i}') for i in range(10)];req(all(x is not None for x in out['soil']),label+' active soils');out['system']=bal(start,end,[v for x in leaves for v in x['terms']],label+'/system',[v for x in leaves for v in x['scale_terms']]);return out
 def advertised(self,a,b,label):
  keys(a,'snow litter joint_surface soil system',label);req(len(a['soil'])==10,label+' ten balances')
  for k in ('snow','litter','joint_surface','system'):
   if b[k] is None:exact(a[k],None,label+'/'+k+' inactive')
   else:req(a[k] is not None,label+'/'+k+' active');assertion(a[k],b[k],label+'/'+k)
  for i in range(10):assertion(a['soil'][i],b['soil'][i],label+f'/soil{i}')
 def soils(self,g,label):
  H(g['pre_state']);H(g['post_state']);req(len(g['internal_owner_debits_j_m2'])==len(g['internal_receiver_credits_j_m2'])==9,label+' nine faces');close(g['top_litter_debit_j_m2']+g['top_soil_credit_j_m2'],0,E,label+' top pair')
  for i in range(9):close(g['internal_owner_debits_j_m2'][i]+g['internal_receiver_credits_j_m2'][i],0,E,label+' face pair')
  for i in range(10):self.leaf(f'soil{i}',g['pre_state']['soil'][i]['enthalpy_j_m2'],g['post_state']['soil'][i]['enthalpy_j_m2'],[g['top_soil_credit_j_m2'] if i==0 else g['internal_receiver_credits_j_m2'][i-1],g['internal_owner_debits_j_m2'][i] if i<9 else 0.],label+f'/soil{i}')
 def ground(self,g,dh,label):
  req('energy_owner' not in g,label+' ordinary owner');l=g['ledger']
  for d in ('in','out'):close(l['vapor_energy_'+d+'_j_m2'],l['liquid_energy_'+d+'_j_m2']+l['ice_energy_'+d+'_j_m2'],E,label+' vapor aggregate')
  terms=[-l['q_sw_j_m2'],-l['q_lw_j_m2'],l['sensible_j_m2'],g['snow_contact_out_j_m2'],g['top_litter_debit_j_m2'],-l['liquid_energy_in_j_m2'],l['liquid_energy_out_j_m2'],-l['ice_energy_in_j_m2'],l['ice_energy_out_j_m2'],-l['rain_energy_in_j_m2'],l['drain_energy_out_j_m2'],-dh]
  a,b=g['pre_state']['litter'],g['post_state']['litter'];dm=dh/333600.
  common=-l['liquid_in_kg_m2']+l['liquid_out_kg_m2']-l['rain_mass_in_kg_m2']+l['drain_mass_out_kg_m2']-dm
  close(b['total_water_kg_m2']-a['total_water_kg_m2']+common-l['ice_in_kg_m2']+l['ice_out_kg_m2'],0,M,label+' litter M')
  close(b['liquid_kg_m2']-a['liquid_kg_m2']+common-l['litter_melt_kg_m2']+l['litter_freeze_kg_m2'],0,M,label+' litter W')
  close(b['ice_kg_m2']-a['ice_kg_m2']-l['ice_in_kg_m2']+l['ice_out_kg_m2']+l['litter_melt_kg_m2']-l['litter_freeze_kg_m2'],0,M,label+' litter I')
  for i,(a,b) in enumerate(zip(g['pre_state']['soil'],g['post_state']['soil'],strict=True)):
   close(b['total_water_kg_m2']-a['total_water_kg_m2'],0,M,label+' fixed soil M');close(b['liquid_kg_m2']-a['liquid_kg_m2']-g['soil_melt_kg_m2'][i]+g['soil_freeze_kg_m2'][i],0,M,label+' soil W');close(b['ice_kg_m2']-a['ice_kg_m2']+g['soil_melt_kg_m2'][i]-g['soil_freeze_kg_m2'][i],0,M,label+' soil I')
  self.leaf('litter',H(g['pre_state'])[0],H(g['post_state'])[0],terms,label+'/litter');self.soils(g,label)
 def snow(self,a,b,s,ep,phase,label):
  terms=([-s['frost_vapor_in_j_m2'],s['sublimation_vapor_out_j_m2'],-s['condensation_vapor_in_j_m2'],s['evaporation_vapor_out_j_m2'],-s['snow_sw_j_m2'],-s['snow_lw_j_m2'],-s['snow_sensible_j_m2'],-s['litter_to_snow_j_m2'],s['drainage_enthalpy_j_m2'],-ep] if phase else [-s['vapor_in_j_m2'],s['vapor_out_j_m2'],-s['sw_j_m2'],-s['lw_j_m2'],-s['sensible_in_j_m2'],-s['contact_in_j_m2'],-ep])
  if a is None and b is None:req(all(x==0 for x in terms),label+' absent exchange');return
  self.leaf('snow',hs(a),hs(b),terms,label)
 def clock(self,w):
  r=payload(w);ident=r['identity'];label='clock'+str(ident['ordinal']);offset=len(self.leaves);ep=r['endpoint_receipt'];epH=0. if ep is None else ep['enthalpy_j_m2'];kind=w['kind']
  if ep is not None:
   req(ep['mass_kg_m2']>=0,label+' endpoint mass');exact(ep['clock_ordinal'],ident['ordinal'],label+' endpoint id');exact(ep['end_epoch_s'],ident['exact_end_seconds'],label+' endpoint time')
   if ep['mass_kg_m2']==0:exact(epH,0.,label+' zero receipt')
  if kind!='common_node_v4':
   phase=kind=='phase_v3';req(kind in ('cold_v2','phase_v3'),label+' kind');s=r['integrals'] if phase else r['snow'];dh=0.
   if phase:
    dh=s['drainage_enthalpy_j_m2'];close(dh,333600.*s['drainage_kg_m2'],E,label+' phase Tf drainage');ld=r['litter_drainage'];close(0. if ld is None else ld['enthalpy_j_m2'],dh,E,label+' drainage H');close(0. if ld is None else ld['mass_kg_m2'],s['drainage_kg_m2'],M,label+' drainage mass');close(r['prefix_elapsed_s']+r['remainder_elapsed_s'],1800,T,label+' phase duration')
   close(s['litter_to_snow_j_m2'] if phase else s['contact_in_j_m2'],r['ground']['snow_contact_out_j_m2'],E,label+' contact pair');self.ground(r['ground'],dh,label);self.snow(r['pre_snow'],r['post_snow'],s,epH,phase,label+'/snow');a=[hs(r['pre_snow']),*H(r['ground']['pre_state'])];b=[hs(r['post_snow']),*H(r['ground']['post_state'])]
  else:
   common_aliases(r,req,exact,close);req('energy_scope' not in r,label+' forbidden common scope');exact(r['common_ground']['energy_owner'],'joint_surface',label+' joint owner');exact(r['ground']['energy_owner'],'composite_surface_epochs',label+' composite owner');exact(r['common_ground']['snow_contact_out_j_m2'],0.,label+' forbidden contact');close(r['prefix_elapsed_s']+r['common_elapsed_s']+r['remainder_elapsed_s'],1800,T,label+' durations');join(r['ground']['pre_state'],r['prefix_ground']['pre_state'],label+' initial join')
   close(r['prefix_snow']['contact_in_j_m2'],r['prefix_ground']['snow_contact_out_j_m2'],E,label+' prefix contact');self.ground(r['prefix_ground'],0.,label+'/prefix');self.snow(r['pre']['snow'],r['contact_snow'],r['prefix_snow'],0.,False,label+'/prefix/snow')
   p=r['contact_projection'];q=p['litter_to_snow_heat_j_m2'];d=p['meltwater_enthalpy_to_litter_j_m2'];m=p['snow_to_litter_melt_kg_m2'];close(d,333600.*m,E,label+' projection latent');sh=r['contact_snow']['enthalpy_j_m2'];lh=H(r['prefix_ground']['post_state'])[0];sh1=sh+q-d;lh1=lh-q+d
   self.leaf('snow',sh,sh1,[-q,d],label+'/projector/snow');self.leaf('litter',lh,lh1,[q,-d],label+'/projector/litter');event=r['event'];post=r['post']
   close(event['snow_ice_kg_m2'],r['contact_snow']['mass_kg_m2']-m,M,label+' projected snow mass');close(event['litter_total_kg_m2'],r['prefix_ground']['post_state']['litter']['total_water_kg_m2']+m,M,label+' projected litter mass');close(r['event_ground']['litter']['enthalpy_j_m2'],lh1,E,label+' projected litter H')
   for i in range(10):exact(r['event_ground']['soil'][i],r['prefix_ground']['post_state']['soil'][i],label+' unchanged projection soil')
   merge=bal([sh1,lh1],[event['enthalpy_j_m2']],[],label+'/merge');self.transfers.append(dict(identity=ident,kind='merge_surface',elapsed_s=r['prefix_elapsed_s'],balance=merge));self.epoch['snow']+=1;self.epoch['litter']+=1
   join(r['event_ground'],r['common_ground']['pre_state'],label+' joint pre');g=r['integrals'];terms=[-g['snow_sw_j_m2'],-g['snow_lw_j_m2'],-g['litter_sw_j_m2'],-g['litter_lw_j_m2'],-g['sensible_j_m2'],g['soil_top_debit_j_m2'],-g['ice_vapor_in_j_m2'],g['ice_vapor_out_j_m2'],-g['liquid_vapor_in_j_m2'],g['liquid_vapor_out_j_m2'],-g['litter_ice_vapor_in_j_m2'],g['litter_ice_vapor_out_j_m2']]
   self.leaf('joint_surface',event['enthalpy_j_m2'],post['enthalpy_j_m2'],terms,label+'/joint',terms[:4]+[-g['snow_sensible_j_m2'],-g['litter_sensible_j_m2']]+terms[5:]);self.soils(r['common_ground'],label+'/joint');close(g['soil_top_debit_j_m2'],r['common_ground']['top_litter_debit_j_m2'],E,label+' joint debit');close(g['soil_top_credit_j_m2'],r['common_ground']['top_soil_credit_j_m2'],E,label+' joint credit');exact(post['snow_ice_kg_m2'],0.,label+' exact S0');receiver=r['common_ground']['post_state']['litter'];retire=bal([post['enthalpy_j_m2']],[receiver['enthalpy_j_m2']],[],label+'/retire')
   for key,field in [('litter_total_kg_m2','total_water_kg_m2'),('litter_liquid_kg_m2','liquid_kg_m2'),('litter_ice_kg_m2','ice_kg_m2')]:exact(post[key],receiver[field],label+' retirement material')
   self.transfers.append(dict(identity=ident,kind='retire_joint',elapsed_s=r['prefix_elapsed_s']+r['common_elapsed_s'],balance=retire));self.epoch['joint_surface']+=1;self.leaf('litter',receiver['enthalpy_j_m2'],receiver['enthalpy_j_m2'],[],label+'/retirement/litter_birth');bare=r['bare_remainder']
   if bare is None:close(r['remainder_elapsed_s'],0,T,label+' no bare');join(r['common_ground']['post_state'],r['ground']['post_state'],label+' no bare join')
   else:close(bare['elapsed_s'],r['remainder_elapsed_s'],T,label+' bare duration');join(r['common_ground']['post_state'],bare['ground']['pre_state'],label+' retire bare join');join(bare['ground']['post_state'],r['ground']['post_state'],label+' bare final');self.ground(bare['ground'],0,label+'/bare')
   segments=[r['prefix_ground'],r['common_ground']]+([] if bare is None else [bare['ground']])
   for key in r['ground']['ledger']:close(r['ground']['ledger'][key],math.fsum(z['ledger'][key] for z in segments),M if key.endswith('kg_m2') else E,label+' whole ledger '+key)
   close(r['ground']['snow_contact_out_j_m2'],r['prefix_ground']['snow_contact_out_j_m2']+q,E,label+' whole contact prefix+projection')
   for key in ('top_litter_debit_j_m2','top_soil_credit_j_m2'):close(r['ground'][key],math.fsum(z[key] for z in segments),E,label+' whole face')
   for key in ('internal_owner_debits_j_m2','internal_receiver_credits_j_m2','soil_melt_kg_m2','soil_freeze_kg_m2'):
    for i,value in enumerate(r['ground'][key]):close(value,math.fsum(z[key][i] for z in segments),M if key.endswith('kg_m2') else E,label+' whole vector '+key)
   close(post['snow_ice_kg_m2']-event['snow_ice_kg_m2']-g['snow_ice_vapor_in_kg_m2']+g['snow_ice_vapor_out_kg_m2']+g['melt_kg_m2'],0,M,label+' joint snow material')
   close(post['litter_liquid_kg_m2']-event['litter_liquid_kg_m2']-g['litter_liquid_vapor_in_kg_m2']+g['litter_liquid_vapor_out_kg_m2']-g['melt_kg_m2']+g['freeze_kg_m2'],0,M,label+' joint liquid material')
   close(post['litter_ice_kg_m2']-event['litter_ice_kg_m2']-g['litter_ice_vapor_in_kg_m2']+g['litter_ice_vapor_out_kg_m2']-g['freeze_kg_m2'],0,M,label+' joint ice material')
   close(g['drainage_kg_m2'],g['melt_kg_m2'],M,label+' joint internal drainage');close(g['drainage_enthalpy_j_m2'],333600.*g['drainage_kg_m2'],E,label+' joint internal drainage H')
   if ep is not None and ep['mass_kg_m2']>0:self.leaf('snow',0.,epH,[-epH],label+'/endpoint')
   a=[hs(r['pre']['snow']),*H(r['ground']['pre_state'])];b=[epH,*H(r['ground']['post_state'])]
  return dict(identity=ident,balances=self.fold(self.leaves[offset:],a,b,label)),a,b
 def transport(self,hour,thermal,part,label):
  join(thermal,{'litter':hour['post_state']['litter'],'soil':thermal['soil']},label+' litter unchanged');terms=[[] for _ in range(10)];mass_terms=[[] for _ in range(10)];ingress=[]
  for edge in hour['edges']:
   kind=edge['kind'];m=edge['mass_kg_m2'];eh=edge['enthalpy_j_m2'];req(m>=0,label+' edge positive mass')
   if kind=='external_ingress':
    keys(edge,'kind receiver_layer donor_lineage mass_kg_m2 enthalpy_j_m2 donor_debit_mass_kg_m2 donor_debit_enthalpy_j_m2 receiver_credit_mass_kg_m2 receiver_credit_enthalpy_j_m2',label+' ingress');exact(edge['donor_debit_mass_kg_m2'],None,label+' ingress absent donor');exact(edge['donor_debit_enthalpy_j_m2'],None,label+' ingress absent donorH');i=edge['receiver_layer'];req(isinstance(i,int) and 0<=i<10,label+' receiver');close(edge['receiver_credit_mass_kg_m2'],m,M,label+' ingress mass');close(edge['receiver_credit_enthalpy_j_m2'],eh,E,label+' ingress H');terms[i].append(-edge['receiver_credit_enthalpy_j_m2']);mass_terms[i].append(-edge['receiver_credit_mass_kg_m2']);ingress.append((m,eh))
   elif kind=='external_egress':
    keys(edge,'kind donor_layer donor_lineage receiver_lineage sink mass_kg_m2 enthalpy_j_m2 donor_debit_mass_kg_m2 donor_debit_enthalpy_j_m2 receiver_credit_mass_kg_m2 receiver_credit_enthalpy_j_m2',label+' egress');exact(edge['receiver_credit_mass_kg_m2'],None,label+' egress absent receiver');exact(edge['receiver_credit_enthalpy_j_m2'],None,label+' egress absent receiverH');i=edge['donor_layer'];req(isinstance(i,int) and 0<=i<10,label+' donor');close(edge['donor_debit_mass_kg_m2'],m,M,label+' egress mass');close(edge['donor_debit_enthalpy_j_m2'],eh,E,label+' egress H');terms[i].append(edge['donor_debit_enthalpy_j_m2']);mass_terms[i].append(edge['donor_debit_mass_kg_m2'])
   elif kind=='internal':
    keys(edge,'kind donor_layer receiver_layer donor_lineage receiver_lineage source mass_kg_m2 enthalpy_j_m2 donor_debit_mass_kg_m2 receiver_credit_mass_kg_m2 donor_debit_enthalpy_j_m2 receiver_credit_enthalpy_j_m2',label+' internal');i,j=edge['donor_layer'],edge['receiver_layer'];req(all(isinstance(k,int) and 0<=k<10 for k in (i,j)) and i!=j,label+' internal owners')
    for side in ('donor_debit','receiver_credit'):close(edge[side+'_mass_kg_m2'],m,M,label+' internal mass');close(edge[side+'_enthalpy_j_m2'],eh,E,label+' internal H')
    terms[i].append(edge['donor_debit_enthalpy_j_m2']);mass_terms[i].append(edge['donor_debit_mass_kg_m2']);terms[j].append(-edge['receiver_credit_enthalpy_j_m2']);mass_terms[j].append(-edge['receiver_credit_mass_kg_m2'])
   else:raise Failure(label+' unknown edge')
  close(math.fsum(x[0] for x in ingress),part['ingress_kg_m2'],M,label+' partition ingress mass');close(math.fsum(x[1] for x in ingress),part['ingress_j_m2'],E,label+' partition ingress H')
  for unit,tol in [('kg_m2',M),('j_m2',E)]:close(part['ingress_'+unit],part['infiltration_'+unit]+part['retention_'+unit],tol,label+' partition sum')
  for i in range(10):
   a,b=thermal['soil'][i],hour['post_state']['soil'][i];mass=math.fsum(mass_terms[i]);melt=hour['transport_soil_melt_kg_m2'][i];freeze=hour['transport_soil_freeze_kg_m2'][i];close(b['total_water_kg_m2']-a['total_water_kg_m2']+mass,0,M,label+' transported M');close(b['liquid_kg_m2']-a['liquid_kg_m2']+mass-melt+freeze,0,M,label+' transported W');close(b['ice_kg_m2']-a['ice_kg_m2']+melt-freeze,0,M,label+' transported I')
   self.leaf(f'soil{i}',thermal['soil'][i]['enthalpy_j_m2'],hour['post_state']['soil'][i]['enthalpy_j_m2'],terms[i],label+f'/soil{i}')
 def day(self,wire):
  common=[w for w in wire['cold_snow']['clocks'] if w['kind']=='common_node_v4'];isv4=bool(common) or 'energy_accounting' in wire
  if isv4:
   energy=wire['energy_accounting'];keys(energy,'scope clocks ownership_transfers daily','energy_accounting');exact(energy['scope'],'snow_litter_soil_owner_epochs','accounting scope');req(len(energy['clocks'])==48,'48 energy clocks');req(len(energy['ownership_transfers'])==2*len(common),'two transfers per common');material_schema(wire['residuals'],'root material');material_schema(wire['cold_snow']['snow_residuals'],'snow material');material_schema(wire['cold_snow']['combined_residuals'],'combined material')
  clocks=wire['cold_snow']['clocks'];hourly=wire['diagnostics']['hourly'];parts=wire['diagnostics']['wb14_partitions'];req(len(clocks)==48 and len(hourly)==len(parts)==24,'day cardinalities');offset=len(self.leaves);transfer_offset=len(self.transfers);computed=[];hour_start=None;first=None;last=None;previous=wire['initial_state']
  for i,w in enumerate(clocks):
   r=payload(w);ident=r['identity'];keys(ident,'exact_end_seconds exact_start_seconds ordinal provider tile','clock identity');close(ident['exact_end_seconds']-ident['exact_start_seconds'],1800,0,'clock duration');exact(ident['ordinal']%48,i,'clock order');exact(ident['exact_start_seconds'],1800*ident['ordinal'],'clock absolute time');join(previous,r['ground']['pre_state'],'clock/hour carried state')
   if i%2==0:hour_offset=len(self.leaves)
   result,a,b=self.clock(w);computed.append(result)
   if first is None:first=a
   if i%2==0:hour_start=a
   if isv4:
    actual=energy['clocks'][i];keys(actual,'identity balances','energy clock');exact(actual['identity'],ident,'accounting clock id');self.advertised(actual['balances'],result['balances'],'clock assertion')
   previous=r['ground']['post_state'];last=b
   if i%2:
    h=i//2;hour=hourly[h];req(hour['hour_ordinal']==parts[h]['hour_ordinal']==h,'hour order');exact(hour['interval_id'],r['request_interval_id'],'hour interval');join(hour['pre_state'],payload(clocks[i-1])['ground']['pre_state'],'hour pre join')
    if isv4:exact(hour['energy_scope'],'composite_surface_epochs' if any(z['kind']=='common_node_v4' for z in clocks[i-1:i+1]) else 'separate_litter','hour scope')
    pair=[payload(z)['ground'] for z in clocks[i-1:i+1]]
    for key in hour['ledger']:close(hour['ledger'][key],math.fsum(g['ledger'][key] for g in pair),M if key.endswith('kg_m2') else E,'hour ledger '+key)
    for key in ('top_litter_debit_j_m2','top_soil_credit_j_m2','snow_contact_out_j_m2'):close(hour[key],math.fsum(g[key] for g in pair),E,'hour '+key)
    for key,size in [('internal_owner_debits_j_m2',9),('internal_receiver_credits_j_m2',9),('soil_melt_kg_m2',10),('soil_freeze_kg_m2',10)]:
     req(len(hour[key])==size,'hour vector shape')
     for j in range(size):close(hour[key][j],math.fsum(g[key][j] for g in pair),E if key.endswith('j_m2') else M,'hour vector '+key)
    self.transport(hour,previous,parts[h],f'hour{h}/transport');previous=hour['post_state'];last=[b[0],*H(previous)];self.hours.append(self.fold(self.leaves[hour_offset:],hour_start,last,f'hour{h}'))
  join(previous,wire['final_state'],'day final transport');result=self.fold(self.leaves[offset:],first,last,'daily');transfers=self.transfers[transfer_offset:]
  if isv4:
   self.advertised(energy['daily'],result,'daily assertion')
   for actual,expected in zip(energy['ownership_transfers'],transfers,strict=True):
    keys(actual,'identity kind elapsed_s balance','transfer');exact(actual['identity'],expected['identity'],'transfer identity');exact(actual['kind'],expected['kind'],'transfer order');exact(actual['elapsed_s'],expected['elapsed_s'],'transfer timestamp');assertion(actual['balance'],expected['balance'],'transfer balance')
  literal_totals(wire)
  material=material_reconstruct(wire)
  return dict(clocks=computed,ownership_transfers=transfers,daily=result,material=material,initial_H=first,final_H=last)

def literal_totals(w):
 mapping={'liquid_in_kg_m2':'vapor_liquid_mass_in_kg_m2','liquid_out_kg_m2':'vapor_liquid_mass_out_kg_m2','ice_in_kg_m2':'vapor_ice_mass_in_kg_m2','ice_out_kg_m2':'vapor_ice_mass_out_kg_m2','rain_mass_in_kg_m2':'rain_mass_in_kg_m2','drain_mass_out_kg_m2':'floor_drain_mass_out_kg_m2','liquid_energy_in_j_m2':'liquid_energy_in_j_m2','liquid_energy_out_j_m2':'liquid_energy_out_j_m2','ice_energy_in_j_m2':'ice_energy_in_j_m2','ice_energy_out_j_m2':'ice_energy_out_j_m2','rain_energy_in_j_m2':'rain_energy_in_j_m2','drain_energy_out_j_m2':'floor_drain_energy_out_j_m2','q_sw_j_m2':'q_sw_j_m2','q_lw_j_m2':'q_lw_j_m2','sensible_j_m2':'sensible_j_m2'}
 originals={k:[] for k in mapping.values()}
 for name in ('external_ingress','external_egress','internal_debit','internal_credit','plant_export_mass_debit','plant_export_mass_credit','plant_export_energy_debit','plant_export_energy_credit'):
  if name.startswith('plant'):originals[name+('_kg_m2' if 'mass' in name else '_j_m2')]=[]
  else:
   for suffix in ('mass_kg_m2','energy_j_m2'):originals[name+'_'+suffix]=[]
 for hour in w['diagnostics']['hourly']:
  for k,v in mapping.items():originals[v].append(hour['ledger'][k])
  for edge in hour['edges']:
   kind=edge['kind'];sides=[('external_ingress','receiver_credit')] if kind=='external_ingress' else [('external_egress','donor_debit')] if kind=='external_egress' else [('internal_debit','donor_debit'),('internal_credit','receiver_credit')]
   for target,side in sides:
    originals[target+'_mass_kg_m2'].append(edge[side+'_mass_kg_m2']);originals[target+'_energy_j_m2'].append(edge[side+'_enthalpy_j_m2'])
   if kind=='external_egress' and edge['sink']=='Plant':
    for side in ('debit','credit'):originals['plant_export_mass_'+side+'_kg_m2'].append(edge['donor_debit_mass_kg_m2']);originals['plant_export_energy_'+side+'_j_m2'].append(edge['donor_debit_enthalpy_j_m2'])
 req(set(w['authoritative'])==set(originals),'literal authoritative exact fields')
 for k,vs in originals.items():close(w['authoritative'][k],math.fsum(vs),M if k.endswith('kg_m2') else E,'literal root authoritative/'+k)
 return originals

def audit(days):
 book=Audit();results=[]
 for day in days:schema_validate(day);results.append(book.day(day))
 if len(days)==2:join(days[0]['final_state'],days[1]['initial_state'],'two-day transported join')
 combined=book.fold(book.leaves,results[0]['initial_H'],results[-1]['final_H'],'whole_run')
 return {'status':'PASS_RAW_ENERGY_AUDIT','days':results,'hours':book.hours,'whole_run':combined,'raw_owner_leaves':book.leaves,'ownership_transfers':book.transfers,'limitations':['Inherited trajectory comparison must also execute; this function proves produced energy custody only.']}

def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--days',type=pathlib.Path,required=True);ap.add_argument('--out',type=pathlib.Path,required=True);a=ap.parse_args();a.out.mkdir(parents=True,exist_ok=False);paths=[a.days/f'day-{i}.json' for i in (1,2)];identity={'source_sha256':sha(pathlib.Path(__file__)),'inputs':{str(p):sha(p) for p in paths}}
 (a.out/'premeasurement.json').write_text(json.dumps(identity,indent=2)+'\n')
 try:result=audit([json.load(open(p)) for p in paths])
 except (Failure,MaterialFailure,SchemaFailure,KeyError,TypeError,IndexError) as exc:result={'status':'FAIL','first_failure':str(exc),'type':type(exc).__name__}
 (a.out/'result.json').write_text(json.dumps(result,indent=2,allow_nan=False)+'\n');print(json.dumps({k:v for k,v in result.items() if k in ('status','first_failure')}));sys.exit(result['status']=='FAIL')
if __name__=='__main__':main()
