set -euo pipefail
a=$(dirname "$0")
check() {
    local label=$1 rc=0
    shift
    "$@" >"$a/$label.log" 2>&1 || rc=$?
    printf '%s exit=%d ' "$label" "$rc"
    printf '%q ' "$@"
    echo
    tail -2 "$a/$label.log" | cut -c1-220
    return "$rc"
}
check whitespace git diff --check
check admission bash tools/release/check_science_contract_admission.sh --base-ref 94e8cef7c0f52dcf1b60035af2a45af31a7d16e9 --worktree
check exposure .venv/bin/python tools/check_sc_binding_exposure.py --strict docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md
check units .venv/bin/python tools/release/check_sc_unit_compliance.py --path docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md
check exposure-pc .venv/bin/python tools/check_sc_binding_exposure.py --strict docs/specifications/science-contracts/contracts/SC-PRECIPCALORIC-001.md
check units-pc .venv/bin/python tools/release/check_sc_unit_compliance.py --path docs/specifications/science-contracts/contracts/SC-PRECIPCALORIC-001.md
check fixture bash docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/hydraulic/fixture.sh
check sources sha256sum --quiet -c "$a/inputs.sha256"
check format cargo fmt --all -- --check
check lint tools/dev/heavy cargo clippy --workspace --all-targets -- -D warnings
check focus tools/dev/heavy cargo nextest run -p openwepp-runner -p openwepp-hillslope-orchestrator -E test\(resolved::solver\)\ \|\ test\(resolved_snow_collapses\)\ \|\ test\(snow_melt\)\ \|\ test\(melt::\)\ \|\ test\(snow_deposition\)\ \|\ test\(checkpoint\)\ \|\ test\(snow_custody\)\ \|\ test\(occupied_snow\)\ \|\ test\(snow_contact\)\ \|\ test\(snow_exhaustion\)\ \|\ test\(rme_june_dry_contact\) --status-level pass
check docs cargo test --doc -p openwepp-hillslope-orchestrator -p openwepp-runner -p openwepp-meteorology
check anti bash tools/release/check_authority_suite_antievasion.sh
check authority cargo nextest run --test advisory_linter_authority_contract --test auth11_required_suite_obligation_guards_contract --status-level fail
check thermal cargo nextest run --test land_surface_energy_balance_authority_contract --test joint_native_enthalpy_authority_contract --test snow_terminal_enthalpy_event_numerics_contract --status-level fail
check stage0 tools/dev/heavy cargo nextest run --test paradigm2_stage0_surface_energy_balance_contract --test snow_surface_eb03_contract --status-level pass
check generation cargo nextest run --test assurance_v2_amendment_contract -E test\(production_generation_chain_and_recovery_inspection_are_current\)
check a1 tools/dev/heavy cargo nextest run -p openwepp-hillslope-orchestrator -p openwepp-runner -p openwepp-meteorology --status-level fail
check linked bash docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/history/linked.sh docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/remap
check routes bash docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/history/routes.sh
check readback bash docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/remap/consumer.sh
check verify .venv/bin/python docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts/remap/verify.py
check regression bash "$a/regression.sh"
check full tools/dev/heavy cargo nextest run --workspace --profile full --status-level fail
