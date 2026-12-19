#!/usr/bin/env python3
"""Fail-closed independent consumer for two actual NativeDailySinkV5 records.

No trajectory is embedded here.  Supplying no --limited/--sufficient records
prints machine-readable required evidence and exits successfully; supplying
records with an incomplete retained V5 grammar is a failure, never a zero.
"""
from __future__ import annotations

import argparse
from datetime import date
import json
import math
import struct
from pathlib import Path

GOLDEN = Path(__file__).resolve().parents[1] / "native-material-golden.json"
GENESIS = Path(__file__).resolve().parent / "qa-material-genesis-reference.json"

POOL_ORDER = ["standing", "rill", "ridge", "buried", "root"]
BIO9 = ["sumgdd", "live_biomass_kg_m2", "interception_live_biomass_kg_m2", "canopy_height_m", "canopy_cover_fraction", "leaf_area_index", "root_mass_kg_m2", "root_depth_m", "harvest_index"]
V5 = ["schema", "version", "sink_id", "binding", "identity", "requests", "rain_receipts", "initial_state", "final_state", "authoritative", "diagnostics", "residuals", "parameters_before", "parameters_after", "vegetation", "material", "next_day_seed"]
REQUIRED_EVIDENCE = {
    "record_shape": {"schema": "openwepp.native-daily-sink", "version": 5, "root_fields": V5, "per_arm": "two consecutive committed V5 sinks, day ordinal 0 then 1"},
    "biology": ["VegetationV5.initial_source/prior/post Bio9", "weather, par_mj_m2, potential_biomass_increment_kg_m2, actual_biomass_delta_kg_m2", "prior_water_stress, temperature_stress, growth_regulator, final_water_stress", "next_day_seed with exact Bio9/Ws/date continuity"],
    "pmet_and_uptake": ["PmetEvidenceV5 including full sidecar association, parsed PLTOL, actual post-growth height witness", "LayerUptakeV5 for every requalified layer from hour24 actual pre-native state", "identified Plant external edge and matched donor/receiver per actual uptake", "hour24 thermal pre-state, top/internal signed thermal operands, and NativeParameters for independent pre-transport donor reconstruction", "native liquid caloric-model operands including phase offset; cp*delta-T alone is inadmissible"],
    "material": ["MaterialHistoryV5 genesis, all ordered day operations, T/P/N/floors/FACT residues", "three distinct consumed receivers, true pre/post native states, four WCF cells", "current material Q equals authoritative material_product_enthalpy_out_j_m2 bitwise"],
    "closure": ["all 24 HourlyDiagnostic ledgers, gross edges, thermal debits/credits, WB14 partitions, residuals and uncancelled scales", "inherited V1 R_M/R_W/R_I/R_H replay plus V5 R_H=R_H_V1+Q_flat exactly once", "source math/caloric implementation identity sufficient to reproduce transcendentals and Plant enthalpy"],
}

# Pinned source operands: infile.for:524-540 for Whe_27068, growth.rs:810-839,
# evapotranspiration.rs:638-707 and 1783-1829, native_ground.rs:102-105.
BTEMP, OTEMP, BEINP, EXTNCT = 3.0, 15.0, 35.00196, 0.65
LY_TO_MJ, PAR_SCALE, DDM_SCALE = 0.04184, 0.02092, 0.0001
SWU_UB, SWU_UOB = 3.065, 0.953346
TF, LF, CW = 273.15, 333600.0, 4218.0


def require(obj, fields, where):
    missing = [f"{where}.{name}" for name in fields if name not in obj]
    if missing:
        raise ValueError("missing required retained evidence: " + ", ".join(missing))


def closed(obj, fields, where):
    require(obj, fields, where)
    extras = sorted(set(obj) - set(fields))
    if extras:
        raise ValueError(f"unexpected closed-schema fields at {where}: {', '.join(extras)}")


def bits_equal(a, b):
    """Exact recursive JSON structure, comparing every number as binary64."""
    if isinstance(a, (int, float)) and not isinstance(a, bool) and isinstance(b, (int, float)) and not isinstance(b, bool):
        return struct.pack(">d", float(a)) == struct.pack(">d", float(b))
    if type(a) is not type(b):
        return False
    if isinstance(a, dict):
        return a.keys() == b.keys() and all(bits_equal(a[key], b[key]) for key in a)
    if isinstance(a, list):
        return len(a) == len(b) and all(bits_equal(x, y) for x, y in zip(a, b))
    return a == b


def finite(value, where):
    if not isinstance(value, (int, float)) or not math.isfinite(value):
        raise ValueError(f"{where} must be finite numeric")
    return float(value)


def close(actual, expected, rel=2e-12, abs_=2e-13):
    """Source libm observations: tolerance is fixed before trajectories, never fitted."""
    return abs(actual - expected) <= abs_ + rel * max(abs(actual), abs(expected))


def ng50_pool(before, environment, rate):
    """Displayed NG50 primitive order, used by both replay and self-check."""
    bt, bp, bn = before
    x = environment * rate
    f, g = math.exp(-x), -math.expm1(-x)
    td, pd, nd = bt * f, bp * f, bn * f
    tfloor = max(td, 1e-5)
    floor = tfloor - td
    loss = bp * g
    if bp > 0.0 and x > 0.0 and loss == 0.0:
        raise ValueError("positive physical loss rounded to zero")
    return {"x": x, "f": f, "g": g, "decayed": (td, pd, nd), "floored": (tfloor, pd, nd + floor), "floor": floor, "loss": loss, "decay": (pd - bp) + loss}


def sunmap_horizontal_radpot_ly(latitude_degrees, day_of_year):
    latitude = math.radians(latitude_degrees)
    d = 0.00698 - 0.4067 * math.cos((day_of_year + 10.0) * 0.0172)
    e = 1.0 - 0.0167 * math.cos((day_of_year - 3.0) * 0.0172)
    r1 = 60.0 * 1.94 / (e * e)
    t = math.acos(max(-1.0, min(1.0, -math.tan(latitude) * math.tan(d))))
    return r1 * ((math.sin(d) * math.sin(latitude) * (2.0 * t) * 12.0 / math.pi) + (math.cos(d) * math.cos(latitude) * (2.0 * math.sin(t)) * 12.0 / math.pi))


def saturation_vapor_pressure_kpa(temp_c):
    return 0.6108 * math.exp(17.27 * temp_c / (temp_c + 237.3))


def atmospheric_pmet(weather, source, day_of_year, post):
    """Pure source PMET prefix; uses actual V5 post-growth height/LAI/root."""
    tmax, tmin = weather["temperature_max_c"], weather["temperature_min_c"]
    tave = (tmax + tmin) / 2.0
    radiation_ly = weather["radiation_mj_m2"] / LY_TO_MJ
    ed = saturation_vapor_pressure_kpa(source["dew_point_c"])
    emaxt, emint = saturation_vapor_pressure_kpa(tmax), saturation_vapor_pressure_kpa(tmin)
    ee = (emaxt + emint) / 2.0
    radpot = sunmap_horizontal_radpot_ly(source["latitude_degrees"], day_of_year)
    ra, rso = radiation_ly / 23.9, radpot / 23.9
    rbo = (0.34 - 0.14 * math.sqrt(ed)) * 4.9e-9 * (((tmax + 273.2) ** 4 + (tmin + 273.2) ** 4) / 2.0) * (1.35 * (ra / rso) - 0.35)
    rn = 0.77 * ra - rbo
    wind = source["wind10m_m_s"] * 4.87 / math.log(67.8 * 10.0 - 5.42)
    dlt = 4098.0 * saturation_vapor_pressure_kpa(tave) / (tave + 237.3) ** 2
    pressure = 101.3 * (1.0 - .0065 * source["elevation_m"] / 293.0) ** 5.26
    gma = .000665 * pressure
    eto = (.408 * dlt * rn + gma * (900.0 / (tave + 273.0)) * (ee - ed) * wind) / (dlt + gma * (1.0 + .34 * wind))
    rh = ed / emaxt * 100.0
    hf = (post["canopy_height_m"] / 3.0) ** .3
    kcb = source["source_kcb"] + (.04 * (wind - 2.0) - .004 * (rh - 45.0)) * hf if post["leaf_area_index"] > 0.0 and post["root_depth_m"] > 0.0 else 0.0
    return {"radiation_ly": radiation_ly, "radpot_ly": radpot, "pressure_kpa": pressure, "vapor_pressure_kpa": ed, "relative_humidity_pct": rh, "reference_wind_m_s": wind, "eto_mm_day": eto, "kcb_adjusted": kcb}


def expected_growth(weather, prior, ws):
    tave = (weather["temperature_max_c"] + weather["temperature_min_c"]) / 2.0
    gdd = max(tave - BTEMP, 0.0)
    ts = min(max(math.sin(math.pi / 2.0 * min(gdd / (OTEMP - BTEMP), 1.0)), 0.0), 1.0)
    reg = min(ws, ts)
    raw_ly = weather["radiation_mj_m2"] / LY_TO_MJ
    par = PAR_SCALE * raw_ly * (1.0 - math.exp(-EXTNCT * (prior["leaf_area_index"] + .05)))
    return {"temperature_stress": ts, "growth_regulator": reg, "par_mj_m2": par, "potential_biomass_increment_kg_m2": DDM_SCALE * BEINP * par, "actual_biomass_delta_kg_m2": DDM_SCALE * BEINP * par * reg}


def expected_uptake(potential_demand_m, root_depth_m, plant_tolerance, uptakes):
    """Source SWU distribution from retained overlap/available-water fields."""
    upper, actual_total = 0.0, 0.0
    expected = []
    for row in uptakes:
        overlap = finite(row["root_overlap_m"], "uptake.root_overlap_m")
        lower = upper + overlap
        g = min(lower, root_depth_m)
        b = (1.0 - math.exp(-SWU_UB * g / root_depth_m)) * potential_demand_m / SWU_UOB
        potential = b - actual_total
        liquid = finite(row["pre_liquid_kg_m2"], "uptake.pre_liquid_kg_m2") / 1000.0
        rplant = min(liquid, finite(row["residual_water_m"], "uptake.residual_water_m"))
        available = max(0.0, liquid - rplant)
        upper_limit = finite(row["upper_limit_m"], "uptake.upper_limit_m")
        threshold = plant_tolerance * (upper_limit if upper_limit > 0.0 else 0.0)
        factor = min(available / threshold, 1.0) if threshold > 0.0 else 1.0
        actual = min(potential, potential * factor, available, max(0.0, potential_demand_m - actual_total))
        if actual < 1e-10:
            actual = 0.0
        actual_total += actual
        expected.append((potential, actual))
        upper = lower
    return expected


def thermal_post_soil_temperature(hourly, parameters, layer, arm):
    """Reconstruct the frozen pre-transport thermal state used by egress."""
    require(hourly, ["pre_state", "top_soil_credit_j_m2", "internal_owner_debits_j_m2", "internal_receiver_credits_j_m2"], f"{arm}.hourly[23]")
    pre = hourly["pre_state"]["soil"][layer]
    require(pre, ["total_water_kg_m2", "enthalpy_j_m2"], f"{arm}.hourly[23].pre_state.soil[{layer}]")
    require(parameters, ["soil_depth_m", "soil_porosity", "soil_solid_heat_capacity_j_m3_k"], f"{arm}.parameters_before")
    incoming = -hourly["top_soil_credit_j_m2"] if layer == 0 else -hourly["internal_receiver_credits_j_m2"][layer - 1]
    outgoing = hourly["internal_owner_debits_j_m2"][layer] if layer < len(hourly["internal_owner_debits_j_m2"]) else 0.0
    h = pre["enthalpy_j_m2"] + incoming - outgoing
    total = pre["total_water_kg_m2"]
    dry = parameters["soil_depth_m"][layer] * (1.0 - parameters["soil_porosity"][layer]) * parameters["soil_solid_heat_capacity_j_m3_k"][layer]
    temperature = TF + (h - LF * total) / (dry + CW * total)
    if temperature < TF:
        raise ValueError(f"{arm}: cold donor requires canonical soil_inverse branch, not warm closed form")
    return temperature


def validate_plant_edges(sink, uptake, arm):
    """Check source Plant edge custody and V1 liquid caloric phase offset."""
    hourly = sink["diagnostics"]["hourly"]
    rows = []
    for h in hourly:
        require(h, ["hour_ordinal", "edges"], f"{arm}.hourly")
        for edge in h["edges"]:
            if edge.get("kind") == "external_egress" and edge.get("sink") == "Plant":
                require(edge, ["donor_layer", "mass_kg_m2", "enthalpy_j_m2", "donor_debit_mass_kg_m2", "donor_debit_enthalpy_j_m2"], f"{arm}.Plant.edge")
                rows.append((h["hour_ordinal"], edge))
    if any(hour != 23 for hour, _ in rows):
        raise ValueError(f"{arm}: Plant egress must occur only at the hour24 SWU stage")
    by_layer = {row["layer_index"]: row for row in uptake}
    if {edge["donor_layer"] for _, edge in rows} != {i for i, row in by_layer.items() if row["actual_uptake_m"] > 0.0}:
        raise ValueError(f"{arm}: Plant edge layers do not match positive uptake layers")
    mass = energy = 0.0
    for hour, edge in rows:
        row = by_layer[edge["donor_layer"]]
        if not bits_equal(edge["mass_kg_m2"], row["actual_uptake_m"] * 1000.0) or not bits_equal(edge["enthalpy_j_m2"], row["plant_enthalpy_j_m2"]):
            raise ValueError(f"{arm}: Plant edge does not match retained layer uptake")
        if not bits_equal(edge["donor_debit_mass_kg_m2"], edge["mass_kg_m2"]) or not bits_equal(edge["donor_debit_enthalpy_j_m2"], edge["enthalpy_j_m2"]):
            raise ValueError(f"{arm}: Plant edge debit custody differs")
        m, h = finite(edge["mass_kg_m2"], "Plant.mass"), finite(edge["enthalpy_j_m2"], "Plant.enthalpy")
        donor_temperature = thermal_post_soil_temperature(hourly[hour], sink["parameters_before"], edge["donor_layer"], arm)
        expected_h = m * (LF + CW * (donor_temperature - TF))
        if not bits_equal(h, expected_h):
            raise ValueError(f"{arm}: Plant edge enthalpy does not replay from thermal poststate with V1 phase-offset calorics")
        mass += m
        energy += h
    a = sink["authoritative"]
    if not (bits_equal(a["plant_export_mass_debit_kg_m2"], mass) and bits_equal(a["plant_export_mass_credit_kg_m2"], mass) and bits_equal(a["plant_export_energy_debit_j_m2"], energy) and bits_equal(a["plant_export_energy_credit_j_m2"], energy)):
        raise ValueError(f"{arm}: authoritative Plant export custody differs from gross Plant edges")


def column_totals(state):
    layers = [state["litter"]] + state["soil"]
    return tuple(sum(layer[key] for layer in layers) for key in ("total_water_kg_m2", "liquid_kg_m2", "ice_kg_m2", "enthalpy_j_m2"))


def validate_v1_v5_closure(sink, arm):
    """Independent inherited daily residual replay; V5 adds Q once to R_H."""
    a, d, r = sink["authoritative"], sink["diagnostics"], sink["residuals"]
    needed = ["vapor_liquid_mass_in_kg_m2", "vapor_liquid_mass_out_kg_m2", "vapor_ice_mass_in_kg_m2", "vapor_ice_mass_out_kg_m2", "rain_mass_in_kg_m2", "floor_drain_mass_out_kg_m2", "external_ingress_mass_kg_m2", "external_egress_mass_kg_m2", "internal_debit_mass_kg_m2", "internal_credit_mass_kg_m2", "liquid_energy_in_j_m2", "liquid_energy_out_j_m2", "ice_energy_in_j_m2", "ice_energy_out_j_m2", "rain_energy_in_j_m2", "floor_drain_energy_out_j_m2", "external_ingress_energy_j_m2", "external_egress_energy_j_m2", "internal_debit_energy_j_m2", "internal_credit_energy_j_m2", "q_sw_j_m2", "q_lw_j_m2", "sensible_j_m2", "material_product_enthalpy_out_j_m2"]
    require(a, needed, f"{arm}.authoritative")
    require(d, ["hourly", "gross_melt_kg_m2", "gross_freeze_kg_m2"], f"{arm}.diagnostics")
    require(r, ["mass_kg_m2", "liquid_kg_m2", "ice_kg_m2", "energy_j_m2"], f"{arm}.residuals")
    m0, w0, i0, h0 = column_totals(sink["initial_state"])
    m1, w1, i1, h1 = column_totals(sink["final_state"])
    top_debit = sum(x["top_litter_debit_j_m2"] for x in d["hourly"])
    top_credit = sum(x["top_soil_credit_j_m2"] for x in d["hourly"])
    internal_debits = sum(sum(x["internal_owner_debits_j_m2"]) for x in d["hourly"])
    internal_credits = sum(sum(x["internal_receiver_credits_j_m2"]) for x in d["hourly"])
    rm = (m1-m0)-a["vapor_liquid_mass_in_kg_m2"]-a["rain_mass_in_kg_m2"]-a["vapor_ice_mass_in_kg_m2"]+a["vapor_liquid_mass_out_kg_m2"]+a["vapor_ice_mass_out_kg_m2"]+a["floor_drain_mass_out_kg_m2"]-a["external_ingress_mass_kg_m2"]+a["external_egress_mass_kg_m2"]+a["internal_debit_mass_kg_m2"]-a["internal_credit_mass_kg_m2"]
    rw = (w1-w0)-a["vapor_liquid_mass_in_kg_m2"]-a["rain_mass_in_kg_m2"]+a["vapor_liquid_mass_out_kg_m2"]+a["floor_drain_mass_out_kg_m2"]-a["external_ingress_mass_kg_m2"]+a["external_egress_mass_kg_m2"]+a["internal_debit_mass_kg_m2"]-a["internal_credit_mass_kg_m2"]-d["gross_melt_kg_m2"]+d["gross_freeze_kg_m2"]
    ri = (i1-i0)-a["vapor_ice_mass_in_kg_m2"]+a["vapor_ice_mass_out_kg_m2"]+d["gross_melt_kg_m2"]-d["gross_freeze_kg_m2"]
    rh_v1 = (h1-h0)-a["q_sw_j_m2"]-a["q_lw_j_m2"]+a["sensible_j_m2"]-a["liquid_energy_in_j_m2"]-a["rain_energy_in_j_m2"]+a["liquid_energy_out_j_m2"]-a["ice_energy_in_j_m2"]+a["ice_energy_out_j_m2"]+a["floor_drain_energy_out_j_m2"]+top_debit+top_credit+internal_debits+internal_credits-a["external_ingress_energy_j_m2"]+a["external_egress_energy_j_m2"]+a["internal_debit_energy_j_m2"]-a["internal_credit_energy_j_m2"]
    rh = rh_v1 + a["material_product_enthalpy_out_j_m2"]
    for actual, expected, label in ((r["mass_kg_m2"], rm, "R_M"), (r["liquid_kg_m2"], rw, "R_W"), (r["ice_kg_m2"], ri, "R_I"), (r["energy_j_m2"], rh, "R_H_V5")):
        if not bits_equal(actual, expected):
            raise ValueError(f"{arm}: {label} does not replay from gross retained operands")
    mass_scale = abs(m0)+abs(m1)+sum(abs(a[k]) for k in ("vapor_liquid_mass_in_kg_m2", "vapor_liquid_mass_out_kg_m2", "vapor_ice_mass_in_kg_m2", "vapor_ice_mass_out_kg_m2", "rain_mass_in_kg_m2", "floor_drain_mass_out_kg_m2", "external_ingress_mass_kg_m2", "external_egress_mass_kg_m2", "internal_debit_mass_kg_m2", "internal_credit_mass_kg_m2"))
    liquid_scale = abs(w0)+abs(w1)+mass_scale+abs(d["gross_melt_kg_m2"])+abs(d["gross_freeze_kg_m2"])
    ice_scale = abs(i0)+abs(i1)+abs(a["vapor_ice_mass_in_kg_m2"])+abs(a["vapor_ice_mass_out_kg_m2"])+abs(d["gross_melt_kg_m2"])+abs(d["gross_freeze_kg_m2"])
    energy_scale = abs(h0)+abs(h1)+sum(abs(a[k]) for k in ("liquid_energy_in_j_m2", "liquid_energy_out_j_m2", "ice_energy_in_j_m2", "ice_energy_out_j_m2", "rain_energy_in_j_m2", "floor_drain_energy_out_j_m2", "external_ingress_energy_j_m2", "external_egress_energy_j_m2", "internal_debit_energy_j_m2", "internal_credit_energy_j_m2", "q_sw_j_m2", "q_lw_j_m2", "sensible_j_m2", "material_product_enthalpy_out_j_m2"))+abs(top_debit)+abs(top_credit)+abs(internal_debits)+abs(internal_credits)
    for residual, scale, tolerance, label in ((rm,mass_scale,1e-9,"R_M"),(rw,liquid_scale,1e-9,"R_W"),(ri,ice_scale,1e-9,"R_I"),(rh,energy_scale,1e-6,"R_H")):
        if abs(residual) > tolerance + 1e-8 * scale:
            raise ValueError(f"{arm}: independent {label} residual exceeds uncancelled physical tolerance")
    return {"mass": rm, "liquid": rw, "ice": ri, "energy": rh, "mass_scale": mass_scale, "liquid_scale": liquid_scale, "ice_scale": ice_scale, "energy_scale": energy_scale}


def aggregate_gross_closure(days):
    """Whole-run endpoint closure from first/last states and summed gross operands."""
    sinks = [d["sink"] for d in days]
    a = lambda key: sum(s["authoritative"][key] for s in sinks)
    m0,w0,i0,h0 = column_totals(sinks[0]["initial_state"])
    m1,w1,i1,h1 = column_totals(sinks[-1]["final_state"])
    melt, freeze = sum(s["diagnostics"]["gross_melt_kg_m2"] for s in sinks), sum(s["diagnostics"]["gross_freeze_kg_m2"] for s in sinks)
    topd = sum(sum(x["top_litter_debit_j_m2"] for x in s["diagnostics"]["hourly"]) for s in sinks)
    topc = sum(sum(x["top_soil_credit_j_m2"] for x in s["diagnostics"]["hourly"]) for s in sinks)
    indebit = sum(sum(sum(x["internal_owner_debits_j_m2"]) for x in s["diagnostics"]["hourly"]) for s in sinks)
    incredit = sum(sum(sum(x["internal_receiver_credits_j_m2"]) for x in s["diagnostics"]["hourly"]) for s in sinks)
    rm=(m1-m0)-a("vapor_liquid_mass_in_kg_m2")-a("rain_mass_in_kg_m2")-a("vapor_ice_mass_in_kg_m2")+a("vapor_liquid_mass_out_kg_m2")+a("vapor_ice_mass_out_kg_m2")+a("floor_drain_mass_out_kg_m2")-a("external_ingress_mass_kg_m2")+a("external_egress_mass_kg_m2")+a("internal_debit_mass_kg_m2")-a("internal_credit_mass_kg_m2")
    rw=(w1-w0)-a("vapor_liquid_mass_in_kg_m2")-a("rain_mass_in_kg_m2")+a("vapor_liquid_mass_out_kg_m2")+a("floor_drain_mass_out_kg_m2")-a("external_ingress_mass_kg_m2")+a("external_egress_mass_kg_m2")+a("internal_debit_mass_kg_m2")-a("internal_credit_mass_kg_m2")-melt+freeze
    ri=(i1-i0)-a("vapor_ice_mass_in_kg_m2")+a("vapor_ice_mass_out_kg_m2")+melt-freeze
    rh=(h1-h0)-a("q_sw_j_m2")-a("q_lw_j_m2")+a("sensible_j_m2")-a("liquid_energy_in_j_m2")-a("rain_energy_in_j_m2")+a("liquid_energy_out_j_m2")-a("ice_energy_in_j_m2")+a("ice_energy_out_j_m2")+a("floor_drain_energy_out_j_m2")+topd+topc+indebit+incredit-a("external_ingress_energy_j_m2")+a("external_egress_energy_j_m2")+a("internal_debit_energy_j_m2")-a("internal_credit_energy_j_m2")+a("material_product_enthalpy_out_j_m2")
    return {"mass":rm,"liquid":rw,"ice":ri,"energy":rh}


def split_values(value, where):
    require(value, ["total_kg_m2", "physical_kg_m2", "numerical_kg_m2"], where)
    return tuple(value[k] for k in ("total_kg_m2", "physical_kg_m2", "numerical_kg_m2"))


def validate_material(sink, arm):
    """NG50 fixed-order T/P/N/floor/FACT and receiver replay from V5 operands."""
    material = sink["material"]
    genesis = material["genesis"]
    require(genesis, ["oratea_per_day", "orater_per_day", "fact", "interrill_weight", "dry_density_kg_m3", "initial_pools"], f"{arm}.material.genesis")
    source_genesis = json.loads(GENESIS.read_text())
    expected_genesis = source_genesis["normalization"]
    for key, source_key in (("oratea_per_day", "oratea_per_day"), ("orater_per_day", "orater_per_day"), ("fact", "fact")):
        if not bits_equal(genesis[key], source_genesis["crop_fields"][source_key]["value"]):
            raise ValueError(f"{arm}: material genesis {key} differs from pinned source extraction")
    for key, source_key in (("interrill_weight", "interrill_weight"),):
        if not bits_equal(genesis[key], expected_genesis[source_key]["value"]):
            raise ValueError(f"{arm}: material genesis {key} differs from pinned normalization")
    history = material["days"]
    prior_after = None
    for ordinal, day in enumerate(history):
        require(day, ["operations", "wcf_cells", "wcf_support_m", "flat_water_factor", "before", "after", "donor_temperature_k", "reference_temperature_k", "flat_receiver", "buried_receiver", "root_receiver", "mass_residual_kg_m2", "energy_residual_j_m2", "pre_native", "post_native"], f"{arm}.material.days[{ordinal}]")
        ops = day["operations"]
        if [op["pool"] for op in ops] != POOL_ORDER:
            raise ValueError(f"{arm}: NG50 operation order differs at material day {ordinal}")
        if prior_after is not None:
            for old, new in zip(prior_after, ops):
                if not bits_equal(old["after"], new["before"]):
                    raise ValueError(f"{arm}: material history is not bit-contiguous at day {ordinal}")
        else:
            for op, initial in zip(ops, source_genesis["initial_pools_canonical_order"]):
                total, physical, numerical = split_values(op["before"], "first.before")
                expected = initial["physical_kg_m2"]["value"]
                if not (bits_equal(total, expected) and bits_equal(physical, expected) and bits_equal(numerical, 0.0)):
                    raise ValueError(f"{arm}: first material pools do not bind source genesis")
        recomputed = {}
        for op in ops:
            name = op["pool"]
            require(op, ["before", "decayed", "floored", "after", "environment", "rate_per_day", "fi", "ps", "x", "exp_factor", "loss_factor", "total_floor_addition_kg_m2", "fact", "fact_debit", "fact_credit", "physical_loss_kg_m2", "split_residual_kg_m2", "decay_residual_kg_m2"], f"{arm}.operation.{name}")
            bt, bp, bn = split_values(op["before"], f"{arm}.{name}.before")
            rate = genesis["orater_per_day"] if name == "root" else genesis["oratea_per_day"]
            tave, prcp = day["tave_c"], day["precipitation_m"]
            t1, t2 = (tave + 6.1) ** 2, 1528.81
            tfc = 0.0 if not -6.1 < tave < 49.2 else t1 * (2.0 * t2 - t1) / (t2 * t2)
            swat = 0.0 if tave <= 0.0 else (prcp / .004 if prcp < .004 else 1.0)
            expected_environment = min(tfc, swat) if name == "standing" else min(tfc, day["flat_water_factor"])
            if not (bits_equal(op["environment"], expected_environment) and bits_equal(op["rate_per_day"], rate) and bits_equal(op["fi"], 1.0) and bits_equal(op["ps"], 1.0)):
                raise ValueError(f"{arm}: source environmental/rate operands differ for {name}")
            replay = ng50_pool((bt, bp, bn), expected_environment, rate)
            x, f, g, loss, decay = replay["x"], replay["f"], replay["g"], replay["loss"], replay["decay"]
            expected_decayed, expected_floor, floor = replay["decayed"], replay["floored"], replay["floor"]
            if bp > 0.0 and x > 0.0 and loss == 0.0:
                raise ValueError(f"{arm}: positive physical loss rounded to zero must reject")
            if not (bits_equal(op["x"], x) and bits_equal(op["exp_factor"], f) and bits_equal(op["loss_factor"], g) and bits_equal(split_values(op["decayed"], "decayed"), expected_decayed) and bits_equal(split_values(op["floored"], "floored"), expected_floor) and bits_equal(op["total_floor_addition_kg_m2"], floor) and bits_equal(op["physical_loss_kg_m2"], loss) and bits_equal(op["decay_residual_kg_m2"], decay)):
                raise ValueError(f"{arm}: NG50 decay/floor replay differs for {name}")
            recomputed[name] = {"floored": expected_floor, "loss": loss}
        st = recomputed["standing"]["floored"]
        debit = tuple(value - value * genesis["fact"] for value in st)
        for op in ops:
            name, floored = op["pool"], recomputed[op["pool"]]["floored"]
            if name == "standing":
                after, fd, fc, factor = tuple(value * genesis["fact"] for value in floored), debit, (0.0, 0.0, 0.0), genesis["fact"]
            elif name in ("rill", "ridge"):
                after, fd, fc, factor = tuple(a + b for a, b in zip(floored, debit)), (0.0, 0.0, 0.0), debit, 1.0
            else:
                after, fd, fc, factor = floored, (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), 1.0
            split = after[0] - (after[1] + after[2])
            if not (bits_equal(split_values(op["after"], "after"), after) and bits_equal(split_values(op["fact_debit"], "fact_debit"), fd) and bits_equal(split_values(op["fact_credit"], "fact_credit"), fc) and bits_equal(op["fact"], factor) and bits_equal(op["split_residual_kg_m2"], split)):
                raise ValueError(f"{arm}: NG50 FACT/split replay differs for {name}")
        cells = day["wcf_cells"]
        if len(cells) != 4 or day["wcf_support_m"] != .20:
            raise ValueError(f"{arm}: exact four-cell .20m WCF support required")
        total_liquid = 0.0
        porosity_depth = 0.0
        for cell in cells:
            expected = cell["above_residual_liquid_m"] + cell["residual_theta"] * (cell["depth_m"] - cell["frozen_depth_m"])
            if not bits_equal(cell["total_liquid_contribution_m"], expected):
                raise ValueError(f"{arm}: WCF cell total-liquid replay differs")
            total_liquid += expected
            porosity_depth += cell["porosity"] * cell["depth_m"]
        sumwat, optwat = total_liquid / .20, .60 * (porosity_depth / .20)
        wcf = sumwat / optwat if sumwat <= optwat else optwat / sumwat
        if not bits_equal(day["flat_water_factor"], wcf):
            raise ValueError(f"{arm}: WCF reciprocal branch replay differs")
        after = {op["pool"]: split_values(op["after"], "after") for op in ops}
        w = genesis["interrill_weight"]
        flat = w * after["ridge"][1] + (1.0-w) * after["rill"][1]
        rho = genesis["dry_density_kg_m3"]
        depth, md = flat / rho, (flat / rho) * rho
        lflat = w * recomputed["ridge"]["loss"] + (1.0-w) * recomputed["rill"]["loss"]
        q = (lflat * day["after"]["specific_heat_j_kg_k"]) * (day["donor_temperature_k"] - day["reference_temperature_k"])
        require(day["flat_receiver"], ["mass_kg_m2", "enthalpy_j_m2", "consumed"], f"{arm}.flat_receiver")
        if not (bits_equal(day["after"]["physical_flat_mass_kg_m2"], flat) and bits_equal(day["after"]["depth_m"], depth) and bits_equal(day["after"]["dry_mass_kg_m2"], md) and bits_equal(day["flat_receiver"]["mass_kg_m2"], lflat) and bits_equal(day["flat_receiver"]["enthalpy_j_m2"], q) and day["flat_receiver"]["consumed"] is True):
            raise ValueError(f"{arm}: flat dry projection/receiver Q replay differs")
        for name, receiver in (("buried", day["buried_receiver"]), ("root", day["root_receiver"])):
            require(receiver, ["mass_kg_m2", "consumed"], f"{arm}.{name}_receiver")
            if not (bits_equal(receiver["mass_kg_m2"], recomputed[name]["loss"]) and receiver["consumed"] is True):
                raise ValueError(f"{arm}: {name} mass-only receiver replay differs")
        rmass = (md - day["before"]["dry_mass_kg_m2"]) + lflat
        hpre, hpost = column_totals(day["pre_native"])[3], column_totals(day["post_native"])[3]
        renergy = (hpost - hpre) + q
        if not (bits_equal(day["mass_residual_kg_m2"], rmass) and bits_equal(day["energy_residual_j_m2"], renergy)):
            raise ValueError(f"{arm}: material residual replay differs")
        mass_scale = abs(md) + abs(day["before"]["dry_mass_kg_m2"]) + abs(lflat)
        energy_scale = abs(hpost) + abs(hpre) + abs(q)
        if abs(rmass) > 1e-9 + 1e-8 * mass_scale or abs(renergy) > 1e-6 + 1e-8 * energy_scale:
            raise ValueError(f"{arm}: material residual exceeds unchanged physical closure tolerance")
        prior_after = ops


def bio(record, where):
    require(record, BIO9, where)
    return {key: finite(record[key], f"{where}.{key}") for key in BIO9}


def validate_sink(sink, arm):
    closed(sink, V5, arm)
    if sink["schema"] != "openwepp.native-daily-sink" or sink["version"] != 5:
        raise ValueError(f"{arm}: not NativeDailySinkV5")
    if len(sink["requests"]) != 24 or len(sink["rain_receipts"]) != 24 or len(sink["diagnostics"]["hourly"]) != 24:
        raise ValueError(f"{arm}: exact 24 request/receipt/hourly records required")
    v = sink["vegetation"]
    require(v, ["initial_source", "prior", "post", "weather", "par_mj_m2", "potential_biomass_increment_kg_m2", "actual_biomass_delta_kg_m2", "senescence_kg_m2", "prior_water_stress", "temperature_stress", "growth_regulator", "pmet", "uptake", "final_water_stress"], f"{arm}.vegetation")
    prior, post = bio(v["prior"], f"{arm}.vegetation.prior"), bio(v["post"], f"{arm}.vegetation.post")
    require(v["weather"], ["temperature_max_c", "temperature_min_c", "radiation_mj_m2", "monthly_temperature_max_c", "monthly_temperature_min_c"], f"{arm}.vegetation.weather")
    require(sink["next_day_seed"], ["state", "water_stress", "next_date"], f"{arm}.next_day_seed")
    bio(sink["next_day_seed"]["state"], f"{arm}.next_day_seed.state")
    actual = finite(v["actual_biomass_delta_kg_m2"], f"{arm}.vegetation.actual_biomass_delta_kg_m2")
    if actual <= 0 or actual != post["live_biomass_kg_m2"] - prior["live_biomass_kg_m2"]:
        raise ValueError(f"{arm}: actual positive biomass delta must equal retained post-prior live biomass")
    ws, ts, reg = (finite(v[k], f"{arm}.vegetation.{k}") for k in ("prior_water_stress", "temperature_stress", "growth_regulator"))
    if reg != min(ws, ts):
        raise ValueError(f"{arm}: REG is not min(prior Ws, temperature stress)")
    require(v["pmet"], ["source", "source_kcb", "source_rawp", "source_label", "radiation_ly", "radpot_ly", "pressure_kpa", "vapor_pressure_kpa", "relative_humidity_pct", "reference_wind_m_s", "eto_mm_day", "kcb_adjusted", "potential_demand_m", "actual_transpiration_m", "management_pltol", "witness_id"], f"{arm}.vegetation.pmet")
    pmet = v["pmet"]
    require(pmet["source"], ["sidecar_utf8", "sidecar_sha256", "management_crop_name", "sidecar_crop_key", "latitude_degrees", "elevation_m", "dew_point_c", "wind10m_m_s", "provenance"], f"{arm}.vegetation.pmet.source")
    pmet_source = dict(pmet["source"], source_kcb=pmet["source_kcb"])
    day_of_year = date.fromisoformat(sink["identity"]["utc_date"]).timetuple().tm_yday
    expected_atmosphere = atmospheric_pmet(v["weather"], pmet_source, day_of_year, post)
    for key, expected in expected_atmosphere.items():
        if not close(pmet[key], expected):
            raise ValueError(f"{arm}: pure PMET {key} does not replay from raw weather/source/post-height")
    growth = expected_growth(v["weather"], prior, ws)
    for key, expected in growth.items():
        if key != "actual_biomass_delta_kg_m2" and not close(v[key], expected):
            raise ValueError(f"{arm}: {key} does not replay from raw growth operands")
    if len(v["uptake"]) != len(sink["parameters_before"]["soil_depth_m"]):
        raise ValueError(f"{arm}: uptake cardinality must equal requalified layer count")
    for i, uptake in enumerate(v["uptake"]):
        require(uptake, ["layer_index", "root_overlap_m", "pre_liquid_kg_m2", "pre_ice_kg_m2", "residual_water_m", "field_capacity_m", "upper_limit_m", "potential_uptake_m", "actual_uptake_m", "plant_enthalpy_j_m2", "donor_id", "receiver_id"], f"{arm}.vegetation.uptake[{i}]")
        if uptake["layer_index"] != i:
            raise ValueError(f"{arm}: uptake layers must be ordered zero-based")
        start = sum(sink["parameters_before"]["soil_depth_m"][:i])
        overlap = min(sink["parameters_before"]["soil_depth_m"][i], max(0.0, post["root_depth_m"] - start))
        if not close(uptake["root_overlap_m"], overlap):
            raise ValueError(f"{arm}: root overlap is not source depth/root-depth derived")
    uptake_expected = expected_uptake(pmet["potential_demand_m"], post["root_depth_m"], pmet["management_pltol"], v["uptake"])
    for row, (potential, actual) in zip(v["uptake"], uptake_expected):
        if not close(row["potential_uptake_m"], potential) or not close(row["actual_uptake_m"], actual):
            raise ValueError(f"{arm}: SWU uptake does not replay from hour24 retained operands")
    validate_plant_edges(sink, v["uptake"], arm)
    material = sink["material"]
    require(material, ["genesis", "days"], f"{arm}.material")
    if len(material["days"]) != sink["identity"]["day_ordinal"] + 1:
        raise ValueError(f"{arm}: material history must be complete through current day")
    current = material["days"][-1]
    require(current, ["operations", "flat_receiver", "buried_receiver", "root_receiver", "pre_native", "post_native", "mass_residual_kg_m2", "energy_residual_j_m2"], f"{arm}.material.days[-1]")
    if [op["pool"] for op in current["operations"]] != POOL_ORDER:
        raise ValueError(f"{arm}: material pool order is not canonical")
    q = current["flat_receiver"]["enthalpy_j_m2"]
    if q != sink["authoritative"]["material_product_enthalpy_out_j_m2"]:
        raise ValueError(f"{arm}: flat receiver Q and authoritative Q differ")
    validate_material(sink, arm)
    closure = validate_v1_v5_closure(sink, arm)
    return {"sink": sink, "prior": prior, "post": post, "actual_delta": actual, "prior_ws": ws, "final_ws": finite(v["final_water_stress"], f"{arm}.vegetation.final_water_stress"), "ts": ts, "reg": reg, "closure": closure}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--limited", type=Path)
    ap.add_argument("--sufficient", type=Path)
    ap.add_argument("--requirements", action="store_true")
    ap.add_argument("--self-check", action="store_true")
    args = ap.parse_args()
    if args.self_check:
        golden = json.loads(GOLDEN.read_text())
        cases = golden["cases"]
        assert cases["positive_loss_when_exp_rounds_one"]["case"]["operations"]["rill"]["physical_loss"]["value"] > 0.0
        assert cases["underflow_positive_physical_loss"]["case"]["operations"]["rill"]["physical_loss"]["value"] == 0.0
        assert cases["nonexact_geometry"]["case"]["rprojection"]["value"] != 0.0
        assert cases["corrupt_receiver_history"]["expect"].startswith("reject:")
        replay = ng50_pool((0.0, 0.4, 0.0), 1.0, math.ldexp(1.0, -55))
        assert replay["f"] == 1.0 and replay["loss"] > 0.0
        try:
            ng50_pool((math.nextafter(0.0, 1.0), math.nextafter(0.0, 1.0), 0.0), 1.0, math.ldexp(1.0, -55))
        except ValueError as exc:
            assert str(exc) == "positive physical loss rounded to zero"
            pass
        else:
            raise AssertionError("underflow perturbation was not rejected")
        print(json.dumps({"status": "ORACLE SELF-CHECK ONLY: independent golden vectors plus NG50 replay/underflow perturbation rejection; not runtime qualification"}, indent=2))
        return
    if args.requirements or not (args.limited and args.sufficient):
        print(json.dumps({"status": "NOT RUN: no actual V5 sinks supplied", "required_evidence": REQUIRED_EVIDENCE}, indent=2))
        return
    limited = [validate_sink(x, "limited") for x in json.loads(args.limited.read_text())]
    sufficient = [validate_sink(x, "sufficient") for x in json.loads(args.sufficient.read_text())]
    if len(limited) != 2 or len(sufficient) != 2:
        raise ValueError("exactly two V5 daily sinks per arm required")
    for arm in (limited, sufficient):
        if not bits_equal(arm[0]["sink"]["next_day_seed"]["state"], arm[1]["sink"]["vegetation"]["prior"]):
            raise ValueError("all nine next-day seed state fields must equal next prior bitwise")
        if arm[0]["sink"]["next_day_seed"]["water_stress"] != arm[1]["sink"]["vegetation"]["prior_water_stress"]:
            raise ValueError("next seed Ws must equal next prior Ws bitwise")
        if not bits_equal(arm[0]["sink"]["final_state"], arm[1]["sink"]["initial_state"]):
            raise ValueError("whole-run native state is not bit-contiguous across days")
        aggregate = aggregate_gross_closure(arm)
        for key, tolerance in (("mass", 1e-9), ("liquid", 1e-9), ("ice", 1e-9), ("energy", 1e-6)):
            total_residual = aggregate[key]
            scale = sum(day["closure"][f"{key}_scale"] for day in arm)
            if abs(total_residual) > tolerance + 1e-8 * scale:
                raise ValueError(f"whole-run {key} uncancelled residual exceeds summed scale tolerance")
    if limited[0]["actual_delta"] != sufficient[0]["actual_delta"]:
        raise ValueError("water arms must have identical actual day1 growth")
    if not (limited[0]["final_ws"] < limited[1]["ts"] and 0 < limited[1]["actual_delta"] < sufficient[1]["actual_delta"]):
        raise ValueError("required limited-arm Ws/day2-growth contrast absent")
    print(json.dumps({"status": "PARTIAL: structural/biology/material predicates passed; full PMET, caloric Plant enthalpy, and V1 gross closure replay require retained implementation operands listed in required_evidence", "day1_delta": limited[0]["actual_delta"], "limited_day2_delta": limited[1]["actual_delta"], "sufficient_day2_delta": sufficient[1]["actual_delta"]}, indent=2))


if __name__ == "__main__":
    main()
