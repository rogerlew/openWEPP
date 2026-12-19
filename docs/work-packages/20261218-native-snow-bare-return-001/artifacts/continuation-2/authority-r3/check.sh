#!/usr/bin/env bash
set -u
out=docs/work-packages/20261218-native-snow-bare-return-001/artifacts/continuation-2/authority-r3
sc=docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md
bash tools/release/check_science_contract_admission.sh --base-ref 510eb850d44e3694bed57118e6d108fea2239f74 --worktree > "$out/admission.log" 2>&1
echo $? > "$out/admission.exit"
.venv/bin/python tools/check_sc_binding_exposure.py --strict "$sc" > "$out/binding.log" 2>&1
echo $? > "$out/binding.exit"
.venv/bin/python tools/release/check_sc_unit_compliance.py --path "$sc" > "$out/units.log" 2>&1
echo $? > "$out/units.exit"
cat "$out/admission.exit" "$out/binding.exit" "$out/units.exit"
