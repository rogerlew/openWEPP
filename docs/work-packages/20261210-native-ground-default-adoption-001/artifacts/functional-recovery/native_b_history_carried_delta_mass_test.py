#!/usr/bin/env python3
"""Focused independent gross-fold diagnostic check; no oracle integration."""
import importlib.util
import sys
from pathlib import Path


HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("delta_mass_wrapper", HERE / "native_b_history_carried_delta_mass_r1.py")
wrapper = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = wrapper
assert spec.loader is not None
spec.loader.exec_module(wrapper)

first_mass = 20.0
operands = [1.0, .25, -.5, .75, .125, -.125]
fold = wrapper.cumulative_gross_fold(first_mass, operands)
assert fold == 21.5
solved_mass = 21.5000000000003
discrepancy = solved_mass - fold
assert discrepancy != 0.0
assert wrapper.cumulative_gross_fold(first_mass, operands) == fold
print(f"PASS: independent cumulative fold={fold!r}; retained solved-minus-fold discrepancy={discrepancy!r}")
