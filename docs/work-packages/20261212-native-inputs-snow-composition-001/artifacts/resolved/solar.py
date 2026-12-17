"""Five-band response, on covered mass nodes and one RME tile fraction."""
import numpy as np
from pathlib import Path
import dry_bands
from dry_boundary import M,weights,optics,ALPHA,unit_response,mp,hours
mp.mp.dps=100
HERE=Path(__file__).resolve().parent
f=dry_bands.cover=M(float(np.tanh(.0125)))
mu=M(.503230284455169)
flux=next(hours(HERE.parent/'custody/export.log'))
props=list(optics())
w=list(weights())
def solar(m):
    snow=floor=M(0)
    for j,q in enumerate(flux):
        bands=props[j%2][:1] if j<2 else props[j%2][1:]
        for c,u in zip(bands,[1] if j<2 else w[j%2],strict=True):
            s,l,r=unit_response(c,M(float(m))*f,j%2==0,mu if j%2==0 else M(1),ALPHA[j])
            assert abs(s+l+r)<M('1e-40')
            snow+=s*u*q
            floor+=l*u*q
    return [float(snow),float(floor)]
if __name__=='__main__':
    m=7.5+3.5*np.cos(np.arange(33)*np.pi/32)
    pairs=np.array([solar(v) for v in m])
    print(f,mu,pairs[[0,16,32]])
    np.save(HERE/'solar.npy',pairs)
