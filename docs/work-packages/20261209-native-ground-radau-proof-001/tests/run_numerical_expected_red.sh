#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
repo=$(git -C "$root" rev-parse --show-toplevel)
log="$root/artifacts/numerical-expected-red-scaffold-repair-v4.log"
if "$repo/tools/dev/develop" cargo test --manifest-path "$root/prototype/Cargo.toml" --test numerical_expected_red >"$log" 2>&1; then
  echo "unexpected green: numerical skeleton did not remain expected-red" >&2
  exit 1
fi
rg -q 'expected-red: .*intentionally unimplemented' "$log"
echo "EXPECTED_RED: compilable numerical tests reached typed Unimplemented bodies (see $log)"
