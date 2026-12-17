"""Discrete sampling of the registered dry sphere phase law for validation only."""
from functools import lru_cache
import math
from pathlib import Path
import sys

import miepython
import numpy as np
from scipy.fft import dct

sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'solar'))
from finite_optics import ICE_TABLE, _linear


class InvalidPhase(ValueError):
    pass


@lru_cache(maxsize=28)
def coefficients(radius,wave,qsca):
    n,k=_linear(ICE_TABLE,wave)
    m=complex(n,-k)
    x=2*math.pi*radius/wave
    if not math.isclose(miepython.efficiencies(m,2*radius,wave)[1],qsca,rel_tol=1e-14):
        raise InvalidPhase('scattering efficiency')
    size=2*len(miepython.coefficients(m,x)[0])+2
    angles=math.pi*(np.arange(size)+.5)/size
    intensities=2*math.pi*miepython.i_unpolarized(m,x,np.cos(angles),norm='one')
    # DCT II returns twice each sum. DCT I doubles its interior coefficients.
    return dct(intensities,type=2)/(2*size)


class Phase:
    def __init__(self,radius_um,wave_um,qsca,g,beta,refinement):
        if (radius_um not in (54.526,100,300,1000) or wave_um not in (8,10,12,15,20,30,50)
            or not 0<qsca<math.inf or not -1<=g<=1 or not 0<=beta<=1 or refinement not in (0,1)):
            raise InvalidPhase('material domain')
        bins=131072<<refinement
        coeff=coefficients(radius_um,wave_um,qsca)
        theta=np.linspace(0,math.pi,2*bins+1)
        density=dct(coeff,type=1,n=len(theta))*np.sin(theta)
        if not np.all(density>=0):
            raise InvalidPhase('density')
        weights=(density[:-2:2]+4*density[1::2]+density[2::2])*(math.pi/(6*bins))
        self.cdf=weights.cumsum()
        self.centers=theta[1::2].copy()
        if not (self.cdf[0]>0 and np.all(np.diff(self.cdf)>0)):
            raise InvalidPhase('nonmonotone angular weights')
        self.errors=[float(self.cdf[-1]-1),float((weights@np.cos(self.centers))/self.cdf[-1]-g),
                     float(weights@(self.centers/math.pi)/self.cdf[-1]-beta)]
        if not all(abs(x)<=1e-8 for x in self.errors):
            raise InvalidPhase(('moments',self.errors))

    def sample(self,rng,count):
        target=rng.random(count)*self.cdf[-1]
        # Left insertion includes a last-bit endpoint in the final cell.
        return self.centers[np.searchsorted(self.cdf,target)]
