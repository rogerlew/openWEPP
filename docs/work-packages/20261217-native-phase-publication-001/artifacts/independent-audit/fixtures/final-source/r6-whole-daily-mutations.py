#!/usr/bin/env python3
"""Footer alias, uncancelled-scale, and owner-compensation controls."""
import copy,json,sys
from pathlib import Path
A=Path(__file__).resolve().parents[1]; R=A.parent; sys.path.insert(0,str(A))
import native_b_phase_v3_audit as audit
import native_b_phase_reference as ref
sink=json.loads((R/"physical-matrix-execution/r6-recooling-timing/native-days/2026121701/lane-000/day-2.json").read_text())
audit.reconstruct_v3_whole_daily(sink); print("baseline: PASS")
def reject(label,mutate):
    v=copy.deepcopy(sink); mutate(v)
    try: audit.reconstruct_v3_whole_daily(v)
    except ref.PhaseUnsupported: print(label+": REJECT"); return
    raise AssertionError(label+" accepted")
reject("paired-footer-plus-0.1J",lambda v:(v["residuals"].__setitem__("energy_j_m2",v["residuals"]["energy_j_m2"]+.1),v["cold_snow"]["combined_residuals"].__setitem__("energy_j_m2",v["cold_snow"]["combined_residuals"]["energy_j_m2"]+.1)))
reject("paired-uncancelled-scale-alias",lambda v:(v["residuals"].__setitem__("energy_scale_j_m2",v["residuals"]["energy_scale_j_m2"]+1.),v["cold_snow"]["combined_residuals"].__setitem__("energy_scale_j_m2",v["cold_snow"]["combined_residuals"]["energy_scale_j_m2"]+1.)))
def owner(v):
    h=v["diagnostics"]["hourly"][23]; h["internal_owner_debits_j_m2"][0]+=1.; h["internal_receiver_credits_j_m2"][0]-=1.
reject("paired-owner-compensation",owner)
def signed_liquid_in_cancellation(v):
    # Preserve each net-energy closure while changing two uncancelled
    # authoritative receipts.  A footer that only trusts the residual cannot
    # see this; the raw receipt fold must reject it.
    h=v["diagnostics"]["hourly"][0]["ledger"]
    h["liquid_energy_in_j_m2"] += .1; h["liquid_energy_out_j_m2"] += .1
    h["vapor_energy_in_j_m2"] += .1; h["vapor_energy_out_j_m2"] += .1
reject("signed-Lin-Lout-cancellation",signed_liquid_in_cancellation)
def positive_hd_contact_cancellation(v):
    # HD is a positive, separate snow->litter receipt.  Pairing it with an
    # equal contact change keeps both local energy closures zero, but changes
    # their uncancelled scales; it must not be merged into liquid energy.
    phase=next(w["phase"] for w in v["cold_snow"]["clocks"] if w["kind"]=="phase_v3")
    phase["integrals"]["drainage_enthalpy_j_m2"] += .1
    phase["litter_drainage"]["enthalpy_j_m2"] += .1
    phase["integrals"]["litter_to_snow_j_m2"] += .1
    phase["ground"]["snow_contact_out_j_m2"] += .1
reject("positive-HD-contact-cancellation",positive_hd_contact_cancellation)
def detached_clock_hour(v):
    # An all-cold pair is sufficient: alter one half-clock and carry its
    # receiver state, leaving the hourly aggregate deliberately detached.
    cold=v["cold_snow"]["clocks"][44]["cold"]["ground"]
    phase=v["cold_snow"]["clocks"][45]["cold"]["ground"]
    cold["ledger"]["q_lw_j_m2"] += .1
    cold["post_state"]["litter"]["enthalpy_j_m2"] += .1
    phase["pre_state"]["litter"]["enthalpy_j_m2"] += .1
    phase["post_state"]["litter"]["enthalpy_j_m2"] += .1
reject("detached-clock-hourly-aggregate",detached_clock_hour)
print("r6-whole-daily-mutations: PASS")
