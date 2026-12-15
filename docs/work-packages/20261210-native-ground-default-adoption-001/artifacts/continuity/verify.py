"""Read the stored bytes independently, against the pre-publication Direct trace."""
import json
from pathlib import Path
import struct
import sys


def unique(items):
    data = dict(items)
    if len(data) != len(items):
        raise ValueError('duplicate key')
    return data


def require(test, label):
    if not test:
        raise ValueError(label)


prior = Path(__file__).resolve().parent.parent / 'publication'
trace = json.loads((prior / 'base-inventory.json').read_bytes())
day = json.loads((prior / 'native-day.json').read_bytes())
record = json.loads(Path(sys.argv[1]).read_bytes(), object_pairs_hook=unique)
for key in ('run_id', 'lane_id', 'hillslope_id'):
    require(record[key] == day[key], key)
stress = struct.unpack('>d', struct.pack('>Q', record['plant_water_stress_bits']))[0]
require(stress == day['sealed_ws'] == trace['ws'], 'stress')
owner = json.loads(bytes(record['consumer_checkpoint']), object_pairs_hook=unique)
require(owner['last_end_time_s'] == 86400, 'end time')
require(owner['consumed_interval_ids'] == list(range(1, 25)), 'replay')
require(owner['last'] == dict(owner['binding'], interval_id=24), 'last')
require(record["binding"]["source_id"] == day["source_id"], "source")
require(owner["binding"] == {key: record["binding"][key] for key in ("provider_id", "area_id")}, "binding")
states = [owner['state']['litter'], *owner['state']['soil']]
require(len(states) == 11, 'layer count')
for i, (state, expected) in enumerate(zip(states, trace['final'], strict=True)):
    for key, value in expected.items():
        require(struct.pack('>d', state[key]) == struct.pack('>d', value), (i, key))
print('Exact f64 match for litter, ten soil layers and sealed stress.')
print(owner['last'], 'seconds', owner['last_end_time_s'], 'consumed 1..24')
