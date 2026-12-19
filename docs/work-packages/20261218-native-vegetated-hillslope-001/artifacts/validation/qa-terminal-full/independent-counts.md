# Independent terminal full-suite evidence count

Ran evidence reviewed after completion; this review did not start a command.

The receipt records `cargo nextest run --workspace --profile full --no-fail-fast
--status-level fail`, started `2026-12-19T11:49:55Z`, ended
`2026-12-19T12:13:51Z`, and exited `0`. Its stdout reports 3,135 passed tests,
42 skipped tests, 224 binaries, and 9 slow tests (1,362.831 s). The preserved
JUnit has 3,135 tests, zero failures, and zero errors.

- Preserved JUnit: `junit.xml`, SHA-256
  `029b22779a3902a2662d988fcc37ba91be3eecaff6397f2014277474fabba4b7`.
- Auth11 suite executed: 3 tests, zero failures/errors.
- `land_surface_energy_balance_authority_contract` executed: 11 tests, zero
  failures/errors.
- `joint_native_enthalpy_authority_contract` executed: 3 tests, zero
  failures/errors.
- `snow_terminal_enthalpy_event_numerics_contract` executed: 3 tests, zero
  failures/errors.

The requested cache-path JUnit
`/workdir/.cache/openwepp/targets/openWEPP-ecohydrology-reset-vegetated-delivery/nextest/full/junit.xml`
was absent. The completed run's JUnit was instead emitted at
`target/nextest/full/junit.xml`; its run UUID (`339ee298-1072-4754-ac7b-fc0e7ccab0e5`),
timestamp, count, and duration match the terminal receipt/stdout. This artifact
is a copy of that actual JUnit, not a substitution claim about the absent cache
path.
