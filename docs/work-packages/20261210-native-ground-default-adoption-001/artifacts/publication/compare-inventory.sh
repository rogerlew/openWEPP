#!/usr/bin/env bash
# System GDB reads one local immediately before the executor stores it.
set -euo pipefail
here=$(dirname "$0")
p=docs/work-packages/20261212-native-inputs-snow-composition-001
src=crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs
line=$(grep -nF 'day_frame.native_daily_inventory = Some(Box::new(native_daily_inventory));' "$src" | cut -d: -f1)
[[ $line =~ ^[0-9]+$ ]]
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cp "$p/inputs/summer/20240630/column.grib2" "$p/artifacts/history/management.txt" "$dir"
cp -r "$p/artifacts/history/extrema" "$dir/"
tail -24 "$p/artifacts/june/point.txt" >"$dir/forcing.txt"
printf 'schema = "openwepp-rme-plant-free-v1"\n' >"$dir/case.rme-plant-free"
export RME_INVENTORY="$dir/inventory.json"
sha256sum "$1" "$p/artifacts/hydraulic/read_inventory.py"
gdb -nx -q -batch -ex 'set debuginfod enabled off' -ex 'set may-call-functions off' \
    -ex "break 03_executor.rs:$line" -ex run \
    -ex "source $p/artifacts/hydraulic/read_inventory.py" -ex continue --args "$1" \
    --run-dir "$dir" --run-file case.rme-plant-free --output-dir "$dir/out"
cmp "$here/base-inventory.json" "$RME_INVENTORY"
cmp "$here/native-day.json" "$dir/out/rme-native-daily-result-v1.json"
sha256sum "$RME_INVENTORY"
.venv/bin/python -B "$p/artifacts/hydraulic/audit_inventory.py" "$RME_INVENTORY"
