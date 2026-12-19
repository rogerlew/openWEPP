"""Fixed-operand check of cached versus direct raw spectral contraction."""
import hashlib, importlib.util, json, math, sys
from pathlib import Path
import numpy as np
HERE=Path(__file__).resolve().parent
source=HERE/'independent-audit/common_node_reference.py'
spec=importlib.util.spec_from_file_location('cache_check_common',source)
m=importlib.util.module_from_spec(spec);sys.modules[spec.name]=m;spec.loader.exec_module(m)
path=HERE/'unresolved-common-node-sqrt65-thermal-order64-raw.npz'
# Predeclared energy-derived tolerance; identical inputs, mesh and summands.
limit=1e-6/1800
rows=[]
for lw in (199.,272.7):
 for temp in (265.,273.15,320.):
  for mass in (0.,.01,.5,1.):
   for angular in (0,1):
    actual=np.asarray(m.thermal_finite_slab(path,lw,temp,temp,mass,.1,angular))
    grid,nodes,_=m._THERMAL_RAW[path];fac=m._THERMAL_FACTORS[path][:,angular]
    wm=m._bary(2*math.sqrt(mass)-1,2*np.sqrt(grid)-1)
    def direct(t):
     wave=nodes[:,0]*1e-6
     spectral=2*math.pi*6.62607015e-34*299792458.**2/(wave**5*np.expm1(6.62607015e-34*299792458./(1.380649e-23*wave*t)))*1e-6*nodes[:,1]
     return np.einsum('w,wmc,m->c',spectral,fac,wm,optimize=False)
    sky=direct((lw/5.6703744191844294e-8)**.25);node=direct(temp)
    expect=np.asarray((.1*(sky[0]-node[0]),.96*(lw-5.6703744191844294e-8*temp**4)+.1*(sky[1]-node[1])))
    delta=float(np.max(np.abs(actual-expect)))
    rows.append(dict(lw=lw,temp=temp,mass=mass,angular=angular,max_w_m2=delta))
worst=max(rows,key=lambda r:r['max_w_m2'])
result=dict(evidence='Fixed-operand contraction reassociation only; not trajectory qualification',source_sha256=hashlib.sha256(source.read_bytes()).hexdigest(),raw_sha256=hashlib.sha256(path.read_bytes()).hexdigest(),limit_w_m2=limit,worst=worst,cases=len(rows),passed=worst['max_w_m2']<=limit)
(HERE/'reference-cache-fixed-operand.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result));assert result['passed']
