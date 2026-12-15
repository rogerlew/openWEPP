#!/usr/bin/env bash
set -eu
here=$(dirname "$0")
for mode in check apply; do
    cargo run --locked -p openwepp-assurance -- amend adopt-report-source \
        --report native-forest-canopy-phenology-evaluation \
        --path docs/specifications/science-contracts/contracts/SC-PLANT-001.md \
        --if-generation 9a4f6fd4f2ec8213c073719b42dbeed29e8956e80b3d8191b27b858dd9365956 \
        --"$mode" >"$here/adopt-$mode.json"
    grep -F '"invalidated_authority": []' "$here/adopt-$mode.json"
done
cmp "$here/adopt-check.json" "$here/adopt-apply.json"
