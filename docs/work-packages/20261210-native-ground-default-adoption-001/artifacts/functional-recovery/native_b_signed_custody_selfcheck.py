"""Canonical receipt bits across independent input/output checks; no trajectory."""
from copy import deepcopy
from pathlib import Path
import native_b_oracle as audit
from native_b_zero_join_selfcheck import setup, joined

source = audit.load_json(Path(__file__).with_name('native-b-cold-control-v2-hydraulic-r3.json'))
r = source['days'][0]['cold_snow']['clocks'][9]['right_endpoint_dry_snow']
r.update(temperature_k=audit.TF, enthalpy_j_m2=0.)
r['solver_witness'].update(air_temperature_k=audit.TF, actual_vapor_pressure_pa=611.15,
    evaluations=2,midpoint_evaluations=0,half_width_k=(audit.TF-250.)/2.,absolute_residual_kg_m3=0)
audit.extract_v2_control(source)
print('PASS positive mass canonical upper endpoint with +0 H and integer-zero residual')
missed = []
bad = deepcopy(source)
bad['days'][0]['cold_snow']['clocks'][9]['right_endpoint_dry_snow']['enthalpy_j_m2'] = -0.
try:
    audit.extract_v2_control(bad)
except ValueError:
    print('REJECTED positive-mass endpoint noncanonical -0 H')
else:
    print('FAIL accepted positive-mass endpoint -0 H'); missed.append('positive H bits')
wire, sink, zero = setup()
zero['mass_kg_m2'] = -0.
wire['days'][0]['cold_snow']['clocks'][0]['right_endpoint_dry_snow'] = deepcopy(zero)
sink['cold_snow']['clocks'][0]['endpoint_receipt'] = deepcopy(zero)
joined(wire, sink)
print('PASS preserved canonical -0 P in zero envelope')
sink['cold_snow']['clocks'][0]['endpoint_receipt']['mass_kg_m2'] = 0.
try:
    joined(wire, sink)
except ValueError:
    print('REJECTED output changed -0 P to +0 P')
else:
    print('FAIL accepted altered output P bits'); missed.append('output P bits')
assert not missed, missed
