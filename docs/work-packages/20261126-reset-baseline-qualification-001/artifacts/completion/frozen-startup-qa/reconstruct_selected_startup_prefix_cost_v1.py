#!/usr/bin/env python3
"""Independent read-only audit of the frozen selected-startup cost prefix.

Uses only the retained six process outputs and custody records.  It does not
build or run openWEPP.  Invoke with the repository local interpreter:

  .venv/bin/python reconstruct_selected_startup_prefix_cost_v1.py \
    selected-startup-prefix-cost-v1.json
"""

from __future__ import annotations

import hashlib
import json
import subprocess
import sys
from pathlib import Path


ROOT = Path("/workdir/openWEPP-ecohydrology-reset")
ART = ROOT / "docs/work-packages/20261126-reset-baseline-qualification-001/artifacts/completion"
RESULT = ART / "frozen-startup-prefix-cost-result.json"
FREEZE = ART / "frozen-startup-prefix-cost-frozen.json"
BUILD = ART / "frozen-startup-prefix-cost-release-build-source.json"
BUILD_JSONL = ART / "frozen-startup-prefix-cost-release-build.jsonl"
LABELS = ("warmup", "run-0", "run-1", "run-2", "run-3", "run-4")
FILES = ("prefix.wat.parquet", "prefix.pass.parquet", "prefix.water-balance.jsonl")


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def residual_mm(row: dict) -> float:
    """Independent form of the inactive single-OFE publication identity."""
    frost = (
        row["frost_net_liquid_delta_mm"]
        + row["storage_post_frozen_mm"]
        - row["storage_pre_frozen_mm"]
        + row["watpdg_mm"]
    )
    external = sum(
        row[key]
        for key in (
            "interception_mm", "ep_mm", "es_mm", "er_mm", "dp_mm", "tile_mm",
            "watpdg_mm", "outlet_surface_export_mm", "outlet_lateral_export_mm",
        )
    )
    storage_change = (
        row["storage_post_reconciled_mm"] + row["storage_post_frozen_mm"]
        - row["storage_pre_liquid_mm"] - row["storage_pre_frozen_mm"]
    )
    return (
        row["local_liquid_gross_mm"] + frost
        + row["evapotranspiration_storage_return_mm"] - external - storage_change
    )


def inspect_output(label: str) -> dict:
    directory = ART / "frozen-startup-prefix-cost-outputs" / label
    hashes = {name: sha256(directory / name) for name in FILES}
    rows = [json.loads(line) for line in (directory / FILES[-1]).read_text().splitlines()]
    inactive = all(
        not row["active_router_owned"]
        and row["active_soil_release_m3"] == 0.0
        and row["active_solver_injected_m3"] == 0.0
        and row["active_solver_inflow_m3"] == 0.0
        and row["active_solver_outflow_m3"] == 0.0
        and row["active_mesh_storage_delta_m3"] == 0.0
        and row["active_clamp_m3"] == 0.0
        and all(v == 0.0 for v in row["incoming_surface_hourly_m_upstream_basis"])
        and all(v == 0.0 for v in row["incoming_lateral_hourly_m_upstream_basis"])
        and all(v == 0.0 for v in row["outgoing_surface_hourly_m_sender_basis"])
        and all(v == 0.0 for v in row["outgoing_lateral_hourly_m_sender_basis"])
        for row in rows
    )
    return {
        "sha256": hashes,
        "jsonl_rows": len(rows),
        "sim_day_indices_exact_1_to_83": [row["sim_day_index"] for row in rows] == list(range(1, 84)),
        "ofe_ids": sorted({row["ofe_id"] for row in rows}),
        "inactive_single_ofe_operands": inactive,
        "max_abs_closure_residual_mm": max(abs(residual_mm(row)) for row in rows),
        "parquet_magic": {name: (directory / name).read_bytes()[:4] == b"PAR1" for name in FILES[:2]},
    }


def main(destination: Path) -> None:
    result = json.loads(RESULT.read_text())
    freeze = json.loads(FREEZE.read_text())
    build = json.loads(BUILD.read_text())
    source = freeze["source_commit"]
    source_status = subprocess.check_output(
        ["git", "status", "--porcelain", "--", "crates", "tests", "Cargo.toml", "Cargo.lock", "docs/specifications/science-contracts/contracts"],
        cwd=ROOT, text=True,
    ).splitlines()
    observed = {label: inspect_output(label) for label in LABELS}
    reference = observed["warmup"]["sha256"]
    for value in observed.values():
        value["hashes_match_warmup"] = value["sha256"] == reference
    runs = result["runs"]
    cpu_total = sum(run["user_seconds"] + run["system_seconds"] for run in runs)
    days = len(runs) * freeze["completed_ofe_days_per_process"]
    reconstructed_cpu = cpu_total * 1_000_000 / days
    output = {
        "schema": "openwepp-selected-startup-prefix-cost-secondary-qa-v1",
        "evidence_class": "Ran: independent read-only reconstruction of retained outputs/custody; no build or model execution by reviewer",
        "source_commit": source,
        "current_head": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "source_scope_clean_now": source_status == [],
        "release_build_custody": {
            "exit_code_zero": build["exit_code"] == 0,
            "source_matches_freeze": build["source_commit"] == source,
            "build_jsonl_sha_matches": sha256(BUILD_JSONL) == build["jsonl_sha256"],
            "retained_binary_sha_matches": sha256(Path(freeze["retained_binary"])) == freeze["binary_sha256"],
            "retained_binary_bytes": Path(freeze["retained_binary"]).stat().st_size,
        },
        "fixture_hashes_match_freeze_now": {
            path: sha256(ROOT / path) == digest for path, digest in freeze["fixture_sha256"].items()
        },
        "process_logs": {
            label: {
                "one_completed_days_marker": (ART / f"frozen-startup-prefix-cost-{label}.log").read_text().count("completed_ofe_days=83") == 1,
                "one_output_marker": (ART / f"frozen-startup-prefix-cost-{label}.log").read_text().count("prefix_output_dir=") == 1,
                "reports_test_ok": "test result: ok. 1 passed" in (ART / f"frozen-startup-prefix-cost-{label}.log").read_text(),
            } for label in LABELS
        },
        "outputs": observed,
        "all_six_byte_identical": all(value["hashes_match_warmup"] for value in observed.values()),
        "all_six_chronology_complete": all(
            value["jsonl_rows"] == 83 and value["sim_day_indices_exact_1_to_83"]
            and value["ofe_ids"] == [1] and value["inactive_single_ofe_operands"]
            and all(value["parquet_magic"].values()) for value in observed.values()
        ),
        "max_abs_raw_closure_residual_mm": max(value["max_abs_closure_residual_mm"] for value in observed.values()),
        "closure_guard_mm": 1.0e-11,
        "cost_denominator": {"measured_processes": len(runs), "completed_ofe_days_per_process": 83, "completed_ofe_days": days},
        "cpu_us_per_completed_ofe_day_reconstructed": reconstructed_cpu,
        "cpu_us_per_completed_ofe_day_reported": result["cpu_us_per_completed_ofe_day_upper_bound"],
        "wall_us_per_completed_ofe_day_min_max": [min(run["wall_us_per_completed_ofe_day"] for run in runs), max(run["wall_us_per_completed_ofe_day"] for run in runs)],
        "peak_child_rss_mib_all_runs": sorted({run["peak_child_rss_mib"] for run in runs}),
        "limits": [
            "The warmup is retained for byte-output comparison but excluded from the 415-day cost denominator.",
            "This proves deterministic retained artifacts for six independent single-process executions only; it is not cross-host or compiler determinism.",
            "It covers selected one-OFE P313 days 1-83 only, not day 84, full trajectory, cold, scaling, authentic campaign, or release qualification.",
        ],
    }
    destination.write_text(json.dumps(output, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
