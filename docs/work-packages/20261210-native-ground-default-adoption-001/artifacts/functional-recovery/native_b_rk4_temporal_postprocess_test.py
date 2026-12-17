#!/usr/bin/env python3
"""Executable corruption tests for native_b_rk4_temporal_postprocess."""
import copy
import json
import math
import tempfile
from pathlib import Path

import native_b_rk4_temporal_postprocess as subject


def valid_envelopes():
    output = json.loads(subject.OUTPUT.read_text())
    rows = []
    for clock in subject.CLOCKS:
        frozen = output["cold_snow"]["clocks"][clock]
        snow, ground = frozen["snow"], frozen["ground"]
        seal, mass, enthalpy = subject.endpoint_expected(frozen)
        rows.append({
            "clock": clock,
            "pre_mass_kg_m2": frozen["pre_snow"]["mass_kg_m2"], "post_mass_kg_m2": frozen["post_snow"]["mass_kg_m2"],
            "pre_enthalpy_j_m2": frozen["pre_snow"]["enthalpy_j_m2"], "post_enthalpy_j_m2": frozen["post_snow"]["enthalpy_j_m2"],
            "pre_age_days": frozen["pre_snow"]["age_days"], "post_age_days": frozen["post_snow"]["age_days"],
            "pre_cover_fraction": frozen["pre_cover"]["fraction"], "post_cover_fraction": frozen["post_cover"]["fraction"],
            "pre_cover_history_kg_m2": frozen["pre_cover"]["history_kg_m2"], "post_cover_history_kg_m2": frozen["post_cover"]["history_kg_m2"],
            "pre_prior_drainage_kg_m2": frozen["pre_cover"]["prior_drainage_kg_m2"], "post_prior_drainage_kg_m2": frozen["post_cover"]["prior_drainage_kg_m2"],
            "pre_shape_exponent": frozen["pre_cover"]["shape_exponent"], "shape_exponent": frozen["post_cover"]["shape_exponent"], "pre_sigma_topo_m": frozen["pre_cover"]["sigma_topo_m"], "sigma_topo_m": frozen["post_cover"]["sigma_topo_m"],
            "frost_kg_m2": snow["frost_kg_m2"], "sublimation_kg_m2": snow["sublimation_kg_m2"],
            "vapor_in_j_m2": snow["vapor_in_j_m2"], "vapor_out_j_m2": snow["vapor_out_j_m2"],
            "snow_sw_j_m2": snow["sw_j_m2"], "snow_lw_j_m2": snow["lw_j_m2"], "snow_sensible_j_m2": snow["sensible_in_j_m2"],
            "snow_vapor_j_m2": snow["vapor_in_j_m2"] - snow["vapor_out_j_m2"], "litter_lw_j_m2": ground["ledger"]["q_lw_j_m2"],
            "litter_sensible_j_m2": -ground["ledger"]["sensible_j_m2"], "contact_j_m2": snow["contact_in_j_m2"],
            "litter_enthalpy_j_m2": ground["post_state"]["litter"]["enthalpy_j_m2"],
            "soil_enthalpy_j_m2": [x["enthalpy_j_m2"] for x in ground["post_state"]["soil"]],
            "endpoint_mass_kg_m2": mass, "endpoint_enthalpy_j_m2": enthalpy, "endpoint_seal": seal,
            "accepted_pairs": 1, "rejected_pairs": 0, "accepted_support_min_s": 1.0, "accepted_support_max_s": 1.0,
        })
    return [{"arm": name, "cap_s": cap, "clocks": [dict(row, accepted_support_min_s=cap / 4.0, accepted_support_max_s=cap / 2.0) for row in rows], "qualification": "NOT_ASSESSED"} for name, cap in subject.ARMS.items()]


def write_raw(directory, envelopes):
    path = directory / "raw.log"
    path.write_text("\n".join("RK4_TEMPORAL_SUPPORT_RAW=" + json.dumps(x, allow_nan=True) for x in envelopes) + "\n")
    return path


def rejected(label, expected, mutate_raw=None, mutate_ref=None):
    with tempfile.TemporaryDirectory() as temp:
        directory = Path(temp); envelopes = valid_envelopes(); reference = json.loads(subject.REFERENCE.read_text())
        if mutate_raw: mutate_raw(envelopes)
        if mutate_ref: mutate_ref(reference)
        raw = write_raw(directory, envelopes)
        ref = subject.REFERENCE
        if mutate_ref:
            ref = directory / "reference.json"; ref.write_text(json.dumps(reference, allow_nan=True))
        try:
            subject.postprocess(raw, ref, subject.INPUT, subject.OUTPUT, subject.SOLVER)
        except ValueError as error:
            assert expected in str(error), (label, str(error))
            return
        raise AssertionError(f"accepted corruption: {label}")


def main():
    with tempfile.TemporaryDirectory() as temp:
        raw = write_raw(Path(temp), valid_envelopes())
        result = subject.postprocess(raw)
        assert result["qualification"] == "NOT_ASSESSED" and len(result["rows"]) == 21
    rejected("missing arm", "exactly three arms", lambda x: x.pop())
    rejected("duplicate arm", "arm/cap inventory", lambda x: x.__setitem__(1, copy.deepcopy(x[0])))
    rejected("duplicate clock", "clock inventory", lambda x: x[0]["clocks"].__setitem__(1, copy.deepcopy(x[0]["clocks"][0])))
    rejected("nonfinite nested raw", "soil enthalpy[0]: finite", lambda x: x[0]["clocks"][0]["soil_enthalpy_j_m2"].__setitem__(0, math.nan))
    rejected("bad support", "mesh cap", lambda x: x[0]["clocks"][0].update(accepted_support_min_s=0.0))
    rejected("endpoint inconsistency", "endpoint mass: number", lambda x: x[0]["clocks"][0].update(endpoint_seal="positive", endpoint_mass_kg_m2=None))
    rejected("mass reconstruction", "mass reconstruction clock 12", lambda x: x[1]["clocks"][2].update(post_mass_kg_m2=x[1]["clocks"][2]["post_mass_kg_m2"] + 1.0))
    rejected("cumulative chain", "producer chain 11 pre_mass_kg_m2", lambda x: x[2]["clocks"][1].update(pre_mass_kg_m2=x[2]["clocks"][1]["pre_mass_kg_m2"] + 1e-4, post_mass_kg_m2=x[2]["clocks"][1]["post_mass_kg_m2"] + 1e-4))
    rejected("cumulative reconstruction", "cumulative mass reconstruction dyadic_1800_2048", lambda x: [row.update(frost_kg_m2=row["frost_kg_m2"] + 5e-10) for row in x[1]["clocks"]])
    # Reference byte custody is deliberately separate from structural reference validation.
    try: subject.custody("/dev/null", subject.REFERENCE.with_name("missing-reference.json"), subject.INPUT, subject.OUTPUT, subject.SOLVER)
    except FileNotFoundError: pass
    else: raise AssertionError("reference custody accepted missing source")
    for label, mutate, expected in (("reference duplicate", lambda x: x["coarse"]["clocks"].append(copy.deepcopy(x["coarse"]["clocks"][10])), "duplicate or bad coarse clock"), ("reference absence", lambda x: x["fine"].update(clocks=[r for r in x["fine"]["clocks"] if r["clock"] != 12]), "missing fine reference clocks"), ("reference nonfinite", lambda x: x["fine"]["clocks"][10]["soil_enthalpy_j_m2"].__setitem__(0, math.nan), "fine.clocks[10].soil_enthalpy_j_m2[0]: finite")):
        reference = json.loads(subject.REFERENCE.read_text()); mutate(reference)
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "reference.json"; path.write_text(json.dumps(reference, allow_nan=True))
            try: subject.references(path)
            except ValueError as error: assert expected in str(error), (label, str(error))
            else: raise AssertionError(f"accepted corruption: {label}")
    with tempfile.TemporaryDirectory() as temp:
        directory = Path(temp); raw = write_raw(directory, valid_envelopes()); altered = directory / "reference.json"
        altered.write_bytes(subject.REFERENCE.read_bytes() + b" \n")
        try: subject.postprocess(raw, altered, subject.INPUT, subject.OUTPUT, subject.SOLVER)
        except ValueError as error: assert str(error) == "frozen custody mismatch: reference", str(error)
        else: raise AssertionError("accepted reference byte-custody corruption")
    row = valid_envelopes()[0]["clocks"][1]
    row.update(endpoint_seal="positive", endpoint_mass_kg_m2=1.0, endpoint_enthalpy_j_m2=0.0, pre_mass_kg_m2=1.0, post_cover_fraction=0.5, shape_exponent=8.0)
    ref = {"snow_mass_kg_m2": 1.0, "snow_enthalpy_j_m2": 0.0, "age_moment_kg_day_m2": 0.0, "litter_enthalpy_j_m2": 0.0, "soil_enthalpy_j_m2": [0.0] * 10, "cover": {"fraction": 0.5, "history_kg_m2": 0.0, "shape_exponent": 8.0}}
    prior = {"snow_mass_kg_m2": 1e8}
    assert subject.comparison(row, ref, prior)["inverse_cover"]["reason"] == "history_cap_inverse_inapplicable"
    assert subject.comparison(row, ref, {"snow_mass_kg_m2": 1.0})["inverse_cover"]["applicable"]
    refs = {"offset": {9: {"snow_mass_kg_m2": 10.0}, 15: {"snow_mass_kg_m2": 12.0}}}
    producer_change, reference_change, delta = subject.cumulative_comparisons(20.0, 23.0, refs)
    assert (producer_change, reference_change["offset"], delta["offset"]) == (3.0, 2.0, 1.0)
    print("PASS: valid fixture plus 13 reporter-path/custody corruptions rejected and cap branches covered")


if __name__ == "__main__":
    main()
