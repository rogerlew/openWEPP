"""Thermal scope screen after 06 UTC, conditional on unchanged hydraulic stores."""
from pathlib import Path
import sys, json, math
import numpy as np
here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'night'))
import reference as r
rows=(here.parent/'snow-input/point.txt').read_text().splitlines()
end=json.loads((here.parent/'six/oracle.json').read_text())
r.f=end['fraction']
y=np.array(json.loads((here.parent/'night/reference.json').read_text()))
y[3:13]+=end['second'][3:13]
y[:3]=[end['mass'],end['heat'],end['second'][2]]
from reference import tf,cv,res,soil,np,saturation,radiation,conductivity
def rhs(t,y):
    q,air,f,sn,bare=r.q,r.air,r.f,r.sn,r.bare
    S,H,L=y[:3]
    layers=soil+y[3:13]/cv
    s=tf+H/(2100*S)
    l=tf+L/2600.1
    assert min(layers)>tf and s<tf and q<saturation(l),(t,s,l,q,saturation(l))
    assert l>=s,(t,q,s,l)
    a,b=radiation(S/f,s,l)
    G=2*f*(l-s)/(.3+S/f/100/conductivity(s))
    faces=np.r_[(l-layers[0])/(.3+res[0]),2*(layers[:-1]-layers[1:])/(res[:-1]+res[1:]),0.]
    vapor=sn*(q-saturation(s))
    sens=sn*1004.64*(air-s)
    hv=333600+2501000+1846*((s if vapor<0 else air)-tf)
    sensible=(1-f)*bare*1004.64*(air-l)
    return np.r_[vapor,a+sens+vapor*hv+G,b+sensible-G-faces[0],-np.diff(faces),
                 max(0,-vapor),max(0,vapor),a,sens,vapor*hv,b,sensible,G,faces[:10]]
for hour in range(7,13):
    r.air,r.q,u,v,r.p,rate,r.lw,*sw=map(float,rows[hour-1].split())
    assert not any(sw) and rate==0
    ustar=.4*math.hypot(u,v)/math.log(1000)
    transfer=r.p/(287.05*r.air)*ustar
    r.bare=transfer*.4/.13*(.01*ustar/1.5e-5)**(-.45)
    r.sn=transfer*r.f*.4/math.log(1000)
    sky=r.emit((r.lw/r.sigma)**.25)
    r.pair=np.array([np.einsum('i,ijk->jk',r.f*(sky-r.emit(t)),r.raw) for t in r.ts])
    def event(t,y):
        return r.q-r.saturation(r.tf+y[1]/(2100*y[0]))
    result=r.solve_ivp(rhs,(0,3600),y,method='DOP853',atol=1e-14,rtol=3e-13,max_step=10.,events=event)
    assert result.success
    y=result.y[:,-1]
    print(hour,'Ts',r.tf+y[1]/2100/y[0],'Tl',r.tf+y[2]/2600.1,'events',result.t_events[0], 'q excess litter',r.q-r.saturation(r.tf+y[2]/2600.1))
