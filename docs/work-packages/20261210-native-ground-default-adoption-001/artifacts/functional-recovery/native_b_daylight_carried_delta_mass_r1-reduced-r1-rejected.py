#!/usr/bin/env python3
"""Independent carried 10/3-s daylight history fold.

This consumes only the root-frozen input/output pair.  It does not import a
producer state, reset a solved history, or use the oracle's reported terminal
history as a seed.
"""
from __future__ import annotations
import argparse
import hashlib
import importlib.util
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ORACLE = HERE / "native_b_daylight_oracle.py"
AGE_INDEX, SNOW_SW_INDEX, LITTER_SW_INDEX = 32, 33, 34

def load_oracle():
    spec = importlib.util.spec_from_file_location("daylight_carried_oracle", ORACLE)
    mod = importlib.util.module_from_spec(spec); sys.modules[spec.name] = mod
    assert spec.loader is not None; spec.loader.exec_module(mod)
    return mod

def gross_fold(first, operands):
    return math.fsum((first, *operands))

def compare_clock(coarse, fine):
    """Original 19 gross values plus separate snow/litter SW; no aggregate swap."""
    if len(coarse) != 21 or len(fine) != 21: raise ValueError("daylight gross cardinality")
    limits = [1e-9, 1e-9] + [1e-6]*19
    return [abs(a-b) <= limit for a,b,limit in zip(coarse, fine, limits, strict=True)]

def bare_prefix(cold, controls, clocks):
    """Carry only input endpoints through the bare prefix, never producer state."""
    first = next((i for i,c in enumerate(clocks) if c["pre_snow"] is not None), None)
    if first is None: raise ValueError("no occupied daylight clock")
    mass = heat = 0.; records = []
    sigma = float(controls[0]["day"]["cold_snow"]["sigma_topo_m"])
    cover = {"fraction":0., "history_kg_m2":0., "prior_drainage_kg_m2":0.,
             "shape_exponent":200./max(10.,sigma), "sigma_topo_m":sigma}
    for clock in range(first):
        receipt = controls[clock]["clock"]["right_endpoint_dry_snow"]
        p = 0. if receipt is None else float(receipt["mass_kg_m2"]); h = 0. if receipt is None else float(receipt["enthalpy_j_m2"])
        cover = cold.advance_cover(cover, mass, p, mass+p, 0.) if p else dict(cover)
        mass, heat = mass+p, heat+h
        records.append({"clock":clock, "scope":"input_only_bare_prefix", "mass_kg_m2":mass,
                        "enthalpy_j_m2":heat, "cover":cover})
    seed = clocks[first]["pre_snow"]
    if seed["mass_kg_m2"] != mass or seed["enthalpy_j_m2"] != heat: raise ValueError("bare prefix seed mismatch")
    return first, mass, heat, cover, records

def run_arm(manifest, step):
    d = load_oracle(); cold = d.accepted_cold(); case = cold.frozen_case(manifest)
    if case.output_path is None: raise ValueError("comparison output binding absent")
    initial, support, controls = cold.extract_v2_control(cold.load_json(case.input_path))
    sink = cold.load_json(case.output_path); clocks = cold.check_v2_cold_sink(sink)
    selected = [x for x in controls if x["day"]["identity"]["day_ordinal"] == sink["sink_id"]["day_ordinal"]]
    if len(selected) != 48: raise ValueError("daylight day bijection")
    first, mass, heat, cover, prefix = bare_prefix(cold, selected, clocks)
    solar, thermal = d.optics().SolarBasis.load(), cold.RawThermalBasis.load(case.thermal_path)
    own = None; cache = {}; gross_operands = []; rows = []
    for ordinal in range(first, 48):
        clock, control = clocks[ordinal], selected[ordinal]
        pre = cold.snow_state(clock["pre_snow"], f"pre snow {ordinal}")
        if pre is None: raise ValueError("unsupported disappearance")
        if own is None:
            column = clock["ground"]["pre_state"]
            own = d.np.r_[mass, heat, column["litter"]["enthalpy_j_m2"],
                [x["enthalpy_j_m2"] for x in column["soil"]], d.np.zeros(19), pre["mass_kg_m2"]*pre["age_days"], 0., 0.]
        hourly, mask, mu = d._radiation(clock, ordinal, cold)
        forcing, _ = cold.forcing_from_v2(initial, control["request"], cover["fraction"], own[0], clock["ground"]["pre_state"])
        before = own.copy()
        terminal, diagnostics = d._integrate(cold, thermal, solar, forcing, own, hourly, mask, mu, ordinal%2, cache, step)
        receipt = clock["endpoint_receipt"]; p = 0. if receipt is None else float(receipt["mass_kg_m2"]); h = 0. if receipt is None else float(receipt["enthalpy_j_m2"])
        frost, sublimation = terminal[13]-before[13], terminal[14]-before[14]
        gross_operands.extend((p, frost, -sublimation))
        own[:33] = cold.apply_right_endpoint(terminal[:33], p, h); own[33:] = terminal[33:]
        cover = cold.advance_cover(cover, before[0], p, own[0], frost)
        gross = (terminal[13:32]-before[13:32]).tolist()+[terminal[33]-before[33],terminal[34]-before[34]]
        rows.append({"clock":ordinal,"scope":"independently_carried_daylight","cover":cover,
            "snow_mass_kg_m2":float(own[0]),"age_moment_kg_day_m2":float(own[AGE_INDEX]),
            "gross":gross,"cumulative_mass_gross_fold_kg_m2":gross_fold(float(pre["mass_kg_m2"]),gross_operands),
            "integration_diagnostics":diagnostics})
    return {"step_s":step,"bare_prefix":prefix,"clocks":rows,"history_tolerance":1e-9}

def main():
    parser=argparse.ArgumentParser(); parser.add_argument("--manifest",type=Path,required=True); args=parser.parse_args()
    before=args.manifest.read_bytes(); coarse,fine=run_arm(args.manifest,10.),run_arm(args.manifest,3.)
    comparisons=[]
    for a,b in zip(coarse["clocks"],fine["clocks"],strict=True):
        delta=a["cover"]["history_kg_m2"]-b["cover"]["history_kg_m2"]
        comparisons.append({"clock":a["clock"],"history_10s_minus_3s":delta,
            "within_frozen_history_tolerance":abs(delta)<=1e-9,
            "gross_refinement":compare_clock(a["gross"],b["gross"])})
    failed=[x for x in comparisons if not x["within_frozen_history_tolerance"] or not all(x["gross_refinement"])]
    if args.manifest.read_bytes()!=before: raise RuntimeError("manifest mutation")
    print(json.dumps({"result":"PASS" if not failed else "FAIL","comparisons":comparisons,
        "first_failure":failed[0] if failed else None,"trajectory":"MANIFEST_GATED"},sort_keys=True))
    raise SystemExit(bool(failed))
if __name__ == "__main__": main()
