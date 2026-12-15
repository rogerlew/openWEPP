#!/usr/bin/env bash
# Execute from the repository root with the pinned Python environment available.
set -euo pipefail
here=$(dirname "$0")
export OPENBLAS_NUM_THREADS=1
bash "$here/../night/qualify.sh"
.venv/bin/python -B "$here/oracle.py" --check | diff - "$here/oracle.log"
.venv/bin/python -B "$here/screen.py" | diff - "$here/forward.log"
echo 'Second interval, independent dry source and conditional forward reference reproduced'
