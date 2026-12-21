#!/usr/bin/env bash
# Run inside tools/dev/develop, using the qualified release dependency directory.
set -euo pipefail
deps=${1:?release deps directory}
out=${2:?output executable}
meteorology=$(rg --files "$deps" | rg '/libopenwepp_meteorology-[^.]+\.rlib$')
units=$(rg --files "$deps" | rg '/libopenwepp_unit_boundary-[^.]+\.rlib$')
json=$(rg --files "$deps" | rg '/libserde_json-[^.]+\.rlib$')
rustc --edition=2021 -C opt-level=3 -C lto=thin "$(dirname "$0")/rain-producer.rs" -L dependency="$deps" --extern openwepp_meteorology="$meteorology" --extern openwepp_unit_boundary="$units" --extern serde_json="$json" -o "$out"
