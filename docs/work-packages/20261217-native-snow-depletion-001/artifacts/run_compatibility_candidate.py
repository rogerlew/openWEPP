#!/usr/bin/env python3
"""Reproduce frozen V1, dark V2 and daylight V2 controls with one binary."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys

output_root = Path(__file__).resolve().parent
root = output_root.parent.parent / "20261217-native-phase-publication-001/artifacts"
label, executable = sys.argv[1:]
binary = Path(executable).resolve()
output = output_root / f'compatibility-{label}'
output.mkdir()
sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
expected = json.loads((root / 'compatibility-r5/comparisons.json').read_text())
results = []
for name in ('v1', 'dark', 'daylight'):
    previous = root / 'compatibility-r5' / name
    run = output / name
    run.mkdir()
    for path in previous.iterdir():
        if path.is_file() and path.suffix in ('.run', '.json'):
            shutil.copy2(path, run / path.name)
    command = [str(binary), '--run-dir', str(run), '--run-file', 'case.run', '--output-dir', str(run / 'output'), '--policy', 'compat']
    with (run / 'cli.log').open('xb') as log:
        result = subprocess.run(command, stdout=log, stderr=subprocess.STDOUT, check=False)
    comparisons = []
    for item in expected[name]:
        path = run / item['file']
        actual = sha(path) if path.is_file() else None
        comparisons.append(dict(file=item['file'], expected_sha256=item['expected_sha256'], actual_sha256=actual, identical=actual == item['expected_sha256']))
    results.append(dict(name=name, command=command, binary_sha256=sha(binary), exit=result.returncode, comparisons=comparisons))
(output / 'results.json').write_text(json.dumps(results, indent=2) + '\n')
print(json.dumps(results, indent=2))
sys.exit(0 if all(row['exit'] == 0 and all(c['identical'] for c in row['comparisons']) for row in results) else 1)
