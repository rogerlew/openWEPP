#!/usr/bin/env python3
"""Prepare the prospectively declared water-only feasibility pair; no model reads."""
import copy
import hashlib
import json
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
ROOT = PACKAGE.parents[2]
PRIOR = ROOT / "docs/work-packages/20261220-native-connected-hillslope-001"
SOURCE = PRIOR / "inputs/connected/input.json"
assert hashlib.sha256(SOURCE.read_bytes()).hexdigest() == (
    "093e08d599656be5e730f5a237eacf31e08e706e83a3536566d128499d25f9d0"
)


def update_provenance(value, arm):
    if isinstance(value, dict):
        if "run_id" in value:
            value["run_id"] = 2026122101
        if isinstance(value.get("assumptions"), list):
            value["assumptions"] = [
                item for item in value["assumptions"]
                if not item.startswith("Lane ")
                and not item.startswith("Existing sufficient/limited generic")
            ] + [
                "ASSUMED_FOR_EXECUTION: both independent four-cell columns use "
                "the prior sufficient soil state, theta=.25; unchanged unequal "
                "areas100/250m2, lengths10/25m, slopes.1; no site calibration.",
                "Uniform external ground-rain scenario: canonical p4 May9/10 "
                "mass,temperature,enthalpy retained without change; independent "
                "lane-specific receipt identities; no canopy inference.",
                f"Arm {arm}: lower local rain "
                + ("equals source event." if arm == "positive" else "is excluded."),
            ]
        for item in value.values():
            update_provenance(item, arm)
    elif isinstance(value, list):
        for item in value:
            update_provenance(item, arm)


records = {}
for arm in ("positive", "comparison"):
    document = json.loads(SOURCE.read_text())
    upper, lower = document["lanes"]
    lower["initial"]["mass_temperature_seed"] = copy.deepcopy(
        upper["initial"]["mass_temperature_seed"]
    )
    lower["hydraulics"]["percolation"] = copy.deepcopy(upper["hydraulics"]["percolation"])
    lower["hydraulics"]["layers"] = copy.deepcopy(upper["hydraulics"]["layers"])
    if arm == "positive":
        for upper_day, lower_day in zip(upper["days"], lower["days"], strict=True):
            for donor, receiver in zip(
                upper_day["rain_receipts"], lower_day["rain_receipts"], strict=True
            ):
                for field in (
                    "rain_rate_kg_m2_s", "mass_kg_m2", "enthalpy_j_m2", "temperature_k"
                ):
                    receiver[field] = donor[field]
    update_provenance(document, arm)
    destination = PACKAGE / "inputs" / arm
    destination.mkdir(parents=True, exist_ok=False)
    (destination / "input.json").write_text(json.dumps(document, indent=2, allow_nan=False) + "\n")
    (destination / "case.run").write_text(
        (PRIOR / "inputs/connected/case.run").read_text().replace(
            "native-connected-two-day", f"native-watershed-{arm}"
        )
    )
    records[arm] = {
        path.name: hashlib.sha256(path.read_bytes()).hexdigest()
        for path in destination.iterdir()
    }

(PACKAGE / "artifacts/event-inputs.json").write_text(json.dumps({
    "status": "FROZEN_BEFORE_MEASUREMENT; hydraulic feasibility only",
    "source": str(SOURCE.relative_to(ROOT)),
    "source_sha256": hashlib.sha256(SOURCE.read_bytes()).hexdigest(),
    "generator_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
    "files": records,
    "positive_surface_volume_m3_threshold": 0.001,
    "positive_minus_comparison_surface_volume_m3_threshold": 0.001,
    "closure": "unchanged native water and heat contracts; separate per-day and whole-run",
    "excluded_claims": ["sediment", "PASS", "channel routing", "empirical calibration"],
}, indent=2) + "\n")
print(json.dumps(records, indent=2))
