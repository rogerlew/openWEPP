#!/usr/bin/env python3
"""Run the raw-receipt whole V3 daily ground/snow/footer reconstruction."""
import json,sys
from pathlib import Path
A=Path(__file__).resolve().parent; R=A.parent; sys.path.insert(0,str(A))
import native_b_phase_v3_audit as audit
p=R/"mixed-control/run-r6/native-days/2026121701/lane-000/day-2.json"
print(json.dumps(audit.reconstruct_v3_whole_daily(json.loads(p.read_text())),sort_keys=True))
