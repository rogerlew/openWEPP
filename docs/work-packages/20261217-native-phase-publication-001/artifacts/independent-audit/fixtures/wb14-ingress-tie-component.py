#!/usr/bin/env python3
"""Component-only WB14 ingress custody vectors; not a physical trajectory."""
import copy,sys
from pathlib import Path
A=Path(__file__).resolve().parents[1]; sys.path.insert(0,str(A))
import native_b_phase_reference as ref
import native_b_phase_v3_audit as audit

def reject(label,value):
    try: audit._audit_hourly_wb14_ingress(value)
    except ref.PhaseUnsupported: print(label+": REJECT"); return
    raise AssertionError(label+" accepted")

hours=[]; partitions=[]
for hour in range(24):
    hours.append({"hour_ordinal":hour,"edges":[]})
    partitions.append({"hour_ordinal":hour,"ingress_kg_m2":0.,"ingress_j_m2":0.})
edge={"kind":"external_ingress","donor_lineage":"native-wb14-ingress",
      "mass_kg_m2":2.5,"enthalpy_j_m2":8750.,
      "receiver_credit_mass_kg_m2":2.5,"receiver_credit_enthalpy_j_m2":8750.}
hours[7]["edges"]=[edge]; partitions[7]["ingress_kg_m2"]=2.5; partitions[7]["ingress_j_m2"]=8750.
value={"diagnostics":{"hourly":hours,"wb14_partitions":partitions}}
audit._audit_hourly_wb14_ingress(value); print("nonzero-valid: PASS")
wrong=copy.deepcopy(value); wrong["diagnostics"]["hourly"][7]["edges"][0]["donor_lineage"]="external-alias"
reject("wrong-lineage",wrong)
compensated=copy.deepcopy(value)
compensated["diagnostics"]["wb14_partitions"][7]["ingress_kg_m2"]+=.25
compensated["diagnostics"]["wb14_partitions"][7]["ingress_j_m2"]+=875.
reject("partition-amount-compensation",compensated)
print("wb14-ingress-tie-component: PASS (not a physical trajectory)")
