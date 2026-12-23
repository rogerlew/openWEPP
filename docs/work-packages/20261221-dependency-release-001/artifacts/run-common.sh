#!/usr/bin/env bash
# From a clean published checkout in tools/dev/develop. Same physical job root for both builds.
set -euo pipefail
h=$(realpath -e "${2:?durable execution root}")
expected_commit=${3:?expected execution source commit}
a=docs/work-packages/20261221-native-watershed-handoff-001/artifacts
q="$h/common-05"
name=${1:?qualified or fresh}
case "$name" in qualified|fresh) ;; *) exit 2 ;; esac
case "$name" in
    qualified) build="$h/qualified-04" ;;
    fresh) build="$h/fresh-05" ;;
esac
test ! -e "$q/$name"
test ! -e "$q/run"
test "$(git rev-parse HEAD)" = "$expected_commit"
export PYTHONDONTWRITEBYTECODE=1
py="$PWD/.venv/bin/python"
python_executable=$(readlink -f "$py")
python_store=${python_executable%%/bin/*}
mapfile -t python_zlib < <(nix-store -qR "$python_store" | rg '/[^/]+-zlib-[0-9.]+$')
test "${#python_zlib[@]}" -eq 1
export LD_LIBRARY_PATH="${python_zlib[0]}/lib:${LD_LIBRARY_PATH:-}"
export PATH="$PWD/.venv/bin:$PATH"
check_custody() {
    "$py" "$a/build-record.py" capture "$q/$name.$1.source.json"
    "$py" - "$build" "$q/$name.$1.source.json" "$q/$name.$1.hashes.json" <<'PY'
from pathlib import Path
import hashlib, json, sys
b, snapshot, log = map(Path,sys.argv[1:])
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def load(p): return json.loads(p.read_bytes())
record=load(b/'execution-record.json')
check=load(b/'execution-verified.json')
assert sha(b/'execution-record.json')==check['execution_record_sha256']
assert record['source_stable'] and record['original_build_record_sha256']==sha(b/'build-record.json')
assert all(v==record[k] for k,v in load(snapshot).items() if k!='source_commit')
for name,entry in record['binaries'].items():
    assert str(b/'bin'/name)==entry['path'] and sha(b/'bin'/name)==entry['sha256']
material=load(b/'input-materialization.json')
actual={str(p.relative_to(b/'inputs')):sha(p) for p in sorted((b/'inputs').rglob('*')) if p.is_file()}
assert len(actual)==31 and actual=={k:v for k,v in material['original'].items() if k not in material['excluded_products']}
with log.open('x') as f:
    json.dump({str(p.relative_to(b)):sha(p) for group in ['inputs','bin'] for p in sorted((b/group).rglob('*')) if p.is_file()},f,indent=2)
PY
}
sha256sum "$0" > "$q/$name.driver.before.sha256"
date -u +%FT%TZ > "$q/$name.start"
check_custody before
"$py" "$a/reproduce-watershed.py" "$build/bin/openwepp-cli-watershed" "$build/bin/openwepp-cli-hill" "$build/execution-record.json" "$q/run" --bundle "$build/inputs"
# Check the original manifest paths while live. This is a local consistency check only.
"$py" "$a/qa/independent-reproduction-comparator-v2.py" "$q/run" "$q/run" --out "$q/$name.local.json"
check_custody after
cmp "$q/$name.before.source.json" "$q/$name.after.source.json"
cmp "$q/$name.before.hashes.json" "$q/$name.after.hashes.json"
"$py" - "$q" "$name" <<'PY'
from pathlib import Path
import json,sys,hashlib
root=Path(sys.argv[1])
name=sys.argv[2]
def snapshot(p):
    entries=sorted(p.rglob('*'))
    assert not any(x.is_symlink() for x in entries)
    return {str(x.relative_to(p)):hashlib.sha256(x.read_bytes()).hexdigest() for x in entries if x.is_file()}
original=root/'run'
archive=root/name
data=snapshot(original)
assert data and not archive.exists() and not archive.is_symlink()
with (root/(name+'.sha256.json')).open('x') as f:json.dump(data,f,indent=2)
original.rename(archive)
assert snapshot(archive)==data
print('Immutable files checked before/after relocation',len(data))
PY
sha256sum "$0" > "$q/$name.driver.after.sha256"
cmp "$q/$name.driver.before.sha256" "$q/$name.driver.after.sha256"
date -u +%FT%TZ > "$q/$name.end"
