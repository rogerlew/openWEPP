set -eu
a=docs/work-packages/20261221-native-watershed-handoff-001/artifacts/parser-matrix-07
run() {
 local label=$1 code=0
 shift
 printf '%q ' "$@" > "$a/$label.command"
 "$@" > "$a/$label.raw" 2>&1 || code=$?
 echo "$code" > "$a/$label.exit"
 tail -2 "$a/$label.raw"
 return "$code"
}
run hbp-integration tools/dev/heavy cargo nextest run -p openwepp --test infile_hbp_parser_contract --status-level pass
run conversion tools/dev/heavy cargo nextest run -p openwepp-runner -E 'test(retained_cut08_control_native_hbp_roundtrips_through_production_conversion)' --status-level pass
run clippy-input tools/dev/heavy cargo clippy -p openwepp-input-contract --all-targets -- -D warnings
run clippy-workspace tools/dev/heavy cargo clippy --workspace --all-targets --keep-going -- -D warnings
