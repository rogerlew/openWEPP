#!/usr/bin/env python3
"""R2 corrects the validation-root path for composed raw folds."""
from __future__ import annotations
import importlib.util, sys
from pathlib import Path
HERE=Path(__file__).resolve().parent; R1=HERE/'compose-ownerwise-full96.source.py'
def load():
 spec=importlib.util.spec_from_file_location('ownerfold_r1',R1)
 if spec is None or spec.loader is None: raise RuntimeError('ownerfold R2 loader')
 m=importlib.util.module_from_spec(spec);sys.modules[spec.name]=m;spec.loader.exec_module(m);return m
r1=load(); r1.OWN=HERE.parents[2]/'artifacts/validation/r16-owner-operands-arm{}.json'
if __name__=='__main__': r1.main()
