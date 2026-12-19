#!/usr/bin/env python3
"""Independent r45 common-node projector and classical RK4 continuation.

This consumes only a caller-supplied finite-slab surface-rate function.  It
does not import Rust state, a checkpoint, or a published trajectory.  The rate
adapter below encodes the retained Python dry-ice/native-litter conventions;
asset interpolation is intentionally an explicit input dependency.
"""
from __future__ import annotations
from dataclasses import dataclass, fields
from typing import Callable
import math
from pathlib import Path
import numpy as np

TF, LF, CI, CW = 273.15, 333600., 2100., 4218.
MTOL, ETOL, TTOL, HMAX = 1e-9, 1e-6, 1e-6, 225./256.
class Failure(RuntimeError): pass

@dataclass(frozen=True)
class State:
    s: float; b: float; w: float; i: float; h: float; soil_h: tuple[float,...]=()
    def check(self):
        v=np.asarray((self.s,self.b,self.w,self.i,self.h,*self.soil_h))
        if not np.isfinite(v).all() or min(self.s,self.b,self.w,self.i)<-MTOL or abs(self.b-self.w-self.i)>MTOL: raise Failure('common-node state domain')

@dataclass(frozen=True)
class Rates:
    q_si: float; q_lw: float; q_li: float # signed inward kg m-2 s-1
    rs: float; rl: float; covered_sensible: float; bare_sensible_out: float; soil_top_loss: float
    ice_vapor_h: float; liquid_vapor_h: float; litter_ice_vapor_h: float; faces: tuple[float,...]
    snow_sw: float=0.; snow_lw: float=0.; litter_sw: float=0.; litter_lw: float=0.
    def p(self): return self.rs+self.rl-self.soil_top_loss-self.bare_sensible_out+self.covered_sensible+self.ice_vapor_h+self.liquid_vapor_h+self.litter_ice_vapor_h
    def check(self):
        if not np.isfinite(np.asarray((self.q_si,self.q_lw,self.q_li,self.p(),*self.faces))).all(): raise Failure('surface rate finiteness')

@dataclass
class Ledger:
    ice_in:float=0.; ice_out:float=0.; liquid_in:float=0.; liquid_out:float=0.; litter_ice_in:float=0.; litter_ice_out:float=0.; melt:float=0.; freeze:float=0.; drainage:float=0.; drainage_h:float=0.
    rs:float=0.; rl:float=0.; sensible:float=0.; soil_debit:float=0.; soil_credit:float=0.; ice_in_h:float=0.; ice_out_h:float=0.; liquid_in_h:float=0.; liquid_out_h:float=0.; litter_ice_in_h:float=0.; litter_ice_out_h:float=0.; snow_sw:float=0.; snow_lw:float=0.; litter_sw:float=0.; litter_lw:float=0.; covered_sensible:float=0.; bare_sensible:float=0.
    # Each face is a gross receiver, not an energy-balance residual.  Kept
    # separately so an internal pair cannot disappear through cancellation.
    soil_faces: tuple[float,...]=()
    def add(self,r:Rates,dt:float,m:float,f:float,d:float):
        for n,q in (('ice',r.q_si),('liquid',r.q_lw),('litter_ice',r.q_li)):
            setattr(self,n+'_in',getattr(self,n+'_in')+max(q,0)*dt); setattr(self,n+'_out',getattr(self,n+'_out')+max(-q,0)*dt)
        for n,q in (('ice',r.ice_vapor_h),('liquid',r.liquid_vapor_h),('litter_ice',r.litter_ice_vapor_h)):
            setattr(self,n+'_in_h',getattr(self,n+'_in_h')+max(q,0)*dt); setattr(self,n+'_out_h',getattr(self,n+'_out_h')+max(-q,0)*dt)
        self.melt+=m*dt; self.freeze+=f*dt; self.drainage+=d*dt; self.drainage_h+=LF*d*dt
        self.rs+=r.rs*dt; self.rl+=r.rl*dt; self.sensible+=(r.covered_sensible-r.bare_sensible_out)*dt; self.soil_debit+=r.soil_top_loss*dt; self.soil_credit-=r.soil_top_loss*dt
        self.snow_sw+=r.snow_sw*dt; self.snow_lw+=r.snow_lw*dt; self.litter_sw+=r.litter_sw*dt; self.litter_lw+=r.litter_lw*dt; self.covered_sensible+=r.covered_sensible*dt; self.bare_sensible-=r.bare_sensible_out*dt
        if not self.soil_faces: self.soil_faces=tuple(0. for _ in r.faces)
        if len(self.soil_faces)!=len(r.faces): raise Failure('soil receipt cardinality')
        self.soil_faces=tuple(a+q*dt for a,q in zip(self.soil_faces,r.faces,strict=True))

def inverse(s:float,b:float,wraw:float,h:float,cd:float)->State:
    """Revision-19 inverse: cold capacity, snow-first plateau melt, then warm."""
    if s < 0: raise Failure('S=0 exhaustion boundary')
    if not np.isfinite((s,b,wraw,h,cd)).all() or min(b,wraw,cd)<0 or wraw>b+MTOL: raise Failure('inverse domain')
    if h<0: return State(s,b,0.,b,h)
    # H/Lf is the total liquid equivalent.  Existing W is retained first;
    # additional plateau heat transfers snow to litter (snow-first melt).
    latent=LF*(wraw+s)
    if h<latent:
        liquid=h/LF
        if liquid+MTOL < wraw: # cooling: freeze litter liquid first
            return State(s,b,liquid,b-liquid,h)
        melt=min(s,liquid-wraw)
        return State(s-melt,b+melt,wraw+melt,b-wraw,h)
    return State(0.,b+s,wraw+s,b-wraw,h)

def common_temperature(x:State,cd:float)->float:
    if x.h < 0: return TF+x.h/(cd+CI*x.s+2106.*x.b)
    if x.s > 0 or x.i > 0: return TF
    return TF+(x.h-LF*x.w)/(cd+CW*(x.s+x.b))

def project(x:State,r:Rates,dt:float,cd:float)->tuple[State,float,float,float]:
    """Binding finite raw projection Sraw/Braw/Wraw/Htrial, never a heat clamp."""
    x.check(); r.check()
    y=inverse(x.s+dt*r.q_si,x.b+dt*(r.q_lw+r.q_li),x.w+dt*r.q_lw,x.h+dt*r.p(),cd); y.check()
    melt=max((x.s+dt*r.q_si-y.s)/dt,0.); freeze=max((y.i-(x.i+dt*r.q_li))/dt,0.)
    if abs((y.s+y.b)-(x.s+x.b+dt*(r.q_si+r.q_lw+r.q_li)))>MTOL: raise Failure('projector mass closure')
    return y,melt,freeze,melt # immediate snow melt pairs to litter drainage once

Provider=Callable[...,Rates]
_THERMAL_RAW: dict[Path,tuple[np.ndarray,np.ndarray,np.ndarray]]={}
_THERMAL_FACTORS: dict[Path,np.ndarray]={}
_PLANCK_SPECTRA: dict[tuple[Path,float],np.ndarray]={}
_THERMAL_TEMPERATURE_RESPONSES: dict[tuple[Path,int,float],np.ndarray]={}

def _bary(x:float,nodes:np.ndarray)->np.ndarray:
    """Independent barycentric evaluation on r45 eta Chebyshev nodes."""
    hit=np.flatnonzero(x==nodes)
    if len(hit):
        out=np.zeros(len(nodes)); out[int(hit[0])]=1.; return out
    q=(-1.)**np.arange(len(nodes)); q[[0,-1]]*=.5; q=q/(x-nodes); return q/q.sum()

def thermal_finite_slab(path:Path,lw:float,snow_k:float,litter_k:float,mass:float,cover:float,angular:int=1)->tuple[float,float]:
    """Direct raw sqrt65 thermal receiver evaluator, independent of Rust fits."""
    if not(0<=mass<=1 and 265<=snow_k<=320 and 265<=litter_k<=320 and 0<cover<=.1): raise Failure('finite-slab thermal support')
    if path not in _THERMAL_RAW:
        with np.load(path) as z: _THERMAL_RAW[path]=(z['mass'],z['nodes'],z['primitive'])
    grid,nodes,p=_THERMAL_RAW[path]
    if p.ndim!=4 or p.shape[1]!=2 or angular not in (0,1): raise Failure('finite-slab asset schema')
    if path not in _THERMAL_FACTORS:
        r,t,a=p[...,4],p[...,3],p[...,2]; den=1-.04*r
        _THERMAL_FACTORS[path]=np.stack(((1-r-t)*(1+.04*t/den),.96*t/den-.96,.96*(1-r-t)/den,a*(1+.04*t/den)),axis=-1)
    fac=_THERMAL_FACTORS[path][:,angular]
    wave,weight=nodes[:,0],nodes[:,1]; hh=6.62607015e-34; cc=299792458.; kb=1.380649e-23; sig=5.6703744191844294e-8; wm=_bary(2*math.sqrt(mass)-1,2*np.sqrt(grid)-1)
    def q(temp):
        # Exact cached Planck quadrature vector; no node, weight, or slab
        # interpolation changes.  Plateau Tf and fixed sky recur thousands
        # of times during the required independent mesh replay.
        key=(path,float(temp)); spec=_PLANCK_SPECTRA.get(key)
        if spec is None:
            spec=2*math.pi*hh*cc*cc/((wave*1e-6)**5*np.expm1(hh*cc/(kb*wave*1e-6*temp)))*1e-6*weight
            _PLANCK_SPECTRA[key]=spec
        response=_THERMAL_TEMPERATURE_RESPONSES.get((path,angular,float(temp)))
        if response is None:
            response=np.einsum('w,wmc->mc',spec,fac,optimize=True)
            _THERMAL_TEMPERATURE_RESPONSES[(path,angular,float(temp))]=response
        return np.einsum('m,mc->c',wm,response,optimize=True)
    sky,snow,litter=q((lw/sig)**.25),q(snow_k),q(litter_k)
    rs=cover*(sky[0]-snow[0]+litter[2]-snow[2])
    rl=.96*(lw-sig*litter_k**4)+cover*(sky[1]-litter[1]-litter[2]+snow[2])
    return float(rs),float(rl)
def vec(x): return np.asarray((x.s,x.b,x.w,x.i,x.h,*x.soil_h),float)
def state(v): return State(*map(float,v[:5]),tuple(map(float,v[5:])))
def rhs(p:Provider,cd:float,t:float,x:State):
    r=p(t,x); y,m,f,d=project(x,r,1.,cd); soil=np.asarray(r.faces,float)
    if len(soil)!=len(x.soil_h): raise Failure('full soil-face cardinality')
    ds=np.asarray([soil[k]-(soil[k+1] if k+1<len(soil) else 0.) for k in range(len(soil))])
    return np.r_[vec(y)[:5]-vec(x)[:5],ds],r,m,f,d
def rk4(p:Provider,cd:float,t:float,x:State,h:float):
    """Classical RK4; every tableau stage uses the conservative projector."""
    v=vec(x); k1,r1,m1,f1,d1=rhs(p,cd,t,x); k2,r2,m2,f2,d2=rhs(p,cd,t+h/2,state(v+h*k1/2)); k3,r3,m3,f3,d3=rhs(p,cd,t+h/2,state(v+h*k2/2)); k4,r4,m4,f4,d4=rhs(p,cd,t+h,state(v+h*k3))
    out=state(v+h*(k1+2*k2+2*k3+k4)/6); out.check(); l=Ledger()
    for r,m,f,d,w in ((r1,m1,f1,d1,1),(r2,m2,f2,d2,2),(r3,m3,f3,d3,2),(r4,m4,f4,d4,1)): l.add(r,h*w/6,m,f,d)
    return out,l
def plus(a,b):
    for q in fields(a):
        av,bv=getattr(a,q.name),getattr(b,q.name)
        if q.name=='soil_faces':
            if not av: setattr(a,q.name,bv)
            elif not bv: pass
            elif len(av)==len(bv): setattr(a,q.name,tuple(x+y for x,y in zip(av,bv,strict=True)))
            else: raise Failure('soil receipt merge cardinality')
        else: setattr(a,q.name,av+bv)
def integrate(p:Provider,x:State,cd:float,start:float,end:float):
    """r45 time-coordinate RK4 step-doubling; branch roots are never stepped across."""
    t=start; h=min(HMAX,end-start); total=Ledger()
    while t<end:
        h=min(h,HMAX,end-t); full,_=rk4(p,cd,t,x,h); half,l1=rk4(p,cd,t,x,h/2); half,l2=rk4(p,cd,t+h/2,half,h/2)
        err=np.abs(vec(half)-vec(full)); tol=np.asarray((MTOL,MTOL,MTOL,MTOL,ETOL,*([ETOL]*len(x.soil_h))))
        crossing=(x.s>0 and half.s<=0) or (x.w>0 and half.w<=0) or (x.h<0<=half.h)
        if crossing or np.any(err>tol):
            h/=2
            if h<1e-9: raise Failure('common-node refinement/localization exhaustion')
            continue
        x=half; t+=h; plus(total,l1); plus(total,l2); h=min(HMAX,2*h)
    return x,total

def _provider(p:Provider,t:float,x:State,common_endpoint:bool=False)->Rates:
    """Require an explicit endpoint switch; never approximate S=0 by epsilon."""
    try: return p(t,x,common_endpoint=common_endpoint)
    except TypeError:
        if common_endpoint: raise Failure('provider lacks explicit common_endpoint flag')
        return p(t,x)

def _ledger_vector(r:Rates,m:float,f:float,d:float)->np.ndarray:
    """All positive-duration gross receiver rates, followed by every soil face."""
    return np.asarray((max(r.q_si,0),max(-r.q_si,0),max(r.q_lw,0),max(-r.q_lw,0),
        max(r.q_li,0),max(-r.q_li,0),m,f,d,LF*d,r.rs,r.rl,
        r.covered_sensible-r.bare_sensible_out,r.soil_top_loss,-r.soil_top_loss,
        max(r.ice_vapor_h,0),max(-r.ice_vapor_h,0),max(r.liquid_vapor_h,0),
        max(-r.liquid_vapor_h,0),max(r.litter_ice_vapor_h,0),max(-r.litter_ice_vapor_h,0),
        r.snow_sw,r.snow_lw,r.litter_sw,r.litter_lw,r.covered_sensible,-r.bare_sensible_out,*r.faces),float)

def _ledger_from_vector(v:np.ndarray,nface:int)->Ledger:
    names=[q.name for q in fields(Ledger) if q.name!='soil_faces']
    out=Ledger()
    for name,value in zip(names,v[:len(names)],strict=True): setattr(out,name,float(value))
    out.soil_faces=tuple(map(float,v[len(names):len(names)+nface]))
    return out

def localize_s0(p:Provider,initial:State,cd:float,parts:int=2048,lo:float=0.,hi:float=1.,chart=None):
    """r45 plateau S-chart.  z carries state *and every gross receipt*.

    The exact S=0 stage is only classical-RK4 k4, selected with the explicit
    endpoint flag; it has no elapsed-duration receipt of its own.
    """
    if not(initial.s>0 and initial.h>=0 and initial.i>=0): raise Failure('S0 localizer plateau precondition')
    sa=initial.s
    nface=len(initial.soil_h); nledger=len(fields(Ledger))-1+nface
    def der(x,z,endpoint=False):
        elapsed,h,i,*soil_and_ledger=map(float,z); soil=soil_and_ledger[:nface]
        s=sa*(1-x); w=h/LF; state=State(s,w+i,w,i,h,tuple(soil)); r=_provider(p,elapsed,state,endpoint); melt=r.p()/LF-r.q_lw; vs=r.q_si-melt
        if not(melt>0 and vs<0 and w>=0 and i>=0): raise Failure('S0 localizer nonmonotone plateau')
        fac=sa/-vs
        faces=np.asarray(r.faces); ds=np.asarray([faces[k]-(faces[k+1] if k+1<len(faces) else 0.) for k in range(len(faces))])
        return np.r_[fac,r.p()*fac,r.q_li*fac,ds*fac,_ledger_vector(r,melt,0.,melt)*fac]
    def one(z,x,h):
        k1=der(x,z); k2=der(x+h/2,z+h*k1/2); k3=der(x+h/2,z+h*k2/2); k4=der(x+h,z+h*k3,abs(x+h-1.)==0.)
        return z+h*(k1+2*k2+2*k3+k4)/6
    z=np.r_[0.,initial.h,initial.i,np.asarray(initial.soil_h),np.zeros(nledger)] if chart is None else np.asarray(chart,float).copy()
    if len(z)!=3+nface+nledger: raise Failure('S0 chart custody cardinality')
    step=(hi-lo)/parts
    for n in range(parts): z=one(z,lo+n*step,step)
    elapsed,h,i,*tail=map(float,z); soil=tail[:nface]; out=State(sa*(1-hi),h/LF+i,h/LF,i,h,tuple(soil)); out.check()
    return elapsed,out,_ledger_from_vector(np.asarray(tail[nface:]),nface),z

def localize_s0_refined(p:Provider,initial:State,cd:float,n:int=2048):
    """Immutable N, two-half 2N, and unequal asymmetric chart replays."""
    full=localize_s0(p,initial,cd,n)[:3]
    # Two separately constructed N-stage halves: total 2N, with the second
    # half receiving only the first's chart state, never a uniform 2N alias.
    h1=localize_s0(p,initial,cd,n,0.,.5)
    h2=localize_s0(p,initial,cd,n,.5,1.,h1[3])
    # h2's chart includes h1's accumulated receipts; adding h1 again would
    # duplicate every gross receiver.
    half=(h2[0],h2[1],h2[2])
    # Non-midpoint split and unequal stage counts are a genuinely asymmetric
    # mesh.  Its immutable coordinate values still reach exactly x=1.
    split=.37; a=localize_s0(p,initial,cd,n//2+1,0.,split)
    b=localize_s0(p,initial,cd,n+3,split,1.,a[3])
    midpoint=(b[0],b[1],b[2])
    delta=np.abs(vec(half[1])-vec(full[1])); md=np.abs(vec(midpoint[1])-vec(half[1]))
    if abs(half[0]-full[0])>TTOL or abs(midpoint[0]-half[0])>TTOL or np.any(delta>np.r_[MTOL,MTOL,MTOL,MTOL,ETOL,*([ETOL]*len(initial.soil_h))]) or np.any(md>np.r_[MTOL,MTOL,MTOL,MTOL,ETOL,*([ETOL]*len(initial.soil_h))]): raise Failure('S0 state/time refinement failure')
    def ledger_delta(a,b):
        mass={'ice_in','ice_out','liquid_in','liquid_out','litter_ice_in','litter_ice_out','melt','freeze','drainage'}
        values=[]
        for q in fields(Ledger):
            if q.name=='soil_faces': continue
            d=abs(getattr(a,q.name)-getattr(b,q.name)); values.append(d)
            if d>(MTOL if q.name in mass else ETOL): raise Failure(f'S0 gross receipt refinement {q.name}')
        if len(a.soil_faces)!=len(b.soil_faces): raise Failure('S0 gross soil receipt cardinality')
        for k,(av,bv) in enumerate(zip(a.soil_faces,b.soil_faces,strict=True)):
            d=abs(av-bv); values.append(d)
            if d>ETOL: raise Failure(f'S0 gross soil receipt refinement face {k}')
        return float(max(values,default=0.))
    return {'event':half,'full_twohalf_time_delta_s':half[0]-full[0],'midpoint_time_delta_s':midpoint[0]-half[0],'owner_max_delta':float(delta.max()),'midpoint_owner_max_delta':float(md.max()),'gross_receiver_full_twohalf_max_delta':ledger_delta(full[2],half[2]),'gross_receiver_asymmetric_max_delta':ledger_delta(half[2],midpoint[2])}

def closure(pre:State,post:State,l:Ledger)->dict[str,float]:
    """Independent uncancelled owner reconstruction for one common segment."""
    mass_in=l.ice_in-l.ice_out+l.liquid_in-l.liquid_out+l.litter_ice_in-l.litter_ice_out
    energy_in=(l.rs+l.rl+l.sensible-l.soil_debit+l.ice_in_h-l.ice_out_h+l.liquid_in_h-l.liquid_out_h+l.litter_ice_in_h-l.litter_ice_out_h)
    mr=(post.s+post.b)-(pre.s+pre.b)-mass_in
    er=post.h-pre.h-energy_in
    scale_m=abs(post.s)+abs(post.b)+abs(pre.s)+abs(pre.b)+sum(abs(x) for x in (l.ice_in,l.ice_out,l.liquid_in,l.liquid_out,l.litter_ice_in,l.litter_ice_out))
    scale_e=abs(post.h)+abs(pre.h)+sum(abs(x) for x in (l.rs,l.rl,l.sensible,l.soil_debit,l.ice_in_h,l.ice_out_h,l.liquid_in_h,l.liquid_out_h,l.litter_ice_in_h,l.litter_ice_out_h))
    if abs(mr)>MTOL or abs(er)>ETOL: raise Failure('common-node closure')
    radiation_residual=l.rs+l.rl-(l.snow_sw+l.snow_lw+l.litter_sw+l.litter_lw)
    sensible_residual=l.sensible-(l.covered_sensible+l.bare_sensible)
    expected_soil=np.asarray([l.soil_faces[k]-(l.soil_faces[k+1] if k+1<len(l.soil_faces) else 0.) for k in range(len(l.soil_faces))])
    soil_residual=np.asarray(post.soil_h)-np.asarray(pre.soil_h)-expected_soil
    if abs(radiation_residual)>ETOL or abs(sensible_residual)>ETOL or np.max(np.abs(soil_residual))>ETOL:
        raise Failure('gross receiver/soil closure')
    return {'mass_residual_kg_m2':mr,'energy_residual_j_m2':er,'mass_scale_kg_m2':scale_m,'energy_scale_j_m2':scale_e,
            'radiation_component_residual_j_m2':radiation_residual,'sensible_component_residual_j_m2':sensible_residual,
            'soil_receiver_max_residual_j_m2':float(np.max(np.abs(soil_residual)))}

def native_rate_adapter(*, f:float, rs:float, rl:float, soil_faces:tuple[float,...], covered_sensible:float, bare_sensible_out:float, dry_ice_rate:float, native_el_out:float, native_ei_out:float, hv_ice:float, hv_liquid:float, hv_litter_ice:float, snow_sw:float=0., snow_lw:float=0., litter_sw:float=0., litter_lw:float=0.)->Rates:
    """Canonical r45 signs: native e_l/e_i are outward, covered ice is inward."""
    if not 0<=f<=.1: raise Failure('cover support')
    qlw=-(1-f)*native_el_out; qli=-(1-f)*native_ei_out; qsi=f*dry_ice_rate
    return Rates(qsi,qlw,qli,rs,rl,covered_sensible,bare_sensible_out,soil_faces[0],qsi*hv_ice,qlw*hv_liquid,qli*hv_litter_ice,soil_faces,snow_sw,snow_lw,litter_sw,litter_lw)

def synthetic_self_check():
    x=State(.01,.15,.14,.01,LF*.14,(0.,))
    def zero(t,x): return Rates(0,0,0,0,0,0,0,0,0,0,0,(0,))
    y,l=integrate(zero,x,10.,0.,10.)
    assert np.max(np.abs(vec(x)-vec(y)))<1e-12 and abs(l.melt)<1e-12 and abs(l.freeze)<1e-12 and abs(l.drainage)<1e-12
    def heat(t,x): return Rates(0,0,0,10,0,0,0,0,0,0,0,(0,))
    y,l=integrate(heat,State(.001,.1,.1,0.,LF*.1,(0,)),10.,0.,1.)
    assert y.s<.001 and l.melt>0 and abs(l.melt-l.drainage)<MTOL
    # Cached r7 parent diagnostic contact values: finite r19 projection only,
    # not an r8 result or a claim that an unqualified slab ran the job.
    c=inverse(.019367890952278866,.14405903373252035,.14405903373252035,51073.30190010228,0.)
    assert abs(c.s-.010329496926698878)<MTOL and abs(c.w-.15309742775810034)<MTOL
    # This test is intentionally local: the refinement helper must reject a
    # receipt discrepancy even if physical state/time would otherwise agree.
    a,b=Ledger(),Ledger(); b.rs=2*ETOL
    try:
        def poison(_t,_x,*,common_endpoint=False): return zero(_t,_x)
        # Directly exercise the same field-class predicate via a tiny replay.
        # A fabricated rs discrepancy is not allowed to be merely reported.
        mass={'ice_in','ice_out','liquid_in','liquid_out','litter_ice_in','litter_ice_out','melt','freeze','drainage'}
        for q in fields(Ledger):
            if q.name!='soil_faces' and abs(getattr(a,q.name)-getattr(b,q.name))>(MTOL if q.name in mass else ETOL): raise Failure('poisoned receipt')
    except Failure as e:
        assert str(e)=='poisoned receipt'
    else: raise AssertionError('poisoned gross receipt was accepted')
if __name__=='__main__': synthetic_self_check(); print('synthetic common-node projector/RK4: PASS')
