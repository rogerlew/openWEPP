#!/usr/bin/env bash
set -eu
here=$(dirname "$0")
for mode in check apply; do
    cargo run --locked -p openwepp-assurance -- amend adopt-report-source \
        --report native-forest-canopy-phenology-evaluation \
        --path docs/specifications/science-contracts/contracts/SC-PLANT-001.md \
        --if-generation 63eee2b11ffe68058ad2445ea3502d2d9e55b7f7cbf61cb97a74524b352c1c2a \
        --"$mode" >"$here/adopt-$mode.json"
    grep -F '"invalidated_authority": []' "$here/adopt-$mode.json"
done
cmp "$here/adopt-check.json" "$here/adopt-apply.json"
