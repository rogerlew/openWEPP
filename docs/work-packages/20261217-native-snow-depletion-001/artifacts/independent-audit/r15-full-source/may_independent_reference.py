#!/usr/bin/env python3
"""Input-only independent May continuation through its first unsupported boundary.

The bare prefix is calculated by ``bare_prefix_reference.py``.  This driver
does not inspect a Direct/CLI result and does not seed from a published state:
it folds the input right-end receipt once, carries its own thermal column, and
constructs the solar geometry from the run binding and site input.
"""
from __future__ import annotations
import hashlib
import importlib.util
import json
import math
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path
import numpy as np

HERE = Path(__file__).resolve().parent
PRIOR = HERE.parents[2] / "20261217-native-phase-publication-001" / "artifacts" / "independent-audit"
DEPS = PRIOR / "fixtures" / "dependencies"
sys.path.insert(0, str(DEPS))
spec = importlib.util.spec_from_file_location("may_frozen_phase_reference", PRIOR / "native_b_phase_reference.py")
phase = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = phase
assert spec.loader is not None
spec.loader.exec_module(phase)
import native_b_daylight_oracle as daylight
import native_b_daylight_optics as optics

RAW = "183f15509eda4952613d377a93127a96303adf705a2f19119168a27374cf82d7"

def sha(path): return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def solar_context(control, initial, support):
    """NOAA quadrature from immutable input, with no produced radiation wire."""
    binding, site = control["binding"], support["site"]
    epoch = datetime.strptime(binding["epoch_utc"], "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)
    start = int(control["clock"]["start_epoch_s"])
    hour_start = 3600 * (start // 3600)
    lat, lon = math.radians(float(site["latitude_deg"])), float(site["longitude_deg"])
    def samples(rate):
        values=[]
        for i in range(3600 * rate):
            t=epoch + timedelta(seconds=hour_start+(i+.5)/rate)
            minute=t.hour*60.+t.minute+t.second/60.+t.microsecond/6e7
            div=366. if t.year%4==0 and (t.year%100!=0 or t.year%400==0) else 365.
            gamma=2.*math.pi/div*(t.timetuple().tm_yday-1.+(minute/60.-12.)/24.)
            eq=229.18*(.000075+.001868*math.cos(gamma)-.032077*math.sin(gamma)-.014615*math.cos(2*gamma)-.040849*math.sin(2*gamma))
            dec=(.006918-.399912*math.cos(gamma)+.070257*math.sin(gamma)-.006758*math.cos(2*gamma)+.000907*math.sin(2*gamma)-.002697*math.cos(3*gamma)+.00148*math.sin(3*gamma))
            angle=((minute+eq+4.*(lon-360.))/4.-180.)*math.pi/180.
            values.append(math.sin(lat)*math.sin(dec)+math.cos(lat)*math.cos(dec)*math.cos(angle))
        positive=[x>0. for x in values]
        denom=math.fsum(max(0.,x) for x in values)
        return (math.fsum(max(0.,x)**2 for x in values)/denom if denom else 0., positive)
    m4,p4=samples(4); m16,p16=samples(16)
    mask=(any(p16[:3600*8]),any(p16[3600*8:]))
    if abs(m4-m16)>1e-8 or mask != (any(p4[:1800*4]),any(p4[1800*4:])): raise phase.PhaseUnsupported("input solar quadrature refinement")
    f=control["request"]["forcing"]
    hourly=tuple(float(f[k]) for k in ("sw_direct_vis_w_m2","sw_diffuse_vis_w_m2","sw_direct_nir_w_m2","sw_diffuse_nir_w_m2"))
    return hourly,mask,(1. if m16==0. else m16)

def hydraulic_no_flow(input_wire, control, carry):
    """Input-derived INV001/INV017 branch, checked each physical clock."""
    forcing=control["request"]["forcing"]; root=control["day"]["root_demand"]; sub=input_wire["hydraulics"]["subsurface"]
    if (float(root["withdrawal_m"]) != 0. or float(root["transpiration_m"]) != 0. or sub["drain_enabled"] is not False or float(sub["drainage_capacity_m"]) != 0.):
        raise phase.PhaseUnsupported("hydraulic root/drain no-flow support")
    if any(float(forcing[k]) != 0. for k in ("rain_kg_m2_s","ground_snow_kg_m2")):
        raise phase.PhaseUnsupported("hydraulic ingress input")
    layers=[]
    for layer, soil in zip(input_wire["hydraulics"]["layers"], carry.column["soil"], strict=True):
        d=float(layer["depth_m"]); w=float(soil["total_water_kg_m2"]); residual=float(layer["residual_theta_1"])*d
        fc=float(layer["field_capacity_m"]); upper=float(layer["upper_limit_m"])
        ra=min(w/1000.,residual); storage=w/1000.-ra; fca=fc+residual-ra; ula=upper+residual-ra
        if not (float(layer["coca_1"]) == 1. and float(layer["frozen_water_m"]) == 0. and storage <= fca and fca <= ula):
            raise phase.PhaseUnsupported("hydraulic no-flow support")
        if max(storage-fca,0.) != 0. or fca < 0. or float(soil.get("ice_kg_m2",0.)) != 0.: raise phase.PhaseUnsupported("hydraulic INV001/017 thermal phase")
        layers.append({"water_kg_m2":w,"residual_m":residual,"storage_m":storage,"field_capacity_available_m":fca,"upper_limit_available_m":ula,"percolation_excess_m":max(storage-fca,0.),"frozen_water_m":float(layer["frozen_water_m"])})
    return {"hour_interval_id":control["request"]["interval_id"],"root_withdrawal_m":float(root["withdrawal_m"]),"root_transpiration_m":float(root["transpiration_m"]),"drain_enabled":sub["drain_enabled"],"drainage_capacity_m":float(sub["drainage_capacity_m"]),"rain_kg_m2_s":float(forcing["rain_kg_m2_s"]),"ground_snow_kg_m2":float(forcing["ground_snow_kg_m2"]),"layers":layers}

def cold_receiver_closure(initial, base_mass):
    """Independent NG40 correction including retained litter SW coordinate 34."""
    pre_mass,pre_h=base_mass+float(initial[0]),float(initial[1])
    pre_litter,pre_soil=float(initial[2]),initial[3:13].copy()
    def closure(y):
        mass=(base_mass+float(y[0]))-pre_mass-float(y[13])+float(y[14])
        energy=float(y[1])-pre_h-float(y[15])+float(y[16])-float(y[33])-float(y[17])-float(y[19])-float(y[21])
        # 34 is litter SW, retained separately from snow SW coordinate 33.
        litter=float(y[2])-pre_litter-float(y[18])-float(y[34])-float(y[20])+float(y[21])+float(y[22])
        faces=y[22:32]
        soil=np.asarray([float(y[3+i])-float(pre_soil[i])-float(faces[i])+(float(faces[i+1]) if i<9 else 0.) for i in range(10)])
        return np.r_[mass,energy,litter,soil],np.asarray((1e-9,*([1e-6]*12)))
    return closure

def full_clock_closure(initial, base_mass, terminal, endpoint_mass, endpoint_h, *, phase_tail=False):
    """Direct initial-to-post-endpoint reconstruction; P/H stay alias-separated."""
    post=terminal.copy(); post[0]+=endpoint_mass; post[1]+=endpoint_h
    d=post-initial; faces=terminal[22:32]
    melt=float(terminal[phase.MELT]) if phase_tail else 0.
    cond_h=float(terminal[phase.COND_H]) if phase_tail else 0.
    evap_h=float(terminal[phase.EVAP_H]) if phase_tail else 0.
    drain=float(terminal[phase.DRAIN]) if phase_tail else 0.
    mass=(base_mass+post[0])-(base_mass+initial[0])-endpoint_mass-float(terminal[13])+float(terminal[14])+melt
    energy=d[1]-endpoint_h-float(terminal[15])+float(terminal[16])-cond_h+evap_h-float(terminal[33])-float(terminal[17])-float(terminal[19])-float(terminal[21])+phase.LF*drain
    litter_cond_h=float(terminal[phase.LITTER_COND_H]) if phase_tail else 0.
    litter_evap_h=float(terminal[phase.LITTER_EVAP_H]) if phase_tail else 0.
    litter=d[2]-float(terminal[18])-float(terminal[34])-float(terminal[20])+float(terminal[21])+float(faces[0])-phase.LF*drain-litter_cond_h+litter_evap_h
    soil=[d[3+i]-float(faces[i])+(float(faces[i+1]) if i<9 else 0.) for i in range(10)]
    residuals=[mass,energy,litter,*soil]
    tolerances=[1e-9,*([1e-6]*12)]
    scales=[abs(base_mass+initial[0])+abs(base_mass+post[0])+abs(endpoint_mass)+abs(terminal[13])+abs(terminal[14])+abs(melt),abs(initial[1])+abs(post[1])+abs(endpoint_h)+sum(abs(float(terminal[i])) for i in (15,16,33,17,19,21))+abs(cond_h)+abs(evap_h)+abs(phase.LF*drain),abs(initial[2])+abs(post[2])+sum(abs(float(terminal[i])) for i in (18,34,20,21))+abs(litter_cond_h)+abs(litter_evap_h)+abs(phase.LF*drain),*[(abs(initial[3+i])+abs(post[3+i])+abs(faces[i])+(abs(faces[i+1]) if i<9 else 0.)) for i in range(10)]]
    if phase_tail:
        water=(float(post[phase.LITTER_WATER])-float(initial[phase.LITTER_WATER])-drain-float(terminal[phase.LITTER_COND])+float(terminal[phase.LITTER_EVAP]))
        residuals.append(water); tolerances.append(1e-9)
        scales.append(abs(float(initial[phase.LITTER_WATER]))+abs(float(post[phase.LITTER_WATER]))+abs(drain)+abs(float(terminal[phase.LITTER_COND]))+abs(float(terminal[phase.LITTER_EVAP])))
    operands={"endpoint_mass_kg_m2":endpoint_mass,"endpoint_enthalpy_j_m2":endpoint_h,"frost_kg_m2":float(terminal[13]),"sublimation_kg_m2":float(terminal[14]),"frost_vapor_j_m2":float(terminal[15]),"sublimation_vapor_j_m2":float(terminal[16]),"snow_sw_j_m2":float(terminal[33]),"snow_lw_j_m2":float(terminal[17]),"snow_sensible_j_m2":float(terminal[19]),"contact_j_m2":float(terminal[21])}
    return {"residuals":residuals,"tolerances":tolerances,"receiver_uncancelled_scales":scales,"operands":operands,"post_state":post.tolist()}

def outcome_record(outcome, current, pre, control):
    """Retain raw independent state, event time, and closure by physical clock."""
    record={"ordinal":int(control["clock"]["clock_ordinal"]),"outcome":type(outcome).__name__,"pre":pre,
            "endpoint_receipt":control["clock"]["right_endpoint_dry_snow"]}
    endpoint_mass,endpoint_h=phase._endpoint_receipt(control)
    if isinstance(outcome,phase.PhaseCandidate):
        result=outcome.result
        liquid_start=np.zeros(phase.PHASE_SIZE); liquid_start[:phase.BASE]=result.prefix; liquid_start[0]=pre["absolute_snow_mass_kg_m2"]-float(result.initial_cold[0])+float(result.prefix[0]
        )
        liquid_start[phase.COND:]=0.
        liquid_start[phase.LITTER_WATER]=float(result.prefix_wet[phase.WET_COLD_WATER])
        # These three closures have distinct supports.  Prefix is the cold
        # H<0 evolution to the localized H=0 event; remainder is only the
        # isothermal liquid tail; full-clock is their receiver-wise sum.
        prefix_residuals,prefix_tolerances=cold_receiver_closure(result.initial_cold,current.base_ice_mass)(result.prefix)
        prefix_scales=[abs(current.base_ice_mass+result.initial_cold[0])+abs(current.base_ice_mass+result.prefix[0])+abs(result.prefix[13])+abs(result.prefix[14]),abs(result.initial_cold[1])+abs(result.prefix[1])+sum(abs(x) for x in result.prefix[[15,16,33,17,19,21]]),abs(result.initial_cold[2])+abs(result.prefix[2])+sum(abs(x) for x in result.prefix[[18,34,20,21,22]]),*[(abs(result.initial_cold[3+i])+abs(result.prefix[3+i])+abs(result.prefix[22+i])+(abs(result.prefix[23+i]) if i<9 else 0.)) for i in range(10)]]
        remainder=phase.phase_closure(liquid_start,result.final)
        remainder_scales=[abs(liquid_start[0])+abs(result.final[0])+abs(result.final[phase.MELT]),abs(liquid_start[1])+abs(result.final[1])+sum(abs(x) for x in result.final[15:22]),abs(liquid_start[2])+abs(result.final[2])+sum(abs(x) for x in result.final[[18,34,20,21,42,43,44,45]]),*[(abs(liquid_start[3+i])+abs(result.final[3+i])+abs(result.final[22+i])+(abs(result.final[23+i]) if i<9 else 0.)) for i in range(10)],abs(liquid_start[phase.LITTER_WATER])+abs(result.final[phase.LITTER_WATER])+abs(result.final[phase.DRAIN])+abs(result.final[phase.LITTER_COND])+abs(result.final[phase.LITTER_EVAP])]
        full_initial=np.zeros(phase.PHASE_SIZE); full_initial[:phase.BASE]=current.cold; full_initial[phase.LITTER_WATER]=current.litter_water_kg_m2
        full_terminal=result.final.copy(); full_terminal[0]-=current.base_ice_mass
        full=full_clock_closure(full_initial,current.base_ice_mass,full_terminal,endpoint_mass,endpoint_h,phase_tail=True)
        if any(abs(r)>t for r,t in zip(full["residuals"],full["tolerances"],strict=True)): raise phase.PhaseUnsupported("full phase clock closure")
        next_cold=result.final[:phase.BASE].copy(); next_base=float(result.final[0]); next_cold[0]=0.; drainage=float(result.drainage_mass); history=phase.phase_history(control,result)
        record.update({"phase_onset_elapsed_s":float(result.prefix_elapsed_s),"remainder_elapsed_s":float(result.remainder_elapsed_s),
                       "prefix_cold":result.prefix.tolist(),"final_phase":result.final.tolist(),"integrals":phase.phase_integrals(result.final),
                       "prefix_closure":{"residuals":prefix_residuals.tolist(),"tolerances":prefix_tolerances.tolist()},"prefix_receiver_uncancelled_scales":prefix_scales,
                       "remainder_closure":remainder,"remainder_receiver_uncancelled_scales":remainder_scales,
                       "full_clock_closure":full})
    elif isinstance(outcome,phase.ColdComplete):
        next_cold=outcome.cold.copy(); next_base=float(outcome.base_ice_mass); drainage=0.; history=phase.clock_history(control,float(next_cold[13]),0.)
        residuals,tolerances=cold_receiver_closure(current.cold,current.base_ice_mass)(next_cold)
        # Uncancelled operand scales retain every state/flux contributor.
        record["final_cold"]=next_cold.tolist()
        record["closure"]={"residuals":residuals.tolist(),"tolerances":tolerances.tolist()}
        record["closure_scales"]={"mass_kg_m2":abs(current.base_ice_mass+current.cold[0])+abs(next_base+next_cold[0])+abs(next_cold[13])+abs(next_cold[14]),"energy_j_m2":abs(current.cold[1])+abs(next_cold[1])+sum(abs(x) for x in next_cold[15:35]),"litter_j_m2":abs(current.cold[2])+abs(next_cold[2])+sum(abs(x) for x in next_cold[18:23]),"soil_face_j_m2":sum(abs(x) for x in next_cold[22:32]),"receiver_uncancelled_scales":[abs(current.base_ice_mass+current.cold[0])+abs(next_base+next_cold[0])+abs(next_cold[13])+abs(next_cold[14]),abs(current.cold[1])+abs(next_cold[1])+sum(abs(x) for x in next_cold[[15,16,33,17,19,21]]),abs(current.cold[2])+abs(next_cold[2])+sum(abs(x) for x in next_cold[[18,34,20,21,22]]),*[(abs(current.cold[3+i])+abs(next_cold[3+i])+abs(next_cold[22+i])+(abs(next_cold[23+i]) if i<9 else 0.)) for i in range(10)] ]}
        if outcome.wet_closure is not None: record["wet_closure"]=outcome.wet_closure
    else: raise phase.PhaseUnsupported("unrecordable outcome")
    next_cold[0]+=endpoint_mass; next_cold[1]+=endpoint_h
    post_mass=next_base+next_cold[0]
    post_cover=phase.phase_cover_complete(current.cover,pre["absolute_snow_mass_kg_m2"],endpoint_mass,post_mass,current.prior_drainage_kg_m2,drainage,history)
    record["post"]={"absolute_snow_mass_kg_m2":post_mass,"snow_enthalpy_j_m2":float(next_cold[1]),"cover":post_cover,"prior_drainage_next_clock_kg_m2":drainage,"history_receipts":list(history)}
    if isinstance(outcome,phase.ColdComplete):
        full=full_clock_closure(current.cold,current.base_ice_mass,outcome.cold,endpoint_mass,endpoint_h)
        if any(abs(r)>t for r,t in zip(full["residuals"],full["tolerances"],strict=True)): raise phase.PhaseUnsupported("full cold clock closure")
        record["full_clock_closure"]=full
    return record

def compare_arms(coarse, fine):
    """Per-clock comparison; report the first frozen-tolerance breach, never a terminal-only claim."""
    a,b=coarse["rows"],fine["rows"]
    report=[]; first=None
    for left,right in zip(a,b,strict=True):
        item={"ordinal":left["ordinal"],"outcome_match":left["outcome"]==right["outcome"],"pre_mass_delta_kg_m2":left["pre"]["absolute_snow_mass_kg_m2"]-right["pre"]["absolute_snow_mass_kg_m2"],"pre_heat_delta_j_m2":left["pre"]["snow_enthalpy_j_m2"]-right["pre"]["snow_enthalpy_j_m2"],"history_delta_kg_m2":left["pre"]["history_kg_m2"]-right["pre"]["history_kg_m2"],"post_mass_delta_kg_m2":left["post"]["absolute_snow_mass_kg_m2"]-right["post"]["absolute_snow_mass_kg_m2"],"post_heat_delta_j_m2":left["post"]["snow_enthalpy_j_m2"]-right["post"]["snow_enthalpy_j_m2"],"post_cover_fraction_delta":left["post"]["cover"]["fraction"]-right["post"]["cover"]["fraction"],"post_history_delta_kg_m2":left["post"]["cover"]["history_kg_m2"]-right["post"]["cover"]["history_kg_m2"]}
        if left["outcome"] == right["outcome"] == "PhaseCandidate":
            item["event_time_delta_s"]=left["phase_onset_elapsed_s"]-right["phase_onset_elapsed_s"]
            x=np.asarray(left["final_phase"])-np.asarray(right["final_phase"])
            item["phase_mass_max_delta_kg_m2"]=float(np.max(np.abs(x[[0,13,14,35,36,37,38,41,42,43]])))
            item["phase_energy_max_delta_j_m2"]=float(np.max(np.abs(x[[*range(1,13),*range(15,35),39,40,44,45]])))
        report.append(item)
        breach=(not item["outcome_match"] or abs(item["pre_mass_delta_kg_m2"])>1e-9 or abs(item["pre_heat_delta_j_m2"])>1e-6 or abs(item["history_delta_kg_m2"])>1e-9 or abs(item["post_mass_delta_kg_m2"])>1e-9 or abs(item["post_heat_delta_j_m2"])>1e-6 or abs(item["post_cover_fraction_delta"])>1e-12 or abs(item["post_history_delta_kg_m2"])>1e-9 or abs(item.get("event_time_delta_s",0.))>1e-6 or item.get("phase_mass_max_delta_kg_m2",0.)>1e-9 or item.get("phase_energy_max_delta_j_m2",0.)>1e-6)
        if breach and first is None: first=item
    return {"rows":report,"first_frozen_tolerance_breach":first}

def classify_incomplete(results):
    """Only the independently reconstructed below-support material exit is a support gap."""
    details=[]
    for arm in results.values():
        pre=arm.get("attempt_prestate"); message=arm.get("message","")
        if not isinstance(pre,dict) or "cold material/cover domain" not in message:
            return "REFERENCE_FAILURE",details
        mass=float(pre["absolute_snow_mass_kg_m2"]); fraction=float(pre["cover_fraction"])
        if not (mass>0. and fraction>0.): return "REFERENCE_FAILURE",details
        covered=mass/fraction
        details.append({"covered_mass_kg_m2":covered,"support_upper_kg_m2":4.0})
        if not covered < 4.0: return "REFERENCE_FAILURE",details
    return "SUPPORT_GAP_CONFIRMED",details

def closure_folds(rows):
    """Independent clock, hourly, and running-prefix receiver folds (14 slots)."""
    running=np.zeros(14); hours=[]; clock_records=[]
    for row in rows:
        closure=row["full_clock_closure"]; scales=closure["receiver_uncancelled_scales"]
        residuals=np.asarray(closure["residuals"],float); tolerances=np.asarray(closure["tolerances"],float); scale=np.asarray(scales,float)
        if residuals.size==13: residuals=np.r_[residuals,0.]; tolerances=np.r_[tolerances,1e-9]; scale=np.r_[scale,0.]
        running+=residuals
        item={"ordinal":row["ordinal"],"residuals":residuals.tolist(),"tolerances":tolerances.tolist(),"uncancelled_scales":scale.tolist(),"prefix_residuals":running.tolist()}
        clock_records.append(item)
        if row["ordinal"]%2==1 or row is rows[-1]:
            group=clock_records[-2:] if row["ordinal"]%2==1 else clock_records[-1:]
            hours.append({"hour_interval":row["ordinal"]//2,"clock_ordinals":[x["ordinal"] for x in group],"residuals":np.sum([x["residuals"] for x in group],axis=0).tolist(),"uncancelled_scales":np.sum([x["uncancelled_scales"] for x in group],axis=0).tolist(),"prefix_residuals":running.tolist()})
    return {"clock":clock_records,"hourly":hours}

def run(control_path, thermal_path, bare_path):
    wire=json.loads(Path(control_path).read_text())
    bare=json.loads(Path(bare_path).read_text())
    thermal=Path(thermal_path)
    raw=optics.ASSET
    if sha(control_path) != bare["input_sha256"] or sha(raw) != RAW: raise ValueError("input/raw custody")
    initial,support,controls=daylight.extract_v2_control(wire)
    if len(controls)!=48 or len(bare["rows"]) != 10: raise ValueError("May cardinality")
    row=bare["rows"][-1]; arrival=bare["arrival"]
    base=float(arrival["mass_kg_m2"])
    sigma=float(support["cover"]["sigma_topo_m"]); n=200./max(10.,sigma)
    cover={"fraction":float(arrival["fraction"]),"history_kg_m2":float(arrival["history_kg_m2"]),"prior_drainage_kg_m2":0.,"shape_exponent":n,"sigma_topo_m":sigma,
           "next_clock":{"tile":wire["run_binding"]["tile_id"],"provider":wire["run_binding"]["provider_id"],"ordinal":10,"exact_start_seconds":18000,"exact_end_seconds":19800}}
    waters=initial["mass_temperature_seed"]["soil_total_water_kg_m2"]
    basis=daylight.RawThermalBasis.load(thermal); solar=optics.SolarBasis.load(raw); cache={}
    radiation={}
    for c in controls[10:]:
        hourly,mask,mu=solar_context(c,initial,support)
        instant=datetime.strptime(c["binding"]["epoch_utc"], "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)+timedelta(seconds=int(c["clock"]["start_epoch_s"]))
        allocated=optics.allocated_groups(hourly,mask)[int(c["clock"]["clock_ordinal"])%2]
        radiation[int(c["clock"]["clock_ordinal"])]= {"identity":{"exact_start_seconds":int(c["clock"]["start_epoch_s"]),"exact_end_seconds":int(c["clock"]["end_epoch_s"]),"ordinal":int(c["clock"]["clock_ordinal"])},"radiation":{
            "raw_basis_sha256":RAW,"latitude_deg":float(support["site"]["latitude_deg"]),"longitude_deg":float(support["site"]["longitude_deg"]),
            "utc_year":instant.year,"utc_day_of_year":instant.timetuple().tm_yday,"hour_start_epoch_s":3600*(int(c["clock"]["start_epoch_s"])//3600),
            "daylight_clock_mask":list(mask),"effective_cosine":None if not any(mask) else mu,"hourly_sw_w_m2":list(hourly),"clock_sw_w_m2":list(allocated),
            "lw_down_w_m2":float(c["request"]["forcing"]["lw_down_w_m2"]),"carried_fraction":None}}
    # The frozen independent factory receives only this input-assembled wire;
    # its normal oracle independently checks the wire's geometry and allocation.
    factory=phase.cold_or_phase_factory
    original_closure=phase._cold_receiver_closure
    phase._cold_receiver_closure=cold_receiver_closure
    try:
        def checked(c,current,cap):
            try:
                return factory(basis,initial,column,solar,cache,radiation)(c,current,cap)
            except Exception as exc:
                raise phase.PhaseUnsupported(f"clock {c['clock']['clock_ordinal']}: {type(exc).__name__}: {exc}") from exc
        results={}
        for cap in (10.,3.):
            terminal=bare["arm_terminal"][str(int(cap))]
            cold=np.r_[0.,float(arrival["enthalpy_j_m2"]),float(terminal["litter_enthalpy_j_m2"]),terminal["soil_enthalpy_j_m2"],np.zeros(19),0.,0.,0.]
            column={"litter":{"enthalpy_j_m2":float(cold[2]),"liquid_kg_m2":0.,"total_water_kg_m2":0.,"ice_kg_m2":0.},
                    "soil":[{"enthalpy_j_m2":float(h),"total_water_kg_m2":float(w),"ice_kg_m2":0.} for h,w in zip(cold[3:13],waters,strict=True)]}
            carry=phase.Carry(cold,base,dict(cover),0.,0.,tuple(),column,dict(initial["native_parameters"]))
            accepted=[]; attempted={}
            def traced(c,current,step):
                ordinal=int(c["clock"]["clock_ordinal"])
                attempted["ordinal"]=ordinal
                attempted["pre"]={"absolute_snow_mass_kg_m2":float(current.base_ice_mass+current.cold[0]),"snow_enthalpy_j_m2":float(current.cold[1]),"cover_fraction":float(current.cover["fraction"]),"history_kg_m2":float(current.cover["history_kg_m2"])}
                witness=hydraulic_no_flow(wire,c,current)
                outcome=checked(c,current,step)
                record=outcome_record(outcome,current,attempted["pre"],c); record["hydraulic_no_flow"]=witness; accepted.append(record)
                return outcome
            try:
                current,rows=phase.advance_48_carry(controls[10:],carry,traced,cap)
            except Exception as exc:
                results[str(int(cap))]={"rows":accepted,"first_boundary_ordinal":attempted.get("ordinal"),"attempt_prestate":attempted.get("pre"),"first_exception":type(exc).__name__,"message":str(exc)}
            else:
                # `accepted` is the canonical detailed ledger populated by
                # traced(); advance_48 rows are only its compact transport map.
                results[str(int(cap))]={"rows":accepted,"transport_rows":rows,"final_cold":current.cold.tolist(),"final_cover":current.cover}
    except Exception as exc:
        return {"schema":"openwepp.independent-may-reference","version":3,"status":"REFERENCE_FAILURE","first_exception":type(exc).__name__,"message":str(exc),"input_sha256":sha(control_path),"raw_basis_sha256":sha(raw),"thermal_sha256":sha(thermal),"bare_sha256":sha(bare_path),"source_sha256":sha(__file__)}
    finally:
        phase._cold_receiver_closure=original_closure
    complete=all("final_cold" in arm for arm in results.values())
    status,exit_support= ("EXECUTED_48",[]) if complete else classify_incomplete(results)
    agreement=compare_arms(results["10"],results["3"])
    folds={arm:closure_folds(value["rows"]) for arm,value in results.items()}
    # Retained debugger trace is a diagnostic comparison only; it is never a seed.
    producer_path=HERE.parent / "may-baseline-r1" / "gdb-endpoint-ordinal35-operands.log"
    producer={"status":"NO_RETAINED_TRACE"}
    if producer_path.exists() and len(results["3"]["rows"]) >= 26:
        import re
        text=producer_path.read_text(); match=re.search(r"final_mass = ([0-9.eE+-]+)",text)
        row35=next((row for row in results["3"]["rows"] if row["ordinal"]==35),None)
        own=float(row35["post"]["absolute_snow_mass_kg_m2"]) if row35 is not None else float(results["3"].get("attempt_prestate",{})["absolute_snow_mass_kg_m2"])
        if match:
            published=float(match.group(1)); producer={"status":"DIAGNOSTIC_ONLY_NOT_SEED","path":str(producer_path),"ordinal":35,"own_post_endpoint_mass_kg_m2":own,"producer_post_endpoint_mass_kg_m2":published,"delta_kg_m2":own-published,"tolerance_kg_m2":1e-9,"agreement":"FAIL" if abs(own-published)>1e-9 else "PASS"}
    dependencies={"phase_reference":PRIOR/"native_b_phase_reference.py","daylight_oracle":DEPS/"native_b_daylight_oracle.py","daylight_optics":DEPS/"native_b_daylight_optics.py","phase_oracle":DEPS/"native_b_phase_oracle.py","solar_reference":DEPS/"solar_reference.py","reconstruct":DEPS/"reconstruct.py","bare_reference":HERE/"bare_prefix_reference.py"}
    manifest={"control":str(control_path),"thermal":str(thermal),"raw_basis":str(raw),"bare":str(bare_path),"sha256":{"control":sha(control_path),"thermal":sha(thermal),"raw_basis":sha(raw),"bare":sha(bare_path),"driver":sha(__file__),**{name:sha(path) for name,path in dependencies.items()}}}
    return {"schema":"openwepp.independent-may-reference","version":3,"status":status,"support_exit":exit_support,"numerical_agreement":"NOT_QUALIFIED" if agreement["first_frozen_tolerance_breach"] or producer.get("agreement")=="FAIL" else "PENDING_PRODUCER_TRACE","manifest":manifest,"arms":results,"arm_comparison":agreement,"closure_folds":folds,"producer_diagnostic":producer}

if __name__ == "__main__":
    print(json.dumps(run(*sys.argv[1:]),indent=2,sort_keys=True))
