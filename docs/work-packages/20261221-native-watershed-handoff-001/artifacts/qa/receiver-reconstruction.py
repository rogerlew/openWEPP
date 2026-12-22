#!/usr/bin/env python3
"""QA-only independent receiver receipt reconstruction; dormant until receipt exists."""
import argparse, json, math
from pathlib import Path

def load(p): return json.loads(p.read_text())
def need(o, keys, where):
    missing=[k for k in keys if k not in o]
    if missing: raise ValueError(f"{where}: missing {','.join(missing)}")
def finite(x, where):
    if not isinstance(x,(int,float)) or not math.isfinite(x): raise ValueError(f"{where}: nonfinite")
def main():
    ap=argparse.ArgumentParser(); ap.add_argument('--profile',type=Path,required=True); ap.add_argument('--receipt',type=Path,required=True); ap.add_argument('--out',type=Path,required=True); a=ap.parse_args()
    profile,receipt=load(a.profile),load(a.receipt)
    need(receipt,['hbp_sha256','receiver_profile_sha256','days'],'receipt'); need(profile,['days','sources'],'profile')
    if len(receipt['days'])!=2 or [d['date'] for d in receipt['days']] != [d['date'] for d in profile['days']]: raise ValueError('two dated days required')
    required=['date','physical_surface_inflow_m3','physical_lateral_inflow_m3','initial_storage_m3','final_storage_m3','outlet_m3','transmission_loss_m3','baseflow_m3','excluded_fluxes','intervals']
    sums={'surface':0.,'lateral':0.,'outlet':0.,'loss':0.}; prior=None; report={'audit':'receiver-reconstruction-v1','status':'PASS','days':[]}
    for day in receipt['days']:
        need(day,required,day['date'])
        for key in required[1:8]: finite(day[key],f"{day['date']}.{key}")
        if prior is not None and day['initial_storage_m3'] != prior: raise ValueError('Sday1-to-day2 carry')
        prior=day['final_storage_m3']; ef=day['excluded_fluxes']
        for k in ('p_m','plaint_m','resint_m','snowmelt_m','irrigation_m','evaporation_m','condensation_m'):
            if ef.get(k) != 0.0: raise ValueError(f'{day["date"]}: excluded {k}')
        for interval in day['intervals']:
            need(interval,['index','dt_s','qin_m3_s','qlat_m3_s','qout_m3_s','storage_m3','class_ingress_kg','class_detachment_kg','class_deposition_kg','class_egress_kg'], 'interval')
            for k in ('class_ingress_kg','class_detachment_kg','class_deposition_kg','class_egress_kg'):
                if len(interval[k])!=5: raise ValueError(f'interval {k} class count')
            for i in range(5):
                # No suspended sediment store is authorized: ingress + D = P + egress.
                if interval['class_ingress_kg'][i]+interval['class_detachment_kg'][i] != interval['class_deposition_kg'][i]+interval['class_egress_kg'][i]: raise ValueError('interval class closure')
        sums['surface']+=day['physical_surface_inflow_m3']; sums['lateral']+=day['physical_lateral_inflow_m3']; sums['outlet']+=day['outlet_m3']; sums['loss']+=day['transmission_loss_m3']
        report['days'].append(day['date'])
    s0=receipt['days'][0]['initial_storage_m3']; s2=receipt['days'][1]['final_storage_m3']
    if sums['surface']+sums['lateral']+s0 != sums['outlet']+sums['loss']+s2: raise ValueError('two-day water closure')
    report['two_day']={'surface_m3':sums['surface'],'lateral_m3':sums['lateral'],'s0_m3':s0,'outlet_m3':sums['outlet'],'loss_m3':sums['loss'],'s2_m3':s2}
    a.out.write_text(json.dumps(report,indent=2)+'\n')
if __name__=='__main__': main()
