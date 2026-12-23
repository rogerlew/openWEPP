"""Verify independent remote build inputs and all three archived release executables."""
from pathlib import Path
import hashlib
import json
import sys
h, target, candidate = map(Path, sys.argv[1:])
a = json.loads((h / 'qualification-03/final-build-record.json').read_text())
b = json.loads((h / 'fresh-build-05/final-build-record.json').read_text())
for key in ('source_commit', 'source_files', 'additional_source_files', 'workflow_files', 'driver_sha256'):
    assert a[key] == b[key], key
assert a['source_stable'] and b['source_stable']
assert a['source_commit'] == 'b0e7cb817ac53b8274fb5b4dd6a9114f4fcad4a9'
rows = {}
for name in ('openwepp-cli-hill', 'open_wepp_runner', 'openwepp-cli-watershed'):
    old = hashlib.sha256((h / 'qualified-04/bin' / name).read_bytes()).hexdigest()
    new = hashlib.sha256((target / 'release' / name).read_bytes()).hexdigest()
    assert old == new == a['binaries'][name]['sha256'] == b['binaries'][name]['sha256'], name
    rows[name] = dict(candidate_sha256=old, remote_sha256=new, byte_identical=True)
policy = [hashlib.sha256((p / 'deny.toml').read_bytes()).hexdigest() for p in (candidate, h / 'remote-checkout')]
assert policy[0] == policy[1]
result = dict(source_commit=a['source_commit'], build_input_maps_identical=True, dependency_policy_sha256=policy[0], binaries=rows)
with (h / 'remote-binary-identity.json').open('x') as f:
    json.dump(result, f, indent=2)
    f.write('\n')
print(json.dumps(result, indent=2))
