#!/usr/bin/env python3
"""Fail-closed R11 owner reconstruction from retained independent inputs."""
import argparse
import copy
import gzip
import hashlib
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
RAW = HERE / "contact-event-r45-r12-owner-vectors.raw.json"
PREFIX = HERE / "inputs/may-bare-prefix-canonical-euler-r13.json.gz"
SOURCE = HERE / "contact-event-r45-r12-owner-vectors.source.py"
REFERENCE = HERE.parents[2] / "20261217-native-snow-depletion-001" / "artifacts" / "independent-audit" / "may_independent_reference.py"
MASS_TOL, ENERGY_TOL = 1e-9, 1e-6
ORDINALS = list(range(10, 52))
CORE_SLOTS = {"0": "relative snow mass, not absolute snow mass", "1": "snow enthalpy",
              "2": "litter enthalpy", "3..12": "soil enthalpy", "13": "frost mass",
              "14": "sublimation mass", "15": "frost vapor enthalpy in",
              "16": "sublimation vapor enthalpy out", "17": "snow longwave",
              "18": "litter longwave", "19": "snow sensible", "20": "litter sensible",
              "21": "litter-to-snow contact", "22..31": "soil faces, positive downward",
              "32": "snow age moment", "33": "snow shortwave", "34": "litter shortwave"}
PHASE_SLOTS = {"35": "snow condensation mass", "36": "snow evaporation mass",
               "37": "snow melt mass", "38": "litter drainage mass",
               "39": "snow condensation vapor enthalpy", "40": "snow evaporation vapor enthalpy",
               "41": "litter liquid-water state", "42": "litter condensation mass",
               "43": "litter evaporation mass", "44": "litter condensation enthalpy",
               "45": "litter evaporation enthalpy"}

def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def require(ok, message):
    if not ok: raise ValueError(message)
def num(value, label):
    if not isinstance(value, (int, float)) or not math.isfinite(value): raise ValueError(f"non-finite {label}")
    return float(value)
def vec(value, n, label):
    require(isinstance(value, list) and len(value) == n, f"{label} schema")
    return [num(v, f"{label}[{i}]") for i, v in enumerate(value)]
def check(value, tolerance):
    value = num(value, "residual")
    return {"value": value, "tolerance": tolerance, "passes": abs(value) <= tolerance}

def one_row(row, carry):
    """Reconstruct actual row pre/post stores; do not backsolve omitted wet state."""
    pre, post = row.get("pre"), row.get("post")
    require(isinstance(pre, dict) and isinstance(post, dict), "raw pre/post schema")
    pre_m, pre_h = num(pre.get("absolute_snow_mass_kg_m2"), "pre snow mass"), num(pre.get("snow_enthalpy_j_m2"), "pre snow H")
    post_m, post_h = num(post.get("absolute_snow_mass_kg_m2"), "post snow mass"), num(post.get("snow_enthalpy_j_m2"), "post snow H")
    require(abs(pre_m-carry["snow_mass_kg_m2"]) <= MASS_TOL, "snow mass chronology")
    require(abs(pre_h-carry["snow_enthalpy_j_m2"]) <= ENERGY_TOL, "snow enthalpy chronology")
    full = row.get("full_clock_closure"); require(isinstance(full, dict), "full closure schema")
    phase = row.get("outcome") == "PhaseCandidate"
    state = vec(full.get("post_state"), 46 if phase else 35, "full post_state")
    ops = full.get("operands"); require(isinstance(ops, dict), "named operands schema")
    for name, slot, tol in (("frost_kg_m2",13,MASS_TOL),("sublimation_kg_m2",14,MASS_TOL),
                            ("frost_vapor_j_m2",15,ENERGY_TOL),("sublimation_vapor_j_m2",16,ENERGY_TOL),
                            ("snow_lw_j_m2",17,ENERGY_TOL),("snow_sensible_j_m2",19,ENERGY_TOL),
                            ("contact_j_m2",21,ENERGY_TOL),("snow_sw_j_m2",33,ENERGY_TOL)):
        require(abs(num(ops.get(name), name)-state[slot]) <= tol, f"named/vector mismatch {name}")
    endpoint_m, endpoint_h = num(ops.get("endpoint_mass_kg_m2"), "endpoint mass"), num(ops.get("endpoint_enthalpy_j_m2"), "endpoint H")
    wet_cond=wet_evap=wet_cond_h=wet_evap_h=0.0
    if phase:
        final = vec(row.get("final_phase"), 46, "final_phase")
        # full_clock_closure deliberately changes phase's absolute slot 0 to
        # cold/base-relative mass and adds the right-endpoint H to slot 1.
        # Raw row.post is authoritative for those actual post-endpoint stores.
        require(max(abs(a-b) for a,b in zip(final[2:],state[2:],strict=True)) <= ENERGY_TOL, "phase final/post mismatch")
        melt, drain, cond_h, evap_h = state[37:41]
        water_post, litter_cond, litter_evap, litter_cond_h, litter_evap_h = state[41:46]
        wet = row.get("owner_wet_vectors"); require(isinstance(wet,dict) and wet.get("kind")=="phase","phase wet vector missing")
        initial_wet=vec(wet.get("initial_wet"),40,"phase initial_wet"); prefix_wet=vec(wet.get("prefix_wet"),40,"phase prefix_wet")
        wet_cond,wet_evap=prefix_wet[36]-initial_wet[36]+litter_cond,prefix_wet[37]-initial_wet[37]+litter_evap
        wet_cond_h,wet_evap_h=prefix_wet[38]-initial_wet[38]+litter_cond_h,prefix_wet[39]-initial_wet[39]+litter_evap_h
    else:
        melt=drain=cond_h=evap_h=litter_cond=litter_evap=litter_cond_h=litter_evap_h=0.0; water_post=None
    faces=state[22:32]
    gross={"endpoint_mass_kg_m2":endpoint_m,"endpoint_enthalpy_j_m2":endpoint_h,"frost_kg_m2":state[13],
           "sublimation_kg_m2":state[14],"frost_vapor_j_m2":state[15],"sublimation_vapor_j_m2":state[16],
           "snow_lw_j_m2":state[17],"litter_lw_j_m2":state[18],"snow_sensible_j_m2":state[19],
           "litter_sensible_j_m2":state[20],"contact_to_snow_j_m2":state[21],"soil_faces_j_m2":faces,
           "snow_sw_j_m2":state[33],"litter_sw_j_m2":state[34]}
    if phase: gross.update({"snow_condensation_kg_m2":state[35],"snow_evaporation_kg_m2":state[36],
        "snow_melt_kg_m2":melt,"litter_drainage_kg_m2":drain,"snow_condensation_enthalpy_j_m2":cond_h,
        "snow_evaporation_enthalpy_j_m2":evap_h,"litter_condensation_kg_m2":litter_cond,
        "litter_evaporation_kg_m2":litter_evap,"litter_condensation_enthalpy_j_m2":litter_cond_h,
        "litter_evaporation_enthalpy_j_m2":litter_evap_h})
    if not phase and row.get("wet_closure") is not None:
        wet=row.get("owner_wet_vectors"); require(isinstance(wet,dict) and wet.get("kind")=="cold_complete","wet cold vector missing")
        initial_wet=vec(wet.get("initial_wet"),40,"wet initial_wet"); final_wet=vec(wet.get("final_wet"),40,"wet final_wet")
        water_post=final_wet[35]; wet_cond,wet_evap=final_wet[36]-initial_wet[36],final_wet[37]-initial_wet[37]
        wet_cond_h,wet_evap_h=final_wet[38]-initial_wet[38],final_wet[39]-initial_wet[39]
    post_litter, post_soil = state[2], state[3:13]
    balances={"snow_mass_kg_m2":check(post_m-pre_m-endpoint_m-state[13]+state[14]+melt,MASS_TOL),
      "snow_enthalpy_j_m2":check(post_h-pre_h-endpoint_h-state[15]+state[16]-cond_h+evap_h-state[33]-state[17]-state[19]-state[21]+333600.*drain,ENERGY_TOL),
      "litter_enthalpy_j_m2":check(post_litter-carry["litter_enthalpy_j_m2"]-state[18]-state[34]-state[20]+state[21]+faces[0]-333600.*drain-wet_cond_h+wet_evap_h,ENERGY_TOL),
      "soil_enthalpy_j_m2":[check(post_soil[i]-carry["soil_enthalpy_j_m2"][i]-faces[i]+(faces[i+1] if i<9 else 0.),ENERGY_TOL) for i in range(10)]}
    missing=[]; water_balance=None
    if phase:
        # Phase final[41..45] retains only the liquid remainder.  The source
        # did not serialize initial_wet/prefix_wet (40 slots), so row 34's
        # actual initial water and its prefix C/E/H operands are unavailable.
        water_balance=check(water_post-initial_wet[35]-drain-wet_cond+wet_evap,MASS_TOL)
    elif row.get("wet_closure") is not None:
        # outcome_record serializes only the wet closure residuals after
        # discarding ColdComplete.initial_wet/final_wet; values are not operands.
        water_balance=check(water_post-initial_wet[35]-wet_cond+wet_evap,MASS_TOL)
    else:
        # Source-authoritative initialization is Carry(..., 0., 0., ...) at
        # may_independent_reference.py:251-253; dry cold retains that store.
        water_balance=check(0.0,MASS_TOL)
    all_checks=[balances["snow_mass_kg_m2"],balances["snow_enthalpy_j_m2"],*balances["soil_enthalpy_j_m2"]]
    if "passes" in balances["litter_enthalpy_j_m2"]: all_checks.append(balances["litter_enthalpy_j_m2"])
    if water_balance is not None: all_checks.append(water_balance)
    status="PASS" if not missing and all(x["passes"] for x in all_checks) else "FAIL"
    item={"ordinal":row["ordinal"],"outcome":row["outcome"],"status":status,
          "raw_pre":{"snow_mass_kg_m2":pre_m,"snow_enthalpy_j_m2":pre_h,"litter_enthalpy_j_m2":carry["litter_enthalpy_j_m2"],"soil_enthalpy_j_m2":carry["soil_enthalpy_j_m2"],"litter_water_kg_m2":carry["litter_water_kg_m2"]},
          "raw_post":{"snow_mass_kg_m2":post_m,"snow_enthalpy_j_m2":post_h,"litter_enthalpy_j_m2":post_litter,"soil_enthalpy_j_m2":post_soil,"litter_water_kg_m2":water_post},
          "gross_operands":gross,"computed_residuals":balances,"litter_water_residual":water_balance,"missing_required_lineage":missing}
    next_carry={"snow_mass_kg_m2":post_m,"snow_enthalpy_j_m2":post_h,"litter_enthalpy_j_m2":post_litter,"soil_enthalpy_j_m2":post_soil,
                "litter_water_kg_m2":water_post if phase else carry["litter_water_kg_m2"]}
    if row.get("wet_closure") is not None: next_carry["litter_water_kg_m2"]=None
    return item,next_carry

def extract(raw,prefix,arm):
    require(raw.get("status") == "REFERENCE_FAILURE", "raw status")
    messages=[str(x.get("message","")) for x in raw.get("arms",{}).values() if isinstance(x,dict)]
    require(len(messages)==2 and all("ContactCandidate:" in x for x in messages), "ContactCandidate authenticated sentinel")
    rows=raw["arms"][arm]["rows"]; require([r.get("ordinal") for r in rows] == ORDINALS, "ordinal sequence")
    terminal=prefix["arm_terminal"][arm]
    carry={"snow_mass_kg_m2":num(rows[0]["pre"]["absolute_snow_mass_kg_m2"],"row10 pre snow mass"),
           "snow_enthalpy_j_m2":num(rows[0]["pre"]["snow_enthalpy_j_m2"],"row10 pre snow H"),
           "litter_enthalpy_j_m2":num(terminal["litter_enthalpy_j_m2"],"r13 litter H"),
           "soil_enthalpy_j_m2":vec(terminal["soil_enthalpy_j_m2"],10,"r13 soil H"),
           "litter_water_kg_m2":0.0}
    output=[]
    for row in rows: item,carry=one_row(row,carry); output.append(item)
    worst=[]
    for item in output:
        for field in ("snow_mass_kg_m2","snow_enthalpy_j_m2","litter_enthalpy_j_m2"):
            item_value=item["computed_residuals"][field]
            if "value" in item_value: worst.append((field,item["ordinal"],abs(item_value["value"])))
        worst += [(f"soil_enthalpy_{i}_j_m2",item["ordinal"],abs(v["value"])) for i,v in enumerate(item["computed_residuals"]["soil_enthalpy_j_m2"])]
        if item["litter_water_residual"] is not None: worst.append(("litter_water_kg_m2",item["ordinal"],abs(item["litter_water_residual"]["value"])))
    field,ordinal,value=max(worst,key=lambda x:x[2])
    return {"status":"PASS" if all(x["status"]=="PASS" for x in output) else "FAIL","rows":output,
            "worst_computed_residual":{"field":field,"ordinal":ordinal,"absolute_value":value}}

def negative(raw,prefix,arm):
    baseline=extract(raw,prefix,arm); initial=baseline["rows"][0]["computed_residuals"]["snow_enthalpy_j_m2"]
    require(initial["passes"],"baseline row10 snow energy")
    altered=copy.deepcopy(raw); closure=altered["arms"][arm]["rows"][0]["full_clock_closure"]
    closure["post_state"][19] += 1.; closure["operands"]["snow_sensible_j_m2"] += 1.
    target=extract(altered,prefix,arm)["rows"][0]["computed_residuals"]["snow_enthalpy_j_m2"]
    require(not target["passes"],"negative operand mutation accepted")
    return {"execution":"PASS","mutation":"row10 snow sensible gross operand +1 J m^-2","baseline_target_residual":initial,"mutated_target_residual":target}

def main():
    p=argparse.ArgumentParser(); p.add_argument("--arm",choices=("10","3"),required=True); p.add_argument("--output",type=Path,required=True); a=p.parse_args()
    raw=json.loads(RAW.read_text()); prefix=json.load(gzip.open(PREFIX,"rt")); result=extract(raw,prefix,a.arm)
    out={"schema":"openwepp.r11-owner-operand-extract","version":3,"execution":"PASS","balance_status":result["status"],"arm_s":float(a.arm),
         "raw_status":raw["status"],"authenticated_sentinel":"REFERENCE_FAILURE + ContactCandidate on both retained arms",
         "raw_sha256":sha(RAW),"r13_prefix_sha256":sha(PREFIX),"r11_source_sha256":sha(SOURCE),"reference_source_sha256":sha(REFERENCE),
         "tolerances":{"mass_kg_m2":MASS_TOL,"energy_j_m2":ENERGY_TOL},"source_vector_slots":{"core":CORE_SLOTS,"phase":PHASE_SLOTS},
         **result,"negative_operand_mutation":negative(raw,prefix,a.arm)}
    a.output.write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps({"execution":"PASS","balance_status":out["balance_status"],"output":str(a.output)},sort_keys=True))
if __name__ == "__main__": main()
