#!/usr/bin/env bash
# Fixed cross-build comparisons; record source custody and every command result.
# Run inside the candidate's pinned shell after both complete workflow runs.
set -euo pipefail
h=$(realpath -e "${1:?durable execution root}")
expected_commit=${2:?expected source commit}
old=$(realpath -e "${3:?retained old qualification root}")
a=docs/work-packages/20261221-dependency-release-001/artifacts
legacy=docs/work-packages/20261221-native-watershed-handoff-001/artifacts
test "$(git rev-parse HEAD)" = "$expected_commit"
git diff --quiet
git diff --cached --quiet
out=$h/comparisons
mkdir "$out"
export PYTHONDONTWRITEBYTECODE=1
py=$PWD/.venv/bin/python
python_executable=$(readlink -f "$py")
python_store=${python_executable%%/bin/*}
mapfile -t python_zlib < <(nix-store -qR "$python_store" | rg '/[^/]+-zlib-[0-9.]+$')
test "${#python_zlib[@]}" -eq 1
export LD_LIBRARY_PATH="${python_zlib[0]}/lib:${LD_LIBRARY_PATH:-}"
export PATH="$PWD/.venv/bin:$PATH"
capture() {
 "$py" - "$a" "$legacy" "$h" "$old" "$1" <<'PY'
import hashlib,json,subprocess,sys
from pathlib import Path
a,legacy,h,old,output=map(Path,sys.argv[1:])
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
paths=set()
for root in (a,legacy,legacy/'qa',legacy/'reproduction-05',h):
 paths.update(p for p in root.iterdir() if p.is_file() and p.suffix in {'.py','.sh','.rs'})
paths.add(legacy/'reviews-13/compare-protected.py')
for name in ('same-path-check.py','same-path-check-v3.py'):
 if sha(h/name)!=sha(legacy/'reproduction-05'/name):
  raise RuntimeError('External comparison driver differs from reviewed original: '+name)
baseline=json.loads((a/'baseline-workflow-controls.json').read_text())
if str(old)!=baseline['old_qualified_execution_root']:
 raise RuntimeError('Old qualification root differs from frozen baseline')
for name,expected in baseline['old_parquet_files'].items():
 if sha(old/name)!=expected:raise RuntimeError('Old output changed: '+name)
with output.open('x') as f:
 json.dump({'source_commit':subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),
            'scripts':{str(p.resolve()):sha(p) for p in sorted(paths)},
            'old_outputs':baseline['old_parquet_files']},f,indent=2)
 f.write('\n')
PY
}
capture "$out/inputs.before.json"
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
 if [ "$rc" -ne 0 ]; then failed=1; fi
}
check old-public "$py" "$a/compare-public.py" "$legacy/qa" "$old" "$h/qualified-04" "$out/old-public.json"
check fresh-public "$py" "$a/compare-public.py" "$legacy/qa" "$h/qualified-04" "$h/fresh-05" "$out/fresh-public.json"
check protected "$py" "$legacy/reviews-13/compare-protected.py" "$h/qualified-04" "$h/fresh-05"
check structural "$py" "$h/same-path-check-v3.py" "$legacy/qa" "$h/common-05" "$out/structural.json"
check challenges "$py" "$a/challenge-comparison.py" "$h" "$legacy/qa" "$old"
capture "$out/inputs.after.json"
check source-freeze cmp "$out/inputs.before.json" "$out/inputs.after.json"
check tracked-freeze git diff --exit-code HEAD
exit "$failed"
