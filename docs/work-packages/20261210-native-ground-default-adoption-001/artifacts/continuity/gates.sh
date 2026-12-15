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
check whitespace git diff --check 1b8be61b1
check admission bash tools/release/check_science_contract_admission.sh --base-ref 1b8be61b179c3d622330520088b6f154cef87313 --worktree
check exposure .venv/bin/python tools/check_sc_binding_exposure.py --strict docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md
check units .venv/bin/python tools/release/check_sc_unit_compliance.py --path docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md
check exposure-param .venv/bin/python tools/check_sc_binding_exposure.py --strict docs/specifications/science-contracts/contracts/SC-NATIVEPARAM-001.md
check units-param .venv/bin/python tools/release/check_sc_unit_compliance.py --path docs/specifications/science-contracts/contracts/SC-NATIVEPARAM-001.md
check fixture bash docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/hydraulic/fixture.sh
check sources sha256sum --quiet -c "docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/remap/inputs.sha256"
check screen bash "$a/screen.sh"
check format cargo fmt --all -- --check
check lint tools/dev/heavy cargo clippy --workspace --all-targets -- -D warnings
check docs tools/dev/heavy cargo test --workspace --doc --locked
check anti bash tools/release/check_authority_suite_antievasion.sh
check authority cargo nextest run --test advisory_linter_authority_contract --test auth11_required_suite_obligation_guards_contract --status-level fail
check thermal cargo nextest run --test land_surface_energy_balance_authority_contract --test joint_native_enthalpy_authority_contract --test snow_terminal_enthalpy_event_numerics_contract --status-level fail
check stage0 tools/dev/heavy cargo nextest run --test paradigm2_stage0_surface_energy_balance_contract --test snow_surface_eb03_contract --status-level pass
check generation cargo nextest run --test assurance_v2_amendment_contract -E test\(production_generation_chain_and_recovery_inspection_are_current\)
check a1 tools/dev/heavy cargo nextest run -p openwepp-hillslope-orchestrator -p openwepp-runner -p openwepp-meteorology --status-level fail
check runners bash "$a/runner-check.sh"
check checkpoint bash "$a/checkpoint.sh"
check compare bash "$a/../publication/compare-inventory.sh" "$CARGO_TARGET_DIR/debug/openwepp-cli-hill"
check late bash "$a/../publication/late-failure.sh" "$CARGO_TARGET_DIR/debug/openwepp-cli-hill"
check full tools/dev/heavy cargo nextest run --workspace --profile full --status-level fail
