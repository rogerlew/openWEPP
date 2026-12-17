#!/usr/bin/env python3
"""Independent carried 10-s/3-s 35-state daylight oracle references."""
import argparse
import hashlib
import importlib.util
import json
import math
import sys
from pathlib import Path


EXPECTED_ORACLE = "3ac73ecc83a5f2cde833454bb663d5273b11bd8daff7fd771851f0bc0de72f09"
AGE_INDEX, SNOW_SW_INDEX, LITTER_SW_INDEX = 32, 33, 34


def cumulative_gross_fold(first_mass: float, operands: list[float]) -> float:
    """Independent mass fold; never reset from a later solved state."""
    return math.fsum((first_mass, *operands))


def sw_refinement_predicate(coarse: dict, fine: dict, tolerance: float) -> dict:
    """The sole carried SW coarse/fine predicate used by main and selfcheck."""
    snow_delta = coarse["snow_sw_j_m2"] - fine["snow_sw_j_m2"]
    litter_delta = coarse["litter_sw_j_m2"] - fine["litter_sw_j_m2"]
    return {"snow_sw_10s_minus_3s_j_m2": snow_delta,
            "litter_sw_10s_minus_3s_j_m2": litter_delta,
            "within_refinement_energy_tolerance": abs(snow_delta) <= tolerance and abs(litter_delta) <= tolerance}


def comparison_record(coarse: dict, fine: dict, history_tolerance: float) -> dict:
    """Reduce only like-for-like carried records; bare prefix has no snow SW."""
    if coarse["clock"] != fine["clock"] or coarse["scope"] != fine["scope"]:
        raise ValueError("mismatched carried scope")
    delta = coarse["cover"]["history_kg_m2"] - fine["cover"]["history_kg_m2"]
    out = {"clock": coarse["clock"], "scope": coarse["scope"],
           "history_10s": coarse["cover"]["history_kg_m2"], "history_3s": fine["cover"]["history_kg_m2"],
           "history_10s_minus_3s": delta,
           "mass_10s_minus_3s": coarse["snow_mass_kg_m2"] - fine["snow_mass_kg_m2"],
           "fraction_10s_minus_3s": coarse["cover"]["fraction"] - fine["cover"]["fraction"],
           "within_frozen_history_tolerance": abs(delta) <= history_tolerance}
    if coarse["scope"] == "input_only_bare_prefix_cover":
        out["sw_refinement"] = "NOT_APPLICABLE"
    elif coarse["scope"] == "independently_carried_occupied_reference":
        out["sw_refinement"] = "EVALUATED"
        out.update(sw_refinement_predicate(coarse, fine, 1e-6))
    else:
        raise ValueError("unknown carried scope")
    return out


def failed_comparisons(records: list[dict]) -> list[dict]:
    """Shared final reduction for the mixed input-only and integrated records."""
    return [x for x in records if not x["within_frozen_history_tolerance"]
            or (x["sw_refinement"] != "NOT_APPLICABLE"
                and not x["within_refinement_energy_tolerance"])]


def _must_reject(left: dict, right: dict) -> None:
    try:
        comparison_record(left, right, 1e-9)
    except (KeyError, ValueError):
        return
    raise AssertionError("invalid carried comparison accepted")


def run_arm(oracle_path, manifest_path, cap):
    name = f"delta_mass_history_{int(cap)}"
    spec = importlib.util.spec_from_file_location(name, oracle_path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    assert spec.loader is not None
    spec.loader.exec_module(module)
    case = module.frozen_case(manifest_path)
    _, support, controls = module.extract_v2_control(module.load_json(case.input_path))
    sink = module.load_json(case.output_path)
    day = sink["sink_id"]["day_ordinal"]
    controls = [x for x in controls if x["day"]["identity"]["day_ordinal"] == day]
    assert len(controls) == 48
    clocks = sink["cold_snow"]["clocks"]
    occupied = [k for k, clock in enumerate(clocks) if clock["pre_snow"] is not None]
    assert occupied and occupied == list(range(occupied[0], 48))
    first = occupied[0]
    integrate = module.integrate_occupied_clock_diagnostics
    advance_cover = module.advance_cover
    apply_endpoint = module.apply_right_endpoint
    sigma = float(support["cover"]["sigma_topo_m"])
    cover = {"fraction": 0.0, "history_kg_m2": 0.0, "prior_drainage_kg_m2": 0.0,
             "shape_exponent": 200.0 / max(10.0, sigma), "sigma_topo_m": sigma}
    records = []
    mass = heat = 0.0
    for k in range(first):
        receipt = controls[k]["clock"]["right_endpoint_dry_snow"]
        p = 0.0 if receipt is None else float(receipt["mass_kg_m2"])
        h = 0.0 if receipt is None else float(receipt["enthalpy_j_m2"])
        next_mass = mass + p
        if p > 0.0:
            cover = advance_cover(cover, mass, p, next_mass, 0.0)
        else:
            assert mass == next_mass == h == 0.0
            cover = dict(cover)
        mass, heat = next_mass, heat + h
        records.append({"clock": k, "scope": "input_only_bare_prefix_cover", "cover": dict(cover),
                        "snow_mass_kg_m2": mass, "snow_enthalpy_j_m2": heat})
    seed = clocks[first]["pre_snow"]
    assert seed["mass_kg_m2"] == mass and seed["enthalpy_j_m2"] == heat
    for key, value in cover.items():
        if key == "fraction":
            assert abs(clocks[first]["pre_cover"][key] - value) <= case.comparison_tolerances["cover_fraction"]
        else:
            assert clocks[first]["pre_cover"][key] == value

    cache = pending = None
    pair_count = numerical_records = 0
    seed_state = None
    first_occupied_mass = None
    gross_operands = []

    def selected_step(basis, forcing, initial, requested_step, solar_context=None):
        nonlocal cache, pending, pair_count, seed_state
        if requested_step == 10.0:
            assert cache is None and pending is None
            if seed_state is None:
                seed_state = initial.copy().tolist()
            result, diagnostics = integrate(basis, forcing, initial, cap, solar_context)
            cache = (basis, forcing, initial.copy(), result.copy(), dict(diagnostics), solar_context)
            return result.copy()
        assert requested_step == 3.0 and cache is not None
        old_basis, old_forcing, old_initial, result, diagnostics, old_solar_context = cache
        assert (basis is old_basis and forcing is old_forcing
                and module.np.array_equal(initial, old_initial)
                and solar_context is old_solar_context)
        pending = (occupied[pair_count], old_initial, result.copy(), diagnostics)
        pair_count += 1
        cache = None
        return result.copy()

    def recorded_cover(pre, pre_mass, snowfall, post_mass, gross_frost=0.0):
        nonlocal pending, numerical_records, first_occupied_mass
        result = advance_cover(pre, pre_mass, snowfall, post_mass, gross_frost)
        if pending is not None:
            k, initial, terminal, diagnostics = pending
            receipt = controls[k]["clock"]["right_endpoint_dry_snow"]
            p = 0.0 if receipt is None else float(receipt["mass_kg_m2"])
            h = 0.0 if receipt is None else float(receipt["enthalpy_j_m2"])
            frost = float(terminal[13] - initial[13])
            sublimation = float(terminal[14] - initial[14])
            assert snowfall == p and pre_mass == float(initial[0]) and gross_frost == frost
            post = apply_endpoint(terminal, p, h)
            expected_clock = math.fsum((float(initial[0]), p, frost, -sublimation))
            if first_occupied_mass is None:
                first_occupied_mass = float(initial[0])
            gross_operands.extend((p, frost, -sublimation))
            gross_fold = cumulative_gross_fold(first_occupied_mass, gross_operands)
            records.append({
                "clock": k, "scope": "independently_carried_occupied_reference",
                "cover": dict(result), "snow_mass_kg_m2": float(post[0]),
                "snow_enthalpy_j_m2": float(post[1]), "litter_enthalpy_j_m2": float(post[2]),
                "soil_enthalpy_j_m2": post[3:13].tolist(), "age_moment_kg_day_m2": float(post[AGE_INDEX]),
                "snow_sw_j_m2": float(post[SNOW_SW_INDEX]), "litter_sw_j_m2": float(post[LITTER_SW_INDEX]),
                "endpoint_mass_kg_m2": p,
                "gross_frost_kg_m2": frost, "gross_sublimation_kg_m2": sublimation,
                "initial_gross_frost_integral_kg_m2": float(initial[13]),
                "terminal_gross_frost_integral_kg_m2": float(terminal[13]),
                "initial_gross_sublimation_integral_kg_m2": float(initial[14]),
                "terminal_gross_sublimation_integral_kg_m2": float(terminal[14]),
                "clock_mass_gross_fold_kg_m2": expected_clock,
                "clock_mass_minus_gross_fold_kg_m2": float(post[0]) - expected_clock,
                "cumulative_mass_gross_fold_kg_m2": gross_fold,
                "cumulative_mass_minus_gross_fold_kg_m2": float(post[0]) - gross_fold,
                "integration_diagnostics": diagnostics,
            })
            numerical_records += 1
            pending = None
        return result

    module.integrate_occupied_clock = selected_step
    module.advance_cover = recorded_cover
    report = module.run_v2(case)
    assert cache is None and pending is None and pair_count == numerical_records == len(occupied)
    assert [x["clock"] for x in records] == list(range(48))
    return {"cap_s": cap, "state_size": 35, "age_index": AGE_INDEX,
            "initial_occupied_state": seed_state, "clocks": records,
            "within_clock_refinement_check": "NOT_EVALUATED_IN_THIS_ARM",
            "producer_comparison_result": report["result"],
            "producer_comparison_failures": report["failed_predicates"],
            "history_tolerance": case.comparison_tolerances["history_kg_m2"]}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--oracle", type=Path)
    parser.add_argument("--manifest", type=Path)
    parser.add_argument("--selftest", action="store_true")
    args = parser.parse_args()
    if args.selftest:
        tolerance = 1e-6
        equal = {"snow_sw_j_m2": 2.0, "litter_sw_j_m2": 3.0}
        assert sw_refinement_predicate(equal, dict(equal), tolerance)["within_refinement_energy_tolerance"]
        assert not sw_refinement_predicate(equal, {"snow_sw_j_m2": 3.0, "litter_sw_j_m2": 2.0}, tolerance)["within_refinement_energy_tolerance"]
        assert not sw_refinement_predicate(equal, {"snow_sw_j_m2": 4.0, "litter_sw_j_m2": 6.0}, tolerance)["within_refinement_energy_tolerance"]
        assert not sw_refinement_predicate(equal, {"snow_sw_j_m2": 2.0 + 2e-6, "litter_sw_j_m2": 3.0}, tolerance)["within_refinement_energy_tolerance"]
        bare = {"clock": 0, "scope": "input_only_bare_prefix_cover", "cover": {"history_kg_m2": 0., "fraction": 0.}, "snow_mass_kg_m2": 0.}
        occupied = {"clock": 1, "scope": "independently_carried_occupied_reference", "cover": {"history_kg_m2": 1., "fraction": .1}, "snow_mass_kg_m2": 1., **equal}
        assert comparison_record(bare, dict(bare), 1e-9)["sw_refinement"] == "NOT_APPLICABLE"
        assert comparison_record(occupied, dict(occupied), 1e-9)["within_refinement_energy_tolerance"]
        mixed = [comparison_record(bare, dict(bare), 1e-9),
                 comparison_record(occupied, dict(occupied), 1e-9)]
        assert failed_comparisons(mixed) == []
        corrupted = dict(occupied, litter_sw_j_m2=occupied["litter_sw_j_m2"] + 2e-6)
        mixed[1] = comparison_record(occupied, corrupted, 1e-9)
        assert failed_comparisons(mixed) == [mixed[1]]
        reject = lambda left, right: _must_reject(left, right)
        reject(bare, occupied)
        missing = dict(occupied); del missing["snow_sw_j_m2"]
        reject(occupied, missing)
        print(json.dumps({"result": "PASS", "trajectory": "NOT_RUN", "predicate": "sw_refinement_predicate",
                          "accepted_equal": 1, "rejected_swapped": 1, "rejected_doubled": 1,
                          "rejected_over_tolerance": 1, "accepted_bare_not_applicable": 1,
                          "accepted_mixed_reduction": 1, "rejected_mixed_sw_error": 1,
                          "rejected_mismatched_scope": 1, "rejected_missing_occupied_sw": 1}, sort_keys=True))
        return
    if args.oracle is None or args.manifest is None:
        parser.error("--oracle and --manifest are required unless --selftest")
    before = args.oracle.read_bytes()
    assert hashlib.sha256(before).hexdigest() == EXPECTED_ORACLE
    manifest_before = args.manifest.read_bytes()
    coarse, fine = run_arm(args.oracle, args.manifest, 10.0), run_arm(args.oracle, args.manifest, 3.0)
    assert coarse["initial_occupied_state"] == fine["initial_occupied_state"]
    tolerance = coarse["history_tolerance"]
    assert tolerance == fine["history_tolerance"] == 1e-9
    comparisons = []
    for a, b in zip(coarse["clocks"], fine["clocks"], strict=True):
        assert a["clock"] == b["clock"]
        comparisons.append(comparison_record(a, b, tolerance))
    failed = failed_comparisons(comparisons)
    worst = max(comparisons, key=lambda x: abs(x["history_10s_minus_3s"]))
    assert args.oracle.read_bytes() == before and args.manifest.read_bytes() == manifest_before
    producer_failures = coarse["producer_comparison_failures"] + fine["producer_comparison_failures"]
    print(json.dumps({"scope": "DIAGNOSTIC_ONLY_CONDITIONAL_OCCUPIED_SEQUENCE", "oracle_sha256": EXPECTED_ORACLE,
                      "manifest_sha256": hashlib.sha256(manifest_before).hexdigest(),
                      "wrapper_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                      "history_tolerance": tolerance, "coarse": coarse, "fine": fine, "comparisons": comparisons,
                      "first_history_failure": failed[0] if failed else None, "worst_history_difference": worst,
                      "producer_comparison_failures": producer_failures,
                      "history_refinement_result": "FAIL" if failed else "PASS", "qualification_result": "NOT_ASSESSED"},
                     sort_keys=True, allow_nan=False))
    raise SystemExit(1 if failed or producer_failures else 0)


if __name__ == "__main__":
    main()
