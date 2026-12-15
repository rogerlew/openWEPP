"""Independent 13–16 UTC DOP853 reconstruction with raw optical nodes and age moment."""
import contextlib,io,json,math,runpy,sys
from math import exp,tanh
from pathlib import Path
import numpy as np
from scipy.optimize import brentq
here=Path(__file__).resolve().parent
write='--check' not in sys.argv
if write: sys.argv.append('--check')
with contextlib.redirect_stdout(io.StringIO()):
    optics=runpy.run_path(str(here/'optics.py'))
    sunrise=runpy.run_path(str(here.parent/'sunrise/oracle.py'))
n=sunrise['r0']
r=n['r']
tf=r.tf
prior=sunrise['obj']
layer_start=n['y'][3:13].copy()
for c in n['fine']: layer_start+=c['values'][3:13]
for c in prior['clocks']: layer_start+=c[3:13]
def residual(k):
    t = k - tf
    ice = 611.15 * exp(22.452*t/(272.55+t))
    vapor = p*q/(.622+.378*q)
    diffusivity = 2.06e-5*(air/tf)**1.75
    latent = 1000*(2834.1-.29*t-.004*t*t)
    return (.01801528/8.31441*(ice/k-vapor/air)
            + (.000063*air+.00673)*(k-air)/(diffusivity*latent))

def run(step):
    global air,p,q
    y=np.r_[prior['mass'],prior['heat'],prior['clocks'][-1][2],layer_start,
            np.zeros(22),prior['mass']*prior['age']]
    r.f=prior['fraction']
    out=[]
    for h,(solar,bare) in enumerate(optics['nodes'],14):
        air,q,u,v,p,rate,lw,*sw=map(float,n['rows'][h-1].split())
        r.air,r.q,r.p,r.lw=air,q,p,lw
        ustar=.4*math.hypot(u,v)/math.log(1000)
        transfer=p/(287.05*air)*ustar
        r.bare=transfer*.4/.13*(.01*ustar/1.5e-5)**(-.45)
        r.sn=transfer*r.f*.4/math.log(1000)
        sky=r.emit((lw/r.sigma)**.25)
        r.pair=np.array([np.einsum('i,ijk->jk',r.f*(sky-r.emit(t)),r.raw) for t in r.ts])
        def rhs(t,y):
            dy=n['rhs'](t,np.r_[y[:33],y[-1]])
            assert dy[0]<0
            a,b=(r.bm(y[0]/r.f)@solar)*r.f/tanh(.0125)
            b+=bare
            assert min(a,b)>0 and a+b<sum(sw)
            dy[1]+=a
            dy[2]+=b
            return np.r_[dy[:33],a,b,dy[-1]]
        temp=brentq(residual,250.,tf,xtol=1e-13)
        amount=rate*3600
        donor=amount*2106*(temp-tf)
        clocks=[]
        for i in range(2):
            y[13:-1]=0
            before=y.copy()
            trial=r.solve_ivp(rhs,(0,1800),y,method='DOP853',atol=1e-15,rtol=3e-13,max_step=step)
            assert trial.success and trial.t[-1]==1800.
            y=trial.y[:,-1].copy()
            if i:
                y[0]+=amount
                y[1]+=donor
                r.f=1-(1-r.f)*(1-tanh(.1*amount))
            assert 4<=y[0]/r.f<=11 and y[1]<0
            assert abs(y[0]-before[0]+y[13]-i*amount)<1e-9
            assert abs(sum(y[1:13]-before[1:13])-sum(y[15:20])-sum(y[33:35])-i*donor)<1e-6
            state=y.copy()
            state[3:13]-=before[3:13]
            state[-1]/=state[0]
            clocks.append(state.tolist())
        out.append(dict(hour=h,clocks=clocks,temp=temp,amount=amount,donor=donor,fraction=r.f))
    return out
coarse,fine=run(10.),run(3.)
for a,b in zip(coarse,fine,strict=True):
    diff=abs(np.array(a['clocks'])-np.array(b['clocks']))
    print('hour, max refinement, max mass or age',b['hour'],diff.max(),diff[:,[0,13,14,35]].max())
    assert diff.max()<=1e-6 and diff[:,[0,13,14,35]].max()<=1e-9
    for y in b['clocks']:
        print('ice, H, snow K, litter K, loss, SW snow, SW litter, age',*y[:2],tf+y[1]/(2100*y[0]),tf+y[2]/2600.1,y[13],*y[33:])
    print('endpoint receipt, T, H, cover',b['amount'],b['temp'],b['donor'],b['fraction'])
path=here/'oracle.json'
if write: path.write_text(json.dumps(fine,indent=2)+'\n')
else: assert fine==json.loads(path.read_text())
