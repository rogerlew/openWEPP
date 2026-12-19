# Correctness fix review: common-node core and exhaustion transaction

Reviewer: `/root/correctness` (same reviewer as
`common-node-numerics-review.md`)

Frozen reviewed cut (SHA-256, matching
`artifacts/transaction-diagnostic-r2/source.before.json`):

- `native_ground/common_node.rs`:
  `322075376698b61618b850343ee115b0c2d05d495310653e761abb2dad326aa2`
- `native_ground/resolved.rs`:
  `c243597b1b7aa79dade0abf2e3e5fb5d4f28999ffd795113759f2940cbc72048`
- `native_ground/resolved/solver.rs`:
  `537c190659e27fa32b1f5879863bf3d285b3f440099e8fbd215a8fdef324da84`
- `native_ground/resolved/raw_optics.rs`:
  `d38f9cf4160f803579d096dc1d2b3c1d2c31a280da5bd22f2187ac5b4afca484`
- embedded/order-64 candidate asset:
  `620907c850a6f374c59727c9fc144eefd6a4c12e7cd48c5f0aed057205fa8dfa`

Scope: same-reviewer verification of the accepted numerical corrections,
ordinary exhaustion transaction, and the r45 `prefix_snow`/`contact_snow`
custody amendment. This is not V4 publication, checkpoint, response-asset, or
production admission.

## Findings

### High: the successful inner exhaustion transaction is never installed on the hourly candidate

In `resolved.rs:1561-1579`, the common-node branch clones `self` into an inner
`candidate`, installs the exact-S0 state, retires occupied snow, advances the
bare remainder, and derives the accepted terminal state from that clone. It
then completes cover/endpoint custody on the same clone
(`resolved.rs:1606-1634`) and returns the constructed clock at
`resolved.rs:1653-1679` without assigning `*self = candidate`.

Here `self` is already the speculative two-clock owner created by
`propose_generic_cold_hour`; leaving it unchanged means the enclosing proposal
retains the pre-exhaustion ground/snow/cover state. The returned clock detail
and aggregate receipt describe the inner clone, while clock two and the final
hourly closure operate on the stale outer owner. This defeats both successful
commit and transaction conservation. Install the fully validated inner
candidate into the outer speculative owner once, immediately before the
successful return; all earlier failures should continue to discard it.

The same block has a zero-remainder lineage defect: it inserts only
`cover_proposal_id` at `resolved.rs:1622-1624`. A positive bare remainder
incidentally records `thermal_interval_id` through `candidate.consume`, but a
zero remainder performs no such call and leaves the accepted thermal interval
unconsumed. Both IDs must be committed exactly once independent of remainder
length.

### High: retirement discards accepted snow-history evidence

The exhaustion branch completes the cover transaction with
`history_receipts: Vec::new()` at `resolved.rs:1606-1619`, even though
`prefix_snow` retains accepted resolved-prefix frost/sublimation operands and
the normal surviving branch explicitly constructs frost/condensation history
receipts at `resolved.rs:1690-1748`. The common-node segment also retains gross
`snow_ice_vapor_in`, but no retirement history/custody transfer consumes it.

R45 requires the S0 event to preserve cumulative gross transfers and
pre-event age/history evidence, with the cover/history transaction completed
once. Retiring snow does not authorize dropping its accepted prefix or
positive-duration common-node history. Carry the applicable gross history
receipts into the single cover completion (without inventing history from
litter refreeze), and test the prefix-frost/common-node-inflow and zero-inflow
cases.

### High: the clock-first tolerance can still produce a negative remainder and fail the transaction

`localize_exhaustion` returns no event only when `local_time` exceeds the
remaining clock by more than `1e-6 s` (`common_node.rs:933-935`). An event up
to `1e-6 s` beyond the clock therefore returns `Some` with negative
`remainder_s` at `common_node.rs:936-942`. The mutable transaction subsequently
rejects that value at `resolved.rs:1533-1535`.

The earlier silent-negative-tail risk is now fail-closed, but the r45
clock-priority rule is still not implemented for the tolerance band: a
clock-before-event case becomes a transaction failure instead of an ordinary
clock completion. Classify any reconstructed event later than remaining
support as no event; use the `1e-6 s` budget only to certify a genuinely
coincident endpoint without creating negative support.

### Medium: coordinate charts no longer enforce the unchanged physical minimum-progress rule

The invalid comparison of dimensionless `dx` with a seconds constant was
removed, but both phase and mass charts now stop refinement only after 64
rejections (`common_node.rs:464-578` and `813-930`). Their per-stage upper CFL
checks are correct, but no lower physical step/progress check is made using
`(dt/dx)*dx`. A coordinate step smaller than the canonical
`COMMON_NODE_MIN_STEP_S` can therefore be accepted before the rejection count
is exhausted. Preserve the existing minimum-progress rule in seconds after
the coordinate transformation.

## Verified corrections

- Exact S ownership is corrected: after independently checking the finite
  projector within the mass budget, `project_mass` installs the
  coordinate-prescribed snow mass (`common_node.rs:1063-1089`). The endpoint
  is therefore exact zero rather than a tolerated positive residual.
- Both mass and isolated H/W phase charts now use classical RK4 full/two-half
  paths plus a distinct 1/3+2/3 replay. They compare state, every represented
  gross integral, and elapsed time without reusing either half's ledger.
- Phase localization uses `x=1-H/Ha`, reevaluates `dt/dx=-Ha/P` and physical
  surface rates at every stage, owns exact H=0, and returns to the ordinary
  time-coordinate controller afterward. The separately acknowledged
  simultaneous S0 versus H/W earliest-event ordering gap remains open and is
  not accepted by this review.
- Mass and phase charts multiply every represented mass, power, radiation,
  vapor-energy and soil-face receipt by `dt/dx`; fresh per-stage CFL and the
  `225/256 s` cap remain active. Signed top soil credit is opposite the litter
  debit and layer divergence is reconstructed once.
- Later-than-proposal snow probes now return `None` and retain the immutable
  accepted prefix rather than accepting the suspected tableau endpoint. The
  exact clock-tolerance defect above is the remaining exception.
- The r45 authority amendment adding `prefix_snow:SnowFlux` and the actual
  one-sided `contact_snow:PhaseSnowStateV3` is coherent. It closes resolved
  prefix snow mass/enthalpy from uncancelled operands and makes the actual
  contact snow, rather than the initial or already projected state, the
  contact-projector input.
- Production retains corresponding `prefix_snow` and `contact_snow` objects,
  and the contact projection carries melt, litter freeze, snow heat debit and
  meltwater enthalpy separately. Full V4 segmented serialization remains
  unwired: the current optional report is not yet the authority's complete
  `GroundClock`/five-digest schema and does not retain all prefix-ground ledger
  fields. This is a declared remaining publication obligation, not acceptance.

## Asset and execution evidence

- Static: the embedded V3 identity, length, 65-node/17-temperature layout and
  order-64 wave count bind the candidate digest above; the rejected 33-node
  digest is not a fallback.
- Static: `unresolved-sqrt65-spectral64-qualification.json` has SHA-256
  `0186388b78a5f8d5a9214d0938061c1663f77d0e1d7f35c4e63b5b0412dfbc7a`
  and records all 11 sampled checks passing, including spectral 32/64 at
  `6.5561778e-11 W m^-2` versus `5.5555556e-10 W m^-2`.
- Ran by parent/author, not rerun by this reviewer: the frozen artifacts report
  focused 40 tests and the release build passing, with source-before/source-after
  equality. I did not run another build while the parent-owned diagnostic and
  checkpoint-resume work held the frozen cut.
- The sampled asset result is not Rust prepared-response equivalence, continuous
  sign/outside-band coverage, full actual trajectory qualification, restart
  evidence, or production admission. Required Rust goldens remain missing.

## Verdict

**HOLD for core transaction activation.** The exact coordinate, replay,
isolated phase-chart, receipt scaling, CFL and signed-soil corrections are
accepted on the frozen cut. The missing inner-candidate commit, lost snow
history, clock-tolerance tail and physical minimum-progress defects require
correction and same-reviewer verification. Concurrent S0/H/W ordering, complete
V4/restart wiring, Rust optical goldens, actual-trajectory evidence and final
independent QA remain separate open gates.
