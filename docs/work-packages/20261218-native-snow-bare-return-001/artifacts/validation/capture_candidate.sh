#!/usr/bin/env bash
# Run inside tools/dev/develop with all production writers paused.
set -euo pipefail
out=${1:?fresh candidate directory}
base=510eb850d44e3694bed57118e6d108fea2239f74
mkdir "$out"
git rev-parse HEAD > "$out/base-head.txt"
git diff --binary "$base" > "$out/source-freeze.patch"
git diff --cached --binary > "$out/index-freeze.patch"
git ls-files --others --exclude-standard -- crates tests 'docs/work-packages/20261218-native-snow-bare-return-001/artifacts/*golden.json' > "$out/untracked-build-inputs.txt"
if [[ -s "$out/untracked-build-inputs.txt" ]]; then
  echo 'untracked build inputs prevent candidate custody' >&2
  exit 2
fi
rc=0
tools/dev/heavy cargo build --locked --release -p openwepp-runner --bin openwepp-cli-hill > "$out/build.log" 2>&1 || rc=$?
printf '%s\n' "$rc" > "$out/build.exit"
[[ "$rc" == 0 ]] || exit "$rc"
cp "$CARGO_TARGET_DIR/release/openwepp-cli-hill" "$out/openwepp-cli-hill"
sha256sum "$out/openwepp-cli-hill" > "$out/binary-sha256.txt"
mkdir "$out/run"
cp docs/work-packages/20261217-native-snow-restart-001/inputs/case.run "$out/run/"
cp docs/work-packages/20261217-native-snow-restart-001/inputs/two-day-modeled-v2.json "$out/run/"
sha256sum "$out/run/case.run" "$out/run/two-day-modeled-v2.json" > "$out/input-sha256.txt"
.venv/bin/python - "$out" <<'PY'
import hashlib,json,resource,subprocess,sys,time
from pathlib import Path
p=Path(sys.argv[1]).resolve();run=p/'run';cmd=[str(p/'openwepp-cli-hill'),'--run-dir',str(run),'--run-file','case.run','--output-dir',str(run/'output'),'--policy','compat']
(p/'argv.json').write_text(json.dumps(cmd,indent=2)+'\n');a=resource.getrusage(resource.RUSAGE_CHILDREN);t=time.monotonic()
with (p/'stdout.log').open('wb') as o,(p/'stderr.log').open('wb') as e:r=subprocess.run(cmd,stdout=o,stderr=e)
b=resource.getrusage(resource.RUSAGE_CHILDREN);(p/'run.exit').write_text(str(r.returncode)+'\n');(p/'cost.json').write_text(json.dumps(dict(wall_s=time.monotonic()-t,user_cpu_s=b.ru_utime-a.ru_utime,system_cpu_s=b.ru_stime-a.ru_stime),indent=2)+'\n')
files=[f for f in run.rglob('*') if f.is_file()];(p/'run-sha256.txt').write_text(''.join(hashlib.sha256(f.read_bytes()).hexdigest()+'  '+str(f.relative_to(p))+'\n' for f in sorted(files)))
PY
if [[ -f "$out/openwepp-cli-hill.json" ]]; then
  sha256sum "$out/openwepp-cli-hill.json" > "$out/sidecar-sha256.txt"
fi
git rev-parse HEAD > "$out/head-after.txt"
git diff --cached --binary > "$out/index-after.patch"
git ls-files --others --exclude-standard -- crates tests 'docs/work-packages/20261218-native-snow-bare-return-001/artifacts/*golden.json' > "$out/untracked-build-inputs-after.txt"
cmp "$out/base-head.txt" "$out/head-after.txt"
cmp "$out/index-freeze.patch" "$out/index-after.patch"
cmp "$out/untracked-build-inputs.txt" "$out/untracked-build-inputs-after.txt"
git diff --binary "$base" > "$out/source-after.patch"
rc=0
cmp "$out/source-freeze.patch" "$out/source-after.patch" > "$out/source-freeze-check.log" 2>&1 || rc=$?
printf '%s\n' "$rc" > "$out/source-freeze-check.exit"
[[ "$rc" == 0 ]] || exit "$rc"
# Keep one exact source patch after equality was established.
rm "$out/source-after.patch"
exit "$(cat "$out/run.exit")"
