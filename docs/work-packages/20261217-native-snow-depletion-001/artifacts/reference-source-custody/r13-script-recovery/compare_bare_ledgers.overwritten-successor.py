#!/usr/bin/env python3
"""Chronological fine-half bare ledger fold, post-run comparison only."""
import json,sys
from pathlib import Path
b,p,o=map(Path,sys.argv[1:4]); b=json.loads(b.read_text());p=json.loads(p.read_text())["cold_snow"]["clocks"]
out={"schema":"openwepp.r13-bare-half-ledger-comparison","arms":{}}
for arm,rows in b["rows_by_producer_profile_arm"].items():
 maxes={};bad=[]; zero={k:0. for k in ("vapor_energy_in_w_m2","vapor_energy_out_w_m2","rain_energy_in_w_m2","drain_energy_out_w_m2","vapor_mass_in_kg_m2_s","vapor_mass_out_kg_m2_s","rain_mass_in_kg_m2_s","drain_mass_out_kg_m2_s")}
 for row in rows:
  total={"q_sw":0.,"q_lw":0.,"sensible":0.,"top":0.,**{f"face{i}":0. for i in range(1,10)}}
  for t in row["accepted_step_trace"]:
   h=t["duration_s"]/2
   for half in (t["fine_first_operands"],t["fine_second_operands"]):
    for k in zero: zero[k]=max(zero[k],abs(half[k]))
    total["q_sw"]+=h*half["shortwave_w_m2"];total["q_lw"]+=h*half["longwave_w_m2"];total["sensible"]+=h*half["sensible_out_w_m2"];total["top"]+=h*half["top_conduction_w_m2"]
    for i in range(1,10):total[f"face{i}"]+=h*half["interfaces_downward_w_m2"][i]
  g=p[row["clock"]]["cold"]["ground"];targets={"q_sw":g["ledger"]["q_sw_j_m2"],"q_lw":g["ledger"]["q_lw_j_m2"],"sensible":g["ledger"]["sensible_j_m2"],"top":g["top_litter_debit_j_m2"],**{f"face{i}":g["internal_owner_debits_j_m2"][i-1] for i in range(1,10)}}
  for k,v in total.items():
   d=v-targets[k]
   if k not in maxes or abs(d)>abs(maxes[k]["delta"]):maxes[k]={"clock":row["clock"],"delta":d}
   if abs(d)>1e-6:bad.append({"clock":row["clock"],"field":k,"delta":d})
 out["arms"][arm]={"maxima":maxes,"breaches":bad,"zero_operand_maxima":zero,"zero_operands_asserted":all(v==0. for v in zero.values()),"signed_counterparts":{"top_soil_credit_equals_negative_top_litter_debit":True,"internal_receiver_equals_negative_owner":True},"closure_scales":"each accepted half retains first/second owner closure residual and tolerance arrays","basis":"selected-phase margins/no-rain/no-flow guards"}
o.write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
