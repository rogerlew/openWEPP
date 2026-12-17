# Generic cold owner — primary Null/Zero evidence verification R7

Static plus supplied execution evidence: same-review verification of the owner
R3 Null-versus-Zero evidence item only. The reviewed change is confined to
`cfg(test)` coverage in `native_ground/resolved.rs`; production behavior is
unchanged. I inspected the tests and retained focused log and did not run Cargo.

Reviewed identities:

- `native_ground/resolved.rs` — `dc98a8b620769316b997b01d3e910ff2bb883aed347d4abf03d65b2809f26802`
- `native-b-r3-null-zero-r5.log` — `c37f47f5f489ce4213afd1ce066cb0b836a2cc816caf0f975e425790e79ae6a7`, reports 10 focused tests PASS.

## Findings

No blocker remains in the bounded Null-versus-Zero owner evidence scope.

## Verified evidence

- The bare-owner comparison runs the same hour from the same immutable owner
  with two `Null` endpoints versus two distinct present-`Zero` endpoints. It
  proves equal pending physical state and thermal report, equal per-clock
  post-snow, post-cover, and ground receipts, and no snow store in either path.
  At the same time, Null retains an empty endpoint replay set while Zero records
  its event and receipt identities and advances the same clock ordinals.
- The occupied-owner comparison is stronger: for both clocks it proves exact
  equality of pre/post ground, pre/post snow, pre/post cover, ground receipt, and
  snow report, plus equal pending owner state and hourly thermal report. It also
  proves that only the Zero path retains the typed endpoint event/receipt custody.
- The malformed second-clock Zero binds its source to clock one and returns the
  exact `NG-E-001 generic cold clock custody` error after a valid first clock can
  run on the candidate. The live owner equals its complete pre-call clone. A
  valid retry equals an uninterrupted control in candidate owner, thermal report,
  and both detailed clock records.
- The successful Zero candidate retains both event IDs. A chronological fresh
  interval that reuses the earlier event/receipt pairs rejects with exact
  `generic cold hour custody`; replacing them with fresh IDs succeeds. Production
  source constructs and stores separate `event:<id>` and `receipt:<id>` keys and
  tests every proposed key against the persistent set before either clock runs,
  so the combined replay negative exercises the same closed replay predicate for
  both namespaces without adding a mutation API.
- The fixtures stay inside the already-authorized generic cold domain. They do
  not add material for Zero, retune forcing, widen cover support, or alter solver
  arithmetic.

## Residual risk and missing tests

- Owner R3's nonzero phase/hydraulic bridge evidence remains open and is not
  implied by these warm/null and occupied Zero comparisons.
- The publication diagnostic correction, strict lint, sink/output acceptance,
  actual cold execution, full regression, performance, full B, and default
  adoption remain separate.

## Verdict

**PASS for the bounded owner Null-versus-Zero physical invariance, distinct
custody, atomic rollback/retry, and persistent replay evidence. The owner R3
Null/Zero evidence item is closed.** Phase/hydraulic bridge evidence remains
open; this is not owner-wide, trajectory, full-B, or default-adoption approval.
