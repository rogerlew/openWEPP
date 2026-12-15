#!/usr/bin/env bash
# Fail the manifest link after successful creation of the daily result.
set -euo pipefail
p=docs/work-packages/20261212-native-inputs-snow-composition-001
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cp "$p/inputs/summer/20240630/column.grib2" "$p/artifacts/history/management.txt" "$dir"
cp -r "$p/artifacts/history/extrema" "$dir/"
tail -24 "$p/artifacts/june/point.txt" >"$dir/forcing.txt"
printf 'schema = "openwepp-rme-plant-free-v1"\n' >"$dir/case.rme-plant-free"
args=("$1" --run-dir "$dir" --run-file case.rme-plant-free --output-dir "$dir/out")
sha256sum "$1"
if strace -e trace=link,linkat,unlink,unlinkat -e inject=link,linkat:error=EIO:when=2 \
   -o "$dir/trace" "${args[@]}" 2>"$dir/error"; then exit 1; fi
cat "$dir/error" "$dir/trace"
grep -F 'CLIHILL-E-017' "$dir/error"
grep -E 'link(at)?\(.*rme-native-daily-result-v1.json".*= 0' "$dir/trace"
grep -E 'link(at)?\(.*manifest.*EIO.*INJECTED' "$dir/trace"
test -z "$(find "$dir/out" -mindepth 1)"
"${args[@]}"
cmp "$dir/out/rme-native-daily-result-v1.json" "$(dirname "$0")/native-day.json"
.venv/bin/python -B "$(dirname "$0")/readback.py" "$dir/out/rme-native-daily-result-v1.json" "$dir/out/openwepp_hillslope_run_manifest.json"
echo 'Late manifest failure left an empty output directory and retry succeeded'
