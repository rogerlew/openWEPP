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
import os
import re
from dataclasses import asdict, replace
from pathlib import Path
import sys
import numpy as np
import scipy
from scipy.integrate import solve_ivp

TF, LF, CI, CW = 273.15, 333600.0, 2106.0, 4218.0
SIZE = 43
LAST_EVALUATION = {}
MASS = np.array([0, 2, 14, 15, 16, 17, 18, 19, 41, 42])
INPUT_SHA = '685663645a80f6441a2d3c3b5422ef0da32109d1d3d4eea24bb192b6814d6959'
THERMAL_SHA = 'a6900d2ef80de17c857dbdeb319e71dac025e1e436c737706b5e26f0af662712'
LOW_THERMAL_SHA = '80197440a658770f9eba59adedcfea6715803787bf967628b20d4deaaeb2c6eb'
MAY_LOW_SHA = '5337ff4592711a873024084c93e88505f18e6c563a68d29b3eec1cda06fc99bd'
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
    path = Path('/home/roger/.cache/openwepp/release-domain-20261223/caloric-diagnostic-01/actual-refreeze/input.json')
    extracted_path = Path('/home/roger/.cache/openwepp/release-domain-20261223/caloric-diagnostic-01/extracted_initial.json')
    thermal = root / 'docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/resolved/thermal.npz'
    low_thermal = root / 'docs/work-packages/20261217-native-snow-depletion-001/artifacts/transport-low-v2/thermal-low-v2.npz'
    may_low = root / 'docs/work-packages/20261217-native-snow-depletion-001/artifacts/independent-audit/may_low_reference.py'
    require(digest(path) == INPUT_SHA, 'input custody')
    require(digest(extracted_path) == 'faadd22e2d372116d0f56b27f11b33ab4708da9e5e18568b6875200cbb9001c4', 'frozen owner digest')
    frozen = Path(__file__).with_name('frozen_actual_input.json')
    require(digest(frozen) == 'faadd22e2d372116d0f56b27f11b33ab4708da9e5e18568b6875200cbb9001c4' and frozen.read_bytes() == extracted_path.read_bytes(), 'reviewed owner equality')
    extracted = json.loads(extracted_path.read_text())
    require(extracted['status'] == 'EXTRACTED_INITIAL_OWNER_ONLY_NO_RHS_OR_TRAJECTORY', 'owner extraction status')
    require(extracted['input_sha256'] == INPUT_SHA, 'owner/input binding')
    diagnostic = Path('/home/roger/.cache/openwepp/release-domain-20261223/caloric-diagnostic-01')
    pins = {'extract_initial.py':'0a5608876d3e60ed7852324973f22e2680c6565f0d3da1b977f1418df681e1a6',
            'actual-refreeze/stderr':'523d4478e6b4115a9844ed1d7058f0013115e4b8038d60ef6ab7fe2c74536d23',
            'actual-refreeze/result.json':'9372ceee613096150cc07f1365c6865bfb20008e7143e137efe107f5bc9a53f8',
            'actual-refreeze/build-record':'72b265dc6b4c9f8d264374d315a421ef9202fb1213a425eed4744a76a911a589',
            'source.before.json':'457f28f68154cce9a2b33859d1e4e81d4431b477a6819620a8e70d9890167a37',
            'source.after.json':'457f28f68154cce9a2b33859d1e4e81d4431b477a6819620a8e70d9890167a37',
            'openwepp-cli-hill-diagnostic':'001149b54986a9defcb0141feed4fe4d3dbd406f27115bd68fa54ce1ee0b79e7'}
    require(all(digest(diagnostic/name)==sha for name,sha in pins.items()), 'diagnostic transitive custody')
    require(digest(thermal) == THERMAL_SHA, 'thermal custody')
    require(digest(low_thermal) == LOW_THERMAL_SHA and digest(may_low) == MAY_LOW_SHA, 'low thermal/source custody')
    wire = json.loads(path.read_text())
    # The immutable diagnostic captured a runtime half-clock request, so retain
    # its exact serialized fields rather than substituting a neighboring input packet.
    request = {'interval_id':1104, 'start_time_s':93600.0, 'duration_s':1800.0,
               'forcing':{'boundary_temperature_k':269.0,'specific_humidity_kg_kg':0.002079919771728516,
                          'sw_direct_vis_w_m2':0.0,'sw_diffuse_vis_w_m2':0.0,
                          'sw_direct_nir_w_m2':0.0,'sw_diffuse_nir_w_m2':0.0,
                          'lw_down_w_m2':200.0,'rain_kg_m2_s':0.0,'ground_snow_kg_m2':0.0,
                          'terminal_packet':False},
               'boundary':{'pressure_pa':81881.05625000001,'wind_m_s':7.853725230742415,
                           'reference_height_m':10.0,'displacement_m':0.0,
                           'momentum_roughness_m':0.01,'ground_roughness_m':0.01,
                           'pai_1':0.0,'emissivity_1':0.96,'neutral':True}}
    observed=[v for v in (diagnostic/'actual-refreeze/stderr').read_text().splitlines() if v.startswith('resolved-litter-caloric-branch diagnostic=')]
    require(len(observed)==1, 'one runtime request')
    runtime=observed[0].split('request:NativeGroundRunRequest { ',1)[1]
    def captured_number(name):
        values=re.findall(r'(?:^|[ {,])'+re.escape(name)+r': (?:TemperatureKelvin\()?([-+0-9.e]+)',runtime)
        require(len(values)==1, 'captured scalar '+name)
        return float(values[0])
    for key in ('interval_id','start_time_s','duration_s'):
        require(captured_number(key)==request[key], 'captured runtime clock '+key)
    selected=[v for v in wire['days'][1]['requests'] if v['interval_id']==27]
    require(len(selected)==1, 'source packet cardinality')
    packet=selected[0]
    require(packet['start_epoch_s']==request['start_time_s'] and packet['duration_s']==2.0*request['duration_s'], 'source hour/runtime half-clock')
    for family in ('forcing','boundary'):
        for key,value in request[family].items():
            require(packet[family][key]==value, 'source field '+key)
            name={'boundary_temperature_k':'boundary_temperature','pai_1':'pai','emissivity_1':'emissivity'}.get(key,key)
            if isinstance(value,bool):
                require(re.search(r'\b'+name+r': '+str(value).lower()+r'\b',runtime) is not None, 'captured field '+key)
            else:
                require(captured_number(name)==value, 'captured field '+key)
    require(extracted['parameters']==wire['initial']['native_parameters'], 'parameter equality')
    phase, sources = load_phase(root)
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
    water = np.asarray([x['total_water'] for x in extracted['soil']],float)
    require(water.shape == (10,), 'ten soil masses')
    require(parameters['litter_depth_m'] == 0.03, 'litter depth')
    # forcing_from_v2 is a parameter/soil-water helper with an explicit dry-
    # litter admission.  Its dry litter is never a physical seed; the actual
    # resolved owner below supplies M/H exactly and the extracted soil water.
    column = {'litter':{'liquid_kg_m2':0.0,'ice_kg_m2':0.0,'enthalpy_j_m2':0.0},
              'soil':[{'total_water_kg_m2':float(m),'ice_kg_m2':0.0} for m in water]}
    forcing, checked = phase.daylight.forcing_from_v2(initial,request,extracted['cover'],extracted['snow']['mass'],column)
    require(np.array_equal(checked,water), 'soil mass extraction')
    cd = forcing.litter_heat_capacity_j_m2_k
    depth = parameters['litter_depth_m']
    capacity = 1000.0*0.12*depth
    y0 = np.zeros(SIZE)
    y0[:4] = [extracted['snow']['mass'],extracted['snow']['enthalpy'],
              extracted['litter']['total_water'],extracted['litter']['enthalpy']]
    y0[4:14] = [x['enthalpy'] for x in extracted['soil']]
    require(len(NAMES) == SIZE and y0.shape == (SIZE,), 'state layout')
    require(np.isfinite(y0).all() and 0 < y0[2] < capacity, 'initial inventory')
    manifest = {
        'role':'DIAGNOSTIC_ONLY_DERIVED_COMPONENT_NOT_ORDINARY_REFREEZE',
        'source_files':{str(x):digest(x) for x in sources},
        'source_self_sha256':digest(Path(__file__)),
        'input':{'path':str(path),'sha256':INPUT_SHA},
        'immutable_owner_extract':{'path':str(extracted_path),'sha256':digest(extracted_path),
                                   'raw_stderr_sha256':extracted['raw_stderr_sha256']},
        'diagnostic_transitive_custody':{name:{'path':str(diagnostic/name),'sha256':sha} for name,sha in pins.items()},
        'thermal':{'path':str(thermal),'sha256':THERMAL_SHA},
        'request':request,'parameters':parameters,
        'candidate':{'cover':extracted['cover'],'snow_tile_mass_kg_m2':extracted['snow']['mass'],
                     'snow_covered_mass_kg_m2':extracted['snow']['mass']/extracted['cover'],
                     'snow_H_j_m2':extracted['snow']['enthalpy'],'snow_age_days':extracted['snow']['age_days'],
                     'snow_age_formula':'actual_age_days + t_s/86400 (zero frost input required)',
                     'litter_mass_kg_m2':extracted['litter']['total_water'],'litter_H_j_m2':extracted['litter']['enthalpy'],
                     'soil_H_j_m2':[x['enthalpy'] for x in extracted['soil']],'soil_water_kg_m2':water.tolist(),
                     'litter_dry_capacity_j_m2_k':cd,'litter_capacity_kg_m2':capacity,
                     'soil_capacity_j_m2_k':forcing.soil_heat_capacity_j_m2_k.tolist(),
                     'soil_resistance_m2_k_w':forcing.soil_resistance_m2_k_w.tolist(),
                     'initial_state':y0.tolist()},
        'state_names':NAMES,'clock_duration_s':1800.0,'post_event_s':'lower_event_to_exact_elapsed_1800_s',
        'reference_only_mass_domain_covered_kg_m2':[1.0,11.0],
        'endpoint_method':{
            'source':str(Path(phase.endpoint.__file__)),
            'sha256':SOURCE_SHA['fixtures/dependencies/native_b_phase_oracle.py'],
            'method':'retained guarded DOP853 and coupled trapezoidal endpoint with half-tail replay',
            'tail_max_s':1e-7,'dt_tolerance_s':1e-10,
            'max_retries':64,'max_iterations':64,
            'internal_coordinate_1':'-litter_H; positive incoming warm derivative',
            'internal_coordinate_3':'snow_H; all other coordinates unchanged',
            'incoming':'strict warm; positive localizer derivative at every evaluation',
            'endpoint':'explicit incoming warm at exact margin zero',
            'outgoing':'explicit plateau; negative margin is non-success',
        },
        'comparison':{'mass_kg_m2':1e-9,'energy_j_m2':1e-6,'event_s':1e-6},
        'arms':[{'max_step_s':0.5,'rtol':1e-13,'mass_atol':1e-13,'energy_atol':1e-9},
                {'max_step_s':0.25,'rtol':2.5e-14,'mass_atol':2.5e-14,'energy_atol':2.5e-10}],
        'low_support':{'may_low_reference':str(may_low),'may_low_reference_sha256':MAY_LOW_SHA,
                       'thermal_low_path':str(low_thermal),'thermal_low_sha256':LOW_THERMAL_SHA},
        'cold_stage_vectors':[
            {'id':'D_dry_ice_out','air_k':269.0,'humidity_kg_kg':0.0,
             'litter_H_j_m2':-1000.0,'expected_ice_vapor':'out'},
            {'id':'C_humid_ice_in','air_k':290.0,'humidity_kg_kg':0.01,
             'litter_H_j_m2':-1000.0,'expected_ice_vapor':'in'}],
        'stage_only_contract':{'role':'DERIVED_STAGE_ONLY_NOT_ORDINARY_TRAJECTORY',
                               'evaluations_per_vector':1,'integration_forbidden':True,
                               'gross_melt_freeze_kg_m2_s':0.0,
                               'dimensional_support_s':0.001,
                               'mass_tolerance_kg_m2':1e-9,'energy_tolerance_j_m2':1e-6},
        'versions':{'python':sys.version,'numpy':np.__version__,'scipy':scipy.__version__},
    }
    return phase,forcing,thermal,depth,capacity,y0,manifest


def rhs_factory(phase,F,basis,depth,capacity,zero_frost_required=True):
    cd = F.litter_heat_capacity_j_m2_k
    rho = F.pressure_pa/(287.05*F.air_k)
    us = 0.4*F.wind_m_s/math.log((F.reference_height_m-F.displacement_m)/F.momentum_roughness_m)
    bare = rho*us*0.4/0.13*(F.ground_roughness_m*us/1.5e-5)**(-0.45)
    snow_transfer = rho*F.cover*0.16*F.wind_m_s/math.log(1000.0)**2
    R = F.soil_resistance_m2_k_w

    def rhs(t,y,side,margin):
        LAST_EVALUATION.clear()
        LAST_EVALUATION.update(t_s=float(t),state=np.asarray(y).tolist(),side=side,margin=float(margin),role='trial RHS input, not accepted state')
        require(y.shape == (SIZE,) and np.isfinite(y).all(), 'state finite/layout')
        S,Hs,M,Hl = map(float,y[:4])
        require(S>0 and 0<M<capacity, 'competing inventory/capacity boundary')
        Ts = TF+Hs/(2100.0*S)
        Tl,W,I = inverse(M,Hl,cd)
        if side == 'warm':
            require(Hl >= LF*M and I >= 0.0, 'incoming warm one-sided endpoint')
        elif side == 'plateau':
            require(0.0 <= Hl <= LF*M and Tl == TF, 'plateau side')
        else:
            require(side == 'cold' and Hl <= 0.0 and W == 0.0, 'outgoing cold start/side')
        soil = phase.daylight.soil_temperature(y[4:14],F.soil_heat_capacity_j_m2_k,F.soil_water_kg_m2)
        require(1.0 < S/F.cover <= 11.0 and 265.0 <= Ts < TF,
                'competing snow support/phase boundary')
        require(265.0 <= Tl <= 320.0 and W>=0 and I>=0,
                'competing litter lower/thermal boundary')
        require(np.isfinite(soil).all() and np.all(soil>TF) and np.all(soil<=320),
                'competing soil phase/domain boundary')
        slw,llw = basis.fluxes(S/F.cover,F.cover,Ts,Tl,F.lw_down_w_m2)
        vs = snow_transfer*(F.humidity_kg_kg-phase.daylight.qsat_ice(Ts,F.pressure_pa))
        if zero_frost_required:
            require(vs <= 0.0 and y[14] == 0.0, 'actual trajectory zero-frost age support')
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
        conversion=qi if side == 'warm' else (P/LF-ql if side == 'plateau' else -ql)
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


class CompositeThermal:
    """Pinned may_low_reference.py::CompositeThermal behavior, retained locally
    so this producer has no import-time execution of a historical driver."""
    def __init__(self, high, low, sigma): self.high, self.low, self.sigma = high, low, sigma
    def choose(self, mass):
        if 1.0 < mass < 4.0: return self.low
        if 4.0 <= mass <= 11.0: return self.high
        raise ReferenceFailure('composite thermal support')
    def material_integral(self, temp, mass): return self.choose(mass).material_integral(temp,mass)
    def sky_integral(self, lw, mass): return self.choose(mass).sky_integral(lw,mass)
    def fluxes(self,mass,cover,snow,litter,lw):
        require(0.0 < cover <= .1 and 1.0 < mass <= 11.0 and 265.0 <= snow < TF and 265.0 <= litter <= 320.0,
                'composite thermal domain')
        sky=self.sky_integral(lw,mass); s=self.material_integral(snow,mass); l=self.material_integral(litter,mass)
        a,b,c,e=sky; as_,bs,cs,_=s; al,bl,cl,el=l
        return float(cover*(a-as_+cl-cs)),float(.96*(lw-self.sigma*litter**4)+cover*(b-.96*e-bl+.96*el-cl+cs))


def endpoint_material(y,cd):
    T,W,I=inverse(float(y[2]),float(y[3]),cd)
    delta=T-TF
    reconstructed=cd*delta+I*CI*delta+W*(LF+CW*delta)
    require(abs(reconstructed-y[3])<=1e-6, 'endpoint constituent caloric identity')
    require(abs(W+I-y[2])<=1e-9, 'endpoint phase mass identity')
    return T,W,I


def reconstruct(a,b,cd,validate=True):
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
    if validate:
        require(all(math.isfinite(float(v)) and abs(v)<=1e-9 for v in mass.values()), 'owner mass closure')
        require(all(math.isfinite(float(v)) and abs(v)<=1e-6 for v in energy.values()), 'owner energy closure')
    require(np.all(d[14:20]>=0) and np.all(d[41:43]>=0), 'gross phase/mass custody')
    return {'mass_kg_m2':{k:float(v) for k,v in mass.items()},
            'energy_j_m2':{k:float(v) for k,v in energy.items()}}


def encode(y):
    q=y.copy()
    q[1]=LF*y[2]-y[3]
    q[3]=y[1]
    return q


def decode(q):
    y=q.copy()
    y[1]=q[3]
    y[3]=LF*q[2]-q[1]
    return y


def jsonable(value):
    if isinstance(value,float) and not math.isfinite(value):
        return {"nonfinite":repr(value)}
    if isinstance(value,np.ndarray):
        return jsonable(value.tolist())
    if isinstance(value,dict):
        return {k:jsonable(v) for k,v in value.items()}
    if isinstance(value,(tuple,list)):
        return [jsonable(v) for v in value]
    if isinstance(value,np.generic):
        return jsonable(value.item())
    return value


def integrate_arm(rhs,y0,cd,settings,endpoint_path,initial_age,progress):
    # Each arm owns its own retained reference module. Only its documented
    # DOP853 tolerances and explicit endpoint-side callback are configured.
    require(digest(endpoint_path)==SOURCE_SHA['fixtures/dependencies/native_b_phase_oracle.py'],
            'endpoint method source custody')
    module_name='phase55_endpoint_'+str(settings['max_step_s']).replace('.','_')
    spec=importlib.util.spec_from_file_location(module_name,endpoint_path)
    require(spec is not None and spec.loader is not None,'endpoint loader')
    endpoint=importlib.util.module_from_spec(spec)
    sys.modules[module_name]=endpoint
    spec.loader.exec_module(endpoint)
    atol=np.full(SIZE,settings['energy_atol'])
    atol[MASS]=settings['mass_atol']
    require(atol.shape==(SIZE,), 'atol shape')
    endpoint.RTOL=settings['rtol']
    endpoint.ATOL=atol.copy()
    require(endpoint.MAX_RETRIES==64 and endpoint.MAX_ITERATIONS==64
            and endpoint.ENDPOINT_DT==1e-7 and endpoint.DT_TOL==1e-10,
            'retained endpoint controls')
    class Schema:
        names=list(NAMES)
        names[1]='litter_latent_margin_j_m2'
        names[3]='snow_H'
        tolerances=np.full(SIZE,1e-6)
        tolerances[MASS]=1e-9
        def validate(self,q):
            require(q.shape==(SIZE,) and np.isfinite(q).all(),
                    'endpoint transformed schema')
            require(q[14] == 0.0, 'candidate zero frost')
    schema=Schema()
    calls=0
    def upper_encode(y):
        q=y.copy(); q[1]=LF*y[2]-y[3]; q[3]=y[1]; return q
    def upper_decode(q):
        y=q.copy(); y[1]=q[3]; y[3]=LF*q[2]-q[1]; return y
    def lower_encode(y):
        q=y.copy(); q[1]=-y[3]; q[3]=y[1]; return q
    def lower_decode(q):
        y=q.copy(); y[1]=q[3]; y[3]=-q[1]; return y
    def warm(t,q,allow_endpoint):
        nonlocal calls
        schema.validate(q)
        if q[1]>0 or (q[1]==0 and not allow_endpoint):
            raise endpoint.ColdBoundaryTrial()
        dy=rhs(t,upper_decode(q),'warm',float(q[1]))
        dq=upper_encode(dy)
        require(math.isfinite(float(dq[1])) and dq[1]>0,
                'nonmonotone incoming phase bracket')
        calls+=1
        return dq
    def incoming(t,q):
        return warm(t,q,False)
    def incoming_endpoint(t,q):
        return warm(t,q,True)
    original_corrector=endpoint.endpoint_corrector
    def sided_corrector(_incoming,*args,**kwargs):
        return original_corrector(incoming_endpoint,*args,**kwargs)
    endpoint.endpoint_corrector=sided_corrector
    def closure(q):
        audit=reconstruct(y0,upper_decode(q),cd,validate=False)
        masses=list(audit['mass_kg_m2'].values())
        energies=list(audit['energy_j_m2'].values())
        return np.asarray(masses+energies),np.r_[np.full(len(masses),1e-9),np.full(len(energies),1e-6)]
    q0=upper_encode(y0)
    require(q0[1]<0,'initial warm branch')
    initial_rate=incoming(0.,q0)
    record=endpoint.find_endpoint(incoming,0.,q0,1800.,settings['max_step_s'],closure,schema)
    progress['upper_endpoint_record']=jsonable(asdict(record))
    qe=record.second.y.copy()
    event=float(record.second.t)
    require(qe[1]==0.,'coupled exact event constraint')
    require(qe[41]==0. and qe[42]==0.,'incoming gross phase contamination')
    ye=upper_decode(qe)
    require(0<event<1800.0, 'upper event outside original clock')
    require(abs(ye[3]-LF*ye[2])<=1e-6, 'caloric root residual')
    # The plateau is not advanced to an arbitrary tail.  It has its own
    # directed lower localizer, q1=-Hl, q3=Hs, and ends at Hl=0 from above.
    def plateau(t,q,allow_endpoint):
        schema.validate(q)
        if q[1]>0 or (q[1]==0 and not allow_endpoint):
            raise endpoint.ColdBoundaryTrial()
        dy=rhs(t,lower_decode(q),'plateau',float(q[1]))
        dq=lower_encode(dy)
        require(math.isfinite(float(dq[1])) and dq[1]>0,'nonmonotone lower phase bracket')
        return dq
    qp0=lower_encode(ye)
    require(qp0[1] < 0.0,'explicit incoming plateau endpoint')
    def plateau_endpoint(t,q): return plateau(t,q,True)
    endpoint.endpoint_corrector=lambda _incoming,*args,**kwargs: original_corrector(plateau_endpoint,*args,**kwargs)
    def lower_closure(q):
        audit=reconstruct(ye,lower_decode(q),cd,validate=False)
        masses=list(audit['mass_kg_m2'].values()); energies=list(audit['energy_j_m2'].values())
        return np.asarray(masses+energies),np.r_[np.full(len(masses),1e-9),np.full(len(energies),1e-6)]
    lower_record=endpoint.find_endpoint(lambda t,q: plateau(t,q,False),event,qp0,1800.0,
                                        settings['max_step_s'],
                                        lower_closure,schema)
    progress['lower_endpoint_record']=jsonable(asdict(lower_record))
    ql=lower_record.second.y.copy(); lower_event=float(lower_record.second.t)
    require(ql[1] == 0.0 and lower_event < 1800.0,'lower caloric endpoint')
    require(lower_event < 1800.0,'lower event must precede exact clock endpoint')
    yl=lower_decode(ql)
    def cold(t,q):
        schema.validate(q); require(math.isfinite(t) and lower_event <= t <= 1800.0,'cold RHS clock support')
        require(q[1]>=0.0,'cold must approach lower event from below')
        return lower_encode(rhs(t,lower_decode(q),'cold',float(q[1])))
    require(cold(lower_event,ql)[1] > 0.0,'outgoing cold P must be negative')
    options=dict(method='DOP853',max_step=settings['max_step_s'],
                 rtol=settings['rtol'],atol=atol,dense_output=True)
    second=solve_ivp(cold,(lower_event,1800.0),ql,**options)
    require(second.success and second.status==0,'cold continuation')
    end=lower_decode(np.asarray(second.y[:,-1],float).copy())
    progress['cold_endpoint_state']=end.tolist()
    require(ye[14]==yl[14]==end[14]==0.0, 'endpoint zero frost')
    require(second.t[-1]==1800.0 and np.all(np.diff(second.t)>0.0), 'cold must land exactly at requested elapsed endpoint')
    require(end[41]-yl[41]==0.0 and end[42]-yl[42]==0.0, 'cold pure-ice gross phase custody')
    audits={'warm':reconstruct(y0,ye,cd),'plateau':reconstruct(ye,yl,cd),'cold':reconstruct(yl,end,cd),
            'whole':reconstruct(y0,end,cd)}
    def interval(name,start_time,end_time,start,end_state):
        residual=audits[name]['energy_j_m2']['litter']
        hphys=float(end_state[3]-residual)
        return {'start_s':start_time,'end_s':end_time,'start_43':start.tolist(),'end_43':end_state.tolist(),
                'delta_43':(end_state-start).tolist(),'H_caloric_j_m2':float(end_state[3]),
                'H_physical_reconstructed_j_m2':hphys,'H_caloric_minus_physical_j_m2':float(residual),
                'closure':audits[name]}
    intervals={'warm':interval('warm',0.0,event,y0,ye),
               'plateau':interval('plateau',event,lower_event,ye,yl),
               'cold':interval('cold',lower_event,1800.0,yl,end)}
    whole_residual=audits['whole']['energy_j_m2']['litter']
    return {'initial_owner_43':y0.tolist(),'upper_event_s':event,'lower_event_s':lower_event,'cold_end_s':1800.0,'requested_elapsed_s':1800.0,'achieved_elapsed_s':float(second.t[-1]),
            'upper_event_state':ye.tolist(),'lower_event_state':yl.tolist(),'cold_endpoint_state':end.tolist(),
            'intervals':intervals,'zero_shortwave_w_m2':{'direct_vis':0.0,'diffuse_vis':0.0,'direct_nir':0.0,'diffuse_nir':0.0},
            'caloric_physical_discrepancy_j_m2':{'whole_H_caloric':float(end[3]),'whole_H_physical_reconstructed':float(end[3]-whole_residual),'whole_H_caloric_minus_physical':float(whole_residual)},
            'audits':audits,'nfev':calls+second.nfev,
            'age_days':{'upper':initial_age+event/86400.0,'lower':initial_age+lower_event/86400.0,'cold':initial_age+1800.0/86400.0},
            'upper_endpoint_record_transformed':jsonable(asdict(record)),
            'lower_endpoint_record_transformed':jsonable(asdict(lower_record)),
            'initial_gdot_j_m2_s':-float(initial_rate[1])}


def compare(a,b):
    for key in ('upper_event_s','lower_event_s','cold_end_s'):
        require(abs(a[key]-b[key])<=1e-6,'event refinement '+key)
    tolerance=np.full(SIZE,1e-6)
    tolerance[MASS]=1e-9
    result={}
    for key in ('upper_event_state','lower_event_state','cold_endpoint_state'):
        x,z=np.asarray(a[key]),np.asarray(b[key])
        require(x.shape==z.shape==(SIZE,), 'comparison shape')
        delta=np.abs(x-z)
        require(np.isfinite(delta).all() and np.all(delta<=tolerance), 'state/operand refinement '+key)
        result[key]={name:float(v) for name,v in zip(NAMES,delta,strict=True)}
    for key in ('upper','lower','cold'):
        require(abs(a['age_days'][key]-b['age_days'][key])<=1e-9, 'age refinement '+key)
    for key in ('requested_elapsed_s','achieved_elapsed_s'):
        require(abs(a[key]-b[key])<=1e-6 and a[key]==1800.0, 'elapsed refinement '+key)
    require(a['zero_shortwave_w_m2']==b['zero_shortwave_w_m2'], 'zero shortwave refinement')
    for name in ('warm','plateau','cold'):
        for field in ('delta_43','start_43','end_43'):
            x,z=np.asarray(a['intervals'][name][field]),np.asarray(b['intervals'][name][field])
            require(x.shape==z.shape==(SIZE,) and np.all(np.abs(x-z)<=tolerance), 'interval vector refinement '+name+'/'+field)
        for field in ('H_caloric_j_m2','H_physical_reconstructed_j_m2','H_caloric_minus_physical_j_m2'):
            require(abs(a['intervals'][name][field]-b['intervals'][name][field])<=1e-6, 'interval discrepancy refinement '+name+'/'+field)
        for group in ('mass_kg_m2','energy_j_m2'):
            for key,value in a['intervals'][name]['closure'][group].items():
                limit=1e-9 if group=='mass_kg_m2' else 1e-6
                require(abs(value-b['intervals'][name]['closure'][group][key])<=limit, 'interval closure refinement '+name+'/'+key)
    for key,value in a['caloric_physical_discrepancy_j_m2'].items():
        require(abs(value-b['caloric_physical_discrepancy_j_m2'][key])<=1e-6, 'whole discrepancy refinement '+key)
    result['upper_event_delta_s']=abs(a['upper_event_s']-b['upper_event_s'])
    result['lower_event_delta_s']=abs(a['lower_event_s']-b['lower_event_s'])
    return result


def cold_stage_vectors(phase, basis, F, depth, capacity, y0, manifest):
    """Additional --execute products: two independent one-stage cold RHS vectors.
    No solve_ivp, endpoint localizer, or trajectory is entered on this path.
    """
    out=[]
    for vector in manifest['cold_stage_vectors']:
        state=y0.copy(); state[3]=vector['litter_H_j_m2']
        forcing=replace(F, air_k=vector['air_k'], humidity_kg_kg=vector['humidity_kg_kg'])
        dy=rhs_factory(phase,forcing,basis,depth,capacity,zero_frost_required=False)(0.0,state,'cold',-state[3])
        ice_in,ice_out=float(dy[18]),float(dy[19])
        support=manifest['stage_only_contract']['dimensional_support_s']
        delta=dy*support
        require(np.isfinite(delta).all(), 'finite dimensional 0.001s support')
        out.append({'id':vector['id'],'state':state.tolist(),'rhs_43':dy.tolist(),
                    'support_delta_43':delta.tolist(),'ice_vapor_in_kg_m2_s':ice_in,
                    'ice_vapor_out_kg_m2_s':ice_out,
                    'gross_melt_kg_m2_s':float(dy[41]),'gross_freeze_kg_m2_s':float(dy[42])})
    return out


def validate_arm_schema(arm, schema):
    required=schema['required']
    require(all(key in arm for key in required), 'arm schema required keys')
    for key,count in schema['array_cardinality'].items():
        if key.startswith('intervals.*.'):
            field=key.split('.')[-1]
            require(all(len(arm['intervals'][name][field])==count for name in schema['intervals']), 'interval array cardinality '+field)
        else:
            require(len(arm[key])==count, 'array cardinality '+key)
    require(tuple(arm['intervals'])==tuple(schema['intervals']), 'interval schema names')
    require(all(isinstance(arm['caloric_physical_discrepancy_j_m2'][key],float) for key in ('whole_H_caloric','whole_H_physical_reconstructed','whole_H_caloric_minus_physical')), 'numeric whole discrepancy')
    for name in schema['intervals']:
        require(all(isinstance(arm['intervals'][name][key],float) for key in ('H_caloric_j_m2','H_physical_reconstructed_j_m2','H_caloric_minus_physical_j_m2')), 'numeric interval discrepancy')


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--root',type=Path,required=True)
    parser.add_argument('--raw-results',type=Path,default=Path('raw-reference-results.json'))
    parser.add_argument('--control-sha256',help='reviewed launcher-supplied SHA-256 for control_manifest.json; required only by --execute')
    mode=parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--prepare',action='store_true')
    mode.add_argument('--execute',action='store_true')
    args=parser.parse_args()
    if args.prepare:
        phase,F,thermal,depth,capacity,y0,manifest=prepare(args.root)
        print(json.dumps({'status':'PREPARED_ONLY_NO_RHS_OR_TRAJECTORY',
                          'manifest':manifest},indent=2,allow_nan=False))
        return
    require(args.control_sha256 is not None and re.fullmatch(r'[0-9a-f]{64}',args.control_sha256) is not None, 'execute requires launcher control SHA-256')
    def write_new(path,value):
        with path.open('x') as stream:
            json.dump(jsonable(value),stream,indent=2,allow_nan=False)
            stream.write('\n'); stream.flush(); os.fsync(stream.fileno())
    auxiliary=lambda suffix: Path(str(args.raw_results)+suffix)
    for suffix in ('','.before.json','.custody.json','.failure.json','.arm-0.json','.arm-1.json'):
        require(not auxiliary(suffix).exists(), 'create-only result path')
    try:
        phase,F,thermal,depth,capacity,y0,manifest=prepare(args.root)
        control_path=Path(__file__).with_name('control_manifest.json')
        require(digest(control_path)==args.control_sha256, 'launcher-pinned execution control manifest')
        control=json.loads(control_path.read_text())['tracked']
        v5=Path('/home/roger/openWEPP-release-domain-20261223/docs/work-packages/20261223-native-release-domain-qualification-001/artifacts/reference-lower-phase-v5')
        resolved_control={str(Path(__file__).with_name(k)):v for k,v in control.items() if not k.startswith('v5/')}
        resolved_control.update({str(v5/k.split('/',1)[1]):v for k,v in control.items() if k.startswith('v5/')})
        require(all(digest(path)==value for path,value in resolved_control.items()), 'frozen control artifact custody')
        hash_list=Path(__file__).with_name('hashes.sha256')
        listed={line.split(maxsplit=1)[1].strip():line.split(maxsplit=1)[0] for line in hash_list.read_text().splitlines() if line.strip()}
        expected=dict(resolved_control); expected[str(control_path)]=args.control_sha256
        require(listed==expected, 'closed hash list/control manifest agreement')
    except Exception as exc:
        observed={'control_manifest':str(Path(__file__).with_name('control_manifest.json')),
                  'observed':{str(p):digest(p) for p in (Path(__file__),Path(__file__).with_name('protocol.md')) if p.exists()},
                  'internal_preflight_receipt':'partial only; external launcher owns complete early import/preflight receipt'}
        write_new(auxiliary('.failure.json'),{'status':'PREFLIGHT_NON_SUCCESS','error':str(exc),'observed_custody':observed})
        write_new(auxiliary('.custody.json'),{'before':observed,'after':None,'unchanged':'NOT_ASSERTED_PARTIAL_PREFLIGHT_OBSERVATION'})
        raise
    tracked=dict(manifest['source_files'])
    for path in (Path(__file__),*(Path(__file__).with_name(n) for n in ('protocol.md','frozen_actual_input.json','custody.json'))):
        tracked[str(path)]=digest(path)
    tracked.update({manifest['input']['path']:INPUT_SHA,
                    manifest['immutable_owner_extract']['path']:manifest['immutable_owner_extract']['sha256'],
                    manifest['thermal']['path']:THERMAL_SHA,
                    manifest['low_support']['thermal_low_path']:LOW_THERMAL_SHA,
                    manifest['low_support']['may_low_reference']:MAY_LOW_SHA})
    tracked.update({v['path']:v['sha256'] for v in manifest['diagnostic_transitive_custody'].values()})
    tracked[str(control_path)]=args.control_sha256
    tracked[str(Path(__file__).with_name('hashes.sha256'))]=digest(Path(__file__).with_name('hashes.sha256'))
    tracked.update(resolved_control)
    require(all(digest(path)==sha for path,sha in tracked.items()), 'before execution custody')
    write_new(auxiliary('.before.json'),tracked)
    arms=[]; progress={}; stages=[]
    try:
        low_path=Path(manifest['low_support']['thermal_low_path'])
        high_basis=phase.daylight.RawThermalBasis.load(thermal)
        # Retained may_low_reference.py loader: verify the separately pinned
        # V2 identity using the same strict loader, then restore V1 identity.
        old_expected=phase.daylight.EXPECTED_THERMAL
        phase.daylight.EXPECTED_THERMAL=LOW_THERMAL_SHA
        try:
            low_basis=phase.daylight.RawThermalBasis.load(low_path)
        finally:
            phase.daylight.EXPECTED_THERMAL=old_expected
        basis=CompositeThermal(high_basis,low_basis,phase.daylight.SIGMA)
        rhs=rhs_factory(phase,F,basis,depth,capacity)
        endpoint_path=Path(phase.endpoint.__file__)
        output_schema=json.loads(Path(__file__).with_name('output_schema.json').read_text())
        for index,settings in enumerate(manifest['arms']):
            progress={'arm_index':index,'settings':settings}
            arm=integrate_arm(rhs,y0.copy(),F.litter_heat_capacity_j_m2_k,settings,endpoint_path,
                              manifest['candidate']['snow_age_days'],progress)
            validate_arm_schema(arm,output_schema)
            arms.append(arm)
            write_new(auxiliary(f'.arm-{index}.json'),{'manifest':manifest,'arm':arm})
        stages=cold_stage_vectors(phase,basis,F,depth,capacity,y0,manifest)
        raw={'status':'RAW_BEFORE_CROSS_ARM_AND_STAGE_VALIDATION','manifest':manifest,'arms':arms,'raw_stage_vectors':stages}
        require(len(raw['arms'])==2 and all(validate_arm_schema(arm,output_schema) is None for arm in raw['arms']), 'raw schema validation')
        write_new(args.raw_results,raw)
        for expected,stage in zip(manifest['cold_stage_vectors'],stages,strict=True):
            if expected['expected_ice_vapor']=='out':
                require(stage['ice_vapor_out_kg_m2_s']>0.0 and stage['ice_vapor_in_kg_m2_s']==0.0,'dry strict ice out')
            else:
                require(stage['ice_vapor_in_kg_m2_s']>0.0 and stage['ice_vapor_out_kg_m2_s']==0.0,'humid strict ice in')
            require(stage['gross_melt_kg_m2_s']==stage['gross_freeze_kg_m2_s']==0.0,'cold stage no gross phase')
        refinement=compare(*arms)
    except Exception as exc:
        write_new(auxiliary('.failure.json'),{'status':'REFERENCE_NON_SUCCESS','error':str(exc),
                  'completed_arms':arms,'partial_arm':progress,'last_evaluated_trial':LAST_EVALUATION,
                  'completed_stages':stages,'manifest':manifest})
        raise
    finally:
        after={path:digest(path) for path in tracked}
        write_new(auxiliary('.custody.json'),{'before':tracked,'after':after,'unchanged':tracked==after})
        require(tracked==after,'after execution custody')
    print(json.dumps({'status':'COMPONENT_REFERENCE_AND_COLD_STAGE_CHECKS_PASS_NOT_PRODUCTION_QUALIFICATION',
                      'manifest':manifest,'arms':arms,'raw_stage_vectors':stages,'refinement':refinement,
                      'raw_results':str(args.raw_results)},indent=2,allow_nan=False))


if __name__=='__main__':
    try:
        main()
    except ReferenceFailure as exc:
        print(json.dumps({'status':'COMPONENT_NON_SUCCESS','reason':str(exc)}),file=sys.stderr)
        raise SystemExit(1)
