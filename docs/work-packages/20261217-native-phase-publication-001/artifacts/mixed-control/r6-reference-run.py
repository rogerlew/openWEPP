"""Execute the independent audit on frozen r6 output; no producer imports."""
import sys
import pathlib
import json
import hashlib

root = pathlib.Path('docs/work-packages/20261217-native-phase-publication-001/artifacts')
a = root / 'independent-audit'
sys.path.insert(0, str(a.resolve()))
import native_b_phase_reference as r

control = str(root / 'mixed-control/run-r6/ng40-late-arrival-v2-r3.json')
producer = str(root / 'mixed-control/run-r6/native-days/2026121701/lane-000/day-2.json')
thermal = 'docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/resolved/thermal.npz'
inputs = {p: hashlib.sha256(pathlib.Path(p).read_bytes()).hexdigest()
          for p in [control, producer, thermal, str(a / 'native_b_phase_reference.py'),
                    str(a / 'native_b_phase_v3_audit.py')]}
print('INPUTS', json.dumps(inputs), flush=True)
results = []
for cap, label in [(10., 'coarse'), (3., 'fine')]:
    result = r.run_phase_reference(control, thermal, producer, 1, cap)
    with (a / f'r6-{label}.json').open('x') as f:
        json.dump(result, f, sort_keys=True)
    results.append(result)
    print(label, 'EXECUTED', flush=True)
r.compare_carried_arms(*results)
print('COARSE_FINE PASS', flush=True)
sink = json.loads(pathlib.Path(producer).read_text())
for result, label in zip(results, ['coarse', 'fine']):
    r.compare_reference_to_v3(result['phase_clocks'], sink)
    print(label, 'PRODUCTION_ALL_PHASE_FIELDS PASS', flush=True)
for p, h in inputs.items():
    assert hashlib.sha256(pathlib.Path(p).read_bytes()).hexdigest() == h, p
print('SOURCE INPUT HASHES UNCHANGED', flush=True)
