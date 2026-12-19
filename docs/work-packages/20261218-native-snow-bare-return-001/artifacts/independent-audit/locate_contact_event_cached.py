#!/usr/bin/env python3
"""Diagnostic r45 locator from an input-derived clock-52 cache only."""
from __future__ import annotations
import importlib.util, inspect, io, json, sys
from pathlib import Path
import numpy as np

HERE = Path(__file__).resolve().parent
OLD = HERE.parents[2] / "20261217-native-snow-depletion-001" / "artifacts" / "independent-audit"

def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    if spec.loader is None: raise RuntimeError("frozen loader")
    sys.modules[name] = module; spec.loader.exec_module(module)
    return module

def main(control, thermal, bare, cache_path):
    locator = load("r45_locator", HERE / "locate_contact_event.py")
    cache = json.loads(Path(cache_path).read_text())
    if set(cache) != {"10", "3"}: raise RuntimeError("cached arm inventory")
    base = load("may_independent_reference", OLD / "may_independent_reference.py")
    low = load("may_low_reference", OLD / "may_low_reference.py")
    locator.install_factory(base)
    base.phase.CACHED_PRESTATE = cache
    advance_source = inspect.getsource(base.phase.advance_48_carry)
    extent = 'if first_ordinal < 0 or len(controls) != 48-(first_ordinal % 48): raise PhaseUnsupported("occupied suffix extent")'
    if advance_source.count(extent) != 1: raise RuntimeError("cached advance seam")
    advance_source = advance_source.replace(extent, 'if first_ordinal < 0 or (len(controls) != 1 and len(controls) != 48-(first_ordinal % 48)): raise PhaseUnsupported("occupied suffix extent")')
    exec(advance_source, base.phase.__dict__)
    source = inspect.getsource(base.run)
    custody = 'if sha(control_path) != bare["input_sha256"] or sha(raw) != RAW: raise ValueError("input/raw custody")'
    if source.count(custody) != 1: raise RuntimeError("cached custody seam")
    source = source.replace(custody, 'if sha(control_path) != CACHE_HASHES["control"] or sha(bare_path) != CACHE_HASHES["bare"] or sha(raw) != RAW: raise ValueError("cached input/raw custody")')
    cardinality = 'if len(controls)!=48 or len(bare["rows"]) != 10: raise ValueError("May cardinality")'
    if source.count(cardinality) != 1: raise RuntimeError("cached cardinality seam")
    source = source.replace(cardinality, 'if len(controls)!=96 or len(bare["rows"]) != 10: raise ValueError("two-day cardinality")')
    needle = "            accepted=[]; attempted={}\n"
    injected = '''            cached = CACHE[str(int(cap))]
            cached_cold = np.asarray(cached["cold"], dtype=float)
            if cached_cold.shape != (40,): raise ValueError("cached wet-cold schema")
            cache_cover = dict(cached["cover"])
            cache_column = cached["column"]
            carry = phase.Carry(cached_cold[:35].copy(), float(cached["base_ice_mass_kg_m2"]),
                                cache_cover, float(cache_column["litter"]["liquid_kg_m2"]),
                                float(cache_cover["prior_drainage_kg_m2"]), tuple(), cache_column,
                                dict(initial["native_parameters"]))
            accepted=[]; attempted={}
'''
    if source.count(needle) != 1: raise RuntimeError("cached source seam")
    source = source.replace(needle, injected)
    old = "phase.advance_48_carry(controls[10:],carry,traced,cap)"
    if source.count(old) != 1: raise RuntimeError("cached controls seam")
    source = source.replace(old, "phase.advance_48_carry([controls[52]],carry,traced,cap)")
    source_manifest = json.loads((HERE / "contact-prefix-r4.source.json").read_text())
    namespace = dict(base.__dict__); namespace["CACHE"] = cache
    namespace["CACHE_HASHES"] = {"control": source_manifest["docs/work-packages/20261217-native-snow-restart-001/inputs/two-day-modeled-v2.json"], "bare": source_manifest["docs/work-packages/20261217-native-snow-depletion-001/artifacts/independent-audit/may-bare-prefix-canonical-euler-r13.json"]}
    exec(source, namespace); base.run = namespace["run"]
    captured = io.StringIO(); old_stdout = sys.stdout; sys.stdout = captured
    try: low.main(control, thermal, bare)
    finally: sys.stdout = old_stdout
    result = json.loads(captured.getvalue()); events = {}
    for arm, record in result["arms"].items():
        message = record.get("message", "")
        if "ContactCandidate:" not in message: raise RuntimeError(f"{arm} cached locator failure: {message}")
        events[arm] = json.loads(message.split("ContactCandidate: ", 1)[1])
    events["cache"] = str(cache_path)
    print(json.dumps(events, indent=2, sort_keys=True))

if __name__ == "__main__":
    if len(sys.argv) != 5: raise SystemExit("usage: CACHED_LOCATOR CONTROL THERMAL BARE CACHE")
    main(*sys.argv[1:])
