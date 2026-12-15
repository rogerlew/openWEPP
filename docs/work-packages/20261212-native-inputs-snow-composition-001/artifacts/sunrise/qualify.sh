#!/usr/bin/env bash
set -euo pipefail
here=$(dirname "$0")
export OPENBLAS_NUM_THREADS=1
bash "$here/../noon/qualify.sh"
.venv/bin/python -B "$here/optics.py" --check | diff - "$here/optics.log"
.venv/bin/python -B "$here/tails.py" | diff - "$here/tails.log"
.venv/bin/python -B "$here/oracle.py" --check | diff - "$here/oracle.log"
echo 'May daylight, two optical receivers and independent third deposition reproduced'
