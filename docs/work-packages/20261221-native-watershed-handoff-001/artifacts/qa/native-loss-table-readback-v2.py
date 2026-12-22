#!/usr/bin/env python3
"""Independent native loss-table readback; frozen by native-loss-table-readback-v2-protocol."""
import argparse, hashlib, json, math
from pathlib import Path

FILES = {
    "hill": "loss_pw0.hill.parquet", "chn": "loss_pw0.chn.parquet", "out": "loss_pw0.out.parquet", "class": "loss_pw0.class_data.parquet",
    "annual_hill": "loss_pw0.all_years.hill.parquet", "annual_chn": "loss_pw0.all_years.chn.parquet", "annual_out": "loss_pw0.all_years.out.parquet", "annual_class": "loss_pw0.all_years.class_data.parquet",
}
MASS_TOL = 1e-9

def load(path): return json.loads(path.read_text())
def digest(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def fail(message): raise ValueError(message)
def finite(x, name):
    if isinstance(x, bool) or not isinstance(x, (int, float)) or not math.isfinite(x): fail(f"{name}: finite numeric required")
    return float(x)
def close(actual, expected, name, tol=0.0):
    expected=finite(expected, name+" expected")
    if abs(finite(actual, name)-expected) > tol: fail(f"{name}: {actual!r} != {expected!r} (tol {tol})")
def rows(path):
    import pyarrow.parquet as pq
    return pq.read_table(path).to_pylist()
def need(row, names, label):
    missing=[x for x in names if x not in row]
    if missing: fail(f"{label}: missing {missing}")

def main():
    ap=argparse.ArgumentParser(); ap.add_argument('--interchange',type=Path,required=True); ap.add_argument('--hbp-report',type=Path,required=True); ap.add_argument('--receiver-audit',type=Path,required=True); ap.add_argument('--receiver-receipt',type=Path,required=True); ap.add_argument('--out',type=Path,required=True); a=ap.parse_args()
    hbp, audit, receipt = load(a.hbp_report), load(a.receiver_audit), load(a.receiver_receipt)
    if hbp.get('status')!='PASS' or audit.get('conservation_status')!='PASS' or audit.get('receipt_sha256')!=digest(a.receiver_receipt) or receipt.get('hbp_sha256')!=hbp.get('hbp_sha256') or audit.get('hbp_sha256')!=hbp.get('hbp_sha256'): fail('independent HBP/receiver custody not PASS or receipt digest mismatch')
    days=hbp.get('days',[]); context=hbp.get('context',{}); lanes=context.get('lanes',[])
    if len(days)!=2 or len(lanes)!=2 or context.get('hillslope_id')!=1: fail('frozen native two-day/two-lane HBP required')
    year=1990; area=sum(finite(l['binding']['area_m2'],'lane area') for l in lanes); diameters=hbp.get('particle_diameter_m',[])
    if hbp.get('dimensions',{}).get('npart')!=5 or len(diameters)!=5: fail('five HBP particle classes required')
    S=sum(sum(map(float,d['hourly_sed'])) for d in days); surf=sum(float(d['surface']) for d in days); lateral=sum(float(d['lateral']) for d in days); det=sum(float(d['detachment']) for d in days); dep=sum(float(d['deposition']) for d in days)
    rdays=receipt.get('days',[])
    if len(rdays)!=2: fail('two receiver receipt days required')
    outlet=sum(finite(d['outlet_m3'],'outlet') for d in rdays); external=sum(finite(d['physical_surface_inflow_m3'],'external surface')+finite(d['physical_lateral_inflow_m3'],'external lateral') for d in rdays)
    ch_det=sum(sum(map(float,d['class_detachment_kg'])) for d in rdays); egress=[sum(float(d['class_egress_kg'][i]) for d in rdays) for i in range(5)]; total_egress=sum(egress)
    table={key:rows(a.interchange/name) for key,name in FILES.items()}
    for key in ('hill','chn','out','annual_hill','annual_chn','annual_out'):
        if len(table[key])!=1: fail(f'{key}: exact one row required')
    for key in ('class','annual_class'):
        if len(table[key])!=5: fail(f'{key}: exact five rows required')
    for key in ('hill','annual_hill'):
        r=table[key][0]; need(r,['Type','wepp_id','Runoff Volume','Subrunoff Volume','Soil Loss','Sediment Deposition','Sediment Yield'],key)
        if r['Type']!='watershed' or r['wepp_id']!=1: fail(f'{key}: hillslope identity/run-mode label')
        if key.startswith('annual') and r.get('year')!=year: fail(f'{key}: year')
        close(r['Runoff Volume'],surf,key+' S'); close(r['Subrunoff Volume'],lateral,key+' L'); close(r['Soil Loss'],det,key+' D',MASS_TOL); close(r['Sediment Deposition'],dep,key+' P',MASS_TOL); close(r['Sediment Yield'],S,key+' export',MASS_TOL)
        close(r['Hillslope Area'] if 'Hillslope Area' in r else area/10000,area/10000,key+' area')
    for key in ('chn','annual_chn'):
        r=table[key][0]; need(r,['Type','chn_enum','wepp_id','Discharge Volume','Sediment Yield','Soil Loss','Upland Charge'],key)
        if r['Type']!='watershed' or r['chn_enum']!=1 or r['wepp_id']!=2: fail(f'{key}: channel identity/run-mode label')
        if key.startswith('annual') and r.get('year')!=year: fail(f'{key}: year')
        close(r['Discharge Volume'],outlet,key+' outlet',1e-9); close(r['Sediment Yield'],total_egress/1000,key+' yield tonne',MASS_TOL/1000); close(r['Soil Loss'],ch_det,key+' D',MASS_TOL); close(r['Upland Charge'],external,key+' external excludes Sinit',1e-9)
        close(r['Contributing Area'] if 'Contributing Area' in r else area/10000,area/10000,key+' area')
    for key in ('out','annual_out'):
        r=table[key][0];
        if key.startswith('annual') and r.get('year')!=year: fail(f'{key}: year')
        if r.get('key')!='runoff_volume' or r.get('units')!='m^3': fail(f'{key}: dynamic output key/unit')
        close(r.get('value'),outlet,key+' outlet',1e-9)
    for key in ('class','annual_class'):
        seen=[]
        for r in table[key]:
            if key.startswith('annual') and r.get('year')!=year: fail(f'{key}: year')
            c=r.get('Class'); seen.append(c)
            if c not in range(1,6): fail(f'{key}: class identity')
            close(r.get('Diameter'),finite(diameters[c-1],'HBP diameter')*1000,key+f' diameter {c}')
            for null in ('Specific Gravity','Pct Sand','Pct Silt','Pct Clay','Pct OM'):
                if r.get(null) is not None: fail(f'{key}: {null} must be null for native class presentation')
            fraction=r.get('Fraction In Flow Exiting'); expected=None if total_egress==0 else egress[c-1]/total_egress
            if expected is None:
                if fraction is not None: fail(f'{key}: zero-export fraction must be null')
            else: close(fraction,expected,key+f' fraction {c}',MASS_TOL)
        if sorted(seen)!=[1,2,3,4,5]: fail(f'{key}: exact class membership')
    a.out.write_text(json.dumps({'audit':'native-loss-table-readback-v2','status':'PASS','hbp_sha256':hbp['hbp_sha256'],'receiver_receipt_sha256':digest(a.receiver_receipt),'tables':{k:digest(a.interchange/v) for k,v in FILES.items()},'operands':{'surface_m3':surf,'lateral_m3':lateral,'hill_export_kg':S,'hill_detachment_kg':det,'hill_deposition_kg':dep,'channel_outlet_m3':outlet,'channel_external_m3_excluding_sinit':external,'channel_detachment_kg':ch_det,'channel_egress_kg':egress,'area_ha':area/10000}},indent=2)+'\n')
if __name__=='__main__': main()
