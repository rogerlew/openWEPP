#!/usr/bin/env bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
a=docs/work-packages/20261212-native-inputs-snow-composition-001/artifacts
.venv/bin/python "$a/june/point.py" | diff - "$a/june/point.txt"
tail -24 "$a/june/point.txt" | diff - crates/openwepp-runner/src/hillslope/tests03/rme_june.txt
.venv/bin/python "$a/hydraulic/reference.py" | diff - "$a/hydraulic/reference.log"
rustfmt --edition 2021 --check crates/openwepp-runner/src/hillslope/tests03/rme.rs
