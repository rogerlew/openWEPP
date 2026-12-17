#!/usr/bin/env python3
"""Diagnostic only: independently carried 10-s and 3-s oracle histories."""
import argparse
import hashlib
import importlib.util
import json
import sys
from pathlib import Path

EXPECTED_ORACLE = "0f59765781771830a6820c1669daed48076dbc1bbc7754bcb921ca65a6236891"


def run_arm(oracle_path, manifest_path, cap):
    # Separate module instance, states, cover and integration cache per arm.
    name = f"history_diagnostic_{int(cap)}"
    spec = importlib.util.spec_from_file_location(name, oracle_path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    case = module.frozen_case(manifest_path)
    _, support, controls = module.extract_v2_control(module.load_json(case.input_path))
    sink = module.load_json(case.output_path)
    day = sink["sink_id"]["day_ordinal"]
    controls = [x for x in controls if x["day"]["identity"]["day_ordinal"] == day]
    assert len(controls) == 48
    clocks = sink["cold_snow"]["clocks"]
    occupied = [k for k, clock in enumerate(clocks) if clock["pre_snow"] is not None]
    assert occupied
    first = occupied[0]
    assert occupied == list(range(first, 48))
    integrate = module.integrate_occupied_clock
    advance_cover = module.advance_cover
    apply_endpoint = module.apply_right_endpoint
    # Independently reconstruct pre-occupation cover from input point receipts.
    sigma = float(support["cover"]["sigma_topo_m"])
    cover = {
        "fraction": 0.0, "history_kg_m2": 0.0, "prior_drainage_kg_m2": 0.0,
        "shape_exponent": 200.0 / max(10.0, sigma), "sigma_topo_m": sigma,
    }
    records = []
    mass = heat = 0.0
    for k in range(first):
        assert mass == 0.0  # No skipped occupied evolution.
        receipt = controls[k]["clock"]["right_endpoint_dry_snow"]
        p = 0.0 if receipt is None else float(receipt["mass_kg_m2"])
        h = 0.0 if receipt is None else float(receipt["enthalpy_j_m2"])
        next_mass = mass + p
        # Absent zero-input clocks retain the zero cover and immutable site.
        # The oracle's exhaustion return omits site metadata; do not invoke it
        # for a prefix that has never contained snow.
        if p > 0.0:
            cover = advance_cover(cover, mass, p, next_mass, 0.0)
        else:
            assert p == 0.0 and h == 0.0 and next_mass == 0.0
            assert cover["fraction"] == 0.0
            assert cover["history_kg_m2"] == 0.0
            assert cover["prior_drainage_kg_m2"] == 0.0
            cover = dict(cover)
        mass, heat = next_mass, heat + h
        records.append({
            "clock": k, "scope": "input_only_bare_prefix_cover",
            "cover": dict(cover), "snow_mass_kg_m2": mass,
            "snow_enthalpy_j_m2": heat,
        })
    # Verify the sole original-oracle seed against independently formed arrival.
    seed = clocks[first]["pre_snow"]
    assert seed["mass_kg_m2"] == mass
    assert seed["enthalpy_j_m2"] == heat
    for key, value in cover.items():
        if key == "fraction":
            assert abs(clocks[first]["pre_cover"][key] - value) <= case.comparison_tolerances["cover_fraction"]
        else:
            assert clocks[first]["pre_cover"][key] == value
    cache = None
    pending = None
    pair_count = 0
    numerical_records = 0
    seed_state = None

    def selected_step(basis, forcing, initial, requested_step):
        nonlocal cache, pending, pair_count, seed_state
        if requested_step == 10.0:
            assert cache is None and pending is None
            if seed_state is None:
                seed_state = initial.copy().tolist()
            result = integrate(basis, forcing, initial, cap)
            cache = (basis, forcing, initial.copy(), result.copy())
            return result.copy()
        assert requested_step == 3.0 and cache is not None
        old_basis, old_forcing, old_initial, result = cache
        assert basis is old_basis and forcing is old_forcing
        assert module.np.array_equal(initial, old_initial)
        assert pair_count < len(occupied)
        pending = (occupied[pair_count], old_initial, result.copy())
        pair_count += 1
        cache = None
        return result.copy()

    def recorded_cover(pre, pre_mass, snowfall, post_mass, gross_frost=0.0):
        nonlocal pending, numerical_records
        result = advance_cover(pre, pre_mass, snowfall, post_mass, gross_frost)
        if pending is not None:
            k, initial, terminal = pending
            receipt = controls[k]["clock"]["right_endpoint_dry_snow"]
            p = 0.0 if receipt is None else float(receipt["mass_kg_m2"])
            h = 0.0 if receipt is None else float(receipt["enthalpy_j_m2"])
            assert snowfall == p
            assert pre_mass == float(initial[0])
            assert gross_frost == float(terminal[13] - initial[13])
            post = apply_endpoint(terminal, p, h)
            assert post_mass == float(post[0])
            records.append({
                "clock": k, "scope": "independently_carried_occupied_reference",
                "cover": dict(result), "snow_mass_kg_m2": float(post[0]),
                "snow_enthalpy_j_m2": float(post[1]),
                "litter_enthalpy_j_m2": float(post[2]),
                "soil_enthalpy_j_m2": post[3:13].tolist(),
                "age_moment_kg_day_m2": float(post[32]),
            })
            numerical_records += 1
            pending = None
        return result

    module.integrate_occupied_clock = selected_step
    module.advance_cover = recorded_cover
    report = module.run_v2(case)
    assert cache is None and pending is None
    assert pair_count == numerical_records == len(occupied)
    assert [x["clock"] for x in records] == list(range(48))
    return {
        "cap_s": cap, "initial_occupied_state": seed_state, "clocks": records,
        "within_clock_refinement_check": "NOT_EVALUATED_IN_THIS_ARM",
        "producer_comparison_result": report["result"],
        "producer_comparison_failures": report["failed_predicates"],
        "history_tolerance": case.comparison_tolerances["history_kg_m2"],
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--oracle", type=Path, required=True)
    parser.add_argument("--manifest", type=Path, required=True)
    args = parser.parse_args()
    before = args.oracle.read_bytes()
    assert hashlib.sha256(before).hexdigest() == EXPECTED_ORACLE
    manifest_before = args.manifest.read_bytes()
    coarse = run_arm(args.oracle, args.manifest, 10.0)
    fine = run_arm(args.oracle, args.manifest, 3.0)
    assert coarse["initial_occupied_state"] == fine["initial_occupied_state"]
    tolerance = coarse["history_tolerance"]
    assert tolerance == fine["history_tolerance"] == 1e-9
    comparisons = []
    for a, b in zip(coarse["clocks"], fine["clocks"], strict=True):
        assert a["clock"] == b["clock"]
        delta = a["cover"]["history_kg_m2"] - b["cover"]["history_kg_m2"]
        comparisons.append({
            "clock": a["clock"], "history_10s": a["cover"]["history_kg_m2"],
            "history_3s": b["cover"]["history_kg_m2"],
            "history_10s_minus_3s": delta,
            "mass_10s_minus_3s": a["snow_mass_kg_m2"] - b["snow_mass_kg_m2"],
            "fraction_10s_minus_3s": a["cover"]["fraction"] - b["cover"]["fraction"],
            "within_frozen_history_tolerance": abs(delta) <= tolerance,
        })
    failed = [x for x in comparisons if not x["within_frozen_history_tolerance"]]
    worst = max(comparisons, key=lambda x: abs(x["history_10s_minus_3s"]))
    assert args.oracle.read_bytes() == before
    assert args.manifest.read_bytes() == manifest_before
    print(json.dumps({
        "scope": "DIAGNOSTIC_ONLY_CONDITIONAL_OCCUPIED_SEQUENCE",
        "oracle_sha256": EXPECTED_ORACLE,
        "manifest_sha256": hashlib.sha256(manifest_before).hexdigest(),
        "wrapper_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "history_tolerance": tolerance, "coarse": coarse, "fine": fine,
        "comparisons": comparisons,
        "first_history_failure": failed[0] if failed else None,
        "worst_history_difference": worst,
        "history_refinement_result": "FAIL" if failed else "PASS",
        "qualification_result": "NOT_ASSESSED",
    }, sort_keys=True, allow_nan=False))
    raise SystemExit(1 if failed else 0)


if __name__ == "__main__":
    main()
