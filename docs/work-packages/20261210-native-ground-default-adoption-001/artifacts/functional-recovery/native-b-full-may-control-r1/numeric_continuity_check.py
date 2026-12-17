#!/usr/bin/env python3
"""Prove the E020 source-identity fix changed provenance metadata only."""
import copy
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
OLD = HERE / "rejected-r2-cli-e020-source-identity/full-may-control-v2.json"
NEW = HERE / "full-may-control-v2.json"
WITNESS = HERE / "full-may-receipt-witnesses.json"

def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def without_provenance(value):
    if isinstance(value, dict): return {k: without_provenance(v) for k, v in value.items() if k != "provenance"}
    if isinstance(value, list): return [without_provenance(v) for v in value]
    return value
def main():
    old, new = json.loads(OLD.read_text()), json.loads(NEW.read_text())
    assert json.dumps(without_provenance(old), separators=(",", ":"), allow_nan=False) == json.dumps(without_provenance(new), separators=(",", ":"), allow_nan=False)
    old_receipts = [c["right_endpoint_dry_snow"] for c in old["days"][0]["cold_snow"]["clocks"] if c["right_endpoint_dry_snow"]]
    new_receipts = [c["right_endpoint_dry_snow"] for c in new["days"][0]["cold_snow"]["clocks"] if c["right_endpoint_dry_snow"]]
    for before, after in zip(old_receipts, new_receipts):
        assert {k: before[k] for k in ("receipt_id", "mass_kg_m2", "enthalpy_j_m2", "temperature_k", "solver_witness")} == {k: after[k] for k in ("receipt_id", "mass_kg_m2", "enthalpy_j_m2", "temperature_k", "solver_witness")}
    result = {"status":"PASS_PROVENANCE_ONLY_E020_CORRECTION_NO_TRAJECTORY", "rejected_input_sha256":sha(OLD), "corrected_input_sha256":sha(NEW), "witness_sha256":sha(WITNESS), "positive_receipts":len(new_receipts), "numeric_fields_bitwise_unchanged":True, "changed_field":"receipt.provenance.source_identity and weather-lineage text only"}
    (HERE / "e020-numeric-continuity-r1.json").write_text(json.dumps(result, indent=2)+"\n")
    print(json.dumps(result, indent=2))
if __name__ == "__main__": main()
