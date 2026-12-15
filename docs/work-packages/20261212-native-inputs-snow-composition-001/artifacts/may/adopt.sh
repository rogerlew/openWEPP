#!/usr/bin/env bash
set -eu
here=$(dirname "$0")
for mode in check apply; do
    cargo run --locked -p openwepp-assurance -- amend adopt-report-source \
        --report native-forest-canopy-phenology-evaluation \
        --path docs/specifications/science-contracts/contracts/SC-PLANT-001.md \
        --if-generation cc7d5c35338dbb4cb52c3d5bf4d277df5c5b7b7cc82ae98d7dd93901af5f948c \
        --"$mode" >"$here/adopt-$mode.json"
    grep -F '"invalidated_authority": []' "$here/adopt-$mode.json"
done
cmp "$here/adopt-check.json" "$here/adopt-apply.json"
