#!/usr/bin/env bash
# Explicit replay only: this script does not build or alter the retained source.
set -euo pipefail
unset RUST_MIN_STACK
ulimit -c 0
export OPENWEPP_B01_SOURCE_SHA256=e2a91400b7abd5091a4f50f550dcefd5f1eacfc2797543ca333a8998762c3795
exec /workdir/.cache/openwepp/targets/openWEPP-ecohydrology-restart-d1406a8cb26b/debug/ecohydrology-restart-diagnostic
