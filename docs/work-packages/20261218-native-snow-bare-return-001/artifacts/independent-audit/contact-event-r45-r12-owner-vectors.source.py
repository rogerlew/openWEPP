#!/usr/bin/env python3
"""R11 replay with lossless wet-owner vector serialization only.

This loads the retained r11 event locator unchanged and patches only its
in-memory independent outcome serializer.  It changes no physics, solver,
tolerance, forcing, or stop boundary.
"""
from __future__ import annotations

import importlib.util
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
R11 = HERE / "contact-event-r45-r11.source.py"


def load_r11():
    spec = importlib.util.spec_from_file_location("r11_contact_source", R11)
    module = importlib.util.module_from_spec(spec)
    if spec.loader is None:
        raise RuntimeError("r11 source loader")
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def install_owner_vector_capture(base):
    """Retain live wet vectors before the inherited serializer truncates them."""
    original = base.outcome_record
    phase = base.phase

    def captured(outcome, current, pre, control):
        record = original(outcome, current, pre, control)
        if isinstance(outcome, phase.PhaseCandidate):
            result = outcome.result
            if result.initial_wet is None or result.prefix_wet is None:
                raise phase.PhaseUnsupported("phase wet vectors absent")
            if result.initial_wet.shape != (phase.WET_COLD_SIZE,) or result.prefix_wet.shape != (phase.WET_COLD_SIZE,):
                raise phase.PhaseUnsupported("phase wet vector schema")
            record["owner_wet_vectors"] = {
                "kind": "phase",
                "initial_wet": result.initial_wet.tolist(),
                "prefix_wet": result.prefix_wet.tolist(),
                "final_phase": result.final.tolist(),
            }
        elif isinstance(outcome, phase.ColdComplete) and outcome.wet_closure is not None:
            if outcome.initial_wet is None or outcome.final_wet is None:
                raise phase.PhaseUnsupported("wet cold vectors absent")
            if outcome.initial_wet.shape != (phase.WET_COLD_SIZE,) or outcome.final_wet.shape != (phase.WET_COLD_SIZE,):
                raise phase.PhaseUnsupported("wet cold vector schema")
            record["owner_wet_vectors"] = {
                "kind": "cold_complete",
                "initial_wet": outcome.initial_wet.tolist(),
                "final_wet": outcome.final_wet.tolist(),
            }
        return record

    base.outcome_record = captured


def main(control: str, thermal: str, bare: str) -> None:
    r11 = load_r11()
    original_load = r11.load

    def load(name, path):
        module = original_load(name, path)
        if name == "may_independent_reference":
            install_owner_vector_capture(module)
        if name == "frozen_two_day_wrapper":
            # r11 executes a copied wrapper namespace.  Patch the wrapper's
            # loader too, so its later load of may_independent_reference sees
            # the serializer instrumentation.
            wrapper_load = module.load
            def wrapper_capture_load(inner_name, inner_path):
                inner = wrapper_load(inner_name, inner_path)
                if inner_name == "may_independent_reference":
                    install_owner_vector_capture(inner)
                return inner
            module.load = wrapper_capture_load
        return module

    r11.load = load
    r11.main(control, thermal, bare)


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit("usage: contact-event-r45-r12-owner-vectors.source.py CONTROL THERMAL BARE")
    main(*sys.argv[1:])
