#!/usr/bin/env python3
"""Pinned-baseline p313 INPUT -> TILAGE lateral-conductivity oracle.

This is an independent supplement to reconstruct_p313_startup.py.  It models
only INPUT's harmonic vertical SSC and arithmetic `ui_ssh1` accumulation,
then TILAGE's copy/average rules.  It does not import candidate Rust code.

Baseline: dac3c950d8b16cc73774bf5ce2e7e11f80baac70, src/input.for:675-930
and src/tilage.for:520-667.  Raw fixture fields are p313.sol:102-106.
"""
import hashlib
import json
from pathlib import Path

MM_H_TO_M_S = 3.6e6
# Cumulative bottom depth, vertical SSC [mm/h], layer-local lateral multiplier.
# INPUT overrides SSC in every interval ending <= .2 m to the top SSC; this
# p313 top pair already both equal 15 mm/h, so that rule changes no value.
RAW = [
    (.150, 15.0, 10.0),
    (.200, 15.0, 10.0),
    (.380, 36.0, 10.0),
    (.810, 36.0, 1.0),
    (1.200, 108.0, 1.0),  # INPUT's 200-mm extension of the final record.
]


def normalized_interval(lower, upper):
    """Replicate INPUT's distinct vertical and lateral aggregations."""
    thickness = upper - lower
    cursor = 0.0
    inverse_vertical = 0.0
    lateral_sum = 0.0
    raw_parts = []
    for bottom, vertical_mm_h, anisotropy in RAW:
        overlap = max(0.0, min(upper, bottom) - max(lower, cursor))
        if overlap:
            inverse_vertical += overlap / vertical_mm_h
            lateral_sum += overlap * vertical_mm_h * anisotropy
            raw_parts.append(
                dict(
                    source_bottom_m=bottom,
                    overlap_m=overlap,
                    vertical_ssc_mm_h=vertical_mm_h,
                    anisotropy_ratio=anisotropy,
                )
            )
        cursor = bottom
    return dict(
        bottom_depth_m=upper,
        thickness_m=thickness,
        vertical_ssc_m_s=(thickness / inverse_vertical) / MM_H_TO_M_S,
        lateral_ssh_m_s=(lateral_sum / thickness) / MM_H_TO_M_S,
        raw_parts=raw_parts,
    )


def main():
    source = [normalized_interval(i * .2, (i + 1) * .2) for i in range(6)]
    # TILAGE derives both .1-m top intervals by copying its primary .2-m
    # average, then copies INPUT-normalized intervals 2..6 unchanged.
    simulation = []
    for thickness, bottom in ((.1, .1), (.1, .2)):
        copied = dict(source[0])
        copied.update(thickness_m=thickness, bottom_depth_m=bottom,
                      source_layer_index=1)
        simulation.append(copied)
    for index, layer in enumerate(source[1:], start=2):
        copied = dict(layer)
        copied["source_layer_index"] = index
        simulation.append(copied)

    fixture = Path("tests/fixtures/disturbed_burn/forest_high_severity_loam/p313.sol")
    document = dict(
        provenance=dict(
            baseline_commit="dac3c950d8b16cc73774bf5ce2e7e11f80baac70",
            p313_fixture=str(fixture),
            p313_sha256=hashlib.sha256(fixture.read_bytes()).hexdigest(),
            citations=[
                "p313.sol:102-106 (raw vertical SSC and layer-local anisotropy)",
                "input.for:675-708 (fixed 0.2-m source grid)",
                "input.for:720-844 (harmonic SSC; arithmetic ssc*anisotropy accumulation)",
                "input.for:925-930 (ssc1 and ui_ssh1 finalization)",
                "tilage.for:520-572 (primary/secondary tillage averages)",
                "tilage.for:648-656 (remaining source-layer copies)",
            ],
        ),
        units=dict(vertical_ssc_m_s="m/s", lateral_ssh_m_s="m/s"),
        input_normalized_source_grid=source,
        default_tilage_pre_scon_grid=simulation,
        covered="Source-normalized vertical SSC and lateral SSH, with layer-local anisotropy, through default TILAGE.",
        not_covered="SCON moisture correction, SOIL/INFPAR final conductivity, WATBAL redistribution, and runtime chronology.",
    )
    print(json.dumps(document, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
