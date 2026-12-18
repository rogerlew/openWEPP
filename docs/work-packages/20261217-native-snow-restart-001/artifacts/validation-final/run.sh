#!/usr/bin/env bash
set -u
out=docs/work-packages/20261217-native-snow-restart-001/artifacts/validation-final
check() {
 local label=$1 rc=0; shift
 printf '%q ' "$@" > "$out/$label.command"
 printf '\n' >> "$out/$label.command"
 date -u +%FT%TZ > "$out/$label.start"
 "$@" > "$out/$label.log" 2>&1 || rc=$?
 date -u +%FT%TZ > "$out/$label.end"
 echo "$rc" > "$out/$label.exit"
 echo "$label exit=$rc"
 tail -3 "$out/$label.log"
}
check whitespace git diff --check 24e686d2e
check admission bash tools/release/check_science_contract_admission.sh --base-ref 24e686d2e --worktree
for sc in NATIVEGROUND NATIVEPARAM PRECIPCALORIC; do
 check exposure-$sc .venv/bin/python tools/check_sc_binding_exposure.py --strict "docs/specifications/science-contracts/contracts/SC-$sc-001.md"
 check units-$sc .venv/bin/python tools/release/check_sc_unit_compliance.py --path "docs/specifications/science-contracts/contracts/SC-$sc-001.md"
done
check anti bash tools/release/check_authority_suite_antievasion.sh
check fmt cargo fmt --all -- --check
check clippy tools/dev/heavy cargo clippy --workspace --all-targets -- -D warnings
check doctests tools/dev/heavy cargo test --workspace --doc --locked
check auth11 tools/dev/heavy cargo nextest run --test auth11_required_suite_obligation_guards_contract --status-level fail
check full tools/dev/heavy cargo nextest run --workspace --profile full --status-level fail
check deny cargo deny check
check build tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill
printf '%s\n' "$CARGO_TARGET_DIR/release/openwepp-cli-hill" > "$out/binary.path"
sha256sum "$CARGO_TARGET_DIR/release/openwepp-cli-hill" > "$out/binary.sha256"
