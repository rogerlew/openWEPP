set -euo pipefail
here=$(dirname "$0")
d=$CARGO_TARGET_DIR/debug
out=$(mktemp -d "$TMPDIR/remap.XXXXXXXX")
rustfmt --edition 2021 --check "$here/consumer.rs"
rustc --edition=2021 -Dwarnings "$here/consumer.rs" -L dependency="$d/deps" \
  --extern openwepp_meteorology="$d/libopenwepp_meteorology.rlib" \
  --extern openwepp_runner="$d/libopenwepp_runner.rlib" \
  --extern openwepp_hillslope_orchestrator="$d/libopenwepp_hillslope_orchestrator.rlib" \
  --extern openwepp_unit_boundary="$d/libopenwepp_unit_boundary.rlib" -o "$out/consumer"
sha256sum "$out/consumer" "$here/consumer.rs" "$d/libopenwepp_runner.rlib" "$d/libopenwepp_hillslope_orchestrator.rlib" "$d/libopenwepp_unit_boundary.rlib"
"$out/consumer" "$here/../.." melting >"$here/readback.jsonl"
for mode in cold density; do
    "$out/consumer" "$here/../.." "$mode" >"$here/$mode.jsonl"
done
