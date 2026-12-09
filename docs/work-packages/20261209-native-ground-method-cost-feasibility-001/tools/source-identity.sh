#!/usr/bin/env bash
set -euo pipefail
root=$(git rev-parse --show-toplevel)
base=docs/work-packages/20261209-native-ground-method-cost-feasibility-001
check() {
  local source=$1 copy=$2
  cmp <(git -C "$root" show "$commit:$source") "$root/$base/$copy"
  cmp "$root/$source" "$root/$base/$copy"
}
commit=95f9fb687d4fb225ea0109e547a75da692b85263
check crates/openwepp-hillslope-orchestrator/src/native_ground.rs source/baseline/native_ground.rs
check crates/openwepp-runner/src/native_ground.rs source/baseline/runner_native_ground.rs
check crates/openwepp-runner/examples/native_ground_campaign.rs source/harness/native_ground_campaign.rs
# Compare the entire current transformations with the retained reviewed patches.
# Reverse-applicability alone would miss unrelated edits outside patch hunks.
cd "$root"
.venv/bin/python - <<'PYVERIFY'
from pathlib import Path
import subprocess
base = Path("docs/work-packages/20261209-native-ground-method-cost-feasibility-001/source")
for before, after, patch in [
    ("baseline/native_ground.rs", "control/native_ground.rs", "control-api.patch"),
    ("control/native_ground.rs", "instrumented/native_ground.rs", "instrumentation.patch"),
    ("baseline/runner_native_ground.rs", "control/runner_native_ground.rs", "runner-rewire.patch"),
]:
    result = subprocess.run(["git", "diff", "--no-index", "--no-ext-diff", "--no-color", "--", str(base/before), str(base/after)], capture_output=True)
    if result.returncode != 1 or result.stdout != (base/patch).read_bytes():
        raise SystemExit(f"FAIL: complete transformation differs: {patch}")
control_runner = (base/"control/runner_native_ground.rs").read_bytes()
expected = control_runner.replace(b"crate::control_core", b"crate::instrumented_core")
if expected != (base/"instrumented/runner_native_ground.rs").read_bytes():
    raise SystemExit("FAIL: instrumented runner is not import-only transformation")
print("PASS: entire approved core transformations and both runner import rewires")
PYVERIFY
sha256sum "$root/$base/inputs/practical-7day-protocol.json" "$root/$base/source/baseline/native_ground.rs" "$root/$base/source/control-api.patch" "$root/$base/source/instrumentation.patch" "$root/$base/source/runner-rewire.patch" "$root/$base/source/harness/native_ground_campaign.rs"
