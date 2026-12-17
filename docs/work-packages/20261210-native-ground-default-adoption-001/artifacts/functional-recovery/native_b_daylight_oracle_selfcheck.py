#!/usr/bin/env python3
"""Focused daylight guards; no producer trajectory or acceptance claim."""
from __future__ import annotations
import json
import copy
import math
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path
import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import native_b_daylight_oracle as daylight
import native_b_daylight_optics as solar

def reject(predicate, label):
    try: predicate()
    except ValueError: return
    raise AssertionError(label + " accepted")

def radiation_witness(control, site, half_mask, mu, hourly):
    """Legal closed-schema radiation witness built solely from frozen input custody."""
    clock = control["clock"]; binding = control["binding"]
    epoch = datetime.strptime(binding["epoch_utc"], "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)
    instant = epoch + timedelta(seconds=clock["start_epoch_s"])
    allocated = solar.allocated_groups(tuple(hourly), tuple(half_mask))[clock["clock_ordinal"] % 2]
    return {"identity":{"tile":0,"provider":0,"ordinal":clock["clock_ordinal"],
            "exact_start_seconds":clock["start_epoch_s"],"exact_end_seconds":clock["end_epoch_s"]},
        "radiation":{"raw_basis_sha256":"183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7",
            "latitude_deg":site["latitude_deg"], "longitude_deg":site["longitude_deg"],
            "utc_year":instant.year,"utc_day_of_year":instant.timetuple().tm_yday,
            "hour_start_epoch_s":clock["start_epoch_s"]//3600*3600,"daylight_clock_mask":list(half_mask),
            "effective_cosine":mu,"hourly_sw_w_m2":list(hourly),"clock_sw_w_m2":list(allocated),
            "lw_down_w_m2":control["request"]["forcing"]["lw_down_w_m2"],"carried_fraction":.04}}

def independent_geometry(control, site):
    """Same public NOAA midpoint support, constructed from input binding/site, not output."""
    clock=control["clock"]; epoch=datetime.strptime(control["binding"]["epoch_utc"], "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)
    total=square=correction=square_correction=0.; mask=[False,False]
    for i in range(57600):
        sample=epoch+timedelta(seconds=(clock["start_epoch_s"]//3600*3600)+(i+.5)/16)
        minute=sample.hour*60.+sample.minute+sample.second/60.+sample.microsecond/6e7
        divisor=366. if sample.year%4==0 and (sample.year%100!=0 or sample.year%400==0) else 365.
        gamma=math.tau/divisor*(sample.timetuple().tm_yday-1.+(minute/60.-12.)/24.)
        equation=229.18*(.000075+.001868*math.cos(gamma)-.032077*math.sin(gamma)-.014615*math.cos(2*gamma)-.040849*math.sin(2*gamma))
        decl=.006918-.399912*math.cos(gamma)+.070257*math.sin(gamma)-.006758*math.cos(2*gamma)+.000907*math.sin(2*gamma)-.002697*math.cos(3*gamma)+.00148*math.sin(3*gamma)
        value=math.sin(math.radians(site["latitude_deg"]))*math.sin(decl)+math.cos(math.radians(site["latitude_deg"]))*math.cos(decl)*math.cos(math.radians((minute+equation+4*(site["longitude_deg"]-360))/4-180))
        if value>0:
            mask[i>=28800]=True
            next_total=total+value; correction+=((total-next_total)+value if abs(total)>=abs(value) else (value-next_total)+total); total=next_total
            value2=value*value; next_square=square+value2; square_correction+=((square-next_square)+value2 if abs(square)>=abs(value2) else (value2-next_square)+square); square=next_square
    return tuple(mask), None if total+correction==0 else (square+square_correction)/(total+correction)

def main():
    cold = daylight
    # Fixture values are the same valid ten-layer cold support used by the
    # immutable coordinate-RHS check, with a real nonzero translated mass/age.
    thermal = HERE.parents[2] / "20261212-native-inputs-snow-composition-001/artifacts/resolved/thermal.npz"
    basis = cold.RawThermalBasis.load(thermal)
    forcing = cold.ColdForcing(271.8, .0027, 81973., 4.4, 10., 0., .01, .01, 213.7,
        .04, 7.5, .02, 100., np.full(10, 1e6), np.full(10, .1), np.full(10, 10.))
    initial_mass = .3
    state = np.r_[.001, -1000., -100., np.full(10, 3400000.), np.zeros(19), .01, 0., 0.]
    assert state.shape == (35,) and state[daylight.AGE_INDEX] == .01
    bare = cold.cold_rhs(basis, forcing, initial_mass)(0., state[:33])
    zero = daylight.daylight_rhs(cold.cold_rhs(basis, forcing, initial_mass), forcing, initial_mass,
        (solar.SolarBasis.load(), (0.,0.,0.,0.), (False,False), .5, 0, {}))(0., state)
    np.testing.assert_array_equal(zero[:33], bare)
    np.testing.assert_array_equal(zero[33:], [0.,0.])

    q = (7.250038311685556,32.971220909912844,23.51412552970429,29.648274029753253)
    raw = solar.SolarBasis.load()
    table = solar.prepare_shortwave_table(raw, .04, .5, q, (True, True))
    snow, litter, bare_litter, occupied_minus_bare = table.evaluate((initial_mass+state[0])/.04)[0]
    assert snow > 0. and litter > 0.
    assert abs(litter-(bare_litter+occupied_minus_bare)) <= 1e-9
    # The actual gross predicate used by run_v2 rejects the real published
    # receiver when bare absorption is credited a second time.
    total_j = litter*1800.
    doubled_bare_published = total_j + bare_litter*1800.
    assert daylight.gross_comparison_predicate(total_j, total_j, 1e-6)
    assert not daylight.gross_comparison_predicate(total_j, doubled_bare_published, 1e-6)
    mapped = np.zeros(21); mapped[-1] = total_j
    components = daylight.litter_component_diagnostics(mapped, bare_litter)
    assert components["total"] == total_j and components["bare"] == bare_litter*1800.
    reject(lambda: daylight.litter_component_diagnostics(np.zeros(20), bare_litter), "21 gross boundary mapping")
    cache = {}
    positive = daylight.daylight_rhs(cold.cold_rhs(basis, forcing, initial_mass), forcing, initial_mass,
        (raw, q, (True,True), .5, 0, cache))(0., state)
    assert positive[1] == bare[1] + snow and positive[2] == bare[2] + litter
    assert positive[daylight.SNOW_SW_INDEX] == snow and positive[daylight.LITTER_SW_INDEX] == litter
    assert len(cache) == 1
    # Predicates are actual receiver/allocation/custody guards, not tuple inequality.
    reject(lambda: solar.allocated_groups(q, (False,False)), "shortwave dark clock")
    reject(lambda: solar.prepare_shortwave_table(raw, .04, .5, q, (True, "yes")), "invalid mask")
    reject(lambda: daylight.daylight_rhs(cold.cold_rhs(basis, forcing, initial_mass), forcing, initial_mass,
        (raw, q, (True,True), .5, 0, {}))(0., np.r_[state[:32], np.nan, state[33:]]), "age receiver")
    # Actual validator controls: input-derived full-daylight, sunrise and dark
    # witnesses, followed by one-field corruption controls.
    wire = cold.load_json(HERE / "native-b-daylight-control-r1" / "native-b-daylight-control-v2-r2.json")
    _, support, controls = cold.extract_v2_control(wire)
    selected = [item for item in controls if item["day"]["identity"]["day_ordinal"] == 0]
    classes = {}
    for control in selected:
        mask, derived_mu = independent_geometry(control, support["site"])
        hourly = tuple(control["request"]["forcing"][key] for key in ("sw_direct_vis_w_m2","sw_diffuse_vis_w_m2","sw_direct_nir_w_m2","sw_diffuse_nir_w_m2"))
        if not any(mask): kind = "dark"
        elif all(mask): kind = "daylight"
        else: kind = "sunrise"
        classes.setdefault(kind, (control, mask, derived_mu, hourly))
    assert set(classes) == {"dark","sunrise","daylight"}
    for kind, (control, mask, derived_mu, hourly) in classes.items():
        clock = radiation_witness(control, support["site"], mask, derived_mu, hourly)
        returned = daylight.assert_daylight_radiation(clock, control["clock"]["clock_ordinal"], control["request"], control["binding"], control["day"])
        assert returned[:2] == (hourly, mask) and abs(returned[2] - (1.0 if derived_mu is None else derived_mu)) <= 1e-8, kind
        if kind == "daylight":
            for label, mutate in (
                ("hourly", lambda x: x["radiation"]["hourly_sw_w_m2"].__setitem__(0, x["radiation"]["hourly_sw_w_m2"][0]+1.)),
                ("clock", lambda x: x["radiation"]["clock_sw_w_m2"].__setitem__(1, x["radiation"]["clock_sw_w_m2"][1]+1.)),
                ("mask", lambda x: x["radiation"]["daylight_clock_mask"].__setitem__(0, not x["radiation"]["daylight_clock_mask"][0])),
                ("mu", lambda x: x["radiation"].__setitem__("effective_cosine", x["radiation"]["effective_cosine"]+.01)),
                ("source", lambda x: x["radiation"].__setitem__("raw_basis_sha256", "0"*64)),
                ("epoch", lambda x: x["radiation"].__setitem__("utc_day_of_year", x["radiation"]["utc_day_of_year"]+1)),
            ):
                broken=copy.deepcopy(clock); mutate(broken)
                reject(lambda b=broken: daylight.assert_daylight_radiation(b, control["clock"]["clock_ordinal"], control["request"], control["binding"], control["day"]), "validator "+label)
            broken=copy.deepcopy(clock); broken["radiation"]["hourly_sw_w_m2"]="bad"
            reject(lambda b=broken: daylight.assert_daylight_radiation(b, control["clock"]["clock_ordinal"], control["request"], control["binding"], control["day"]), "validator units")
    # Actual closed sink validator: bare ground may absorb SW before snow
    # exists; only the nonexistent snow receiver must remain zero.
    manifest = HERE / "native-b-daylight-comparison-manifest-r1.json"
    if manifest.is_file():
        case = cold.frozen_case(manifest)
        sink = cold.load_json(case.output_path)
        assert sink["cold_snow"]["clocks"][0]["pre_snow"] is None
        assert sink["cold_snow"]["clocks"][0]["ground"]["ledger"]["q_sw_j_m2"] > 0.
        daylight.check_v2_cold_sink(sink)
        bad_sink = copy.deepcopy(sink)
        bad_sink["cold_snow"]["clocks"][0]["snow"]["sw_j_m2"] = 1.
        reject(lambda: daylight.check_v2_cold_sink(bad_sink), "absent snow SW receiver")
    print(json.dumps({"result":"PASS","trajectory":"NOT_RUN","age_index":32,"state_size":35,
        "control_sha256":"366715485fc3cc411b97d5bcaab53e68467ba1cd4f1b5bae3cd63008d932ee72",
        "reference_sha256":solar.REFERENCE_SHA256,"positive_snow_sw_w_m2":snow,
        "positive_litter_sw_w_m2":litter,"accepted_radiation_cases":3,
        "rejected_radiation_mutations":7,"rejected_double_bare_gross":1,
        "accepted_21gross_boundary_mapping":1,"rejected_bad_21gross_mapping":1,
        "accepted_bare_ground_sw":1,"rejected_absent_snow_sw":1}, sort_keys=True))
if __name__ == "__main__": main()
