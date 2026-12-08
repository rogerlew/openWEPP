# Input inventory validation receipt

Source identity: `76a364c6ae605bc472cfc682c90eac6c63ea071e` plus package-local changes.

Ran from repository root:

```sh
.venv/bin/python docs/work-packages/20261208-native-owners-release-feasibility-001/probes/validate_input_inventory.py
.venv/bin/python -m json.tool docs/work-packages/20261208-native-owners-release-feasibility-001/artifacts/input-inventory.json >/dev/null
.venv/bin/python -m json.tool docs/work-packages/20261208-native-owners-release-feasibility-001/artifacts/missing-release-domain-inputs.json >/dev/null
git diff --check
```

Result: PASS (exit 0). The inventory now resolves site-local files through each
entry's `path` and explicitly resolves the six cross-fixture observation/canopy
records through `external_file_bases`; SHA-256 values matched.
