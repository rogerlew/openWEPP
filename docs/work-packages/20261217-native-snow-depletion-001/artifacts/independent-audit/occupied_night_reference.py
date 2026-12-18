#!/usr/bin/env python3
import json,sys
from pathlib import Path
import numpy as np
HERE=Path(__file__).resolve(); sys.path.insert(0,str(HERE.parents[3]/'20261217-native-phase-publication-001/artifacts/independent-audit/fixtures/dependencies'))
import native_b_daylight_oracle as o
def main(control,thermal,bare):
 x=json.loads(Path(control).read_text()); b=json.loads(Path(bare).read_text()); d=x['days'][0]; i=x['initial']; water=i['mass_temperature_seed']['soil_total_water_kg_m2']; basis=o.RawThermalBasis.load(Path(thermal)); r=b['rows'][9]; a=b['arrival']; cover={'fraction':a['fraction'],'history_kg_m2':a['history_kg_m2'],'prior_drainage_kg_m2':0.,'shape_exponent':8.,'sigma_topo_m':25.}
 start=np.r_[a['mass_kg_m2'],a['enthalpy_j_m2'],r['litter_enthalpy_j_m2'],r['soil_enthalpy_j_m2'],np.zeros(19),0.]; arms={10.:start.copy(),3.:start.copy()}; rows=[]
 for k in range(10,24):
  req=d['requests'][k//2]
  if sum(req['forcing'][q] for q in ('sw_direct_vis_w_m2','sw_diffuse_vis_w_m2','sw_direct_nir_w_m2','sw_diffuse_nir_w_m2')): raise ValueError('daylight boundary')
  nxt={}
  for cap,y in arms.items():
   col={'litter':{'enthalpy_j_m2':float(y[2]),'liquid_kg_m2':0.,'ice_kg_m2':0.},'soil':[{'enthalpy_j_m2':float(h),'total_water_kg_m2':w,'ice_kg_m2':0.} for h,w in zip(y[3:13],water)]}
   f,_=o.forcing_from_v2(i,req,cover['fraction'],float(y[0]),col); nxt[cap]=o.integrate_occupied_clock(basis,f,y,cap)
  y=nxt[3.]; delta=float(np.abs(nxt[10.]-y).max()); ep=d['cold_snow']['clocks'][k]['right_endpoint_dry_snow']; p=0. if ep is None else ep['mass_kg_m2']; h=0. if ep is None else ep['enthalpy_j_m2']; cover=o.advance_cover(cover,float(arms[3.][0]),p,float(y[0])+p,float(y[13])); arms={cap:o.apply_right_endpoint(z,p,h) for cap,z in nxt.items()}; rows.append({'clock':k,'mass':float(arms[3.][0]),'h':float(arms[3.][1]),'cover':cover,'delta':delta})
 print(json.dumps({'rows':rows,'final':rows[-1]},indent=2))
if __name__=='__main__': main(*sys.argv[1:])
