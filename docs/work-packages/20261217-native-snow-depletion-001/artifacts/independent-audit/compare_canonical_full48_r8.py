#!/usr/bin/env python3
"""Post-run-only comparison of frozen independent r5 against producer r8."""
import hashlib,json,sys
from pathlib import Path
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
ind,prod,out=map(Path,sys.argv[1:4])
a=json.loads(ind.read_text()); p=json.loads(prod.read_text())["cold_snow"]["clocks"]
result={"schema":"openwepp.independent-full48-producer-comparison","status":"POST_RUN_DIAGNOSTIC_NOT_SEED","independent_sha256":sha(ind),"producer_sha256":sha(prod),"arms":{}}
for arm,data in a["arms"].items():
 rows={r["ordinal"]:r for r in data["rows"]}; maxima={}; breaches=[]
 for ordinal in range(10,48):
  r=rows[ordinal]; c=p[ordinal].get("cold",p[ordinal].get("phase")); state=r.get("final_cold",r.get("final_phase")); post=r["post"]; g=c["ground"]
  values={"snow_mass_kg_m2":post["absolute_snow_mass_kg_m2"]-c["post_snow"]["mass_kg_m2"],"snow_enthalpy_j_m2":post["snow_enthalpy_j_m2"]-c["post_snow"]["enthalpy_j_m2"],"cover_fraction":post["cover"]["fraction"]-c["post_cover"]["fraction"],"history_kg_m2":post["cover"]["history_kg_m2"]-c["post_cover"]["history_kg_m2"],"prior_drainage_kg_m2":post["cover"]["prior_drainage_kg_m2"]-c["post_cover"]["prior_drainage_kg_m2"],"litter_enthalpy_j_m2":state[2]-g["post_state"]["litter"]["enthalpy_j_m2"]}
  values.update({f"soil_{i}_enthalpy_j_m2":state[3+i]-s["enthalpy_j_m2"] for i,s in enumerate(g["post_state"]["soil"])})
  for name,delta in values.items():
   if name not in maxima or abs(delta)>abs(maxima[name]["delta"]): maxima[name]={"ordinal":ordinal,"delta":delta}
   limit=1e-9 if "mass" in name or name in {"cover_fraction","history_kg_m2","prior_drainage_kg_m2"} else 1e-6
   if abs(delta)>limit: breaches.append({"ordinal":ordinal,"field":name,"delta":delta,"fixed_limit":limit})
 phase_times=[]
 phase_integrals={}; phase_integral_breaches=[]
 for ordinal in range(34,48):
  ir=rows[ordinal]; pp=p[ordinal]["phase"]
  phase_times.append({"ordinal":ordinal,"phase_onset_elapsed_delta_s":ir["phase_onset_elapsed_s"]-pp["phase_onset_elapsed_s"],"remainder_elapsed_delta_s":ir["remainder_elapsed_s"]-pp["remainder_elapsed_s"]})
  for name,value in ir["integrals"].items():
   delta=value-pp["integrals"][name]
   if name not in phase_integrals or abs(delta)>abs(phase_integrals[name]["delta"]): phase_integrals[name]={"ordinal":ordinal,"delta":delta}
   limit=1e-9 if name.endswith("kg_m2") else 1e-6
   if abs(delta)>limit: phase_integral_breaches.append({"ordinal":ordinal,"field":name,"delta":delta,"fixed_limit":limit})
 result["arms"][arm]={"occupied_rows":len(rows),"maxima":maxima,"fixed_limit_breaches":breaches,"phase_event_timing":phase_times,"phase_event_time_limit_s":1e-6,"phase_integral_component_maxima":phase_integrals,"phase_integral_fixed_limit_breaches":phase_integral_breaches,"canonical_scaled_predicate":"not applicable: producer/independent phase comparison has no shared Euler trial estimator","coverage":{"compared":"post-clock snow mass/H, cover/history/prior drainage, litter and ten soil H, phase onset/remainder timing, and phase gross per-clock integral components under identically named schema","not_compared":"bare clocks 0..9 producer gross ledger aliases and cold ground ledger components; no explicit independent record alias map in continuation rows"}}
out.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
