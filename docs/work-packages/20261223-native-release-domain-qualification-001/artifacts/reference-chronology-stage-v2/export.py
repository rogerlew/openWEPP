from pathlib import Path
import dataclasses, hashlib, importlib.util, json, sys, datetime
ROOT=Path('/home/roger/openWEPP-release-domain-20261223')
SOURCE=ROOT/'docs/work-packages/20261223-native-release-domain-qualification-001/artifacts/reference-phase-v6/phase_reference.py'
SHA='c7b8d0e55cfd8c09277b4f517306ae8e9492516af49cbf5132dac5c4051922fb'
def require(condition, message):
    if not condition: raise RuntimeError(message)
require(hashlib.sha256(SOURCE.read_bytes()).hexdigest()==SHA,'frozen reference source')
spec=importlib.util.spec_from_file_location('frozen_phase_reference_v6',SOURCE)
module=importlib.util.module_from_spec(spec);sys.modules[spec.name]=module;spec.loader.exec_module(module)
phase,forcing,thermal,depth,capacity,y,manifest=module.prepare(ROOT)
changed=dataclasses.replace(forcing,air_k=272.,humidity_kg_kg=.0042,lw_down_w_m2=400.)
basis=phase.daylight.RawThermalBasis.load(thermal)
rhs=module.rhs_factory(phase,changed,basis,depth,capacity)
result={'role':'INDEPENDENT_STAGE_REPRODUCTION_NOT_EVENT_CHRONOLOGY_OR_TRAJECTORY','utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'producer_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),'reference_sha256':SHA,'manifest':manifest,'forcing_override':{'air_k':272.,'humidity_kg_kg':.0042,'lw_down_w_m2':400.},'vectors':{}}
for name,hs,gap,expected_snow,expected_gdot in [('SNOW_FIRST',-.01,100.,.6431422627557525,-47.49499496192228),('LITTER_FIRST',-10.,.01,.6966746995272818,-46.3665802126253)]:
    state=y.copy();state[1]=hs;state[3]=module.LF*state[2]+gap
    rates=rhs(0.,state,'warm',-gap)
    result['vectors'][name]={'state':state.tolist(),'litter_gap_j_m2':gap,'rates_per_second':rates.tolist(),'snow_power_w_m2':float(rates[1]),'litter_gdot_w_m2':float(rates[3]-module.LF*rates[2]),'frozen_expected_snow':expected_snow,'frozen_expected_gdot':expected_gdot}
with (Path(__file__).parent/'raw-unvalidated.json').open('x') as raw: json.dump(result,raw,indent=2);raw.write('\n')
for name,v in result['vectors'].items():
    require(v['snow_power_w_m2']>0 and v['litter_gdot_w_m2']<0,name+' stage signs')
    require(abs(v['snow_power_w_m2']-v['frozen_expected_snow'])<=1e-6,name+' predeclared snow rate')
    require(abs(v['litter_gdot_w_m2']-v['frozen_expected_gdot'])<=1e-6,name+' predeclared litter rate')
require(.0042<phase.qsat_water(272.,changed.pressure_pa),'sub-saturated air')
require(hashlib.sha256(SOURCE.read_bytes()).hexdigest()==SHA,'reference stable')
result['status']='PASS_STAGE_REPRODUCTION_ONLY'
print(json.dumps(result,indent=2))
