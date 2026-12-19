#!/usr/bin/env python3
"""R4 counts split clock52 once while retaining both physical subsegments."""
from __future__ import annotations
import importlib.util,sys
from pathlib import Path
HERE=Path(__file__).resolve().parent;R3=HERE/'compose-ownerwise-full96-r3.source.py'
def load():
 spec=importlib.util.spec_from_file_location('ownerfold_r3',R3)
 if spec is None or spec.loader is None:raise RuntimeError('ownerfold R4 loader')
 m=importlib.util.module_from_spec(spec);sys.modules[spec.name]=m;spec.loader.exec_module(m);return m
r3=load();r1=r3.r1
def compose(arm):
 p=r1.load(r1.PFX);o=r1.load(r1.OWN.with_name(r1.OWN.name.format(arm)));f=r1.load(r1.FULL.with_name(r1.FULL.name.format(arm)));t=r1.load(r1.TAIL.with_name(r1.TAIL.name.format(arm)))
 rows=r1.prefix_rows(p,arm)+r1.owner_rows(o)+r1.tail_rows(f,t)
 if [n for n,k,_ in rows if k!='bare52']!=list(range(96)):raise ValueError('clock composition')
 periods={}
 for name,pred in {'day1':lambda n:n<48,'day2':lambda n:n>=48,'two-day':lambda n:True}.items():
  q=[v for n,_,v in rows if pred(n)]; periods[name]={'snow_residual_j_m2':r1.fs(v['snow'] for v in q),'litter_or_joint_residual_j_m2':r1.fs(v['litter'] for v in q),'soil_residuals_j_m2':[r1.fs(v['soil'][i] for v in q) for i in range(10)],'faces_j_m2':[r1.fs(v['faces'][i] for v in q) for i in range(10)],'raw_term_row_count':len(q)}
  r1.close(periods[name]['snow_residual_j_m2'],name+'.snow');r1.close(periods[name]['litter_or_joint_residual_j_m2'],name+'.litter')
  for i,x in enumerate(periods[name]['soil_residuals_j_m2']):r1.close(x,f'{name}.soil{i}')
 return {'arm':arm,'periods':periods,'rows':len(rows),'physical_clock_coverage':list(range(96))}
r1.compose=compose
if __name__=='__main__':r1.main()
