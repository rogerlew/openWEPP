#!/usr/bin/env bash
set -euo pipefail
here=$(dirname "$0")
dir=$(mktemp -d "$TMPDIR/rme-routes.XXXXXXXX")
d=$CARGO_TARGET_DIR/debug
exe=$d/openwepp-cli-hill
if [[ ${1:-} != red ]]; then
    tools/dev/heavy cargo build --locked -p openwepp-runner --lib --bin openwepp-cli-hill
fi
rustfmt --edition 2021 --check "$here/routes.rs"
rustc --edition=2021 -Dwarnings "$here/routes.rs" -L dependency="$d/deps" \
    --extern openwepp_runner="$d/libopenwepp_runner.rlib" -o "$dir/routes"
sha256sum "$dir/routes" "$exe" "$here/routes."{sh,rs} "$d/libopenwepp_runner.rlib"
cp "$here/../../inputs/summer/20240630/column.grib2" "$here/management.txt" "$dir"
cp -r "$here/extrema" "$dir/"
tail -24 "$here/../june/point.txt" >"$dir/forcing.txt"
printf 'schema = "openwepp-rme-plant-free-v1"\n' >"$dir/case.rme-plant-free"
sha256sum "$dir"/*.{txt,grib2,rme-plant-free} "$dir/extrema/"*
ordinary() {
    local rc=0
    "$exe" --run-dir "$dir" --run-file case.rme-plant-free --output-dir "$dir/out" "$@" >"$dir/stdout" 2>"$dir/stderr" || rc=$?
    cat "$dir/stderr"
    test "$rc" = 1
    test ! -s "$dir/stdout"
    test -z "$(find "$dir/out" -type f)"
}
worker() {
    "$dir/routes" "$dir" "$exe"
    cmp "$dir/case.rme-plant-free" "$dir/worker/generated.rme-plant-free"
    cat "$dir/worker/stderr.log" "$dir/worker/timing.json"
    grep -F '"success": false' "$dir/worker/timing.json"
    cmp "$dir/stderr" "$dir/worker/stderr.log"
}
ordinary
if [[ ${1:-} = red ]]; then
    "$dir/routes" "$dir" "$exe"
    exit 1
fi
grep -F 'native daily publication record' "$dir/stderr"
grep -F "RME plant-free ProductionDirect" "$dir/stderr"
worker
ordinary --legacy-sidecar-discovery
grep -F 'legacy sidecar' "$dir/stderr"
echo plants=present >> "$dir/management.txt"
ordinary
grep -F 'ManagementDigest' "$dir/stderr"
worker
echo 'lai = 1' >> "$dir/case.rme-plant-free"
ordinary
grep -F 'selector' "$dir/stderr"
