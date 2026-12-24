"""Frozen SC-NATIVEGROUND-001 v56 stage probes; no trajectory integration."""
from pathlib import Path
import dataclasses
import hashlib
import importlib.util
import json
import sys

def require(condition,label):
    if not condition:
        raise RuntimeError(label)

ROOT=Path('/home/roger/openWEPP-release-domain-20261223')
SOURCE=ROOT/'docs/work-packages/20261223-native-release-domain-qualification-001/artifacts/reference-phase-v6/phase_reference.py'
SHA='c7b8d0e55cfd8c09277b4f517306ae8e9492516af49cbf5132dac5c4051922fb'
require(hashlib.sha256(SOURCE.read_bytes()).hexdigest()==SHA, 'v6 source custody')
AUTHORITY=ROOT/'docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md'
AUTHORITY_SHA='25623ea39f38868ea9f1290435e068a65e379a7cdd186f5299ae0f2e69fe6adb'
require(hashlib.sha256(AUTHORITY.read_bytes()).hexdigest()==AUTHORITY_SHA, 'adopted v56 authority custody')
spec=importlib.util.spec_from_file_location('phase56_frozen_reference',SOURCE)
module=importlib.util.module_from_spec(spec)
sys.modules[spec.name]=module
spec.loader.exec_module(module)
phase,forcing,thermal,depth,capacity,y,manifest=module.prepare(ROOT)
y[3]=333600.0*0.9
basis=phase.daylight.RawThermalBasis.load(thermal)
result={'role':'FROZEN_INTERNAL_STAGE_PROBES_NOT_TRAJECTORIES','source_sha256':SHA,
        'authority':{'path':str(AUTHORITY),'sha256':AUTHORITY_SHA},
        'producer_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        'reference_manifest':manifest,'initial_state':y.tolist(),'names':module.NAMES,
        'comparison':{'dimensional_support_s':.001,'mass_kg_m2':1e-9,'energy_j_m2':1e-6},'vectors':{}}
for name,air,humidity in [('D',269.0,0.0),('C',290.0,.01)]:
    changed=dataclasses.replace(forcing,air_k=air,humidity_kg_kg=humidity)
    rhs=module.rhs_factory(phase,changed,basis,depth,capacity)
    rates=rhs(0.,y,'plateau',333600.0*.9)
    qsl=phase.qsat_water(273.15,changed.pressure_pa)
    qsi=phase.daylight.qsat_ice(273.15,changed.pressure_pa)
    air_saturation=phase.qsat_water(air,changed.pressure_pa)
    result['vectors'][name]={'air_k':air,'specific_humidity_kg_kg':humidity,
      'rates_per_second':rates.tolist(),'litter_saturation_liquid':qsl,
      'litter_saturation_ice':qsi,'air_saturation_liquid':air_saturation,
      'donor_energy_per_mass':{'in':phase.hv(air),'out':phase.hv(273.15)}}
# Preserve raw operands before validation; this file is never a PASS receipt.
with (Path(__file__).parent/'raw-unvalidated.json').open('x') as raw:
    json.dump(result,raw,indent=2)
    raw.write('\n')
d=result['vectors']['D']['rates_per_second']
c=result['vectors']['C']['rates_per_second']
require(d[19]>0 and d[25]>0 and d[18]==0 and d[24]==0, 'frozen predicate: d[19]>0 and d[25]>0 and d[18]==0 and d[24]==0')
require(c[18]>0 and c[24]>0 and c[19]==0 and c[25]==0, 'frozen predicate: c[18]>0 and c[24]>0 and c[19]==0 and c[25]==0')
require(c[41]>0 and c[42]==0, 'frozen predicate: c[41]>0 and c[42]==0')
require(.01>result['vectors']['C']['litter_saturation_liquid'], "frozen predicate: .01>result['vectors']['C']['litter_saturation_liquid']")
require(.01>result['vectors']['C']['litter_saturation_ice'], "frozen predicate: .01>result['vectors']['C']['litter_saturation_ice']")
require(.01<result['vectors']['C']['air_saturation_liquid'], "frozen predicate: .01<result['vectors']['C']['air_saturation_liquid']")
require(hashlib.sha256(SOURCE.read_bytes()).hexdigest()==SHA, 'v6 source custody')
require(hashlib.sha256(AUTHORITY.read_bytes()).hexdigest()==AUTHORITY_SHA, 'authority stable after extraction')
result['status']='PASS_FROZEN_RAW_STAGE_PREDICATES_ONLY'
print(json.dumps(result,indent=2),flush=True)
print('PASS: frozen stage direction, donor and melt sign predicates',file=sys.stderr)
