exec(open('docs/work-packages/20261217-native-phase-publication-001/artifacts/discrepancy/diagnose.py').read().split('result=r.run_phase_reference')[0])
from scipy.integrate import solve_ivp
import numpy as np
old=r.endpoint.guarded_endpoint
def check(rhs,t0,y0,end,cap,closure,schema):
 rate=rhs(t0,y0)
 print('initial_rhs',rate.tolist(),flush=True)
 def enthalpy(x,z):
  y=z[:-1].copy(); y[1]=y0[1]*(1-x); v=rhs(t0+z[-1],y); dt=-y0[1]/v[1]
  return np.r_[v*dt,dt]
 sol=solve_ivp(enthalpy,(0,1),np.r_[y0,0.],method='DOP853',rtol=r.endpoint.RTOL,atol=r.endpoint.ATOL,max_step=1/64)
 print('independent_H_coordinate',sol.success,sol.y[-1,-1],len(sol.t),flush=True)
 result=old(rhs,t0,y0,end,cap,closure,schema)
 print('endpoint_diagnostics',result.main_guard if hasattr(result,'main_guard') else repr(result)[-2000:],flush=True)
 return result
r.endpoint.guarded_endpoint=check
result=r.run_phase_reference(root/'mixed-control/ng40-late-arrival-v2-r3.json',thermal,root/'mixed-control/run-r5/native-days/2026121701/lane-000/day-2.json',1,3.)
print('onset',result['phase_clocks'][0]['phase_onset_elapsed_s'])
