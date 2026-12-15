#!/usr/bin/env bash
# Use a disposable copy so the accepted publication evidence remains immutable.
set -euo pipefail
here=$(dirname "$0")
previous=$here/../publication
work=$(mktemp -d "$here/../replay.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cp "$previous"/{run-both.sh,controller.sh,supervise.rs,readback.py,base-inventory.json} "$work/"
bash "$work/run-both.sh"
cmp "$work/native-day.json" "$previous/native-day.json"
bash "$work/controller.sh"
echo 'CLI, supervised and production controller daily bytes match 1b8be61b1.'
