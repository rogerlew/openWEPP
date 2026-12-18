import sys,pathlib,json,math
import numpy as np
from scipy.integrate import solve_ivp
from scipy.optimize import brentq
root=pathlib.Path('docs/work-packages/20261217-native-phase-publication-001/artifacts')
sys.path.insert(0,str(root/'independent-audit'))
import native_b_phase_reference as r
initial,support,controls=r.input_phase_day(root/'mixed-control/ng40-late-arrival-v2-r3.json',1)
p=initial['native_parameters']; mass=.16; cover=math.tanh(.016)
lc=p['litter_depth_m']*p['litter_dry_density_kg_m3']*p['litter_specific_heat_j_kg_k']
capacity=np.array(p['soil_depth_m'])*(1-np.array(p['soil_porosity']))*np.array(p['soil_solid_heat_capacity_j_m3_k'])+4218.*50
soil_h=333600.*50+capacity*(280.-r.TF)
column={'litter':{'liquid_kg_m2':0.,'ice_kg_m2':0.,'enthalpy_j_m2':lc*(274.8-r.TF),'temperature_k':274.8,'total_water_kg_m2':0.},'soil':[{'total_water_kg_m2':50.,'liquid_kg_m2':50.,'ice_kg_m2':0.,'enthalpy_j_m2':float(h),'temperature_k':280.} for h in soil_h]}
forcing,_=r.daylight.forcing_from_v2(initial,controls[-1]['request'],cover,mass,column)
basis=r.daylight.RawThermalBasis.load(pathlib.Path('docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/resolved/thermal.npz'))
cold0=r.daylight.cold_rhs(basis,forcing,mass)
def cold(t,y): return np.r_[cold0(t,y[:33]),0.,0.]
surface=r.exact_tf_surface_rates(basis,forcing)
rhs=r.cold_one_sided_rhs(cold,r.exact_tf_endpoint_rhs(surface,mass,forcing))
def onset(h,max_step=1/32):
 y0=np.r_[0.,h,column['litter']['enthalpy_j_m2'],soil_h,np.zeros(22),0.]
 assert len(y0)==36
 def func(x,z):
  y=z[:-1].copy();y[1]=h*(1-x);v=rhs(z[-1],y);dt=-h/v[1]
  if dt<=0: raise ValueError('nonpositive warming power')
  return np.r_[v*dt,dt]
 sol=solve_ivp(func,(0,1),y0,method='DOP853',rtol=3e-13,atol=1e-14,max_step=max_step)
 if not sol.success: raise ValueError(sol.message)
 return float(sol.y[-1,-1])
# Prospective fixed-forcing fixture construction: solve ONLY initial enthalpy;
# all ground temperatures/masses, snow mass, weather and optics remain fixed.
# Bounds correspond to initial snow 265.01 K and a strictly cold near-Tf state.
a,b=2100*mass*(265.01-r.TF),-1.
calls=[]
def bounded(h):
 if len(calls)>=48: raise ValueError("fixture inverse evaluation ceiling")
 t=onset(h); calls.append([h,t]); print("inverse_evaluation",len(calls),h,t,flush=True); return t-1800
print('bracket_enthalpies',a,b,flush=True)
h=brentq(bounded,a,b,xtol=1e-10,maxiter=46)
res={'inverse_evaluations':calls,'initial_snow_mass':mass,'initial_snow_enthalpy':h,'initial_snow_temperature':r.TF+h/(2100*mass),'onset_coarse':onset(h),'onset_fine':onset(h,1/64),'initial_column':column,'cover':cover,'fixed_weather':controls[-1]['request'],'zero_vapor_q':r.qsat_water(r.TF,forcing.pressure_pa)}
(root/'physical-matrix-design/inverse-boundary-result.json').write_text(json.dumps(res,indent=2));print(json.dumps(res),flush=True)
