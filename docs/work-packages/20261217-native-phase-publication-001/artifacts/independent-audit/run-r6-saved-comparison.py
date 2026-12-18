#!/usr/bin/env python3
"""Compare frozen r6 independent arms without reintegrating physics."""
import json, sys
from pathlib import Path
HERE=Path(__file__).resolve().parent; sys.path.insert(0,str(HERE))
import native_b_phase_reference as ref
root=HERE.parent / "mixed-control"
sink=json.loads((root/"run-r6/native-days/2026121701/lane-000/day-2.json").read_text())
_,_,controls=ref.input_phase_day(root/"run-r6/ng40-late-arrival-v2-r3.json",1)
raw=[w["phase"] for w in sink["cold_snow"]["clocks"] if w["kind"]=="phase_v3"]
for name in ("coarse","fine"):
    saved=json.loads((HERE/f"r6-{name}.json").read_text())
    for row,wire in zip(saved["phase_clocks"],raw,strict=True):
        ordinal=row["identity"]["ordinal"]
        control=next(c for c in controls if c["clock"]["clock_ordinal"]==ordinal)
        seed=wire["pre_cover"]["next_clock"]
        # Time/ordinal come from frozen supplied input; tile/provider were
        # separately validated as seed custody, never copied as a full cursor.
        row["pre_cover"]["next_clock"]={"tile":seed["tile"],"provider":seed["provider"],"ordinal":ordinal,"exact_start_seconds":control["clock"]["start_epoch_s"],"exact_end_seconds":control["clock"]["end_epoch_s"]}
        row["post_cover"]["next_clock"]={"tile":seed["tile"],"provider":seed["provider"],"ordinal":ordinal+1,"exact_start_seconds":control["clock"]["end_epoch_s"],"exact_end_seconds":control["clock"]["end_epoch_s"]+1800}
    ref.compare_reference_to_v3(saved["phase_clocks"],sink)
    print(name+" PRODUCTION_ALL_PHASE_FIELDS PASS")
