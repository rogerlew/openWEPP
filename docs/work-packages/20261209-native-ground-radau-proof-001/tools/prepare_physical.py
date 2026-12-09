"""Independent existing-physics inputs and numerical values, not a new solver."""
import hashlib
import importlib.util
import json
import copy
import math
import subprocess
import sys
from pathlib import Path

P=Path(__file__).resolve().parents[1]
ROOT=P.parents[2]
PRIOR=P.parent/'20261209-native-ground-joint-method-feasibility-001'

def require(ok,message):
    if not ok: raise ValueError(message)

def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()

def bind():
    names=[PRIOR/'tools/check_candidate.py',PRIOR/'tools/compare_reference.py',PRIOR/'tools/run_candidate.py',PRIOR/'inputs/candidate-protocol.json',P.parent/'20261208-native-coupled-consumer-admission-001/artifacts/independent_ground_reconstruction.py']
    identities={}
    for path in names:
        rel=str(path.relative_to(ROOT)); original=subprocess.check_output(['git','show','b73ee41d5:'+rel],cwd=ROOT)
        require(hashlib.sha256(original).hexdigest()==sha(path),'changed independent reference '+rel)
        identities[rel]=sha(path)
    return identities

IDENTITIES=bind()
sys.path.insert(0,str(PRIOR/'tools'))
import check_candidate as C
G=C.G
PROTOCOL=json.loads((PRIOR/'inputs/candidate-protocol.json').read_text())
PARAMS=G._parameters_from_protocol(PROTOCOL)

def expected(z,forcing,geometry=None):
    protocol=PROTOCOL if geometry is None else {**PROTOCOL,'geometry':geometry}
    params=PARAMS if geometry is None else G._parameters_from_protocol(protocol)
    litter=G.litter_inverse(z[0],z[1],params.litter_dry_capacity_j_m2_k,params.litter_capacity_kg_m2)
    soil=[G.soil_phase_from_mass_temperature(m,t,p) for m,t,p in zip(protocol['geometry']['soil_total_water_kg_m2'],z[2:],params.soil,strict=True)]
    f,receipts=C.rates((litter,soil),forcing,PROTOCOL['boundary'],params)
    return {'y':[z[0],z[1],*[x.enthalpy_j_m2 for x in soil]],'f':f,'receipts':receipts,
            'litter':vars(litter),'soil':[vars(x) for x in soil]}

def prepare():
    samples=[]
    for regime in ('warm','frozen'):
        for i in range(16):
            m=.6+.01*i
            t=280.+.05*i if regime=='warm' else 266.+.05*i
            soil=[t+1.,t+2.,t+3.]
            h=PARAMS.litter_dry_capacity_j_m2_k*(t-G.TF_K)+m*(G.h_liquid(t) if regime=='warm' else G.h_ice(t))
            forcing=dict(PROTOCOL['cases'][1 if regime=='warm' else 2]['daily_forcing_intervals'][i%24])
            z=[m,h,*soil]
            samples.append({'case_id':f'{regime}_{i:02}','regime':regime,'role':'smooth_timing_pool','z':z,'forcing':forcing,'expected':expected(z,forcing)})
    special=[('dry',[0.,PARAMS.litter_dry_capacity_j_m2_k*(280.-G.TF_K),280.,281.,282.]),
             ('dry_frozen',[0.,PARAMS.litter_dry_capacity_j_m2_k*(266.-G.TF_K),267.,268.,269.]),
             ('mixed',[.8,.4*.8*G.LF_J_KG,268.,270.,272.]),
             ('litter_lower_kink',[.8,0.,268.,270.,272.]),
             ('litter_upper_kink',[.8,.8*G.LF_J_KG,274.,275.,276.]),
             ('soil_freezing_kink',[.8,100000.,G.TF_K,G.TF_K,G.TF_K])]
    for name,z in special:
        forcing=dict(PROTOCOL['cases'][1]['daily_forcing_intervals'][12])
        samples.append({'case_id':name,'regime':'boundary','role':'correctness_only','z':z,'forcing':forcing,'expected':expected(z,forcing)})
    for name,saturation in [('soil_dry_mass',0.),('soil_dry_k_threshold',1e-7),('soil_warm_kersten_kink',.1)]:
        geometry=copy.deepcopy(PROTOCOL['geometry'])
        geometry['soil_total_water_kg_m2']=[1000*dz*geometry['soil_porosity']*saturation for dz in geometry['soil_layer_depths_m']]
        z=[.6,238045.98000000013,281.,282.,283.]
        forcing=dict(PROTOCOL['cases'][1]['daily_forcing_intervals'][0])
        samples.append({'case_id':name,'regime':'boundary','role':'correctness_only','z':z,
                        'geometry':geometry,'forcing':forcing,'expected':expected(z,forcing,geometry)})
    geometry=copy.deepcopy(PROTOCOL['geometry'])
    t=270.
    x=G.LF_J_KG*(G.TF_K-t)/(G.GRAVITY_M_S2*t*geometry['soil_saturated_suction_m'])
    masses=[]
    for dz in geometry['soil_layer_depths_m']:
        logcap=math.log(1000*dz*geometry['soil_porosity'])-math.log(x)/geometry['soil_clapp_hornberger_b']
        m=math.exp(logcap)
        while math.log(m)>logcap:m=math.nextafter(m,0.)
        require(math.log(m)==logcap,'cap onset log equality not representable')
        masses.append(m)
    geometry['soil_total_water_kg_m2']=masses
    z=[.8,100000.,t,t,t]
    forcing=dict(PROTOCOL['cases'][1]['daily_forcing_intervals'][0])
    samples.append({'case_id':'soil_cap_onset','regime':'boundary','role':'correctness_only','z':z,
                    'geometry':geometry,'forcing':forcing,'expected':expected(z,forcing,geometry)})
    for name,lower in [('vapor_lower_deadband',True),('vapor_upper_deadband',False)]:
        z=[.6,238045.98000000013,281.,282.,283.]
        forcing=dict(PROTOCOL['cases'][1]['daily_forcing_intervals'][0])
        qsat=G.saturation_specific_humidity(280.,PROTOCOL['boundary']['pressure_pa'],'liquid')
        availability=.5*(1-math.cos(math.pi*.6/PARAMS.litter_capacity_kg_m2))
        forcing['specific_humidity_kg_kg']=qsat*availability if lower else qsat
        samples.append({'case_id':name,'regime':'boundary','role':'correctness_only','z':z,
                        'forcing':forcing,'expected':expected(z,forcing)})
    return {'schema_version':1,'data_role':'DIAGNOSTIC_ONLY; ASSUMED_FOR_EXECUTION','reference_identities':IDENTITIES,
            'geometry':PROTOCOL['geometry'],'boundary':PROTOCOL['boundary'],
            'samples':samples,'derivative_comparison':{'coordinate_scales':[1.,100000.,10.,10.,10.],'step_in_scaled_coordinate':1e-5,'normalized_absolute':1e-7,'normalized_relative':2e-5,'note':'central inside smooth branch only; boundary branch policy tests separate'},
            'value_comparison':{'absolute':1e-8,'relative':2e-11}}

if __name__=='__main__':
    data=prepare()
    (P/'inputs/physical.json').write_text(json.dumps(data,indent=2)+'\n')
    timing={'geometry':data['geometry'],'boundary':data['boundary'],
            'samples':[{key:sample[key] for key in ('case_id','regime','role','z','forcing')} for sample in data['samples'] if sample['role']=='smooth_timing_pool']}
    (P/'inputs/timing.json').write_text(json.dumps(timing,indent=2)+'\n')
