#!/usr/bin/env python3
"""Bounded parallel driver for independent native-ground reconstruction.

The scientific equations, step checks, closure checks, and acceptance screens
remain in ``independent_ground_reconstruction.py``.  This infrastructure-only
driver makes one sequential pass over a schema-2 gzip, writes each complete
cell to an atomic gzip shard, reconstructs distinct shards in separate worker
processes, and combines their evidence statistics in original stream order.

Completed shards may be reused after an interrupted driver run with
``--resume-shards``.  A ``.partial`` shard is never accepted or overwritten.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import gzip
import hashlib
import json
import multiprocessing
import os
import re
import sys
import tempfile
from dataclasses import asdict
from pathlib import Path
from typing import Any

import independent_ground_reconstruction as core


RECORD_KIND = re.compile(br'"record_kind"\s*:\s*"([^"]+)"')
ALLOWED_KINDS = {
    "cell_start",
    "interval_start",
    "step",
    "interval_end",
    "cell_end",
}


def _record_kind(line: bytes, label: str) -> str:
    matches = RECORD_KIND.findall(line)
    core._require(len(matches) == 1, f"{label}: expected exactly one record_kind")
    try:
        kind = matches[0].decode("ascii")
    except UnicodeDecodeError as error:
        raise core.ReconstructionError(f"{label}: non-ASCII record_kind") from error
    core._require(kind in ALLOWED_KINDS, f"{label}: unknown record_kind {kind!r}")
    return kind


def _boundary_record(line: bytes, label: str) -> dict[str, Any]:
    try:
        value = json.loads(line)
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise core.ReconstructionError(f"{label}: invalid boundary JSON: {error}") from error
    return core._mapping(value, label)


def _uncompressed_sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with gzip.open(path, "rb") as stream:
        while True:
            chunk = stream.read(1024 * 1024)
            if not chunk:
                break
            digest.update(chunk)
    return digest.hexdigest()


def _worker(
    protocol_path_text: str, shard_path_text: str
) -> tuple[tuple[str, str], dict[str, Any], dict[str, Any]]:
    protocol_path = Path(protocol_path_text)
    shard_path = Path(shard_path_text)
    protocol = core._load_json(protocol_path)
    parameters = core._parameters_from_protocol(protocol)
    stats = core.EvidenceStats()
    parsed = list(core._parse_schema2(shard_path, protocol, parameters, stats))
    core._require(len(parsed) == 1, f"{shard_path}: expected exactly one terminal cell")
    key, record = parsed[0]
    return key, record, asdict(stats)


def _merge_stats(
    ordered_results: list[tuple[int, tuple[str, str], dict[str, Any], dict[str, Any]]]
) -> core.EvidenceStats:
    combined = core.EvidenceStats()
    for _, _, _, values in sorted(ordered_results):
        combined.comparisons += int(values["comparisons"])
        combined.accepted_steps += int(values["accepted_steps"])
        combined.intervals += int(values["intervals"])
        combined.events += int(values["events"])
        ratio = float(values["max_ratio"])
        if ratio > combined.max_ratio:
            combined.max_ratio = ratio
            combined.max_ratio_label = str(values["max_ratio_label"])
        combined.max_abs_mass_residual_kg_m2 = max(
            combined.max_abs_mass_residual_kg_m2,
            float(values["max_abs_mass_residual_kg_m2"]),
        )
        combined.max_abs_energy_residual_j_m2 = max(
            combined.max_abs_energy_residual_j_m2,
            float(values["max_abs_energy_residual_j_m2"]),
        )
        combined.max_abs_temperature_residual_k = max(
            combined.max_abs_temperature_residual_k,
            float(values["max_abs_temperature_residual_k"]),
        )
    return combined


def _cell_path(split_dir: Path, index: int, key: tuple[str, str]) -> Path:
    case_id, profile_id = key
    safe = re.compile(r"^[A-Za-z0-9_.-]+$")
    core._require(safe.fullmatch(case_id) is not None, f"unsafe case id {case_id!r}")
    core._require(safe.fullmatch(profile_id) is not None, f"unsafe profile id {profile_id!r}")
    return split_dir / f"cell-{index:02d}-{case_id}-{profile_id}.jsonl.gz"


def _split_and_submit(
    raw_path: Path,
    protocol: dict[str, Any],
    protocol_path: Path,
    split_dir: Path,
    executor: concurrent.futures.ProcessPoolExecutor,
    resume_shards: bool,
) -> list[
    tuple[
        int,
        tuple[str, str],
        Path,
        concurrent.futures.Future[tuple[tuple[str, str], dict[str, Any], dict[str, Any]]],
    ]
]:
    cases = core._case_map(protocol)
    profiles = core._profile_map(protocol)
    expected_order = [(case_id, profile_id) for case_id in cases for profile_id in profiles]
    expected = set(expected_order)
    split_dir.mkdir(parents=True, exist_ok=True)

    active_key: tuple[str, str] | None = None
    active_path: Path | None = None
    active_partial: Path | None = None
    active_stream: gzip.GzipFile | None = None
    active_hash: Any | None = None
    reuse_active = False
    seen: set[tuple[str, str]] = set()
    submitted: list[
        tuple[
            int,
            tuple[str, str],
            Path,
            concurrent.futures.Future[
                tuple[tuple[str, str], dict[str, Any], dict[str, Any]]
            ],
        ]
    ] = []

    with gzip.open(raw_path, "rb") as source:
        for line_number, line in enumerate(source, 1):
            core._require(line.endswith(b"\n"), f"{raw_path}:{line_number}: unterminated JSONL record")
            kind = _record_kind(line, f"{raw_path}:{line_number}")
            if kind == "cell_start":
                core._require(active_key is None, f"{raw_path}:{line_number}: nested cell")
                boundary = _boundary_record(line, f"{raw_path}:{line_number}")
                key = (
                    core._text(boundary.get("case_id"), "cell_start.case_id"),
                    core._text(boundary.get("profile_id"), "cell_start.profile_id"),
                )
                core._require(key in expected, f"unexpected raw cell {key}")
                core._require(key not in seen, f"duplicate raw cell {key}")
                index = expected_order.index(key)
                active_key = key
                active_path = _cell_path(split_dir, index, key)
                active_partial = active_path.with_suffix(active_path.suffix + ".partial")
                digest_path = active_path.with_suffix(active_path.suffix + ".sha256")
                core._require(
                    not active_partial.exists(),
                    f"partial shard exists and is never reused: {active_partial}",
                )
                reuse_active = resume_shards and active_path.exists()
                active_hash = hashlib.sha256()
                active_hash.update(line)
                if not reuse_active:
                    core._require(not active_path.exists(), f"shard already exists: {active_path}")
                    core._require(not digest_path.exists(), f"orphan shard digest exists: {digest_path}")
                    active_stream = gzip.GzipFile(
                        filename=str(active_partial), mode="wb", compresslevel=1, mtime=0
                    )
                    active_stream.write(line)
                continue

            core._require(active_key is not None, f"{raw_path}:{line_number}: record outside cell")
            core._require(active_hash is not None, f"{raw_path}:{line_number}: missing cell digest")
            active_hash.update(line)
            if active_stream is not None:
                active_stream.write(line)
            if kind != "cell_end":
                continue

            boundary = _boundary_record(line, f"{raw_path}:{line_number}")
            end_key = (
                core._text(boundary.get("case_id"), "cell_end.case_id"),
                core._text(boundary.get("profile_id"), "cell_end.profile_id"),
            )
            core._require(end_key == active_key, f"{raw_path}:{line_number}: cell end identity mismatch")
            core._require(active_path is not None and active_partial is not None, "missing shard path")
            digest_path = active_path.with_suffix(active_path.suffix + ".sha256")
            digest = active_hash.hexdigest()
            if active_stream is not None:
                active_stream.close()
                active_stream = None
                os.replace(active_partial, active_path)
                digest_partial = digest_path.with_suffix(digest_path.suffix + ".partial")
                core._require(not digest_partial.exists(), f"partial shard digest exists: {digest_partial}")
                digest_partial.write_text(digest + "\n", encoding="ascii")
                os.replace(digest_partial, digest_path)
            else:
                core._require(digest_path.is_file(), f"missing reused shard digest {digest_path}")
                recorded_digest = digest_path.read_text(encoding="ascii")
                core._require(
                    recorded_digest == digest + "\n",
                    f"reused shard does not match current raw cell: {active_path}",
                )
                core._require(
                    _uncompressed_sha256(active_path) == digest,
                    f"reused shard bytes do not match current raw cell: {active_path}",
                )
            core._require(active_path.is_file(), f"missing completed shard {active_path}")
            seen.add(active_key)
            index = expected_order.index(active_key)
            future = executor.submit(_worker, str(protocol_path), str(active_path))
            submitted.append((index, active_key, active_path, future))
            print(
                f"split cell {index + 1}/{len(expected_order)} {active_key[0]}/{active_key[1]}"
                + (" (reused)" if reuse_active else ""),
                file=sys.stderr,
                flush=True,
            )
            active_key = None
            active_path = None
            active_partial = None
            active_hash = None
            reuse_active = False

    core._require(
        active_key is None and active_stream is None and active_hash is None,
        f"{raw_path}: truncated active cell",
    )
    core._require(seen == expected, f"{raw_path}: missing raw cells {sorted(expected - seen)}")
    return submitted


def reconstruct_parallel(
    protocol_path: Path,
    raw_path: Path,
    split_dir: Path,
    jobs: int,
    resume_shards: bool,
) -> dict[str, Any]:
    core._require(1 <= jobs <= 8, "jobs must be between 1 and 8")
    protocol = core._load_json(protocol_path)
    cases = core._case_map(protocol)
    profiles = core._profile_map(protocol)
    expected = {(case_id, profile_id) for case_id in cases for profile_id in profiles}
    core._require(core._is_schema2(raw_path), "parallel driver requires schema-2 JSONL")

    context = multiprocessing.get_context("fork")
    with concurrent.futures.ProcessPoolExecutor(
        max_workers=jobs, mp_context=context
    ) as executor:
        submitted = _split_and_submit(
            raw_path,
            protocol,
            protocol_path,
            split_dir,
            executor,
            resume_shards,
        )
        ordered_results: list[
            tuple[int, tuple[str, str], dict[str, Any], dict[str, Any]]
        ] = []
        for index, expected_key, shard_path, future in submitted:
            key, record, stats = future.result()
            core._require(key == expected_key, f"{shard_path}: worker cell identity mismatch")
            ordered_results.append((index, key, record, stats))
            print(
                f"reconstructed cell {index + 1}/{len(expected)} {key[0]}/{key[1]}",
                file=sys.stderr,
                flush=True,
            )

    ordered_results.sort(key=lambda value: value[0])
    records: dict[tuple[str, str], dict[str, Any]] = {}
    for _, key, record, _ in ordered_results:
        core._require(key not in records, f"duplicate terminal raw cell {key}")
        records[key] = record
    core._require(set(records) == expected, "missing raw cells")
    stats = _merge_stats(ordered_results)
    return {
        "status": "PASS",
        "protocol": str(protocol_path),
        "raw": [str(raw_path)],
        "raw_schema_versions": {str(raw_path): 2},
        "records": len(records),
        "cells": [
            {
                "case_id": key[0],
                "profile_id": key[1],
                "status": records[key]["status"],
                "completed_s": records[key]["completed_s"],
                "interval_count": len(records[key]["intervals"]),
                "failure": records[key]["failure"],
            }
            for key in sorted(records)
        ],
        "intervals": stats.intervals,
        "accepted_fine_steps": stats.accepted_steps,
        "events": stats.events,
        "comparisons": stats.comparisons,
        "max_ratio": stats.max_ratio,
        "max_ratio_label": stats.max_ratio_label,
        "max_abs_mass_residual_kg_m2": stats.max_abs_mass_residual_kg_m2,
        "max_abs_energy_residual_j_m2": stats.max_abs_energy_residual_j_m2,
        "max_abs_temperature_residual_k": stats.max_abs_temperature_residual_k,
        "screens": core._reference_screen(records, protocol),
    }


def _self_test() -> dict[str, Any]:
    first = {
        "comparisons": 10,
        "accepted_steps": 2,
        "intervals": 1,
        "events": 3,
        "max_ratio": 0.5,
        "max_ratio_label": "first",
        "max_abs_mass_residual_kg_m2": 1e-12,
        "max_abs_energy_residual_j_m2": 2e-7,
        "max_abs_temperature_residual_k": 3e-13,
    }
    tied = dict(first)
    tied.update(
        comparisons=20,
        accepted_steps=4,
        intervals=2,
        events=5,
        max_ratio_label="later-tie",
        max_abs_mass_residual_kg_m2=4e-12,
    )
    combined = _merge_stats(
        [
            (1, ("case", "later"), {}, tied),
            (0, ("case", "first"), {}, first),
        ]
    )
    core._require(combined.comparisons == 30, "comparison aggregation")
    core._require(combined.accepted_steps == 6, "step aggregation")
    core._require(combined.intervals == 3 and combined.events == 8, "count aggregation")
    core._require(combined.max_ratio_label == "first", "stream-order max tie")
    core._require(combined.max_abs_mass_residual_kg_m2 == 4e-12, "maximum aggregation")
    core._require(
        _record_kind(b'{"record_kind":"step"}\n', "self-test") == "step",
        "record-kind parsing",
    )
    with tempfile.TemporaryDirectory(prefix="native-ground-parallel-selftest-") as directory:
        shard = Path(directory) / "cell.jsonl.gz"
        payload = b'{"record_kind":"cell_start"}\n{"record_kind":"cell_end"}\n'
        with gzip.GzipFile(filename=str(shard), mode="wb", compresslevel=1, mtime=0) as stream:
            stream.write(payload)
        core._require(
            _uncompressed_sha256(shard) == hashlib.sha256(payload).hexdigest(),
            "uncompressed shard digest",
        )
        replacement = b'{"record_kind":"cell_start"}\n{"record_kind":"step"}\n'
        with gzip.GzipFile(filename=str(shard), mode="wb", compresslevel=1, mtime=0) as stream:
            stream.write(replacement)
        core._require(
            _uncompressed_sha256(shard) != hashlib.sha256(payload).hexdigest(),
            "valid replacement shard must not retain source digest",
        )
    return {"status": "PASS", "combined": asdict(combined)}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--protocol", type=Path)
    parser.add_argument("--raw", type=Path)
    parser.add_argument("--split-dir", type=Path)
    parser.add_argument("--jobs", type=int, default=8)
    parser.add_argument("--resume-shards", action="store_true")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if args.self_test:
        core._require(
            args.protocol is None
            and args.raw is None
            and args.split_dir is None
            and args.output is None,
            "--self-test cannot be combined with reconstruction arguments",
        )
        result = _self_test()
    else:
        if any(value is None for value in (args.protocol, args.raw, args.split_dir, args.output)):
            parser.error("--protocol, --raw, --split-dir, and --output are required")
        result = reconstruct_parallel(
            args.protocol,
            args.raw,
            args.split_dir,
            args.jobs,
            args.resume_shards,
        )
    encoded = json.dumps(result, indent=2, sort_keys=True) + "\n"
    if args.output is None:
        print(encoded, end="")
    else:
        args.output.write_text(encoded, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
