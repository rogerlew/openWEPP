# R3 late-arrival inventory closure — focused green

Ran from `/workdir/openWEPP-ecohydrology-reset` after the paired V2 inward
snow-drain inventory reconciliation and authoritative phase-support receipt
correction:

```text
tools/dev/develop bash -eu -c "cargo nextest run -p openwepp-runner --profile default -E 'test(hillslope::supplied_native::tests::ng40_late_arrival_r3_executes_day_two_and_admits_v3_publication)'"
```

Result: PASS, one test run in 2.192 seconds (386 tests skipped by the focused
filter). The regression binds frozen r3 SHA-256
`6f4dba2c6ad268f11626f3d203f709aa31c7b6ee8a911917647ac4074877ab47`,
executes day zero V2 and nonzero-ordinal day two, requires phase continuation,
renders V3, and passes the strict reader/create-only publication path.

The test-only uncommitted day-two V3 diagnostic candidate is
`artifacts/mixed-control/uncommitted-r4/r3-day-two-v3-uncommitted.json`,
SHA-256 `f56c0d9c8fcc0307e2d16ad5054409736de77885b0f8cb95ef1cdb7cb1bdcc2e`.
It is evidence for independent audit, not a committed CLI result.
