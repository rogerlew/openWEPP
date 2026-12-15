#!/usr/bin/env bash
# Offline verification from the archived point values. Run at repository root.
set -euo pipefail
here=$(dirname "$0")
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
.venv/bin/python "$here/recheck.py" > "$temp/sunset"
diff -u "$here/recheck.log" "$temp/sunset"
while read -r _ _ item; do
    day=${item%-*}
    lag=$((10#${item#*-}))
    .venv/bin/python "$here/precip.py" "$day" "$lag"
done < <(grep '^initial candidate ' "$temp/sunset") > "$temp/precip"
diff -u "$here/precip.log" "$temp/precip"
tail -5 "$temp/sunset"
cat "$temp/precip"
