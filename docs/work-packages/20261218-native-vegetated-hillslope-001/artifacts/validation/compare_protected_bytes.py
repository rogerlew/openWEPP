"""Compare candidate controls against retained qualified daily bytes."""
from pathlib import Path
import hashlib
import json
import sys

if len(sys.argv) != 2:
    raise SystemExit("usage: compare_protected_bytes.py CANDIDATE_CLI_COMPARE_DIRECTORY")
root = Path.cwd()
current = Path(sys.argv[1]).resolve()
package = root / "docs/work-packages/20261218-native-vegetated-hillslope-001"
old_snow = root / "docs/work-packages/20261218-native-snow-bare-return-001/artifacts/validation/v4-qualified-cli-r9/snow-uninterrupted"
rows = []
for kind, baseline in (("dry", package / "runs/baseline-dry"), ("snow", old_snow)):
    for day in (1, 2):
        pattern = f"native-days/*/lane-000/day-{day}.json"
        old = list(baseline.glob(pattern))
        new = list((current / f"{kind}-uninterrupted").glob(pattern))
        if len(old) != 1 or len(new) != 1:
            raise SystemExit(f"ambiguous or missing {kind} day {day}: {old}, {new}")
        a, b = old[0].read_bytes(), new[0].read_bytes()
        row = {"kind": kind, "day": day, "baseline": str(old[0]), "candidate": str(new[0]),
               "baseline_sha256": hashlib.sha256(a).hexdigest(), "candidate_sha256": hashlib.sha256(b).hexdigest(),
               "exact_bytes_equal": a == b}
        rows.append(row)
print(json.dumps({"protected_daily_bytes": rows}, indent=2))
raise SystemExit(0 if all(row["exact_bytes_equal"] for row in rows) else 1)
