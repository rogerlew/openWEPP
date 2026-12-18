exec(open('docs/work-packages/20261217-native-phase-publication-001/artifacts/physical-matrix-design/inverse_boundary.py').read().split('# Prospective fixed-forcing')[0])
from dataclasses import replace
state=np.zeros(r.PHASE_SIZE);state[0]=mass;state[2]=column['litter']['enthalpy_j_m2'];state[3:13]=soil_h
q=r.qsat_water(r.TF,forcing.pressure_pa)
for name,humidity in [('outward',forcing.humidity_kg_kg),('zero',q),('inward',1.1*q)]:
 f=replace(forcing,humidity_kg_kg=humidity);s=r.exact_tf_surface_rates(basis,f)(0,state);rates=r.liquid_rates(s)
 print(name,'q',humidity,'rates',rates,flush=True)
for tl in [320.,300.,280.,274.8]:
 y=state.copy();y[2]=lc*(tl-r.TF)
 f=replace(forcing,humidity_kg_kg=q,lw_down_w_m2=0.);s=r.exact_tf_surface_rates(basis,f)(0,y)
 print('cooling_fixture',tl,'Q',s.sw+s.lw+s.sensible+s.contact,'contact',s.contact,'LW',s.lw,flush=True)
