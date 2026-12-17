#!/usr/bin/env python3
"""NG40/V3 algebra controls only; no May forcing, trajectory, or producer result."""
from __future__ import annotations
import json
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
    identity={"tile":0,"provider":0,"ordinal":0,"exact_start_seconds":0,"exact_end_seconds":1800}
    return {"identity":identity,"request_interval_id":1,"thermal_interval_id":2,"cover_proposal_id":3,"phase_onset_elapsed_s":1.,"prefix_elapsed_s":1.,"remainder_elapsed_s":1799.,"pre_snow":dict(state),"onset_snow":dict(state),"post_snow":dict(state),"integrals":integrals,"litter_drainage":{"receiver_id":"litter","mass_kg_m2":.5,"enthalpy_j_m2":phase.LF*.5},"age_history":{"history_receipts":[]},"ground":{"snow_contact_out_j_m2":0.},"radiation":None,"endpoint_receipt":None,"pre_cover":{},"post_cover":{}}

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
    cover=phase.phase_cover_complete({"fraction":.1,"history_kg_m2":5.,"prior_drainage_kg_m2":0.,"shape_exponent":20.,"sigma_topo_m":10.},5.,0.,4.9,.2,.3,({"mass_kg_m2":.1},))
    assert cover["prior_drainage_kg_m2"]==.3 and cover["history_kg_m2"]>=5.
    control=Path(__file__).with_name("native-b-full-may-control-r1")/"full-may-control-v2.json"
    initial,support,clocks=phase.input_phase_day(control, 0)
    assert initial["binding"]==clocks[0]["binding"] and len(clocks)==48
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
    bad=clock(); bad["integrals"]["drainage_enthalpy_j_m2"]+=1.
    reject(lambda:audit_phase_clock(bad),"rate-as-integral/drainage H")
    reject(lambda:phase.liquid_rates(phase.SurfaceRates(-1.,-1.,-1.,-1.,0.,270.)),"wrong liquid power")
    reject(lambda:phase.liquid_rhs(surface)(0.,np.zeros(phase.PHASE_SIZE)),"zero ice")
    print(json.dumps({"result":"PASS","trajectory":"NOT_RUN","controls":5,"schema":"PhaseIntegralsV3","input_only_clocks":len(clocks)},sort_keys=True))
if __name__=="__main__": main()
