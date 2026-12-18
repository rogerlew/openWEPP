#!/usr/bin/env python3
"""Explicit cold/phase gross-coordinate comparison, post-run only."""
import json,sys
from pathlib import Path
ind,prod,out=map(Path,sys.argv[1:4]); a=json.loads(ind.read_text());p=json.loads(prod.read_text())["cold_snow"]["clocks"]
names=("frost_kg_m2","sublimation_kg_m2","vapor_in_j_m2","vapor_out_j_m2","snow_lw_j_m2","litter_lw_j_m2","snow_sensible_j_m2","litter_sensible_j_m2","contact_j_m2",*(f"soil_face_{i}_j_m2" for i in range(10)),"age_moment_kg_day_m2","snow_sw_j_m2","litter_sw_j_m2")
result={"schema":"openwepp.r13-gross-coordinate-comparison","status":"POST_RUN_NOT_SEED","mapping":{"13":"snow.frost","14":"snow.sublimation","15":"snow.vapor_in","16":"snow.vapor_out","17":"snow.lw","18":"ground.q_lw","19":"snow.sensible","20":"ground.sensible","21":"snow.contact","22..31":"ground face0 then internal faces1..9","33":"age moment","34":"snow.sw","35":"ground.q_sw"},"arms":{}}
for arm,d in a["arms"].items():
 maxes={}; breaches=[]
 for r in d["rows"]:
  o=r["ordinal"]; z=p[o].get("cold",p[o].get("phase")); st=r.get("final_cold",r.get("final_phase")); snow=z.get("snow",{}); ground=z["ground"]
  if not snow:
   i=z["integrals"]
   snow={"frost_kg_m2":i["frost_kg_m2"],"sublimation_kg_m2":i["sublimation_kg_m2"],"vapor_in_j_m2":i["frost_vapor_in_j_m2"],"vapor_out_j_m2":i["sublimation_vapor_out_j_m2"],"lw_j_m2":i["snow_lw_j_m2"],"sensible_in_j_m2":i["snow_sensible_j_m2"],"contact_in_j_m2":i["litter_to_snow_j_m2"],"sw_j_m2":i["snow_sw_j_m2"]}
  mapped=[(0,"frost_kg_m2",snow["frost_kg_m2"]),(1,"sublimation_kg_m2",snow["sublimation_kg_m2"]),(2,"vapor_in_j_m2",snow["vapor_in_j_m2"]),(3,"vapor_out_j_m2",snow["vapor_out_j_m2"]),(4,"snow_lw_j_m2",snow["lw_j_m2"]),(5,"litter_lw_j_m2",ground["ledger"]["q_lw_j_m2"]),(6,"snow_sensible_j_m2",snow["sensible_in_j_m2"]),(7,"litter_sensible_j_m2",-ground["ledger"]["sensible_j_m2"]),(8,"contact_j_m2",snow["contact_in_j_m2"]),(9,"soil_face_0_j_m2",ground["top_litter_debit_j_m2"]),*( (10+i,f"soil_face_{i+1}_j_m2",v) for i,v in enumerate(ground["internal_owner_debits_j_m2"]) ),(19,"age_moment_kg_day_m2",z["post_snow"]["mass_kg_m2"]*z["post_snow"]["age_days"]),(20,"snow_sw_j_m2",snow["sw_j_m2"]),(21,"litter_sw_j_m2",ground["ledger"]["q_sw_j_m2"])]
  for i,name,v in mapped:
   delta=st[13+i]-v
   if name not in maxes or abs(delta)>abs(maxes[name]["delta"]):maxes[name]={"ordinal":o,"delta":delta}
   if name=="age_moment_kg_day_m2":
    mass=z["post_snow"]["mass_kg_m2"]; lim=1e-9*mass if mass else 1e-9
   else: lim=1e-9 if name.endswith("kg_m2") else 1e-6
   if abs(delta)>lim:breaches.append({"ordinal":o,"field":name,"delta":delta,"limit":lim})
 result["arms"][arm]={"maxima":maxes,"breaches":breaches,"coverage":"cold and phase all mapped retained gross coordinates; phase snow terms use identically named integrals; ground signs explicitly mapped","age_limit":"intensive age 1e-9 day converted to extensive mass*1e-9 kg day m-2","unmapped":"none"}
out.write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
