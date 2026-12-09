#!/usr/bin/env python3
"""Independent endpoint and observation reconstruction for the three regime probes."""

from __future__ import annotations

import hashlib
import json
from decimal import Decimal, getcontext
from pathlib import Path


getcontext().prec = 50

HERE = Path(__file__).resolve().parent
LOGS = HERE / "buildlogs"
D = Decimal
TF = D("273.15")
LF = D("333600")
CS = D("2100")
CI = D("2106")
CW = D("4218")
CD = D("2600.1")
SOIL_C = D("180000")
DAY = D("86400")

INITIAL = {
    "snow_free": {
        "snow": D("0"),
        "litter_ice": D("0"),
        "litter_liquid": D("0.8"),
        "temperature_k": D("275.15"),
        "soil_temperature_k": D("274.15"),
    },
    "persistent_snow": {
        "snow": D("0.25"),
        "litter_ice": D("0.55"),
        "litter_liquid": D("0"),
        "temperature_k": D("271.15"),
        "soil_temperature_k": D("272.15"),
    },
    "transition": {
        "snow": D("0.25"),
        "litter_ice": D("0.55"),
        "litter_liquid": D("0"),
        "temperature_k": D("271.15"),
        "soil_temperature_k": D("272.15"),
    },
}


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def fields(line: str) -> dict[str, str]:
    return dict(token.split("=", 1) for token in line.split() if "=" in token)


def load(regime: str, mode: str) -> dict[str, dict[str, str]]:
    path = LOGS / f"functional-{regime.replace('_', '-')}-{mode}.log"
    lines = path.read_text(encoding="utf-8").splitlines()
    return {
        "summary": fields(lines[0]),
        "day": fields(lines[1]),
        "state": fields(lines[2]),
        "ledgers": fields(lines[3]),
        "sha256": {"value": sha256(path)},
    }


def dec(row: dict[str, str], key: str) -> Decimal:
    return D(row[key])


def mass(state: dict[str, Decimal]) -> Decimal:
    return state["snow"] + state["litter_ice"] + state["litter_liquid"]


def joint_h(state: dict[str, Decimal]) -> Decimal:
    dt = state["temperature_k"] - TF
    return (
        CS * state["snow"] * dt
        + CD * dt
        + CI * state["litter_ice"] * dt
        + state["litter_liquid"] * (LF + CW * dt)
    )


def soil_h(state: dict[str, Decimal]) -> Decimal:
    return SOIL_C * (state["soil_temperature_k"] - TF)


def final_state(row: dict[str, str]) -> dict[str, Decimal]:
    return {
        "snow": dec(row, "snow"),
        "litter_ice": dec(row, "litter_ice"),
        "litter_liquid": dec(row, "litter_liquid"),
        "temperature_k": dec(row, "common_t_k"),
        "soil_temperature_k": dec(row, "soil_t_k"),
    }


def expected_source(regime: str) -> tuple[Decimal, Decimal]:
    if regime == "snow_free":
        return D(0), D(0)
    first_mass = D("1e-8") * D("43200")
    second_mass = D("5e-9") * D("43200")
    heat = CI * first_mass * D("-8") + CI * second_mass * D("-5")
    return first_mass + second_mass, heat


def close(a: Decimal, b: Decimal, absolute: Decimal) -> bool:
    return abs(a - b) <= absolute + D("1e-8") * max(abs(a), abs(b))


def main() -> None:
    results: dict[str, object] = {
        "identity": "independent-snow-regime-endpoint-reconstruction-v1",
        "inputs": {},
        "regimes": {},
    }
    for regime in INITIAL:
        off = load(regime, "off")
        on = load(regime, "on")
        results["inputs"][regime] = {
            "off_log_sha256": off["sha256"]["value"],
            "on_log_sha256": on["sha256"]["value"],
        }

        equality_keys = (
            "regime_id",
            "days",
            "completed_seconds_per_day",
            "attempted_carrier_calls",
            "accepted_trials",
            "rejected_trials",
            "checksum",
        )
        exact_equivalence = all(
            off["summary"][key] == on["summary"][key] for key in equality_keys
        ) and off["state"] == on["state"] and off["ledgers"] == on["ledgers"]

        summary = on["summary"]
        state_row = on["state"]
        ledgers = on["ledgers"]
        initial = INITIAL[regime]
        final = final_state(state_row)
        expected_mass, expected_heat = expected_source(regime)
        external_mass = dec(ledgers, "external_mass")
        external_heat = dec(ledgers, "external_heat_j_m2")
        source_mass = dec(ledgers, "source_mass")
        source_heat = dec(ledgers, "source_heat_j_m2")
        surface_heat = dec(ledgers, "surface_heat_j_m2")
        soil_transfer = dec(ledgers, "soil_heat_j_m2")
        reconstructed_soil_transfer = soil_h(final) - soil_h(initial)
        joint_delta = joint_h(final) - joint_h(initial)
        system_delta = joint_delta + reconstructed_soil_transfer
        free_seconds = dec(summary, "accepted_snow_free_seconds")
        covered_seconds = dec(summary, "accepted_snow_covered_seconds")
        carrier = int(summary["attempted_carrier_calls"])
        accepted = int(summary["accepted_trials"])
        rejected = int(summary["rejected_trials"])

        checks = {
            "off_on_physical_and_original_counts_exact": exact_equivalence,
            "carrier_equals_three_times_all_trials": carrier == 3 * (accepted + rejected),
            "accepted_path_elapsed_seconds_exact": free_seconds + covered_seconds == DAY,
            "endpoint_mass_closes": close(mass(final) - mass(initial), external_mass, D("1e-9")),
            "source_mass_matches_physical_time_not_attempt_count": close(source_mass, expected_mass, D("1e-9")),
            "source_heat_matches_ci_receipt_schedule": close(source_heat, expected_heat, D("1e-6")),
            "surface_plus_source_matches_external_ledger": close(surface_heat + source_heat, external_heat, D("1e-6")),
            "soil_transfer_matches_temperature_endpoint": close(soil_transfer, reconstructed_soil_transfer, D("1e-6")),
            "joint_enthalpy_closes_to_external_less_soil": close(joint_delta, external_heat - soil_transfer, D("1e-6")),
            "system_enthalpy_closes_to_external": close(system_delta, external_heat, D("1e-6")),
            "cover_seconds_within_post_source_snow_support": D(0) <= dec(summary, "accepted_cover_seconds") <= covered_seconds,
        }
        if regime == "snow_free":
            checks.update(
                {
                    "genuine_zero_source_attempts": int(summary["attempted_source_calls"]) == 0,
                    "genuine_zero_snow_flux_attempts": int(summary["attempted_snow_flux_evals"]) == 0,
                    "all_physical_time_snow_free": free_seconds == DAY and covered_seconds == 0,
                    "snow_surface_heat_zero": dec(ledgers, "snow_surface_heat_j_m2") == 0,
                    "non_snow_floor_transfer_active": soil_transfer != 0,
                }
            )
        elif regime == "persistent_snow":
            checks.update(
                {
                    "positive_snow_at_all_observed_accepted_states": summary["persistent_snow_at_observed_accepted_states"] == "true" and dec(summary, "min_snow_kg_m2") > 0,
                    "all_physical_time_snow_supported": covered_seconds == DAY and free_seconds == 0,
                    "no_observed_phase_change": int(summary["phase_events"]) == 0,
                    "cold_endpoint": final["temperature_k"] < TF,
                }
            )
        else:
            checks.update(
                {
                    "actual_observed_phase_change": int(summary["phase_events"]) > 0,
                    "all_physical_time_retains_positive_snow": covered_seconds == DAY and free_seconds == 0,
                    "frozen_controller_tuple": (carrier, accepted, rejected) == (391650, 65512, 65038),
                    "frozen_checksum": int(summary["checksum"]) == 6521398806942098498,
                }
            )

        results["regimes"][regime] = {
            "checks": checks,
            "residuals": {
                "mass_kg_m2": str(mass(final) - mass(initial) - external_mass),
                "source_mass_kg_m2": str(source_mass - expected_mass),
                "source_heat_j_m2": str(source_heat - expected_heat),
                "soil_transfer_j_m2": str(soil_transfer - reconstructed_soil_transfer),
                "joint_enthalpy_j_m2": str(joint_delta - (external_heat - soil_transfer)),
                "system_enthalpy_j_m2": str(system_delta - external_heat),
            },
            "observed": {
                "physical_seconds": str(free_seconds + covered_seconds),
                "snow_free_seconds": str(free_seconds),
                "snow_supported_seconds": str(covered_seconds),
                "cover_seconds_m2_s_per_m2_tile": summary["accepted_cover_seconds"],
                "phase_events": int(summary["phase_events"]),
                "attempted_source_calls": int(summary["attempted_source_calls"]),
                "attempted_snow_flux_evals": int(summary["attempted_snow_flux_evals"]),
            },
        }

    all_checks = [
        value
        for regime in results["regimes"].values()
        for value in regime["checks"].values()
    ]
    results["all_checks_pass"] = all(all_checks)
    print(json.dumps(results, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
