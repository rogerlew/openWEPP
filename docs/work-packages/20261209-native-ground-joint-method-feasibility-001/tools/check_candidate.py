"""Independent BS32 stage physics, quadrature, dense phase and closure audit.

Constitutive functions are reused from the prior independent Python audit, never
from candidate Rust. This file does not run or select a production model.
"""
import argparse
import copy
import gzip
import json
import math
from dataclasses import asdict
from pathlib import Path
from typing import Any
import compare_reference as reference
from run_candidate import verify_run

G = reference.GROUND
# Explicitly reuse the previously reviewed independent physical definitions.
_number = G._number
neutral_ground_conductance_m_s = G.neutral_ground_conductance_m_s
R_DRY_AIR_J_KG_K = G.R_DRY_AIR_J_KG_K
CP_AIR_J_KG_K = G.CP_AIR_J_KG_K
SIGMA_W_M2_K4 = G.SIGMA_W_M2_K4
litter_phase_vapor_fluxes = G.litter_phase_vapor_fluxes
litter_conductivity_w_m_k = G.litter_conductivity_w_m_k
soil_conductivity_w_m_k = G.soil_conductivity_w_m_k
litter_soil_flux_w_m2 = G.litter_soil_flux_w_m2
internal_soil_flux_w_m2 = G.internal_soil_flux_w_m2
litter_mass_closure = G.litter_mass_closure
litter_energy_closure = G.litter_energy_closure
phase_mass_closures = G.phase_mass_closures
soil_layer_energy_closure = G.soil_layer_energy_closure
system_energy_closure = G.system_energy_closure
closure_result = G.closure_result
MASS_ABS_CLOSURE_KG_M2 = G.MASS_ABS_CLOSURE_KG_M2
ENERGY_ABS_CLOSURE_J_M2 = G.ENERGY_ABS_CLOSURE_J_M2

def rates(state, forcing, boundary, parameters):
    label = "stage"
    litter_pre, soil_pre = state
    boundary_temperature = _number(forcing.get("temperature_k"), f"{label}.forcing.temperature_k")
    pressure = _number(boundary.get("pressure_pa"), "boundary.pressure_pa")
    conductance = neutral_ground_conductance_m_s(
        _number(boundary.get("wind_m_s"), "boundary.wind_m_s"),
        _number(boundary.get("reference_height_m"), "boundary.reference_height_m"),
        _number(boundary.get("displacement_m"), "boundary.displacement_m"),
        _number(boundary.get("momentum_roughness_m"), "boundary.momentum_roughness_m"),
        _number(boundary.get("ground_roughness_m"), "boundary.ground_roughness_m"),
        _number(boundary.get("pai"), "boundary.pai"),
    )
    density = pressure / (R_DRY_AIR_J_KG_K * boundary_temperature)
    visible = _number(forcing.get("sw_direct_vis_w_m2"), f"{label}.forcing.sw_direct_vis_w_m2") + _number(
        forcing.get("sw_diffuse_vis_w_m2"), f"{label}.forcing.sw_diffuse_vis_w_m2"
    )
    near_ir = _number(forcing.get("sw_direct_nir_w_m2"), f"{label}.forcing.sw_direct_nir_w_m2") + _number(
        forcing.get("sw_diffuse_nir_w_m2"), f"{label}.forcing.sw_diffuse_nir_w_m2"
    )
    q_sw = (1.0 - _number(boundary.get("vis_albedo"), "boundary.vis_albedo")) * visible + (
        1.0 - _number(boundary.get("nir_albedo"), "boundary.nir_albedo")
    ) * near_ir
    q_lw = _number(boundary.get("emissivity"), "boundary.emissivity") * (
        _number(forcing.get("lw_down_w_m2"), f"{label}.forcing.lw_down_w_m2")
        - SIGMA_W_M2_K4 * litter_pre.temperature_k**4
    )
    sensible = density * CP_AIR_J_KG_K * conductance * (
        litter_pre.temperature_k - boundary_temperature
    )
    liquid_flux, ice_flux = litter_phase_vapor_fluxes(
        litter_pre,
        parameters.litter_capacity_kg_m2,
        boundary_temperature,
        _number(forcing.get("specific_humidity_kg_kg"), f"{label}.forcing.specific_humidity_kg_kg"),
        pressure,
        conductance,
    )
    litter_k = litter_conductivity_w_m_k(
        litter_pre.liquid_kg_m2, parameters.litter_depth_m
    )
    soil_k = [
        soil_conductivity_w_m_k(state, soil_parameters)
        for state, soil_parameters in zip(soil_pre, parameters.soil, strict=True)
    ]
    faces = [
        litter_soil_flux_w_m2(
            litter_pre.temperature_k,
            soil_pre[0].temperature_k,
            parameters.litter_depth_m,
            litter_k,
            parameters.soil[0].depth_m,
            soil_k[0],
        )
    ]
    for index in range(len(soil_pre) - 1):
        faces.append(
            internal_soil_flux_w_m2(
                soil_pre[index].temperature_k,
                soil_pre[index + 1].temperature_k,
                parameters.soil[index].depth_m,
                parameters.soil[index + 1].depth_m,
                soil_k[index],
                soil_k[index + 1],
            )
        )

    receipt = G._zero_receipt(len(parameters.soil))
    receipt.update(q_sw=q_sw, q_lw=q_lw, sensible=sensible,
                   top_conduction=faces[0], top_litter_debit=faces[0],
                   top_soil_credit=-faces[0], internal_conduction=faces[1:],
                   internal_owner_debits=faces[1:],
                   internal_receiver_credits=[-v for v in faces[1:]])
    for phase, flux in (("liquid",liquid_flux),("ice",ice_flux)):
        receipt["ledger"][phase+"_in"] = max(-flux.mass_outward_kg_m2_s,0.)
        receipt["ledger"][phase+"_out"] = max(flux.mass_outward_kg_m2_s,0.)
        receipt["ledger"][phase+"_energy_in"] = max(-flux.enthalpy_outward_w_m2,0.)
        receipt["ledger"][phase+"_energy_out"] = max(flux.enthalpy_outward_w_m2,0.)
    for direction in ("in","out"):
        receipt["ledger"]["vapor_energy_"+direction] = sum(receipt["ledger"][p+"_energy_"+direction] for p in ("liquid","ice"))
    tendency = [-(liquid_flux.mass_outward_kg_m2_s+ice_flux.mass_outward_kg_m2_s),
                q_sw+q_lw-sensible-faces[0]-liquid_flux.enthalpy_outward_w_m2-ice_flux.enthalpy_outward_w_m2]
    tendency += [faces[i]-(faces[i+1] if i+1<len(faces) else 0.) for i in range(len(soil_pre))]
    reference.require(all(math.isfinite(x) for x in tendency), "nonfinite independent RHS")
    return tendency, receipt


def closure(pre, post, actual_receipt, stats, label):
    litter_pre, soil_pre = pre
    litter_post, soil_post = post
    ledger = actual_receipt["ledger"]
    stats.closure(
        litter_mass_closure(
            litter_pre,
            litter_post,
            ledger["liquid_out"],
            ledger["ice_out"],
            ledger["liquid_in"],
            ledger["ice_in"],
        ),
        f"{label}.litter_mass",
        "mass",
    )
    stats.closure(
        litter_energy_closure(
            litter_pre,
            litter_post,
            actual_receipt["q_sw"],
            actual_receipt["q_lw"],
            actual_receipt["sensible"],
            ledger["vapor_energy_out"],
            ledger["vapor_energy_in"],
            actual_receipt["top_conduction"],
        ),
        f"{label}.litter_energy",
        "energy",
    )
    liquid_closure, ice_closure = phase_mass_closures(
        litter_pre,
        litter_post,
        ledger["melt"],
        ledger["freeze"],
        ledger["liquid_out"],
        ledger["ice_out"],
        ledger["liquid_in"],
        ledger["ice_in"],
    )
    stats.closure(liquid_closure, f"{label}.litter_liquid", "mass")
    stats.closure(ice_closure, f"{label}.litter_ice", "mass")
    for index, (before, after) in enumerate(zip(soil_pre, soil_post, strict=True)):
        outward = actual_receipt["internal_conduction"][index] if index < len(soil_pre) - 1 else 0.0
        stats.closure(
            soil_layer_energy_closure(before, after, (actual_receipt["top_conduction"] if index == 0 else actual_receipt["internal_conduction"][index-1]), outward),
            f"{label}.soil[{index}].energy",
            "energy",
        )
        soil_liquid, soil_ice = phase_mass_closures(
            before,
            after,
            actual_receipt["soil_melt"][index],
            actual_receipt["soil_freeze"][index],
            0.0,
            0.0,
            0.0,
            0.0,
        )
        stats.closure(soil_liquid, f"{label}.soil[{index}].liquid", "mass")
        stats.closure(soil_ice, f"{label}.soil[{index}].ice", "mass")
    stats.closure(
        system_energy_closure(
            litter_pre,
            litter_post,
            soil_pre,
            soil_post,
            actual_receipt["q_sw"],
            actual_receipt["q_lw"],
            actual_receipt["sensible"],
            ledger["vapor_energy_out"],
            ledger["vapor_energy_in"],
        ),
        f"{label}.system_energy",
        "energy",
    )
    system_mass_terms = [
        litter_post.total_mass_kg_m2,
        -litter_pre.total_mass_kg_m2,
        ledger["liquid_out"],
        ledger["ice_out"],
        -ledger["liquid_in"],
        -ledger["ice_in"],
    ]
    for before, after in zip(soil_pre, soil_post, strict=True):
        system_mass_terms.extend((after.total_mass_kg_m2, -before.total_mass_kg_m2))
    stats.closure(
        closure_result(system_mass_terms, MASS_ABS_CLOSURE_KG_M2),
        f"{label}.system_mass",
        "mass",
    )
    stats.closure(
        closure_result(
            (actual_receipt["top_litter_debit"], actual_receipt["top_soil_credit"]),
            ENERGY_ABS_CLOSURE_J_M2,
        ),
        f"{label}.top_interface_pair",
        "energy",
    )
    for index, (owner, receiver) in enumerate(
        zip(
            actual_receipt["internal_owner_debits"],
            actual_receipt["internal_receiver_credits"],
            strict=True,
        )
    ):
        stats.closure(
            closure_result((owner, receiver), ENERGY_ABS_CLOSURE_J_M2),
            f"{label}.internal_interface_pair[{index}]",
            "energy",
        )


def polynomial(c, x):
    return sum(v*x**i for i,v in enumerate(c))


def extrema(c):
    a,b,d = 3*c[3],2*c[2],c[1]
    if a == 0:
        return [-d/b] if b != 0 and 0 < -d/b < 1 else []
    discriminant = b*b-4*a*d
    if discriminant < 0:
        return []
    q = -.5*(b+math.copysign(math.sqrt(discriminant),b))
    roots = [-b/(2*a)] if q == 0 else [q/a,d/q]
    return sorted(set(x for x in roots if 0 < x < 1))


def roots(c):
    points = [0.,*extrema(c),1.]
    found = [x for x in points if polynomial(c,x) == 0.]
    for lo,hi in zip(points,points[1:]):
        flo,fhi = polynomial(c,lo),polynomial(c,hi)
        if flo == 0 or fhi == 0 or (flo < 0) == (fhi < 0):
            continue
        for _ in range(80):
            middle = (lo+hi)/2
            if middle == lo or middle == hi:
                break
            fm = polynomial(c,middle)
            if fm == 0:
                lo=hi=middle; break
            if (fm < 0) == (flo < 0):
                lo=middle; flo=fm
            else:
                hi=middle
        found.append((lo+hi)/2)
    return sorted(set(found))


def coefficients(initial, h, stages):
    a,b,c,d = stages
    return [initial,h*a,h*(-4*a/3+b+4*c/3-d),h*(5*a/9-2*b/3-8*c/9+d)]


def add_polynomials(a,b,scale=1.):
    return [x+scale*y for x,y in zip(a,b,strict=True)]


def variation(function, points):
    values = [function(x) for x in sorted(set(points))]
    delta = [b-a for a,b in zip(values,values[1:])]
    return sum(max(v,0.) for v in delta),sum(max(-v,0.) for v in delta)


def combine_receipts(rows, weights, h):
    result = G._zero_receipt(len(rows[0]['soil_melt']))
    for field in G.ENERGY_RECEIPT_SCALARS:
        result[field] = h*sum(w*r[field] for w,r in zip(weights,rows,strict=True))
    for field in G.ENERGY_RECEIPT_ARRAYS:
        result[field] = [h*sum(w*r[field][i] for w,r in zip(weights,rows,strict=True)) for i in range(len(result[field]))]
    for field in G.MASS_LEDGER_FIELDS+G.ENERGY_LEDGER_FIELDS:
        result['ledger'][field] = h*sum(w*r['ledger'][field] for w,r in zip(weights,rows,strict=True))
    result['accepted_steps'] = 1
    return result


def dense_phase(pre, tendencies, receipts, h, parameters):
    litter,soil = pre
    mass = coefficients(litter.total_mass_kg_m2,h,[k[0] for k in tendencies])
    enthalpy = coefficients(litter.enthalpy_j_m2,h,[k[1] for k in tendencies])
    fully_liquid = add_polynomials(enthalpy,mass,-G.LF_J_KG)
    vapor = coefficients(0.,h,[r['ledger']['liquid_in']-r['ledger']['liquid_out'] for r in receipts])
    points = sorted(set([0.,1.,*roots(enthalpy),*roots(fully_liquid)]))
    all_points = points[:]
    for lo,hi in zip(points,points[1:]):
        middle=(lo+hi)/2
        if polynomial(enthalpy,middle) < 0:
            water=[0.]*4
        elif polynomial(fully_liquid,middle) > 0:
            water=mass
        else:
            water=[v/G.LF_J_KG for v in enthalpy]
        conversion=add_polynomials(water,vapor,-1.)
        all_points.extend(x for x in extrema(conversion) if lo < x < hi)
    def conversion(x):
        m,e=polynomial(mass,x),polynomial(enthalpy,x)
        w=0. if e<0 else m if e>G.LF_J_KG*m else e/G.LF_J_KG
        return w-litter.liquid_kg_m2-polynomial(vapor,x)
    melt,freeze=variation(conversion,all_points)
    soil_melt=[]; soil_freeze=[]
    for i,state in enumerate(soil):
        c=coefficients(state.enthalpy_j_m2,h,[k[i+2] for k in tendencies])
        def water(x):
            return G.soil_inverse(state.total_mass_kg_m2,polynomial(c,x),parameters.soil[i]).liquid_kg_m2
        positive,negative=variation(water,[0.,*extrema(c),1.])
        soil_melt.append(positive); soil_freeze.append(negative)
    return melt,freeze,soil_melt,soil_freeze


def vector(state):
    litter,soil=state
    return [litter.total_mass_kg_m2,litter.enthalpy_j_m2,*[s.enthalpy_j_m2 for s in soil]]


def nonnegative_path(c, label):
    reference.require(all(math.isfinite(x) for x in c), label+' nonfinite cubic')
    reference.require(all(polynomial(c,x)>=0 for x in [0.,*extrema(c),1.]),
                      label+' invalid dense interior')


def dense_domain(pre, tendencies, h, parameters):
    litter,soil=pre
    m=coefficients(litter.total_mass_kg_m2,h,[k[0] for k in tendencies])
    e=coefficients(litter.enthalpy_j_m2,h,[k[1] for k in tendencies])
    nonnegative_path(m,'litter mass')
    nonnegative_path(add_polynomials([parameters.litter_capacity_kg_m2,0.,0.,0.],m,-1.),'litter capacity')
    lower=[v*G.CI_J_KG_K*(250.-G.TF_K) for v in m]
    lower[0]+=parameters.litter_dry_capacity_j_m2_k*(250.-G.TF_K)
    upper=[v*(G.LF_J_KG+G.CW_J_KG_K*(320.-G.TF_K)) for v in m]
    upper[0]+=parameters.litter_dry_capacity_j_m2_k*(320.-G.TF_K)
    nonnegative_path(add_polynomials(e,lower,-1.),'litter lower thermal envelope')
    nonnegative_path(add_polynomials(upper,e,-1.),'litter upper thermal envelope')
    for i,state in enumerate(soil):
        p=parameters.soil[i]
        c=coefficients(state.enthalpy_j_m2,h,[k[i+2] for k in tendencies])
        low=G.soil_phase_from_mass_temperature(state.total_mass_kg_m2,250.,p).enthalpy_j_m2
        high=G.soil_phase_from_mass_temperature(state.total_mass_kg_m2,320.,p).enthalpy_j_m2
        nonnegative_path(add_polynomials(c,[low,0.,0.,0.],-1.),f'soil{i} lower thermal envelope')
        nonnegative_path(add_polynomials([high,0.,0.,0.],c,-1.),f'soil{i} upper thermal envelope')
        # Soil W(H) is monotone; maximum pore occupation is at minimum H
        # because ice has the lower density. Validate both phases at all extrema.
        for x in [0.,*extrema(c),1.]:
            phase=G.soil_inverse(state.total_mass_kg_m2,polynomial(c,x),p)
            reference.require(phase.liquid_kg_m2>=0 and phase.ice_kg_m2>=0,'dense soil phase')
            reference.require(phase.liquid_kg_m2/G.RHO_W_KG_M3+phase.ice_kg_m2/G.RHO_I_KG_M3<=p.depth_m*p.porosity,'dense soil pore volume')


def project(values, initial, parameters):
    litter=G.litter_inverse(values[0],values[1],parameters.litter_dry_capacity_j_m2_k,parameters.litter_capacity_kg_m2)
    soil=[G.soil_inverse(s.total_mass_kg_m2,values[i+2],parameters.soil[i]) for i,s in enumerate(initial[1])]
    return litter,soil


def conductive_limit(state, parameters):
    litter,soil=state
    kl=G.litter_conductivity_w_m_k(litter.liquid_kg_m2,parameters.litter_depth_m)
    ks=[G.soil_conductivity_w_m_k(s,p) for s,p in zip(soil,parameters.soil,strict=True)]
    faces=[1/(parameters.litter_depth_m/kl+parameters.soil[0].depth_m/ks[0])]
    faces.extend(1/(parameters.soil[i].depth_m/(2*ks[i])+parameters.soil[i+1].depth_m/(2*ks[i+1])) for i in range(len(soil)-1))
    incident=[faces[0]]+[faces[i]+(faces[i+1] if i+1<len(faces) else 0.) for i in range(len(soil))]
    capacity=[parameters.litter_dry_capacity_j_m2_k]+[p.dry_capacity_j_m2_k for p in parameters.soil]
    return min(.5*c/k for c,k in zip(capacity,incident,strict=True))


def lte(high, low, high_receipt, low_receipt):
    error=0.
    def compare(a,b,absolute):
        nonlocal error
        error=max(error,abs(a-b)/(absolute+.01*max(abs(a),abs(b))))
    for a,b in zip([high[0],*high[1]],[low[0],*low[1]],strict=True):
        for field in ('total_mass_kg_m2','liquid_kg_m2','ice_kg_m2'):
            compare(getattr(a,field),getattr(b,field),1e-3)
        compare(a.enthalpy_j_m2,b.enthalpy_j_m2,1.)
    for field in G.ENERGY_RECEIPT_SCALARS:
        compare(high_receipt[field],low_receipt[field],1.)
    for field in G.ENERGY_RECEIPT_ARRAYS:
        for a,b in zip(high_receipt[field],low_receipt[field],strict=True): compare(a,b,1.)
    for field in ('liquid_in','liquid_out','ice_in','ice_out'):
        compare(high_receipt['ledger'][field],low_receipt['ledger'][field],1e-3)
    for field in G.ENERGY_LEDGER_FIELDS:
        compare(high_receipt['ledger'][field],low_receipt['ledger'][field],1.)
    reference.require(error <= 1.,f'accepted LTE {error} exceeds1')
    return error


def reconstruct_step(row, forcing, boundary, parameters, stats, label):
    h=G._number(row['dt_s'],label+'.dt_s')
    reference.require(0<h<=900,'step support outside admitted bounds')
    pre=G._state_from_json(row['pre'],label+'.pre',parameters,stats)
    post=G._state_from_json(row['post'],label+'.post',parameters,stats)
    reference.require(len(row['rk_stages'])==4,'missing four RK stage states')
    stages=[G._state_from_json(s,label+f'.stage{i}',parameters,stats) for i,s in enumerate(row['rk_stages'])]
    evaluations=[rates(s,forcing,boundary,parameters) for s in stages]
    tendencies=[e[0] for e in evaluations]; receipts=[e[1] for e in evaluations]
    initial=vector(pre)
    expected=[initial,
              [a+h*k/2 for a,k in zip(initial,tendencies[0],strict=True)],
              [a+3*h*k/4 for a,k in zip(initial,tendencies[1],strict=True)],
              [a+h*sum(w*k[j] for w,k in zip((2/9,1/3,4/9,0),tendencies,strict=True)) for j,a in enumerate(initial)]]
    for i,(actual,expected_vector) in enumerate(zip(stages,expected,strict=True)):
        for j,(a,b) in enumerate(zip(vector(actual),expected_vector,strict=True)):
            stats.compare(a,b,1e-9 if j==0 else 1e-6,label+f'.stage{i}.conserved{j}')
        canonical=project(vector(actual),pre,parameters)
        G._compare_states(actual,canonical,stats,label+f'.stage{i}.projection')
        reference.require(h<=conductive_limit(actual,parameters),'stage conductive CFL')
        for phase in ('liquid','ice'):
            mass=getattr(actual[0],phase+'_kg_m2'); outward=receipts[i]['ledger'][phase+'_out']
            reference.require((mass==0 and outward==0) or h*outward<mass,'own-phase stage support')
    G._compare_states(pre,stages[0],stats,label+'.stage1')
    G._compare_states(post,stages[3],stats,label+'.stage4')
    expected_receipt=combine_receipts(receipts,(2/9,1/3,4/9,0),h)
    low_receipt=combine_receipts(receipts,(7/24,1/4,1/3,1/8),h)
    low_values=[a+h*sum(w*k[j] for w,k in zip((7/24,1/4,1/3,1/8),tendencies,strict=True)) for j,a in enumerate(initial)]
    low_state=project(low_values,pre,parameters)
    reference.require(h<=conductive_limit(low_state,parameters),'low endpoint conductive CFL')
    lte(post,low_state,expected_receipt,low_receipt)
    dense_domain(pre,tendencies,h,parameters)
    melt,freeze,sm,sf=dense_phase(pre,tendencies,receipts,h,parameters)
    expected_receipt['ledger'].update(melt=melt,freeze=freeze)
    expected_receipt.update(soil_melt=sm,soil_freeze=sf)
    actual_receipt=G._receipt(row['receipt'],label+'.receipt',len(parameters.soil))
    G._compare_receipts(actual_receipt,expected_receipt,stats,label+'.quadrature_and_dense_phase')
    closure(pre,post,actual_receipt,stats,label)
    for field in ('liquid_in','liquid_out','ice_in','ice_out'):
        c=coefficients(0.,h,[r['ledger'][field] for r in receipts])
        probes=[0.,1.]
        if c[3]!=0 and 0 < -c[2]/(3*c[3]) < 1: probes.append(-c[2]/(3*c[3]))
        reference.require(all(c[1]+2*c[2]*x+3*c[3]*x*x>=0 for x in probes),'nonmonotone directional vapor cubic')
    stats.accepted_steps+=1; stats.events+=len(row['event_keys'])
    return pre,post,actual_receipt,h


class CandidateAccumulator(G.CellAccumulator):
    def observe_step(self, value: Any) -> None:
        G._require(self.current is not None, f"{self.label}: step outside interval")
        step_index = self.current["step_count"]
        step_pre, step_post, step_receipt, dt = reconstruct_step(
            value,
            self.current["forcing"],
            G._mapping(self.protocol.get("boundary"), "protocol.boundary"),
            self.parameters,
            self.stats,
            f"{self.label}.intervals[{len(self.intervals)}].trace[{step_index}]",
        )
        G._compare_states(step_pre, self.previous, self.stats, f"{self.label}.intervals[{len(self.intervals)}].trace[{step_index}].chain_pre")
        self.current["support"] = math.fsum((self.current["support"], dt))
        step = G._mapping(value, f"{self.label}.step")
        events = G._sequence(step.get("event_keys"), f"{self.label}.event_keys")
        if events:
            event_time = G._number(step.get("event_time_s"), f"{self.label}.event_time_s")
            G._require(abs(event_time - self.current["support"]) <= 1e-6, f"{self.label}: event time is not the accepted endpoint")
            self.current["trace"].append({"event_keys": events, "event_time_s": event_time})
        G._add_receipt_in_place(self.current["receipt_sum"], step_receipt)
        self.current["step_count"] += 1
        self.previous = step_post

def parse_candidate(
    path: Path,
    protocol: dict,
    parameters: G.ReconstructionParameters,
    stats: G.EvidenceStats,
) -> object:
    accumulator: CandidateAccumulator | None = None
    cell_key: tuple[str, str] | None = None
    current_interval: int | None = None
    for record in G._iter_jsonl(path):
        kind = G._text(record.get("record_kind"), f"{path}.record_kind")
        record_key = (
            G._text(record.get("case_id"), f"{path}.case_id"),
            G._text(record.get("profile_id"), f"{path}.profile_id"),
        )
        if kind == "cell_start":
            G._require(accumulator is None and cell_key is None, f"{path}: nested cell")
            G._require(G._integer(record.get("schema_version"), f"{path}.schema_version") == 2, f"{path}: schema version")
            accumulator = CandidateAccumulator(protocol, record_key[0], parameters, stats)
            if record.get("seed") is None:
                accumulator.initialization_failure = G._mapping(
                    record.get("initialization_failure"), f"{path}.initialization_failure"
                )
            else:
                G._require(
                    record.get("initialization_failure") is None,
                    f"{path}: seeded cell has initialization failure",
                )
                accumulator.observe_seed(record.get("seed"))
            cell_key = record_key
        else:
            G._require(accumulator is not None and cell_key == record_key, f"{path}: record outside active cell")
            if kind == "interval_start":
                G._require(current_interval is None, f"{path}: nested interval")
                current_interval = G._integer(record.get("interval_id"), f"{path}.interval_id")
                accumulator.start_interval(record)
            elif kind == "step":
                G._require(
                    current_interval == G._integer(record.get("interval_id"), f"{path}.interval_id"),
                    f"{path}: step interval identity mismatch",
                )
                accumulator.observe_step(record.get("trace"))
            elif kind == "interval_end":
                G._require(
                    current_interval == G._integer(record.get("interval_id"), f"{path}.interval_id"),
                    f"{path}: interval end identity mismatch",
                )
                accumulator.end_interval(record)
                current_interval = None
            elif kind == "cell_end":
                G._require(current_interval is None, f"{path}: cell ended inside interval")
                yield accumulator.finish(record)
                accumulator = None
                cell_key = None
            else:
                raise G.ReconstructionError(f"{path}: unknown record_kind {kind!r}")
    G._require(accumulator is None and cell_key is None and current_interval is None, f"{path}: truncated schema-2 stream")



def json_state(state):
    def row(s,soil=False):
        result=asdict(s)
        if soil: result['total_water_kg_m2']=s.total_mass_kg_m2
        return result
    return {'litter':row(state[0]),'soil':[row(s,True) for s in state[1]]}


def self_test():
    reference.require(roots([.1875,-1.,1.,0.]) == [.25,.75],'quadratic return roots')
    close=lambda a,b: abs(a-b)<1e-12
    # Two roots closer than the rejected Rust grid spacing remain visible.
    near=roots([.50001*.50002,-1.00003,1.,0.])
    reference.require(len(near)==2 and abs(near[0]-.50001)<1e-9 and abs(near[1]-.50002)<1e-9,'close interior roots')
    c=[0.,4.,-4.,0.]
    reference.require(variation(lambda x: polynomial(c,x),[0.,*extrema(c),1.])==(1.,1.),'gross reversal')
    protocol=reference.PROTOCOL
    parameters=G._parameters_from_protocol(protocol)
    case=protocol['cases'][0]
    initial=G._expected_seed(protocol,case,parameters)
    forcing=G._protocol_schedule(case)[0]; boundary=protocol['boundary']; h=.01
    stages=[initial]; tendencies=[]; receipts=[]; initial_vector=vector(initial)
    for i in range(4):
        tendency,receipt=rates(stages[i],forcing,boundary,parameters)
        tendencies.append(tendency); receipts.append(receipt)
        if i<2:
            coefficient=(.5,.75)[i]
            values=[a+coefficient*h*k for a,k in zip(initial_vector,tendency,strict=True)]
        elif i==2:
            values=[a+h*sum(w*k[j] for w,k in zip((2/9,1/3,4/9),tendencies,strict=True)) for j,a in enumerate(initial_vector)]
        else: break
        stages.append(project(values,initial,parameters))
    receipt=combine_receipts(receipts,(2/9,1/3,4/9,0),h)
    m,f,sm,sf=dense_phase(initial,tendencies,receipts,h,parameters)
    receipt['ledger'].update(melt=m,freeze=f); receipt.update(soil_melt=sm,soil_freeze=sf)
    trace={'dt_s':h,'pre':json_state(initial),'post':json_state(stages[-1]),'rk_stages':[json_state(s) for s in stages],
           'receipt':receipt,'event_keys':[],'event_time_s':None}
    reconstruct_step(trace,forcing,boundary,parameters,G.EvidenceStats(),'selftest')
    for field in ('top_soil_credit','q_sw'):
        bad=copy.deepcopy(trace); bad['receipt'][field]+=10.
        try: reconstruct_step(bad,forcing,boundary,parameters,G.EvidenceStats(),'perturbed')
        except ValueError: pass
        else: raise ValueError('independent reconstruction missed '+field)
    def rejected(action,label):
        try: action()
        except ValueError: return
        raise ValueError('independent reconstruction missed '+label)
    for field in ('stage','post','vapor','gross'):
        bad=copy.deepcopy(trace)
        if field=='stage': bad['rk_stages'][1]['litter']['enthalpy_j_m2']+=100.
        elif field=='post': bad['post']['litter']['enthalpy_j_m2']+=100.
        elif field=='vapor': bad['receipt']['ledger']['liquid_in']+=.1
        else: bad['receipt']['ledger']['melt']+=.1
        rejected(lambda:reconstruct_step(bad,forcing,boundary,parameters,G.EvidenceStats(),'perturbed'),field)
    bad_receipt=copy.deepcopy(receipt); bad_receipt['q_lw']+=100.
    rejected(lambda:lte(stages[-1],stages[-1],receipt,bad_receipt),'low receipt LTE')
    rejected(lambda:G._compare_receipts(receipt,bad_receipt,G.EvidenceStats(),'interval sum'),'interval sum')
    # All endpoint values are nonnegative, but the interior is below zero.
    rejected(lambda:nonnegative_path([.1,-1.,1.,0.],'capacity'),'dense interior capacity')
    rejected(lambda:nonnegative_path([.01,-.4,.4,0.],'thermal'),'dense interior thermal')
    # Exercise the actual domain wiring, not just its scalar extrema helper.
    cap=parameters.litter_capacity_kg_m2
    capacity_pre=(G.PhaseState(0.,cap-.1,0.,G.TF_K),initial[1])
    capacity_rates=[[v,0.,*[0.]*len(parameters.soil)] for v in (1.,0.,-.5,-1.)]
    rejected(lambda:dense_domain(capacity_pre,capacity_rates,1.,parameters),'wired dense capacity')
    cd=parameters.litter_dry_capacity_j_m2_k
    thermal_pre=(G.PhaseState(0.,0.,cd*(250.-G.TF_K)+.1,250.+.1/cd),initial[1])
    thermal_rates=[[0.,v,*[0.]*len(parameters.soil)] for v in (-1.,0.,.5,1.)]
    rejected(lambda:dense_domain(thermal_pre,thermal_rates,1.,parameters),'wired dense thermal')
    acc=CandidateAccumulator(protocol,case['id'],parameters,G.EvidenceStats())
    acc.current={'forcing':forcing,'step_count':0,'support':0.,'receipt_sum':G._zero_receipt(len(parameters.soil)),'trace':[]}
    bad=copy.deepcopy(trace); bad['event_keys']=[{'kind':'litter_freeze_transition'}]; bad['event_time_s']=1.
    rejected(lambda:acc.observe_step(bad),'event time')
    return {'status':'PASS','checks':['interior return roots','closely spaced roots','gross reversal','four-stage physical reconstruction','perturbed face rejected','perturbed physical receipt rejected','altered stage/post/vapor/gross rejected','low receipt LTE rejected','interval receipt sum rejected','dense interior capacity/thermal rejected','event time rejected']}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--self-test',action='store_true')
    parser.add_argument('candidate',nargs='?',type=Path)
    parser.add_argument('--run-receipt',type=Path)
    args=parser.parse_args()
    if args.self_test: result=self_test()
    else:
        reference.require(args.candidate is not None,'candidate path required')
        reference.require(args.run_receipt is not None,'frozen candidate run receipt required')
        provenance=verify_run(args.candidate,'correctness',args.run_receipt)
        stats=G.EvidenceStats()
        cells={}
        for key,value in parse_candidate(args.candidate,reference.PROTOCOL,G._parameters_from_protocol(reference.PROTOCOL),stats):
            reference.require(key not in cells,'duplicate cell')
            cells[key]=value
        comparison=reference.compare(cells)
        result={'status':comparison['status'],'provenance':provenance,'independent_reconstruction':asdict(stats),'protected_outputs':comparison}
    print(json.dumps(result,indent=2))
