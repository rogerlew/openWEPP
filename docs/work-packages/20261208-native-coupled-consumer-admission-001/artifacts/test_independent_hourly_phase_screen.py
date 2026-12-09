#!/usr/bin/env python3
"""Synthetic guards for the frozen independent hourly phase screen."""

from __future__ import annotations

import importlib.util
import json
from pathlib import Path
from typing import Any


ARTIFACTS = Path(__file__).resolve().parent
PACKAGE = ARTIFACTS.parent
HELPER = ARTIFACTS / "independent_hourly_phase_screen.py"
PROTOCOL = PACKAGE / "inputs" / "protocol.json"


def load_helper() -> Any:
    specification = importlib.util.spec_from_file_location("phase_screen", HELPER)
    if specification is None or specification.loader is None:
        raise RuntimeError("unable to load hourly phase-screen helper")
    module = importlib.util.module_from_spec(specification)
    specification.loader.exec_module(module)
    return module


def hour() -> dict[str, Any]:
    return {
        "receipt": {
            "accepted_steps": 1,
            "ledger": {
                "melt": 0.0,
                "freeze": 0.0,
                "liquid_out": 0.0,
                "ice_out": 0.0,
                "liquid_in": 0.0,
                "ice_in": 0.0,
            },
            "soil_melt": [0.0, 0.0, 0.0],
            "soil_freeze": [0.0, 0.0, 0.0],
        },
        "poststate": {},
    }


def make_cells(cases: list[str], profiles: list[str]) -> dict[tuple[str, str], list[dict[str, Any]]]:
    return {
        (case_id, profile_id): [hour() for _ in range(168)]
        for case_id in cases
        for profile_id in profiles
    }


def main() -> int:
    helper = load_helper()
    protocol = json.loads(PROTOCOL.read_text(encoding="utf-8"))
    cases = [value["id"] for value in protocol["cases"]]
    profiles = [value["id"] for value in protocol["profiles"]]
    steps = len(cases) * len(profiles) * 168

    zero = helper.screen(protocol, make_cells(cases, profiles), steps)
    helper.require(zero["status"] == "PASS", "zero screen")
    helper.require(zero["metric_count"] == 18, "metric count")
    helper.require(zero["observed_step_records"] == steps, "observed step total")
    helper.require(
        zero["aggregate_receipt_accepted_steps"] == steps,
        "receipt accepted-step total",
    )

    try:
        helper.screen(protocol, make_cells(cases, profiles), steps - 1)
    except helper.PhaseScreenError:
        aggregate_mismatch = "REJECTED"
    else:
        raise RuntimeError("aggregate mismatch did not fail")

    exact_u = make_cells(cases, profiles)
    exact_u[("dry_warm", "ref_1e-05_225")][0]["receipt"]["ledger"]["melt"] = 0.2
    helper.require(
        helper.screen(protocol, exact_u, steps)["cases"]["dry_warm"]["status"] == "PASS",
        "exact U boundary",
    )

    above_u = make_cells(cases, profiles)
    above_u[("dry_warm", "ref_1e-05_225")][0]["receipt"]["ledger"]["melt"] = 0.2000000001
    helper.require(
        helper.screen(protocol, above_u, steps)["cases"]["dry_warm"]["status"] == "FAIL",
        "above U boundary",
    )

    exact_eu = make_cells(cases, profiles)
    exact_eu[("dry_warm", "practical")][0]["receipt"]["ledger"]["melt"] = 0.8
    exact_eu[("dry_warm", "ref_1e-05_225")][0]["receipt"]["ledger"]["melt"] = 0.2
    helper.require(
        helper.screen(protocol, exact_eu, steps)["cases"]["dry_warm"]["status"] == "PASS",
        "exact E+U boundary",
    )

    above_eu = make_cells(cases, profiles)
    above_eu[("dry_warm", "practical")][0]["receipt"]["ledger"]["melt"] = 0.8000000001
    above_eu[("dry_warm", "ref_1e-05_225")][0]["receipt"]["ledger"]["melt"] = 0.2
    helper.require(
        helper.screen(protocol, above_eu, steps)["cases"]["dry_warm"]["status"] == "FAIL",
        "above E+U boundary",
    )

    incoming = make_cells(cases, profiles)
    for profile_id in profiles:
        incoming[("wet_warm", profile_id)][0]["receipt"]["ledger"]["liquid_in"] = 0.01
        incoming[("frozen_ground", profile_id)][0]["receipt"]["ledger"]["ice_in"] = 0.02
    incoming_result = helper.screen(protocol, incoming, steps)
    coverage = incoming_result["coverage_observations"]
    helper.require(
        coverage["condensation_wet_warm"]["all_profiles_observed"],
        "condensation observation",
    )
    helper.require(
        coverage["deposition_frozen_ground"]["all_profiles_observed"],
        "deposition observation",
    )

    print(
        json.dumps(
            {
                "status": "PASS",
                "metric_count": zero["metric_count"],
                "observed_step_records": zero["observed_step_records"],
                "aggregate_receipt_accepted_steps": zero[
                    "aggregate_receipt_accepted_steps"
                ],
                "aggregate_mismatch": aggregate_mismatch,
                "exact_U": "PASS",
                "above_U": "FAIL",
                "exact_E_plus_U": "PASS",
                "above_E_plus_U": "FAIL",
                "incoming_coverage": coverage,
            },
            sort_keys=True,
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
