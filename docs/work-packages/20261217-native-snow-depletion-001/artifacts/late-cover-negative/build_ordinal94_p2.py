#!/usr/bin/env python3
"""Create the sealed ordinal-94 cover-domain negative from its frozen control."""
import copy
import hashlib
import json
from pathlib import Path

root = Path(__file__).parent
source = root.parents[2] / "20261217-native-phase-publication-001" / "artifacts" / "physical-matrix-execution" / "late-optical-timing.json"
payload = json.loads(source.read_text())
receipt = copy.deepcopy(payload["days"][1]["cold_snow"]["clocks"][44]["right_endpoint_dry_snow"])
clock = payload["days"][1]["cold_snow"]["clocks"][46]
assert receipt["clock_ordinal"] == 92 and clock["clock_ordinal"] == 94
assert clock["right_endpoint_dry_snow"] is None
receipt.update({
    "clock_ordinal": 94,
    "start_epoch_s": 169200,
    "end_epoch_s": 171000,
    "mass_kg_m2": 2.0,
    # Match the sealed external-dry receipt replay exactly: first form the
    # specific enthalpy, then multiply by the receipt area mass.
    "enthalpy_j_m2": 2.0 * (2106.0 * (receipt["temperature_k"] - 273.15)),
    "receipt_id": "late-optical-timing-p2:94",
})
receipt["provenance"].update({
    "source_identity": "late-optical-timing-p2:94",
    "support": "tile:0:provider:0:clock:94:end:171000:kg_m2_tile",
})
clock["right_endpoint_dry_snow"] = receipt
out = root / "ordinal94-p2.json"
out.write_bytes(json.dumps(payload, indent=2, sort_keys=True).encode() + b"\n")
(root / "ordinal94-p2.sha256").write_text(hashlib.sha256(out.read_bytes()).hexdigest() + "  ordinal94-p2.json\n")
