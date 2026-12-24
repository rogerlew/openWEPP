#!/usr/bin/env python3
"""Independent resolved cold-snow/litter single-event component reference.
Static design; not an ordinary-run or release qualification program.
"""
from __future__ import annotations
import argparse
import hashlib
import importlib.util
import json
import math
from pathlib import Path
import sys
import numpy as np
import scipy
from scipy.integrate import solve_ivp

TF, LF, CI, CW = 273.15, 333600.0, 2106.0, 4218.0
SIZE = 43
MASS = np.array([0, 2, 14, 15, 16, 17, 18, 19, 41, 42])
INPUT_SHA = '685663645a80f6441a2d3c3b5422ef0da32109d1d3d4eea24bb192b6814d6959'
THERMAL_SHA = 'a6900d2ef80de17c857dbdeb319e71dac025e1e436c737706b5e26f0af662712'
SOURCE_SHA = {
    'native_b_phase_reference.py': '471d0a4335bb786e53a18196dfd1b95ee041ca552163f4baef8f182cf6996e14',
    'fixtures/dependencies/native_b_daylight_optics.py': 'dc5bf5e69469b2c43c8e73c71e87202bf329d4daa6d15254dd79e167355c8e74',
    'fixtures/dependencies/native_b_daylight_oracle.py': 'f84bb5cfc4dc27988e9657d22c668fed452eba5fc7e397c9cd94744667428f04',
    'fixtures/dependencies/native_b_phase_oracle.py': '75f4dbfa3ae945ee382b5de2dbb8f8537da3481be182fe22cba27e5d743a03b0',
    'fixtures/dependencies/reconstruct.py': '3dd459a364cb45d4643237aedf11b83d6b5b16c9178a75c1d3159357f489faa0',
    'fixtures/dependencies/solar_reference.py': 'f2f6dd7c952b63db0423cb6db9edcc92666748e8fac1266d5673bdfc462ee9e2',
}
NAMES = (
    ['snow_mass', 'snow_H', 'litter_mass', 'litter_H']
    + [f'soil_H_{i}' for i in range(10)]
    + ['snow_vapor_mass_in', 'snow_vapor_mass_out',
       'liquid_vapor_mass_in', 'liquid_vapor_mass_out',
       'ice_vapor_mass_in', 'ice_vapor_mass_out']
    + ['snow_vapor_H_in', 'snow_vapor_H_out',
       'liquid_vapor_H_in', 'liquid_vapor_H_out',
       'ice_vapor_H_in', 'ice_vapor_H_out']
    + ['snow_LW', 'litter_LW', 'snow_sensible', 'litter_sensible', 'contact']
    + [f'face_{i}' for i in range(10)] + ['litter_melt', 'litter_freeze']
)


class ReferenceFailure(RuntimeError):
    pass


def require(ok, label):
    if not bool(ok):
        raise ReferenceFailure(label)


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def load_phase(root):
    directory = root / 'docs/work-packages/20261217-native-phase-publication-001/artifacts/independent-audit'
    files = [directory / name for name in SOURCE_SHA]
    for name, expected in SOURCE_SHA.items():
        require(digest(directory / name) == expected, 'executable source custody: '+name)
    source = directory / 'native_b_phase_reference.py'
    spec = importlib.util.spec_from_file_location('phase55_reference_dependencies', source)
    require(spec is not None and spec.loader is not None, 'dependency loader')
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module, files


def inverse(m, h, cd):
    require(math.isfinite(m) and math.isfinite(h) and m > 0 and cd > 0,
            'litter caloric input')
    if h < 0:
        return TF + h / (cd + CI*m), 0.0, m
    if h <= LF*m:
        return TF, h/LF, m-h/LF
    return TF + (h-LF*m)/(cd+CW*m), m, 0.0


def prepare(root):
    root = root.resolve()
    phase, sources = load_phase(root)
    path = root / 'docs/work-packages/20261223-native-release-domain-qualification-001/inputs/refreeze-v1/input.json'
    thermal = root / 'docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/resolved/thermal.npz'
    require(digest(path) == INPUT_SHA, 'input custody')
    require(digest(thermal) == THERMAL_SHA, 'thermal custody')
    wire = json.loads(path.read_text())
    candidates = [r for r in wire['days'][1]['requests'] if r['interval_id'] == 27]
    require(len(candidates) == 1, 'request identity')
    request = candidates[0]
    b, met = request['boundary'], request['forcing']
    expected = {'boundary_temperature_k':269.0, 'lw_down_w_m2':200.0,
                'specific_humidity_kg_kg':0.002079919771728516}
    require(all(met[k] == v for k,v in expected.items()), 'frozen atmosphere')
    zero = ['sw_direct_vis_w_m2','sw_diffuse_vis_w_m2',
            'sw_direct_nir_w_m2','sw_diffuse_nir_w_m2',
            'rain_kg_m2_s','ground_snow_kg_m2']
    require(all(met[k] == 0 for k in zero) and met['terminal_packet'] is False,
            'zero shortwave/rain/terminal support')
    geometry = {'pressure_pa':81881.05625000001,'wind_m_s':7.853725230742415,
                'reference_height_m':10.0,'displacement_m':0.0,
                'momentum_roughness_m':0.01,'ground_roughness_m':0.01,
                'pai_1':0.0,'emissivity_1':0.96}
    require(all(b[k] == v for k,v in geometry.items()) and b['neutral'] is True,
            'frozen plant-free geometry')
    initial = wire['initial']
    parameters = initial['native_parameters']
    water = np.asarray(initial['mass_temperature_seed']['soil_total_water_kg_m2'],float)
    require(water.shape == (10,), 'ten soil masses')
    require(parameters['litter_depth_m'] == 0.03, 'litter depth')
    # Parameter extraction only. This dry column is never a physical seed.
    column = {'litter':{'liquid_kg_m2':0.0,'ice_kg_m2':0.0,'enthalpy_j_m2':0.0},
              'soil':[{'total_water_kg_m2':float(m),'ice_kg_m2':0.0} for m in water]}
    forcing, checked = phase.daylight.forcing_from_v2(initial,request,0.04,0.24,column)
    require(np.array_equal(checked,water), 'soil mass extraction')
    cd = forcing.litter_heat_capacity_j_m2_k
    depth = parameters['litter_depth_m']
    capacity = 1000.0*0.12*depth
    y0 = np.zeros(SIZE)
    y0[:4] = [0.24,2100.0*0.24*(270.0-TF),1.8,
              LF*1.8+(cd+CW*1.8)*(273.16-TF)]
    y0[4:14] = LF*water + forcing.soil_heat_capacity_j_m2_k*(273.25-TF)
    require(len(NAMES) == SIZE and y0.shape == (SIZE,), 'state layout')
    require(np.isfinite(y0).all() and 0 < y0[2] < capacity, 'initial inventory')
    manifest = {
        'role':'DIAGNOSTIC_ONLY_DERIVED_COMPONENT_NOT_ORDINARY_REFREEZE',
        'source_files':{str(x):digest(x) for x in sources},
        'source_self_sha256':digest(Path(__file__)),
        'input':{'path':str(path),'sha256':INPUT_SHA},
        'thermal':{'path':str(thermal),'sha256':THERMAL_SHA},
        'request':request,'parameters':parameters,
        'candidate':{'cover':0.04,'snow_tile_mass_kg_m2':0.24,
                     'snow_covered_mass_kg_m2':6.0,'snow_temperature_k':270.0,
                     'litter_mass_kg_m2':1.8,'litter_temperature_k':273.16,
                     'soil_temperature_k':[273.25]*10,'soil_water_kg_m2':water.tolist(),
                     'litter_dry_capacity_j_m2_k':cd,'litter_capacity_kg_m2':capacity,
                     'soil_capacity_j_m2_k':forcing.soil_heat_capacity_j_m2_k.tolist(),
                     'soil_resistance_m2_k_w':forcing.soil_resistance_m2_k_w.tolist(),
                     'initial_state':y0.tolist()},
        'state_names':NAMES,'clock_duration_s':1800.0,'post_event_s':900.0,
        'reference_only_mass_domain_covered_kg_m2':[4.0,11.0],
        'comparison':{'mass_kg_m2':1e-9,'energy_j_m2':1e-6,'event_s':1e-6},
        'arms':[{'max_step_s':0.5,'rtol':1e-13,'mass_atol':1e-13,'energy_atol':1e-9},
                {'max_step_s':0.25,'rtol':2.5e-14,'mass_atol':2.5e-14,'energy_atol':2.5e-10}],
        'versions':{'python':sys.version,'numpy':np.__version__,'scipy':scipy.__version__},
    }
    return phase,forcing,thermal,depth,capacity,y0,manifest


def rhs_factory(phase,F,basis,depth,capacity):
    cd = F.litter_heat_capacity_j_m2_k
    rho = F.pressure_pa/(287.05*F.air_k)
    us = 0.4*F.wind_m_s/math.log((F.reference_height_m-F.displacement_m)/F.momentum_roughness_m)
    bare = rho*us*0.4/0.13*(F.ground_roughness_m*us/1.5e-5)**(-0.45)
    snow_transfer = rho*F.cover*0.16*F.wind_m_s/math.log(1000.0)**2
    R = F.soil_resistance_m2_k_w

    def rhs(t,y):
        require(y.shape == (SIZE,) and np.isfinite(y).all(), 'state finite/layout')
        S,Hs,M,Hl = map(float,y[:4])
        require(S>0 and 0<M<capacity, 'competing inventory/capacity boundary')
        Ts = TF+Hs/(2100.0*S)
        Tl,W,I = inverse(M,Hl,cd)
        soil = phase.daylight.soil_temperature(y[4:14],F.soil_heat_capacity_j_m2_k,F.soil_water_kg_m2)
        require(4.0 <= S/F.cover <= 11.0 and 265.0 <= Ts < TF,
                'competing snow support/phase boundary')
        require(265.0 <= Tl <= 320.0 and W>=0 and I>=0 and Hl>0,
                'competing litter lower/thermal boundary')
        require(np.isfinite(soil).all() and np.all(soil>TF) and np.all(soil<=320),
                'competing soil phase/domain boundary')
        slw,llw = basis.fluxes(S/F.cover,F.cover,Ts,Tl,F.lw_down_w_m2)
        vs = snow_transfer*(F.humidity_kg_kg-phase.daylight.qsat_ice(Ts,F.pressure_pa))
        ss = snow_transfer*1004.64*(F.air_k-Ts)
        ls = (1.0-F.cover)*bare*1004.64*(F.air_k-Tl)

        def outward(qsat,share,theta):
            require(0<=share<=1 and 0<=theta<=1, 'phase availability domain')
            availability=0.5*(1.0-math.cos(math.pi*theta))
            if F.humidity_kg_kg < availability*qsat:
                delta=availability*qsat-F.humidity_kg_kg
            elif F.humidity_kg_kg <= qsat:
                delta=0.0
            else:
                delta=qsat-F.humidity_kg_kg
            return bare*share*delta

        el=outward(phase.qsat_water(Tl,F.pressure_pa),W/M,W/(capacity-I) if capacity>I else 0.0)
        ei=outward(phase.daylight.qsat_ice(Tl,F.pressure_pa),I/M,I/capacity)
        ql,qi=-(1.0-F.cover)*el,-(1.0-F.cover)*ei
        kl=0.1+0.03*W/(1000.0*depth)
        ks=phase.daylight.snow_conductivity(Ts,F.pressure_pa)
        contact=phase.wet_snow_litter_contact(F.cover,Tl,Ts,F.contact_resistance_m2_k_w,W,S/F.cover,ks)
        faces=np.r_[(Tl-soil[0])/(depth/kl+R[0]),
                    2.0*(soil[:-1]-soil[1:])/(R[:-1]+R[1:]),0.0]
        masses=np.array([max(vs,0.0),max(-vs,0.0),max(ql,0.0),max(-ql,0.0),max(qi,0.0),max(-qi,0.0)])
        energies=masses*np.array([phase.hv(F.air_k),phase.hv(Ts),phase.hv(F.air_k),phase.hv(Tl),phase.hv(F.air_k),phase.hv(Tl)])
        P=llw+ls-contact-faces[0]+energies[2]-energies[3]+energies[4]-energies[5]
        conversion=P/LF-ql if Hl<=LF*M else qi
        dy=np.zeros(SIZE)
        dy[0]=vs
        dy[1]=slw+ss+energies[0]-energies[1]+contact
        dy[2]=ql+qi
        dy[3]=P
        dy[4:14]=faces[:-1]-faces[1:]
        dy[14:20]=masses
        dy[20:26]=energies
        dy[26:31]=[slw,llw,ss,ls,contact]
        dy[31:41]=faces[:10]
        dy[41:43]=[max(conversion,0.0),max(-conversion,0.0)]
        require(np.isfinite(dy).all(), 'nonfinite physical RHS')
        return dy

    return rhs


def endpoint_material(y,cd):
    T,W,I=inverse(float(y[2]),float(y[3]),cd)
    delta=T-TF
    reconstructed=cd*delta+I*CI*delta+W*(LF+CW*delta)
    require(abs(reconstructed-y[3])<=1e-6, 'endpoint constituent caloric identity')
    require(abs(W+I-y[2])<=1e-9, 'endpoint phase mass identity')
    return T,W,I


def reconstruct(a,b,cd):
    d=b-a
    _,Wa,Ia=endpoint_material(a,cd)
    _,Wb,Ib=endpoint_material(b,cd)
    mass={'snow':d[0]-d[14]+d[15],
          'litter':d[2]-d[16]+d[17]-d[18]+d[19],
          'liquid':Wb-Wa-d[16]+d[17]-d[41]+d[42],
          'ice':Ib-Ia-d[18]+d[19]+d[41]-d[42]}
    energy={'snow':d[1]-d[26]-d[28]-d[20]+d[21]-d[30],
            'litter':d[3]-d[27]-d[29]-d[22]+d[23]-d[24]+d[25]+d[30]+d[31]}
    for i in range(10):
        energy[f'soil_{i}']=d[4+i]-d[31+i]+(d[32+i] if i<9 else 0.0)
    energy['system']=(d[1]+d[3]+math.fsum(map(float,d[4:14]))
                      -d[26]-d[27]-d[28]-d[29]
                      -d[20]+d[21]-d[22]+d[23]-d[24]+d[25])
    require(all(math.isfinite(float(v)) and abs(v)<=1e-9 for v in mass.values()), 'owner mass closure')
    require(all(math.isfinite(float(v)) and abs(v)<=1e-6 for v in energy.values()), 'owner energy closure')
    require(np.all(d[14:20]>=0) and np.all(d[41:43]>=0), 'gross phase/mass custody')
    return {'mass_kg_m2':{k:float(v) for k,v in mass.items()},
            'energy_j_m2':{k:float(v) for k,v in energy.items()}}


def integrate_arm(rhs,y0,cd,settings):
    require(y0[3]-LF*y0[2]>0, 'initial warm branch')
    dy0=rhs(0.0,y0)
    require(dy0[3]-LF*dy0[2]<0, 'initial directed cooling')
    atol=np.full(SIZE,settings['energy_atol'])
    atol[MASS]=settings['mass_atol']
    require(atol.shape==(SIZE,), 'atol shape')

    def root(t,y):
        return y[3]-LF*y[2]

    root.direction=-1
    root.terminal=True
    options=dict(method='DOP853',max_step=settings['max_step_s'],
                 rtol=settings['rtol'],atol=atol,dense_output=True)
    first=solve_ivp(rhs,(0.0,1800.0),y0,events=root,**options)
    require(first.success and first.status==1 and len(first.t_events[0])==1,
            'missing first caloric event')
    event=float(first.t_events[0][0])
    ye=np.asarray(first.y_events[0][0],float).copy()
    require(0<event and event+900.0<=1800.0, 'event/post support outside original clock')
    require(abs(ye[3]-LF*ye[2])<=1e-6, 'caloric root residual')
    derivative=rhs(event,ye)
    require(derivative[3]-LF*derivative[2]<0, 'event outgoing direction')

    def return_warm(t,y):
        return y[3]-LF*y[2]

    return_warm.direction=1
    return_warm.terminal=True
    second=solve_ivp(rhs,(event,event+900.0),ye,events=return_warm,**options)
    require(second.success and second.status==0 and len(second.t_events[0])==0,
            'competing post-event warm return')
    end=np.asarray(second.y[:,-1],float).copy()
    require(second.t[-1]==event+900.0, 'post-event end time')
    require(end[42]-ye[42]>0, 'no positive accepted post-event freeze')
    audits={'prefix':reconstruct(y0,ye,cd),'post':reconstruct(ye,end,cd),
            'whole':reconstruct(y0,end,cd)}
    return {'event_s':event,'post_end_s':event+900.0,
            'event_state':ye.tolist(),'post_state':end.tolist(),
            'audits':audits,'nfev':first.nfev+second.nfev,
            'initial_gdot_j_m2_s':float(dy0[3]-LF*dy0[2])}


def compare(a,b):
    require(abs(a['event_s']-b['event_s'])<=1e-6,'event refinement')
    require(abs(a['post_end_s']-b['post_end_s'])<=1e-6,'post timestamp refinement')
    tolerance=np.full(SIZE,1e-6)
    tolerance[MASS]=1e-9
    result={}
    for key in ('event_state','post_state'):
        x,z=np.asarray(a[key]),np.asarray(b[key])
        require(x.shape==z.shape==(SIZE,), 'comparison shape')
        delta=np.abs(x-z)
        require(np.isfinite(delta).all() and np.all(delta<=tolerance), 'state/operand refinement '+key)
        result[key]={name:float(v) for name,v in zip(NAMES,delta,strict=True)}
    result['event_delta_s']=abs(a['event_s']-b['event_s'])
    return result


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--root',type=Path,required=True)
    mode=parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--prepare',action='store_true')
    mode.add_argument('--execute',action='store_true')
    args=parser.parse_args()
    phase,F,thermal,depth,capacity,y0,manifest=prepare(args.root)
    if args.prepare:
        print(json.dumps({'status':'PREPARED_ONLY_NO_RHS_OR_TRAJECTORY',
                          'manifest':manifest},indent=2,allow_nan=False))
        return
    # Only an explicitly authorized --execute invocation reaches this point.
    basis=phase.daylight.RawThermalBasis.load(thermal)
    rhs=rhs_factory(phase,F,basis,depth,capacity)
    arms=[integrate_arm(rhs,y0.copy(),F.litter_heat_capacity_j_m2_k,s)
          for s in manifest['arms']]
    refinement=compare(*arms)
    print(json.dumps({'status':'COMPONENT_REFERENCE_CHECKS_PASS_NOT_PRODUCTION_QUALIFICATION',
                      'manifest':manifest,'arms':arms,'refinement':refinement},
                     indent=2,allow_nan=False))


if __name__=='__main__':
    try:
        main()
    except ReferenceFailure as exc:
        print(json.dumps({'status':'COMPONENT_NON_SUCCESS','reason':str(exc)}),file=sys.stderr)
        raise SystemExit(1)
