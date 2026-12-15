#!/usr/bin/env bash
# Observe the native hourly packet at the Direct admission boundary.
set -euo pipefail
src=crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs
line=$(grep -nF 'if request.forcing.ground_snow_kg_m2 > 0.0 || request.forcing.terminal_packet {' "$src" |cut -d: -f1)
[[ $line =~ ^[0-9]+$ ]]
commands=$(mktemp)
trap 'rm -f "$commands"' EXIT
cat >"$commands" <<EOF
set debuginfod enabled off
set may-call-functions off
break 03_executor.rs:$((line-1))
commands
silent
python i=int(gdb.parse_and_eval("hour")); r=gdb.parse_and_eval("packet")["requests"][i]; print(i,float(r["start_time_s"]),float(r["forcing"]["ground_snow_kg_m2"]),flush=True)
continue
end
run < $2
EOF
gdb -nx -q -batch -x "$commands" --args "$1"
