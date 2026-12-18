#!/usr/bin/env python3
"""Extend the retained input-only low-support reference across a second day.

The retained reference owns the material/phase equations. This wrapper only
adds the explicit day boundary: it carries its own day-one `Carry` into the
second 48-clock block. It does not read a checkpoint, runtime frame, CLI
output, or publication file.
"""
from __future__ import annotations
import hashlib
import importlib.util
import inspect
import io
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
OLD = HERE.parents[2] / "20261217-native-snow-depletion-001" / "artifacts" / "independent-audit"
BASE_PATH = OLD / "may_independent_reference.py"
LOW_PATH = OLD / "may_low_reference.py"

def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()

def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module

def main(control: str, thermal: str, bare: str) -> None:
    sys.path.insert(0, str(OLD))
    base = load("may_independent_reference", BASE_PATH)
    low = load("may_low_reference", LOW_PATH)
    source = inspect.getsource(base.run)
    replacements = {
        'if sha(control_path) != bare["input_sha256"] or sha(raw) != RAW: raise ValueError("input/raw custody")': 'if sha(raw) != RAW: raise ValueError("raw custody")',
        'if len(controls)!=48 or len(bare["rows"]) != 10: raise ValueError("May cardinality")': 'if len(controls)!=96 or len(bare["rows"]) != 10: raise ValueError("two-day cardinality")',
        'current,rows=phase.advance_48_carry(controls[10:],carry,traced,cap)': 'current,rows=phase.advance_48_carry(controls[10:48],carry,traced,cap)',
    }
    for old, new in replacements.items():
        if source.count(old) != 1:
            raise RuntimeError("frozen-source transformation mismatch")
        source = source.replace(old, new)
    namespace = dict(base.__dict__)
    exec(source, namespace)
    base.run = namespace["run"]
    original_advance = base.phase.advance_48_carry
    controls = base.daylight.extract_v2_control(base.json.loads(Path(control).read_text()))[2]
    second_day = controls[48:]
    if len(second_day) != 48 or int(second_day[0]["clock"]["clock_ordinal"]) != 48:
        raise ValueError("second-day independent clock partition")
    def two_day_advance(first, carry, cold_or_phase, cap):
        if len(first) != 38 or int(first[0]["clock"]["clock_ordinal"]) != 10:
            raise ValueError("first occupied suffix partition")
        day_one, rows_one = original_advance(first, carry, cold_or_phase, cap)
        day_two, rows_two = original_advance(second_day, day_one, cold_or_phase, cap)
        return day_two, rows_one + rows_two
    base.phase.advance_48_carry = two_day_advance
    rejections = []
    original_fluxes = low.CompositeThermal.fluxes
    def observed_fluxes(self, m, cover, snow, litter, lw):
        valid = 0. < cover <= .1 and 1. < m <= 11. and 265. <= snow < base.phase.TF and 265. <= litter <= 320.
        if not valid:
            rejections.append({"covered_mass_kg_m2": m, "cover_fraction": cover,
                               "snow_temperature_k": snow, "litter_temperature_k": litter,
                               "longwave_down_w_m2": lw,
                               "mass_in_domain": 1. < m <= 11.,
                               "cover_in_domain": 0. < cover <= .1,
                               "snow_temperature_in_domain": 265. <= snow < base.phase.TF,
                               "litter_temperature_in_domain": 265. <= litter <= 320.})
        return original_fluxes(self, m, cover, snow, litter, lw)
    low.CompositeThermal.fluxes = observed_fluxes
    try:
        captured = io.StringIO()
        previous_stdout = sys.stdout
        sys.stdout = captured
        try:
            low.main(control, thermal, bare)
        finally:
            sys.stdout = previous_stdout
        result = json.loads(captured.getvalue())
        result["composite_domain_rejections"] = rejections
        print(json.dumps(result, indent=2, sort_keys=True))
    finally:
        base.phase.advance_48_carry = original_advance
        low.CompositeThermal.fluxes = original_fluxes

if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit("usage: two_day_carried_reference.py CONTROL THERMAL BARE")
    main(*sys.argv[1:])
