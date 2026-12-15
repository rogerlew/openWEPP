"""Independent DOP853 integration in remaining covered mass using raw transport."""
import json,sys
from math import exp, log10, log, tanh, cos, pi, hypot
from pathlib import Path
import numpy as np
from scipy.integrate import solve_ivp
from scipy.interpolate import BarycentricInterpolator
HERE=Path(__file__).resolve().parent.parent/'carry'
sys.path.insert(0,str(HERE.parent/'melt'))
from clock_reference import cv,res,sw,transfer,air,p,q,u,v,lw
line=json.loads((HERE.parent/'resolved/prefix.jsonl').read_text())
h0,f,B0,L0,T0=line[:5]
assert B0==0 and abs(L0/2600.1+273.15-T0)<1e-12
temp=np.array(line[5::3])
sigma=5.6703744191844294e-8
cold=273.15
Lf=333600.
old=json.loads((HERE.parent/'remap/first.json').read_text())[:38]
S0,B0,L0=old[1],old[3],old[4]
temp=temp+old[5:15]/cv
fref=f
history=.125/(.5*(cos(pi*(1-f)**.125)+1))+.125+old[15]+old[16]
f=1-(np.arccos(2*S0/min(history,2000)-1)/pi)**8
air,q,u,v,p,rain,lw,b,d,n,z=map(float,(HERE.parent/'june/point.txt').read_text().splitlines()[-23].split())
assert rain==0 and lw==327.4
sw=.9*(b+d)+.82*(n+z)
wind=hypot(u,v)
ustar=.4*wind/log(1000)
transfer=p/(287.05*air)*ustar*.4/.13*(.01*ustar/1.5e-5)**(-.45)
hv=Lf+2501000+1846*(air-cold)
sn=f*p/(287.05*air)*wind*(.4/log(1000))**2
def init():
    with np.load(HERE/'thermal.npz') as d:
        mass=d['mass']
        raw=d['result'][:,1,:,:3].copy()
        wave,w=d['nodes'].T
    wave=wave*1e-6
    def emit(t):
        return 2*pi*6.62607015e-34*299792458**2*w*1e-6/wave**5/np.expm1(6.62607015e-34*299792458/(wave*1.380649e-23*t))
    raw[:,:,1]-=.96
    ts=292.5+27.5*np.cos(np.arange(25)*pi/24)
    # Barycentric evaluation on covered mass and a separate higher temperature order.
    sky=emit((lw/sigma)**.25)
    pair=np.array([np.einsum('i,ijk->jk',f*(sky-emit(t)),raw) for t in ts])
    bm=BarycentricInterpolator(mass,np.eye(len(mass)),rng=8)
    bt=BarycentricInterpolator(ts,np.eye(len(ts)),rng=9)
    solar=np.load(HERE/'solar.npy')
    def radiation(m,s,l):
        assert 1<=m<=3 and 265<=s<=320 and 265<=l<=320,(m,s,l)
        basis=bm(m)
        val=np.einsum('ijk,j->ik',pair,basis)
        a,_,c=bt(s)@val
        _,b,d=bt(l)@val
        x,y=basis@solar*(f/fref)
        return x,a+c-d,sw+y,.96*(lw-sigma*l**4)+b+d-c
    return radiation
def saturation(t,ice):
    ln=9.550426-5723.265/t+3.53068*log(t)-.00728332*t if ice else (
        54.842763-6763.22/t-4.210*log(t)+.000367*t+tanh(.0415*(t-218.8))*(53.878-1331.22/t-9.44523*log(t)+.014025*t))
    return .622*exp(ln)/(p-.378*exp(ln))
def conductivity(t):
    r=273.16/(t+.01)
    es=610.71*10**(-9.09718*(r-1)-3.56654*log10(r)+.876793*(1-1/r))
    ls=2.5e6-2955.73*(t-cold)+333600+166.67*(cold-t)
    return 4.186798188*.0077*.025**2+ls*.65*101324.6/p/r**14*1e-4*18.0153/28.9644*es/(p-es)
def run(rad,maxstep):
    def rhs(t,y,heating):
        S,H,B,L=y[:4]
        layers=temp+y[4:14]/cv
        s=cold+H/(2100*S) if heating else cold
        l=cold+(L-Lf*B)/(2600.1+4218*B)
        assert l>cold and 0<=B<3.6 and min(layers)>cold
        x,a,z,b=rad(S/f,s,l)
        kl=.1+.001*B
        G=2*f*(l-s)/(.03/kl+S/f/25/conductivity(s))
        faces=np.r_[(l-layers[0])/(.03/kl+res[0]),2*(layers[:-1]-layers[1:])/(res[:-1]+res[1:]),0.]
        snow=sn*(q-saturation(s,heating))
        sens=sn*1004.64*(air-s)
        Q=x+a+sens+snow*hv+G
        assert snow>0 and Q>0
        drainage=0. if heating else Q/Lf
        vapor_pressure=saturation(l,False)
        avail=.5*(1-cos(pi*B/3.6))
        E=transfer*(1-f)*(q-(avail*vapor_pressure if q<avail*vapor_pressure else vapor_pressure if q>vapor_pressure else q))
        V=E*(hv if E>0 else Lf+2501000+1846*(l-cold))
        bare=(1-f)*transfer*1004.64*(air-l)
        return np.r_[snow-drainage,Q if heating else 0.,E+drainage,z+b+bare+V+drainage*Lf-G-faces[0],-np.diff(faces),
          snow if heating else 0.,0. if heating else snow,drainage,x,a,sens,snow*hv,z,b,bare,V,E,G,faces[:10]]
    # Integrate downwards with remaining covered mass as independent variable.
    def by_mass(m,y):
        r=rhs(y[0],np.r_[m*f,y[1:]],False)
        assert r[0]<0
        return np.r_[1.,r[1:]]*(f/r[0])
    options=dict(method='DOP853',rtol=3e-13,atol=1e-14,max_step=maxstep)
    b=solve_ivp(by_mass,(S0/f,1.),np.r_[0.,0.,B0,L0,np.zeros(33)],**options)
    assert b.success and b.t[-1]==1.
    t=b.y[0,-1]
    assert 0<t<1800 and b.y[3,-1]>Lf*(b.y[2,-1]+f)
    return np.r_[t,f,b.y[1:,-1]]
if __name__=='__main__':
    rad=init()
    a=run(rad,.05)
    b=run(rad,.01)
    err=abs(a-b)
    print('f, initial and terminal covered mass',f,S0/f,b[1]/f)
    print('max refined change',err.max(),'event vector',b)
    assert err.max()<1e-6 and max(err[[1,3,15,16,17,26]])<1e-9
    (HERE.parent/'remap/second.json').write_text(json.dumps(b.tolist())+'\n')
