#!/usr/bin/env bash
set -euo pipefail
repo_root=$(cd "$(dirname "$0")/../../../../.." && pwd)
audit_dir="$repo_root/docs/work-packages/20261217-native-phase-publication-001/artifacts/independent-audit"
input="$repo_root/docs/work-packages/20261217-native-phase-publication-001/artifacts/mixed-control/ng40-late-arrival-v2-r3.json"
sink="$repo_root/docs/work-packages/20261217-native-phase-publication-001/artifacts/mixed-control/run-r4/native-days/2026121701/lane-000/day-1.json"
export LD_LIBRARY_PATH=/usr/lib/x86_64-linux-gnu${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
"$repo_root/.venv/bin/python" "$audit_dir/fixtures/two-day-local-hour-ordinal-selfcheck.py"
"$repo_root/.venv/bin/python" -c '
import json, sys
from pathlib import Path
audit_dir, input_path, sink_path = map(Path, sys.argv[1:])
sys.path.insert(0, str(audit_dir))
import native_b_phase_reference as ref
import native_b_phase_v3_audit as audit
_, support, controls = ref.input_phase_day(input_path, 0)
sink = json.loads(sink_path.read_text())
result = audit.verify_v2_bare_receipt_day(sink, controls, support)
print(json.dumps({key: value for key, value in result.items() if key != "fold"}, sort_keys=True))
print(json.dumps(result["fold"], sort_keys=True))
' "$audit_dir" "$input" "$sink"
