#!/usr/bin/env python3
"""Independent NG40 phase reference primitives; deliberately no May run entrypoint.

Cold prefixes use the accepted 35-coordinate adapter unchanged.  This module
adds only the liquid-facing continuation and explicit V3 operands.
"""
from __future__ import annotations

from dataclasses import dataclass
import argparse
import json
import math
from typing import Callable
import numpy as np
from scipy.integrate import DOP853

import native_b_phase_oracle as endpoint
import native_b_daylight_oracle as daylight
import native_b_daylight_optics as optics

TF, LF = 273.15, 333600.0
BASE, COND, EVAP, MELT, DRAIN, COND_H, EVAP_H, LITTER_WATER = 35, 35, 36, 37, 38, 39, 40, 41
PHASE_SIZE = 42


class PhaseUnsupported(ValueError):
    """Typed nonqualification boundary; never a normalization or fallback."""


@dataclass(frozen=True)
class SurfaceRates:
    sw: float
    lw: float
    sensible: float
    contact: float
    vapor: float                 # signed kg m-2 s-1, into snow positive
    air_k: float
    litter_lw: float = 0.0
    litter_sensible: float = 0.0
    faces: tuple[float, ...] = (0.0,) * 10
    litter_condensation: float = 0.0
    litter_evaporation: float = 0.0

    def finite(self) -> None:
        if (len(self.faces) != 11 or not all(math.isfinite(v) for v in (self.sw, self.lw, self.sensible, self.contact, self.vapor, self.air_k, self.litter_lw, self.litter_sensible, self.litter_condensation, self.litter_evaporation, *self.faces))):
            raise PhaseUnsupported("nonfinite phase surface rate")


@dataclass(frozen=True)
class LiquidRates:
    condensation: float
    evaporation: float
    drainage: float
    melt: float
    q: float


def hv(temperature_k: float) -> float:
    if not math.isfinite(temperature_k):
        raise PhaseUnsupported("nonfinite vapor temperature")
    return LF + 2501000.0 + 1846.0 * (temperature_k - TF)


def qsat_water(temperature_k: float, pressure_pa: float) -> float:
    ln_t=math.log(temperature_k)
    ln_e=54.842763-6763.22/temperature_k-4.210*ln_t+.000367*temperature_k+math.tanh(.0415*(temperature_k-218.8))*(53.878-1331.22/temperature_k-9.44523*ln_t+.014025*temperature_k)
    e=math.exp(ln_e)
    if not (0.<e<pressure_pa): raise PhaseUnsupported("water saturation domain")
    return .622*e/(pressure_pa-.378*e)


def cold_one_sided_rhs(cold_rhs: Callable[[float, np.ndarray], np.ndarray], endpoint_rhs: Callable[[float, np.ndarray], np.ndarray]) -> Callable:
    """Permit exact H=0 only through an explicit physical one-sided evaluator."""
    def rhs(t: float, y: np.ndarray) -> np.ndarray:
        if y.shape != (BASE,):
            raise PhaseUnsupported("cold prefix state schema")
        if y[endpoint.H_INDEX] < 0.0:
            return cold_rhs(t, y)
        if y[endpoint.H_INDEX] == 0.0:
            return endpoint_rhs(t, y)
        raise endpoint.ColdBoundaryTrial()
    return rhs


def liquid_rates(surface: SurfaceRates) -> LiquidRates:
    """NG40 liquid-face C/E, Q/Lf drainage, and m=D-C+E with typed guards."""
    surface.finite()
    c, e = max(surface.vapor, 0.0), max(-surface.vapor, 0.0)
    q = surface.sw + surface.lw + surface.sensible + surface.contact + c*hv(surface.air_k) - e*hv(TF)
    d, m = q/LF, q/LF-c+e
    if not (q > 0.0 and d > 0.0 and m > 0.0):
        raise PhaseUnsupported("nonpositive NG40 liquid rate")
    if abs(m+c-e-d) > 1e-12 or abs(q-LF*d) > 1e-8:
        raise PhaseUnsupported("NG40 rate identity")
    return LiquidRates(c, e, d, m, q)


def exact_tf_surface_rates(basis: daylight.RawThermalBasis, forcing: daylight.ColdForcing,
                           solar_context: tuple | None = None) -> Callable[[float, np.ndarray], SurfaceRates]:
    """Independent raw-optics exact-Tf liquid-face stage law, not a cold clamp."""
    ustar = .4*forcing.wind_m_s/math.log((forcing.reference_height_m-forcing.displacement_m)/forcing.momentum_roughness_m)
    transfer = forcing.pressure_pa/(287.05*forcing.air_k)*ustar
    snow_transfer = forcing.pressure_pa/(287.05*forcing.air_k)*forcing.cover*.16*forcing.wind_m_s/math.log(1000.)**2
    bare_transfer = transfer*.4/.13*(forcing.ground_roughness_m*ustar/1.5e-5)**(-.45)
    solar_cache = {}
    def surface(_t: float, y: np.ndarray) -> SurfaceRates:
        if y.shape != (PHASE_SIZE,) or y[endpoint.H_INDEX] != 0. or y[0] <= 0.: raise PhaseUnsupported("Tf stage state")
        mass, covered = float(y[0]), float(y[0])/forcing.cover
        water, h = float(y[LITTER_WATER]), float(y[2])
        cd=forcing.litter_heat_capacity_j_m2_k
        litter_k=TF+(h-LF*water)/(cd+4218.*water) if water else TF+h/cd
        soil_k=daylight.soil_temperature(y[3:13], forcing.soil_heat_capacity_j_m2_k, forcing.soil_water_kg_m2)
        if not (TF < litter_k <= 320. and np.all(soil_k > TF) and 4. <= covered <= 11.): raise PhaseUnsupported("Tf stage material domain")
        sky=basis.sky_integral(forcing.lw_down_w_m2, covered); snow=basis.material_integral(TF, covered); litter=basis.material_integral(litter_k, covered)
        a_sky,b_sky,c_sky,e_sky=sky; a_snow,b_snow,c_snow,_=snow; a_litter,b_litter,c_litter,e_litter=litter
        snow_lw=forcing.cover*(a_sky-a_snow+c_litter-c_snow)
        litter_lw=.96*(forcing.lw_down_w_m2-daylight.SIGMA*litter_k**4)+forcing.cover*(b_sky-.96*e_sky-b_litter+.96*e_litter-c_litter+c_snow)
        vapor=snow_transfer*(forcing.humidity_kg_kg-qsat_water(TF,forcing.pressure_pa))
        sensible=snow_transfer*1004.64*(forcing.air_k-TF)
        contact=2.*forcing.cover*(litter_k-TF)/(forcing.contact_resistance_m2_k_w+covered/100./daylight.snow_conductivity(TF,forcing.pressure_pa))
        faces=np.r_[(litter_k-soil_k[0])/(forcing.contact_resistance_m2_k_w+forcing.soil_resistance_m2_k_w[0]),2.*(soil_k[:-1]-soil_k[1:])/(forcing.soil_resistance_m2_k_w[:-1]+forcing.soil_resistance_m2_k_w[1:]),0.]
        litter_sensible=(1.-forcing.cover)*bare_transfer*1004.64*(forcing.air_k-litter_k)
        snow_sw=litter_sw=0.
        if solar_context is not None:
            solar_basis,hourly,mask,mu,clock_index=solar_context
            key=optics.cache_key(solar_basis,forcing.cover,mu,hourly,mask)
            table=solar_cache.setdefault(key,optics.prepare_shortwave_table(solar_basis,forcing.cover,mu,hourly,mask))
            snow_sw,litter_sw,_,_=table.evaluate(covered)[clock_index]
        return SurfaceRates(float(snow_sw),float(snow_lw),float(sensible),float(contact),float(vapor),forcing.air_k,float(litter_lw+litter_sw),float(litter_sensible),tuple(float(x) for x in faces))
    return surface


def exact_tf_endpoint_rhs(surface: Callable[[float, np.ndarray], SurfaceRates], carried_mass: float) -> Callable:
    """Cold one-sided H=0 derivative for the adapter, before liquid remainder."""
    def rhs(t: float, y: np.ndarray) -> np.ndarray:
        if y.shape != (BASE,) or y[endpoint.H_INDEX] != 0.: raise PhaseUnsupported("Tf endpoint state")
        state=np.zeros(PHASE_SIZE); state[:BASE]=y; state[0]=carried_mass+y[0]
        s=surface(t,state); f=max(s.vapor,0.); sub=max(-s.vapor,0.)
        out=np.zeros(BASE); out[0]=s.vapor; out[1]=s.sw+s.lw+s.sensible+s.contact+f*hv(s.air_k)-sub*hv(TF)
        out[2]=s.litter_lw+s.litter_sensible-s.contact-s.faces[0]; out[3:13]=-np.diff(np.asarray(s.faces))
        out[13:17]=[f,sub,f*hv(s.air_k),sub*hv(TF)]; out[17:22]=[s.lw,s.litter_lw,s.sensible,s.litter_sensible,s.contact]; out[22:32]=s.faces[:10]; out[32]=state[0]/86400.+min(s.vapor,0.)*y[32]/state[0]; out[33]=s.sw
        return out
    return rhs


def input_phase_day(control_path, day_ordinal: int) -> tuple[dict, dict, list[dict]]:
    """Actual V2 input grammar parser for an input-only 48-clock phase carry plan."""
    from pathlib import Path
    initial, support, controls = daylight.extract_v2_control(daylight.load_json(Path(control_path)))
    selected=[x for x in controls if x["day"]["identity"]["day_ordinal"] == day_ordinal]
    if len(selected)!=48: raise PhaseUnsupported("input day must provide exactly 48 physical clocks")
    if any(x["clock"]["clock_ordinal"] != n for n,x in enumerate(selected)): raise PhaseUnsupported("input clock order")
    return initial,support,selected


def liquid_rhs(surface_at_tf: Callable[[float, np.ndarray], SurfaceRates]) -> Callable:
    """Isothermal 41-coordinate RHS; all liquid gross integrals are explicit."""
    def rhs(t: float, y: np.ndarray) -> np.ndarray:
        if y.shape != (PHASE_SIZE,) or y[endpoint.H_INDEX] != 0.0 or y[0] <= 0.0:
            raise PhaseUnsupported("isothermal state")
        s = surface_at_tf(t, y.copy()); r = liquid_rates(s)
        out = np.zeros(PHASE_SIZE)
        out[0] = -r.melt
        # Retain the immutable 35-coordinate gross mapping: snow LW=17,
        # snow sensible=19, contact=21, snow SW=33.  New liquid gross terms
        # are appended below rather than inferred from their net effect.
        out[17], out[19], out[21], out[33] = s.lw, s.sensible, s.contact, s.sw
        out[18], out[20] = s.litter_lw, s.litter_sensible
        out[2] = s.litter_lw + s.litter_sensible - s.contact - s.faces[0] + LF*r.drainage
        out[3:13] = -np.diff(np.asarray(s.faces))
        out[LITTER_WATER] = r.drainage + s.litter_condensation - s.litter_evaporation
        # H stays exactly zero; phase heat is a reported diagnostic, not a state debit.
        out[COND], out[EVAP], out[MELT], out[DRAIN] = r.condensation, r.evaporation, r.melt, r.drainage
        out[COND_H], out[EVAP_H] = r.condensation*hv(s.air_k), r.evaporation*hv(TF)
        # Coordinate 32 is the extensive I*a age moment, not mean age.
        # Well-mixed melting exports current age; C/E do not dilute ice age.
        out[32] = y[0]/86400.0-r.melt*(y[32]/y[0])
        return out
    return rhs


def phase_integrals(state: np.ndarray) -> dict[str, float]:
    """Closed V3 gross map reconstructed from the retained coordinate ledger."""
    if state.shape != (PHASE_SIZE,):
        raise PhaseUnsupported("phase integral state schema")
    return {"frost_kg_m2":float(state[13]), "sublimation_kg_m2":float(state[14]),
            "condensation_kg_m2":float(state[COND]), "evaporation_kg_m2":float(state[EVAP]),
            "melt_kg_m2":float(state[MELT]), "drainage_kg_m2":float(state[DRAIN]),
            "frost_vapor_in_j_m2":float(state[15]), "sublimation_vapor_out_j_m2":float(state[16]),
            "condensation_vapor_in_j_m2":float(state[COND_H]), "evaporation_vapor_out_j_m2":float(state[EVAP_H]),
            "drainage_enthalpy_j_m2":LF*float(state[DRAIN]), "phase_heat_j_m2":LF*float(state[MELT]),
            "snow_sw_j_m2":float(state[33]), "snow_lw_j_m2":float(state[17]),
            "snow_sensible_j_m2":float(state[19]), "litter_to_snow_j_m2":float(state[21])}


@dataclass(frozen=True)
class LitterReceiver:
    water_kg_m2: float
    enthalpy_j_m2: float
    depth_m: float
    dry_density_kg_m3: float
    dry_specific_heat_j_kg_k: float


def litter_receiver_state(pre: LitterReceiver, integrated_water: float, integrated_enthalpy: float) -> tuple[float, float, float]:
    """Independent wet-litter inversion after the one paired drainage receipt."""
    total, h = pre.water_kg_m2 + integrated_water, pre.enthalpy_j_m2 + integrated_enthalpy
    cap = 1000.0*.12*pre.depth_m; cd = pre.depth_m*pre.dry_density_kg_m3*pre.dry_specific_heat_j_kg_k
    if not (math.isfinite(total) and math.isfinite(h) and 0.0 <= total < cap and cd > 0.0): raise PhaseUnsupported("wet litter capacity")
    temperature = TF + (h-LF*total)/(cd+4218.0*total) if total else TF+h/cd
    if not (TF < temperature <= 320.): raise PhaseUnsupported("warm capable litter receiver")
    return total, h, temperature


@dataclass(frozen=True)
class PhaseClockResult:
    initial_cold: np.ndarray
    onset: endpoint.EndpointRecord | None
    prefix: np.ndarray
    final: np.ndarray
    prefix_elapsed_s: float
    remainder_elapsed_s: float
    liquid: np.ndarray
    drainage_mass: float
    drainage_enthalpy: float


@dataclass(frozen=True)
class Carry:
    """Explicit carried owner state; cold mass remains delta-coordinate plus base."""
    cold: np.ndarray
    base_ice_mass: float
    cover: dict
    litter_water_kg_m2: float
    prior_drainage_kg_m2: float
    history: tuple[dict, ...]


@dataclass(frozen=True)
class ColdComplete:
    """Legitimate full-clock cold result: no H=0 event occurred."""
    cold: np.ndarray
    base_ice_mass: float


@dataclass(frozen=True)
class PhaseCandidate:
    """Qualified localized H=0 endpoint and its isothermal remainder."""
    result: PhaseClockResult


def _endpoint_receipt(control: dict) -> tuple[float, float]:
    receipt=control["clock"]["right_endpoint_dry_snow"]
    if receipt is None: return 0.,0.
    mass,energy=float(receipt["mass_kg_m2"]),float(receipt["enthalpy_j_m2"])
    if mass < 0. or not math.isfinite(energy): raise PhaseUnsupported("right endpoint receipt")
    return mass,energy


def phase_history(control: dict, result: PhaseClockResult) -> tuple[dict, ...]:
    """Stable NG40/SnowCover3 receipts from accepted fine integrals only."""
    ordinal=control["clock"]["clock_ordinal"]; binding=control["binding"]
    items=[]
    for kind,index in (("frost",13),("condensation",COND)):
        mass=float(result.prefix[index]-result.initial_cold[index]) if kind=="frost" else float(result.final[index])
        if mass>0.:
            items.append({"kind":kind,"run_id":binding["run_id"],"tile":0,"provider":0,"clock_ordinal":ordinal,
                          "receipt_id":f"phase-history:{binding['run_id']}:0:0:{ordinal}:{kind}","mass_kg_m2":mass})
    return tuple(items)


def clock_history(control: dict, frost: float, condensation: float) -> tuple[dict, ...]:
    """One accepted current-clock receipt per kind; no cumulative ledger replay."""
    ordinal=control["clock"]["clock_ordinal"]; binding=control["binding"]; items=[]
    for kind,mass in (("frost",frost),("condensation",condensation)):
        if mass>0.: items.append({"kind":kind,"run_id":binding["run_id"],"tile":0,"provider":0,"clock_ordinal":ordinal,"receipt_id":f"phase-history:{binding['run_id']}:0:0:{ordinal}:{kind}","mass_kg_m2":mass})
    return tuple(items)


def phase_cover_complete(cover: dict, pre_mass: float, endpoint_mass: float, post_mass: float,
                         prior_drainage: float, current_drainage: float, history: tuple[dict, ...]) -> dict:
    """SC-SNOWCOVER-001 v3 begin/complete map, once per physical clock."""
    f,a,n,sigma=(float(cover[k]) for k in ("fraction","history_kg_m2","shape_exponent","sigma_topo_m"))
    if not (0.<=f<=1. and a>=0. and n>0. and sigma>=0. and pre_mass>=0. and endpoint_mass>=0. and post_mass>=0. and prior_drainage>=0. and current_drainage>=0.): raise PhaseUnsupported("phase cover domain")
    if n != 200./max(10.,sigma): raise PhaseUnsupported("phase cover shape/site")
    a=max(a,pre_mass)
    if pre_mass>0.:
        if prior_drainage>0.:
            r=pre_mass/min(a,2000.)
            if not 0.<=r<=1.: raise PhaseUnsupported("phase cover drainage ratio")
            f=1.-(math.acos(2.*r-1.)/math.pi)**n
        if endpoint_mass>0.:
            f=1.-(1.-math.tanh(.1*endpoint_mass))*(1.-f)
            inverse=.5*(math.cos(math.pi*(1.-max(f,1e-6))**(1./n))+1.)
            a=min(1e8,(pre_mass+endpoint_mass)/inverse)+endpoint_mass
    elif endpoint_mass>0.:
        f=math.tanh(.1*endpoint_mass); inverse=.5*(math.cos(math.pi*(1.-max(f,1e-6))**(1./n))+1.); a=min(1e8,endpoint_mass/inverse)+endpoint_mass
    else: f=0.
    a+=sum(float(x["mass_kg_m2"]) for x in history)
    if post_mass==0.: f=a=0.
    return {"fraction":f,"history_kg_m2":a,"prior_drainage_kg_m2":current_drainage,"shape_exponent":n,"sigma_topo_m":sigma}


def advance_48_carry(controls: list[dict], carry: Carry,
                     cold_or_phase: Callable[[dict, Carry, float], ColdComplete | PhaseCandidate], max_step: float) -> tuple[Carry, list[dict]]:
    """Assembly only: callback-free custody and no selector/date phase branch.

    The 10/3 caller returns an explicit outcome: ordinary full-clock cold is
    success, while only a qualified local endpoint returns PhaseCandidate.
    This function never catches integration errors, publishes, or compares a
    producer result.
    """
    if len(controls)!=48: raise PhaseUnsupported("48-clock carry cardinality")
    rows=[]; current=carry
    for ordinal,control in enumerate(controls):
        if control["clock"]["clock_ordinal"]!=ordinal: raise PhaseUnsupported("48-clock carry order")
        h=float(current.cold[endpoint.H_INDEX])
        if h>0.: raise PhaseUnsupported("superheated carry")
        if h<0.:
            outcome=cold_or_phase(control,current,max_step)
            if isinstance(outcome,ColdComplete):
                next_cold=outcome.cold.copy(); next_base=outcome.base_ice_mass; result=None
                if next_cold.shape!=(BASE,) or next_cold[endpoint.H_INDEX]>=0.: raise PhaseUnsupported("cold complete schema")
            elif isinstance(outcome,PhaseCandidate):
                result=outcome.result; next_cold=result.final[:BASE].copy(); next_base=float(result.final[0]); next_cold[0]=0.
            else: raise PhaseUnsupported("cold/phase outcome type")
        else:
            outcome=cold_or_phase(control,current,max_step)
            if not isinstance(outcome,PhaseCandidate): raise PhaseUnsupported("isothermal carry requires phase outcome")
            result=outcome.result; next_cold=result.final[:BASE].copy(); next_base=float(result.final[0]); next_cold[0]=0.
        p,hp=_endpoint_receipt(control)
        # P/H are one right-endpoint credit after the physical interval.
        next_cold[0]+=p; next_cold[1]+=hp
        history=(clock_history(control,float(next_cold[13]-current.cold[13]),0.) if result is None else phase_history(control,result))
        drainage=0. if result is None else result.drainage_mass
        pre_mass=current.base_ice_mass+current.cold[0]
        post_mass=next_base+next_cold[0]
        cover=phase_cover_complete(current.cover,pre_mass,p,post_mass,current.prior_drainage_kg_m2,drainage,history)
        current=Carry(next_cold,next_base,cover,float(result.final[LITTER_WATER]) if result else current.litter_water_kg_m2,drainage,history)
        rows.append({"ordinal":ordinal,"phase":result is not None,"endpoint_mass_kg_m2":p,"endpoint_enthalpy_j_m2":hp,
                     "prior_drainage_next_clock_kg_m2":drainage,"history_receipts":history})
    return current,rows


def _integrate_liquid(rhs: Callable, initial: np.ndarray, t0: float, end: float, max_step: float) -> np.ndarray:
    if not (t0 <= end and max_step in (10.0, 3.0)):
        raise PhaseUnsupported("liquid clock/cap")
    if t0 == end:
        return initial.copy()
    solver = DOP853(rhs, t0, initial.copy(), end, rtol=endpoint.RTOL, atol=endpoint.ATOL,
                    max_step=max_step, first_step=min(max_step, end-t0))
    while solver.status == "running":
        solver.step()
        if solver.status == "failed":
            raise PhaseUnsupported("liquid DOP853 failure")
    if solver.t != end or solver.y[endpoint.H_INDEX] != 0.0 or solver.y[0] <= 0.0:
        raise PhaseUnsupported("liquid terminal domain")
    return np.asarray(solver.y, dtype=float).copy()


def advance_phase_clock(cold_rhs: Callable, endpoint_rhs: Callable, surface_at_tf: Callable,
                        initial_cold: np.ndarray, carried_ice_mass: float, start: float, end: float, max_step: float,
                        closure: Callable[[np.ndarray], tuple[np.ndarray, np.ndarray]]) -> PhaseClockResult:
    """One independently carried arm. Caller invokes separately for 10/3 seconds."""
    if initial_cold.shape != (BASE,) or not (math.isfinite(carried_ice_mass) and carried_ice_mass > 0.0) or end-start != 1800.0:
        raise PhaseUnsupported("phase clock input")
    physical = cold_one_sided_rhs(cold_rhs, endpoint_rhs)
    if initial_cold[endpoint.H_INDEX] < 0.0:
        onset = endpoint.guarded_endpoint(physical, start, initial_cold, end, max_step, closure)
        prefix, event = onset.second.y.copy(), onset.second.t
    elif initial_cold[endpoint.H_INDEX] == 0.0:
        onset, prefix, event = None, initial_cold.copy(), start
    else:
        raise PhaseUnsupported("superheated carried state")
    state = np.zeros(PHASE_SIZE); state[:BASE] = prefix; state[0] = carried_ice_mass + prefix[0]
    final = _integrate_liquid(liquid_rhs(surface_at_tf), state, event, end, max_step)
    liquid = final[COND:].copy()
    drainage_mass = float(final[DRAIN]); drainage_h = LF*drainage_mass
    if abs(final[MELT]+final[COND]-final[EVAP]-final[DRAIN]) > 1e-9:
        raise PhaseUnsupported("integrated NG40 mass identity")
    return PhaseClockResult(initial_cold.copy(), onset, prefix, final, event-start, end-event, liquid, drainage_mass, drainage_h)


def input_only_carry(control: dict, clock_ordinal: int) -> dict:
    """Input-derived diagnostic seam; does not claim a producer V3 or a run."""
    try:
        clock = control["clocks"][clock_ordinal]
        return {"identity": clock["identity"], "forcing": clock["request"]["forcing"], "claim": "INPUT_ONLY_NOT_PHASE_RESULT"}
    except (KeyError, IndexError, TypeError) as exc:
        raise PhaseUnsupported("input-only carry schema") from exc


def producer_v3_or_input_only(value: dict | None, control: dict | None, ordinal: int) -> dict:
    if value is not None:
        if value.get("schema") != "openwepp.native-daily-sink" or value.get("version") != 3:
            raise PhaseUnsupported("producer V3 header")
        return {"kind": "producer_v3", "value": value}
    if control is None:
        raise PhaseUnsupported("producer V3 unavailable and no input-only carry")
    return {"kind": "input_only", "value": input_only_carry(control, ordinal)}


def first_occupied_seed(v3: dict, control: dict) -> dict:
    """The sole producer seed: one audited first occupied V3 state, never reseeded."""
    if v3.get("schema")!="openwepp.native-daily-sink" or v3.get("version")!=3: raise PhaseUnsupported("V3 seed header")
    clocks=v3.get("cold_snow",{}).get("clocks")
    if not isinstance(clocks,list): raise PhaseUnsupported("V3 seed clocks")
    for wire in clocks:
        candidate=wire.get("phase") if isinstance(wire,dict) and wire.get("kind")=="phase_v3" else wire.get("cold") if isinstance(wire,dict) and wire.get("kind")=="cold_v2" else None
        if isinstance(candidate,dict) and candidate.get("identity",{}).get("ordinal")==control["clock"]["clock_ordinal"]:
            state=candidate.get("pre_snow")
            if state is None: continue
            return {"snow":state,"ground":candidate.get("ground"),"cover":candidate.get("pre_cover"),"identity":candidate["identity"]}
    raise PhaseUnsupported("qualified first occupied V3 seed unavailable")


def first_occupied_control(v3: dict, controls: list[dict]) -> tuple[int, dict, dict]:
    """Locate the first qualified occupied V3 clock after the bare input prefix."""
    for ordinal, control in enumerate(controls):
        try:
            return ordinal, control, first_occupied_seed(v3, control)
        except PhaseUnsupported:
            continue
    raise PhaseUnsupported("no qualified occupied V3 seed in selected day")


def run_phase_reference(control_path, thermal_path, producer_v3_path, day_ordinal: int, max_step: float) -> dict:
    """Executable reference assembly; caller must separately authorize invocation.

    It binds exact immutable input/raw bases and audits the producer V3 seed.
    The sole seed is the first occupied V3 prestate after the input-only bare
    prefix; all later state is carried by `advance_48_carry`.
    """
    from pathlib import Path
    if max_step not in (10.,3.): raise PhaseUnsupported("reference arm cap")
    initial,support,controls=input_phase_day(control_path,day_ordinal)
    v3=daylight.load_json(Path(producer_v3_path))
    # Full schema/custody audit happens before any candidate integration.
    from native_b_phase_v3_audit import audit_v3_sink
    audit_v3_sink(v3)
    ordinal,control,seed=first_occupied_control(v3,controls)
    basis=daylight.RawThermalBasis.load(Path(thermal_path))
    if seed["identity"] != control["clock"] | {"clock_ordinal":control["clock"]["clock_ordinal"]}:
        # Exact field sets differ between V2/V3 naming; compare immutable time/ordinal below.
        identity=seed["identity"]
        if identity["ordinal"]!=control["clock"]["clock_ordinal"] or identity["exact_start_seconds"]!=control["clock"]["start_epoch_s"]: raise PhaseUnsupported("first occupied seed identity")
    snow,ground,cover=seed["snow"],seed["ground"],seed["cover"]
    if not isinstance(ground,dict) or not isinstance(cover,dict) or not isinstance(snow,dict): raise PhaseUnsupported("V3 first occupied material carry")
    column=ground.get("pre_state")
    if not isinstance(column,dict) or not isinstance(column.get("litter"),dict) or not isinstance(column.get("soil"),list) or len(column["soil"])!=10: raise PhaseUnsupported("V3 first occupied ground carry")
    base=float(snow["mass_kg_m2"]); cold=np.r_[0.,float(snow["enthalpy_j_m2"]),float(column["litter"]["enthalpy_j_m2"]),[float(x["enthalpy_j_m2"]) for x in column["soil"]],np.zeros(19),base*float(snow["age_days"]),0.,0.]
    start_cover={k:cover[k] for k in ("fraction","history_kg_m2","prior_drainage_kg_m2","shape_exponent","sigma_topo_m")}
    carry=Carry(cold,base,start_cover,0.,float(start_cover["prior_drainage_kg_m2"]),tuple())
    selected=controls[ordinal:]
    def concrete(control: dict, current: Carry, cap: float) -> ColdComplete | PhaseCandidate:
        # Forcing/ground are rebuilt from sealed input and the carried owner.
        forcing,_=daylight.forcing_from_v2(initial,control["request"],current.cover["fraction"],current.base_ice_mass+current.cold[0],column)
        core=daylight.cold_rhs(basis,forcing,current.base_ice_mass)
        if current.cold[endpoint.H_INDEX] < 0.:
            # A complete cold arm is a valid outcome; phase localization is
            # only attempted when the explicit endpoint wrapper reports it.
            terminal=daylight.integrate_occupied_clock(basis,forcing,current.cold,cap)
            return ColdComplete(terminal,current.base_ice_mass)
        surface=exact_tf_surface_rates(basis,forcing)
        result=advance_phase_clock(core,exact_tf_endpoint_rhs(surface,current.base_ice_mass),surface,current.cold,current.base_ice_mass,control["clock"]["start_epoch_s"],control["clock"]["end_epoch_s"],cap,lambda y:(np.array([0.]),np.array([1e-6])))
        return PhaseCandidate(result)
    final,rows=advance_48_carry(selected,carry,concrete,max_step)
    return {"schema":"openwepp.phase-reference-result","version":1,"arm_max_step_s":max_step,"first_occupied_ordinal":ordinal,"input_binding":initial["binding"],"rows":rows,"final_cover":final.cover,"final_cold":final.cold.tolist()}


def main() -> None:
    """Bindable CLI plan: execution awaits root-frozen V3 seed/output allowance."""
    parser=argparse.ArgumentParser(description="independent NG40 phase-reference driver")
    parser.add_argument("--control", required=True); parser.add_argument("--day", type=int, required=True)
    parser.add_argument("--producer-v3")
    parser.add_argument("--thermal")
    parser.add_argument("--execute", action="store_true")
    args=parser.parse_args()
    initial,support,controls=input_phase_day(args.control,args.day)
    output={"schema":"openwepp.phase-reference-plan","version":1,"trajectory":"NOT_RUN","input_clocks":len(controls),"binding":initial["binding"]}
    if args.producer_v3 is None: output["status"]="TYPED_UNAVAILABLE_OUTPUT"
    else:
        source=daylight.load_json(__import__('pathlib').Path(args.producer_v3)); ordinal,_,seed=first_occupied_control(source,controls); output["first_occupied_ordinal"]=ordinal; output["first_occupied_seed"]=seed; output["status"]="BOUND_NOT_EXECUTED"
    if args.execute:
        if args.producer_v3 is None or args.thermal is None: raise PhaseUnsupported("--execute requires producer V3 and thermal basis")
        output=run_phase_reference(args.control,args.thermal,args.producer_v3,args.day,10.)
    print(json.dumps(output,sort_keys=True))


if __name__ == "__main__": main()
