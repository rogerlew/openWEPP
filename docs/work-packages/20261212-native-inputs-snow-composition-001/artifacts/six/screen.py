"""Thermal scope screen after 06 UTC, conditional on unchanged hydraulic stores."""
from pathlib import Path
import sys, json, math
import numpy as np
here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'night'))
import reference as r
rows=(here.parent/'snow-input/point.txt').read_text().splitlines()
end=json.loads((here/'oracle.json').read_text())
r.f=end['fraction']
y=np.array(json.loads((here.parent/'night/reference.json').read_text()))
y[3:13]+=end['second'][3:13]
y[:3]=[end['mass'],end['heat'],end['second'][2]]
for hour in range(7,13):
    r.air,r.q,u,v,r.p,rate,r.lw,*sw=map(float,rows[hour-1].split())
    assert not any(sw) and rate==0
    ustar=.4*math.hypot(u,v)/math.log(1000)
    transfer=r.p/(287.05*r.air)*ustar
    r.bare=transfer*.4/.13*(.01*ustar/1.5e-5)**(-.45)
    r.sn=transfer*r.f*.4/math.log(1000)
    sky=r.emit((r.lw/r.sigma)**.25)
    r.pair=np.array([np.einsum('i,ijk->jk',r.f*(sky-r.emit(t)),r.raw) for t in r.ts])
    def evaluate(t,state):
        s=r.tf+state[1]/(2100*state[0])
        l=r.tf+state[2]/2600.1
        if not (265<=s<r.tf and s<=l<=320 and r.q<r.saturation(s)):
            print('first unsupported reference trial, ending hour, offset s, snow K, litter K, q-qsat ice',
                  hour,t,s,l,r.q-r.saturation(s))
            sys.exit(0)
        return r.rhs(t,state)
    result=r.solve_ivp(evaluate,(0,3600),y,method='DOP853',atol=1e-14,rtol=3e-13,max_step=10.)
    assert result.success and result.t[-1]==3600.
    y=result.y[:,-1]
    print('ending hour, mass, snow K, litter K',hour,y[0],r.tf+y[1]/(2100*y[0]),r.tf+y[2]/2600.1)
