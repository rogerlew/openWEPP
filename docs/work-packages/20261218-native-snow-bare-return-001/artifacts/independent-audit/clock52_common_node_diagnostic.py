#!/usr/bin/env python3
"""Candidate-only clock-52 common-node remainder from frozen inputs + cached r7 contact.

No Direct/CLI/checkpoint state is read.  The contact is explicitly diagnostic
until r8 finishes; finite-slab order32 is likewise a candidate asset.
"""
from __future__ import annotations
import importlib.util, json, math, sys
from pathlib import Path
import numpy as np
HERE=Path(__file__).resolve().parent; ROOT=HERE.parents[4]
def load(name,path):
    s=importlib.util.spec_from_file_location(name,path); m=importlib.util.module_from_spec(s); sys.modules[name]=m; s.loader.exec_module(m); return m
cn=load('common_node_reference',HERE/'common_node_reference.py')
base=load('independent_input_base',ROOT/'docs/work-packages/20261217-native-snow-depletion-001/artifacts/independent-audit/may_independent_reference.py')
phase=load('independent_phase_laws',ROOT/'docs/work-packages/20261217-native-phase-publication-001/artifacts/independent-audit/native_b_phase_reference.py')
solar=load('unresolved_solar_primitives',ROOT/'docs/work-packages/20261217-native-snow-depletion-001/artifacts/transport-low-v2/capture_low_solar.py')
CONTROL=ROOT/'docs/work-packages/20261217-native-snow-restart-001/inputs/two-day-modeled-v2.json'
RAW=ROOT/'docs/work-packages/20261218-native-snow-bare-return-001/artifacts/unresolved-common-node-sqrt65-thermal-order32-raw.npz'
CONTACT=HERE/'contact-r11-parent-reconstruction.json'

def solar_rates(groups,mu,mass,f,raw):
    """Fresh 0..1 slab calls from V1 material triples; no resolved table."""
    mi=int(np.flatnonzero(raw['mu']==mu)[0]); wm=cn._bary(2*math.sqrt(mass)-1,2*np.sqrt(raw['mass'])-1); values=np.einsum('m,mdbc->dbc',wm,raw['nodes'][mi],optimize=True)
    data=solar.V1.read_bytes(); off=len(solar.HEADER)+solar.MASS_COUNT*8+solar.WAVE_COUNT*2*8+solar.WAVE_COUNT*2*solar.MASS_COUNT*solar.THERMAL_CHANNELS*8+2*5*24
    weights=np.frombuffer(data,dtype='<f8',count=8,offset=off).reshape(2,4)
    snow=delta=0.
    for direction,direct in enumerate((True,False)):
        flux=(groups[0],groups[2]) if direct else (groups[1],groups[3])
        for group,value in enumerate(flux):
            bands=((0,1.),) if group==0 else tuple((i+1,float(weights[direction,i])) for i in range(4))
            for band,w in bands:
                a,d=values[direction,band,:2]
                snow+=f*value*w*a; delta+=f*value*w*d
    bare=.9*(groups[0]+groups[1])+.82*(groups[2]+groups[3])
    return snow,bare+delta

def main():
    wire=json.loads(CONTROL.read_text()); initial,support,controls=base.daylight.extract_v2_control(wire); control=controls[52]
    raw=json.loads((HERE/'contact-event-r45-r11.json').read_text()); event=raw['10']; cold=np.asarray(event['event_state'],float); f=float(event['threshold_mass_kg_m2']); base_mass=float(event['base_ice_mass_kg_m2'])
    contact=json.loads(CONTACT.read_text())['10']; x0=cn.State(contact['snow_after_kg_m2'],contact['litter_water_after_kg_m2'],contact['litter_water_after_kg_m2'],0.,contact['joint_h_j_m2'],tuple(map(float,cold[3:13])))
    # Retained forcing constructor is dry-only; clone only to recover immutable
    # atmospheric/native/soil parameters, then apply wet/common-node laws below.
    column={'litter':{'liquid_kg_m2':0.,'ice_kg_m2':0.,'enthalpy_j_m2':0.},'soil':[{'total_water_kg_m2':float(w),'ice_kg_m2':0.} for w in initial['mass_temperature_seed']['soil_total_water_kg_m2']]}
    forcing,_=base.daylight.forcing_from_v2(initial,control['request'],f,x0.s,column)
    hourly,mask,mu=base.solar_context(control,initial,support); groups=base.optics.allocated_groups(hourly,mask)[0]
    rawsolar=np.load(ROOT/'docs/work-packages/20261218-native-snow-bare-return-001/artifacts/unresolved-solar-raw.npz'); cd=float(forcing.litter_heat_capacity_j_m2_k); depth=forcing.contact_resistance_m2_k_w*.1; cap=1000.*.12*depth
    ustar=.4*forcing.wind_m_s/math.log((forcing.reference_height_m-forcing.displacement_m)/forcing.momentum_roughness_m)
    covered_transfer=forcing.pressure_pa/(287.05*forcing.air_k)*.16*forcing.wind_m_s/math.log(1000.)**2
    bare_transfer=forcing.pressure_pa/(287.05*forcing.air_k)*ustar*.4/.13*(forcing.ground_roughness_m*ustar/1.5e-5)**(-.45)
    def provider(_t,x,*,common_endpoint=False):
        # Authority-visible endpoint control: no epsilon-S surrogate.
        t=cn.common_temperature(x,cd); covered=x.s/f
        if x.s==0 and not common_endpoint:
            bare_sw=.9*(groups[0]+groups[1])+.82*(groups[2]+groups[3])
            bare_lw=.96*(forcing.lw_down_w_m2-5.6703744191844294e-8*t**4)
            snow_lw=snow_sw=0.; litter_lw=bare_lw; litter_sw=bare_sw
        else:
            snow_lw,litter_lw=cn.thermal_finite_slab(RAW,forcing.lw_down_w_m2,t,t,covered,f)
            snow_sw,litter_sw=solar_rates(groups,mu,covered,f,rawsolar)
        # Existing dry-ice mass exchange is per covered area; native e_l/e_i
        # are outward and are scaled by exposed 1-f only in cn.native_rate_adapter.
        dry_ice=covered_transfer*(forcing.humidity_kg_kg-base.daylight.qsat_ice(t,forcing.pressure_pa)) if (x.s>0 or common_endpoint) else 0.
        availability=.5*(1-math.cos(math.pi*x.w/cap)); ql=phase.qsat_water(t,forcing.pressure_pa)
        el=bare_transfer*(availability*ql-forcing.humidity_kg_kg) if forcing.humidity_kg_kg<availability*ql else bare_transfer*(ql-forcing.humidity_kg_kg) if forcing.humidity_kg_kg>ql else 0.
        ei=0. # I=0 after the r7 contact projector; conditional below retains the native ice path.
        if x.i>0: ei=bare_transfer*(base.daylight.qsat_ice(t,forcing.pressure_pa)-forcing.humidity_kg_kg)
        kl=.1+.03*x.w/(1000.*depth); soil=base.daylight.soil_temperature(np.asarray(x.soil_h),forcing.soil_heat_capacity_j_m2_k,forcing.soil_water_kg_m2)
        faces=np.r_[(t-soil[0])/(depth/kl+forcing.soil_resistance_m2_k_w[0]),2*(soil[:-1]-soil[1:])/(forcing.soil_resistance_m2_k_w[:-1]+forcing.soil_resistance_m2_k_w[1:]),0.]
        if x.s==0 and not common_endpoint:
            # Wet native bare state: snow receiver/exchange is absent; the
            # finite-slab m=0 floor receiver is whole-tile litter radiation.
            return cn.native_rate_adapter(f=0.,rs=0.,rl=litter_lw+litter_sw,soil_faces=tuple(map(float,faces[:10])),covered_sensible=0.,bare_sensible_out=-bare_transfer*1004.64*(forcing.air_k-t),dry_ice_rate=0.,native_el_out=el,native_ei_out=ei,hv_ice=phase.hv(t),hv_liquid=phase.hv(t if el>=0 else forcing.air_k),hv_litter_ice=phase.hv(t if ei>=0 else forcing.air_k),litter_sw=litter_sw,litter_lw=litter_lw)
        return cn.native_rate_adapter(f=f,rs=snow_sw,rl=snow_lw+litter_lw+litter_sw,soil_faces=tuple(map(float,faces[:10])),covered_sensible=f*covered_transfer*1004.64*(forcing.air_k-t),bare_sensible_out=-(1-f)*bare_transfer*1004.64*(forcing.air_k-t),dry_ice_rate=dry_ice,native_el_out=el,native_ei_out=ei,hv_ice=phase.hv(forcing.air_k if dry_ice>=0 else t),hv_liquid=phase.hv(t if el>=0 else forcing.air_k),hv_litter_ice=phase.hv(t if ei>=0 else forcing.air_k),snow_sw=snow_sw,snow_lw=snow_lw,litter_sw=litter_sw,litter_lw=litter_lw)
    if '--rates-only' in sys.argv:
        r=provider(0.,x0); print(json.dumps({'status':'DIAGNOSTIC_ONLY: complete input-derived r11 contact; response asset candidate','input':str(CONTROL.relative_to(ROOT)),'contact_elapsed_s':contact['elapsed_s'],'remainder_s':contact['remaining_s'],'cover':f,'groups_w_m2':groups,'state':x0.__dict__,'rates':r.__dict__,'power_w_m2':r.p()},indent=2,sort_keys=True)); return
    # localize_s0 selects common_endpoint only for terminal zero-duration k4.
    end=float(contact['remaining_s']); event_elapsed,event_state,event_ledger,_chart=cn.localize_s0(provider,x0,cd,64 if ('--s0-only' in sys.argv or '--quick' in sys.argv) else 2048); 
    if event_elapsed>end: raise cn.Failure('S0 outside clock remainder')
    if '--s0-only' in sys.argv:
        print(json.dumps({'status':'DIAGNOSTIC_ONLY: complete input-derived r11 S0 common-node event; 64-part preview','s0_elapsed_s':event_elapsed,'s0_state':event_state.__dict__,'s0_ledger':event_ledger.__dict__,'clock_remaining_s':end-event_elapsed},indent=2,sort_keys=True)); return
    common_close=cn.closure(x0,event_state,event_ledger)
    post,ledger=cn.integrate(provider,event_state,cd,event_elapsed,end); close=cn.closure(event_state,post,ledger)
    refinement=None
    if '--refined' in sys.argv:
        refinement=cn.localize_s0_refined(provider,x0,cd,2048)
        refinement['event']={'elapsed_s':refinement['event'][0],'state':refinement['event'][1].__dict__,'ledger':refinement['event'][2].__dict__}
    print(json.dumps({'status':'DIAGNOSTIC_ONLY: complete r11 contact; raw solar candidate and exact canonical bare endpoint','input':str(CONTROL.relative_to(ROOT)),'contact_elapsed_s':contact['elapsed_s'],'remainder_s':end,'s0_elapsed_s':event_elapsed,'s0_state':event_state.__dict__,'s0_ledger':event_ledger.__dict__,'s0_closure':common_close,'cover':f,'groups_w_m2':groups,'post':post.__dict__,'ledger':ledger.__dict__,'closure':close,'refinement':refinement},indent=2,sort_keys=True))
if __name__=='__main__': main()
