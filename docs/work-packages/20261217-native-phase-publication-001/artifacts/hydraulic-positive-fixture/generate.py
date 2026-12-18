"""Analytic wire-conservation vector; not an integrated NG40 trajectory.
Transfer .25 kg/m2 of warm liquid at 400320 J/kg from layer 0 to
mixed layer 1. The 16680 J/m2 sensible surplus melts .05 kg/m2 ice.
No production validator is used to generate expected operands.
"""
import copy, json, hashlib
from pathlib import Path
p=Path(__file__).parent
x=json.loads((p/'base.json').read_text())
lf=333600.; cw=4218.; tf=273.15
T=tf+(400320.-lf)/cw
H=lf+(100000.+cw)*(T-tf)
def layer(w,l,i,h,t):
 return dict(total_water_kg_m2=w,liquid_kg_m2=l,ice_kg_m2=i,enthalpy_j_m2=h,temperature_k=t)
a=[layer(1.,1.,0.,H,T),layer(1.,.9,.1,300240.,tf)]
b=[layer(.75,.75,0.,H-100080.,T),layer(1.25,1.2,.05,400320.,tf)]
def set_soil(state,values): state['soil'][:2]=copy.deepcopy(values)
for name in ['initial_state','final_state']: set_soil(x[name],a)
for clock in x['cold_snow']['clocks']:
 body=clock.get('cold',clock.get('phase'))
 for key in ['pre_state','post_state']: set_soil(body['ground'][key],a)
for ordinal,hour in enumerate(x['diagnostics']['hourly']):
 hour['hour_ordinal']=ordinal
 hour['interval_id']=x['cold_snow']['clocks'][2*ordinal].get('cold',x['cold_snow']['clocks'][2*ordinal].get('phase'))['request_interval_id']
 hour['receipt_id']=f'analytic-rain-{ordinal}'
 for key in ['pre_state','post_state']: set_soil(hour[key],a)
hour=x['diagnostics']['hourly'][-1]
set_soil(hour['post_state'],b);set_soil(x['final_state'],b)
hour['transport_soil_melt_kg_m2'][1]=.05
hour['edges']=[dict(kind='internal',mass_kg_m2=.25,enthalpy_j_m2=100080.,donor_debit_mass_kg_m2=.25,donor_debit_enthalpy_j_m2=100080.,receiver_credit_mass_kg_m2=.25,receiver_credit_enthalpy_j_m2=100080.,donor_layer=0,receiver_layer=1,donor_lineage='native-hydraulic-Percolation-donor:0',receiver_lineage='native-hydraulic-Percolation-receiver:1',source='Percolation')]
x['diagnostics']['gross_melt_kg_m2']=.05
for side in ['debit','credit']:
 x['authoritative'][f'internal_{side}_mass_kg_m2']=.25
 x['authoritative'][f'internal_{side}_energy_j_m2']=100080.
r=x['residuals']
initial_liquid=x['initial_state']['litter']['liquid_kg_m2']+sum(layer['liquid_kg_m2'] for layer in x['initial_state']['soil'])
final_liquid=x['final_state']['litter']['liquid_kg_m2']+sum(layer['liquid_kg_m2'] for layer in x['final_state']['soil'])
# Exact renderer closure tree for this analytic wire vector: the authoritative
# material postings not named below are zero in the frozen base fixture.
r['liquid_kg_m2']=final_liquid-initial_liquid-.5+.25-.25-.05
r.update(mass_scale_kg_m2=5.5,liquid_scale_kg_m2=(.25+.25)+(initial_liquid+final_liquid+.05+.5),ice_scale_kg_m2=.2,energy_scale_j_m2=2*H+1134240.)
for k,v in r.items(): x['cold_snow']['combined_residuals'][k]=v+x['cold_snow']['snow_residuals'][k]
out=p/'internal-transfer-melt.json';out.write_text(json.dumps(x,indent=2)+'\n')
print(json.dumps({'path':str(out),'sha256':hashlib.sha256(out.read_bytes()).hexdigest(),'donor_T_K':T,'donor_H_J_m2':H,'classification':'analytic wire-conservation only'}))
