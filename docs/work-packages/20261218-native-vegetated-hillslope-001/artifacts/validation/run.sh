#!/usr/bin/env bash
# Invoke inside tools/dev/develop after freezing source/HEAD/index.
set -u
out=${1:?new durable evidence directory required}
base=823d7442ced6ee59328038b9a86593a600109a6f
source_base=$(git rev-parse HEAD) || exit 1
# Impact admission covers the entire implementation since continuation began;
# capture uses the actual current HEAD so exact-commit qualification also works.
# A checkout outside that published ancestry cannot qualify this package.
git merge-base --is-ancestor "$base" "$source_base" || exit 2
validation_script_dir=$(cd -- "$(dirname -- "$0")" && pwd) || exit 1
source_diff() {
 .venv/bin/python - "$validation_script_dir/run_scientific.py" "$source_base" <<'PY'
import runpy, sys
module = runpy.run_path(sys.argv[1])
sys.stdout.buffer.write(module["diff"](sys.argv[2]))
PY
}
mkdir "$out" || exit 1
printf '%s\n' "$base" > "$out/impact-base"
printf '%s\n' "$source_base" > "$out/source-base"
sha256sum "$validation_script_dir/run.sh" "$validation_script_dir/run_scientific.py" > "$out/drivers.before.sha256"
# Repository-derived Nix scratch paths can exceed Unix socket SUN_LEN in the
# unchanged assurance fixture. Use a private short scratch path for this batch.
validation_scratch=$(mktemp -d /workdir/owv3.XXXXXX) || exit 1
export TMPDIR="$validation_scratch"
printf '%s\n' "$TMPDIR" > "$out/tmpdir.path"
trap 'rmdir -- "$validation_scratch" 2>/dev/null || true' EXIT
failed=0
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
 if [ "$rc" -ne 0 ]; then failed=1; fi
}
# New source/assets must be in the index so the binary diff is recoverable.
# Refuse to claim a freeze while untracked crate/test or compile-time
# golden fixture inputs remain. Staging makes their bytes part of both diffs.
build_input_paths=(src crates tests tools .cargo .config build.rs Cargo.toml Cargo.lock rust-toolchain.toml flake.nix flake.lock nix
 "docs/work-packages/20261218-native-vegetated-hillslope-001/inputs"
 "docs/work-packages/20261218-native-vegetated-hillslope-001/artifacts/*golden.json"
 "docs/work-packages/20261218-native-vegetated-hillslope-001/runs/native-full-v5-r1/limited/native-days/2026121801/lane-000/day-1.json")
git ls-files --others --exclude-standard -- "${build_input_paths[@]}" > "$out/untracked-build-inputs.before"
if [[ -s "$out/untracked-build-inputs.before" ]]; then
    echo "source freeze refused: stage intended new crate/test inputs first" >&2
    cat "$out/untracked-build-inputs.before" >&2
    exit 2
fi
git rev-parse HEAD > "$out/head.before"
source_diff > "$out/source.before.diff" || exit 2
git diff --cached --binary > "$out/index.before.diff"
check whitespace git diff --check "$base"
check admission bash tools/release/check_science_contract_admission.sh --base-ref "$base" --worktree
while IFS= read -r sc; do
 name=$(basename "$sc" .md)
 check "exposure-$name" .venv/bin/python tools/check_sc_binding_exposure.py --strict "$sc"
 check "units-$name" .venv/bin/python tools/release/check_sc_unit_compliance.py --path "$sc"
done < <(git diff --name-only "$base" -- docs/specifications/science-contracts/contracts/ | rg '/SC-.*\.md$')
check anti bash tools/release/check_authority_suite_antievasion.sh
check fmt cargo fmt --all -- --check
check clippy tools/dev/heavy cargo clippy --workspace --all-targets -- -D warnings
check doctests tools/dev/heavy cargo test --workspace --doc --locked
check auth11 tools/dev/heavy cargo nextest run --test auth11_required_suite_obligation_guards_contract --status-level fail
check physical tools/dev/heavy cargo nextest run --test land_surface_energy_balance_authority_contract --test joint_native_enthalpy_authority_contract --test snow_terminal_enthalpy_event_numerics_contract --status-level fail
check full tools/dev/heavy cargo nextest run --workspace --profile full --no-fail-fast --status-level fail
# No dependency, lockfile or security-policy input changes in the declared scope.
# Inherited ten dependency findings remain adoption/release holds; reassess this
# selection if terminal diff adds such an input.
check assurance tools/dev/heavy cargo run --quiet -p openwepp-assurance -- verify-generation --base-ref 15763d7f6d5d4125333d9b7583424c714f5f5ea4
check placeholders bash -c 'git diff --unified=0 "$1" -- crates tests | rg "^\+[^+].*(todo!|unimplemented!)"; test "$?" -eq 1' bash "$base"
check build tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill
printf '%s\n' "$CARGO_TARGET_DIR/release/openwepp-cli-hill" > "$out/binary.path"
sha256sum "$CARGO_TARGET_DIR/release/openwepp-cli-hill" > "$out/binary.sha256"
git ls-files --others --exclude-standard -- "${build_input_paths[@]}" > "$out/untracked-build-inputs.after"
check untracked-input-freeze cmp "$out/untracked-build-inputs.before" "$out/untracked-build-inputs.after"
git rev-parse HEAD > "$out/head.after"
source_diff > "$out/source.after.diff" || exit 2
git diff --cached --binary > "$out/index.after.diff"
sha256sum "$validation_script_dir/run.sh" "$validation_script_dir/run_scientific.py" > "$out/drivers.after.sha256"
check driver-freeze cmp "$out/drivers.before.sha256" "$out/drivers.after.sha256"
check head-freeze cmp "$out/head.before" "$out/head.after"
check source-freeze cmp "$out/source.before.diff" "$out/source.after.diff"
check index-freeze cmp "$out/index.before.diff" "$out/index.after.diff"
exit "$failed"
