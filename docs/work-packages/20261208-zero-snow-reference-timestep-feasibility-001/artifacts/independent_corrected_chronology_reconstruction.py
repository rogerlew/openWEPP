"""Endpoint reconstruction of the focused corrected 90-day chronology run."""
import json
import math
from pathlib import Path

ART = Path(__file__).resolve().parent
LOG = ART / "buildlogs" / "parent-chronology-scale1-cap60.stdout"
TF, CS, CI, CW, LF = 273.15, 2100.0, 2106.0, 4218.0, 333_600.0
CD, SOIL_C = 2600.1, 180_000.0


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def fields(line):
    return {token.split("=", 1)[0]: token.split("=", 1)[1]
            for token in line.split() if "=" in token}


def number(row, key):
    result = float(row[key])
    require(math.isfinite(result), "non-finite " + key)
    return result


def state(row):
    return {key: number(row, key) for key in
            ["snow", "litter_ice", "litter_liquid", "common_t_k", "soil_t_k"]}


def total_h(row):
    t = row["common_t_k"]
    return (CS * row["snow"] * (t - TF) + CD * (t - TF)
            + CI * row["litter_ice"] * (t - TF)
            + row["litter_liquid"] * (LF + CW * (t - TF))
            + SOIL_C * (row["soil_t_k"] - TF))


def main():
    lines = LOG.read_text().splitlines()
    days = [fields(line) for line in lines if line.startswith("daily_state ")]
    events = [fields(line) for line in lines if line.startswith("event ")]
    headers = [fields(line) for line in lines if line.startswith("regime_id=")]
    require(len(days) == 90 and len(headers) == 1, "focused run support")
    header = headers[0]
    require(header["regime_id"] == "chronology" and header["chronology"] == "true",
            "chronology identity")
    require(header["multiplier"] == "1" and float(header["max_step_s"]) == 60.0,
            "focused numerical configuration")
    require(int(header["completed_days"]) == 90, "completed chronology")

    initial = dict(snow=0.25, litter_ice=0.55, litter_liquid=0.0,
                   common_t_k=TF - 2.0, soil_t_k=TF - 1.0)
    initial_h = total_h(initial)
    previous = initial
    previous_source_m = previous_source_h = previous_ext_h = 0.0
    maximum = dict(mass_kg_m2=0.0, source_mass_increment_kg_m2=0.0,
                   source_heat_increment_j_m2=0.0, prescribed_heat_increment_j_m2=0.0,
                   system_energy_j_m2=0.0, soil_ledger_j_m2=0.0,
                   phase_kg_m2=0.0, gross_liquid_kg_m2=0.0)
    retained_events = omitted_events = creations = exhaustions = 0
    truncated_days = 0
    for index, day in enumerate(days):
        require(int(day["day_index"]) == index and number(day, "completed_seconds") == 86400.0,
                "daily support")
        current = state(day)
        source_m = number(day, "source_mass")
        source_h = number(day, "source_heat_j_m2")
        ext_h = number(day, "external_heat_j_m2")
        soil_ledger = number(day, "soil_heat_j_m2")
        dm = source_m - previous_source_m
        dh = source_h - previous_source_h
        surface = 259_200.0 if index % 30 < 15 else -259_200.0
        maximum["source_mass_increment_kg_m2"] = max(
            maximum["source_mass_increment_kg_m2"], abs(dm - 0.000864))
        maximum["source_heat_increment_j_m2"] = max(
            maximum["source_heat_increment_j_m2"], abs(dh - CI * 0.000864 * -5.0))
        maximum["prescribed_heat_increment_j_m2"] = max(
            maximum["prescribed_heat_increment_j_m2"],
            abs((ext_h - previous_ext_h) - (surface + CI * 0.000864 * -5.0)))
        total_mass = current["snow"] + current["litter_ice"] + current["litter_liquid"]
        maximum["mass_kg_m2"] = max(maximum["mass_kg_m2"],
                                     abs(total_mass - 0.8 - source_m))
        maximum["system_energy_j_m2"] = max(maximum["system_energy_j_m2"],
                                             abs(total_h(current) - initial_h - ext_h))
        initial_soil = SOIL_C * (initial["soil_t_k"] - TF)
        maximum["soil_ledger_j_m2"] = max(
            maximum["soil_ledger_j_m2"],
            abs(SOIL_C * (current["soil_t_k"] - TF) - initial_soil - soil_ledger))
        phase = [number(day, key) for key in
                 ["phase_s_delta", "phase_i_delta", "phase_l_delta"]]
        reconstructed = [current["snow"] - previous["snow"] - dm,
                         current["litter_ice"] - previous["litter_ice"],
                         current["litter_liquid"] - previous["litter_liquid"]]
        maximum["phase_kg_m2"] = max(maximum["phase_kg_m2"], abs(sum(phase)),
                                      *(abs(a - b) for a, b in zip(phase, reconstructed)))
        maximum["gross_liquid_kg_m2"] = max(
            maximum["gross_liquid_kg_m2"],
            abs(current["litter_liquid"] - previous["litter_liquid"]
                - (number(day, "gross_melt_mass") - number(day, "gross_refreeze_mass"))))
        day_creations = int(day["creation_boundaries"])
        day_exhaustions = int(day["exhaustion_boundaries"])
        records = int(day["event_records"])
        omitted = int(day["omitted_events"])
        require(records + omitted == day_creations + day_exhaustions, "event total")
        require((day["events_truncated"] == "true") == (omitted > 0), "event truncation")
        creations += day_creations
        exhaustions += day_exhaustions
        retained_events += records
        omitted_events += omitted
        truncated_days += int(omitted > 0)
        previous, previous_source_m, previous_source_h, previous_ext_h = (
            current, source_m, source_h, ext_h)

    require(len(events) == retained_events, "raw retained event count")
    require(maximum["mass_kg_m2"] < 2e-9 and maximum["system_energy_j_m2"] < 1e-3,
            "physical reconstruction")
    require(maximum["phase_kg_m2"] < 2e-9 and maximum["gross_liquid_kg_m2"] < 2e-9,
            "phase reconstruction")
    result = {
        "verdict": "PASS",
        "completed_days": len(days),
        "maximum_abs_residuals": maximum,
        "terminal": {key: number(days[-1], key) for key in
                     ["snow", "litter_ice", "litter_liquid", "source_mass",
                      "source_heat_j_m2", "external_heat_j_m2", "soil_heat_j_m2"]},
        "events": {"creation_boundaries": creations, "exhaustion_boundaries": exhaustions,
                   "retained_records": retained_events, "omitted_records": omitted_events,
                   "truncated_days": truncated_days},
    }
    (ART / "independent_corrected_chronology_reconstruction.json").write_text(
        json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
