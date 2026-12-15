#!/usr/bin/env bash
set -euo pipefail
here=$(dirname "$0")
p=docs/work-packages/20261212-native-inputs-snow-composition-001
dir=$(mktemp -d "$TMPDIR/plan.XXXXXXXX")
trap 'rm -rf "$dir"' EXIT
d=$CARGO_TARGET_DIR/debug
cp -L tests/fixtures/watershed/p102-sediment-active/runs/* "$dir/"
sed -i 's/H1.source.run/case.rme-plant-free/' "$dir/case.run"
cp "$p/inputs/summer/20240630/column.grib2" "$p/artifacts/history/management.txt" "$dir"
cp -r "$p/artifacts/history/extrema" "$dir/"
tail -24 "$p/artifacts/june/point.txt" >"$dir/forcing.txt"
printf 'schema = "openwepp-rme-plant-free-v1"\n' >"$dir/case.rme-plant-free"
sha256sum "$d/openwepp-cli-watershed" "$d/openwepp-cli-hill"
if "$d/openwepp-cli-watershed" --run-dir "$dir" --run-file case.run --output-dir "$dir/out" \
    --jobs 1 --policy compat --hillslope-binary "$d/openwepp-cli-hill" >"$dir/stdout" 2>"$dir/error"; then
    echo 'Unexpected watershed routing success'
    exit 1
fi
cat "$dir/error"
job="$dir/out/hillslope-jobs/H1"
grep -F 'CLIWAT-E-045' "$dir/error"
grep -F '"success": true' "$job/H1.timing.json"
test ! -e "$job/H1.hbp"
cmp "$job/rme-native-daily-result-v1.json" "$here/native-day.json"
.venv/bin/python -B "$here/readback.py" "$job/rme-native-daily-result-v1.json" "$job/H1.manifest.json"
