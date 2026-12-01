#!/usr/bin/env python3
"""Independent chronology, output-hash, Parquet-count, and MOFE closure QA.

Run inside the pinned development environment because PyArrow needs its Nix
shared libraries:

  OPENWEPP_TASK_ID=prefix_qa tools/dev/develop .venv/bin/python \
    docs/work-packages/20261126-reset-baseline-qualification-001/artifacts/completion/tlive-qa/reconstruct_prefix_cost_outputs.py \
    docs/work-packages/20261126-reset-baseline-qualification-001/artifacts/completion/tlive-qa/prefix-cost-output-reconstruction.json
"""

from __future__ import annotations

import hashlib
import json
import sys
from pathlib import Path

import pyarrow.parquet as parquet


ROOT = Path(__file__).resolve().parents[6]
OUTPUTS = ROOT / (
    "docs/work-packages/20261126-reset-baseline-qualification-001/"
    "artifacts/completion/zero-k-prefix-cost-outputs"
)
LABELS = ("warmup", "run-0", "run-1", "run-2", "run-3", "run-4")
FILES = ("prefix.wat.parquet", "prefix.pass.parquet", "prefix.water-balance.jsonl")


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def residual_mm(row: dict) -> float:
    """Reconstruct 04_direct_publication.rs MofeMiIdentityAccumulator term.

    The JSONL serializer calls frost upper overflow ``watpdg_mm``.  Its storage
    operands are liquid plus frozen before/after storage respectively.
    This prefix is exactly one inactive OFE, so incoming/downstream transfers
    and the active-router soil-release correction are zero by raw-row check.
    """
    frost = (
        row["frost_net_liquid_delta_mm"]
        + (row["storage_post_frozen_mm"] - row["storage_pre_frozen_mm"])
        + row["watpdg_mm"]
    )
    external = (
        row["interception_mm"]
        + row["ep_mm"]
        + row["es_mm"]
        + row["er_mm"]
        + row["dp_mm"]
        + row["tile_mm"]
        + row["watpdg_mm"]
        + row["outlet_surface_export_mm"]
        + row["outlet_lateral_export_mm"]
    )
    storage_before = row["storage_pre_liquid_mm"] + row["storage_pre_frozen_mm"]
    storage_after = row["storage_post_reconciled_mm"] + row["storage_post_frozen_mm"]
    return (
        row["local_liquid_gross_mm"]
        + frost
        + row["evapotranspiration_storage_return_mm"]
        - external
        - (storage_after - storage_before)
    )


def inspect(label: str) -> dict:
    directory = OUTPUTS / label
    rows = [json.loads(line) for line in (directory / FILES[2]).read_text().splitlines()]
    hashes = {name: digest(directory / name) for name in FILES}
    omitted_terms_zero = all(
        row["active_soil_release_m3"] == 0.0
        and row["active_solver_injected_m3"] == 0.0
        and row["active_solver_inflow_m3"] == 0.0
        and row["active_solver_outflow_m3"] == 0.0
        and row["active_mesh_storage_delta_m3"] == 0.0
        and row["active_clamp_m3"] == 0.0
        and all(value == 0.0 for value in row["incoming_surface_hourly_m_upstream_basis"])
        and all(value == 0.0 for value in row["incoming_lateral_hourly_m_upstream_basis"])
        and all(value == 0.0 for value in row["outgoing_surface_hourly_m_sender_basis"])
        and all(value == 0.0 for value in row["outgoing_lateral_hourly_m_sender_basis"])
        for row in rows
    )
    return {
        "jsonl_rows": len(rows),
        "sim_day_indices_exact_1_to_83": [row["sim_day_index"] for row in rows]
        == list(range(1, 84)),
        "ofe_ids": sorted({row["ofe_id"] for row in rows}),
        "active_router_rows": sum(row["active_router_owned"] for row in rows),
        "omitted_transfer_and_active_terms_zero": omitted_terms_zero,
        "max_abs_mofe_residual_mm": max(abs(residual_mm(row)) for row in rows),
        "wat_parquet_rows": parquet.ParquetFile(directory / FILES[0]).metadata.num_rows,
        "pass_parquet_rows": parquet.ParquetFile(directory / FILES[1]).metadata.num_rows,
        "sha256": hashes,
    }


def main(destination: Path) -> None:
    runs = {label: inspect(label) for label in LABELS}
    reference = runs["warmup"]["sha256"]
    for run in runs.values():
        run["hashes_match_warmup"] = run["sha256"] == reference
    result = {
        "schema": "openwepp-prefix-cost-secondary-qa-reconstruction-v1",
        "evidence_class": "Ran: independent read-only reconstruction from retained outputs; no model execution",
        "source_commit": "54150518611d078a8b58501cd157973dcd9b4cb1",
        "runs": runs,
        "all_hashes_identical": all(run["hashes_match_warmup"] for run in runs.values()),
        "all_chronologies_complete": all(
            run["jsonl_rows"] == 83
            and run["sim_day_indices_exact_1_to_83"]
            and run["ofe_ids"] == [1]
            and run["omitted_transfer_and_active_terms_zero"]
            and run["wat_parquet_rows"] == 83
            and run["pass_parquet_rows"] == 83
            for run in runs.values()
        ),
        "max_abs_mofe_residual_mm": max(
            run["max_abs_mofe_residual_mm"] for run in runs.values()
        ),
        "per_element_guard_mm": 1.0e-11,
        "limits": [
            "This verifies only retained warm 83-day one-OFE prefix outputs.",
            "It does not establish day-84/full-trajectory, authentic campaign, cold, scaling, whole-run, or release qualification.",
        ],
    }
    destination.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
