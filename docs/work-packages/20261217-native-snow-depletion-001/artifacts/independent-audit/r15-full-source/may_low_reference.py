#!/usr/bin/env python3
"""Independent low-support continuation layered over frozen r13 May reference.

No Rust state or solver is imported.  V1 remains selected at m>=4; the
separately hashed low thermal/actual-May solar captures are selected only at
1<m<4.  This is an audit experiment, not ordinary-depletion authorization.
"""
from __future__ import annotations
import hashlib, json, math, sys, inspect
from pathlib import Path
import numpy as np
from scipy.interpolate import BarycentricInterpolator

HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE))
import may_independent_reference as base

LOW=HERE.parent/'transport-low-v2'/'thermal-low-v2.npz'
SOLAR=HERE.parent/'transport-low-v2'/'solar-low-v3-actual-may.npz'
LOW_SHA='80197440a658770f9eba59adedcfea6715803787bf967628b20d4deaaeb2c6eb'
SOLAR_SHA='7aa109b1835bd1c74da154170c36cc7f50158138f4ee72c68cac25111939b8d0'
DIFFUSE=HERE.parent/'transport-low-v2'/'solar-low-v2.npy'
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()

class CompositeThermal:
    def __init__(self,high,low): self.high,self.low=high,low
    def choose(self,m):
        if 1.<m<4.: return self.low
        if 4.<=m<=11.: return self.high
        raise ValueError('composite thermal support')
    def material_integral(self,t,m): return self.choose(m).material_integral(t,m)
    def sky_integral(self,lw,m): return self.choose(m).sky_integral(lw,m)
    def fluxes(self,m,cover,snow,litter,lw):
        if not (0.<cover<=.1 and 1.<m<=11. and 265.<=snow<base.phase.TF and 265.<=litter<=320.): raise ValueError('composite thermal domain')
        sky=self.sky_integral(lw,m); s=self.material_integral(snow,m); l=self.material_integral(litter,m)
        a,b,c,e=sky; as_,bs,cs,_=s; al,bl,cl,el=l
        return float(cover*(a-as_+cl-cs)),float(.96*(lw-base.daylight.SIGMA*litter**4)+cover*(b-.96*e-bl+.96*el-cl+cs))

class LowTable:
    def __init__(self,high,hour,cover,mu,groups,data,basis):
        self.high,self.hour,self.cover,self.mu,self.groups,self.data,self.basis=high,hour,cover,mu,groups,data,basis
        self.mass=data['mass']; self.covers=data['covers']; self.hours=list(map(int,data['hours'])); self.direct=data['result']; self.primitive=np.load(HERE.parent/'transport-low-v2'/'solar-low-v2.npy')
        if hour not in self.hours or not (0.<cover<=.1): raise ValueError('low solar custody/domain')
        h=self.hours.index(hour); mid=1
        # Capture independently proved covered terms affine in cover.  Use the
        # actual-May middle cover as a primitive, never a polynomial cover fit.
        self.direct_mass=[[BarycentricInterpolator(self.mass,self.direct[:,h,mid,band,component]*(cover/self.covers[mid]),rng=0) for component in range(2)] for band in range(5)]
        self.diffuse_mass=[[BarycentricInterpolator(self.mass,self.primitive[:,1,band,component]*(cover/.04),rng=0) for component in range(2)] for band in range(5)]
    def low_pair(self,mass,index):
        group=self.groups[index]; bare=(.9*group[0]+.9*group[1]+.82*group[2]+.82*group[3])
        def actual(band,component): return float(self.direct_mass[band][component](mass))
        def diffuse(band,component): return float(self.diffuse_mass[band][component](mass))
        wd=[float(x) for x in self.basis.weights[0]]; wf=[float(x) for x in self.basis.weights[1]]
        snow=group[0]*actual(0,0)+group[1]*diffuse(0,0)+group[2]*sum(w*actual(i+1,0) for i,w in enumerate(wd))+group[3]*sum(w*diffuse(i+1,0) for i,w in enumerate(wf))
        delta=group[0]*actual(0,1)+group[1]*diffuse(0,1)+group[2]*sum(w*actual(i+1,1) for i,w in enumerate(wd))+group[3]*sum(w*diffuse(i+1,1) for i,w in enumerate(wf))
        return snow,bare+delta,bare,delta
    def evaluate(self,mass):
        if mass>=4.:
            if self.high is None: raise ValueError('high solar cover support')
            return self.high.evaluate(mass)
        if not 1.<mass<4.: raise ValueError('low solar support')
        return tuple(self.low_pair(mass,i) for i in range(2))

def main(control,thermal,bare):
    if sha(LOW)!=LOW_SHA or sha(SOLAR)!=SOLAR_SHA: raise ValueError('low capture custody')
    wire=json.loads(Path(control).read_text()); hours={tuple(float(r['forcing'][k]) for k in ('sw_direct_vis_w_m2','sw_diffuse_vis_w_m2','sw_direct_nir_w_m2','sw_diffuse_nir_w_m2')):i for i,r in enumerate(wire['days'][0]['requests'])}
    original_load=base.daylight.RawThermalBasis.load; original_prepare=base.optics.prepare_shortwave_table; original_surface=base.phase.exact_tf_surface_rates; original_forcing=base.daylight.forcing_from_v2
    def load(path):
        high=original_load(path); old=base.daylight.EXPECTED_THERMAL; base.daylight.EXPECTED_THERMAL=LOW_SHA
        try: low=original_load(LOW)
        finally: base.daylight.EXPECTED_THERMAL=old
        return CompositeThermal(high,low)
    def prepare(basis,cover,mu,hourly,mask):
        high=original_prepare(base.optics.SolarBasis.load(),cover,mu,hourly,mask) if cover<=.04 else None
        hour=hours.get(tuple(map(float,hourly)))
        if hour is None: raise ValueError('hourly forcing custody')
        return LowTable(high,hour,cover,mu,base.optics.allocated_groups(hourly,mask),np.load(SOLAR),base.optics.SolarBasis.load())
    # Exact frozen endpoint algebra is retained verbatim; only its explicitly
    # qualified 4 kg/m2 lower domain guard is extended to the low asset's >1
    # support.  No selector/date path is added.
    namespace=dict(base.phase.__dict__)
    source=inspect.getsource(original_surface).replace('4. <= covered <= 11.','1. < covered <= 11.')
    exec(source,namespace)
    low_surface=namespace['exact_tf_surface_rates']
    # Fixture-local numerical domain adapter: replace only the explicit cover
    # support predicate in forcing construction, never physical .04 constants.
    force_ns=dict(base.daylight.__dict__)
    force_src=inspect.getsource(original_forcing).replace('0. < cover <= .04','0. < cover <= .1')
    exec(force_src,force_ns)
    base.daylight.RawThermalBasis.load=load; base.optics.prepare_shortwave_table=prepare; base.phase.exact_tf_surface_rates=low_surface; base.daylight.forcing_from_v2=force_ns['forcing_from_v2']
    try:
        out=base.run(control,thermal,bare)
        out['low_support_manifest']={'thermal_low_sha256':sha(LOW),'solar_low_sha256':sha(SOLAR),'diffuse_low_sha256':sha(DIFFUSE),'actual_solar_capture_sha256':sha(HERE.parent/'transport-low-v2'/'capture_low_solar_actual_may.py'),'diffuse_solar_capture_sha256':sha(HERE.parent/'transport-low-v2'/'capture_low_solar.py'),'selection':'1<m<4 low; 4<=m<=11 V1','status':'EXPERIMENTAL_AUDIT_NOT_ORDINARY_TRANSITION'}
        failed=[arm for arm in out.get('arms',{}).values() if arm.get('attempt_prestate')]
        if failed and all(float(arm['attempt_prestate']['cover_fraction'])>.04 and 'material/cover domain' in arm.get('message','') for arm in failed):
            out['status']='LOW_COVER_SUPPORT_BOUNDARY'
            out['cover_support_exit']=[{'ordinal':arm['first_boundary_ordinal'],'cover_fraction':arm['attempt_prestate']['cover_fraction'],'upper_qualified_fraction':.04} for arm in failed]
        print(json.dumps(out,indent=2,sort_keys=True))
    finally:
        base.daylight.RawThermalBasis.load=original_load; base.optics.prepare_shortwave_table=original_prepare; base.phase.exact_tf_surface_rates=original_surface; base.daylight.forcing_from_v2=original_forcing
if __name__=='__main__': main(*sys.argv[1:])
