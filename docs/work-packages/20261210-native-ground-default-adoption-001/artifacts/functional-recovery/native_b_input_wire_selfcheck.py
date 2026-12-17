"""Complete-input admission mutations; no owner or numerical execution."""
from copy import deepcopy
from pathlib import Path
import native_b_oracle as audit


def main():
    here = Path(__file__).resolve().parent
    old = audit.load_json(here / "native-b-cold-control-v2-witness.json")
    try:
        audit.extract_v2_control(old)
    except ValueError as error:
        assert str(error) == "native/hydraulic projection", error
        print("REJECTED immutable pre-correction aggregate draft", error)
    else:
        raise AssertionError("accepted immutable pre-correction aggregate draft")
    source = audit.load_json(here / "native-b-cold-control-v2-hydraulic-r3.json")
    _, _, controls = audit.extract_v2_control(source)
    assert len(controls) == 48
    print("PASS complete witness-bearing input preflight")
    tests = [
        ("cold unknown", lambda x: x["days"][0]["cold_snow"].update(unknown=0)),
        ("clock unknown", lambda x: x["days"][0]["cold_snow"]["clocks"][0].update(unknown=0)),
        ("endpoint unknown", lambda x: x["days"][0]["cold_snow"]["clocks"][9]["right_endpoint_dry_snow"].update(unknown=0)),
        ("cover provenance unknown", lambda x: x["cold_support"]["cover"]["provenance"].update(unknown=0)),
        ("trace number", lambda x: x["days"][0]["requests"][0].update(trace=0)),
        ("terminal number", lambda x: x["days"][0]["requests"][0]["forcing"].update(terminal_packet=0)),
        ("plant nonzero", lambda x: x["days"][0]["plant_free_day"]["state"].update(lai_1=1)),
        ("plant wrong support", lambda x: x["days"][0]["plant_free_day"].update(support_end_epoch_s=86401)),
        ("WB14 boolean conductivity", lambda x: x["days"][0]["wb14"].update(effective_conductivity_m_s=True)),
        ("root nonzero", lambda x: x["days"][0]["root_demand"].update(root_depth_m=1)),
        ("caloric provenance units", lambda x: x["days"][0]["cold_snow"]["clocks"][9]["right_endpoint_dry_snow"]["provenance"].update(units="kPa")),
        ("endpoint negative mass", lambda x: x["days"][0]["cold_snow"]["clocks"][9]["right_endpoint_dry_snow"].update(mass_kg_m2=-1)),
        ("witness boolean count", lambda x: x["days"][0]["cold_snow"]["clocks"][9]["right_endpoint_dry_snow"]["solver_witness"].update(evaluations=True)),
        ("endpoint crossed date", lambda x: x["days"][0]["cold_snow"]["clocks"][9]["right_endpoint_dry_snow"].update(utc_date="2024-05-02")),
        ("endpoint reused identity", lambda x: x["days"][0]["cold_snow"]["clocks"][11]["right_endpoint_dry_snow"].update(receipt_id=x["days"][0]["cold_snow"]["clocks"][9]["right_endpoint_dry_snow"]["receipt_id"])),
        # NP18 native-parameter and seed domains (scalar, vector, nullable
        # saturation seed) all reject before a day/output is selected.
        ("parameter bool", lambda x: x["initial"]["native_parameters"].update(litter_depth_m=True)),
        ("litter depth negative", lambda x: x["initial"]["native_parameters"].update(litter_depth_m=-1.)),
        ("litter density zero", lambda x: x["initial"]["native_parameters"].update(litter_dry_density_kg_m3=0.)),
        ("litter heat zero", lambda x: x["initial"]["native_parameters"].update(litter_specific_heat_j_kg_k=0.)),
        ("soil depth negative", lambda x: x["initial"]["native_parameters"]["soil_depth_m"].__setitem__(0, -1.)),
        ("soil porosity one", lambda x: x["initial"]["native_parameters"]["soil_porosity"].__setitem__(0, 1.)),
        ("soil capacity zero", lambda x: x["initial"]["native_parameters"]["soil_solid_heat_capacity_j_m3_k"].__setitem__(0, 0.)),
        ("soil suction zero", lambda x: x["initial"]["native_parameters"]["soil_suction_m"].__setitem__(0, 0.)),
        ("soil b zero", lambda x: x["initial"]["native_parameters"]["soil_b"].__setitem__(0, 0.)),
        ("soil solid k zero", lambda x: x["initial"]["native_parameters"]["soil_solid_k_w_m_k"].__setitem__(0, 0.)),
        ("soil dry k zero", lambda x: x["initial"]["native_parameters"]["soil_dry_k_w_m_k"].__setitem__(0, 0.)),
        ("litter water negative", lambda x: x["initial"]["mass_temperature_seed"].update(litter_total_water_kg_m2=-1.)),
        ("soil water negative", lambda x: x["initial"]["mass_temperature_seed"]["soil_total_water_kg_m2"].__setitem__(0, -1.)),
        ("freezing fraction off saturation", lambda x: x["initial"]["mass_temperature_seed"].update(litter_liquid_fraction_at_freezing=0.5)),
        # Percolation is a closed hourly DirectPercolationInputs projection.
        ("percolation cadence daily", lambda x: x["hydraulics"]["percolation"].update(water_balance_cadence="daily")),
        ("percolation initial water negative", lambda x: x["hydraulics"]["percolation"].update(soil_water_initial_m=-1.)),
        ("percolation reconcile numeric", lambda x: x["hydraulics"]["percolation"].update(reconcile_legacy_soil_water_from_layers=0)),
        ("percolation lineage numeric", lambda x: x["hydraulics"]["percolation"].update(same_pass_infiltration_lineage=0)),
        ("percolation restrictive enabled numeric", lambda x: x["hydraulics"]["percolation"].update(restrictive_layer_enabled=0)),
        ("percolation infiltration negative", lambda x: x["hydraulics"]["percolation"].update(same_pass_infiltration_m=-1.)),
        ("percolation tillage negative", lambda x: x["hydraulics"]["percolation"].update(tillage_depth_m=-1.)),
        ("percolation substeps", lambda x: x["hydraulics"]["percolation"].update(lane_substeps=23)),
        ("percolation fractional substeps", lambda x: x["hydraulics"]["percolation"].update(lane_substeps=24.0)),
        ("percolation restrictive conductivity negative", lambda x: x["hydraulics"]["percolation"].update(restrictive_layer_conductivity_m_s=-1.)),
        ("percolation enabled restrictive zero thickness", lambda x: x["hydraulics"]["percolation"].update(restrictive_layer_enabled=True, restrictive_layer_thickness_m=0.)),
        # DirectSubsurfaceComputeInputs domains/types and all fixed admission.
        ("subsurface avg slope negative", lambda x: x["hydraulics"]["subsurface"].update(avg_slope_1=-1.)),
        ("subsurface slope length zero", lambda x: x["hydraulics"]["subsurface"].update(slope_length_m=0.)),
        ("subsurface anisotropy zero", lambda x: x["hydraulics"]["subsurface"].update(lateral_anisotropy_ratio_1=0.)),
        ("subsurface solwpv negative", lambda x: x["hydraulics"]["subsurface"].update(solwpv_mode=-1)),
        ("subsurface solwpv fractional", lambda x: x["hydraulics"]["subsurface"].update(solwpv_mode=0.0)),
        ("subsurface carry numeric", lambda x: x["hydraulics"]["subsurface"].update(mofe_hourly_carry_arrays_enabled=0)),
        ("subsurface substeps", lambda x: x["hydraulics"]["subsurface"].update(lane_substeps=23)),
        ("subsurface fractional substeps", lambda x: x["hydraulics"]["subsurface"].update(lane_substeps=24.0)),
        ("subsurface drain enabled numeric", lambda x: x["hydraulics"]["subsurface"].update(drain_enabled=0)),
        ("subsurface capacity negative", lambda x: x["hydraulics"]["subsurface"].update(drainage_capacity_m=-1.)),
        ("subsurface spacing zero", lambda x: x["hydraulics"]["subsurface"].update(drain_spacing_m=0.)),
        ("subsurface drain geometry zero", lambda x: x["hydraulics"]["subsurface"].update(drain_diameter_m=0.)),
        # Hydraulic numeric grammar, field domains, and exact native joins.
        ("layer bool", lambda x: x["hydraulics"]["layers"][0].update(conductivity_m_s=True)),
        ("layer depth threshold", lambda x: x["hydraulics"]["layers"][0].update(depth_m=1e-12)),
        ("layer residual one", lambda x: x["hydraulics"]["layers"][0].update(residual_theta_1=1.)),
        ("layer field capacity negative", lambda x: x["hydraulics"]["layers"][0].update(field_capacity_m=-1.)),
        ("layer upper limit threshold", lambda x: x["hydraulics"]["layers"][0].update(upper_limit_m=1e-12)),
        ("layer conductivity threshold", lambda x: x["hydraulics"]["layers"][0].update(conductivity_m_s=1e-12)),
        ("layer field capacity theta threshold", lambda x: x["hydraulics"]["layers"][0].update(field_capacity_theta_1=1e-12)),
        ("layer coca threshold", lambda x: x["hydraulics"]["layers"][0].update(coca_1=1e-12)),
        ("layer lateral conductivity threshold", lambda x: x["hydraulics"]["layers"][0].update(lateral_conductivity_m_s=1e-12)),
        ("layer theta negative", lambda x: x["hydraulics"]["layers"][0].update(theta_m=-1.)),
        ("layer frozen depth nonzero", lambda x: x["hydraulics"]["layers"][0].update(frozen_depth_m=1.)),
        ("native versus hydraulic depth", lambda x: x["initial"]["native_parameters"]["soil_depth_m"].__setitem__(0, x["initial"]["native_parameters"]["soil_depth_m"][0] + .1)),
        ("native versus hydraulic porosity", lambda x: x["initial"]["native_parameters"]["soil_porosity"].__setitem__(0, x["initial"]["native_parameters"]["soil_porosity"][0] - .01)),
        ("hydraulic field capacity projection", lambda x: x["hydraulics"]["layers"][0].update(field_capacity_m=x["hydraulics"]["layers"][0]["field_capacity_m"] + .1)),
        ("hydraulic upper-limit projection", lambda x: x["hydraulics"]["layers"][0].update(upper_limit_m=x["hydraulics"]["layers"][0]["upper_limit_m"] + .1)),
        ("seed theta projection", lambda x: x["hydraulics"]["layers"][0].update(theta_m=x["hydraulics"]["layers"][0]["theta_m"] + .1)),
        ("subsurface total-depth projection", lambda x: x["hydraulics"]["subsurface"].update(soil_depth_m=x["hydraulics"]["subsurface"]["soil_depth_m"] + .1)),
        ("percolation total-water projection", lambda x: x["hydraulics"]["percolation"].update(soil_water_initial_m=x["hydraulics"]["percolation"]["soil_water_initial_m"] + .1)),
        ("site timezone", lambda x: x["cold_support"]["site"].update(timezone="PST")),
        ("caloric enum", lambda x: x["days"][0]["cold_snow"]["clocks"][9]["right_endpoint_dry_snow"]["provenance"].update(humidity_convention="garbage")),
    ]
    missed = []
    for name, mutate in tests:
        wire = deepcopy(source)
        mutate(wire)
        try:
            audit.extract_v2_control(wire)
        except ValueError as error:
            print("REJECTED", name, str(error))
        else:
            missed.append(name)
            print("FAIL accepted", name)
    assert not missed, missed


if __name__ == "__main__":
    main()
