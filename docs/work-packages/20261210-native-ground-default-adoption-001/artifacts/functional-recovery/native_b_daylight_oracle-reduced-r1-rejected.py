#!/usr/bin/env python3
"""Manifest-gated independent NG39 daylight oracle.

Cold custody, PC5, hydraulic posting and ground folds remain delegated to the
accepted immutable oracle.  This layer adds only the 35-state solar extension.
"""
from __future__ import annotations
import argparse
import hashlib
import importlib.util
import json
import math
import sys
from pathlib import Path

import numpy as np
from scipy.integrate import solve_ivp

HERE = Path(__file__).resolve().parent
COLD = HERE / "native_b_oracle.py"
COLD_SHA256 = "f3b5d205725aeccbcfc5c8d9a9a93e10972115d45b7ec6d36c9d8a8e566afc94"
CONTROL = HERE / "native-b-daylight-control-r1" / "native-b-daylight-control-v2-r2.json"
CONTROL_SHA256 = "366715485fc3cc411b97d5bcaab53e68467ba1cd4f1b5bae3cd63008d932ee72"
AGE_INDEX, SNOW_SW_INDEX, LITTER_SW_INDEX, STATE_SIZE = 32, 33, 34, 35

class DaylightError(ValueError): pass
def digest(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def require(ok, message):
    if not ok: raise DaylightError(message)

def accepted_cold():
    require(digest(COLD) == COLD_SHA256, "accepted cold oracle identity")
    spec = importlib.util.spec_from_file_location("accepted_cold_oracle", COLD)
    mod = importlib.util.module_from_spec(spec); sys.modules[spec.name] = mod
    assert spec.loader is not None; spec.loader.exec_module(mod)
    return mod

def optics():
    spec = importlib.util.spec_from_file_location("independent_daylight_optics", HERE / "native_b_daylight_optics.py")
    mod = importlib.util.module_from_spec(spec); sys.modules[spec.name] = mod
    assert spec.loader is not None; spec.loader.exec_module(mod)
    return mod

def frozen_control():
    require(digest(CONTROL) == CONTROL_SHA256, "daylight control identity")
    value = json.loads(CONTROL.read_text())
    require(value["cold_support"]["raw_basis"]["sha256"] == "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7",
            "daylight raw-basis custody")
    return value

def _radiation(clock, ordinal, cold):
    r = clock["radiation"]
    cold.assert_dark_radiation({**clock, "radiation": {**r, "hourly_sw_w_m2": [0.]*4, "clock_sw_w_m2": [0.]*4}}, ordinal)
    hourly, clock_sw = tuple(map(float, r["hourly_sw_w_m2"])), tuple(map(float, r["clock_sw_w_m2"]))
    require(len(hourly) == len(clock_sw) == 4 and all(math.isfinite(v) and v >= 0 for v in hourly + clock_sw),
            "solar group domain")
    mask = tuple(r["daylight_clock_mask"]); require(len(mask) == 2 and all(type(v) is bool for v in mask), "solar mask")
    expected = optics().allocated_groups(hourly, mask)[ordinal % 2]
    require(all(a.hex() == b.hex() for a, b in zip(clock_sw, expected, strict=True)), "clock SW allocation custody")
    mu = r["effective_cosine"]
    if any(clock_sw):
        require(mu is not None and math.isfinite(mu) and 0. < mu <= 1., "illuminated effective cosine")
    else: require(not any(clock_sw), "dark SW")
    return hourly, mask, 1.0 if mu is None else float(mu)

def daylight_rhs(cold_rhs, solar_basis, forcing, initial_mass, hourly, mask, mu, clock_index, cache):
    """Translated-mass 35-state RHS.  Cold receives total litter SW exactly once."""
    key = optics().cache_key(solar_basis, forcing.cover, mu, hourly, mask)
    def rhs(t, y):
        require(y.shape == (STATE_SIZE,) and math.isfinite(y[AGE_INDEX]), "35-state daylight RHS")
        base = cold_rhs(t, y[:33])
        if not any(hourly):
            return np.r_[base, 0., 0.]
        prepared = cache.get(key)
        if prepared is None:
            prepared = optics().prepare_shortwave_table(solar_basis, forcing.cover, mu, hourly, mask)
            cache[key] = prepared
        covered_mass = (initial_mass + float(y[0])) / forcing.cover
        snow_sw, litter_sw = prepared.evaluate(covered_mass)[clock_index]
        require(math.isfinite(snow_sw) and math.isfinite(litter_sw) and snow_sw >= 0 and litter_sw >= 0,
                "solar receipt domain")
        out = np.r_[base, snow_sw, litter_sw]
        out[1] += snow_sw
        out[2] += litter_sw
        return out
    return rhs

def _integrate(cold, thermal_basis, solar_basis, forcing, initial, hourly, mask, mu, clock_index, cache, step):
    require(initial.shape == (STATE_SIZE,) and step in (10., 3.), "daylight state/refinement")
    initial_mass = float(initial[0]); coordinate = initial.copy(); coordinate[0] = 0.
    rhs = daylight_rhs(cold.cold_rhs(thermal_basis, forcing, initial_mass), solar_basis, forcing, initial_mass,
                       hourly, mask, mu, clock_index, cache)
    result = solve_ivp(rhs, (0., 1800.), coordinate, method="DOP853", rtol=3e-13, atol=1e-14, max_step=step)
    if not result.success or result.t[-1] != 1800.: raise DaylightError("DOP853 daylight failure: "+result.message)
    terminal = result.y[:, -1].copy(); terminal[0] += initial_mass
    return terminal, {"accepted_steps": int(result.t.size-1), "nfev": int(result.nfev)}

def _gross(clock, ground):
    snow = clock["snow"]
    return [snow["frost_kg_m2"], snow["sublimation_kg_m2"], snow["vapor_in_j_m2"], snow["vapor_out_j_m2"],
            snow["lw_j_m2"], ground["ledger"]["q_lw_j_m2"], snow["sensible_in_j_m2"],
            -ground["ledger"]["sensible_j_m2"], snow["contact_in_j_m2"], ground["top_litter_debit_j_m2"],
            *ground["internal_owner_debits_j_m2"], clock["snow"]["sw_j_m2"],
            ground["ledger"]["q_sw_j_m2"]]

def check_v2_daylight_sink(sink, cold):
    """Cold's closed wire validator with only its two named zero-SW bans replaced."""
    cold.validate_v2_sink_wire(sink)
    cold.require_keys(sink, {"schema", "version", "sink_id", "binding", "identity", "requests", "rain_receipts",
        "initial_state", "final_state", "authoritative", "diagnostics", "residuals", "plant_free", "cold_snow"}, "NativeDailySinkV2")
    snow = sink["cold_snow"]
    cold.require_keys(snow, {"control", "raw_basis_sha256", "initial_snow", "final_snow", "initial_cover", "final_cover", "clocks", "snow_residuals", "combined_residuals"}, "cold_snow")
    if sink["version"] != 2 or snow["control"] != "ASSUMED_FOR_EXECUTION" or snow["raw_basis_sha256"] != cold.EXPECTED_RAW_BASIS:
        raise DaylightError("V2 daylight header/custody")
    clocks = snow["clocks"]
    if not isinstance(clocks, list) or len(clocks) != 48: raise DaylightError("V2 daylight clock count")
    prior_end = None
    for number, clock in enumerate(clocks):
        cold.require_keys(clock, cold.CLOCK_KEYS, f"clock[{number}]")
        identity = clock["identity"]
        cold.require_keys(identity, {"tile", "provider", "ordinal", "exact_start_seconds", "exact_end_seconds"}, f"clock[{number}].identity")
        if identity["ordinal"] != 48*sink["sink_id"]["day_ordinal"]+number or identity["exact_end_seconds"]-identity["exact_start_seconds"] != 1800 or (prior_end is not None and identity["exact_start_seconds"] != prior_end):
            raise DaylightError(f"clock[{number}] chronology")
        prior_end = identity["exact_end_seconds"]
        before, after = cold.snow_state(clock["pre_snow"], f"clock[{number}].pre_snow"), cold.snow_state(clock["post_snow"], f"clock[{number}].post_snow")
        cold.require_keys(clock["pre_cover"], cold.COVER_KEYS, f"clock[{number}].pre_cover"); cold.require_keys(clock["post_cover"], cold.COVER_KEYS, f"clock[{number}].post_cover")
        ground, flux = cold.require_keys(clock["ground"], cold.GROUND_KEYS, f"clock[{number}].ground"), cold.require_keys(clock["snow"], cold.SNOW_FLUX_KEYS, f"clock[{number}].snow")
        cold.column_state(ground["pre_state"], f"clock[{number}].ground.pre_state"); cold.column_state(ground["post_state"], f"clock[{number}].ground.post_state")
        cold.finite_closed(ground["ledger"], cold.LEDGER_KEYS, f"clock[{number}].ground.ledger")
        if any(type(flux[key]) not in (int,float) or not np.isfinite(flux[key]) for key in cold.SNOW_FLUX_KEYS):
            raise DaylightError(f"clock[{number}] snow finite")
        if any(flux[key] < 0. for key in ("frost_kg_m2","sublimation_kg_m2","vapor_in_j_m2","vapor_out_j_m2")) or flux["contact_in_j_m2"] != ground["snow_contact_out_j_m2"]:
            raise DaylightError(f"clock[{number}] snow gross/contact")
        if before is None:
            if clock["radiation"] is not None or flux["sw_j_m2"] != 0. or ground["ledger"]["q_sw_j_m2"] != 0.:
                raise DaylightError(f"clock[{number}] bare/absent SW custody")
            continue
        if after is None or clock["radiation"] is None: raise DaylightError(f"clock[{number}] occupied daylight custody")
        receipt = clock["endpoint_receipt"]; p = 0. if receipt is None else receipt["mass_kg_m2"]; h = 0. if receipt is None else receipt["enthalpy_j_m2"]
        mass_residual, energy_residual = cold.snow_closure(before["mass_kg_m2"], after["mass_kg_m2"], p, flux["frost_kg_m2"], flux["sublimation_kg_m2"], before["enthalpy_j_m2"], after["enthalpy_j_m2"], h, flux["vapor_in_j_m2"], flux["vapor_out_j_m2"], flux["sw_j_m2"], flux["lw_j_m2"], flux["sensible_in_j_m2"], flux["contact_in_j_m2"])
        if abs(mass_residual)>1e-9 or abs(energy_residual)>1e-6: raise DaylightError(f"clock[{number}] snow closure")
    if snow["initial_snow"] != clocks[0]["pre_snow"] or snow["initial_cover"] != clocks[0]["pre_cover"] or snow["final_snow"] != clocks[-1]["post_snow"] or snow["final_cover"] != clocks[-1]["post_cover"]:
        raise DaylightError("V2 daylight top endpoints")
    return clocks

def run_daylight(case):
    """Run after a root-frozen source/input/output manifest; no embedded trajectory."""
    cold, solar = accepted_cold(), optics()
    initial, support, controls = cold.extract_v2_control(cold.load_json(case.input_path))
    sink = cold.load_json(case.output_path); cold.finite_tree(sink)
    selected = [x for x in controls if x["day"]["identity"]["day_ordinal"] == sink["sink_id"]["day_ordinal"]]
    require(len(selected) == 48, "daylight sink/input day bijection")
    clocks = check_v2_daylight_sink(sink, cold); cold.validate_v2_join(selected, clocks, support)
    basis, thermal = solar.SolarBasis.load(), cold.RawThermalBasis.load(case.thermal_path)
    own = own_cover = None; cache = {}; failures = []; prefix = np.zeros(21); reports = []
    for ordinal, (control, clock) in enumerate(zip(selected, clocks, strict=True)):
        pre = cold.snow_state(clock["pre_snow"], f"pre snow {ordinal}")
        if pre is None: continue
        hourly, mask, mu = _radiation(clock, ordinal, cold)
        if own is None:
            column = clock["ground"]["pre_state"]
            own = np.r_[pre["mass_kg_m2"], pre["enthalpy_j_m2"], column["litter"]["enthalpy_j_m2"],
                        [x["enthalpy_j_m2"] for x in column["soil"]], np.zeros(21), pre["mass_kg_m2"]*pre["age_days"]]
            own_cover = {k: clock["pre_cover"][k] for k in ("fraction","history_kg_m2","prior_drainage_kg_m2","shape_exponent","sigma_topo_m")}
        forcing, _ = cold.forcing_from_v2(initial, control["request"], own_cover["fraction"], own[0], clock["ground"]["pre_state"])
        integral_before, sw_before = own[13:34].copy(), own[33:35].copy()
        coarse, fine = (_integrate(cold, thermal, basis, forcing, own, hourly, mask, mu, ordinal % 2, cache, step) for step in (10.,3.))
        delta = np.abs(coarse-fine)
        if max(np.max(delta[1:13]), np.max(delta[15:32]), np.max(delta[33:])) > 1e-6 or max(delta[0],delta[13],delta[14]) > 1e-9 or delta[AGE_INDEX] > 1e-9:
            raise DaylightError(f"DOP853 daylight refinement clock {ordinal}")
        receipt = clock["endpoint_receipt"]; p = 0. if receipt is None else cold.num(receipt["mass_kg_m2"], "endpoint mass"); h = 0. if receipt is None else cold.num(receipt["enthalpy_j_m2"], "endpoint enthalpy")
        own[:33] = cold.apply_right_endpoint(fine[:33], p, h); own[33:] = fine[33:]
        post = cold.snow_state(clock["post_snow"], f"post snow {ordinal}")
        if post is None: raise DaylightError("unsupported cold disappearance")
        expected = _gross(clock, clock["ground"])
        inc = (fine[13:32] - integral_before[:19]).tolist() + [
            fine[SNOW_SW_INDEX] - sw_before[0], fine[LITTER_SW_INDEX] - sw_before[1]]
        # Compare gross increments before endpoint mutation; producer fields are explicitly separate.
        if len(expected) != 21 or len(inc) != 21: raise DaylightError("21 gross mapping")
        for index, (actual, published) in enumerate(zip(inc, expected, strict=True)):
            tol = 1e-9 if index < 2 else 1e-6; cold.hard_delta(f"clock[{ordinal}].gross[{index}]", float(published), actual, tol, failures)
            prefix[index] += actual-float(published)
            if abs(prefix[index]) > tol: failures.append({"predicate":f"prefix[{ordinal}].gross[{index}]","actual":float(prefix[index]),"oracle":0.,"delta":float(prefix[index]),"tolerance":tol})
        reports.append({"clock":ordinal,"refinement_max":float(np.max(delta)),"gross_discrepancy":[float(a)-float(b) for a,b in zip(inc,expected)]})
    if not reports: raise DaylightError("no occupied clocks")
    return {"result":"PASS" if not failures else "FAIL","failed_predicates":failures,"occupied_clocks":reports,
            "optics_reference_sha256":solar.REFERENCE_SHA256,"state_size":STATE_SIZE,"gross_count":21}

def main():
    parser = argparse.ArgumentParser(); parser.add_argument("--frozen-manifest", type=Path, required=True); parser.add_argument("--run", action="store_true")
    args = parser.parse_args(); cold = accepted_cold(); case = cold.frozen_case(args.frozen_manifest); frozen_control()
    if not args.run: print("IDENTITY PREFLIGHT PASS; --run required"); return
    if case.output_path is None: raise SystemExit("NOT RUN: comparison binding must include exact producer output")
    report = run_daylight(case); print(json.dumps(report, sort_keys=True)); raise SystemExit(0 if report["result"] == "PASS" else 1)
if __name__ == "__main__": main()
