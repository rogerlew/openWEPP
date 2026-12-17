"""Audit named first-control prescription before measurement; never run a model."""
from pathlib import Path
import hashlib
import json
import math

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
path = HERE / 'native-b-cold-control-v2-hydraulic-r3.json'
assert hashlib.sha256(path.read_bytes()).hexdigest() == 'a16502c784db2123f97606e0d27908019e3c6f55720619516039442eb46a7f22'
wire = json.loads(path.read_text())
day = wire['days'][0]
assert len(wire['days']) == 1 and len(day['requests']) == 24
for h, request in enumerate(day['requests'][5:], 6):
    f, b = request['forcing'], request['boundary']
    assert f['boundary_temperature_k'] == 271.8
    assert f['specific_humidity_kg_kg'] == .0027769600010000006
    assert f['lw_down_w_m2'] == 213.7
    assert b['pressure_pa'] == 81973.203125
    assert b['wind_m_s'] == math.hypot(4.41, -.27)
    assert all(f[k] == 0 for k in ('sw_direct_vis_w_m2', 'sw_diffuse_vis_w_m2',
                                  'sw_direct_nir_w_m2', 'sw_diffuse_nir_w_m2',
                                  'rain_kg_m2_s', 'ground_snow_kg_m2'))
    assert f['terminal_packet'] is False
clocks = day['cold_snow']['clocks']
assert [c['clock_ordinal'] for c in clocks if c['right_endpoint_dry_snow'] is not None] == list(range(9, 48, 2))
for c in clocks[11::2]:
    r = c['right_endpoint_dry_snow']
    assert (r['mass_kg_m2'], r['enthalpy_j_m2'], r['temperature_k']) == (.0007199999999999999, -5.0267116295411896, 269.83492690887067)
arrival = json.loads((ROOT / 'docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/may/arrival.json').read_text())['snow']
r = clocks[9]['right_endpoint_dry_snow']
assert (r['mass_kg_m2'], r['enthalpy_j_m2'], r['temperature_k']) == (arrival['mass_kg_m2'], arrival['enthalpy_j_m2'], arrival['donor_temperature_k'])
print('PASS exact named h6–24 forcing, 20 right endpoints, first original P/H/T, later prescribed P/H/T; input-only')
