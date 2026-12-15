#!/usr/bin/env bash
set -eu
here=$(dirname "$0")
for mode in check apply; do
    cargo run --locked -p openwepp-assurance -- amend adopt-report-source \
        --report native-forest-canopy-phenology-evaluation \
        --path docs/specifications/science-contracts/contracts/SC-PLANT-001.md \
        --if-generation 4c9522a7560fb968048de1c39dcab646bded38d24e554043ef196425c1081931 \
        --"$mode" >"$here/adopt-$mode.json"
    grep -F '"invalidated_authority": []' "$here/adopt-$mode.json"
done
cmp "$here/adopt-check.json" "$here/adopt-apply.json"
