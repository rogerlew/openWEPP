#!/usr/bin/env python3
"""Aggregate reused and recovered independent native-ground evidence.

The first sixteen cells reuse retained full-reconstruction PASS lines.  The
four transition reference cells must have fresh persisted worker results from
``independent_reconstruction_recovery.py``.  All twenty raw cells are scanned
lightly for hourly states/receipts and nonempty event records, then passed to
the unchanged reference-screen arithmetic.  Unavailable reused-cell residual
maxima are deliberately not synthesized.
"""

from __future__ import annotations

import argparse
import gzip
import hashlib
import json
import re
from pathlib import Path
from typing import Any

import independent_ground_reconstruction as core
import independent_hourly_phase_screen as phase
import independent_reconstruction_recovery as recovery


PASS_LINE = re.compile(r"^reconstructed cell ([0-9]+)/20 ([^/]+)/([^\s]+)$")


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        while True:
            chunk = stream.read(1024 * 1024)
            if not chunk:
                break
            digest.update(chunk)
    return digest.hexdigest()


def extract_events(
    raw_path: Path,
    expected: set[tuple[str, str]],
) -> tuple[dict[tuple[tuple[str, str], int], list[dict[str, Any]]], int, int]:
    events: dict[tuple[tuple[str, str], int], list[dict[str, Any]]] = {}
    active_key: tuple[str, str] | None = None
    active_interval: int | None = None
    event_steps = 0
    event_keys = 0
    with gzip.open(raw_path, "rt", encoding="utf-8") as stream:
        for line_number, line in enumerate(stream, 1):
            phase.require(line.endswith("\n"), f"{raw_path}:{line_number}: unterminated JSONL")
            label = f"{raw_path}:{line_number}"
            kind = phase.record_kind(line, label)
            if kind == "step":
                phase.require(active_key is not None and active_interval is not None, f"{label}: step outside interval")
                if '"event_keys":[]' in line:
                    continue
                row = phase.parse_nonstep(line, label)
                phase.require(phase.record_key(row, label) == active_key, f"{label}: event step cell identity")
                phase.require(phase.integer(row.get("interval_id"), f"{label}.interval_id") == active_interval, f"{label}: event interval identity")
                trace = phase.mapping(row.get("trace"), f"{label}.trace")
                keys = phase.sequence(trace.get("event_keys"), f"{label}.event_keys")
                phase.require(keys, f"{label}: nonempty-event marker mismatch")
                event_time = phase.number(trace.get("event_time_s"), f"{label}.event_time_s")
                events.setdefault((active_key, active_interval), []).append(
                    {"event_keys": keys, "event_time_s": event_time}
                )
                event_steps += 1
                event_keys += len(keys)
                continue

            row = phase.parse_nonstep(line, label)
            key = phase.record_key(row, label)
            if kind == "cell_start":
                phase.require(active_key is None and key in expected, f"{label}: invalid cell start")
                active_key = key
            else:
                phase.require(active_key == key, f"{label}: record outside active cell")
            if kind == "interval_start":
                phase.require(active_interval is None, f"{label}: nested interval")
                active_interval = phase.integer(row.get("interval_id"), f"{label}.interval_id")
            elif kind == "interval_end":
                phase.require(
                    active_interval == phase.integer(row.get("interval_id"), f"{label}.interval_id"),
                    f"{label}: interval end identity",
                )
                active_interval = None
            elif kind == "cell_end":
                phase.require(active_interval is None, f"{label}: cell ended inside interval")
                active_key = None
    phase.require(active_key is None and active_interval is None, f"{raw_path}: truncated event scan")
    return events, event_steps, event_keys


def lightweight_records(
    cells: dict[tuple[str, str], list[dict[str, Any]]],
    events: dict[tuple[tuple[str, str], int], list[dict[str, Any]]],
) -> dict[tuple[str, str], dict[str, Any]]:
    records: dict[tuple[str, str], dict[str, Any]] = {}
    for key, hours in cells.items():
        intervals = []
        for interval_id, hour in enumerate(hours, 1):
            intervals.append(
                {
                    "poststate": hour["poststate"],
                    "receipt": hour["receipt"],
                    "trace": events.get((key, interval_id), []),
                }
            )
        records[key] = {
            "case_id": key[0],
            "profile_id": key[1],
            "status": "SUCCESS",
            "completed_s": 604800.0,
            "intervals": intervals,
            "failure": None,
        }
    return records


def prior_passes(path: Path, expected_order: list[tuple[str, str]]) -> list[tuple[str, str]]:
    observed: list[tuple[int, tuple[str, str]]] = []
    for line in path.read_text(encoding="utf-8").splitlines():
        match = PASS_LINE.fullmatch(line)
        if match is not None:
            observed.append((int(match.group(1)), (match.group(2), match.group(3))))
    required = [(index + 1, key) for index, key in enumerate(expected_order[:16])]
    phase.require(observed == required, "prior PASS log does not contain exact ordered first sixteen cells")
    return [key for _, key in observed]


def load_recovery(
    manifest_path: Path,
    expected: set[tuple[str, str]],
    raw_sha256: str,
    protocol_sha256: str,
    compensated_support_sha256: str,
    recovery_driver_sha256: str,
    lightweight: dict[tuple[str, str], dict[str, Any]],
) -> tuple[dict[tuple[str, str], dict[str, Any]], list[dict[str, Any]]]:
    manifest = phase.load_json(manifest_path)
    phase.require(manifest.get("status") == "PASS", "recovery manifest did not pass")
    phase.require(manifest.get("raw_sha256") == raw_sha256, "recovery raw identity")
    phase.require(manifest.get("protocol_sha256") == protocol_sha256, "recovery protocol identity")
    phase.require(manifest.get("original_core_sha256") == recovery.ORIGINAL_CORE_SHA256, "recovery core identity")
    phase.require(manifest.get("original_driver_sha256") == recovery.ORIGINAL_DRIVER_SHA256, "recovery driver identity")
    phase.require(
        manifest.get("compensated_support_sha256") == compensated_support_sha256,
        "recovery compensated-support identity",
    )
    phase.require(
        manifest.get("recovery_driver_sha256") == recovery_driver_sha256,
        "recovery-driver identity",
    )
    summaries = phase.sequence(manifest.get("cells"), "recovery.cells")
    phase.require(len(summaries) == len(expected), "recovery cell count")
    records: dict[tuple[str, str], dict[str, Any]] = {}
    retained_summaries: list[dict[str, Any]] = []
    for value in summaries:
        summary = phase.mapping(value, "recovery.cells[]")
        cell = phase.sequence(summary.get("cell"), "recovery.cell")
        phase.require(len(cell) == 2, "recovery cell identity")
        key = (phase.text(cell[0], "recovery.case"), phase.text(cell[1], "recovery.profile"))
        phase.require(key in expected and key not in records, f"unexpected recovery cell {key}")
        result_path = Path(phase.text(summary.get("result"), "recovery.result"))
        phase.require(sha256_file(result_path) == summary.get("result_sha256"), f"recovery result digest {key}")
        result = phase.load_json(result_path)
        phase.require(result.get("status") == "PASS", f"recovery result status {key}")
        identity = phase.mapping(result.get("identity"), f"recovery identity {key}")
        phase.require(tuple(identity.get("cell", [])) == key, f"recovery result cell {key}")
        phase.require(identity.get("raw_sha256") == raw_sha256, f"recovery raw {key}")
        phase.require(identity.get("protocol_sha256") == protocol_sha256, f"recovery protocol {key}")
        phase.require(identity.get("original_core_sha256") == recovery.ORIGINAL_CORE_SHA256, f"recovery core {key}")
        phase.require(
            identity.get("compensated_support_sha256") == compensated_support_sha256,
            f"recovery compensated support {key}",
        )
        phase.require(
            identity.get("recovery_driver_sha256") == recovery_driver_sha256,
            f"recovery driver {key}",
        )
        record = phase.mapping(result.get("record"), f"recovery record {key}")
        phase.require(record == lightweight[key], f"fresh/lightweight record mismatch {key}")
        records[key] = record
        retained_summaries.append(summary)
    phase.require(set(records) == expected, "missing recovery cells")
    return records, retained_summaries


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--protocol", type=Path, required=True)
    parser.add_argument("--raw", type=Path, required=True)
    parser.add_argument("--raw-sha256", required=True)
    parser.add_argument("--work-accounting", type=Path, required=True)
    parser.add_argument("--supplemental-phase", type=Path, required=True)
    parser.add_argument("--prior-log", type=Path, required=True)
    parser.add_argument("--recovery-manifest", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()

    phase.require(re.fullmatch(r"[0-9a-f]{64}", args.raw_sha256) is not None, "invalid raw SHA-256")
    phase.require(not args.output.exists(), f"aggregate output exists: {args.output}")
    phase.require(sha256_file(recovery.ORIGINAL_CORE) == recovery.ORIGINAL_CORE_SHA256, "original core drift")
    phase.require(sha256_file(recovery.ORIGINAL_DRIVER) == recovery.ORIGINAL_DRIVER_SHA256, "original driver drift")
    phase.require(sha256_file(args.raw) == args.raw_sha256, "actual raw SHA-256 differs from supplied identity")
    compensated_support_sha = sha256_file(recovery.COMPENSATED)
    recovery_driver_sha = sha256_file(recovery.THIS_DRIVER)
    protocol = phase.load_json(args.protocol)
    protocol_sha = sha256_file(args.protocol)
    cases = list(core._case_map(protocol))
    profiles = list(core._profile_map(protocol))
    expected_order = [(case_id, profile_id) for case_id in cases for profile_id in profiles]
    expected = set(expected_order)

    work = phase.load_json(args.work_accounting)
    phase.require(work.get("raw_sha256") == args.raw_sha256, "work-accounting raw identity")
    work_cells = phase.sequence(work.get("cells"), "work.cells")
    phase.require(len(work_cells) == 20, "work-accounting cell count")
    expected_steps = sum(phase.integer(phase.mapping(value, "work.cell").get("accepted_fine_steps"), "accepted_fine_steps") for value in work_cells)

    supplemental = phase.load_json(args.supplemental_phase)
    phase.require(supplemental.get("status") == "PASS", "supplemental phase screen failed")
    phase.require(supplemental.get("cells") == 20 and supplemental.get("hourly_records") == 3360, "supplemental inventory")
    phase.require(supplemental.get("metric_count") == 18, "supplemental metric count")
    phase.require(supplemental.get("observed_step_records") == expected_steps, "supplemental step count")
    phase.require(supplemental.get("aggregate_receipt_accepted_steps") == expected_steps, "supplemental receipt count")

    cells, observed_steps = phase.extract_hourly(protocol, args.raw)
    phase.require(observed_steps == expected_steps, "lightweight step count")
    events, event_steps, event_keys = extract_events(args.raw, expected)
    lightweight = lightweight_records(cells, events)
    phase.require(set(lightweight) == expected, "lightweight cell inventory")
    screens = core._reference_screen(lightweight, protocol)
    phase.require(all(value["status"] == "PASS" for value in screens.values()), "reference numerical screen failed")

    reused = prior_passes(args.prior_log, expected_order)
    recovered_records, recovered_summaries = load_recovery(
        args.recovery_manifest,
        recovery.AUTHORIZED_CELLS,
        args.raw_sha256,
        protocol_sha,
        compensated_support_sha,
        recovery_driver_sha,
        lightweight,
    )
    phase.require(set(reused).isdisjoint(recovered_records), "reused/recovered overlap")
    phase.require(set(reused) | set(recovered_records) == expected, "combined reconstruction inventory")

    cell_evidence = [
        {"case_id": key[0], "profile_id": key[1], "status": "PASS", "evidence": "reused_prior_worker_pass"}
        for key in reused
    ]
    for summary in recovered_summaries:
        cell_evidence.append(
            {
                "case_id": summary["cell"][0],
                "profile_id": summary["cell"][1],
                "status": "PASS",
                "evidence": "fresh_persisted_worker_result",
                "result": summary["result"],
                "result_sha256": summary["result_sha256"],
            }
        )
    cell_evidence.sort(key=lambda value: expected_order.index((value["case_id"], value["profile_id"])))

    result = {
        "status": "PASS",
        "scope": "20-cell independent reconstruction via 16 retained worker PASS results plus 4 fresh persisted results",
        "raw": str(args.raw),
        "raw_sha256": args.raw_sha256,
        "protocol": str(args.protocol),
        "protocol_sha256": protocol_sha,
        "original_core_sha256": recovery.ORIGINAL_CORE_SHA256,
        "original_driver_sha256": recovery.ORIGINAL_DRIVER_SHA256,
        "compensated_support_sha256": compensated_support_sha,
        "recovery_driver_sha256": recovery_driver_sha,
        "prior_log": str(args.prior_log),
        "prior_log_sha256": sha256_file(args.prior_log),
        "recovery_manifest": str(args.recovery_manifest),
        "recovery_manifest_sha256": sha256_file(args.recovery_manifest),
        "supplemental_phase": str(args.supplemental_phase),
        "supplemental_phase_sha256": sha256_file(args.supplemental_phase),
        "cells": cell_evidence,
        "cell_count": len(cell_evidence),
        "reused_cell_count": len(reused),
        "fresh_cell_count": len(recovered_records),
        "hourly_records": sum(len(value) for value in cells.values()),
        "accepted_fine_steps": observed_steps,
        "event_step_records": event_steps,
        "event_keys": event_keys,
        "reference_screens": screens,
        "supplemental_phase_status": supplemental["status"],
        "aggregate_residual_statistics": {
            "status": "UNAVAILABLE_FOR_REUSED_CELLS",
            "reason": "the first sixteen successful worker results predated atomic per-cell result persistence",
        },
    }
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
