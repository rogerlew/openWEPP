#!/usr/bin/env python3
"""Bind the unchanged protected control to independently copied receiver metadata."""
from pathlib import Path
import hashlib
import json
import shutil
from datetime import datetime, timezone

p = Path('docs/work-packages/20261221-native-watershed-handoff-001')
source = Path('docs/work-packages/20261220-native-connected-hillslope-001/inputs/connected/input.json')
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
assert sha(source) == '093e08d599656be5e730f5a237eacf31e08e706e83a3536566d128499d25f9d0'
control = json.loads(source.read_text())
for name in ('handoff-control', 'control-receiver', 'hbp-control', 'watershed-control'):
    (p / 'inputs' / name).mkdir(exist_ok=False)
shutil.copyfile(source, p / 'inputs/handoff-control/input.json')
descriptor = json.loads((p / 'inputs/handoff-comparison/handoff.json').read_text())
descriptor['supplied_v4_sha256'] = sha(source)
for index, lane in enumerate(descriptor['lanes']):
    lane['binding'] = control['lanes'][index]['binding']
    # Existing source geometry equals protected native geometry; no adjustment.
    assert control['lanes'][index]['binding']['area_m2'] == [100, 250][index]
    assert control['lanes'][index]['hydraulics']['subsurface']['slope_length_m'] == [10, 25][index]
descriptor_path = p / 'inputs/handoff-control/handoff.json'
descriptor_path.write_text(json.dumps(descriptor, indent=2) + '\n')
receiver = json.loads((p / 'inputs/receiver/receiver.json').read_text())
receiver['native_run_id'] = control['lanes'][0]['binding']['run_id']
receiver['native_handoff_descriptor_sha256'] = sha(descriptor_path)
for name, digest in receiver['sources'].items():
    original = p / 'inputs/receiver' / name
    assert sha(original) == digest
    shutil.copyfile(original, p / 'inputs/control-receiver' / name)
(p / 'inputs/control-receiver/receiver.json').write_text(json.dumps(receiver, indent=2) + '\n')
case = (p / 'inputs/hbp-comparison/case.run').read_text()
case = case.replace('native-watershed-hbp-comparison', 'native-watershed-protected-control').replace('../handoff-comparison/', '../handoff-control/').replace('../receiver/', '../control-receiver/')
(p / 'inputs/hbp-control/case.run').write_text(case)
case = (p / 'inputs/watershed/case.run').read_text()
case = case.replace('native-two-day-watershed-handoff', 'native-two-day-watershed-protected-control').replace('../receiver/', '../control-receiver/').replace('../hbp-comparison/', '../hbp-control/')
(p / 'inputs/watershed-control/case.run').write_text(case)
files = {str(f.relative_to(p)): sha(f) for name in ('handoff-control', 'control-receiver', 'hbp-control', 'watershed-control') for f in sorted((p / 'inputs' / name).rglob('*')) if f.is_file()}
record = {'frozen_utc': datetime.now(timezone.utc).isoformat(), 'status': 'prospective receiver comparison; no channel measurement yet', 'protected_source': str(source), 'protected_input_byte_identity': sha(p / 'inputs/handoff-control/input.json') == sha(source), 'scope': 'metadata only; original control physics unchanged, same receiver physical source bytes; state-response comparison, not isolated handoff switch', 'predicate': {'two_day_event_minus_control_public_outlet_water_m3_min': 0.001, 'conservation_and_chronology': 'all existing canonical checks mandatory', 'sediment': 'actual producer/channel class closure; no positive sediment threshold added'}, 'files': files}
(p / 'artifacts/receiver-control-inputs.json').write_text(json.dumps(record, indent=2) + '\n')
print(json.dumps({'protected_input_byte_identity': record['protected_input_byte_identity'], 'files': len(files), 'frozen_utc': record['frozen_utc']}))
