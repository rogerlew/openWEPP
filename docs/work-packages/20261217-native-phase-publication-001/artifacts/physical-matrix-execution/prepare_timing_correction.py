#!/usr/bin/env python3
"""Prepare timing-corrected controls per NG1825-1836; preserve original trials."""
import copy
import hashlib
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
SOURCE = ROOT / "mixed-control/ng40-late-arrival-v2-r3.json"
assert hashlib.sha256(SOURCE.read_bytes()).hexdigest() == "6f4dba2c6ad268f11626f3d203f709aa31c7b6ee8a911917647ac4074877ab47"
base = json.loads(SOURCE.read_text())
template = base["days"][1]["cold_snow"]["clocks"][46]["right_endpoint_dry_snow"]

def residual(t):
    tc = t - 273.15
    diffusivity = 2.06e-5 * (274. / 273.15) ** 1.75
    conductivity = .000063 * 274. + .00673
    latent = 1000. * (2834.1 - .29 * tc - .004 * tc**2)
    saturation = 611.15 * math.exp(22.452 * tc / (272.55 + tc))
    return (.01801528 * saturation / (8.31441 * t)
            + (conductivity / diffusivity) * (t - 274.) / latent
            - .01801528 * 550. / (8.31441 * 274.))

def produce(name, clock, mass):
    lo, hi = 250., 273.15
    assert residual(lo) < 0 < residual(hi)
    for count in range(1, 41):
        t = (lo + hi) / 2.
        assert lo < t < hi
        value, width = residual(t), (hi - lo) / 4.
        if width <= 5e-9 and abs(value) <= 1e-12:
            break
        if value <= 0:
            lo = t
        else:
            hi = t
    else:
        raise RuntimeError("canonical receipt budget exhausted")
    receipt = copy.deepcopy(template)
    for key in ("clock_ordinal", "start_epoch_s", "end_epoch_s"):
        receipt[key] = clock[key]
    receipt.update(receipt_id=f"{name}:{clock['clock_ordinal']}",
                   mass_kg_m2=mass, temperature_k=t,
                   enthalpy_j_m2=mass * (2106. * (t - 273.15)),
                   solver_witness={"air_temperature_k":274., "actual_vapor_pressure_pa":550.,
                       "evaluations":count+2, "midpoint_evaluations":count,
                       "half_width_k":width, "absolute_residual_kg_m3":abs(value)})
    receipt["provenance"].update(source_identity=receipt["receipt_id"],
        conversion_reference="ASSUMED_FOR_EXECUTION: predeclared NG40 physical matrix",
        support=f"tile:0:provider:0:clock:{clock['clock_ordinal']}:end:{clock['end_epoch_s']}:kg_m2_tile")
    return receipt

manifest = {"schema":"openwepp.phase-matrix-input-freeze", "controls":{},
    "source_sha256":hashlib.sha256(SOURCE.read_bytes()).hexdigest(),
    "protocol_sha256":hashlib.sha256((ROOT/"physical-matrix-design/protocol.json").read_bytes()).hexdigest(),
    "generator_sha256":hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
    "intent":"NG1825-1836 carried-f correction before measurement: sigma25 arrival92 predicts failure95; arrival93 plus endpoint94 recooling predicts warming95. No forcing change."}
for name, sigma, arrival, recool in (("late-optical-timing",25.,92,False),
                                    ("recooling-timing",25.,93,True)):
    data = copy.deepcopy(base)
    data["cold_support"]["cover"]["sigma_topo_m"] = sigma
    data["cold_support"]["cover"]["provenance"] = {
        "producer_id":"synthetic", "source_uri":f"synthetic://ng40-matrix/{name}",
        "method":"declared_assumption", "assumptions":["Predeclared physical-matrix sigma; no empirical calibration"]}
    clocks = data["days"][1]["cold_snow"]["clocks"]
    clocks[46]["right_endpoint_dry_snow"] = None
    clocks[arrival-48]["right_endpoint_dry_snow"] = produce(name,clocks[arrival-48],.16)
    if recool:
        clocks[46]["right_endpoint_dry_snow"] = produce(name,clocks[46],.001)
    path = HERE / f"{name}.json"
    with path.open("x") as stream:
        stream.write(json.dumps(data,indent=2,sort_keys=True)+"\n")
    manifest["controls"][name] = {"path":str(path.relative_to(ROOT)),
        "sha256":hashlib.sha256(path.read_bytes()).hexdigest(),
        "expected":"typed late optical failure before day2 publication" if name=="late-optical-timing" else "complete day2 V3 with multiple phase clocks",
        "sigma_topo_m":sigma,"arrival_global_clock":arrival,"recooling_endpoint":94 if recool else None}
with (HERE/"timing-inputs-freeze.json").open("x") as stream:
    stream.write(json.dumps(manifest,indent=2,sort_keys=True)+"\n")
print(json.dumps(manifest,sort_keys=True))
