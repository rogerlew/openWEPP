#!/usr/bin/env bash
# Execute the caller's command once; record evidence, not acceptance.
set -u
capture_out=${1:?new evidence directory required}
shift
[ "$#" -gt 0 ] || exit 2
mkdir "$capture_out" || exit 2
capture_out=$(cd "$capture_out" && pwd)
pwd > "$capture_out/cwd"
snapshot() {
 local side=$1
 git rev-parse HEAD > "$capture_out/head.$side"
 git diff --binary HEAD -- crates tests Cargo.toml Cargo.lock docs/specifications > "$capture_out/source.$side.patch"
 git ls-files --others --exclude-standard -- crates tests > "$capture_out/untracked.$side"
 git ls-files --others --exclude-standard -z -- crates tests | xargs -0 -r sha256sum > "$capture_out/untracked-content.$side.sha256"
 sha256sum crates/openwepp-hillslope-orchestrator/src/native_ground.rs > "$capture_out/native-ground.$side.sha256"
}
snapshot before
printf '%q ' "$@" > "$capture_out/command"
printf '\n' >> "$capture_out/command"
date -u +%FT%TZ > "$capture_out/start"
capture_rc=0
"$@" > "$capture_out/output.log" 2>&1 || capture_rc=$?
date -u +%FT%TZ > "$capture_out/end"
printf '%s\n' "$capture_rc" > "$capture_out/exit"
snapshot after
capture_stable=yes
cmp -s "$capture_out/head.before" "$capture_out/head.after" || capture_stable=no
cmp -s "$capture_out/source.before.patch" "$capture_out/source.after.patch" || capture_stable=no
cmp -s "$capture_out/untracked.before" "$capture_out/untracked.after" || capture_stable=no
cmp -s "$capture_out/untracked-content.before.sha256" "$capture_out/untracked-content.after.sha256" || capture_stable=no
cmp -s "$capture_out/native-ground.before.sha256" "$capture_out/native-ground.after.sha256" || capture_stable=no
printf '%s\n' "$capture_stable" > "$capture_out/source-stable"
printf 'command exit=%s; source stable=%s; evidence=%s\n' "$capture_rc" "$capture_stable" "$capture_out"
tail -n 8 "$capture_out/output.log"
exit "$capture_rc"
