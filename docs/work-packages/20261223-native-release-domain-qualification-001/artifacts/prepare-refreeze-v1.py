#!/usr/bin/env python3
"""Materialize the frozen source-bound ordinary V2 refreeze probe."""

from __future__ import annotations

import copy
import hashlib
import json
from pathlib import Path


ROOT = Path(__file__).resolve().parents[4]
SOURCE = ROOT / (
    "docs/work-packages/20261218-native-snow-bare-return-001/"
    "artifacts/validation/v4-qualified-cli-r9/snow-uninterrupted/"
    "two-day-modeled-v2.json"
)
SOURCE_SHA256 = "d8b9a3a554e513ba73308418f36c455d3ee9c6601af65e7865cc8e7f4b6d4012"
DESTINATION = Path(__file__).resolve().parents[1] / "inputs/refreeze-v1/input.json"
MANIFEST = Path(__file__).resolve().parents[1] / "inputs/refreeze-v1/generation-manifest.json"


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    if digest(SOURCE) != SOURCE_SHA256:
        raise SystemExit(f"source digest mismatch: {SOURCE}")
    document = json.loads(SOURCE.read_text())
    if document["schema"] != "openwepp.supplied-native-ground" or document["version"] != 2:
        raise SystemExit("expected supplied-native V2 source")
    if len(document["days"]) != 2:
        raise SystemExit("expected the retained two-day source")

    day = document["days"][1]
    request = next((item for item in day["requests"] if item["interval_id"] == 27), None)
    if request is None or request["start_epoch_s"] != 93_600 or request["duration_s"] != 3_600:
        raise SystemExit("interval 27 custody does not match the frozen common-node clock")
    if request["provider_id"] != day["identity"]["provider_id"] or request["area_id"] != day["identity"]["area_id"]:
        raise SystemExit("request/day binding mismatch")
    matching_clock = [
        clock
        for clock in day["cold_snow"]["clocks"]
        if clock["clock_ordinal"] == 52
        and clock["start_epoch_s"] == request["start_epoch_s"]
        and clock["end_epoch_s"] == request["start_epoch_s"] + 1_800
    ]
    if len(matching_clock) != 1:
        raise SystemExit("interval 27 is not bound to the retained common-node clock 52")

    original_forcing = copy.deepcopy(request["forcing"])
    original_request_provenance = copy.deepcopy(request["provenance"])
    original_day_provenance = copy.deepcopy(day["forcing_source"])
    forcing = request["forcing"]
    forcing["boundary_temperature_k"] = 269.0
    forcing["lw_down_w_m2"] = 200.0
    for key in (
        "sw_direct_vis_w_m2",
        "sw_diffuse_vis_w_m2",
        "sw_direct_nir_w_m2",
        "sw_diffuse_nir_w_m2",
    ):
        forcing[key] = 0.0
    derived_provenance = {
        "producer_id": "native-release-domain-qualification-001",
        "source_uri": (
            "docs/work-packages/20261218-native-snow-bare-return-001/"
            "artifacts/validation/v4-qualified-cli-r9/snow-uninterrupted/"
            "two-day-modeled-v2.json#days[1].requests[interval_id=27]"
        ),
        "method": "source-bound modeled cooling perturbation v1",
        "assumptions": [
            "Not an observation or calibration input.",
            "Original modeled V2 source is retained by SHA-256.",
            "Only interval 27 temperature, longwave, and four shortwave components differ.",
        ],
    }
    request["provenance"] = derived_provenance
    day["forcing_source"] = derived_provenance

    changed = {
        key: {"from": original_forcing[key], "to": forcing[key]}
        for key in forcing
        if forcing[key] != original_forcing[key]
    }
    expected = {
        "boundary_temperature_k",
        "lw_down_w_m2",
        "sw_direct_vis_w_m2",
        "sw_diffuse_vis_w_m2",
        "sw_direct_nir_w_m2",
        "sw_diffuse_nir_w_m2",
    }
    if set(changed) != expected or forcing["specific_humidity_kg_kg"] != original_forcing["specific_humidity_kg_kg"] or forcing["rain_kg_m2_s"] != original_forcing["rain_kg_m2_s"]:
        raise SystemExit("frozen forcing delta was widened")

    DESTINATION.parent.mkdir(parents=True, exist_ok=True)
    DESTINATION.write_text(json.dumps(document, indent=2, sort_keys=True) + "\n")
    manifest = {
        "case_id": "ordinary-v2-refreeze-v1",
        "role": "source-bound modeled forcing probe; not observational evidence",
        "source": {"path": str(SOURCE.relative_to(ROOT)), "sha256": SOURCE_SHA256},
        "derived_input": {"path": str(DESTINATION.relative_to(ROOT)), "sha256": digest(DESTINATION)},
        "binding": {
            "day_index": 1,
            "interval_id": 27,
            "start_epoch_s": 93_600,
            "duration_s": 3_600,
            "common_node_clock_ordinal": 52,
            "common_node_clock_start_epoch_s": 93_600,
        },
        "forcing_delta": changed,
        "unchanged_forcing": {
            "specific_humidity_kg_kg": original_forcing["specific_humidity_kg_kg"],
            "rain_kg_m2_s": original_forcing["rain_kg_m2_s"],
            "ground_snow_kg_m2": original_forcing["ground_snow_kg_m2"],
            "terminal_packet": original_forcing["terminal_packet"],
        },
        "original_request_provenance": original_request_provenance,
        "original_day_forcing_source": original_day_provenance,
        "derived_provenance": derived_provenance,
        "frozen_predicate": {
            "requires": [
                "common_node_v4 publication",
                "positive common-node litter freeze",
                "surviving snow ice after common-node integration",
                "no fabricated snow receipt",
                "existing per-ledger mass and energy closure limits",
            ],
            "failure_posture": "retain the first typed failure; do not retune this forcing after a result",
        },
    }
    MANIFEST.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
