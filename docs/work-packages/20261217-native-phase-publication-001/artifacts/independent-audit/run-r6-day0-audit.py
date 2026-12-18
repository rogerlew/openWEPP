#!/usr/bin/env python3
import json,sys
from pathlib import Path
AUDIT=Path(__file__).resolve().parent; ROOT=AUDIT.parent
sys.path.insert(0,str(AUDIT))
import native_b_phase_reference as ref
import native_b_phase_v3_audit as audit
control=ROOT/"mixed-control/run-r6/ng40-late-arrival-v2-r3.json"
sink=json.loads((ROOT/"mixed-control/run-r6/native-days/2026121701/lane-000/day-1.json").read_text())
_,support,controls=ref.input_phase_day(control,0)
print(json.dumps(audit.verify_v2_bare_receipt_day(sink,controls,support),default=list,sort_keys=True))
