#!/usr/bin/env bash
set -euo pipefail
bash "$(dirname "$0")/../may/setup.sh" "$1"
printf 'schema = "openwepp-rme-may-sunrise-v1"\n' >"$1/case.rme-plant-free"
