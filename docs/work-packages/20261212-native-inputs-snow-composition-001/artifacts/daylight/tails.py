"""Passive out-of-band LW exchange bound using the Planck dimensionless integral."""
from math import exp,pi,tanh
from scipy.integrate import quad
sigma=5.6703744191844294e-8
def omitted(t):
    u=6.62607015e-34*299792458/(1.380649e-23*t)
    def integrand(x):
        return x**3*exp(-x)/(1-exp(-x))
    ir=quad(integrand,0,u/.001,epsabs=1e-18)[0]
    short=quad(integrand,u/2.5e-6,float('inf'),epsabs=1e-18)[0]
    return 15*sigma*t**4*(ir+short)/pi**4
sky=(201.2/sigma)**.25
# Use tile mass times 0.1 in the same order as the cover law.
f=tanh(.1*.0036)
for rate in (2e-7,4e-7,4e-7,4e-7):
    f=1-(1-f)*(1-tanh(.1*(rate*3600)))
# Clock 31 uses the cover carried from 15 UTC. Its new deposit enters
# at the right endpoint, after the last positive-duration solve.
final=1-(1-f)*(1-tanh(.1*(2e-6*3600)))
assert sky<265 and 0<f<final<1
for label,cover in [('maximum during solves',f),('including 16 UTC endpoint',final)]:
    external=cover*(omitted(320)-omitted(sky))
    internal=cover*(omitted(320)-omitted(265))
    print(label,'cover',cover)
    print('external and internal W/m2',external,internal)
    print('maximum omitted energy per receiver J/m2',1800*(external+internal))
