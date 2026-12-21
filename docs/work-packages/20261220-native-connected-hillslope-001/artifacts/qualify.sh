#!/usr/bin/env bash
# Fixed commands selected in package.md; this script records execution, not readiness.
# Invoke through tools/dev/develop with caller-owned CARGO_TARGET_DIR.
set -u
out=${1:?new durable evidence directory}
base=bb88f816e0547616330b2ec268adba570b897d88
git diff --quiet && git diff --cached --quiet || exit 2
build_inputs=(src crates tests tools .cargo .config Cargo.toml Cargo.lock build.rs rust-toolchain.toml flake.nix flake.lock nix docs/specifications/science-contracts docs/work-packages/20261220-native-connected-hillslope-001/inputs)
untracked_build_inputs=$(git ls-files --others --exclude-standard -- "${build_inputs[@]}")
if [ -n "$untracked_build_inputs" ]; then
 printf 'Uncommitted build inputs:\n%s\n' "$untracked_build_inputs" >&2
 exit 2
fi
mkdir "$out" || exit 2
out=$(cd "$out" && pwd)
# Wheel extensions need zlib from the same pinned Python closure. Do not
# substitute a host library or resolve a new package outside the pinned shell.
python_executable=$(readlink -f .venv/bin/python) || exit 2
python_store=${python_executable%%/bin/*}
mapfile -t python_zlib < <(nix-store -qR "$python_store" | rg '/[^/]+-zlib-[0-9.]+$')
if [ "${#python_zlib[@]}" -ne 1 ] || [ ! -f "${python_zlib[0]}/lib/libz.so.1" ]; then
 echo 'Expected exactly one zlib in the pinned Python closure' >&2
 exit 2
fi
export LD_LIBRARY_PATH="${python_zlib[0]}/lib:${LD_LIBRARY_PATH:-}"
# Historical subprocess tests call python/python3 as well as the explicit venv.
export PATH="$PWD/.venv/bin:$PATH"
printf '%s\n' "$python_executable" "$LD_LIBRARY_PATH" "$PATH" > "$out/python-runtime-paths"
git rev-parse HEAD > "$out/head.before"
git diff --binary HEAD > "$out/source.before.diff"
git diff --cached --binary > "$out/index.before.diff"
git ls-files --others --exclude-standard -- "${build_inputs[@]}" > "$out/untracked.before"
sha256sum "$0" > "$out/driver.before.sha256"
# Short path keeps existing Unix-socket fixtures inside their platform limit.
qualification_scratch=$(mktemp -d /workdir/owc.XXXXXX) || exit 2
export TMPDIR="$qualification_scratch"
printf '%s\n' "$TMPDIR" > "$out/tmpdir"
failed=0
check() {
 local label=$1 rc=0; shift
 printf '%q ' "$@" > "$out/$label.command"
 printf '\n' >> "$out/$label.command"
 date -u +%FT%TZ > "$out/$label.start"
 "$@" > "$out/$label.log" 2>&1 || rc=$?
 date -u +%FT%TZ > "$out/$label.end"
 printf '%s\n' "$rc" > "$out/$label.exit"
 printf '%s exit=%s\n' "$label" "$rc"
 tail -3 "$out/$label.log"
 if [ "$rc" -ne 0 ]; then failed=1; fi
}
# Preserve exact raw logs and patch context, including their original spaces.
check whitespace git diff --check "$base" -- . ':(exclude)docs/work-packages/20261220-native-connected-hillslope-001/artifacts'
check driver-whitespace git diff --check "$base" -- 'docs/work-packages/20261220-native-connected-hillslope-001/artifacts/*.py' 'docs/work-packages/20261220-native-connected-hillslope-001/artifacts/*.sh'
check python-imports .venv/bin/python -c 'import numpy,pandas,pyarrow,dateutil,six; print(numpy.__version__,pandas.__version__,pyarrow.__version__)'
check admission bash tools/release/check_science_contract_admission.sh --base-ref "$base" --worktree
while IFS= read -r contract; do
 name=$(basename "$contract" .md)
 check "binding-$name" .venv/bin/python tools/check_sc_binding_exposure.py --strict "$contract"
 check "units-$name" .venv/bin/python tools/release/check_sc_unit_compliance.py --path "$contract"
done < <(git diff --name-only "$base" -- docs/specifications/science-contracts/contracts/ | rg '/SC-.*\.md$')
check anti bash tools/release/check_authority_suite_antievasion.sh
check format cargo fmt --all -- --check
check lint tools/dev/heavy cargo clippy --workspace --all-targets -- -D warnings
check docs tools/dev/heavy cargo test --workspace --doc --locked
check auth11 tools/dev/heavy cargo nextest run --test auth11_required_suite_obligation_guards_contract --status-level fail
check constitutive tools/dev/heavy cargo nextest run --test land_surface_energy_balance_authority_contract --test joint_native_enthalpy_authority_contract --test snow_terminal_enthalpy_event_numerics_contract --status-level fail
check consumers tools/dev/heavy cargo nextest run --test cli01_runner_hillslope_integration --test cli03_runner_contract_derived_tests --status-level fail
check full tools/dev/heavy cargo nextest run --workspace --profile full --no-fail-fast --status-level fail
check dependencies tools/dev/heavy cargo deny check
check assurance tools/dev/heavy cargo run --quiet -p openwepp-assurance -- verify-generation --base-ref 15763d7f6d5d4125333d9b7583424c714f5f5ea4
# Expansion belongs to the child shell, with the base supplied as its argument.
# shellcheck disable=SC2016
check placeholders bash -c 'git diff --unified=0 "$1" -- crates tests | rg "^\+[^+].*(todo!|unimplemented!)"; test "$?" -eq 1' bash "$base"
check release tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill --bin open_wepp_runner --message-format=json-render-diagnostics
check release-features .venv/bin/python - "$out/release.log" <<'PY'
import json, pathlib, sys
artifacts = []
for line in pathlib.Path(sys.argv[1]).read_text().splitlines():
    if line.startswith('{'):
        value = json.loads(line)
        if value.get('reason') == 'compiler-artifact' and value.get('target', {}).get('name') == 'openwepp_hillslope_orchestrator':
            artifacts.append(value)
if not artifacts or any(value['features'] for value in artifacts):
    raise SystemExit('Default release must omit orchestrator test instrumentation')
print(json.dumps({'orchestrator_features': [v['features'] for v in artifacts]}, indent=2))
PY
printf '%s\n' "$CARGO_TARGET_DIR/release/openwepp-cli-hill" > "$out/binary.path"
sha256sum "$CARGO_TARGET_DIR/release/openwepp-cli-hill" > "$out/binary.sha256"
sha256sum "$CARGO_TARGET_DIR/release/open_wepp_runner" > "$out/worker.sha256"
git rev-parse HEAD > "$out/head.after"
git diff --binary HEAD > "$out/source.after.diff"
git diff --cached --binary > "$out/index.after.diff"
git ls-files --others --exclude-standard -- "${build_inputs[@]}" > "$out/untracked.after"
sha256sum "$0" > "$out/driver.after.sha256"
check untracked-freeze cmp "$out/untracked.before" "$out/untracked.after"
check driver-freeze cmp "$out/driver.before.sha256" "$out/driver.after.sha256"
check head-freeze cmp "$out/head.before" "$out/head.after"
check source-freeze cmp "$out/source.before.diff" "$out/source.after.diff"
check index-freeze cmp "$out/index.before.diff" "$out/index.after.diff"
rmdir -- "$qualification_scratch" 2>/dev/null || true
exit "$failed"
