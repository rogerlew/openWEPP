#!/usr/bin/env bash
# Run from repo root with the pinned ecCodes environment on PYTHONPATH.
set -euo pipefail
here=$(dirname "$0")
work=$(mktemp -d "$here/../spatial-replay.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
tar xzf "$here/cache.tar.gz" -C "$work"
cp "$here"/*.py "$work"
ln -s "$(realpath "$here/20220622")" "$work/20220622"
py=(.venv/bin/python -B)
mapfile -t dates < <(find "$work/cache" -name '*.json' -printf '%f\n' | cut -d- -f2 | sort -u)
test "${#dates[@]}" = 17
"${py[@]}" "$work/screen.py" "${dates[@]}" | diff "$here/spatial-screen.log" -
"${py[@]}" "$work/test_screen.py"
"${py[@]}" "$work/column.py" 20220622 | diff "$here/column.log" -
"${py[@]}" "$work/hours.py" 20220622 | diff "$here/hours.log" -
"${py[@]}" "$here/vectors.py"
for day in 0 1; do
    "${py[@]}" "$here/audit_pair.py" "$day" | diff "$here/audit-$day.log" -
done
echo 'Source replay, exact rates, binary64 conversion, ten layers and two daily inventories passed'
