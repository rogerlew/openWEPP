#!/usr/bin/env python3
"""Independent closed-schema V3 phase audit; no producer comparison runner."""
from __future__ import annotations
import math
import struct
from native_b_phase_reference import LF, TF, PhaseUnsupported
import native_b_daylight_oracle as daylight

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

def _cover(value, identity, label, post):
    if not isinstance(value,dict) or set(value) != COVER: raise PhaseUnsupported(label+" schema")
    for key in COVER-{"next_clock"}: _finite(value[key],label+" "+key)
    if not (0 <= value["fraction"] <= 1 and value["history_kg_m2"] >= 0 and value["prior_drainage_kg_m2"] >= 0 and value["shape_exponent"] > 0 and value["sigma_topo_m"] >= 0): raise PhaseUnsupported(label+" domain")
    _identity(value["next_clock"],label+" cursor")
    expected_ordinal=identity["ordinal"]+(1 if post else 0)
    expected_start=identity["exact_end_seconds"] if post else identity["exact_start_seconds"]
    if (value["next_clock"]["ordinal"] != expected_ordinal
            or value["next_clock"]["exact_start_seconds"] != expected_start
            or value["next_clock"]["exact_end_seconds"] != expected_start+1800):
        raise PhaseUnsupported(label+" cursor join")

def _phase_ground_closure(clock: dict) -> None:
    """Independent NG40 GroundClock closure; drainage remains a paired phase receipt."""
    ground,ledger=clock["ground"],clock["ground"]["ledger"]
    drain=clock["litter_drainage"]
    dm,dh=(0.,0.) if drain is None else (float(drain["mass_kg_m2"]),float(drain["enthalpy_j_m2"]))
    # A phase drainage receipt is not a NativeGround rain/vapor/drain ledger
    # posting.  Keeping these slots zero prevents a cancellation from hiding
    # a duplicate receiver credit.
    if ledger["rain_mass_in_kg_m2"] != 0. or ledger["rain_energy_in_j_m2"] != 0. or ledger["drain_mass_out_kg_m2"] != 0. or ledger["drain_energy_out_j_m2"] != 0.:
        raise PhaseUnsupported("phase ground misclassified drainage")
    faces=[float(ground["top_litter_debit_j_m2"]),*map(float,ground["internal_owner_debits_j_m2"])]
    if (float(ground["top_soil_credit_j_m2"]) != -faces[0]
            or any(float(c) != -f for c,f in zip(ground["internal_receiver_credits_j_m2"],faces[1:],strict=True))):
        raise PhaseUnsupported("phase ground face pairing")
    pre,post=ground["pre_state"],ground["post_state"]
    dw=float(post["litter"]["liquid_kg_m2"])-float(pre["litter"]["liquid_kg_m2"])
    if abs(dw-(dm+float(ledger["liquid_in_kg_m2"])-float(ledger["liquid_out_kg_m2"])))>1e-9:
        raise PhaseUnsupported("phase ground water closure")
    de=float(post["litter"]["enthalpy_j_m2"])-float(pre["litter"]["enthalpy_j_m2"])
    rhs=(float(ledger["q_lw_j_m2"])+float(ledger["q_sw_j_m2"])-float(ledger["sensible_j_m2"])
         +float(ledger["vapor_energy_in_j_m2"])-float(ledger["vapor_energy_out_j_m2"])
         -float(ground["snow_contact_out_j_m2"])-faces[0]+dh)
    if abs(de-rhs)>1e-6: raise PhaseUnsupported("phase ground litter closure")
    for i,(before,after) in enumerate(zip(pre["soil"],post["soil"],strict=True)):
        right=faces[i+1] if i<9 else 0.
        if abs((float(after["enthalpy_j_m2"])-float(before["enthalpy_j_m2"]))-(faces[i]-right))>1e-6:
            raise PhaseUnsupported("phase ground soil closure")

def _cold_ground_closure(ground: dict) -> None:
    """Retained NG37 GroundClock W/H and all conductive-face reconstruction."""
    pre,post,ledger=ground["pre_state"],ground["post_state"],ground["ledger"]
    faces=[float(ground["top_litter_debit_j_m2"]),*map(float,ground["internal_owner_debits_j_m2"])]
    if float(ground["top_soil_credit_j_m2"]) != -faces[0] or any(float(c)!=-f for c,f in zip(ground["internal_receiver_credits_j_m2"],faces[1:],strict=True)):
        raise PhaseUnsupported("cold ground face pairing")
    litter_pre,litter_post=pre["litter"],post["litter"]
    water=(float(ledger["liquid_in_kg_m2"])-float(ledger["liquid_out_kg_m2"])+float(ledger["ice_in_kg_m2"])-float(ledger["ice_out_kg_m2"])+float(ledger["rain_mass_in_kg_m2"])-float(ledger["drain_mass_out_kg_m2"]))
    if abs((float(litter_post["total_water_kg_m2"])-float(litter_pre["total_water_kg_m2"]))-water)>1e-9: raise PhaseUnsupported("cold ground litter water closure")
    melt,freeze=float(ledger["litter_melt_kg_m2"]),float(ledger["litter_freeze_kg_m2"])
    liquid=(float(ledger["liquid_in_kg_m2"])-float(ledger["liquid_out_kg_m2"])+float(ledger["rain_mass_in_kg_m2"])-float(ledger["drain_mass_out_kg_m2"])+melt-freeze)
    ice=float(ledger["ice_in_kg_m2"])-float(ledger["ice_out_kg_m2"])-melt+freeze
    if abs((float(litter_post["liquid_kg_m2"])-float(litter_pre["liquid_kg_m2"]))-liquid)>1e-9: raise PhaseUnsupported("cold ground litter liquid closure")
    if abs((float(litter_post["ice_kg_m2"])-float(litter_pre["ice_kg_m2"]))-ice)>1e-9: raise PhaseUnsupported("cold ground litter ice closure")
    energy=(float(ledger["liquid_energy_in_j_m2"])-float(ledger["liquid_energy_out_j_m2"])+float(ledger["ice_energy_in_j_m2"])-float(ledger["ice_energy_out_j_m2"])+float(ledger["rain_energy_in_j_m2"])-float(ledger["drain_energy_out_j_m2"])+float(ledger["q_sw_j_m2"])+float(ledger["q_lw_j_m2"])-float(ledger["sensible_j_m2"])-float(ground["snow_contact_out_j_m2"])-faces[0])
    if abs((float(litter_post["enthalpy_j_m2"])-float(litter_pre["enthalpy_j_m2"]))-energy)>1e-6: raise PhaseUnsupported("cold ground litter energy closure")
    for i,(before,after) in enumerate(zip(pre["soil"],post["soil"],strict=True)):
        right=faces[i+1] if i<9 else 0.
        if abs((float(after["enthalpy_j_m2"])-float(before["enthalpy_j_m2"]))-(faces[i]-right))>1e-6: raise PhaseUnsupported("cold ground soil closure")
        sm,sf=float(ground["soil_melt_kg_m2"][i]),float(ground["soil_freeze_kg_m2"][i])
        if abs((float(after["liquid_kg_m2"])-float(before["liquid_kg_m2"]))-(sm-sf))>1e-9: raise PhaseUnsupported("cold ground soil liquid closure")
        if abs((float(after["ice_kg_m2"])-float(before["ice_kg_m2"]))-(-sm+sf))>1e-9: raise PhaseUnsupported("cold ground soil ice closure")

def audit_phase_clock(clock: dict) -> dict:
    required={"identity","request_interval_id","thermal_interval_id","cover_proposal_id","phase_onset_elapsed_s","prefix_elapsed_s","remainder_elapsed_s","pre_snow","onset_snow","post_snow","integrals","litter_drainage","age_history","ground","radiation","endpoint_receipt","pre_cover","post_cover"}
    if set(clock) != required: raise PhaseUnsupported("PhaseClockV3 closed schema")
    p,r=_finite(clock["prefix_elapsed_s"],"prefix time"),_finite(clock["remainder_elapsed_s"],"remainder time")
    if p<0 or r<0 or abs(p+r-1800.)>1e-9: raise PhaseUnsupported("PhaseClockV3 time")
    identity=clock["identity"]; _identity(identity,"ClockIdentity")
    for key in ("request_interval_id","thermal_interval_id","cover_proposal_id"):
        if type(clock[key]) is not int or clock[key] < 0: raise PhaseUnsupported(key)
    _snow(clock["pre_snow"],"pre snow"); _snow(clock["onset_snow"],"onset snow",True); _snow(clock["post_snow"],"post snow")
    _cover(clock["pre_cover"],identity,"pre cover",False); _cover(clock["post_cover"],identity,"post cover",True)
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
    _phase_ground_closure(clock)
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


def _v3_inherited_top(sink: dict, cold: dict) -> None:
    """Admit the unchanged V2 envelope without treating phase rows as V2.

    A mixed V3 clock set cannot be fabricated into V2 physical rows.  The
    projection therefore retains every inherited top-level value verbatim but
    uses V2's explicit ``GRAMMAR_ONLY`` cold mode with null top snow solely to
    prevent the V2 cold-state validator from interpreting V3-only phase rows.
    V3 initial/final snow and phase rows are admitted independently below.
    """
    inherited={"schema","version","sink_id","identity","binding","initial_state","final_state","requests","rain_receipts","plant_free","authoritative","residuals","diagnostics","cold_snow"}
    if set(sink)-{"phase_continuation"} != inherited:
        raise PhaseUnsupported("V3 inherited top schema")
    try:
        # Validate the actual V3-only top snow/cover values before projecting
        # their cold-only V2 representation away.
        if cold["initial_snow"] is not None: _snow(cold["initial_snow"],"V3.initial_snow")
        if cold["final_snow"] is not None: _snow(cold["final_snow"],"V3.final_snow")
        for name in ("initial_cover","final_cover"):
            cover=daylight.require_keys(cold[name],daylight.COVER_KEYS,"V3."+name)
            daylight.require_keys(cover["next_clock"],{"tile","provider","ordinal","exact_start_seconds","exact_end_seconds"},"V3."+name+".cursor")
        projection={key:sink[key] for key in inherited}
        projection["version"]=2
        projection["cold_snow"]={**cold,"control":"GRAMMAR_ONLY","initial_snow":None,"final_snow":None}
        daylight.validate_v2_sink_wire(projection)
    except ValueError as exc:
        raise PhaseUnsupported("V3 inherited wire "+str(exc)) from exc


def _v3_input_joins(sink: dict, cold: dict, controls: list[dict], support: dict) -> None:
    """Binding/clock/request/proposal custody before any V3 reconstruction."""
    if not isinstance(controls,list) or len(controls)!=48 or not isinstance(support,dict):
        raise PhaseUnsupported("V3 input join support")
    try:
        if daylight.binding(sink["binding"],"V3 join binding") != controls[0]["binding"]:
            raise ValueError("binding")
    except (ValueError,KeyError,IndexError) as exc:
        raise PhaseUnsupported("V3 input binding join") from exc
    raw=support.get("raw_basis",{}).get("sha256")
    if cold["raw_basis_sha256"] != raw:
        raise PhaseUnsupported("V3 raw basis join")
    for ordinal,(wire,control) in enumerate(zip(cold["clocks"],controls)):
        if control.get("binding") != sink["binding"]:
            raise PhaseUnsupported("V3 input clock binding "+str(ordinal))
        candidate=wire["phase"] if wire["kind"]=="phase_v3" else wire["cold"]
        clock=control["clock"]
        expected={"tile":0,"provider":0,"ordinal":clock["clock_ordinal"],"exact_start_seconds":clock["start_epoch_s"],"exact_end_seconds":clock["end_epoch_s"]}
        if (candidate.get("identity") != expected or candidate.get("request_interval_id") != control["request"]["interval_id"]
                or candidate.get("thermal_interval_id") != clock["thermal_interval_id"]
                or candidate.get("cover_proposal_id") != clock["cover_proposal_id"]
                or candidate.get("endpoint_receipt") != clock["right_endpoint_dry_snow"]):
            raise PhaseUnsupported("V3 input clock join "+str(ordinal))


def _audit_cold_clock(clock: dict, number: int, day_ordinal: int) -> None:
    """Exact retained-V2 per-clock admission, usable beside V3 phase rows."""
    try:
        clock=daylight.require_keys(clock,daylight.CLOCK_KEYS,f"retained cold[{number}]")
        identity=daylight.require_keys(clock["identity"],{"tile","provider","ordinal","exact_start_seconds","exact_end_seconds"},f"retained cold[{number}].identity")
        if (identity["ordinal"] != 48*day_ordinal+number or identity["exact_end_seconds"]-identity["exact_start_seconds"] != 1800):
            raise ValueError("chronology")
        before,after=daylight.snow_state(clock["pre_snow"],f"retained cold[{number}].pre_snow"),daylight.snow_state(clock["post_snow"],f"retained cold[{number}].post_snow")
        daylight.require_keys(clock["pre_cover"],daylight.COVER_KEYS,f"retained cold[{number}].pre_cover")
        daylight.require_keys(clock["post_cover"],daylight.COVER_KEYS,f"retained cold[{number}].post_cover")
        ground=daylight.require_keys(clock["ground"],daylight.GROUND_KEYS,f"retained cold[{number}].ground")
        flux=daylight.require_keys(clock["snow"],daylight.SNOW_FLUX_KEYS,f"retained cold[{number}].snow")
        daylight.column_state(ground["pre_state"],f"retained cold[{number}].ground.pre")
        daylight.column_state(ground["post_state"],f"retained cold[{number}].ground.post")
        daylight.finite_closed(ground["ledger"],daylight.LEDGER_KEYS,f"retained cold[{number}].ground.ledger")
        _cold_ground_closure(ground)
        for key,length in (("internal_owner_debits_j_m2",9),("internal_receiver_credits_j_m2",9),("soil_melt_kg_m2",10),("soil_freeze_kg_m2",10)):
            if not isinstance(ground[key],list) or len(ground[key]) != length: raise ValueError("ground vector cardinality")
            for item in ground[key]: daylight.num(item,"retained ground vector")
        for key in ("top_litter_debit_j_m2","top_soil_credit_j_m2","snow_contact_out_j_m2"): daylight.num(ground[key],"retained ground scalar")
        if any(not isinstance(flux[key],(int,float)) or not math.isfinite(flux[key]) for key in daylight.SNOW_FLUX_KEYS): raise ValueError("snow finite")
        if any(flux[key] < 0. for key in ("frost_kg_m2","sublimation_kg_m2","vapor_in_j_m2","vapor_out_j_m2")): raise ValueError("gross vapor")
        if flux["contact_in_j_m2"] != ground["snow_contact_out_j_m2"]: raise ValueError("paired contact")
        if flux["sw_j_m2"] < 0. or ground["ledger"]["q_sw_j_m2"] < 0.: raise ValueError("negative SW")
        if before is None and (flux["sw_j_m2"] != 0. or clock["radiation"] is not None): raise ValueError("absent snow radiation")
        if before is not None and clock["radiation"] is None: raise ValueError("occupied snow radiation")
        if before is not None:
            if after is None: raise ValueError("unsupported disappearance")
            receipt=clock["endpoint_receipt"]; p=0. if receipt is None else receipt["mass_kg_m2"]; hp=0. if receipt is None else receipt["enthalpy_j_m2"]
            mass,energy=daylight.snow_closure(before["mass_kg_m2"],after["mass_kg_m2"],p,flux["frost_kg_m2"],flux["sublimation_kg_m2"],before["enthalpy_j_m2"],after["enthalpy_j_m2"],hp,flux["vapor_in_j_m2"],flux["vapor_out_j_m2"],flux["sw_j_m2"],flux["lw_j_m2"],flux["sensible_in_j_m2"],flux["contact_in_j_m2"])
            if abs(mass)>1e-9 or abs(energy)>1e-6: raise ValueError("independent snow closure")
    except ValueError as exc:
        raise PhaseUnsupported("retained cold_v2 body "+str(exc)) from exc


def audit_v3_sink(sink: dict, controls: list[dict] | None = None, support: dict | None = None) -> list[dict]:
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
    _v3_inherited_top(sink,cold)
    phase=[]; variants=[]; day_ordinal=sink["identity"].get("day_ordinal")
    if type(day_ordinal) is not int or day_ordinal < 0: raise PhaseUnsupported("V3 day ordinal")
    for number,wire in enumerate(clocks):
        if not isinstance(wire, dict) or (wire.get("kind") == "phase_v3" and set(wire) != {"kind", "phase"}) or (wire.get("kind") == "cold_v2" and set(wire) != {"kind", "cold"}):
            raise PhaseUnsupported("ClockV3 discriminant")
        if wire["kind"] == "phase_v3":
            phase.append(wire["phase"]); variants.append(wire["phase"])
        elif wire["kind"] == "cold_v2":
            _audit_cold_clock(wire["cold"],number,day_ordinal); variants.append(wire["cold"])
        else: raise PhaseUnsupported("ClockV3 kind")
    if [x["identity"] for x in phase] != ids:
        raise PhaseUnsupported("phase clock identity/order custody")
    if (controls is None) != (support is None):
        raise PhaseUnsupported("V3 input join arguments")
    if controls is not None:
        _v3_input_joins(sink,cold,controls,support)
    for previous,current in zip(variants,variants[1:],strict=False):
        if previous["post_snow"] != current["pre_snow"] or previous["post_cover"] != current["pre_cover"]:
            raise PhaseUnsupported("V3 cross-variant continuity")
    if (cold["initial_snow"] != variants[0]["pre_snow"] or cold["initial_cover"] != variants[0]["pre_cover"]
            or cold["final_snow"] != variants[-1]["post_snow"] or cold["final_cover"] != variants[-1]["post_cover"]):
        raise PhaseUnsupported("V3 cold top endpoints")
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
