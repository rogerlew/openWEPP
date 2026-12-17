#!/usr/bin/env python3
"""NG40/V3 algebra controls only; no May forcing, trajectory, or producer result."""
from __future__ import annotations
import json
import copy
from pathlib import Path
import numpy as np
import native_b_phase_reference as phase
from native_b_phase_v3_audit import audit_phase_clock
import native_b_daylight_oracle as daylight

def reject(call, label):
    try: call()
    except phase.PhaseUnsupported: return
    raise AssertionError(label+" accepted")

def surface(_t, _y): return phase.SurfaceRates(10., -2., 3., 4., .001, 280., 5., 6., tuple(range(1,12)), .01, .02)

def clock():
    integrals={k:0. for k in __import__('native_b_phase_v3_audit').INTEGRALS}
    integrals.update({"condensation_kg_m2":.2,"evaporation_kg_m2":.1,"melt_kg_m2":.4,"drainage_kg_m2":.5,"drainage_enthalpy_j_m2":phase.LF*.5,"phase_heat_j_m2":phase.LF*.4})
    state={"mass_kg_m2":5.,"enthalpy_j_m2":0.,"temperature_k":phase.TF,"thickness_m":.05,"density_kg_m3":100.,"age_days":1.}
    post={**state,"mass_kg_m2":4.6,"enthalpy_j_m2":-phase.LF*.5,"temperature_k":phase.TF-phase.LF*.5/(2100.*4.6)}
    identity={"tile":0,"provider":0,"ordinal":0,"exact_start_seconds":0,"exact_end_seconds":1800}
    cursor={"tile":0,"provider":0,"ordinal":1,"exact_start_seconds":1800,"exact_end_seconds":3600}
    cover={"fraction":.1,"history_kg_m2":5.,"prior_drainage_kg_m2":.5,"shape_exponent":20.,"sigma_topo_m":10.,"next_clock":cursor}
    ground={"pre_state":{},"post_state":{},"ledger":{},"top_litter_debit_j_m2":0.,"top_soil_credit_j_m2":0.,"internal_owner_debits_j_m2":[],"internal_receiver_credits_j_m2":[],"soil_melt_kg_m2":[],"soil_freeze_kg_m2":[],"snow_contact_out_j_m2":0.}
    return {"identity":identity,"request_interval_id":1,"thermal_interval_id":2,"cover_proposal_id":3,"phase_onset_elapsed_s":1.,"prefix_elapsed_s":1.,"remainder_elapsed_s":1799.,"pre_snow":dict(state),"onset_snow":dict(state),"post_snow":post,"integrals":integrals,"litter_drainage":{"receiver_id":"litter","mass_kg_m2":.5,"enthalpy_j_m2":phase.LF*.5},"age_history":{"pre_age_days":1.,"onset_age_days":1.,"post_age_days":1.,"history_receipts":[],"prior_drainage_next_clock_kg_m2":.5},"ground":ground,"radiation":None,"endpoint_receipt":None,"pre_cover":cover,"post_cover":cover}

def main():
    rates=phase.liquid_rates(surface(0.,np.zeros(phase.PHASE_SIZE)))
    assert abs(rates.melt+rates.condensation-rates.evaporation-rates.drainage)<1e-12
    y=np.zeros(phase.PHASE_SIZE); y[0]=5.; y[1]=0.
    out=phase.liquid_rhs(surface)(0.,y)
    assert out[phase.MELT]>0 and out[phase.DRAIN]>0 and out[1]==0.
    y += out
    mapped=phase.phase_integrals(y)
    assert mapped["snow_sw_j_m2"]==10. and mapped["drainage_enthalpy_j_m2"]==phase.LF*mapped["drainage_kg_m2"]
    assert out[32] == 5./86400.-out[phase.MELT]*(0./5.)
    receiver=phase.LitterReceiver(0., 20., .03, 45., 1926.)
    total,h,temp=phase.litter_receiver_state(receiver, .1, phase.LF*.1)
    assert total==.1 and h>0 and temp>phase.TF
    # Dry C_d plus 4218W exactly once: choose an analytic warm wet state.
    wet_h=phase.LF*.2+(45.*.03*1926.+4218.*.2)*3.-20.
    assert abs(phase.litter_receiver_state(receiver,.2,wet_h)[2]-(phase.TF+3.))<1e-12
    initial_phase=np.zeros(phase.PHASE_SIZE); initial_phase[0]=5.
    final_phase=initial_phase.copy(); final_phase[phase.MELT]=.2; final_phase[phase.DRAIN]=.2; final_phase[0]-=.2; final_phase[2]+=phase.LF*.2
    closed=phase.phase_closure(initial_phase,final_phase)
    assert len(closed["residuals"])==len(closed["tolerances"])==15
    cover=phase.phase_cover_complete({"fraction":.1,"history_kg_m2":5.,"prior_drainage_kg_m2":0.,"shape_exponent":20.,"sigma_topo_m":10.},5.,0.,4.9,.2,.3,({"mass_kg_m2":.1},))
    assert cover["prior_drainage_kg_m2"]==.3 and cover["history_kg_m2"]>=5.
    control=Path(__file__).with_name("native-b-full-may-control-r1")/"full-may-control-v2.json"
    initial,support,clocks=phase.input_phase_day(control, 0)
    assert initial["binding"]==clocks[0]["binding"] and len(clocks)==48
    # An occupied suffix begins at its actual absolute ordinal; no fabricated
    # pre-snow prefix and no zero-based ordinal reset is permitted.
    cold=np.zeros(phase.BASE); cold[0]=1.; cold[1]=-1.; cold[32]=1.
    carry=phase.Carry(cold,4.,{"fraction":.1,"history_kg_m2":5.,"prior_drainage_kg_m2":0.,"shape_exponent":20.,"sigma_topo_m":10.},0.,0.,(),{"litter":{"enthalpy_j_m2":0.,"liquid_kg_m2":0.},"soil":[{"enthalpy_j_m2":0.} for _ in range(10)]})
    def cold_only(_control, state, _cap): return phase.ColdComplete(state.cold.copy(),state.base_ice_mass)
    carried,suffix_rows=phase.advance_48_carry(clocks[1:],carry,cold_only,10.)
    assert len(suffix_rows)==47 and suffix_rows[0]["ordinal"]==1 and suffix_rows[-1]["ordinal"]==47 and carried.cold[1]<0.
    # Real immutable raw thermal basis + actual full-May clock-34 (hour 17)
    # solar groups/mu/cache API: this is a RHS point only, never a trajectory.
    thermal=Path(__file__).parents[3]/"20261212-native-inputs-snow-composition-001/artifacts/resolved/thermal.npz"
    basis=daylight.RawThermalBasis.load(thermal)
    forcing=daylight.ColdForcing(275.,.003,81973.,4.4,10.,0.,.01,.01,213.7,.04,7.5,.02,100.,np.full(10,1e6),np.full(10,.1),np.full(10,10.))
    real=np.zeros(phase.PHASE_SIZE); real[0]=.3; real[1]=0.; real[2]=1000.; real[3:13]=3400000.
    sr=phase.exact_tf_surface_rates(basis,forcing)(0.,real)
    assert np.isfinite(sr.lw) and len(sr.faces)==11
    initial,support,may=phase.input_phase_day(control,0)
    c34=may[34]
    # The immutable accepted May daylight sink supplies the site/time-derived
    # clock-34 cosine/mask; groups are reconstructed from this frozen full-May
    # control's own hour-17 forcing, not copied from the older sink.
    accepted=daylight.load_json(Path(__file__).with_name("native-b-daylight-cli-r1")/"native-days/20240501/lane-000/day-1.json")
    geometry=accepted["cold_snow"]["clocks"][34]["radiation"]
    hourly=tuple(c34["request"]["forcing"][k] for k in ("sw_direct_vis_w_m2","sw_diffuse_vis_w_m2","sw_direct_nir_w_m2","sw_diffuse_nir_w_m2"))
    mask=tuple(geometry["daylight_clock_mask"]); mu=float(geometry["effective_cosine"])
    assert any(hourly) and 0. < mu <= 1. and len(mask)==2
    solar=__import__('native_b_daylight_optics').SolarBasis.load(); cache={}
    actual=phase.exact_tf_surface_rates(basis,forcing,(solar,hourly,mask,mu,0))(0.,real)
    assert actual.sw > 0. and np.isfinite(actual.sw)
    c0={"binding":{"run_id":1},"clock":{"clock_ordinal":0}}; c1={"binding":{"run_id":1},"clock":{"clock_ordinal":1}}
    assert [x["receipt_id"] for x in phase.clock_history(c0,.1,0.)+phase.clock_history(c1,.2,.3)]==["phase-history:1:0:0:0:frost","phase-history:1:0:0:1:frost","phase-history:1:0:0:1:condensation"]
    good=clock(); audit_phase_clock(good)
    # Complete manufactured V3 sink: schema/algebra wiring only, never a run.
    phase_rows=[]
    for i in range(48):
        row=copy.deepcopy(good); row["identity"]={"tile":0,"provider":0,"ordinal":i,"exact_start_seconds":1800*i,"exact_end_seconds":1800*(i+1)}
        cursor={"tile":0,"provider":0,"ordinal":i+1,"exact_start_seconds":1800*(i+1),"exact_end_seconds":1800*(i+2)}
        row["pre_cover"]["next_clock"]=cursor; row["post_cover"]["next_clock"]=cursor
        phase_rows.append(row)
    ids=[x["identity"] for x in phase_rows]
    daily={k:__import__('native_b_phase_v3_audit').ordered_binary64(x["integrals"][k] for x in phase_rows) for k in __import__('native_b_phase_v3_audit').INTEGRALS}
    rows=[audit_phase_clock(x) for x in phase_rows]
    daily.update({"phase_clock_ids":ids,"mass_residual_kg_m2":__import__('native_b_phase_v3_audit').ordered_binary64(x["mass_residual"] for x in rows),"snow_energy_residual_j_m2":__import__('native_b_phase_v3_audit').ordered_binary64(x["energy_residual"] for x in rows),"mass_scale_kg_m2":__import__('native_b_phase_v3_audit').ordered_binary64(x["mass_scale"] for x in rows),"snow_energy_scale_j_m2":__import__('native_b_phase_v3_audit').ordered_binary64(x["energy_scale"] for x in rows)})
    cold={"control":"ASSUMED_FOR_EXECUTION","raw_basis_sha256":"0"*64,"initial_snow":None,"final_snow":None,"initial_cover":copy.deepcopy(phase_rows[0]["pre_cover"]),"final_cover":copy.deepcopy(phase_rows[-1]["post_cover"]),"clocks":[{"kind":"phase_v3","phase":x} for x in phase_rows],"snow_residuals":{},"combined_residuals":{}}
    sink={"schema":"openwepp.native-daily-sink","version":3,"sink_id":{},"identity":{},"binding":{},"initial_state":{},"final_state":{},"requests":[],"rain_receipts":[],"plant_free":{},"authoritative":{},"residuals":{},"diagnostics":{},"cold_snow":cold,"phase_continuation":{"phase_clocks":copy.deepcopy(ids),"daily":daily}}
    assert len(__import__('native_b_phase_v3_audit').audit_v3_sink(sink))==48
    phase.compare_reference_to_v3(copy.deepcopy(phase_rows),sink)
    malformed=copy.deepcopy(sink); malformed["cold_snow"]["clocks"][7]["phase"]["integrals"]["snow_lw_j_m2"]=1.
    reject(lambda:phase.compare_reference_to_v3(copy.deepcopy(phase_rows),malformed),"producer field comparison")
    malformed=copy.deepcopy(sink); del malformed["cold_snow"]["clocks"][0]["phase"]["integrals"]["melt_kg_m2"]
    reject(lambda:__import__('native_b_phase_v3_audit').audit_v3_sink(malformed),"missing gross")
    malformed=copy.deepcopy(sink); malformed["phase_continuation"]["phase_clocks"][0]["provider"]=9
    reject(lambda:__import__('native_b_phase_v3_audit').audit_v3_sink(malformed),"foreign identity")
    malformed=copy.deepcopy(sink); malformed["cold_snow"]["clocks"][0]["phase"]["integrals"]["melt_kg_m2"]=float("nan")
    reject(lambda:__import__('native_b_phase_v3_audit').audit_v3_sink(malformed),"NaN gross")
    malformed=copy.deepcopy(sink); malformed["cold_snow"]["clocks"][0]["phase"]["integrals"]["melt_kg_m2"]=-.4
    reject(lambda:__import__('native_b_phase_v3_audit').audit_v3_sink(malformed),"gross sign")
    malformed=copy.deepcopy(sink); malformed["cold_snow"]["clocks"][0]["phase"]["age_history"]["history_receipts"]=[{"kind":"condensation"},{"kind":"frost"}]
    reject(lambda:__import__('native_b_phase_v3_audit').audit_v3_sink(malformed),"history order")
    malformed=copy.deepcopy(sink); malformed["cold_snow"]["clocks"][0]["phase"]["post_snow"]["enthalpy_j_m2"]=1.
    reject(lambda:__import__('native_b_phase_v3_audit').audit_v3_sink(malformed),"independent closure")
    bad=clock(); bad["integrals"]["drainage_enthalpy_j_m2"]+=1.
    reject(lambda:audit_phase_clock(bad),"rate-as-integral/drainage H")
    reject(lambda:phase.liquid_rates(phase.SurfaceRates(-1.,-1.,-1.,-1.,0.,270.)),"wrong liquid power")
    reject(lambda:phase.liquid_rhs(surface)(0.,np.zeros(phase.PHASE_SIZE)),"zero ice")
    print(json.dumps({"result":"PASS","trajectory":"NOT_RUN","controls":5,"schema":"PhaseIntegralsV3","input_only_clocks":len(clocks)},sort_keys=True))
if __name__=="__main__": main()
