"""Synthetic schema-valid envelope joins, not numerical reconstruction."""
from copy import deepcopy
import native_b_oracle as audit
from native_b_sink_wire_selfcheck import fixture

wire, sink = fixture()
for clock in wire['days'][0]['cold_snow']['clocks']:
    clock['right_endpoint_dry_snow'] = None
_, _, controls = audit.extract_v2_control(wire)
day = controls[0]['day']
audit.check_v2_cold_sink(sink)
audit.require_sink_input_envelopes(sink, day)
print('PASS complete input/sink grammar and exact selected-day envelopes; synthetic only')
for label, mutate in (
    ('request', lambda x: x['requests'][0]['provenance'].update(method='crossed-but-valid')),
    ('rain', lambda x: x['rain_receipts'][0].update(receipt_id='crossed-valid-receipt')),
    ('plant', lambda x: x['plant_free']['provenance'].update(method='crossed-but-valid')),
):
    bad = deepcopy(sink)
    mutate(bad)
    audit.check_v2_cold_sink(bad)
    try:
        audit.require_sink_input_envelopes(bad, day)
    except ValueError:
        print('REJECTED independently schema-valid crossed', label)
        continue
    raise AssertionError(f'accepted crossed {label}')
