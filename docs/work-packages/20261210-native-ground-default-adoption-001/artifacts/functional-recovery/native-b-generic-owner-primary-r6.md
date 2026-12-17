# Generic cold owner — primary first-install rollback verification R6

Static plus supplied execution evidence: same-review verification of the single
R5 first-install rollback/retry evidence item. I inspected the frozen test and
the retained focused log. I did not run Cargo, a physical trajectory, or the
full regression.

Reviewed identities:

- runner `hillslope/supplied_native.rs` — `020e5a928a604429f788334fb9a4e4c6fae17511d91a0018573f8ec19a0dcd68`
- `native_ground/resolved.rs` — `c8e9f7f3758116ceee3ae5227432d792543cec1074ef188684e71eabd37ffd77`
- `native_ground/resolved/raw_optics.rs` — `9981dbe5db4320e4be8474a5a90accb98e4c8a6a3907c6e8922bb33220505a85`
- `native-b-first-day-rollback-r4.log` — `2302c1014bbbd488f9a2bf4a5e27a480474b6ef17bd17519710b7b0d8e2241f5`, reports one focused test PASS.

## Findings

No blocker remains in the bounded first-install rollback/retry evidence scope.

## Verified failure point and transaction assertions

The P=100 PC5 receipt passes complete-run qualification. Its first bare clock
completes SnowCover and installs occupied material only on the speculative
candidate. That snowfall gives `f_pre_flux = tanh(0.1 * 100)`, approximately
`0.9999999958776927`.

The exact failure is on the next occupied clock, not during the first positive
SnowCover completion and not in the solver's mass-support predicate. After the
carried-cover/cursor checks and `begin_cover_clock_with_timing`,
`GenericColdClock::new` calls `ColdThermalPrepared::from_actual_longwave`.
Raw optics rejects the carried cover fraction because it exceeds the canonical
`0.04` support ceiling. `resolved.rs` maps that constructor-domain error to
`NativeGroundError::Invalid("generic cold clock custody")`; the public boundary
therefore returns the exact wrapped `DirectDayExecutionFailure` containing
`NG-E-001 generic cold clock custody`. The later solver branch that would return
`NG-E-003 generic cold support` is never reached.

This is a valid-admission, post-seal, post-first-clock-candidate-mutation physical
failure. The regression asserts the exact typed error and an unchanged live
frame. It then executes the separately qualified good-run token on that same
frame and compares both the final frame and rendered sink with an uninterrupted
good-run control. Successful use of the different token proves that the failed
run's provisional seal was not persisted.

## Residual risk and missing tests

- Owner R3's nonzero phase/hydraulic bridge evidence remains open.
- Owner R3's Null-versus-Zero physical and custody comparison remains open.
- Strict lint, sink/output acceptance, actual cold execution, full regression,
  performance, full B, and default adoption remain outside this review.

## Verdict

**PASS for the bounded first-install rollback/retry evidence. The R5 MEDIUM item
is closed; no alternate fault is required.** This does not close the separately
listed phase/bridge or Null-versus-Zero evidence items and is not owner-wide,
trajectory, full-B, or default-adoption approval.
