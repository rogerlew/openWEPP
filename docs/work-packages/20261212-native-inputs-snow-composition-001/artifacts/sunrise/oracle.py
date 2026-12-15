"""Continue the independent noon trajectory. Integrate raw optical nodes in time."""
import runpy,sys,json,math
from pathlib import Path
from scipy.optimize import brentq
import numpy as np
from math import exp,tanh
here=Path(__file__).resolve().parent
write='--check' not in sys.argv
if write: sys.argv.append('--check')
o=runpy.run_path(str(here/'optics.py'))
r0=runpy.run_path(str(here.parent/'noon/oracle.py'))
r=r0['r']
row=o['row']
r.air,r.q,u,v,r.p,rate,r.lw,*sw=row
air,p,q,tf=r.air,r.p,r.q,r.tf
ustar=.4*math.hypot(u,v)/math.log(1000)
transfer=p/(287.05*air)*ustar
r.bare=transfer*.4/.13*(.01*ustar/1.5e-5)**(-.45)
r.sn=transfer*r.f*.4/math.log(1000)
sky=r.emit((r.lw/r.sigma)**.25)
r.pair=np.array([np.einsum('i,ijk->jk',r.f*(sky-r.emit(t)),r.raw) for t in r.ts])
def rhs(t,y):
    rates=r0['rhs'](t,np.r_[y[:33],y[-1]])
    assert rates[0]>0
    a,b=0.,0.
    if ordinal==25:
        a,b=r.bm(y[0]/r.f)@o['solar']*r.f/tanh(.0125)
        b+=o['bare']
        assert min(a,b)>0 and a+b<2*sum(sw)
    rates[1]+=a
    rates[2]+=b
    return np.r_[rates[:33],a,b,rates[-1]]
def run(step):
    global ordinal
    start=r0['fine'][-1]['values']
    y=np.r_[start[:3],r0['y'][3:13],np.zeros(22),start[0]*start[-1]]
    for state in r0['fine']:
        y[3:13]+=state['values'][3:13]
    out=[]
    for ordinal in (24,25):
        y[13:-1]=0
        before=y.copy()
        result=r.solve_ivp(rhs,(0,1800),y,method='DOP853',atol=1e-15,rtol=3e-13,max_step=step)
        assert result.success and result.t[-1]==1800.
        y=result.y[:,-1].copy()
        state=y.copy()
        state[3:13]-=before[3:13]
        state[-1]/=state[0]
        assert abs(y[0]-before[0]-y[14])<=1e-9
        assert abs(sum(y[1:13]-before[1:13])-sum(y[15:20])-sum(y[33:35]))<=1e-6
        out.append(state.tolist())
    return out
def residual(k):
    t = k - tf
    ice = 611.15 * exp(22.452*t/(272.55+t))
    vapor = p*q/(.622+.378*q)
    diffusivity = 2.06e-5*(air/tf)**1.75
    latent = 1000*(2834.1-.29*t-.004*t*t)
    return (.01801528/8.31441*(ice/k-vapor/air)
            + (.000063*air+.00673)*(k-air)/(diffusivity*latent))

temp=brentq(residual,250.,tf,xtol=1e-13)
amount=rate*3600
donor=amount*2106*(temp-tf)
print('third mass, donor T and H',amount,temp,donor,flush=True)
coarse,fine=run(10.),run(3.)
delta=abs(np.array(fine)-np.array(coarse))
print('refinement',delta.max(),delta[:,[0,13,14,35]].max())
assert delta.max()<=1e-6 and delta[:,[0,13,14,35]].max()<=1e-9
end=fine[-1]
mass=end[0]+amount
heat=end[1]+donor
fraction=1-(1-r.f)*(1-tanh(.1*amount))
age=end[-1]*end[0]/mass
assert 4<=mass/fraction<=11 and heat<0
print('end',mass,heat,tf+heat/(2100*mass),fraction,age,'solar',end[33:35])
obj=dict(clocks=fine,amount=amount,donor=donor,temp=temp,mass=mass,heat=heat,fraction=fraction,age=age)
path=here/'oracle.json'
if write: path.write_text(json.dumps(obj,indent=2)+'\n')
else: assert obj==json.loads(path.read_text())
