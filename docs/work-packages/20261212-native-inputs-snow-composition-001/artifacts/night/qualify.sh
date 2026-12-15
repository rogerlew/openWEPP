#!/usr/bin/env bash
# From repo root with .venv, numpy and scipy available.
set -euo pipefail
here=$(dirname "$0")
export OPENBLAS_NUM_THREADS=1
.venv/bin/python -B -c 'import sys, numpy, scipy;print(sys.version,numpy.__version__,scipy.__version__)'
.venv/bin/python -B "$here/sky.py" | diff - "$here/sky.log"
.venv/bin/python -B "$here/tails.py" | diff - "$here/tails.log"
.venv/bin/python -B - "$here" <<'PY'
import sys, re, ast
from pathlib import Path
here=Path(sys.argv[1])
src=Path("crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/coefficients.rs")
def read(path):
    body,=re.findall(r'static NIGHT_SKY: .*? = (\[.*?\n\]);',path.read_text(),flags=re.S)
    return ast.literal_eval(body)
assert read(src)==read(here/'sky.log')
print('All 42 compiled night sky coefficients match the independent projection')
PY
.venv/bin/python -B "$here/reference.py" --check
.venv/bin/python -B "$here/stages.py" | diff - "$here/stages.log"
