exec(open('docs/work-packages/20261217-native-phase-publication-001/artifacts/physical-matrix-design/inverse_boundary.py').read().split('# Prospective fixed-forcing')[0])
h=-1947.5293364973418
y0=np.r_[0.,h,column['litter']['enthalpy_j_m2'],soil_h,np.zeros(22)]
offset=np.zeros(35);offset[2:13]=y0[2:13]
z0=y0-offset
original_closure=r._cold_receiver_closure(y0,mass)
def translated_rhs(t,z): return rhs(t,z+offset)
def translated_closure(z): return original_closure(z+offset)
result=r.endpoint.guarded_endpoint(translated_rhs,0.,z0,1801.,3.,translated_closure,r.endpoint.NATIVE_B_PHASE_SCHEMA)
print(json.dumps({'initial_enthalpy_j_m2':h,'time_domain_onset_s':result.second.t,'absolute_error_from_1800_s':abs(result.second.t-1800.),'closure_residuals':result.second.closure_residuals.tolist() if hasattr(result.second,'closure_residuals') else repr(result.second)}),flush=True)
