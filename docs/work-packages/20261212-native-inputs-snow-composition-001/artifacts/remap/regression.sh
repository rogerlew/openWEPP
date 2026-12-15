set -euo pipefail
here=$(dirname "$0")
out=$(mktemp -d "$TMPDIR/remap-regression.XXXXXXXX")
trap 'rm -rf "$out"' EXIT
d=$CARGO_TARGET_DIR/debug
rustc --edition=2021 -Dwarnings "$here/../carry/consumer.rs" -L dependency="$d/deps" \
  --extern openwepp_meteorology="$d/libopenwepp_meteorology.rlib" \
  --extern openwepp_runner="$d/libopenwepp_runner.rlib" \
  --extern openwepp_hillslope_orchestrator="$d/libopenwepp_hillslope_orchestrator.rlib" \
  --extern openwepp_unit_boundary="$d/libopenwepp_unit_boundary.rlib" -o "$out/consumer"
for test in nominal 265.025 273.149; do
    name="bracket-$test"
    if [[ $test == nominal ]]; then name=readback; fi
    "$out/consumer" "$here/../.." "$test" >"$out/test.jsonl"
    cmp "$out/test.jsonl" "$here/../carry/$name.jsonl"
    echo "$name identical"
done
