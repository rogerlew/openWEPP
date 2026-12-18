#!/usr/bin/env python3
"""Independent canonical (full/two-half Euler) May bare-prefix oracle.

The physical RHS is deliberately reused from the prior input-only oracle, but
the controller below is a separate implementation of SC-NATIVEGROUND-001
lines 235--265.  It neither imports Rust nor reads a producer state.
"""
from __future__ import annotations
import hashlib
import json
import math
import os
import sys
from pathlib import Path

import numpy as np

import bare_prefix_reference as physical

# Rust `powi(4)` is binary square-square.  Install that declared integer-power
# arithmetic in the independently imported physical RHS before any run.
import inspect
_rhs_scope=dict(physical.__dict__)
exec(inspect.getsource(physical.rates).replace("SIGMA*lt**4", "SIGMA*((lt*lt)*(lt*lt))"), _rhs_scope)
physical.rates=_rhs_scope["rates"]

HERE = Path(__file__).resolve().parent
RAW = physical.RAW
ABS_ENERGY = 1.0
ABS_MASS = 1.0e-3
REL = 1.0e-2
MIN_STEP = 1.0e-9
MAX_REJECTIONS = 64

class ThermalSupportLimited(Exception):
    """The contract-authorized thermal-stage support retry, not a fallback."""

def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()

def freeze(control, asset):
    """Input/source dependency identity, emitted before any numerical result."""
    deps = {"oracle": Path(__file__), "physical_rhs": HERE / "bare_prefix_reference.py"}
    return {"schema": "openwepp.canonical-euler-bare-prefix-freeze", "status": "FROZEN_BEFORE_RESULT",
            "control": str(control), "raw_basis": str(asset),
            "sha256": {"control": sha(control), "raw_basis": sha(asset),
                       **{name: sha(path) for name, path in deps.items()}},
            "profile": {"method": "forward_euler_step_doubling", "energy_abs_j_m2": ABS_ENERGY,
                        "relative": REL, "proposal_cap_s": [10.0, 3.0],
                        "default_cap_s": 900.0, "minimum_support_s": MIN_STEP,
                        "max_rejections": MAX_REJECTIONS},
            "execution_environment": {name: os.environ.get(name) for name in ("PYTHONPATH", "LD_LIBRARY_PATH", "OPENBLAS_NUM_THREADS", "OMP_NUM_THREADS", "MKL_NUM_THREADS", "NUMEXPR_NUM_THREADS")}}

def initial_column(wire):
    par = wire["initial"]["native_parameters"]
    seed = wire["initial"]["mass_temperature_seed"]
    water = np.asarray(seed["soil_total_water_kg_m2"], dtype=float)
    cd = par["litter_depth_m"] * par["litter_dry_density_kg_m3"] * par["litter_specific_heat_j_kg_k"]
    h = [cd * (seed["litter_temperature_k"] - physical.TF)]
    for i, (m, t) in enumerate(zip(water, seed["soil_temperature_k"], strict=True)):
        dry = par["soil_depth_m"][i] * (1. - par["soil_porosity"][i]) * par["soil_solid_heat_capacity_j_m3_k"][i]
        h.append(m * (physical.LF + physical.CW * (t - physical.TF)) + dry * (t - physical.TF))
    return np.asarray(h, dtype=float), water

def no_flow_assertion(wire):
    for layer in wire["hydraulics"]["layers"]:
        if abs(layer["theta_m"] - layer["field_capacity_m"]) > 1e-15 or layer["frozen_water_m"] != 0.:
            raise ValueError("hydraulic input is not thawed field-capacity no-flow")
    sub = wire["hydraulics"]["subsurface"]
    if sub["drain_enabled"] is not False or float(sub["drainage_capacity_m"]) != 0.:
        raise ValueError("hydraulic input is not no-flow")

def cfl(y, par, water):
    """All-soil-layer dry-capacity conductance CFL, independently reconstructed."""
    temps = []
    kval = []
    for i in range(10):
        t, _, ice = physical.soil_inverse(float(y[i + 1]), float(water[i]), par, i)
        if ice != 0. or t < physical.TF: raise ValueError("thawed-soil predicate failed")
        temps.append(t); kval.append(physical.soil_k(t, float(water[i]), ice, par, i))
    faces = [1. / (par["litter_depth_m"] / .1 + par["soil_depth_m"][0] / kval[0])]
    faces += [1. / (par["soil_depth_m"][i] / (2 * kval[i]) + par["soil_depth_m"][i + 1] / (2 * kval[i + 1])) for i in range(9)]
    litter_dry = par["litter_depth_m"] * par["litter_dry_density_kg_m3"] * par["litter_specific_heat_j_kg_k"]
    # SC-NG all-owner CFL: dry litter plus every soil owner.
    bounds = [.5 * litter_dry / faces[0]]
    for i in range(10):
        cdry = par["soil_depth_m"][i] * (1 - par["soil_porosity"][i]) * par["soil_solid_heat_capacity_j_m3_k"][i]
        incident = faces[i] + (faces[i + 1] if i < 9 else 0.)
        bounds.append(.5 * cdry / incident)
    return min(bounds)

def directional_ledger(y, par, water, request):
    """Uncancelled stage operands; kept apart from the RHS state sum."""
    force, b = request["forcing"], request["boundary"]
    cd=par["litter_depth_m"]*par["litter_dry_density_kg_m3"]*par["litter_specific_heat_j_kg_k"]
    lt=physical.TF+y[0]/cd; temp=[]; kval=[]
    for i in range(10):
        t,_,ice=physical.soil_inverse(float(y[i+1]),float(water[i]),par,i)
        temp.append(t); kval.append(physical.soil_k(t,float(water[i]),ice,par,i))
    rho=b["pressure_pa"]/(287.05*force["boundary_temperature_k"])
    u=.4*b["wind_m_s"]/math.log((b["reference_height_m"]-b["displacement_m"])/b["momentum_roughness_m"])
    g=(.4/.13)*(b["ground_roughness_m"]*u/1.5e-5)**(-.45)*u
    sw=(1-b["vis_albedo_1"])*(force["sw_direct_vis_w_m2"]+force["sw_diffuse_vis_w_m2"])+(1-b["nir_albedo_1"])*(force["sw_direct_nir_w_m2"]+force["sw_diffuse_nir_w_m2"])
    lw=b["emissivity_1"]*(force["lw_down_w_m2"]-physical.SIGMA*((lt*lt)*(lt*lt)))
    sens=rho*1004.64*g*(lt-force["boundary_temperature_k"])
    faces=[(lt-temp[0])/(par["litter_depth_m"]/.1+par["soil_depth_m"][0]/kval[0])]
    faces += [(temp[i]-temp[i+1])/(par["soil_depth_m"][i]/(2*kval[i])+par["soil_depth_m"][i+1]/(2*kval[i+1])) for i in range(9)]
    # The prefix's vapor/rain/drain components are independently proven zero
    # by dry/no-condensation and no-flow guards, but remain named LTE entries.
    return {"shortwave_w_m2":sw,"longwave_w_m2":lw,"sensible_out_w_m2":sens,
            "top_conduction_w_m2":faces[0],"vapor_energy_in_w_m2":0.,"vapor_energy_out_w_m2":0.,
            "rain_energy_in_w_m2":0.,"drain_energy_out_w_m2":0.,"vapor_mass_in_kg_m2_s":0.,
            "vapor_mass_out_kg_m2_s":0.,"rain_mass_in_kg_m2_s":0.,"drain_mass_out_kg_m2_s":0.,
            "selected_vapor_margin_kg_kg":physical.qsat(lt,b["pressure_pa"],lt<physical.TF)-force["specific_humidity_kg_kg"],"interfaces_downward_w_m2":faces}

def stage(y, dt, par, water, request):
    """One raw Euler stage; rates enforces dry-litter/no-condensation and warm soil."""
    forcing = request["forcing"]
    if forcing["rain_kg_m2_s"] != 0. or forcing["ground_snow_kg_m2"] != 0.:
        raise ValueError("bare prefix has hydraulic ingress")
    cd=par["litter_depth_m"]*par["litter_dry_density_kg_m3"]*par["litter_specific_heat_j_kg_k"]
    lt=physical.TF+float(y[0])/cd
    selected_qsat=physical.qsat(lt,request["boundary"]["pressure_pa"],lt<physical.TF)
    if forcing["specific_humidity_kg_kg"] > selected_qsat:
        raise ThermalSupportLimited(f"selected dry litter phase condensation support T={lt:.17g} q={forcing['specific_humidity_kg_kg']:.17g} qsat={selected_qsat:.17g}")
    try:
        r = physical.rates(y, par, forcing, request["boundary"], water)
    except ValueError as exc:
        if str(exc) in {"dry-litter condensation branch", "bare-prefix soil crossed freezing; independent frozen inverse required"}:
            raise ThermalSupportLimited(str(exc)) from exc
        raise
    if not np.all(np.isfinite(r)): raise ValueError("nonfinite RHS")
    z = y + dt * r
    if not np.all(np.isfinite(z)): raise ValueError("nonfinite Euler state")
    litter_t=physical.TF+float(z[0])/cd
    if not 250. <= litter_t <= 320.:
        raise ThermalSupportLimited(f"litter thermal support T={litter_t:.17g}")
    # Explicitly inspect each new stage state so a phase/domain departure cannot
    # be silently carried to a later RHS evaluation.
    for i in range(10):
        try:
            t, _, ice = physical.soil_inverse(float(z[i + 1]), float(water[i]), par, i)
        except ValueError as exc:
            if str(exc) == "bare-prefix soil crossed freezing; independent frozen inverse required":
                raise ThermalSupportLimited(str(exc)) from exc
            raise
        if ice != 0. or t < physical.TF: raise ValueError("Euler stage crossed thawed-soil support")
    return z, r, directional_ledger(y, par, water, request)

def owner_closure(start, end, h, d):
    def values(d):
        f=d["interfaces_downward_w_m2"]
        rate=np.asarray([d["shortwave_w_m2"]+d["longwave_w_m2"]-d["sensible_out_w_m2"]-f[0],f[0]-f[1],*[f[i]-f[i+1] for i in range(1,9)],f[9]])
        scale=np.asarray([abs(d["shortwave_w_m2"])+abs(d["longwave_w_m2"])+abs(d["sensible_out_w_m2"])+abs(f[0]),abs(f[0])+abs(f[1]),*[abs(f[i])+abs(f[i+1]) for i in range(1,9)],abs(f[9])])
        return rate,scale
    a,sa=values(d)
    # Closure scale retains both endpoint stores and all uncancelled operands.
    return (end-start)-h*a, 1.e-6+1.e-8*(np.abs(start)+np.abs(end)+h*sa)

def accept_interval(start, duration, cap, par, water, request):
    """Canonical equal-half controller, with immutable replay on every reject."""
    current = start.copy(); elapsed = 0.; proposal = min(cap, 900., cfl(current, par, water), duration)
    accepted = rejected = 0; max_scaled = 0.; closure_max = 0.; min_cfl = proposal; trace=[]
    while elapsed < duration:
        h = min(proposal, duration - elapsed, 900., cfl(current, par, water))
        min_cfl = min(min_cfl, cfl(current, par, water))
        if h < MIN_STEP: raise ValueError("NG-E-004 minimum support")
        tries = 0
        while True:
            pre = current.copy()
            try:
                coarse, _, lc = stage(current, h, par, water, request)
                first, r0, l0 = stage(current, h / 2., par, water, request)
                fine, r1, l1 = stage(first, h / 2., par, water, request)
            except ThermalSupportLimited:
                rejected += 1; tries += 1
                if tries > MAX_REJECTIONS or h / 2. < MIN_STEP: raise ValueError("NG-E-004 thermal support exhausted")
                h /= 2.
                continue
            scaled = np.abs(coarse - fine) / (ABS_ENERGY + REL * np.maximum(np.abs(coarse), np.abs(fine)))
            component_keys=("shortwave_w_m2","longwave_w_m2","sensible_out_w_m2","top_conduction_w_m2","vapor_energy_in_w_m2","vapor_energy_out_w_m2","rain_energy_in_w_m2","drain_energy_out_w_m2","vapor_mass_in_kg_m2_s","vapor_mass_out_kg_m2_s","rain_mass_in_kg_m2_s","drain_mass_out_kg_m2_s")
            coarse_ext=np.asarray([h*lc[k] for k in component_keys])
            # Preserve each fine-half integral before the final component sum.
            fine_first_ext=np.asarray([h/2*l0[k] for k in component_keys])
            fine_second_ext=np.asarray([h/2*l1[k] for k in component_keys])
            fine_ext=fine_first_ext+fine_second_ext
            ext_abs=np.asarray([ABS_ENERGY]*8+[ABS_MASS]*4)
            ext_scaled=np.abs(coarse_ext-fine_ext)/(ext_abs+REL*np.maximum(np.abs(coarse_ext),np.abs(fine_ext)))
            closure_first, closure_first_tol = owner_closure(current, first, h/2, l0)
            closure_second, closure_second_tol = owner_closure(first, fine, h/2, l1)
            if np.all(scaled <= 1.) and np.all(ext_scaled <= 1.) and np.all(np.abs(closure_first) <= closure_first_tol) and np.all(np.abs(closure_second) <= closure_second_tol):
                current = fine; elapsed += h; accepted += 1
                max_scaled = max(max_scaled, float(np.max(scaled)), float(np.max(ext_scaled))); closure_max = max(closure_max, float(np.max(np.abs(closure_first))),float(np.max(np.abs(closure_second))))
                trace.append({"start_s":elapsed,"duration_s":h,"state_pre_j_m2":pre.tolist(),"state_mid_j_m2":first.tolist(),"state_post_j_m2":fine.tolist(),"fine_first_operands":l0,"fine_second_operands":l1,"component_keys":component_keys,"coarse_external_components":coarse_ext.tolist(),"fine_first_external_components":fine_first_ext.tolist(),"fine_second_external_components":fine_second_ext.tolist(),"state_scaled_lte":scaled.tolist(),"external_scaled_lte":ext_scaled.tolist(),"first_half_owner_closure_residual_j_m2":closure_first.tolist(),"first_half_owner_closure_tolerance_j_m2":closure_first_tol.tolist(),"second_half_owner_closure_residual_j_m2":closure_second.tolist(),"second_half_owner_closure_tolerance_j_m2":closure_second_tol.tolist()})
                proposal = min(cap, 900., cfl(current, par, water), 2. * h, duration - elapsed)
                break
            rejected += 1; tries += 1
            if tries > MAX_REJECTIONS or h / 2. < MIN_STEP: raise ValueError("NG-E-004 LTE support exhausted")
            h /= 2.
    return current, {"accepted_steps": accepted, "rejected_steps": rejected, "max_scaled_lte": max_scaled,
                     "max_energy_closure_residual_j_m2": closure_max, "minimum_cfl_s": min_cfl, "accepted_step_trace":trace}

def run(control, asset):
    wire = json.loads(Path(control).read_text())
    if sha(asset) != RAW or Path(asset).stat().st_size != 9227603: raise ValueError("raw-basis custody")
    clocks = wire["days"][0]["cold_snow"]["clocks"]
    if len(clocks) != 48: raise ValueError("48-clock chronology")
    no_flow_assertion(wire)
    par = wire["initial"]["native_parameters"]; initial, water = initial_column(wire)
    arms = {}; canonical_rows = {}; convergence_rows = {}
    # Two independently initialized producer-profile arms feed the two
    # occupied continuation arms.  The 10/3 runs are retained only as tighter
    # Euler convergence evidence, never as producer-state seeds.
    for label in ("10", "3"):
        state = initial.copy(); rows = []
        for k in range(10):
            clock = clocks[k]; request = wire["days"][0]["requests"][k // 2]
            if clock["clock_ordinal"] != k or clock["start_epoch_s"] != 1800 * k or clock["end_epoch_s"] != 1800 * (k + 1): raise ValueError("prefix clock identity")
            state, trace = accept_interval(state, 1800., 900., par, water, request)
            endpoint = clock["right_endpoint_dry_snow"]
            rows.append({"clock": k, "end_s": clock["end_epoch_s"], "litter_enthalpy_j_m2": float(state[0]),
                         "soil_enthalpy_j_m2": [float(x) for x in state[1:]], "endpoint_mass_kg_m2": 0. if endpoint is None else endpoint["mass_kg_m2"],
                         "endpoint_enthalpy_j_m2": 0. if endpoint is None else endpoint["enthalpy_j_m2"], **trace})
        canonical_rows[label] = rows
        arms[label] = {"litter_enthalpy_j_m2": float(state[0]), "soil_enthalpy_j_m2": [float(x) for x in state[1:]]}
    for cap in (10., 3.):
        state = initial.copy(); rows = []
        for k in range(10):
            state, trace = accept_interval(state, 1800., cap, par, water, wire["days"][0]["requests"][k // 2])
            rows.append({"clock": k, "litter_enthalpy_j_m2": float(state[0]), "soil_enthalpy_j_m2": [float(x) for x in state[1:]], **trace})
        convergence_rows[str(int(cap))] = rows
    last = clocks[9]["right_endpoint_dry_snow"]
    p = float(last["mass_kg_m2"]); f = math.tanh(.1 * p); n = 200. / max(10., wire["cold_support"]["cover"]["sigma_topo_m"])
    inv = .5 * (math.cos(math.pi * (1 - max(f, 1.e-6)) ** (1 / n)) + 1)
    # Schema deliberately matches the continuation input; rows are cap-10 (the
    # detailed per-arm rows remain separately retained) and both terminals are independent.
    return {"schema": "openwepp.independent-may-bare-prefix", "version": 3, "method": "canonical_euler_step_doubling",
            "input_sha256": sha(control), "raw_basis_sha256": sha(asset), "arms_s": [10., 3.], "rows": canonical_rows["10"],
            "rows_by_producer_profile_arm": canonical_rows, "euler_convergence_rows_by_cap": convergence_rows, "arm_terminal": arms,
            "arrival": {"mass_kg_m2": p, "enthalpy_j_m2": float(last["enthalpy_j_m2"]), "fraction": f, "history_kg_m2": p / inv + p, "prior_drainage_kg_m2": 0.},
            "hydraulic_assertion": "every Euler stage: no rain/snow ingress, thawed soil, field-capacity no-flow, no drainage; dry litter no-condensation branch",
            "controller": {"abs_energy_j_m2": ABS_ENERGY, "relative": REL, "maximum_proposal_s": 900., "event_status": "NO_ACTIVE_EVENT_IN_DRY_THAWED_PREFIX"}}

if __name__ == "__main__":
    if len(sys.argv) not in (4, 5): raise SystemExit("usage: oracle CONTROL RAW OUTPUT [--freeze|--scalar-pow|--scalar-boundary]")
    scalar_pow=len(sys.argv)==5 and sys.argv[4]=="--scalar-pow"
    scalar_boundary=len(sys.argv)==5 and sys.argv[4]=="--scalar-boundary"
    if scalar_pow or scalar_boundary:
        # Independent binary64 integer-power grouping experiment; no producer
        # state, tolerance, or controller datum is imported.
        import inspect
        scope=dict(physical.__dict__)
        source=inspect.getsource(physical.rates)
        if scalar_pow: source=source.replace("SIGMA*lt**4", "SIGMA*(lt*lt)*(lt*lt)")
        if scalar_boundary:
            source=source.replace("lt=TF+y[0]/cd", "lt=TF+float(y[0])/cd").replace("soil_inverse(y[i+1],water[i],par,i)", "soil_inverse(float(y[i+1]),float(water[i]),par,i)").replace("soil_k(temp[i],w,ice,par,i)", "soil_k(temp[i],float(w),ice,par,i)")
        exec(source, scope)
        physical.rates=scope["rates"]
    out = freeze(sys.argv[1], sys.argv[2]) if len(sys.argv) == 5 and sys.argv[4] == "--freeze" else run(sys.argv[1], sys.argv[2])
    if scalar_pow: out["scalar_power_grouping"]="(T*T)*(T*T), independent integer-exponent binary64 experiment"
    if scalar_boundary: out["scalar_boundary_grouping"]="float scalar boundaries at independent physical RHS; no production solver/state imported"
    Path(sys.argv[3]).write_text(json.dumps(out, indent=2, sort_keys=True) + "\n")
