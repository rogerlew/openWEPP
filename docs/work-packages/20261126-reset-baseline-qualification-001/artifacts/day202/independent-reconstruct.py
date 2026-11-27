#!/usr/bin/env python3
"""Independent high-precision reconstruction of the bounded day-202 diagnostic.

The diagnostic prints Rust f64 values with round-trip Debug formatting.  Each
token is parsed to float first, then converted with Decimal.from_float so the
calculation uses the exact captured binary64 value rather than its short text.
"""

from __future__ import annotations

import json
import re
import struct
import sys
from decimal import Decimal, getcontext
from pathlib import Path

getcontext().prec = 100


def exact(token: str) -> Decimal:
    return Decimal.from_float(float(token))


def field(text: str, name: str) -> Decimal:
    match = re.search(rf"(?:^|[, (])\s*{re.escape(name)}\s*[=:]\s*([^, )]+)", text)
    if match is None:
        raise ValueError(f"missing {name}")
    return exact(match.group(1))


def magnitude(value: Decimal) -> dict[str, str]:
    return {"m": str(value), "mm": str(value * Decimal(1000))}


def tuple_array(text: str, label: str) -> list[tuple[Decimal, ...]]:
    match = re.search(rf"{re.escape(label)}=\[(.*?)\](?:\s+[a-z_]+=|$)", text)
    if match is None:
        raise ValueError(f"missing {label}")
    return [
        tuple(exact(token.strip()) for token in item.split(","))
        for item in re.findall(r"\(([^)]*)\)", match.group(1))
    ]


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: independent-reconstruct.py INPUT.stderr OUTPUT.json")
    source = Path(sys.argv[1])
    destination = Path(sys.argv[2])
    source_text = source.read_text()
    lines = source_text.splitlines()
    seam = next(line for line in lines if "DAY202_DIAG seam day=202 lane=1" in line)
    day201 = next(line for line in lines if "DAY202_DIAG day=201 lane=1" in line)
    day = next(line for line in lines if "DAY202_DIAG day=202 lane=1" in line)
    operators = next(line for line in lines if "DAY202_DIAG operators day=202 lane=1" in line)

    percolation = operators.split(" percolation=DirectPercolationState {", 1)[1].split(
        " subsurface_compute=", 1
    )[0]
    subsurface = operators.split(" subsurface_compute=DirectSubsurfaceComputeState {", 1)[
        1
    ].split(" evapotranspiration_surface=", 1)[0]
    surface = operators.split(
        " evapotranspiration_surface=DirectEvapotranspirationSurfaceState {", 1
    )[1]

    committed = field(seam, "committed_liquid")
    seeded = field(seam, "seeded_liquid")
    pre = field(day, "pre_liquid")
    storage_initial = field(day, "initial")
    reconciled = field(day, "reconciled")
    final_layers = field(day, "aggregate_layers")
    day201_reconciled = field(day201, "reconciled")
    day201_final_layers = tuple_array(day201, "final_layers")
    day202_committed_layers = tuple_array(seam, "committed_layers")
    day202_input_layers = tuple_array(day, "input_layers")
    captured_final_layers = tuple_array(day, "final_layers")
    day201_final_commit_projection = [
        (layer[1], layer[3], layer[4]) for layer in day201_final_layers
    ]
    day202_input_commit_projection = [
        (layer[1], layer[3], layer[4]) for layer in day202_input_layers
    ]
    layer_transition_deltas = [
        abs(left - right)
        for source_layers, target_layers in (
            (day201_final_commit_projection, day202_committed_layers),
            (day202_committed_layers, day202_input_commit_projection),
        )
        for source, target in zip(source_layers, target_layers)
        for left, right in zip(source, target)
    ]

    independent_layer_total = sum(
        (
            theta + residual * max(depth - frozen_depth, Decimal(0))
            for depth, theta, residual, frozen_depth, _frozen_water in captured_final_layers
        ),
        Decimal(0),
    )
    binary64_layer_total = 0.0
    for depth, theta, residual, frozen_depth, _frozen_water in captured_final_layers:
        unfrozen_depth = max(float(depth) - float(frozen_depth), 0.0)
        binary64_layer_total += float(theta) + float(residual) * unfrozen_depth

    percolation_before = field(percolation, "soil_water_before_m")
    percolation_computed_before = field(percolation, "computed_soil_water_before_m")
    percolation_after = field(percolation, "soil_water_after_m")
    deep = field(percolation, "deep_seepage_m")

    surface_before = field(surface, "soil_water_before_m")
    surface_after = field(surface, "soil_water_after_soil_evap_m")
    soil_evap = field(surface, "soil_evaporation_m")
    surface_withdrawal_match = re.search(
        r"layer_soil_evaporation_withdrawal_m: \[([^,\]]+)", surface
    )
    if surface_withdrawal_match is None:
        raise ValueError("missing top-layer soil evaporation withdrawal")
    surface_withdrawal = exact(surface_withdrawal_match.group(1))
    top_input_match = re.search(r"input_layers=\[\([^,]+, ([^,]+)", day)
    if top_input_match is None:
        raise ValueError("missing input top-layer theta")
    top_input = exact(top_input_match.group(1))

    subsurface_before = field(subsurface, "soil_water_before_m")
    subsurface_after = field(subsurface, "soil_water_after_m")
    subsurface_loss = field(subsurface, "subsurface_loss_m")

    root_before = field(day, "before")
    root_after = field(day, "after")
    uptake = field(day, "uptake_actual")

    storage_et = field(day, "et")
    storage_deep = field(day, "deep")
    storage_subsurface = field(day, "subsurface")
    storage_interception = field(day, "interception")
    storage_precip = field(day, "precip")
    storage_snow = field(day, "snow")
    storage_runon = field(day, "runon")
    storage_frost = field(day, "frost")
    storage_return = field(day, "et_return")
    liquid_input = field(day, "liquid")
    projected_q = field(day, "q")
    projected_lateral = field(day, "lateral")
    projected_tile = field(day, "tile")
    projected_soil_et = field(day, "soil_et")
    projected_residue_et = field(day, "residue_et")
    projected_plant_et = field(day, "plant_et")

    surface_layer_draw = surface_before - surface_after
    unbooked_surface_loss = surface_layer_draw - soil_evap
    top_remainder_before_zero = top_input - surface_withdrawal
    logged_residual_match = re.search(r"residual_mm=([^ ]+)", source_text)
    if logged_residual_match is None:
        raise ValueError("missing runtime residual")
    logged_residual_m = exact(logged_residual_match.group(1)) / Decimal(1000)
    scalar_rebuilt = (
        storage_initial
        + storage_precip
        + storage_snow
        + storage_runon
        + storage_frost
        + storage_return
        - storage_interception
        - storage_et
        - storage_deep
        - storage_subsurface
    )
    independent_residual = pre - storage_et - storage_deep - storage_subsurface - final_layers

    # Replay the Rust guard in its native binary64 operation order and units.
    # This is intentionally separate from the Decimal decomposition above.
    gross_mm = float(liquid_input + storage_interception) * 1000.0
    interception_mm = float(storage_interception) * 1000.0
    ep_mm = float(projected_plant_et) * 1000.0
    es_mm = float(projected_soil_et) * 1000.0
    er_mm = float(projected_residue_et) * 1000.0
    dp_mm = float(storage_deep) * 1000.0
    tile_mm = float(projected_tile) * 1000.0
    outlet_surface_mm = float(projected_q) * 1000.0
    outlet_lateral_mm = float(projected_lateral) * 1000.0
    external_out_mm = (
        interception_mm
        + ep_mm
        + es_mm
        + er_mm
        + dp_mm
        + tile_mm
        + 0.0
        + outlet_surface_mm
        + outlet_lateral_mm
    )
    storage_before_mm = (float(pre) + 0.0) * 1000.0
    storage_after_mm = (float(final_layers) + 0.0) * 1000.0
    storage_delta_mm = storage_after_mm - storage_before_mm
    guard_replay_mm = (
        gross_mm + 0.0 + 0.0 + 0.0 - external_out_mm - 0.0 - 0.0 - storage_delta_mm
    )

    checks = {
        "commit_to_seed": seeded - committed,
        "day201_reconciled_to_day202_committed": committed - day201_reconciled,
        "seed_to_pre_snapshot": pre - seeded,
        "pre_snapshot_to_storage_initial": storage_initial - pre,
        "initial_scalar_minus_initial_layer_aggregate": percolation_before
        - percolation_computed_before,
        "percolation_scalar_residual": percolation_before - deep - percolation_after,
        "surface_layer_draw": surface_layer_draw,
        "published_soil_evaporation": soil_evap,
        "unbooked_surface_zeroing_loss": unbooked_surface_loss,
        "top_remainder_before_zero": top_remainder_before_zero,
        "subsurface_scalar_residual": subsurface_before
        - subsurface_loss
        - subsurface_after,
        "root_uptake_scalar_residual": root_before - uptake - root_after,
        "storage_reconciliation_rebuild_minus_published": scalar_rebuilt - reconciled,
        "independent_day_residual": independent_residual,
        "independent_residual_minus_unbooked_zeroing": independent_residual
        - unbooked_surface_loss,
        "independent_residual_minus_top_remainder": independent_residual
        - top_remainder_before_zero,
        "runtime_logged_residual": logged_residual_m,
        "runtime_logged_minus_top_remainder": logged_residual_m
        - top_remainder_before_zero,
        "reconciled_minus_final_layer_aggregate": reconciled - final_layers,
        "independent_layer_total_minus_producer_aggregate": independent_layer_total
        - final_layers,
        "independent_day_residual_from_layer_tuples_and_individual_et": pre
        - projected_plant_et
        - projected_soil_et
        - projected_residue_et
        - storage_deep
        - projected_lateral
        - independent_layer_total,
    }
    result = {
        "evidence_class": "diagnostic f64 operands reconstructed with Decimal.from_float",
        "precision_digits": getcontext().prec,
        "source": str(source),
        "day": 202,
        "lane": 1,
        "checks": {name: magnitude(value) for name, value in checks.items()},
        "binary64_guard_replay": {
            "residual_mm": repr(guard_replay_mm),
            "hex_float": guard_replay_mm.hex(),
            "bits_be": struct.pack(">d", guard_replay_mm).hex(),
            "equals_runtime_logged_f64": guard_replay_mm
            == float(logged_residual_match.group(1)),
            "counterfactual_after_restoring_positive_remainder_mm_decimal": str(
                Decimal.from_float(guard_replay_mm)
                - top_remainder_before_zero * Decimal(1000)
            ),
            "counterfactual_note": "arithmetic subtraction only; no corrected executable was run",
        },
        "layer_aggregation": {
            "captured_layer_count": len(captured_final_layers),
            "binary64_fold": repr(binary64_layer_total),
            "producer_aggregate": repr(float(final_layers)),
            "binary64_fold_equals_producer": binary64_layer_total == float(final_layers),
            "binary64_fold_bits_be": struct.pack(">d", binary64_layer_total).hex(),
            "producer_bits_be": struct.pack(">d", float(final_layers)).hex(),
            "decimal_exact_total_of_captured_f64_terms_m": str(independent_layer_total),
        },
        "layer_transition": {
            "day201_final_equals_day202_committed": day201_final_commit_projection
            == day202_committed_layers,
            "day202_committed_equals_day202_input": day202_committed_layers
            == day202_input_commit_projection,
            "maximum_component_delta_m": str(max(layer_transition_deltas)),
        },
        "classification": {
            "capture": "pre-day commit/seed/snapshot continuity is exact",
            "state_transfer": "initial scalar/layer difference is binary64 noise only",
            "operation": "soil-evaporation layer canonicalization zeroes the positive post-withdrawal remainder without booking it as a flux",
            "physics": "not implicated by this diagnostic",
            "authority_caveat": "the pinned Fortran baseline contains the same sub-1e-10 cleanup; changing it requires explicit adjudication against SC-EVAP-001 layer-derived aggregate and SC-WATBAL-001 TOL-WATBAL-007, not an unrecorded parity deviation",
        },
        "source_operation": {
            "file": "crates/openwepp-hillslope-orchestrator/src/direct_runtime/evapotranspiration.rs",
            "lines": "1578-1585",
            "predicate": "after modeled withdrawal, theta_m < 1e-10 => theta_m = 0",
        },
    }
    destination.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
