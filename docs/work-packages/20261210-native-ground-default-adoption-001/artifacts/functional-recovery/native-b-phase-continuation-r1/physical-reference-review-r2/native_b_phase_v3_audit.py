#!/usr/bin/env python3
"""Independent closed-schema V3 phase audit; no producer comparison runner."""
from __future__ import annotations
import math
import struct
from native_b_phase_reference import LF, TF, PhaseUnsupported

INTEGRALS = {"frost_kg_m2","sublimation_kg_m2","condensation_kg_m2","evaporation_kg_m2","melt_kg_m2","drainage_kg_m2","frost_vapor_in_j_m2","sublimation_vapor_out_j_m2","condensation_vapor_in_j_m2","evaporation_vapor_out_j_m2","drainage_enthalpy_j_m2","phase_heat_j_m2","snow_sw_j_m2","snow_lw_j_m2","snow_sensible_j_m2","litter_to_snow_j_m2"}
SNOW = {"mass_kg_m2","enthalpy_j_m2","temperature_k","thickness_m","density_kg_m3","age_days"}
COVER = {"fraction","history_kg_m2","prior_drainage_kg_m2","shape_exponent","sigma_topo_m","next_clock"}
GROUND = {"pre_state","post_state","ledger","top_litter_debit_j_m2","top_soil_credit_j_m2","internal_owner_debits_j_m2","internal_receiver_credits_j_m2","soil_melt_kg_m2","soil_freeze_kg_m2","snow_contact_out_j_m2"}
LEDGER_KEYS = {"liquid_in_kg_m2","liquid_out_kg_m2","ice_in_kg_m2","ice_out_kg_m2","rain_mass_in_kg_m2","drain_mass_out_kg_m2","liquid_energy_in_j_m2","liquid_energy_out_j_m2","ice_energy_in_j_m2","ice_energy_out_j_m2","rain_energy_in_j_m2","drain_energy_out_j_m2","vapor_energy_in_j_m2","vapor_energy_out_j_m2","litter_melt_kg_m2","litter_freeze_kg_m2","q_sw_j_m2","q_lw_j_m2","sensible_j_m2"}

def ordered_binary64(values):
    """Explicit left-to-right binary64 fold; never compensated aggregation."""
    total=0.0
    for value in values:
        total=struct.unpack(">d",struct.pack(">d",total+float(value)))[0]
    return total

def _finite(v, label):
    if type(v) not in (int,float) or not math.isfinite(v): raise PhaseUnsupported(label)
    return float(v)

def _identity(value, label):
    expected={"tile","provider","ordinal","exact_start_seconds","exact_end_seconds"}
    if not isinstance(value,dict) or set(value) != expected or any(type(value[k]) is not int or value[k] < 0 for k in expected):
        raise PhaseUnsupported(label)
    if value["exact_end_seconds"]-value["exact_start_seconds"] != 1800:
        raise PhaseUnsupported(label+" support")

def _snow(value, label, onset=False):
    if not isinstance(value,dict) or set(value) != SNOW: raise PhaseUnsupported(label+" schema")
    values={k:_finite(v,label+" "+k) for k,v in value.items()}
    if not (values["mass_kg_m2"] > 0 and values["thickness_m"] > 0 and values["density_kg_m3"] > 0 and values["age_days"] >= 0):
        raise PhaseUnsupported(label+" domain")
    if onset:
        if values["enthalpy_j_m2"] != 0. or values["temperature_k"] != TF: raise PhaseUnsupported(label+" H0")
    elif values["enthalpy_j_m2"] < 0:
        if not values["temperature_k"] < TF: raise PhaseUnsupported(label+" cold")
    elif values["enthalpy_j_m2"] == 0:
        if values["temperature_k"] != TF: raise PhaseUnsupported(label+" isothermal")
    else: raise PhaseUnsupported(label+" superheated")

def _cover(value, identity, label):
    if not isinstance(value,dict) or set(value) != COVER: raise PhaseUnsupported(label+" schema")
    for key in COVER-{"next_clock"}: _finite(value[key],label+" "+key)
    if not (0 <= value["fraction"] <= 1 and value["history_kg_m2"] >= 0 and value["prior_drainage_kg_m2"] >= 0 and value["shape_exponent"] > 0 and value["sigma_topo_m"] >= 0): raise PhaseUnsupported(label+" domain")
    _identity(value["next_clock"],label+" cursor")
    if value["next_clock"]["ordinal"] != identity["ordinal"]+1 or value["next_clock"]["exact_start_seconds"] != identity["exact_end_seconds"]: raise PhaseUnsupported(label+" cursor join")

def audit_phase_clock(clock: dict) -> dict:
    required={"identity","request_interval_id","thermal_interval_id","cover_proposal_id","phase_onset_elapsed_s","prefix_elapsed_s","remainder_elapsed_s","pre_snow","onset_snow","post_snow","integrals","litter_drainage","age_history","ground","radiation","endpoint_receipt","pre_cover","post_cover"}
    if set(clock) != required: raise PhaseUnsupported("PhaseClockV3 closed schema")
    p,r=_finite(clock["prefix_elapsed_s"],"prefix time"),_finite(clock["remainder_elapsed_s"],"remainder time")
    if p<0 or r<0 or abs(p+r-1800.)>1e-9: raise PhaseUnsupported("PhaseClockV3 time")
    identity=clock["identity"]; _identity(identity,"ClockIdentity")
    for key in ("request_interval_id","thermal_interval_id","cover_proposal_id"):
        if type(clock[key]) is not int or clock[key] < 0: raise PhaseUnsupported(key)
    _snow(clock["pre_snow"],"pre snow"); _snow(clock["onset_snow"],"onset snow",True); _snow(clock["post_snow"],"post snow")
    _cover(clock["pre_cover"],identity,"pre cover"); _cover(clock["post_cover"],identity,"post cover")
    values=clock["integrals"]
    if set(values)!=INTEGRALS: raise PhaseUnsupported("PhaseIntegralsV3 schema")
    for k,v in values.items():
        x=_finite(v,k)
        if k.endswith("kg_m2") or "vapor" in k or k in {"drainage_enthalpy_j_m2","phase_heat_j_m2"}:
            if k not in {"snow_sw_j_m2","snow_lw_j_m2","snow_sensible_j_m2","litter_to_snow_j_m2"} and x<0: raise PhaseUnsupported("negative gross "+k)
    remainder=clock["remainder_elapsed_s"]
    drainage=clock["litter_drainage"]
    if remainder > 0.0:
        if not (values["melt_kg_m2"] > 0.0 and values["drainage_kg_m2"] > 0.0 and values["drainage_enthalpy_j_m2"] == LF*values["drainage_kg_m2"]):
            raise PhaseUnsupported("NG40 positive remainder drainage")
        if not isinstance(drainage,dict) or drainage.get("mass_kg_m2") != values["drainage_kg_m2"] or drainage.get("enthalpy_j_m2") != values["drainage_enthalpy_j_m2"]:
            raise PhaseUnsupported("NG40 drainage receipt")
    elif drainage is not None or values["drainage_kg_m2"] != 0.0 or values["drainage_enthalpy_j_m2"] != 0.0:
        raise PhaseUnsupported("NG40 exact-end drainage")
    if abs(values["melt_kg_m2"]+values["condensation_kg_m2"]-values["evaporation_kg_m2"]-values["drainage_kg_m2"])>1e-9: raise PhaseUnsupported("V3 mass identity")
    if abs(values["drainage_enthalpy_j_m2"]-LF*values["drainage_kg_m2"])>1e-6: raise PhaseUnsupported("V3 drainage energy")
    receipt=clock["litter_drainage"]
    if values["drainage_kg_m2"]==0 and receipt is not None: raise PhaseUnsupported("zero drainage receipt")
    if values["drainage_kg_m2"]>0 and (not isinstance(receipt,dict) or set(receipt)!={"receiver_id","mass_kg_m2","enthalpy_j_m2"} or receipt["receiver_id"]!="litter" or receipt["mass_kg_m2"]!=values["drainage_kg_m2"] or receipt["enthalpy_j_m2"]!=values["drainage_enthalpy_j_m2"]): raise PhaseUnsupported("paired drainage receipt")
    history=clock["age_history"]
    if not isinstance(history,dict) or set(history)!={"pre_age_days","onset_age_days","post_age_days","history_receipts","prior_drainage_next_clock_kg_m2"}: raise PhaseUnsupported("age history schema")
    for key in ("pre_age_days","onset_age_days","post_age_days","prior_drainage_next_clock_kg_m2"):
        if _finite(history[key],"age history "+key) < 0: raise PhaseUnsupported("age history domain")
    receipts=history["history_receipts"]
    if not isinstance(receipts,list) or len(receipts)>2: raise PhaseUnsupported("history receipt cardinality")
    kinds=[] if receipts is None else [x.get("kind") for x in receipts]
    if kinds != sorted(kinds, key=lambda x: {"frost":0,"condensation":1}.get(x,2)) or len(set(kinds))!=len(kinds) or any(x not in {"frost","condensation"} for x in kinds): raise PhaseUnsupported("history receipt order")
    for item in receipts:
        expected={"kind","run_id","tile","provider","clock_ordinal","receipt_id","mass_kg_m2"}
        if not isinstance(item,dict) or set(item)!=expected or any(type(item[k]) is not int or item[k] < 0 for k in ("run_id","tile","provider","clock_ordinal")) or _finite(item["mass_kg_m2"],"history mass") <= 0:
            raise PhaseUnsupported("history receipt schema")
        if item["tile"] != identity["tile"] or item["provider"] != identity["provider"] or item["clock_ordinal"] != identity["ordinal"] or item["receipt_id"] != f"phase-history:{item['run_id']}:{item['tile']}:{item['provider']}:{item['clock_ordinal']}:{item['kind']}":
            raise PhaseUnsupported("history receipt custody")
    ground=clock["ground"]
    if not isinstance(ground,dict) or set(ground) != GROUND or ground["snow_contact_out_j_m2"] != values["litter_to_snow_j_m2"]: raise PhaseUnsupported("ground contact receiver")
    # NG40 snow drainage is the paired PhaseClock receipt above.  It is not
    # rain, vapor, or an outbound NativeGroundLedger drain posting.
    ledger=ground["ledger"]
    if not isinstance(ledger,dict) or set(ledger) != LEDGER_KEYS:
        raise PhaseUnsupported("GroundClock ledger schema")
    for key,value in ledger.items(): _finite(value,"ground ledger "+key)
    radiation=clock["radiation"]
    if radiation is not None:
        required={"raw_basis_sha256","latitude_deg","longitude_deg","utc_year","utc_day_of_year","hour_start_epoch_s","daylight_clock_mask","effective_cosine","hourly_sw_w_m2","clock_sw_w_m2","lw_down_w_m2","carried_fraction"}
        if not isinstance(radiation,dict) or set(radiation)!=required: raise PhaseUnsupported("radiation custody schema")
        if radiation["hour_start_epoch_s"] != 3600*(identity["exact_start_seconds"]//3600): raise PhaseUnsupported("radiation clock join")
    endpoint=clock["endpoint_receipt"]
    mp,hp=(0.,0.) if endpoint is None else (_finite(endpoint.get("mass_kg_m2"),"endpoint mass"),_finite(endpoint.get("enthalpy_j_m2"),"endpoint H"))
    mass=(clock["post_snow"]["mass_kg_m2"]-clock["pre_snow"]["mass_kg_m2"])-(mp+values["frost_kg_m2"]-values["sublimation_kg_m2"]-values["melt_kg_m2"])
    energy=(clock["post_snow"]["enthalpy_j_m2"]-clock["pre_snow"]["enthalpy_j_m2"])-(hp+values["frost_vapor_in_j_m2"]-values["sublimation_vapor_out_j_m2"]+values["condensation_vapor_in_j_m2"]-values["evaporation_vapor_out_j_m2"]+values["snow_sw_j_m2"]+values["snow_lw_j_m2"]+values["snow_sensible_j_m2"]+values["litter_to_snow_j_m2"]-values["drainage_enthalpy_j_m2"])
    if abs(mass)>1e-9 or abs(energy)>1e-6: raise PhaseUnsupported("V3 independent closure")
    return {"mass_residual":mass,"mass_scale":sum(abs(v) for v in (clock["post_snow"]["mass_kg_m2"],clock["pre_snow"]["mass_kg_m2"],mp,values["frost_kg_m2"],values["sublimation_kg_m2"],values["melt_kg_m2"])),"energy_residual":energy,"energy_scale":sum(abs(v) for v in (clock["post_snow"]["enthalpy_j_m2"],clock["pre_snow"]["enthalpy_j_m2"],hp,values["frost_vapor_in_j_m2"],values["sublimation_vapor_out_j_m2"],values["condensation_vapor_in_j_m2"],values["evaporation_vapor_out_j_m2"],values["snow_sw_j_m2"],values["snow_lw_j_m2"],values["snow_sensible_j_m2"],values["litter_to_snow_j_m2"],values["drainage_enthalpy_j_m2"]))}


def audit_v3_sink(sink: dict) -> list[dict]:
    """Header/identity/custody/daily-gross audit; legacy V2 bytes are not parsed here."""
    required_top={"schema","version","sink_id","identity","binding","initial_state","final_state","requests","rain_receipts","plant_free","authoritative","residuals","diagnostics","cold_snow","phase_continuation"}
    if set(sink) != required_top or sink.get("schema") != "openwepp.native-daily-sink" or sink.get("version") != 3:
        raise PhaseUnsupported("NativeDailySinkV3 header")
    cold, continuation = sink.get("cold_snow"), sink.get("phase_continuation")
    if not isinstance(cold, dict) or not isinstance(continuation, dict):
        raise PhaseUnsupported("NativeDailySinkV3 phase sections")
    if set(cold) != {"control","raw_basis_sha256","initial_snow","final_snow","initial_cover","final_cover","clocks","snow_residuals","combined_residuals"} or set(continuation) != {"phase_clocks","daily"}: raise PhaseUnsupported("V3 inherited closed sections")
    clocks, ids = cold.get("clocks"), continuation.get("phase_clocks")
    if not isinstance(clocks, list) or len(clocks) != 48 or not isinstance(ids, list) or not 1 <= len(ids) <= 48:
        raise PhaseUnsupported("V3 clock cardinality")
    phase=[]
    for wire in clocks:
        if not isinstance(wire, dict) or (wire.get("kind") == "phase_v3" and set(wire) != {"kind", "phase"}) or (wire.get("kind") == "cold_v2" and set(wire) != {"kind", "cold"}):
            raise PhaseUnsupported("ClockV3 discriminant")
        if wire["kind"] == "phase_v3": phase.append(wire["phase"])
        elif wire["kind"] != "cold_v2": raise PhaseUnsupported("ClockV3 kind")
    if [x["identity"] for x in phase] != ids:
        raise PhaseUnsupported("phase clock identity/order custody")
    rows=[audit_phase_clock(x) for x in phase]
    daily=continuation.get("daily")
    if not isinstance(daily,dict) or daily.get("phase_clock_ids") != ids: raise PhaseUnsupported("PhaseDailyV3 identity")
    expected_daily={"phase_clock_ids",*INTEGRALS,"mass_residual_kg_m2","mass_scale_kg_m2","snow_energy_residual_j_m2","snow_energy_scale_j_m2"}
    if set(daily) != expected_daily: raise PhaseUnsupported("PhaseDailyV3 closed schema")
    for key in expected_daily-{"phase_clock_ids"}: _finite(daily[key],"daily "+key)
    for key in ("frost_kg_m2","sublimation_kg_m2","condensation_kg_m2","evaporation_kg_m2","melt_kg_m2","drainage_kg_m2","drainage_enthalpy_j_m2","phase_heat_j_m2","frost_vapor_in_j_m2","sublimation_vapor_out_j_m2","condensation_vapor_in_j_m2","evaporation_vapor_out_j_m2","snow_sw_j_m2","snow_lw_j_m2","snow_sensible_j_m2","litter_to_snow_j_m2"):
        expected=ordered_binary64(x["integrals"][key] for x in phase)
        if daily.get(key) != expected: raise PhaseUnsupported("daily ordered gross "+key)
    if daily.get("mass_residual_kg_m2") != ordered_binary64(x["mass_residual"] for x in rows) or daily.get("snow_energy_residual_j_m2") != ordered_binary64(x["energy_residual"] for x in rows): raise PhaseUnsupported("daily residual reconstruction")
    if daily.get("mass_scale_kg_m2") != ordered_binary64(x["mass_scale"] for x in rows) or daily.get("snow_energy_scale_j_m2") != ordered_binary64(x["energy_scale"] for x in rows): raise PhaseUnsupported("daily residual scales")
    return rows
