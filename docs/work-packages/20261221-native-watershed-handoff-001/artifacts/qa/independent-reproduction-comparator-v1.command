tools/dev/develop bash -eu -c '\
py=/workdir/openWEPP-native-watershed-20261221/.venv/bin/python; s=$(readlink -f "$py"); s=${s%%/bin/*}; z=$(nix-store -qR "$s" | rg "/[^/]+-zlib-[0-9.]+$" | head -1); export LD_LIBRARY_PATH="$z/lib:${LD_LIBRARY_PATH:-}"; \
"$py" artifacts/qa/independent-reproduction-comparator.py QUALIFIED_REPRODUCTION_DIR FRESH_REPRODUCTION_DIR --out artifacts/qa/independent-reproduction-comparator-v1-FRESH.json'
