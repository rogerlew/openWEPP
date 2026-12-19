"""Prepare the separately reviewed SC49 endpoint-only midnight-snow control."""
from pathlib import Path
import copy, hashlib, json
p=Path(__file__).resolve().parent
base=p/'input/three-day-dry-restart-v2.json'
sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest()
assert sha(base)=='8c678a2daca2c4962a27ca59a9a6f32ebaf5445dc60e77f9721e0cdc23d1e3f8'
protocol=p/'terminal-snow-protocol-r1.md'
receipt=json.loads(protocol.read_text().split('```json\n',1)[1].split('\n```',1)[0])
original=json.loads(base.read_text()); changed=copy.deepcopy(original)
clock=changed['days'][1]['cold_snow']['clocks'][47]
assert clock['clock_ordinal']==95 and clock['right_endpoint_dry_snow'] is None
clock['right_endpoint_dry_snow']=receipt
restored=copy.deepcopy(changed); restored['days'][1]['cold_snow']['clocks'][47]['right_endpoint_dry_snow']=None
assert restored==original
out=p/'input-three-day-midnight-snow';out.mkdir(exist_ok=False)
name='three-day-midnight-snow-custody-v2.json'
(out/name).write_text(json.dumps(changed,indent=2,sort_keys=True)+'\n')
runfile=(p/'input/case.run').read_text().replace('three-day-dry-restart-v2.json',name).replace('native-v4-three-day-dry-restart-mechanics','native-v4-three-day-midnight-snow-custody')
(out/'case.run').write_text(runfile)
(p/'terminal-snow-premeasurement.json').write_text(json.dumps(dict(
    scope='Only final day2 endpoint material; no day3 execution or new frozen96 scientific claim',
    base_sha256=sha(base), protocol_sha256=sha(protocol), script_sha256=sha(Path(__file__)),
    changed_json_pointer='/days/1/cold_snow/clocks/47/right_endpoint_dry_snow',
    all_other_parsed_coordinates_unchanged=True,
    inputs={f.name:sha(f) for f in sorted(out.iterdir())}),indent=2)+'\n')
print('Prepared one-endpoint mechanical input; no trajectory executed')
