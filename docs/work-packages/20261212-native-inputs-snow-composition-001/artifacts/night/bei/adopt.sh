#!/usr/bin/env bash
set -eu
here=$(dirname "$0")
for mode in check apply; do
    cargo run --locked -p openwepp-assurance -- amend adopt-report-source \
        --report native-forest-canopy-phenology-evaluation \
        --path docs/specifications/science-contracts/contracts/SC-PLANT-001.md \
        --if-generation f3520e7d8eb95a58b8e04c43c98520dcc1faed0bd98f4a5d84c8e3c4be8c3acf \
        --"$mode" >"$here/adopt-$mode.json"
    grep -F '"invalidated_authority": []' "$here/adopt-$mode.json"
done
cmp "$here/adopt-check.json" "$here/adopt-apply.json"
