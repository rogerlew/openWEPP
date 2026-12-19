#!/usr/bin/env python3
"""R16 independent contact capture using explicit day-122/day-123 geometry."""
from __future__ import annotations

import importlib.util
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
R11 = HERE / "contact-event-r45-r11.source.py"
LOW = HERE / "r16_low_geometry.source.py"


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    if spec.loader is None:
        raise RuntimeError("R16 loader")
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def install_owner_vector_capture(base):
    original, phase = base.outcome_record, base.phase
    def captured(outcome, current, pre, control):
        record = original(outcome, current, pre, control)
        if isinstance(outcome, phase.PhaseCandidate):
            result = outcome.result
            if result.initial_wet is None or result.prefix_wet is None:
                raise phase.PhaseUnsupported("phase wet vectors absent")
            record["owner_wet_vectors"] = {"kind": "phase", "initial_wet": result.initial_wet.tolist(), "prefix_wet": result.prefix_wet.tolist(), "final_phase": result.final.tolist()}
        elif isinstance(outcome, phase.ColdComplete) and outcome.wet_closure is not None:
            if outcome.initial_wet is None or outcome.final_wet is None:
                raise phase.PhaseUnsupported("wet cold vectors absent")
            record["owner_wet_vectors"] = {"kind": "cold_complete", "initial_wet": outcome.initial_wet.tolist(), "final_wet": outcome.final_wet.tolist()}
        return record
    base.outcome_record = captured


def main(control, thermal, bare):
    r11 = load("r16_contact_source", R11)
    original_load = r11.load
    def patched_load(name, path):
        module = original_load(name, path)
        if name == "frozen_two_day_wrapper":
            module.LOW_PATH = LOW
            wrapper_load = module.load
            def wrapper_patched(inner_name, inner_path):
                if inner_name == "may_low_reference":
                    inner = load("may_low_reference", LOW)
                else:
                    inner = wrapper_load(inner_name, inner_path)
                if inner_name == "may_independent_reference":
                    install_owner_vector_capture(inner)
                return inner
            module.load = wrapper_patched
        if name == "may_independent_reference":
            install_owner_vector_capture(module)
        return module
    r11.load = patched_load
    r11.main(control, thermal, bare)


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit("usage: contact-event-r45-r16-owner-vectors.source.py CONTROL THERMAL BARE")
    main(*sys.argv[1:])
