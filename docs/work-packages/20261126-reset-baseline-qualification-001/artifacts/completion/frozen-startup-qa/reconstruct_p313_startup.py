#!/usr/bin/env python3
"""Independent pinned-baseline p313 INPUT -> TILAGE -> SCON seed oracle.

Sources, all at dac3c950d8b16cc73774bf5ce2e7e11f80baac70:
INPUT input.for:610-629, 684-930; TILAGE tilage.for:519-667;
SCON scon.for:160-345, 377-516. Input is the selected p313.sol fixture.
This does not call or copy the candidate implementation.
"""
import json

# p313.sol lines 101-106, after INPUT's explicit units/OM normalization.
# depth is the cumulative `solth1` legacy representation; INPUT adds .2 m to
# its last record before it constructs the fixed .2-m source grid.
RAW = [
    dict(depth=.150, bd=1470., ssc_mm_h=15., fc=.2978, wp=.1407, sand=.40, clay=.20, om=.0125, cec=11.3, rfg=.09),
    dict(depth=.200, bd=1430., ssc_mm_h=15., fc=.3337, wp=.1783, sand=.35, clay=.26, om=.0125, cec=21.2, rfg=.17),
    dict(depth=.380, bd=1430., ssc_mm_h=36., fc=.3337, wp=.1783, sand=.35, clay=.26, om=.0125, cec=21.2, rfg=.17),
    dict(depth=.810, bd=1550., ssc_mm_h=36., fc=.3310, wp=.1786, sand=.35, clay=.26, om=.0040, cec=20.3, rfg=.16),
    dict(depth=1.200, bd=1620., ssc_mm_h=108., fc=.2129, wp=.1106, sand=.55, clay=.15, om=.0015, cec=11.9, rfg=.15),
]
SAT = .75

def weighted(interval_start, interval_end):
    width = interval_end - interval_start
    result = {k: 0.0 for k in RAW[0] if k != "depth"}
    lower = 0.0
    for raw in RAW:
        upper = raw["depth"]
        overlap = max(0.0, min(interval_end, upper) - max(interval_start, lower))
        if overlap:
            for key in result:
                result[key] += raw[key] * overlap / width
        lower = upper
    result["dg_m"] = width
    result["bottom_m"] = interval_end
    result["ssc_m_s"] = result.pop("ssc_mm_h") / 3.6e6
    return result

def scon(layer):
    # SCON receives post-TILAGE dg/properties.  p313 has positive measured
    # bulk density and conductivity, so its zero/tiny-SSC estimate is not used.
    dg = layer["dg_m"]
    cecc = layer["cec"] - layer["om"] * (142.0 + 170.0 * dg)
    solcon = min(.65, max(.15, cecc / (100.0 * layer["clay"])))
    bd = layer["bd"]
    oca = 3.80 + 1.9*layer["clay"]**2 - 3.365*layer["sand"] + 12.6*solcon*layer["clay"] + 100.0*layer["om"]*(layer["sand"]/2.0)**2
    coca = 1.0 - oca/100.0
    cpm = 1.0 - layer["rfg"]*bd / (layer["rfg"]*bd + 2650.0*(1.0-layer["rfg"]))
    por = ((2650.0-bd)/2650.0) * coca
    fc = layer["fc"] * cpm
    wp = layer["wp"] * cpm
    # All p313 measured FC/WP values remain below the subsequent SCON caps.
    if fc/por > .83:
        scale = fc/(por*.83); fc = por*.83; wp /= scale
    wp = max(wp, .01); fc = max(fc, .01)
    st = ((SAT*por)*cpm - wp) * dg
    if st < 1e-10: st = 0.0
    ul = (por-wp)*dg
    return dict(**layer, cecc=cecc, solcon=solcon, coca=coca, cpm=cpm, por=por,
                thetfc=fc, thetdr=wp, st_m=st, ul_m=ul,
                ssc_estimation_selected=False)

def main():
    # INPUT's fixed corrected/source grid: six .2 m intervals through 1.2 m.
    input_grid = [weighted(i*.2, (i+1)*.2) for i in range(6)]
    # Default TILAGE: primary .2 m average is input layer 1 exactly, copied
    # to the .1 m secondary and .2 m primary layers; remaining input layers
    # are copied in index order. TILAGE runs before SCON.
    simulation = []
    for bottom, thickness, source in [( .1,.1,input_grid[0]), (.2,.1,input_grid[0])]:
        x = dict(source); x["dg_m"] = thickness; x["bottom_m"] = bottom; simulation.append(x)
    for index, source in enumerate(input_grid[1:], start=3):
        x = dict(source); x["bottom_m"] = .2*(index-1); x["dg_m"] = .2; simulation.append(x)
    out = dict(
        provenance=dict(baseline_commit="dac3c950d8b16cc73774bf5ce2e7e11f80baac70",
            p313_fixture="tests/fixtures/disturbed_burn/forest_high_severity_loam/p313.sol",
            p313_sha256="1680abc41ca6371189d1c71bd5ca9caa4045744bceb995a1f5467cb833dee233",
            citations=["input.for:610-629,684-930", "tilage.for:519-667", "scon.for:160-345,377-516", "contin.for:438-505"]),
        controls=dict(solwpv=9002, ksflag=0, ksatadj=1, ksatfac=100., ksatrec=.3,
                      initial_saturation=SAT, initial_frost_depth_m=0., frost_dispatch="inactive: ksflag=0"),
        input_normalized_grid=input_grid,
        default_tilage_grid_before_scon=simulation,
        scon_seed=[scon(x) for x in simulation],
        covered="INPUT normalization/fixed grid; default TILAGE; SCON initial properties/stores",
        not_covered="SOIL/INFPAR final ks, 9002 ksatadj, WATBAL redistribution, and runtime chronology require their separate pinned routines/operands.")
    print(json.dumps(out, sort_keys=True, indent=2))
if __name__ == '__main__': main()
