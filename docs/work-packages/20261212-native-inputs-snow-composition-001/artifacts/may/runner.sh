#!/usr/bin/env bash
set -euo pipefail
here=$(dirname "$0")
prior=docs/work-packages/20261210-native-ground-default-adoption-001/artifacts/publication
d=$CARGO_TARGET_DIR/debug
exe=$d/openwepp-cli-hill
dir=$(mktemp -d "$TMPDIR/may.XXXXXXXX")
trap 'rm -rf "$dir"' EXIT
bash "$here/setup.sh" "$dir"
tools/dev/heavy cargo build --locked -p openwepp-runner --lib --bin openwepp-cli-hill --bin openwepp-cli-watershed
for file in "$here/caller.rs" "$prior/supervise.rs"; do
    rustfmt --edition 2021 --check "$file"
    rustc --edition=2021 -Dwarnings "$file" -L dependency="$d/deps" \
        --extern openwepp_runner="$d/libopenwepp_runner.rlib" -o "$dir/$(basename "$file" .rs)"
done
sha256sum "$dir/supervise" "$dir/caller" "$exe" "$d/libopenwepp_runner.rlib"
"$dir/caller" "$dir"
args=("$exe" --run-dir "$dir" --run-file case.rme-plant-free --output-dir "$dir/out")
result=rme-may-arrival-v1.json
manifest=openwepp_hillslope_run_manifest.json
if strace -e trace=link,linkat,unlink,unlinkat -e inject=link,linkat:error=EIO:when=2 \
    -o "$dir/trace" "${args[@]}" 2>"$dir/error"; then exit 1; fi
grep -F 'CLIHILL-E-017' "$dir/error"
grep -E 'link(at)?\(.*manifest.*EIO.*INJECTED' "$dir/trace"
test -z "$(find "$dir/out" -mindepth 1)"
"${args[@]}"
"$dir/supervise" "$dir" "$exe"
grep -F '"success": true' "$dir/worker/timing.json"
cmp "$dir/out/$result" "$dir/worker/$result"
test "$(find "$dir/out" -type f|wc -l)" = 2
test ! -e "$dir/worker/rme-native-daily-result-v1.json"
.venv/bin/python -B "$here/vectors.py" "$dir/out/$result"
.venv/bin/python -B "$here/audit.py" "$dir/out/$result" "$dir/out/$manifest" "$dir/worker/manifest.json"
if [[ -f "$here/arrival.json" ]]; then
    cmp "$here/arrival.json" "$dir/out/$result"
else
    cp "$dir/out/$result" "$here/arrival.json"
fi
sha256sum "$dir/out/$result" "$dir/out/$manifest" >"$dir/committed"
if "${args[@]}" 2>"$dir/error"; then exit 1; fi
grep -F 'already exists' "$dir/error"
sha256sum -c "$dir/committed"
mv "$dir/out" "$dir/full"
mkdir "$dir/out"
reject() {
    if "${args[@]}" 2>"$dir/error"; then exit 1; fi
    grep -F "$1" "$dir/error"
    test -z "$(find "$dir/out" -mindepth 1)"
}
for name in column.grib2 forcing.txt management.txt extrema/24-min.grib2; do
    cp "$dir/$name" "$dir/backup"
    echo >>"$dir/$name"
    reject 'Digest'
    mv "$dir/backup" "$dir/$name"
done
echo 'phase = "rain"' >>"$dir/case.rme-plant-free"
reject 'invalid diagnostic selector'
echo 'May Direct prefix, linked caller, CLI, supervisor, closure, late failure, retry and negative controls passed'
