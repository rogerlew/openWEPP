#!/usr/bin/env python3
"""Independent static operands for the bounded V3 source-selection review.

This is deliberately outside production: it reads the selected source records
and recomputes arithmetic without using generated runtime output.
"""
from __future__ import annotations

import hashlib
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[5]
PKG = ROOT / "docs/work-packages/20261218-native-vegetated-hillslope-001"
INPUT = PKG / "artifacts/input-selection.json"
BOUNDARY = PKG / "artifacts/prospective-boundary-values.json"
OUT = PKG / "artifacts/validation/qa-source-reference.json"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def close(actual: float, expected: float, tolerance: float = 2e-12) -> bool:
    return abs(actual - expected) <= tolerance


def selected_crop_operands(text: str, crop_name: str) -> dict[str, float]:
    """Parse the three numeric cropland rows by pinned infile.for field order."""
    lines = [line.strip() for line in text.splitlines()]
    start = lines.index(crop_name)
    unit = lines.index("WeppWillSet", start)
    rows = []
    for line in lines[unit + 1 :]:
        try:
            row = [float(token) for token in line.split()]
        except ValueError:
            continue
        rows.append(row)
        if len(rows) == 3:
            break
    # infile.for: bb,bbb,beinp,btemp,...; dlai,dropfc,extnct,...;
    # oratea,orater,otemp,pltol,... .  Keep source field names/indices visible.
    return {
        "btemp_c": rows[0][3],
        "extnct": rows[1][2],
        "oratea_per_day": rows[2][0],
        "orater_per_day": rows[2][1],
        "otemp_c": rows[2][2],
        "pltol": rows[2][3],
    }


def horizontal_radpot_ly(latitude_degrees: float, julian_day: float) -> float:
    """Source-equivalent horizontal sunmap branch, not a supplied PMET value."""
    radlat = math.radians(latitude_degrees)
    declination = 0.00698 - 0.4067 * math.cos((julian_day + 10.0) * 0.0172)
    earth_distance = 1.0 - 0.0167 * math.cos((julian_day - 3.0) * 0.0172)
    radiation_factor = (60.0 * 1.94) / (earth_distance * earth_distance)
    sunset_angle = math.acos(max(-1.0, min(1.0, -math.tan(radlat) * math.tan(declination))))
    return radiation_factor * (
        math.sin(declination) * math.sin(radlat) * (2.0 * sunset_angle) * 12.0 / math.pi
        + math.cos(declination) * math.cos(radlat) * (2.0 * math.sin(sunset_angle)) * 12.0 / math.pi
    )


def saturation_vapor_pressure_kpa(temperature_c: float) -> float:
    return 0.6108 * math.exp(17.27 * temperature_c / (temperature_c + 237.3))


def main() -> None:
    selected = json.loads(INPUT.read_text())
    boundary = json.loads(BOUNDARY.read_text())
    cli = ROOT / selected["source_directory"] / "p4.cli"
    pmet = ROOT / selected["pmet_coefficient_source"]["path"]
    management = ROOT / "tests/fixtures/infile/management/canonical_rotation_nonzero_98_4.man"
    cli_text = cli.read_text()
    pmet_text = pmet.read_text()
    management_text = management.read_text()
    hashes = {
        "p4.cli": {"actual": sha256(cli), "recorded": selected["source_hashes"]["p4.cli"]},
        "pmetpara.txt": {"actual": sha256(pmet), "recorded": selected["pmet_coefficient_source"]["sha256"]},
        "management": {"actual": sha256(management), "recorded": "45b9d4e249c8371344c396ec05a9ca24ede4d59d0631e3b1c56907d2a011fd1d"},
    }
    for item in hashes.values():
        item["match"] = item["actual"] == item["recorded"]

    days = selected["days"]
    raw_weather_present = [day["raw_line"] in cli_text for day in days]
    wheat_line = "WHEAT,1.05,0.45,2,cover"
    crop_name = "Whe_27068"
    crop = selected_crop_operands(management_text, crop_name)
    btemp, otemp, extinction = crop["btemp_c"], crop["otemp_c"], crop["extnct"]
    lai0 = 0.4719652443710125
    radiation = [float(day["radiation_langleys_per_day"]) for day in days]
    temperature_stress = []
    par = []
    for day, rad in zip(days, radiation):
        tave = (day["tmax_c"] + day["tmin_c"]) / 2.0
        ratio = min(max(tave - btemp, 0.0) / (otemp - btemp), 1.0)
        temperature_stress.append(math.sin(math.pi / 2.0 * ratio))
        par.append(0.02092 * rad * (1.0 - math.exp(-extinction * (lai0 + 0.05))))

    f = selected["external_canopy_scenario"]["opaque_mosaic_fraction"]
    elevation = selected["elevation_m"]
    pressure = 101300.0 * (1.0 - 0.0065 * elevation / 293.0) ** 5.26
    # Matches the native-ground Stefan-Boltzmann constant exactly.
    sigma = 5.670_374_419_184_429_4e-8
    boundary_rows = []
    for day, supplied in zip(days, boundary["rows"]):
        b = supplied["prescribed_boundary"]
        vapor_pressure_kpa = saturation_vapor_pressure_kpa(day["dewpoint_c"])
        e_pa = vapor_pressure_kpa * 1000.0
        q = 0.622 * e_pa / (pressure - (1.0 - 0.622) * e_pa)
        sw_half = ((1.0 - f) * day["radiation_langleys_per_day"] * 0.04184 * 1e6 / 86400.0) / 2.0
        tair = (day["tmax_c"] + day["tmin_c"]) / 2.0 + 273.15
        radpot_ly = horizontal_radpot_ly(selected["latitude_degrees"], float(day["day_of_year"]))
        ra = day["radiation_langleys_per_day"] / 23.9
        rso = radpot_ly / 23.9
        rbo = (0.34 - 0.14 * math.sqrt(vapor_pressure_kpa)) * 4.9e-9 * (((day["tmax_c"] + 273.2) ** 4 + (day["tmin_c"] + 273.2) ** 4) / 2.0) * (1.35 * (ra / rso) - 0.35)
        lw_sky = sigma * (((day["tmax_c"] + 273.15) ** 4 + (day["tmin_c"] + 273.15) ** 4) / 2.0) - rbo * 1e6 / 86400.0
        lw = (1.0 - f) * lw_sky + f * sigma * tair ** 4
        checks = {
            "pressure": close(pressure, b["pressure_pa"]),
            "specific_humidity": close(q, b["specific_humidity_kg_kg"]),
            "vapor_pressure": close(vapor_pressure_kpa, supplied["source_vapor_pressure_kpa"]),
            "sunmap_radpot": close(radpot_ly, supplied["source_sunmap_radpot_ly"]),
            "pmet_rbo": close(rbo, supplied["source_rbo_mj_m2_day"]),
            "sw_vis_diffuse": close(sw_half, b["sw_vis_diffuse_w_m2"]),
            "sw_nir_diffuse": close(sw_half, b["sw_nir_diffuse_w_m2"]),
            "lw_down": close(lw, b["lw_down_w_m2"]),
            "air_temperature": close(tair, b["air_temperature_k"]),
        }
        boundary_rows.append({"date": day["utc_date"], "recomputed": {"pressure_pa": pressure, "vapor_pressure_kpa": vapor_pressure_kpa, "sunmap_radpot_ly": radpot_ly, "pmet_rbo_mj_m2_day": rbo, "specific_humidity_kg_kg": q, "sw_half_w_m2": sw_half, "lw_down_w_m2": lw}, "checks": checks, "all_match": all(checks.values())})

    def wcf(theta: float) -> dict[str, float]:
        dz, residual, porosity = 0.05, 0.05, 0.45
        st = (theta - residual) * dz
        per_cell_total = st + residual * dz
        support = 4 * dz
        sumwat = 4 * per_cell_total / support
        avpor = 4 * porosity * dz / support
        optwat = 0.60 * avpor
        return {"theta": theta, "st_per_cell_m": st, "total_per_cell_m": per_cell_total, "support_m": support, "sumwat": sumwat, "avpor": avpor, "optwat": optwat, "wcf": min(sumwat / optwat, optwat / sumwat)}

    x = 2.0 ** -55
    rounded_one = math.exp(-x)
    output = {
        "evidence_class": "Static: independent source-file and arithmetic reference; not runtime, trajectory, or acceptance evidence.",
        "scope": "Selected two-day prospective V3 inputs only; no production output is consumed.",
        "supersedes": {"path": "qa-source-reference.rejected-extraction.json", "reason": "That record hard-coded bb/beinp as btemp/otemp. This record parses named infile.for cropland-row indices."},
        "source_hashes": hashes,
        "source_association": {
            "weather_raw_lines_present": raw_weather_present,
            "management_contains_wheat": crop_name in management_text,
            "pmet_wheat_sidecar_row_present": wheat_line in pmet_text,
            "pmet_sidecar_mode": selected["pmet_coefficient_source"]["iflget2"],
            "cold_start": "Prospective modeled first supplied day only; no January-to-May biological history was inferred.",
        },
        "growth": {
            "source_crop": crop_name,
            "source_indices": {"btemp": "cropland row1[3]", "extnct": "cropland row2[2]", "otemp": "cropland row3[2]", "pltol": "cropland row3[3]"},
            **crop, "initial_lai": lai0,
            "legacy_equation_operand": "raw Langleys: 0.02092 * Ly * (1-exp(-extinction*(LAI+0.05)))",
            "v3_bridge": "true MJ / 0.04184 exactly once before the legacy raw-Ly equation",
            "source_radiation_ly": radiation,
            "source_radiation_mj_m2": [r * 0.04184 for r in radiation],
            "par_mj_m2": par,
            "temperature_stress": temperature_stress,
            "expected_day1_par": 2.419638565701227,
            "day1_par_match": close(par[0], 2.419638565701227, 1e-14),
            "documented_day2_temperature_stress": selected["prospective_water_contrast"]["prediction"]["day2_temperature_stress_approx"],
            "day2_temperature_stress_match": close(temperature_stress[1], selected["prospective_water_contrast"]["prediction"]["day2_temperature_stress_approx"], 1e-7),
        },
        "external_boundary": boundary_rows,
        "wcf_four_cell_support": {"limited": wcf(0.06), "sufficient": wcf(0.25), "thermal_inventory_scope": "Mineral solid inventory only; dead-root and buried pools excluded without asserting zero biological heat."},
        "finite_precision_vectors": {"x": x, "exp_neg_x": rounded_one, "loss_minus_expm1_neg_x": -math.expm1(-x), "positive_loss_with_rounded_exp": rounded_one == 1.0 and -math.expm1(-x) > 0.0, "numerical_total_floor_kg_m2": 1e-5},
        "blockers": [],
        "runtime_hold": "No actual vegetated execution, restart/fault/retry, receipt reconstruction, or validation gate was run by this artifact.",
    }
    if not output["growth"]["day2_temperature_stress_match"]:
        output["blockers"].append("The recorded prospective day2 temperature stress does not match pinned source-row extraction.")
    if not all(raw_weather_present) or not all(x["match"] for x in hashes.values()):
        output["blockers"].append("One or more pinned source hashes or selected raw weather rows did not verify.")
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(output, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
