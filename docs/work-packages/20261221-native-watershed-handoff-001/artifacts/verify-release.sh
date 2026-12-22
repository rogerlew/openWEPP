#!/usr/bin/env bash
# Execute the fixed workflow in package.md from the recorded release checkout.
# Usage inside tools/dev/develop with CARGO_TARGET_DIR set to the build target
# bash verify-release.sh BUILD_RECORD NEW_DURABLE_DESTINATION
set -euo pipefail
a=$(realpath "$(dirname "$0")")
build=$(realpath -e "${1:?release build record}")
mkdir "${2:?new durable destination}"
out=$(realpath "$2")
prior=docs/work-packages/20261220-native-connected-hillslope-001/artifacts
py=$PWD/.venv/bin/python
export PYTHONDONTWRITEBYTECODE=1
python_executable=$(readlink -f "$py")
python_store=${python_executable%%/bin/*}
mapfile -t python_zlib < <(nix-store -qR "$python_store" | rg '/[^/]+-zlib-[0-9.]+$')
test "${#python_zlib[@]}" -eq 1 && test -f "${python_zlib[0]}/lib/libz.so.1" || exit 2
export LD_LIBRARY_PATH="${python_zlib[0]}/lib:${LD_LIBRARY_PATH:-}"
export PATH="$PWD/.venv/bin:$PATH"
"$py" "$a/build-record.py" capture "$out/source-before.json"
"$py" - "$a" "$out" "$build" <<'PY'
import hashlib, json, os, shutil, sys
from pathlib import Path
a, out, build = map(Path, sys.argv[1:])
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
record = json.loads(build.read_text())
for key, value in json.loads((out / 'source-before.json').read_text()).items():
    if record[key] != value:
        raise RuntimeError(f'Build source changed at {key}')
if (record['source_stable'] is not True or not record['orchestrator_features']
        or any(record['orchestrator_features'])
        or record['release_log_sha256'] != sha(build.with_name('release.log'))):
    raise RuntimeError('Release build identity failed')
shutil.copyfile(build, out / 'build-record.json')
dest = out / 'bin'
dest.mkdir()
for name in ['openwepp-cli-hill', 'open_wepp_runner', 'openwepp-cli-watershed']:
    item = record['binaries'][name]
    path = Path(os.environ['CARGO_TARGET_DIR']) / 'release' / name
    if str(path.resolve(strict=True)) != item['path'] or sha(path) != item['sha256']:
        raise RuntimeError(f'Unbound binary {name}')
    shutil.copy2(path, dest / name)
    if sha(dest / name) != item['sha256']:
        raise RuntimeError(f'Archive failed for {name}')
    (dest / name).chmod(0o555)
# Keep the immutable compiler record. The prior campaign also checks binary
# paths, so bind its execution record to the verified, relocated bytes.
record['original_build_record_sha256'] = sha(build)
for name, item in record['binaries'].items():
    item['build_path'] = item['path']
    item['path'] = str(dest / name)
(out / 'execution-record.json').write_text(json.dumps(record, indent=2) + '\n')
source = a.parent / 'inputs'
original = {str(p.relative_to(source)): sha(p) for p in sorted(source.rglob('*')) if p.is_file()}
excluded = {'hbp-comparison/H1.hbp', 'hbp-comparison/H1.hbp.creation-utc'} | {
    f'hbp-comparison/native-days/2026122101/{family}/day-{day}.json'
    for family in ('connected-pair', 'native-wave1-erosion') for day in (1, 2)}
if len(original) != 37 or not excluded <= set(original):
    raise RuntimeError('Unexpected package inventory')
for name, digest in original.items():
    if record['additional_source_files'][str((source / name).relative_to(Path.cwd()))] != digest:
        raise RuntimeError(f'Input changed at {name}')
    if name in excluded:
        continue
    copy = out / 'inputs' / name
    copy.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source / name, copy)
    if sha(copy) != digest:
        raise RuntimeError(f'Copy failed at {name}')
(out / 'input-materialization.json').write_text(json.dumps(dict(
    original=original, excluded_products=sorted(excluded)), indent=2) + '\n')
PY
compiler_record=$build
build=$out/execution-record.json
hill=$out/bin/openwepp-cli-hill
water=$out/bin/openwepp-cli-watershed
run() {
    local name=$1 rc=0
    shift
    printf '%q ' "$@" > "$out/$name.command"
    date -u +%FT%TZ > "$out/$name.start"
    "$@" > "$out/$name.log" 2>&1 || rc=$?
    date -u +%FT%TZ > "$out/$name.end"
    echo "$rc" > "$out/$name.exit"
    echo "$name exit=$rc"
    return "$rc"
}
run supervisor "$py" "$a/reproduce-watershed.py" "$water" "$hill" "$build" "$out/supervisor" --bundle "$out/inputs"
run scientific-mutations "$py" "$a/qa/independent-scientific-mutations.py" "$out/supervisor/event" "$out/scientific-mutations"
run restart "$py" "$a/compare-native-restart.py" "$hill" "$build" "$out/inputs" "$out/restart" --exercise-final-retry --exercise-terminal-partial
run late "$py" "$a/native-late-worker-failure.py" "$water" "$hill" "$build" "$out/inputs" "$out/late"
run receiver "$py" "$a/receiver-negative.py" "$water" "$hill" "$build" "$out/receiver" --bundle "$out/inputs"
job=$out/supervisor/event/output/hillslope-jobs/H1
control=$out/supervisor/control/output/hillslope-jobs/H1
run inventory-build "$py" "$a/build-production-probe.py" "$a/native-inventory-probe.rs" openwepp_runner "$build" "$out/inventory-build"
run inventory "$py" "$a/native-inventory-mutations.py" "$job/H1.hbp" "$job/H1.manifest.json" "$out/inventory-build/probe" "$out/inventory-build/result.json" "$out/inventory"
run parser-build "$py" "$a/build-production-probe.py" "$a/hbp-parser-probe.rs" openwepp_input_contract "$build" "$out/parser-build"
rlib=$("$py" -c 'import json,sys; print(json.load(open(sys.argv[1]))["libraries"]["openwepp_input_contract"]["path"])' "$build")
run parser "$py" "$a/hbp-refusal-mutations.py" --source "$control/H1.hbp" --probe "$out/parser-build/probe" --rlib "$rlib" --build-record "$out/parser-build/result.json" --out "$out/parser" --prefix "$out/restart/trusted-private-prefix.hbp"
run protected "$py" "$prior/reproduce.py" "$hill" "$out/bin/open_wepp_runner" "$build" "$out/protected"
for day in 1 2; do
    relative=connected-cli/native-days/2026122001/connected-pair/day-$day.json
    run "connected-day-$day" cmp "$prior/fresh-reproduction-01/$relative" "$out/protected/$relative"
    sha256sum "$prior/fresh-reproduction-01/$relative" "$out/protected/$relative" >> "$out/connected.sha256"
done
"$py" "$a/build-record.py" capture "$out/source-after.json"
run source-stable cmp "$out/source-before.json" "$out/source-after.json"
run build-stable cmp "$compiler_record" "$out/build-record.json"
"$py" - "$out" <<'PY_END'
import hashlib, json, sys
from pathlib import Path
out = Path(sys.argv[1])
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
original = out / 'build-record.json'
record = json.loads(original.read_text())
record['original_build_record_sha256'] = sha(original)
for name, item in record['binaries'].items():
    path = out / 'bin' / name
    if sha(path) != item['sha256']:
        raise RuntimeError(f'Changed archive binary: {name}')
    item['build_path'], item['path'] = item['path'], str(path)
if record != json.loads((out / 'execution-record.json').read_text()):
    raise RuntimeError('Release execution record changed')
protected = json.loads((out / 'protected/identity.before.json').read_text())
protected_files = {**record['source_files'], **record['additional_source_files']}
for label, expected_files in [('helper_files', record['workflow_files']), ('fixture_files', protected_files)]:
    if not protected[label] or any(expected_files.get(k) != v for k, v in protected[label].items()):
        raise RuntimeError(f'Unbound protected control inputs: {label}')
material = json.loads((out / 'input-materialization.json').read_text())
expected = {k: v for k, v in material['original'].items() if k not in material['excluded_products']}
actual = {str(p.relative_to(out / 'inputs')): sha(p) for p in (out / 'inputs').rglob('*') if p.is_file()}
if len(actual) != 31 or actual != expected:
    raise RuntimeError('Staged inventory changed during release workflows')
(out / 'execution-verified.json').write_text(json.dumps({
    'execution_record_sha256': sha(out / 'execution-record.json'),
    'inputs_verified': len(actual), 'archived_binary_checksums_verified': True,
}, indent=2) + '\n')
PY_END
