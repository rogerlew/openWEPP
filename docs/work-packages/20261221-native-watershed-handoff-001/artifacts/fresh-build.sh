#!/usr/bin/env bash
# Run inside tools/dev/develop after selecting an isolated CARGO_TARGET_DIR.
# This builds and records custody; it does not substitute for reproduction.
set -euo pipefail
if [[ $(date -u +%Y%m%d%H%M%S) -ge 20261222003700 ]]; then
 echo 'NOT RUN: owner execution ceiling reached' >&2
 exit 2
fi
out=${1:?new durable build evidence directory}
test -n "${CARGO_TARGET_DIR:-}"
git diff --quiet
git diff --cached --quiet
mkdir "$out"
out=$(cd "$out" && pwd)
driver=docs/work-packages/20261221-native-watershed-handoff-001/artifacts/build-record.py
.venv/bin/python "$driver" capture "$out/source-identity.before.json"
date -u +%FT%TZ > "$out/release.start"
rc=0
tools/dev/heavy cargo build --locked --release -p openwepp-runner \
  --bin openwepp-cli-hill --bin open_wepp_runner --bin openwepp-cli-watershed \
  --message-format=json-render-diagnostics > "$out/release.log" 2>&1 || rc=$?
printf '%s\n' "$rc" > "$out/release.exit"
date -u +%FT%TZ > "$out/release.end"
test "$rc" -eq 0
.venv/bin/python "$driver" capture "$out/source-identity.after.json"
.venv/bin/python "$driver" assemble "$out/source-identity.before.json" \
  "$out/source-identity.after.json" "$out/release.log" "$out/final-build-record.json"
