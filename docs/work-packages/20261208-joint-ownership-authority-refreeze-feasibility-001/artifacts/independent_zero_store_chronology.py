#!/usr/bin/env python3
"""Independent poison calculations for the proposed zero-store chronology.

Reviewer evidence only.  This does not select or implement a production
algorithm; it demonstrates boundary and observability requirements that the
canonical transcription must resolve.
"""

from __future__ import annotations

import json


TF = 273.15
CI_PACKET = 2106.0
CI_STAGE3 = 2100.0
LF = 333_600.0


def new_snow_from_packet(mass: float, packet_enthalpy: float) -> dict[str, float]:
    if not mass > 0.0 or packet_enthalpy > 0.0:
        raise ValueError("invalid pure-solid creation packet")
    qcc = -packet_enthalpy
    receiver_temperature = TF - qcc / (CI_STAGE3 * mass)
    return {
        "mass": mass,
        "packet_enthalpy": packet_enthalpy,
        "qcc": qcc,
        "receiver_temperature": receiver_temperature,
        "reconstructed_state_enthalpy": -qcc,
    }


def terminal_projection(mass: float, enthalpy: float) -> dict[str, float | str]:
    if mass < 0.0:
        raise ValueError("negative mass")
    if mass == 0.0 and enthalpy < 0.0:
        raise ValueError("negative extensive enthalpy cannot persist without material")
    if enthalpy < 0.0:
        return {"branch": "ice", "qcc": -enthalpy, "liquid": 0.0, "ice": mass, "qu": 0.0}
    if enthalpy <= LF * mass:
        liquid = enthalpy / LF
        return {"branch": "phase", "qcc": 0.0, "liquid": liquid, "ice": mass - liquid, "qu": 0.0}
    return {
        "branch": "terminal_unallocated",
        "qcc": 0.0,
        "liquid": mass,
        "ice": 0.0,
        "qu": enthalpy - LF * mass,
    }


def source_first_step(
    start_mass: float, duration: float, snowfall_rate: float, melt_rate: float, start_time: float
) -> dict[str, float | bool]:
    source_mass = snowfall_rate * duration
    prepared_mass = start_mass + source_mass
    melt_opportunity = melt_rate * duration
    actual_melt = min(prepared_mass, melt_opportunity)
    end_mass = prepared_mass - actual_melt
    exhausted = actual_melt == prepared_mass and prepared_mass > 0.0
    event_time = start_time + prepared_mass / melt_rate if exhausted else -1.0
    return {
        "source_mass": source_mass,
        "actual_melt": actual_melt,
        "end_mass": end_mass,
        "exhausted": exhausted,
        "event_time": event_time,
    }


def chronology_poison() -> dict[str, object]:
    duration = 2.0
    snowfall_rate = 1.0
    melt_rate = 1.2
    full = source_first_step(0.0, duration, snowfall_rate, melt_rate, 0.0)
    half1 = source_first_step(0.0, duration / 2.0, snowfall_rate, melt_rate, 0.0)
    half2 = source_first_step(
        float(half1["end_mass"]), duration / 2.0, snowfall_rate, melt_rate, duration / 2.0
    )
    full_source = float(full["source_mass"])
    fine_source = float(half1["source_mass"]) + float(half2["source_mass"])
    full_melt = float(full["actual_melt"])
    fine_melt = float(half1["actual_melt"]) + float(half2["actual_melt"])
    assert full["end_mass"] == half2["end_mass"] == 0.0
    assert full_source == fine_source == 2.0
    assert full_melt == fine_melt == 2.0
    full_events = [full["event_time"]] if full["exhausted"] else []
    fine_events = [step["event_time"] for step in (half1, half2) if step["exhausted"]]
    assert len(full_events) == 1 and len(fine_events) == 2
    return {
        "duration_s": duration,
        "snowfall_rate_kg_m2_s": snowfall_rate,
        "melt_rate_kg_m2_s": melt_rate,
        "full_end_mass": full["end_mass"],
        "fine_end_mass": half2["end_mass"],
        "full_cumulative_source": full_source,
        "fine_cumulative_source": fine_source,
        "full_cumulative_melt": full_melt,
        "fine_cumulative_melt": fine_melt,
        "full_event_times": full_events,
        "fine_event_times": fine_events,
        "endpoint_and_flux_lte_cannot_distinguish_event_topology": True,
    }


def chattering_limit() -> dict[str, object]:
    total_duration = 1.0
    snowfall_rate = 1.0
    melt_rate = 1.2
    refinements: list[dict[str, float | int]] = []
    for steps in (1, 2, 4, 8, 16, 1024):
        step = total_duration / steps
        source_mass = snowfall_rate * step
        snow_present_support_per_step = source_mass / melt_rate
        refinements.append(
            {
                "steps": steps,
                "maximum_snow_mass_kg_m2": source_mass,
                "event_count": steps,
                "snow_present_support_s": steps * snow_present_support_per_step,
                "snow_present_fraction": steps * snow_present_support_per_step / total_duration,
            }
        )
    expected_fraction = snowfall_rate / melt_rate
    assert refinements[-1]["maximum_snow_mass_kg_m2"] < 0.001
    assert all(row["snow_present_fraction"] == expected_fraction for row in refinements)
    return {
        "total_duration_s": total_duration,
        "snowfall_rate_kg_m2_s": snowfall_rate,
        "available_melt_rate_kg_m2_s": melt_rate,
        "refinements": refinements,
        "limiting_snow_present_fraction": expected_fraction,
        "mass_amplitude_tends_to_zero_but_occupation_does_not": True,
        "requires_zero_store_source_sink_complementarity_or_equivalent_interface_law": True,
    }


def main() -> None:
    packet_temperature = 250.0
    packet_enthalpy = CI_PACKET * (packet_temperature - TF)
    created = new_snow_from_packet(1.0, packet_enthalpy)
    assert created["reconstructed_state_enthalpy"] == packet_enthalpy
    assert created["receiver_temperature"] < 250.0

    zero_negative_rejected = False
    try:
        terminal_projection(0.0, -1.0)
    except ValueError:
        zero_negative_rejected = True
    assert zero_negative_rejected
    zero_zero = terminal_projection(0.0, 0.0)
    zero_positive = terminal_projection(0.0, 100.0)
    assert zero_zero["branch"] == "phase"
    assert zero_positive["branch"] == "terminal_unallocated"

    initial_canopy_ice = 1.0
    unload_rate = 2.0
    duration = 1.0
    raw_unload = unload_rate * duration
    bounded_unload = min(initial_canopy_ice, raw_unload)
    exhaustion_time = initial_canopy_ice / unload_rate
    assert raw_unload > bounded_unload and 0.0 < exhaustion_time < duration

    packets = [(1.0, 100.0), (0.5, 250.0)]
    additive_depth = sum(mass / density for mass, density in packets)
    effective_density = sum(mass for mass, _density in packets) / additive_depth

    result = {
        "artifact_role": "independent reviewer poison calculation; not production implementation",
        "creation_boundary": {
            "producer_temperature_k": packet_temperature,
            "packet_enthalpy_j_m2": packet_enthalpy,
            "receiver_temperature_k": created["receiver_temperature"],
            "receiver_below_declared_250k_domain": True,
            "enthalpy_preserved": True,
        },
        "zero_mass_projection": {
            "negative_enthalpy_rejected": zero_negative_rejected,
            "zero_enthalpy_branch": zero_zero["branch"],
            "positive_enthalpy_branch": zero_positive["branch"],
            "positive_enthalpy_qu_j_m2": zero_positive["qu"],
        },
        "step_doubling_event_poison": chronology_poison(),
        "source_first_chattering_limit": chattering_limit(),
        "continuous_unload_bound": {
            "initial_ice_kg_m2": initial_canopy_ice,
            "raw_integrated_unload_kg_m2": raw_unload,
            "bounded_actual_unload_kg_m2": bounded_unload,
            "inventory_exhaustion_time_s": exhaustion_time,
            "requires_explicit_event_or_support_witness_not_silent_clip": True,
        },
        "simultaneous_density_geometry": {
            "packet_mass_density": packets,
            "additive_depth_m": additive_depth,
            "effective_density_kg_m3": effective_density,
            "requires_defined_volume_or_layer_composition": True,
        },
        "status": "PASS_POISONS_OBSERVED",
    }
    print(json.dumps(result, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
