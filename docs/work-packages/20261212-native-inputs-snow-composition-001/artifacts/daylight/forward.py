"""Conditional planning screen after 16 UTC. Stop at first dry-domain violation."""
from pathlib import Path
import json,math,sys,runpy,io,contextlib
import numpy as np
from math import exp,tanh
from scipy.optimize import brentq
here=Path(__file__).resolve().parent
assert '--check' in sys.argv
with contextlib.redirect_stdout(io.StringIO()):
    o=runpy.run_path(str(here.parent/'sunrise/optics.py'))
    n=runpy.run_path(str(here.parent/'noon/oracle.py'))
s=o['s']
r=n['r']
tf=r.tf
result=json.loads((here/'daylight.json').read_bytes())['hours'][-1]['clocks'][1]
snow=result['snow']
r.f=result['cover']['fraction']
S=snow['mass_kg_m2']
soil_delta=(np.array(result['state']['soil'])[:,2]-r.soil)*r.cv
y=np.r_[S,snow['enthalpy_j_m2'],result['state']['litter'][1],soil_delta,np.zeros(20),S*snow['age_days']]
def residual(k):
    t = k - tf
    ice = 611.15 * exp(22.452*t/(272.55+t))
    vapor = p*q/(.622+.378*q)
    diffusivity = 2.06e-5*(air/tf)**1.75
    latent = 1000*(2834.1-.29*t-.004*t*t)
    return (.01801528/8.31441*(ice/k-vapor/air)
            + (.000063*air+.00673)*(k-air)/(diffusivity*latent))

def rates(t,y):
    dy=n['rhs'](t,y)
    a,b=(r.bm(y[0]/r.f)@solar)*r.f/tanh(.0125)
    dy[1]+=a
    dy[2]+=b+bare
    return dy
for h in range(17,21):
    air,q,u,v,p,rate,lw,*sw=map(float,n['rows'][h-1].split())
    r.air,r.q,r.p,r.lw=air,q,p,lw
    ustar=.4*math.hypot(u,v)/math.log(1000)
    transfer=p/(287.05*air)*ustar
    r.bare=transfer*.4/.13*(.01*ustar/1.5e-5)**(-.45)
    r.sn=transfer*r.f*.4/math.log(1000)
    sky=r.emit((lw/r.sigma)**.25)
    r.pair=np.array([np.einsum('i,ijk->jk',r.f*(sky-r.emit(t)),r.raw) for t in r.ts])
    s.mu=o['direction'](o['site'],h-1,16)
    s.flux=list(map(s.M,sw))
    solar=np.asarray([s.solar(m) for m in r.mass])
    bare=np.dot(sw,[.9,.9,.82,.82])
    print('hour, beam cosine, initial covered mass',h,float(s.mu),y[0]/r.f)
    for part in range(2):
        y[13:-1]=0
        try:
            trial=r.solve_ivp(rates,(0,1800),y,method='DOP853',atol=1e-14,rtol=3e-13,max_step=10.)
        except AssertionError as guard:
            print('first rejected dry trial, half',part+1,guard)
            sys.exit(0)
        assert trial.success and trial.t[-1]==1800.
        y=trial.y[:,-1].copy()
        print('ice K, litter K, loss, frost',tf+y[1]/(2100*y[0]),tf+y[2]/2600.1,y[13],y[14])
    T=brentq(residual,250.,tf)
    P=rate*3600
    y[0]+=P
    y[1]+=2106*P*(T-tf)
    r.f=1-(1-r.f)*(1-tanh(.1*P))
    print('conditional dry deposit, donor K, end S/f',P,T,y[0]/r.f)
