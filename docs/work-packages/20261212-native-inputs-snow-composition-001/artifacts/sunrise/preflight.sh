#!/usr/bin/env bash
set -euo pipefail
a=$(dirname "$0")
check() {
    local label=$1 rc=0
    shift
    "$@" >"$a/$label.log" 2>&1 || rc=$?
    printf '%s exit=%d ' "$label" "$rc"
    printf '%q' "$1"; printf ' %q' "${@:2}"
    echo
    tail -2 "$a/$label.log" | cut -c1-220
    return "$rc"
}
check whitespace git diff --check 8b8738a88
check admission bash tools/release/check_science_contract_admission.sh --base-ref 8b8738a88e5144d7445ebad1ed3b656c1a74c209 --worktree
check exposure .venv/bin/python tools/check_sc_binding_exposure.py --strict docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md
check units .venv/bin/python tools/release/check_sc_unit_compliance.py --path docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md
check exposure-param .venv/bin/python tools/check_sc_binding_exposure.py --strict docs/specifications/science-contracts/contracts/SC-NATIVEPARAM-001.md
check units-param .venv/bin/python tools/release/check_sc_unit_compliance.py --path docs/specifications/science-contracts/contracts/SC-NATIVEPARAM-001.md
check units-plant .venv/bin/python tools/release/check_sc_unit_compliance.py --path docs/specifications/science-contracts/contracts/SC-PLANT-001.md
check exposure-plant .venv/bin/python tools/check_sc_binding_exposure.py --strict docs/specifications/science-contracts/contracts/SC-PLANT-001.md
check may-point cmp docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/snow-input/point.txt crates/openwepp-hillslope-orchestrator/src/direct_runtime/may_point.txt
