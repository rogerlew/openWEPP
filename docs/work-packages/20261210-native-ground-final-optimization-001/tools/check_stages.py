"""Analytic equilibrium and poisoned-quadrature checker controls; no Rust run."""
import copy,json
from pathlib import Path
from audit_stages import R,audit,stage_physics
from metrics import require
P=Path(__file__).resolve().parents[1]
case=copy.deepcopy(json.loads((P.parent/'20261209-native-ground-radau-optimization-001/inputs/cases.json').read_text())['cases'][0])
g=case['geometry'];t=280.;cd=g['litter_depth_m']*g['litter_dry_density_kg_m3']*g['litter_dry_specific_heat_j_kg_k']
case['z0']=[0.,cd*(t-273.15),t,t,t]
f=case['forcing'];f.update(start_s=0.,duration_s=2.,temperature_k=t,specific_humidity_kg_kg=0.,sw_direct_vis_w_m2=0.,sw_diffuse_vis_w_m2=0.,sw_direct_nir_w_m2=0.,sw_diffuse_nir_w_m2=0.,lw_down_w_m2=R.G.SIGMA_W_M2_K4*t**4)
p=R.parameters(case);y=R.initial(case,p);rates,receipts,_=R.rates(y,case,p)
require(max(abs(x) for x in rates)<1e-9,'analytic equilibrium')
names=sorted(receipts)
litter,soil=R.project(y,case,p)
def state(owner):return {field:getattr(owner,field) for field in ('temperature_k','liquid_kg_m2','ice_kg_m2','enthalpy_j_m2')}
view={'litter':state(litter),'soil':[dict(state(s),total_water_kg_m2=s.total_mass_kg_m2) for s in soil]}
half={'initial_y':y,'start_s':0.,'end_s':1.,'stage_z':[case['z0'],case['z0']],'endpoint_y':y,'endpoint_state':view,'receipt':{'integrals':[receipts[k] for k in names],'gross_melt_kg_m2':[0.]*4,'gross_freeze_kg_m2':[0.]*4}}
half['tau']=[((1e-9 if j==0 else 1e-6)+1e-8*abs(y[j]))/64 for j in range(5)]
half['residual']=[[-sum(coeff)*rates[j] for j in range(5)] for coeff in ((5/12,-1/12),(.75,.25))]
half['gross_enclosures']={'melt':[[0.,0.] for _ in range(4)],'freeze':[[0.,0.] for _ in range(4)]}
second=copy.deepcopy(half);second.update(start_s=1.,end_s=2.)
output={'initial_state':view,'receipt_names':names,'completed_s':2.,'accepted_supports':[{'coarse_initial_y':y,'start_s':0.,'end_s':2.,'fine_halves':[half,second]}]}
output['hourly']=[{'interval_id':f['interval_id'],'completed_s':2.,'poststate':view,'receipt':{k:[2*x for x in values] for k,values in half['receipt'].items()}}]
trajectory={**case,'forcing':[f]}
result=audit(trajectory,output);require(result['status']=='PASS','equilibrium audit')
for poison in ('receipt','endpoint','stage','hourly','phase_enclosure','tau','solver_residual','residual_reconstruction','fine_source','coarse_source'):
    bad=copy.deepcopy(output);h=bad['accepted_supports'][0]['fine_halves'][0]
    if poison=='receipt':h['receipt']['integrals'][names.index('q_sw')]+=1
    elif poison=='endpoint':h['endpoint_y'][1]+=100
    elif poison=='stage':h['stage_z'][0][2]+=1
    elif poison=='hourly':bad['hourly'][0]['receipt']['integrals'][names.index('q_sw')]+=1
    elif poison=='fine_source':h['initial_y']=[v+1. for v in h['initial_y']]
    elif poison=='coarse_source':bad['accepted_supports'][0]['coarse_initial_y']=[v+1. for v in y]
    elif poison=='tau':h['tau'][1]*=2
    elif poison=='solver_residual':h['residual'][0][1]=2*h['tau'][1]
    elif poison=='residual_reconstruction':h['residual'][0][1]=h['tau'][1]/2
    else:
        # Equal midpoints close both scalar phase balances; broad independent
        # enclosures fail the entire-balance predicate.
        for phase in ('melt','freeze'):
            h['gross_enclosures'][phase][0]=[0.,1e-3]
            h['receipt']['gross_'+phase+'_kg_m2'][0]=5e-4
    try:audit(trajectory,bad)
    except ValueError:pass
    else:raise ValueError('poison escaped '+poison)
print(json.dumps({'status':'PASS','scope':'analytic equilibrium and receipt/endpoint/stage/hourly/phase-enclosure/tau/residual poison controls; no candidate execution','audit':result}))

# Retained cooling witness: forward/inverse roundtrip crosses Tf, changing
# conductivity. The audit must evaluate the represented stage coordinate.
crossing=json.loads((P/'inputs/focused-crossings.json').read_text())['cases'][1]['support']
cp=R.parameters(crossing)
z=[1.0003937951381277,-14403.701653774468,273.1499999999877,270.0000193352918,270.00000000001563]
cy,cr,receipt=stage_physics(z,crossing,cp)
roundtrip=R.project(cy,crossing,cp)
require(z[2]<R.G.TF_K<roundtrip[1][0].temperature_k,'nonvacuous branch-roundtrip witness')
direct=(R.G.litter_inverse(z[0],z[1],cp.litter_dry_capacity_j_m2_k,cp.litter_capacity_kg_m2),
        [R.G.soil_phase_from_mass_temperature(m,t,p) for m,t,p in zip(crossing['geometry']['soil_total_water_kg_m2'],z[2:],cp.soil,strict=True)])
expected,_=R.physics.C.rates(direct,crossing['forcing'],crossing['forcing'],cp)
old_rates,_,_=R.rates(cy,crossing,cp)
require(cr==expected and abs(cr[1]-old_rates[1])>1e-3,'selected-side stage rates must not roundtrip')
print('PASS: actual near-Tf stage witness preserves represented cold side; inverse-roundtrip poison differs')
