#!/usr/bin/env python3
"""NG40/V3 algebra controls only; no May forcing, trajectory, or producer result."""
from __future__ import annotations
import json
import copy
import hashlib
import tempfile
import os
import sys
import scipy
import mpmath
from unittest.mock import patch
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
    pre_cover={"fraction":.1,"history_kg_m2":5.,"prior_drainage_kg_m2":.5,"shape_exponent":20.,"sigma_topo_m":10.,"next_clock":identity}
    cover={"fraction":.1,"history_kg_m2":5.,"prior_drainage_kg_m2":.5,"shape_exponent":20.,"sigma_topo_m":10.,"next_clock":cursor}
    ledger={k:0. for k in __import__('native_b_phase_v3_audit').LEDGER_KEYS}; ledger.update({"liquid_in_kg_m2":.2,"liquid_out_kg_m2":.1})
    ground={"pre_state":{"litter":{"liquid_kg_m2":0.,"enthalpy_j_m2":0.},"soil":[{"enthalpy_j_m2":0.} for _ in range(10)]},"post_state":{"litter":{"liquid_kg_m2":.6,"enthalpy_j_m2":phase.LF*.5},"soil":[{"enthalpy_j_m2":0.} for _ in range(10)]},"ledger":ledger,"top_litter_debit_j_m2":0.,"top_soil_credit_j_m2":0.,"internal_owner_debits_j_m2":[0.]*9,"internal_receiver_credits_j_m2":[0.]*9,"soil_melt_kg_m2":[0.]*10,"soil_freeze_kg_m2":[0.]*10,"snow_contact_out_j_m2":0.}
    return {"identity":identity,"request_interval_id":1,"thermal_interval_id":2,"cover_proposal_id":3,"phase_onset_elapsed_s":1.,"prefix_elapsed_s":1.,"remainder_elapsed_s":1799.,"pre_snow":dict(state),"onset_snow":dict(state),"post_snow":post,"integrals":integrals,"litter_drainage":{"receiver_id":"litter","mass_kg_m2":.5,"enthalpy_j_m2":phase.LF*.5},"age_history":{"pre_age_days":1.,"onset_age_days":1.,"post_age_days":1.,"history_receipts":[],"prior_drainage_next_clock_kg_m2":.5},"ground":ground,"radiation":None,"endpoint_receipt":None,"pre_cover":pre_cover,"post_cover":cover}

def main():
    # Execution custody is tested without starting an integration: every
    # imported scientific helper, raw basis asset, input byte and numerical
    # environment must match the frozen manifest first.
    with tempfile.TemporaryDirectory() as tmp:
        paths={name:Path(tmp)/(name+".bin") for name in ("control","producer_v3","thermal")}
        for name,path in paths.items(): path.write_bytes(name.encode())
        here=Path(phase.__file__); adapter=here.with_name("native_b_phase_oracle.py")
        deps={"daylight_oracle":here.with_name("native_b_daylight_oracle.py"),"daylight_optics":here.with_name("native_b_daylight_optics.py"),"solar_reference":here.with_name("native-b-daylight-control-r1")/"solar_reference.py","v3_audit":here.with_name("native_b_phase_v3_audit.py"),"reconstruct":here.with_name("reconstruct.py"),"adapter":adapter,"raw_basis_asset":__import__('native_b_daylight_optics').ASSET}
        manifest={"control":str(paths["control"]),"producer_v3":str(paths["producer_v3"]),"thermal":str(paths["thermal"]),"sha256":{k:hashlib.sha256(v.read_bytes()).hexdigest() for k,v in paths.items()},"reference_sha256":hashlib.sha256(here.read_bytes()).hexdigest(),"adapter_sha256":hashlib.sha256(adapter.read_bytes()).hexdigest(),"dependency_sha256":{k:hashlib.sha256(v.read_bytes()).hexdigest() for k,v in deps.items()},"numerical_environment":{"python_executable":sys.executable,"python_version":sys.version,"python_executable_sha256":hashlib.sha256(Path(sys.executable).resolve().read_bytes()).hexdigest(),"numpy":np.__version__,"scipy":scipy.__version__,"mpmath":mpmath.__version__,"ld_library_path":os.environ.get("LD_LIBRARY_PATH","")},"numerical_packages":{k:phase._package_custody(v) for k,v in (("numpy",np),("scipy",scipy),("mpmath",mpmath))},"python_abi":{"implementation":sys.implementation.name,"cache_tag":sys.implementation.cache_tag,"abiflags":sys.abiflags},"import_path":{"sys_path":sys.path,"pythonpath":os.environ.get("PYTHONPATH","")}}
        args=(str(paths["control"]),str(paths["producer_v3"]),str(paths["thermal"]))
        phase.validate_execution_manifest(manifest,*args)
        bad=copy.deepcopy(manifest); bad["dependency_sha256"]["v3_audit"]="0"*64
        reject(lambda:phase.validate_execution_manifest(bad,*args),"execution dependency custody")
        bad=copy.deepcopy(manifest); bad["numerical_environment"]["numpy"]="foreign"
        reject(lambda:phase.validate_execution_manifest(bad,*args),"execution numerical environment custody")
        bad=copy.deepcopy(manifest); bad["numerical_environment"]["mpmath"]="foreign"
        reject(lambda:phase.validate_execution_manifest(bad,*args),"execution mpmath custody")
        bad=copy.deepcopy(manifest); bad["numerical_environment"]["python_executable_sha256"]="0"*64
        reject(lambda:phase.validate_execution_manifest(bad,*args),"execution python binary custody")
        bad=copy.deepcopy(manifest); bad["numerical_packages"]["numpy"]["origin"]="foreign"
        reject(lambda:phase.validate_execution_manifest(bad,*args),"execution package origin custody")
        bad=copy.deepcopy(manifest); bad["numerical_packages"]["scipy"]["aggregate_sha256"]="0"*64
        reject(lambda:phase.validate_execution_manifest(bad,*args),"execution package hash custody")
        bad=copy.deepcopy(manifest); bad["python_abi"]["cache_tag"]="foreign"
        reject(lambda:phase.validate_execution_manifest(bad,*args),"execution ABI custody")
    assert phase._comparison_tolerance("rows[0].reference.post_phase[21]")==1e-6
    assert phase._comparison_tolerance("rows[0].cover.history_kg_m2")==1e-9
    assert phase._comparison_tolerance("rows[0].cover.fraction")==1e-12
    # Actual carried-arm comparator boundary matrix: every family is traversed
    # through the production recursive comparator, not the tolerance helper.
    baseline={"rows":[{"reference":{"pre_cold":[0.,0.,0.]+[0.]*32,"post_phase":[0.]*46},"cover":{"history_kg_m2":1.,"fraction":.1},"ground":{"internal_owner_debits_j_m2":[0.],"soil_melt_kg_m2":[0.],"soil_freeze_kg_m2":[0.]},"identity":{"ordinal":1}}]}
    cases=(("reference.pre_cold",1,1e-6),("reference.post_phase",44,1e-6),("ground.internal_owner_debits_j_m2",0,1e-6),("ground.soil_melt_kg_m2",0,1e-9),("cover.history_kg_m2",None,1e-9),("cover.fraction",None,1e-12))
    for path,index,tol in cases:
        inside=copy.deepcopy(baseline); outside=copy.deepcopy(baseline); target=inside["rows"][0]
        keys=path.split(".")
        for key in keys[:-1]: target=target[key]
        leaf=keys[-1]
        if index is None: target[leaf] += .5*tol
        else: target[leaf][index] += .5*tol
        phase.compare_carried_arms(baseline,inside)
        target=outside["rows"][0]
        for key in keys[:-1]: target=target[key]
        if index is None: target[leaf] += 2.*tol
        else: target[leaf][index] += 2.*tol
        reject(lambda x=outside:phase.compare_carried_arms(baseline,x),"comparator boundary")
    foreign=copy.deepcopy(baseline); foreign["rows"][0]["identity"]["ordinal"]=2
    reject(lambda:phase.compare_carried_arms(baseline,foreign),"foreign comparator identity")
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
    c_initial,c_support,c_clocks=phase.input_phase_day(accepted_control,0); c34=c_clocks[34]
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
    wet_cold_control=copy.deepcopy(recool); wet_cold_control["clock"]["right_endpoint_dry_snow"]=None
    wet_cold_post,_=phase.advance_48_carry([wet_cold_control],recool_carry,lambda _c,s,_cap:phase.ColdComplete(s.cold.copy(),s.base_ice_mass,.2),10.)
    assert wet_cold_post.litter_water_kg_m2==.2 and wet_cold_post.column["litter"]["liquid_kg_m2"]==.2
    # Explicit balanced 1800-s algebra fixture for map/audit wiring only.
    # It is distinct from the preceding .01-s physical remainder proof.
    mapped_control=copy.deepcopy(c34); mapped_control["clock"]["right_endpoint_dry_snow"]={"mass_kg_m2":.01,"enthalpy_j_m2":-2.}
    mapped_pre_cold=np.zeros(phase.BASE); mapped_pre_cold[1]=-1.; mapped_pre_cold[32]=5.
    mapped_prefix=np.zeros(phase.WET_COLD_SIZE); mapped_prefix[1]=0.; mapped_prefix[15]=1.; mapped_prefix[32]=5.; mapped_prefix[35]=.1
    mapped_initial=np.zeros(phase.WET_COLD_SIZE); mapped_initial[1]=-1.; mapped_initial[32]=5.; mapped_initial[35]=.1
    mapped_final=np.zeros(phase.PHASE_SIZE); mapped_final[0]=4.8; mapped_final[15]=1.; mapped_final[21]=phase.LF*.2; mapped_final[37]=.2; mapped_final[38]=.2; mapped_final[41]=.3; mapped_final[32]=4.8*(1.+1800./86400.)
    mapped_cover={"fraction":.1,"history_kg_m2":5.,"prior_drainage_kg_m2":.2,"shape_exponent":8.,"sigma_topo_m":25.,"next_clock":{"tile":0,"provider":0,"ordinal":34,"exact_start_seconds":61200,"exact_end_seconds":63000}}
    mapped_post_cover=copy.deepcopy(mapped_cover); mapped_post_cover["next_clock"]={"tile":0,"provider":0,"ordinal":35,"exact_start_seconds":63000,"exact_end_seconds":64800}
    mapped_column={"litter":{"enthalpy_j_m2":0.,"liquid_kg_m2":.1,"total_water_kg_m2":.1,"ice_kg_m2":0.,"capacity_state":"Free"},"soil":[{"enthalpy_j_m2":0.} for _ in range(10)]}
    mapped_pre=phase.Carry(mapped_pre_cold,5.,copy.deepcopy(mapped_cover),.1,0.,(),copy.deepcopy(mapped_column))
    mapped_post_cold=np.zeros(phase.BASE); mapped_post_cold[1]=-2.; mapped_post_cold[32]=mapped_final[32]
    mapped_post_column=copy.deepcopy(mapped_column); mapped_post_column["litter"]["liquid_kg_m2"]=.3
    mapped_post=phase.Carry(mapped_post_cold,4.81,mapped_post_cover,.3,.2,(),mapped_post_column)
    mapped_result=phase.PhaseClockResult(mapped_initial[:35],None,mapped_prefix[:35],mapped_final,0.,1800.,mapped_final[phase.COND:].copy(),.2,phase.LF*.2,mapped_initial,mapped_prefix)
    mapped=phase.reference_phase_clock(mapped_control,mapped_pre,mapped_result,mapped_post,c34_out["radiation"])
    assert abs(audit_phase_clock(mapped)["mass_residual"])<=1e-9 and set(mapped["ground"]["ledger"])==__import__('native_b_phase_v3_audit').LEDGER_KEYS
    # Disjoint wet prefix E and liquid remainder C/E must appear once in the
    # mapped canonical mass/energy component pairs.
    transfer_result=copy.deepcopy(mapped_result); transfer_post=copy.deepcopy(mapped_post)
    transfer_result.prefix_wet[phase.WET_COLD_EVAP]=.01; transfer_result.prefix_wet[phase.WET_COLD_EVAP_H]=10.
    transfer_result.final[phase.LITTER_COND]=.02; transfer_result.final[phase.LITTER_EVAP]=.03; transfer_result.final[phase.LITTER_COND_H]=20.; transfer_result.final[phase.LITTER_EVAP_H]=30.
    transfer_post.column["litter"]["liquid_kg_m2"]=.28
    transfer_post.column["litter"]["enthalpy_j_m2"]=-20.
    mapped=phase.reference_phase_clock(mapped_control,mapped_pre,transfer_result,transfer_post,c34_out["radiation"])
    gl=mapped["ground"]["ledger"]
    assert (gl["liquid_in_kg_m2"],gl["liquid_out_kg_m2"],gl["liquid_energy_in_j_m2"],gl["liquid_energy_out_j_m2"],gl["vapor_energy_in_j_m2"],gl["vapor_energy_out_j_m2"]) == (.02,.04,20.,40.,20.,40.)
    transfer_faces=[float(transfer_result.final[22+i]-transfer_result.initial_wet[22+i]) for i in range(10)]
    for mutate in (lambda g:g["post_state"]["litter"].__setitem__("liquid_kg_m2",g["post_state"]["litter"]["liquid_kg_m2"]+1e-6),lambda g:g["post_state"]["litter"].__setitem__("enthalpy_j_m2",g["post_state"]["litter"]["enthalpy_j_m2"]+.001),lambda g:g["post_state"]["soil"][0].__setitem__("enthalpy_j_m2",g["post_state"]["soil"][0]["enthalpy_j_m2"]+.001),lambda g:g["ledger"].__setitem__("vapor_energy_out_j_m2",g["ledger"]["vapor_energy_out_j_m2"]-1.)):
        bad_ground=copy.deepcopy(mapped["ground"]); mutate(bad_ground)
        reject(lambda g=bad_ground:phase._mapped_ground_closure(g,transfer_result.drainage_mass,transfer_result.drainage_enthalpy,transfer_faces),"mapped ground corruption")
    # Carry→mapper component only: exercise live Carry → advance48 →
    # mapper plumbing with the balanced 1800-s algebra state, never RHS time
    # advancement.  The factory radiation record is the real accepted clock.
    assembly_control=copy.deepcopy(mapped_control); assembly_control["clock"]["clock_ordinal"]=47
    assembly_cover=copy.deepcopy(mapped_cover); assembly_cover["next_clock"].update({"ordinal":47,"exact_start_seconds":61200,"exact_end_seconds":63000})
    assembly_column=copy.deepcopy(wet_column); assembly_column["litter"]["liquid_kg_m2"]=.1; assembly_column["litter"]["total_water_kg_m2"]=.1; assembly_column["litter"]["enthalpy_j_m2"]=0.
    for layer in assembly_column["soil"]: layer["enthalpy_j_m2"]=0.
    assembly_pre=phase.Carry(mapped_pre_cold,5.,assembly_cover,.1,0.,(),assembly_column,c_initial["native_parameters"])
    assembly_result=phase.PhaseClockResult(mapped_result.initial_cold,mapped_result.onset,mapped_result.prefix,mapped_result.final,mapped_result.prefix_elapsed_s,mapped_result.remainder_elapsed_s,mapped_result.liquid,mapped_result.drainage_mass,mapped_result.drainage_enthalpy,mapped_result.initial_wet,mapped_result.prefix_wet,c34_out)
    bad_result=copy.deepcopy(assembly_result); bad_result.final[2]+=.001
    reject(lambda:phase.advance_48_carry([assembly_control],assembly_pre,lambda _c,_s,_cap:phase.PhaseCandidate(bad_result),10.),"phase closure corruption")
    assembly_post,assembly_rows=phase.advance_48_carry([assembly_control],assembly_pre,lambda _c,_s,_cap:phase.PhaseCandidate(assembly_result),10.)
    assert len(assembly_rows)==1 and assembly_rows[0]["phase"] and assembly_rows[0]["phase_v3"]["radiation"]["raw_basis_sha256"]==c34_out["radiation"]["raw_basis_sha256"]
    assert abs(audit_phase_clock(assembly_rows[0]["phase_v3"])["mass_residual"])<=1e-9 and assembly_post.litter_water_kg_m2==.3
    # Factory assembly-only boundary: real factory/forcing/radiation/carry and
    # mapper run; only the liquid numerical integrator is identity-mocked.
    factory_control=copy.deepcopy(c34); factory_control["clock"]["clock_ordinal"]=47; factory_control["clock"]["right_endpoint_dry_snow"]=None
    factory_record=copy.deepcopy(c34_out); factory_record["identity"]["ordinal"]=47
    factory_cover={k:c34_out["pre_cover"][k] for k in ("fraction","history_kg_m2","prior_drainage_kg_m2","shape_exponent","sigma_topo_m")}
    factory_cover["next_clock"]={"tile":0,"provider":0,"ordinal":47,"exact_start_seconds":61200,"exact_end_seconds":63000}
    factory_cold=np.zeros(phase.BASE); factory_cold[2]=wet_column["litter"]["enthalpy_j_m2"]; factory_cold[3:13]=[x["enthalpy_j_m2"] for x in wet_column["soil"]]; factory_cold[32]=c34_out["pre_snow"]["age_days"]*c34_out["pre_snow"]["mass_kg_m2"]
    factory_carry=phase.Carry(factory_cold,c34_out["pre_snow"]["mass_kg_m2"],factory_cover,wet_w,0.,(),copy.deepcopy(wet_column),c_initial["native_parameters"])
    real_factory=phase.cold_or_phase_factory(basis,c_initial,wet_column,solar,{}, {47:factory_record})
    def assembly_liquid_boundary(_rhs,initial,t0,end,_cap):
        out=initial.copy(); d=1e-6; age=out[32]/out[0]; out[0]-=d; out[37]=d; out[38]=d; out[33]=phase.LF*d; out[2]+=phase.LF*d; out[41]+=d; out[32]=out[0]*(age+(end-t0)/86400.); return out
    with patch.object(phase,"_integrate_liquid",side_effect=assembly_liquid_boundary):
        factory_post,factory_rows=phase.advance_48_carry([factory_control],factory_carry,real_factory,10.)
    assert factory_rows[0]["phase"] and factory_rows[0]["phase_v3"]["radiation"] is not None
    assert abs(audit_phase_clock(factory_rows[0]["phase_v3"])["mass_residual"])<=1e-9 and factory_post.litter_water_kg_m2==wet_w+1e-6
    # Actual factory cold-complete seam.  The guarded numerical boundary is
    # mocked only to supply a balanced no-H0 terminal; factory forcing,
    # radiation, wet closure, Carry reconstruction, and the next factory
    # invocation are all live.  This is assembly evidence, not a trajectory.
    # Stay in the canonical cold-temperature domain while remaining well
    # outside the sub-step endpoint-localization band.
    cold_complete_column=copy.deepcopy(wet_column); cold_complete_tl=280.
    cold_complete_column["litter"]["enthalpy_j_m2"]=phase.LF*wet_w+(wet_cd+4218.*wet_w)*(cold_complete_tl-phase.TF)
    cold_complete_column["litter"]["temperature_k"]=cold_complete_tl
    cold_complete_cold=factory_cold.copy(); cold_complete_cold[1]=-3000.; cold_complete_cold[2]=cold_complete_column["litter"]["enthalpy_j_m2"]
    cold_complete_carry=phase.Carry(cold_complete_cold,c34_out["pre_snow"]["mass_kg_m2"],copy.deepcopy(factory_cover),wet_w,0.,(),cold_complete_column,c_initial["native_parameters"])
    guarded_inputs=[]
    def balanced_cold_complete(_cold,start,y0,end,_cap,_schema,_near):
        guarded_inputs.append(y0.copy())
        out=y0.copy(); c,e=.03,.01
        hc,he=c*phase.hv(c_forcing.air_k),e*phase.hv(cold_complete_tl)
        out[phase.WET_COLD_WATER] += c-e
        out[phase.WET_COLD_COND] = c; out[phase.WET_COLD_EVAP] = e
        out[phase.WET_COLD_COND_H] = hc; out[phase.WET_COLD_EVAP_H] = he
        out[2] += hc-he
        return end,out,None
    def cold_complete_rhs_boundary(_core,_forcing,_base,_context):
        def rhs(_t,y):
            out=np.zeros_like(y); out[phase.endpoint.H_INDEX]=1.
            return out
        return rhs
    with patch.object(phase.endpoint,"guarded_advance",side_effect=balanced_cold_complete), \
         patch.object(phase,"wet_daylight_rhs",side_effect=cold_complete_rhs_boundary):
        cold_complete_post,cold_complete_rows=phase.advance_48_carry([factory_control],cold_complete_carry,real_factory,10.)
        # Calling the real factory again is the next-clock input seam.  Its
        # mocked numeric terminal is immaterial; the captured y0 is evidence
        # that the evolved wet state was not replaced by the old Carry value.
        real_factory(factory_control,cold_complete_post,10.)
    expected_w=wet_w+.02
    expected_t=phase.TF+(cold_complete_post.cold[2]-phase.LF*expected_w)/(wet_cd+4218.*expected_w)
    cold_ref=cold_complete_rows[0]["reference"]
    assert not cold_complete_rows[0]["phase"] and cold_complete_rows[0]["ordinal"]==47
    assert cold_complete_post.litter_water_kg_m2==expected_w and cold_complete_post.column["litter"]["liquid_kg_m2"]==expected_w
    assert abs(cold_complete_post.column["litter"]["temperature_k"]-expected_t)<1e-12
    assert len(guarded_inputs)==2 and guarded_inputs[1][phase.WET_COLD_WATER]==expected_w
    assert cold_ref["final_wet"][phase.WET_COLD_WATER]==expected_w and cold_ref["gross_wet"]["litter_condensation_kg_m2"]==.03
    assert cold_complete_post.cover["next_clock"]["ordinal"]==48 and cold_complete_post.history==()
    c0={"binding":{"run_id":1},"clock":{"clock_ordinal":0}}; c1={"binding":{"run_id":1},"clock":{"clock_ordinal":1}}
    assert [x["receipt_id"] for x in phase.clock_history(c0,.1,0.)+phase.clock_history(c1,.2,.3)]==["phase-history:1:0:0:0:frost","phase-history:1:0:0:1:frost","phase-history:1:0:0:1:condensation"]
    good=clock(); audit_phase_clock(good)
    zero_d=copy.deepcopy(good); zero_d["integrals"]["drainage_kg_m2"]=0.; zero_d["integrals"]["drainage_enthalpy_j_m2"]=0.; zero_d["litter_drainage"]=None
    reject(lambda:audit_phase_clock(zero_d),"positive remainder zero drainage")
    zero_m=copy.deepcopy(good); zero_m["integrals"]["melt_kg_m2"]=0.
    reject(lambda:audit_phase_clock(zero_m),"positive remainder zero melt")
    exact_end=copy.deepcopy(good); exact_end["prefix_elapsed_s"]=1800.; exact_end["remainder_elapsed_s"]=0.; exact_end["post_snow"]=copy.deepcopy(exact_end["pre_snow"]); exact_end["integrals"]={k:0. for k in exact_end["integrals"]}; exact_end["litter_drainage"]=None; exact_end["ground"]["post_state"]=copy.deepcopy(exact_end["ground"]["pre_state"]); exact_end["ground"]["ledger"]={k:0. for k in exact_end["ground"]["ledger"]}
    audit_phase_clock(exact_end)
    exact_bad=copy.deepcopy(exact_end); exact_bad["integrals"]["drainage_kg_m2"]=.1; exact_bad["integrals"]["drainage_enthalpy_j_m2"]=phase.LF*.1; exact_bad["litter_drainage"]={"receiver_id":"litter","mass_kg_m2":.1,"enthalpy_j_m2":phase.LF*.1}
    reject(lambda:audit_phase_clock(exact_bad),"exact end liquid")
    # Complete manufactured V3 sink: schema/algebra wiring only, never a run.
    phase_rows=[]
    for i in range(48):
        row=copy.deepcopy(exact_end); row["identity"]={"tile":0,"provider":0,"ordinal":i,"exact_start_seconds":1800*i,"exact_end_seconds":1800*(i+1)}
        row["pre_cover"]["next_clock"]={"tile":0,"provider":0,"ordinal":i,"exact_start_seconds":1800*i,"exact_end_seconds":1800*(i+1)}
        row["post_cover"]["next_clock"]={"tile":0,"provider":0,"ordinal":i+1,"exact_start_seconds":1800*(i+1),"exact_end_seconds":1800*(i+2)}
        phase_rows.append(row)
    ids=[x["identity"] for x in phase_rows]
    daily={k:__import__('native_b_phase_v3_audit').ordered_binary64(x["integrals"][k] for x in phase_rows) for k in __import__('native_b_phase_v3_audit').INTEGRALS}
    rows=[audit_phase_clock(x) for x in phase_rows]
    daily.update({"phase_clock_ids":ids,"mass_residual_kg_m2":__import__('native_b_phase_v3_audit').ordered_binary64(x["mass_residual"] for x in rows),"snow_energy_residual_j_m2":__import__('native_b_phase_v3_audit').ordered_binary64(x["energy_residual"] for x in rows),"mass_scale_kg_m2":__import__('native_b_phase_v3_audit').ordered_binary64(x["mass_scale"] for x in rows),"snow_energy_scale_j_m2":__import__('native_b_phase_v3_audit').ordered_binary64(x["energy_scale"] for x in rows)})
    # The V3 fixture carries an actual accepted V2 top envelope.  Its phase
    # rows remain algebra-only, so this validates inherited grammar/custody,
    # not a physical trajectory.
    inherited=copy.deepcopy(accepted)
    cold={"control":inherited["cold_snow"]["control"],"raw_basis_sha256":inherited["cold_snow"]["raw_basis_sha256"],"initial_snow":copy.deepcopy(phase_rows[0]["pre_snow"]),"final_snow":copy.deepcopy(phase_rows[-1]["post_snow"]),"initial_cover":copy.deepcopy(phase_rows[0]["pre_cover"]),"final_cover":copy.deepcopy(phase_rows[-1]["post_cover"]),"clocks":[{"kind":"phase_v3","phase":x} for x in phase_rows],"snow_residuals":inherited["cold_snow"]["snow_residuals"],"combined_residuals":inherited["cold_snow"]["combined_residuals"]}
    sink={**inherited,"version":3,"cold_snow":cold,"phase_continuation":{"phase_clocks":copy.deepcopy(ids),"daily":daily}}
    assert len(__import__('native_b_phase_v3_audit').audit_v3_sink(sink))==48
    # Accepted daylight wire is the inherited V2 grammar base.  The V3 audit
    # projects only its cold-only interpretation away; a malformed inherited
    # request remains rejected by the immutable V2 validator.
    inherited_bad=copy.deepcopy(sink); inherited_bad["requests"][0]["duration_s"]=1
    reject(lambda:__import__('native_b_phase_v3_audit').audit_v3_sink(inherited_bad),"inherited request grammar")
    bad_cursor=copy.deepcopy(phase_rows[0]); bad_cursor["pre_cover"]["next_clock"]["ordinal"]+=1
    reject(lambda: audit_phase_clock(bad_cursor),"pre cover current-clock cursor")
    # Input joins run before phase-row integration/audit.  Preserve 47 actual
    # cold V2 bodies and replace only clock 34 with a V3-shaped candidate to
    # exercise binding, full identity/support, request, thermal, cover and
    # endpoint joins against the immutable control.
    join_phase=copy.deepcopy(mapped)
    join_phase["identity"]={"tile":0,"provider":0,"ordinal":c34["clock"]["clock_ordinal"],"exact_start_seconds":c34["clock"]["start_epoch_s"],"exact_end_seconds":c34["clock"]["end_epoch_s"]}
    join_phase["request_interval_id"]=c34["request"]["interval_id"]
    join_phase["thermal_interval_id"]=c34["clock"]["thermal_interval_id"]
    join_phase["cover_proposal_id"]=c34["clock"]["cover_proposal_id"]
    join_phase["endpoint_receipt"]=c34["clock"]["right_endpoint_dry_snow"]
    join_cold=copy.deepcopy(accepted["cold_snow"]); join_cold["clocks"]=[{"kind":"cold_v2","cold":copy.deepcopy(x)} for x in accepted["cold_snow"]["clocks"]]; join_cold["clocks"][34]={"kind":"phase_v3","phase":join_phase}
    join_sink={**copy.deepcopy(accepted),"version":3,"cold_snow":join_cold,"phase_continuation":{"phase_clocks":[copy.deepcopy(join_phase["identity"])],"daily":{}}}
    __import__('native_b_phase_v3_audit')._v3_input_joins(join_sink,join_cold,c_clocks,c_support)
    join_bad=copy.deepcopy(join_sink); join_bad["cold_snow"]["clocks"][34]["phase"]["cover_proposal_id"]+=1
    reject(lambda:__import__('native_b_phase_v3_audit').audit_v3_sink(join_bad,c_clocks,c_support),"input cover join before phase audit")
    # Mixed-wire retained cold rows are independently admitted before the
    # phase fold.  These mutations exercise missing/extra, paired-contact,
    # and occupied-snow closure failures through the actual mixed branch.
    mixed_missing=copy.deepcopy(join_sink); del mixed_missing["cold_snow"]["clocks"][0]["cold"]["snow"]["lw_j_m2"]
    reject(lambda:__import__('native_b_phase_v3_audit').audit_v3_sink(mixed_missing,c_clocks,c_support),"mixed retained missing flux")
    mixed_extra=copy.deepcopy(join_sink); mixed_extra["cold_snow"]["clocks"][0]["cold"]["ground"]["extra"]=0.
    reject(lambda:__import__('native_b_phase_v3_audit').audit_v3_sink(mixed_extra,c_clocks,c_support),"mixed retained extra ground")
    mixed_contact=copy.deepcopy(join_sink); mixed_contact["cold_snow"]["clocks"][0]["cold"]["ground"]["snow_contact_out_j_m2"]+=1.
    reject(lambda:__import__('native_b_phase_v3_audit').audit_v3_sink(mixed_contact,c_clocks,c_support),"mixed retained contact")
    occupied=next(i for i,w in enumerate(join_sink["cold_snow"]["clocks"]) if w["kind"]=="cold_v2" and w["cold"]["pre_snow"] is not None)
    mixed_closure=copy.deepcopy(join_sink); mixed_closure["cold_snow"]["clocks"][occupied]["cold"]["post_snow"]["enthalpy_j_m2"]+=1.
    reject(lambda:__import__('native_b_phase_v3_audit').audit_v3_sink(mixed_closure,c_clocks,c_support),"mixed retained snow closure")
    # A fully retained V2 clock set is admitted through the immutable complete
    # cold-body audit, including all per-clock ground/ledger/flux closures.
    retained_sink={**copy.deepcopy(accepted),"version":3,"cold_snow":copy.deepcopy(accepted["cold_snow"])}
    retained_sink["cold_snow"]["clocks"]=[{"kind":"cold_v2","cold":x} for x in accepted["cold_snow"]["clocks"]]
    __import__('native_b_phase_v3_audit')._audit_cold_clock(retained_sink["cold_snow"]["clocks"][34]["cold"],34,0)
    retained_bad=copy.deepcopy(retained_sink); retained_bad["cold_snow"]["clocks"][34]["cold"]["snow"]["lw_j_m2"]+=1.
    reject(lambda:__import__('native_b_phase_v3_audit')._audit_cold_clock(retained_bad["cold_snow"]["clocks"][34]["cold"],34,0),"retained V2 cold body")
    retained_phase=copy.deepcopy(retained_sink); retained_phase["cold_snow"]["clocks"][34]["cold"]["ground"]["soil_melt_kg_m2"][0]+=1e-6
    reject(lambda:__import__('native_b_phase_v3_audit')._audit_cold_clock(retained_phase["cold_snow"]["clocks"][34]["cold"],34,0),"retained soil phase closure")
    nullable=copy.deepcopy(retained_sink); nullable["cold_snow"]["initial_snow"]=None; nullable["cold_snow"]["final_snow"]=None
    __import__('native_b_phase_v3_audit')._v3_inherited_top(nullable,nullable["cold_snow"])
    # Actual run entry invokes the input joins before any factory/integrator.
    with tempfile.TemporaryDirectory() as tmp:
        producer=Path(tmp)/"foreign-v3.json"; producer.write_text(json.dumps(join_bad),encoding="utf-8")
        with patch.object(daylight.RawThermalBasis,"load",side_effect=AssertionError("integration reached")):
            reject(lambda:phase.run_phase_reference(accepted_control,thermal,producer,0,10.),"run entry foreign input before integration")
    phase.compare_reference_to_v3(copy.deepcopy(phase_rows),sink)
    producer_inside=copy.deepcopy(phase_rows); producer_inside[0]["integrals"]["snow_lw_j_m2"]+=.5e-6
    phase.compare_reference_to_v3(producer_inside,sink)
    producer_outside=copy.deepcopy(phase_rows); producer_outside[0]["integrals"]["snow_lw_j_m2"]+=2e-6
    reject(lambda:phase.compare_reference_to_v3(producer_outside,sink),"producer energy boundary")
    producer_id=copy.deepcopy(phase_rows); producer_id[0]["identity"]["ordinal"]+=.5e-9
    reject(lambda:phase.compare_reference_to_v3(producer_id,sink),"producer fractional identity")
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
