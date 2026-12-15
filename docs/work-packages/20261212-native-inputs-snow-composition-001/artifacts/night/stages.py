"""Inspect the very first coarse trial against the independent physical rates."""
from reference import np,tf,snow,initial,rhs,solve_ivp
y=np.r_[snow['mass_kg_m2'],snow['enthalpy_j_m2'],initial['litter'][1],np.zeros(28)]
def gap(z):
    return z[2]/2600.1-z[1]/(2100*z[0])
for n in [32,64,128]:
    dt=1800/n
    a=y
    b=y+rhs(0,a)*dt/2
    c=y+rhs(dt/2,b)*dt/2
    d=y+rhs(dt/2,c)*dt
    print('dt seconds',dt,'litter minus snow K at trial stages',*(float(gap(z)) for z in [a,b,c,d]))
r=solve_ivp(rhs,(0,1800),y,method='DOP853',atol=1e-14,rtol=3e-13,max_step=3,dense_output=True)
assert r.success
diff=gap(r.sol(np.arange(1801)))
print('minimum gap K on 1 s mesh',min(diff),'at',np.argmin(diff))
