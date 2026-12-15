#!/usr/bin/env bash
# Run after runner-check.sh in the same development environment.
set -euo pipefail
here=$(dirname "$0")
p=docs/work-packages/20261212-native-inputs-snow-composition-001
dir=$(mktemp -d "$TMPDIR/midnight.XXXXXXXX")
trap 'rm -rf "$dir"' EXIT
d=$CARGO_TARGET_DIR/debug
rustfmt --edition 2021 --check "$here/caller.rs"
rustc --edition=2021 -Dwarnings "$here/caller.rs" -L dependency="$d/deps" \
    --extern openwepp_runner="$d/libopenwepp_runner.rlib" -o "$dir/caller"
digest() { sha256sum "$1" | cut -d' ' -f1; }
saved=$dir/saved.json
# Require a resolved production breakpoint. It must fire on save only.
observe() {
    local phase=$1 expected=$2
    shift 2
    cat > "$dir/check.gdb" <<'GDB'
set debuginfod enabled off
set breakpoint pending off
set may-call-functions off
set print thread-events off
set $hits = 0
break openwepp_hillslope_orchestrator::direct_runtime::DirectFrameExecutor::run_native_day_spans_hydrology_candidate
commands
silent
set $hits = $hits + 1
continue
end
run
printf "native day entries %d\n", $hits
GDB
    gdb -nx -q -batch -return-child-result -x "$dir/check.gdb" --args "$dir/caller" "$p" "$phase" "$@" > "$dir/$phase.log" 2>&1 || {
        tail -10 "$dir/$phase.log"
        return 1
    }
    echo "$phase"
    grep -Fx "native day entries $expected" "$dir/$phase.log"
}
observe save 1 "$saved"
trusted=$(digest "$saved")
echo "producer $trusted"
observe restore 0 "$saved" "$trusted" "$dir/recaptured.json"
cmp "$saved" "$dir/recaptured.json"
echo "fresh process $(digest "$dir/recaptured.json")"
.venv/bin/python "$here/verify.py" "$dir/recaptured.json"
"$dir/caller" "$p" reject "$saved" "$(printf '%064d' 0)"
head -c -1 "$saved" > "$dir/truncated"
"$dir/caller" "$p" reject "$dir/truncated" "$trusted"
"$dir/caller" "$p" reject "$dir/truncated" "$(digest "$dir/truncated")"
.venv/bin/python - "$saved" "$dir" <<'PY'
import json, pathlib, sys
original = json.loads(pathlib.Path(sys.argv[1]).read_bytes())
folder = pathlib.Path(sys.argv[2])
for field in ('version', 'run_id', 'lane_id', 'plant_water_stress_bits'):
    obj = {**original, field: original[field] + 1}
    (folder / ('invalid-' + field)).write_text(json.dumps(obj, separators=(',', ':')))
def write_case(label, obj):
    (folder / ('invalid-' + label)).write_text(json.dumps(obj, separators=(',', ':')))


write_case('unknown', {**original, 'new': 42})
write_case('stress', {**original, 'plant_water_stress_bits': 0})
refs = json.loads(json.dumps(original['static_references']))
refs['layer_values'][0][5] ^= 1
write_case('hydraulics', {**original, 'static_references': refs})
for section, field, value in [('profile', 'proposal_cap_s', 899.0), ('binding', 'provider_id', 'crossed')]:
    owner = json.loads(bytes(original['consumer_checkpoint']))
    owner[section][field] = value
    write_case(section, {**original, 'consumer_checkpoint': list(json.dumps(owner, separators=(',', ':')).encode())})
for name, refs in [('crossed', ('binding','last')), ('gap', ()), ('inner_unknown', ())]:
    owner = json.loads(bytes(original['consumer_checkpoint']))
    if name == 'gap':
        owner['consumed_interval_ids'].remove(19)
    elif name == 'inner_unknown':
        owner['state']['soil'][0]['extra'] = 1
    else:
        for key in refs:
            owner[key]['provider_id'] = 'another-provider'
    write_case(name, {**original, 'consumer_checkpoint': list(json.dumps(owner, separators=(',', ':')).encode())})
for field, value in [('last_end_time_s', 86399.0), ('consumed_interval_ids', [1, 1, *range(3,25)])]:
    owner = json.loads(bytes(original['consumer_checkpoint']))
    owner[field] = value
    obj = {**original, 'consumer_checkpoint': list(json.dumps(owner, separators=(',', ':')).encode())}
    (folder / ('invalid-' + field)).write_text(json.dumps(obj, separators=(',', ':')))
PY
failed=0
for f in "$dir"/invalid-*; do
    echo "${f##*/}"
    "$dir/caller" "$p" reject "$f" "$(digest "$f")" || failed=1
done
exit "$failed"
