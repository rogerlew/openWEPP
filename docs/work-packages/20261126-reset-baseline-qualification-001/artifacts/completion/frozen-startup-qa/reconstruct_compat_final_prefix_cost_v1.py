#!/usr/bin/env python3
"""Independent stdlib custody/chronology/closure audit of final prefix cost."""
from __future__ import annotations

import hashlib
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path("/workdir/openWEPP-ecohydrology-reset")
ART = ROOT / "docs/work-packages/20261126-reset-baseline-qualification-001/artifacts/completion"
STEM = "frozen-compat-final-prefix-cost"
LABELS = ("warmup", "run-0", "run-1", "run-2", "run-3", "run-4")
FILES = ("prefix.wat.parquet", "prefix.pass.parquet", "prefix.water-balance.jsonl")


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def residual(row: dict) -> float:
    frost = row["frost_net_liquid_delta_mm"] + row["storage_post_frozen_mm"] - row["storage_pre_frozen_mm"] + row["watpdg_mm"]
    external = sum(row[name] for name in ("interception_mm", "ep_mm", "es_mm", "er_mm", "dp_mm", "tile_mm", "watpdg_mm", "outlet_surface_export_mm", "outlet_lateral_export_mm"))
    storage = row["storage_post_reconciled_mm"] + row["storage_post_frozen_mm"] - row["storage_pre_liquid_mm"] - row["storage_pre_frozen_mm"]
    return row["local_liquid_gross_mm"] + frost + row["evapotranspiration_storage_return_mm"] - external - storage


def inspect(label: str) -> dict:
    directory = ART / f"{STEM}-outputs" / label
    rows = [json.loads(line) for line in (directory / FILES[-1]).read_text().splitlines()]
    return {
        "sha256": {name: sha(directory / name) for name in FILES},
        "jsonl_rows": len(rows),
        "days_exact_1_to_83": [row["sim_day_index"] for row in rows] == list(range(1, 84)),
        "ofe_ids": sorted({row["ofe_id"] for row in rows}),
        "max_abs_raw_closure_residual_mm": max(abs(residual(row)) for row in rows),
        "max_abs_interday_reconciled_liquid_carry_mm": max(abs(a["storage_post_reconciled_mm"] - b["storage_pre_liquid_mm"]) for a, b in zip(rows, rows[1:])),
        "max_abs_interday_frozen_carry_mm": max(abs(a["storage_post_frozen_mm"] - b["storage_pre_frozen_mm"]) for a, b in zip(rows, rows[1:])),
        "max_abs_frozen_storage_mm": max(abs(row["storage_pre_frozen_mm"]) for row in rows),
        "parquet_magic": {name: (directory / name).read_bytes()[:4] == b"PAR1" for name in FILES[:2]},
    }


def main(out: Path) -> None:
    frozen = json.loads((ART / f"{STEM}-frozen.json").read_text())
    result = json.loads((ART / f"{STEM}-result.json").read_text())
    build = json.loads((ART / f"{STEM}-release-build-source.json").read_text())
    observations = {label: inspect(label) for label in LABELS}
    reference = observations["warmup"]["sha256"]
    measured = result["runs"]
    cpu = sum(run["user_seconds"] + run["system_seconds"] for run in measured) * 1e6 / (len(measured) * 83)
    report = {
        "schema": "openwepp-compat-final-prefix-cost-secondary-qa-v1",
        "evidence_class": "Ran: independent stdlib-only reconstruction of retained outputs/custody; no model execution by reviewer",
        "source_commit": frozen["source_commit"],
        "current_head": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "source_scope_clean_now": not subprocess.check_output(["git", "status", "--porcelain", "--", "crates", "tests", "Cargo.toml", "Cargo.lock", "docs/specifications/science-contracts/contracts"], cwd=ROOT, text=True).strip(),
        "release_build_custody": {
            "source_matches": build["source_commit"] == frozen["source_commit"],
            "exit_code_zero": build["exit_code"] == 0,
            "build_jsonl_digest_matches": sha(ART / f"{STEM}-release-build.jsonl") == build["jsonl_sha256"],
            "retained_binary_digest_matches": sha(Path(frozen["retained_binary"])) == frozen["binary_sha256"],
        },
        "outputs": observations,
        "six_output_sets_byte_identical": all(item["sha256"] == reference for item in observations.values()),
        "all_chronologies_complete": all(item["jsonl_rows"] == 83 and item["days_exact_1_to_83"] and item["ofe_ids"] == [1] and all(item["parquet_magic"].values()) for item in observations.values()),
        "cost_denominator_completed_ofe_days": len(measured) * 83,
        "cpu_us_per_completed_ofe_day_reconstructed": cpu,
        "cpu_us_per_completed_ofe_day_reported": result["cpu_us_per_completed_ofe_day_upper_bound"],
        "wall_us_per_completed_ofe_day_min_max": [min(run["wall_us_per_completed_ofe_day"] for run in measured), max(run["wall_us_per_completed_ofe_day"] for run in measured)],
        "peak_child_rss_mib": sorted({run["peak_child_rss_mib"] for run in measured}),
        "limits": ["Warmup is excluded from 415-day denominator.", "83-day selected one-OFE prefix only; not full trajectory, cold, scaling, campaign, or release qualification."],
    }
    out.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
