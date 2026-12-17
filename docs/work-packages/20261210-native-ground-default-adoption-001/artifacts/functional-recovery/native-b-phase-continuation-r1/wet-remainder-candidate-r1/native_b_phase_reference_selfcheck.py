#!/usr/bin/env python3
"""NG40/V3 algebra controls only; no May forcing, trajectory, or producer result."""
from __future__ import annotations
import json
import copy
import hashlib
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
    assert len(closed["residuals"])==len(closed["tolerances"])==14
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
    # Cold recooling uses carried wet litter exactly once: the independent wet
    # inverse changes the litter/soil RHS relative to the dry-only law.
    cold=np.zeros(phase.BASE); cold[0]=0.; cold[1]=-2100.*.3; wet=.1
    cold[2]=phase.LF*wet+(forcing.litter_heat_capacity_j_m2_k+4218.*wet)*2.
    cold[3:13]=3400000.; cold[32]=.3
    wet_rhs=phase.wet_cold_rhs(basis,forcing,.3,wet)(0.,cold)
    dry_state=cold.copy(); dry_state[2]=forcing.litter_heat_capacity_j_m2_k*2.
    dry_rhs=phase.wet_cold_rhs(basis,forcing,.3,0.)(0.,dry_state)
    assert np.all(np.isfinite(wet_rhs)) and wet_rhs[2] != dry_rhs[2] and wet_rhs[3] != dry_rhs[3]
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
    # Exact accepted daylight control/output clock 34, but a deliberately
    # manufactured near-Tf wet state: exercise the real 40-coordinate cold
    # RHS and adapter endpoint, never an 1800-s trajectory claim.
    accepted_control=Path(__file__).with_name("native-b-daylight-cli-r1")/"native-b-daylight-control-v2-r2.json"
    c_initial,_,c_clocks=phase.input_phase_day(accepted_control,0); c34=c_clocks[34]
    c34_out=accepted["cold_snow"]["clocks"][34]
    wet_w=3.0; wet_tl=320.0; wet_column=copy.deepcopy(c34_out["ground"]["pre_state"])
    wet_cd=.03*45.*1926.
    wet_column["litter"].update({"liquid_kg_m2":wet_w,"total_water_kg_m2":wet_w,
        "enthalpy_j_m2":phase.LF*wet_w+(wet_cd+4218.*wet_w)*(wet_tl-phase.TF),"temperature_k":wet_tl})
    forcing_column=copy.deepcopy(wet_column); forcing_column["litter"]["liquid_kg_m2"]=0.0
    c_forcing,_=daylight.forcing_from_v2(c_initial,c34["request"],c34_out["pre_cover"]["fraction"],c34_out["pre_snow"]["mass_kg_m2"],forcing_column)
    c_hourly,c_mask,c_mu=daylight.assert_daylight_radiation(c34_out,34,c34["request"],c34["binding"],c34["day"])
    c_context=(solar,c_hourly,c_mask,c_mu,0,{})
    wet=np.zeros(phase.WET_COLD_SIZE); wet[1]=-1e-8; wet[2]=wet_column["litter"]["enthalpy_j_m2"]
    wet[3:13]=[x["enthalpy_j_m2"] for x in wet_column["soil"]]; wet[32]=c34_out["pre_snow"]["age_days"]*c34_out["pre_snow"]["mass_kg_m2"]; wet[35]=wet_w
    wet_cold=phase.wet_daylight_rhs(phase.wet_cold_rhs(basis,c_forcing,c34_out["pre_snow"]["mass_kg_m2"],wet_w),c_forcing,c34_out["pre_snow"]["mass_kg_m2"],c_context)
    wet_surface=phase.exact_tf_surface_rates(basis,c_forcing,c_context[:-1])
    wet_rhs=phase.cold_one_sided_rhs(wet_cold,phase.wet_exact_tf_endpoint_rhs(wet_surface,c34_out["pre_snow"]["mass_kg_m2"],c_forcing))
    wet_rate=wet_rhs(float(c34["clock"]["start_epoch_s"]),wet)
    assert wet.shape==(40,) and wet_rate[1]>0.0 and wet_rate[35] < 0.0 and wet_rate[37]>0.0
    wet_surface_state=np.zeros(phase.PHASE_SIZE); wet_surface_state[:35]=wet[:35]; wet_surface_state[0]=c34_out["pre_snow"]["mass_kg_m2"]; wet_surface_state[1]=0.0; wet_surface_state[phase.LITTER_WATER]=wet_w
    ice_vapor=wet_rate[0]; water_vapor=wet_surface(0.,wet_surface_state).vapor
    assert ice_vapor != water_vapor and wet_rate[39] == wet_rate[37]*phase.hv(wet_tl)
    wet_closure=phase._wet_cold_receiver_closure(wet,c34_out["pre_snow"]["mass_kg_m2"],c_forcing)
    wet_event=__import__('native_b_phase_oracle').guarded_endpoint(wet_rhs,float(c34["clock"]["start_epoch_s"]),wet,float(c34["clock"]["start_epoch_s"])+1.,10.,wet_closure,phase.WET_COLD_SCHEMA)
    wet_final=wet_event.second.y; wet_residual,wet_tolerance=wet_closure(wet_final)
    assert wet_final.shape==(40,) and wet_final[35] != wet[35] and wet_final[37]>0.0
    assert np.all(np.abs(wet_residual)<=wet_tolerance)
    # A short actual liquid remainder begins from the exact wet endpoint.
    # Prefix W and its C/E/H ledgers remain separate metadata; the 46-state
    # liquid state starts new gross receiver operands at 42..45.
    remainder0=np.zeros(phase.PHASE_SIZE); remainder0[:35]=wet_final[:35]
    remainder0[0]=c34_out["pre_snow"]["mass_kg_m2"]+wet_final[0]; remainder0[phase.LITTER_WATER]=wet_final[35]
    remainder=phase._integrate_liquid(phase.liquid_rhs(wet_surface),remainder0,wet_event.second.t,wet_event.second.t+.01,10.)
    rem_closure=phase.phase_closure(remainder0,remainder)
    assert remainder.shape==(46,) and remainder[phase.LITTER_WATER] != remainder0[phase.LITTER_WATER]
    assert remainder[phase.LITTER_EVAP]>0.0 and remainder[phase.LITTER_EVAP_H]>0.0
    assert np.all(np.abs(rem_closure["residuals"])<=np.asarray(rem_closure["tolerances"])), rem_closure
    wet_result=phase.PhaseClockResult(wet[:35].copy(),wet_event,wet_final[:35].copy(),remainder,.0,.01,remainder[phase.COND:].copy(),float(remainder[phase.DRAIN]),phase.LF*float(remainder[phase.DRAIN]),wet.copy(),wet_final.copy())
    assert wet_result.initial_wet[35]==wet_w and wet_result.prefix_wet[35]==wet_final[35]
    # A right-endpoint dry receipt is applied once after the physical interval
    # and recools the carried snow enthalpy without resetting wet W.
    recool=copy.deepcopy(c34); recool["clock"].update({"clock_ordinal":47,"right_endpoint_dry_snow":{"mass_kg_m2":.001,"enthalpy_j_m2":-2.0}})
    recool_cold=wet_final[:35].copy(); recool_cold[1]=-1.; recool_cold[0]=0.
    recool_carry=phase.Carry(recool_cold,c34_out["pre_snow"]["mass_kg_m2"],{"fraction":c34_out["pre_cover"]["fraction"],"history_kg_m2":c34_out["pre_cover"]["history_kg_m2"],"prior_drainage_kg_m2":0.,"shape_exponent":8.,"sigma_topo_m":25.},wet_final[35],0.,(),wet_column)
    recool_post,_=phase.advance_48_carry([recool],recool_carry,lambda _c,s,_cap:phase.ColdComplete(s.cold.copy(),s.base_ice_mass,s.litter_water_kg_m2),10.)
    assert recool_post.cold[1]==-3. and recool_post.litter_water_kg_m2==wet_final[35]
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
    print(json.dumps({"result":"PASS","trajectory":"NOT_RUN","controls":5,"schema":"PhaseIntegralsV3","input_only_clocks":len(clocks),
        "wet_endpoint":{"clock_ordinal":34,"shape":list(wet_final.shape),"initial_ts_k":phase.TF+wet[1]/(2100.*c34_out["pre_snow"]["mass_kg_m2"]),"initial_tl_k":wet_tl,"initial_w_kg_m2":wet_w,"qcold_w_m2":wet_rate[1],"dw_kg_m2_s":wet_rate[35],"condensation_kg_m2_s":wet_rate[36],"evaporation_kg_m2_s":wet_rate[37],"initial_sha256":hashlib.sha256(wet.tobytes()).hexdigest(),"endpoint_sha256":hashlib.sha256(wet_final.tobytes()).hexdigest(),"endpoint_w_kg_m2":wet_final[35]}},sort_keys=True))
if __name__=="__main__": main()
