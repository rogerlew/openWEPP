#!/usr/bin/env bash
# From checkout root with system GDB, after the paired CLI routes run.
set -euo pipefail
here=$(dirname "$0")
bin=${1:?debug CLI}
out=${2:?fresh result directory}
mkdir "$out"
dir=$(mktemp -d)
cp "$here/../../inputs/summer/20240630/column.grib2" "$here/management.txt" "$dir"
cp -r "$here/extrema" "$dir/"
tail -24 "$here/../june/point.txt" >"$dir/forcing.txt"
printf 'schema = "openwepp-rme-plant-free-v1"\n' >"$dir/case.rme-plant-free"
export RME_INVENTORY="$out/inventory.json"
reader=$here/../hydraulic/read_inventory.py
sha256sum "$bin" "$reader" "$0" "$here/check_packet.gdb" >"$out/identity.sha256"
gdb --version | head -1
gdb -nx -q -batch -ex 'set debuginfod enabled off' -ex 'set may-call-functions off' \
    -x "$here/check_packet.gdb" -ex 'break 03_executor.rs:2523' -ex run \
    -ex "source $reader" -ex continue --args "$bin" --run-dir "$dir" \
    --run-file case.rme-plant-free --output-dir "$dir/out" >"$out/run.log" 2>&1
grep -F 'UnsupportedNativeGroundJoin { source: "native daily publication record" }' "$out/run.log"
grep -F 'exited with code 01' "$out/run.log"
test -z "$(find "$dir/out" -type f)"
test "$(grep -c '^Breakpoint 2, .*run_native_day_spans_hydrology_candidate' "$out/run.log")" = 1
sha256sum -c "$out/identity.sha256"
sha256sum "$RME_INVENTORY"
