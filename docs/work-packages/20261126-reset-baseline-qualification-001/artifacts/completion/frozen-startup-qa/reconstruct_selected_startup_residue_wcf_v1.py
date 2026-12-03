#!/usr/bin/env python3
"""Independent cropland flat-residue WCF arithmetic oracle.

Pinned authority: dac3c950, src/infpar.for:237-265 and src/decomp.for:470-484.
`liquid_water_m` is the current direct liquid-store representation used by
the production state: theta_m + residual_theta * (depth_m - frozen_depth_m).
No candidate implementation is imported.
"""
import json


def wcf(cells):
    total_depth = sum(cell["depth_m"] for cell in cells)
    liquid_water_m = sum(
        cell["theta_m"]
        + cell["residual_theta"] * (cell["depth_m"] - cell["frozen_depth_m"])
        for cell in cells
    )
    average_porosity = sum(cell["porosity"] * cell["depth_m"] for cell in cells) / total_depth
    sumwat = liquid_water_m / total_depth
    optwat = .60 * average_porosity
    return dict(
        total_depth_m=total_depth,
        liquid_water_m=liquid_water_m,
        average_porosity=average_porosity,
        sumwat=sumwat,
        optwat=optwat,
        water_factor=sumwat / optwat if sumwat <= optwat else optwat / sumwat,
    )


def main():
    selected_cells = [
        dict(depth_m=.10, porosity=.40, theta_m=.02, residual_theta=.10, frozen_depth_m=.04),
        dict(depth_m=.10, porosity=.60, theta_m=.04, residual_theta=.20, frozen_depth_m=.01),
    ]
    compatibility_cell = [
        dict(depth_m=.20, porosity=.50, theta_m=.10, residual_theta=.20, frozen_depth_m=.10),
    ]
    document = dict(
        provenance=dict(
            baseline_commit="dac3c950d8b16cc73774bf5ce2e7e11f80baac70",
            citations=[
                "infpar.for:237-265 (first two TILAGE cells, thickness-weighted porosity)",
                "decomp.for:470-484 (sumwat and optwat WCF branches)",
            ],
        ),
        selected_startup_tillage_pair=dict(cells=selected_cells, expected=wcf(selected_cells)),
        compatibility_normalized_cell=dict(cells=compatibility_cell, expected=wcf(compatibility_cell)),
        sensitivity=dict(
            selected_cell_1_liquid_water_m=.026,
            selected_cell_2_liquid_water_m=.058,
            selected_pair_factor="0.30 / 0.42 = 0.7142857142857143",
            compatibility_factor="0.30 / 0.60 = 0.5",
        ),
        required_mode_guards=[
            "selected mode: exactly two contiguous current 0.10-m cells",
            "compatibility mode: exactly one current 0.20-m cell",
            "each operand has finite nonnegative theta/residual/frozen depth, 0 < porosity <= 1, and frozen depth <= cell depth",
        ],
        not_covered="Full decomposition custody, temperature/rain factors, and runner chronology.",
    )
    print(json.dumps(document, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
