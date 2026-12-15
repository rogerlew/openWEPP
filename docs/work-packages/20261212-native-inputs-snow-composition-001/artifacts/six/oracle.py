"""Time integration from the independently solved 05:30 state and a separate root solve."""
from math import exp, tanh
from pathlib import Path
import json
import sys
import numpy as np
from scipy.optimize import brentq

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent / 'night'))
from reference import rhs, solve_ivp, tf, air, p, q, rate, f

def residual(k):
    t = k - tf
    ice = 611.15 * exp(22.452*t/(272.55+t))
    vapor = p*q/(.622+.378*q)
    diffusivity = 2.06e-5*(air/tf)**1.75
    latent = 1000*(2834.1-.29*t-.004*t*t)
    return (.01801528/8.31441*(ice/k-vapor/air)
            + (.000063*air+.00673)*(k-air)/(diffusivity*latent))

start = np.array(json.loads((here.parent/'night/reference.json').read_bytes()))
def run(step):
    result = solve_ivp(rhs, (1800,3600), start, method='DOP853', atol=1e-14,
                       rtol=3e-13, max_step=step)
    assert result.success and result.t[-1] == 3600.
    end = result.y[:,-1].copy()
    end[3:] -= start[3:]
    return end

coarse, fine = run(10.), run(3.)
err = abs(coarse-fine)
assert err.max()<1e-6 and err[[0,13,14]].max()<1e-9
print('max refinement difference',err.max())
temp = brentq(residual,250.,tf,xtol=1e-13)
assert abs(residual(temp)) < 1e-12
amount = rate*3600
donor = amount*2106*(temp-tf)
mass = fine[0]+amount
heat = fine[1]+donor
cover = f+(1-f)*tanh(.1*amount)
assert 1e-6 < cover < 1 and 4 < mass/cover < 11
age = fine[0]/mass/24
output = dict(second=fine.tolist(), temperature_k=temp, mass_in=amount, heat_in=donor,
              mass=mass, heat=heat, ice_k=tf+heat/(2100*mass), fraction=cover, age=age)
print('pre-deposit mass, heat',*fine[:2])
print({k:v for k,v in output.items() if k!='second'})
path = here/'oracle.json'
if '--check' in sys.argv:
    assert json.loads(path.read_text())==output
else:
    path.write_text(json.dumps(output,indent=2)+'\n')
