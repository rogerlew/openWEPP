"""Full Legendre expansion of the scalar Mie phase density. No delta scaling."""
import math
from pathlib import Path
import sys

import miepython
import numpy as np
from numpy.polynomial.legendre import legvander
from scipy.fft import dct
from scipy.special import roots_legendre

HERE=Path(__file__).resolve().parent
original_path=sys.path.copy()
sys.path.insert(0,str(HERE.parent/'angular'))
from phase import Phase, ICE_TABLE, _linear
sys.path[:]=original_path


class InvalidMaterial(ValueError):
    pass


def fejer(count):
    k=np.arange(count,dtype=float)
    coeff=np.zeros(count)
    coeff[::2]=2/(1-k[::2]**2)
    return np.cos((k+.5)*math.pi/count), dct(coeff,type=3)/count


def moments(radius,wave,qsca,g):
    if not (radius in (54.526,100.,300.,1000.) and wave in (8,10,12,15,20,30,50)
            and 0<qsca<math.inf and -1<=g<=1):
        raise InvalidMaterial('dry grid')
    n,k=_linear(ICE_TABLE,wave)
    m=complex(n,-k)
    x=2*math.pi*radius/wave
    _,scattering,_,asymmetry=miepython.efficiencies(m,2*radius,wave)
    if (scattering,asymmetry)!=(qsca,g):
        raise InvalidMaterial('Mie custody')
    degree=2*len(miepython.coefficients(m,x)[0])
    mu,weights=fejer(2*degree+2)
    rho=2*math.pi*miepython.i_unpolarized(m,x,mu,norm='one')
    if not np.all(rho>=0):
        raise InvalidMaterial('phase density')
    values=legvander(mu,degree).T@(rho*weights)
    if not (abs(values[0]-1)<=1e-8 and abs(values[1]-g)<=1e-8):
        raise InvalidMaterial(('phase moments',values[:2],g))
    return values


def cdf_check(radius,wave,qsca,g,beta,values):
    largest=0.
    for level in (0,1):
        sample=Phase(radius,wave,qsca,g,beta,level)
        prob=np.diff(sample.cdf,prepend=0.)/sample.cdf[-1]
        diffs=legvander(np.cos(sample.centers),16).T@prob-values[:17]
        err=float(np.max(abs(diffs)))
        if not err<=1e-8:
            raise InvalidMaterial(('CDF moments',err))
        largest=max(largest,err)
    return largest


def directions(values,n):
    if (values.ndim!=1 or not 1<=len(values)<=2*n or not abs(values[0]-1)<=1e-8
            or not np.all(np.abs(values[1:])<=1)):
        raise InvalidMaterial('angular support')
    nodes,weights=roots_legendre(n)
    mu=(nodes+1)/2
    weights=weights/2
    poly=legvander(mu,len(values)-1)
    factors=values*(np.arange(len(values))+.5)
    even=(poly[:,::2]*factors[::2])@poly[:,::2].T
    odd=(poly[:,1::2]*factors[1::2])@poly[:,1::2].T
    same=even+odd
    across=even-odd
    if not (np.all(same>=0) and np.all(across>=0)):
        raise InvalidMaterial(('negative kernel',same.min(),across.min()))
    error=np.max(abs((same+across)@weights-1))
    if not error<=1e-8:
        raise InvalidMaterial(('angular normalization',error))
    return mu,weights,np.block([[same,across],[across,same]])


if __name__=='__main__':
    import json
    import hashlib
    raw=(HERE.parent/'history/thermal1/projected.json').read_bytes()
    if hashlib.sha256(raw).hexdigest()!='43936ad11f7f8694799a62fb9b541d76a4800f0a98bdcf1b8b8899db7addaf09':
        raise InvalidMaterial('source')
    for row in json.loads(raw):
        if float(row['mass_kg_m2'])!=0:
            continue
        args=[float(row[k]) for k in ('radius_um','wavelength_um','Qsca','g')]
        values=moments(*args)
        cdf=cdf_check(*args,float(row['beta']),values)
        for factor in (1,2):
            order=max(64,len(values)//2+2)*factor
            mu,w,K=directions(values,order)
            print(*args[:2],order,cdf,float(abs(values[0]-1)),float(abs(values[1]-args[-1])),
                  float(K.min()),float(max(abs(K@np.tile(w,2)-1))),flush=True)
