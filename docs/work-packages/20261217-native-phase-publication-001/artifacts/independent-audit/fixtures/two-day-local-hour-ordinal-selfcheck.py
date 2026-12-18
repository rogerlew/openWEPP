#!/usr/bin/env python3
"""SC-NATIVEPARAM-001 local-hour discriminator for copied audit parser."""
import sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT))
import native_b_phase_reference as ref

control=ROOT.parent / "mixed-control" / "ng40-late-arrival-v2-r3.json"
initial,support,controls=ref.input_phase_day(control,1)
assert len(controls)==48 and controls[0]["request"]["interval_id"]==25
assert controls[0]["day"]["rain_receipts"][0]["hour_ordinal"]==0
print("two-day local hour ordinal: PASS")
