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
rustfmt --edition 2021 --check "$here/../publication/supervise.rs"
rustc --edition=2021 -Dwarnings "$here/../publication/supervise.rs" -L dependency="$d/deps" \
    --extern openwepp_runner="$d/libopenwepp_runner.rlib" -o "$dir/supervise"
sha256sum "$dir/supervise" "$exe" "$d/libopenwepp_runner.rlib"
src=$here/20220622
rustc --edition=2021 -Dwarnings "$here/caller.rs" -L dependency="$d/deps" \
    --extern openwepp_runner="$d/libopenwepp_runner.rlib" -o "$dir/caller"
cp "$src"/{column.grib2,management.txt} "$dir"
mkdir "$dir/extrema"
cp "$src"/*-*.grib2 "$dir/extrema/"
cp "$src/point.txt" "$dir/forcing.txt"
printf 'schema = "openwepp-rme-pair-v1"\n' >"$dir/case.rme-plant-free"
args=("$exe" --run-dir "$dir" --run-file case.rme-plant-free --output-dir "$dir/out")
line=$(grep -nF 'day_frame.native_daily_inventory = Some(Box::new(native_daily_inventory));' crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs | cut -d: -f1)
[[ $line =~ ^[0-9]+$ ]]
export RME_INVENTORY="$dir/0.json"
reader="$p/artifacts/hydraulic/read_inventory.py"
gdb -nx -q -batch -ex 'set debuginfod enabled off' -ex 'set may-call-functions off' \
    -ex "break 03_executor.rs:$line" -ex run -ex "source $reader" -ex continue \
    -ex "python import os; os.environ['RME_INVENTORY']='$dir/1.json'" \
    -ex "source $reader" -ex continue --args "${args[@]}"
"$dir/supervise" "$dir" "$exe"
grep -F '"success": true' "$dir/worker/timing.json"
mv "$dir/out" "$dir/cli"
"$dir/caller" "$src" "$dir"
digest=$(sha256sum "$dir/midnight.bin" | cut -d' ' -f1)
first=rme-20220622.json
second=rme-native-daily-result-v1.json
fm=rme-20220622.manifest.json
sm=openwepp_hillslope_run_manifest.json
cmp "$dir/out/$first" "$dir/first.json"
cmp "$dir/out/$second" "$dir/continuous.json"
for file in "$first" "$second"; do cmp "$dir/out/$file" "$dir/worker/$file"; done
for file in 0.json 1.json first.json continuous.json; do
    cmp "$dir/$file" "$here/$file"
done
diff -r "$dir/cli" "$dir/out"
mv "$dir/out" "$dir/full"
if strace -e trace=link,linkat,unlink,unlinkat -e inject=link,linkat:error=EIO:when=4 \
    -o "$dir/trace" "${args[@]}" 2>"$dir/error"; then exit 1; fi
grep -F 'CLIHILL-E-017' "$dir/error"
grep -E 'link(at)?\(.*manifest.*EIO.*INJECTED' "$dir/trace"
test "$(find "$dir/out" -mindepth 1 | wc -l)" = 2
cmp "$dir/out/$first" "$dir/first.json"
sha256sum "$dir/out/$first" "$dir/out/$fm" >"$dir/saved"
export RME_INVENTORY="$dir/restored-inventory.json"
gdb -nx -q -batch -ex 'set debuginfod enabled off' -ex 'set may-call-functions off' \
    -ex "break 03_executor.rs:$line" -ex run -ex "source $reader" -ex continue \
    --args "$dir/caller" "$src" "$dir" "$digest"
cmp "$dir/1.json" "$dir/restored-inventory.json"
sha256sum "$dir/1.json" "$dir/restored-inventory.json"
sha256sum -c "$dir/saved"
cmp "$dir/restored.json" "$dir/continuous.json"
cmp "$dir/restored.json" "$dir/out/$second"
sha256sum "$dir/"{first.json,continuous.json,restored.json,midnight.bin}
for file in "$first" "$second"; do cmp "$dir/full/$file" "$dir/out/$file"; done
for file in "$fm" "$sm"; do cmp "$dir/full/$file" "$dir/out/$file"; done
.venv/bin/python -B "$here/readback.py" 0 "$dir/out/$first" "$dir/out/$fm" "$dir/worker/$fm"
.venv/bin/python -B "$here/readback.py" 1 "$dir/out/$second" "$dir/out/$sm" "$dir/worker/manifest.json"

mv "$dir/out" "$dir/committed"
mkdir "$dir/out"
reject() {
    if "${args[@]}" "$@" 2>"$dir/rejection"; then exit 1; fi
    grep -F "$reason" "$dir/rejection"
    test -z "$(find "$dir/out" -mindepth 1)"
}
reason='daily publication paths overlap'
reject --manifest-path "$dir/out/rme-20220622.manifest.json"
reason='ExtremaDigest'
mv "$dir/extrema/48-min.grib2" "$dir/saved-min"
cp "$dir/extrema/24-min.grib2" "$dir/extrema/48-min.grib2"
reject
mv "$dir/saved-min" "$dir/extrema/48-min.grib2"
reason='ForcingDigest'
echo >>"$dir/forcing.txt"
reject
cp "$src/point.txt" "$dir/forcing.txt"
reason='AnalysisDigest'
echo >>"$dir/column.grib2"
reject
echo 'Pair CLI, supervised worker, independent receipt and manifest readback, restart, retry and negative controls passed'
