#!/usr/bin/env python3
"""Run the existing canonical external HP producer; no hillslope outputs read."""
import hashlib
import json
import math
import subprocess
import sys
from pathlib import Path

p = Path(__file__).resolve().parent
s = json.loads((p/'wet-event-selection.json').read_text())
binary = Path(sys.argv[1]).resolve()
results = []
for row in s['rows']:
    epa = 1000*.6108*math.exp(17.27*row['dewpoint_c']/(row['dewpoint_c']+237.3))
    for hour, mass in enumerate(row['hourly_rain_mass_kg_m2']):
        if mass == 0:
            continue
        support = f"{row['utc_date']}/ofe-1/hour-{hour}"
        argv = [str(binary), repr(row['boundary_temperature_k']), repr(epa), repr(mass), support]
        r = subprocess.run(argv, capture_output=True, text=True)
        entry = dict(argv=argv, support=support, exit=r.returncode, stdout=r.stdout, stderr=r.stderr)
        if r.returncode:
            (p/'rain-producer-failure.json').write_text(json.dumps(entry,indent=2)+'\n')
            raise SystemExit(r.returncode)
        entry['receipt'] = json.loads(r.stdout)
        results.append(entry)
record = dict(status='Ran canonical external input preparation; no hillslope result',
    source_base='bb88f816e0547616330b2ec268adba570b897d88', binary=str(binary),
    binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),
    harness_sha256=hashlib.sha256((p/'rain-producer.rs').read_bytes()).hexdigest(),
    producer_source_sha256=hashlib.sha256((p.parents[3]/'crates/openwepp-meteorology/src/precipitation_caloric.rs').read_bytes()).hexdigest(),
    receipts=results)
(p/'rain-producer-results.json').write_text(json.dumps(record,indent=2)+'\n')
print([(r['support'],r['receipt']['temperature_k']) for r in results])
