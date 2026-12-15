"""Time-domain check of the first May snow clock using retained spectral factors."""
import json, sys
from pathlib import Path
from math import exp, log10, log, pi, hypot
import numpy as np
from scipy.interpolate import BarycentricInterpolator
from scipy.integrate import solve_ivp
here = Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'melt'))
from clock_reference import cv,res

a=json.loads((here.parent/'may/arrival.json').read_text())
snow=a['snow']
f=snow['cover_fraction']
initial=a['hours'][-1]['post']
soil=np.array(initial['soil'])[:,2]
tf=273.15
sigma=5.6703744191844294e-8
air,q,u,v,p,rate,lw,*sw=map(float,(here.parent/'snow-input/point.txt').read_text().splitlines()[5].split())
assert not any(sw) and lw==213.7
ustar=.4*hypot(u,v)/log(1000)
transfer=p/(287.05*air)*ustar
bare=transfer*.4/.13*(.01*ustar/1.5e-5)**(-.45)
sn=transfer*f*.4/log(1000)
with np.load(here.parent/'resolved/thermal.npz') as d:
    mass=d['mass']
    raw=d['result'][:,1,:,:3].copy()
    wave,w=d['nodes'].T
wave=wave*1e-6
def emit(t):
    return 2*pi*6.62607015e-34*299792458**2*w*1e-6/wave**5/np.expm1(6.62607015e-34*299792458/(wave*1.380649e-23*t))
raw[:,:,1]-=.96
ts=292.5+27.5*np.cos(np.arange(25)*pi/24)
sky=emit((lw/sigma)**.25)
pair=np.array([np.einsum('i,ijk->jk',f*(sky-emit(t)),raw) for t in ts])
bm=BarycentricInterpolator(mass,np.eye(len(mass)),rng=8)
bt=BarycentricInterpolator(ts,np.eye(len(ts)),rng=9)
def radiation(m,s,l):
    assert 4<=m<=11 and 265<=s<=320 and 265<=l<=320,(m,s,l)
    val=np.einsum('ijk,j->ik',pair,bm(m))
    a,_,c=bt(s)@val
    _,b,d=bt(l)@val
    return a+c-d,.96*(lw-sigma*l**4)+b+d-c
def saturation(t):
    ln=9.550426-5723.265/t+3.53068*log(t)-.00728332*t
    return .622*exp(ln)/(p-.378*exp(ln))
def conductivity(t):
    r=273.16/(t+.01)
    es=610.71*10**(-9.09718*(r-1)-3.56654*log10(r)+.876793*(1-1/r))
    ls=2.5e6-2955.73*(t-tf)+333600+166.67*(tf-t)
    return 4.186798188*.0077*.1**2+ls*.65*101324.6/p/r**14*1e-4*18.0153/28.9644*es/(p-es)
def rhs(t,y):
    S,H,L=y[:3]
    layers=soil+y[3:13]/cv
    s=tf+H/(2100*S)
    l=tf+L/2600.1
    assert min(layers)>tf and s<tf and q<saturation(l),(t,s,l,q,saturation(l))
    assert q<saturation(s) and l>=s,(t,q,s,l)
    a,b=radiation(S/f,s,l)
    G=2*f*(l-s)/(.3+S/f/100/conductivity(s))
    faces=np.r_[(l-layers[0])/(.3+res[0]),2*(layers[:-1]-layers[1:])/(res[:-1]+res[1:]),0.]
    vapor=sn*(q-saturation(s))
    sens=sn*1004.64*(air-s)
    hv=333600+2501000+1846*((s if vapor<0 else air)-tf)
    sensible=(1-f)*bare*1004.64*(air-l)
    return np.r_[vapor,a+sens+vapor*hv+G,b+sensible-G-faces[0],-np.diff(faces),
                 max(0,-vapor),max(0,vapor),a,sens,vapor*hv,b,sensible,G,faces[:10]]
def run(step):
    y=np.r_[snow['mass_kg_m2'],snow['enthalpy_j_m2'],initial['litter'][1],np.zeros(28)]
    result=solve_ivp(rhs,(0,1800),y,method='DOP853',atol=1e-14,rtol=3e-13,max_step=step)
    assert result.success and result.t[-1]==1800
    print('step',step,'snow K',tf+result.y[1,-1]/(2100*result.y[0,-1]),'litter K',tf+result.y[2,-1]/2600.1)
    return result.y[:,-1]
if __name__=='__main__':
    one,two=run(10.),run(3.)
    print('max refinement change',abs(one-two).max(),two)
    assert abs(one-two).max()<1e-6 and abs(one-two)[[0,13,14]].max()<1e-9
    if '--check' in sys.argv:
        assert two.tolist()==json.loads((here/'reference.json').read_bytes())
    else:
        (here/'reference.json').write_text(json.dumps(two.tolist())+'\n')
