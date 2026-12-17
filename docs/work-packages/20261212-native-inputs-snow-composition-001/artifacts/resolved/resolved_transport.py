"""Extend the retained sphere transport to positive, in-table quadrature nodes."""
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import json
import math
import sys

import miepython
import numpy as np
from numpy.polynomial.legendre import legvander
from scipy.special import roots_legendre

BASE = Path(__file__).resolve().parents[1]
sys.path.insert(0,str(BASE/'ordinates'))
from optics import fejer, directions, ICE_TABLE, _linear
from slab import Slab

MASS=(0.,1e-12,1e-9,1e-6,.001,.1)
LINES=(8.,10.,12.,15.,20.,30.,50.)
FIELDS=('R','loss','A','T_face','R_face','boundary_error','face_error',
        'scaled_error','eigen_pair_error','reflection_error','transmission_error')


class TransportError(ValueError):
    pass


def require(test,label):
    if not test:
        raise TransportError(label)


def panels():
    _linear(ICE_TABLE,1000.)
    knots=[float(s.split()[0]) for s in ICE_TABLE.read_text().splitlines() if s.strip()]
    knots=[w for w in knots if 2.5<=w<1000]+[1000.]
    require(knots[0]==2.5 and len(knots)==215,'ice support')
    for a,b in zip(knots,knots[1:]):
        count=math.ceil(max((b-a)/(.1*a),100*math.pi*(1/a-1/b)))
        require(count>0,'knot order')
        edges=np.linspace(a,b,count+1)
        yield from zip(edges,edges[1:])


def rule(order):
    require(order in (8,16),'order')
    x,w=roots_legendre(order)
    return np.array([((a+b)/2+(b-a)/2*u,(b-a)/2*v)
                     for a,b in panels() for u,v in zip(x,w,strict=True)])


def solve(wave):
    require(2.5<=wave<=1000,'wavelength')
    n,k=_linear(ICE_TABLE,wave)
    m=complex(n,-k)
    x=200*math.pi/wave
    ext,sca,_,g=miepython.efficiencies(m,200.,wave)
    require(0<sca<ext<math.inf and -1<=g<=1,'material')
    degree=2*len(miepython.coefficients(m,x)[0])
    u,w=fejer(2*degree+2)
    density=2*math.pi*miepython.i_unpolarized(m,x,u,norm='one')
    require(np.all(density>=0),'phase')
    beta=legvander(u,degree).T@(density*w)
    phase=max(abs(beta[0]-1),abs(beta[1]-g))
    require(phase<=1e-8,'moments')
    levels=[]
    metadata=[wave,ext,sca,g,phase]
    for level in range(2):
        order=max(64,degree//2+2)*2**level
        mu,weights,kernel=directions(beta,order)
        metadata.extend([order,max(abs(kernel@np.tile(weights,2)-1))])
        slab=Slab(mu,weights,kernel,sca/ext)
        rows=[]
        for mass in MASS:
            depth=3*mass*ext/(4*917*1e-4*.4)
            result=slab.solve(depth)
            require(0<=result['R_face']<=1 and 0<=result['T_face']<=1 and result['R_face']+result['T_face']<=1,'passive faces')
            rows.append([result[f] for f in FIELDS])
        levels.append(rows)
    return metadata,levels


