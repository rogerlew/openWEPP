#!/usr/bin/env python3
"""Independent closed-schema V3 phase audit; no producer comparison runner."""
from __future__ import annotations
import copy
import math
import struct
import sys
from pathlib import Path

_DEPENDENCIES = Path(__file__).with_name("fixtures") / "dependencies"
if str(_DEPENDENCIES) not in sys.path:
    sys.path.insert(0, str(_DEPENDENCIES))
from native_b_phase_reference import LF, TF, PhaseUnsupported
import native_b_daylight_oracle as daylight

INTEGRALS = {"frost_kg_m2","sublimation_kg_m2","condensation_kg_m2","evaporation_kg_m2","melt_kg_m2","drainage_kg_m2","frost_vapor_in_j_m2","sublimation_vapor_out_j_m2","condensation_vapor_in_j_m2","evaporation_vapor_out_j_m2","drainage_enthalpy_j_m2","phase_heat_j_m2","snow_sw_j_m2","snow_lw_j_m2","snow_sensible_j_m2","litter_to_snow_j_m2"}
SNOW = {"mass_kg_m2","enthalpy_j_m2","temperature_k","thickness_m","density_kg_m3","age_days"}
COVER = {"fraction","history_kg_m2","prior_drainage_kg_m2","shape_exponent","sigma_topo_m","next_clock"}
GROUND = {"pre_state","post_state","ledger","top_litter_debit_j_m2","top_soil_credit_j_m2","internal_owner_debits_j_m2","internal_receiver_credits_j_m2","soil_melt_kg_m2","soil_freeze_kg_m2","snow_contact_out_j_m2"}
LEDGER_KEYS = {"liquid_in_kg_m2","liquid_out_kg_m2","ice_in_kg_m2","ice_out_kg_m2","rain_mass_in_kg_m2","drain_mass_out_kg_m2","liquid_energy_in_j_m2","liquid_energy_out_j_m2","ice_energy_in_j_m2","ice_energy_out_j_m2","rain_energy_in_j_m2","drain_energy_out_j_m2","vapor_energy_in_j_m2","vapor_energy_out_j_m2","litter_melt_kg_m2","litter_freeze_kg_m2","q_sw_j_m2","q_lw_j_m2","sensible_j_m2"}

# Frozen operand map for the reconstruction below.  These are receiver-side
# physical operands, never NativeDailySinkV3 daily totals.  The map is kept
# machine-readable so a result can state exactly what was rebuilt.
OPERAND_MAP = (
    ("control.request.interval_id", "1", "identity", "hourly request custody", "SC-NATIVEPARAM-001 r20"),
    ("control.clock.{start,end}_epoch_s", "s", "support", "48-clock chronology", "SC-NATIVEPARAM-001 r20"),
    ("control.clock.right_endpoint_dry_snow", "kg m-2; J m-2", "snow", "right-end receipt", "SC-NATIVEGROUND-001 r40"),
    ("wire.{pre,post}_snow", "kg m-2; J m-2", "snow", "carried state", "SC-SNOWCOVER-001 r3"),
    ("wire.ground.ledger", "kg m-2; J m-2", "litter/soil", "gross receiver fluxes", "SC-NATIVEGROUND-001 r40"),
    ("wire.ground.{pre,post}_state", "kg m-2; J m-2", "litter/soil", "carried receiver state", "SC-NATIVEGROUND-001 r40"),
    ("wire.ground.*contact*", "J m-2", "snow/litter/soil", "paired internal transfer", "SC-NATIVEGROUND-001 r40"),
    ("wire.litter_drainage", "kg m-2; J m-2", "snow->litter", "paired phase receipt", "SC-NATIVEGROUND-001 r40"),
    ("control.hydraulics + hourly edges", "m; kg m-2; J m-2", "soil", "once-only hydraulic transition", "SC-NATIVEPARAM-001 r20"),
)


def _two_sided(actual: float, expected: float, absolute: float, relative: float, label: str) -> None:
    """Require both a dimensional bound and a scale-relative magnitude bound."""
    scale=max(abs(actual), abs(expected))
    if abs(actual-expected) > absolute or (scale > absolute and abs(actual-expected) > relative*scale):
        raise PhaseUnsupported("two-sided magnitude "+label)


def _wire_operands(wire: dict) -> dict:
    """Make a no-daily-total, signed physical row from one carried clock."""
    if wire["kind"] == "phase_v3":
        c=wire["phase"]; f=c["integrals"]
        return {"pre":c["pre_snow"], "post":c["post_snow"], "endpoint":c["endpoint_receipt"],
                "frost":f["frost_kg_m2"], "sublimation":f["sublimation_kg_m2"],
                "energy_in":f["frost_vapor_in_j_m2"]+f["condensation_vapor_in_j_m2"]+f["snow_sw_j_m2"]+f["snow_lw_j_m2"]+f["snow_sensible_j_m2"]+f["litter_to_snow_j_m2"],
                "energy_out":f["sublimation_vapor_out_j_m2"]+f["evaporation_vapor_out_j_m2"]+f["drainage_enthalpy_j_m2"], "energy_scale_terms":(f["frost_vapor_in_j_m2"],f["condensation_vapor_in_j_m2"],f["snow_sw_j_m2"],f["snow_lw_j_m2"],f["snow_sensible_j_m2"],f["litter_to_snow_j_m2"],f["sublimation_vapor_out_j_m2"],f["evaporation_vapor_out_j_m2"],f["drainage_enthalpy_j_m2"]),
                "melt":f["melt_kg_m2"], "drain":f["drainage_kg_m2"], "ground":c["ground"]}
    c=wire["cold"]; f=c["snow"]
    return {"pre":c["pre_snow"], "post":c["post_snow"], "endpoint":c["endpoint_receipt"],
            "frost":f["frost_kg_m2"], "sublimation":f["sublimation_kg_m2"],
            "energy_in":f["vapor_in_j_m2"]+f["sw_j_m2"]+f["lw_j_m2"]+f["sensible_in_j_m2"]+f["contact_in_j_m2"],
            "energy_out":f["vapor_out_j_m2"], "energy_scale_terms":(f["vapor_in_j_m2"],f["sw_j_m2"],f["lw_j_m2"],f["sensible_in_j_m2"],f["contact_in_j_m2"],f["vapor_out_j_m2"]), "melt":0., "drain":0., "ground":c["ground"]}


def reconstruct_independent_daily(sink: dict, controls: list[dict], support: dict) -> dict:
    """Rebuild 48-clock snow/receiver closures from input and carried operands.

    This intentionally never reads ``phase_continuation.daily`` or either
    published residual object as an expected value.  Individual clock
    operands are legitimate observed receipts; their order, support and
    receiver state are independently checked against supplied controls.
    """
    audit_v3_sink(sink, controls, support)
    wires=sink["cold_snow"]["clocks"]
    if len(wires) != len(controls) or len(wires) != 48:
        raise PhaseUnsupported("independent clock cardinality")
    mass_residuals=[]; energy_residuals=[]; mass_scales=[]; energy_scales=[]
    drainage=[]; contacts=[]; ground_energy=[]
    for number,(wire,control) in enumerate(zip(wires,controls,strict=True)):
        o=_wire_operands(wire)
        identity=(wire["phase"] if wire["kind"]=="phase_v3" else wire["cold"])["identity"]
        clock=control["clock"]
        if identity["ordinal"] != clock["clock_ordinal"] or identity["exact_start_seconds"] != clock["start_epoch_s"] or identity["exact_end_seconds"] != clock["end_epoch_s"]:
            raise PhaseUnsupported("independent input clock support "+str(number))
        pre,post=o["pre"],o["post"]
        ep=o["endpoint"]; epm=0. if ep is None else _finite(ep.get("mass_kg_m2"),"endpoint mass")
        eph=0. if ep is None else _finite(ep.get("enthalpy_j_m2"),"endpoint heat")
        if pre is None or post is None:
            # A null-snow clock has neither a hidden flux nor a manufactured
            # state transition.  Endpoint arrival is handled by its own next
            # carried state and never netted away.
            arrival=(pre is None and post is not None and epm > 0. and eph <= 0.)
            if (not arrival and (pre is not None or post is not None)) or any(o[k] != 0. for k in ("frost","sublimation","energy_in","energy_out","melt","drain")):
                raise PhaseUnsupported("valid null-snow conservation "+str(number))
            continue
        dm=(post["mass_kg_m2"]-pre["mass_kg_m2"])-(epm+o["frost"]-o["sublimation"]-o["melt"])
        de=(post["enthalpy_j_m2"]-pre["enthalpy_j_m2"])-(eph+o["energy_in"]-o["energy_out"])
        ms=sum(abs(x) for x in (post["mass_kg_m2"],pre["mass_kg_m2"],epm,o["frost"],o["sublimation"],o["melt"]))
        es=sum(abs(x) for x in (post["enthalpy_j_m2"],pre["enthalpy_j_m2"],eph,*o["energy_scale_terms"]))
        _two_sided(dm,0.,1e-9,1e-12,"snow mass "+str(number))
        _two_sided(de,0.,1e-6,1e-12,"snow energy "+str(number))
        mass_residuals.append(dm); energy_residuals.append(de); mass_scales.append(ms); energy_scales.append(es)
        drainage.append(o["drain"]); contacts.append(o["ground"]["snow_contact_out_j_m2"])
        g=o["ground"]; ground_energy.append(g["post_state"]["litter"]["enthalpy_j_m2"]-g["pre_state"]["litter"]["enthalpy_j_m2"])
    return {"schema":"openwepp.native-phase-independent-reconstruction", "version":1,
            "operand_map":OPERAND_MAP, "mass_residual_kg_m2":ordered_binary64(mass_residuals),
            "mass_scale_kg_m2":ordered_binary64(mass_scales), "snow_energy_residual_j_m2":ordered_binary64(energy_residuals),
            "snow_energy_scale_j_m2":ordered_binary64(energy_scales), "drainage_kg_m2":ordered_binary64(drainage),
            "paired_contact_j_m2":ordered_binary64(contacts), "litter_energy_delta_j_m2":ordered_binary64(ground_energy),
            "cold_clock_count":sum(w["kind"]=="cold_v2" for w in wires), "phase_clock_count":sum(w["kind"]=="phase_v3" for w in wires)}


def verify_prearrival_receipt_carry(sinks: list[dict], controls: list[dict], support: dict,
                                    arrival_ordinal: int) -> dict:
    """Receipt/custody reconstruction up to a declared endpoint arrival.

    This deliberately verifies bare/cold published *receipts* from input and
    carried state; it makes no claim to independently numerically integrate
    the bare-ground trajectory.  Hydraulic transitions remain once-only
    receiver postings and cannot be hidden in a daily balance.
    """
    flat=[]
    for sink in sinks:
        if sink.get("version") == 3:
            audit_v3_sink(sink, controls[-48:], support)
            flat.extend(sink["cold_snow"]["clocks"])
        else:
            raise PhaseUnsupported("prearrival requires rendered V3 sink")
    rows=[]
    for wire in flat:
        candidate=wire.get("phase") if wire.get("kind")=="phase_v3" else wire.get("cold")
        if not isinstance(candidate,dict): raise PhaseUnsupported("prearrival wire")
        ordinal=candidate["identity"]["ordinal"]
        if ordinal > arrival_ordinal: continue
        if wire["kind"] != "cold_v2": raise PhaseUnsupported("phase before declared arrival")
        _audit_cold_clock(candidate, ordinal % 48, ordinal // 48)
        rows.append(candidate)
    if len(rows) != arrival_ordinal + 1:
        raise PhaseUnsupported("prearrival receipt cardinality")
    for before,after in zip(rows,rows[1:],strict=False):
        if before["post_cover"] != after["pre_cover"]:
            raise PhaseUnsupported("prearrival cover continuity")
        if before["ground"]["post_state"] != after["ground"]["pre_state"]:
            # A day/hour hydraulic transaction is permitted only if exposed by
            # its separate receipt; callers must supply that receipt rather
            # than accept an unexplained state jump.
            raise PhaseUnsupported("prearrival unexplained hydraulic edge")
    arrival=rows[-1]
    endpoint=arrival["endpoint_receipt"]
    if endpoint is None or endpoint["mass_kg_m2"] <= 0 or arrival["pre_snow"] is not None:
        raise PhaseUnsupported("prearrival endpoint custody")
    return {"arrival_ordinal":arrival_ordinal,"endpoint":endpoint,
            "post_snow":arrival["post_snow"],"post_cover":arrival["post_cover"],
            "post_ground":arrival["ground"]["post_state"],"receipt_count":len(rows),
            "claim":"input+receipt custody/conservation/caloric carry; not bare numerical trajectory"}


def verify_v2_bare_receipt_day(sink: dict, controls: list[dict], support: dict) -> dict:
    """Use the retained independent V2 fold for all 24 once-only hydraulics.

    ``v2_ground_fold`` reconstructs every hourly hydraulic edge, soil phase
    transport, contact pair, and post-state continuation from raw receipts.
    It is the canonical audit dependency for an all-bare/cold predecessor day;
    no published daily balance is an expected operand here.
    """
    try:
        clocks=daylight.check_v2_cold_sink(sink)
        daylight.validate_v2_join(controls,clocks,support)
        folded=daylight.v2_ground_fold(sink,clocks)
    except ValueError as exc:
        raise PhaseUnsupported("prearrival V2 raw receipt/hydraulic fold "+str(exc)) from exc
    if len(clocks) != 48 or any(c["pre_snow"] is not None or c["post_snow"] is not None for c in clocks):
        raise PhaseUnsupported("prearrival V2 bare clock occupancy")
    return {"clock_count":48,"hourly_hydraulic_receipt_count":24,
            "fold":folded,
            "claim":"input+raw bare receipts, caloric/closure and once-only hydraulic edges; not bare numerical trajectory"}


def anchor_thawed_initial_ground_from_input(input_wire: dict, output_state: dict) -> dict:
    """Anchor this fixture's day-zero GroundState to frozen supplied inputs.

    This is intentionally narrow: the r6 control declares dry, thawed litter
    and ten thawed soil layers.  It reconstructs its caloric state from the
    supplied seed and material parameters before any raw-receipt fold; it does
    not extrapolate a general frozen/capacity-active initializer or integrate
    the subsequent bare trajectory.
    """
    try:
        daylight.closed_v2_input_sections(input_wire,input_wire["run_binding"])
        daylight.column_state(output_state,"day0 initial ground")
    except (KeyError,ValueError) as exc:
        raise PhaseUnsupported("input initial ground schema "+str(exc)) from exc
    initial=input_wire["initial"]; seed=initial["mass_temperature_seed"]; p=initial["native_parameters"]
    if seed["litter_liquid_fraction_at_freezing"] is not None or float(seed["litter_total_water_kg_m2"]) != 0. or float(seed["litter_temperature_k"]) <= TF:
        raise PhaseUnsupported("unsupported initial litter regime")
    if (not isinstance(seed["soil_temperature_k"],list) or not isinstance(seed["soil_total_water_kg_m2"],list)
            or len(seed["soil_temperature_k"]) != 10 or len(seed["soil_total_water_kg_m2"]) != 10):
        raise PhaseUnsupported("input initial soil cardinality")
    cdry=float(p["litter_depth_m"])*float(p["litter_dry_density_kg_m3"])*float(p["litter_specific_heat_j_kg_k"])
    expected_litter={"total_water_kg_m2":0.,"liquid_kg_m2":0.,"ice_kg_m2":0.,
                     "enthalpy_j_m2":cdry*(float(seed["litter_temperature_k"])-TF),
                     "temperature_k":float(seed["litter_temperature_k"]),"capacity_state":"Free"}
    actual=output_state["litter"]
    if actual["capacity_state"] != expected_litter["capacity_state"]:
        raise PhaseUnsupported("input initial litter capacity state")
    for key,limit in (("total_water_kg_m2",1e-9),("liquid_kg_m2",1e-9),("ice_kg_m2",1e-9),("enthalpy_j_m2",1e-6),("temperature_k",1e-9)):
        if abs(float(actual[key])-expected_litter[key]) > limit:
            raise PhaseUnsupported("input initial litter "+key)
    soil=output_state["soil"]
    if len(soil) != 10: raise PhaseUnsupported("output initial soil cardinality")
    for i,(state,temperature,water) in enumerate(zip(soil,seed["soil_temperature_k"],seed["soil_total_water_kg_m2"],strict=True)):
        temperature,water=float(temperature),float(water)
        if temperature <= TF or water < 0.: raise PhaseUnsupported("unsupported initial soil regime")
        cap=float(p["soil_depth_m"][i])*(1.-float(p["soil_porosity"][i]))*float(p["soil_solid_heat_capacity_j_m3_k"][i])+4218.*water
        expected_h=LF*water+cap*(temperature-TF)
        expected={"total_water_kg_m2":water,"liquid_kg_m2":water,"ice_kg_m2":0.,"enthalpy_j_m2":expected_h,"temperature_k":temperature}
        for key,limit in (("total_water_kg_m2",1e-9),("liquid_kg_m2",1e-9),("ice_kg_m2",1e-9),("enthalpy_j_m2",1e-6),("temperature_k",1e-9)):
            if abs(float(state[key])-expected[key]) > limit:
                raise PhaseUnsupported("input initial soil[%d] %s"%(i,key))
        inverse=TF+(float(state["enthalpy_j_m2"])-LF*float(state["total_water_kg_m2"]))/cap
        if abs(inverse-float(state["temperature_k"])) > 1e-9:
            raise PhaseUnsupported("input initial soil caloric inverse "+str(i))
    inverse_litter=TF+float(actual["enthalpy_j_m2"])/cdry
    if abs(inverse_litter-float(actual["temperature_k"])) > 1e-9:
        raise PhaseUnsupported("input initial litter caloric inverse")
    return {"fixture_regime":"dry_thawed_litter_and_ten_thawed_soil_layers","litter_capacity_j_m2_k":cdry,
            "soil_layer_count":10,"claim":"input-derived initial ground caloric/material anchor; not bare numerical trajectory"}


def reconstruct_v3_whole_daily(sink: dict) -> dict:
    """Raw-receipt whole-day V3 ground/snow/combined footer reconstruction.

    A private V2-shaped adapter exposes the unchanged hourly posting grammar
    to the retained canonical full fold.  Phase drainage is inserted once as
    its separate litter receipt for that fold only; publication authority
    totals are reconstructed independently and compared after removing that
    adapter-only posting.
    """
    audit_v3_sink(sink)
    clocks=sink["cold_snow"]["clocks"]; raw=copy.deepcopy(sink); raw["version"]=2
    candidates=[w["cold"] if w["kind"]=="cold_v2" else w["phase"] for w in clocks]
    # Before any daily footer arithmetic, bind every two half-hour GroundClock
    # to its one hourly receipt and reconstruct its once-only hydraulic edge.
    # The phase callback closes its separate paired drainage receipt; it is
    # deliberately not invented as an hourly NativeGround ledger transfer.
    try:
        bridge=daylight.v2_ground_fold(sink,candidates,_phase_ground_closure)
    except ValueError as exc:
        raise PhaseUnsupported("raw whole-day clock/hour bridge "+str(exc)) from exc
    hourly=raw["diagnostics"]["hourly"]
    # Exact ordered receipt totals, before the adapter changes anything.
    auth={key:[] for key in sink["authoritative"]}
    ledger_map={"liquid_in_kg_m2":"vapor_liquid_mass_in_kg_m2","liquid_out_kg_m2":"vapor_liquid_mass_out_kg_m2","ice_in_kg_m2":"vapor_ice_mass_in_kg_m2","ice_out_kg_m2":"vapor_ice_mass_out_kg_m2","rain_mass_in_kg_m2":"rain_mass_in_kg_m2","drain_mass_out_kg_m2":"floor_drain_mass_out_kg_m2","liquid_energy_in_j_m2":"liquid_energy_in_j_m2","liquid_energy_out_j_m2":"liquid_energy_out_j_m2","ice_energy_in_j_m2":"ice_energy_in_j_m2","ice_energy_out_j_m2":"ice_energy_out_j_m2","rain_energy_in_j_m2":"rain_energy_in_j_m2","drain_energy_out_j_m2":"floor_drain_energy_out_j_m2","q_sw_j_m2":"q_sw_j_m2","q_lw_j_m2":"q_lw_j_m2","sensible_j_m2":"sensible_j_m2"}
    for receipt in sink["diagnostics"]["hourly"]:
        for source,target in ledger_map.items(): auth[target].append(float(receipt["ledger"][source]))
        for edge in receipt["edges"]:
            kind=edge["kind"]
            if kind=="internal": pairs=(("internal_debit", "donor_debit"),("internal_credit","receiver_credit"))
            elif kind=="external_ingress": pairs=(("external_ingress","receiver_credit"),)
            else: pairs=(("external_egress","donor_debit"),)
            for target,side in pairs:
                auth[target+"_mass_kg_m2"].append(float(edge[side+"_mass_kg_m2"]))
                auth[target+"_energy_j_m2"].append(float(edge[side+"_enthalpy_j_m2"]))
    for key in auth:
        if key.startswith("plant_export_"): auth[key]=[0.]
    expected_auth={key:ordered_binary64(values) for key,values in auth.items()}
    for key,value in expected_auth.items():
        if sink["authoritative"][key] != value: raise PhaseUnsupported("raw daily authoritative "+key)
    expected_diag={"gross_melt_kg_m2":ordered_binary64([float(r["ledger"]["litter_melt_kg_m2"]) for r in sink["diagnostics"]["hourly"]]+[float(x) for r in sink["diagnostics"]["hourly"] for x in r["soil_melt_kg_m2"]+r["transport_soil_melt_kg_m2"]]),
                   "gross_freeze_kg_m2":ordered_binary64([float(r["ledger"]["litter_freeze_kg_m2"]) for r in sink["diagnostics"]["hourly"]]+[float(x) for r in sink["diagnostics"]["hourly"] for x in r["soil_freeze_kg_m2"]+r["transport_soil_freeze_kg_m2"]]),
                   "vapor_energy_in_j_m2":ordered_binary64(float(r["ledger"]["vapor_energy_in_j_m2"]) for r in sink["diagnostics"]["hourly"]),"vapor_energy_out_j_m2":ordered_binary64(float(r["ledger"]["vapor_energy_out_j_m2"]) for r in sink["diagnostics"]["hourly"])}
    if any(sink["diagnostics"][k] != v for k,v in expected_diag.items()): raise PhaseUnsupported("raw daily diagnostics")
    # Separate paired drainage posting: it is ground mass/energy but not a
    # NativeGround authoritative ledger entry or a merged signed ledger term.
    phase_mass=phase_energy=0.; inward=[(0.,0.) for _ in range(24)]
    for i,wire in enumerate(clocks):
        if wire["kind"]=="phase_v3":
            receipt=wire["phase"]["litter_drainage"]
            if receipt is not None:
                dm,dh=float(receipt["mass_kg_m2"]),float(receipt["enthalpy_j_m2"]); phase_mass+=dm; phase_energy+=dh
                old_m,old_h=inward[i//2]; inward[i//2]=(old_m+dm,old_h+dh)
    ground=_canonical_v2_ground_daily(sink, clocks)
    # Snow footer reconstructed directly from every cold or phase operand.
    om=[]; oe=[]; cold=sink["cold_snow"]
    for wire in clocks:
        c=wire["cold"] if wire["kind"]=="cold_v2" else wire["phase"]
        before,after=c["pre_snow"],c["post_snow"]
        if after is None: continue
        ep=c["endpoint_receipt"]; p=0. if ep is None else float(ep["mass_kg_m2"]); hp=0. if ep is None else float(ep["enthalpy_j_m2"])
        if wire["kind"]=="cold_v2":
            f=c["snow"]; om.extend((-p,-float(f["frost_kg_m2"]),float(f["sublimation_kg_m2"]))); oe.extend((-hp,-float(f["vapor_in_j_m2"]),float(f["vapor_out_j_m2"]),-float(f["sw_j_m2"]),-float(f["lw_j_m2"]),-float(f["sensible_in_j_m2"]),-float(f["contact_in_j_m2"])))
        else:
            f=c["integrals"]; om.extend((-p,-float(f["frost_kg_m2"]),float(f["sublimation_kg_m2"]),float(f["melt_kg_m2"]))); oe.extend((-hp,-float(f["frost_vapor_in_j_m2"]),float(f["sublimation_vapor_out_j_m2"]),-float(f["condensation_vapor_in_j_m2"]),float(f["evaporation_vapor_out_j_m2"]),-float(f["snow_sw_j_m2"]),-float(f["snow_lw_j_m2"]),-float(f["snow_sensible_j_m2"]),-float(f["litter_to_snow_j_m2"]),float(f["drainage_enthalpy_j_m2"])))
    first,last=cold["initial_snow"],cold["final_snow"]; sm0,sh0=(0.,0.) if first is None else (float(first["mass_kg_m2"]),float(first["enthalpy_j_m2"])); sm1,sh1=(0.,0.) if last is None else (float(last["mass_kg_m2"]),float(last["enthalpy_j_m2"]))
    snow={"mass_kg_m2":(sm1-sm0)+ordered_binary64(om),"liquid_kg_m2":0.,"ice_kg_m2":(sm1-sm0)+ordered_binary64(om),"energy_j_m2":(sh1-sh0)+ordered_binary64(oe),"mass_scale_kg_m2":abs(sm0)+abs(sm1)+ordered_binary64(abs(v) for v in om),"liquid_scale_kg_m2":0.,"ice_scale_kg_m2":abs(sm0)+abs(sm1)+ordered_binary64(abs(v) for v in om),"energy_scale_j_m2":abs(sh0)+abs(sh1)+ordered_binary64(abs(v) for v in oe)}
    if any(cold["snow_residuals"][k] != v for k,v in snow.items()): raise PhaseUnsupported("raw snow footer")
    # Publication combines the snow receiver operand first, then the ground
    # receiver operand in chronological binary64 order.
    combined={k:ordered_binary64((snow[k],ground[k])) for k in snow}
    for key,value in combined.items():
        actual=float(cold["combined_residuals"][key])
        if key.endswith("scale_kg_m2") or key.endswith("scale_j_m2"):
            if actual != value: raise PhaseUnsupported("raw combined scale %s actual=%r expected=%r ground=%r snow=%r"%(key,actual,value,ground[key],snow[key]))
        else:
            scale=float(combined[key.replace("_kg_m2","_scale_kg_m2").replace("_j_m2","_scale_j_m2")])
            _two_sided(actual,value,1e-6 if key.endswith("j_m2") else 1e-9,1e-8,"combined "+key)
    return {"ground":ground,"snow":snow,"combined":combined,"clock_hour_bridge":bridge,"phase_drainage_kg_m2":phase_mass,"phase_drainage_enthalpy_j_m2":phase_energy}


def _ordered_sum(values):
    """Rust ``f64`` iterator/add-assignment order, not compensated summation."""
    return ordered_binary64(values)


def _renderer_inward_hour_fold(hourly_pairs):
    """Match sink 662--663 then 429--430: pair first, fold 24 tuples second."""
    total_m=total_h=0.
    for pair in hourly_pairs:
        hour_m=hour_h=0.
        for mass,enthalpy in pair:
            hour_m += float(mass); hour_h += float(enthalpy)
        total_m += hour_m; total_h += hour_h
    return total_m,total_h


def _audit_hourly_wb14_ingress(sink: dict) -> None:
    """Bind each external WB14 ingress edge to that hour's partition ingress."""
    hourly=sink["diagnostics"]["hourly"]; partitions=sink["diagnostics"]["wb14_partitions"]
    if len(hourly) != 24 or len(partitions) != 24:
        raise PhaseUnsupported("WB14 ingress hourly cardinality")
    for hour,(receipt,partition) in enumerate(zip(hourly,partitions,strict=True)):
        if receipt["hour_ordinal"] != hour or partition["hour_ordinal"] != hour:
            raise PhaseUnsupported("WB14 ingress hour custody "+str(hour))
        mass=enthalpy=0.
        for edge in receipt["edges"]:
            if edge["kind"] != "external_ingress":
                continue
            if edge.get("donor_lineage") != "native-wb14-ingress":
                raise PhaseUnsupported("WB14 ingress lineage "+str(hour))
            em=float(edge["mass_kg_m2"]); eh=float(edge["enthalpy_j_m2"])
            if (float(edge["receiver_credit_mass_kg_m2"]) != em
                    or float(edge["receiver_credit_enthalpy_j_m2"]) != eh):
                raise PhaseUnsupported("WB14 ingress gross receiver side "+str(hour))
            mass += em; enthalpy += eh
        expected_m=float(partition["ingress_kg_m2"]); expected_h=float(partition["ingress_j_m2"])
        _two_sided(mass,expected_m,1e-9,1e-8,"WB14 ingress mass "+str(hour))
        _two_sided(enthalpy,expected_h,1e-6,1e-8,"WB14 ingress enthalpy "+str(hour))


def _canonical_v2_ground_daily(sink: dict, clocks: list[dict]) -> dict:
    """Rebuild the NG40 V2 ground footer in ``reconstruct_daily_closure`` order.

    The retained V2 primitive intentionally uses ``math.fsum`` for its
    scientific reconstruction.  That is appropriate for its default V2 audit,
    but cannot serve as the strict byte-level publication oracle here: the
    producer folds the 24 hourly receipts with ordinary left-to-right binary64
    additions, groups the two contacts per hour, and adds the paired phase
    drainage only after the normal receipt scale.  Keep the two auditors
    separate so this V3 bridge cannot alter the V2 default behavior.
    """
    hourly=sink["diagnostics"]["hourly"]
    if len(hourly) != 24 or len(clocks) != 48:
        raise PhaseUnsupported("canonical ground cardinality")
    _audit_hourly_wb14_ingress(sink)
    keys=("vapor_liquid_mass_in_kg_m2","vapor_liquid_mass_out_kg_m2",
          "vapor_ice_mass_in_kg_m2","vapor_ice_mass_out_kg_m2",
          "liquid_energy_in_j_m2","liquid_energy_out_j_m2",
          "ice_energy_in_j_m2","ice_energy_out_j_m2","rain_mass_in_kg_m2",
          "rain_energy_in_j_m2","floor_drain_mass_out_kg_m2",
          "floor_drain_energy_out_j_m2","external_ingress_mass_kg_m2",
          "external_egress_mass_kg_m2","external_ingress_energy_j_m2",
          "external_egress_energy_j_m2","internal_debit_mass_kg_m2",
          "internal_credit_mass_kg_m2","internal_debit_energy_j_m2",
          "internal_credit_energy_j_m2")
    c={key:0. for key in keys}
    c.update({"q_sw_j_m2":0.,"q_lw_j_m2":0.,"sensible_j_m2":0.,
              "top_litter_debit_j_m2":0.,"top_soil_credit_j_m2":0.,
              "internal_owner_debits_j_m2":0.,"internal_receiver_credits_j_m2":0.,
              "gross_melt_kg_m2":0.,"gross_freeze_kg_m2":0.})
    ms=ls=isc=es=0.
    inward_pairs=[]
    for hour,receipt in enumerate(hourly):
        ledger=receipt["ledger"]
        mapping={"liquid_in_kg_m2":"vapor_liquid_mass_in_kg_m2","liquid_out_kg_m2":"vapor_liquid_mass_out_kg_m2",
                 "ice_in_kg_m2":"vapor_ice_mass_in_kg_m2","ice_out_kg_m2":"vapor_ice_mass_out_kg_m2",
                 "liquid_energy_in_j_m2":"liquid_energy_in_j_m2","liquid_energy_out_j_m2":"liquid_energy_out_j_m2",
                 "ice_energy_in_j_m2":"ice_energy_in_j_m2","ice_energy_out_j_m2":"ice_energy_out_j_m2",
                 "rain_mass_in_kg_m2":"rain_mass_in_kg_m2","rain_energy_in_j_m2":"rain_energy_in_j_m2",
                 "drain_mass_out_kg_m2":"floor_drain_mass_out_kg_m2","drain_energy_out_j_m2":"floor_drain_energy_out_j_m2"}
        for source,target in mapping.items(): c[target]+=float(ledger[source])
        c["q_sw_j_m2"]+=float(ledger["q_sw_j_m2"]); c["q_lw_j_m2"]+=float(ledger["q_lw_j_m2"]); c["sensible_j_m2"]+=float(ledger["sensible_j_m2"])
        c["top_litter_debit_j_m2"]+=float(receipt["top_litter_debit_j_m2"]); c["top_soil_credit_j_m2"]+=float(receipt["top_soil_credit_j_m2"])
        c["internal_owner_debits_j_m2"]+=_ordered_sum(float(x) for x in receipt["internal_owner_debits_j_m2"])
        c["internal_receiver_credits_j_m2"]+=_ordered_sum(float(x) for x in receipt["internal_receiver_credits_j_m2"])
        c["gross_melt_kg_m2"] += float(ledger["litter_melt_kg_m2"])+_ordered_sum(float(x) for x in receipt["soil_melt_kg_m2"])+_ordered_sum(float(x) for x in receipt["transport_soil_melt_kg_m2"])
        c["gross_freeze_kg_m2"] += float(ledger["litter_freeze_kg_m2"])+_ordered_sum(float(x) for x in receipt["soil_freeze_kg_m2"])+_ordered_sum(float(x) for x in receipt["transport_soil_freeze_kg_m2"])
        ms += abs(float(ledger["liquid_in_kg_m2"]))+abs(float(ledger["liquid_out_kg_m2"]))+abs(float(ledger["ice_in_kg_m2"]))+abs(float(ledger["ice_out_kg_m2"]))+abs(float(ledger["rain_mass_in_kg_m2"]))+abs(float(ledger["drain_mass_out_kg_m2"]))
        ls += abs(float(ledger["liquid_in_kg_m2"]))+abs(float(ledger["liquid_out_kg_m2"]))+abs(float(ledger["rain_mass_in_kg_m2"]))+abs(float(ledger["drain_mass_out_kg_m2"]))
        isc += abs(float(ledger["ice_in_kg_m2"]))+abs(float(ledger["ice_out_kg_m2"]))
        first,second=clocks[2*hour:2*hour+2]
        first_ground=first["cold"]["ground"] if first["kind"]=="cold_v2" else first["phase"]["ground"]
        second_ground=second["cold"]["ground"] if second["kind"]=="cold_v2" else second["phase"]["ground"]
        hour_contact_scale=abs(float(first_ground["snow_contact_out_j_m2"]))+abs(float(second_ground["snow_contact_out_j_m2"]))
        es += abs(float(ledger["q_sw_j_m2"]))+abs(float(ledger["q_lw_j_m2"]))+abs(float(ledger["sensible_j_m2"]))+abs(float(ledger["liquid_energy_in_j_m2"]))+abs(float(ledger["liquid_energy_out_j_m2"]))+abs(float(ledger["ice_energy_in_j_m2"]))+abs(float(ledger["ice_energy_out_j_m2"]))+abs(float(ledger["rain_energy_in_j_m2"]))+abs(float(ledger["drain_energy_out_j_m2"]))+abs(float(receipt["top_litter_debit_j_m2"]))+abs(float(receipt["top_soil_credit_j_m2"]))+_ordered_sum(abs(float(x)) for x in receipt["internal_owner_debits_j_m2"])+_ordered_sum(abs(float(x)) for x in receipt["internal_receiver_credits_j_m2"])+hour_contact_scale
        for edge in receipt["edges"]:
            kind=edge["kind"]; m=abs(float(edge["mass_kg_m2"])); h=abs(float(edge["enthalpy_j_m2"]))
            if kind == "external_ingress":
                c["external_ingress_mass_kg_m2"]+=float(edge["receiver_credit_mass_kg_m2"]); c["external_ingress_energy_j_m2"]+=float(edge["receiver_credit_enthalpy_j_m2"]); ms+=m; ls+=m; es+=h
            elif kind == "external_egress":
                c["external_egress_mass_kg_m2"]+=float(edge["donor_debit_mass_kg_m2"]); c["external_egress_energy_j_m2"]+=float(edge["donor_debit_enthalpy_j_m2"]); ms+=m; ls+=m; es+=h
            elif kind == "internal":
                dm=float(edge["donor_debit_mass_kg_m2"]); cm=float(edge["receiver_credit_mass_kg_m2"]); dh=float(edge["donor_debit_enthalpy_j_m2"]); ch=float(edge["receiver_credit_enthalpy_j_m2"])
                c["internal_debit_mass_kg_m2"]+=dm; c["internal_credit_mass_kg_m2"]+=cm; c["internal_debit_energy_j_m2"]+=dh; c["internal_credit_energy_j_m2"]+=ch
                ms+=abs(dm)+abs(cm); ls+=abs(dm)+abs(cm); es+=abs(dh)+abs(ch)
            else: raise PhaseUnsupported("canonical ground edge kind "+str(hour))
        hour_inward=[]
        for wire in clocks[2*hour:2*hour+2]:
            if wire["kind"] == "phase_v3":
                receipt=wire["phase"]["litter_drainage"]
                if receipt is not None:
                    dm=float(receipt["mass_kg_m2"]); dh=float(receipt["enthalpy_j_m2"])
                    hour_inward.append((dm,dh))
        inward_pairs.append(hour_inward)
    drain_m,drain_h=_renderer_inward_hour_fold(inward_pairs)
    initial,final=sink["initial_state"],sink["final_state"]
    def total(state,field): return float(state["litter"][field])+_ordered_sum(float(x[field]) for x in state["soil"])
    pre_m,post_m=total(initial,"total_water_kg_m2"),total(final,"total_water_kg_m2")
    pre_w,post_w=total(initial,"liquid_kg_m2"),total(final,"liquid_kg_m2")
    pre_i,post_i=total(initial,"ice_kg_m2"),total(final,"ice_kg_m2")
    pre_h,post_h=total(initial,"enthalpy_j_m2"),total(final,"enthalpy_j_m2")
    contact=contact_scale=0.
    for pair in range(24):
        first=float(clocks[2*pair]["cold"]["ground"]["snow_contact_out_j_m2"] if clocks[2*pair]["kind"]=="cold_v2" else clocks[2*pair]["phase"]["ground"]["snow_contact_out_j_m2"])
        second=float(clocks[2*pair+1]["cold"]["ground"]["snow_contact_out_j_m2"] if clocks[2*pair+1]["kind"]=="cold_v2" else clocks[2*pair+1]["phase"]["ground"]["snow_contact_out_j_m2"])
        contact += first+second; contact_scale += abs(first)+abs(second)
    mass=(post_m-pre_m)-c["vapor_liquid_mass_in_kg_m2"]-c["rain_mass_in_kg_m2"]-c["vapor_ice_mass_in_kg_m2"]+c["vapor_liquid_mass_out_kg_m2"]+c["vapor_ice_mass_out_kg_m2"]+c["floor_drain_mass_out_kg_m2"]-drain_m-c["external_ingress_mass_kg_m2"]+c["external_egress_mass_kg_m2"]+c["internal_debit_mass_kg_m2"]-c["internal_credit_mass_kg_m2"]
    liquid=(post_w-pre_w)-c["vapor_liquid_mass_in_kg_m2"]-c["rain_mass_in_kg_m2"]+c["vapor_liquid_mass_out_kg_m2"]+c["floor_drain_mass_out_kg_m2"]-drain_m-c["external_ingress_mass_kg_m2"]+c["external_egress_mass_kg_m2"]+c["internal_debit_mass_kg_m2"]-c["internal_credit_mass_kg_m2"]-c["gross_melt_kg_m2"]+c["gross_freeze_kg_m2"]
    ice=(post_i-pre_i)-c["vapor_ice_mass_in_kg_m2"]+c["vapor_ice_mass_out_kg_m2"]+c["gross_melt_kg_m2"]-c["gross_freeze_kg_m2"]
    energy=(post_h-pre_h)-c["q_sw_j_m2"]-c["q_lw_j_m2"]+c["sensible_j_m2"]-c["liquid_energy_in_j_m2"]-c["rain_energy_in_j_m2"]+c["liquid_energy_out_j_m2"]-c["ice_energy_in_j_m2"]+c["ice_energy_out_j_m2"]+c["floor_drain_energy_out_j_m2"]+c["top_litter_debit_j_m2"]+c["top_soil_credit_j_m2"]+c["internal_owner_debits_j_m2"]+c["internal_receiver_credits_j_m2"]-drain_h-c["external_ingress_energy_j_m2"]+c["external_egress_energy_j_m2"]+c["internal_debit_energy_j_m2"]-c["internal_credit_energy_j_m2"]+contact
    ms += abs(pre_m)+abs(post_m)+abs(drain_m); ls += abs(pre_w)+abs(post_w)+abs(c["gross_melt_kg_m2"])+abs(c["gross_freeze_kg_m2"])+abs(drain_m); isc += abs(pre_i)+abs(post_i)+abs(c["gross_melt_kg_m2"])+abs(c["gross_freeze_kg_m2"])
    endpoint_h=abs(float(initial["litter"]["enthalpy_j_m2"]))+_ordered_sum(abs(float(x["enthalpy_j_m2"])) for x in initial["soil"])+abs(float(final["litter"]["enthalpy_j_m2"]))+_ordered_sum(abs(float(x["enthalpy_j_m2"])) for x in final["soil"])
    # Match `native_daily_sink::closure`: the already hour-folded inward HD
    # is one positive, separate operand on the endpoint scale RHS.
    es += endpoint_h+abs(drain_h)
    result={"mass_kg_m2":mass,"liquid_kg_m2":liquid,"ice_kg_m2":ice,"energy_j_m2":energy,"mass_scale_kg_m2":ms,"liquid_scale_kg_m2":ls,"ice_scale_kg_m2":isc,"energy_scale_j_m2":es}
    for key,value in result.items():
        actual=float(sink["residuals"][key])
        if actual != value: raise PhaseUnsupported("canonical ground footer %s actual=%r expected=%r"%(key,actual,value))
    return result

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
            or value["next_clock"]["tile"] != identity["tile"]
            or value["next_clock"]["provider"] != identity["provider"]
            or value["next_clock"]["exact_start_seconds"] != expected_start
            or value["next_clock"]["exact_end_seconds"] != expected_start+1800):
        raise PhaseUnsupported(label+" cursor join")

def _phase_ground_closure(clock: dict) -> None:
    """Full NG40 GroundClock W/L/I/H closure with paired phase drainage.

    The only distinction from the cold GroundClock is that snow drainage is a
    separately typed litter receipt, not a NativeGround ledger drain.  It is
    therefore added exactly once to litter total water, liquid water, and
    enthalpy while every ordinary ledger and soil phase operand is still
    reconstructed independently.
    """
    ground,ledger=clock["ground"],clock["ground"]["ledger"]
    drain=clock["litter_drainage"]
    dm,dh=(0.,0.) if drain is None else (float(drain["mass_kg_m2"]),float(drain["enthalpy_j_m2"]))
    # A phase drainage receipt is not a NativeGround rain/vapor/drain ledger
    # posting.  Keeping these slots zero prevents a cancellation from hiding
    # a duplicate receiver credit.
    if ledger["rain_mass_in_kg_m2"] != 0. or ledger["rain_energy_in_j_m2"] != 0. or ledger["drain_mass_out_kg_m2"] != 0. or ledger["drain_energy_out_j_m2"] != 0.:
        raise PhaseUnsupported("phase ground misclassified drainage")
    try:
        daylight.column_state(ground["pre_state"],"phase ground pre")
        daylight.column_state(ground["post_state"],"phase ground post")
    except ValueError as exc:
        raise PhaseUnsupported("phase ground state schema "+str(exc)) from exc
    for key,size in (("internal_owner_debits_j_m2",9),("internal_receiver_credits_j_m2",9),
                     ("soil_melt_kg_m2",10),("soil_freeze_kg_m2",10)):
        if not isinstance(ground[key],list) or len(ground[key]) != size:
            raise PhaseUnsupported("phase ground vector "+key)
        for item in ground[key]: _finite(item,"phase ground "+key)
    faces=[float(ground["top_litter_debit_j_m2"]),*map(float,ground["internal_owner_debits_j_m2"])]
    if (float(ground["top_soil_credit_j_m2"]) != -faces[0]
            or any(float(c) != -f for c,f in zip(ground["internal_receiver_credits_j_m2"],faces[1:],strict=True))):
        raise PhaseUnsupported("phase ground face pairing")
    pre,post=ground["pre_state"],ground["post_state"]
    litter_pre,litter_post=pre["litter"],post["litter"]
    liquid_in=float(ledger["liquid_in_kg_m2"])-float(ledger["liquid_out_kg_m2"])
    ice_in=float(ledger["ice_in_kg_m2"])-float(ledger["ice_out_kg_m2"])
    melt,freeze=float(ledger["litter_melt_kg_m2"]),float(ledger["litter_freeze_kg_m2"])
    if melt < 0. or freeze < 0. or any(float(x) < 0. for x in [*ground["soil_melt_kg_m2"],*ground["soil_freeze_kg_m2"]]):
        raise PhaseUnsupported("phase ground negative gross phase")
    expected_total=dm+liquid_in+ice_in
    expected_liquid=dm+liquid_in+melt-freeze
    expected_ice=ice_in-melt+freeze
    if abs((float(litter_post["total_water_kg_m2"])-float(litter_pre["total_water_kg_m2"]))-expected_total)>1e-9:
        raise PhaseUnsupported("phase ground litter total-water closure")
    if abs((float(litter_post["liquid_kg_m2"])-float(litter_pre["liquid_kg_m2"]))-expected_liquid)>1e-9:
        raise PhaseUnsupported("phase ground litter liquid closure")
    if abs((float(litter_post["ice_kg_m2"])-float(litter_pre["ice_kg_m2"]))-expected_ice)>1e-9:
        raise PhaseUnsupported("phase ground litter ice closure")
    for direction in ("in","out"):
        if abs(float(ledger[f"vapor_energy_{direction}_j_m2"])-float(ledger[f"liquid_energy_{direction}_j_m2"])-float(ledger[f"ice_energy_{direction}_j_m2"]))>1e-6:
            raise PhaseUnsupported("phase ground vapor decomposition")
    de=float(post["litter"]["enthalpy_j_m2"])-float(pre["litter"]["enthalpy_j_m2"])
    rhs=(float(ledger["liquid_energy_in_j_m2"])-float(ledger["liquid_energy_out_j_m2"])
         +float(ledger["ice_energy_in_j_m2"])-float(ledger["ice_energy_out_j_m2"])
         +float(ledger["q_lw_j_m2"])+float(ledger["q_sw_j_m2"])-float(ledger["sensible_j_m2"])
         -float(ground["snow_contact_out_j_m2"])-faces[0]+dh)
    if abs(de-rhs)>1e-6: raise PhaseUnsupported("phase ground litter closure")
    for i,(before,after) in enumerate(zip(pre["soil"],post["soil"],strict=True)):
        right=faces[i+1] if i<9 else 0.
        if abs((float(after["enthalpy_j_m2"])-float(before["enthalpy_j_m2"]))-(faces[i]-right))>1e-6:
            raise PhaseUnsupported("phase ground soil closure")
        sm,sf=float(ground["soil_melt_kg_m2"][i]),float(ground["soil_freeze_kg_m2"][i])
        if abs(float(after["total_water_kg_m2"])-float(before["total_water_kg_m2"]))>1e-9:
            raise PhaseUnsupported("phase ground soil total-water closure")
        if abs((float(after["liquid_kg_m2"])-float(before["liquid_kg_m2"]))-(sm-sf))>1e-9:
            raise PhaseUnsupported("phase ground soil liquid closure")
        if abs((float(after["ice_kg_m2"])-float(before["ice_kg_m2"]))-(-sm+sf))>1e-9:
            raise PhaseUnsupported("phase ground soil ice closure")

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
    if melt < 0. or freeze < 0. or any(float(x) < 0. for x in [*ground["soil_melt_kg_m2"],*ground["soil_freeze_kg_m2"]]):
        raise PhaseUnsupported("cold ground negative gross phase")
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
    # A published receipt partitions one fixed 1800-s support.  Unlike an
    # ODE residual, this is provenance/clock identity and admits no epsilon.
    if p<0 or r<0 or p+r != 1800.: raise PhaseUnsupported("PhaseClockV3 time")
    if _finite(clock["phase_onset_elapsed_s"],"phase onset time") != p:
        raise PhaseUnsupported("PhaseClockV3 onset/prefix identity")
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
    if history["prior_drainage_next_clock_kg_m2"] != values["drainage_kg_m2"]:
        raise PhaseUnsupported("phase drainage/history pairing")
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
    return {"mass_residual":mass,"mass_scale":ordered_binary64(abs(v) for v in (clock["post_snow"]["mass_kg_m2"],clock["pre_snow"]["mass_kg_m2"],mp,values["frost_kg_m2"],values["sublimation_kg_m2"],values["melt_kg_m2"])),"energy_residual":energy,"energy_scale":ordered_binary64(abs(v) for v in (clock["post_snow"]["enthalpy_j_m2"],clock["pre_snow"]["enthalpy_j_m2"],hp,values["frost_vapor_in_j_m2"],values["sublimation_vapor_out_j_m2"],values["condensation_vapor_in_j_m2"],values["evaporation_vapor_out_j_m2"],values["snow_sw_j_m2"],values["snow_lw_j_m2"],values["snow_sensible_j_m2"],values["litter_to_snow_j_m2"],values["drainage_enthalpy_j_m2"]))}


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
