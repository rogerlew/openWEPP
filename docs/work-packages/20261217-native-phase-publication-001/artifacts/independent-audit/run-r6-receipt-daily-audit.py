#!/usr/bin/env python3
import json,sys
from pathlib import Path
A=Path(__file__).resolve().parent;R=A.parent;sys.path.insert(0,str(A))
import native_b_phase_reference as ref
import native_b_phase_v3_audit as audit
control=R/"mixed-control/run-r6/ng40-late-arrival-v2-r3.json"
day0=json.loads((R/"mixed-control/run-r6/native-days/2026121701/lane-000/day-1.json").read_text())
day2=json.loads((R/"mixed-control/run-r6/native-days/2026121701/lane-000/day-2.json").read_text())
_,support,c0=ref.input_phase_day(control,0);_,_,c1=ref.input_phase_day(control,1)
print(json.dumps({"day0":audit.verify_v2_bare_receipt_day(day0,c0,support),"day2":audit.reconstruct_independent_daily(day2,c1,support)},default=list,sort_keys=True))
