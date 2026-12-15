"""Independent positive-duration continuation. Integrate the extensive age moment."""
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
                 max(0,-vapor),max(0,vapor),a,sens,vapor*hv,b,sensible,G,faces[:10],max(vapor,0)*hv, max(-vapor,0)*hv, S/86400+min(vapor,0)*y[-1]/S]
def run(initial, step):
    y=np.r_[initial,0.,0.,initial[0]*end['age']]
    out=[]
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
        for ordinal in (2*hour-2,2*hour-1):
            y[13:-1]=0
            before=y.copy()
            result=r.solve_ivp(rhs,(0,1800),y,method='DOP853',atol=1e-15,rtol=3e-13,
                               max_step=step,events=event)
            assert result.success and result.t[-1]==1800.
            y=result.y[:,-1].copy()
            events=result.t_events[0]
            assert len(events)==int(ordinal==18)
            assert (y[13]>0)==(ordinal<=18) and (y[14]>0)==(ordinal>=18)
            assert abs(y[0]-before[0]+y[13]-y[14])<=1e-9
            assert abs(y[17]-y[31]+y[32])<=1e-6
            state=y.copy()
            state[3:13]-=before[3:13]
            state[-1]/=state[0]
            out.append(dict(ordinal=ordinal,event_s=float(events[0]) if len(events) else None,
                            values=state.tolist()))
    return out

coarse=run(y,10.)
fine=run(y,3.)
error=abs(np.array([a['values'] for a in coarse])-np.array([a['values'] for a in fine]))
assert error.max()<=1e-6 and error[:,[0,13,14,33]].max()<=1e-9
assert abs(coarse[6]['event_s']-fine[6]['event_s'])<=1e-6
print('max discrepancies heat, mass or age',error.max(),error[:,[0,13,14,33]].max())
print('event seconds',coarse[6]['event_s'],fine[6]['event_s'])
for item in fine:
    S,H,L,*_=item['values']
    print(item['ordinal'],S,H,tf+H/(2100*S),tf+L/2600.1,*item['values'][13:15],item['values'][-1])
path=here/'oracle.json'
if '--check' in sys.argv:
    assert fine==json.loads(path.read_text())
else:
    path.write_text(json.dumps(fine,indent=2)+'\n')
