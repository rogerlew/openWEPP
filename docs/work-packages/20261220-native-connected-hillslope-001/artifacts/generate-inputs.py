#!/usr/bin/env python3
"""Generate the frozen connected experiment and its single-OFE controls."""
import copy
import hashlib
import json
from pathlib import Path

PKG = Path(__file__).resolve().parents[1]
ROOT = PKG.parents[2]
PRIOR = ROOT / 'docs/work-packages/20261218-native-vegetated-hillslope-001'
selection = json.loads((PKG / 'artifacts/wet-event-selection.json').read_text())
lanes = []
hashes = {}
for index, arm in enumerate(('sufficient', 'limited')):
    lane = json.loads((PRIOR / 'inputs' / arm / 'input.json').read_text())
    geometry = selection['lanes'][index]
    binding = dict(lane['run_binding'], run_id=2026122001, source_id='preston-mn-p4-cli-1990-connected',
        provider_id=f'v4-modeled-weather-{index}', tile_id=f'ofe-{index+1}', area_id=f'ofe-{index+1}',
        area_m2=geometry['area_m2'], epoch_utc='1990-05-09T00:00:00Z')
    lane['vegetated']['provenance']['assumptions'] = [a.replace('1990-05-05', '1990-05-09') for a in lane['vegetated']['provenance']['assumptions']]
    lane['run_binding'] = copy.deepcopy(binding)
    lane['initial']['binding'] = copy.deepcopy(binding)
    seed = lane['initial']['mass_temperature_seed']
    seed['litter_temperature_k'] = selection['rows'][0]['boundary_temperature_k']
    seed['soil_temperature_k'] = [seed['litter_temperature_k']] * 4
    lane['hydraulics']['subsurface']['slope_length_m'] = geometry['slope_length_m']
    assumptions = [selection['evidence_class'], selection['event_assumption'], selection['boundary_basis'],
                   selection['initial_basis'], 'External rain receipt H/T from SC-PRECIPCALORIC-001 ExternalHpCaloricV1; retained producer artifact rain-producer-results.json SHA256 ' + selection['rain_producer_record_sha256'], f'Lane {index} local rain: {geometry["local_rain"]}.']
    def provenance():
        return dict(producer_id='native-connected-prospective-1990', source_uri=selection['source_path'],
                    method='declared_assumption', assumptions=assumptions.copy())
    lane['initial']['provenance'] = provenance()
    lane['hydraulics']['provenance'] = provenance()
    for ordinal, (day, row) in enumerate(zip(lane['days'], selection['rows'])):
        identity = dict(day['identity'], **{k: binding[k] for k in ('source_id','provider_id','tile_id','area_id')},
                        utc_date=row['utc_date'])
        day['identity'] = identity
        day['forcing_source'] = provenance()
        day['wb14']['identity'] = copy.deepcopy(identity)
        day['wb14']['tile_id'] = binding['tile_id']
        day['wb14']['provenance'] = provenance()
        day['canopy_boundary']['provenance'] = provenance()
        day['growth_weather'].update(temperature_max_c=row['tmax_c'], temperature_min_c=row['tmin_c'],
                                     radiation_mj_m2=row['radiation_langleys_per_day'] * .04184)
        day['pmet_atmosphere'].update(dew_point_c=row['dewpoint_c'], wind10m_m_s=row['wind_m_s'])
        for hour, (request, receipt) in enumerate(zip(day['requests'], day['rain_receipts'])):
            mass = row['hourly_rain_mass_kg_m2'][hour] if index == 0 else 0.0
            heat = row['hourly_rain_enthalpy_j_m2'][hour] if index == 0 else 0.0
            request.update(provider_id=binding['provider_id'], area_id=binding['area_id'], provenance=provenance())
            for key in ('boundary_temperature_k','specific_humidity_kg_kg','sw_diffuse_vis_w_m2','sw_diffuse_nir_w_m2','lw_down_w_m2'):
                request['forcing'][key] = row[key]
            request['forcing']['rain_kg_m2_s'] = 0.0
            request['boundary'].update(provider_id=binding['provider_id'], area_id=binding['area_id'],
                                       pressure_pa=row['pressure_pa'], wind_m_s=row['wind_m_s'])
            receipt.update(**{k:binding[k] for k in ('run_id','source_id','provider_id','tile_id','area_id')},
                utc_date=row['utc_date'], receipt_id=f'ofe-{index+1}-day-{ordinal}-hour-{hour}',
                rain_rate_kg_m2_s=mass/3600, mass_kg_m2=mass, enthalpy_j_m2=heat,
                temperature_k=row['hourly_rain_temperature_k'][hour] if mass > 0 else 280.0, provenance=provenance())
    control = 'upstream-control' if index == 0 else 'isolated-lower'
    directory = PKG / 'inputs' / control
    directory.mkdir(parents=True, exist_ok=True)
    (directory / 'input.json').write_text(json.dumps(lane,indent=2,allow_nan=False)+'\n')
    (directory / 'case.run').write_text('schema = "openwepp-hillslope-runfile-v1"\nrun_name = "native-connected-'+control+'"\nunit_system = "metric"\n\n[inputs]\nsupplied_native_ground_v3 = "input.json"\n\n[outputs]\nnative_daily = "native-days"\n')
    lane['binding'] = lane.pop('run_binding')
    del lane['schema'], lane['version']
    lane['lane']['lane_id'] = index
    lanes.append(lane)
connected = dict(schema='openwepp.supplied-native-ground', version=4,
                 topology=dict(edges=[dict(from_lane=0,to_lane=1)]), lanes=lanes)
directory = PKG / 'inputs/connected'
directory.mkdir(parents=True, exist_ok=True)
(directory / 'input.json').write_text(json.dumps(connected,indent=2,allow_nan=False)+'\n')
(directory / 'case.run').write_text('schema = "openwepp-hillslope-runfile-v1"\nrun_name = "native-connected-two-day"\nunit_system = "metric"\n\n[inputs]\nsupplied_native_ground_v4 = "input.json"\n\n[outputs]\nnative_daily = "native-days"\n')
for path in sorted((PKG/'inputs').glob('*/*')):
    hashes[str(path.relative_to(PKG))] = hashlib.sha256(path.read_bytes()).hexdigest()
(PKG/'artifacts/input-generation.json').write_text(json.dumps(dict(status='PROSPECTIVE; NOT RUN', files=hashes),indent=2)+'\n')
print(json.dumps(hashes,indent=2))
