#!/usr/bin/env python3
"""Independent NG40 phase reference primitives; deliberately no May run entrypoint.

Cold prefixes use the accepted 35-coordinate adapter unchanged.  This module
adds only the liquid-facing continuation and explicit V3 operands.
"""
from __future__ import annotations

from dataclasses import dataclass
import argparse
import hashlib
import json
import math
import os
import sys
from pathlib import Path
from typing import Callable
import numpy as np
import scipy
import mpmath
from scipy.integrate import DOP853

# This audit owns a byte-pinned local dependency fixture.  Do not import a
# mutable working-tree helper or a producer module while reconstructing.
_DEPENDENCIES = Path(__file__).with_name("fixtures") / "dependencies"
if str(_DEPENDENCIES) not in sys.path:
    sys.path.insert(0, str(_DEPENDENCIES))

import native_b_phase_oracle as endpoint
import native_b_daylight_oracle as daylight
import native_b_daylight_optics as optics

TF, LF = 273.15, 333600.0
BASE, COND, EVAP, MELT, DRAIN, COND_H, EVAP_H, LITTER_WATER = 35, 35, 36, 37, 38, 39, 40, 41
# 0..41 are the frozen V3 liquid state.  These four receiver operands are
# deliberately appended rather than netted into snow C/E or litter enthalpy.
LITTER_COND, LITTER_EVAP, LITTER_COND_H, LITTER_EVAP_H = 42, 43, 44, 45
PHASE_SIZE = 46
# Approved reference-only wet-cold extension.  The immutable r2 endpoint
# snapshot remains 35 coordinates; this active adapter owns the appended
# evolving litter store and gross receiver ledgers.
WET_COLD_WATER, WET_COLD_COND, WET_COLD_EVAP, WET_COLD_COND_H, WET_COLD_EVAP_H = 35,36,37,38,39
WET_COLD_SIZE = 40
@dataclass(frozen=True)
class _WetColdSchema:
    """40-state companion schema accepted by the immutable endpoint adapter."""
    names: tuple[str, ...]
    tolerances: np.ndarray

    def validate(self, y: np.ndarray) -> None:
        if (y.shape != (WET_COLD_SIZE,) or len(self.names) != WET_COLD_SIZE
                or self.tolerances.shape != (WET_COLD_SIZE,) or not np.all(np.isfinite(y))
                or not np.all(np.isfinite(self.tolerances)) or not np.all(self.tolerances > 0.0)):
            raise ValueError("wet cold state/schema mismatch")


WET_COLD_SCHEMA = _WetColdSchema(
    endpoint.NAMES + ("litter_water_kg_m2", "gross_litter_condensation_kg_m2", "gross_litter_evaporation_kg_m2", "gross_litter_condensation_enthalpy_j_m2", "gross_litter_evaporation_enthalpy_j_m2"),
    np.r_[endpoint.TOLERANCES, (1e-9,1e-9,1e-9,1e-6,1e-6)])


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
    litter_sw: float = 0.0
    litter_temperature_k: float = TF

    def finite(self) -> None:
        if (len(self.faces) != 11 or not all(math.isfinite(v) for v in (self.sw, self.lw, self.sensible, self.contact, self.vapor, self.air_k, self.litter_lw, self.litter_sensible, self.litter_condensation, self.litter_evaporation, self.litter_sw, self.litter_temperature_k, *self.faces))):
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

def wet_snow_litter_contact(cover: float, litter_k: float, snow_k: float,
                            dry_resistance: float, water_kg_m2: float,
                            covered_mass: float, snow_conductivity: float) -> float:
    """NG40 wet litter + snow contact; W=0 is exactly the dry resistance."""
    depth=dry_resistance*.1
    kl=.1+.03*water_kg_m2/(1000.*depth)
    return 2.*cover*(litter_k-snow_k)/(depth/kl+covered_mass/100./snow_conductivity)


def cold_one_sided_rhs(cold_rhs: Callable[[float, np.ndarray], np.ndarray], endpoint_rhs: Callable[[float, np.ndarray], np.ndarray]) -> Callable:
    """Permit exact H=0 only through an explicit physical one-sided evaluator."""
    def rhs(t: float, y: np.ndarray) -> np.ndarray:
        if y.shape not in ((BASE,), (WET_COLD_SIZE,)):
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

def wet_cold_rhs(basis: daylight.RawThermalBasis, forcing: daylight.ColdForcing,
                 initial_mass: float, water_kg_m2: float) -> Callable:
    """Cold-side recooling RHS with wet litter caloric/conductive state.

    This is intentionally a separate reconstruction, not the dry NG36 RHS
    with a capacity tweak: both the temperature inverse and top litter face
    use the carried water once.
    """
    if water_kg_m2 <= 0.: return daylight.cold_rhs(basis,forcing,initial_mass)
    depth=forcing.contact_resistance_m2_k_w*.1; cap=1000.*.12*depth
    if not (0. < water_kg_m2 <= cap): raise PhaseUnsupported("wet cold litter capacity")
    ustar=.4*forcing.wind_m_s/math.log((forcing.reference_height_m-forcing.displacement_m)/forcing.momentum_roughness_m)
    snow_transfer=forcing.pressure_pa/(287.05*forcing.air_k)*forcing.cover*.16*forcing.wind_m_s/math.log(1000.)**2
    transfer=forcing.pressure_pa/(287.05*forcing.air_k)*ustar
    bare_transfer=transfer*.4/.13*(forcing.ground_roughness_m*ustar/1.5e-5)**(-.45)
    def rhs(_t: float,y: np.ndarray) -> np.ndarray:
        if y.shape not in ((BASE,), (WET_COLD_SIZE,)): raise PhaseUnsupported("wet cold state schema")
        water = float(y[WET_COLD_WATER]) if y.shape == (WET_COLD_SIZE,) else water_kg_m2
        if not (0. <= water <= cap): raise PhaseUnsupported("wet cold water domain")
        mass=initial_mass+float(y[0]); snow_h,litter_h=float(y[1]),float(y[2])
        snow_k=TF+snow_h/(2100.*mass); cd=forcing.litter_heat_capacity_j_m2_k
        litter_k=TF+(litter_h-LF*water)/(cd+4218.*water)
        soil_k=daylight.soil_temperature(y[3:13],forcing.soil_heat_capacity_j_m2_k,forcing.soil_water_kg_m2)
        if not (mass>0. and 265.<=snow_k<TF and TF<litter_k<=320. and np.all(soil_k>TF)): raise PhaseUnsupported("wet cold state domain")
        covered=mass/forcing.cover; snow_lw,litter_lw=basis.fluxes(covered,forcing.cover,snow_k,litter_k,forcing.lw_down_w_m2)
        vapor=snow_transfer*(forcing.humidity_kg_kg-daylight.qsat_ice(snow_k,forcing.pressure_pa)); sensible=snow_transfer*1004.64*(forcing.air_k-snow_k)
        vapor_h=hv(forcing.air_k if vapor>=0. else snow_k)*vapor
        kl=.1+.03*water/(1000.*depth)
        contact=wet_snow_litter_contact(forcing.cover,litter_k,snow_k,forcing.contact_resistance_m2_k_w,water,covered,daylight.snow_conductivity(snow_k,forcing.pressure_pa))
        faces=np.r_[(litter_k-soil_k[0])/(depth/kl+forcing.soil_resistance_m2_k_w[0]),2.*(soil_k[:-1]-soil_k[1:])/(forcing.soil_resistance_m2_k_w[:-1]+forcing.soil_resistance_m2_k_w[1:]),0.]
        litter_sensible=(1.-forcing.cover)*bare_transfer*1004.64*(forcing.air_k-litter_k)
        availability=.5*(1.-math.cos(math.pi*(water/cap)))
        ql=qsat_water(litter_k,forcing.pressure_pa)
        if forcing.humidity_kg_kg < availability*ql:
            el=(1.-forcing.cover)*bare_transfer*(availability*ql-forcing.humidity_kg_kg)
        elif forcing.humidity_kg_kg > ql:
            el=(1.-forcing.cover)*bare_transfer*(ql-forcing.humidity_kg_kg)
        else:
            el=0.
        cond,evap=max(-el,0.),max(el,0.)
        litter_vapor_h=-el*hv(litter_k if el >= 0. else forcing.air_k)
        core=np.r_[vapor,snow_lw+sensible+vapor_h+contact,litter_lw+litter_sensible+litter_vapor_h-contact-faces[0],-np.diff(faces),max(vapor,0.),max(-vapor,0.),max(vapor_h,0.),max(-vapor_h,0.),snow_lw,litter_lw,sensible,litter_sensible,contact,faces[:10],mass/86400.+min(vapor,0.)*y[32]/mass]
        if y.shape == (BASE,): return core
        # Cold thermal core is 33 coordinates; reserve the immutable daylight
        # SW slots 33/34 before appending the approved wet extension 35..39.
        return np.r_[core,0.,0.,cond-evap,cond,evap,cond*hv(forcing.air_k),evap*hv(litter_k)]
    return rhs

def wet_daylight_rhs(core_rhs: Callable, forcing: daylight.ColdForcing, initial_mass: float, solar_context: tuple) -> Callable:
    solar_basis,hourly,mask,mu,clock_index,cache=solar_context; key=optics.cache_key(solar_basis,forcing.cover,mu,hourly,mask)
    def rhs(t: float,y: np.ndarray) -> np.ndarray:
        if y.shape != (WET_COLD_SIZE,): raise PhaseUnsupported("wet daylight schema")
        out=np.asarray(core_rhs(t,y),dtype=float)
        if any(hourly):
            if key not in cache:
                cache[key]=optics.prepare_shortwave_table(solar_basis,forcing.cover,mu,hourly,mask)
            table=cache[key]
            snow,litter,_,_=table.evaluate((initial_mass+float(y[0]))/forcing.cover)[clock_index]
            out[1]+=snow; out[2]+=litter; out[33]+=snow; out[34]+=litter
        WET_COLD_SCHEMA.validate(out); return out
    return rhs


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
        # NativeGround stage_rates: wet litter conductivity, exposed sensible,
        # water-phase availability and conductive faces.  The signs here are
        # receiver signs (positive condensation/energy into litter).
        depth=forcing.contact_resistance_m2_k_w*.1
        cap=1000.*.12*depth
        if not (depth > 0. and 0. <= water <= cap): raise PhaseUnsupported("wet litter capacity")
        kl=.1+.03*water/(1000.*depth)
        contact=wet_snow_litter_contact(forcing.cover,litter_k,TF,forcing.contact_resistance_m2_k_w,water,covered,daylight.snow_conductivity(TF,forcing.pressure_pa))
        faces=np.r_[(litter_k-soil_k[0])/(depth/kl+forcing.soil_resistance_m2_k_w[0]),2.*(soil_k[:-1]-soil_k[1:])/(forcing.soil_resistance_m2_k_w[:-1]+forcing.soil_resistance_m2_k_w[1:]),0.]
        litter_sensible=(1.-forcing.cover)*bare_transfer*1004.64*(forcing.air_k-litter_k)
        availability=.5*(1.-math.cos(math.pi*(water/cap if cap else 0.)))
        ql=qsat_water(litter_k,forcing.pressure_pa)
        # stage_rates el is positive outward; preserve gross receiver split.
        if forcing.humidity_kg_kg < availability*ql:
            el=(1.-forcing.cover)*bare_transfer*(availability*ql-forcing.humidity_kg_kg)
        elif forcing.humidity_kg_kg > ql:
            el=(1.-forcing.cover)*bare_transfer*(ql-forcing.humidity_kg_kg)
        else:
            el=0.
        litter_cond=max(-el,0.); litter_evap=max(el,0.)
        litter_vapor_energy=-el*hv(litter_k if el >= 0. else forcing.air_k)
        snow_sw=litter_sw=0.
        if solar_context is not None:
            solar_basis,hourly,mask,mu,clock_index=solar_context
            key=optics.cache_key(solar_basis,forcing.cover,mu,hourly,mask)
            if key not in solar_cache:
                solar_cache[key]=optics.prepare_shortwave_table(solar_basis,forcing.cover,mu,hourly,mask)
            table=solar_cache[key]
            snow_sw,litter_sw,_,_=table.evaluate(covered)[clock_index]
        return SurfaceRates(float(snow_sw),float(snow_lw),float(sensible),float(contact),float(vapor),forcing.air_k,float(litter_lw),float(litter_sensible),tuple(float(x) for x in faces),litter_cond,litter_evap,float(litter_sw),float(litter_k))
    return surface


def exact_tf_endpoint_rhs(surface: Callable[[float, np.ndarray], SurfaceRates], carried_mass: float,
                          forcing: daylight.ColdForcing) -> Callable:
    """Cold one-sided H=0 derivative for the adapter, before liquid remainder."""
    def rhs(t: float, y: np.ndarray) -> np.ndarray:
        if y.shape != (BASE,) or y[endpoint.H_INDEX] != 0.: raise PhaseUnsupported("Tf endpoint state")
        return _tf_endpoint_core(surface, carried_mass, forcing, t, y)
    return rhs


def _tf_endpoint_core(surface: Callable[[float, np.ndarray], SurfaceRates], carried_mass: float,
                      forcing: daylight.ColdForcing, t: float, y: np.ndarray, water: float = 0.0) -> np.ndarray:
    """One-sided cold endpoint ground reconstruction with its actual litter water."""
    state=np.zeros(PHASE_SIZE); state[:BASE]=y[:BASE]; state[0]=carried_mass+y[0]
    state[LITTER_WATER]=water
    s=surface(t,state)
    # `surface` intentionally exposes liquid-water snow vapor for the
    # isothermal remainder.  The exact cold endpoint remains the ice-side
    # NG40 one-sided law at Tf while sharing every wet ground rate above.
    snow_transfer=forcing.pressure_pa/(287.05*forcing.air_k)*forcing.cover*.16*forcing.wind_m_s/math.log(1000.)**2
    vapor=snow_transfer*(forcing.humidity_kg_kg-daylight.qsat_ice(TF,forcing.pressure_pa))
    f=max(vapor,0.); sub=max(-vapor,0.)
    litter_vapor_h=s.litter_condensation*hv(s.air_k)-s.litter_evaporation*hv(TF)
    out=np.zeros(BASE); out[0]=vapor; out[1]=s.sw+s.lw+s.sensible+s.contact+f*hv(s.air_k)-sub*hv(TF)
    out[2]=s.litter_lw+s.litter_sw+s.litter_sensible+litter_vapor_h-s.contact-s.faces[0]; out[3:13]=-np.diff(np.asarray(s.faces))
    out[13:17]=[f,sub,f*hv(s.air_k),sub*hv(TF)]; out[17:22]=[s.lw,s.litter_lw,s.sensible,s.litter_sensible,s.contact]; out[22:32]=s.faces[:10]; out[32]=state[0]/86400.+min(vapor,0.)*y[32]/state[0]; out[33]=s.sw; out[34]=s.litter_sw
    return out


def wet_exact_tf_endpoint_rhs(surface: Callable[[float, np.ndarray], SurfaceRates], carried_mass: float,
                              forcing: daylight.ColdForcing) -> Callable:
    """40-coordinate H=0 law: every ground rate uses evolving wet litter W."""
    def rhs(t: float, y: np.ndarray) -> np.ndarray:
        if y.shape != (WET_COLD_SIZE,) or y[endpoint.H_INDEX] != 0.:
            raise PhaseUnsupported("wet Tf endpoint state")
        water=float(y[WET_COLD_WATER])
        core=_tf_endpoint_core(surface, carried_mass, forcing, t, y, water)
        state=np.zeros(PHASE_SIZE); state[:BASE]=y[:BASE]; state[0]=carried_mass+y[0]; state[LITTER_WATER]=water
        s=surface(t,state)
        # Liquid evaporation is a litter-side, not Tf-side, debit.
        litter_k=TF+(float(y[2])-LF*water)/(forcing.litter_heat_capacity_j_m2_k+4218.*water)
        # Replace the provisional Tf evaporation debit in the shared core
        # with this wet litter donor enthalpy exactly once.
        core[2] += s.litter_evaporation*(hv(TF)-hv(litter_k))
        return np.r_[core, s.litter_condensation-s.litter_evaporation,
                     s.litter_condensation, s.litter_evaporation,
                     s.litter_condensation*hv(s.air_k), s.litter_evaporation*hv(litter_k)]
    return rhs


def input_phase_day(control_path, day_ordinal: int) -> tuple[dict, dict, list[dict]]:
    """Actual V2 input grammar parser for an input-only 48-clock phase carry plan."""
    from pathlib import Path
    initial, support, controls = daylight.extract_v2_control(daylight.load_json(Path(control_path)))
    selected=[x for x in controls if x["day"]["identity"]["day_ordinal"] == day_ordinal]
    if len(selected)!=48: raise PhaseUnsupported("input day must provide exactly 48 physical clocks")
    if any(x["clock"]["clock_ordinal"] != 48*day_ordinal+n for n,x in enumerate(selected)): raise PhaseUnsupported("input clock order")
    return initial,support,selected


def liquid_rhs(surface_at_tf: Callable[[float, np.ndarray], SurfaceRates]) -> Callable:
    """Isothermal state with distinct snow and litter gross receiver operands."""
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
        out[18], out[20], out[34] = s.litter_lw, s.litter_sensible, s.litter_sw
        out[LITTER_COND], out[LITTER_EVAP] = s.litter_condensation, s.litter_evaporation
        out[LITTER_COND_H], out[LITTER_EVAP_H] = s.litter_condensation*hv(s.air_k), s.litter_evaporation*hv(TF)
        # Liquid-side litter evaporation is donated at its actual warm litter
        # temperature, not Tf; use the same surface-state inverse once.
        water=float(y[LITTER_WATER])
        if water < 0.0: raise PhaseUnsupported("negative litter water")
        litter_evap_h=s.litter_evaporation*hv(s.litter_temperature_k)
        out[LITTER_EVAP_H]=litter_evap_h
        out[2] = s.litter_lw+s.litter_sw+s.litter_sensible+out[LITTER_COND_H]-out[LITTER_EVAP_H]-s.contact-s.faces[0]+LF*r.drainage
        out[3:13] = -np.diff(np.asarray(s.faces))
        out[22:32] = s.faces[:10]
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


def phase_closure(initial: np.ndarray, final: np.ndarray) -> dict[str, list[float]]:
    """Independent all-receiver remainder closure, retained per physical clock."""
    if initial.shape != (PHASE_SIZE,) or final.shape != (PHASE_SIZE,): raise PhaseUnsupported("phase closure schema")
    d=final-initial; faces=d[22:32]
    snow_mass=d[0]+d[MELT]
    snow_energy=d[1]-(d[15]-d[16]+d[COND_H]-d[EVAP_H]+d[33]+d[17]+d[19]+d[21]-LF*d[DRAIN])
    litter=d[2]-(d[18]+d[34]+d[20]+d[LITTER_COND_H]-d[LITTER_EVAP_H]-d[21]-faces[0]+LF*d[DRAIN])
    soil=[d[3+i]-(faces[i]-(faces[i+1] if i<9 else 0.)) for i in range(10)]
    water=d[LITTER_WATER]-(d[DRAIN]+d[LITTER_COND]-d[LITTER_EVAP])
    # The extensive age moment has its own transport equation and no elapsed
    # coordinate in this local receiver closure; do not mislabel it as a
    # zero-change conservation residual.
    return {"residuals":[float(x) for x in (snow_mass,snow_energy,litter,*soil,water)],
            "tolerances":[1e-9,*(1e-6 for _ in range(12)),1e-9]}

def _snow_wire(mass: float, enthalpy: float, age_moment: float) -> dict:
    if mass <= 0.: raise PhaseUnsupported("phase snow wire mass")
    return {"mass_kg_m2":float(mass),"enthalpy_j_m2":float(enthalpy),"temperature_k":float(TF+enthalpy/(2100.*mass)),"thickness_m":float(mass/100.),"density_kg_m3":100.,"age_days":float(age_moment/mass)}


def _mapped_ground_closure(ground: dict, drainage_mass: float, drainage_h: float, faces: list[float]) -> None:
    """Independent mapped GroundClock litter/soil reconstruction."""
    pre,post,ledger=ground["pre_state"],ground["post_state"],ground["ledger"]
    pw,fw=float(pre["litter"]["liquid_kg_m2"]),float(post["litter"]["liquid_kg_m2"])
    ph,fh=float(pre["litter"]["enthalpy_j_m2"]),float(post["litter"]["enthalpy_j_m2"])
    if abs((fw-pw)-(drainage_mass+ledger["liquid_in_kg_m2"]-ledger["liquid_out_kg_m2"]))>1e-9: raise PhaseUnsupported("mapped ground water closure")
    rhs=ledger["q_lw_j_m2"]+ledger["q_sw_j_m2"]-ledger["sensible_j_m2"]+ledger["vapor_energy_in_j_m2"]-ledger["vapor_energy_out_j_m2"]-ground["snow_contact_out_j_m2"]-faces[0]+drainage_h
    if abs((fh-ph)-rhs)>1e-6: raise PhaseUnsupported("mapped ground litter closure")
    for i,(before,after) in enumerate(zip(pre["soil"],post["soil"],strict=True)):
        right=faces[i+1] if i<9 else 0.
        if abs((float(after["enthalpy_j_m2"])-float(before["enthalpy_j_m2"]))-(faces[i]-right))>1e-6: raise PhaseUnsupported("mapped ground soil closure")

def reference_phase_clock(control: dict, pre: Carry, result: PhaseClockResult, post: Carry, radiation: dict | None) -> dict:
    """Independent numeric-carry → adopted PhaseClockV3 map (no producer state)."""
    if result.initial_wet is None or result.prefix_wet is None:
        raise PhaseUnsupported("wet PhaseClock mapping requires retained 40-state prefix")
    if result.initial_wet.shape != (WET_COLD_SIZE,) or result.prefix_wet.shape != (WET_COLD_SIZE,) or result.final.shape != (PHASE_SIZE,):
        raise PhaseUnsupported("wet PhaseClock mapping schema")
    identity={"tile":0,"provider":0,"ordinal":int(control["clock"]["clock_ordinal"]),"exact_start_seconds":int(control["clock"]["start_epoch_s"]),"exact_end_seconds":int(control["clock"]["end_epoch_s"])}
    if radiation is not None:
        if not isinstance(radiation,dict): raise PhaseUnsupported("factory radiation custody")
        radiation=dict(radiation["radiation"] if "radiation" in radiation else radiation)
        radiation["carried_fraction"]=float(pre.cover["fraction"])
    onset_mass=pre.base_ice_mass+result.prefix[0]
    final_mass=post.base_ice_mass+post.cold[0]
    values=phase_integrals(result.final)
    values.update({"frost_kg_m2":float(result.prefix_wet[13]-result.initial_wet[13]),"sublimation_kg_m2":float(result.prefix_wet[14]-result.initial_wet[14])})
    onset_age=float(result.prefix_wet[32]/onset_mass)
    liquid_mass=float(result.final[0])
    if abs(float(result.final[32]/liquid_mass)-(onset_age+result.remainder_elapsed_s/86400.))>1e-9:
        raise PhaseUnsupported("liquid age reconstruction")
    faces=[float(result.final[22+i]-result.initial_wet[22+i]) for i in range(10)]
    ledger={key:0.0 for key in daylight.LEDGER_KEYS}
    ledger.update({"q_sw_j_m2":float(result.final[34]-result.initial_wet[34]),"q_lw_j_m2":float(result.final[18]-result.initial_wet[18]),"sensible_j_m2":-float(result.final[20]-result.initial_wet[20])})
    # Wet prefix and liquid remainder are disjoint retained gross operands.
    c=float(result.prefix_wet[WET_COLD_COND]-result.initial_wet[WET_COLD_COND]+result.final[LITTER_COND])
    e=float(result.prefix_wet[WET_COLD_EVAP]-result.initial_wet[WET_COLD_EVAP]+result.final[LITTER_EVAP])
    hc=float(result.prefix_wet[WET_COLD_COND_H]-result.initial_wet[WET_COLD_COND_H]+result.final[LITTER_COND_H])
    he=float(result.prefix_wet[WET_COLD_EVAP_H]-result.initial_wet[WET_COLD_EVAP_H]+result.final[LITTER_EVAP_H])
    ledger.update({"liquid_in_kg_m2":c,"liquid_out_kg_m2":e,"liquid_energy_in_j_m2":hc,"liquid_energy_out_j_m2":he,"vapor_energy_in_j_m2":hc,"vapor_energy_out_j_m2":he})
    ground={"pre_state":{"litter":dict(pre.column["litter"]),"soil":[dict(x) for x in pre.column["soil"]]},"post_state":{"litter":dict(post.column["litter"]),"soil":[dict(x) for x in post.column["soil"]]},"ledger":ledger,"top_litter_debit_j_m2":faces[0],"top_soil_credit_j_m2":-faces[0],"internal_owner_debits_j_m2":faces[1:],"internal_receiver_credits_j_m2":[-x for x in faces[1:]],"soil_melt_kg_m2":[0.]*10,"soil_freeze_kg_m2":[0.]*10,"snow_contact_out_j_m2":values["litter_to_snow_j_m2"]}
    drainage = None if result.drainage_mass == 0.0 else {"receiver_id":"litter","mass_kg_m2":result.drainage_mass,"enthalpy_j_m2":result.drainage_enthalpy}
    _mapped_ground_closure(ground,result.drainage_mass,result.drainage_enthalpy,faces)
    return {"identity":identity,"request_interval_id":control["request"]["interval_id"],"thermal_interval_id":control["clock"]["thermal_interval_id"],"cover_proposal_id":control["clock"]["cover_proposal_id"],"phase_onset_elapsed_s":result.prefix_elapsed_s,"prefix_elapsed_s":result.prefix_elapsed_s,"remainder_elapsed_s":result.remainder_elapsed_s,
            "pre_snow":_snow_wire(pre.base_ice_mass+pre.cold[0],pre.cold[1],pre.cold[32]),"onset_snow":_snow_wire(onset_mass,0.,result.prefix[32]),"post_snow":_snow_wire(final_mass,post.cold[1],post.cold[32]),"integrals":values,
            "litter_drainage":drainage,"age_history":{"pre_age_days":float(pre.cold[32]/(pre.base_ice_mass+pre.cold[0])),"onset_age_days":onset_age,"post_age_days":float(post.cold[32]/final_mass),"history_receipts":list(post.history),"prior_drainage_next_clock_kg_m2":post.prior_drainage_kg_m2},"ground":ground,"radiation":radiation,"endpoint_receipt":control["clock"]["right_endpoint_dry_snow"],"pre_cover":pre.cover,"post_cover":post.cover}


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
    initial_wet: np.ndarray | None = None
    prefix_wet: np.ndarray | None = None
    radiation: dict | None = None


@dataclass(frozen=True)
class Carry:
    """Explicit carried owner state; cold mass remains delta-coordinate plus base."""
    cold: np.ndarray
    base_ice_mass: float
    cover: dict
    litter_water_kg_m2: float
    prior_drainage_kg_m2: float
    history: tuple[dict, ...]
    column: dict
    thermal_parameters: dict | None = None


@dataclass(frozen=True)
class ColdComplete:
    """Legitimate full-clock cold result: no H=0 event occurred."""
    cold: np.ndarray
    base_ice_mass: float
    litter_water_kg_m2: float | None = None
    # A wet cold clock still has a 40-coordinate physical terminal state.
    # Keep it with the accepted outcome rather than silently truncating to the
    # frozen 35-coordinate cold carrier before the next physical clock.
    initial_wet: np.ndarray | None = None
    final_wet: np.ndarray | None = None
    wet_closure: dict | None = None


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
    return {"fraction":float(f),"history_kg_m2":float(a),"prior_drainage_kg_m2":float(current_drainage),"shape_exponent":float(n),"sigma_topo_m":float(sigma)}


def advance_48_carry(controls: list[dict], carry: Carry,
                     cold_or_phase: Callable[[dict, Carry, float], ColdComplete | PhaseCandidate], max_step: float) -> tuple[Carry, list[dict]]:
    """Assembly only: callback-free custody and no selector/date phase branch.

    The 10/3 caller returns an explicit outcome: ordinary full-clock cold is
    success, while only a qualified local endpoint returns PhaseCandidate.
    This function never catches integration errors, publishes, or compares a
    producer result.
    """
    if not controls or len(controls)>48: raise PhaseUnsupported("occupied suffix cardinality")
    first_ordinal=int(controls[0]["clock"]["clock_ordinal"])
    # Clock identity is global across successor days; suffix extent is local.
    if first_ordinal < 0 or len(controls) != 48-(first_ordinal % 48): raise PhaseUnsupported("occupied suffix extent")
    rows=[]; current=carry
    for offset,control in enumerate(controls):
        pre=current
        ordinal=first_ordinal+offset
        if control["clock"]["clock_ordinal"]!=ordinal: raise PhaseUnsupported("occupied suffix order")
        h=float(current.cold[endpoint.H_INDEX])
        if h>0.: raise PhaseUnsupported("superheated carry")
        if h<0.:
            outcome=cold_or_phase(control,current,max_step)
            if isinstance(outcome,ColdComplete):
                next_cold=outcome.cold.copy(); next_base=outcome.base_ice_mass; result=None
                if next_cold.shape!=(BASE,) or next_cold[endpoint.H_INDEX]>=0.: raise PhaseUnsupported("cold complete schema")
                next_water=current.litter_water_kg_m2 if outcome.litter_water_kg_m2 is None else float(outcome.litter_water_kg_m2)
                if outcome.initial_wet is not None or outcome.final_wet is not None or outcome.wet_closure is not None:
                    if (outcome.initial_wet is None or outcome.final_wet is None
                            or not isinstance(outcome.wet_closure,dict)
                            or outcome.initial_wet.shape != (WET_COLD_SIZE,)
                            or outcome.final_wet.shape != (WET_COLD_SIZE,)):
                        raise PhaseUnsupported("cold complete wet metadata")
                    wet_residuals=outcome.wet_closure.get("residuals")
                    wet_tolerances=outcome.wet_closure.get("tolerances")
                    if (not isinstance(wet_residuals,list) or not isinstance(wet_tolerances,list)
                            or len(wet_residuals) != len(wet_tolerances)
                            or any(abs(float(r)) > float(t) for r,t in zip(wet_residuals,wet_tolerances,strict=True))):
                        raise PhaseUnsupported("cold complete wet closure")
                    if abs(next_water-float(outcome.final_wet[WET_COLD_WATER])) > 1e-9:
                        raise PhaseUnsupported("cold complete wet water")
            elif isinstance(outcome,PhaseCandidate):
                result=outcome.result; next_cold=result.final[:BASE].copy(); next_base=float(result.final[0]); next_cold[0]=0.
                next_water=float(result.final[LITTER_WATER])
            else: raise PhaseUnsupported("cold/phase outcome type")
        else:
            outcome=cold_or_phase(control,current,max_step)
            if not isinstance(outcome,PhaseCandidate): raise PhaseUnsupported("isothermal carry requires phase outcome")
            result=outcome.result; next_cold=result.final[:BASE].copy(); next_base=float(result.final[0]); next_cold[0]=0.
            next_water=float(result.final[LITTER_WATER])
        p,hp=_endpoint_receipt(control)
        # P/H are one right-endpoint credit after the physical interval.
        next_cold[0]+=p; next_cold[1]+=hp
        # Factory resets gross coordinates at each clock entrance, so this is
        # a per-clock accepted frost integral, never a subtraction against a
        # previous clock's retained diagnostic ledger.
        history=(clock_history(control,float(next_cold[13]),0.) if result is None else phase_history(control,result))
        drainage=0. if result is None else result.drainage_mass
        pre_mass=pre.base_ice_mass+pre.cold[0]
        post_mass=next_base+next_cold[0]
        cover=phase_cover_complete(current.cover,pre_mass,p,post_mass,current.prior_drainage_kg_m2,drainage,history)
        prior_cursor=current.cover.get("next_clock",{})
        cover["next_clock"]={"tile":prior_cursor.get("tile"),"provider":prior_cursor.get("provider"),"ordinal":ordinal+1,
                            "exact_start_seconds":int(control["clock"]["end_epoch_s"]),
                            "exact_end_seconds":int(control["clock"]["end_epoch_s"])+1800}
        # Thermal ground carry is rebuilt from this accepted state, never
        # reseeded from a later producer row.
        water=next_water
        current=Carry(next_cold,next_base,cover,water,drainage,history,
                      _column_from_cold(current.column, next_cold, water, current.thermal_parameters),current.thermal_parameters)
        row={"ordinal":ordinal,"phase":result is not None,"endpoint_mass_kg_m2":p,"endpoint_enthalpy_j_m2":hp,
             "prior_drainage_next_clock_kg_m2":drainage,"history_receipts":history}
        if result is None:
            row["reference"]={"pre_cold":pre.cold.tolist(),"post_cold":next_cold.tolist(),"phase_onset_elapsed_s":None}
            if outcome.initial_wet is not None:
                # These are clock-local physical gross coordinates.  They are
                # retained for custody/closure; they are not fed as a later
                # clock's gross initial condition.
                row["reference"].update({"initial_wet":outcome.initial_wet.tolist(),
                                         "final_wet":outcome.final_wet.tolist(),
                                         "gross_wet":{"litter_condensation_kg_m2":float(outcome.final_wet[WET_COLD_COND]),
                                                      "litter_evaporation_kg_m2":float(outcome.final_wet[WET_COLD_EVAP]),
                                                      "litter_condensation_enthalpy_j_m2":float(outcome.final_wet[WET_COLD_COND_H]),
                                                      "litter_evaporation_enthalpy_j_m2":float(outcome.final_wet[WET_COLD_EVAP_H])},
                                         "wet_closure":outcome.wet_closure})
        else:
            liquid_start=np.zeros(PHASE_SIZE); liquid_start[:BASE]=result.prefix; liquid_start[0]=pre.base_ice_mass+result.prefix[0]
            liquid_start[COND:]=0.; liquid_start[LITTER_WATER]=result.prefix_wet[WET_COLD_WATER]
            closure=phase_closure(liquid_start,result.final)
            if any(abs(r)>t for r,t in zip(closure["residuals"],closure["tolerances"],strict=True)): raise PhaseUnsupported("liquid receiver closure "+repr(closure))
            row["reference"]={"pre_cold":result.initial_cold.tolist(),"onset_cold":result.prefix.tolist(),"post_phase":result.final.tolist(),
                              "phase_onset_elapsed_s":result.prefix_elapsed_s,"remainder_elapsed_s":result.remainder_elapsed_s,
                              "gross":phase_integrals(result.final),"closure":closure}
            # This is the independent physical map.  It deliberately uses only
            # the carried reference state and immutable input-owned control,
            # never a producer numerical row.
            row["phase_v3"] = reference_phase_clock(control, pre, result, current, result.radiation)
        rows.append(row)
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


def _cold_receiver_closure(initial: np.ndarray, base_mass: float) -> Callable[[np.ndarray], tuple[np.ndarray, np.ndarray]]:
    """Independent snow/receiver/column reconstruction for H=0 correction.

    This deliberately reconstructs the extensive snow ledger from gross terms;
    it is not an integration residual disguised as a constant callback.
    """
    pre_mass, pre_h = base_mass + float(initial[0]), float(initial[1])
    pre_litter, pre_soil = float(initial[2]), initial[3:13].copy()
    def closure(y: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        mass = (base_mass + float(y[0])) - pre_mass - float(y[13]) + float(y[14])
        energy = (float(y[1]) - pre_h - float(y[15]) + float(y[16])
                  - float(y[33]) - float(y[17]) - float(y[19]) - float(y[21]))
        litter = (float(y[2])-pre_litter-float(y[18])-float(y[20])+float(y[21])+float(y[22]))
        faces=y[22:32]
        # Ten stored faces are the upper face plus the nine interlayer faces;
        # the insulated lower face is exactly zero.  Each layer independently
        # receives left minus right, so compensating column errors cannot pass.
        soil=np.empty(10)
        for i in range(10):
            left=float(faces[i]); right=float(faces[i+1]) if i < 9 else 0.0
            soil[i]=float(y[3+i])-float(pre_soil[i])-(left-right)
        return np.r_[mass, energy, litter, soil], np.asarray((1e-9, *(1e-6 for _ in range(12))))
    return closure


def _wet_cold_receiver_closure(initial: np.ndarray, base_mass: float,
                               forcing: daylight.ColdForcing) -> Callable[[np.ndarray], tuple[np.ndarray, np.ndarray]]:
    """Independent H=0 closure for all 40 wet cold coordinates.

    The wet extension is not a disposable side ledger: it closes W=C-E and
    reconstructs litter enthalpy with distinct C*h_v(Tair) and E*h_v(Tl)
    operands, alongside every retained soil face.
    """
    if initial.shape != (WET_COLD_SIZE,):
        raise PhaseUnsupported("wet endpoint closure schema")
    pre_mass, pre_h = base_mass + float(initial[0]), float(initial[1])
    pre_litter, pre_soil = float(initial[2]), initial[3:13].copy()
    pre_water = float(initial[WET_COLD_WATER])
    def closure(y: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        if y.shape != (WET_COLD_SIZE,):
            raise PhaseUnsupported("wet endpoint closure state")
        d=y-initial; faces=d[22:32]
        mass=(base_mass+float(y[0]))-pre_mass-float(d[13])+float(d[14])
        energy=(float(y[1])-pre_h-float(d[15])+float(d[16])
                -float(d[33])-float(d[17])-float(d[19])-float(d[21]))
        # The retained 35-coordinate ledger keeps coordinate 18 as pure
        # litter LW and 34 as pure litter SW.  Wet C/E enthalpies remain
        # separate gross operands in the 40-coordinate extension.
        litter=(float(y[2])-pre_litter-float(d[18])-float(d[34])-float(d[20])
                +float(d[21])+float(faces[0])-float(d[WET_COLD_COND_H])
                +float(d[WET_COLD_EVAP_H]))
        soil=np.empty(10)
        for i in range(10):
            left=float(faces[i]); right=float(faces[i+1]) if i < 9 else 0.0
            soil[i]=float(y[3+i])-float(pre_soil[i])-(left-right)
        water=(float(y[WET_COLD_WATER])-pre_water)-float(d[WET_COLD_COND])+float(d[WET_COLD_EVAP])
        if float(d[WET_COLD_COND]) < 0.0 or float(d[WET_COLD_EVAP]) < 0.0:
            raise PhaseUnsupported("negative wet gross operand")
        air_h=float(d[WET_COLD_COND_H])-float(d[WET_COLD_COND])*hv(forcing.air_k)
        return (np.r_[mass,energy,litter,soil,water,air_h],
                np.asarray((1e-9,*(1e-6 for _ in range(12)),1e-9,1e-6)))
    return closure


def _column_from_cold(previous: dict, cold: np.ndarray, litter_water: float, thermal_parameters: dict | None = None) -> dict:
    """Carry only accepted independent thermal state into the next forcing build."""
    if cold.shape != (BASE,) or not isinstance(previous, dict):
        raise PhaseUnsupported("ground carry schema")
    out = {"litter": dict(previous["litter"]), "soil": [dict(x) for x in previous["soil"]]}
    out["litter"]["enthalpy_j_m2"] = float(cold[2])
    out["litter"]["liquid_kg_m2"] = float(litter_water)
    if "total_water_kg_m2" in out["litter"]: out["litter"]["total_water_kg_m2"] = float(litter_water)
    if "ice_kg_m2" in out["litter"]: out["litter"]["ice_kg_m2"] = 0.0
    if thermal_parameters is not None:
        p=thermal_parameters; cd=float(p["litter_depth_m"])*float(p["litter_dry_density_kg_m3"])*float(p["litter_specific_heat_j_kg_k"])
        out["litter"]["temperature_k"]=TF+(float(cold[2])-LF*litter_water)/(cd+4218.*litter_water)
        dz=np.asarray(p["soil_depth_m"],dtype=float); phi=np.asarray(p["soil_porosity"],dtype=float); cs=np.asarray(p["soil_solid_heat_capacity_j_m3_k"],dtype=float)
        for i,layer in enumerate(out["soil"]):
            water=float(layer["total_water_kg_m2"]); cap=dz[i]*(1.-phi[i])*cs[i]+4218.*water
            layer["temperature_k"]=TF+(float(cold[3+i])-LF*water)/cap
    for i, layer in enumerate(out["soil"]):
        layer["enthalpy_j_m2"] = float(cold[3+i])
    return out


def cold_or_phase_factory(basis: daylight.RawThermalBasis, initial: dict, column: dict,
                          solar_basis, solar_cache: dict, radiation_by_ordinal: dict[int, dict]) -> Callable[[dict, Carry, float], ColdComplete | PhaseCandidate]:
    """Build the actual coupled cold/H0/liquid clock owner from sealed inputs.

    A cold clock is advanced through the same low-level guarded DOP853 adapter
    used for a boundary attempt.  If no physical H0 tail is reached it returns
    the accepted terminal carry; it never falls back to the old full-clock
    cold integrator and therefore cannot hide a crossing.
    """
    def concrete(control: dict, current: Carry, cap: float) -> ColdComplete | PhaseCandidate:
        start, end = float(control["clock"]["start_epoch_s"]), float(control["clock"]["end_epoch_s"])
        if end - start != 1800.0:
            raise PhaseUnsupported("physical clock support")
        mass = current.base_ice_mass + float(current.cold[0])
        # The admitted V2 extractor intentionally rejects wet litter because
        # cold-only NG36 had no liquid store.  Retain its parameter/soil map,
        # then apply the NG40 wet caloric capacity explicitly for this owner.
        forcing_column = {"litter": dict(current.column["litter"]), "soil": current.column["soil"]}
        liquid = float(forcing_column["litter"].get("liquid_kg_m2", 0.0))
        forcing_column["litter"]["liquid_kg_m2"] = 0.0
        forcing, _ = daylight.forcing_from_v2(initial, control["request"], current.cover["fraction"], mass, forcing_column)
        # `forcing.litter_heat_capacity_j_m2_k` remains dry C_d.  Wet capacity
        # is added exactly once by the wet-litter inverse in surface rates.
        ordinal=int(control["clock"]["clock_ordinal"])
        radiation_clock=radiation_by_ordinal.get(ordinal)
        if not isinstance(radiation_clock,dict):
            raise PhaseUnsupported("producer V3 radiation trace missing")
        hourly, mask, mu = daylight.assert_daylight_radiation(radiation_clock, ordinal, control["request"], control["binding"], control["day"])
        solar_context = (solar_basis, hourly, mask, mu, ordinal % 2)
        cold_core = wet_cold_rhs(basis, forcing, current.base_ice_mass, liquid)
        wet_active = liquid > 0.0
        cold = (wet_daylight_rhs(cold_core, forcing, current.base_ice_mass, (*solar_context, solar_cache)) if wet_active
                else daylight.daylight_rhs(cold_core, forcing, current.base_ice_mass, (*solar_context, solar_cache)))
        y0 = current.cold.copy()
        # The retained cold vector carries material state and I*a, but every
        # flux/face coordinate is a *this physical-clock* integral.  Never
        # feed a prior clock's gross ledger into a new phase reconstruction.
        y0[13:32] = 0.0
        y0[33:] = 0.0
        if wet_active: y0=np.r_[y0, liquid, 0., 0., 0., 0.]
        # y0[0] is always the delta coordinate; the absolute mass above is
        # only an independently checked physical operand.
        if y0[endpoint.H_INDEX] < 0.0:
            def near(t: float, y: np.ndarray) -> bool:
                rate = np.asarray(cold(t, y.copy()), dtype=float)
                return y[endpoint.H_INDEX] < 0.0 and rate[endpoint.H_INDEX] > 0.0 and -y[endpoint.H_INDEX] / rate[endpoint.H_INDEX] <= endpoint.ENDPOINT_DT
            ta, ya, _guard = endpoint.guarded_advance(cold, start, y0, end, cap,
                                                       WET_COLD_SCHEMA if wet_active else endpoint.NATIVE_B_PHASE_SCHEMA, near)
            if not near(ta, ya):
                if wet_active:
                    wet_closure=_wet_cold_receiver_closure(y0, current.base_ice_mass, forcing)
                    residuals,tolerances=wet_closure(ya)
                    if np.any(np.abs(residuals)>tolerances):
                        raise PhaseUnsupported("cold complete wet receiver closure")
                    return ColdComplete(ya[:BASE], current.base_ice_mass, float(ya[WET_COLD_WATER]),
                                        y0.copy(), ya.copy(),
                                        {"residuals":residuals.tolist(),"tolerances":tolerances.tolist()})
                return ColdComplete(ya[:BASE], current.base_ice_mass, current.litter_water_kg_m2)
            surface = exact_tf_surface_rates(basis, forcing, solar_context)
            base_one_sided = exact_tf_endpoint_rhs(surface, current.base_ice_mass, forcing)
            if wet_active:
                one_sided=wet_exact_tf_endpoint_rhs(surface, current.base_ice_mass, forcing)
            else: one_sided=base_one_sided
            physical = cold_one_sided_rhs(cold, one_sided)
            base_closure=_cold_receiver_closure(y0[:BASE], current.base_ice_mass)
            closure=(_wet_cold_receiver_closure(y0, current.base_ice_mass, forcing) if wet_active else base_closure)
            onset = endpoint.guarded_endpoint(physical, start, y0, end, cap,
                                              closure, WET_COLD_SCHEMA if wet_active else endpoint.NATIVE_B_PHASE_SCHEMA)
            prefix, event = onset.second.y.copy(), onset.second.t
        elif y0[endpoint.H_INDEX] == 0.0:
            onset, prefix, event = None, y0, start
            surface = exact_tf_surface_rates(basis, forcing, solar_context)
        else:
            raise PhaseUnsupported("superheated carry")
        state = np.zeros(PHASE_SIZE); state[:BASE] = prefix[:BASE]
        state[0] = current.base_ice_mass + prefix[0]
        state[LITTER_WATER] = float(prefix[WET_COLD_WATER]) if wet_active else current.litter_water_kg_m2
        final = _integrate_liquid(liquid_rhs(surface), state, event, end, cap)
        drainage = float(final[DRAIN])
        result = PhaseClockResult(y0[:BASE], onset, prefix[:BASE], final, event-start, end-event,
                                  final[COND:].copy(), drainage, LF*drainage,
                                  y0.copy() if wet_active else np.r_[y0[:BASE],0.,0.,0.,0.,0.], prefix.copy() if wet_active else np.r_[prefix[:BASE],0.,0.,0.,0.,0.], radiation_clock)
        if abs(final[MELT] + final[COND] - final[EVAP] - final[DRAIN]) > 1e-9:
            raise PhaseUnsupported("integrated NG40 mass identity")
        return PhaseCandidate(result)
    return concrete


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
        # A record at the first candidate ordinal is authoritative: malformed
        # custody cannot be skipped in search of a later convenient seed.
        matches=[]
        for wire in v3.get("cold_snow",{}).get("clocks",[]):
            candidate=wire.get("phase") if isinstance(wire,dict) and wire.get("kind")=="phase_v3" else wire.get("cold") if isinstance(wire,dict) and wire.get("kind")=="cold_v2" else None
            if isinstance(candidate,dict) and candidate.get("identity",{}).get("ordinal")==control["clock"]["clock_ordinal"]:
                matches.append(candidate)
        if not matches: continue
        if len(matches)!=1: raise PhaseUnsupported("first occupied V3 uniqueness")
        if "pre_snow" not in matches[0]: raise PhaseUnsupported("first occupied V3 material")
        if matches[0]["pre_snow"] is None:
            # Legitimate immutable bare-prefix clock: its endpoint receipt is
            # folded independently before the first occupied producer ground.
            continue
        return ordinal, control, first_occupied_seed(v3, control)
    raise PhaseUnsupported("no qualified occupied V3 seed in selected day")


def fold_input_bare_prefix(controls: list[dict], first: int, support: dict) -> tuple[float, float, dict]:
    """Immutable V2 bare-prefix P/H and cover fold before the sole V3 seed."""
    sigma=float(support["cover"]["sigma_topo_m"])
    cover={"fraction":0.,"history_kg_m2":0.,"prior_drainage_kg_m2":0.,"shape_exponent":200./max(10.,sigma),"sigma_topo_m":sigma}
    mass=enthalpy=0.
    for control in controls[:first]:
        receipt=control["clock"]["right_endpoint_dry_snow"]
        p=0. if receipt is None else float(receipt["mass_kg_m2"]); h=0. if receipt is None else float(receipt["enthalpy_j_m2"])
        next_mass=mass+p
        if p>0.: cover=daylight.advance_cover(cover,mass,p,next_mass,0.)
        elif not (mass==0. and h==0.): raise PhaseUnsupported("bare prefix unsupported carry")
        mass,enthalpy=next_mass,enthalpy+h
    return mass,enthalpy,cover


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
    audit_v3_sink(v3, controls, support)
    ordinal,control,seed=first_occupied_control(v3,controls)
    basis=daylight.RawThermalBasis.load(Path(thermal_path))
    if seed["identity"] != control["clock"] | {"clock_ordinal":control["clock"]["clock_ordinal"]}:
        # Exact field sets differ between V2/V3 naming; compare immutable time/ordinal below.
        identity=seed["identity"]
        if identity["ordinal"]!=control["clock"]["clock_ordinal"] or identity["exact_start_seconds"]!=control["clock"]["start_epoch_s"]: raise PhaseUnsupported("first occupied seed identity")
    producer_snow,ground,cover=seed["snow"],seed["ground"],seed["cover"]
    prefix_mass,prefix_h,prefix_cover=fold_input_bare_prefix(controls,ordinal,support)
    if float(producer_snow["mass_kg_m2"]) != prefix_mass or float(producer_snow["enthalpy_j_m2"]) != prefix_h:
        raise PhaseUnsupported("first occupied input-prefix snow mismatch")
    for key,value in prefix_cover.items():
        if float(cover[key]) != value: raise PhaseUnsupported("first occupied input-prefix cover mismatch")
    # The sole producer seed is ground; snow/cover are independently folded
    # from immutable V2 right-endpoint receipts.  Arrival ice has age zero.
    snow={"mass_kg_m2":prefix_mass,"enthalpy_j_m2":prefix_h,"age_days":0.0}
    cover=prefix_cover
    if not isinstance(ground,dict) or not isinstance(cover,dict) or not isinstance(snow,dict): raise PhaseUnsupported("V3 first occupied material carry")
    column=ground.get("pre_state")
    if not isinstance(column,dict) or not isinstance(column.get("litter"),dict) or not isinstance(column.get("soil"),list) or len(column["soil"])!=10: raise PhaseUnsupported("V3 first occupied ground carry")
    base=float(snow["mass_kg_m2"]); cold=np.r_[0.,float(snow["enthalpy_j_m2"]),float(column["litter"]["enthalpy_j_m2"]),[float(x["enthalpy_j_m2"]) for x in column["soil"]],np.zeros(19),base*float(snow["age_days"]),0.,0.]
    start_cover={k:cover[k] for k in ("fraction","history_kg_m2","prior_drainage_kg_m2","shape_exponent","sigma_topo_m")}
    # Preserve validated physical cursor identity across the reference carry.
    start_cover["next_clock"]=dict(seed["cover"]["next_clock"])
    carry=Carry(cold,base,start_cover,float(column["litter"].get("liquid_kg_m2",0.)),float(start_cover["prior_drainage_kg_m2"]),tuple(),column,dict(initial["native_parameters"]))
    selected=controls[ordinal:]
    radiation_by_ordinal={}
    for wire in v3["cold_snow"]["clocks"]:
        candidate=wire.get("phase") if wire.get("kind")=="phase_v3" else wire.get("cold") if wire.get("kind")=="cold_v2" else None
        if isinstance(candidate,dict) and isinstance(candidate.get("identity"),dict):
            radiation_by_ordinal[candidate["identity"].get("ordinal")]=candidate
    solar_basis=optics.SolarBasis.load(); solar_cache={}
    final,rows=advance_48_carry(selected,carry,cold_or_phase_factory(basis,initial,column,solar_basis,solar_cache,radiation_by_ordinal),max_step)
    return {"schema":"openwepp.phase-reference-result","version":1,"arm_max_step_s":max_step,"first_occupied_ordinal":ordinal,"input_binding":initial["binding"],"rows":rows,"phase_clocks":[row["phase_v3"] for row in rows if row["phase"]],"final_cover":final.cover,"final_cold":final.cold.tolist()}


def _package_custody(module) -> dict:
    """Compact origin/tree fingerprint, including wheel sibling native libs."""
    root=__import__('pathlib').Path(module.__file__).resolve().parent
    roots=[root,root.parent/(root.name+".libs")]
    digest=hashlib.sha256()
    for base in roots:
        if not base.exists(): continue
        for path in sorted(p for p in base.rglob("*") if p.is_file() and "__pycache__" not in p.parts):
            digest.update(str(path.relative_to(base)).encode()+b"\0"); digest.update(hashlib.sha256(path.read_bytes()).digest())
    return {"origin":str(__import__('pathlib').Path(module.__file__).resolve()),"aggregate_sha256":digest.hexdigest()}

def validate_execution_manifest(manifest: dict, control: str, producer: str, thermal: str) -> None:
    """Bind every result-bearing byte source, not merely its pathname."""
    if set(manifest)!={"control","producer_v3","thermal","sha256","reference_sha256","adapter_sha256","dependency_sha256","numerical_environment","numerical_packages","python_abi","import_path"}: raise PhaseUnsupported("frozen manifest schema")
    if (manifest["control"],manifest["producer_v3"],manifest["thermal"]) != (control,producer,thermal): raise PhaseUnsupported("frozen output manifest binding")
    hashes=manifest["sha256"]
    if not isinstance(hashes,dict) or set(hashes)!={"control","producer_v3","thermal"}: raise PhaseUnsupported("frozen manifest hashes")
    for label,path in (("control",control),("producer_v3",producer),("thermal",thermal)):
        actual=hashlib.sha256(__import__('pathlib').Path(path).read_bytes()).hexdigest()
        if hashes[label] != actual: raise PhaseUnsupported("frozen manifest content "+label)
    here=__import__('pathlib').Path(__file__)
    dependency_root=here.with_name("fixtures")/"dependencies"
    adapter=dependency_root/"native_b_phase_oracle.py"
    if manifest["reference_sha256"] != hashlib.sha256(here.read_bytes()).hexdigest() or manifest["adapter_sha256"] != hashlib.sha256(adapter.read_bytes()).hexdigest(): raise PhaseUnsupported("frozen reference source")
    dependencies={"daylight_oracle":dependency_root/"native_b_daylight_oracle.py","daylight_optics":dependency_root/"native_b_daylight_optics.py","solar_reference":dependency_root/"solar_reference.py","v3_audit":here.with_name("native_b_phase_v3_audit.py"),"adapter":adapter,"raw_basis_asset":optics.ASSET}
    recorded=manifest["dependency_sha256"]
    if not isinstance(recorded,dict) or set(recorded)!=set(dependencies): raise PhaseUnsupported("frozen dependency schema")
    for name,path in dependencies.items():
        if recorded[name] != hashlib.sha256(path.read_bytes()).hexdigest(): raise PhaseUnsupported("frozen dependency "+name)
    executable=__import__('pathlib').Path(sys.executable).resolve()
    environment={"python_executable":sys.executable,"python_version":sys.version,"python_executable_sha256":hashlib.sha256(executable.read_bytes()).hexdigest(),"numpy":np.__version__,"scipy":scipy.__version__,"mpmath":mpmath.__version__,"ld_library_path":os.environ.get("LD_LIBRARY_PATH","")}
    if manifest["numerical_environment"] != environment: raise PhaseUnsupported("frozen numerical environment")
    expected_packages={name:_package_custody(module) for name,module in (("numpy",np),("scipy",scipy),("mpmath",mpmath))}
    if manifest.get("numerical_packages") != expected_packages: raise PhaseUnsupported("frozen numerical package custody")
    abi={"implementation":sys.implementation.name,"cache_tag":sys.implementation.cache_tag,"abiflags":sys.abiflags}
    imports={"sys_path":sys.path,"pythonpath":os.environ.get("PYTHONPATH","")}
    if manifest.get("python_abi") != abi or manifest.get("import_path") != imports: raise PhaseUnsupported("frozen python ABI/import path")

def _comparison_tolerance(path: str) -> float:
    """Frozen units by closed field/index schema; all other values are custody."""
    leaf=path.rsplit(".",1)[-1]
    if leaf in {"phase_onset_elapsed_s","prefix_elapsed_s","remainder_elapsed_s"}: return 1e-6
    if leaf in {"fraction","shape_exponent","sigma_topo_m"}: return 1e-12
    if leaf in {"history_kg_m2","prior_drainage_kg_m2"}: return 1e-9
    if leaf.endswith(("enthalpy_j_m2","energy_j_m2","_j_m2")): return 1e-6
    if any(name in path for name in ("internal_owner_debits_j_m2[","internal_receiver_credits_j_m2[","soil_faces_j_m2[")): return 1e-6
    if any(name in path for name in ("soil_melt_kg_m2[","soil_freeze_kg_m2[")): return 1e-9
    vector=any(name in path for name in ("pre_cold[","post_cold[","onset_cold[","post_phase[","initial_wet[","prefix_wet[","final[","liquid["))
    if vector and "[" in leaf and leaf.endswith("]"):
        try: i=int(leaf.rsplit("[",1)[1][:-1])
        except ValueError: raise PhaseUnsupported("comparison array path")
        # Prefix arrays are 35/40; liquid arrays are 46 and name their state
        # explicitly in the retained wire path.  HC/HE differ by layout.
        if "post_phase" in path or "final" in path or "liquid" in path:
            return 1e-6 if i in {*range(1,13),*range(15,32),33,34,39,40,44,45} else 1e-9
        return 1e-6 if i in {*range(1,13),*range(15,32),33,34,38,39} else 1e-9
    return 1e-9


def compare_carried_arms(coarse: dict, fine: dict) -> None:
    """Every retained clock/prefix must refine; a terminal-only check is invalid."""
    if len(coarse.get("rows",[])) != len(fine.get("rows",[])): raise PhaseUnsupported("arm row cardinality")
    def walk(a,b,path=""):
        if isinstance(a,dict) and isinstance(b,dict):
            if set(a)!=set(b): raise PhaseUnsupported("arm schema "+path)
            for key in a: walk(a[key],b[key],path+"."+key)
        elif isinstance(a,list) and isinstance(b,list):
            if len(a)!=len(b): raise PhaseUnsupported("arm array "+path)
            for i,(x,y) in enumerate(zip(a,b)): walk(x,y,path+f"[{i}]")
        elif isinstance(a,(int,float)) and isinstance(b,(int,float)):
            # Closure residuals are independently bounded in each arm by
            # their receiver-specific kg/m2 or J/m2 tolerance.  Comparing
            # two signed near-zero diagnostics with a generic state tolerance
            # is dimensionally invalid and can reject two valid arms.
            if ".closure.residuals[" in path:
                if not math.isfinite(float(a)) or not math.isfinite(float(b)):
                    raise PhaseUnsupported("nonfinite closure diagnostic "+path)
                return
            if ".identity." in path or path.endswith(("request_interval_id","thermal_interval_id","cover_proposal_id")):
                if type(a) is not type(b) or a != b: raise PhaseUnsupported("producer custody "+path)
                return
            tol=_comparison_tolerance(path)
            if not math.isfinite(float(a)) or not math.isfinite(float(b)) or abs(float(a)-float(b))>tol: raise PhaseUnsupported("10/3 retained component "+path)
        elif a!=b: raise PhaseUnsupported("10/3 custody "+path)
    walk(coarse["rows"],fine["rows"],"rows")

def compare_reference_to_v3(reference_rows: list[dict], sink: dict) -> None:
    """Closed NG40 V3 comparison: every phase state, gross, receiver and ID.

    `reference_rows` are independently reconstructed PhaseClockV3 rows, in
    physical clock order.  This is deliberately not a terminal/daily delta.
    """
    from native_b_phase_v3_audit import audit_v3_sink
    audit_v3_sink(sink)
    producer=[w["phase"] for w in sink["cold_snow"]["clocks"] if w["kind"]=="phase_v3"]
    if len(reference_rows)!=len(producer): raise PhaseUnsupported("producer phase cardinality")
    def compare(a,b,path=""):
        if isinstance(a,dict) and isinstance(b,dict):
            if set(a)!=set(b): raise PhaseUnsupported("producer schema "+path)
            for k in a: compare(a[k],b[k],path+"."+k)
        elif isinstance(a,list) and isinstance(b,list):
            if len(a)!=len(b): raise PhaseUnsupported("producer array "+path)
            for i,(x,y) in enumerate(zip(a,b)): compare(x,y,path+f"[{i}]")
        elif isinstance(a,(int,float)) and isinstance(b,(int,float)):
            if ".identity." in path or path.endswith(("request_interval_id","thermal_interval_id","cover_proposal_id")):
                if type(a) is not type(b) or a != b: raise PhaseUnsupported("producer custody "+path)
                return
            tol=_comparison_tolerance(path)
            if not math.isfinite(float(a)) or not math.isfinite(float(b)) or abs(float(a)-float(b))>tol: raise PhaseUnsupported("producer mismatch "+path)
        elif a!=b: raise PhaseUnsupported("producer custody "+path)
    for i,(reference,wire) in enumerate(zip(reference_rows,producer)): compare(reference,wire,f"clock[{i}]")


def main() -> None:
    """Bindable CLI plan: execution awaits root-frozen V3 seed/output allowance."""
    parser=argparse.ArgumentParser(description="independent NG40 phase-reference driver")
    parser.add_argument("--control", required=True); parser.add_argument("--day", type=int, required=True)
    parser.add_argument("--producer-v3")
    parser.add_argument("--thermal")
    parser.add_argument("--output-manifest", help="root-frozen output binding required for --execute")
    parser.add_argument("--execute", action="store_true")
    args=parser.parse_args()
    initial,support,controls=input_phase_day(args.control,args.day)
    output={"schema":"openwepp.phase-reference-plan","version":1,"trajectory":"NOT_RUN","input_clocks":len(controls),"binding":initial["binding"]}
    if args.producer_v3 is None: output["status"]="TYPED_UNAVAILABLE_OUTPUT"
    else:
        source=daylight.load_json(__import__('pathlib').Path(args.producer_v3)); ordinal,_,seed=first_occupied_control(source,controls); output["first_occupied_ordinal"]=ordinal; output["first_occupied_seed"]=seed; output["status"]="BOUND_NOT_EXECUTED"
    if args.execute:
        if args.producer_v3 is None or args.thermal is None or args.output_manifest is None: raise PhaseUnsupported("--execute requires producer V3, thermal basis, and frozen output manifest")
        manifest=daylight.load_json(__import__('pathlib').Path(args.output_manifest))
        validate_execution_manifest(manifest,args.control,args.producer_v3,args.thermal)
        coarse=run_phase_reference(args.control,args.thermal,args.producer_v3,args.day,10.)
        fine=run_phase_reference(args.control,args.thermal,args.producer_v3,args.day,3.)
        compare_carried_arms(coarse,fine)
        # The producer sink is independently audited above and every mapped
        # phase clock is compared here; unavailable producer output is never
        # substituted as reference rows.
        sink=daylight.load_json(__import__('pathlib').Path(args.producer_v3))
        compare_reference_to_v3(coarse["phase_clocks"],sink)
        compare_reference_to_v3(fine["phase_clocks"],sink)
        a,b=np.asarray(coarse["final_cold"]),np.asarray(fine["final_cold"])
        if a.shape != (BASE,) or b.shape != (BASE,) or np.max(np.abs(a-b)/endpoint.TOLERANCES) > 1.0:
            raise PhaseUnsupported("10/3 carried-arm refinement")
        output={"schema":"openwepp.phase-reference-comparison","version":1,"manifest":manifest,"coarse":coarse,"fine":fine,"status":"EXECUTED_BOTH_ARMS"}
    print(json.dumps(output,sort_keys=True))


if __name__ == "__main__": main()
