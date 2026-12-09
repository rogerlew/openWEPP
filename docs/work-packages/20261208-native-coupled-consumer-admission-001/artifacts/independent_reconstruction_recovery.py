#!/usr/bin/env python3
"""Selective four-cell recovery for independent native-ground reconstruction.

Only the four transition reference cells that lack retained successful worker
evidence are authorized.  Every successful worker result is written atomically
before the parent process aggregates, so a later failure cannot discard it.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import hashlib
import json
import multiprocessing
import os
import re
from pathlib import Path
from typing import Any

import independent_compensated_support as compensated
import independent_ground_reconstruction as core
import independent_parallel_reconstruction as parallel


ARTIFACTS = Path(__file__).resolve().parent
ORIGINAL_CORE = ARTIFACTS / "independent_ground_reconstruction.py"
ORIGINAL_DRIVER = ARTIFACTS / "independent_parallel_reconstruction.py"
COMPENSATED = ARTIFACTS / "independent_compensated_support.py"
THIS_DRIVER = Path(__file__).resolve()
ORIGINAL_CORE_SHA256 = "da8bba775fc70a7e1c6a586bd5d531deca12a0d5b29cd4de9daa400af6b61fe0"
ORIGINAL_DRIVER_SHA256 = "963bd1e43d90be1b2992f3301ab75d8fdb4f38bc640a2be5285dfd8f635a4dc2"
AUTHORIZED_CELLS = {
    ("freeze_thaw", "ref_1e-06_60"),
    ("freeze_thaw", "ref_1e-06_225"),
    ("freeze_thaw", "ref_1e-05_60"),
    ("freeze_thaw", "ref_1e-05_225"),
}
SAFE_ID = re.compile(r"^[A-Za-z0-9_.-]+$")


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        while True:
            chunk = stream.read(1024 * 1024)
            if not chunk:
                break
            digest.update(chunk)
    return digest.hexdigest()


def parse_cell(value: str) -> tuple[str, str]:
    parts = value.split("/", 1)
    core._require(len(parts) == 2 and all(parts), f"invalid cell {value!r}")
    key = (parts[0], parts[1])
    core._require(all(SAFE_ID.fullmatch(part) is not None for part in key), f"unsafe cell {value!r}")
    return key


def shard_path(shard_dir: Path, protocol: dict[str, Any], key: tuple[str, str]) -> Path:
    cases = list(core._case_map(protocol))
    profiles = list(core._profile_map(protocol))
    ordered = [(case_id, profile_id) for case_id in cases for profile_id in profiles]
    core._require(key in ordered, f"cell absent from protocol: {key}")
    index = ordered.index(key)
    return shard_dir / f"cell-{index:02d}-{key[0]}-{key[1]}.jsonl.gz"


def result_path(result_dir: Path, key: tuple[str, str]) -> Path:
    return result_dir / f"{key[0]}--{key[1]}.json"


def validate_shard(path: Path) -> dict[str, str]:
    sidecar = path.with_suffix(path.suffix + ".sha256")
    core._require(path.is_file(), f"missing shard {path}")
    core._require(sidecar.is_file(), f"missing shard digest {sidecar}")
    recorded = sidecar.read_text(encoding="ascii")
    core._require(re.fullmatch(r"[0-9a-f]{64}\n", recorded) is not None, f"invalid digest sidecar {sidecar}")
    uncompressed = parallel._uncompressed_sha256(path)
    core._require(recorded == uncompressed + "\n", f"shard bytes differ from sidecar {path}")
    return {
        "compressed_sha256": sha256_file(path),
        "uncompressed_sha256": uncompressed,
        "sidecar_sha256": sha256_file(sidecar),
    }


def worker(
    protocol_path_text: str,
    shard_path_text: str,
    output_path_text: str,
    identity: dict[str, Any],
) -> dict[str, Any]:
    compensated.install()
    protocol_path = Path(protocol_path_text)
    shard = Path(shard_path_text)
    output = Path(output_path_text)
    key, record, stats = parallel._worker(str(protocol_path), str(shard))
    core._require(key == tuple(identity["cell"]), f"worker identity mismatch for {shard}")
    result = {
        "status": "PASS",
        "identity": identity,
        "record": record,
        "stats": stats,
    }
    partial = output.with_suffix(output.suffix + ".partial")
    core._require(not output.exists() and not partial.exists(), f"result path already exists: {output}")
    partial.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    os.replace(partial, output)
    return {
        "cell": list(key),
        "result": str(output),
        "result_sha256": sha256_file(output),
        "accepted_fine_steps": stats["accepted_steps"],
        "intervals": stats["intervals"],
        "comparisons": stats["comparisons"],
        "max_ratio": stats["max_ratio"],
        "max_ratio_label": stats["max_ratio_label"],
        "max_abs_mass_residual_kg_m2": stats["max_abs_mass_residual_kg_m2"],
        "max_abs_energy_residual_j_m2": stats["max_abs_energy_residual_j_m2"],
        "max_abs_temperature_residual_k": stats["max_abs_temperature_residual_k"],
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--protocol", type=Path, required=True)
    parser.add_argument("--raw-sha256", required=True)
    parser.add_argument("--shard-dir", type=Path, required=True)
    parser.add_argument("--result-dir", type=Path, required=True)
    parser.add_argument("--cell", action="append", required=True)
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()

    core._require(re.fullmatch(r"[0-9a-f]{64}", args.raw_sha256) is not None, "invalid raw SHA-256")
    core._require(1 <= args.jobs <= 4, "jobs must be between 1 and 4")
    core._require(sha256_file(ORIGINAL_CORE) == ORIGINAL_CORE_SHA256, "original core identity drift")
    core._require(sha256_file(ORIGINAL_DRIVER) == ORIGINAL_DRIVER_SHA256, "original driver identity drift")
    protocol = core._load_json(args.protocol)
    cells = [parse_cell(value) for value in args.cell]
    core._require(len(cells) == len(set(cells)), "duplicate requested cell")
    core._require(set(cells) == AUTHORIZED_CELLS, "request must contain exactly the four authorized cells")
    core._require(not args.output.exists(), f"manifest output already exists: {args.output}")
    args.result_dir.mkdir(parents=True, exist_ok=True)

    protocol_sha = sha256_file(args.protocol)
    compensated_sha = sha256_file(COMPENSATED)
    recovery_driver_sha = sha256_file(THIS_DRIVER)
    submissions: list[tuple[tuple[str, str], concurrent.futures.Future[dict[str, Any]]]] = []
    context = multiprocessing.get_context("fork")
    with concurrent.futures.ProcessPoolExecutor(max_workers=args.jobs, mp_context=context) as executor:
        for key in sorted(cells):
            shard = shard_path(args.shard_dir, protocol, key)
            shard_identity = validate_shard(shard)
            output = result_path(args.result_dir, key)
            identity = {
                "cell": list(key),
                "raw_sha256": args.raw_sha256,
                "protocol": str(args.protocol),
                "protocol_sha256": protocol_sha,
                "original_core_sha256": ORIGINAL_CORE_SHA256,
                "original_driver_sha256": ORIGINAL_DRIVER_SHA256,
                "compensated_support_sha256": compensated_sha,
                "recovery_driver_sha256": recovery_driver_sha,
                "shard": str(shard),
                **shard_identity,
            }
            submissions.append(
                (key, executor.submit(worker, str(args.protocol), str(shard), str(output), identity))
            )

        completed: list[dict[str, Any]] = []
        future_to_key = {future: key for key, future in submissions}
        for future in concurrent.futures.as_completed(future_to_key):
            summary = future.result()
            completed.append(summary)
            print(f"persisted {summary['cell'][0]}/{summary['cell'][1]}", flush=True)

    completed.sort(key=lambda value: tuple(value["cell"]))
    manifest = {
        "status": "PASS",
        "scope": "four transition reference cells only; full-list fsum support checker",
        "raw_sha256": args.raw_sha256,
        "protocol_sha256": protocol_sha,
        "original_core_sha256": ORIGINAL_CORE_SHA256,
        "original_driver_sha256": ORIGINAL_DRIVER_SHA256,
        "compensated_support_sha256": compensated_sha,
        "recovery_driver_sha256": recovery_driver_sha,
        "cells": completed,
    }
    args.output.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
