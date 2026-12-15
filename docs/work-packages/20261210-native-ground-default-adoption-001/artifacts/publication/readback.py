"""Independent daily sink check against the frozen, pre-publication hourly trace."""
from hashlib import sha256
import json
from math import fsum, isfinite
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
evidence = here.parents[2] / '20261212-native-inputs-snow-composition-001/artifacts'
sys.path.insert(0, str(evidence / 'hydraulic'))
from audit_inventory import audit


def unique(items):
    obj = dict(items)
    if len(obj) != len(items):
        raise ValueError('duplicate field')
    return obj


def require(ok, field):
    if not ok:
        raise ValueError(field)


def check(result):
    raw = (here / 'base-inventory.json').read_bytes()
    require(sha256(raw).hexdigest() == 'b1e22ca1a84936fcd17b7fe72c110700b044293875dedcdea79cb51fcfdc6783', 'trace')
    trace = json.loads(raw, object_pairs_hook=unique)
    independent = audit(trace)
    fixed = dict(schema='openwepp-native-daily-result-v1', run_id=20240630, hillslope_id=1,
                 lane_id=1, lane_index=0, day_index=0, receipt_count=len(trace['hours']),
                 source_id='GFS-sflux-20240630T00Z-f000-diagnostic-only',
                 calendar=dict(year=2024, julian_day=182, month=6, day_of_month=30, water_year=2024),
                 sealed_ep_m=trace['ep'], sealed_ws=trace['ws'])
    expected = {}
    for endpoint in ('initial', 'final'):
        for field, unit in [('total_water', 'kg_m2'), ('enthalpy', 'j_m2')]:
            expected[f'{endpoint}_{field}_{unit}'] = fsum(x[field] for x in trace[endpoint])
    for field in ('rain_mass_in', 'rain_energy_in', 'q_sw', 'q_lw', 'sensible',
                  'floor_drain_mass_out', 'floor_drain_energy_out', 'vapor_liquid_mass_in',
                  'vapor_liquid_mass_out', 'vapor_ice_mass_in', 'vapor_ice_mass_out',
                  'vapor_energy_in', 'vapor_energy_out'):
        unit = 'kg_m2' if 'mass' in field else 'j_m2'
        key = 'sensible_energy_out' if field == 'sensible' else field
        expected[f'{key}_{unit}'] = trace['daily'][field]
    require(set(result) == set(fixed) | set(expected), 'schema')
    for key, value in fixed.items():
        require(result[key] == value and type(result[key]) is not bool, key)
    for key, value in expected.items():
        actual = result[key]
        require(type(actual) in (float, int) and isfinite(actual), key)
        bound = 1e-9 if key.endswith('kg_m2') else 1e-6
        require(abs(value-actual) <= bound if value else actual == 0, key)
    water = fsum([result['final_total_water_kg_m2'], -result['initial_total_water_kg_m2'],
                  -result['rain_mass_in_kg_m2']])
    energy = fsum([result['final_enthalpy_j_m2'], -result['initial_enthalpy_j_m2'],
                   -result['rain_energy_in_j_m2'], -result['q_sw_j_m2'], -result['q_lw_j_m2'],
                   result['sensible_energy_out_j_m2']])
    require(abs(water) <= 1e-9 and abs(energy) <= 1e-6, 'balance')
    return independent['accepted'], water, energy


if __name__ == '__main__':
    path = Path(sys.argv[1])
    raw = path.read_bytes()
    result = json.loads(raw, object_pairs_hook=unique)
    print('accepted steps, water residual kg/m2, energy residual J/m2', check(result))
    for key in result:
        bad = result.copy()
        del bad[key]
        try:
            check(bad)
        except ValueError:
            continue
        raise AssertionError(key)
    print('missing field rejections', len(result))
    for key in ('q_lw_j_m2', 'final_enthalpy_j_m2', 'rain_mass_in_kg_m2', 'vapor_ice_mass_in_kg_m2',
                'lane_id', 'receipt_count', 'sensible_energy_out_j_m2'):
        bad = result.copy()
        bad[key] += 1
        try:
            check(bad)
        except ValueError:
            continue
        raise AssertionError(key)
    print('all seven perturbations rejected')
    for name in sys.argv[2:]:
        manifest = json.loads(Path(name).read_bytes(), object_pairs_hook=unique)
        require(manifest['schema'] == 'openwepp-rme-native-result-manifest-v1', 'manifest')
        require(sha256(raw).hexdigest() == manifest['result_sha256'], 'digest')
        target = Path(manifest['result_path'])
        require(target == Path(name).parent / path.name and target.read_bytes() == raw, 'path')
        for field in ('run_id', 'hillslope_id', 'lane_id'):
            require(result[field] == manifest[field], field)
        require(Path(manifest['manifest_path']) == Path(name), 'manifest_path')
        expected_worker = {"worker": 5, "H1": 1}.get(Path(name).parent.name)
        require(manifest['worker_hillslope_job_id'] == expected_worker, 'external job identity')
        print('manifest', manifest)
