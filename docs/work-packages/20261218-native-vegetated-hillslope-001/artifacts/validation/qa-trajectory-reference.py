#!/usr/bin/env python3
"""Fail-closed independent consumer for two actual NativeDailySinkV5 records.

No trajectory is embedded here.  Supplying no --limited/--sufficient records
prints machine-readable required evidence and exits successfully; supplying
records with an incomplete retained V5 grammar is a failure, never a zero.
"""
from __future__ import annotations

import argparse
from datetime import date, timedelta
import hashlib
import json
import math
import struct
from pathlib import Path

GOLDEN = Path(__file__).resolve().parents[1] / "native-material-golden.json"
GENESIS = Path(__file__).resolve().parent / "qa-material-genesis-reference.json"
INPUT_SELECTION = Path(__file__).resolve().parents[1] / "input-selection.json"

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
PMET_SIDECAR_SHA256 = "c1ab053eedca5f4a4df3b05746e3a8660dbe44c00d92b54de60a71789742c8fa"
MONTHLY_TMAX = [-4.1, -1.1, 5.6, 14.2, 20.8, 26.0, 28.6, 27.0, 22.8, 15.7, 6.4, -1.7]
MONTHLY_TMIN = [-15.1, -12.5, -5.6, 1.1, 7.1, 12.4, 15.1, 13.5, 8.5, 1.8, -4.4, -11.9]
FROZEN_DAYS = [
    {"utc_date": "1990-05-05", "tmax": 18.9, "tmin": 7.8, "radiation": 16.81968, "dew": 7.8, "wind": 3.7},
    {"utc_date": "1990-05-06", "tmax": 20.0, "tmin": 5.0, "radiation": 25.27136, "dew": 5.2, "wind": 3.7},
]
FROZEN_RESIDUAL_THETA = json.loads(INPUT_SELECTION.read_text())["prospective_water_contrast"]["residual_theta"]
FROZEN_MANAGEMENT_SHA256 = json.loads(INPUT_SELECTION.read_text())["management_source"]["sha256"]
FROZEN_COLD_START_DATE = "1990-05-05"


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
    if type(a) is int and type(b) is int:
        return a == b
    if isinstance(a, (int, float)) and not isinstance(a, bool) and isinstance(b, (int, float)) and not isinstance(b, bool):
        return struct.pack(">d", float(a)) == struct.pack(">d", float(b))
    if type(a) is not type(b):
        return False
    if isinstance(a, dict):
        return a.keys() == b.keys() and all(bits_equal(a[key], b[key]) for key in a)
    if isinstance(a, (list, tuple)):
        return len(a) == len(b) and all(bits_equal(x, y) for x, y in zip(a, b))
    return a == b


def finite(value, where):
    if not isinstance(value, (int, float)) or not math.isfinite(value):
        raise ValueError(f"{where} must be finite numeric")
    return float(value)


def close(actual, expected, rel=2e-12, abs_=2e-13):
    """Source libm observations: tolerance is fixed before trajectories, never fitted."""
    return abs(actual - expected) <= abs_ + rel * max(abs(actual), abs(expected))


def physical_mass_close(actual_kg_m2, replay_kg_m2):
    """Existing native physical closure bound, used where f64 unit round-trips occur."""
    return abs(actual_kg_m2 - replay_kg_m2) <= 1e-9 + 1e-8 * (abs(actual_kg_m2) + abs(replay_kg_m2))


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


def wcf_cell_projection(liquid_kg_m2, ice_kg_m2, depth_m, residual_reference_m):
    """NG51/NP25 pure phase-based WCF projection; it never mutates native W/I."""
    for value, name in ((liquid_kg_m2, "W"), (ice_kg_m2, "I"), (depth_m, "dz"), (residual_reference_m, "R0")):
        if not math.isfinite(value) or value < 0.0:
            raise ValueError(f"invalid WCF {name}")
    if depth_m <= 0.0:
        raise ValueError("invalid WCF dz")
    l0 = liquid_kg_m2 / 1000.0
    ra = min(l0, residual_reference_m)
    st = l0 - ra
    residual_theta = ra / depth_m
    frozen_depth = 0.0
    contribution = st + residual_theta * (depth_m - frozen_depth)
    residual = contribution - l0
    bound = 1e-9 + 1e-8 * (abs(1000.0 * contribution) + abs(liquid_kg_m2))
    if abs(1000.0 * residual) > bound:
        raise ValueError("WCF liquid projection exceeds physical mass bound")
    return {"l0": l0, "ra": ra, "st": st, "residual_theta": residual_theta,
            "frozen_depth_m": frozen_depth, "contribution": contribution, "residual": residual}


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
    potential = DDM_SCALE * BEINP * par
    return {"temperature_stress": ts, "growth_regulator": reg, "par_mj_m2": par, "potential_biomass_increment_kg_m2": potential, "actual_biomass_delta_kg_m2": (prior["live_biomass_kg_m2"] + potential * reg) - prior["live_biomass_kg_m2"]}


def primary_initial_canopy():
    """All Bio9 from Whe_27068/OFE1 plus direct_initial_growth_state.

    The initial-seed projection does not populate ``hia``; seed_growth_defaults
    supplies its pinned zero.  The constructor consequently carries full vdmt
    as interception live biomass (rather than an inferred harvest split).
    """
    cancov, bb, bbb, hmax, xmxlai, gddmax, rsr, hia = .2, 5.2, 3.0, 1.00001, 5.0, 1700.0, .25, 0.0
    vdmt = max(math.log(1.0-cancov)/-bb, 0.0)
    height = (1.0-math.exp(-bbb*vdmt))*hmax
    lai = xmxlai*vdmt/(vdmt+.5512*math.exp(-6.8*vdmt))
    return {"canopy_cover_fraction":cancov,"live_biomass_kg_m2":vdmt,
            "interception_live_biomass_kg_m2":max(vdmt*(1.0-hia), 0.0) if hia > 0.0 else vdmt,
            "canopy_height_m":height,"leaf_area_index":lai,"root_mass_kg_m2":rsr*vdmt,
            "root_depth_m":rsr*height,"sumgdd":gddmax*lai/xmxlai,"harvest_index":hia}


def expected_uptake(potential_demand_m, root_depth_m, plant_tolerance, uptakes):
    """Source SWU distribution from retained overlap/available-water fields."""
    upper, actual_total = 0.0, 0.0
    expected = []
    for row in uptakes:
        depth = finite(row["depth_m"], "uptake.depth_m")
        lower = upper + depth
        if potential_demand_m <= 0.0 or root_depth_m <= 0.0 or upper >= root_depth_m:
            expected.append((0.0, 0.0))
            upper = lower
            continue
        g = min(lower, root_depth_m)
        b = (1.0 - math.exp(-SWU_UB * g / root_depth_m)) * potential_demand_m / SWU_UOB
        potential = b - actual_total
        liquid = finite(row["pre_liquid_kg_m2"], "uptake.pre_liquid_kg_m2") / 1000.0
        rplant = min(liquid, finite(row["residual_water_m"], "uptake.residual_water_m"))
        available = max(0.0, liquid - rplant)
        ulplant = finite(row["porosity"], "uptake.porosity") * depth - rplant
        threshold = plant_tolerance * (ulplant if ulplant > 0.0 else 0.0)
        factor = min(available / threshold, 1.0) if threshold > 0.0 else 1.0
        actual = min(potential, potential * factor, available, max(0.0, potential_demand_m - actual_total))
        if actual < 1e-10:
            actual = 0.0
        actual_total += actual
        expected.append((potential, actual))
        upper = lower
    return expected


def anchored_pmet_demand(eto_mm_day, kcb_adjusted, rawp, lai, root_depth_m, uptake):
    """native_pmet AnchoredHydraulicView::root_domain/pmet_demand replay."""
    if root_depth_m <= 0.0 or lai <= 0.0:
        return 0.0
    actual_mm = taw_mm = 0.0
    for row in uptake:
        depth, overlap = row["depth_m"], row["root_overlap_m"]
        fraction = overlap / depth if depth > 0.0 else 0.0
        liquid = row["pre_liquid_kg_m2"] / 1000.0
        residual = row["residual_water_m"]
        available = max(0.0, liquid - residual)
        actual_mm += 1000.0 * fraction * available
        taw_mm += 1000.0 * fraction * row["field_capacity_m"]
    kcbcon = kcb_adjusted * (1.0 - math.exp(-.45 * lai))
    raw = (rawp + .04 * (5.0 - kcb_adjusted * eto_mm_day)) * taw_mm
    ks = 1.0 if taw_mm - raw <= 0.0 or taw_mm - actual_mm <= raw else actual_mm / (taw_mm - raw)
    return max(.001 * eto_mm_day * (ks * kcbcon), 0.0)


def demand_stage_liquid(hourly, uptake, arm):
    """Reverse only post-demand gross edges from the sealed hour-24 record.

    PMET demand is bound after ingress/percolation but before NativePoreCap,
    drainage/lateral/top saturation and SWU.  LayerUptake is instead the later
    pre-SWU state.  BottomPercolation and `source:Percolation` are deliberately
    excluded: they precede demand and must remain in the anchor.  This is
    explicitly warm/phase-free: a material phase change needs a retained
    thermal-post phase witness, rather than a reconstruction from final liquid.
    """
    for h in hourly:
        require(h, ["pre_state", "post_state", "soil_melt_kg_m2", "soil_freeze_kg_m2", "transport_soil_melt_kg_m2", "transport_soil_freeze_kg_m2"], f"{arm}.hourly.phase")
        expected_n = len(uptake)
        if len(h["pre_state"]["soil"]) != expected_n or len(h["post_state"]["soil"]) != expected_n or any(len(v) != expected_n for v in (h["soil_melt_kg_m2"], h["soil_freeze_kg_m2"], h["transport_soil_melt_kg_m2"], h["transport_soil_freeze_kg_m2"])):
            raise ValueError(f"{arm}: PMET stage layer cardinality differs")
        phase_terms = h["soil_melt_kg_m2"] + h["soil_freeze_kg_m2"] + h["transport_soil_melt_kg_m2"] + h["transport_soil_freeze_kg_m2"]
        if any(not math.isfinite(value) for value in phase_terms):
            raise ValueError(f"{arm}: nonfinite PMET phase operand")
        for index, (before, after) in enumerate(zip(h["pre_state"]["soil"], h["post_state"]["soil"])):
            require(before, ["ice_kg_m2", "temperature_k"], f"{arm}.hourly.pre.soil[{index}]")
            require(after, ["ice_kg_m2", "temperature_k"], f"{arm}.hourly.post.soil[{index}]")
            if (not all(math.isfinite(before[k]) and math.isfinite(after[k]) for k in ("ice_kg_m2", "temperature_k", "liquid_kg_m2"))
                    or not math.isfinite(after["liquid_kg_m2"])
                    or not bits_equal(before["ice_kg_m2"], 0.0) or not bits_equal(after["ice_kg_m2"], 0.0)
                    or before["temperature_k"] <= TF or after["temperature_k"] <= TF):
                raise ValueError(f"{arm}: phase-active PMET stage requires retained thermal-post phase proof")
        phase_scale = sum(abs(row["liquid_kg_m2"]) + abs(row["ice_kg_m2"]) for row in h["post_state"]["soil"])
        if any(abs(value) > 1e-9 + 1e-8 * phase_scale for value in phase_terms):
            raise ValueError(f"{arm}: material phase ledger requires retained thermal-post phase proof")
    h24 = next((h for h in hourly if h["hour_ordinal"] == 23), None)
    if h24 is None:
        raise ValueError(f"{arm}: missing hour24 stage proof")
    require(h24, ["post_state", "edges"], f"{arm}.hour24")
    soil = h24["post_state"]["soil"]
    liquid = [finite(row["liquid_kg_m2"], f"{arm}.hour24.post.soil") / 1000.0 for row in soil]
    plant = [0.0] * len(liquid)
    post_demand = []
    for edge in h24["edges"]:
        kind = edge.get("kind")
        if kind == "external_egress":
            require(edge, ["donor_layer", "sink", "mass_kg_m2"], f"{arm}.hour24.edge")
            donor, amount, sink = edge["donor_layer"], edge["mass_kg_m2"] / 1000.0, edge["sink"]
            if donor >= len(liquid) or amount < 0.0:
                raise ValueError(f"{arm}: invalid hour24 egress stage operand")
            if sink == "Plant":
                plant[donor] += amount
            elif sink in ("TileDrain", "Lateral", "TopSaturation"):
                post_demand.append(("egress", donor, amount, None))
            elif sink != "BottomPercolation":
                raise ValueError(f"{arm}: unknown hour24 egress stage")
        elif kind == "internal" and edge.get("source") == "NativePoreCap":
            require(edge, ["donor_layer", "receiver_layer", "mass_kg_m2"], f"{arm}.hour24.porecap")
            post_demand.append(("porecap", edge["donor_layer"], edge["mass_kg_m2"] / 1000.0, edge["receiver_layer"]))
    if len(uptake) != len(liquid):
        raise ValueError(f"{arm}: uptake/stage layer cardinality differs")
    for index, row in enumerate(uptake):
        expected_pre_swu = liquid[index] + plant[index]
        if not physical_mass_close(row["pre_liquid_kg_m2"], expected_pre_swu * 1000.0):
            raise ValueError(f"{arm}: uptake pre-liquid does not prove post-tail/pre-SWU state")
        if not physical_mass_close(row["actual_uptake_m"] * 1000.0, plant[index] * 1000.0):
            raise ValueError(f"{arm}: Plant edge does not prove actual SWU withdrawal")
        liquid[index] = row["pre_liquid_kg_m2"] / 1000.0
    for kind, donor, amount, receiver in reversed(post_demand):
        if kind == "egress":
            liquid[donor] += amount
        else:
            if receiver is None or receiver >= len(liquid) or liquid[receiver] < amount:
                raise ValueError(f"{arm}: NativePoreCap reverse stage proof invalid")
            liquid[receiver] -= amount
            liquid[donor] += amount
    return liquid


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
        if not close(h, expected_h):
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
    liquid_scale = abs(w0)+abs(w1)+sum(abs(a[k]) for k in ("vapor_liquid_mass_in_kg_m2", "vapor_liquid_mass_out_kg_m2", "rain_mass_in_kg_m2", "floor_drain_mass_out_kg_m2", "external_ingress_mass_kg_m2", "external_egress_mass_kg_m2", "internal_debit_mass_kg_m2", "internal_credit_mass_kg_m2"))+abs(d["gross_melt_kg_m2"])+abs(d["gross_freeze_kg_m2"])
    ice_scale = abs(i0)+abs(i1)+abs(a["vapor_ice_mass_in_kg_m2"])+abs(a["vapor_ice_mass_out_kg_m2"])+abs(d["gross_melt_kg_m2"])+abs(d["gross_freeze_kg_m2"])
    energy_scale = abs(h0)+abs(h1)+sum(abs(a[k]) for k in ("liquid_energy_in_j_m2", "liquid_energy_out_j_m2", "ice_energy_in_j_m2", "ice_energy_out_j_m2", "rain_energy_in_j_m2", "floor_drain_energy_out_j_m2", "external_ingress_energy_j_m2", "external_egress_energy_j_m2", "internal_debit_energy_j_m2", "internal_credit_energy_j_m2", "q_sw_j_m2", "q_lw_j_m2", "sensible_j_m2", "material_product_enthalpy_out_j_m2"))+sum(abs(x["top_litter_debit_j_m2"])+abs(x["top_soil_credit_j_m2"])+sum(abs(y) for y in x["internal_owner_debits_j_m2"])+sum(abs(y) for y in x["internal_receiver_credits_j_m2"]) for x in d["hourly"])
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
        require(sink["parameters_before"], ["soil_depth_m", "soil_porosity"], f"{arm}.parameters_before")
        if len(day["pre_native"]["soil"]) < 4:
            raise ValueError(f"{arm}: pre-native soil does not retain WCF support")
        total_liquid = 0.0
        porosity_depth = 0.0
        for index, cell in enumerate(cells):
            require(cell, ["layer_index", "above_residual_liquid_m", "residual_reference_m", "residual_theta", "depth_m", "frozen_depth_m", "porosity", "total_liquid_contribution_m", "liquid_projection_residual_m"], f"{arm}.wcf_cells[{index}]")
            soil = day["pre_native"]["soil"][index]
            require(soil, ["liquid_kg_m2", "ice_kg_m2"], f"{arm}.pre_native.soil[{index}]")
            depth = sink["parameters_before"]["soil_depth_m"][index]
            porosity = sink["parameters_before"]["soil_porosity"][index]
            r0 = FROZEN_RESIDUAL_THETA * depth
            replay = wcf_cell_projection(soil["liquid_kg_m2"], soil["ice_kg_m2"], depth, r0)
            expected_fields = {"layer_index": index, "above_residual_liquid_m": replay["st"], "residual_reference_m": r0, "residual_theta": replay["residual_theta"], "depth_m": depth, "frozen_depth_m": replay["frozen_depth_m"], "porosity": porosity, "total_liquid_contribution_m": replay["contribution"], "liquid_projection_residual_m": replay["residual"]}
            if not all(bits_equal(cell[key], expected) for key, expected in expected_fields.items()):
                raise ValueError(f"{arm}: WCF cell does not exactly replay actual W/source R0 projection")
            total_liquid += replay["contribution"]
            porosity_depth += porosity * depth
        sumwat, optwat = total_liquid / .20, .60 * (porosity_depth / .20)
        wcf = sumwat / optwat if sumwat <= optwat else optwat / sumwat
        if not bits_equal(day["flat_water_factor"], wcf):
            raise ValueError(f"{arm}: WCF reciprocal branch replay differs")
        if not (bits_equal(day["pre_native"]["litter"]["liquid_kg_m2"], day["post_native"]["litter"]["liquid_kg_m2"]) and bits_equal(day["pre_native"]["litter"]["ice_kg_m2"], day["post_native"]["litter"]["ice_kg_m2"])):
            raise ValueError(f"{arm}: material transition changed native litter W/I")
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
        hpre, hpost = day["pre_native"]["litter"]["enthalpy_j_m2"], day["post_native"]["litter"]["enthalpy_j_m2"]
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


def validate_seed_continuity(sink, post, final_ws, arm):
    """Every daily poststate seals its complete next-day biological seed."""
    require(sink["next_day_seed"], ["state", "water_stress", "next_date"], f"{arm}.next_day_seed")
    seed = bio(sink["next_day_seed"]["state"], f"{arm}.next_day_seed.state")
    if not bits_equal(seed, post) or not bits_equal(sink["next_day_seed"]["water_stress"], final_ws):
        raise ValueError(f"{arm}: post Bio9/final Ws does not seal exact next-day seed")
    expected_date = (date.fromisoformat(sink["identity"]["utc_date"]) + timedelta(days=1)).isoformat()
    if sink["next_day_seed"]["next_date"] != expected_date:
        raise ValueError(f"{arm}: next-day seed date is not exact calendar successor")


def validate_initial_source(sink, initial_source, initial, arm):
    require(initial_source, ["mode", "binding", "date", "management_sha256", "management_ofe_index", "management_crop_name", "state", "water_stress"], f"{arm}.vegetation.initial_source")
    if (initial_source["mode"] != "MODELED_COLD_START" or not bits_equal(initial_source["water_stress"], 1.0)
            or initial_source["date"] != FROZEN_COLD_START_DATE
            or not bits_equal(initial_source["binding"], sink["binding"])
            or initial_source["management_sha256"] != FROZEN_MANAGEMENT_SHA256
            or initial_source["management_ofe_index"] != 1
            or initial_source["management_crop_name"] != "Whe_27068"):
        raise ValueError(f"{arm}: initial biology custody does not bind selected modeled cold start")
    if not bits_equal(initial_source["state"], initial):
        raise ValueError(f"{arm}: initial biology Bio9 decode differs")


def require_multiple_uptake(uptake, arm):
    if sum(row["actual_uptake_m"] > 0.0 for row in uptake) < 2:
        raise ValueError(f"{arm}: actual rooted uptake must use multiple positive layers")


def validate_flat_q(authoritative_q, receiver_q, arm):
    if not bits_equal(receiver_q, authoritative_q):
        raise ValueError(f"{arm}: flat receiver Q and authoritative Q differ")


def validate_sink(sink, arm):
    closed(sink, V5, arm)
    if sink["schema"] != "openwepp.native-daily-sink" or sink["version"] != 5:
        raise ValueError(f"{arm}: not NativeDailySinkV5")
    require(sink["identity"], ["utc_date", "day_ordinal"], f"{arm}.identity")
    ordinal = sink["identity"]["day_ordinal"]
    if type(ordinal) is not int or ordinal not in (0, 1):
        raise ValueError(f"{arm}: day ordinal is not an exact selected two-day integer")
    frozen = FROZEN_DAYS[ordinal]
    if sink["identity"]["utc_date"] != frozen["utc_date"]:
        raise ValueError(f"{arm}: date does not bind selected source day")
    if len(sink["requests"]) != 24 or len(sink["rain_receipts"]) != 24 or len(sink["diagnostics"]["hourly"]) != 24:
        raise ValueError(f"{arm}: exact 24 request/receipt/hourly records required")
    v = sink["vegetation"]
    require(v, ["initial_source", "prior", "post", "weather", "par_mj_m2", "potential_biomass_increment_kg_m2", "actual_biomass_delta_kg_m2", "senescence_kg_m2", "prior_water_stress", "temperature_stress", "growth_regulator", "pmet", "uptake", "final_water_stress"], f"{arm}.vegetation")
    prior, post = bio(v["prior"], f"{arm}.vegetation.prior"), bio(v["post"], f"{arm}.vegetation.post")
    initial = bio(v["initial_source"]["state"], f"{arm}.vegetation.initial_source.state")
    validate_initial_source(sink, v["initial_source"], initial, arm)
    for key, expected in primary_initial_canopy().items():
        if not close(initial[key], expected):
            raise ValueError(f"{arm}: initial biology {key} does not replay pinned primary canopy source")
    require(v["weather"], ["temperature_max_c", "temperature_min_c", "radiation_mj_m2", "monthly_temperature_max_c", "monthly_temperature_min_c"], f"{arm}.vegetation.weather")
    weather_expected = {"temperature_max_c": frozen["tmax"], "temperature_min_c": frozen["tmin"], "radiation_mj_m2": frozen["radiation"]}
    for key, expected in weather_expected.items():
        if not bits_equal(v["weather"][key], expected):
            raise ValueError(f"{arm}: weather {key} does not bind frozen selected source record")
    if not bits_equal(v["weather"]["monthly_temperature_max_c"], MONTHLY_TMAX) or not bits_equal(v["weather"]["monthly_temperature_min_c"], MONTHLY_TMIN):
        raise ValueError(f"{arm}: monthly temperature series does not bind frozen source input")
    final_ws = finite(v["final_water_stress"], f"{arm}.vegetation.final_water_stress")
    validate_seed_continuity(sink, post, final_ws, arm)
    if not bits_equal(v["senescence_kg_m2"], 0.0):
        raise ValueError(f"{arm}: V5 senescence must remain exact zero")
    actual_delta = finite(v["actual_biomass_delta_kg_m2"], f"{arm}.vegetation.actual_biomass_delta_kg_m2")
    if actual_delta <= 0 or actual_delta != post["live_biomass_kg_m2"] - prior["live_biomass_kg_m2"]:
        raise ValueError(f"{arm}: actual positive biomass delta must equal retained post-prior live biomass")
    ws, ts, reg = (finite(v[k], f"{arm}.vegetation.{k}") for k in ("prior_water_stress", "temperature_stress", "growth_regulator"))
    if reg != min(ws, ts):
        raise ValueError(f"{arm}: REG is not min(prior Ws, temperature stress)")
    require(v["pmet"], ["source", "line_index", "source_kcb", "source_rawp", "source_label", "radiation_ly", "radpot_ly", "pressure_kpa", "vapor_pressure_kpa", "relative_humidity_pct", "reference_wind_m_s", "eto_mm_day", "kcb_adjusted", "potential_demand_m", "actual_transpiration_m", "management_pltol", "witness_id"], f"{arm}.vegetation.pmet")
    pmet = v["pmet"]
    require(pmet["source"], ["sidecar_utf8", "sidecar_sha256", "management_crop_name", "sidecar_crop_key", "latitude_degrees", "elevation_m", "dew_point_c", "wind10m_m_s", "provenance"], f"{arm}.vegetation.pmet.source")
    sidecar = pmet["source"]["sidecar_utf8"].encode("utf-8")
    if hashlib.sha256(sidecar).hexdigest() != pmet["source"]["sidecar_sha256"] or pmet["source"]["sidecar_sha256"] != PMET_SIDECAR_SHA256:
        raise ValueError(f"{arm}: PMET sidecar SHA does not bind retained bytes")
    matching = [line.split(",") for line in pmet["source"]["sidecar_utf8"].splitlines()[1:] if line.split(",")[0] == pmet["source"]["sidecar_crop_key"]]
    if len(matching) != 1 or pmet["source"]["management_crop_name"] != "Whe_27068":
        raise ValueError(f"{arm}: PMET crop/sidecar association is not unique selected wheat")
    row = matching[0]
    if not (pmet["line_index"] == 2 and close(pmet["source_kcb"], float(row[1])) and close(pmet["source_rawp"], float(row[2])) and pmet["source_label"] == row[4] and close(pmet["management_pltol"], .25)):
        raise ValueError(f"{arm}: PMET coefficients or parsed PLTOL differ from source receipts")
    if not (bits_equal(pmet["source"]["latitude_degrees"], 43.67) and bits_equal(pmet["source"]["elevation_m"], 286) and bits_equal(pmet["source"]["dew_point_c"], frozen["dew"]) and bits_equal(pmet["source"]["wind10m_m_s"], frozen["wind"])):
        raise ValueError(f"{arm}: PMET atmospheric source does not bind selected raw weather/station")
    pmet_source = dict(pmet["source"], source_kcb=pmet["source_kcb"])
    day_of_year = date.fromisoformat(sink["identity"]["utc_date"]).timetuple().tm_yday
    expected_atmosphere = atmospheric_pmet(v["weather"], pmet_source, day_of_year, post)
    for key, expected in expected_atmosphere.items():
        if not close(pmet[key], expected):
            raise ValueError(f"{arm}: pure PMET {key} does not replay from raw weather/source/post-height")
    growth = expected_growth(v["weather"], prior, ws)
    for key, expected in growth.items():
        if not close(v[key], expected):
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
    demand_liquid = demand_stage_liquid(sink["diagnostics"]["hourly"], v["uptake"], arm)
    uptake_with_depth = []
    for i, row in enumerate(v["uptake"]):
        depth, porosity = sink["parameters_before"]["soil_depth_m"][i], sink["parameters_before"]["soil_porosity"][i]
        r0 = FROZEN_RESIDUAL_THETA * depth
        ul0 = porosity * depth - r0
        if not (bits_equal(row["residual_water_m"], r0) and bits_equal(row["upper_limit_m"], ul0)):
            raise ValueError(f"{arm}: uptake R0/UL0 are not immutable qualified source references")
        uptake_with_depth.append(dict(row, depth_m=depth, porosity=porosity, pre_liquid_kg_m2=demand_liquid[i] * 1000.0))
    demand = anchored_pmet_demand(pmet["eto_mm_day"], pmet["kcb_adjusted"], pmet["source_rawp"], post["leaf_area_index"], post["root_depth_m"], uptake_with_depth)
    if not close(pmet["potential_demand_m"], demand):
        raise ValueError(f"{arm}: native anchored PMET potential demand does not replay")
    uptake_expected = expected_uptake(pmet["potential_demand_m"], post["root_depth_m"], pmet["management_pltol"], uptake_with_depth)
    for row, (potential, actual_uptake) in zip(v["uptake"], uptake_expected):
        if not close(row["potential_uptake_m"], potential) or not close(row["actual_uptake_m"], actual_uptake):
            raise ValueError(f"{arm}: SWU uptake does not replay from hour24 retained operands")
    actual_sum = sum(row["actual_uptake_m"] for row in v["uptake"])
    require_multiple_uptake(v["uptake"], arm)
    if not (close(pmet["actual_transpiration_m"], actual_sum) and close(v["final_water_stress"], actual_sum / pmet["potential_demand_m"])):
        raise ValueError(f"{arm}: final Ws/transpiration do not replay from actual SWU withdrawals")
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
    validate_flat_q(sink["authoritative"]["material_product_enthalpy_out_j_m2"], q, arm)
    validate_material(sink, arm)
    closure = validate_v1_v5_closure(sink, arm)
    return {"sink": sink, "initial": initial, "prior": prior, "post": post, "actual_delta": actual_delta, "prior_ws": ws, "final_ws": final_ws, "ts": ts, "reg": reg, "closure": closure}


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
        assert not bits_equal((0.0, {"nested": (-0.0,)}), (0.0, {"nested": (0.0,)}))
        assert not bits_equal([0.0], (0.0,))
        growth = expected_growth(
            {"temperature_max_c": 20.0, "temperature_min_c": 10.0, "radiation_mj_m2": 16.81968},
            {"live_biomass_kg_m2": 0.04, "leaf_area_index": 0.47}, .4,
        )
        assert growth["growth_regulator"] == min(.4, growth["temperature_stress"])
        assert growth["actual_biomass_delta_kg_m2"] == (.04 + growth["potential_biomass_increment_kg_m2"] * growth["growth_regulator"]) - .04
        anchor_rows = [
            {"depth_m": .1, "root_overlap_m": .1, "pre_liquid_kg_m2": 20.0, "residual_water_m": .01, "field_capacity_m": .02},
            {"depth_m": .1, "root_overlap_m": .1, "pre_liquid_kg_m2": 20.0, "residual_water_m": .01, "field_capacity_m": .02},
        ]
        assert anchored_pmet_demand(5.0, .8, .25, 1.0, .2, anchor_rows) > 0.0
        assert anchored_pmet_demand(5.0, .8, .25, 0.0, .2, anchor_rows) == 0.0
        below = wcf_cell_projection(1.0, 0.0, .05, .0025)
        equal = wcf_cell_projection(2.5, 0.0, .05, .0025)
        above = wcf_cell_projection(5.0, 0.0, .05, .0025)
        icy = wcf_cell_projection(5.0, 4.0, .05, .0025)
        dry_ice = wcf_cell_projection(0.0, 4.0, .05, .0025)
        assert below["ra"] == .001 and below["st"] == 0.0
        assert equal["ra"] == .0025 and equal["st"] == 0.0
        assert above["ra"] == .0025 and above["st"] == .0025
        assert bits_equal(above, icy)  # I is retained independently, never a WCF front.
        assert dry_ice["l0"] == dry_ice["ra"] == dry_ice["st"] == 0.0
        roundtrip_pre, roundtrip_uptake = .1, 1e-10
        roundtrip_post = (roundtrip_pre / 1000.0 - roundtrip_uptake) * 1000.0
        assert not bits_equal(roundtrip_pre, roundtrip_post + roundtrip_uptake * 1000.0)
        assert physical_mass_close(roundtrip_pre, roundtrip_post + roundtrip_uptake * 1000.0)
        swu_rows = [
            {"depth_m": .05, "pre_liquid_kg_m2": 1.0, "residual_water_m": .0025, "porosity": .45},
            {"depth_m": .05, "pre_liquid_kg_m2": 12.0, "residual_water_m": .0025, "porosity": .45},
            {"depth_m": .05, "pre_liquid_kg_m2": 12.0, "residual_water_m": .0025, "porosity": .45},
        ]
        partial = expected_uptake(.01, .06, .25, swu_rows)
        assert partial[0][1] == 0.0 and partial[1][1] > 0.0 and partial[2] == (0.0, 0.0)
        assert expected_uptake(0.0, .06, .25, swu_rows) == [(0.0, 0.0)] * 3
        # Nonzero cap, top-saturation, and Plant transfers prove the demand
        # replay does not conflate its pre-cap anchor with the later pre-SWU view.
        stage_hour = {"hour_ordinal": 23,
                      "pre_state": {"soil": [{"liquid_kg_m2": 35.0, "ice_kg_m2": 0.0, "temperature_k": 280.0}, {"liquid_kg_m2": 30.0, "ice_kg_m2": 0.0, "temperature_k": 280.0}]},
                      "post_state": {"soil": [{"liquid_kg_m2": 33.0, "ice_kg_m2": 0.0, "temperature_k": 280.0}, {"liquid_kg_m2": 30.0, "ice_kg_m2": 0.0, "temperature_k": 280.0}]},
                      "soil_melt_kg_m2": [0.0, 0.0], "soil_freeze_kg_m2": [0.0, 0.0],
                      "transport_soil_melt_kg_m2": [0.0, 0.0], "transport_soil_freeze_kg_m2": [0.0, 0.0],
                      "edges": [
                          {"kind": "internal", "source": "NativePoreCap", "donor_layer": 1, "receiver_layer": 0, "mass_kg_m2": 10.0},
                          {"kind": "external_egress", "donor_layer": 0, "sink": "TopSaturation", "mass_kg_m2": 5.0},
                          {"kind": "external_egress", "donor_layer": 0, "sink": "Plant", "mass_kg_m2": 2.0},
                      ]}
        stage_uptake = [{"pre_liquid_kg_m2": 35.0, "actual_uptake_m": .002}, {"pre_liquid_kg_m2": 30.0, "actual_uptake_m": 0.0}]
        assert bits_equal(demand_stage_liquid([stage_hour], stage_uptake, "selfcheck"), [.03, .04])
        stage_negative = []
        for label in ("pre_state.soil", "post_state.soil", "soil_melt_kg_m2", "soil_freeze_kg_m2", "transport_soil_melt_kg_m2", "transport_soil_freeze_kg_m2"):
            bad = json.loads(json.dumps(stage_hour)); target = bad
            for key in label.split("."):
                target = target[key]
            target.pop(); stage_negative.append((label, bad))
        for label, path in (("nan-pre-temperature", ("pre_state", "soil", 0, "temperature_k")), ("nan-post-temperature", ("post_state", "soil", 0, "temperature_k")), ("nan-pre-liquid", ("pre_state", "soil", 0, "liquid_kg_m2")), ("nan-post-liquid", ("post_state", "soil", 0, "liquid_kg_m2")), ("nan-phase", ("soil_melt_kg_m2", 0))):
            bad = json.loads(json.dumps(stage_hour)); target = bad
            for key in path[:-1]: target = target[key]
            target[path[-1]] = float("nan"); stage_negative.append((label, bad))
        for label, bad in stage_negative:
            try: demand_stage_liquid([bad], stage_uptake, f"selfcheck-{label}")
            except ValueError: pass
            else: raise AssertionError(f"malformed PMET stage accepted: {label}")
        seed_state = {name: float(index) for index, name in enumerate(BIO9)}
        seed_sink = {"identity": {"utc_date": "1990-05-06"}, "next_day_seed": {"state": seed_state.copy(), "water_stress": .3, "next_date": "1990-05-07"}}
        validate_seed_continuity(seed_sink, seed_state, .3, "selfcheck")
        zero_sink = {"identity": {"utc_date": "1990-05-06"}, "next_day_seed": {"state": seed_state.copy(), "water_stress": -0.0, "next_date": "1990-05-07"}}
        try: validate_seed_continuity(zero_sink, seed_state, 0.0, "selfcheck-signed-zero")
        except ValueError: pass
        else: raise AssertionError("signed-zero Ws substitution was accepted")
        try: validate_flat_q(0.0, -0.0, "selfcheck-signed-zero")
        except ValueError: pass
        else: raise AssertionError("signed-zero Q substitution was accepted")
        for bad in ({**seed_sink, "next_day_seed": {**seed_sink["next_day_seed"], "next_date": "1990-05-08"}}, {**seed_sink, "next_day_seed": {**seed_sink["next_day_seed"], "state": {**seed_state, "root_depth_m": 99.0}}}):
            try:
                validate_seed_continuity(bad, seed_state, .3, "selfcheck-corrupt")
            except ValueError:
                pass
            else:
                raise AssertionError("corrupt day-three seed/date was accepted")
        binding = {"run_id": 7, "source_id": "source"}
        initial_sink = {"binding": binding}
        initial_source = {"mode": "MODELED_COLD_START", "binding": binding.copy(), "date": FROZEN_COLD_START_DATE, "management_sha256": FROZEN_MANAGEMENT_SHA256, "management_ofe_index": 1, "management_crop_name": "Whe_27068", "state": seed_state.copy(), "water_stress": 1.0}
        validate_initial_source(initial_sink, initial_source, seed_state, "selfcheck")
        for key, value in (("date", "1990-05-06"), ("management_sha256", "0" * 64), ("binding", {"run_id": 8, "source_id": "source"})):
            corrupt = dict(initial_source); corrupt[key] = value
            try:
                validate_initial_source(initial_sink, corrupt, seed_state, "selfcheck-corrupt")
            except ValueError:
                pass
            else:
                raise AssertionError("corrupt initial biology custody was accepted")
        try:
            require_multiple_uptake([{"actual_uptake_m": .001}], "selfcheck-corrupt")
        except ValueError:
            pass
        else:
            raise AssertionError("single-layer withdrawal was accepted")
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
        if not bits_equal(arm[0]["initial"], arm[0]["prior"]):
            raise ValueError("cold-start Bio9 must equal day-one prior bitwise")
        if not bits_equal(arm[0]["sink"]["next_day_seed"]["state"], arm[1]["sink"]["vegetation"]["prior"]):
            raise ValueError("all nine next-day seed state fields must equal next prior bitwise")
        if not bits_equal(arm[0]["sink"]["next_day_seed"]["water_stress"], arm[1]["sink"]["vegetation"]["prior_water_stress"]):
            raise ValueError("next seed Ws must equal next prior Ws bitwise")
        if not bits_equal(arm[0]["sink"]["final_state"], arm[1]["sink"]["initial_state"]):
            raise ValueError("whole-run native state is not bit-contiguous across days")
        if not bits_equal(arm[0]["sink"]["material"]["days"], arm[1]["sink"]["material"]["days"][:1]):
            raise ValueError("day-two material history does not retain exact day-one prefix")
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
    print(json.dumps({"status": "EXECUTED: structural, growth, PMET, SWU, Plant caloric, material, daily and whole-run closure predicates passed. This result does not qualify restart/fault/retry, strict reader/parser behavior, or the entire package; diagnostic copies are never acceptance evidence.", "day1_delta": limited[0]["actual_delta"], "limited_day2_delta": limited[1]["actual_delta"], "sufficient_day2_delta": sufficient[1]["actual_delta"]}, indent=2))


if __name__ == "__main__":
    main()
