#!/usr/bin/env python3
"""R16 clone of the R15 wet/bare continuation with corrected independent seeds."""
from __future__ import annotations
import importlib.util
import sys
from pathlib import Path

HERE=Path(__file__).resolve().parent
SOURCE=HERE/"wet-bare-r15-capture.source.py"
def load():
    spec=importlib.util.spec_from_file_location("wet_bare_r16_base",SOURCE)
    module=importlib.util.module_from_spec(spec)
    if spec.loader is None: raise RuntimeError("R15 clone loader")
    sys.modules[spec.name]=module; spec.loader.exec_module(module); return module
base=load()
base.CONTACT=HERE/"contact-r16-independent-seeds.json"
base.EVENT=HERE/"contact-event-r45-r16-owner-vectors.json"
if __name__ == "__main__": base.main()
