#!/usr/bin/env bash
set -euo pipefail
python_executable=$(readlink -f .venv/bin/python)
python_store=${python_executable%%/bin/*}
mapfile -t python_zlib < <(nix-store -qR "$python_store" | rg '/[^/]+-zlib-[0-9.]+$')
test "${#python_zlib[@]}" -eq 1 && test -f "${python_zlib[0]}/lib/libz.so.1"
export LD_LIBRARY_PATH="${python_zlib[0]}/lib:${LD_LIBRARY_PATH:-}"
export PYTHONDONTWRITEBYTECODE=1
exec .venv/bin/python "$@"
