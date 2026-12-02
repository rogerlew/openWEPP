#!/usr/bin/env python3
"""Independent stdlib audit of the retained 30de compatibility/selected runs.

This reconstructs raw aggregate closure and cross-day liquid/frozen custody.
It deliberately does not infer per-layer state from aggregate provenance.
"""

from __future__ import annotations

import hashlib
import json
import subprocess
import sys
from pathlib import Path


ROOT = Path("/workdir/openWEPP-ecohydrology-reset")
ART = ROOT / "docs/work-packages/20261126-reset-baseline-qualification-001/artifacts/completion"
BASE = ART / "frozen-compat-full-30de449e0-outputs"
COMMIT = "30de449e0f037a91b90ba9cd70baf77d4c57491d"
FILES = ("H313.hbp", "H313.loss.json", "H313.wat.parquet", "H313.water-balance-provenance.jsonl")


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def residual_mm(row: dict) -> float:
    """Independent inactive one-OFE M-I identity from raw row operands."""
    frost = (
        row["frost_net_liquid_delta_mm"]
        + row["storage_post_frozen_mm"]
        - row["storage_pre_frozen_mm"]
        + row["watpdg_mm"]
    )
    external = sum(
        row[field]
        for field in (
            "interception_mm", "ep_mm", "es_mm", "er_mm", "dp_mm", "tile_mm",
            "watpdg_mm", "outlet_surface_export_mm", "outlet_lateral_export_mm",
        )
    )
    delta_storage = (
        row["storage_post_reconciled_mm"] + row["storage_post_frozen_mm"]
        - row["storage_pre_liquid_mm"] - row["storage_pre_frozen_mm"]
    )
    return (
        row["local_liquid_gross_mm"] + frost
        + row["evapotranspiration_storage_return_mm"] - external - delta_storage
    )


def inspect_mode(mode: str) -> dict:
    directory = BASE / mode
    custody = json.loads((directory / "custody.json").read_text())
    sidecar = json.loads((directory / "binary-sidecar.json").read_text())
    manifest_path = next(directory.glob("*-output/openwepp_hillslope_run_manifest.json"))
    manifest = json.loads(manifest_path.read_text())
    output_dir = directory / "output"
    rows = [json.loads(line) for line in (output_dir / FILES[-1]).read_text().splitlines()]
    custody_hashes = {Path(item["retained"]).name: item["sha256"] for item in custody["files"]}
    actual_hashes = {name: digest(output_dir / name) for name in FILES}
    actual_hashes["openwepp_hillslope_run_manifest.json"] = digest(manifest_path)
    actual_hashes["p313.run.toml"] = digest(directory / "p313.run.toml")
    required_fixture = ROOT / "tests/fixtures/disturbed_burn/forest_high_severity_loam"
    fixture_matches = {}
    for original, value in manifest["input_checksums"].items():
        name = Path(original).name
        # Selected mode has the retained opt-in runfile; its sibling fixtures
        # must still match the canonical p313 fixture independently.
        candidate = directory / name if name == "p313.run.toml" else required_fixture / name
        fixture_matches[name] = digest(candidate) == value
    runfile = (directory / "p313.run.toml").read_text()
    expected_selected = mode == "selected"
    output_checksums_match = all(
        actual_hashes[name] == custody_hashes[name] for name in custody_hashes
    )
    inactive = all(
        not row["active_router_owned"]
        and row["active_soil_release_m3"] == 0.0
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
    liquid_carry = [
        abs(previous["storage_post_reconciled_mm"] - current["storage_pre_liquid_mm"])
        for previous, current in zip(rows, rows[1:])
    ]
    frozen_carry = [
        abs(previous["storage_post_frozen_mm"] - current["storage_pre_frozen_mm"])
        for previous, current in zip(rows, rows[1:])
    ]
    return {
        "mode": mode,
        "custody_source_commit_matches": custody["source_commit"] == COMMIT,
        "manifest_source_commit_matches": manifest["source_commit"] == COMMIT,
        "manifest_binary_matches_custody": manifest["binary_sha256"] == custody["binary_sha256"],
        "retained_binary_sha_matches": digest(Path(custody["retained_binary"])) == custody["binary_sha256"],
        "sidecar_source_and_binary_match": sidecar["source_commit"] == COMMIT and sidecar["sha256"] == custody["binary_sha256"],
        "retained_file_hashes_match_custody": output_checksums_match,
        "fixture_hashes_match_current_fixture": fixture_matches,
        "mode_runfile_selected_selector_matches": ("baseline_idat_tlive" in runfile) == expected_selected,
        "direct_runtime_selected": manifest["runtime_selection"]["selected"] == "direct-production-executor",
        "executed_day_count": manifest["execution_provenance"]["executed_day_count"],
        "manifest_row_count": manifest["wb13_publication"]["row_count"],
        "jsonl_row_count": len(rows),
        "sim_day_indices_exact_1_to_2191": [row["sim_day_index"] for row in rows] == list(range(1, 2192)),
        "ofe_ids": sorted({row["ofe_id"] for row in rows}),
        "inactive_one_ofe_operands": inactive,
        "max_abs_raw_closure_residual_mm": max(abs(residual_mm(row)) for row in rows),
        "sum_raw_closure_residual_mm": sum(residual_mm(row) for row in rows),
        "max_abs_interday_liquid_carry_mm": max(liquid_carry),
        "max_abs_interday_frozen_carry_mm": max(frozen_carry),
        "max_abs_frozen_storage_mm": max(abs(row["storage_pre_frozen_mm"]) for row in rows),
        "output_sha256": actual_hashes,
    }


def main(destination: Path) -> None:
    modes = {mode: inspect_mode(mode) for mode in ("compatibility", "selected")}
    report = {
        "schema": "openwepp-compat-full-30de449e0-secondary-qa-v1",
        "evidence_class": "Ran: independent stdlib-only reconstruction of retained raw outputs; reviewer did not run the model",
        "source_commit": COMMIT,
        "current_head": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "modes": modes,
        "closure_guard_mm": 1.0e-11,
        "limits": [
            "Compatibility and selected results are separately audited; no parity/equality claim is made.",
            "Aggregate provenance establishes aggregate frozen/liquid custody only and does not prove per-layer frozen state.",
            "This is retained-output evidence, not a rerun, comparator campaign, or performance measurement.",
        ],
    }
    destination.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
