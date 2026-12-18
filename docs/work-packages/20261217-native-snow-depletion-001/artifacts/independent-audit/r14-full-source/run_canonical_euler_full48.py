#!/usr/bin/env python3
"""Write the existing independent low-support full48 result for canonical bare input."""
from __future__ import annotations
from contextlib import redirect_stdout
from pathlib import Path
import sys
import may_low_reference

if len(sys.argv) != 5:
    raise SystemExit("usage: CONTROL THERMAL CANONICAL_BARE OUTPUT")
with Path(sys.argv[4]).open("w") as output, redirect_stdout(output):
    may_low_reference.main(*sys.argv[1:4])
