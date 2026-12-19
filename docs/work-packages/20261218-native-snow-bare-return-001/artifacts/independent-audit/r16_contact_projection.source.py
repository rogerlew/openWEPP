#!/usr/bin/env python3
"""Independent zero-duration contact projection from the corrected R16 event."""
from __future__ import annotations
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
RAW = HERE / "contact-event-r45-r16-owner-vectors.raw.json"
EVENT_OUT = HERE / "contact-event-r45-r16-owner-vectors.json"
OUT = HERE / "contact-r16-independent-projection.json"
SEED_OUT = HERE / "contact-r16-independent-seeds.json"
LF = 333600.0

def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()

def project(event):
    v = event["event_state"]
    if len(v) != 40 or event["ordinal"] != 52:
        raise ValueError("R16 contact event schema")
    snow, snow_h, litter_h, water = float(event["threshold_mass_kg_m2"]), float(v[1]), float(v[2]), float(v[35])
    joint = snow_h + litter_h
    liquid = joint / LF
    if not (snow > 0. and snow_h < 0. and 0. <= water <= liquid <= water + snow):
        raise ValueError("R16 snow-first zero-duration contact domain")
    melt = liquid - water
    snow_after = snow - melt
    if snow_after < 0.:
        raise ValueError("R16 full melt requires unqualified warm path")
    return {"evidence":"input-derived R16 zero-duration snow-first projector; no production state or trajectory seed",
            "elapsed_s":float(event["event_elapsed_s"]),"remaining_s":1800. - float(event["event_elapsed_s"]),
            "joint_h_j_m2":joint,"full_snow_melt_threshold_j_m2":LF * (water + snow),
            "melt_kg_m2":melt,"snow_after_kg_m2":snow_after,"litter_water_after_kg_m2":liquid,
            "snow_enthalpy_after_j_m2":0.,"litter_enthalpy_after_j_m2":joint,
            "contact_heat_litter_to_snow_j_m2":-snow_h + LF*melt,
            "meltwater_enthalpy_to_litter_j_m2":LF*melt}

def main():
    raw=json.loads(RAW.read_text())
    if raw.get("status") != "REFERENCE_FAILURE" or set(raw.get("arms",{})) != {"10","3"}:
        raise ValueError("R16 raw arm inventory")
    events={}
    for arm in ("10","3"):
        message=raw["arms"][arm].get("message","")
        if "ContactCandidate:" not in message:
            raise ValueError("R16 ContactCandidate52 sentinel")
        event=json.loads(message.split("ContactCandidate: ",1)[1])
        if event.get("ordinal") != 52: raise ValueError("R16 sentinel ordinal")
        events[arm]=event
    events["inter_arm_event_time_delta_s"]=events["10"]["event_elapsed_s"]-events["3"]["event_elapsed_s"]
    EVENT_OUT.write_text(json.dumps(events,indent=2,sort_keys=True)+"\n")
    result={"schema":"openwepp.independent-r16-contact-projection","version":1,"status":"PASS",
            "raw_sha256":sha(RAW),"event_sha256":sha(EVENT_OUT),"source_sha256":sha(Path(__file__)),
            "tolerances":{"mass_kg_m2":1e-9,"energy_j_m2":1e-6,"time_s":1e-6},
            "arms":{arm:project(events[arm]) for arm in ("10","3")}}
    result["inter_arm_elapsed_delta_s"]=result["arms"]["10"]["elapsed_s"]-result["arms"]["3"]["elapsed_s"]
    OUT.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    # The inherited continuation's immutable input shape is an arm map.  Keep
    # that narrow compatibility view distinct from this richer provenance
    # record rather than making it infer through a metadata envelope.
    SEED_OUT.write_text(json.dumps(result["arms"],indent=2,sort_keys=True)+"\n")
    print(json.dumps({"status":"PASS","projection":str(OUT),"event":str(EVENT_OUT)},sort_keys=True))
if __name__ == "__main__": main()
