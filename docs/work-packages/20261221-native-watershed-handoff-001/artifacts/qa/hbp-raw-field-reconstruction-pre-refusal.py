#!/usr/bin/env python3
"""QA-only raw-field reconstruction for a native HBP candidate.

Imports the independent decoder only for byte parsing; expected values are
recomputed from retained JSON using the producer's documented source mapping.
"""
import argparse, hashlib, importlib.util, json
from pathlib import Path

def load(path):
    return json.loads(path.read_text())

def oracle(path):
    spec=importlib.util.spec_from_file_location("independent_oracle",path)
    module=importlib.util.module_from_spec(spec); spec.loader.exec_module(module); return module

def decode(m, hbp):
    data=hbp.read_bytes(); c,d,cx,strings=m.header(data)
    hid,nyear,begin,npart,nofe,layers=c.u32(),c.u32(),c.i32(),c.u16(),c.u16(),c.u16()
    c.string(); c.u16(); c.u8(); c.u16(); context=m.parse_context(c.raw(c.u32()),cx,d,strings)
    [c.f64() for _ in range(c.u32())]; years,count=m.parse_years(c,nyear); m.parse_registry(c)
    ds,de,entries=m.parse_directory(c,count); m.verify_footer(data,ds,de,entries)
    return [(entry,m.parse_payload(data[entry[4]:entry[4]+entry[5]],entry,layers,context['lanes'][1]['width_m'])) for entry in entries],context

def close_exact(label, actual, expected, failures):
    if actual != expected: failures.append(label)

def ltr(values):
    total=0.
    for value in values: total+=value
    return total

def expected(pair, erosion, width):
    lower=pair['lane_bodies'][1]; area=lower['binding']['area_m2']; surface=[]; lateral=[]
    for part,hour in zip(lower['diagnostics']['wb14_partitions'],lower['diagnostics']['hourly'],strict=True):
        s=part['runoff_kg_m2']*area/1000.; l=0.
        for edge in hour['edges']:
            if edge.get('kind')=='external_egress':
                value=edge['mass_kg_m2']*area/1000.
                if edge.get('sink')=='TopSaturation': s+=value
                elif edge.get('sink')=='Lateral': l+=value
        surface.append(s); lateral.append(l)
    upper,lowerstates=erosion['hours']['upper'],erosion['hours']['lower']
    sed=[state['exported_sediment_kg_m']*width for state in lowerstates]
    det=sum(x['total_detachment_kg'] for x in upper)+sum(x['total_detachment_kg'] for x in lowerstates)
    dep=sum(x['total_deposition_kg'] for x in upper)+sum(x['total_deposition_kg'] for x in lowerstates)
    total=ltr(sed); masses=[0.]*5
    for s,mass in zip(lowerstates,sed,strict=True):
        if s['exit_class_fractions'] is not None:
            for i,f in enumerate(s['exit_class_fractions']): masses[i]+=mass*f
    frac=[x/total for x in masses] if total>0 else [0.]*5
    volume=ltr(surface)
    conc=[f*total/volume for f in frac] if volume>0 else [0.]*5
    u,l=pair['lane_bodies']; carries=erosion['carries_after_day']
    state={1000:[u['final_state']['litter']['total_water_kg_m2'],l['final_state']['litter']['total_water_kg_m2']],1001:[u['final_state']['litter']['enthalpy_j_m2'],l['final_state']['litter']['enthalpy_j_m2']],1002:[x['total_water_kg_m2'] for b in (u,l) for x in b['final_state']['soil']],1003:[x['enthalpy_j_m2'] for b in (u,l) for x in b['final_state']['soil']],1004:[x['rfcum_m'] for x in carries],1005:[x['daydis'] for x in carries],1006:[x['rill_width_m'] for x in carries],1007:[float(x['ifrost']) for x in carries]}
    return surface,lateral,sed,det,dep,frac,conc,state

def main():
    p=argparse.ArgumentParser(); p.add_argument('--oracle',type=Path,required=True);p.add_argument('--hbp',type=Path,required=True);p.add_argument('--native-root',type=Path,required=True);p.add_argument('--out',type=Path,required=True);a=p.parse_args()
    m=oracle(a.oracle); days,context=decode(m,a.hbp); report={'audit':'hbp-raw-field-reconstruction-v1','status':'PASS','hbp_sha256':hashlib.sha256(a.hbp.read_bytes()).hexdigest(),'days':[],'failures':[]}
    for entry,day in days:
        ident=json.loads(day['identity']); interval=ident['lower']['day_interval_id']; pair=a.native_root/'connected-pair'/f'day-{interval}.json'; erosion=a.native_root/'native-wave1-erosion'/f'day-{interval}.json'
        e=expected(load(pair),load(erosion),context['lanes'][1]['width_m']); payload=data=day
        # Source values reconstructed independently from raw pair+erosion JSON.
        for label,actual,want in [('surface',payload['surface'],ltr(e[0])),('lateral',payload['lateral'],ltr(e[1])),('detachment',payload['detachment'],e[3]),('deposition',payload['deposition'],e[4])]: close_exact(f'day{interval}:{label}',actual,want,report['failures'])
        for label,actual,want in [('hourly_surface',payload['hourly_surface'],e[0]),('hourly_lateral',payload['hourly_lateral'],e[1]),('hourly_sediment',payload['hourly_sed'],e[2]),('fractions',payload['frac'],e[5]),('concentration',payload['conc'],e[6])]: close_exact(f'day{interval}:{label}',actual,want,report['failures'])
        for state in payload['states']: close_exact(f'day{interval}:state{state["id"]}',state['values'],e[7][state['id']],report['failures'])
        report['days'].append({'interval':interval,'pair_embedded':payload['native_pair_sha256'],'pair_actual':hashlib.sha256(pair.read_bytes()).hexdigest(),'erosion_embedded':payload['erosion_day_sha256'],'erosion_actual':hashlib.sha256(erosion.read_bytes()).hexdigest()})
    if report['failures']: report['status']='FAIL'
    a.out.write_text(json.dumps(report,indent=2)+"\n")
if __name__=='__main__': main()
