#!/usr/bin/env python3
"""R3 completes named R16 phase-vapor terms in composed owner folds."""
from __future__ import annotations
import importlib.util, sys
from pathlib import Path
HERE=Path(__file__).resolve().parent; R2=HERE/'compose-ownerwise-full96-r2.source.py'
def load():
 spec=importlib.util.spec_from_file_location('ownerfold_r2',R2)
 if spec is None or spec.loader is None: raise RuntimeError('ownerfold R3 loader')
 m=importlib.util.module_from_spec(spec);sys.modules[spec.name]=m;spec.loader.exec_module(m);return m
r2=load(); r1=r2.r1
def owner_rows(owners):
 out=[]
 for r in owners['rows']:
  a,b,g=r['raw_pre'],r['raw_post'],r['gross_operands'];f=g['soil_faces_j_m2']; lf=333600.*g.get('litter_drainage_kg_m2',0.)
  snow=(b['snow_enthalpy_j_m2']-a['snow_enthalpy_j_m2'])-(g.get('endpoint_enthalpy_j_m2',0.)+g.get('frost_vapor_j_m2',0.)-g.get('sublimation_vapor_j_m2',0.)+g.get('snow_condensation_enthalpy_j_m2',0.)-g.get('snow_evaporation_enthalpy_j_m2',0.)+g.get('snow_lw_j_m2',0.)+g.get('snow_sensible_j_m2',0.)+g.get('snow_sw_j_m2',0.)+g.get('contact_to_snow_j_m2',0.)-lf)
  lit=(b['litter_enthalpy_j_m2']-a['litter_enthalpy_j_m2'])-(g.get('litter_lw_j_m2',0.)+g.get('litter_sensible_j_m2',0.)+g.get('litter_sw_j_m2',0.)-g.get('contact_to_snow_j_m2',0.)-f[0]+lf+g.get('litter_condensation_enthalpy_j_m2',0.)-g.get('litter_evaporation_enthalpy_j_m2',0.))
  r1.close(snow,f'owner{r["ordinal"]}.snow');r1.close(lit,f'owner{r["ordinal"]}.litter')
  out.append((r['ordinal'],'separate',{'snow':snow,'litter':lit,'soil':r1.soil(a['soil_enthalpy_j_m2'],b['soil_enthalpy_j_m2'],f,f'owner{r["ordinal"]}'),'faces':f,'terms':g}))
 return out
r1.owner_rows=owner_rows
if __name__=='__main__':r1.main()
