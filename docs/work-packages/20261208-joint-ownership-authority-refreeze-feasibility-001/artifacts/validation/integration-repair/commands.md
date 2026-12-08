# Integration repair validation commands

Base source identity: `e683bea450a268e48f74c139f8aaf021dbb438bd`.

```text
tools/dev/develop bash -lc 'for path in docs/specifications/science-contracts/contracts/SC-CLIMATE-001.md docs/specifications/science-contracts/contracts/SC-EVAP-001.md docs/specifications/science-contracts/contracts/SC-LANDSURFACEENERGY-001.md docs/specifications/science-contracts/contracts/SC-RESIDUE-001.md docs/specifications/science-contracts/contracts/SC-SED-001.md docs/specifications/science-contracts/contracts/SC-SNOWENERGY-001.md docs/specifications/science-contracts/contracts/SC-SNOWFREEZE-001.md docs/specifications/science-contracts/contracts/SC-SOIL-001.md docs/specifications/science-contracts/contracts/SC-SUBHYD-001.md docs/specifications/science-contracts/contracts/SC-VEGETATION-001.md docs/specifications/science-contracts/contracts/SC-WATBAL-001.md; do .venv/bin/python tools/release/check_sc_unit_compliance.py --path "$path" || exit $?; done'
```

PASS (exit 0): `sc-unit-compliance.{stdout,stderr,exit}`.

```text
tools/dev/develop bash tools/release/check_science_contract_admission.sh --base-ref e683bea450a268e48f74c139f8aaf021dbb438bd --worktree
```

Expected HOLD (exit 1): `science-contract-admission.{stdout,stderr,exit}`.
The first current-scope diagnostic is truthful draft lifecycle metadata for
`SC-CLIMATE-001`; this package must not promote draft amendments before the
pending independent reviews.

```text
CARGO_TARGET_DIR=/workdir/.cache/openwepp/joint-authority-20261208 tools/dev/develop cargo nextest run --test joint_native_enthalpy_authority_contract --test vegetation_boundary_authority_contract --test snow_terminal_enthalpy_event_numerics_contract --test snow_stage3_legacy_predecessor_bridge_contract --test snow_stage3_persistent_accumulation_shadow_contract --test snow_stage3_turbulent_operator_reconciliation_contract --test snow_stage3_wind_source_custody_contract --test snow_surface_eb03_contract --test auth11_required_suite_obligation_guards_contract
```

Initial execution failed (exit 100) only because the new JSON-equality test
added a second terminal newline to already newline-terminated retained JSON;
the full failure is retained in `focused-nextest.{stdout,stderr,exit}`. After
that test-only correction, retry PASS (exit 0):
`focused-nextest-retry.{stdout,stderr,exit}` (53/53 tests).
