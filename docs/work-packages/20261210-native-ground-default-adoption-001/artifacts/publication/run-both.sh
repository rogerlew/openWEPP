#!/usr/bin/env bash
# Run from the repository root in tools/dev/develop.
set -euo pipefail
here=$(dirname "$0")
p=docs/work-packages/20261212-native-inputs-snow-composition-001
dir=$(mktemp -d "$TMPDIR/publication.XXXXXXXX")
trap 'rm -rf "$dir"' EXIT
d=$CARGO_TARGET_DIR/debug
exe=$d/openwepp-cli-hill
tools/dev/heavy cargo build --locked -p openwepp-runner --lib --bin openwepp-cli-hill --bin openwepp-cli-watershed
rustfmt --edition 2021 --check "$here/supervise.rs"
rustc --edition=2021 -Dwarnings "$here/supervise.rs" -L dependency="$d/deps" \
    --extern openwepp_runner="$d/libopenwepp_runner.rlib" -o "$dir/supervise"
sha256sum "$dir/supervise" "$exe" "$d/libopenwepp_runner.rlib"
cp "$p/inputs/summer/20240630/column.grib2" "$p/artifacts/history/management.txt" "$dir"
cp -r "$p/artifacts/history/extrema" "$dir/"
tail -24 "$p/artifacts/june/point.txt" >"$dir/forcing.txt"
printf 'schema = "openwepp-rme-plant-free-v1"\n' >"$dir/case.rme-plant-free"
ordinary() {
    "$exe" --run-dir "$dir" --run-file case.rme-plant-free --output-dir "$dir/out" "$@"
}
ordinary
"$dir/supervise" "$dir" "$exe"
cmp "$dir/case.rme-plant-free" "$dir/worker/generated.rme-plant-free"
grep -F '"success": true' "$dir/worker/timing.json"
result=rme-native-daily-result-v1.json
manifest=openwepp_hillslope_run_manifest.json
cmp "$dir/out/$result" "$dir/worker/$result"
test "$(find "$dir/out" -type f | wc -l)" = 2
.venv/bin/python -B "$here/readback.py" "$dir/out/$result" "$dir/out/$manifest" "$dir/worker/manifest.json"
cp "$dir/out/$result" "$here/native-day.json"
cp "$dir/out/$manifest" "$here/ordinary.json"
cp "$dir/worker/manifest.json" "$here/worker.json"
"$dir/supervise" "$dir" "$exe" collision
cmp "$dir/worker/$result" "$here/native-day.json"
cmp "$dir/worker/manifest.json" "$here/worker.json"
reject() {
    if ordinary "$@" 2>"$dir/error"; then echo 'expected rejection'; exit 1; fi
    cat "$dir/error"
}
reject
cmp "$dir/out/$result" "$here/native-day.json"
cmp "$dir/out/$manifest" "$here/ordinary.json"
mv "$dir/out" "$dir/first"
mkdir "$dir/out"
ln -s "$dir/first/$result" "$dir/out/$result"
reject
test -L "$dir/out/$result"
cmp "$dir/first/$result" "$here/native-day.json"
test ! -e "$dir/out/$manifest"
mv "$dir/out" "$dir/link"
mkdir "$dir/out"
printf 'preserve\n' >"$dir/out/$manifest"
reject
grep -Fx preserve "$dir/out/$manifest"
test ! -e "$dir/out/$result"
mv "$dir/out" "$dir/collision"
mkdir "$dir/out"
reject --manifest-path "$dir/nonexistent/child/manifest.json"
test -z "$(find "$dir/out" -mindepth 1)"
reject --manifest-path "$dir/out/$result"
ln -s "$dir/out" "$dir/alias"
reject --manifest-path "$dir/alias/.$result.rme-stage"
grep -Ei "colli|alias|distinct|overlap|duplicat" "$dir/error"
reject --manifest-path "$dir/out/.$result.rme-stage"
grep -Ei "colli|alias|distinct|overlap|duplicat" "$dir/error"
test -z "$(find "$dir/out" -mindepth 1)"
reject --legacy-sidecar-discovery
grep -F 'legacy sidecar' "$dir/error"
echo plants=present >> "$dir/management.txt"
reject
grep -F 'ManagementDigest' "$dir/error"
mv "$dir/worker" "$dir/completed"
"$dir/supervise" "$dir" "$exe" reject
grep -F 'ManagementDigest' "$dir/worker/stderr.log"
test ! -e "$dir/worker/$result"
echo 'lai = 1' >> "$dir/case.rme-plant-free"
reject
grep -F 'selector' "$dir/error"
test -z "$(find "$dir/out" -mindepth 1)"
echo 'Both routes, native daily readback, collisions and typed failure controls passed'
