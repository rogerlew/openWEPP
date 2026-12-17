#!/usr/bin/env python3
"""Separate, non-result-bearing daylight extension of the accepted cold oracle."""
from __future__ import annotations
import hashlib, importlib.util, json, math, struct, sys
from dataclasses import dataclass
from pathlib import Path
import mpmath as mp
import numpy as np
from scipy.interpolate import BarycentricInterpolator

HERE=Path(__file__).resolve().parent; ROOT=HERE.parents[4]
COLD=HERE/'native_b_oracle.py'; COLD_SHA='f3b5d205725aeccbcfc5c8d9a9a93e10972115d45b7ec6d36c9d8a8e566afc94'
ASSET=ROOT/'crates/openwepp-hillslope-orchestrator/assets/cold_raw_basis_v1.bin'; ASSET_SHA='183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7'
CONTROL=HERE/'native-b-daylight-control-r1'/'native-b-daylight-control-v2-r2.json'; CONTROL_SHA='366715485fc3cc411b97d5bcaab53e68467ba1cd4f1b5bae3cd63008d932ee72'
THERMAL_SHA='a6900d2ef80de17c857dbdeb319e71dac025e1e436c737706b5e26f0af662712'
HEADER=b'OPENWEPP_COLD_RAW_BASIS_V1\0'; SOLAR=9227299; WEIGHTS=9227539; SIZE=9227603
AGE_INDEX=32; SNOW_SW_INDEX=33; LITTER_SW_INDEX=34; STATE_SIZE=35

class DaylightError(ValueError): pass
class ProtocolFrozenRequired(RuntimeError): pass
def digest(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def require(ok,msg):
 if not ok: raise DaylightError(msg)
def f64(blob,offset):
 value=struct.unpack_from('<d',blob,offset)[0]; require(math.isfinite(value),'nonfinite raw binary64'); return value

def accepted_cold():
 """Accepted immutable custody/PC5/hydraulic/ground-fold authority, never edited."""
 require(digest(COLD)==COLD_SHA,'accepted cold oracle identity')
 spec=importlib.util.spec_from_file_location('accepted_cold_oracle',COLD); mod=importlib.util.module_from_spec(spec); sys.modules[spec.name]=mod; assert spec.loader; spec.loader.exec_module(mod); return mod

@dataclass(frozen=True)
class Band: ext: mp.mpf; omega: mp.mpf; g: mp.mpf
@dataclass(frozen=True)
class SolarBasis:
 bands: tuple; weights: tuple; mass_nodes: tuple; identity: str=ASSET_SHA
 @classmethod
 def load(cls,path=ASSET):
  blob=path.read_bytes(); require(len(blob)==SIZE and blob.startswith(HEADER) and digest(path)==ASSET_SHA,'raw asset custody')
  with mp.workdps(100):
   nodes=tuple(f64(blob,len(HEADER)+8*i) for i in range(33)); require(nodes == tuple(sorted(nodes,reverse=True)) and nodes[0] == 11. and nodes[-1] == 4.,'raw mass nodes')
   groups=[]; weights=[]
   for level in range(2):
    group=[]
    for band in range(5):
     e,w,g=(mp.mpf(f64(blob,SOLAR+24*(level*5+band)+8*i)) for i in range(3)); require(e>=0 and 0<=w<=1 and 0<=g<1,'raw optics'); group.append(Band(e,w,g))
    raw=tuple(mp.mpf(f64(blob,WEIGHTS+8*(level*4+i))) for i in range(4)); require(all(x>0 for x in raw),'raw NIR weights')
    groups.append(tuple(group)); weights.append(tuple(x/mp.fsum(raw) for x in raw))
   return cls(tuple(groups),tuple(weights),nodes)

def join(upper,lower):
 d=1-(lower[2,:2]*upper[:2,2])[0]; require(d>0,'multiple reflection denominator')
 top=mp.eye(3); top[2,:2]=lower[2,:2]*upper[:2,:2]/d; top[2,2]=lower[2,2]/d
 bottom=mp.eye(3); bottom[:2,:]=upper[:2,:]*top
 out=mp.matrix(4,3); out[:2,:]=lower[:2,:]*bottom; out[2,:]=upper[2,:]*top; out[3,:]=upper[3,:]*top+lower[3,:]*bottom
 return out,top,bottom
def response(band,mass,mu):
 with mp.workdps(100):
  require(math.isfinite(mass) and math.isfinite(mu) and 4<=mass<=11 and 0<mu<=1,'slab domain')
  a=1-band.omega*band.g**2; require(a>0,'delta denominator'); x=a*mp.mpf(mass); o=band.omega*(1-band.g**2)/a; b=band.g/(1+band.g); r=mp.sqrt(3); p=r*(2-o*(1+b))/2; q=r*o*(1-b)/2; c=(1-r*b*mu)/2
  g=mp.matrix([[-p,o*(1-c)/mu,q,0],[0,-1/mu,0,0],[-q,-o*c/mu,p,0],[r*(1-o),(1-o)/mu,r*(1-o),0]])*x; n=0
  while mp.mnorm(g,mp.inf)>2**n: n+=1
  t=mp.expm(g/(2**n)); require(t[2,2]>0,'upward transfer'); incoming=mp.eye(3); incoming[2,:2]=-t[2,:2]/t[2,2]; incoming[2,2]=1/t[2,2]; out=t[:,:3]*incoming; out[2,:]=incoming[2,:]
  for _ in range(n): out,_,_=join(out,out)
  require(all(mp.isfinite(out[i,j]) and out[i,j]>=0 for i in range(4) for j in range(3)),'response passivity'); return out
def band_receipts(band,mass,cover,mu,albedo,direct,diffuse):
 with mp.workdps(100):
  require(all(math.isfinite(x) for x in (cover,albedo,direct,diffuse)) and 0<cover<=.04 and 0<=albedo<=1 and direct>=0 and diffuse>=0,'boundary domain')
  slab=response(band,mass,mu); alpha=mp.mpf(albedo); f=mp.mpf(cover); floor=mp.matrix([[1,0,0],[0,1,0],[alpha,alpha,0],[0,0,0]]); stack,top,_=join(slab,floor); inc=mp.matrix([diffuse,direct,0]); d,b,u=top*inc; od,ob,ou,integral=slab*top*inc
  snow=f*((d+b-ou)-(od+ob-u)); down=f*((stack*inc)[0]+(stack*inc)[1])+(1-f)*(direct+diffuse); bare=(1-alpha)*(direct+diffuse); occupied=(1-alpha)*down
  require(snow>=0 and occupied>=0 and abs(snow-f*integral)<=mp.mpf('1e-40'),'SW closure'); return float(snow),float(occupied-bare)

def geometry(lat,lon,hour):
 require(math.isfinite(lat) and -90<=lat<=90 and math.isfinite(lon) and 0<=lon<360 and 0<=hour<24,'geometry domain'); lat=math.radians(lat); s=c=ss=cc=0.; mask=[False,False]
 for i in range(57600):
  minute=hour*60+(i+.5)/16/60; gamma=math.tau/366*(121+(minute/60-12)/24); e=229.18*(.000075+.001868*math.cos(gamma)-.032077*math.sin(gamma)-.014615*math.cos(2*gamma)-.040849*math.sin(2*gamma)); d=.006918-.399912*math.cos(gamma)+.070257*math.sin(gamma)-.006758*math.cos(2*gamma)+.000907*math.sin(2*gamma)-.002697*math.cos(3*gamma)+.00148*math.sin(3*gamma); v=math.sin(lat)*math.sin(d)+math.cos(lat)*math.cos(d)*math.cos(math.radians((minute+e+4*(lon-360))/4-180))
  if v>0:
   mask[i>=28800]=True; n=s+v; c+=((s-n)+v if abs(s)>=abs(v) else (v-n)+s); s=n; q=v*v; n=ss+q; cc+=((ss-n)+q if abs(ss)>=abs(q) else (q-n)+ss); ss=n
 return tuple(mask),None if s+c==0 else (ss+cc)/(s+c)
def allocation(hourly,mask):
 require(len(hourly)==4 and all(math.isfinite(x) and x>=0 for x in hourly),'SW forcing'); n=sum(mask)
 if n==0: require(tuple(hourly)==(0.,0.,0.,0.),'shortwave without daylight'); return ((0.,)*4,(0.,)*4)
 if n==2:return tuple(hourly),tuple(hourly)
 lit=tuple(2*x for x in hourly); return (lit,(0.,)*4) if mask[0] else ((0.,)*4,lit)

def cache_key(raw,cover,mu,hourly,albedos): return (raw.identity,float(cover),float(mu),tuple(map(float,hourly)),tuple(map(float,albedos)))
def prepare_shortwave(raw,mass,cover,mu,hourly,mask,albedos=(.1,.1,.18,.18)):
 require(len(albedos)==4 and tuple(albedos)==(.1,.1,.18,.18),'floor albedos'); out=[]
 for visd,visf,nird,nirf in allocation(hourly,mask):
  snow=litter=0.
  for level,irradiance,albedo in ((0,visd,albedos[0]),(1,visf,albedos[1])):
   a,b=band_receipts(raw.bands[level][0],mass,cover,mu,albedo,irradiance,0.); snow+=a;litter+=b
  for level,irradiance,albedo in ((0,nird,albedos[2]),(1,nirf,albedos[3])):
   for band,weight in zip(raw.bands[level][1:],raw.weights[level],strict=True):
    a,b=band_receipts(band,mass,cover,mu,albedo,float(mp.mpf(irradiance)*weight),0.);snow+=a;litter+=b
  out.append((snow,litter))
 return tuple(out)

@dataclass(frozen=True)
class PreparedShortwave:
 """Fixed actual-forcing/geometry preparation on all 33 raw mass nodes."""
 mass_nodes: tuple; snow: tuple; litter: tuple
 def evaluate(self,mass):
  require(math.isfinite(mass) and 4<=mass<=11,'interpolation mass domain')
  return tuple((float(BarycentricInterpolator(self.mass_nodes,self.snow[k],rng=0)(mass)),float(BarycentricInterpolator(self.mass_nodes,self.litter[k],rng=0)(mass))) for k in range(2))

def prepare_shortwave_table(raw,cover,mu,hourly,mask,albedos=(.1,.1,.18,.18)):
 """mp.expm at 33 fixed nodes only; adaptive stage mass uses interpolation."""
 rows=[prepare_shortwave(raw,mass,cover,mu,hourly,mask,albedos) for mass in raw.mass_nodes]
 return PreparedShortwave(raw.mass_nodes,tuple(tuple(row[k][0] for row in rows) for k in range(2)),tuple(tuple(row[k][1] for row in rows) for k in range(2)))

def daylight_rhs(cold_rhs,raw,forcing,hourly,mask,mu,clock_index,cache):
 """35-state append-only RHS; AGE_INDEX is never inferred as -1."""
 key=cache_key(raw,forcing.cover,mu,hourly,(.1,.1,.18,.18))
 def rhs(t,y):
  require(y.shape==(STATE_SIZE,),'daylight state'); mass=y[0]/forcing.cover; prepared=cache.get(key)
  base=cold_rhs(t,y[:33]); require(math.isfinite(y[AGE_INDEX]),'age state')
  if tuple(hourly)==(0.,0.,0.,0.): return np.r_[base[0],base[1],base[2],base[3:AGE_INDEX+1],0.,0.]
  if prepared is None: prepared=prepare_shortwave_table(raw,forcing.cover,mu,hourly,mask);cache[key]=prepared
  snow,litter=prepared.evaluate(mass)[clock_index]; return np.r_[base[0],base[1]+snow,base[2]+litter,base[3:AGE_INDEX+1],snow,litter]
 return rhs
def frozen_control():
 require(digest(CONTROL)==CONTROL_SHA,'control identity'); value=json.loads(CONTROL.read_text()); require(value['cold_support']['raw_basis']['sha256']==ASSET_SHA,'control custody'); return value
def run_frozen_day(*args,**kwargs): raise ProtocolFrozenRequired('manifest not root-frozen; authentic full trajectory forbidden')
