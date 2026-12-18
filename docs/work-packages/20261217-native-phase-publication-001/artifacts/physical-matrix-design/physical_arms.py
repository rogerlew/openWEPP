exec(open('docs/work-packages/20261217-native-phase-publication-001/artifacts/physical-matrix-design/inverse_boundary.py').read().split('# Prospective fixed-forcing')[0])
from dataclasses import replace
from scipy.integrate import DOP853
q=r.qsat_water(r.TF,forcing.pressure_pa)
base=np.zeros(r.PHASE_SIZE);base[0]=mass;base[2]=column['litter']['enthalpy_j_m2'];base[3:13]=soil_h
cases=[('outward',forcing,base),('zero',replace(forcing,humidity_kg_kg=q),base),('inward',replace(forcing,humidity_kg_kg=1.1*q),base)]
y=base.copy();y[2]=lc*(320-r.TF);cases.append(('reverse_power',replace(forcing,humidity_kg_kg=q,lw_down_w_m2=0.),y))
y=base.copy();y[0]=cover*4.0001;cases.append(('optical_exit',forcing,y))
y=base.copy();y[2]=0.;cases.append(('cold_receiver',forcing,y))
y=base.copy();y[0]=0.;cases.append(('zero_ice_entry',forcing,y))
y=base.copy();water=1000*.12*p['litter_depth_m']+1e-8;y[r.LITTER_WATER]=water;y[2]=r.LF*water+(lc+4218*water)*(274.8-r.TF);cases.append(('over_capacity_entry',forcing,y))
results=[]
for name,f,y0 in cases:
 for cap in ([10.,3.] if name in ['outward','zero','inward'] else [3.]):
  offset=np.zeros(r.PHASE_SIZE);offset[2:13]=y0[2:13];z0=y0-offset
  physical=r.liquid_rhs(r.exact_tf_surface_rates(basis,f))
  last=0.;accepted=0
  try:
   solver=DOP853(lambda t,z:physical(t,z+offset),0.,z0,1800.,rtol=r.endpoint.RTOL,atol=r.endpoint.ATOL,max_step=cap,first_step=cap)
   while solver.status=='running':
    solver.step()
    if solver.status=='failed': raise ValueError('DOP853 failure')
    last=solver.t;accepted+=1
   final=solver.y+offset;closure=r.phase_closure(y0,final)
   ratio=max(abs(a)/b for a,b in zip(closure['residuals'],closure['tolerances']))
   if ratio>1: raise ValueError('independent closure failure '+str(ratio))
   result={'case':name,'cap_s':cap,'status':'COMPLETED','last_accepted_s':last,'accepted_steps':accepted,'integrals':r.phase_integrals(final),'final':final.tolist(),'closure':closure}
  except (ValueError,r.PhaseUnsupported) as e:
   result={'case':name,'cap_s':cap,'status':'REJECTED','last_accepted_s':last,'accepted_steps':accepted,'error':str(e)}
  results.append(result); print(json.dumps(result),flush=True)
(root/'physical-matrix-design/physical-arms-results.json').write_text(json.dumps(results,indent=2))
