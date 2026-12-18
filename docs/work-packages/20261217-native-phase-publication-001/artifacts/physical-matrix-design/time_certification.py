exec(open('docs/work-packages/20261217-native-phase-publication-001/artifacts/physical-matrix-design/inverse_boundary.py').read().split('# Prospective fixed-forcing')[0])
h=-1947.5293364973418
y0=np.r_[0.,h,column['litter']['enthalpy_j_m2'],soil_h,np.zeros(22)]
original_closure=r._cold_receiver_closure(y0,mass)
def closure(y):
 residuals,tols=original_closure(y)
 print("endpoint_closure",residuals.tolist(),tols.tolist(),flush=True)
 return residuals,tols
result=r.endpoint.guarded_endpoint(rhs,0.,y0,1801.,3.,closure,r.endpoint.NATIVE_B_PHASE_SCHEMA)
print(json.dumps({'initial_enthalpy_j_m2':h,'time_domain_onset_s':result.second.t,'absolute_error_from_1800_s':abs(result.second.t-1800.),'guard_diagnostics':repr(result.main_guard) if hasattr(result,'main_guard') else repr(result)[-500:]}),flush=True)
