"""Independent time-domain midpoint integration with terminal bisection."""
from pathlib import Path
from math import exp,tanh,hypot,log,log10,pi,sqrt
import json,hashlib
import numpy as np
from scipy.interpolate import BarycentricInterpolator

HERE=Path(__file__).resolve().parent
SOURCE=HERE.parents[2]/"20261210-native-ground-default-adoption-001/inputs/data-review/rme-owner-20261211/douglas-fir-nrp1-selected-inputs.json"
assert hashlib.sha256(SOURCE.read_bytes()).hexdigest()=="bf805cb3be568720ab1ccad0fef7783377785f40ff31dd3a37f120ec8cdae929"
data=json.loads(SOURCE.read_text())['rows']
soil=[]
T=273.15
bounds=[0.,.1,.4,1.,2.]
ts=[float(line.split()[-1]) for line in (HERE.parents[1]/'inputs/summer/first.log').read_text().splitlines() if ':TSOIL:' in line]
assert len(ts)==4
top=0.
for r in data:
    s,c=[float(r[k])/100 for k in ('%Sand','%Clay')]
    gravel=float(r['%Coarse Fraction by Volume (cm3/cm3 x 100)'])/100
    om=float(r[' %Soil Organic Material by Weight (g SOM/g Soil x100)'])
    z=float(r['Horizon Depth (m)'])
    a=.299-.251*s+.195*c+.011*om+.006*s*om-.027*c*om+.452*s*c
    capacity=1.283*a*a+.626*a-.015
    p=capacity+1.636*(.078+.278*s+.034*c+.022*om-.018*s*om-.027*c*om-.584*s*c)-.064-.097*s
    por=p*(1-gravel)
    frac=float(r['Total Sample Soil Organic Carbon (kg C/m2)'])/(130*z)
    solid=(1-frac)*(2.128e6*s+2.385e6*c)/(s+c)+2.5e6*frac
    cv=z*((1-por)*solid+4218000*capacity*(1-gravel))
    km=(1-frac)*(8.8*s+2.92*c)/(s+c)+.25*frac
    rho=2700*(1-por)
    kd=(1-frac)*(.135*rho+64.7)/(2700-.947*rho)+frac*.05
    k=kd+(1+log10(capacity/p))*(km**(1-por)*.57**por-kd)
    bottom=top+z
    initial=sum((min(bottom,v)-min(bottom,u)-min(top,v)+min(top,u))*t for u,v,t in zip(bounds,bounds[1:],ts))/z
    soil.append((cv,z/k,initial))
    top=bottom
assert len(soil)==10 and abs(top-1.42)<1e-14
cv,res,initial=np.array(soil).T
air,q,u,v,p,rain,lw,b,d,n,f=map(float,(HERE.parent/'june/point.txt').read_text().splitlines()[-24].split())
assert rain==0 and lw==369.2
sw=.9*(b+d)+.82*(n+f)
long=.96*(lw-5.6703744191844294e-8*T**4)
es=exp(54.842763-6763.22/T-4.210*log(T)+.000367*T+tanh(.0415*(T-218.8))*(53.878-1331.22/T-9.44523*log(T)+.014025*T))
ustar=.4*hypot(u,v)/log(1000)
transfer=p/(287.05*air)*ustar*.4/.13*(.01*ustar/1.5e-5)**(-.45)
cond=transfer*(q-.622*es/(p-.378*es))
sensible=transfer*1004.64*(T-air)
vapor=cond*(333600+2501000+1846*(air-T))
assert cond>0

def simulation(s0,N,radiation):
    # State is residual ice and ten separately accumulated soil heat increments.
    def rate(time,state):
        ice=state[0]
        assert 0<ice<=s0
        liquid=cond*time+s0-ice
        temp=initial+state[1:]/cv
        faces=np.zeros(11)
        faces[0]=(T-temp[0])/(.03/(.1+.001*liquid)+res[0])
        faces[1:-1]=2*(temp[:-1]-temp[1:])/(res[:-1]+res[1:])
        power=sw+long+ice*radiation(sqrt(ice/.001))-faces[0]+vapor-sensible
        return np.r_[cond-power/333600,faces[:-1]-faces[1:]]
    state=np.r_[s0,np.zeros(10)]
    h=-s0/rate(0,state)[0]/N
    time=0.
    def trial(dt):
        mid=state+rate(time,state)*(.5*dt)
        return None if mid[0]<=0 else state+dt*rate(time+.5*dt,mid)
    for _ in range(2*N):
        nxt=trial(h)
        if nxt is None or nxt[0]<=0:
            break
        time+=h
        state=nxt
    else: raise ValueError("no crossing")
    lo,hi=0.,h
    while hi-lo>1e-13:
        dt=(lo+hi)/2
        candidate=trial(dt)
        if candidate is None or candidate[0]<=0: hi=dt
        else: lo=dt
    # Approach from the positive side without evaluating past the event.
    return np.r_[time+lo,trial(lo)[1:]]

if __name__=='__main__':
    ds=np.load(HERE/'integrated.npz')
    m=ds['mass'][1:]
    changes=ds['result'].sum(axis=0)[1,1:,:2].sum(axis=1)+np.load(HERE/'solar.npy')[1:].sum(axis=1)
    poly=BarycentricInterpolator(np.sqrt(m/.001),changes/m,rng=213)
    print('external rates cond, sensible, vapor, sw, lw',cond,sensible,vapor,sw,long)
    for m0 in (.001,.000321,1e-6):
        a=simulation(m0,128,poly)
        b=simulation(m0,512,poly)
        print(m0,'time',b[0],'soil_J',*b[1:],'refine',abs(b-a).max())
        assert abs(b[0]-a[0])<1e-9 and abs(b[1:]-a[1:]).max()<1e-6
