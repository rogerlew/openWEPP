#!/usr/bin/env bash
set -euo pipefail
here=$(dirname "$0")
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
d=$CARGO_TARGET_DIR/debug
rustfmt --edition 2021 --check "$here/direct.rs" "$here/brackets.rs"
tools/dev/heavy cargo build --locked -p openwepp-meteorology -p openwepp-unit-boundary -p openwepp-hillslope-orchestrator --lib
sha256sum "$here/"{direct.rs,brackets.rs,point.txt} "$d/"libopenwepp_{unit_boundary,meteorology,hillslope_orchestrator}.rlib \
    crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs \
    crates/openwepp-meteorology/src/precipitation_caloric.rs
rustc --edition=2021 -Dwarnings "$here/brackets.rs" -L dependency="$d/deps" \
  --extern openwepp_meteorology="$d/libopenwepp_meteorology.rlib" \
  --extern openwepp_unit_boundary="$d/libopenwepp_unit_boundary.rlib" -o "$temp/brackets"
"$temp/brackets" <"$here/point.txt" | tee "$temp/brackets.log"
cmp "$temp/brackets.log" "$here/brackets.log"
rustc --edition=2021 -Dwarnings "$here/direct.rs" -L dependency="$d/deps" \
    --extern openwepp_hillslope_orchestrator="$d/libopenwepp_hillslope_orchestrator.rlib" \
    --extern openwepp_meteorology="$d/libopenwepp_meteorology.rlib" \
    --extern openwepp_unit_boundary="$d/libopenwepp_unit_boundary.rlib" -o "$temp/direct"
{ printf '20240501T00Z %s\n' "$(sha256sum "$here/../../inputs/initial/column.grib2" | cut -d' ' -f1)"
  cat "$here/point.txt"; } >"$temp/input"
"$temp/direct" <"$temp/input"
bash "$here/trace.sh" "$temp/direct" "$temp/input" >"$temp/trace" 2>&1
cat "$temp/trace"
grep -Fx '4 14400.0 0.0036' "$temp/trace"
grep -Fx 'rollback exact' "$temp/trace"
