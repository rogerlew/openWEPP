from pathlib import Path
import hashlib
import json
import subprocess

out = Path(__file__).resolve().parent
sc = 'docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md'
commands = {
    'admission': ['bash', 'tools/release/check_science_contract_admission.sh',
                  '--base-ref', '510eb850d44e3694bed57118e6d108fea2239f74', '--worktree'],
    'binding': ['.venv/bin/python', 'tools/check_sc_binding_exposure.py', '--strict', sc],
    'units': ['.venv/bin/python', 'tools/release/check_sc_unit_compliance.py', '--path', sc],
}
for label, command in commands.items():
    (out / (label + '.command.json')).write_text(json.dumps(command) + '\n')
    with (out / (label + '.stdout')).open('wb') as stdout, (out / (label + '.stderr')).open('wb') as stderr:
        result = subprocess.run(command, stdout=stdout, stderr=stderr)
    (out / (label + '.exit')).write_text(str(result.returncode) + '\n')
    print(label, result.returncode, flush=True)
(out / 'contract.sha256').write_text(hashlib.sha256(Path(sc).read_bytes()).hexdigest() + '\n')
