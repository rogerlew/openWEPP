#!/usr/bin/env python3
"""Independent arithmetic reconstruction of the direct TLIVE test receipt."""

from __future__ import annotations

import json
import math
import struct
import sys
from pathlib import Path


def f32(x: float) -> float:
    return struct.unpack(">f", struct.pack(">f", x))[0]


def bits(x: float) -> int:
    return struct.unpack(">I", struct.pack(">f", x))[0]


def main(capture_path: Path, transaction_path: Path, output_path: Path) -> None:
    cap = json.loads(capture_path.read_text())
    tx = json.loads(transaction_path.read_text())
    f = cap["f64"]
    tave = (f["tmax"] + f["tmin"]) * 0.5
    span = f["otemp"] - f["btemp"]
    gdd = max(tave - f["btemp"], 0.0)
    temstr = max(math.sin(1.5708 * min(gdd / span, 1.0)), 0.0)
    reg = min(f["watstr"], temstr)
    par = 0.02092 * f["radly"] * (1.0 - math.exp(-f["extnct"] * (f["lai"] + 0.05)))
    ddm = 0.0001 * cap["final_writer"]["adjusted_be"] * par

    c = {key: f32(value["value"]) for key, value in cap["f32"].items()}
    temp_sum = f32(c["tmax"] + c["tmin"])
    tave32 = f32(temp_sum * f32(0.5))
    span32 = f32(c["otemp"] - c["btemp"])
    gdd_raw32 = f32(tave32 - c["btemp"])
    gdd32 = max(gdd_raw32, f32(0.0))
    stress_arg32 = f32(f32(1.5708) * gdd32 / span32)
    temstr32 = max(f32(math.sin(stress_arg32)), f32(0.0))
    reg32 = min(c["watstr"], temstr32)
    exparg32 = f32(-(f32(c["extnct"] * f32(c["lai"] + f32(0.05)))))
    exptrm32 = f32(math.exp(exparg32))
    par32 = f32(f32(f32(0.02092) * c["radly"]) * f32(1.0 - exptrm32))
    ddm32 = f32(f32(f32(0.0001) * f32(cap["final_writer"]["adjusted_be"])) * par32)

    output = {
        "kind": "independent QA reconstruction from direct test-only capture",
        "capture_schema": cap["schema"],
        "f64": {
            "gdd": gdd, "reg": reg, "par": par, "ddm": ddm,
            "matches_capture": {key: math.isclose(value, f[key], rel_tol=0.0, abs_tol=1e-15)
                                for key, value in {"gdd": gdd, "reg": reg, "par": par, "ddm": ddm}.items()},
        },
        "f32": {
            "gdd": {"value": gdd32, "bits": bits(gdd32)},
            "reg": {"value": reg32, "bits": bits(reg32)},
            "par": {"value": par32, "bits": bits(par32)},
            "ddm": {"value": ddm32, "bits": bits(ddm32)},
            "matches_capture_bits": {key: bits(value) == cap["f32"][key]["bits"]
                                      for key, value in {"gdd": gdd32, "reg": reg32, "par": par32, "ddm": ddm32}.items()},
        },
        "receipt_and_consumer": {
            "prior_tlive_zero_bits": cap["prior_committed_tlive_bits"] == 0,
            "pre_growth_cover_positive": cap["pre_growth"]["cancov"] > 0.0,
            "pre_growth_lai_positive": cap["pre_growth"]["lai"] > 0.0,
            "adjusted_be_zero": cap["final_writer"]["adjusted_be"] == 0.0,
            "wb15_interception_zero_bits": cap["wb15"]["interception_bits"] == 0,
            "receipt_staged_pending_day_zero": cap["wb15"]["receipt_pending_after_build"] == 0,
            "transaction_late_failure": tx["late_post_consumption_failure"],
            "transaction_rollback_count_zero": tx["after_rollback"]["count"] == 0,
            "transaction_retry_count_one": tx["retry_after_successful_executor_commit"]["count"] == 1,
        },
        "limits": [
            "Reconstruction is for the captured p313 day and test transaction only.",
            "It does not establish WAT equality/closure, a general positive-growth law, campaign evidence, or baseline/current trajectory equivalence.",
            "The direct capture was used; the earlier mirrored capture is superseded and was not used.",
        ],
    }
    output_path.write_text(json.dumps(output, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]))
