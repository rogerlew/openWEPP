"""Capture explicitly selected direct checks; no gate selection or verdict policy."""
import datetime
import json
import pathlib
import subprocess
import uuid

root = pathlib.Path(__file__).resolve().parents[5]
commands = []
for name in ('EVAP', 'WATBAL'):
    path = f'docs/specifications/science-contracts/contracts/SC-{name}-001.md'
    commands += [
        ['.venv/bin/python', 'tools/release/check_sc_unit_compliance.py', '--path', path],
        ['.venv/bin/python', 'tools/check_sc_binding_exposure.py', '--strict', path],
    ]
commands += [['bash', 'tools/release/check_science_contract_admission.sh',
              '--base-ref', '36c97783ae7186bed2bce225f790242627b5e374', '--worktree']]
results = []
for command in commands:
    result = subprocess.run(command, cwd=root, text=True, capture_output=True, check=False)
    results.append(dict(argv=command, exit=result.returncode,
                        stdout=result.stdout, stderr=result.stderr))
output = pathlib.Path(__file__).parent / f'qualification-20261130-direct-checks-{uuid.uuid4().hex}.json'
output.write_text(json.dumps(dict(
    cwd=str(root), utc=datetime.datetime.now(datetime.UTC).isoformat(),
    source=subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip(),
    dirty=subprocess.check_output(['git', 'status', '--short'], cwd=root, text=True),
    results=results), indent=2) + '\n')
print(output)
for row in results:
    print(row['argv'][1], row['exit'], row['stdout'].strip(), row['stderr'].strip())
