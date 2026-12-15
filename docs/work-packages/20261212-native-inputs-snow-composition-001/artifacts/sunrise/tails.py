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
sky=(200.0/sigma)**.25
f=1-(1-tanh(.1*2e-7*3600))*(1-tanh(.1*.0036))
# Each factor is bounded by 1. Planck emission increases with temperature.
# Bound both sky-to-material and material-to-material pairs independently.
assert sky<265
external=f*(omitted(320)-omitted(sky))
internal=f*(omitted(320)-omitted(265))
print('external and internal W/m2',external,internal)
print('maximum omitted energy per receiver J/m2',1800*(external+internal))
