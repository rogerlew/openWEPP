"""Analytic wire conservation: warm liquid export to Plant; not an NG40 run.
Independent operands: .25 kg/m2 leaves layer0 at 400320 J/kg.
The existing phase deposits .5 kg/m2 /166800 J/m2 into litter.
"""
import copy,json,hashlib
from pathlib import Path
p=Path(__file__).parent
x=json.loads((p/'internal-transfer-melt.json').read_text())
hour=x['diagnostics']['hourly'][-1]
a=x['initial_state']['soil']
for state in [hour['post_state'],x['final_state']]:
 state['soil'][1]=copy.deepcopy(a[1])
hour['transport_soil_melt_kg_m2'][1]=0.
x['diagnostics']['gross_melt_kg_m2']=0.
hour['edges']=[dict(kind='external_egress',donor_layer=0,donor_lineage='soil-layer:0',receiver_lineage='native-hydraulic-Plant',sink='Plant',mass_kg_m2=.25,enthalpy_j_m2=100080.,donor_debit_mass_kg_m2=.25,donor_debit_enthalpy_j_m2=100080.,receiver_credit_mass_kg_m2=None,receiver_credit_enthalpy_j_m2=None)]
for side in ['debit','credit']:
 for field,unit in [('mass','kg_m2'),('energy','j_m2')]:x['authoritative'][f'internal_{side}_{field}_{unit}']=0.
x['authoritative'].update(external_egress_mass_kg_m2=.25,external_egress_energy_j_m2=100080.,plant_export_mass_debit_kg_m2=.25,plant_export_energy_debit_j_m2=100080.)
def total(state,key):return state['litter'][key]+sum(z[key] for z in state['soil'])
i=x['initial_state'];f=x['final_state'];r=x['residuals']
m0,m1=[total(s,'total_water_kg_m2') for s in [i,f]]
l0,l1=[total(s,'liquid_kg_m2') for s in [i,f]]
i0,i1=[total(s,'ice_kg_m2') for s in [i,f]]
h0,h1=[total(s,'enthalpy_j_m2') for s in [i,f]]
# Canonical closure expressions with the other (zero) postings elided only
# where addition/subtraction of +0 does not change these nonzero operands.
r.update(mass_kg_m2=m1-m0+.25-.5,liquid_kg_m2=l1-l0-.5+.25,ice_kg_m2=i1-i0,energy_j_m2=h1-h0-166800.+100080.)
r.update(mass_scale_kg_m2=.25+(abs(m0)+abs(m1)+.5),liquid_scale_kg_m2=.25+(abs(l0)+abs(l1)+.5),ice_scale_kg_m2=abs(i0)+abs(i1),energy_scale_j_m2=100080.+(abs(i['litter']['enthalpy_j_m2'])+sum(abs(z['enthalpy_j_m2']) for z in i['soil'])+abs(f['litter']['enthalpy_j_m2'])+sum(abs(z['enthalpy_j_m2']) for z in f['soil'])+166800.))
for key,v in r.items():x['cold_snow']['combined_residuals'][key]=v+x['cold_snow']['snow_residuals'][key]
out=p/'plant-export.json';out.write_text(json.dumps(x,indent=2)+'\n')
print(json.dumps({'sha256':hashlib.sha256(out.read_bytes()).hexdigest(),'residuals':r,'classification':'analytic wire only; not physical trajectory'}))
