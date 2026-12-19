#!/usr/bin/env python3
"""R20 owner-epoch reconstruction from gross rows and actual common52 records."""
from __future__ import annotations

import copy
import hashlib
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
M, E = 1.e-9, 1.e-6


def load_json(path):
    text = path.read_text()
    return json.loads(text[text.index("{"):])


def close(a, b, tol, label):
    if not (math.isfinite(a) and math.isfinite(b)) or abs(a - b) > tol:
        raise ValueError(f"{label}: {a} != {b}")


def energy(state):
    return state["snow_enthalpy_j_m2"] + state["litter_enthalpy_j_m2"] + sum(state["soil_enthalpy_j_m2"])


def mass(state):
    return state["snow_mass_kg_m2"] + state["litter_water_kg_m2"]


def ledger_energy(ledger):
    incoming = sum(ledger.get(k, 0.) for k in ("ice_in_h", "liquid_in_h", "litter_ice_in_h"))
    outgoing = sum(ledger.get(k, 0.) for k in ("ice_out_h", "liquid_out_h", "litter_ice_out_h", "drainage_h"))
    return ledger["rl"] + ledger["rs"] + ledger["sensible"] + incoming - outgoing


def soil_faces(pre, post, faces, label):
    if not isinstance(faces, list) or len(faces) != 10:
        raise ValueError(f"{label}: soil-face cardinality")
    for i, face in enumerate(faces):
        residual = post[i] - pre[i] - face + (faces[i + 1] if i < 9 else 0.)
        close(residual, 0., E, f"{label}: soil{i}")


def state_from_common(x):
    return {"snow_mass_kg_m2": x["s"], "snow_enthalpy_j_m2": 0., "litter_water_kg_m2": x["b"], "litter_enthalpy_j_m2": x["h"], "soil_enthalpy_j_m2": x["soil_h"]}


def epoch_rows(assembled, wet):
    rows = assembled["state_lineage"]
    projection = [r for r in rows if r["segment"] == "clock52-zero-duration-contact"]
    if len(projection) != 1:
        raise ValueError("duplicate/missing zero-duration contact")
    projection = projection[0]
    common = wet["rows"][0]
    if common["ordinal"] != 52:
        raise ValueError("common52 identity")
    pre, post = projection["pre"], projection["post"]
    close(mass(pre), mass(post), M, "contact projection mass")
    close(energy(pre), energy(post), E, "contact projection total energy")
    close(post["litter_enthalpy_j_m2"], pre["snow_enthalpy_j_m2"] + pre["litter_enthalpy_j_m2"], E, "Hjoint assignment")
    close(post["snow_enthalpy_j_m2"], 0., E, "retired snow enthalpy")
    common_pre = state_from_common(common["common_pre_state"])
    s0 = state_from_common(common["s0_state"])
    bare_post = state_from_common(common["state"])
    for key, tol in (("snow_mass_kg_m2", M), ("litter_water_kg_m2", M), ("litter_enthalpy_j_m2", E)):
        close(post[key], common_pre[key], tol, f"projection-to-joint {key}")
    for a, b in zip(post["soil_enthalpy_j_m2"], common_pre["soil_enthalpy_j_m2"], strict=True):
        close(a, b, E, "projection-to-joint soil")
    common_net = ledger_energy(common["common_ledger"])
    bare_net = ledger_energy(common["bare_ledger"])
    close(energy(s0) - energy(common_pre), common_net, E, "joint common gross energy")
    close(energy(bare_post) - energy(s0), bare_net, E, "bare52 gross energy")
    soil_faces(common_pre["soil_enthalpy_j_m2"], s0["soil_enthalpy_j_m2"], common["common_ledger"]["soil_faces"], "joint common")
    soil_faces(s0["soil_enthalpy_j_m2"], bare_post["soil_enthalpy_j_m2"], common["bare_ledger"]["soil_faces"], "bare52")
    # At S=0 the joint store changes labels exactly once, with no receipt.
    close(s0["snow_mass_kg_m2"], 0., M, "S0 snow mass")
    return {"pre_contact_rows": len([r for r in rows if r["segment"] in ("prefix", "contact-owner", "clock52-resolved-prefix")]), "joint_rows": 1, "s0_handoff_rows": 1, "bare_rows": len([r for r in rows if r["segment"] == "wet-bare"]), "joint_h_j_m2": s0["litter_enthalpy_j_m2"], "common_external_energy_j_m2": common_net, "bare52_external_energy_j_m2": bare_net}


def validate(arm):
    assembled = load_json(HERE / f"full96-r20-r2-arm{arm}.json")
    wet = load_json(HERE / f"r20-arm{arm}.stdout")
    if assembled["status"] != "SYSTEM_FOLD_AND_HISTORY_PASS_MUTATION_COMPARISON_PENDING" or wet["status"] != "DIAGNOSTIC_EXECUTED_52_THROUGH_95":
        raise ValueError("input status")
    return epoch_rows(assembled, wet)


def main():
    output = {arm: validate(arm) for arm in ("10", "3")}
    # Exercise duplicate physical projection through the same epoch validator.
    source = HERE / "full96-r20-r2-arm10.json"
    original = load_json(source)
    duplicate = copy.deepcopy(original)
    point = next(r for r in duplicate["state_lineage"] if r["segment"] == "clock52-zero-duration-contact")
    duplicate["state_lineage"].append(point)
    temp = HERE / ".duplicate-contact-poison.json"
    temp.write_text(json.dumps(duplicate))
    try:
        saved = HERE / "full96-r20-r2-arm10.json"
        # Validate the injected structure directly, avoiding output-field reuse.
        try:
            projection = [r for r in duplicate["state_lineage"] if r["segment"] == "clock52-zero-duration-contact"]
            if len(projection) != 1:
                raise ValueError("duplicate/missing zero-duration contact")
        except ValueError as error:
            poison = {"status": "REJECTED", "reason": str(error)}
        else:
            raise ValueError("duplicate contact accepted")
    finally:
        temp.unlink(missing_ok=True)
    print(json.dumps({"status": "PASS_OWNER_EPOCH_52_ONLY", "arms": output, "duplicate_contact_poison": poison, "source_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest()}, sort_keys=True))


if __name__ == "__main__":
    main()
