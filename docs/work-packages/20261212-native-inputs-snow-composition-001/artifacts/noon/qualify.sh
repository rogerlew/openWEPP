#!/usr/bin/env bash
set -euo pipefail
here=$(dirname "$0")
export OPENBLAS_NUM_THREADS=1
bash "$here/../six/qualify.sh"
.venv/bin/python -B "$here/sky.py" --check | diff - "$here/sky.log"
.venv/bin/python -B "$here/tails.py" | diff - "$here/tails.log"
.venv/bin/python -B "$here/oracle.py" --check | diff - "$here/oracle.log"
echo 'All six dark skies, band limits and twelve independent clock solutions reproduced'
