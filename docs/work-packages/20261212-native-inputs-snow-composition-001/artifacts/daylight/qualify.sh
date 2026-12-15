#!/usr/bin/env bash
set -euo pipefail
here=$(dirname "$0")
export OPENBLAS_NUM_THREADS=1
bash "$here/../sunrise/qualify.sh"
.venv/bin/python -B "$here/optics.py" --check | diff - "$here/optics.log"
.venv/bin/python -B "$here/tails.py" | diff - "$here/tails.log"
.venv/bin/python -B "$here/oracle.py" --check | diff - "$here/oracle.log"
echo 'Three May daylight hours, six cold clocks and deposits four through six reproduced'
