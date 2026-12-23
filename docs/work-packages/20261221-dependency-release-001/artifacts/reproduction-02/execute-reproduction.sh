#!/usr/bin/env bash
# Fixed invocations of the reviewed workflow drivers, on the frozen local candidate.
set -euo pipefail
cd /home/roger/openWEPP-dependency-release-20261223
h=/home/roger/.cache/openwepp/dependency-release-20261223
head=880924111ad84d9f1d748a78218245fe02d51e61
sha256sum "$0" > "$h/reproduction-driver.before.sha256"
date -u +%FT%TZ > "$h/reproduction.start"
finish() {
 local rc=$?
 sha256sum "$0" > "$h/reproduction-driver.after.sha256"
 cmp "$h/reproduction-driver.before.sha256" "$h/reproduction-driver.after.sha256" || rc=1
 date -u +%FT%TZ > "$h/reproduction.end"
 printf '%s\n' "$rc" > "$h/reproduction.exit"
 exit "$rc"
}
trap finish EXIT
old=/home/roger/.cache/openwepp/nwh-20261221-execution/qualified-04
a=docs/work-packages/20261221-native-watershed-handoff-001/artifacts
d=docs/work-packages/20261221-dependency-release-001/artifacts
candidate_target=/tmp/openwepp-dependency-release-20261223-target
fresh_target=/tmp/openwepp-dependency-release-20261223-fresh-target
test "$(git rev-parse HEAD)" = "$head"
git diff --quiet
git diff --cached --quiet
# An expected advisory failure cannot conceal another failed qualification check.
.venv/bin/python - "$h/qualification-02" <<'PY'
import pathlib,sys
p=pathlib.Path(sys.argv[1])
assert (p/'build-record.exit').read_text().strip()=='0'
for f in p.glob('*.exit'):
    assert f.read_text().strip()==('1' if f.stem=='dependencies' else '0'), f
PY
run() {
 local label=$1 rc=0; shift
 printf '%q ' "$@" > "$h/$label.command"
 printf '\n' >> "$h/$label.command"
 date -u +%FT%TZ > "$h/$label.start"
 "$@" > "$h/$label.console" 2>&1 || rc=$?
 date -u +%FT%TZ > "$h/$label.end"
 printf '%s\n' "$rc" > "$h/$label.exit"
 printf '%s exit=%s\n' "$label" "$rc"
 return "$rc"
}
run candidate-workflows env OPENWEPP_TASK_ID=dependency-workflows tools/dev/develop env CARGO_TARGET_DIR="$candidate_target" bash "$a/verify-release.sh" "$h/qualification-02/final-build-record.json" "$h/qualified-04"
test ! -e "$fresh_target"
# Enter the same Nix shell path before changing checkout; use a genuinely empty target.
run fresh-build env OPENWEPP_TASK_ID=dependency-fresh-build tools/dev/develop env CARGO_TARGET_DIR="$fresh_target" bash -euc 'test ! -e "$out/lib"; cd "$1/fresh-checkout"; test "$(git rev-parse HEAD)" = "$2"; test -z "$(git status --porcelain)"; bash "$3/fresh-build.sh" "$1/fresh-build-05"' bash "$h" "$head" "$a"
run fresh-binary-identity .venv/bin/python - "$h" "$fresh_target" <<'PY'
import hashlib,json,pathlib,sys
h,target=map(pathlib.Path,sys.argv[1:])
rows={}
for name in ('openwepp-cli-hill','open_wepp_runner','openwepp-cli-watershed'):
    candidate=h/'qualified-04/bin'/name
    fresh=target/'release'/name
    a=hashlib.sha256(candidate.read_bytes()).hexdigest()
    b=hashlib.sha256(fresh.read_bytes()).hexdigest()
    assert a==b,(name,a,b)
    rows[name]={'candidate_sha256':a,'fresh_sha256':b,'byte_identical':True}
(h/'fresh-binary-identity.json').write_text(json.dumps(rows,indent=2)+'\n')
print(json.dumps(rows,indent=2))
PY
run fresh-workflows env OPENWEPP_TASK_ID=dependency-fresh-workflows tools/dev/develop env CARGO_TARGET_DIR="$fresh_target" bash -euc 'cd "$1/fresh-checkout"; bash "$2/verify-release.sh" "$1/fresh-build-05/final-build-record.json" "$1/fresh-05"' bash "$h" "$a"
run common-qualified env OPENWEPP_TASK_ID=dependency-common-qualified tools/dev/develop env CARGO_TARGET_DIR="$candidate_target" bash "$d/run-common.sh" qualified "$h" "$head"
run common-fresh env OPENWEPP_TASK_ID=dependency-common-fresh tools/dev/develop env CARGO_TARGET_DIR="$fresh_target" bash -euc 'cd "$1/fresh-checkout"; bash "$2/run-common.sh" fresh "$1" "$3"' bash "$h" "$d" "$head"
run comparisons env OPENWEPP_TASK_ID=dependency-comparisons tools/dev/develop env CARGO_TARGET_DIR="$candidate_target" bash "$d/compare-workflows.sh" "$h" "$head" "$old"
