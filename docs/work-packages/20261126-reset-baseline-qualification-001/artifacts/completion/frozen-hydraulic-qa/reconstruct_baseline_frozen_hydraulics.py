#!/usr/bin/env python3
"""Independent scalar oracle for pinned WEPP frozen-hydraulic routines.

This is deliberately not a translation of the Rust producer.  It reconstructs
only the arithmetic and branch ordering in the pinned Fortran source:
  * src/saxpar.for:67-135
  * src/saxfun.for:72-140
  * src/frsoil.for:77-145
  * src/getfreezecond.for:39-70
at /workdir/wepp-forest_260430_baseline commit
dac3c950d8b16cc73774bf5ce2e7e11f80baac70.

Run with the repository validation interpreter:
  .venv/bin/python reconstruct_baseline_frozen_hydraulics.py > oracle.json
"""
import json
import math

EPS = 1.0e-12


def saxpar(sand, clay, organic_matter):
    """SAXPAR equations with the legacy tsaxwp log-domain branch."""
    sw1500 = (-0.024 * sand + 0.487 * clay + 0.006 * organic_matter
              + 0.005 * sand * organic_matter - 0.013 * clay * organic_matter
              + 0.068 * sand * clay + 0.031)
    saxwp = sw1500 + 0.14 * sw1500 - 0.02
    sw33 = (-0.251 * sand + 0.195 * clay + 0.011 * organic_matter
            + 0.006 * sand * organic_matter - 0.027 * clay * organic_matter
            + 0.452 * sand * clay + 0.299)
    saxfc = sw33 + 1.283 * sw33**2 - 0.374 * sw33 - 0.015
    sws33 = (0.278 * sand + 0.034 * clay + 0.022 * organic_matter
             - 0.018 * sand * organic_matter - 0.027 * clay * organic_matter
             - 0.584 * sand * clay + 0.078)
    s33 = sws33 + 0.636 * sws33 - 0.107
    spaen = (-21.67 * sand - 27.93 * clay - 81.97 * s33
             + 71.12 * sand * s33 + 8.29 * clay * s33
             + 14.05 * sand * clay + 27.16)
    saxenp = spaen + 0.02 * spaen**2 - 0.113 * spaen - 0.70
    saxpor = saxfc + s33 - 0.097 * sand + 0.043
    tsaxwp = saxwp if saxwp > 0.0 else 1.0e-16
    saxb = (math.log(1500.0) - math.log(33.0)) / (math.log(saxfc) - math.log(tsaxwp))
    saxa = math.exp(math.log(33.0) + saxb * math.log(saxfc))
    saxks = 1930.0 * (saxpor - saxfc)**(3.0 - 1.0 / saxb) / 3.6e6
    return {"saxwp": saxwp, "saxfc": saxfc, "saxenp": saxenp,
            "saxpor": saxpor, "saxB": saxb, "saxA": saxa, "saxks_m_s": saxks}


def saxfun(coeff, varsm):
    """SAXFUN including its potential interpolation denominator guard."""
    varsmc = max(varsm, 0.0)
    if coeff["saxpor"] <= EPS:
        return {"varwtp_m": -150.0, "varkus_m_s": 0.0, "branch": "porosity_guard"}
    den = coeff["saxpor"] - coeff["saxfc"]
    if varsmc < coeff["saxfc"]:
        if varsmc <= coeff["saxwp"] or varsmc <= EPS:
            wtpkpa = 1500.0
            potential_branch = "wp_or_epsilon"
        else:
            wtpkpa = coeff["saxA"] * varsmc**(-coeff["saxB"])
            potential_branch = "dry_power"
        wtpkpa = min(wtpkpa, 1500.0)
    elif varsmc >= coeff["saxpor"]:
        wtpkpa = 0.0
        potential_branch = "saturated"
    elif abs(den) <= EPS:
        wtpkpa = 0.0
        potential_branch = "conditional_denominator_zero"
    else:
        wtpkpa = 33.0 - (33.0 - coeff["saxenp"]) * (varsmc - coeff["saxfc"]) / den
        wtpkpa = max(wtpkpa, coeff["saxenp"])
        potential_branch = "interpolated"
    if varsmc < coeff["saxpor"]:
        ratio = max(varsmc / coeff["saxpor"], 0.0)
        exponent = 3.0 + 2.0 * coeff["saxB"]
        varkus = 0.0 if ratio <= EPS and exponent < 0.0 else coeff["saxks_m_s"] * ratio**exponent
    else:
        varkus = coeff["saxks_m_s"]
    return {"varwtp_m": -wtpkpa / 10.0, "varkus_m_s": max(varkus, 0.0),
            "branch": potential_branch}


def get_freeze_cond(plant_kind, diameter_m, rtmmax, grass_height_m=0.0,
                    shrub_height_m=0.0, tree_height_m=0.0, kfactor=(0.2, 0.5, 0.8)):
    """getFreezeCond selection; kfactor is 0-based Python for Fortran slots 1..3."""
    if plant_kind == "cropland":
        slot = 3 if diameter_m > 0.10 else (2 if rtmmax > 0.0 else 1)
    elif plant_kind == "rangeland":
        slot = 2 if grass_height_m > 0.0 or shrub_height_m > 0.0 else (3 if tree_height_m > 0.0 else 1)
    else:
        raise ValueError("plant_kind must be cropland or rangeland")
    return {"slot_1_based": slot, "kf": kfactor[slot - 1]}


def frsoil(coeff, unfrozen_ssc_m_s, dg_m, ice_m, kf):
    """One frozen soil layer: FRSOIL's fine arithmetic/harmonic aggregation."""
    assert ice_m and dg_m != 0.0
    vardp = dg_m / len(ice_m)
    fine = []
    arithmetic_sum = 0.0
    harmonic_sum = 0.0
    for frozen_ice_m in ice_m:
        if frozen_ice_m > 0.001:
            varsm = coeff["saxpor"] - frozen_ice_m / vardp
            if varsm <= 0.01:
                slks = kf * unfrozen_ssc_m_s
                branch = "heave_or_low_varsm"
            else:
                raw = saxfun(coeff, varsm)["varkus_m_s"]
                if unfrozen_ssc_m_s > EPS and raw / unfrozen_ssc_m_s < kf:
                    slks = kf * unfrozen_ssc_m_s
                    branch = "kfactor_floor"
                else:
                    slks = raw
                    branch = "saxfun_retained"
        else:
            varsm = None
            slks = unfrozen_ssc_m_s
            branch = "ice_threshold_identity"
        arithmetic_sum += vardp * slks
        if abs(slks) > EPS:
            harmonic_sum += vardp / slks
        fine.append({"ice_m": frozen_ice_m, "varsm": varsm, "slks_m_s": slks, "branch": branch})
    ssc = arithmetic_sum / dg_m
    sscv = dg_m / harmonic_sum if abs(harmonic_sum) > EPS else ssc
    return {"ssc_m_s": ssc, "sscv_m_s": sscv, "fine": fine,
            "harmonic_denominator_s": harmonic_sum}


def main():
    regular = saxpar(0.4, 0.2, 0.02)
    near_sand = saxpar(0.99, 0.005, 0.0)  # exercises SAXPAR tsaxwp=1e-16.
    # A positive-but-tiny interval reaches SAXFUN's abs(den)<=eps branch;
    # equality would instead take the preceding saturation branch.
    degenerate = dict(regular, saxpor=regular["saxfc"] + 5.0e-13)
    slots = {
        "cropland_annual_or_bare": get_freeze_cond("cropland", 0.10, 0.0),
        "cropland_perennial": get_freeze_cond("cropland", 0.10, 1.0),
        "cropland_tree_diameter": get_freeze_cond("cropland", 0.1000001, 0.0),
        "rangeland_grass": get_freeze_cond("rangeland", 0.0, 0.0, grass_height_m=0.01),
        "rangeland_tree": get_freeze_cond("rangeland", 0.0, 0.0, tree_height_m=0.01),
        "rangeland_bare": get_freeze_cond("rangeland", 0.0, 0.0),
    }
    results = {
        "provenance": {"baseline_commit": "dac3c950d8b16cc73774bf5ce2e7e11f80baac70",
                       "sources": {"saxpar": "src/saxpar.for:67-135", "saxfun": "src/saxfun.for:72-140",
                                   "frsoil": "src/frsoil.for:77-145", "getFreezeCond": "src/getfreezecond.for:39-70"},
                       "units": "conductivity m/s; depth m; normalized texture fractions"},
        "regular_coefficients": regular,
        "near_sand_tsaxwp_branch_coefficients": near_sand,
        "freeze_factor_selection": slots,
        "saxfun_conditional_denominator": saxfun(degenerate, degenerate["saxfc"] + 2.0e-13),
        "frsoil_regular_amplification": frsoil(regular, 1.0e-12, 0.05, [0.0011], 0.5),
        "frsoil_ice_threshold_identity": frsoil(regular, 1.0e-6, 0.05, [0.001], 0.5),
        "frsoil_heave_low_varsm": frsoil(regular, 1.0e-6, 0.05, [0.05], 0.5),
        "frsoil_zero_tiny_harmonic": {
            "zero_and_tiny": frsoil(regular, 0.0, 0.10, [0.0, 0.0], 0.5),
            "two_tiny": {"ssc_m_s": 1.0e-12, "sscv_m_s": frsoil(regular, 1.0e-12, 0.10, [0.001, 0.001], 0.5)["sscv_m_s"]},
            "tiny_and_regular": {"ssc_m_s": 5.000005e-7, "sscv_m_s": 2.0e-6,
                                 "note": "direct FRSOIL aggregation for fine K=[1e-12,1e-6] m/s"},
        },
    }
    print(json.dumps(results, indent=2, sort_keys=True, allow_nan=False))


if __name__ == "__main__":
    main()
