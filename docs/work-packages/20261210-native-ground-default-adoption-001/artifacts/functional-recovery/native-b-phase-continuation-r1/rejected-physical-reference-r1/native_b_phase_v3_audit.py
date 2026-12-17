#!/usr/bin/env python3
"""Independent closed-schema V3 phase audit; no producer comparison runner."""
from __future__ import annotations
import math
from native_b_phase_reference import LF, TF, PhaseUnsupported

INTEGRALS = {"frost_kg_m2","sublimation_kg_m2","condensation_kg_m2","evaporation_kg_m2","melt_kg_m2","drainage_kg_m2","frost_vapor_in_j_m2","sublimation_vapor_out_j_m2","condensation_vapor_in_j_m2","evaporation_vapor_out_j_m2","drainage_enthalpy_j_m2","phase_heat_j_m2","snow_sw_j_m2","snow_lw_j_m2","snow_sensible_j_m2","litter_to_snow_j_m2"}

def _finite(v, label):
    if type(v) not in (int,float) or not math.isfinite(v): raise PhaseUnsupported(label)
    return float(v)

def audit_phase_clock(clock: dict) -> dict:
    required={"identity","request_interval_id","thermal_interval_id","cover_proposal_id","phase_onset_elapsed_s","prefix_elapsed_s","remainder_elapsed_s","pre_snow","onset_snow","post_snow","integrals","litter_drainage","age_history","ground","radiation","endpoint_receipt","pre_cover","post_cover"}
    if set(clock) != required: raise PhaseUnsupported("PhaseClockV3 closed schema")
    p,r=_finite(clock["prefix_elapsed_s"],"prefix time"),_finite(clock["remainder_elapsed_s"],"remainder time")
    if p<0 or r<0 or abs(p+r-1800.)>1e-9: raise PhaseUnsupported("PhaseClockV3 time")
    identity=clock["identity"]
    if not isinstance(identity,dict) or set(identity)!={"tile","provider","ordinal","exact_start_seconds","exact_end_seconds"}: raise PhaseUnsupported("ClockIdentity schema")
    if any(type(identity[k]) is not int for k in identity) or identity["exact_end_seconds"]-identity["exact_start_seconds"]!=1800: raise PhaseUnsupported("ClockIdentity bounds")
    onset=clock["onset_snow"]
    if onset["enthalpy_j_m2"] != 0. or onset["temperature_k"] != TF: raise PhaseUnsupported("V3 H0 onset")
    values=clock["integrals"]
    if set(values)!=INTEGRALS: raise PhaseUnsupported("PhaseIntegralsV3 schema")
    for k,v in values.items():
        x=_finite(v,k)
        if k.endswith("kg_m2") or "vapor" in k or k in {"drainage_enthalpy_j_m2","phase_heat_j_m2"}:
            if k not in {"snow_sw_j_m2","snow_lw_j_m2","snow_sensible_j_m2","litter_to_snow_j_m2"} and x<0: raise PhaseUnsupported("negative gross "+k)
    if abs(values["melt_kg_m2"]+values["condensation_kg_m2"]-values["evaporation_kg_m2"]-values["drainage_kg_m2"])>1e-9: raise PhaseUnsupported("V3 mass identity")
    if abs(values["drainage_enthalpy_j_m2"]-LF*values["drainage_kg_m2"])>1e-6: raise PhaseUnsupported("V3 drainage energy")
    receipt=clock["litter_drainage"]
    if values["drainage_kg_m2"]==0 and receipt is not None: raise PhaseUnsupported("zero drainage receipt")
    if values["drainage_kg_m2"]>0 and (receipt is None or receipt["mass_kg_m2"]!=values["drainage_kg_m2"] or receipt["enthalpy_j_m2"]!=values["drainage_enthalpy_j_m2"]): raise PhaseUnsupported("paired drainage receipt")
    history=clock["age_history"]
    receipts=history.get("history_receipts") if isinstance(history,dict) else None
    kinds=[] if receipts is None else [x.get("kind") for x in receipts]
    if kinds != sorted(kinds, key=lambda x: {"frost":0,"condensation":1}.get(x,2)) or len(set(kinds))!=len(kinds) or any(x not in {"frost","condensation"} for x in kinds): raise PhaseUnsupported("history receipt order")
    ground=clock["ground"]
    if not isinstance(ground,dict) or ground.get("snow_contact_out_j_m2") != values["litter_to_snow_j_m2"]: raise PhaseUnsupported("ground contact receiver")
    radiation=clock["radiation"]
    if radiation is not None and (not isinstance(radiation,dict) or radiation.get("identity") != identity): raise PhaseUnsupported("radiation custody")
    endpoint=clock["endpoint_receipt"]
    mp,hp=(0.,0.) if endpoint is None else (_finite(endpoint.get("mass_kg_m2"),"endpoint mass"),_finite(endpoint.get("enthalpy_j_m2"),"endpoint H"))
    mass=(clock["post_snow"]["mass_kg_m2"]-clock["pre_snow"]["mass_kg_m2"])-(mp+values["frost_kg_m2"]-values["sublimation_kg_m2"]-values["melt_kg_m2"])
    energy=(clock["post_snow"]["enthalpy_j_m2"]-clock["pre_snow"]["enthalpy_j_m2"])-(hp+values["frost_vapor_in_j_m2"]-values["sublimation_vapor_out_j_m2"]+values["condensation_vapor_in_j_m2"]-values["evaporation_vapor_out_j_m2"]+values["snow_sw_j_m2"]+values["snow_lw_j_m2"]+values["snow_sensible_j_m2"]+values["litter_to_snow_j_m2"]-values["drainage_enthalpy_j_m2"])
    return {"mass_residual":mass,"mass_scale":sum(abs(v) for v in (clock["post_snow"]["mass_kg_m2"],clock["pre_snow"]["mass_kg_m2"],mp,values["frost_kg_m2"],values["sublimation_kg_m2"],values["melt_kg_m2"])),"energy_residual":energy,"energy_scale":sum(abs(v) for v in (clock["post_snow"]["enthalpy_j_m2"],clock["pre_snow"]["enthalpy_j_m2"],hp,values["frost_vapor_in_j_m2"],values["sublimation_vapor_out_j_m2"],values["condensation_vapor_in_j_m2"],values["evaporation_vapor_out_j_m2"],values["snow_sw_j_m2"],values["snow_lw_j_m2"],values["snow_sensible_j_m2"],values["litter_to_snow_j_m2"],values["drainage_enthalpy_j_m2"]))}


def audit_v3_sink(sink: dict) -> list[dict]:
    """Header/identity/custody/daily-gross audit; legacy V2 bytes are not parsed here."""
    if sink.get("schema") != "openwepp.native-daily-sink" or sink.get("version") != 3:
        raise PhaseUnsupported("NativeDailySinkV3 header")
    cold, continuation = sink.get("cold_snow"), sink.get("phase_continuation")
    if not isinstance(cold, dict) or not isinstance(continuation, dict):
        raise PhaseUnsupported("NativeDailySinkV3 phase sections")
    clocks, ids = cold.get("clocks"), continuation.get("phase_clocks")
    if not isinstance(clocks, list) or len(clocks) != 48 or not isinstance(ids, list) or not 1 <= len(ids) <= 48:
        raise PhaseUnsupported("V3 clock cardinality")
    phase=[]
    for wire in clocks:
        if not isinstance(wire, dict) or set(wire) != {"kind", "phase"} and set(wire) != {"kind", "cold"}:
            raise PhaseUnsupported("ClockV3 discriminant")
        if wire["kind"] == "phase_v3": phase.append(wire["phase"])
        elif wire["kind"] != "cold_v2": raise PhaseUnsupported("ClockV3 kind")
    if [x["identity"] for x in phase] != ids:
        raise PhaseUnsupported("phase clock identity/order custody")
    rows=[audit_phase_clock(x) for x in phase]
    daily=continuation.get("daily")
    if not isinstance(daily,dict) or daily.get("phase_clock_ids") != ids: raise PhaseUnsupported("PhaseDailyV3 identity")
    for key in ("frost_kg_m2","sublimation_kg_m2","condensation_kg_m2","evaporation_kg_m2","melt_kg_m2","drainage_kg_m2","drainage_enthalpy_j_m2","phase_heat_j_m2","frost_vapor_in_j_m2","sublimation_vapor_out_j_m2","condensation_vapor_in_j_m2","evaporation_vapor_out_j_m2","snow_sw_j_m2","snow_lw_j_m2","snow_sensible_j_m2","litter_to_snow_j_m2"):
        expected=sum(x["integrals"][key] for x in phase)
        if daily.get(key) != expected: raise PhaseUnsupported("daily ordered gross "+key)
    if daily.get("mass_residual_kg_m2") != sum(x["mass_residual"] for x in rows) or daily.get("snow_energy_residual_j_m2") != sum(x["energy_residual"] for x in rows): raise PhaseUnsupported("daily residual reconstruction")
    if daily.get("mass_scale_kg_m2") != sum(x["mass_scale"] for x in rows) or daily.get("snow_energy_scale_j_m2") != sum(x["energy_scale"] for x in rows): raise PhaseUnsupported("daily residual scales")
    return rows
