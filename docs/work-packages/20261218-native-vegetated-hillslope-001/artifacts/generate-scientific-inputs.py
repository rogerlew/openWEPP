#!/usr/bin/env python3
"""Generate frozen prospective inputs; never consume runtime outcomes."""
import copy
import hashlib
import json
from pathlib import Path

PKG = Path(__file__).resolve().parents[1]
ROOT = PKG.parents[2]


def checked(path, digest):
    raw = path.read_bytes()
    assert hashlib.sha256(raw).hexdigest() == digest, path
    return raw


def provenance(uri, assumptions):
    return dict(producer_id="native-vegetated-prospective-1990", source_uri=uri,
                method="declared_assumption", assumptions=assumptions)


def main():
    selected = json.loads((PKG / "artifacts/input-selection.json").read_text())
    bounds = json.loads((PKG / "artifacts/prospective-boundary-values.json").read_text())["rows"]
    template = json.loads(checked(PKG / "runs/v3-material-exact/input.json",
        "6bd03cef8ab691ebdd9b63ad510f8c06e482ae99d12a6fa04c8284fc7466e581"))
    man = selected["management_source"]
    management = checked(ROOT / man["path"], man["sha256"]).decode("utf-8")
    pmet = selected["pmet_coefficient_source"]
    sidecar = checked(ROOT / pmet["path"], pmet["sha256"]).decode("utf-8")
    checked(ROOT / selected["source_directory"] / "p4.cli", selected["source_hashes"]["p4.cli"])
    scenario = selected["initial_thermal_and_soil_scenario"]
    checked(ROOT / scenario["parameter_basis_path"], scenario["parameter_basis_sha256"])
    result = {"evidence_class": "Generated prospective inputs; no runtime acceptance claim", "files": {}}
    generated = []
    for arm, theta in scenario["initial_soil_liquid_theta_by_arm"].items():
        run = copy.deepcopy(template)
        run["run_binding"]["epoch_utc"] = scenario["epoch_utc"]
        run["initial"]["binding"] = copy.deepcopy(run["run_binding"])
        run["vegetated"].update(management_utf8=management, management_sha256=man["sha256"],
            management_ofe_index=man["management_ofe_index"], provenance=provenance(man["path"], [man["scope"]]))
        initial = run["initial"]
        params = initial["native_parameters"]
        params.update({k: copy.deepcopy(scenario[k]) for k in params if k in scenario})
        params["soil_depth_m"] = copy.deepcopy(scenario["soil_depths_m"])
        assert params["litter_depth_m"] == 0.0013773630116217226
        seed = initial["mass_temperature_seed"]
        seed.update(litter_total_water_kg_m2=scenario["initial_litter_total_water_kg_m2"],
            litter_temperature_k=scenario["initial_temperature_k"],
            soil_total_water_kg_m2=[theta * dz * 1000.0 for dz in scenario["soil_depths_m"]],
            soil_temperature_k=[scenario["initial_temperature_k"]] * 4)
        initial["provenance"] = provenance(scenario["parameter_basis_path"], [scenario["claim"],
            scenario["initial_temperature_basis"], scenario["thermal_inventory_basis"],
            f"Prospective {arm} liquid theta {theta}"])
        hydraulic = run["hydraulics"]
        old_layer = copy.deepcopy(hydraulic["layers"][0])
        hydraulic["layers"] = []
        for dz, mass in zip(scenario["soil_depths_m"], seed["soil_total_water_kg_m2"]):
            layer = copy.deepcopy(old_layer)
            layer.update(depth_m=dz, porosity_1=0.45, residual_theta_1=0.05,
                field_capacity_theta_1=0.25, field_capacity_m=(0.25 - 0.05) * dz,
                upper_limit_m=0.45 * dz - 0.05 * dz,
                theta_m=mass / 1000.0 - 0.05 * dz, frozen_depth_m=0.0, frozen_water_m=0.0)
            hydraulic["layers"].append(layer)
        hydraulic["percolation"]["soil_water_initial_m"] = sum(x["theta_m"] for x in hydraulic["layers"])
        hydraulic["provenance"] = copy.deepcopy(initial["provenance"])
        for i, (day, weather, row) in enumerate(zip(run["days"], selected["days"], bounds)):
            assert day["identity"]["utc_date"] == weather["utc_date"] == row["utc_date"]
            day["identity"]["day_ordinal"] = i
            prov = provenance(selected["source_directory"] + "/p4.cli", [selected["evidence_class"],
                selected["external_canopy_scenario"]["claim"],
                "Constant daily-mean external boundary for 24 hours, not a diurnal reconstruction",
                "Generic fixture boundary albedo/emissivity retained as modeled assumptions"])
            day["forcing_source"] = copy.deepcopy(prov)
            day["wb14"]["provenance"] = provenance(scenario["parameter_basis_path"], [
                "Controlled generic native fixture WB14 partition parameters; not measured site parameters",
                "Both selected days have exactly zero rain; receiver identities remain explicit",
            ])
            day["growth_weather"] = dict(temperature_max_c=weather["tmax_c"],
                temperature_min_c=weather["tmin_c"], radiation_mj_m2=weather["radiation_langleys_per_day"] * 0.04184,
                monthly_temperature_max_c=selected["monthly_temperature_max_c"],
                monthly_temperature_min_c=selected["monthly_temperature_min_c"])
            day["pmet_atmosphere"] = dict(sidecar_utf8=sidecar, sidecar_sha256=pmet["sha256"],
                management_crop_name=man["crop_name"], sidecar_crop_key="WHEAT",
                latitude_degrees=selected["latitude_degrees"], elevation_m=selected["elevation_m"],
                dew_point_c=weather["dewpoint_c"], wind10m_m_s=weather["wind_m_s"],
                provenance=provenance(pmet["path"], [pmet["qualification"],
                    "Explicit Whe_27068 to WHEAT association; line index is informational"]))
            b = row["prescribed_boundary"]
            day["canopy_boundary"].update(pai_1=b["pai_1"], provenance=copy.deepcopy(prov))
            for request in day["requests"]:
                request["provenance"] = copy.deepcopy(prov)
                for target, source in {
                    "boundary_temperature_k": "air_temperature_k",
                    "specific_humidity_kg_kg": "specific_humidity_kg_kg",
                    "sw_direct_vis_w_m2": "sw_vis_direct_w_m2", "sw_diffuse_vis_w_m2": "sw_vis_diffuse_w_m2",
                    "sw_direct_nir_w_m2": "sw_nir_direct_w_m2", "sw_diffuse_nir_w_m2": "sw_nir_diffuse_w_m2",
                    "lw_down_w_m2": "lw_down_w_m2",
                }.items():
                    request["forcing"][target] = b[source]
                for key in ["pai_1", "pressure_pa", "wind_m_s", "displacement_m", "momentum_roughness_m", "ground_roughness_m", "neutral"]:
                    request["boundary"][key] = b[key]
                request["boundary"]["reference_height_m"] = b["wind_reference_height_m"]
            for receipt in day["rain_receipts"]:
                receipt["provenance"] = copy.deepcopy(prov)
                receipt["provenance"]["assumptions"].append(
                    "Zero-mass liquid receipt retains fixture temperature280K as an inert caloric convention"
                )
        generated.append(run)
        directory = PKG / "inputs" / arm
        directory.mkdir(parents=True, exist_ok=True)
        (directory / "input.json").write_text(json.dumps(run, indent=2, allow_nan=False) + "\n")
        (directory / "case.run").write_text((PKG / "runs/v3-material-exact/case.run").read_text())
        for name in ["input.json", "case.run"]:
            path = directory / name
            result["files"][str(path.relative_to(PKG))] = hashlib.sha256(path.read_bytes()).hexdigest()
    assert generated[0]["days"] == generated[1]["days"]
    assert generated[0]["vegetated"] == generated[1]["vegetated"]
    (PKG / "artifacts/scientific-input-generation.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
