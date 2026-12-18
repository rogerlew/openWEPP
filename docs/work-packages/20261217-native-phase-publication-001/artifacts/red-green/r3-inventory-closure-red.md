# R3 late-arrival inventory closure — expected red

Ran from `/workdir/openWEPP-ecohydrology-reset` after adding the frozen-input
regression at `crates/openwepp-runner/src/hillslope/supplied_native.rs`:

```text
tools/dev/develop cargo test -p openwepp-runner hillslope::supplied_native::tests::ng40_late_arrival_r3_executes_day_two_and_admits_v3_publication -- --exact
```

Result: exit 101. Day zero completed as ordinary V2; the test checked that the
day-two attempt preserved the prior frame, then failed at the intended
expectation with:

```text
r3 late-arrival day two must close independently:
DirectDayExecutionFailure { lane_index: 0, day_index: 1,
detail: "direct runtime field native_daily_inventory.independent_closure
violates its direct-domain constraints" }
```

The control SHA-256 asserted by the test is
`6f4dba2c6ad268f11626f3d203f709aa31c7b6ee8a911917647ac4074877ab47`.
This is expected-red evidence only; no day-two result or manifest was emitted.
