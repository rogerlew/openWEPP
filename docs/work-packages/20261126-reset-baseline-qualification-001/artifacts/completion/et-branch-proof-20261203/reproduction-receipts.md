# ET branch reproductions — 2026-12-03

The terminal tool returned the following results directly. No separate raw
stdout/stderr files were captured before the tool session ended; this record is
a compact custody receipt, not a replacement raw log.

Source at both reproductions:

```text
01ad8fb2f9931c4740e99225c9703fd23b44cd3e8cc8b38bcdcf772c51e0fc5b  crates/openwepp-hillslope-orchestrator/src/tests/tests_mod/direct_runtime_r4n.rs
```

## Zero root / positive demand

```text
argv: tools/dev/develop cargo nextest run -p openwepp-hillslope-orchestrator r4n_positive_demand_zero_root_uses_zero_stress_canonical_regression
cwd: /workdir/openWEPP-ecohydrology-reset
exit: 100
nextest_run_id: 45a0f422-56f4-4b0b-b8d7-ba65af19f76b
result: 1 run, 0 passed, 1 failed, 568 skipped
failure: direct_runtime_r4n.rs:452: expected Ws bits 0, observed 4607182418800017408 (1.0)
```

## Fixed PMET transformed-wind denominator

```text
argv: tools/dev/develop cargo nextest run -p openwepp-hillslope-orchestrator r4n_pmet_fixed_humid_low_radiation_return_uses_transformed_wind_denominator_canonical_regression
cwd: /workdir/openWEPP-ecohydrology-reset
exit: 100
nextest_run_id: f5ba114f-291f-4db5-96fb-b8132ee0b66a
result: 1 run, 0 passed, 1 failed, 568 skipped
failure: independent evappm.for:259-265 reconstruction expected storage return 0.006032837161405105 m; direct PMET observed 0.005657838965272052 m
```

## Compile-only attempt before either reproduction

```text
argv: tools/dev/develop cargo fmt -- crates/openwepp-hillslope-orchestrator/src/tests/tests_mod/direct_runtime_r4n.rs && tools/dev/develop cargo nextest run -p openwepp-hillslope-orchestrator r4n_positive_demand_zero_root_uses_zero_stress_canonical_regression
cwd: /workdir/openWEPP-ecohydrology-reset
exit: 101
result: compile failed before any test ran: E0689 at direct_runtime_r4n.rs:732, ambiguous float type for powi
resolution: test-only explicit f64 annotation for tave_c; no production source changed
```
